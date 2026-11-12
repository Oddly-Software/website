//! The SQLite database: migrations and dev log search. Later milestones add accounts and the
//! forum here.

use std::fmt;
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

use oddly_content::devlog::Post;
use oddly_content::feed::escape_xml;
use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

/// Most words a search query may use; the rest are ignored.
pub const MAX_QUERY_WORDS: usize = 8;
/// Longest word kept from a search query, in characters.
const MAX_WORD_CHARS: usize = 40;
/// Snippet markers: control characters never present in rendered text, swapped for `<mark>`
/// after the snippet is escaped.
const MARK_START: char = '\u{2}';
const MARK_END: char = '\u{3}';

/// A database failure, with the underlying message.
#[derive(Debug)]
pub struct DbError(String);

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "database: {}", self.0)
    }
}

impl std::error::Error for DbError {}

impl From<sqlx::Error> for DbError {
    fn from(e: sqlx::Error) -> Self {
        Self(e.to_string())
    }
}

impl From<sqlx::migrate::MigrateError> for DbError {
    fn from(e: sqlx::migrate::MigrateError) -> Self {
        Self(e.to_string())
    }
}

/// One search result: the post's slug and a short HTML excerpt with the matches marked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub slug: String,
    pub snippet_html: String,
}

/// The site's database.
#[derive(Debug, Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    /// Opens (creating when missing) the database file at `path` and applies migrations.
    pub async fn open(path: &Path) -> Result<Self, DbError> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(8)
            .connect_with(options)
            .await?;
        Self::migrated(pool).await
    }

    /// A private database in memory, for tests. One connection that never closes, because each
    /// in-memory connection is a separate database.
    pub async fn open_in_memory() -> Result<Self, DbError> {
        let options = SqliteConnectOptions::from_str("sqlite::memory:")?.foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .min_connections(1)
            .idle_timeout(None)
            .max_lifetime(None)
            .connect_with(options)
            .await?;
        Self::migrated(pool).await
    }

    async fn migrated(pool: SqlitePool) -> Result<Self, DbError> {
        MIGRATOR.run(&pool).await?;
        Ok(Self { pool })
    }

    /// Replaces the dev log search index with `posts`.
    pub async fn index_devlog(&self, posts: &[Post]) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM devlog_fts")
            .execute(&mut *tx)
            .await?;
        for post in posts {
            sqlx::query(
                "INSERT INTO devlog_fts (slug, title, summary, tags, body) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&post.slug)
            .bind(&post.title)
            .bind(&post.summary)
            .bind(post.tags.join(" "))
            .bind(&post.text)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Searches the dev log, best match first. An input with no words finds nothing.
    pub async fn search_devlog(&self, input: &str, limit: u32) -> Result<Vec<Hit>, DbError> {
        let Some(query) = fts_query(input) else {
            return Ok(Vec::new());
        };
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT slug, snippet(devlog_fts, -1, char(2), char(3), '...', 24) \
             FROM devlog_fts WHERE devlog_fts MATCH ? \
             ORDER BY bm25(devlog_fts, 0.0, 10.0, 5.0, 3.0, 1.0) LIMIT ?",
        )
        .bind(query)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(slug, snippet)| Hit {
                slug,
                snippet_html: mark_snippet(&snippet),
            })
            .collect())
    }
}

/// Turns what a visitor typed into an FTS5 query: every word must match, each as a prefix.
/// Only letters and digits survive, so no FTS5 syntax can be injected.
pub fn fts_query(input: &str) -> Option<String> {
    let words: Vec<String> = input
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(MAX_QUERY_WORDS)
        .map(|w| {
            format!(
                "\"{}\"*",
                w.chars().take(MAX_WORD_CHARS).collect::<String>()
            )
        })
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
}

/// Escapes a snippet for HTML, then turns the match markers into `<mark>` elements.
fn mark_snippet(snippet: &str) -> String {
    let clean: String = snippet
        .chars()
        .filter(|c| !c.is_control() || matches!(*c, MARK_START | MARK_END))
        .collect();
    escape_xml(&clean)
        .replace(MARK_START, "<mark>")
        .replace(MARK_END, "</mark>")
}

#[cfg(test)]
mod tests {
    use super::*;
    use oddly_content::devlog::{Known, parse_post};

    fn post(name: &str, text: &str) -> Post {
        parse_post(name, text, Known::default()).unwrap()
    }

    #[test]
    fn queries_keep_only_words() {
        assert_eq!(fts_query(""), None);
        assert_eq!(fts_query(" \"*()-: "), None);
        assert_eq!(fts_query("kart"), Some("\"kart\"*".into()));
        assert_eq!(
            fts_query("cycle-kart \"OR\" NEAR(x)"),
            Some("\"cycle\"* \"kart\"* \"OR\"* \"NEAR\"* \"x\"*".into())
        );
        let many = "a ".repeat(20);
        assert_eq!(
            fts_query(&many).unwrap().matches('*').count(),
            MAX_QUERY_WORDS
        );
        let long = "x".repeat(100);
        assert_eq!(fts_query(&long).unwrap().len(), MAX_WORD_CHARS + 3);
    }

    #[test]
    fn snippets_are_escaped_then_marked() {
        assert_eq!(
            mark_snippet("a <b> \u{2}kart\u{3} & \u{7}"),
            "a &lt;b&gt; <mark>kart</mark> &amp; "
        );
    }

    #[tokio::test]
    async fn indexes_and_searches() {
        let db = Database::open_in_memory().await.unwrap();
        let karts = post(
            "2026-11-01-karts.md",
            "+++\ntitle = \"Building karts\"\ntags = [\"nup\"]\n+++\nChains, belts and gearboxes, where a < b.\n",
        );
        let art = post(
            "2026-11-02-art.md",
            "+++\ntitle = \"Trees\"\n+++\nJarrah and marri trees, with a kart parked under them.\n",
        );
        db.index_devlog(&[karts, art]).await.unwrap();
        let hits = db.search_devlog("kart", 10).await.unwrap();
        assert_eq!(
            hits.iter().map(|h| h.slug.as_str()).collect::<Vec<_>>(),
            ["karts", "art"],
            "a title match ranks above a body match"
        );
        let hits = db.search_devlog("gearbox", 10).await.unwrap();
        assert_eq!(hits.len(), 1);
        assert!(
            hits[0].snippet_html.contains("<mark>gearboxes</mark>"),
            "{:?}",
            hits[0]
        );
        assert!(hits[0].snippet_html.contains("&lt;"), "{:?}", hits[0]);
        assert_eq!(
            db.search_devlog("tree kart", 10).await.unwrap().len(),
            1,
            "every word must match"
        );
        assert!(db.search_devlog("nothing", 10).await.unwrap().is_empty());
        assert!(db.search_devlog("\"", 10).await.unwrap().is_empty());
        assert_eq!(db.search_devlog("kart", 1).await.unwrap().len(), 1);
        db.index_devlog(&[]).await.unwrap();
        assert!(
            db.search_devlog("kart", 10).await.unwrap().is_empty(),
            "reindexing replaces rows"
        );
    }

    #[tokio::test]
    async fn opens_a_file_and_reopens_it() {
        let dir = std::env::temp_dir().join(format!("oddly-db-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("site.db");
        Database::open(&path).await.unwrap();
        let db = Database::open(&path).await.unwrap();
        assert!(db.search_devlog("x", 1).await.unwrap().is_empty());
        drop(db);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
