//! The Oddly Software website: one program that renders the project pages (Oddly llama and Nup), the dev log and the
//! static files, either to serve them locally or to export them as plain files for GitHub Pages.

pub mod app;
pub mod assets;
pub mod config;
pub mod export;

use std::fmt;

use oddly_content::devlog::{self, Known, Post};
use oddly_content::{ContentError, Project, Section};

pub use config::Config;

/// The project sections, in the order the site shows them. Each is a content folder and an
/// address: `content/llama/` is served at `/llama`.
pub const SECTIONS: &[&str] = &["llama", "nup"];

/// The about page's content file, served at `/about`.
pub const ABOUT_FILE: &str = "about.md";

/// The Markdown content, loaded and checked.
#[derive(Debug)]
pub struct Content {
    /// The project sections, in [`SECTIONS`] order.
    pub sections: Vec<Section>,
    /// About the studio and its brand kit; linked from the footer.
    pub about: Project,
    /// Newest first. Drafts are present only when the configuration shows them.
    pub posts: Vec<Post>,
}

impl Content {
    /// Loads the built-in content and checks every reference between files.
    pub fn load(config: &Config) -> Result<Self, LoadError> {
        let mut sections = Vec::new();
        for name in SECTIONS {
            let files = assets::content_files(name).map_err(LoadError::File)?;
            let section = oddly_content::load_section(
                name,
                files.iter().map(|(n, t)| (n.as_str(), t.as_str())),
            )
            .map_err(LoadError::Content)?;
            sections.push(section);
        }
        let text = assets::content_file(ABOUT_FILE).map_err(LoadError::File)?;
        let about = oddly_content::parse_page(ABOUT_FILE, "about", "/about", &text)
            .map_err(LoadError::Content)?;
        let project_slugs: Vec<&str> = sections
            .iter()
            .flat_map(Section::all)
            .map(|p| p.slug.as_str())
            .collect();
        if let Some(slug) = project_slugs
            .iter()
            .enumerate()
            .find(|(i, s)| project_slugs[..*i].contains(s))
            .map(|(_, s)| s)
        {
            return Err(LoadError::Content(ContentError::DuplicateSlug(
                (*slug).to_owned(),
            )));
        }
        let media = assets::media_names();
        let media: Vec<&str> = media.iter().map(String::as_str).collect();
        let known = Known {
            projects: &project_slugs,
            media: &media,
        };
        let files = assets::content_files("devlog").map_err(LoadError::File)?;
        let posts = devlog::load_posts(
            files.iter().map(|(n, t)| (n.as_str(), t.as_str())),
            known,
            config.show_drafts,
        )
        .map_err(LoadError::Content)?;
        Ok(Self {
            sections,
            about,
            posts,
        })
    }
}

/// Everything a running site serves.
#[derive(Debug)]
pub struct Site {
    pub config: Config,
    pub sections: Vec<Section>,
    pub about: Project,
    /// Newest first.
    pub posts: Vec<Post>,
    /// Tags in use, sorted, with their post counts.
    pub tags: Vec<(String, usize)>,
    /// The Atom feed, built once at start. Drafts never appear in it.
    pub feed: String,
}

/// Why the site could not load.
#[derive(Debug)]
pub enum LoadError {
    Content(ContentError),
    File(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Content(e) => write!(f, "content: {e}"),
            Self::File(message) => write!(f, "content: {message}"),
        }
    }
}

impl std::error::Error for LoadError {}

impl Site {
    /// Loads and checks the content and builds the feed.
    pub fn load(config: Config) -> Result<Self, LoadError> {
        let Content {
            sections,
            about,
            posts,
        } = Content::load(&config)?;
        let published: Vec<&Post> = posts.iter().filter(|p| !p.draft).collect();
        let feed = oddly_content::feed::atom(&config.site_url, &published);
        let tags = devlog::tag_counts(&posts);
        Ok(Self {
            config,
            sections,
            about,
            posts,
            tags,
            feed,
        })
    }

    /// The project page that a dev log post names, in any section.
    pub fn project(&self, slug: &str) -> Option<&Project> {
        self.sections.iter().find_map(|s| s.find(slug))
    }

    /// The section served at `/{name}`.
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.main.slug == name)
    }
}
