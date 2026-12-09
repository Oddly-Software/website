//! Dev log posts: `content/devlog/YYYY-MM-DD-slug.md`, with images in `content/devlog/media/`.
//!
//! ```text
//! +++
//! title = "Hello from Oddly Software"
//! summary = "One or two sentences for lists, the feed and link previews."   # optional
//! tags = ["studio", "nup"]                                                  # optional
//! project = "nup"                                                           # optional
//! cover = "railway-reserves-lap.png"                                        # optional
//! cover_alt = "A cycle kart heading into a brick tunnel."                   # with cover
//! draft = true                                                              # optional
//! +++
//! Markdown body. Images: ![Alt text](media/file-name.png)
//! ```
//!
//! The date comes from the file name and the slug from the rest of it. A post without a summary
//! uses its first paragraph. Images must be files in the media folder: the Content Security
//! Policy blocks images from other sites, so an outside image is an error, not a broken picture.

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, html};
use serde::Deserialize;
use time::Date;
use time::macros::format_description;

use crate::{ContentError, is_valid_slug, split_front_matter};

/// URL path that serves the media folder.
pub const MEDIA_URL: &str = "/devlog/media/";
/// Most tags one post may carry.
pub const MAX_TAGS: usize = 10;
/// Longest summary taken from a first paragraph, in characters, before it is cut at a word.
pub const SUMMARY_CHARS: usize = 240;

/// Image formats the media folder may hold.
const MEDIA_EXTENSIONS: &[&str] = &["png", "jpg", "webp", "gif"];

/// True when `name` is a media file name such as `kart-tunnel.png`: a slug and a known extension.
pub fn is_valid_media_name(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(stem, ext)| is_valid_slug(stem) && MEDIA_EXTENSIONS.contains(&ext))
}

/// A post's cover image: a media file name and its alternative text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cover {
    pub file: String,
    pub alt: String,
}

impl Cover {
    /// The path the site serves the image at.
    pub fn url(&self) -> String {
        format!("{MEDIA_URL}{}", self.file)
    }
}

/// One dev log post.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    pub slug: String,
    pub date: Date,
    pub title: String,
    /// Plain text for lists, the feed and link previews.
    pub summary: String,
    pub tags: Vec<String>,
    /// Slug of the project this post is about.
    pub project: Option<String>,
    pub draft: bool,
    pub cover: Option<Cover>,
    /// The rendered body.
    pub html: String,
    /// The body as plain text, for search.
    pub text: String,
    /// Media file names the body uses.
    pub media: Vec<String>,
}

impl Post {
    /// The post's path on the site.
    pub fn url(&self) -> String {
        format!("/devlog/{}", self.slug)
    }

    /// The date as `2026-11-12`, for `datetime` attributes and feeds.
    pub fn date_iso(&self) -> String {
        self.date
            .format(format_description!("[year]-[month]-[day]"))
            .unwrap_or_default()
    }

    /// The date as `12 November 2026`, for reading.
    pub fn date_long(&self) -> String {
        self.date
            .format(format_description!(
                "[day padding:none] [month repr:long] [year]"
            ))
            .unwrap_or_default()
    }
}

/// What a post may refer to: project slugs and the files in the media folder.
#[derive(Debug, Clone, Copy, Default)]
pub struct Known<'a> {
    pub projects: &'a [&'a str],
    pub media: &'a [&'a str],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PostFront {
    title: String,
    summary: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    project: Option<String>,
    #[serde(default)]
    draft: bool,
    cover: Option<String>,
    cover_alt: Option<String>,
}

/// Markdown rendered for a post, with what was gathered on the way.
#[derive(Debug, Default)]
struct Rendered {
    html: String,
    text: String,
    first_paragraph: String,
    media: Vec<String>,
}

/// Rewrites `media/<file>` image and link targets to the served path and records the file.
fn media_target(url: &str, media: &mut Vec<String>) -> Result<Option<String>, String> {
    let Some(name) = url.strip_prefix("media/") else {
        return Ok(None);
    };
    if !is_valid_media_name(name) {
        return Err(format!(
            "{url:?}: media file names are a slug and .png, .jpg, .webp or .gif"
        ));
    }
    if !media.iter().any(|m| m == name) {
        media.push(name.to_owned());
    }
    Ok(Some(format!("{MEDIA_URL}{name}")))
}

