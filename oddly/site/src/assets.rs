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
pub struct Content;

/// The content type for a file name, by extension. Unknown types are refused rather than guessed.
pub fn content_type(path: &str) -> Option<&'static str> {
    let ext = path.rsplit_once('.').map(|(_, e)| e)?;
    Some(match ext {
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "webm" => "video/webm",
        "woff2" => "font/woff2",
        "txt" => "text/plain; charset=utf-8",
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
    let (Some(file), Some(kind)) = (Static::get(path), content_type(path)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let tag = etag(&file.metadata.sha256_hash());
    let cache = if path.starts_with("brand/css/fonts/") {
        "public, max-age=604800"
    } else {
        "public, max-age=3600"
    };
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
    builder
        .header(header::CONTENT_TYPE, HeaderValue::from_static(kind))
        .body(Body::from(file.data.into_owned()))
        .unwrap_or_default()
}

/// Every embedded content file under `folder` (such as `projects`), as (file name, text).
/// Files that are not UTF-8 are reported by name.
pub fn content_files(folder: &str) -> Result<Vec<(String, String)>, String> {
    let prefix = format!("{folder}/");
    let mut out = Vec::new();
    for path in Content::iter() {
        let Some(name) = path.strip_prefix(&prefix) else {
            continue;
        };
        if name.contains('/') {
            continue;
        }
        let file = Content::get(&path).ok_or_else(|| format!("content/{path} vanished"))?;
        let text = String::from_utf8(file.data.into_owned())
            .map_err(|_| format!("content/{path} is not UTF-8"))?;
        out.push((name.to_owned(), text));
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
