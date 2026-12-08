"""Build mock-ups 13-16: the zine look (10 and 12) with the owner's chosen sections,
touches and four top-banner styles. Run: python3 build_round5.py"""
from pathlib import Path

HERE = Path(__file__).parent

THEMES = {
    "night": dict(bg="#12142b", panel="#1c1f42", panel2="#232752", edge="#05060f", text="#f4eee6",
                  muted="#b2b5d8", bw="3px", sh1="#05060f", sh2="#05060f", sh3="#05060f",
                  banner="linear-gradient(180deg, #2a1d55 0%, #6a2560 58%, #e8336f 100%)"),
    "dark": dict(bg="#0e0f12", panel="#17191e", panel2="#1f2228", edge="#f2efe8", text="#f2efe8",
                 muted="#a9a8a2", bw="2px", sh1="#ffc23d", sh2="#ff6a3d", sh3="#e8336f",
                 banner="#17191e"),
    "cream": dict(bg="#fff4dc", panel="#fffaf0", panel2="#fbeccc", edge="#14110d", text="#1b1712",
                  muted="#5e554a", bw="3px", sh1="#14110d", sh2="#14110d", sh3="#14110d",
                  banner="linear-gradient(180deg, #2a1d55 0%, #6a2560 58%, #e8336f 100%)",
                  btn="#fffaf0", acc="#b4361a", acc2="#b4361a"),
    "lavender": dict(bg="#eeeaf8", panel="#ffffff", panel2="#f3f0fb", edge="#1a1838", text="#1a1838",
                     muted="#55527a", bw="3px", sh1="#1a1838", sh2="#1a1838", sh3="#1a1838",
                     banner="linear-gradient(180deg, #2a1d55 0%, #6a2560 58%, #e8336f 100%)",
                     btn="#ffffff", acc="#a3245a", acc2="#a3245a"),
}
for t in ("night", "dark"):
    THEMES[t].update(btn=THEMES[t]["text"], acc="#ffc23d", acc2="#ff6a3d")

