"""Draws docs/day.svg, the picture at the top of the README: python docs/make_day.py"""
from pathlib import Path

HOURS = {"Day": 12, "Sunset": 3, "Night": 9}  # 06-18, 18-21, 21-06, as in sundial/src/lib.rs
COLORS = {"Day": "#257de0", "Sunset": "#eb6834", "Night": "#6a4ce2"}
ROWS = [
    ("Without Sundial", "", {}),
    ("Longer sunsets", "3x", {"Sunset": 3}),
    ("Slow down, day only", "2x", {"Day": 2, "Sunset": 2}),
    ("Slow down, night only", "2x", {"Night": 2}),
]
LEFT, SCALE, BAR, STEP, TOP = 210, 15, 30, 52, 104

out = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 840 350" role="img" aria-labelledby="t d" '
       'font-family="Segoe UI, Helvetica, Arial, sans-serif">',
       '<title id="t">What each Sundial setting makes longer</title>',
       '<desc id="d">One in-game day drawn as real playing time. Longer sunsets at 3x makes the sunset three times '
       'longer. Slow down at 2x doubles the day, or the night.</desc>',
       '<rect width="840" height="350" rx="8" fill="#ffffff"/>',
       '<text x="24" y="36" font-size="19" font-weight="600" fill="#191919">One in-game day, in real playing time</text>']
x = 24
for name, when in [("Day", "06:00 to 18:00"), ("Sunset", "18:00 to 21:00"), ("Night", "21:00 to 06:00")]:
    out.append(f'<rect x="{x}" y="58" width="12" height="12" rx="3" fill="{COLORS[name]}"/>')
    out.append(f'<text x="{x + 19}" y="69" font-size="13" fill="#666666">{name}, {when}</text>')
    x += 190
for i, (label, factor, times) in enumerate(ROWS):
    y, x = TOP + i * STEP, LEFT
    out.append(f'<text x="24" y="{y + 20}" font-size="14" fill="#191919">{label}'
               + (f' <tspan font-weight="600">{factor}</tspan>' if factor else "") + "</text>")
    for name, hours in HOURS.items():
        width = hours * times.get(name, 1) * SCALE
        out.append(f'<rect x="{x}" y="{y}" width="{width - 2}" height="{BAR}" rx="3" fill="{COLORS[name]}"/>')
        x += width
out.append('<text x="24" y="330" font-size="12" fill="#666666">Simplified: every hour is drawn the same length without the mod. '
           'In the game, nights already pass faster.</text>')
Path(__file__).with_name("day.svg").write_text("\n".join(out + ["</svg>", ""]), encoding="utf-8", newline="\n")
