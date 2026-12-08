"""Build the palette set for the PS1-panel layout (17/18): every palette is made from
Nup's game palette (Nup-rust/data/palette.ron) and the period lacquer card, plus the
owner's mixes with 17 and 18. Writes palettes.html (the site with a palette and
dark/light switch) and palettes.json. Run: python3 build_palettes.py"""
import colorsys
import json
import re
from pathlib import Path

import build_round6 as r6

HERE = Path(__file__).parent

# ---- colour helpers ----

def rgb(h):
    return tuple(int(h[i:i + 2], 16) / 255 for i in (1, 3, 5))


def hexc(c):
    return "#" + "".join(f"{max(0, min(255, round(v * 255))):02x}" for v in c)


def light(h, l):
    hh, _, s = colorsys.rgb_to_hls(*rgb(h))
    return hexc(colorsys.hls_to_rgb(hh, l, s))


def lum(h):
    def ch(v):
        return v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = (ch(v) for v in rgb(h))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def lightness(h):
    return colorsys.rgb_to_hls(*rgb(h))[1]


def ensure(fg, bg, ratio, up):
    """Lighten (up) or darken fg until it reaches ratio against bg."""
    l = lightness(fg)
    for _ in range(60):
        if contrast(fg, bg) >= ratio:
            return fg
        l = min(0.98, l + 0.02) if up else max(0.02, l - 0.02)
        fg = light(fg, l)
    return fg


def best_text(bg, dark="#120d0a", lite="#f4ecdc"):
    return dark if contrast(dark, bg) >= contrast(lite, bg) else lite


def mix(a, b, t):
    return hexc(tuple(x + (y - x) * t for x, y in zip(rgb(a), rgb(b))))


def heads_from(a, b=None):
    b = b or a
    return [light(a, 0.92), light(a, 0.80), light(a, max(0.55, min(lightness(a), 0.68))),
            light(b, max(0.48, min(lightness(b), 0.58))), light(b, 0.40)]


NIGHT_SKY = r6.NIGHT_SKY
SUNSET = ["#fff7c2", "#ffe066", "#ffb428", "#ff7a1a", "#e8336f"]
CHROME = ["#ffffff", "#dfe4ee", "#a7afc4", "#6b7590", "#c9d0e0", "#f4f6fb"]
ORANGE_TAB = "#e8641a"

L = {  # lacquer card
    "Beige Labrador": "#c7ad8f", "Rouge Castillan": "#ee442c", "Vert Atlantique": "#385f5b", "Jaune Bouton d'Or": "#ecc239",
    "Vert Ceylan": "#8f9f57", "Brun des Dunes": "#c5874a", "Bleu de Pontivy": "#3c929f", "Vert Sylvestre": "#78996c",
    "Rouge chasseur": "#bd162f", "Vert du Nil": "#aeac85", "Blanc": "#e1ceac", "Rouge d'Andrinople": "#ac2841",
    "Gris torpilleur": "#beaa8a", "Gris Borghese": "#c5b68b", "Noir": "#222b2f", "Jaune de Murcie": "#ef8821",
    "Gris taupe": "#8a755c", "Bleu Salvador": "#2b3e78", "Brun Emilion": "#773a3b", "Beige de Saxe": "#d6a952",
    "Or": "#8e8d81",
}

PALETTES = []


def add(name, source, bg, heads, tab, border, accent, btn, sky=None, levels=(0.07, 0.16), text="#e3ddca"):
    PALETTES.append(dict(name=name, source=source, bg=bg, heads=heads, tab=tab, border=border, accent=accent,
                         btn=btn, sky=sky, levels=levels, text=text))


# Liked in round 7, with 21's green tried four ways.
add("Lacquer card", "Lacquer card: Noir, Blanc, Rouge chasseur, Bouton d'Or to Castillan, Pontivy",
    "#222b2f", ["#f4e6c4", "#ecc239", "#ef8821", "#ee442c", "#bd162f"], "#bd162f", "#d6a952", "#3c929f", "#ecc239", text="#e1ceac")
add("Fleet navy", "Period livery: fleet navy, tram cream, fleet red, chromium, nickel",
    "#2e3846", ["#ffffff", "#d7dcdd", "#c6c4b6", "#3b4a5b", "#aab4b5", "#e3ddca"], "#9c392c", "#e3ddca", "#c79a39", "#d4c692")
add("Neon nights", "Period accents: japan black, neon red-orange, neon argon blue",
    "#1c1c1b", ["#ffe9c8", "#f0a070", "#df522d", "#c11e13"], "#497ed0", "#df522d", "#497ed0", "#df522d")
