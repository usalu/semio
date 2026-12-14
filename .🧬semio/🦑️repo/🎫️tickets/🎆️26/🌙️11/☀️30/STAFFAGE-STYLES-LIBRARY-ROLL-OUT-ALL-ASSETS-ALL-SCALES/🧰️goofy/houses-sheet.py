"""🗞️ One review contact sheet per goofy house, at most 1600 px wide: the 1:50 elevation and front, below them plan and axonometric twice as high, then the 1:200 and 1:500 elevation, last the 1:500 front and plan. Reads the cells `house-look.ts` saves at rest under `🗑️generated/goofy/sheet/` and writes `<houses ticket>/🗑️generated/review/goofy/<slug>.png`: `repo capacity run --memory=700 --cpu=1 -- python3 houses-sheet.py <slug>…`.

See ./house-look.ts (the cells) and the "Acceptance (coordinator)" section of the styles brief of the houses ticket.
"""
import glob
import html
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CELLS = os.path.join(HERE, "..", "🗑️generated", "goofy", "sheet")
TICKETS = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
REVIEW = os.path.join(glob.glob(os.path.join(TICKETS, "*", "*", "SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"))[0], "🗑️generated", "review", "goofy")
CHROME = next(c for c in (os.environ.get("CHROME"), "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe") if c and os.path.exists(c))
WIDTH = 1600


def cells(slug, scale):
    return {c["name"]: c for c in json.load(open(os.path.join(CELLS, "%s-%d.json" % (slug, scale)), encoding="utf-8"))}


def row(items, limit):
    height = min(limit, (WIDTH - 40 - 12 * len(items)) / sum(c["w"] / c["h"] for _, c in items))
    out = []
    for label, c in items:
        w, h = round(c["w"] / c["h"] * height), round(height)
        svg = re.sub(r'<svg ([^>]*?)width="[^"]*" height="[^"]*"', '<svg \\1width="%d" height="%d"' % (w, h), c["svg"], count=1)
        out.append('<div style="display:inline-block;margin:4px;vertical-align:top"><div style="font:12px sans-serif">%s</div><div style="width:%dpx;height:%dpx">%s</div></div>' % (html.escape(label), w, h, svg))
    return '<div style="white-space:nowrap">%s</div>' % "".join(out), round(height) + 30


def sheet(slug):
    full, toy, far = cells(slug, 50), cells(slug, 200), cells(slug, 500)
    top, a = row([("1:50 elevation", full["elevation (drawing)"]), ("1:50 front", full["front (drawing)"])], 300)
    big, c = row([("1:50 plan", full["plan (drawing)"]), ("1:50 axonometric", full["3D front-left"])], 2 * (a - 30))
    low, b = row([("1:200 elevation", toy["elevation (drawing)"]), ("1:500 elevation", far["elevation (drawing)"])], 260)
    last, d = row([("1:500 front", far["front (drawing)"]), ("1:500 plan", far["plan (drawing)"])], 260)
    os.makedirs(REVIEW, exist_ok=True)
    png, page = os.path.join(REVIEW, slug + ".png"), os.path.join(REVIEW, slug + ".html")
    with open(page, "w", encoding="utf-8") as f:
        f.write('<html><body style="margin:8px;background:#fff"><div style="font:bold 14px sans-serif">%s / goofy</div>%s%s%s%s</body></html>' % (html.escape(slug), top, big, low, last))
    for _ in range(4):
        done = subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--screenshot=" + png, "--window-size=%d,%d" % (WIDTH, a + b + c + d + 50), "file://" + page], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if done.returncode == 0 and os.path.exists(png):
            break
    os.remove(page)
    print("sheet:", png)


for value in sys.argv[1:]:
    sheet(value)
