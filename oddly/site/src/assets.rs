//! Files built into the binary: static files (brand copies and site CSS and JS) and content.
//!
//! Release builds carry every file; debug builds read them from the repository so edits show
//! on reload.

use axum::body::Body;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use rust_embed::Embed;

#[derive(Debug, Embed)]
#[folder = "../../static/"]
#[exclude = "brand/MANIFEST.txt"]
pub struct Static;

#[derive(Debug, Embed)]
#[folder = "../../content/"]
#[include = "*.md"]
#[include = "**/*.md"]
#[include = "*.html"]
#[include = "**/*.html"]
#[include = "devlog/media/*"]
pub struct Content;

/// The security policy of a web page a model wrote. The same policy is written into each page
/// by tools/collect_benchmark_outputs.py, because GitHub Pages cannot send headers.
pub const MODEL_PAGE_POLICY: &str = "default-src 'none'; script-src 'unsafe-inline'; \
     style-src 'unsafe-inline'; img-src data: blob:; media-src data: blob:; font-src data:; \
     connect-src 'none'; form-action 'none'; base-uri 'none'";

/// The content type for a file name, by extension. Unknown types are refused rather than guessed.
pub fn content_type(path: &str) -> Option<&'static str> {
    let ext = path.rsplit_once('.').map(|(_, e)| e)?;
    Some(match ext {
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "ico" => "image/x-icon",
        "webm" => "video/webm",
        "woff2" => "font/woff2",
        "txt" => "text/plain; charset=utf-8",
        // Only the web pages models wrote in our tests (static/site/benchmarks/models/*/pages/).
        "html" => "text/html; charset=utf-8",
        "webmanifest" => "application/manifest+json",
        _ => return None,
    })
}

fn etag(hash: &[u8; 32]) -> String {
    let mut s = String::with_capacity(2 + 32 + 2);
    s.push('"');
    for b in &hash[..16] {
        s.push_str(&format!("{b:02x}"));
    }
    s.push('"');
    s
}

/// Serves one embedded static file, answering `If-None-Match` with 304.
pub fn serve_static(path: &str, request_headers: &HeaderMap) -> Response {
    let cache = if path.starts_with("brand/css/fonts/") {
        "public, max-age=604800"
    } else {
        "public, max-age=3600"
    };
    serve_file(Static::get(path), path, cache, request_headers)
}

/// Serves one dev log media file by name, such as `kart.png`.
pub fn serve_media(name: &str, request_headers: &HeaderMap) -> Response {
    if !oddly_content::devlog::is_valid_media_name(name) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let path = format!("devlog/media/{name}");
    serve_file(
        Content::get(&path),
        &path,
        "public, max-age=86400",
        request_headers,
    )
}

fn serve_file(
    file: Option<rust_embed::EmbeddedFile>,
    path: &str,
    cache: &'static str,
    request_headers: &HeaderMap,
) -> Response {
    let (Some(file), Some(kind)) = (file, content_type(path)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let tag = etag(&file.metadata.sha256_hash());
    let matches = request_headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == tag || t.trim() == "*"));
    let mut builder = Response::builder()
        .header(header::ETAG, &tag)
        .header(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    if matches {
        builder = builder.status(StatusCode::NOT_MODIFIED);
        return builder.body(Body::empty()).unwrap_or_default();
    }
    if kind.starts_with("text/html") {
        // A page a model wrote: its own code may run, but it may load nothing from anywhere.
        builder = builder.header(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(MODEL_PAGE_POLICY),
        );
    }
    builder
        .header(header::CONTENT_TYPE, HeaderValue::from_static(kind))
        .body(Body::from(file.data.into_owned()))
        .unwrap_or_default()
}

/// Every embedded static file path, such as `site/site.css`, sorted.
pub fn static_paths() -> Vec<String> {
    let mut paths: Vec<String> = Static::iter().map(|p| p.into_owned()).collect();
    paths.sort();
    paths
}

/// The bytes of one embedded static file.
pub fn static_bytes(path: &str) -> Option<Vec<u8>> {
    Static::get(path).map(|f| f.data.into_owned())
}

/// File names in the dev log media folder.
pub fn media_names() -> Vec<String> {
    let mut names: Vec<String> = Content::iter()
        .filter_map(|p| p.strip_prefix("devlog/media/").map(str::to_owned))
        .collect();
    names.sort();
    names
}

/// One embedded content file, such as `about.md`, as text.
pub fn content_file(path: &str) -> Result<String, String> {
    let file = Content::get(path).ok_or_else(|| format!("content/{path} is missing"))?;
    String::from_utf8(file.data.into_owned()).map_err(|_| format!("content/{path} is not UTF-8"))
}

/// Every embedded `.md` and `.html` file under `folder` (such as `nup`), as (path inside the
/// folder, text): `page.md` and, one folder down, `page/child.md`. Other files, such as media,
/// are left out. Files that are not UTF-8 are reported by name.
pub fn content_files(folder: &str) -> Result<Vec<(String, String)>, String> {
    let prefix = format!("{folder}/");
    let mut out = Vec::new();
    for path in Content::iter() {
        let Some(name) = path.strip_prefix(&prefix) else {
            continue;
        };
        if !name.ends_with(".md") && !name.ends_with(".html") {
            continue;
        }
        out.push((name.to_owned(), content_file(&path)?));
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_static_file_has_a_known_type() {
        for path in Static::iter() {
            assert!(
                content_type(&path).is_some(),
                "no content type for static/{path}"
            );
        }
    }

    #[test]
    fn every_media_file_has_a_valid_name_and_type() {
        for name in media_names() {
            assert!(
                oddly_content::devlog::is_valid_media_name(&name),
                "content/devlog/media/{name}: name it as a slug with .png, .jpg, .webp or .gif"
            );
            assert!(content_type(&name).is_some(), "{name}");
        }
    }

    #[test]
    fn every_static_page_is_a_locked_model_page() {
        for path in Static::iter().filter(|p| p.ends_with(".html")) {
            assert!(
                path.starts_with("site/benchmarks/models/") && path.contains("/pages/"),
                "static/{path}: only pages models wrote may be served as HTML"
            );
            let bytes = static_bytes(&path).unwrap_or_default();
            let text = String::from_utf8_lossy(&bytes);
            let policy = format!("content=\"{MODEL_PAGE_POLICY}\"").replace("\\\n     ", "");
            assert!(
                text.contains(&policy),
                "static/{path}: run tools/collect_benchmark_outputs.py to lock it"
            );
        }
    }

    #[test]
    fn content_types() {
        assert_eq!(content_type("a/b.css"), Some("text/css; charset=utf-8"));
        assert_eq!(content_type("x.woff2"), Some("font/woff2"));
        assert_eq!(content_type("x.exe"), None);
        assert_eq!(content_type("noext"), None);
    }

    #[test]
    fn etag_is_quoted_hex() {
        let tag = etag(&[0xab; 32]);
        assert_eq!(tag.len(), 34);
        assert!(tag.starts_with("\"abab") && tag.ends_with('"'));
    }
}