fn push_space(text: &mut String) {
    if !text.is_empty() && !text.ends_with(' ') {
        text.push(' ');
    }
}

/// Renders a post body like [`crate::render_markdown`], and also collects its plain text, its
/// first paragraph and the media it uses.
fn render_post(markdown: &str) -> Result<Rendered, String> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_FOOTNOTES;
    let mut out = Rendered::default();
    let mut events = Vec::new();
    // 0: before the first paragraph, 1: inside it, 2: after it.
    let mut first = 0u8;
    let mut depth = 0usize;
    for event in Parser::new_ext(markdown, options) {
        match &event {
            Event::Html(_) | Event::InlineHtml(_) => continue,
            Event::Start(tag) => {
                if matches!(tag, Tag::Paragraph) && depth == 0 && first == 0 {
                    first = 1;
                }
                depth += 1;
            }
            Event::End(end) => {
                depth = depth.saturating_sub(1);
                if matches!(end, TagEnd::Paragraph) && depth == 0 && first == 1 {
                    first = 2;
                }
                push_space(&mut out.text);
            }
            Event::Text(t) | Event::Code(t) => {
                out.text.push_str(t);
                if first == 1 {
                    out.first_paragraph.push_str(t);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                push_space(&mut out.text);
                if first == 1 {
                    push_space(&mut out.first_paragraph);
                }
            }
            _ => {}
        }
        let event = match event {
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id,
            }) => match media_target(&dest_url, &mut out.media)? {
                Some(url) => Event::Start(Tag::Image {
                    link_type,
                    dest_url: CowStr::from(url),
                    title,
                    id,
                }),
                None => {
                    return Err(format!(
                        "image {:?}: images must come from the media folder, as media/<file>",
                        dest_url.as_ref()
                    ));
                }
            },
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let dest_url = match media_target(&dest_url, &mut out.media)? {
                    Some(url) => CowStr::from(url),
                    None => dest_url,
                };
                Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                })
            }
            other => other,
        };
        events.push(event);
    }
    out.html.reserve(markdown.len() * 3 / 2);
    html::push_html(&mut out.html, events.into_iter());
    out.text = out.text.trim().to_owned();
    out.first_paragraph = out.first_paragraph.trim().to_owned();
    Ok(out)
}

/// Shortens `text` to at most `max` characters, cutting at a word and adding "...".
pub fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let cut: String = text.chars().take(max).collect();
    let cut = match cut.rfind(' ') {
        Some(space) if space > 0 => &cut[..space],
        _ => cut.as_str(),
    };
    format!("{}...", cut.trim_end_matches([',', '.', ';', ':', ' ']))
}

/// Splits `YYYY-MM-DD-slug.md` into its date and slug.
fn parse_file_name(file: &str) -> Result<(Date, &str), ContentError> {
    let bad = || ContentError::BadFileName(file.to_owned());
    let stem = file.strip_suffix(".md").ok_or_else(bad)?;
    let (date, slug) = (
        stem.get(..10).ok_or_else(bad)?,
        stem.get(11..).ok_or_else(bad)?,
    );
    if stem.as_bytes().get(10) != Some(&b'-') {
        return Err(bad());
    }
    let date = Date::parse(date, format_description!("[year]-[month]-[day]")).map_err(|_| bad())?;
    if !is_valid_slug(slug) {
        return Err(ContentError::BadSlug(slug.to_owned()));
    }
    Ok((date, slug))
}

