//! The application: routes, page templates and the headers every response carries. The router
//! serves the local preview and is what `export` renders the published files from.

use std::sync::Arc;
use std::time::Duration;

use askama::Template;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, Uri, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use oddly_content::devlog::Post;
use oddly_content::{Project, Section};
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

/// The same policy for the `<meta>` element every page carries, so the published files keep it
/// where the host sends no headers. A `<meta>` policy cannot use `frame-ancestors`.
pub const META_CONTENT_SECURITY_POLICY: &str = "default-src 'self'; img-src 'self' data:; \
     media-src 'self'; font-src 'self'; style-src 'self'; script-src 'self'; object-src 'none'; \
     base-uri 'none'; form-action 'self'";

/// Icons the brand kit expects at the site root (see brand/out/icons/web/head_snippet.html).
pub const ROOT_ICONS: &[&str] = &[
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
        .route("/about", get(about))
        .route("/devlog", get(devlog))
        .route("/devlog/feed.xml", get(feed))
        .route("/devlog/page/{page}", get(devlog_page))
        .route("/devlog/tag/{tag}", get(devlog_tag))
        .route("/devlog/tag/{tag}/page/{page}", get(devlog_tag_page))
        .route("/devlog/media/{file}", get(media))
        .route("/devlog/{slug}", get(post))
        .route("/search", get(search))
        .route("/search-index.json", get(search_index))
        .route("/{section}", get(section))
        .route("/{section}/{slug}", get(section_page))
        .route("/{section}/{slug}/{child}", get(section_child))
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
    /// Which navigation link is current: "home", a section such as "llama", "devlog",
    /// "search" or "".
    pub nav: String,
    pub site_url: String,
    /// Open Graph type: "website" or "article".
    pub og_type: &'static str,
    /// Absolute address of the link preview image.
    pub image: Option<String>,
    /// Asks search engines not to index the page (drafts, the 404 page).
    pub noindex: bool,
}

