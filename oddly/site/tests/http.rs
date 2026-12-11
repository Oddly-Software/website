//! End-to-end checks: start the real router on a free port and talk HTTP/1.1 to it over TCP.

// The helpers below are test code outside #[test] functions, which clippy.toml's
// allow-*-in-tests settings do not reach; a failed expectation should stop the test.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeSet;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use oddly_site::{Config, Site, app};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
    raw_body: Vec<u8>,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

async fn start() -> SocketAddr {
    start_with(Config {
        show_drafts: true,
        ..Config::default()
    })
    .await
}

async fn start_with(config: Config) -> SocketAddr {
    let site = Site::load(config).expect("content loads");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let service = app::router(Arc::new(site));
    tokio::spawn(async move { axum::serve(listener, service).await });
    addr
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn dechunk(mut body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some(end) = find(body, b"\r\n") {
        let size_text = std::str::from_utf8(&body[..end]).expect("chunk size");
        let size = usize::from_str_radix(size_text.split(';').next().unwrap_or("0").trim(), 16)
            .expect("hex");
        if size == 0 {
            break;
        }
        out.extend_from_slice(&body[end + 2..end + 2 + size]);
        body = &body[end + 2 + size + 2..];
    }
    out
}

async fn request(addr: SocketAddr, method: &str, path: &str, extra: &[(&str, &str)]) -> Reply {
    let mut stream = TcpStream::connect(addr).await.expect("connect");
    let mut text = format!("{method} {path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n");
    for (name, value) in extra {
        text.push_str(&format!("{name}: {value}\r\n"));
    }
    text.push_str("\r\n");
    stream.write_all(text.as_bytes()).await.expect("write");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.expect("read");
    let split = find(&raw, b"\r\n\r\n").expect("header end");
    let head = String::from_utf8(raw[..split].to_vec()).expect("ascii head");
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse().ok())
        .expect("status");
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(n, v)| (n.trim().to_owned(), v.trim().to_owned()))
        .collect();
    let mut raw_body = raw[split + 4..].to_vec();
    let chunked = headers
        .iter()
        .any(|(n, v)| n.eq_ignore_ascii_case("transfer-encoding") && v.contains("chunked"));
    if chunked {
        raw_body = dechunk(&raw_body);
    }
    let body = String::from_utf8_lossy(&raw_body).into_owned();
    Reply {
        status,
        headers,
        body,
        raw_body,
    }
}

async fn get(addr: SocketAddr, path: &str) -> Reply {
    request(addr, "GET", path, &[]).await
}

/// Every `href="/..."` and `src="/..."` in a page.
fn local_links(html: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for attr in ["href=\"", "src=\""] {
        for part in html.split(attr).skip(1) {
            let url = part.split('"').next().unwrap_or("");
            if url.starts_with('/') && !url.starts_with("//") {
                out.insert(url.split('#').next().unwrap_or(url).to_owned());
            }
        }
    }
    out
}

const PAGES: &[&str] = &[
    "/",
    "/llama",
    "/llama/inkling",
    "/llama/mellum",
    "/llama/next",
    "/nup",
    "/about",
    "/devlog",
    "/devlog/hello",
    "/devlog/tag/nup",
    "/search",
];