/// Parses one post. `file` is the file name, such as `2026-11-12-hello.md`.
pub fn parse_post(file: &str, text: &str, known: Known<'_>) -> Result<Post, ContentError> {
    let invalid = |message: String| ContentError::Invalid {
        file: file.to_owned(),
        message,
    };
    let (date, slug) = parse_file_name(file)?;
    let (front, body) =
        split_front_matter(text).ok_or_else(|| ContentError::NoFrontMatter(file.to_owned()))?;
    let front: PostFront = toml::from_str(front).map_err(|e| ContentError::BadFrontMatter {
        file: file.to_owned(),
        message: e.message().to_owned(),
    })?;
    let title = front.title.trim().to_owned();
    if title.is_empty() {
        return Err(invalid("the title is empty".into()));
    }
    if front.tags.len() > MAX_TAGS {
        return Err(invalid(format!("more than {MAX_TAGS} tags")));
    }
    for (i, tag) in front.tags.iter().enumerate() {
        if !is_valid_slug(tag) {
            return Err(invalid(format!(
                "tag {tag:?}: use lowercase letters, digits and single hyphens"
            )));
        }
        if front.tags[..i].contains(tag) {
            return Err(invalid(format!("tag {tag:?} is listed twice")));
        }
    }
    if let Some(project) = &front.project
        && !known.projects.contains(&project.as_str())
    {
        return Err(invalid(format!("project {project:?} has no project page")));
    }
    let cover = match (front.cover, front.cover_alt) {
        (None, None) => None,
        (Some(file), Some(alt)) if !alt.trim().is_empty() => {
            if !is_valid_media_name(&file) {
                return Err(invalid(format!(
                    "cover {file:?}: give a media file name such as kart.png"
                )));
            }
            Some(Cover {
                file,
                alt: alt.trim().to_owned(),
            })
        }
        (Some(_), _) => return Err(invalid("a cover needs cover_alt text".into())),
        (None, Some(_)) => return Err(invalid("cover_alt is set without a cover".into())),
    };
    let rendered = render_post(body).map_err(invalid)?;
    for name in rendered.media.iter().chain(cover.as_ref().map(|c| &c.file)) {
        if !known.media.contains(&name.as_str()) {
            return Err(invalid(format!(
                "media file {name:?} is not in content/devlog/media"
            )));
        }
    }
    let summary = match front.summary {
        Some(s) if !s.trim().is_empty() => s.trim().to_owned(),
        Some(_) => return Err(invalid("the summary is empty".into())),
        None => shorten(&rendered.first_paragraph, SUMMARY_CHARS),
    };
    Ok(Post {
        slug: slug.to_owned(),
        date,
        title,
        summary,
        tags: front.tags,
        project: front.project,
        draft: front.draft,
        cover,
        html: rendered.html,
        text: rendered.text,
        media: rendered.media,
    })
}

/// Parses every `.md` file in `files` (name, text), newest first. Drafts are dropped unless
/// `drafts` is true.
pub fn load_posts<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a str)>,
    known: Known<'_>,
    drafts: bool,
) -> Result<Vec<Post>, ContentError> {
    let mut posts: Vec<Post> = Vec::new();
    for (name, text) in files {
        if name.contains('/') || !name.ends_with(".md") {
            continue;
        }
        let post = parse_post(name, text, known)?;
        if posts.iter().any(|p| p.slug == post.slug) {
            return Err(ContentError::DuplicateSlug(post.slug));
        }
        posts.push(post);
    }
    posts.retain(|p| drafts || !p.draft);
    posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.slug.cmp(&b.slug)));
    Ok(posts)
}

