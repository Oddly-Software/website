#!/usr/bin/env python3
"""Writes the Oddly llama Benchmarks page from tools/benchmarks.json.

Writes:
- content/llama/benchmarks.md: the page, with every model marked Active (its file is in the
  models folder) or Archived (its file has been removed; its results stay).
- static/site/benchmarks/*.svg: four charts drawn as an old computer screen, so they read the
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
PAGE = ROOT / "content/llama/benchmarks.md"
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


def scatter(models):
    x0, x1, y0, y1 = 90, 760, 100, 470
    lo, hi, smax = 92.0, 100.0, 100.0

    def px(v):
        return x0 + (x1 - x0) * v / smax

    def py(v):
        return y1 - (y1 - y0) * (v - lo) / (hi - lo)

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
    for m in models:
        x, y = px(m["answer"]), py(m["top"])
        colour = PASS if m["pass"] else FAIL
        anchor = m.get("anchor", "start")
        body.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="7" fill="{colour}" stroke="{SCREEN}" stroke-width="2"/>'
                    f'<text x="{x + m.get("dx", 12):.1f}" y="{y + m.get("dy", 4):.1f}" fill="{TEXT}" font-size="13" text-anchor="{anchor}">{escape(m["short"])}</text>\n')
    height = y1 + 100
    body.append(legend(height - 24))
    return svg(height, "Accuracy against speed", "Up is more faithful, right is faster. The best models sit above the line and to the right.", "".join(body))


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


def page(data, models_dir):
    measured = data["measured"]
    for m in measured + data["not_measured"]:
        m["kept"] = status(models_dir, m)
    passing = [m for m in measured if m["pass"]]
    failing = [m for m in measured if not m["pass"]]
    lines = [
        "+++",
        'title = "Benchmarks"',
        'kind = "Results"',
        'tagline = "Every model we have run on the Intel Arc B580: how fast it reads and answers, and whether it stays accurate."',
        f'status = "Updated {data["as_of"]}"',
        "order = 3",
        "+++",
        f"![Oddly llama: A.I Model Benchmarks, over a 1970s science fiction control room]({URL}/benchmarks.webp)",
        "",
        "Every model in our collection that has been run on the card, measured the same way on the same desktop. "
        f"{len(passing)} of the {len(measured)} measured models pass our accuracy check; the other {len(failing)} give answers that drift too far from a careful run on the processor, which is the main problem we are working on.",
        "",
        "Speeds are tokens per second (a token is a word or part of a word): **prompt reading** is how fast the card takes in a 512-token prompt, **answer writing** how fast it writes a 128-token answer. "
        "**Accuracy** compares the card with a slow, exact run of the same file on the processor: to pass, the card must pick the same next word at least 98% of the time and stay close in how sure it is of each word.",
        "",
        "A model marked **Archived** has had its file removed from our collection; its results stay here. **Active** models are still on disk.",
        "",
        "## Best in each category",
        "",
        "Chosen only from models that pass the accuracy check.",
        "",
        "| Category | Model | Why |",
        "|---|---|---|",
    ]
    for b in data["best"]:
        lines.append(f"| {b['category']} | **{b['model']}** | {b['why']} |")
    lines += [
        "",
        "## Charts",
        "",
        f"![Bar chart of answer speed in tokens per second for {len(measured)} models; the fastest that pass the accuracy check is Mellum 2.1 12B at 89.]({URL}/answer-speed.svg)",
        "",
        f"![Bar chart of prompt reading speed in tokens per second for {len(measured)} models; Gemma 4 E4B and Mellum 2.1 12B read fastest, at about 2,200 and 2,100.]({URL}/prompt-speed.svg)",
        "",
        f"![Scatter chart of each model's answer speed against how often it picks the same next word as the processor run, with the 98% limit marked.]({URL}/accuracy-speed.svg)",
        "",
        f"![Bar chart: Inkling 2 Mini answer writing rose from 12.85 to 16.14 tokens per second, and Mellum 2.1 prompt reading from 1,370 to 2,438.]({URL}/before-after.svg)",
        "",
        "Inkling 2 Mini wrote answers 26% faster once its attention moved from the processor to the card. Mellum 2.1 read prompts 78% faster with a new way of running its expert layers together; "
        "its plain answer speed did not change (86 before, 82.5 after on that file), and its faster answers come from a small draft helper that guesses ahead (about 90 tokens per second on our showcase tasks).",
        "",
        "## All results",
        "",
        "| Model | File | Prompt reading | Answer writing | Same next word | Accuracy | Status | Kept |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for m in sorted(measured, key=lambda m: (not m["pass"], -m["answer"])):
        verdict = "Pass" if m["pass"] else "Fail"
        top = f"{m['top']:.2f}%".replace(".00%", "%")
        if m.get("note"):
            top += f" ({m['note']})"
        about = "about " if m.get("approx") else ""
        lines.append(f"| {m['name']} | {m['format']}, {m['size_gb']:.2f} GB | {about}{num(m['prompt'])} | {about}{num(m['answer'])} | {top} | {verdict} | {m['status']} | {m['kept']} |")
    lines += [
        "",
        "## In the collection, not measured yet",
        "",
        "| Model | File | Why not yet | Kept |",
        "|---|---|---|---|",
    ]
    for m in data["not_measured"]:
        size = f", {m['size_gb']:.2f} GB" if m.get("size_gb") else ""
        lines.append(f"| {m['name']} | {m['format']}{size} | {m['why']} | {m['kept']} |")
    lines += [
        "",
        "## How these were measured",
        "",
        "One desktop: an Intel Arc B580 12 GB that also drives the screen, a Ryzen 5 2600 and 16 GB of memory, on Debian 13. "
        "Speeds come from llama.cpp's own benchmark tool at the release precision, averaged over several sessions; the accuracy check runs a standard text through the card and through the processor and compares every word. "
        f"Figures are as recorded up to {data['as_of']}. Models still marked not yet optimised will change as the work reaches them.",
        "",
    ]
    return "\n".join(lines)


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
    (OUT / "accuracy-speed.svg").write_text(scatter(measured))
    (OUT / "before-after.svg").write_text(before_after(data["before_after"]))
    picture = Image.open(PICTURE).convert("RGB")
    picture = picture.resize((1280, round(picture.height * 1280 / picture.width)), Image.LANCZOS)
    picture.save(OUT / "benchmarks.webp", quality=88, method=6)
    PAGE.write_text(page(data, Path(args.models)))
    kept = sum(1 for m in measured + data["not_measured"] if m["kept"] == "Active")
    print(f"{len(measured)} measured, {len(data['not_measured'])} not measured, {kept} active")


if __name__ == "__main__":
    main()
