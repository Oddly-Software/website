#!/usr/bin/env python3
"""Writes the Oddly llama Benchmarks page from tools/benchmarks.json.

Writes:
- content/llama/benchmarks.html: the page (trusted HTML), with every model marked Active (its file
  is in the models folder) or Archived (its file has been removed; its results stay), result cards
  and the accuracy chart drawn inline so each point links to its model.
- content/llama/benchmarks/<slug>.html: one page per measured model, with what it wrote on our
  test prompts as collected by tools/collect_benchmark_outputs.py (tools/benchmark_outputs.json).
- static/site/benchmarks/*.svg: three charts drawn as an old computer screen, so they read the
  same in every palette and in light mode.
- static/site/benchmarks/benchmarks.webp: a web copy of design/benchmarks-logo/benchmarks-logo.png.

Usage: python3 tools/build_benchmarks.py --models /path/to/models
(or set ODDLY_MODELS_DIR). The models folder is only read, to see which files still exist.
"""
import argparse
import json
import os
import sys
from html import escape
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "tools/benchmarks.json"
PAGE = ROOT / "content/llama/benchmarks.html"
OLD_PAGE = ROOT / "content/llama/benchmarks.md"
MODEL_PAGES = ROOT / "content/llama/benchmarks"
OUTPUTS = ROOT / "tools/benchmark_outputs.json"
OUT = ROOT / "static/site/benchmarks"
PICTURE = ROOT / "design/benchmarks-logo/benchmarks-logo.png"
URL = "/static/site/benchmarks"

SCREEN = "#0d0b12"
FRAME = "#3b2f52"
GRID = "#2a2338"
TEXT = "#f4e6c4"
MUTED = "#a99bbd"
PASS = "#ffb000"
FAIL = "#8a6aa8"
CYAN = "#38e6ff"
FONT = "'JetBrains Mono', 'DejaVu Sans Mono', monospace"
W = 800


def num(v):
    """A figure as written on the page: thousands separated, no needless decimals."""
    if v >= 1000:
        return f"{v:,.0f}"
    if v >= 100:
        return f"{v:.1f}".rstrip("0").rstrip(".")
    return f"{v:.2f}".rstrip("0").rstrip(".")


def svg(height, title, subtitle, body):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {height}" width="{W}" height="{height}" '
        f'font-family="{FONT}" role="img" aria-label="{escape(title)}">\n'
        f'<defs><pattern id="scan" width="4" height="4" patternUnits="userSpaceOnUse">'
        f'<rect width="4" height="2" fill="#000" fill-opacity="0.22"/></pattern></defs>\n'
        f'<rect x="3" y="3" width="{W - 6}" height="{height - 6}" rx="18" fill="{SCREEN}" stroke="{FRAME}" stroke-width="6"/>\n'
        f'<text x="32" y="46" fill="{PASS}" font-size="22" font-weight="700">{escape(title.upper())}</text>\n'
        f'<text x="32" y="70" fill="{MUTED}" font-size="13">{escape(subtitle)}</text>\n'
        f"{body}"
        f'<rect x="6" y="6" width="{W - 12}" height="{height - 12}" rx="15" fill="url(#scan)"/>\n'
        "</svg>\n"
    )


def legend(y):
    return (
        f'<rect x="32" y="{y - 11}" width="14" height="14" fill="{PASS}"/>'
        f'<text x="54" y="{y}" fill="{TEXT}" font-size="13">passes the accuracy check</text>'
        f'<rect x="300" y="{y - 11}" width="14" height="14" fill="{FAIL}"/>'
        f'<text x="322" y="{y}" fill="{TEXT}" font-size="13">fails it</text>\n'
    )


def bars(models, key, title, subtitle):
    rows = sorted(models, key=lambda m: m[key], reverse=True)
    top, row, left, right = 96, 30, 230, 690
    peak = max(m[key] for m in rows)
    body = []
    for i, m in enumerate(rows):
        y = top + i * row
        length = max(2, (right - left) * m[key] / peak)
        colour = PASS if m["pass"] else FAIL
        value = ("about " if m.get("approx") else "") + num(m[key])
        body.append(
            f'<text x="{left - 12}" y="{y + 17}" fill="{TEXT}" font-size="14" text-anchor="end">{escape(m["name"])}</text>'
            f'<rect x="{left}" y="{y + 4}" width="{length:.1f}" height="18" fill="{colour}"/>'
            f'<text x="{left + length + 8:.1f}" y="{y + 18}" fill="{TEXT}" font-size="13">{value}</text>\n'
        )
    height = top + len(rows) * row + 50
    body.append(legend(height - 26))
    return svg(height, title, subtitle, "".join(body))


