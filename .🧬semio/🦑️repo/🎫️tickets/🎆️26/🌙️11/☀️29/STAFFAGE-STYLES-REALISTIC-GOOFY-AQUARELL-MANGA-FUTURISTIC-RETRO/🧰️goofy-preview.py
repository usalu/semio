"""🎪 Draws the evaluated rings of a goofy rendition (`🧰️goofy-rings.ts rings …`) as one SVG with the three views side by side, painted with the swatches, ink and paper of the goofy style document and its brush contour at 1:50.

Usage: python3 🧰️goofy-preview.py <rings.json> <out.svg> [light|dark] [solid|line]
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
STYLE = json.load(open(os.path.join(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🎭️styles/goofy/🔣️.json"), encoding="utf8"))["style"]
source, out = sys.argv[1], sys.argv[2]
mode = sys.argv[3] if len(sys.argv) > 3 else "light"
fill_mode = sys.argv[4] if len(sys.argv) > 4 else "solid"
data = json.load(open(source, encoding="utf8"))
pen_m = STYLE["pens"]["50"]["body"] * STYLE["paint"]["outline"]["factor"] * 50 / 1000
ink, paper = STYLE["ink"][mode], STYLE["paper"][mode]
WIDTH, GAP = 1500, 0.06
boxes = [data["boxes"][view] for view in ("elevation", "front", "plan")]
total = sum(box[2] - box[0] for box in boxes)
height = max(box[3] - box[1] for box in boxes)
margin = max(total, height) * GAP
scale = WIDTH / (total + margin * 4)
parts = ['<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d"><rect width="100%%" height="100%%" fill="%s"/>' % (WIDTH, round((height + margin * 2) * scale), paper)]
cursor = margin
for view, box in zip(("elevation", "front", "plan"), boxes):
    place = lambda p: "%.2f,%.2f" % ((cursor + p[0] - box[0]) * scale, (margin + height - (p[1] - box[1])) * scale)
    for shape in data["views"][view]:
        colour = paper if fill_mode == "line" or shape["swatch"] is None else STYLE["swatches"][shape["swatch"]][mode]
        closed = shape["closed"]
        d = " ".join("M" + " L".join(place(p) for p in ring) + (" Z" if closed else "") for ring in shape["rings"] if ring)
        parts.append('<path d="%s" fill="%s" fill-rule="evenodd" stroke="%s" stroke-width="%.2f" stroke-linecap="round" stroke-linejoin="round"/>' % (d, colour if shape["filled"] and closed else "none", ink, pen_m * scale))
    cursor += box[2] - box[0] + margin
parts.append("</svg>")
open(out, "w", encoding="utf8").write("\n".join(parts))
print(os.path.basename(out), {view: [round(v, 3) for v in box] for view, box in zip(("elevation", "front", "plan"), boxes)})