#[tokio::test]
async fn pages_render_with_their_content() {
    let addr = start().await;
    let home = get(addr, "/").await;
    assert_eq!(home.status, 200);
    assert_eq!(
        home.header("content-type"),
        Some("text/html; charset=utf-8")
    );
    assert!(home.body.contains(">Oddly Software</h1>"));
    assert!(home.body.contains("class=\"pan cut hero\""));
    assert!(
        home.body
            .contains("data-palette=\"P28\" data-mode=\"dark\""),
        "pages start on the default palette"
    );
    assert!(
        home.body
            .contains("class=\"home-sting__idle\" src=\"/static/brand/sting/idle.webm\"")
            && home.body.contains("muted playsinline loop"),
        "the hero has the idle loop that follows the sting"
    );
    assert!(home.body.contains("aria-current=\"page\">Home"));
    let order: Vec<usize> = ["/llama\"", "/nup\""]
        .iter()
        .map(|href| {
            home.body
                .find(&format!(
                    "class=\"pan cut proj project-card\" href=\"{href}"
                ))
                .expect("listed")
        })
        .collect();
    assert!(
        order.windows(2).all(|w| w[0] < w[1]),
        "home lists Oddly llama, then Nup"
    );
    for gone in [
        "/projects",
        "brand kit",
        "forum",
        "Forum",
        "kart",
        "Modeler",
        "Soundar",
    ] {
        assert!(!home.body.contains(gone), "home does not mention {gone}");
    }
    assert!(
        home.body.contains("<a href=\"/about\">About</a>"),
        "footer links the about page"
    );

    let llama = get(addr, "/llama").await;
    assert_eq!(llama.status, 200);
    assert!(llama.body.contains("<h1 class=\"head\">Oddly llama</h1>"));
    assert!(
        llama.body.contains("<h2>Targets</h2>"),
        "Markdown is rendered"
    );
    assert!(llama.body.contains("<table>"), "tables are rendered");
    assert!(llama.body.contains("aria-current=\"page\">Oddly llama"));
    assert!(
        llama
            .body
            .contains("rel=\"canonical\" href=\"https://oddly.oddsoul.net/llama\"")
    );
    assert!(
        llama
            .body
            .contains("<h2 class=\"head\" id=\"project-tools-title\">In this section</h2>")
    );
    for child in ["/llama/inkling", "/llama/mellum", "/llama/next"] {
        assert!(
            llama.body.contains(&format!("href=\"{child}\"")),
            "Oddly llama links {child}"
        );
    }

    let inkling = get(addr, "/llama/inkling").await;
    assert_eq!(inkling.status, 200);
    assert!(
        inkling
            .body
            .contains("<h1 class=\"head\">Inkling 2 Mini</h1>")
    );
    assert!(
        inkling
            .body
            .contains("<p class=\"oddly-meta\"><a href=\"/llama\">Oddly llama</a>"),
        "a child page links back to its section"
    );
    assert!(!inkling.body.contains("project-tools-title"));
    assert!(inkling.body.contains("aria-current=\"page\">Oddly llama"));

    let nup = get(addr, "/nup").await;
    assert_eq!(nup.status, 200);
    assert!(nup.body.contains("<h1 class=\"head\">Nup</h1>"));
    assert!(nup.body.contains("<h2>Free roam first</h2>"));
    assert!(nup.body.contains("aria-current=\"page\">Nup"));
    assert!(
        !nup.body.contains("project-tools-title"),
        "Nup has no sub-pages"
    );
    for gone in ["kart", "Modeler", "Soundar"] {
        assert!(!nup.body.contains(gone), "Nup does not mention {gone}");
    }

    let about = get(addr, "/about").await;
    assert_eq!(about.status, 200);
    assert!(
        about
            .body
            .contains("<h1 class=\"head\">About Oddly Software</h1>")
    );
    assert!(about.body.contains("<h2>The brand kit</h2>"));
    assert!(
        !about.body.contains("aria-current=\"page\""),
        "the about page is not in the menu"
    );
}

#[tokio::test]
async fn unknown_pages_get_the_404_page() {
    let addr = start().await;
    for path in [
        "/nope",
        "/projects",
        "/projects/nup",
        "/nup/nope",
        "/nup/nup",
        "/nup/index",
        "/nup/modeler",
        "/nup/soundar",
        "/NUP",
        "/llama/inkling/extra",
        "/llama/llama",
        "/about/x",
        "/static/../Cargo.toml",
        "/static/brand/MANIFEST.txt",
        "/static/.hidden",
        "/devlog/nope",
        "/devlog/tag/nope",
        "/devlog/tag/NUP",
        "/devlog/media/nope.png",
        "/devlog/media/railway-reserves-lap.PNG",
        "/devlog/media/..%2Fhello.md",
        "/devlog/hello.md",
        "/devlog/page/1",
        "/devlog/page/2",
        "/devlog/page/x",
        "/devlog/tag/nup/page/2",
        "/healthz",
    ] {
        let reply = get(addr, path).await;
        assert_eq!(reply.status, 404, "{path}");
    }
    let page = get(addr, "/nope").await;
    assert!(page.body.contains("Page not found"));
    assert!(page.body.contains("oddly-header"), "404 keeps the layout");
}

