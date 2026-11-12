//! The HTTP application: routes, page templates and the headers every response carries.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use askama::Template;
use axum::Router;
use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, Uri, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use oddly_content::devlog::Post;
use oddly_content::{Project, Section};
use serde::Deserialize;
use tower_http::compression::CompressionLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::Site;
use crate::assets;

/// Scripts, styles, fonts and media from this site only; no inline code, no framing.
pub const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; img-src 'self' data:; media-src 'self'; \
     font-src 'self'; style-src 'self'; script-src 'self'; object-src 'none'; base-uri 'none'; \
     form-action 'self'; frame-ancestors 'none'";

/// Icons the brand kit expects at the site root (see brand/out/icons/web/head_snippet.html).
const ROOT_ICONS: &[&str] = &[
    "favicon.ico",
    "favicon.svg",
    "apple-touch-icon.png",
    "site.webmanifest",
    "icon-192.png",
    "icon-512.png",
    "icon-192-maskable.png",
    "icon-512-maskable.png",
];

/// Builds the router for one site.
pub fn router(site: Arc<Site>) -> Router {
    let mut router = Router::new()
        .route("/", get(home))
        .route("/nup", get(nup))
        .route("/nup/{slug}", get(nup_page))
        .route("/about", get(about))
        .route("/devlog", get(devlog))
        .route("/devlog/feed.xml", get(feed))
        .route("/devlog/tag/{tag}", get(devlog_tag))
        .route("/devlog/media/{file}", get(media))
        .route("/devlog/{slug}", get(post))
        .route("/search", get(search))
        .route("/healthz", get(healthz))
        .route("/static/{*path}", get(static_file));
    for icon in ROOT_ICONS {
        let path = format!("brand/icons/{icon}");
        router = router.route(
            &format!("/{icon}"),
            get(move |headers: HeaderMap| async move { assets::serve_static(&path, &headers) }),
        );
    }
    let hsts = site.config.site_url.starts_with("https://");
    let router = router
        .fallback(not_found)
        .with_state(site)
        .layer(CompressionLayer::new())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ))
        .layer(TraceLayer::new_for_http());
    let headers: [(&str, &'static str); 6] = [
        ("content-security-policy", CONTENT_SECURITY_POLICY),
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
        (
            "permissions-policy",
            "camera=(), microphone=(), geolocation=(), interest-cohort=()",
        ),
        ("cross-origin-opener-policy", "same-origin"),
    ];
    let mut router = router;
    for (name, value) in headers {
        router = router.layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static(name),
            HeaderValue::from_static(value),
        ));
    }
    if hsts {
        router = router.layer(SetResponseHeaderLayer::if_not_present(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000"),
        ));
    }
    router
}

/// What the layout needs to know about the page being drawn.
#[derive(Debug)]
pub struct Meta {
    pub title: String,
    pub description: String,
    /// Path of this page, for the canonical link.
    pub path: String,
    /// Which navigation link is current: "home", "nup", "devlog", "search" or "".
    pub nav: &'static str,
    pub site_url: String,
    /// Open Graph type: "website" or "article".
    pub og_type: &'static str,
    /// Absolute address of the link preview image.
    pub image: Option<String>,
    /// Asks search engines not to index the page (drafts, search results).
    pub noindex: bool,
}

impl Meta {
    fn new(site: &Site, title: &str, description: &str, path: &str, nav: &'static str) -> Self {
        Self {
            title: title.to_owned(),
            description: description.to_owned(),
            path: path.to_owned(),
            nav,
            site_url: site.config.site_url.clone(),
            og_type: "website",
            image: None,
            noindex: false,
        }
    }
}

/// Posts per dev log list page.
pub const PER_PAGE: usize = 10;
/// Posts the homepage shows.
const HOME_POSTS: usize = 3;
/// Posts a Nup page shows.
const PROJECT_POSTS: usize = 5;
/// Most search results shown.
const SEARCH_LIMIT: u32 = 30;
/// Longest search query read, in characters.
pub const MAX_QUERY_CHARS: usize = 200;

/// A post as a list shows it.
#[derive(Debug)]
pub struct Entry<'a> {
    pub post: &'a Post,
    pub project: Option<&'a Project>,
    /// For search results: an HTML excerpt with the matches marked.
    pub snippet: Option<String>,
}