CSS = """
:root { --bg:%(bg)s; --panel:%(panel)s; --panel2:%(panel2)s; --edge:%(edge)s; --text:%(text)s; --muted:%(muted)s;
  --bw:%(bw)s; --sh1:%(sh1)s; --sh2:%(sh2)s; --sh3:%(sh3)s; --banner:%(banner)s; --btn:%(btn)s; --acc:%(acc)s; --acc2:%(acc2)s;
  --y:#ffc23d; --o:#ff6a3d; --p:#e8336f; --mono:'JetBrains Mono', monospace; --head:'Archivo Black', sans-serif; }
* { box-sizing:border-box; margin:0; }
body { background:var(--bg); color:var(--text); font:17px/1.65 Lexend, sans-serif; }
a { color:inherit; text-decoration:none; }
.wrap { max-width:1180px; margin:0 auto; padding:0 32px; }
.box { border:var(--bw) solid var(--edge); border-radius:14px; background:var(--panel); box-shadow:6px 6px 0 var(--sh1);
  transition:transform .12s ease, box-shadow .12s ease; position:relative; }
.box.s2 { box-shadow:6px 6px 0 var(--sh2); } .box.s3 { box-shadow:6px 6px 0 var(--sh3); }
a.box:hover, .box.hover { transform:translate(-3px,-3px); box-shadow:10px 10px 0 var(--sh1); }
.btn { display:inline-block; border:var(--bw) solid var(--edge); padding:11px 20px; border-radius:10px; font:700 14px var(--mono);
  background:var(--btn); color:#111; box-shadow:5px 5px 0 var(--sh1); transition:transform .08s, box-shadow .08s; }
.btn.p { background:var(--y); }
.btn:active { transform:translate(4px,4px); box-shadow:1px 1px 0 var(--sh1); }
header { display:flex; align-items:center; gap:22px; padding:22px 0; }
header img { height:48px; display:block; }
nav { display:flex; gap:8px; font:700 12px var(--mono); }
nav a { border:var(--bw) solid var(--edge); background:var(--panel); padding:7px 12px; border-radius:8px; }
nav a.on { background:var(--y); color:#111; box-shadow:3px 3px 0 var(--sh1); }
.ext { margin-left:auto; display:flex; gap:8px; font:700 12px var(--mono); }
.ext a { padding:8px 12px; border-radius:8px; border:var(--bw) solid var(--edge); }
.ext a.d { background:#5865f2; color:#fff; } .ext a.s { background:var(--o); color:#111; }
.kick { font:700 13px var(--mono); color:var(--acc); }
h1 { font:400 60px/0.98 var(--head); letter-spacing:-1px; text-transform:uppercase; margin-top:12px; }
h1 span { color:var(--acc); }
h2 { font:400 32px var(--head); text-transform:uppercase; display:flex; align-items:baseline; gap:14px; margin-bottom:22px; }
h2 small { font:700 13px var(--mono); color:var(--muted); text-transform:none; }
h2 a { margin-left:auto; font:700 13px var(--mono); color:var(--acc); text-transform:none; }
section { margin:64px 0; }
.sticker { position:absolute; font:400 13px var(--head); padding:6px 12px; border:var(--bw) solid var(--edge); border-radius:8px;
  background:var(--y); color:#111; transform:rotate(-6deg); box-shadow:3px 3px 0 var(--sh1); z-index:3; text-transform:uppercase; }
.sticker.r { transform:rotate(5deg); background:var(--p); color:#fff; }
.sticker.o { background:var(--o); }
.banner { border:var(--bw) solid var(--edge); border-radius:18px; box-shadow:10px 10px 0 var(--sh2); background:var(--banner);
  position:relative; overflow:hidden; margin:22px 0 10px; }
.banner .sun { position:absolute; right:60px; bottom:-110px; width:360px; height:360px; border-radius:50%%;
  background:linear-gradient(180deg, var(--y), var(--o) 60%%, var(--p)); -webkit-mask:repeating-linear-gradient(180deg,#000 0 26px,transparent 26px 34px); opacity:.95; }
.banner .in { position:relative; padding:52px; display:grid; grid-template-columns:1.25fr 1fr; gap:40px; align-items:center; }
.banner p { font-size:18px; margin-top:16px; max-width:520px; }
.banner .btns { margin-top:24px; display:flex; gap:12px; }
.tilt { border:var(--bw) solid var(--edge); border-radius:12px; overflow:hidden; transform:rotate(2.5deg); box-shadow:6px 6px 0 var(--sh3); position:relative; }
.tilt img { width:100%%; display:block; image-rendering:pixelated; }
.logo-banner { text-align:center; padding:10px 0 46px; position:relative; }
.logo-banner video { width:760px; max-width:100%%; display:block; margin:0 auto -40px; }
.logo-banner h1 { font-size:48px; }
.logo-banner p { margin:14px auto 0; }
.logo-banner .btns { justify-content:center; }
.thumb { aspect-ratio:16/9; border-bottom:var(--bw) solid var(--edge); position:relative; overflow:hidden; display:flex; align-items:flex-end; padding:16px; }
.thumb img { position:absolute; inset:0; width:100%%; height:100%%; object-fit:cover; image-rendering:pixelated; filter:brightness(.7); }
.thumb b { position:relative; font:400 26px/1.02 var(--head); text-transform:uppercase; color:#fff; text-shadow:3px 3px 0 #000; -webkit-text-stroke:1px #000; }
.thumb b span { color:var(--acc); }
.thumb .dur { position:absolute; right:10px; bottom:10px; background:#000; color:#fff; font:700 12px var(--mono); padding:2px 6px; border-radius:4px; }
.thumb .play { position:absolute; left:50%%; top:50%%; width:74px; height:74px; margin:-37px 0 0 -37px; border-radius:50%%; background:var(--y); border:3px solid #000; box-shadow:4px 4px 0 #000; }
.thumb .play::after { content:""; position:absolute; left:28px; top:20px; border-left:24px solid #000; border-top:16px solid transparent; border-bottom:16px solid transparent; }
.g-code { background:#0b0c1a; } .g-code pre { position:absolute; inset:14px; font:13px/1.5 var(--mono); color:#6f73a8; }
.g-sun { background:linear-gradient(180deg,#2a1d55,#e8336f); }
.vids { display:grid; grid-template-columns:repeat(3,1fr); gap:24px; }
.vids .box { overflow:hidden; }
.vids .meta { padding:14px 16px 16px; }
.vids h3 { font-size:17px; font-weight:600; line-height:1.35; }
.vids small { font:12px var(--mono); color:var(--muted); }
.cards { display:grid; grid-template-columns:repeat(4,1fr); gap:24px; }
.card { padding:22px; border-top:10px solid var(--y); }
.card.c2 { border-top-color:var(--o); } .card.c3 { border-top-color:var(--p); }
.card .st { font:700 11px var(--mono); color:var(--muted); }
.card h3 { font:400 22px/1.1 var(--head); text-transform:uppercase; margin:10px 0 8px; }
.card p { font-size:15px; color:var(--muted); }
.card .sticker { top:-18px; right:-10px; }
.now { display:grid; grid-template-columns:200px 1fr; gap:0; overflow:hidden; }
.now .lab { background:var(--y); color:#111; font:400 22px/1.05 var(--head); text-transform:uppercase; padding:22px; border-right:var(--bw) solid var(--edge); }
.now .lab small { display:block; font:700 12px var(--mono); margin-top:8px; }
.now ul { list-style:none; padding:18px 24px; display:grid; grid-template-columns:repeat(3,1fr); gap:18px; font-size:15px; }
.now li b { display:block; font:700 12px var(--mono); color:var(--acc); }
.console { background:#07081a; border:var(--bw) solid var(--edge); border-radius:12px; box-shadow:6px 6px 0 var(--sh3); padding:22px 24px; font:14px/1.9 var(--mono); color:#c9cbe8; position:relative; }
.console .t { color:var(--muted); border-bottom:1px dashed #3a3f78; padding-bottom:8px; margin-bottom:10px; }
.console b { color:var(--acc); font-weight:700; } .console i { color:var(--p); font-style:normal; } .console u { color:#5ad19a; text-decoration:none; }
.results { display:grid; grid-template-columns:1.6fr 1fr; gap:24px; }
.chart { padding:26px 28px; }
.chart h3 { font:400 20px var(--head); text-transform:uppercase; margin-bottom:4px; }
.chart .sub { font:12px var(--mono); color:var(--muted); margin-bottom:18px; }
.bar { display:grid; grid-template-columns:230px 1fr 70px; gap:14px; align-items:center; margin:10px 0; font-size:14px; }
.bar .track { height:26px; background:var(--panel2); border-radius:6px; border:2px solid var(--edge); overflow:hidden; }
.bar .fill { height:100%%; background:linear-gradient(90deg,var(--y),var(--o)); border-right:2px solid var(--edge); }
.bar .fill.b { background:linear-gradient(90deg,var(--o),var(--p)); }
.bar .v { font:700 13px var(--mono); text-align:right; }
.side { padding:26px 28px; display:flex; flex-direction:column; gap:12px; }
.side .row { display:flex; justify-content:space-between; border-bottom:1px dashed #3a3f78; padding-bottom:10px; font-size:15px; }
.side .row b { font:700 13px var(--mono); color:var(--acc); }
.two { display:grid; grid-template-columns:1.6fr 1fr; gap:24px; }
.post { display:grid; grid-template-columns:120px 1fr; gap:16px; padding:16px 20px; margin-bottom:12px; align-items:center; }
.post time { font:700 12px var(--mono); color:var(--muted); }
.post h3 { font-size:17px; font-weight:600; }
.post .tag { font:700 12px var(--mono); color:var(--acc2); }
.post .sticker { right:-12px; top:-14px; }
.follow { padding:24px; }
.follow h3, .lab-card h3, .support h3 { font:400 22px var(--head); text-transform:uppercase; margin-bottom:8px; }
.follow p, .lab-card p, .support p { font-size:15px; color:var(--muted); margin-bottom:14px; }
.follow .links { display:grid; gap:10px; }
.follow .links a { border:var(--bw) solid var(--edge); border-radius:10px; padding:10px 14px; font:700 13px var(--mono); display:flex; justify-content:space-between; background:var(--panel2); }
.lab-card { padding:26px 28px; display:grid; grid-template-columns:1fr 1fr; gap:24px; }
.spec { font:13px/2 var(--mono); }
.spec span { color:var(--muted); display:inline-block; width:110px; }
.support { padding:26px 28px; }
.support .btns { display:flex; gap:10px; flex-wrap:wrap; }
.support .btn.d { background:#5865f2; color:#fff; } .support .btn.k { background:var(--p); color:#fff; }
.about-anim video { width:100%%; display:block; border-radius:10px; background:#000; }
footer { margin:60px 0 40px; font:700 12px var(--mono); color:var(--muted); display:flex; justify-content:space-between; }
.banner { color:#f4eee6; } .banner .kick, .banner h1 span, .thumb b span { color:var(--y); }
"""