def model_url(m):
    return f"/llama/benchmarks/{m['slug']}"


def figure(m, key):
    return ("about " if m.get("approx") else "") + num(m[key])


# Crowded corners of the accuracy chart, each drawn again larger in a box under the chart
# (owner decision, 9 December 2026: the zooms must not cover any point).
ZOOMS = [
    {"label": "A", "speed": (14.5, 18.5), "top": (98.1, 98.6), "box": (90, 560, 320, 160)},
    {"label": "B", "speed": (64.5, 68.5), "top": (97.95, 98.6), "box": (440, 560, 320, 160)},
]


def in_zoom(m, z):
    return z["speed"][0] <= m["answer"] <= z["speed"][1] and z["top"][0] <= m["top"] <= z["top"][1]


def scatter(models):
    """The accuracy-against-speed chart as inline SVG, every point a numbered link to its model's
    page, plus the key. Points are numbered by answer speed, fastest first. Returns (svg, key)."""
    ranked = sorted(models, key=lambda m: -m["answer"])
    x0, x1, y0, y1 = 90, 760, 100, 470
    lo, hi = 92.0, 100.0

    def px(v):
        return x0 + (x1 - x0) * v / 100

    def py(v):
        return y1 - (y1 - y0) * (v - lo) / (hi - lo)

    def dot(x, y, n, m, r=11, size=12):
        colour = PASS if m["pass"] else FAIL
        verdict = "passes" if m["pass"] else "fails"
        return (f'<a href="{model_url(m)}"><title>{n}. {escape(m["name"])}: {figure(m, "answer")} tokens per second, '
                f'{m["top"]}% same next word, {verdict} the accuracy check</title>'
                f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r}" fill="{colour}" stroke="{SCREEN}" stroke-width="2"/>'
                f'<text x="{x:.1f}" y="{y + size * 0.36:.1f}" fill="{SCREEN}" font-size="{size}" font-weight="700" text-anchor="middle">{n}</text></a>')

    body = []
    for t in range(0, 101, 20):
        body.append(f'<line x1="{px(t):.1f}" y1="{y0}" x2="{px(t):.1f}" y2="{y1}" stroke="{GRID}"/>'
                    f'<text x="{px(t):.1f}" y="{y1 + 22}" fill="{MUTED}" font-size="12" text-anchor="middle">{t}</text>')
    for t in range(92, 101, 2):
        body.append(f'<line x1="{x0}" y1="{py(t):.1f}" x2="{x1}" y2="{py(t):.1f}" stroke="{GRID}"/>'
                    f'<text x="{x0 - 10}" y="{py(t) + 4:.1f}" fill="{MUTED}" font-size="12" text-anchor="end">{t}%</text>')
    body.append(f'<line x1="{x0}" y1="{py(98):.1f}" x2="{x1}" y2="{py(98):.1f}" stroke="{CYAN}" stroke-width="2" stroke-dasharray="8 6"/>'
                f'<text x="{px(38):.1f}" y="{py(98) - 8:.1f}" fill="{CYAN}" font-size="12">accuracy limit: 98%</text>\n')
    body.append(f'<text x="{(x0 + x1) / 2}" y="{y1 + 46}" fill="{TEXT}" font-size="13" text-anchor="middle">answer speed, tokens per second</text>'
                f'<text x="26" y="{(y0 + y1) / 2}" fill="{TEXT}" font-size="13" text-anchor="middle" transform="rotate(-90 26 {(y0 + y1) / 2})">same next word as the reference</text>\n')
    numbers = {m["slug"]: n for n, m in enumerate(ranked, 1)}
    for z in ZOOMS:
        (s0, s1), (t0, t1), (bx, by, bw, bh) = z["speed"], z["top"], z["box"]
        body.append(f'<rect x="{px(s0):.1f}" y="{py(t1):.1f}" width="{px(s1) - px(s0):.1f}" height="{py(t0) - py(t1):.1f}" fill="none" stroke="{CYAN}" stroke-width="1.5"/>'
                    f'<text x="{px(s0) - 4:.1f}" y="{py(t1) - 4:.1f}" fill="{CYAN}" font-size="12" font-weight="700" text-anchor="end">{z["label"]}</text>')
        body.append(f'<rect x="{bx}" y="{by}" width="{bw}" height="{bh}" fill="{SCREEN}" stroke="{CYAN}" stroke-width="2"/>'
                    f'<text x="{bx + 8}" y="{by + 16}" fill="{CYAN}" font-size="12" font-weight="700">ZOOM {z["label"]}: {num(s0)}-{num(s1)} tok/s, {num(t0)}-{num(t1)}%</text>')

        def zx(v, bx=bx, bw=bw, s0=s0, s1=s1):
            return bx + 30 + (bw - 110) * (v - s0) / (s1 - s0)

        def zy(v, by=by, bh=bh, t0=t0, t1=t1):
            return by + bh - 14 - (bh - 40) * (v - t0) / (t1 - t0)

        if t0 < 98 < t1:
            body.append(f'<line x1="{bx}" y1="{zy(98):.1f}" x2="{bx + bw}" y2="{zy(98):.1f}" stroke="{CYAN}" stroke-dasharray="6 5"/>')
        inside = [m for m in ranked if in_zoom(m, z)]
        for m in inside:
            x, y = zx(m["answer"]), zy(m["top"])
            # A label goes to the left when a neighbour sits just to its right.
            left = any(o is not m and 0 < zx(o["answer"]) - x < 60 and abs(zy(o["top"]) - y) < 20 for o in inside)
            label = (f'<text x="{x - 17:.1f}" y="{y + 4:.1f}" fill="{TEXT}" font-size="12" text-anchor="end">{escape(m["short"])}</text>' if left
                     else f'<text x="{x + 17:.1f}" y="{y + 4:.1f}" fill="{TEXT}" font-size="12">{escape(m["short"])}</text>')
            body.append(dot(x, y, numbers[m["slug"]], m, r=12, size=13) + label)
    for m in ranked:
        x, y = px(m["answer"]), py(m["top"])
        if any(in_zoom(m, z) for z in ZOOMS):
            body.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="4" fill="{PASS if m["pass"] else FAIL}"/>')
        else:
            body.append(dot(x, y, numbers[m["slug"]], m))
    chart = svg(782, "Accuracy against speed", "Higher is more accurate, right is faster. Click a number to open a model.", "\n".join(body))
    chart = chart.replace('id="scan"', 'id="scan-accuracy"').replace("url(#scan)", "url(#scan-accuracy)")
    key = "".join(
        f'<li class="bm-key__{"pass" if m["pass"] else "fail"}"><a href="{model_url(m)}"><span class="bm-key__n">{n}</span>'
        f'<span class="bm-key__name">{escape(m["name"])}</span><span class="bm-key__fig">{figure(m, "answer")} tok/s, {m["top"]}%</span></a></li>'
        for n, m in enumerate(ranked, 1))
    return chart, key


