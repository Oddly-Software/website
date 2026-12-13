# Website handover

Last updated 12 December 2026. Read this first, then `README.md`.

**Live at https://oddly.oddsoul.net since 9 December 2026. The next session picks from step 5.**

## 12 December 2026: fourth Oddly llama dev log post

- New post `content/devlog/2026-12-12-smaller-files-bigger-models.md` (published), from the llama repo's `PROJECT-HANDOVER.md` (12 December stages 1-3 note). It covers the two file switches (Gemma 4 26B 27% faster, Qwen 3.6 8% faster), why Qwen 4 kept its file, the Gemma quality gate, and the closure of other draft types and prefetch. No images; the result table is Markdown.
- Updated `content/llama/index.md` (smaller-file bullet), `content/llama/next.md` (smaller files done; Qwen 3.8 27B moved to Next at the owner's choice on 12 December; Gemma 4 12B marked deferred behind the big models; draft-and-check on big models marked ruled out and added to the parked list; lower-bit files marked done). `changes.md` is unchanged because the file choice is an everyday setting, not a card-code switch.
- Checks: `cargo test --workspace` (16 tests) and `cargo clippy` pass; `export --out dist` wrote 293 files (38 pages) with every local link resolving; the post and the What's next page rendered in Brave headless at 1280 and 400 wide from `dist` over a local server, styled and readable. Live after push: Pages run 49046743522 succeeded and `https://oddly.oddsoul.net/devlog/smaller-files-bigger-models/` returns HTTP 200 with the title and figures. Not checked by eye: light mode, the dev log list and tags pages at phone width.

## 11 December 2026: third Oddly llama dev log post

- New post `content/devlog/2026-12-11-faster-answers-on-every-model.md` (published), from the llama repo's `PROJECT-HANDOVER.md` (graph replay sweep note). Updated `content/llama/next.md` ("Faster answers on the other models" done), `changes.md` (replay row adds Qwen 3.6 and Qwen 4), `index.md`.
- The home-page test looked for the first post (`/devlog/hello`), which newer posts have pushed off the home list; it now checks that any post is listed.
- Checks: `cargo test --workspace` and `cargo clippy` pass; export wrote 291 files (36 pages), every local link resolves; the post's text checked in Brave headless (opened from the export folder, so unstyled). Not checked: styled render, phone width, light mode. Same-day posts: the new post shows as older than "Caveling answers 50% faster" in the post links.

## 11 December 2026: second Oddly llama dev log post

- New post `content/devlog/2026-12-11-caveling-answers-faster.md` (published, commit 53618ce, pushed to both remotes), written from the llama repo's `PROJECT-HANDOVER.md` (11 December notes).
- Updated: `content/llama/next.md` (head-to-head and Caveling speed done; "Faster answers on the other models" planned), `changes.md` (replay for answer words, F16 and Q2_0 for Caveling; graph capture and Q2_0 rows now say Inkling), `index.md`, `inkling.md`, and `tools/benchmarks.json` `before_after` (Caveling answer writing 17.3 to 24.2), rebuilt with `tools/build_benchmarks.py`. The benchmark table itself stays at the release F32 setting, so Caveling's row there is unchanged.
- Checks: `cargo test --workspace` and `cargo clippy` pass; export wrote 289 files (34 pages), every local link resolves; the post rendered in Brave headless at 1280 px. Not checked by eye: the What's next, What we changed and Benchmarks pages (screenshots taken, not reviewed), light mode, phone width.

## Where things stand

The site is deployed from `github.com/Oddly-Software/website` (public, remote `github`); `main` is also pushed to the Oddly Gitea (`origin`). It goes live at `oddly.oddsoul.net` once the DNS record below takes effect.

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

## About page rewrite and hero fix (9 December 2026, late evening)

- **About page** (`content/about.md`), owner decisions from four question rounds: written for curious visitors, local AI tinkerers, Nup players and fellow modders alike; studio voice with a first-person section; the owner is named as oddsoul, in Australia (no city, no real name); vibe coding front and centre, honest and proud, naming Claude Code, Codex and ChatGPT, DeepSeek and Seekly, and local models on the B580. Section order: who's behind it, the studio, how it gets made, other projects (HOI4 tools and Linux tools only, grouped list), find me (GitHub, this site's repository, dev log), then the brand kit shrunk to one paragraph. Subtitle: "A one-person studio in Australia, building software with AI." Discord stays named but unlinked until the owner has a permanent invite.
- **Hero animation fix** (commit 3127d86, pushed): `.frame video` set `display: block`, which overrode the `hidden` attribute, so the finished sting stayed visible under the idle loop. `.frame video[hidden] { display: none; }` fixes it.

