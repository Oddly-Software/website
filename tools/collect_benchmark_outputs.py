#!/usr/bin/env python3
"""Copies what each benchmarked model wrote on our test prompts from the Oddly llama repo into the site.

Reads the "outputs" list of each model in tools/benchmarks.json and writes:
- static/site/benchmarks/models/<slug>/<set>-<id>.answer.txt and .thinking.txt: the model's answer and
  its thinking text, exactly as written (served as plain text, never run).
- static/site/benchmarks/models/<slug>/<set>-<id>.webp: a screenshot of the page or picture it made,
  8 seconds after opening. Runs that have no screenshots ("shoot": true) are photographed here with the
  llama repo's own tool (benches/oddly-bench/showcase/shoot_showcase.py, headless Brave through Node).
- tools/benchmark_outputs.json: what was found, read by tools/build_benchmarks.py.

Usage: python3 tools/collect_benchmark_outputs.py --llama /path/to/llama-master
(or set ODDLY_LLAMA_DIR). The llama repo is only read. Run it again after new test runs, then run
tools/build_benchmarks.py.
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageStat

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "tools/benchmarks.json"
MANIFEST = ROOT / "tools/benchmark_outputs.json"
OUT = ROOT / "static/site/benchmarks/models"
URL = "/static/site/benchmarks/models"
SHOT_WIDTH = 960
# Owner decision, 9 December 2026: a page whose screenshot is black or blank failed. Measured as the
# spread of grey levels; the blank ones measured 0 to 8.0, the first with real content 8.8.
BLANK_SPREAD = 8.5
# Kept equal to MODEL_PAGE_POLICY in oddly/site/src/assets.rs: a page a model wrote may run its own
# code but load nothing from anywhere, so it cannot reach other sites or call home.
PAGE_POLICY = ("default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:; "
               "media-src data: blob:; font-src data:; connect-src 'none'; form-action 'none'; base-uri 'none'")
OUTSIDE = re.compile(r"""<(?:script|link)\b[^>]*(?:src|href)\s*=\s*["']?(?:https?:)?//""", re.I)


def read(path):
    return path.read_text(encoding="utf-8", errors="replace") if path.exists() else ""


def run_date(stamp):
    """'20261203-214520' or '2026-12-08T21:06:56+0800' as '3 December 2026'."""
    m = re.match(r"(\d{4})-?(\d{2})-?(\d{2})", stamp or "")
    if not m:
        return ""
    months = ["January", "February", "March", "April", "May", "June", "July", "August",
              "September", "October", "November", "December"]
    return f"{int(m.group(3))} {months[int(m.group(2)) - 1]} {m.group(1)}"


class Writer:
    """Writes one model's files and remembers what it wrote."""

    def __init__(self, slug):
        self.slug = slug
        self.dir = OUT / slug
        if self.dir.exists():
            shutil.rmtree(self.dir)
        self.dir.mkdir(parents=True)

    def text(self, name, text):
        if not text.strip():
            return None
        (self.dir / name).write_text(text, encoding="utf-8")
        return {"url": f"{URL}/{self.slug}/{name}", "kb": max(1, round(len(text.encode()) / 1024))}

    def page(self, name, html):
        """The page as the model wrote it, with the locked-down policy put first in its head."""
        if not html or not html.strip():
            return None
        meta = f'<meta http-equiv="content-security-policy" content="{PAGE_POLICY}">'
        m = re.search(r"<head[^>]*>", html, re.I)
        html = html[:m.end()] + meta + html[m.end():] if m else meta + html
        (self.dir / "pages").mkdir(exist_ok=True)
        (self.dir / "pages" / name).write_text(html, encoding="utf-8")
        return {"url": f"{URL}/{self.slug}/pages/{name}", "outside": bool(OUTSIDE.search(html))}

    def shot(self, name, png):
        if not png or not png.exists():
            return None
        image = Image.open(png).convert("RGB")
        if image.width > SHOT_WIDTH:
            image = image.resize((SHOT_WIDTH, round(image.height * SHOT_WIDTH / image.width)), Image.LANCZOS)
        image.save(self.dir / name, quality=80, method=6)
        spread = ImageStat.Stat(image.convert("L")).stddev[0]
        return {"url": f"{URL}/{self.slug}/{name}", "width": image.width, "height": image.height,
                "blank": spread < BLANK_SPREAD}


