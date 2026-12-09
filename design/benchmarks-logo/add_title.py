"""Sets every line of text on the Benchmarks picture in a low-poly cut of Lexend.

The generated picture (source-generated.png) came with "Oddly llama" and "BENCHMARKS" drawn in
its own lettering. This script paints those out, then sets "Oddly llama", "A.I Model" and
"BENCHMARKS" in Lexend (the site's text font) with every curve replaced by short straight edges,
each with a cream face, dark outline and a drop below, like the original title.

Usage: python3 add_title.py source-generated.png benchmarks-logo.png
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

FONT = Path(__file__).resolve().parents[2] / "static/site/fonts/lexend.woff2"
WEIGHT = 700
SCALE = 4           # glyphs are traced at this multiple, then shrunk
TOLERANCE = 0.025   # straight-edge tolerance, as a share of the capital height; smaller is finer
PIXEL = 3           # the picture's pixel size, used to make painted-out areas match
FACE = (252, 220, 162)
FACE_LOW = (252, 204, 136)
HIGHLIGHT = (250, 245, 232)
SIDE = (55, 30, 55)

# Text, centre x, bottom of its drop, capital height, and the area of the old lettering to paint
# out, with how far its outline reaches around the letters and its drop below them.
LINES = [
    ("Oddly llama", 866, 428, 78, (515, 296, 1222, 421, 4, 17)),
    ("A.I Model", 836, 676, 112, None),
    ("BENCHMARKS", 836, 872, 128, (66, 686, 1608, 884, 9, 26)),
]


def loops(mask):
    """Boundary loops of a binary mask, traced along pixel corners."""
    m = np.pad(mask, 1).astype(bool)
    edges = {}
    for y, x in zip(*np.nonzero(m)):
        for a, b in (((x, y), (x + 1, y)), ((x + 1, y), (x + 1, y + 1)),
                     ((x + 1, y + 1), (x, y + 1)), ((x, y + 1), (x, y))):
            if b in edges and a in edges[b]:
                edges[b].remove(a)
                if not edges[b]:
                    del edges[b]
            else:
                edges.setdefault(a, []).append(b)
    result = []
    while edges:
        start = next(iter(edges))
        loop, p = [start], start
        while True:
            b = edges[p].pop()
            if not edges[p]:
                del edges[p]
            if b == start:
                break
            loop.append(b)
            p = b
        result.append([(x - 1, y - 1) for x, y in loop])
    return result


def simplify(points, tol):
    """Ramer-Douglas-Peucker on a closed loop."""
    pts = np.array(points, dtype=float)
    far = int(np.argmax(((pts - pts[0]) ** 2).sum(1)))

    def rdp(seg):
        if len(seg) < 3:
            return list(seg)
        a, b = seg[0], seg[-1]
        d = b - a
        n = np.hypot(*d) or 1.0
        dist = np.abs(d[0] * (seg[:, 1] - a[1]) - d[1] * (seg[:, 0] - a[0])) / n
        i = int(np.argmax(dist))
        if dist[i] > tol:
            return rdp(seg[: i + 1])[:-1] + rdp(seg[i:])
        return [a, b]

    first = rdp(pts[: far + 1])
    second = rdp(np.vstack([pts[far:], pts[:1]]))
    return [tuple(p) for p in first[:-1] + second[:-1]]


def low_poly_mask(text, want_cap):
    """The text in low-poly Lexend, scaled to the given capital height."""
    size = 200
    font = ImageFont.truetype(str(FONT), size * SCALE)
    font.set_variation_by_axes([WEIGHT])
    probe = ImageDraw.Draw(Image.new("L", (1, 1)))
    track = size * SCALE // 14
    widths = [probe.textlength(c, font=font) for c in text]
    hi = Image.new("L", (int(sum(widths) + track * len(text)) + 80 * SCALE, size * SCALE * 2), 0)
    d = ImageDraw.Draw(hi)
    x = 40 * SCALE
    for c, wd in zip(text, widths):
        d.text((x, 20 * SCALE), c, font=font, fill=255)
        x += wd + track
    hi = hi.crop(hi.getbbox())
    cap_box = probe.textbbox((0, 0), "H", font=font)
    factor = want_cap / (cap_box[3] - cap_box[1])
    width = round(hi.width * factor)
    small = hi.resize((width, max(1, round(hi.height * factor))), Image.LANCZOS)
    bits = np.array(small) > 127
    cap = want_cap
    out = Image.new("1", small.size, 0)
    for loop in loops(bits):
        poly = simplify(loop, TOLERANCE * cap)
        if len(poly) >= 3:
            layer = Image.new("1", small.size, 0)
            ImageDraw.Draw(layer).polygon(poly, fill=1)
            out = ImageChops.logical_xor(out, layer)
    return out.convert("L"), cap


def paint_out(im, box):
    """Paints out the old lettering in a box by filling it in from its surroundings."""
    x0, y0, x1, y1, reach, drop = box
    a = np.array(im.convert("RGB"), dtype=float)
    region = a[y0:y1, x0:x1]
    r, g, b = region[..., 0], region[..., 1], region[..., 2]
    letters = (r > 190) & (g > 140) & (b > 80) & (r - b > 40)
    mask = Image.fromarray((letters * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(reach * 2 + 1))
    m = np.array(mask) > 0
    grown = m.copy()
    for dy in range(1, drop):
        grown[dy:] |= m[:-dy]
    known = ~grown
    # Only darker surroundings feed the fill, so lights and planets do not smear into it.
    source = known & (region.max(axis=2) < 120)
    fill = np.where(source[..., None], region, 0.0)
    weight = source.astype(float)
    # Spread known colours inward until every painted-out pixel has one.
    for _ in range(400):
        s = np.zeros_like(fill)
        w = np.zeros_like(weight)
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            s += np.roll(np.roll(fill, dy, 0), dx, 1)
            w += np.roll(np.roll(weight, dy, 0), dx, 1)
        avg = s / np.maximum(w, 1e-9)[..., None]
        fill = np.where(source[..., None], region, avg * (w > 0)[..., None])
        weight = np.where(source, 1.0, (w > 0).astype(float))
    patch = Image.fromarray(fill.clip(0, 255).astype(np.uint8))
    patch = patch.resize((patch.width // PIXEL, patch.height // PIXEL), Image.BOX)
    patch = patch.resize((x1 - x0, y1 - y0), Image.NEAREST)
    keep = Image.fromarray((grown * 255).astype(np.uint8))
    out = im.copy()
    out.paste(patch, (x0, y0), keep)
    return out


def set_line(im, text, centre, bottom, cap):
    face, cap = low_poly_mask(text, cap)
    outline = max(6, round(cap / 18))
    drop = max(8, round(cap / 7))
    x = centre - face.width // 2
    y = bottom - face.height - outline - drop
    full = Image.new("L", im.size, 0)
    full.paste(face, (x, y))
    ring = full.filter(ImageFilter.MaxFilter(outline * 2 + 1))
    black = Image.new("L", im.size, 0)
    side = Image.new("L", im.size, 0)
    for dy in range(drop + 1):
        black = ImageChops.lighter(black, ImageChops.offset(ring, 0, dy))
        side = ImageChops.lighter(side, ImageChops.offset(full, 0, dy))
    im.paste((0, 0, 0, 255), (0, 0), black)
    im.paste(SIDE + (255,), (0, 0), side)
    im.paste((0, 0, 0, 255), (0, 0), ring)
    grad = Image.new("RGBA", im.size)
    gd = ImageDraw.Draw(grad)
    for yy in range(face.height):
        t = yy / max(1, face.height - 1)
        c = tuple(int(a + (b - a) * t) for a, b in zip(FACE, FACE_LOW))
        if yy < max(3, round(cap / 30)):
            c = HIGHLIGHT
        gd.line([(0, y + yy), (im.width, y + yy)], fill=c + (255,))
    im.paste(grad, (0, 0), full)


def main():
    im = Image.open(sys.argv[1]).convert("RGBA")
    for _, _, _, _, box in LINES:
        if box:
            im = paint_out(im, box)
    for text, centre, bottom, cap, _ in LINES:
        set_line(im, text, centre, bottom, cap)
    im.convert("RGB").save(sys.argv[2])


if __name__ == "__main__":
    main()