## Checks done on 9 December 2026

- `cargo test --workspace` passes (all tests, including the brand check, after re-running `tools/sync_brand.py`), and so does `cargo clippy`.
- The export wrote 61 files (8 pages) and its link check found every local link, image, script, stylesheet and font.
- The home, Oddly llama, Inkling, Nup and dev log pages were rendered in Brave headless at 1280 px, and the home page at 390 px. The palette switch fills and shows. Search was checked against a draft-enabled preview.
- **Not checked:** light mode and the other 20 palettes by eye, the sting video playing (headless shows the still only), and keyboard-only use of the switch.

## Next steps, in order

1. Done 9 December 2026: owner review, P28 default, Hello post published.
2. Done 9 December 2026: merged into `main`, pushed to Gitea.
3. Done 9 December 2026 (owner approved): public repo `Oddly-Software/website`, Pages source GitHub Actions, custom domain `oddly.oddsoul.net`; the first deploy passed.
4. Done 9 December 2026: at Squarespace, add CNAME `oddly` -> `oddly-software.github.io`, and remove the 3 December record for `oddly-software.oddsoul.net` (owner decision); HTTPS certificate issued and Enforce HTTPS on. Home network: AdGuard Home (192.168.0.5) rewrites `*.oddsoul.net` to NPM (192.168.0.11), so it has an exact rewrite `oddly.oddsoul.net` -> `oddly-software.github.io`; pfSense has a matching host override to 185.199.108.153.
5. Later ideas from the redesign rounds, not built yet: latest videos, test result charts, a homelab page, a Patreon or tip link, and the Discord invite link (the about page names the server but has no link yet).

## Benchmarks page (built 9 December 2026; owner reviewed it, changes below)

- `/llama/benchmarks`, an Oddly llama sub-page (sidebar and "In this section" card); the Oddly llama page has the picture as a link to it under "Benchmarks".
- Written by `tools/build_benchmarks.py` from `tools/benchmarks.json`; see README "Benchmarks". Re-run it after new results or when a model file is deleted (owner decision: a removed model stays, marked Archived).
- Content: 13 measured models (6 pass the accuracy check, 7 fail), 5 entries in the collection not measured yet, best in each category (everyday use, coding, fastest answers, long conversations, closest to the reference), four charts drawn as an old computer screen (answer speed, prompt reading, accuracy against speed, before and after).
- Figures come from the llama records as of 9 December 2026, each with its source in the JSON. Choices made without the owner, to confirm: the five categories and their winners; Ling 3.0 tiny shown as "about" (its record gives ranges); Inkling's before and after uses the same-build 12.85 to 16.14 figures already on the Inkling page, because the 30 November figures were at another precision.
- Picture: `design/benchmarks-logo/` (owner approved). The owner made the base with an image generator; `add_title.py` paints out its lettering and sets all three lines in a finely cut low-poly Lexend. Brand rule (owner, 9 December 2026): retro-futuristic, never fantasy.

## Benchmarks: owner feedback to build (9 December 2026, from annotated screenshots)