for gname, g in [("Carriage green", "#2c4636"), ("Vert Atlantique", "#385f5b"), ("Awning green", "#3d5e46"), ("Winter pasture", "#496b3b")]:
    add(f"Racing: {gname}", f"Period paint: {gname.lower()}, gold leaf, tram valance red",
        g, ["#f2e8c6", "#d4c692", "#c8a13d", "#896a23"], "#861f30", "#c8a13d", "#c8a13d", "#c8a13d", levels=(0.12, 0.22), text="#e8dfc0")

# Mixes with 17 and 18.
add("Mix: night sky, chrome, orange tabs", "17's night sky, 18's chrome headings and orange tabs",
    "#2d1d4f", CHROME, ORANGE_TAB, "#e8ebf4", "#ff8a3a", ORANGE_TAB, sky=NIGHT_SKY)
add("Mix: night sky, sunset, Rouge chasseur", "17's night sky and sunset headings, lacquer red tabs",
    "#2d1d4f", SUNSET, "#bd162f", "#d6a952", "#3c929f", "#ecc239", sky=NIGHT_SKY)
add("Mix: fleet navy, chrome, orange tabs", "Fleet navy with 18's chrome headings and orange tabs",
    "#2e3846", CHROME, ORANGE_TAB, "#e3ddca", "#ff8a3a", ORANGE_TAB)
add("Mix: lacquer, sunset, orange tabs", "Lacquer Noir with 17's sunset headings and 18's orange tabs",
    "#222b2f", SUNSET, ORANGE_TAB, "#d6a952", "#3c929f", "#ecc239", text="#e1ceac")
add("Mix: neon under the night sky", "Neon accents on 17's night sky",
    "#2d1d4f", ["#ffe9c8", "#f0a070", "#df522d", "#c11e13"], "#497ed0", "#df522d", "#497ed0", "#df522d", sky=NIGHT_SKY)
add("Mix: racing green, sunset", "Carriage green with 17's sunset headings",
    "#2c4636", SUNSET, "#861f30", "#c8a13d", "#c8a13d", "#ecc239", levels=(0.12, 0.22), text="#e8dfc0")

# Lacquer card two-tone schemes (upper over lower).
for up, lo in [("Beige Labrador", "Rouge Castillan"), ("Vert Ceylan", "Jaune de Murcie"), ("Brun des Dunes", "Gris taupe"),
               ("Rouge chasseur", "Rouge d'Andrinople"), ("Gris Borghese", "Vert Atlantique"), ("Bleu de Pontivy", "Bleu Salvador"),
               ("Vert Sylvestre", "Brun Emilion")]:
    add(f"Two-tone: {up} / {lo}", f"Lacquer card two-tone scheme: {up} over {lo}",
        L[lo], heads_from(L[up], L[lo]), L[lo], L[up], L[up], L[up])

# Lacquer card pinstripe schemes (body, line).
for body, line in [("Beige Labrador", "Rouge d'Andrinople"), ("Noir", "Jaune Bouton d'Or"), ("Rouge chasseur", "Beige de Saxe"),
                   ("Vert du Nil", "Rouge chasseur"), ("Vert du Nil", "Or"), ("Gris torpilleur", "Rouge chasseur"),
                   ("Jaune Bouton d'Or", "Vert Atlantique"), ("Vert Atlantique", "Vert du Nil"), ("Jaune de Murcie", "Vert Ceylan"),
                   ("Brun des Dunes", "Gris taupe"), ("Bleu de Pontivy", "Bleu Salvador"), ("Bleu Salvador", "Vert Sylvestre"),
                   ("Beige de Saxe", "Rouge chasseur"), ("Vert du Nil", "Beige de Saxe"), ("Vert du Nil", "Aluminium")]:
    lc = L.get(line, "#919fa7")
    add(f"Pinstripe: {body} / {line}", f"Lacquer card pinstripe scheme: {body} body, {line} line",
        L[body], heads_from(L[body], lc), lc, lc, lc, L[body])

# Other Nup colour groups.
add("Sign stripes", "Sign stripes: amber, red, blue, black", "#141416", heads_from("#d99a4a", "#9e3323"), "#334c6b", "#b76b23", "#b76b23", "#b76b23")
add("Goldfields dusk", "Landscape and sky: storm cloud, evening gold, wheat gold, goldfields red earth, summer sky",
    "#4f5a62", heads_from("#e4b86a", "#9a4b2c"), "#9a4b2c", "#c6a156", "#5a80a8", "#e4b86a")
