//! The Oddly Software website: one program that serves the Nup pages, the dev log and the
//! static files.

pub mod app;
pub mod assets;
pub mod config;
pub mod db;

use std::fmt;

use oddly_content::devlog::{self, Known, Post};
use oddly_content::{ContentError, Project, Section};

pub use config::Config;
pub use db::{Database, DbError};

/// File name of the database inside the data folder.
pub const DATABASE_FILE: &str = "site.db";

/// The content folder of the Nup section, which is also its address: `/nup`.
pub const NUP_SECTION: &str = "nup";

/// The about page's content file, served at `/about`.
pub const ABOUT_FILE: &str = "about.md";

/// The Markdown content, loaded and checked.
#[derive(Debug)]
pub struct Content {
    /// Nup, the game, with its tools as sub-pages.
    pub nup: Section,
    /// About the studio and its brand kit; linked from the footer.
    pub about: Project,
    /// Newest first. Drafts are present only when the configuration shows them.
    pub posts: Vec<Post>,
}

impl Content {
    /// Loads the built-in content and checks every reference between files.
    pub fn load(config: &Config) -> Result<Self, LoadError> {
        let files = assets::content_files(NUP_SECTION).map_err(LoadError::File)?;
        let nup = oddly_content::load_section(
            NUP_SECTION,
            files.iter().map(|(n, t)| (n.as_str(), t.as_str())),
        )
        .map_err(LoadError::Content)?;
        let text = assets::content_file(ABOUT_FILE).map_err(LoadError::File)?;
        let about = oddly_content::parse_page(ABOUT_FILE, "about", "/about", &text)
            .map_err(LoadError::Content)?;
        let project_slugs: Vec<&str> = nup.all().map(|p| p.slug.as_str()).collect();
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
        Ok(Self { nup, about, posts })
    }
}

/// Everything a running site serves.
#[derive(Debug)]
pub struct Site {
    pub config: Config,
    pub nup: Section,
    pub about: Project,
    /// Newest first.
    pub posts: Vec<Post>,
    /// Tags in use, sorted, with their post counts.
    pub tags: Vec<(String, usize)>,
    /// The Atom feed, built once at start. Drafts never appear in it.
    pub feed: String,
    pub db: Database,
}

/// Why the site could not start.
#[derive(Debug)]
pub enum LoadError {
    Content(ContentError),
    File(String),
    Database(DbError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Content(e) => write!(f, "content: {e}"),
            Self::File(message) => write!(f, "content: {message}"),
            Self::Database(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for LoadError {}

impl From<DbError> for LoadError {
    fn from(e: DbError) -> Self {
        Self::Database(e)
    }
}

impl Site {
    /// Loads the content, opens the database in the data folder and indexes the dev log.
    pub async fn open(config: Config) -> Result<Self, LoadError> {
        let dir = &config.data_dir;
        std::fs::create_dir_all(dir)
            .map_err(|e| LoadError::File(format!("cannot create {}: {e}", dir.display())))?;
        let db = Database::open(&dir.join(DATABASE_FILE)).await?;
        Self::with_database(config, db).await
    }

    /// Like [`Site::open`], with a database in memory. For tests.
    pub async fn open_in_memory(config: Config) -> Result<Self, LoadError> {
        let db = Database::open_in_memory().await?;
        Self::with_database(config, db).await
    }

    async fn with_database(config: Config, db: Database) -> Result<Self, LoadError> {
        let Content { nup, about, posts } = Content::load(&config)?;
        db.index_devlog(&posts).await?;
        let published: Vec<&Post> = posts.iter().filter(|p| !p.draft).collect();
        let feed = oddly_content::feed::atom(&config.site_url, &published);
        let tags = devlog::tag_counts(&posts);
        Ok(Self {
            config,
            nup,
            about,
            posts,
            tags,
            feed,
            db,
        })
    }

    /// The Nup page (the game or one of its tools) that a dev log post names.
    pub fn project(&self, slug: &str) -> Option<&Project> {
        self.nup.find(slug)
    }
}