fn entries<'a>(site: &'a Site, posts: impl IntoIterator<Item = &'a Post>) -> Vec<Entry<'a>> {
    posts
        .into_iter()
        .map(|post| Entry {
            post,
            project: post.project.as_deref().and_then(|s| site.project(s)),
            snippet: None,
        })
        .collect()
}

/// One link in a pagination bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageLink {
    pub number: usize,
    pub href: String,
    pub current: bool,
}

/// Pagination for a list; empty when everything fits on one page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pager {
    pub links: Vec<PageLink>,
    pub prev: Option<String>,
    pub next: Option<String>,
}

fn page_href(base: &str, number: usize) -> String {
    if number == 1 {
        base.to_owned()
    } else {
        format!("{base}?page={number}")
    }
}

/// Builds the pager for page `page` of `total` items at `base`.
pub fn paginate(total: usize, page: usize, base: &str) -> Pager {
    let pages = total.div_ceil(PER_PAGE).max(1);
    if pages == 1 {
        return Pager::default();
    }
    Pager {
        links: (1..=pages)
            .map(|number| PageLink {
                number,
                href: page_href(base, number),
                current: number == page,
            })
            .collect(),
        prev: (page > 1).then(|| page_href(base, page - 1)),
        next: (page < pages).then(|| page_href(base, page + 1)),
    }
}

/// Reads `?page=`: missing means 1; anything but a page that exists means no page.
pub fn parse_page(raw: Option<&str>, total: usize) -> Option<usize> {
    let page = match raw {
        None => 1,
        Some(s) => s.parse::<usize>().ok().filter(|&n| n >= 1)?,
    };
    let pages = total.div_ceil(PER_PAGE).max(1);
    (page <= pages).then_some(page)
}

/// A tag in the dev log's tag list.
#[derive(Debug)]
pub struct TagLink<'a> {
    pub name: &'a str,
    pub count: usize,
    pub current: bool,
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomePage<'a> {
    meta: Meta,
    nup: &'a Section,
    entries: Vec<Entry<'a>>,
    level: u8,
}

/// The Nup page, a tool page under it, or the about page.
#[derive(Template)]
#[template(path = "page.html")]
struct ContentPage<'a> {
    meta: Meta,
    project: &'a Project,
    /// The main page this one sits under, for the link back.
    parent: Option<&'a Project>,
    /// Sub-pages listed as cards.
    children: &'a [Project],
    entries: Vec<Entry<'a>>,
    level: u8,
}

#[derive(Template)]
#[template(path = "devlog.html")]
struct DevlogPage<'a> {
    meta: Meta,
    heading: String,
    lead: String,
    entries: Vec<Entry<'a>>,
    pager: Pager,
    tags: Vec<TagLink<'a>>,
    /// True on a tag page, which links back to all posts.
    tagged: bool,
    level: u8,
}

#[derive(Template)]
#[template(path = "post.html")]
struct PostPage<'a> {
    meta: Meta,
    post: &'a Post,
    project: Option<&'a Project>,
    newer: Option<&'a Post>,
    older: Option<&'a Post>,
}

#[derive(Template)]
#[template(path = "search.html")]
struct SearchPage<'a> {
    meta: Meta,
    query: String,
    searched: bool,
    failed: bool,
    entries: Vec<Entry<'a>>,
    level: u8,
}

#[derive(Template)]
#[template(path = "not_found.html")]
struct NotFoundPage {
    meta: Meta,
}

fn render(status: StatusCode, page: &impl Template) -> Response {
    match page.render() {
        Ok(html) => (status, Html(html)).into_response(),
        Err(error) => {
            tracing::error!(%error, "template failed to render");
            (StatusCode::INTERNAL_SERVER_ERROR, "Internal error").into_response()
        }
    }
}

const STUDIO_DESCRIPTION: &str = "Oddly Software is an independent studio making Nup, a low-poly cycle kart \
     builder and racer, and the tools that build it.";

async fn home(State(site): State<Arc<Site>>) -> Response {
    let meta = Meta::new(&site, "Oddly Software", STUDIO_DESCRIPTION, "/", "home");
    render(
        StatusCode::OK,
        &HomePage {
            meta,
            nup: &site.nup,
            entries: entries(&site, site.posts.iter().take(HOME_POSTS)),
            level: 3,
        },
    )
}