def before_after(items):
    body = []
    top, left, right = 100, 300, 660
    y = top
    for it in items:
        peak = max(it["before"], it["after"])
        gain = (it["after"] / it["before"] - 1) * 100
        body.append(f'<text x="32" y="{y + 4}" fill="{PASS}" font-size="15" font-weight="700">{escape(it["name"])}: {escape(it["measure"].lower())}</text>'
                    f'<text x="{W - 32}" y="{y + 4}" fill="{CYAN}" font-size="15" font-weight="700" text-anchor="end">+{gain:.0f}%</text>\n')
        for label, value, colour in ((it["before_label"], it["before"], FAIL), (it["after_label"], it["after"], PASS)):
            y += 32
            length = (right - left) * value / peak
            body.append(f'<text x="{left - 12}" y="{y + 15}" fill="{TEXT}" font-size="13" text-anchor="end">{escape(label)}</text>'
                        f'<rect x="{left}" y="{y + 2}" width="{length:.1f}" height="18" fill="{colour}"/>'
                        f'<text x="{left + length + 8:.1f}" y="{y + 16}" fill="{TEXT}" font-size="13">{num(value)}</text>\n')
        y += 62
    return svg(y + 4, "Before and after", "Tokens per second, the same file on the same card, before and after our changes.", "".join(body))


def status(models_dir, entry):
    return "Active" if (models_dir / entry["file"]).exists() else "Archived"