add("Summer sky", "Landscape and sky: summer sky, evening gold, flowering gum, karri bark",
    "#5a80a8", heads_from("#e4b86a", "#b5412a"), "#b5412a", "#cfc5b1", "#e4b86a", "#e4b86a", levels=(0.10, 0.20))
add("Wattle and gum", "Flora: fig leaf, wattle, flowering gum, gum canopy", "#2e492b", heads_from("#d5b12c", "#b5412a"), "#b5412a", "#d5b12c", "#d5b12c", "#d5b12c", levels=(0.09, 0.18))
add("Deco civic", "Deco civic: steel, buff plaster, light, frame; tram valance red", "#33302d", heads_from("#c6aa7f", "#8e7551"), "#861f30", "#c6aa7f", "#c6aa7f", "#c6aa7f")
add("Jade glass", "Building surfaces: jade glass, ivory glass, peach render, amsterdam brick", "#6c9a84", heads_from("#d9d2b8", "#d9b79c"), "#8b4f36", "#d9d2b8", "#d9b79c", "#d9d2b8", levels=(0.09, 0.18))
add("Royal blue and nickel", "Period paint: royal blue, nickel, chromium; buffer beam red", "#2a3d78", ["#ffffff", "#d7dcdd", "#c6c4b6", "#3b4a5b", "#aab4b5", "#e3ddca"], "#c11e13", "#c6c4b6", "#d7dcdd", "#d7dcdd")
add("Maroon and gold leaf", "Period paint: maroon, gold leaf, gold leaf shade, cream wheel", "#5a2430", ["#f2e8c6", "#d4c692", "#c8a13d", "#896a23"], "#2c4636", "#c8a13d", "#c8a13d", "#c8a13d", levels=(0.09, 0.18))
add("Rust and bright metal", "Rust and metal: grimy steel, rust, deep rust, bright metal", "#474738", heads_from("#9e9e99", "#783817"), "#783817", "#9e9e99", "#c8854a", "#9e9e99")
add("Weatherboard and trim", "Weatherboard and trim: trim green, weatherboard cream, trim red, dial face", "#334f3a", heads_from("#e1d5b6", "#bcaf8e"), "#6b2d26", "#e1d5b6", "#e1d5b6", "#e1d5b6", levels=(0.10, 0.20))
add("Wine and tweed", "Clothing: wine, brown tweed, cream flannel, khaki drill", "#6a2b39", heads_from("#dfd5bb", "#a8936a"), "#6d5a44", "#dfd5bb", "#a8936a", "#dfd5bb", levels=(0.08, 0.17))


def bands_list(cols):
    return r6.bands(cols)