1. Done 9 December 2026: **picture link border.** Any picture used as a link in page text now gets the cut-corner panel frame and the cards' hover (lift, solid fill, accent border); see `.prose a:has(> img)` in `static/site/site.css`.
2. **Accuracy-against-speed chart: every point clear and clickable.** Points overlap now (Inkling and Caveling almost on top of each other; Ling 3.0 tiny and Gemma 4 E4B side by side). Each point must be easy to tell apart and must take the visitor to that model's result (its own page or card). Technical note: the charts are SVG files shown with `<img>`, and the page text drops raw HTML, so links inside a chart need the Benchmarks page rendered by its own template (for example the Rust side reading `tools/benchmarks.json`, or the build script writing an inline SVG the template includes). The security policy allows links and SVG attributes but not inline `style` attributes or inline scripts. Consider a zoomed inset or a key for the crowded corner around 15-18 tokens/s and 98-98.5%.
3. **"All results" table is too busy.** Rework it to be easy to read, visually pleasing and interactive: for example one card or row per model with the key figures large and the rest hidden until opened, colour-coded pass/fail, sorting or filtering by speed and accuracy. Ask the owner with variants (numbered mock-ups) before building.
4. **A result page for every model.** Each measured model gets its own card on the Benchmarks page and its own link in the sidebar, under Benchmarks. This needs a second sidebar level (sections are flat today: `content/<section>/*.md`), or the model pages can be generated by the build script as Benchmarks sub-pages; decide the shape with the owner.
5. **Show the prompt outputs, for transparency.** Each model's page includes what the model actually produced on our test prompts, not only the numbers. Where they are in the llama repo (`/mnt/Data/Projects/Oddly Software/Oddly llama/llama-master/`): Caveling and Inkling showcase pages `Testing/logs/cav-2-mini-20261208/pages/`; Ling 3.0 tiny `Testing/logs/ling-tiny-20261209/`; Mellum `Testing/logs/v056-mellum-files-20261207/` (showcase answers); the small-model side study `Testing/logs/zeus-small-models-20261207/review.html`; the quick-set coding answers under `Testing/oddly-bench/`. The overnight sweep models (Gemma, Ornith, Qwen3-VL, LFM2.5, MiniCPM5, Qwen 3.8, Bonsai) have speed and accuracy only, no prompt outputs: say so on their pages, or run the showcase on them (llama-side work, the owner decides). Have a cheap helper list exactly which outputs exist per model first.
   - Questions for the owner before building: show the generated web pages as screenshots, as their source code, or both (running model-written pages live on the site is risky and the security policy would block their scripts; a screenshot plus the code, or a sandboxed page, is safer); include the thinking text or only the answer; include failed and cut-off answers (recommended, for honesty); and how big a download is acceptable (images go into Git LFS, whose free allowance is limited).
6. Still open from the first review: the owner was asked whether the five "best in each category" categories are right and said they would answer with an image; the images did not cover it, so ask again. Ling 3.0 tiny stays the "Long conversations" winner, with its caveat (owner, 9 December 2026).

### Owner decisions, 9 December 2026 (late evening), for items 2 to 6

- **Results (item 3):** model cards in a grid, one per model: name, answer speed and accuracy large, PASS or FAIL badge in colour, status; sort by speed or accuracy and filter all/pass/fail above; a card opens the model's page.
- **Sidebar (item 4):** the model pages fold out under BENCHMARKS, shown only on the Benchmarks page and its model pages.
- **Categories (item 6):** keep all five as they are. Closed.
- **Chart (item 2), approved by the owner after two mock-ups:** numbered dots (numbered by answer speed, fastest first) coloured pass or fail; small cyan squares marked A and B on the chart where it is crowded; the zoom boxes for A (14.5-18.5 tok/s, 98.1-98.6%: Inkling, Caveling, Qwen 3.8) and B (64.5-68.5 tok/s, 97.95-98.6%: Ling tiny, Gemma E4B) sit side by side **under** the chart, never over it (owner: they must not hide other points); a key beside the chart (under it on phones) lists number, name, speed and accuracy. Every number in the chart, the zooms and the key opens that model's page. Subtitle: "Higher is more accurate, right is faster. Click a number to open a model."
- **Prompt outputs (item 5):** web pages a model wrote are shown as a screenshot plus the source code in a fold-out box (not live). Include failed and cut-off answers (marked), the thinking text (fold-out), and the coding-test answers with pass or no-code. Models without saved answers get the plain line "Measured for speed and accuracy only; no test answers were recorded."
- **What exists (helper inventory, 9 December 2026), under `llama-master/Testing/`:** Caveling: 9 showcase answers in `logs/cav-2-mini-20261208/D-cav-e0.1/results.json` (6 complete, glowing-tide and corvette cut, lighthouse empty), pages in `.../pages/*-caveling.*`, no screenshots yet. Inkling: `oddly-bench/showcase/inkling-2-mini/20261203-effort01/` (9 pages, raw and reasoning text, 18 PNG; lighthouse cut at 28k, a complete one in `20261204-lighthouse-64k/`) and quickset `oddly-bench/quickset/inkling-2-mini/20261204-first/` (6 of 11 pass). Ling 3.0 tiny: `logs/ling-tiny-20261209/ling-3.0-tiny/showcase/` (7 pages, 14 PNG, reasoning for all 9; falling-sand and spinning-balls produced no page) and `quickset/` (4 of 11). Mellum: `logs/v056-mellum-files-20261207/show-q5ks-*/results.json`, text only, cut at 768 tokens on 8 of 9 prompts, no thinking field. Gemma 4 12B QAT: `logs/u4-gemma12-helper-20261208/` (showcase answers empty, all cut; one merge-intervals chat question answered in `live/`). Bonsai 2.5 27B: two chat answers in `logs/u6-bonsai-decode-20261208/live-chat-reorder1.txt`. None for the other 7. About 8.4 MB in all.

