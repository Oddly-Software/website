//! Markdown content for the Oddly Software website: the Nup pages, dev log posts and the dev
//! log's Atom feed.
//!
//! A content file is TOML front matter between `+++` lines, then Markdown:
//!
//! ```text
//! +++
//! title = "Nup Modeler"
//! kind = "Tool"
//! tagline = "The modelling tool that makes Nup's art."
//! status = "In development"
//! order = 1
//! +++
//! Body text in Markdown.
//! ```
//!
//! `kind`, `status` and `order` are optional.
//!
//! This crate only parses and renders; the site decides where files come from. Raw HTML in the
//! Markdown is dropped, so a page can never carry a script past the Content Security Policy.

pub mod devlog;
pub mod feed;

use std::fmt;

use pulldown_cmark::{Event, Options, Parser, html};
use serde::Deserialize;

/// Longest slug accepted, in bytes.
pub const MAX_SLUG_LEN: usize = 64;

/// Why a content file could not be loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentError {
    /// The file name does not give a usable slug.
    BadSlug(String),
    /// The file does not start with a `+++` front matter block.
    NoFrontMatter(String),
    /// The front matter is not valid TOML or misses a field.
    BadFrontMatter { file: String, message: String },
    /// Two files share a slug.
    DuplicateSlug(String),
    /// A dev log file name is not `YYYY-MM-DD-slug.md` with a real date.
    BadFileName(String),
    /// The front matter parses but a value is not allowed.
    Invalid { file: String, message: String },
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadSlug(s) => write!(
                f,
                "{s:?} is not a valid slug: use 1 to {MAX_SLUG_LEN} lowercase letters, digits and single hyphens"
            ),
            Self::NoFrontMatter(file) => write!(f, "{file}: missing the +++ front matter block"),
            Self::BadFrontMatter { file, message } => write!(f, "{file}: front matter: {message}"),
            Self::DuplicateSlug(s) => write!(f, "two content files use the slug {s:?}"),
            Self::BadFileName(file) => {
                write!(f, "{file}: dev log files are named YYYY-MM-DD-slug.md")
            }
            Self::Invalid { file, message } => write!(f, "{file}: {message}"),
        }
    }
}

impl std::error::Error for ContentError {}

/// True when `s` is a lowercase, hyphen-separated slug such as `nup-modeler`.
pub fn is_valid_slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_SLUG_LEN
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Splits `+++` front matter from the body. Returns `None` when there is no complete block.
pub fn split_front_matter(text: &str) -> Option<(&str, &str)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rest = text
        .strip_prefix("+++\n")
        .or_else(|| text.strip_prefix("+++\r\n"))?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "+++" {
            return Some((&rest[..offset], &rest[offset + line.len()..]));
        }
        offset += line.len();
    }
    None
}

/// Renders Markdown to HTML with tables, strikethrough and footnotes. Raw HTML is dropped.
pub fn render_markdown(markdown: &str) -> String {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_FOOTNOTES;
    let events = Parser::new_ext(markdown, options)
        .filter(|e| !matches!(e, Event::Html(_) | Event::InlineHtml(_)));
    let mut out = String::with_capacity(markdown.len() * 3 / 2);
    html::push_html(&mut out, events);
    out
}

/// One page: Nup, one of its tools, or the about page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub slug: String,
    pub title: String,
    /// Shown as a tag, such as Game or Tool.
    pub kind: Option<String>,
    /// One sentence for cards and the page lead.
    pub tagline: String,
    pub status: Option<String>,
    /// Position among the section's sub-pages, lowest first.
    pub order: i32,
    /// Address of the page, such as `/nup/modeler`.
    pub url: String,
    /// The rendered body.
    pub html: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectFront {
    title: String,
    #[serde(default)]
    kind: Option<String>,
    tagline: String,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    order: i32,
}