def outcome(finish, answer, limit):
    """How an answer ended, in plain words, and whether it is complete."""
    if finish == "stop":
        return "Complete", "done"
    if answer.strip():
        return (f"Cut off at the {limit:,}-token limit" if limit else "Cut off"), "cut"
    return ("Ran out of room while thinking: no answer" if limit else "No answer"), "none"


def showcase_prompts(llama):
    manifest = json.loads((llama / "benches/oddly-bench/showcase/showcase.json").read_text())
    prompts = {}
    for q in manifest["prompts"]:
        own = q["credit"].startswith("Oddly") or "Oddly wording" in q["credit"]
        text = read(llama / "benches/oddly-bench/showcase/prompts" / f"{q['id']}.txt").strip() if own else ""
        prompts[q["id"]] = {"title": q["title"], "credit": q["credit"], "source": q.get("source", ""), "prompt": text}
    return [q["id"] for q in manifest["prompts"]], prompts


def item(set_name, pid, info, w, answer, thinking, finish, limit, tokens=None, seconds=None, shot=None, verdict=None, page=None):
    label, state = outcome(finish, answer, limit)
    if verdict:
        label = verdict
    shot_file = w.shot(f"{set_name}-{pid}.webp", shot)
    if shot_file and shot_file["blank"]:
        label, state = "Failed: the page stayed black or blank", "fail"
    return {
        "id": pid, **info, "state": state, "label": label, "tokens": tokens, "seconds": seconds,
        "answer": w.text(f"{set_name}-{pid}.answer.txt", answer),
        "thinking": w.text(f"{set_name}-{pid}.thinking.txt", thinking),
        "shot": shot_file,
        "page": w.page(f"{pid}.html", page),
    }


def bench_showcase(llama, spec, w):
    """A run folder from run_showcase.py: <id>.json, .raw.md, .reasoning.md, <id>-8s.png."""
    run = llama / spec["dir"]
    meta = json.loads((run / "run.json").read_text())
    limit = int(meta["max_tokens"])
    order, prompts = showcase_prompts(llama)
    items = []
    for pid in order:
        if not (run / f"{pid}.json").exists():
            continue
        r = json.loads((run / f"{pid}.json").read_text())
        items.append(item("showcase", pid, prompts[pid], w, read(run / f"{pid}.raw.md"), read(run / f"{pid}.reasoning.md"),
                          r["finish_reason"], limit, r["usage"]["completion_tokens"], r["wall_s"], run / f"{pid}-8s.png",
                          page=read(run / f"{pid}.html")))
    return {"date": run_date(meta["started"]), "limit": limit, "items": items}


def results_showcase(llama, spec, w):
    """A results.json from the research scripts: one entry per prompt with text and maybe reasoning."""
    meta = json.loads((llama / spec["file"]).read_text())
    limit = int(meta["max_tokens"])
    order, prompts = showcase_prompts(llama)
    shots = {}
    tmp = Path(tempfile.mkdtemp(prefix="oddly-shots-"))
    sys.path.insert(0, str(llama / "benches/oddly-bench/showcase"))
    import run_showcase  # the llama repo's own page extraction, so pages match its gallery
    deliver = {q["id"]: q["deliver"] for q in json.loads((llama / "benches/oddly-bench/showcase/showcase.json").read_text())["prompts"]}
    pages = {}
    for r in meta["results"]:
        page, _ = run_showcase.extract(r.get("text", ""), deliver[r["id"]])
        if page:
            pages[r["id"]] = page
            (tmp / f"{r['id']}.html").write_text(page, encoding="utf-8")
    if spec.get("shoot") and pages:
        subprocess.run([sys.executable, str(llama / "benches/oddly-bench/showcase/shoot_showcase.py"), str(tmp)],
                       cwd=llama / "benches/oddly-bench/showcase", check=True, timeout=1200)
        shots = {p.name[:-len("-8s.png")]: p for p in tmp.glob("*-8s.png")}
    by_id = {r["id"]: r for r in meta["results"]}
    items = []
    for pid in order:
        r = by_id.get(pid)
        if not r:
            continue
        items.append(item("showcase", pid, prompts[pid], w, r.get("text", ""), r.get("reasoning", ""), r["finish_reason"],
                          limit, r.get("predicted_n") or r.get("answer_tokens"), r.get("wall_s"), shots.get(pid),
                          page=pages.get(pid) if spec.get("pages", True) else None))
    shutil.rmtree(tmp)
    return {"date": run_date(meta["started"]), "limit": limit, "items": items}


