"""🖌️ Ticket-local aquarell preview: paints evaluated rings (from 🧰️aquarell-rings.ts) as wash layers, pooled edges and broken pencil lines into one SVG sheet of the three views.

Usage: python3 🧰️aquarell-preview.py <rings.json> <out.svg> [light|dark] [style.json]
"""
import json, sys, zlib, random

rings_path, out = sys.argv[1], sys.argv[2]
theme = sys.argv[3] if len(sys.argv) > 3 else "light"
style = json.load(open(sys.argv[4]))["style"] if len(sys.argv) > 4 else None
data = json.load(open(rings_path))
paper = style["paper"][theme] if style else "#ffffff"
ink = style["ink"][theme] if style else "#333333"
wash = style["paint"]["fill"] if style else {"layers": 1, "opacity": 1, "offsetMm": 0, "edgeDarken": 0}
pens = style["pens"]["50"] if style else {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.3}
factor = style["paint"]["outline"]["factor"] if style else 1
MM = 1000 / 50


def darken(colour, amount):
    r, g, b = (int(colour[i:i + 2], 16) for i in (1, 3, 5))
    return "#%02x%02x%02x" % tuple(round(c * (1 - amount)) for c in (r, g, b))


def colour_of(shape):
    if style and shape["swatch"]:
        return style["swatches"][shape["swatch"]][theme]
    g = round(255 * shape["tone"])
    return "#%02x%02x%02x" % (g, g, g)


def bbox(shapes):
    xs = [p[0] for s in shapes if s["role"] != "ground" for r in s["rings"] for p in r]
    ys = [p[1] for s in shapes if s["role"] != "ground" for r in s["rings"] for p in r]
    return min(xs), min(ys), max(xs), max(ys)


def full(shapes):
    xs = [p[0] for s in shapes for r in s["rings"] for p in r]
    ys = [p[1] for s in shapes for r in s["rings"] for p in r]
    return min(xs), min(ys), max(xs), max(ys)


VIEWS = [v for v in ("elevation", "front", "plan") if f"--{v}" in sys.argv] or ["elevation", "front", "plan"]
boxes = {v: full(data["views"][v]) for v in VIEWS}
widest = max(b[2] - b[0] for b in boxes.values())
margin = 3
total = sum(b[2] - b[0] for b in boxes.values()) * MM + 0.15 * widest * MM * (len(VIEWS) - 1) + 2 * margin
tall = max(b[3] - b[1] for b in boxes.values()) * MM + 2 * margin
side = max(total, tall)
parts, cursor = [], margin + (side - total) / 2
height = side - (side - tall) / 2
for view in VIEWS:
    x0, y0, x1, y1 = boxes[view]
    ox, oy = cursor - x0 * MM, height - margin + y0 * MM
    for shape in data["views"][view]:
        rnd = random.Random(zlib.crc32(f"{data['asset']} {view} {shape['id']}".encode()))
        d = ""
        for ring in shape["rings"]:
            d += "M" + " L".join(f"{ox + p[0] * MM:.3f},{oy - p[1] * MM:.3f}" for p in ring) + ("Z" if shape["closed"] else "")
        colour = colour_of(shape)
        pen = shape.get("penMm") or pens.get(shape["role"]) or 0.1
        if shape["filled"] and shape["closed"]:
            for _ in range(wash["layers"]):
                dx, dy = (rnd.uniform(-1, 1) * wash["offsetMm"] for _ in range(2))
                parts.append(f'<path d="{d}" transform="translate({dx:.3f},{dy:.3f})" fill="{colour}" fill-opacity="{wash["opacity"]}" fill-rule="evenodd"/>')
            if style:
                parts.append(f'<path d="{d}" fill="none" stroke="{darken(colour, wash["edgeDarken"])}" stroke-opacity="0.55" stroke-width="{max(0.08, pen * 0.8):.3f}" stroke-linejoin="round"/>')
        if style and shape["role"] in style["paint"]["outline"].get("roles", ["body", "detail", "texture", "glazing", "ground"]):
            for _ in range(2):
                dashes = " ".join(f"{rnd.uniform(6, 18):.2f} {rnd.uniform(0.25, 0.9):.2f}" for _ in range(6))
                dx, dy = (rnd.uniform(-0.06, 0.06) for _ in range(2))
                parts.append(f'<path d="{d}" transform="translate({dx:.3f},{dy:.3f})" fill="none" stroke="{ink}" stroke-opacity="0.75" stroke-width="{pen * factor * 0.5:.3f}" stroke-dasharray="{dashes}" stroke-dashoffset="{rnd.uniform(0, 9):.2f}" stroke-linecap="round" stroke-linejoin="round"/>')
        elif not style:
            parts.append(f'<path d="{d}" fill="none" stroke="{ink}" stroke-width="{pen:.3f}" stroke-linejoin="round"/>')
    b = bbox(data["views"][view])
    parts.append(f'<rect x="{ox + b[0] * MM:.2f}" y="{oy - b[3] * MM:.2f}" width="{(b[2] - b[0]) * MM:.2f}" height="{(b[3] - b[1]) * MM:.2f}" fill="none" stroke="#ff00ff" stroke-opacity="0.25" stroke-width="0.05"/>' if "--box" in sys.argv else "")
    cursor += (x1 - x0) * MM + 0.15 * widest * MM
open(out, "w").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="1800" height="1800" viewBox="0 0 {side:.2f} {side:.2f}"><rect width="100%" height="100%" fill="{paper}"/>{"".join(parts)}</svg>')
for view in VIEWS:
    b = bbox(data["views"][view])
    print(f"{data['asset']:16s} {view:9s} bbox {b[0]:.3f} {b[1]:.3f} {b[2]:.3f} {b[3]:.3f} size {b[2] - b[0]:.3f} {b[3] - b[1]:.3f}")