def front(title, kind, tagline, status, order):
    def q(v):
        return json.dumps(v, ensure_ascii=False)
    return f"+++\ntitle = {q(title)}\nkind = {q(kind)}\ntagline = {q(tagline)}\nstatus = {q(status)}\norder = {order}\n+++\n"


def badge(m):
    return f'<span class="bm-badge bm-badge--{"pass" if m["pass"] else "fail"}">{"Pass" if m["pass"] else "Fail"}</span>'


def top_text(m):
    top = f"{m['top']:.2f}%".replace(".00%", "%")
    return top + (f" ({escape(m['note'])})" if m.get("note") else "")


def sidebar_order(measured):
    return sorted(measured, key=lambda m: (not m["pass"], -m["answer"]))


def main_page(data):
    measured = data["measured"]
    names = {m["name"]: m for m in measured}
    passing = [m for m in measured if m["pass"]]
    out = [front("Benchmarks", "Results",
                 "Every model we have run on the Intel Arc B580: how fast it reads and answers, and whether it stays accurate.",
                 f"Updated {data['as_of']}", 3)]
    out.append(f'<p><img src="{URL}/benchmarks.webp" alt="Oddly llama: A.I Model Benchmarks, over a 1970s science fiction control room" width="1280" height="{data["_picture_height"]}"></p>\n')
    out.append(f"<p>Every model in our collection that has been run on the card, measured the same way on the same desktop. "
               f"{len(passing)} of the {len(measured)} measured models pass our accuracy check; the other {len(measured) - len(passing)} give answers that drift too far from a careful run on the processor, which is the main problem we are working on. "
               "Open any model to see its figures and what it wrote on our test prompts.</p>\n")
    out.append("<p>Speeds are tokens per second (a token is a word or part of a word): <strong>prompt reading</strong> is how fast the card takes in a 512-token prompt, <strong>answer writing</strong> how fast it writes a 128-token answer. "
               "<strong>Accuracy</strong> compares the card with a slow, exact run of the same file on the processor: to pass, the card must pick the same next word at least 98% of the time and stay close in how sure it is of each word.</p>\n")
    out.append("<p>A model marked <strong>Archived</strong> has had its file removed from our collection; its results stay here. <strong>Active</strong> models are still on disk.</p>\n")
    out.append("<h2>Best in each category</h2>\n<p>Chosen only from models that pass the accuracy check.</p>\n<table><thead><tr><th>Category</th><th>Model</th><th>Why</th></tr></thead><tbody>\n")
    for b in data["best"]:
        m = names.get(b["model"])
        model = f'<a href="{model_url(m)}"><strong>{escape(b["model"])}</strong></a>' if m else f"<strong>{escape(b['model'])}</strong>"
        out.append(f"<tr><td>{escape(b['category'])}</td><td>{model}</td><td>{escape(b['why'])}</td></tr>\n")
    out.append("</tbody></table>\n")

    for m in data.get("reference", []):
        out.append("<h2>Our everyday model</h2>\n<p>Until a local model is good enough for daily work, the studio uses a large hosted model. "
                   "It answered the same test prompts under the same rules, so its work can be compared with the local models below. "
                   "It does not run on the card, so it has no speed or accuracy figures and is not in the charts.</p>\n<ul class=\"bm-cards\">\n")
        out.append(f'<li><a class="pan cut bm-card" href="{model_url(m)}"><span class="in"><span class="bm-badge bm-badge--pass">Everyday</span>'
                   f'<span class="bm-card__name">{escape(m["name"])}</span>'
                   '<span class="bm-card__figs"><span><b>Hosted</b> not on the card</span><span><b>12</b> showcase pages</span></span>'
                   '<span class="bm-card__sub">Runs in Anthropic\'s data centres</span>'
                   f'<span class="bm-card__sub">{escape(m["status"])}</span></span></a></li>\n</ul>\n')
    out.append('<h2 id="all-results">All results</h2>\n')
    out.append('<div class="bm-tools" data-bm-tools hidden>'
               '<span class="bm-tools__k">Sort</span>'
               '<button type="button" class="bm-btn" data-sort="answer" aria-pressed="true">Answer speed</button>'
               '<button type="button" class="bm-btn" data-sort="top" aria-pressed="false">Accuracy</button>'
               '<button type="button" class="bm-btn" data-sort="prompt" aria-pressed="false">Prompt reading</button>'
               '<span class="bm-tools__k">Show</span>'
               f'<button type="button" class="bm-btn" data-show="all" aria-pressed="true">All {len(measured)}</button>'
               f'<button type="button" class="bm-btn" data-show="pass" aria-pressed="false">Pass {len(passing)}</button>'
               f'<button type="button" class="bm-btn" data-show="fail" aria-pressed="false">Fail {len(measured) - len(passing)}</button>'
               '</div>\n<ul class="bm-cards" data-bm-cards>\n')
    for m in sorted(measured, key=lambda m: -m["answer"]):
        out.append(f'<li data-answer="{m["answer"]}" data-top="{m["top"]}" data-prompt="{m["prompt"]}" data-result="{"pass" if m["pass"] else "fail"}">'
                   f'<a class="pan cut bm-card" href="{model_url(m)}"><span class="in">{badge(m)}'
                   f'<span class="bm-card__name">{escape(m["name"])}</span>'
                   f'<span class="bm-card__figs"><span><b>{figure(m, "answer")}</b> tok/s answers</span><span><b>{m["top"]}%</b> same next word</span></span>'
                   f'<span class="bm-card__sub">Reads prompts at {figure(m, "prompt")} tok/s</span>'
                   f'<span class="bm-card__sub">{escape(m["status"])}, {m["kept"]}</span></span></a></li>\n')
    out.append("</ul>\n")

    chart, key = scatter(measured)
    out.append("<h2>Charts</h2>\n")
    out.append(f'<figure class="bm-chart">{chart}<figcaption>Key: click a model</figcaption><ol class="bm-key">{key}</ol></figure>\n')
    out.append(f'<p><img src="{URL}/answer-speed.svg" alt="Bar chart of answer speed in tokens per second for {len(measured)} models; the fastest that pass the accuracy check is Mellum 2.1 12B at 89." width="800"></p>\n')
    out.append(f'<p><img src="{URL}/prompt-speed.svg" alt="Bar chart of prompt reading speed in tokens per second for {len(measured)} models; Gemma 4 E4B and Mellum 2.1 12B read fastest, at about 2,200 and 2,100." width="800"></p>\n')
    out.append(f'<p><img src="{URL}/before-after.svg" alt="Bar chart: Inkling 2 Mini answer writing rose from 12.85 to 16.14 tokens per second, and Mellum 2.1 prompt reading from 1,370 to 2,438." width="800"></p>\n')
    out.append("<p>Inkling 2 Mini wrote answers 26% faster once its attention moved from the processor to the card. Mellum 2.1 read prompts 78% faster with a new way of running its expert layers together; "
               "its plain answer speed did not change (86 before, 82.5 after on that file), and its faster answers come from a small draft helper that guesses ahead (about 90 tokens per second on our showcase tasks).</p>\n")

    out.append("<h2>In the collection, not measured yet</h2>\n<table><thead><tr><th>Model</th><th>File</th><th>Why not yet</th><th>Kept</th></tr></thead><tbody>\n")
    for m in data["not_measured"]:
        size = f", {m['size_gb']:.2f} GB" if m.get("size_gb") else ""
        out.append(f"<tr><td>{escape(m['name'])}</td><td>{escape(m['format'])}{size}</td><td>{escape(m['why'])}</td><td>{m['kept']}</td></tr>\n")
    out.append("</tbody></table>\n")
    out.append("<h2>How these were measured</h2>\n<p>One desktop: an Intel Arc B580 12 GB that also drives the screen, a Ryzen 5 2600 and 16 GB of memory, on Debian 13. "
               "Speeds come from llama.cpp's own benchmark tool at the release precision, averaged over several sessions; the accuracy check runs a standard text through the card and through the processor and compares every word. "
               f"Figures are as recorded up to {escape(data['as_of'])}. Models still marked not yet optimised will change as the work reaches them.</p>\n")
    return "".join(out)


