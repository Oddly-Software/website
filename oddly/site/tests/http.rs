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
    let site = Site::load(Config::default()).expect("content loads");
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
    "/projects",
    "/projects/nup",
    "/projects/nup-modeler",
    "/projects/nup-soundar",
    "/projects/brand-kit",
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
    assert!(home.body.contains("aria-current=\"page\">Home"));
    for title in ["Nup", "Nup Modeler", "Nup Soundar", "Oddly brand kit"] {
        assert!(
            home.body.contains(&format!(">{title}</a>")),
            "home lists {title}"
        );
    }
    let list = get(addr, "/projects").await;
    assert_eq!(list.status, 200);
    let order: Vec<usize> = [
        "/projects/nup\"",
        "/projects/nup-modeler\"",
        "/projects/nup-soundar\"",
        "/projects/brand-kit\"",
    ]
    .iter()
    .map(|href| list.body.find(href).expect("listed"))
    .collect();
    assert!(
        order.windows(2).all(|w| w[0] < w[1]),
        "projects follow their order field"
    );
    let nup = get(addr, "/projects/nup").await;
    assert_eq!(nup.status, 200);
    assert!(nup.body.contains("<h1>Nup</h1>"));
    assert!(nup.body.contains("<h2>Build</h2>"), "Markdown is rendered");
    assert!(
        nup.body
            .contains("rel=\"canonical\" href=\"https://oddly.oddsoul.net/projects/nup\"")
    );
}

#[tokio::test]
async fn unknown_pages_get_the_404_page() {
    let addr = start().await;
    for path in [
        "/nope",
        "/projects/nope",
        "/projects/NUP",
        "/projects/nup/extra",
        "/static/../Cargo.toml",
        "/static/brand/MANIFEST.txt",
        "/static/.hidden",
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
    for path in ["/", "/nope", "/static/site/site.css", "/favicon.ico"] {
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
