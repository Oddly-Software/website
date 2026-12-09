//! Exports the site as plain files, ready for GitHub Pages or any static host.
//!
//! Every page is rendered by the same router that serves the local preview, so the published
//! files and the preview cannot differ. After writing, every local link, image, script and
//! stylesheet in the output is checked against the files written, and the export fails when one
//! does not resolve.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

use crate::app::{self, PER_PAGE};
use crate::{Config, Site, assets};

/// What an export wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Files written, of every kind.
    pub files: usize,
    /// Pages in the sitemap.
    pub pages: usize,
}

/// Renders the whole site into `out`. Drafts are never exported, whatever the configuration says.
pub async fn export(config: Config, out: &Path) -> Result<Report, String> {
    let config = Config {
        show_drafts: false,
        ..config
    };
    let site_url = config.site_url.clone();
    let site = std::sync::Arc::new(Site::load(config).map_err(|e| e.to_string())?);
    let router = app::router(site.clone());
    prepare(out)?;
    let mut written = Written::new(out);

    let mut pages: Vec<String> = ["/", "/about", "/devlog"].map(String::from).to_vec();
    pages.extend(
        site.sections
            .iter()
            .flat_map(|s| s.all())
            .map(|p| p.url.clone()),
    );
    pages.extend(site.posts.iter().map(|p| p.url()));
    pages.extend(more_pages("/devlog", site.posts.len()));
    for (tag, count) in &site.tags {
        let base = format!("/devlog/tag/{tag}");
        pages.extend(more_pages(&base, *count));
        pages.push(base);
    }
    let sitemap_pages = pages.clone();
    pages.push("/search".to_owned());
    for page in &pages {
        let body = fetch(&router, page, StatusCode::OK).await?;
        written.page(page, &body)?;
    }

    let missing = fetch(&router, "/page-that-does-not-exist", StatusCode::NOT_FOUND).await?;
    written.file("404.html", &missing)?;
    for path in ["/devlog/feed.xml", "/search-index.json"] {
        let body = fetch(&router, path, StatusCode::OK).await?;
        written.file(path.trim_start_matches('/'), &body)?;
    }
    for icon in app::ROOT_ICONS {
        let body = fetch(&router, &format!("/{icon}"), StatusCode::OK).await?;
        written.file(icon, &body)?;
    }
    for name in assets::media_names() {
        let path = format!("devlog/media/{name}");
        let body = fetch(&router, &format!("/{path}"), StatusCode::OK).await?;
        written.file(&path, &body)?;
    }
    for path in assets::static_paths() {
        let bytes = assets::static_bytes(&path).ok_or(format!("static/{path} vanished"))?;
        written.file(&format!("static/{path}"), &bytes)?;
    }

    let host = site_url
        .split_once("://")
        .map_or(site_url.as_str(), |(_, h)| h);
    written.file("CNAME", format!("{host}\n").as_bytes())?;
    written.file(".nojekyll", b"")?;
    written.file(
        "robots.txt",
        format!("User-agent: *\nAllow: /\n\nSitemap: {site_url}/sitemap.xml\n").as_bytes(),
    )?;
    written.file("sitemap.xml", sitemap(&site_url, &sitemap_pages).as_bytes())?;

    check_links(&written)?;
    Ok(Report {
        files: written.paths.len(),
        pages: sitemap_pages.len(),
    })
}

/// The `/page/N` addresses after the first, for a list of `total` posts at `base`.
fn more_pages(base: &str, total: usize) -> Vec<String> {
    (2..=total.div_ceil(PER_PAGE))
        .map(|n| format!("{base}/page/{n}"))
        .collect()
}

fn sitemap(site_url: &str, pages: &[String]) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for page in pages {
        let path = if page == "/" { "" } else { page.as_str() };
        out.push_str(&format!("  <url><loc>{site_url}{path}</loc></url>\n"));
    }
    out.push_str("</urlset>\n");
    out
}

async fn fetch(router: &Router, path: &str, expect: StatusCode) -> Result<Vec<u8>, String> {
    let request = Request::builder()
        .uri(path)
        .body(Body::empty())
        .map_err(|e| format!("{path}: {e}"))?;
    let response = match router.clone().oneshot(request).await {
        Ok(response) => response,
        Err(never) => match never {},
    };
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024 * 1024)
        .await
        .map_err(|e| format!("{path}: {e}"))?;
    if status != expect {
        return Err(format!("{path}: expected {expect}, got {status}"));
    }
    Ok(bytes.to_vec())
}

/// Empties a previous export, or creates the folder. Refuses a folder that holds anything else.
fn prepare(out: &Path) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{}: {e}", out.display());
    if !out.exists() {
        return std::fs::create_dir_all(out).map_err(fail);
    }
    let entries: Vec<_> = std::fs::read_dir(out)
        .map_err(fail)?
        .collect::<Result<_, _>>()
        .map_err(fail)?;
    if !entries.is_empty() && !out.join(".nojekyll").is_file() {
        return Err(format!(
            "{} is not empty and is not a previous export; choose an empty folder",
            out.display()
        ));
    }
    for entry in entries {
        if entry.file_name() == ".git" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            std::fs::remove_dir_all(&path).map_err(fail)?;
        } else {
            std::fs::remove_file(&path).map_err(fail)?;
        }
    }
    Ok(())
}

