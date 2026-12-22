"""Draws banner.png (1280x720) and icon.png (256x256) for the mod's page. Needs Pillow."""
from math import cos, pi, sin
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).parent
S = 3  # drawn larger, then reduced
SKY = [(0, "#2b1b5a"), (0.45, "#b23a7a"), (0.8, "#f47c4a"), (1, "#ffc56b")]
SEA = [(0, "#c65a6a"), (0.3, "#5a3277"), (1, "#1d1442")]
SUN, EDGE = "#ffe49a", "#1d1235"


def gradient(d, w, top, bottom, stops):
    rgb = [(p, [int(c[i:i + 2], 16) for i in (1, 3, 5)]) for p, c in stops]
    for y in range(top, bottom):
        t = (y - top) / (bottom - top)
        (p, a), (q, b) = next(s for s in zip(rgb, rgb[1:]) if s[1][0] >= t)
        d.line((0, y, w, y), fill=tuple(round(m + (n - m) * (t - p) / (q - p)) for m, n in zip(a, b)))


def scene(w, h, horizon, x, r, width, first=0):
    """The sun going down on the sea, with the hours of a sundial around it."""
    w, h, horizon, x, r, width = (v * S for v in (w, h, horizon, x, r, width))
    im = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(im)
    gradient(d, w, 0, horizon, SKY)
    for i in range(13):
        a = pi + pi * i / 12
        inner, outer = r * 1.2, r * (1.5 if i % 3 == 0 else 1.36)
        ends = [(x + k * cos(a), horizon + k * sin(a)) for k in (inner, outer)]
        d.line(ends, fill=SUN, width=width)
        for px, py in ends:
            d.ellipse((px - width / 2, py - width / 2, px + width / 2, py + width / 2), fill=SUN)
    d.ellipse((x - r, horizon - r, x + r, horizon + r), fill=SUN)
    gradient(d, w, horizon, h, SEA)
    for i in range(first, first + 5):
        y, half = horizon + r * (0.14 + 0.17 * i), r * (0.8 - 0.14 * (i - first))
        d.rounded_rectangle((x - half, y, x + half, y + width), width / 2, fill=SUN)
    return im, d


def banner():
    im, d = scene(1280, 720, 400, 640, 190, 9, first=3)
    font = lambda name, size: ImageFont.truetype(f"C:/Windows/Fonts/{name}", size * S)
    for text, y, f, w in (("SUNDIAL", 345, font("ariblk.ttf", 112), 9),
                          ("Longer sunsets for GTA VI", 450, font("arialbd.ttf", 36), 6)):
        d.text((640 * S, y * S), text, font=f, fill="white", anchor="mm", stroke_width=w * S, stroke_fill=EDGE)
    im.resize((1280, 720), Image.LANCZOS).save(OUT / "banner.png", optimize=True)


def icon():
    im, _ = scene(256, 256, 158, 128, 66, 7)
    im.resize((256, 256), Image.LANCZOS).save(OUT / "icon.png", optimize=True)


banner()
icon()