NAV = """<header>
  <img src="assets/oddly_horizontal_dark_clear.svg" alt="Oddly Software">
  <nav><a class="on" href="#">HOME</a><a href="#">PROJECTS</a><a href="#">VIDEOS</a><a href="#">RESULTS</a><a href="#">DEV LOG</a><a href="#">HOMELAB</a></nav>
  <div class="ext"><a class="d" href="#">DISCORD</a><a class="s" href="#">SUPPORT</a></div>
</header>"""

INTRO = "Oddly Software builds Nup, a low-poly cycle kart racer, the tools that make it, and fast AI engines for Intel Arc graphics cards."
BTNS = '<div class="btns"><a class="btn p" href="#">SEE PROJECTS</a><a class="btn" href="#">WATCH VIDEOS</a></div>'

CONSOLE = """<div class="console"><span class="sticker r" style="top:-16px;right:-12px">LIVE</span>
  <div class="t">&gt; now --this-week</div>
  <u>[running]</u> Gemma 4 12B with its speed-up helper on Arc<br>
  <u>[running]</u> Nup: salvage-yard kart parts<br>
  <b>[next]</b>    Oddly-ASM: first matrix routine<br>
  <i>[done]</i>    Weight conversion in slices<br>
  <span style="color:var(--muted)">updated 8 Dec 2026 / sample</span></div>"""

