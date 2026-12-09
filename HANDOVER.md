# Website handover

Last updated 9 December 2026. Read this first, then `README.md`.

## Where things stand

The site at `oddly.oddsoul.net` is built but not published. The work is committed on branch `redesign-2026-12` and not pushed anywhere.

- **Hosting:** GitHub Pages under the GitHub organisation `Oddly-Software` (owner decision, 9 December 2026). There is no server: `oddly-website export --out dist` writes plain files, and `.github/workflows/pages.yml` tests, exports and deploys on every push to `main`. Accounts and the forum were dropped; community talk moves to a Discord server (owner decision, 9 December 2026). The old systemd, Nginx and SQLite parts are removed.
- **Content (owner decisions, 9 December 2026):**
  - An Oddly llama section (`content/llama/`): a main page, Inkling 2 Mini, Mellum 2.1 and What's next. It is written fresh from the llama repo's records (`research-handover/docs/MODEL-SUPPORT-MATRIX.md`, `INKLING-ACCEPTANCE.md`, `PROJECT-HANDOVER.md`). The older research site in `research-handover/oddly-llama-site-v3/` stays unpublished.
  - Nup (`content/nup/index.md`): the game only, rewritten to the direction of 26 November 2026 (full-size cars, free roam; from `Nup-rust/Nup-Docs/Nup game concept.md`). The name is subject to change. The Nup Modeler and Nup Soundar pages are removed, and the kart picture is deleted.
  - The only dev log post, "Hello from Oddly Software", is rewritten and still a draft, so the public dev log says "No posts yet".
- **Design:** the December redesign is applied. It uses mock-up 13's layout with the round 6 PS1 panels: cut-corner see-through panels, banded italic Archivo headings, tabs, Lexend text and JetBrains Mono for dates. The Oddly Software logo sting sits in the hero. The fonts are stored in `static/site/fonts/` because the security policy blocks outside fonts. They came from Google Fonts and are free under the SIL Open Font License.
- **Palettes:** a footer switch offers the owner's 20-palette shortlist plus P08, with dark and light. The visitor's choice is remembered. The default is **P08** "Mix: night sky, chrome, orange tabs", because the owner pointed to it on 9 December 2026; it replaced P36, but **this needs the owner's confirmation**. To change it, edit `SWITCH` and `DEFAULT` in `tools/build_palettes.py` and run it.

## Checks done on 9 December 2026

- `cargo test --workspace` passes (all tests, including the brand check, after re-running `tools/sync_brand.py`), and so does `cargo clippy`.
- The export wrote 61 files (8 pages) and its link check found every local link, image, script, stylesheet and font.
- The home, Oddly llama, Inkling, Nup and dev log pages were rendered in Brave headless at 1280 px, and the home page at 390 px. The palette switch fills and shows. Search was checked against a draft-enabled preview.
- **Not checked:** light mode and the other 20 palettes by eye, the sting video playing (headless shows the still only), and keyboard-only use of the switch.

## Next steps, in order

1. Owner review in the browser: `cargo run --release -p oddly_site -- export --out dist`, then `python3 -m http.server 8099 --directory dist` and open http://127.0.0.1:8099/. Confirm P08 as the default, and check light mode.
2. Decide whether to publish the Hello post (remove `draft = true`).
3. Merge `redesign-2026-12` into `main` and push to the Oddly Gitea (`origin`).
4. With the owner's approval: create a public repository in `Oddly-Software` (for example `website`) and push `main`. In Settings > Pages, set the source to "GitHub Actions" and the custom domain to `oddly.oddsoul.net`.
5. DNS is at Squarespace: add a CNAME record `oddly` pointing to `oddly-software.github.io`, wait for it to take effect, then tick "Enforce HTTPS". The 3 December record for `oddly-software.oddsoul.net` can stay or go; ask the owner.
6. Later ideas from the redesign rounds, not built yet: latest videos, test result charts, a homelab page, a Patreon or tip link, and the Discord invite link (the about page names the server but has no link yet).

## Gotchas

- Markdown tables must not use `:` alignment: it writes an inline style the security policy blocks.
- `serve` answers search at `/search`; Pages and `python3 -m http.server` use `/search/`.
- The `*.woff2`, `*.png` and `*.webm` files are in Git LFS. The workflow pulls only `static/**` and `content/**`, so the 40 MB of design mock-ups do not use up the free LFS allowance.
