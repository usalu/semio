"""📕️ Writes the reference PDF of a screentone with pikepdf, from the lattice numbers only and independent of our writer: a page of the given size in millimetres, the paper colour, and one path filled with an uncoloured tiling pattern whose cell holds one tile of 8 × 8 discs (usage: `📕️pdf-reference.py <spec.json> <out.pdf>`; the spec holds widthMm, heightMm, paper, ink, commands (M, L, C, Z in millimetres, y down), spacingMm, angleDeg, radiusMm, origin and block).

The page size is stated in points to four decimals (as PDF viewers show it), so that a renderer rasterises the same pixel grid for both files.

The pattern matrix is composed from three plain matrices (millimetres to points, a turn by the lattice angle, the lattice origin) with numpy, not written out term by term.

@see https://pikepdf.readthedocs.io/en/latest/
@see ../../🎭️style-paint/🥒️.feature
"""
import json
import sys

import numpy as np
import pikepdf

spec = json.load(open(sys.argv[1], encoding="utf-8"))
k = 72 / 25.4
width_pt, height_pt = round(spec["widthMm"] * k, 4), round(spec["heightMm"] * k, 4)
s, r, block = spec["spacingMm"], spec["radiusMm"], spec["block"]
theta = np.radians(spec["angleDeg"])
turn = np.array([[np.cos(theta), np.sin(theta), 0], [-np.sin(theta), np.cos(theta), 0], [0, 0, 1]])
place = np.array([[1, 0, spec["origin"]["x"]], [0, 1, spec["origin"]["y"]], [0, 0, 1]])
to_page = np.array([[k, 0, 0], [0, -k, height_pt], [0, 0, 1]])
m = to_page @ place @ turn
kappa = 4 / 3 * (np.sqrt(2) - 1)


def rgb(colour):
    return " ".join(f"{int(colour[i:i + 2], 16) / 255:.6f}" for i in (1, 3, 5))


def circle(cx, cy):
    c = kappa * r
    return (f"{cx + r:.9f} {cy:.9f} m {cx + r:.9f} {cy + c:.9f} {cx + c:.9f} {cy + r:.9f} {cx:.9f} {cy + r:.9f} c "
            f"{cx - c:.9f} {cy + r:.9f} {cx - r:.9f} {cy + c:.9f} {cx - r:.9f} {cy:.9f} c "
            f"{cx - r:.9f} {cy - c:.9f} {cx - c:.9f} {cy - r:.9f} {cx:.9f} {cy - r:.9f} c "
            f"{cx + c:.9f} {cy - r:.9f} {cx + r:.9f} {cy - c:.9f} {cx + r:.9f} {cy:.9f} c f")


def page_path(commands):
    out = []
    for c in commands:
        if c["op"] == "Z":
            out.append("h")
        elif c["op"] == "C":
            out.append(" ".join(f"{v:.9f}" for v in (c["x1"] * k, height_pt - c["y1"] * k, c["x2"] * k, height_pt - c["y2"] * k, c["x"] * k, height_pt - c["y"] * k)) + " c")
        else:
            out.append(f"{c['x'] * k:.9f} {height_pt - c['y'] * k:.9f} {'m' if c['op'] == 'M' else 'l'}")
    return "\n".join(out)


pdf = pikepdf.new()
tile = "\n".join(circle(i * s, j * s) for j in range(block) for i in range(block))
low, high = -s / 2, (block - 0.5) * s
pattern = pikepdf.Stream(pdf, tile.encode())
pattern.Type, pattern.PatternType, pattern.PaintType, pattern.TilingType = pikepdf.Name.Pattern, 1, 2, 1
pattern.BBox = [low, low, high, high]
pattern.XStep = pattern.YStep = block * s
pattern.Resources = pikepdf.Dictionary()
pattern.Matrix = [float(m[0, 0]), float(m[1, 0]), float(m[0, 1]), float(m[1, 1]), float(m[0, 2]), float(m[1, 2])]
content = f"q {rgb(spec['paper'])} rg 0 0 {width_pt:.4f} {height_pt:.4f} re f Q\nq /CsP cs {rgb(spec['ink'])} /P0 scn\n{page_path(spec['commands'])}\nf*\nQ\n"
page = pikepdf.Dictionary(Type=pikepdf.Name.Page, MediaBox=[0, 0, width_pt, height_pt],
                          Resources=pikepdf.Dictionary(ColorSpace=pikepdf.Dictionary(CsP=pikepdf.Array([pikepdf.Name.Pattern, pikepdf.Name.DeviceRGB])), Pattern=pikepdf.Dictionary(P0=pattern)),
                          Contents=pikepdf.Stream(pdf, content.encode()))
pdf.pages.append(pikepdf.Page(page))
pdf.save(sys.argv[2])
