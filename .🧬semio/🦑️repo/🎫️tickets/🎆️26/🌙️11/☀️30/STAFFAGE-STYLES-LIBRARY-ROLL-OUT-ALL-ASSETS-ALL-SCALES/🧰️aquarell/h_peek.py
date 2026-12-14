"""👀 A light sketch of a house sheet for composing between the real looks: the washes of one scale in their paint order, flat colours, no paint effects (the real look is `look.ts`).

Run: `python3 h_peek.py <slug> <scale> [px per metre]` writes `../🗑️generated/aquarell/peek/<slug>-<scale>.svg` and, where `qlmanage` exists, a PNG beside it.
"""
import json, os, re, subprocess, sys
from board import CATALOG, GENERATED, frames_of

slug, scale = sys.argv[1], sys.argv[2]
k = float(sys.argv[3]) if len(sys.argv) > 3 else {"50": 40, "100": 30, "200": 22, "500": 14}[scale]
style = json.load(open(os.path.join(CATALOG, "🎭️styles", "aquarell", "🔣️.json"), encoding="utf-8"))["style"]
rendition = json.load(open(os.path.join(CATALOG, "🏠️houses", slug, "🎭️styles", "aquarell", "🔣️.json"), encoding="utf-8"))["rendition"]
bones = frames_of("🏠️houses/" + slug)["bones"]
views = rendition["representations"][scale]["geometry"]
out, x0, y0, wide = [], 20.0, 20.0, 0.0
for view in ("elevation", "front", "plan"):
    items, lo, hi = [], [1e9, 1e9], [-1e9, -1e9]
    for shape in sorted(views[view], key=lambda s: s["z"]):
        a, b, c, d, e, f = bones[shape["bone"]]["affine"] if view == "elevation" else (1, 0, 0, 1, 0, 0)
        carry = lambda x, y: (a * x + c * y + e, b * x + d * y + f)
        colour = style["swatches"][shape["swatch"]]["light"]
        line = shape["role"] in ("body", "detail")
        if shape["kind"] == "loft":
            frame = bones[shape["bone"]]["frame"]
            world = [[frame["o"][i] + sum(s["at"][j] * frame[axis][i] for j, axis in enumerate("uvw")) for i in range(3)] + [s["rx"]] for s in shape["sections"]]
            pick = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}[view]
            pts = [(w[pick[0]], w[pick[1]]) for w in world]
            for p in pts:
                for i in (0, 1): lo[i], hi[i] = min(lo[i], p[i]), max(hi[i], p[i])
            items.append(("line", pts, colour, 2 * world[0][3]))
            continue
        if shape["kind"] == "poly":
            rings = [[carry(*p) for p in shape["points"]]]
            path = "M" + "L".join(f"{{{i}}}" for i in range(len(rings[0]))) + ("Z" if shape.get("closed") else "")
            flat = rings[0]
        else:
            numbers = [float(v) for v in re.findall(r"-?\d+\.?\d*(?:e-?\d+)?", shape["d"])]
            flat = [carry(numbers[i], numbers[i + 1]) for i in range(0, len(numbers), 2)]
            count = iter(range(len(flat)))
            path = re.sub(r"-?\d+\.?\d*(?:e-?\d+)?,-?\d+\.?\d*(?:e-?\d+)?", lambda m: f"{{{next(count)}}}", shape["d"])
        for p in flat:
            for i in (0, 1): lo[i], hi[i] = min(lo[i], p[i]), max(hi[i], p[i])
        items.append(("path", path, flat, colour, shape["filled"], line, shape["role"]))
    place = lambda p: f"{x0 + (p[0] - lo[0]) * k:.1f} {y0 + (hi[1] - p[1]) * k:.1f}"
    for item in items:
        if item[0] == "line":
            out.append(f'<polyline points="{" ".join(place(p).replace(" ", ",") for p in item[1])}" fill="none" stroke="{item[2]}" stroke-width="{max(item[3] * k, 1):.1f}" stroke-linecap="round" stroke-linejoin="round"/>')
        else:
            _, path, flat, colour, filled, line, role = item
            d = path.format(*[place(p) for p in flat])
            out.append(f'<path d="{d}" fill="{colour if filled else "none"}" fill-opacity="{0.6 if role == "ground" else 0.85}" fill-rule="evenodd" stroke="{"#7a756d" if line else "none"}" stroke-width="0.8"/>')
    out.append(f'<text x="{x0}" y="{y0 - 6:.0f}" font-family="sans-serif" font-size="12" fill="#888">{view} 1:{scale} ({len(views[view])})</text>')
    y0 += (hi[1] - lo[1]) * k + 30
    wide = max(wide, (hi[0] - lo[0]) * k + 40)
folder = os.path.join(GENERATED, "peek")
os.makedirs(folder, exist_ok=True)
file = os.path.join(folder, f"{slug}-{scale}.svg")
open(file, "w", encoding="utf-8").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{wide:.0f}" height="{y0:.0f}" viewBox="0 0 {wide:.0f} {y0:.0f}"><rect width="100%" height="100%" fill="#f7f3e8"/>{"".join(out)}</svg>')
try:
    subprocess.run(["qlmanage", "-t", "-s", str(int(max(wide, y0))), "-o", folder, file], check=True, capture_output=True, timeout=60)
except Exception as error:
    print("no png:", error)
print(file)
