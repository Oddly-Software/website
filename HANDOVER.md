# Website handover

Last updated 9 December 2026. Read this first, then `README.md`.

## Where things stand

The site at `oddly.oddsoul.net` is built but not published. The work is committed on branch `redesign-2026-12` and not pushed anywhere.

- **Hosting:** GitHub Pages under the GitHub organisation `Oddly-Software` (owner decision, 9 December 2026). There is no server: `oddly-website export --out dist` writes plain files, and `.github/workflows/pages.yml` tests, exports and deploys on every push to `main`. Accounts and the forum were dropped; community talk moves to a Discord server (owner decision, 9 December 2026). The old systemd, Nginx and SQLite parts are removed.
- **Content (owner decisions, 9 December 2026):**
  - An Oddly llama section (`content/llama/`): a main page, Inkling 2 Mini, Mellum 2.1 and What's next. It is written fresh from the llama repo's records (`research-handover/docs/MODEL-SUPPORT-MATRIX.md`, `INKLING-ACCEPTANCE.md`, `PROJECT-HANDOVER.md`). The older research site in `research-handover/oddly-llama-site-v3/` stays unpublished.
  - Nup (`content/nup/index.md`): the game only, rewritten to the direction of 26 November 2026 (full-size cars, free roam; from `Nup-rust/Nup-Docs/Nup game concept.md`). The name is subject to change. The Nup Modeler and Nup Soundar pages are removed, and the kart picture is deleted.
  - The only dev log post, "Hello from Oddly Software", is published (owner decision, 9 December 2026).
- **Design:** the December redesign is applied. It uses mock-up 13's layout with the round 6 PS1 panels: cut-corner see-through panels, banded italic Archivo headings, tabs, Lexend text and JetBrains Mono for dates. The Oddly Software logo sting sits in the hero. The fonts are stored in `static/site/fonts/` because the security policy blocks outside fonts. They came from Google Fonts and are free under the SIL Open Font License.
- **Palettes:** a footer switch offers the owner's 20-palette shortlist plus P08, with dark and light. The visitor's choice is remembered. The default is **P28** "Pinstripe: Vert Atlantique / Vert du Nil" (owner decision, 9 December 2026, after review in the browser; it replaced P08, which replaced P36). The owner checked light mode and found it fine. To change it, edit `SWITCH` and `DEFAULT` in `tools/build_palettes.py` and run it.

## Also done on 9 December 2026 (owner review)

- Project cards are clickable over their whole area (the heading's shadow had limited the link to the heading).
- The "The sting" label above the hero animation is removed.
- Oddly llama pages have a sidebar of the section's pages; on phones it is a row of tabs. The cards at the bottom stay.
- New visitors start on P28 (the page template had still named P08).

## Checks done on 9 December 2026

- `cargo test --workspace` passes (all tests, including the brand check, after re-running `tools/sync_brand.py`), and so does `cargo clippy`.
- The export wrote 61 files (8 pages) and its link check found every local link, image, script, stylesheet and font.
- The home, Oddly llama, Inkling, Nup and dev log pages were rendered in Brave headless at 1280 px, and the home page at 390 px. The palette switch fills and shows. Search was checked against a draft-enabled preview.
- **Not checked:** light mode and the other 20 palettes by eye, the sting video playing (headless shows the still only), and keyboard-only use of the switch.

## Next steps, in order

1. Done 9 December 2026: owner review, P28 default, Hello post published.
2. Merge `redesign-2026-12` into `main` and push to the Oddly Gitea (`origin`).
3. With the owner's approval: create a public repository in `Oddly-Software` (for example `website`) and push `main`. In Settings > Pages, set the source to "GitHub Actions" and the custom domain to `oddly.oddsoul.net`.
4. DNS is at Squarespace: add a CNAME record `oddly` pointing to `oddly-software.github.io`, wait for it to take effect, then tick "Enforce HTTPS". The 3 December record for `oddly-software.oddsoul.net` can stay or go; ask the owner.
5. Later ideas from the redesign rounds, not built yet: latest videos, test result charts, a homelab page, a Patreon or tip link, and the Discord invite link (the about page names the server but has no link yet).

## Benchmarks page (in design, owner decisions 9 December 2026)

- A new Oddly llama sub-page, "Benchmarks", reached from the sidebar and from a clickable picture on the Oddly llama page.
- Show every model in the inventory. A model whose file is removed from the models folder keeps its results, labelled "(Archived)" instead of "(Active)".
- A "best in each category" table (for example everyday chat, coding).
- Charts: answer speed bars, prompt reading speed bars, accuracy against speed scatter, and before and after optimising.
- The clickable picture is done (owner approved, 9 December 2026): `design/benchmarks-logo/benchmarks-logo.png`, a pixel-art 70s sci-fi control room titled "Oddly llama / A.I Model / BENCHMARKS". The owner made the base picture with an image generator (`source-generated.png`); `add_title.py` paints out the generated lettering and sets all three lines ("Oddly llama", "A.I Model", "BENCHMARKS") in a finely cut low-poly Lexend. It still needs a smaller web copy when it goes on the site.
- Source data: `Oddly llama/llama-master/research-handover/docs/` (PROJECT-HANDOVER.md, MODEL-SUPPORT-MATRIX.md, MODEL-CANDIDATES.md) and `Testing/logs/overnight-20261208/summary.md`. Caveling 2 Mini (IQ2_S) is the everyday model since 9 December and goes in the tables.

## Gotchas

- Markdown tables must not use `:` alignment: it writes an inline style the security policy blocks.
- `serve` answers search at `/search`; Pages and `python3 -m http.server` use `/search/`.
- The `*.woff2`, `*.png` and `*.webm` files are in Git LFS. The workflow pulls only `static/**` and `content/**`, so the 40 MB of design mock-ups do not use up the free LFS allowance.