def banner(kind):
    if kind == "headline":
        return f"""<div class="banner"><div class="sun"></div><div class="in">
  <div><span class="kick">&gt; independent studio_</span><h1>Odd little games, tools &amp; <span>local AI</span></h1><p>{INTRO}</p>{BTNS}</div>
  <div class="tilt"><span class="sticker" style="top:12px;left:12px">IN DEVELOPMENT</span><img src="assets/nup.png" alt=""></div>
</div></div>"""
    if kind == "logo":
        return f"""<div class="banner"><div class="logo-banner">
  <video src="assets/idle.webm" poster="assets/still.png" autoplay muted loop playsinline></video>
  <h1>Odd little games, tools &amp; <span>local AI</span></h1><p>{INTRO}</p>{BTNS}
</div></div>"""
    if kind == "video":
        return f"""<div class="banner"><div class="in">
  <div><span class="kick">&gt; latest video / 8 dec 2026</span><h1 style="font-size:52px">Gemma 4 12B on <span>one Arc card</span></h1><p>A 12 billion parameter model and its small speed-up helper, running at home on an Intel Arc graphics card. Sample title.</p>
  <div class="btns"><a class="btn p" href="#">WATCH NOW</a><a class="btn" href="#">ALL VIDEOS</a></div></div>
  <div class="box s3" style="overflow:hidden;transform:rotate(-1.5deg)"><span class="sticker" style="top:12px;left:12px">NEW</span><div class="thumb g-sun" style="border:0"><span class="play"></span><b>Gemma 4 12B<br><span>on one Arc</span></b><span class="dur">18:42</span></div></div>
</div></div>"""
    if kind == "console":
        return f"""<div class="banner"><div class="in">
  <div><span class="kick">&gt; independent studio_</span><h1>Odd little games, tools &amp; <span>local AI</span></h1><p>{INTRO}</p>{BTNS}</div>
  {CONSOLE}
</div></div>"""
    raise ValueError(kind)

