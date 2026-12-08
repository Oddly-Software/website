"""Build mock-ups 17-19 and 17L: page 13 (night zine, headline banner) restyled with the
PS1 methods from Nup's style guide that the owner chose: cut-corner see-through panels,
banded italic headings, tabs and banners. No soft fades, no rounded corners.
Run: python3 build_round6.py"""
from pathlib import Path

HERE = Path(__file__).parent


def bands(colours):
    step = 100 / len(colours)
    stops = []
    for i, c in enumerate(colours):
        stops.append(f"{c} {i * step:.1f}% {(i + 1) * step:.1f}%")
    return "linear-gradient(180deg, " + ", ".join(stops) + ")"


NIGHT_SKY = ["#10122a", "#151633", "#1b1a3d", "#231c47", "#2d1d4f", "#391e55", "#461f58", "#531f57"]
LIGHT_SKY = ["#f4f1fc", "#efeafa", "#ebe3f8", "#e8dcf4", "#e6d6ef", "#e6d0ea"]

THEMES = {
    "gold": dict(title="17. PS1 panels, sunset gold", sky=NIGHT_SKY, text="#f4eee6", muted="#b8bbe0",
                 border="#ffd54a", panel="rgba(8,9,26,.74)", panel_solid="#0c0d22", heads=["#fff7c2", "#ffe066", "#ffb428", "#ff7a1a", "#e8336f"],
                 outline="#1a0610", tab="#9b1b30", tabtext="#fff2d0", accent="#ffd54a", btn="#ffd54a", btntext="#1a0610",
                 stripe=["#ffd54a", "#ff9a2a", "#e8336f"], stripetext="#1a0610"),
    "chrome": dict(title="18. PS1 panels, silver chrome", sky=["#08080f", "#0c0c18", "#10101f", "#141428", "#191931", "#1e1e3a", "#24233f", "#2a2846"],
                   text="#eef0f6", muted="#a9aec4", border="#e8ebf4", panel="rgba(0,0,0,.72)", panel_solid="#06060c",
                   heads=["#ffffff", "#dfe4ee", "#a7afc4", "#6b7590", "#c9d0e0", "#f4f6fb"], outline="#05060c",
                   tab="#e8641a", tabtext="#140800", accent="#ff8a3a", btn="#e8641a", btntext="#140800",
                   stripe=["#e8641a", "#e8641a"], stripetext="#140800"),
    "fire": dict(title="19. PS1 panels, fire", sky=["#0e0a14", "#130c18", "#190e1c", "#200f1e", "#28101f", "#31111f", "#3a121e", "#43131d"],
                 text="#f6eee4", muted="#c4b3ab", border="#ff8a1a", panel="rgba(12,6,8,.74)", panel_solid="#120809",
                 heads=["#fff3a0", "#ffd23a", "#ff9a1a", "#ff4a1a", "#c0141e"], outline="#140406",
                 tab="#111111", tabtext="#ffd23a", accent="#ffb02a", btn="#ffd23a", btntext="#140406",
                 stripe=["#ff4a1a", "#c0141e"], stripetext="#fff3a0"),
    "light": dict(title="17L. PS1 panels, lavender light", sky=LIGHT_SKY, text="#1a1838", muted="#4d4a72",
                  border="#1a1838", panel="rgba(255,255,255,.80)", panel_solid="#ffffff",
                  heads=["#fff7c2", "#ffe066", "#ffb428", "#ff7a1a", "#e8336f"], outline="#1a1838",
                  tab="#a3245a", tabtext="#ffffff", accent="#a3245a", btn="#ffd54a", btntext="#1a1838",
                  stripe=["#a3245a", "#7a1c45"], stripetext="#ffffff"),
}

def ramp(a, b, n=8):
    """Hard sky bands from colour a to colour b."""
    ca = [int(a[i:i + 2], 16) for i in (1, 3, 5)]
    cb = [int(b[i:i + 2], 16) for i in (1, 3, 5)]
    return ["#" + "".join(f"{round(ca[k] + (cb[k] - ca[k]) * i / (n - 1)):02x}" for k in range(3)) for i in range(n)]


