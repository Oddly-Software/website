# Oddly Software website

The studio website for Oddly Software at https://oddly.oddsoul.net. It is one Rust program that serves the pages, the static files and, in later milestones, the dev log, the forum and the Discord bridge. It runs on any Debian machine behind Nginx Proxy Manager.

## Build, test and run

```sh
cargo build
cargo test --workspace
cargo clippy --workspace --all-targets
cargo run -p oddly_site -- serve          # http://127.0.0.1:8080
cargo run -p oddly_site -- check --config deploy/config.example.toml
```

Debug builds read templates, static files and content from the repository, so edits show on reload (templates need a rebuild). Release builds carry everything inside the binary. `RUST_LOG=debug` gives more log detail.

## Layout

| Path | Contents |
|---|---|
| `oddly/site/` | `oddly_site`, binary `oddly-website`: configuration, routes, templates, static file serving, security headers, the command line |
| `oddly/content/` | `oddly_content`: Markdown with TOML front matter, rendered with raw HTML dropped |
| `templates/` | Askama templates, checked at compile time |
| `static/site/` | The site's own CSS and JavaScript |
| `static/brand/` | Copies of the brand outputs. Never edit; see below |
| `content/projects/` | One Markdown file per project page |
| `deploy/` | systemd unit, install script, example configuration |
| `tools/sync_brand.py` | Copies the brand outputs in and writes `static/brand/MANIFEST.txt` |

## Brand files

The logo, fonts, colour tokens and shared components come from the brand repository, which this repository is cloned inside. To change them, change and rebuild them there, then:

```sh
python3 tools/sync_brand.py          # copy and rewrite the manifest
python3 tools/sync_brand.py --check  # report drift
```

`cargo test` fails when a copy differs from the manifest or from the brand repository's current output.

## Adding a project page

Add `content/projects/<slug>.md`:

```text
+++
title = "Nup"
kind = "Game"            # shown as a tag: Game, Tool, Brand
tagline = "One sentence for cards and the page lead."
status = "In development"
order = 1                # position in lists
+++
Markdown body.
```

## Deploy

On the server, from a checkout (Git LFS installed):

```sh
cargo build --release
sudo deploy/install.sh
```

The script creates the `oddly-website` user, `/etc/oddly-website/config.toml` (from `deploy/config.example.toml`, kept on later runs), an empty `secrets.env` (mode 0600) and `/var/lib/oddly-website`, installs the binary and the sandboxed systemd unit, and restarts the service. Logs go to the journal: `journalctl -u oddly-website`.

In Nginx Proxy Manager, add a proxy host for `oddly.oddsoul.net` that forwards to the machine's address and the `listen` port, scheme `http`, with an SSL certificate and "Force SSL". `/healthz` answers only requests from the machine itself.

## Security

Every response carries a Content Security Policy that allows scripts, styles, fonts and media from the site only, with no inline code; the tests check that pages contain none. Markdown content has raw HTML removed. Static files are served from an embedded list only, so no path reaches the file system.