### Built 9 December 2026 (late evening): items 2 to 5

- **Site program:** pages can have child pages one folder down (`content/llama/benchmarks/<slug>.html` at `/llama/benchmarks/<slug>`), listed in the sidebar under their parent only while on it or a child. A page file may be `.html`: trusted HTML written only by our build script. The static files may include `.html` only for model-written pages under `static/site/benchmarks/models/*/pages/`; they are served with a locked-down policy (run their own code, load nothing from anywhere), also written into each file, and a test enforces both.
- **Owner request, 9 December 2026:** each model page opens with a "See my work here!" banner linking every web page the model wrote (new tab, locked down). Pages that try to load an outside library (three.js from the internet) are marked "needs an outside library, so parts may not work here".
- **Two scripts:** `tools/collect_benchmark_outputs.py --llama <llama-master>` copies answers, thinking and pages from the llama repo per the `outputs` list of each model in `tools/benchmarks.json`, takes missing screenshots with the llama repo's own tool, and writes `tools/benchmark_outputs.json`. Then `tools/build_benchmarks.py --models <models>` writes `content/llama/benchmarks.html` (cards with sort and filter, the linked accuracy chart with zooms under it and the key) and the 13 model pages. Answers and thinking load when their fold-out opens (`static/site/site.js`).
- **Adapted from the mock-up:** the chart key sits under the chart, not beside it, because the text column is too narrow for both.
- **Checked:** tests, clippy, export link check; Benchmarks page and Inkling's page rendered in Brave at 1280 px. **Not checked:** phone width, the model-written pages opening by hand, light mode.

- **Owner review, 9 December 2026: approved**, with one correction: a page whose screenshot is black or blank counts as failed. The collector marks a screenshot with a grey-level spread under 8.5 as "Failed: the page stayed black or blank" (7 pages: Inkling lighthouse, spinning balls, glowing tide, Navier-Stokes; Caveling glowing tide, Navier-Stokes; Ling glowing tide). Finished counts are now Inkling 5, Caveling 5, Ling 3 of 9.
- **Owner decision, 9 December 2026:** the "Everyday use" reason now says Caveling finished as many showcase tasks as Inkling (5 of 9 each, a blank page counting as a failure); Caveling stays the winner.

**Next:** step 5 ideas; also move the workflow's actions off Node.js 20 (GitHub warning).

## Gotchas

- A plain `git push` goes to `origin` (the Gitea) only. The live site deploys from GitHub, so also run `git push github main`.
- Markdown tables must not use `:` alignment: it writes an inline style the security policy blocks.
- `serve` answers search at `/search`; Pages and `python3 -m http.server` use `/search/`.
- The `*.woff2`, `*.png` and `*.webm` files are in Git LFS. The workflow pulls only `static/**` and `content/**`, so the 40 MB of design mock-ups do not use up the free LFS allowance.

## Roadmap and Research papers - 11 December 2026

- `/llama/next` is the full Oddly llama roadmap as a timeline (Done, Next, After that, Ideas on the shelf, Ruled out). Its styling keys on the order of the five h2 parts (see the comment in `site.css`), so keep that order when editing. Oddsoul reviewed it in Brave and selected publishing, 11 December 2026.
- `/llama/papers` lists the 69 papers of the llama repo's archive plus Strata's, linked to arXiv rather than copied (licences vary; the archive is 117 MB). Regenerate with `python3 tools/build_papers.py <llama repo>/research-handover/references/papers-20261207/README.md`. Verdicts are the review's short notes; MatMoE and ExactMoE have no recorded reason. Checked at desktop width only.