def size_kb(f):
    return f"{f['kb']:,} KB"


def fold(label, f, cls):
    return (f'<details class="bm-text {cls}" data-src="{f["url"]}"><summary>{label} ({size_kb(f)})</summary>'
            f'<p class="bm-text__open"><a href="{f["url"]}">Open as plain text</a></p></details>')


def work_banner(m, sets):
    out = []
    pages = [(s, it) for s in sets for it in s["items"] if it.get("page")]
    if pages:
        out.append('<aside class="pan cut bm-work" aria-labelledby="bm-work-title"><div class="in">'
                   '<h2 class="bm-work__title" id="bm-work-title">See my work here!</h2>'
                   f'<p>The web pages {escape(m["name"])} wrote on our test prompts, exactly as it wrote them. They open in a new tab and run there, locked so they cannot load anything from the internet.</p><ul>')
        for s, it in pages:
            note = it["label"] if it["state"] != "done" else ""
            if it["page"]["outside"]:
                note = (note + "; " if note else "") + "needs an outside library, so parts may not work here"
            out.append(f'<li><a href="{it["page"]["url"]}" target="_blank" rel="noopener">{escape(it["title"])}</a>'
                       + (f' <span class="bm-work__note">{escape(note)}</span>' if note else "") + "</li>")
        out.append("</ul></div></aside>\n")

    return "".join(out)