/// The files written so far, by path relative to the output folder.
struct Written {
    root: PathBuf,
    paths: BTreeSet<String>,
}

impl Written {
    fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
            paths: BTreeSet::new(),
        }
    }

    /// Writes a page at `/llama` as `llama/index.html`, so the address works without an extension.
    fn page(&mut self, url_path: &str, body: &[u8]) -> Result<(), String> {
        let rel = url_path.trim_matches('/');
        let rel = if rel.is_empty() {
            "index.html".to_owned()
        } else {
            format!("{rel}/index.html")
        };
        self.file(&rel, body)
    }

    fn file(&mut self, rel: &str, body: &[u8]) -> Result<(), String> {
        if rel.is_empty()
            || rel
                .split('/')
                .any(|p| p.is_empty() || p == ".." || p == ".")
        {
            return Err(format!("refusing to write to {rel:?}"));
        }
        let path = self.root.join(rel);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
        self.paths.insert(rel.to_owned());
        Ok(())
    }
}

/// The file a local link points at, relative to the output folder.
fn target_of(link: &str) -> String {
    let path = link.split(['#', '?']).next().unwrap_or("");
    let rel = path.trim_start_matches('/');
    let last = rel.rsplit('/').next().unwrap_or("");
    if rel.is_empty() || rel.ends_with('/') {
        format!("{rel}index.html")
    } else if last.contains('.') {
        rel.to_owned()
    } else {
        format!("{rel}/index.html")
    }
}

/// Local links in a page: `href="/..."` and `src="/..."`.
fn page_links(html: &str) -> Vec<String> {
    let mut out = Vec::new();
    for attr in ["href=\"", "src=\""] {
        for part in html.split(attr).skip(1) {
            let url = part.split('"').next().unwrap_or("");
            if url.starts_with('/') && !url.starts_with("//") {
                out.push(url.to_owned());
            }
        }
    }
    out
}

/// Fails when a page or stylesheet points at a file the export did not write.
fn check_links(written: &Written) -> Result<(), String> {
    let mut broken = Vec::new();
    for rel in &written.paths {
        let path = written.root.join(rel);
        if rel.ends_with(".html") {
            let html = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            for link in page_links(&html) {
                if !written.paths.contains(&target_of(&link)) {
                    broken.push(format!("{rel}: {link}"));
                }
            }
        } else if rel.ends_with(".css") {
            let css = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let dir = rel.rsplit_once('/').map_or("", |(d, _)| d);
            for part in css.split("url(").skip(1) {
                let url = part
                    .split(')')
                    .next()
                    .unwrap_or("")
                    .trim_matches(['"', '\'', ' ']);
                if url.is_empty() || url.starts_with("data:") || url.contains("://") {
                    continue;
                }
                let url = url.split(['#', '?']).next().unwrap_or("");
                let target = if let Some(stripped) = url.strip_prefix('/') {
                    stripped.to_owned()
                } else {
                    normalise(&format!("{dir}/{url}"))
                };
                if !written.paths.contains(&target) {
                    broken.push(format!("{rel}: {url}"));
                }
            }
        }
    }
    if broken.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} broken local link(s):\n  {}",
            broken.len(),
            broken.join("\n  ")
        ))
    }
}

/// Resolves `.` and `..` in a relative path.
fn normalise(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_map_to_files() {
        assert_eq!(target_of("/"), "index.html");
        assert_eq!(target_of("/llama"), "llama/index.html");
        assert_eq!(target_of("/llama/#a"), "llama/index.html");
        assert_eq!(target_of("/search/?q=x"), "search/index.html");
        assert_eq!(target_of("/devlog/feed.xml"), "devlog/feed.xml");
        assert_eq!(target_of("/favicon.ico"), "favicon.ico");
    }

    #[test]
    fn relative_paths_resolve() {
        assert_eq!(
            normalise("static/brand/css/./fonts/a.woff2"),
            "static/brand/css/fonts/a.woff2"
        );
        assert_eq!(normalise("a/b/../c.css"), "a/c.css");
    }

    #[test]
    fn extra_pages_follow_the_first() {
        assert!(more_pages("/devlog", PER_PAGE).is_empty());
        assert_eq!(
            more_pages("/devlog", PER_PAGE + 1),
            ["/devlog/page/2".to_owned()]
        );
    }

    #[test]
    fn only_local_links_are_read() {
        let links = page_links(
            "<a href=\"/a\"><a href=\"https://x.org/\"><img src=\"/b.png\"><a href=\"//cdn/x\">",
        );
        assert_eq!(links, ["/a", "/b.png"]);
    }
}
