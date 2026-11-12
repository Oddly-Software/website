# Oddly Software website

The studio website for Oddly Software at https://oddly.oddsoul.net. It is one Rust program that serves the pages for Nup and its tools, the dev log with its feed and search, and the static files. It runs on any Debian machine behind Nginx Proxy Manager.

## Build, test and run

```sh
cargo build
cargo test --workspace
cargo clippy --workspace --all-targets
cargo run -p oddly_site -- serve          # http://127.0.0.1:8080
cargo run -p oddly_site -- check --config deploy/config.example.toml
```

Debug builds read templates, static files and content from the repository, so edits show on reload (templates need a rebuild), and show draft posts. Release builds carry everything inside the binary. `RUST_LOG=debug` gives more log detail.

The site keeps a SQLite database, `site.db`, in `data_dir` (`./data` by default, ignored by git). It holds the dev log search index, which is rebuilt from the Markdown files at every start; later milestones add accounts and the forum. Migrations are in `oddly/site/migrations/` and run at start.

## Layout

| Path | Contents |
|---|---|
| `oddly/site/` | `oddly_site`, binary `oddly-website`: configuration, routes, templates, static file serving, security headers, the database and search, the command line |
| `oddly/site/migrations/` | SQLite migrations, built into the binary |
| `oddly/content/` | `oddly_content`: Markdown with TOML front matter (raw HTML dropped), dev log posts, the Atom feed |
| `templates/` | Askama templates, checked at compile time |
| `static/site/` | The site's own CSS and JavaScript |
| `static/brand/` | Copies of the brand outputs. Never edit; see below |
| `content/nup/` | Nup's page (`index.md`, at `/nup`) and one page per tool (`modeler.md`, at `/nup/modeler`) |
| `content/about.md` | The about page at `/about`, linked from the footer |
| `content/devlog/` | One Markdown file per dev log post; images in `content/devlog/media/` |
| `deploy/` | systemd unit, install script, example configuration |
| `tools/sync_brand.py` | Copies the brand outputs in and writes `static/brand/MANIFEST.txt` |

## Brand files

The logo, fonts, colour tokens and shared components come from the brand repository, which this repository is cloned inside. To change them, change and rebuild them there, then:

```sh
python3 tools/sync_brand.py          # copy and rewrite the manifest
python3 tools/sync_brand.py --check  # report drift
```

`cargo test` fails when a copy differs from the manifest or from the brand repository's current output.

## Adding a page for a Nup tool

The site shows Nup, the game, at `/nup`; its tools are sub-pages. Add `content/nup/<slug>.md`, which is served at `/nup/<slug>` and listed on the homepage and the Nup page:

```text
+++
title = "Nup Modeler"
kind = "Tool"            # optional; shown as a tag
tagline = "One sentence for cards and the page lead."
status = "In development" # optional
order = 1                # optional; position among the tools
+++
Markdown body.
```

`content/nup/index.md` is Nup's own page and `content/about.md` the about page; both use the same fields.

## Writing a dev log post

Add `content/devlog/YYYY-MM-DD-slug.md`. The date and the address (`/devlog/slug`) come from the file name.

```text
+++
title = "Hello from Oddly Software"
summary = "One or two sentences for lists, the feed and link previews."   # optional
tags = ["studio", "nup"]          # optional; each tag gets /devlog/tag/<tag>
project = "nup"                   # optional; "nup" or a tool slug such as "modeler"; that page lists the post
cover = "railway-reserves-lap.png"                 # optional; a file in content/devlog/media/
cover_alt = "What the cover picture shows."        # required with a cover
draft = true                      # optional; hidden unless show_drafts is on
+++
Markdown body. Use ## for sections; the title is the page's only top heading.

![Alternative text](media/file-name.png)
```

Without a summary, the first paragraph is used. Images must be in `content/devlog/media/` (Git LFS), named as a slug with `.png`, `.jpg`, `.webp` or `.gif`; the Content Security Policy blocks images from other sites, so the build refuses them. Pictures are drawn with nearest-neighbour scaling, so game captures stay sharp at 640x360.

`cargo test` and `oddly-website check` load every post and fail on a bad file name, an unknown field, tag, project or media file, or a cover without alternative text. Drafts appear, marked, in debug builds and wherever `show_drafts = true`; they never appear in the feed and their pages ask search engines not to index them. Remove `draft = true` and commit to publish.

The dev log has a list (`/devlog`, ten posts a page), one page per post, tag pages, an Atom feed (`/devlog/feed.xml`) and search (`/search`, SQLite FTS5: every word must match, each as a prefix; titles rank above summaries, tags and body text).

## Deploy

On the server, from a checkout (Git LFS installed):

```sh
cargo build --release
sudo deploy/install.sh
```

The script creates the `oddly-website` user, `/etc/oddly-website/config.toml` (from `deploy/config.example.toml`, kept on later runs; it sets `data_dir` and keeps `show_drafts` off), an empty `secrets.env` (mode 0600) and `/var/lib/oddly-website`, installs the binary and the sandboxed systemd unit, and restarts the service. Logs go to the journal: `journalctl -u oddly-website`.

In Nginx Proxy Manager, add a proxy host for `oddly.oddsoul.net` that forwards to the machine's address and the `listen` port, scheme `http`, with an SSL certificate and "Force SSL". `/healthz` answers only requests from the machine itself.

## Security

Every response carries a Content Security Policy that allows scripts, styles, fonts and media from the site only, with no inline code; the tests check that pages contain none. Markdown content has raw HTML removed. Static files are served from an embedded list only, so no path reaches the file system.
