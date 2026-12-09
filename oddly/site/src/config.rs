//! Settings, read from an optional TOML file. The published site is exported as plain files
//! (see `export`), so only the address for local previews and the public address matter.

use std::fmt;
use std::net::SocketAddr;
use std::path::Path;

use serde::Deserialize;

/// Settings for one site.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Address and port the local preview listens on.
    #[serde(default = "default_listen")]
    pub listen: SocketAddr,
    /// The public address, without a trailing slash, for canonical links and feeds.
    #[serde(default = "default_site_url")]
    pub site_url: String,
    /// Shows dev log posts marked `draft = true`. On by default in debug builds only.
    #[serde(default = "default_show_drafts")]
    pub show_drafts: bool,
}

fn default_listen() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], 8080))
}

fn default_site_url() -> String {
    "https://oddly.oddsoul.net".to_owned()
}

fn default_show_drafts() -> bool {
    cfg!(debug_assertions)
}

impl Default for Config {
    fn default() -> Self {
        Self {
            listen: default_listen(),
            site_url: default_site_url(),
            show_drafts: default_show_drafts(),
        }
    }
}

/// Why the configuration could not be used.
#[derive(Debug)]
pub enum ConfigError {
    Read {
        path: String,
        source: std::io::Error,
    },
    Parse {
        path: String,
        message: String,
    },
    Invalid(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "cannot read {path}: {source}"),
            Self::Parse { path, message } => write!(f, "{path}: {message}"),
            Self::Invalid(message) => write!(f, "invalid configuration: {message}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Parses and checks a configuration file's text. `path` is only used in messages.
    pub fn parse(path: &str, text: &str) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(text).map_err(|e| ConfigError::Parse {
            path: path.to_owned(),
            message: e.message().to_owned(),
        })?;
        config.validate()?;
        Ok(config)
    }

    /// Reads and checks a configuration file.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let shown = path.display().to_string();
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: shown.clone(),
            source,
        })?;
        Self::parse(&shown, &text)
    }

    fn validate(&self) -> Result<(), ConfigError> {
        let url = &self.site_url;
        let host = url
            .strip_prefix("https://")
            .or_else(|| url.strip_prefix("http://"))
            .ok_or_else(|| {
                ConfigError::Invalid("site_url must start with https:// or http://".into())
            })?;
        if host.is_empty()
            || url.ends_with('/')
            || host.contains(['/', '?', '#', ' ', '"', '<', '>'])
        {
            return Err(ConfigError::Invalid(
                "site_url must be a bare origin such as https://example.org, with no path or trailing slash".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_apply_to_an_empty_file() {
        assert_eq!(Config::parse("c", "").unwrap(), Config::default());
    }

    #[test]
    fn reads_values() {
        let c = Config::parse(
            "c",
            "listen = \"0.0.0.0:9000\"\nsite_url = \"https://example.org\"\nshow_drafts = true\n",
        )
        .unwrap();
        assert!(c.show_drafts);
        assert_eq!(c.listen, SocketAddr::from(([0, 0, 0, 0], 9000)));
        assert_eq!(c.site_url, "https://example.org");
    }

    #[test]
    fn rejects_bad_values() {
        assert!(matches!(
            Config::parse("c", "lisen = \"x\""),
            Err(ConfigError::Parse { .. })
        ));
        assert!(matches!(
            Config::parse("c", "listen = \"nope\""),
            Err(ConfigError::Parse { .. })
        ));
        for url in [
            "example.org",
            "https://example.org/",
            "https://",
            "https://a.org/path",
            "ftp://a.org",
        ] {
            let text = format!("site_url = \"{url}\"");
            assert!(
                matches!(Config::parse("c", &text), Err(ConfigError::Invalid(_))),
                "{url}"
            );
        }
    }
}