# Palettes from Nup's game palette (data/palette.ron) and the period lacquer card.
THEMES.update({
    "lacquer": dict(title="20. Nup palette: lacquer card", sky=ramp("#1a2125", "#2c2a2e"), text="#e1ceac", muted="#bfaa8a",
                    border="#d6a952", panel="rgba(16,20,23,.78)", panel_solid="#131a1d",
                    heads=["#f4e6c4", "#ecc239", "#ef8821", "#ee442c", "#bd162f"], outline="#120a0a",
                    tab="#bd162f", tabtext="#f4e6c4", accent="#3c929f", btn="#ecc239", btntext="#222b2f",
                    stripe=["#bd162f", "#ac2841"], stripetext="#e1ceac"),
    "racing": dict(title="21. Nup palette: racing green and gold leaf", sky=ramp("#132a1d", "#20402c"), text="#d7c89f", muted="#a9a080",
                   border="#c8a13d", panel="rgba(10,24,16,.78)", panel_solid="#0e2015",
                   heads=["#f2e8c6", "#d4c692", "#c8a13d", "#896a23"], outline="#0a140e",
                   tab="#861f30", tabtext="#e3ddca", accent="#c8a13d", btn="#c8a13d", btntext="#14100a",
                   stripe=["#861f30", "#5a2430"], stripetext="#d4c692"),
    "fleet": dict(title="22. Nup palette: fleet navy and tram cream", sky=ramp("#1d2430", "#2e3846"), text="#e3ddca", muted="#aab4b5",
                  border="#e3ddca", panel="rgba(14,18,26,.78)", panel_solid="#111620",
                  heads=["#ffffff", "#d7dcdd", "#c6c4b6", "#3b4a5b", "#aab4b5", "#e3ddca"], outline="#0b0e14",
                  tab="#9c392c", tabtext="#e3ddca", accent="#c79a39", btn="#d4c692", btntext="#1d2430",
                  stripe=["#9c392c", "#861f30"], stripetext="#e3ddca"),
    "neon": dict(title="23. Nup palette: neon nights", sky=ramp("#0c0c0f", "#25242a"), text="#e3ddca", muted="#9a97a8",
                 border="#df522d", panel="rgba(8,8,10,.80)", panel_solid="#0c0c0f",
                 heads=["#ffe9c8", "#f0a070", "#df522d", "#c11e13"], outline="#050507",
                 tab="#497ed0", tabtext="#050507", accent="#497ed0", btn="#df522d", btntext="#050507",
                 stripe=["#497ed0", "#2e446f"], stripetext="#e3ddca"),
})


