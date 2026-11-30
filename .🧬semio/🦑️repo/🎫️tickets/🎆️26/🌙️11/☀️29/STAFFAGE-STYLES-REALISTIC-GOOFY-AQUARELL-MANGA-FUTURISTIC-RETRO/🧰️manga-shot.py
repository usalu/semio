"""📸️ Screenshots the real approval renders of the manga style (`🗑️generated/approval/manga/*.svg` from `🧰️render-approval.ts`) as one contact sheet per mode with headless Chrome.

Usage: python3 🧰️manga-shot.py [--mode solid|line|dark] [--scale <factor on the zoom table>] [slug ...]
Output: 🗑️generated/manga/real-<mode>[-<slug>].png
"""
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SOURCE = os.path.join(HERE, "🗑️generated/approval/manga")
OUT = os.path.join(HERE, "🗑️generated/manga")
ZOOM = {"standing-adult": 16, "apple-tree": 3.2, "domestic-cat": 26, "cafe-chair": 20, "city-car": 6, "street-lamp": 5}
SUFFIX = {"solid": "", "line": "-line", "dark": "-dark"}
args = sys.argv[1:]
option = lambda name, default: args[args.index(name) + 1] if name in args else default
mode, scale = option("--mode", "solid"), float(option("--scale", "1"))
slugs = [a for i, a in enumerate(args) if not a.startswith("--") and (i == 0 or not args[i - 1].startswith("--"))]
os.makedirs(OUT, exist_ok=True)
rows, width, height = [], 0, 20
for slug in slugs or list(ZOOM):
    k = ZOOM[slug] * scale
    cells, row_w, row_h = [], 20, 0
    for view in ("elevation", "front", "plan"):
        name = f"{slug}-{view}{SUFFIX[mode]}.svg"
        box = [float(v) for v in re.search(r'viewBox="([^"]+)"', open(os.path.join(SOURCE, name)).read()).group(1).split()]
        cells.append(f'<img src="file://{os.path.join(SOURCE, name)}" width="{box[2] * k:.0f}" height="{box[3] * k:.0f}">')
        row_w += box[2] * k + 20
        row_h = max(row_h, box[3] * k)
    rows.append(f'<div style="display:flex;gap:20px;align-items:flex-end;margin:20px">{"".join(cells)}</div>')
    width, height = max(width, row_w + 20), height + row_h + 20
page = os.path.join(OUT, "real.html")
open(page, "w").write(f'<body style="margin:0;background:{"#0e0e0e" if mode == "dark" else "#fff"}">{"".join(rows)}</body>')
png = os.path.join(OUT, f"real-{mode}{'-' + '-'.join(slugs) if slugs else ''}.png")
subprocess.run(["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1", f"--window-size={width:.0f},{height:.0f}", "--screenshot=" + png, "file://" + page], capture_output=True)
os.remove(page)
print(png, f"{width:.0f}x{height:.0f}")