NOW = """<section><div class="box now s2"><div class="lab">Now working on<small>THIS WEEK</small></div><ul>
  <li><b>ODDLY LLAMA</b>Gemma 4 12B with its speed-up helper on one Arc card</li>
  <li><b>NUP</b>Salvage-yard kart parts and how they wear</li>
  <li><b>ODDLY-ASM</b>The first matrix routine, written by hand</li>
</ul></div></section>"""

VIDEOS = """<section><h2>Latest videos <small>// sample</small><a href="#">ALL VIDEOS &#8594;</a></h2><div class="vids">
  <a class="box s1" href="#"><div class="thumb g-sun"><b>Gemma 4 12B<br><span>on one Arc</span></b><span class="dur">18:42</span></div><div class="meta"><h3>Gemma 4 12B on one Intel Arc card, with its speed-up helper</h3><small>8 Dec 2026</small></div></a>
  <a class="box s2 hover" href="#"><div class="thumb"><img src="assets/nup.png" alt=""><b>A kart from<br><span>scrap</span></b><span class="dur">12:05</span></div><div class="meta"><h3>Building a cycle kart from salvage-yard parts in Nup</h3><small>1 Dec 2026</small></div></a>
  <a class="box s3" href="#"><div class="thumb g-code"><pre>vmovdqu ymm0, [rsi]
vpdpbusd ymm1, ymm0, [rdx]
add rsi, 32
dec rcx
jnz .loop</pre><b>AI engine in<br><span>assembly?!</span></b><span class="dur">24:10</span></div><div class="meta"><h3>Why write an AI engine in assembly?</h3><small>24 Nov 2026</small></div></a>
</div></section>"""

PROJECTS = """<section><h2>Projects <small>// 4 active</small></h2><div class="cards">
  <a class="box card" href="#"><span class="sticker">WIP</span><span class="st">GAME / IN DEVELOPMENT</span><h3>Nup</h3><p>A cosy online cycle kart builder and racer, in low-poly 3D.</p></a>
  <a class="box card c2 s2" href="#"><span class="sticker r">ARC</span><span class="st">AI ENGINE / RESEARCH</span><h3>Oddly llama</h3><p>Large AI models running fast on Intel Arc cards at home.</p></a>
  <a class="box card c3 s3" href="#"><span class="st">AI ENGINE / STARTED</span><h3>Oddly-ASM</h3><p>An AI engine for Intel Arc, written in assembly.</p></a>
  <a class="box card" href="#"><span class="st">TOOLS / IN DEVELOPMENT</span><h3>Nup tools</h3><p>The modelling, painting and sound tools behind Nup.</p></a>
</div></section>"""

RESULTS = """<section><h2>Test results <small>// how fast it runs</small><a href="#">ALL RESULTS &#8594;</a></h2><div class="results">
  <div class="box chart s2"><span class="sticker o" style="top:-16px;right:20px">SAMPLE NUMBERS</span><h3>Words per second, higher is better</h3><div class="sub">Gemma 4 12B / same prompt on every card</div>
    <div class="bar"><span>Desktop Arc + helper</span><div class="track"><div class="fill" style="width:86%"></div></div><span class="v">00.0</span></div>
    <div class="bar"><span>Desktop Arc</span><div class="track"><div class="fill" style="width:62%"></div></div><span class="v">00.0</span></div>
    <div class="bar"><span>Polaris 8 GB</span><div class="track"><div class="fill b" style="width:38%"></div></div><span class="v">00.0</span></div>
    <div class="bar"><span>Arc A310 4 GB</span><div class="track"><div class="fill b" style="width:21%"></div></div><span class="v">00.0</span></div>
  </div>
  <div class="box side s3"><h3 style="font:400 20px var(--head);text-transform:uppercase">Best this month</h3>
    <div class="row"><span>Fastest on 16 GB</span><b>Gemma 4 12B</b></div>
    <div class="row"><span>Fastest on 4 GB</span><b>[sample]</b></div>
    <div class="row"><span>Most memory saved</span><b>Slice convert</b></div>
    <a class="btn p" href="#" style="align-self:flex-start;margin-top:6px">OPEN THE CHART</a></div>
</div></section>"""