CSS = """
:root { --text:%(text)s; --muted:%(muted)s; --border:%(border)s; --panel:%(panel)s; --solid:%(panel_solid)s; --outline:%(outline)s;
  --tab:%(tab)s; --tabtext:%(tabtext)s; --acc:%(accent)s; --btn:%(btn)s; --btntext:%(btntext)s; --c:14px; --sc:7px;
  --mono:'JetBrains Mono', monospace; }
* { box-sizing:border-box; margin:0; }
body { color:var(--text); font:17px/1.65 Lexend, sans-serif; background:%(skybg)s; background-attachment:fixed; }
a { color:inherit; text-decoration:none; }
.wrap { max-width:1180px; margin:0 auto; padding:0 32px; }
/* Cut-corner panel: the outer layer is the 1-pixel border, the inner one the see-through fill. */
.cut { clip-path:polygon(var(--c) 0, calc(100%% - var(--c)) 0, 100%% var(--c), 100%% calc(100%% - var(--c)), calc(100%% - var(--c)) 100%%, var(--c) 100%%, 0 calc(100%% - var(--c)), 0 var(--c)); }
.pan { position:relative; display:block; background:var(--panel); transition:transform .1s; }
.pan::before { content:""; position:absolute; inset:0; background:var(--border); pointer-events:none; z-index:3;
  clip-path:polygon(evenodd, var(--c) 0, calc(100%% - var(--c)) 0, 100%% var(--c), 100%% calc(100%% - var(--c)), calc(100%% - var(--c)) 100%%, var(--c) 100%%, 0 calc(100%% - var(--c)), 0 var(--c), var(--c) 0,
    calc(var(--c) + 1px) 2px, 2px calc(var(--c) + 1px), 2px calc(100%% - var(--c) - 1px), calc(var(--c) + 1px) calc(100%% - 2px), calc(100%% - var(--c) - 1px) calc(100%% - 2px), calc(100%% - 2px) calc(100%% - var(--c) - 1px), calc(100%% - 2px) calc(var(--c) + 1px), calc(100%% - var(--c) - 1px) 2px, calc(var(--c) + 1px) 2px); }
.pan > .in { height:100%%; }
a.pan:hover { transform:translate(-2px,-2px); }
a.pan:hover { background:var(--solid); }
.tabbed { position:relative; margin-top:26px; }
.tab { position:absolute; left:18px; top:-24px; z-index:2; background:var(--tab); color:var(--tabtext); font:italic 900 14px/1 Archivo, sans-serif;
  letter-spacing:1px; text-transform:uppercase; padding:6px 22px 6px 16px; clip-path:polygon(8px 0, 100%% 0, calc(100%% - 8px) 100%%, 0 100%%); }
.head { font:italic 900 40px/1.06em Archivo, sans-serif; text-transform:uppercase; letter-spacing:.5px;
  background:%(headbands)s; background-size:100%% 1.06em; background-repeat:repeat-y;
  -webkit-background-clip:text; background-clip:text; color:transparent; -webkit-text-stroke:2px var(--outline); paint-order:stroke fill;
  filter:drop-shadow(3px 3px 0 var(--outline)); }
h1.head { font-size:66px; }
.btn { display:inline-block; font:italic 900 15px Archivo, sans-serif; text-transform:uppercase; letter-spacing:1px; padding:12px 26px;
  background:var(--btn); color:var(--btntext); clip-path:polygon(10px 0, 100%% 0, calc(100%% - 10px) 100%%, 0 100%%); }
.btn.s { background:var(--text); color:var(--solid); }
.btn:active { transform:translate(2px,2px); }
.stripe { background:%(stripebg)s; color:%(stripetext)s; font:italic 900 15px Archivo, sans-serif; text-transform:uppercase; letter-spacing:1.5px;
  display:flex; align-items:center; gap:16px; justify-content:center; padding:7px 0; border-top:2px solid var(--outline); border-bottom:2px solid var(--outline); }
.stripe img { width:22px; image-rendering:pixelated; }
header { display:flex; align-items:center; gap:24px; padding:20px 0; }
header img { height:48px; display:block; }
nav { display:flex; gap:4px; }
nav a { font:italic 800 14px Archivo, sans-serif; text-transform:uppercase; letter-spacing:.5px; padding:7px 16px 7px 12px; background:var(--panel); color:var(--text);
  clip-path:polygon(7px 0, 100%% 0, calc(100%% - 7px) 100%%, 0 100%%); }
nav a.on { background:var(--tab); color:var(--tabtext); }
.ext { margin-left:auto; display:flex; gap:6px; }
.hero > .in { display:grid; grid-template-columns:1.2fr 1fr; gap:40px; align-items:center; padding:52px 50px; }
.hero p { font-size:18px; margin-top:18px; max-width:520px; }
.hero .btns { margin-top:28px; display:flex; gap:12px; }
.shot { position:relative; }
.shot .frame { background:var(--border); padding:2px; }
.shot img { width:100%%; display:block; image-rendering:pixelated; }
.shot .tab { top:-24px; left:auto; right:14px; }
section { margin:70px 0; }
.sh { display:flex; align-items:flex-end; gap:16px; margin-bottom:28px; }
.sh .more { margin-left:auto; font:italic 800 14px Archivo, sans-serif; text-transform:uppercase; color:var(--acc); }
.now > .in { display:grid; grid-template-columns:repeat(3,1fr); gap:24px; padding:26px 28px 22px; }
.now b { display:block; font:italic 800 13px Archivo, sans-serif; text-transform:uppercase; color:var(--acc); letter-spacing:.5px; }
.now span { font-size:15px; }
.grid3 { display:grid; grid-template-columns:repeat(3,1fr); gap:22px; }
.grid4 { display:grid; grid-template-columns:repeat(4,1fr); gap:22px; }
.thumb { aspect-ratio:16/9; position:relative; overflow:hidden; display:flex; align-items:flex-end; padding:14px; clip-path:polygon(calc(var(--c) - 1px) 0, 100%% 0, 100%% 100%%, 0 100%%, 0 calc(var(--c) - 1px)); }
.thumb img { position:absolute; inset:0; width:100%%; height:100%%; object-fit:cover; image-rendering:pixelated; filter:brightness(.72); }
.thumb .head { font-size:24px; position:relative; }
.thumb .dur { position:absolute; right:8px; bottom:8px; background:#000; color:#fff; font:700 12px var(--mono); padding:2px 6px; }
.t-sky { background:%(thumbsky)s; }
.t-code { background:#07070f; } .t-code pre { position:absolute; inset:12px; font:12px/1.5 var(--mono); color:#5f6390; }
.vid .meta { padding:14px 16px 16px; }
.vid h3 { font-size:16px; font-weight:600; line-height:1.35; }
.when { font:500 12px var(--mono); color:var(--muted); }
.proj > .in { padding:22px 20px; }
.proj .k { font:italic 800 12px Archivo, sans-serif; text-transform:uppercase; color:var(--acc); letter-spacing:.5px; }
.proj h3 { margin:6px 0 8px; font-size:26px; }
.proj p { font-size:15px; color:var(--muted); }
.two { display:grid; grid-template-columns:1.6fr 1fr; gap:24px; }
.chart > .in { padding:26px 28px; }
.chart .sub { font-size:14px; color:var(--muted); margin-bottom:16px; }
.bar { display:grid; grid-template-columns:200px 1fr 60px; gap:14px; align-items:center; margin:10px 0; font-size:14px; }
.bar .track { height:18px; background:rgba(0,0,0,.35); border:2px solid var(--border); position:relative; }
.bar .fill { height:100%%; background:%(barbands)s; }
.bar .v { font:700 13px var(--mono); text-align:right; }
.side > .in { padding:24px 26px; }
.row { display:flex; justify-content:space-between; padding:9px 0; border-bottom:1px solid var(--muted); font-size:15px; }
.row b { font:italic 800 13px Archivo, sans-serif; text-transform:uppercase; color:var(--acc); }
.post > .in { display:grid; grid-template-columns:120px 1fr; gap:16px; align-items:center; padding:16px 22px; }
.post h3 { font-size:17px; font-weight:600; }
.tag { font:italic 800 12px Archivo, sans-serif; text-transform:uppercase; color:var(--acc); }
.stack { display:grid; gap:12px; }
.follow > .in, .lab > .in, .sup > .in { padding:24px 26px; }
.follow p, .lab p, .sup p { font-size:15px; color:var(--muted); margin:8px 0 14px; }
.links { display:grid; gap:8px; }
.links a { display:flex; justify-content:space-between; padding:8px 12px; border:1px solid var(--border); font:italic 800 13px Archivo, sans-serif; text-transform:uppercase; }
.links a:hover { background:var(--tab); color:var(--tabtext); }
.lab > .in { display:grid; grid-template-columns:1fr 1fr; gap:24px; }
.spec { font:13px/2 var(--mono); }
.spec span { color:var(--muted); display:inline-block; width:90px; }
.sup .btns { display:flex; gap:10px; flex-wrap:wrap; }
footer { margin:60px 0 40px; display:flex; justify-content:space-between; font:500 12px var(--mono); color:var(--muted); }
"""


