"""Adds the "A.I Model" line above BENCHMARKS on the generated picture.

The line is set in Lexend (the site's text font) with every curve replaced by a few straight
edges, a low-poly look, then given the same cream face, dark outline and drop below as the
BENCHMARKS title.

Usage: python3 add_title.py source-generated.png benchmarks-logo.png [cap] [bottom] [text]
  cap:    capital height in pixels (default 122)
  bottom: lowest pixel of the line's shadow (default 688, just above BENCHMARKS)
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

FONT = Path(__file__).resolve().parents[2] / "static/site/fonts/lexend.woff2"
WEIGHT = 700
SCALE = 4          # glyphs are traced at this multiple, then shrunk
TOLERANCE = 0.05  # straight-edge tolerance, as a share of the capital height
FACE = (252, 220, 162)
FACE_LOW = (252, 204, 136)
HIGHLIGHT = (250, 245, 232)
SIDE = (55, 30, 55)


def loops(mask):
    """Boundary loops of a binary mask, by marching squares on pixel corners."""
    m = np.pad(mask, 1).astype(bool)
    edges = {}
    h, w = m.shape
    # Each filled pixel contributes its four edges, directed clockwise; shared edges cancel.
    for y, x in zip(*np.nonzero(m)):
        for a, b in (((x, y), (x + 1, y)), ((x + 1, y), (x + 1, y + 1)),
                     ((x + 1, y + 1), (x, y + 1)), ((x, y + 1), (x, y))):
            if (b, a) in edges.get(b, {}):
                del edges[b][(b, a)]
            else:
                edges.setdefault(a, {})[(a, b)] = b
    nxt = {}
    for a, outs in edges.items():
        for (_, b) in outs:
            nxt.setdefault(a, []).append(b)
    result = []
    while nxt:
        start = next(iter(nxt))
        loop, p = [start], start
        while True:
            b = nxt[p].pop()
            if not nxt[p]:
                del nxt[p]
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


def low_poly_mask(text, cap, size, track):
    font = ImageFont.truetype(str(FONT), int(cap * SCALE / 0.7))
    font.set_variation_by_axes([WEIGHT])
    probe = ImageDraw.Draw(Image.new("L", (1, 1)))
    widths = [probe.textlength(c, font=font) for c in text]
    width = int(sum(widths) + track * SCALE * (len(text) - 1)) + 40 * SCALE
    hi = Image.new("L", (width, int(cap * SCALE * 2)), 0)
    d = ImageDraw.Draw(hi)
    x = 20 * SCALE
    for c, wd in zip(text, widths):
        d.text((x, 10 * SCALE), c, font=font, fill=255)
        x += wd + track * SCALE
    small = hi.resize((hi.width // SCALE, hi.height // SCALE), Image.LANCZOS)
    bits = np.array(small) > 127
    out = Image.new("1", small.size, 0)
    tol = TOLERANCE * cap
    for loop in loops(bits):
        poly = simplify(loop, tol)
        if len(poly) >= 3:
            layer = Image.new("1", small.size, 0)
            ImageDraw.Draw(layer).polygon(poly, fill=1)
            out = ImageChops.logical_xor(out, layer)
    return out.convert("L").crop(out.getbbox())


def main():
    src, dst = sys.argv[1], sys.argv[2]
    cap = int(sys.argv[3]) if len(sys.argv) > 3 else 122
    bottom = int(sys.argv[4]) if len(sys.argv) > 4 else 688
    text = sys.argv[5] if len(sys.argv) > 5 else "A.I Model"
    im = Image.open(src).convert("RGBA")
    face = low_poly_mask(text, cap, im.size, max(6, cap // 12))
    fw, fh = face.size
    outline = max(6, cap // 18)
    drop = max(8, cap // 7)
    x = (im.width - fw) // 2
    y = bottom - fh - outline - drop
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
    for yy in range(fh):
        t = yy / max(1, fh - 1)
        c = tuple(int(a + (b - a) * t) for a, b in zip(FACE, FACE_LOW))
        if yy < max(3, cap // 30):
            c = HIGHLIGHT
        gd.line([(0, y + yy), (im.width, y + yy)], fill=c + (255,))
    im.paste(grad, (0, 0), full)
    im.convert("RGB").save(dst)


if __name__ == "__main__":
    main()