def devlog_follow(about_anim):
    side = """<div class="box follow s2"><h3>Follow along</h3><p>New posts and videos, however you like to get them.</p><div class="links">
    <a href="#">RSS FEED <span>&#8599;</span></a><a href="#">YOUTUBE <span>&#8599;</span></a><a href="#">GITHUB <span>&#8599;</span></a><a href="#">DISCORD <span>&#8599;</span></a></div></div>"""
    return f"""<section class="two"><div><h2>Dev log <small>// latest</small><a href="#">ALL POSTS &#8594;</a></h2>
  <a class="box post" href="#"><span class="sticker r">NEW</span><time>2026-12-08</time><div><h3>Gemma 4 12B on an Arc card, with its speed-up helper</h3><span class="tag">#oddly-llama</span></div></a>
  <a class="box post s2" href="#"><time>2026-12-02</time><div><h3>Saving memory by converting weights in slices</h3><span class="tag">#oddly-llama</span></div></a>
  <a class="box post s3" href="#"><time>2026-11-12</time><div><h3>Hello from Oddly Software</h3><span class="tag">#nup</span></div></a>
</div><div><h2>&nbsp;</h2>{side}</div></section>"""

def lab_support(about_anim):
    anim = """<div class="about-anim"><video src="assets/idle.webm" poster="assets/still.png" autoplay muted loop playsinline></video></div>""" if about_anim else ""
    lab = f"""<div class="box lab-card s3"><div><h3>The homelab</h3><p>Everything here is built and tested on home hardware. The page lists the machines, the cards and how they are set up.</p>
    <div class="spec"><span>Server</span>zeus, Proxmox<br><span>Cards</span>Intel Arc, Polaris 8 GB<br><span>Website</span>a small container<br></div>
    <a class="btn" href="#" style="margin-top:14px">SEE THE SETUP</a></div>{anim or '<div class="tilt"><img src="assets/nup.png" alt=""></div>'}</div>"""
    sup = """<div class="box support s1"><h3>Support the studio</h3><p>Oddly Software is independent. Chat in the Discord, or chip in to keep the graphics cards warm.</p>
    <div class="btns"><a class="btn d" href="#">JOIN DISCORD</a><a class="btn k" href="#">PATREON</a><a class="btn p" href="#">TIP JAR</a></div></div>"""
    return f'<section class="two">{lab}{sup}</section>'

PAGES = [
    ("13-night-headline", "13. Night zine, headline banner", "night", "headline"),
    ("14-night-logo", "14. Night zine, animated logo banner", "night", "logo"),
    ("15-dark-video", "15. Dark zine, latest video banner", "dark", "video"),
    ("16-dark-console", "16. Dark zine, now working on banner", "dark", "console"),
    ("13b-light-cream", "13b. Light: cream paper", "cream", "headline"),
    ("13c-light-lavender", "13c. Light: lavender sky", "lavender", "headline"),
]

for slug, title, theme, kind in PAGES:
    parts = [NAV, banner(kind)]
    if kind != "console":
        parts.append(NOW)
    parts += [VIDEOS, PROJECTS, RESULTS, devlog_follow(kind != "logo"), lab_support(kind != "logo")]
    html = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<link href="https://fonts.googleapis.com/css2?family=Archivo+Black&family=JetBrains+Mono:wght@500;700&family=Lexend:wght@400;600&display=swap" rel="stylesheet">
<style>{CSS % THEMES[theme]}</style>
</head>
<body>
<div class="wrap">
{chr(10).join(parts)}
<footer><span>ODDLY SOFTWARE</span><span>SAMPLE TEXT FOR REVIEW</span></footer>
</div>
</body>
</html>
"""
    (HERE / f"{slug}.html").write_text(html)
    print("wrote", slug)
