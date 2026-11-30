"""🗂️ Retro proof sheets: rasterises the SVGs of `🧰️retro-render.ts` and lays one PNG per asset and pose (rows light-solid, light-line, dark-solid; columns elevation, front, plan).

Run: uv run --no-project --with resvg-py --with pillow python 🧰️retro-proof.py [px-per-mm overrides as asset=zoom]
"""
import io
import sys
from pathlib import Path

import resvg_py
from PIL import Image

HERE = Path(__file__).resolve().parent / "🗑️generated" / "retro-real"
ZOOM = {"standing-adult": 9, "apple-tree": 3, "domestic-cat": 26, "cafe-chair": 14, "city-car": 5, "street-lamp": 3.2}
ZOOM.update({k: float(v) for k, v in (a.split("=") for a in sys.argv[1:])})
groups = {}
for path in sorted(HERE.glob("*.svg")):
    asset, pose, view, viewpoint = path.stem.split("--")
    groups.setdefault((asset, pose), {})[(view, viewpoint)] = path
for (asset, pose), cells in groups.items():
    rows = []
    for view in ("light-solid", "light-line", "dark-solid"):
        images = []
        for viewpoint in ("elevation", "front", "plan"):
            images.append(Image.open(io.BytesIO(bytes(resvg_py.svg_to_bytes(svg_path=str(cells[(view, viewpoint)]), dpi=ZOOM[asset] * 25.4)))).convert("RGB"))
        rows.append(images)
    widths = [max(row[i].width for row in rows) for i in range(3)]
    heights = [max(image.height for image in row) for row in rows]
    sheet = Image.new("RGB", (sum(widths) + 40, sum(heights) + 40), "#888888")
    y = 10
    for row, height in zip(rows, heights):
        x = 10
        for image, width in zip(row, widths):
            sheet.paste(image, (x, y))
            x += width + 10
        y += height + 10
    sheet.save(HERE / f"{asset}--{pose}.png")
    print(asset, pose, sheet.size)
