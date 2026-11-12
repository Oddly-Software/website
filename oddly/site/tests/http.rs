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
    let site = Site::open_in_memory(config).await.expect("content loads");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let service = app::router(Arc::new(site)).into_make_service_with_connect_info::<SocketAddr>();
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
    "/nup",
    "/nup/modeler",
    "/nup/soundar",
    "/about",
    "/devlog",
    "/devlog/hello",
    "/devlog/tag/nup",
    "/search",
    "/search?q=kart",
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
    assert!(home.body.contains("Odd little games"));
    assert!(home.body.contains("oddly-hero oddly-theme-dark"));
    assert!(
        home.body
            .contains("class=\"home-sting__idle\" src=\"/static/brand/sting/idle.webm\"")
            && home.body.contains("muted playsinline loop"),
        "the hero has the idle loop that follows the sting"
    );
    assert!(home.body.contains("aria-current=\"page\">Home"));
    let order: Vec<usize> = ["/nup\"", "/nup/modeler\"", "/nup/soundar\""]
        .iter()
        .map(|href| {
            home.body
                .find(&format!("class=\"project-card__link\" href=\"{href}"))
                .expect("listed")
        })
        .collect();
    assert!(
        order.windows(2).all(|w| w[0] < w[1]),
        "home lists Nup, then its tools in their order"
    );
    for gone in ["/projects", "brand kit", "forum", "Forum"] {
        assert!(!home.body.contains(gone), "home does not mention {gone}");
    }
    assert!(
        home.body.contains("<a href=\"/about\">About</a>"),
        "footer links the about page"
    );

    let nup = get(addr, "/nup").await;
    assert_eq!(nup.status, 200);
    assert!(nup.body.contains("<h1>Nup</h1>"));
    assert!(nup.body.contains("<h2>Build</h2>"), "Markdown is rendered");
    assert!(nup.body.contains("aria-current=\"page\">Nup"));
    assert!(
        nup.body
            .contains("rel=\"canonical\" href=\"https://oddly.oddsoul.net/nup\"")
    );
    assert!(
        nup.body
            .contains("<h2 id=\"project-tools-title\">The tools</h2>")
    );
    for tool in ["/nup/modeler", "/nup/soundar"] {
        assert!(
            nup.body.contains(&format!("href=\"{tool}\"")),
            "Nup links {tool}"
        );
    }

    let modeler = get(addr, "/nup/modeler").await;
    assert_eq!(modeler.status, 200);
    assert!(modeler.body.contains("<h1>Nup Modeler</h1>"));
    assert!(
        modeler
            .body
            .contains("<p class=\"oddly-meta\"><a href=\"/nup\">Nup</a>"),
        "a tool page links back to Nup"
    );
    assert!(!modeler.body.contains("project-tools-title"));
    assert!(modeler.body.contains("aria-current=\"page\">Nup"));

    let about = get(addr, "/about").await;
    assert_eq!(about.status, 200);
    assert!(about.body.contains("<h1>About Oddly Software</h1>"));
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
        "/nup/NUP",
        "/nup/modeler/extra",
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
        "/devlog?page=2",
        "/devlog?page=0",
        "/devlog?page=x",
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
        "/search?q=x",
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
    assert!(links.contains("/static/brand/css/oddly-tokens.css"));
    for link in &links {
        let reply = get(addr, link).await;
        assert_eq!(reply.status, 200, "{link}");
    }
    // The stylesheet's font URLs resolve too.
    let tokens = get(addr, "/static/brand/css/oddly-tokens.css").await.body;
    for part in tokens.split("url(\"").skip(1) {
        let rel = part.split('"').next().unwrap_or("");
        let reply = get(addr, &format!("/static/brand/css/{rel}")).await;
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
        "/static/brand/css/oddly-components.css",
        &[("Accept-Encoding", "gzip")],
    )
    .await;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.header("content-encoding"), Some("gzip"));
}

#[tokio::test]
async fn health_check_answers_locally() {
    let addr = start().await;
    let reply = get(addr, "/healthz").await;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, "ok\n");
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
            .contains("<time datetime=\"2026-11-12\">12 November 2026</time>")
    );
    assert!(
        list.body.contains(">Draft</span>"),
        "drafts are marked when shown"
    );
    assert!(list.body.contains("href=\"/devlog/tag/studio\""));
    assert!(list.body.contains("href=\"/devlog/feed.xml\""));
    assert!(
        !list.body.contains("oddly-pagination"),
        "one page needs no pager"
    );

    let post = get(addr, "/devlog/hello").await;
    assert_eq!(post.status, 200);
    assert!(post.body.contains("<h1>Hello from Oddly Software</h1>"));
    assert!(
        post.body.contains("<h2>The tools</h2>"),
        "Markdown is rendered"
    );
    assert!(
        post.body
            .contains("src=\"/devlog/media/railway-reserves-lap.png\" alt=\"A red cycle kart")
    );
    assert!(
        post.body
            .contains("property=\"og:type\" content=\"article\"")
    );
    assert!(post.body.contains(
        "property=\"og:image\" content=\"https://oddly.oddsoul.net/devlog/media/railway-reserves-lap.png\""
    ));
    assert!(
        post.body.contains("name=\"robots\" content=\"noindex\""),
        "drafts are not indexed"
    );
    assert!(
        post.body
            .contains("class=\"oddly-tag\" href=\"/nup\">Nup</a>")
    );

    let tag = get(addr, "/devlog/tag/nup").await;
    assert_eq!(tag.status, 200);
    assert!(tag.body.contains("<h1>Tagged nup</h1>"));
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
            .contains("<h3 class=\"oddly-entry__title\"><a href=\"/devlog/hello\">")
    );
    let nup = get(addr, "/nup").await;
    assert!(
        nup.body.contains("From the dev log"),
        "Nup pages list their posts"
    );
    let soundar = get(addr, "/nup/soundar").await;
    assert!(!soundar.body.contains("From the dev log"));
}