def what_it_wrote(m, sets, empty="<p>Measured for speed and accuracy only; no test answers were recorded.</p>\n"):
    out = []
    out.append("<h2>What it wrote</h2>\n")
    if not sets:
        out.append(empty)
    for s in sets:
        done = sum(1 for it in s["items"] if it["state"] == "done")
        out.append(f'<h3 id="{s["set"]}">{escape(s["name"])}</h3>\n')
        run = f"Run of {s['date']}. " if s.get("date") else ""
        out.append(f'<p class="bm-run">{run}{escape(s.get("note", ""))}</p>\n')
        if s["set"] == "coding":
            out.append(f"<p><strong>{s.get('passed', done)} of {len(s['items'])} solved.</strong></p>\n")
        elif len(s["items"]) > 1:
            out.append(f"<p><strong>{done} of {len(s['items'])} finished.</strong> Unfinished answers are shown too, as they were left.</p>\n")
        out.append('<div class="bm-outs">\n')
        for it in s["items"]:
            out.append(f'<section class="bm-out bm-out--{it["state"]}" id="{s["set"]}-{it["id"]}">'
                       f'<h4>{escape(it["title"])}</h4>')
            facts = []
            if it.get("tokens"):
                facts.append(f"{it['tokens']:,} tokens")
            if it.get("seconds"):
                facts.append(f"{it['seconds']:,.0f} s")
            out.append(f'<p class="bm-out__meta"><span class="bm-state bm-state--{it["state"]}">{escape(it["label"])}</span>'
                       + (f' {", ".join(facts)}' if facts else "") + "</p>")
            if it.get("credit"):
                src = f' (<a href="{escape(it["source"])}">source</a>)' if it.get("source") else ""
                out.append(f'<p class="bm-out__credit">Prompt: {escape(it["credit"])}{src}</p>')
            if it.get("prompt"):
                out.append(f'<details class="bm-text"><summary>The prompt</summary><pre><code>{escape(it["prompt"])}</code></pre></details>')
            if it.get("shot"):
                sh = it["shot"]
                out.append(f'<p class="bm-out__shot"><img src="{sh["url"]}" width="{sh["width"]}" height="{sh["height"]}" loading="lazy" '
                           f'alt="Screenshot of what {escape(m["name"])} made for {escape(it["title"])}, 8 seconds after opening"></p>')
            if it.get("page"):
                out.append(f'<p class="bm-out__live"><a href="{it["page"]["url"]}" target="_blank" rel="noopener">Open the page it wrote</a></p>')
            if it.get("answer"):
                out.append(fold("The answer", it["answer"], "bm-text--answer"))
            if it.get("thinking"):
                out.append(fold("The thinking", it["thinking"], "bm-text--thinking"))
            out.append("</section>\n")
        out.append("</div>\n")
    return "".join(out)


def reference_page(m, order, sets):
    """A model that did not run on the card: what it wrote on the same prompts, for comparison only."""
    out = [front(m["name"], "Everyday model",
                 "Our everyday model until a local one is good enough: a large hosted model's answers to the same test prompts, to compare with what our local models wrote.",
                 "Everyday model, hosted, not run on the B580", order)]
    out.append(work_banner(m, sets))
    out.append("<p>This model runs in Anthropic's data centres, not on the Intel Arc B580, so it has no speed or accuracy figures "
               "and is not in the cards or charts for the local models. It got the same prompts and the same rules as the local models: one try each, "
               "nothing fixed afterwards.</p>\n")
    out.append(f"<table><tbody><tr><th>Figures from</th><td>{escape(m['source'])}</td></tr></tbody></table>\n")
    out.append(what_it_wrote(m, sets, "<p>No answers recorded yet.</p>\n"))
    return "".join(out)