def pan(inner, cls="", tag="div", href=None, tab=None):
    t = f'<span class="tab">{tab}</span>' if tab else ""
    h = f' href="{href}"' if href else ""
    wrap_open = '<div class="tabbed">' if tab else ""
    wrap_close = "</div>" if tab else ""
    return f'{wrap_open}{t}<{tag} class="pan cut {cls}"{h}><div class="in">{inner}</div></{tag}>{wrap_close}'


def page(theme):
    th = THEMES[theme]
    css = CSS % dict(th, skybg=bands(th["sky"]), headbands=bands(th["heads"]), stripebg=bands(th["stripe"]),
                     thumbsky=bands(ramp(th["sky"][-1], th["tab"], 5)) if theme in ("lacquer", "racing", "fleet", "neon") else bands(["#2a1d55", "#4a1f5c", "#6a2560", "#a82a66", "#e8336f"]),
                     barbands=bands(th["heads"][1:4]).replace("180deg", "90deg"))
    logo = "assets/oddly_horizontal_light.svg" if theme == "light" else "assets/oddly_horizontal_dark_clear.svg"
    sun = '<img src="assets/oddly_pixel_32.png" alt="">'
    parts = []
    parts.append(f"""<div class="stripe">{sun}New video: Gemma 4 12B on one Arc card<span>&#9654;&#9654;</span>Watch now{sun}</div>""")
    parts.append(f"""<div class="wrap"><header><img src="{logo}" alt="Oddly Software">
  <nav><a class="on" href="#">Home</a><a href="#">Projects</a><a href="#">Videos</a><a href="#">Results</a><a href="#">Dev log</a><a href="#">Homelab</a></nav>
  <div class="ext"><a class="btn s" href="#" style="font-size:13px;padding:8px 18px">Discord</a><a class="btn" href="#" style="font-size:13px;padding:8px 18px">Support</a></div></header>""")
    hero = f"""<div><h1 class="head">Odd little games, tools &amp; local AI</h1>
  <p>Oddly Software builds Nup, a low-poly cycle kart racer, the tools that make it, and fast AI engines for Intel Arc graphics cards.</p>
  <div class="btns"><a class="btn" href="#">See projects</a><a class="btn s" href="#">Watch videos</a></div></div>
  <div class="shot"><span class="tab">Nup / in development</span><div class="frame cut"><img class="cut" src="assets/nup.png" alt=""></div></div>"""
    parts.append(pan(hero, "hero"))
    now = """<div><b>Oddly llama</b><span>Gemma 4 12B with its speed-up helper on one Arc card</span></div>
  <div><b>Nup</b><span>Salvage-yard kart parts and how they wear</span></div>
  <div><b>Oddly-ASM</b><span>The first matrix routine, written by hand</span></div>"""
    parts.append('<section style="margin-top:56px">' + pan(now, "now", tab="Now working on") + "</section>")
    vids = [
        ('<div class="thumb t-sky"><span class="head">Gemma 4 12B<br>on one Arc</span><span class="dur">18:42</span></div>', "Gemma 4 12B on one Intel Arc card, with its speed-up helper", "8 Dec 2026"),
        ('<div class="thumb"><img src="assets/nup.png" alt=""><span class="head">A kart from<br>scrap</span><span class="dur">12:05</span></div>', "Building a cycle kart from salvage-yard parts in Nup", "1 Dec 2026"),
        ('<div class="thumb t-code"><pre>vmovdqu ymm0, [rsi]\nvpdpbusd ymm1, ymm0, [rdx]\nadd rsi, 32\njnz .loop</pre><span class="head">AI engine in<br>assembly?!</span><span class="dur">24:10</span></div>', "Why write an AI engine in assembly?", "24 Nov 2026"),
    ]
    vhtml = "".join(pan(f'{t}<div class="meta"><span class="when">{w}</span><h3>{h}</h3></div>', "vid", tag="a", href="#") for t, h, w in vids)
    parts.append(f'<section><div class="sh"><h2 class="head">Latest videos</h2><a class="more" href="#">All videos &#9654;</a></div><div class="grid3">{vhtml}</div></section>')
    projs = [("Game / in development", "Nup", "A cosy online cycle kart builder and racer, in low-poly 3D."),
             ("AI engine / research", "Oddly llama", "Large AI models running fast on Intel Arc cards at home."),
             ("AI engine / started", "Oddly-ASM", "An AI engine for Intel Arc, written in assembly."),
             ("Tools / in development", "Nup tools", "The modelling, painting and sound tools behind Nup.")]
    phtml = "".join(pan(f'<span class="k">{k}</span><h3 class="head">{n}</h3><p>{d}</p>', "proj", tag="a", href="#") for k, n, d in projs)
    parts.append(f'<section><div class="sh"><h2 class="head">Projects</h2></div><div class="grid4">{phtml}</div></section>')
    chart = """<div class="sub">Words per second, higher is better. Gemma 4 12B, same prompt on every card. Sample numbers.</div>
  <div class="bar"><span>Desktop Arc + helper</span><div class="track"><div class="fill" style="width:86%"></div></div><span class="v">00.0</span></div>
  <div class="bar"><span>Desktop Arc</span><div class="track"><div class="fill" style="width:62%"></div></div><span class="v">00.0</span></div>
  <div class="bar"><span>Polaris 8 GB</span><div class="track"><div class="fill" style="width:38%"></div></div><span class="v">00.0</span></div>
  <div class="bar"><span>Arc A310 4 GB</span><div class="track"><div class="fill" style="width:21%"></div></div><span class="v">00.0</span></div>"""
    side = """<div class="row"><span>Fastest on 16 GB</span><b>Gemma 4 12B</b></div><div class="row"><span>Fastest on 4 GB</span><b>[sample]</b></div>
  <div class="row"><span>Most memory saved</span><b>Slice convert</b></div><a class="btn" href="#" style="margin-top:16px">Open the chart</a>"""
    parts.append(f'<section><div class="sh"><h2 class="head">Test results</h2><a class="more" href="#">All results &#9654;</a></div><div class="two">{pan(chart, "chart", tab="Speed")}{pan(side, "side", tab="Best this month")}</div></section>')
    posts = [("2026-12-08", "Gemma 4 12B on an Arc card, with its speed-up helper", "Oddly llama"),
             ("2026-12-02", "Saving memory by converting weights in slices", "Oddly llama"),
             ("2026-11-12", "Hello from Oddly Software", "Nup")]
    pl = "".join(pan(f'<span class="when">{d}</span><div><h3>{t}</h3><span class="tag">{g}</span></div>', "post", tag="a", href="#") for d, t, g in posts)
    follow = """<p>New posts and videos, however you like to get them.</p><div class="links"><a href="#">RSS feed<span>&#9654;</span></a><a href="#">YouTube<span>&#9654;</span></a><a href="#">GitHub<span>&#9654;</span></a><a href="#">Discord<span>&#9654;</span></a></div>"""
    parts.append(f'<section><div class="sh"><h2 class="head">Dev log</h2><a class="more" href="#">All posts &#9654;</a></div><div class="two"><div class="stack">{pl}</div>{pan(follow, "follow", tab="Follow along")}</div></section>')
    lab = """<div><p style="margin-top:0">Everything here is built and tested on home hardware. The page lists the machines, the cards and how they are set up.</p>
  <div class="spec"><span>Server</span>zeus, Proxmox<br><span>Cards</span>Intel Arc, Polaris 8 GB<br><span>Website</span>a small container<br></div>
  <a class="btn s" href="#" style="margin-top:14px">See the setup</a></div><div class="shot"><div class="frame cut"><img class="cut" src="assets/nup.png" alt=""></div></div>"""
    sup = """<p style="margin-top:0">Oddly Software is independent. Chat in the Discord, or chip in to keep the graphics cards warm.</p>
  <div class="btns"><a class="btn s" href="#">Join Discord</a><a class="btn" href="#">Patreon</a><a class="btn" href="#">Tip jar</a></div>"""
    parts.append(f'<section class="two">{pan(lab, "lab", tab="The homelab")}{pan(sup, "sup", tab="Support the studio")}</section>')
    parts.append('<footer><span>ODDLY SOFTWARE</span><span>SAMPLE TEXT FOR REVIEW</span></footer></div>')
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{th['title']}</title>
<link href="https://fonts.googleapis.com/css2?family=Archivo:ital,wght@1,800;1,900&family=JetBrains+Mono:wght@500;700&family=Lexend:wght@400;600&display=swap" rel="stylesheet">
<style>{css}</style>
</head>
<body>
{chr(10).join(parts)}
</body>
</html>
"""


for slug, theme in [("17-ps1-gold", "gold"), ("18-ps1-chrome", "chrome"), ("19-ps1-fire", "fire"), ("17L-ps1-gold-light", "light"),
                    ("20-nup-lacquer", "lacquer"), ("21-nup-racing", "racing"), ("22-nup-fleet", "fleet"), ("23-nup-neon", "neon")]:
    (HERE / f"{slug}.html").write_text(page(theme))
    print("wrote", slug)