def derive(p, mode):
    base = p["bg"]
    if mode == "dark":
        sky = p["sky"] or r6.ramp(light(base, p["levels"][0]), light(base, p["levels"][1]))
        solid = light(base, max(0.04, p["levels"][0] - 0.02)) if not p["sky"] else "#0c0d22"
        text = ensure(p["text"], solid, 9, True)
        muted = ensure(mix(text, sky[len(sky) // 2], 0.35), solid, 5, True)
        r, g, b = (round(v * 255) for v in rgb(solid))
        panel = f"rgba({r},{g},{b},.80)"
        outline = light(base, 0.03)
        border = ensure(p["border"], solid, 3.5, True)
        accent = ensure(p["accent"], solid, 4.5, True)
        heads = p["heads"]
        logo = "assets/oddly_horizontal_dark_clear.svg"
    else:
        sky = r6.ramp(light(base, 0.96), light(base, 0.88), 6)
        solid = "#ffffff"
        text = ensure(light(base, 0.16), "#ffffff", 12, False)
        muted = ensure(light(base, 0.32), "#ffffff", 6, False)
        panel = "rgba(255,255,255,.80)"
        outline = text
        border = text
        accent = ensure(p["accent"], "#ffffff", 4.5, False)
        heads = p["heads"]
        logo = "assets/oddly_horizontal_light.svg"
    tab = p["tab"]
    btn = p["btn"]
    stripe = [tab, light(tab, max(0.12, lightness(tab) * 0.75))]
    return {
        "text": text, "muted": muted, "border": border, "panel": panel, "panel_solid": solid, "outline": outline,
        "tab": tab, "tabtext": best_text(tab), "accent": accent, "btn": btn, "btntext": best_text(btn),
        "skybg": r6.bands(sky), "headbands": r6.bands(heads), "stripebg": r6.bands(stripe), "stripetext": best_text(tab),
        "thumbsky": r6.bands(r6.ramp(sky[-1] if mode == "dark" else light(base, 0.2), tab, 5)),
        "barbands": r6.bands(heads[1:4]).replace("180deg", "90deg"), "logo": logo,
    }


KEYS = ["text", "muted", "border", "panel", "panel_solid", "outline", "tab", "tabtext", "accent", "btn", "btntext",
        "skybg", "headbands", "stripebg", "stripetext", "thumbsky", "barbands"]

data = []
for i, p in enumerate(PALETTES, 1):
    data.append(dict(id=f"P{i:02d}", name=p["name"], source=p["source"], dark=derive(p, "dark"), light=derive(p, "light")))
(HERE / "palettes.json").write_text(json.dumps(data, indent=1))

css = r6.CSS % {k: f"var(--p-{k})" for k in KEYS}
css += """
#sw { position:fixed; right:16px; bottom:16px; z-index:50; background:#0b0b10; color:#eee; border:2px solid #fff; padding:12px 14px; width:340px;
  font:13px/1.4 Lexend, sans-serif; clip-path:polygon(10px 0, 100% 0, 100% calc(100% - 10px), calc(100% - 10px) 100%, 0 100%, 0 10px); }
#sw select { width:100%; margin:6px 0; font:13px Lexend, sans-serif; padding:4px; }
#sw .row2 { display:flex; gap:6px; } #sw button { flex:1; font:700 12px Lexend, sans-serif; padding:5px; cursor:pointer; }
#sw button.on { background:#ffd54a; } #sw small { display:block; color:#aaa; margin-top:6px; }
body.noui #sw { display:none; }
"""
base_html = r6.page("lacquer")
html = re.sub(r"<style>.*?</style>", "<style>" + css + "</style>", base_html, flags=re.S)
html = html.replace("<title>20. Nup palette: lacquer card</title>", "<title>Oddly website: palette switch</title>")
html = html.replace('<img src="assets/oddly_horizontal_dark_clear.svg" alt="Oddly Software">',
                    '<img id="logo" src="assets/oddly_horizontal_dark_clear.svg" alt="Oddly Software">')
switch = """
<div id="sw"><b>Palette</b><select id="pal"></select><div class="row2"><button id="bd">Dark</button><button id="bl">Light</button></div>
<small id="src"></small></div>
<script>
const P = %s;
const KEYS = %s;
const q = new URLSearchParams(location.search);
let cur = q.get('p') || P[0].id, mode = q.get('m') || 'dark';
if (q.get('shot')) document.body.classList.add('noui');
const sel = document.getElementById('pal');
P.forEach(p => { const o = document.createElement('option'); o.value = p.id; o.textContent = p.id + '  ' + p.name; sel.appendChild(o); });
function apply() {
  const p = P.find(x => x.id === cur) || P[0]; const v = p[mode];
  KEYS.forEach(k => document.documentElement.style.setProperty('--p-' + k, v[k]));
  document.getElementById('logo').src = v.logo; sel.value = p.id;
  document.getElementById('src').textContent = p.source;
  document.getElementById('bd').className = mode === 'dark' ? 'on' : ''; document.getElementById('bl').className = mode === 'light' ? 'on' : '';
}
sel.onchange = () => { cur = sel.value; apply(); };
document.getElementById('bd').onclick = () => { mode = 'dark'; apply(); };
document.getElementById('bl').onclick = () => { mode = 'light'; apply(); };
apply();
</script>
""" % (json.dumps(data), json.dumps(KEYS))
(HERE / "palettes.html").write_text(html.replace("</body>", switch + "</body>"))
print(len(data), "palettes")

# Owner's shortlist, 2026-12-08. Numbers stay as in the full set.
PICKS = ["P05", "P18", "P19", "P22", "P25", "P28", "P31", "P32", "P34", "P35", "P36", "P38", "P39",
         "P40", "P41", "P42", "P43", "P44", "P45", "P46"]
picked = [d for d in data if d["id"] in PICKS]
pick_html = html.replace("<title>Oddly website: palette switch</title>", "<title>Oddly website: shortlisted palettes</title>")
# Default palette chosen by the owner, 2026-12-08: P36 Sign stripes. Site address: oddly.oddsoul.net.
pick_switch = switch.replace(json.dumps(data), json.dumps(picked), 1).replace("q.get('p') || P[0].id", "q.get('p') || 'P36'")
pick_html = pick_html.replace("</body>", pick_switch + "</body>")
(HERE / "picks.html").write_text(pick_html)
print(len(picked), "shortlisted")