impl Meta {
    fn new(site: &Site, title: &str, description: &str, path: &str, nav: &str) -> Self {
        Self {
            title: title.to_owned(),
            description: description.to_owned(),
            path: path.to_owned(),
            nav: nav.to_owned(),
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
/// Posts a project page shows.
const PROJECT_POSTS: usize = 5;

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
        format!("{base}/page/{number}")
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

/// Reads a page number. Missing means page 1, which has no `/page/` address of its own, so an
/// explicit 1 is no page; so is anything but a page that exists.
pub fn parse_page(raw: Option<&str>, total: usize) -> Option<usize> {
    let page = match raw {
        None => 1,
        Some(s) => s.parse::<usize>().ok().filter(|&n| n >= 2)?,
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
    sections: &'a [Section],
    entries: Vec<Entry<'a>>,
    level: u8,
}

/// A section's main page, a page under it, or the about page.
#[derive(Template)]
#[template(path = "page.html")]
struct ContentPage<'a> {
    meta: Meta,
    project: &'a Project,
    /// The main page this one sits under, for the link back.
    parent: Option<&'a Project>,
    /// Sub-pages listed as cards.
    children: &'a [Project],
    /// The section, when it has sub-pages, for the sidebar.
    nav: Option<&'a Section>,
    /// Address of the sub-page whose children the sidebar lists: the current sub-page, or the
    /// parent of the current child page. Empty elsewhere.
    side_open: &'a str,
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
struct SearchPage {
    meta: Meta,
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

const STUDIO_DESCRIPTION: &str = "Oddly Software is a small independent studio tuning local AI models \
     for the Intel Arc B580 with Oddly llama, and making Nup, a game.";

async fn home(State(site): State<Arc<Site>>) -> Response {
    let meta = Meta::new(&site, "Oddly Software", STUDIO_DESCRIPTION, "/", "home");
    render(
        StatusCode::OK,
        &HomePage {
            meta,
            sections: &site.sections,
            entries: entries(&site, site.posts.iter().take(HOME_POSTS)),
            level: 3,
        },
    )
}

/// Renders a project page with the dev log posts that name it.
fn project_render(
    site: &Site,
    section: &Section,
    project: &Project,
    parent: Option<&Project>,
) -> Response {
    let meta = Meta::new(
        site,
        &project.title,
        &project.tagline,
        &project.url,
        &section.main.slug,
    );
    let posts = site
        .posts
        .iter()
        .filter(|p| p.project.as_deref() == Some(project.slug.as_str()))
        .take(PROJECT_POSTS);
    let children: &[Project] = if parent.is_none() {
        &section.pages
    } else {
        &[]
    };
    let side_open = match parent {
        Some(p) if p.slug != section.main.slug => p.url.as_str(),
        _ => project.url.as_str(),
    };
    render(
        StatusCode::OK,
        &ContentPage {
            meta,
            project,
            parent,
            children,
            nav: (!section.pages.is_empty()).then_some(section),
            side_open,
            entries: entries(site, posts),
            level: 3,
        },
    )
}

async fn section(State(site): State<Arc<Site>>, Path(name): Path<String>) -> Response {
    match site.section(&name) {
        Some(section) => project_render(&site, section, &section.main, None),
        None => not_found_page(&site),
    }
}

async fn section_page(
    State(site): State<Arc<Site>>,
    Path((name, slug)): Path<(String, String)>,
) -> Response {
    let Some(section) = site.section(&name) else {
        return not_found_page(&site);
    };
    match section.pages.iter().find(|p| p.slug == slug) {
        Some(page) => project_render(&site, section, page, Some(&section.main)),
        None => not_found_page(&site),
    }
}

async fn section_child(
    State(site): State<Arc<Site>>,
    Path((name, slug, child)): Path<(String, String, String)>,
) -> Response {
    let Some(section) = site.section(&name) else {
        return not_found_page(&site);
    };
    let Some(page) = section.pages.iter().find(|p| p.slug == slug) else {
        return not_found_page(&site);
    };
    match page.children.iter().find(|c| c.slug == child) {
        Some(child) => project_render(&site, section, child, Some(page)),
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
            nav: None,
            side_open: "",
            entries: Vec::new(),
            level: 3,
        },
    )
}

const DEVLOG_DESCRIPTION: &str = "News from Oddly Software: Oddly llama and Nup.";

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

async fn devlog(State(site): State<Arc<Site>>) -> Response {
    devlog_list(&site, None)
}

async fn devlog_page(State(site): State<Arc<Site>>, Path(page): Path<String>) -> Response {
    devlog_list(&site, Some(&page))
}

fn devlog_list(site: &Site, page: Option<&str>) -> Response {
    let meta = Meta::new(site, "Dev log", DEVLOG_DESCRIPTION, "/devlog", "devlog");
    let posts: Vec<&Post> = site.posts.iter().collect();
    list_page(
        site,
        &posts,
        page,
        "/devlog",
        meta,
        "Dev log".to_owned(),
        None,
    )
}

async fn devlog_tag(State(site): State<Arc<Site>>, Path(tag): Path<String>) -> Response {
    tag_list(&site, &tag, None)
}

async fn devlog_tag_page(
    State(site): State<Arc<Site>>,
    Path((tag, page)): Path<(String, String)>,
) -> Response {
    tag_list(&site, &tag, Some(&page))
}

fn tag_list(site: &Site, tag: &str, page: Option<&str>) -> Response {
    let posts: Vec<&Post> = site
        .posts
        .iter()
        .filter(|p| p.tags.iter().any(|t| t == tag))
        .collect();
    if posts.is_empty() {
        return not_found_page(site);
    }
    let base = format!("/devlog/tag/{tag}");
    let meta = Meta::new(
        site,
        &format!("Dev log: {tag}"),
        &format!("Dev log posts tagged {tag}."),
        &base,
        "devlog",
    );
    list_page(
        site,
        &posts,
        page,
        &base,
        meta,
        format!("Tagged {tag}"),
        Some(tag),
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

/// The search page. The search itself runs in the visitor's browser (`static/site/site.js`)
/// over `/search-index.json`, so the published files need no server.
async fn search(State(site): State<Arc<Site>>) -> Response {
    let meta = Meta::new(
        &site,
        "Search",
        "Search the Oddly Software dev log.",
        "/search",
        "search",
    );
    render(StatusCode::OK, &SearchPage { meta })
}

/// Escapes text as a JSON string, quotes included.
fn json_string(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            // `<` keeps a stray `</script>` harmless if the file is ever inlined.
            c if c.is_control() || c == '<' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// The words the search page looks in: one record per dev log post.
pub fn search_index_json(site: &Site) -> String {
    let mut out = String::from("[");
    for (i, post) in site.posts.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let fields = [
            ("url", post.url()),
            ("title", post.title.clone()),
            ("summary", post.summary.clone()),
            ("tags", post.tags.join(" ")),
            ("date", post.date_long()),
            ("iso", post.date_iso()),
            ("text", post.text.clone()),
        ];
        out.push('{');
        for (j, (key, value)) in fields.iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            json_string(key, &mut out);
            out.push(':');
            json_string(value, &mut out);
        }
        out.push('}');
    }
    out.push(']');
    out
}

async fn search_index(State(site): State<Arc<Site>>) -> Response {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json; charset=utf-8"),
        )],
        search_index_json(&site),
    )
        .into_response()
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
        assert_eq!(
            parse_page(Some("1"), 100),
            None,
            "page 1 lives at the base address"
        );
        assert_eq!(parse_page(Some("2"), PER_PAGE), None);
        assert_eq!(parse_page(Some("2"), PER_PAGE + 1), Some(2));
        for bad in ["0", "1", "-1", "x", "", "1.5", "99999999999999999999999"] {
            assert_eq!(parse_page(Some(bad), 100), None, "{bad}");
        }
    }

    #[test]
    fn pagers() {
        assert_eq!(paginate(PER_PAGE, 1, "/devlog"), Pager::default());
        let p = paginate(PER_PAGE * 2 + 1, 2, "/devlog");
        assert_eq!(
            p.links.iter().map(|l| l.href.as_str()).collect::<Vec<_>>(),
            ["/devlog", "/devlog/page/2", "/devlog/page/3"]
        );
        assert!(p.links[1].current && !p.links[0].current);
        assert_eq!(p.prev.as_deref(), Some("/devlog"));
        assert_eq!(p.next.as_deref(), Some("/devlog/page/3"));
        let last = paginate(PER_PAGE * 2 + 1, 3, "/x");
        assert_eq!(last.next, None);
    }
}