/// Parses one page. `file` names it in errors; `slug` and `url` say where it is served.
pub fn parse_page(file: &str, slug: &str, url: &str, text: &str) -> Result<Project, ContentError> {
    if !is_valid_slug(slug) {
        return Err(ContentError::BadSlug(slug.to_owned()));
    }
    let (front, body) =
        split_front_matter(text).ok_or_else(|| ContentError::NoFrontMatter(file.to_owned()))?;
    let front: ProjectFront = toml::from_str(front).map_err(|e| ContentError::BadFrontMatter {
        file: file.to_owned(),
        message: e.message().to_owned(),
    })?;
    Ok(Project {
        slug: slug.to_owned(),
        title: front.title,
        kind: front.kind,
        tagline: front.tagline,
        status: front.status,
        order: front.order,
        url: url.to_owned(),
        html: render_markdown(body),
    })
}

/// File name of a section's main page.
pub const SECTION_INDEX: &str = "index.md";

/// A main page with sub-pages: `content/nup/index.md` is served at `/nup`, and
/// `content/nup/modeler.md` at `/nup/modeler`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// The main page; its slug is the section's name.
    pub main: Project,
    /// Sorted by `order`, then title.
    pub pages: Vec<Project>,
}

impl Section {
    /// The main page, then the sub-pages.
    pub fn all(&self) -> impl Iterator<Item = &Project> {
        std::iter::once(&self.main).chain(&self.pages)
    }

    /// The page with this slug, main page included.
    pub fn find(&self, slug: &str) -> Option<&Project> {
        self.all().find(|p| p.slug == slug)
    }
}

