//! The Oddly Software website: one program that serves the pages, static files and (in later
//! milestones) the forum and the Discord bridge.

pub mod app;
pub mod assets;
pub mod config;

use std::fmt;

use oddly_content::{ContentError, Project};

pub use config::Config;

/// Everything a running site serves from memory.
#[derive(Debug)]
pub struct Site {
    pub config: Config,
    pub projects: Vec<Project>,
}

/// Why the site could not start.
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
    /// Loads the built-in content and checks it.
    pub fn load(config: Config) -> Result<Self, LoadError> {
        let files = assets::content_files("projects").map_err(LoadError::File)?;
        let projects =
            oddly_content::load_projects(files.iter().map(|(n, t)| (n.as_str(), t.as_str())))
                .map_err(LoadError::Content)?;
        Ok(Self { config, projects })
    }
}