def bench_quickset(llama, spec, w):
    """A run folder from run_quickset.py: summary.json, <id>.raw.md, <id>.reasoning.md."""
    run = llama / spec["dir"]
    summary = json.loads((run / "summary.json").read_text())
    limit = int(summary["settings"]["max_tokens"])
    problems = {p["id"]: p for p in json.loads((llama / "benches/oddly-bench/quickset/quickset.json").read_text())["problems"]}
    items = []
    for p in summary["problems"]:
        info = problems.get(p["id"], {})
        title = info.get("title", p["id"])
        where = {"atcoder": "AtCoder", "leetcode": "LeetCode"}.get(info.get("platform", ""), info.get("platform", ""))
        verdict = {"pass": f"Pass: {p['tests_passed']} of {p['tests']} tests"}.get(p["verdict"])
        if not verdict:
            verdict = "No code: ran out of room while thinking" if p["verdict"] == "no code" and p["finish_reason"] == "length" else p["verdict"].capitalize()
        info = {"title": title, "credit": f"{p['difficulty'].capitalize()}, from {where} via LiveCodeBench", "source": "", "prompt": ""}
        it = item("coding", p["id"], info, w, read(run / f"{p['id']}.raw.md"), read(run / f"{p['id']}.reasoning.md"),
                  p["finish_reason"], limit, p.get("tokens"), p.get("wall_s"), verdict=verdict)
        it["state"] = "done" if p["verdict"] == "pass" else "none"
        items.append(it)
    return {"date": run_date(summary["started"]), "limit": limit, "passed": summary["passed"], "items": items}


def chat_openai(llama, spec, w):
    """One saved chat reply from llama-server's OpenAI-style answer."""
    d = json.loads((llama / spec["file"]).read_text())
    choice = d["choices"][0]
    msg = choice["message"]
    info = {"title": spec["title"], "credit": spec.get("credit", ""), "source": "", "prompt": ""}
    it = item("chat", spec["id"], info, w, msg.get("content", ""), msg.get("reasoning_content", ""), choice["finish_reason"], 0,
              d.get("usage", {}).get("completion_tokens"))
    return {"date": run_date(spec.get("date", "")), "limit": 0, "items": [it]}


def chat_log(llama, spec, w):
    """The text log of a two-question chat check (u6-bonsai-decode): first answer, then SECOND TIMINGS, second answer."""
    text = read(llama / spec["file"])
    first = re.search(r"REASONING_CHARS \d+\n(.*?)\n(?:code ran[^\n]*\n)?SECOND TIMINGS", text, re.S)
    second = re.search(r"SECOND TIMINGS [^\n]*\n(.*)", text, re.S)
    items = []
    for (pid, title), found in zip(spec["questions"], (first, second)):
        answer = found.group(1).strip() + "\n" if found else ""
        info = {"title": title, "credit": spec.get("credit", ""), "source": "", "prompt": ""}
        items.append(item("chat", pid, info, w, answer, "", "stop" if answer else "length", 0))
    return {"date": run_date(spec.get("date", "")), "limit": 0, "items": items}


KINDS = {"bench-showcase": bench_showcase, "results-showcase": results_showcase, "bench-quickset": bench_quickset,
         "chat-openai": chat_openai, "chat-log": chat_log}
SETS = {"showcase": "Showcase prompts", "coding": "Coding problems", "chat": "Chat questions"}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--llama", default=os.environ.get("ODDLY_LLAMA_DIR"), help="the Oddly llama repo (llama-master)")
    args = parser.parse_args()
    if not args.llama or not Path(args.llama).is_dir():
        sys.exit("give the Oddly llama repo with --llama or ODDLY_LLAMA_DIR")
    llama = Path(args.llama)
    data = json.loads(DATA.read_text())
    manifest = {}
    for m in data["measured"] + data.get("reference", []):
        sets = []
        if m.get("outputs"):
            w = Writer(m["slug"])
            for spec in m["outputs"]:
                found = KINDS[spec["kind"]](llama, spec, w)
                found.update({"set": spec["set"], "name": SETS[spec["set"]], "note": spec.get("note", "")})
                sets.append(found)
        elif (OUT / m["slug"]).exists():
            shutil.rmtree(OUT / m["slug"])
        manifest[m["slug"]] = sets
        print(f"{m['name']}: {sum(len(s['items']) for s in sets)} outputs")
    MANIFEST.write_text(json.dumps(manifest, indent=1, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
