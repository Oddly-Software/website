# Oddly Software website

The studio website for Oddly Software at https://oddly.oddsoul.net. It is one Rust program that turns the Markdown content and templates into plain files (pages for Oddly llama and Nup, the dev log with its feed, and a search that runs in the browser). Those files are published with GitHub Pages; there is no server, database or account system. Community talk happens on the Oddly Software Discord server.

## Build, test, preview and export

```sh
cargo build
cargo test --workspace
cargo clippy --workspace --all-targets
cargo run -p oddly_site -- serve                  # live preview at http://127.0.0.1:8080
cargo run --release -p oddly_site -- export --out dist   # the files GitHub Pages serves
```

`export` renders every page with the same code the preview uses, writes the feed, the search index, the icons, `404.html`, `robots.txt`, `sitemap.xml` and `CNAME`, and then fails if any local link, image, script, stylesheet or font in the output points at a file that was not written. Draft posts are never exported. To look at the result as Pages will serve it, run `python3 -m http.server --directory dist` and open the address it prints. (`serve` shows search at `/search`; Pages and that static server use `/search/`.)

Debug builds read templates, static files and content from the repository, so edits show on reload in the preview (templates need a rebuild), and show draft posts. Release builds carry everything inside the binary. `RUST_LOG=debug` gives more log detail.

Search reads `/search-index.json` in the visitor's browser: every word must match, each as the start of a word; titles rank above summaries, tags and body text.

## Layout

| Path | Contents |
|---|---|
| `oddly/site/` | `oddly_site`, binary `oddly-website`: configuration, routes, templates, static file serving, the export, the command line |
| `oddly/content/` | `oddly_content`: Markdown with TOML front matter (raw HTML dropped), dev log posts, the Atom feed |
| `templates/` | Askama templates, checked at compile time |
| `static/site/` | The site's own CSS and JavaScript |
| `static/brand/` | Copies of the brand outputs. Never edit; see below |
| `content/llama/`, `content/nup/` | The project sections: a main page (`index.md`) and sub-pages; see "Project sections" |
| `content/about.md` | The about page at `/about`, linked from the footer |
| `content/devlog/` | One Markdown file per dev log post; images in `content/devlog/media/` |
| `.github/workflows/pages.yml` | Tests, exports and publishes the site to GitHub Pages on every push to `main` |
| `tools/sync_brand.py` | Copies the brand outputs in and writes `static/brand/MANIFEST.txt` |
| `tools/benchmarks.json`, `tools/build_benchmarks.py` | The Oddly llama benchmark figures, and the script that writes the Benchmarks page and its charts from them; see "Benchmarks" |

## Benchmarks

`content/llama/benchmarks.md` and `static/site/benchmarks/` are written by a script; do not edit them by hand. Change the figures in `tools/benchmarks.json` (copied from the Oddly llama records, each with its source), then:

```sh
python3 tools/build_benchmarks.py --models /path/to/models   # or set ODDLY_MODELS_DIR
```

The models folder is only read: a model whose file is still there is marked Active, otherwise Archived, and its results stay on the page. The picture comes from `design/benchmarks-logo/`.

## Brand files

The logo, fonts, colour tokens and shared components come from the brand repository, which this repository is cloned inside. To change them, change and rebuild them there, then:

```sh
python3 tools/sync_brand.py          # copy and rewrite the manifest
python3 tools/sync_brand.py --check  # report drift
```

`cargo test` fails when a copy differs from the manifest or from the brand repository's current output.

## Project sections

The site has one section per project, listed in `SECTIONS` in `oddly/site/src/lib.rs` in the order shown: `content/llama/` (Oddly llama, at `/llama`) and `content/nup/` (Nup, at `/nup`). A section's `index.md` is its main page; every other `.md` file in the folder is a sub-page at `/<section>/<slug>`, listed as a card on the main page:

```text
+++
title = "Inkling 2 Mini"
kind = "Model"             # optional; shown as a tag
tagline = "One sentence for cards and the page lead."
status = "Optimised"       # optional
order = 1                  # optional; position among the section's pages
+++
Markdown body.
```

A sub-page can have child pages one level down: `content/llama/benchmarks/some-model.md` is served at `/llama/benchmarks/some-model`, needs a sub-page of the same name (`benchmarks.md`), and is listed in the sidebar under it while you are on that sub-page or one of its children. Children are not cards on the main page, and folders nest no deeper. A page file may be `.html` instead of `.md`, with the same front matter: its body is inserted exactly as written, with nothing dropped. Only `tools/build_benchmarks.py` writes these files, and it escapes any model text itself; `.html` bodies are trusted, so they must not hold inline `style` attributes or inline scripts, which the Content Security Policy blocks. A slug may not be used by both a `.md` and an `.html` file.

Slugs are unique across all sections, so a dev log post's `project` can name any page. `content/about.md` is the about page; it uses the same fields. Table columns cannot be aligned with `:` in Markdown, because that writes an inline style the Content Security Policy blocks.

## Writing a dev log post

Add `content/devlog/YYYY-MM-DD-slug.md`. The date and the address (`/devlog/slug`) come from the file name.

```text
+++
title = "Hello from Oddly Software"
summary = "One or two sentences for lists, the feed and link previews."   # optional
tags = ["studio", "llama"]          # optional; each tag gets /devlog/tag/<tag>
project = "llama"                 # optional; any project page slug, such as "llama" or "inkling"; that page lists the post
cover = "inkling-chart.png"                 # optional; a file in content/devlog/media/
cover_alt = "What the cover picture shows."        # required with a cover
draft = true                      # optional; hidden unless show_drafts is on
+++
Markdown body. Use ## for sections; the title is the page's only top heading.

![Alternative text](media/file-name.png)
```

Without a summary, the first paragraph is used. Images must be in `content/devlog/media/` (Git LFS), named as a slug with `.png`, `.jpg`, `.webp` or `.gif`; the Content Security Policy blocks images from other sites, so the build refuses them. Pictures are drawn with nearest-neighbour scaling, so game captures stay sharp at 640x360.

`cargo test` and `oddly-website check` load every post and fail on a bad file name, an unknown field, tag, project or media file, or a cover without alternative text. Drafts appear, marked, in debug builds and wherever `show_drafts = true`; they never appear in the feed and their pages ask search engines not to index them. Remove `draft = true` and commit to publish.

The dev log has a list (`/devlog`, ten posts a page, then `/devlog/page/2` and so on), one page per post, tag pages, an Atom feed (`/devlog/feed.xml`) and search (`/search`).

## Publish

Pushing to `main` runs `.github/workflows/pages.yml`, which tests, exports and deploys. One-time setup in the repository's settings: Pages, source "GitHub Actions", custom domain `oddly.oddsoul.net`, then "Enforce HTTPS" once the certificate is ready. DNS: a CNAME record for `oddly` pointing at `oddly-software.github.io`.

## Security

GitHub Pages sends no custom headers, so every page carries its Content Security Policy in a `<meta>` element: scripts, styles, fonts and media from the site only, with no inline code; the tests check that pages contain none. Markdown content has raw HTML removed. Search results are built with `textContent`, never as HTML.