/// Loads the section `name` from its `.md` files (name, text). Slugs are unique across the
/// section, so a dev log post can name any of its pages.
pub fn load_section<'a>(
    name: &str,
    files: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Result<Section, ContentError> {
    if !is_valid_slug(name) {
        return Err(ContentError::BadSlug(name.to_owned()));
    }
    let mut main = None;
    let mut pages: Vec<Project> = Vec::new();
    for (file, text) in files {
        let Some(slug) = file.strip_suffix(".md") else {
            continue;
        };
        let label = format!("{name}/{file}");
        if file == SECTION_INDEX {
            main = Some(parse_page(&label, name, &format!("/{name}"), text)?);
            continue;
        }
        let page = parse_page(&label, slug, &format!("/{name}/{slug}"), text)?;
        if page.slug == name || pages.iter().any(|p| p.slug == page.slug) {
            return Err(ContentError::DuplicateSlug(page.slug));
        }
        pages.push(page);
    }
    let main = main.ok_or_else(|| ContentError::Invalid {
        file: format!("{name}/{SECTION_INDEX}"),
        message: "missing: every section needs a main page".to_owned(),
    })?;
    pages.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.title.cmp(&b.title)));
    Ok(Section { main, pages })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NUP: &str = "+++\ntitle = \"Nup\"\nkind = \"Game\"\ntagline = \"Karts.\"\nstatus = \"In development\"\norder = 1\n+++\n# Heading\n\nBody with **bold**.\n";
    const ABOUT: &str = "+++\ntitle = \"About\"\ntagline = \"The studio.\"\n+++\nText.\n";

    #[test]
    fn slugs() {
        for ok in ["nup", "nup-modeler", "a1", "brand-kit-2"] {
            assert!(is_valid_slug(ok), "{ok}");
        }
        for bad in [
            "", "-nup", "nup-", "nup--x", "Nup", "nup_x", "nup x", "../etc", "n\u{e9}",
        ] {
            assert!(!is_valid_slug(bad), "{bad}");
        }
        assert!(!is_valid_slug(&"a".repeat(MAX_SLUG_LEN + 1)));
    }

    #[test]
    fn front_matter_split() {
        assert_eq!(
            split_front_matter("+++\na = 1\n+++\nbody"),
            Some(("a = 1\n", "body"))
        );
        assert_eq!(
            split_front_matter("+++\r\na = 1\r\n+++\r\nbody"),
            Some(("a = 1\r\n", "body"))
        );
        assert_eq!(split_front_matter("\u{feff}+++\n+++\n"), Some(("", "")));
        assert_eq!(split_front_matter("no front matter"), None);
        assert_eq!(split_front_matter("+++\nunclosed"), None);
    }

    #[test]
    fn markdown_drops_raw_html() {
        let html = render_markdown(
            "Hi <script>alert(1)</script> there\n\n<div onclick=\"x\">block</div>\n\n**b**",
        );
        assert!(!html.contains("<script"), "{html}");
        assert!(!html.contains("onclick"), "{html}");
        assert!(html.contains("<strong>b</strong>"), "{html}");
    }

    #[test]
    fn markdown_escapes_text_and_supports_tables() {
        let html = render_markdown("a < b & c\n\n| x | y |\n|---|---|\n| 1 | 2 |\n");
        assert!(html.contains("a &lt; b &amp; c"), "{html}");
        assert!(html.contains("<table>"), "{html}");
    }

    #[test]
    fn parses_a_page() {
        let p = parse_page("nup/index.md", "nup", "/nup", NUP).unwrap();
        assert_eq!(p.slug, "nup");
        assert_eq!(p.url, "/nup");
        assert_eq!(p.title, "Nup");
        assert_eq!(p.kind.as_deref(), Some("Game"));
        assert_eq!(p.order, 1);
        assert!(p.html.contains("<h1>Heading</h1>"));
        let about = parse_page("about.md", "about", "/about", ABOUT).unwrap();
        assert_eq!((about.kind, about.status, about.order), (None, None, 0));
    }

    #[test]
    fn page_errors() {
        assert_eq!(
            parse_page("x.md", "Bad Name", "/x", NUP),
            Err(ContentError::BadSlug("Bad Name".into()))
        );
        assert_eq!(
            parse_page("x.md", "x", "/x", "no front"),
            Err(ContentError::NoFrontMatter("x.md".into()))
        );
        let missing = parse_page("x.md", "x", "/x", "+++\ntitle = \"X\"\n+++\n");
        assert!(
            matches!(missing, Err(ContentError::BadFrontMatter { .. })),
            "{missing:?}"
        );
        let unknown = NUP.replace("order = 1", "order = 1\ncolour = \"red\"");
        assert!(matches!(
            parse_page("x.md", "x", "/x", &unknown),
            Err(ContentError::BadFrontMatter { .. })
        ));
    }

    #[test]
    fn loads_a_section_in_order() {
        let tool = |title: &str, order: i32| {
            NUP.replace("title = \"Nup\"", &format!("title = \"{title}\""))
                .replace("order = 1", &format!("order = {order}"))
        };
        let (z, a) = (tool("Zed", 1), tool("Alpha", 2));
        let section = load_section(
            "nup",
            [
                ("z.md", z.as_str()),
                ("index.md", NUP),
                ("a.md", a.as_str()),
                ("notes.txt", "ignored"),
            ],
        )
        .unwrap();
        assert_eq!(section.main.url, "/nup");
        assert_eq!(
            section.all().map(|p| p.url.as_str()).collect::<Vec<_>>(),
            ["/nup", "/nup/z", "/nup/a"]
        );
        assert_eq!(section.find("a").map(|p| p.title.as_str()), Some("Alpha"));
        assert_eq!(section.find("nup").map(|p| p.title.as_str()), Some("Nup"));
        assert!(section.find("index").is_none());
    }

    #[test]
    fn section_errors() {
        assert!(matches!(
            load_section("nup", [("a.md", NUP)]),
            Err(ContentError::Invalid { .. })
        ));
        assert_eq!(
            load_section("nup", [("index.md", NUP), ("nup.md", NUP)]),
            Err(ContentError::DuplicateSlug("nup".into()))
        );
        assert_eq!(
            load_section("Nup", [("index.md", NUP)]),
            Err(ContentError::BadSlug("Nup".into()))
        );
    }
}
