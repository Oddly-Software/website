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
//! A page file may instead be `.html`: the same front matter, then a body that is kept verbatim.
//! Those files are trusted; only the benchmark build script writes them.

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
    /// Pages one level below this sub-page, such as `/llama/benchmarks/some-model`. Empty for
    /// every page that has none. Sorted by `order`, then title.
    pub children: Vec<Project>,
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

/// Parses one Markdown page. `file` names it in errors; `slug` and `url` say where it is served.
pub fn parse_page(file: &str, slug: &str, url: &str, text: &str) -> Result<Project, ContentError> {
    parse_with(file, slug, url, text, render_markdown)
}

/// Parses one trusted HTML page: the same front matter, and a body kept exactly as written.
pub fn parse_html_page(
    file: &str,
    slug: &str,
    url: &str,
    text: &str,
) -> Result<Project, ContentError> {
    parse_with(file, slug, url, text, str::to_owned)
}

fn parse_with(
    file: &str,
    slug: &str,
    url: &str,
    text: &str,
    body_html: fn(&str) -> String,
) -> Result<Project, ContentError> {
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
        html: body_html(body),
        children: Vec::new(),
    })
}

/// File stem of a section's main page; the file is `index.md` or `index.html`.
pub const SECTION_INDEX: &str = "index";

/// A main page with sub-pages: `content/nup/index.md` is served at `/nup`, and
/// `content/nup/modeler.md` at `/nup/modeler`. A sub-page may have children, one level only:
/// `content/nup/modeler/export.md` is served at `/nup/modeler/export`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// The main page; its slug is the section's name.
    pub main: Project,
    /// Sorted by `order`, then title. Children are inside each page, not listed here.
    pub pages: Vec<Project>,
}

impl Section {
    /// The main page, then the sub-pages, each followed by its children.
    pub fn all(&self) -> impl Iterator<Item = &Project> {
        std::iter::once(&self.main).chain(
            self.pages
                .iter()
                .flat_map(|p| std::iter::once(p).chain(p.children.iter())),
        )
    }

    /// The page with this slug, main page and children included.
    pub fn find(&self, slug: &str) -> Option<&Project> {
        self.all().find(|p| p.slug == slug)
    }
}

/// Splits `stem.md` or `stem.html` into the stem and whether it is trusted HTML.
fn split_extension(file: &str) -> Option<(&str, bool)> {
    file.strip_suffix(".md")
        .map(|s| (s, false))
        .or_else(|| file.strip_suffix(".html").map(|s| (s, true)))
}