#[tokio::test]
async fn drafts_stay_off_the_live_site() {
    let addr = start_with(Config {
        show_drafts: false,
        ..Config::default()
    })
    .await;
    assert_eq!(get(addr, "/devlog/hello").await.status, 404);
    assert_eq!(get(addr, "/devlog/tag/nup").await.status, 404);
    let list = get(addr, "/devlog").await;
    assert_eq!(list.status, 200);
    assert!(!list.body.contains("/devlog/hello"));
    let home = get(addr, "/").await;
    assert!(!home.body.contains("id=\"devlog-title\""));
    let search = get(addr, "/search?q=kart").await;
    assert!(
        !search.body.contains("/devlog/hello"),
        "drafts are not indexed"
    );
    let feed = get(addr, "/devlog/feed.xml").await;
    assert!(!feed.body.contains("<entry>"));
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
        !feed.body.contains("<entry>"),
        "even when the site shows drafts"
    );
    let home = get(addr, "/").await;
    assert!(
        home.body.contains("type=\"application/atom+xml\""),
        "pages advertise the feed"
    );
}

#[tokio::test]
async fn search_finds_and_marks_words() {
    let addr = start().await;
    let empty = get(addr, "/search").await;
    assert_eq!(empty.status, 200);
    assert!(empty.body.contains("aria-current=\"page\">Search"));
    assert!(!empty.body.contains("name=\"robots\""));
    let found = get(addr, "/search?q=tunnel").await;
    assert_eq!(found.status, 200);
    assert!(
        found
            .body
            .contains("1 post matches <strong>tunnel</strong>"),
        "{}",
        found.body
    );
    assert!(found.body.contains("href=\"/devlog/hello\""));
    assert!(found.body.contains("<mark>tunnel</mark>"));
    assert!(found.body.contains("name=\"robots\" content=\"noindex\""));
    assert!(
        found.body.contains("value=\"tunnel\""),
        "the form keeps the query"
    );
    let prefix = get(addr, "/search?q=Soun").await;
    assert!(
        prefix.body.contains("href=\"/devlog/hello\""),
        "words match as prefixes"
    );
    let none = get(addr, "/search?q=zeppelin").await;
    assert!(
        none.body
            .contains("No posts match <strong>zeppelin</strong>")
    );
    let hostile = get(
        addr,
        "/search?q=%3Cscript%3Ealert(1)%3C/script%3E%22%20NEAR",
    )
    .await;
    assert_eq!(hostile.status, 200);
    assert!(
        !hostile.body.contains("<script>alert"),
        "the query is escaped"
    );
    assert!(hostile.body.contains("&#60;script&#62;") || hostile.body.contains("&lt;script&gt;"));
    let long = format!("/search?q={}", "a".repeat(5000));
    assert_eq!(get(addr, &long).await.status, 200);
}

#[tokio::test]
async fn devlog_media_is_served_with_its_type() {
    let addr = start().await;
    let image = get(addr, "/devlog/media/railway-reserves-lap.png").await;
    assert_eq!(image.status, 200);
    assert_eq!(image.header("content-type"), Some("image/png"));
    assert!(image.raw_body.starts_with(b"\x89PNG"));
    let tag = image.header("etag").expect("etag").to_owned();
    let again = request(
        addr,
        "GET",
        "/devlog/media/railway-reserves-lap.png",
        &[("If-None-Match", &tag)],
    )
    .await;
    assert_eq!(again.status, 304);
}

#[tokio::test]
async fn opens_a_database_in_the_data_folder() {
    let dir = std::env::temp_dir().join(format!("oddly-site-test-{}", std::process::id()));
    let site = Site::open(Config {
        data_dir: dir.join("nested"),
        ..Config::default()
    })
    .await
    .expect("site opens");
    assert!(dir.join("nested").join(oddly_site::DATABASE_FILE).is_file());
    drop(site);
    std::fs::remove_dir_all(&dir).expect("clean up");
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