#[tokio::test]
async fn every_response_carries_the_security_headers() {
    let addr = start().await;
    for path in [
        "/",
        "/nope",
        "/static/site/site.css",
        "/favicon.ico",
        "/devlog/feed.xml",
        "/search",
    ] {
        let reply = get(addr, path).await;
        let csp = reply.header("content-security-policy").expect("csp");
        assert!(
            csp.contains("script-src 'self'") && !csp.contains("unsafe"),
            "{path}: {csp}"
        );
        assert_eq!(
            reply.header("x-content-type-options"),
            Some("nosniff"),
            "{path}"
        );
        assert_eq!(reply.header("x-frame-options"), Some("DENY"), "{path}");
        assert!(
            reply.header("strict-transport-security").is_some(),
            "{path}"
        );
        assert!(reply.header("referrer-policy").is_some(), "{path}");
    }
}

#[tokio::test]
async fn pages_have_no_inline_code_the_policy_would_block() {
    let addr = start().await;
    for path in PAGES.iter().chain(&["/nope"]) {
        let body = get(addr, path).await.body;
        assert!(!body.contains("<style"), "{path} has a style element");
        assert!(!body.contains(" style=\""), "{path} has a style attribute");
        let handler = body.split(" on").skip(1).any(|rest| {
            let name: String = rest.chars().take_while(char::is_ascii_lowercase).collect();
            !name.is_empty() && rest[name.len()..].starts_with("=\"")
        });
        assert!(!handler, "{path} has an inline event handler");
        for script in body.split("<script").skip(1) {
            let tag = script.split('>').next().unwrap_or("");
            assert!(tag.contains(" src=\"/"), "{path} has an inline script");
        }
    }
}

#[tokio::test]
async fn every_local_link_and_asset_resolves() {
    let addr = start().await;
    let mut links = BTreeSet::new();
    for path in PAGES {
        links.extend(local_links(&get(addr, path).await.body));
    }
    assert!(links.contains("/static/site/palettes.css"));
    for link in &links {
        let reply = get(addr, link).await;
        assert_eq!(reply.status, 200, "{link}");
    }
    // The stylesheet's font URLs resolve too.
    let css = get(addr, "/static/site/site.css").await.body;
    assert!(css.contains("url(\"fonts/"), "the fonts are the site's own");
    for part in css.split("url(\"").skip(1) {
        let rel = part.split('"').next().unwrap_or("");
        let reply = get(addr, &format!("/static/site/{rel}")).await;
        assert_eq!(reply.status, 200, "{rel}");
        assert_eq!(reply.header("content-type"), Some("font/woff2"));
    }
}

#[tokio::test]
async fn static_files_have_types_and_revalidate() {
    let addr = start().await;
    let css = get(addr, "/static/site/site.css").await;
    assert_eq!(css.status, 200);
    assert_eq!(css.header("content-type"), Some("text/css; charset=utf-8"));
    let tag = css.header("etag").expect("etag").to_owned();
    let again = request(
        addr,
        "GET",
        "/static/site/site.css",
        &[("If-None-Match", &tag)],
    )
    .await;
    assert_eq!(again.status, 304);
    assert!(again.raw_body.is_empty());
    let icon = get(addr, "/favicon.ico").await;
    assert_eq!(icon.header("content-type"), Some("image/x-icon"));
    let manifest = get(addr, "/site.webmanifest").await;
    assert!(manifest.body.contains("\"Oddly Software\""));
}

#[tokio::test]
async fn compresses_when_asked() {
    let addr = start().await;
    let reply = request(
        addr,
        "GET",
        "/static/site/palettes.css",
        &[("Accept-Encoding", "gzip")],
    )
    .await;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.header("content-encoding"), Some("gzip"));
}