/// Loads the section `name` from its `.md` and `.html` files (path inside the section, text).
/// A path is `page.md` or `folder/child.md`; other extensions are ignored. Slugs are unique
/// across the section, children included, so a dev log post can name any of its pages.
pub fn load_section<'a>(
    name: &str,
    files: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Result<Section, ContentError> {
    if !is_valid_slug(name) {
        return Err(ContentError::BadSlug(name.to_owned()));
    }
    let mut main = None;
    let mut pages: Vec<Project> = Vec::new();
    // (parent slug, child)
    let mut children: Vec<(String, Project)> = Vec::new();
    for (file, text) in files {
        let label = format!("{name}/{file}");
        let parts: Vec<&str> = file.split('/').collect();
        let Some((stem, html)) = split_extension(parts[parts.len() - 1]) else {
            continue;
        };
        let parse = if html { parse_html_page } else { parse_page };
        match parts.len() {
            1 => {
                if stem == SECTION_INDEX {
                    if main.is_some() {
                        return Err(ContentError::DuplicateSlug(name.to_owned()));
                    }
                    main = Some(parse(&label, name, &format!("/{name}"), text)?);
                    continue;
                }
                let page = parse(&label, stem, &format!("/{name}/{stem}"), text)?;
                if page.slug == name || pages.iter().any(|p| p.slug == page.slug) {
                    return Err(ContentError::DuplicateSlug(page.slug));
                }
                pages.push(page);
            }
            2 => {
                let dir = parts[0];
                let child = parse(&label, stem, &format!("/{name}/{dir}/{stem}"), text)?;
                if child.slug == name || children.iter().any(|(_, c)| c.slug == child.slug) {
                    return Err(ContentError::DuplicateSlug(child.slug));
                }
                children.push((dir.to_owned(), child));
            }
            _ => {
                return Err(ContentError::Invalid {
                    file: label,
                    message: "pages nest one folder deep at most (section/page/child)".to_owned(),
                });
            }
        }
    }
    let main = main.ok_or_else(|| ContentError::Invalid {
        file: format!("{name}/{SECTION_INDEX}.md"),
        message: "missing: every section needs a main page".to_owned(),
    })?;
    for (parent, child) in children {
        if child.slug == parent || pages.iter().any(|p| p.slug == child.slug) {
            return Err(ContentError::DuplicateSlug(child.slug));
        }
        let Some(page) = pages.iter_mut().find(|p| p.slug == parent) else {
            let message = if parent == SECTION_INDEX {
                "the main page has no children: put child pages under a sub-page".to_owned()
            } else {
                format!("no sub-page {parent:?}: a child folder needs a page of the same name")
            };
            return Err(ContentError::Invalid {
                file: format!("{name}/{parent}/{}", child.slug),
                message,
            });
        };
        page.children.push(child);
    }
    let order =
        |a: &Project, b: &Project| a.order.cmp(&b.order).then_with(|| a.title.cmp(&b.title));
    for page in &mut pages {
        page.children.sort_by(order);
    }
    pages.sort_by(order);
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

    fn page(title: &str, order: i32) -> String {
        format!("+++\ntitle = \"{title}\"\ntagline = \"T.\"\norder = {order}\n+++\nBody.\n")
    }

    #[test]
    fn html_pages_keep_their_body_and_markdown_still_drops_html() {
        let body = "<div class=\"x\"><a href=\"/y\">Go</a></div>\n";
        let html = format!("+++\ntitle = \"H\"\ntagline = \"T.\"\n+++\n{body}");
        let p = parse_html_page("nup/h.html", "h", "/nup/h", &html).unwrap();
        assert_eq!(p.html, body);
        let md = parse_page("nup/h.md", "h", "/nup/h", &html).unwrap();
        assert!(!md.html.contains("<div"), "{}", md.html);
        let section = load_section("nup", [("index.md", NUP), ("h.html", html.as_str())]).unwrap();
        assert!(
            section
                .find("h")
                .unwrap()
                .html
                .contains("<div class=\"x\"><a href=\"/y\">")
        );
    }

    #[test]
    fn loads_children_in_order() {
        let (parent, z, a, mid) = (
            page("Par", 1),
            page("Zed", 1),
            page("Alpha", 2),
            page("Mid", 1),
        );
        let section = load_section(
            "nup",
            [
                ("par/a.md", a.as_str()),
                ("index.md", NUP),
                ("par/z.html", z.as_str()),
                ("par.md", parent.as_str()),
                ("par/m.md", mid.as_str()),
                ("par/media.png", "ignored"),
            ],
        )
        .unwrap();
        assert_eq!(section.pages.len(), 1, "children are not sub-pages");
        let par = &section.pages[0];
        assert_eq!(
            par.children
                .iter()
                .map(|c| c.url.as_str())
                .collect::<Vec<_>>(),
            ["/nup/par/m", "/nup/par/z", "/nup/par/a"]
        );
        assert!(
            section.pages[0]
                .children
                .iter()
                .all(|c| c.children.is_empty())
        );
        assert_eq!(
            section.all().map(|p| p.slug.as_str()).collect::<Vec<_>>(),
            ["nup", "par", "m", "z", "a"]
        );
        assert_eq!(section.find("z").map(|p| p.title.as_str()), Some("Zed"));
    }

    #[test]
    fn child_errors() {
        let p = page("P", 0);
        assert!(matches!(
            load_section("nup", [("index.md", NUP), ("ghost/c.md", p.as_str())]),
            Err(ContentError::Invalid { .. })
        ));
        assert!(matches!(
            load_section("nup", [("index.md", NUP), ("index/c.md", p.as_str())]),
            Err(ContentError::Invalid { .. })
        ));
        assert!(matches!(
            load_section(
                "nup",
                [
                    ("index.md", NUP),
                    ("a.md", p.as_str()),
                    ("a/b/c.md", p.as_str())
                ]
            ),
            Err(ContentError::Invalid { .. })
        ));
        assert_eq!(
            load_section(
                "nup",
                [
                    ("index.md", NUP),
                    ("a.md", p.as_str()),
                    ("a/Bad_Slug.md", p.as_str())
                ]
            ),
            Err(ContentError::BadSlug("Bad_Slug".into()))
        );
        assert_eq!(
            load_section(
                "nup",
                [
                    ("index.md", NUP),
                    ("a.md", p.as_str()),
                    ("b.md", p.as_str()),
                    ("a/b.md", p.as_str())
                ]
            ),
            Err(ContentError::DuplicateSlug("b".into()))
        );
        assert_eq!(
            load_section(
                "nup",
                [
                    ("index.md", NUP),
                    ("a.md", p.as_str()),
                    ("a/c.md", p.as_str()),
                    ("a/c.html", p.as_str())
                ]
            ),
            Err(ContentError::DuplicateSlug("c".into()))
        );
    }

    #[test]
    fn md_and_html_with_one_slug_clash() {
        let p = page("P", 0);
        assert_eq!(
            load_section(
                "nup",
                [
                    ("index.md", NUP),
                    ("a.md", p.as_str()),
                    ("a.html", p.as_str())
                ]
            ),
            Err(ContentError::DuplicateSlug("a".into()))
        );
    }
}
