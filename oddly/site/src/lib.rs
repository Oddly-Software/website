//! The Oddly Software website: one program that serves the pages, the dev log, static files and
//! (in later milestones) the forum and the Discord bridge.

pub mod app;
pub mod assets;
pub mod config;
pub mod db;

use std::fmt;

use oddly_content::devlog::{self, Known, Post};
use oddly_content::{ContentError, Project};

pub use config::Config;
pub use db::{Database, DbError};

/// File name of the database inside the data folder.
pub const DATABASE_FILE: &str = "site.db";

/// The Markdown content, loaded and checked.
#[derive(Debug)]
pub struct Content {
    pub projects: Vec<Project>,
    /// Newest first. Drafts are present only when the configuration shows them.
    pub posts: Vec<Post>,
}

impl Content {
    /// Loads the built-in content and checks every reference between files.
    pub fn load(config: &Config) -> Result<Self, LoadError> {
        let files = assets::content_files("projects").map_err(LoadError::File)?;
        let projects =
            oddly_content::load_projects(files.iter().map(|(n, t)| (n.as_str(), t.as_str())))
                .map_err(LoadError::Content)?;
        let project_slugs: Vec<&str> = projects.iter().map(|p| p.slug.as_str()).collect();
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
        Ok(Self { projects, posts })
    }
}

/// Everything a running site serves.
#[derive(Debug)]
pub struct Site {
    pub config: Config,
    pub projects: Vec<Project>,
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
        let Content { projects, posts } = Content::load(&config)?;
        db.index_devlog(&posts).await?;
        let published: Vec<&Post> = posts.iter().filter(|p| !p.draft).collect();
        let feed = oddly_content::feed::atom(&config.site_url, &published);
        let tags = devlog::tag_counts(&posts);
        Ok(Self {
            config,
            projects,
            posts,
            tags,
            feed,
            db,
        })
    }

    /// The project with this slug.
    pub fn project(&self, slug: &str) -> Option<&Project> {
        self.projects.iter().find(|p| p.slug == slug)
    }
}