#[tokio::test]
async fn devlog_pages_render() {
    let addr = start().await;
    let list = get(addr, "/devlog").await;
    assert_eq!(list.status, 200);
    assert!(list.body.contains("aria-current=\"page\">Dev log"));
    assert!(
        list.body
            .contains("href=\"/devlog/hello\">Hello from Oddly Software</a>")
    );
    assert!(
        list.body
            .contains("<time class=\"when\" datetime=\"2026-11-12\">2026-11-12</time>")
    );
    assert!(
        !list.body.contains(">Draft</span>"),
        "published posts carry no draft mark"
    );
    assert!(list.body.contains("href=\"/devlog/tag/studio\""));
    assert!(list.body.contains("href=\"/devlog/feed.xml\""));
    assert!(
        !list.body.contains("oddly-pagination"),
        "one page needs no pager"
    );

    let post = get(addr, "/devlog/hello").await;
    assert_eq!(post.status, 200);
    assert!(
        post.body
            .contains("<h1 class=\"head\">Hello from Oddly Software</h1>")
    );
    assert!(
        post.body.contains("<h2>Oddly llama</h2>"),
        "Markdown is rendered"
    );
    assert!(
        post.body
            .contains("property=\"og:type\" content=\"article\"")
    );
    assert!(
        !post.body.contains("property=\"og:image\""),
        "no cover, no preview image"
    );
    assert!(
        !post.body.contains("name=\"robots\" content=\"noindex\""),
        "published posts are indexed"
    );
    assert!(
        post.body
            .contains("class=\"oddly-tag tag\" href=\"/llama\">Oddly llama</a>")
    );

    let tag = get(addr, "/devlog/tag/nup").await;
    assert_eq!(tag.status, 200);
    assert!(tag.body.contains("<h1 class=\"head\">Tagged nup</h1>"));
    assert!(
        tag.body
            .contains("href=\"/devlog/tag/nup\" aria-current=\"page\"")
    );
    assert!(tag.body.contains(">All posts</a>"));

    let home = get(addr, "/").await;
    assert!(
        home.body.contains("id=\"devlog-title\""),
        "home shows the latest posts"
    );
    assert!(
        home.body
            .contains("<h3 class=\"oddly-entry__title\"><a href=\"/devlog/"),
        "home lists at least one post"
    );
    let llama = get(addr, "/llama").await;
    assert!(
        llama.body.contains("From the dev log"),
        "project pages list their posts"
    );
    let nup = get(addr, "/nup").await;
    assert!(!nup.body.contains("From the dev log"));
}

#[tokio::test]
async fn published_posts_show_on_the_live_site() {
    let addr = start_with(Config {
        show_drafts: false,
        ..Config::default()
    })
    .await;
    assert_eq!(get(addr, "/devlog/hello").await.status, 200);
    assert_eq!(get(addr, "/devlog/tag/nup").await.status, 200);
    let list = get(addr, "/devlog").await;
    assert_eq!(list.status, 200);
    assert!(list.body.contains("/devlog/hello"));
    let home = get(addr, "/").await;
    assert!(home.body.contains("id=\"devlog-title\""));
    let index = get(addr, "/search-index.json").await;
    assert!(
        index.body.contains("/devlog/hello"),
        "published posts are searchable"
    );
    let feed = get(addr, "/devlog/feed.xml").await;
    assert!(feed.body.contains("<entry>"));
}

#[tokio::test]
async fn the_feed_is_atom_without_drafts() {
    let addr = start().await;
    let feed = get(addr, "/devlog/feed.xml").await;
    assert_eq!(feed.status, 200);
    assert_eq!(
        feed.header("content-type"),
        Some("application/atom+xml; charset=utf-8")
    );
    assert!(
        feed.body
            .starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>")
    );
    assert!(
        feed.body
            .contains("<feed xmlns=\"http://www.w3.org/2005/Atom\"")
    );
    assert!(
        feed.body
            .contains("href=\"https://oddly.oddsoul.net/devlog/feed.xml\"")
    );
    assert!(
        feed.body.contains("Hello from Oddly Software"),
        "published posts are in the feed"
    );
    let home = get(addr, "/").await;
    assert!(
        home.body.contains("type=\"application/atom+xml\""),
        "pages advertise the feed"
    );
}