/// Renders a Nup page with the dev log posts that name it.
fn nup_render(site: &Site, project: &Project, parent: Option<&Project>) -> Response {
    let meta = Meta::new(site, &project.title, &project.tagline, &project.url, "nup");
    let posts = site
        .posts
        .iter()
        .filter(|p| p.project.as_deref() == Some(project.slug.as_str()))
        .take(PROJECT_POSTS);
    let children: &[Project] = if parent.is_none() {
        &site.nup.pages
    } else {
        &[]
    };
    render(
        StatusCode::OK,
        &ContentPage {
            meta,
            project,
            parent,
            children,
            entries: entries(site, posts),
            level: 3,
        },
    )
}

async fn nup(State(site): State<Arc<Site>>) -> Response {
    nup_render(&site, &site.nup.main, None)
}

async fn nup_page(State(site): State<Arc<Site>>, Path(slug): Path<String>) -> Response {
    match site.nup.pages.iter().find(|p| p.slug == slug) {
        Some(page) => nup_render(&site, page, Some(&site.nup.main)),
        None => not_found_page(&site),
    }
}

async fn about(State(site): State<Arc<Site>>) -> Response {
    let about = &site.about;
    let meta = Meta::new(&site, &about.title, &about.tagline, &about.url, "");
    render(
        StatusCode::OK,
        &ContentPage {
            meta,
            project: about,
            parent: None,
            children: &[],
            entries: Vec::new(),
            level: 3,
        },
    )
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    page: Option<String>,
}

const DEVLOG_DESCRIPTION: &str = "News from the making of Nup and its tools.";

fn tag_links<'a>(site: &'a Site, current: Option<&str>) -> Vec<TagLink<'a>> {
    site.tags
        .iter()
        .map(|(name, count)| TagLink {
            name,
            count: *count,
            current: current == Some(name.as_str()),
        })
        .collect()
}

/// Renders one page of a post list, or the 404 page when the page does not exist.
fn list_page(
    site: &Site,
    posts: &[&Post],
    raw_page: Option<&str>,
    base: &str,
    mut meta: Meta,
    heading: String,
    current_tag: Option<&str>,
) -> Response {
    let Some(page) = parse_page(raw_page, posts.len()) else {
        return not_found_page(site);
    };
    if page > 1 {
        meta.title = format!("{} (page {page})", meta.title);
        meta.path = page_href(base, page);
    }
    let shown = posts
        .iter()
        .skip((page - 1) * PER_PAGE)
        .take(PER_PAGE)
        .copied();
    render(
        StatusCode::OK,
        &DevlogPage {
            lead: meta.description.clone(),
            meta,
            heading,
            entries: entries(site, shown),
            pager: paginate(posts.len(), page, base),
            tags: tag_links(site, current_tag),
            tagged: current_tag.is_some(),
            level: 2,
        },
    )
}

async fn devlog(State(site): State<Arc<Site>>, Query(query): Query<ListQuery>) -> Response {
    let meta = Meta::new(&site, "Dev log", DEVLOG_DESCRIPTION, "/devlog", "devlog");
    let posts: Vec<&Post> = site.posts.iter().collect();
    list_page(
        &site,
        &posts,
        query.page.as_deref(),
        "/devlog",
        meta,
        "Dev log".to_owned(),
        None,
    )
}

async fn devlog_tag(
    State(site): State<Arc<Site>>,
    Path(tag): Path<String>,
    Query(query): Query<ListQuery>,
) -> Response {
    let posts: Vec<&Post> = site
        .posts
        .iter()
        .filter(|p| p.tags.contains(&tag))
        .collect();
    if posts.is_empty() {
        return not_found_page(&site);
    }
    let base = format!("/devlog/tag/{tag}");
    let meta = Meta::new(
        &site,
        &format!("Dev log: {tag}"),
        &format!("Dev log posts tagged {tag}."),
        &base,
        "devlog",
    );
    list_page(
        &site,
        &posts,
        query.page.as_deref(),
        &base,
        meta,
        format!("Tagged {tag}"),
        Some(&tag),
    )
}