/// Every tag used by `posts`, sorted, with how many posts carry it.
pub fn tag_counts(posts: &[Post]) -> Vec<(String, usize)> {
    let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for tag in posts.iter().flat_map(|p| &p.tags) {
        *counts.entry(tag).or_default() += 1;
    }
    counts.into_iter().map(|(t, n)| (t.to_owned(), n)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::date;

    const KNOWN: Known<'static> = Known {
        projects: &["nup", "nup-modeler"],
        media: &["kart.png", "shop.jpg"],
    };

    const POST: &str = "+++\ntitle = \"First post\"\ntags = [\"nup\", \"karts\"]\nproject = \"nup\"\ncover = \"kart.png\"\ncover_alt = \"A kart.\"\n+++\nThe first paragraph,\nover two lines.\n\n## Then\n\n![A shop](media/shop.jpg) and [the kart](media/kart.png).\n";

    fn parse(name: &str, text: &str) -> Result<Post, ContentError> {
        parse_post(name, text, KNOWN)
    }

    fn invalid(result: Result<Post, ContentError>) -> String {
        match result {
            Err(ContentError::Invalid { message, .. }) => message,
            other => panic!("expected an Invalid error, got {other:?}"),
        }
    }

    #[test]
    fn media_names() {
        for ok in ["kart.png", "a-b-1.jpg", "x.webp", "y.gif"] {
            assert!(is_valid_media_name(ok), "{ok}");
        }
        for bad in [
            "kart",
            "Kart.png",
            "kart.PNG",
            "kart.svg",
            "../kart.png",
            ".png",
            "a/b.png",
        ] {
            assert!(!is_valid_media_name(bad), "{bad}");
        }
    }

    #[test]
    fn parses_a_full_post() {
        let p = parse("2026-11-12-first-post.md", POST).unwrap();
        assert_eq!(p.slug, "first-post");
        assert_eq!(p.date, date!(2026 - 11 - 12));
        assert_eq!(p.date_iso(), "2026-11-12");
        assert_eq!(p.date_long(), "12 November 2026");
        assert_eq!(p.url(), "/devlog/first-post");
        assert_eq!(p.tags, ["nup", "karts"]);
        assert_eq!(p.project.as_deref(), Some("nup"));
        assert!(!p.draft);
        assert_eq!(
            p.cover.as_ref().map(Cover::url).as_deref(),
            Some("/devlog/media/kart.png")
        );
        assert_eq!(p.summary, "The first paragraph, over two lines.");
        assert!(
            p.html.contains("src=\"/devlog/media/shop.jpg\""),
            "{}",
            p.html
        );
        assert!(
            p.html.contains("href=\"/devlog/media/kart.png\""),
            "{}",
            p.html
        );
        assert_eq!(p.media, ["shop.jpg", "kart.png"]);
        assert!(p.text.contains("Then"), "{}", p.text);
        assert!(p.text.contains("A shop"), "{}", p.text);
    }

    #[test]
    fn summary_from_front_matter_wins_and_long_paragraphs_are_cut() {
        let p = parse(
            "2026-01-02-x.md",
            "+++\ntitle = \"X\"\nsummary = \" Short. \"\n+++\nBody.\n",
        )
        .unwrap();
        assert_eq!(p.summary, "Short.");
        let long = format!("+++\ntitle = \"X\"\n+++\n{}\n", "word ".repeat(100));
        let p = parse("2026-01-02-x.md", &long).unwrap();
        assert!(p.summary.ends_with("word..."), "{}", p.summary);
        assert!(p.summary.chars().count() <= SUMMARY_CHARS + 3);
    }

    #[test]
    fn shorten_cuts_at_words() {
        assert_eq!(shorten("short", 10), "short");
        assert_eq!(shorten("one two three", 9), "one two...");
        assert_eq!(shorten("one, two", 6), "one...");
        assert_eq!(shorten("abcdefgh", 4), "abcd...");
    }

    #[test]
    fn file_names() {
        let ok = "+++\ntitle = \"X\"\n+++\n";
        for bad in [
            "hello.md",
            "2026-11-12.md",
            "2026-13-01-x.md",
            "2026-02-30-x.md",
            "2026-11-12_x.md",
            "2026-11-12-x.txt",
        ] {
            assert_eq!(
                parse(bad, ok),
                Err(ContentError::BadFileName(bad.into())),
                "{bad}"
            );
        }
        assert_eq!(
            parse("2026-11-12-Bad.md", ok),
            Err(ContentError::BadSlug("Bad".into()))
        );
    }

    #[test]
    fn rejects_bad_front_matter() {
        let base = "2026-11-12-x.md";
        let with = |extra: &str| format!("+++\ntitle = \"X\"\n{extra}\n+++\nBody.\n");
        assert_eq!(
            invalid(parse(base, "+++\ntitle = \" \"\n+++\n")),
            "the title is empty"
        );
        assert!(invalid(parse(base, &with("tags = [\"Bad Tag\"]"))).contains("Bad Tag"));
        assert!(invalid(parse(base, &with("tags = [\"a\", \"a\"]"))).contains("twice"));
        let many = format!(
            "tags = [{}]",
            (0..=MAX_TAGS)
                .map(|i| format!("\"t{i}\""))
                .collect::<Vec<_>>()
                .join(",")
        );
        assert!(invalid(parse(base, &with(&many))).contains("tags"));
        assert!(invalid(parse(base, &with("project = \"other\""))).contains("no project page"));
        assert!(invalid(parse(base, &with("cover = \"kart.png\""))).contains("cover_alt"));
        assert!(
            invalid(parse(base, &with("cover = \"kart.png\"\ncover_alt = \"\"")))
                .contains("cover_alt")
        );
        assert!(invalid(parse(base, &with("cover_alt = \"A\""))).contains("without a cover"));
        assert!(
            invalid(parse(
                base,
                &with("cover = \"../x.png\"\ncover_alt = \"A\"")
            ))
            .contains("media file name")
        );
        assert!(
            invalid(parse(
                base,
                &with("cover = \"gone.png\"\ncover_alt = \"A\"")
            ))
            .contains("gone.png")
        );
        assert!(invalid(parse(base, &with("summary = \"\""))).contains("summary"));
        assert!(matches!(
            parse(base, &with("colour = \"red\"")),
            Err(ContentError::BadFrontMatter { .. })
        ));
    }

    #[test]
    fn images_must_be_local_media() {
        let base = "2026-11-12-x.md";
        let body = |b: &str| format!("+++\ntitle = \"X\"\n+++\n{b}\n");
        assert!(
            invalid(parse(base, &body("![x](https://example.org/a.png)"))).contains("media folder")
        );
        assert!(invalid(parse(base, &body("![x](media/Bad.png)"))).contains("media file names"));
        assert!(invalid(parse(base, &body("![x](media/missing.png)"))).contains("missing.png"));
        let p = parse(
            base,
            &body("[site](https://example.org) <b onclick=\"x\">hi</b>"),
        )
        .unwrap();
        assert!(
            p.html.contains("href=\"https://example.org\""),
            "{}",
            p.html
        );
        assert!(!p.html.contains("onclick"), "{}", p.html);
    }

    #[test]
    fn loads_newest_first_and_handles_drafts() {
        let draft = "+++\ntitle = \"D\"\ndraft = true\n+++\n";
        let plain = "+++\ntitle = \"P\"\n+++\n";
        let files = [
            ("2026-01-01-old.md", plain),
            ("2026-03-01-draft.md", draft),
            ("2026-02-01-b.md", plain),
            ("2026-02-01-a.md", plain),
            ("media", ""),
        ];
        let slugs = |posts: Vec<Post>| posts.into_iter().map(|p| p.slug).collect::<Vec<_>>();
        assert_eq!(
            slugs(load_posts(files, KNOWN, false).unwrap()),
            ["a", "b", "old"]
        );
        assert_eq!(
            slugs(load_posts(files, KNOWN, true).unwrap()),
            ["draft", "a", "b", "old"]
        );
        let dup = load_posts(
            [("2026-01-01-a.md", plain), ("2026-02-01-a.md", plain)],
            KNOWN,
            true,
        );
        assert_eq!(dup, Err(ContentError::DuplicateSlug("a".into())));
    }

    #[test]
    fn counts_tags() {
        let posts = load_posts(
            [
                (
                    "2026-01-01-a.md",
                    "+++\ntitle = \"A\"\ntags = [\"nup\", \"art\"]\n+++\n",
                ),
                (
                    "2026-01-02-b.md",
                    "+++\ntitle = \"B\"\ntags = [\"nup\"]\n+++\n",
                ),
            ],
            KNOWN,
            false,
        )
        .unwrap();
        assert_eq!(
            tag_counts(&posts),
            [("art".to_owned(), 1), ("nup".to_owned(), 2)]
        );
    }

    #[test]
    fn load_posts_ignores_html_and_subfolders() {
        let posts = load_posts(
            [
                ("2026-01-02-a.md", POST),
                ("2026-01-03-b.html", "not a post"),
                ("sub/2026-01-04-c.md", "not a post"),
            ],
            KNOWN,
            false,
        )
        .unwrap();
        assert_eq!(posts.len(), 1);
    }
}