#[tokio::test]
async fn search_page_and_index() {
    let addr = start().await;
    let page = get(addr, "/search").await;
    assert_eq!(page.status, 200);
    assert!(page.body.contains("aria-current=\"page\">Search"));
    assert!(page.body.contains("id=\"search-results\""));
    assert!(page.body.contains("data-index=\"/search-index.json\""));
    let index = get(addr, "/search-index.json").await;
    assert_eq!(index.status, 200);
    assert_eq!(
        index.header("content-type"),
        Some("application/json; charset=utf-8")
    );
    assert!(index.body.starts_with("[{\"url\":\"/devlog/"));
    assert!(index.body.contains("{\"url\":\"/devlog/hello\""));
    assert!(
        index
            .body
            .contains("\"title\":\"Hello from Oddly Software\"")
    );
    assert!(
        index.body.contains("Inkling"),
        "the body text is searchable"
    );
    assert!(!index.body.contains('<'), "no raw angle brackets");
}

/// Every palette the switch offers has a dark and a light rule, and the default is first in
/// line: tools/build_palettes.py writes both files, so this catches a hand edit of either.
#[test]
fn palette_files_agree() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let css = std::fs::read_to_string(root.join("static/site/palettes.css")).expect("css");
    let js = std::fs::read_to_string(root.join("static/site/palettes.js")).expect("js");
    let ids: Vec<&str> = js
        .split("\"id\": \"")
        .skip(1)
        .map(|p| p.split('"').next().unwrap_or(""))
        .collect();
    assert!(ids.len() >= 20, "{} palettes", ids.len());
    assert!(ids.contains(&"P28"), "the default is in the switch");
    assert!(js.contains("ODDLY_DEFAULT_PALETTE = \"P28\""));
    for id in ids {
        for mode in ["dark", "light"] {
            assert!(
                css.contains(&format!("[data-palette=\"{id}\"][data-mode=\"{mode}\"]")),
                "{id} {mode}"
            );
        }
    }
}

/// The brand copies match the manifest that tools/sync_brand.py wrote, and the brand
/// repository's outputs when that checkout sits above this repository.
#[test]
fn brand_copies_match_the_manifest_and_their_source() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest =
        std::fs::read_to_string(root.join("static/brand/MANIFEST.txt")).expect("manifest");
    let brand = root.join("..");
    let mut count = 0;
    for line in manifest
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let fields: Vec<&str> = line.split(' ').collect();
        let [_, size, dest, src] = fields[..] else {
            panic!("bad manifest line {line:?}")
        };
        let copy = std::fs::read(root.join("static/brand").join(dest))
            .unwrap_or_else(|_| panic!("missing {dest}"));
        assert_eq!(
            copy.len().to_string(),
            size,
            "{dest} was edited; run tools/sync_brand.py"
        );
        if let Ok(source) = std::fs::read(brand.join(src)) {
            assert!(
                source == copy,
                "{dest} is out of date with {src}; run tools/sync_brand.py"
            );
        }
        count += 1;
    }
    assert!(count >= 20, "manifest lists {count} files");
}

#[tokio::test]
async fn section_pages_share_a_sidebar() {
    let addr = start().await;
    for (path, current) in [
        ("/llama", "/llama\" aria-current"),
        ("/llama/inkling", "/llama/inkling\" aria-current"),
    ] {
        let page = get(addr, path).await;
        assert!(
            page.body.contains("<nav class=\"side\""),
            "{path} has the sidebar"
        );
        assert!(page.body.contains(current), "{path} marks itself");
        assert!(page.body.contains("href=\"/llama/mellum\""));
    }
    let nup = get(addr, "/nup").await;
    assert!(
        !nup.body.contains("<nav class=\"side\""),
        "no sub-pages, no sidebar"
    );
}