async fn post(State(site): State<Arc<Site>>, Path(slug): Path<String>) -> Response {
    let Some(index) = site.posts.iter().position(|p| p.slug == slug) else {
        return not_found_page(&site);
    };
    let post = &site.posts[index];
    let mut meta = Meta::new(&site, &post.title, &post.summary, &post.url(), "devlog");
    meta.og_type = "article";
    meta.noindex = post.draft;
    meta.image = post
        .cover
        .as_ref()
        .map(|c| format!("{}{}", site.config.site_url, c.url()));
    render(
        StatusCode::OK,
        &PostPage {
            meta,
            post,
            project: post.project.as_deref().and_then(|s| site.project(s)),
            newer: index.checked_sub(1).and_then(|i| site.posts.get(i)),
            older: site.posts.get(index + 1),
        },
    )
}

async fn feed(State(site): State<Arc<Site>>) -> Response {
    (
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/atom+xml; charset=utf-8"),
            ),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=3600"),
            ),
        ],
        site.feed.clone(),
    )
        .into_response()
}

async fn media(Path(file): Path<String>, headers: HeaderMap) -> Response {
    assets::serve_media(&file, &headers)
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: Option<String>,
}

async fn search(State(site): State<Arc<Site>>, Query(query): Query<SearchQuery>) -> Response {
    let query: String = query
        .q
        .unwrap_or_default()
        .trim()
        .chars()
        .take(MAX_QUERY_CHARS)
        .collect();
    let mut meta = Meta::new(
        &site,
        "Search",
        "Search the Oddly Software dev log.",
        "/search",
        "search",
    );
    let searched = !query.is_empty();
    if searched {
        meta.title = format!("Search: {query}");
        meta.noindex = true;
    }
    let mut failed = false;
    let mut found = Vec::new();
    if searched {
        match site.db.search_devlog(&query, SEARCH_LIMIT).await {
            Ok(hits) => {
                for hit in hits {
                    if let Some(post) = site.posts.iter().find(|p| p.slug == hit.slug) {
                        let mut entry = entries(&site, [post]).remove(0);
                        entry.snippet = Some(hit.snippet_html);
                        found.push(entry);
                    }
                }
            }
            Err(error) => {
                tracing::error!(%error, "search failed");
                failed = true;
            }
        }
    }
    let status = if failed {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::OK
    };
    render(
        status,
        &SearchPage {
            meta,
            query,
            searched,
            failed,
            entries: found,
            level: 2,
        },
    )
}

/// Answers monitoring on the same machine only; anyone else gets the 404 page.
async fn healthz(
    State(site): State<Arc<Site>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
) -> Response {
    if peer.ip().is_loopback() {
        ([(header::CACHE_CONTROL, "no-store")], "ok\n").into_response()
    } else {
        not_found_page(&site)
    }
}

async fn static_file(Path(path): Path<String>, headers: HeaderMap) -> Response {
    if path
        .split('/')
        .any(|part| part.is_empty() || part.starts_with('.'))
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    assets::serve_static(&path, &headers)
}

async fn not_found(State(site): State<Arc<Site>>, uri: Uri) -> Response {
    tracing::debug!(path = %uri.path(), "not found");
    not_found_page(&site)
}

fn not_found_page(site: &Site) -> Response {
    let mut meta = Meta::new(site, "Page not found", "This page does not exist.", "/", "");
    meta.noindex = true;
    render(StatusCode::NOT_FOUND, &NotFoundPage { meta })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_parse() {
        assert_eq!(parse_page(None, 0), Some(1));
        assert_eq!(parse_page(Some("1"), 0), Some(1));
        assert_eq!(parse_page(Some("2"), PER_PAGE), None);
        assert_eq!(parse_page(Some("2"), PER_PAGE + 1), Some(2));
        for bad in ["0", "-1", "x", "", "1.5", "99999999999999999999999"] {
            assert_eq!(parse_page(Some(bad), 100), None, "{bad}");
        }
    }

    #[test]
    fn pagers() {
        assert_eq!(paginate(PER_PAGE, 1, "/devlog"), Pager::default());
        let p = paginate(PER_PAGE * 2 + 1, 2, "/devlog");
        assert_eq!(
            p.links.iter().map(|l| l.href.as_str()).collect::<Vec<_>>(),
            ["/devlog", "/devlog?page=2", "/devlog?page=3"]
        );
        assert!(p.links[1].current && !p.links[0].current);
        assert_eq!(p.prev.as_deref(), Some("/devlog"));
        assert_eq!(p.next.as_deref(), Some("/devlog?page=3"));
        let last = paginate(PER_PAGE * 2 + 1, 3, "/x");
        assert_eq!(last.next, None);
    }
}
