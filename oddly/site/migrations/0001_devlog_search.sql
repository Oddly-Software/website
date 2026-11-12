-- Full-text index of the dev log. The site rebuilds its rows from the Markdown files at every
-- start, so this table never holds anything that is not also in git.
CREATE VIRTUAL TABLE devlog_fts USING fts5(
    slug UNINDEXED,
    title,
    summary,
    tags,
    body,
    tokenize = 'porter unicode61 remove_diacritics 2'
);