#[tokio::test]
async fn the_benchmarks_page_shows_its_charts() {
    let addr = start().await;
    let page = get(addr, "/llama/benchmarks").await;
    assert_eq!(page.status, 200);
    assert!(page.body.contains("<h1 class=\"head\">Benchmarks</h1>"));
    for chart in ["answer-speed", "prompt-speed", "before-after"] {
        assert!(
            page.body
                .contains(&format!("src=\"/static/site/benchmarks/{chart}.svg\"")),
            "{chart} chart"
        );
    }
    assert!(page.body.contains("Best in each category"));
    assert!(page.body.contains(">Active<") || page.body.contains(">Archived<"));
    let llama = get(addr, "/llama").await;
    assert!(
        llama.body.contains(
            "<a href=\"/llama/benchmarks\"><img src=\"/static/site/benchmarks/benchmarks.webp\""
        ),
        "the picture on the Oddly llama page opens the benchmarks"
    );
    let svg = get(addr, "/static/site/benchmarks/answer-speed.svg").await;
    assert_eq!(svg.header("content-type"), Some("image/svg+xml"));
    // The accuracy chart is drawn in the page, each point a link to its model's page.
    assert!(page.body.contains("<svg"), "accuracy chart inline");
    assert!(
        page.body
            .contains("<a href=\"/llama/benchmarks/mellum-2-1-12b\"><title>")
    );
    assert!(page.body.contains("data-bm-cards"), "result cards");
    assert!(
        page.body.contains("<ul class=\"side-sub\">"),
        "model pages in the sidebar"
    );
    let model = get(addr, "/llama/benchmarks/inkling-2-mini").await;
    assert_eq!(model.status, 200);
    assert!(model.body.contains("See my work here!"));
    assert!(
        model.body.contains("<a href=\"/llama/benchmarks\">"),
        "links back to the benchmarks"
    );
    let quiet = get(addr, "/llama/benchmarks/gemma-4-e4b").await;
    assert!(quiet.body.contains("no test answers were recorded"));
    assert!(!quiet.body.contains("See my work here!"));
    // A page a model wrote runs locked down: nothing may load from anywhere.
    let work = get(
        addr,
        "/static/site/benchmarks/models/inkling-2-mini/pages/snake.html",
    )
    .await;
    assert_eq!(work.status, 200);
    assert_eq!(
        work.header("content-type"),
        Some("text/html; charset=utf-8")
    );
    let policy = work.header("content-security-policy").unwrap_or_default();
    assert!(
        policy.contains("default-src 'none'") && policy.contains("connect-src 'none'"),
        "{policy}"
    );
    assert!(
        work.body.contains("default-src 'none'"),
        "the policy is also written into the page"
    );
}

/// The real content has no child pages, so give the Oddly llama page "inkling" one.
async fn start_with_child() -> SocketAddr {
    let mut site = Site::load(Config::default()).expect("content loads");
    let section = site
        .sections
        .iter_mut()
        .find(|s| s.main.slug == "llama")
        .expect("llama");
    let page = section
        .pages
        .iter_mut()
        .find(|p| p.slug == "inkling")
        .expect("inkling");
    let mut child = page.clone();
    child.slug = "inkling-child".to_owned();
    child.title = "Inkling child".to_owned();
    child.url = "/llama/inkling/inkling-child".to_owned();
    child.html = "<p class=\"child-body\">Child body.</p>".to_owned();
    page.children = vec![child];
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let service = app::router(Arc::new(site));
    tokio::spawn(async move { axum::serve(listener, service).await });
    addr
}

#[tokio::test]
async fn child_pages_render_and_the_sidebar_lists_them_only_nearby() {
    let addr = start_with_child().await;
    let child = get(addr, "/llama/inkling/inkling-child").await;
    assert_eq!(child.status, 200);
    assert!(child.body.contains("class=\"child-body\""));
    assert!(
        child.body.contains("<a href=\"/llama/inkling\">"),
        "meta line links to the parent"
    );
    assert!(!child.body.contains("In this section"));
    let nested = "<ul class=\"side-sub\">";
    assert!(child.body.contains(nested));
    assert!(
        child
            .body
            .contains("href=\"/llama/inkling/inkling-child\" aria-current=\"page\"")
    );

    let parent = get(addr, "/llama/inkling").await;
    assert!(parent.body.contains(nested));
    assert!(!parent.body.contains("In this section"));
    for path in ["/llama", "/llama/mellum"] {
        let page = get(addr, path).await;
        assert!(!page.body.contains(nested), "{path} does not list children");
        assert!(!page.body.contains("inkling-child"), "{path}");
    }
    let other = get(addr, "/llama/benchmarks").await;
    assert!(
        !other.body.contains("inkling-child"),
        "only the nearby children"
    );
    let main = get(addr, "/llama").await;
    assert!(main.body.contains("In this section"));
    assert_eq!(get(addr, "/llama/inkling/nope").await.status, 404);
    assert_eq!(get(addr, "/llama/mellum/inkling-child").await.status, 404);
    assert_eq!(get(addr, "/nup/inkling/inkling-child").await.status, 404);
}