def model_page(m, order, data, sets):
    best = [b["category"] for b in data["best"] if b["model"] == m["name"]]
    verdict = "Passes" if m["pass"] else "Fails"
    tagline = f"{verdict} the accuracy check: {m['top']}% same next word, {figure(m, 'answer')} tokens per second answering."
    out = [front(m["name"], "Model result", tagline, f"{'Pass' if m['pass'] else 'Fail'}, {m['status']}, {m['kept']}", order)]

    out.append(work_banner(m, sets))
    out.append('<div class="bm-stats">'
               f'<div class="bm-stat"><span class="bm-stat__k">Answer writing</span><b>{figure(m, "answer")}</b><span>tokens per second</span></div>'
               f'<div class="bm-stat"><span class="bm-stat__k">Prompt reading</span><b>{figure(m, "prompt")}</b><span>tokens per second</span></div>'
               f'<div class="bm-stat"><span class="bm-stat__k">Same next word</span><b>{m["top"]}%</b><span>limit 98%</span></div>'
               f'<div class="bm-stat"><span class="bm-stat__k">Accuracy check</span>{badge(m)}</div></div>\n')
    out.append("<table><tbody>"
               f"<tr><th>File</th><td>{escape(m['format'])}, {m['size_gb']:.2f} GB</td></tr>"
               f"<tr><th>Same next word</th><td>{top_text(m)}</td></tr>"
               f"<tr><th>Status</th><td>{escape(m['status'])}</td></tr>"
               f"<tr><th>Kept</th><td>{m['kept']}</td></tr>"
               f"<tr><th>Figures from</th><td>{escape(m['source'])}</td></tr>"
               "</tbody></table>\n")
    if best:
        out.append(f"<p>Best in its category: <strong>{escape(', '.join(best))}</strong>.</p>\n")
    if m.get("approx"):
        out.append("<p>The speeds are approximate: the records give a small range, and the middle is shown.</p>\n")

    out.append(what_it_wrote(m, sets))
    return "".join(out)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--models", default=os.environ.get("ODDLY_MODELS_DIR"),
                        help="the models folder, to mark each model Active or Archived")
    args = parser.parse_args()
    if not args.models or not Path(args.models).is_dir():
        sys.exit("give the models folder with --models or ODDLY_MODELS_DIR")
    data = json.loads(DATA.read_text())
    measured = data["measured"]
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "answer-speed.svg").write_text(bars(measured, "answer", "Answer speed", "Tokens per second while writing a 128-token answer. Longer is faster."))
    (OUT / "prompt-speed.svg").write_text(bars(measured, "prompt", "Prompt reading speed", "Tokens per second while reading a 512-token prompt. Longer is faster."))
    (OUT / "accuracy-speed.svg").unlink(missing_ok=True)  # now drawn inside the page, with links
    (OUT / "before-after.svg").write_text(before_after(data["before_after"]))
    picture = Image.open(PICTURE).convert("RGB")
    picture = picture.resize((1280, round(picture.height * 1280 / picture.width)), Image.LANCZOS)
    picture.save(OUT / "benchmarks.webp", quality=88, method=6)
    data["_picture_height"] = picture.height
    models_dir = Path(args.models)
    for m in measured + data["not_measured"]:
        m["kept"] = status(models_dir, m)
    outputs = json.loads(OUTPUTS.read_text()) if OUTPUTS.exists() else {}
    OLD_PAGE.unlink(missing_ok=True)
    PAGE.write_text(main_page(data))
    MODEL_PAGES.mkdir(exist_ok=True)
    for old in MODEL_PAGES.glob("*.html"):
        old.unlink()
    for order, m in enumerate(sidebar_order(measured), 1):
        (MODEL_PAGES / f"{m['slug']}.html").write_text(model_page(m, order, data, outputs.get(m["slug"], [])))
    for n, m in enumerate(data.get("reference", [])):
        (MODEL_PAGES / f"{m['slug']}.html").write_text(reference_page(m, n, outputs.get(m["slug"], [])))
    kept = sum(1 for m in measured + data["not_measured"] if m["kept"] == "Active")
    print(f"{len(measured)} measured, {len(data['not_measured'])} not measured, {kept} active")


if __name__ == "__main__":
    main()
