"""🖼️ Review sheet of one house for the coordinator: 1:50 elevation and front, the large 1:50 plan beside two axonometrics, 1:200 and 1:500 elevation and front, from the cells the proofs wrote (`retro-h-proof.ts --html 1`); writes the page, the browser step rasters it. `python3 retro_h_review.py <slug>` prints `page <html> <width> <height> <png>`."""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
GEN = HERE.parent / "🗑️generated" / "retro"
REVIEW = next(p for p in HERE.parents[5].rglob("SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY")) / "🗑️generated" / "review" / "retro"

slug = sys.argv[1]
cells = {scale: json.loads((GEN / f"houses-{scale}" / f"{slug}.cells.json").read_text()) for scale in (50, 200, 500)}


def cell(scale, view, width, tall):
    """🧩 One view fitted into width by tall pixels, with its caption."""
    c = cells[scale][view]
    k = min(width / c["w"], tall / c["h"])
    w, h = round(c["w"] * k), round(c["h"] * k)
    svg = c["svg"].replace("<svg ", f'<svg style="width:{w}px;height:{h}px;display:block" ', 1)
    return f'<div style="font:12px sans-serif;color:#555">{slug} retro 1:{scale} {view}</div>{svg}', h + 16


column = 'display:inline-block;vertical-align:top;width:790px'
out, height = [], 20
for left, right, tall in (([(50, "elevation")], [(50, "front")], 320), ([(50, "plan")], [(50, "axonometric"), (50, "axonometric-back")], 900), ([(200, "elevation")], [(200, "front")], 320), ([(500, "elevation")], [(500, "front")], 320)):
    sides = []
    for side in (left, right):
        parts = [cell(scale, view, 780, tall // len(side) - 16) for scale, view in side if view in cells[scale]]
        sides.append(("".join(p[0] for p in parts), sum(p[1] for p in parts)))
    out.append(f'<div style="white-space:nowrap;margin-bottom:14px"><div style="{column}">{sides[0][0]}</div><div style="{column}">{sides[1][0]}</div></div>')
    height += max(sides[0][1], sides[1][1]) + 14
REVIEW.mkdir(parents=True, exist_ok=True)
page = REVIEW / f"{slug}.html"
page.write_text(f'<html><body style="margin:6px;background:#fff">{"".join(out)}</body></html>')
print("page", page, 1600, height, REVIEW / f"{slug}.png")
