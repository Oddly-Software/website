"""Adds the "A.I Model" line above BENCHMARKS on the generated picture.
Usage: python3 add_title.py source-generated.png benchmarks-logo.png 122 524
(cap height and top edge in pixels)."""
import sys
from PIL import Image, ImageDraw, ImageFont
src, out, cap, top = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
im = Image.open(src).convert("RGBA")
W, H = im.size
text = sys.argv[5] if len(sys.argv) > 5 else "A.I Model"
font = ImageFont.truetype("/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf", int(cap / 0.72))
d0 = ImageDraw.Draw(im)
FS = max(4, round(cap * 0.06))
TRACK = max(10, cap // 8)
def adv(ch): return d0.textlength(ch, font=font) + TRACK
def draw(dr, pos, **kw):
    px, py = pos
    for ch in text:
        dr.text((px, py), ch, font=font, **kw)
        px += adv(ch)
bx = d0.textbbox((0, 0), text, font=font, stroke_width=FS)
tw = sum(adv(c) for c in text) - TRACK
x = (W - tw) // 2 - bx[0]
y = top - bx[1]
layer = Image.new("RGBA", im.size, (0, 0, 0, 0))
d = ImageDraw.Draw(layer)
ext = max(6, cap // 7)
for dy in range(ext, 0, -1):
    draw(d, (x, y + dy), fill=(0, 0, 0, 255), stroke_width=FS + 6, stroke_fill=(0, 0, 0, 255))
for dy in range(ext, 0, -1):
    draw(d, (x, y + dy), fill=(55, 30, 55, 255), stroke_width=FS, stroke_fill=(55, 30, 55, 255))
draw(d, (x, y), fill=(0, 0, 0, 255), stroke_width=FS + 6, stroke_fill=(0, 0, 0, 255))
face = Image.new("RGBA", im.size, (0, 0, 0, 0))
draw(ImageDraw.Draw(face), (x, y), fill=(255, 255, 255, 255), stroke_width=FS, stroke_fill=(255, 255, 255, 255))
grad = Image.new("RGBA", im.size)
gd = ImageDraw.Draw(grad)
fb = face.getbbox()
for yy in range(H):
    t = 0 if fb is None else min(1, max(0, (yy - fb[1]) / max(1, fb[3] - fb[1])))
    c = (252, int(220 - 16 * t), int(162 - 26 * t), 255)
    if fb and yy < fb[1] + 3:
        c = (250, 245, 232, 255)
    gd.line([(0, yy), (W, yy)], fill=c)
layer.paste(grad, (0, 0), face)
s = 3
small = layer.resize((W // s, H // s), Image.NEAREST)
layer = small.resize((W // s * s, H // s * s), Image.NEAREST)
im.alpha_composite(layer)
im.convert("RGB").save(out)
