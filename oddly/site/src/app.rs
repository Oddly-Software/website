//! The HTTP application: routes, page templates and the headers every response carries.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use askama::Template;
use axum::Router;
use axum::extract::{ConnectInfo, Path, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, Uri, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use oddly_content::Project;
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
        .route("/projects", get(projects))
        .route("/projects/{slug}", get(project))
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
    /// Which navigation link is current: "home", "projects" or "".
    pub nav: &'static str,
    pub site_url: String,
}

impl Meta {
    fn new(site: &Site, title: &str, description: &str, path: &str, nav: &'static str) -> Self {
        Self {
            title: title.to_owned(),
            description: description.to_owned(),
            path: path.to_owned(),
            nav,
            site_url: site.config.site_url.clone(),
        }
    }
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomePage<'a> {
    meta: Meta,
    projects: &'a [Project],
}

#[derive(Template)]
#[template(path = "projects.html")]
struct ProjectsPage<'a> {
    meta: Meta,
    projects: &'a [Project],
}

#[derive(Template)]
#[template(path = "project.html")]
struct ProjectPage<'a> {
    meta: Meta,
    project: &'a Project,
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
            projects: &site.projects,
        },
    )
}

async fn projects(State(site): State<Arc<Site>>) -> Response {
    let meta = Meta::new(
        &site,
        "Projects",
        "The games and tools Oddly Software is making.",
        "/projects",
        "projects",
    );
    render(
        StatusCode::OK,
        &ProjectsPage {
            meta,
            projects: &site.projects,
        },
    )
}

async fn project(State(site): State<Arc<Site>>, Path(slug): Path<String>) -> Response {
    let Some(project) = site.projects.iter().find(|p| p.slug == slug) else {
        return not_found_page(&site);
    };
    let path = format!("/projects/{}", project.slug);
    let meta = Meta::new(&site, &project.title, &project.tagline, &path, "projects");
    render(StatusCode::OK, &ProjectPage { meta, project })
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
    let meta = Meta::new(site, "Page not found", "This page does not exist.", "/", "");
    render(StatusCode::NOT_FOUND, &NotFoundPage { meta })
}
