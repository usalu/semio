"""🌹 A weathered larch pergola on steel pins carries a climbing rose over one corner: the fresh middle rafter glows cyan, the blooms are magenta gems.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant

s = Plant("used-pergola", "larch-weathered", "larch-new", "🧱️components")
s.cut("""
sail post-a1 post-a1 H|1.09 1.21 -1.76 .108 -1.64 .108 -1.64 2.3 -1.76 2.3|1.09 1.21 -1.76 .108 -1.64 .108 -1.64 2.3 -1.76 2.3|-|-
turn post-a1 pin-a1 O@galv-steel|1 0 .024 .095 .024|-|-|-
sail post-a1 shoe-a1 O@galv-steel|1.08 1.22 -1.7725 .095 -1.6275 .095 -1.6275 .31 -1.64 .31 -1.64 .108 -1.76 .108 -1.76 .31 -1.7725 .31|1.08 1.22 -1.73 0 -1.67 0 -1.67 .083 -1.63 .083 -1.63 .108 -1.77 .108 -1.77 .083 -1.73 .083|-|-
sail post-a2 post-a2 H|1.09 1.21 -.06 .108 .06 .108 .06 2.3 -.06 2.3|1.09 1.21 -.06 .108 .06 .108 .06 2.3 -.06 2.3|-|-
turn post-a2 pin-a2 O@galv-steel|1 0 .024 .095 .024|-|-|-
sail post-a2 shoe-a2 O@galv-steel|1.08 1.22 -.0725 .095 .0725 .095 .0725 .31 .06 .31 .06 .108 -.06 .108 -.06 .31 -.0725 .31|1.08 1.22 -.03 0 .03 0 .03 .083 .07 .083 .07 .108 -.07 .108 -.07 .083 -.03 .083|-|-
sail post-a3 post-a3 H|1.09 1.21 1.64 .108 1.76 .108 1.76 2.3 1.64 2.3|1.09 1.21 1.64 .108 1.76 .108 1.76 2.3 1.64 2.3|-|-
turn post-a3 pin-a3 O@galv-steel|1 0 .024 .095 .024|-|-|-
sail post-a3 shoe-a3 O@galv-steel|1.08 1.22 1.6275 .095 1.7725 .095 1.7725 .31 1.76 .31 1.76 .108 1.64 .108 1.64 .31 1.6275 .31|1.08 1.22 1.67 0 1.73 0 1.73 .083 1.77 .083 1.77 .108 1.63 .108 1.63 .083 1.67 .083|-|-
sail post-b1 post-b1 H|-1.21 -1.09 -1.76 .42 -1.64 .42 -1.64 2.3 -1.76 2.3|-1.21 -1.09 -1.76 .42 -1.64 .42 -1.64 2.3 -1.76 2.3|-|-
turn post-b1 pin-b1 O@galv-steel|1 0 .024 .095 .024|-|-|-
sail post-b1 shoe-b1 O@galv-steel|-1.22 -1.08 -1.7725 .095 -1.6275 .095 -1.6275 .31 -1.64 .31 -1.64 .108 -1.76 .108 -1.76 .31 -1.7725 .31|-1.22 -1.08 -1.73 0 -1.67 0 -1.67 .083 -1.63 .083 -1.63 .108 -1.77 .108 -1.77 .083 -1.73 .083|-|-
sail post-b2 post-b2 H|-1.21 -1.09 -.06 .108 .06 .108 .06 2.3 -.06 2.3|-1.21 -1.09 -.06 .108 .06 .108 .06 2.3 -.06 2.3|-|-
turn post-b2 pin-b2 O@galv-steel|1 0 .024 .095 .024|-|-|-
sail post-b2 shoe-b2 O@galv-steel|-1.22 -1.08 -.0725 .095 .0725 .095 .0725 .31 .06 .31 .06 .108 -.06 .108 -.06 .31 -.0725 .31|-1.22 -1.08 -.03 0 .03 0 .03 .083 .07 .083 .07 .108 -.07 .108 -.07 .083 -.03 .083|-|-
sail post-b3 post-b3 H|-1.21 -1.09 1.64 .108 1.76 .108 1.76 2.3 1.64 2.3|-1.21 -1.09 1.64 .108 1.76 .108 1.76 2.3 1.64 2.3|-|-
turn post-b3 pin-b3 O@galv-steel|1 0 .024 .095 .024|-|-|-
sail post-b3 shoe-b3 O@galv-steel|-1.22 -1.08 1.6275 .095 1.7725 .095 1.7725 .31 1.76 .31 1.76 .108 1.64 .108 1.64 .31 1.6275 .31|-1.22 -1.08 1.67 0 1.73 0 1.73 .083 1.77 .083 1.77 .108 1.63 .108 1.63 .083 1.67 .083|-|-
sail post-b1 rot-b1 D@larch-rot|-1.2 -1.1 -1.76 .108 -1.64 .108 -1.66 .22 -1.64 .42 -1.76 .42 -1.74 .22|-1.2 -1.1 -1.76 .108 -1.64 .108 -1.66 .22 -1.64 .42 -1.76 .42 -1.74 .22|-1.23 -1.07 -1.78 .108 -1.62 .108 -1.62 .42 -1.78 .42|-
sail beam-a beam-a D|1.11 1.19 -2 2.46 -1.84 2.3 -.01 2.3 -.01 2.46|1.11 1.19 -2 2.46 -1.84 2.3 1.84 2.3 2 2.46|-|-
sail beam-a beam-a-east D|1.11 1.19 .01 2.46 .01 2.3 1.84 2.3 2 2.46|-|-|-
sail beam-a frame-a H|-|-|1.09 1.21 -2 2.46 2 2.46 2 2.36 1.9 2.3 1.76 2.3 1.76 .108 1.73 .108 1.73 0 1.67 0 1.67 .108 1.64 .108 1.64 1.743 1.083 2.3 .617 2.3 .06 1.743 .06 .108 .03 .108 .03 0 -.03 0 -.03 .108 -.06 .108 -.06 1.743 -.617 2.3 -1.083 2.3 -1.64 1.743 -1.64 .108 -1.67 .108 -1.67 0 -1.73 0 -1.73 .108 -1.76 .108 -1.76 2.3 -1.9 2.3 -2 2.36|1.0875 1.2125 -2 2.46 2 2.46 2 2.36 1.9 2.3 1.7625 2.3 1.7625 0 1.6375 0 1.6375 1.743 1.0805 2.3 .6195 2.3 .0625 1.743 .0625 0 -.0625 0 -.0625 1.743 -.6195 2.3 -1.0805 2.3 -1.6375 1.743 -1.6375 0 -1.7625 0 -1.7625 2.3 -1.9 2.3 -2 2.36
sail brace-a1 brace-a1 L|1.11 1.19 -1.64 1.72 -1.64 1.9 -1.19 2.3 -1.06 2.3|1.11 1.19 -1.64 1.7 -1.64 1.92 -1.2 2.3 -1.04 2.3|-|-
sail brace-a2l brace-a2l L|1.11 1.19 -.06 1.72 -.06 1.9 -.51 2.3 -.64 2.3|1.11 1.19 -.06 1.7 -.06 1.92 -.5 2.3 -.66 2.3|-|-
sail brace-a2r brace-a2r L|1.11 1.19 .06 1.72 .06 1.9 .51 2.3 .64 2.3|1.11 1.19 .06 1.7 .06 1.92 .5 2.3 .66 2.3|-|-
sail brace-a3 brace-a3 L|1.11 1.19 1.64 1.72 1.64 1.9 1.19 2.3 1.06 2.3|1.11 1.19 1.64 1.7 1.64 1.92 1.2 2.3 1.04 2.3|-|-
sail beam-b beam-b D|-1.19 -1.11 -2 2.46 -1.84 2.3 -.01 2.3 -.01 2.46|-1.19 -1.11 -2 2.46 -1.84 2.3 1.84 2.3 2 2.46|-|-
sail beam-b beam-b-east D|-1.19 -1.11 .01 2.46 .01 2.3 1.84 2.3 2 2.46|-|-|-
sail beam-b frame-b H|-|-|-1.21 -1.09 -2 2.46 2 2.46 2 2.36 1.9 2.3 1.76 2.3 1.76 .108 1.73 .108 1.73 0 1.67 0 1.67 .108 1.64 .108 1.64 1.743 1.083 2.3 .617 2.3 .06 1.743 .06 .108 .03 .108 .03 0 -.03 0 -.03 .108 -.06 .108 -.06 1.743 -.617 2.3 -1.083 2.3 -1.64 1.743 -1.64 .108 -1.67 .108 -1.67 0 -1.73 0 -1.73 .108 -1.76 .108 -1.76 2.3 -1.9 2.3 -2 2.36|-1.2125 -1.0875 -2 2.46 2 2.46 2 2.36 1.9 2.3 1.7625 2.3 1.7625 0 1.6375 0 1.6375 1.743 1.0805 2.3 .6195 2.3 .0625 1.743 .0625 0 -.0625 0 -.0625 1.743 -.6195 2.3 -1.0805 2.3 -1.6375 1.743 -1.6375 0 -1.7625 0 -1.7625 2.3 -1.9 2.3 -2 2.36
sail brace-b1 brace-b1 L|-1.19 -1.11 -1.64 1.72 -1.64 1.9 -1.19 2.3 -1.06 2.3|-1.19 -1.11 -1.64 1.7 -1.64 1.92 -1.2 2.3 -1.04 2.3|-|-
sail brace-b2l brace-b2l L|-1.19 -1.11 -.06 1.72 -.06 1.9 -.51 2.3 -.64 2.3|-1.19 -1.11 -.06 1.7 -.06 1.92 -.5 2.3 -.66 2.3|-|-
sail brace-b2r brace-b2r L|-1.19 -1.11 .06 1.72 .06 1.9 .51 2.3 .64 2.3|-1.19 -1.11 .06 1.7 .06 1.92 .5 2.3 .66 2.3|-|-
sail brace-b3 brace-b3 L|-1.19 -1.11 1.64 1.72 1.64 1.9 1.19 2.3 1.06 2.3|-1.19 -1.11 1.64 1.7 1.64 1.92 1.2 2.3 1.04 2.3|-|-
cross rafters rafter-1 H|-.03 .03 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|-.03 .03 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|-.03 .03 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5|-.0625 .0625 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5
cross rafters rafter-2 L|.44 .5 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|.44 .5 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|.44 .5 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5|-
cross rafters rafter-3 H|.91 .97 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|.91 .97 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|.91 .97 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5|.8775 1.0025 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5
cross rafters rafter-4 L|1.38 1.44 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|1.38 1.44 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|1.38 1.44 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5|-
cross rafter-new rafter-new C|-.03 .03 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|-.03 .03 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|-.03 .03 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5|-.0625 .0625 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5
cross rafters rafter-6 L|2.32 2.38 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|2.32 2.38 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|2.32 2.38 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5|-
cross rafters rafter-7 H|2.79 2.85 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|2.79 2.85 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|2.79 2.85 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5|2.7575 2.8825 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5
cross rafters rafter-8 L|3.26 3.32 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|3.26 3.32 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|3.26 3.32 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5|-
cross rafters rafter-9 H|3.73 3.79 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|3.73 3.79 -.06 -1.42 -.06 1.42 -.02 1.5 .06 1.5 .06 -1.5 -.02 -1.5|3.73 3.79 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5|3.6975 3.8225 -.06 -1.5 -.06 1.5 .06 1.5 .06 -1.5
sail rose-cane stool V@rose-cane|-1.26 -1.21 1.72 0 1.84 0 1.82 .1 1.79 .16 1.75 .12|-|-|-
sail rose-cane cane-outer V@rose-cane|-1.235 -1.21 1.78 .12 1.68 .6 1.74 1.1 1.66 1.6 1.74 2.1 1.72 2.56 1.745 2.56 1.765 2.1 1.685 1.6 1.765 1.1 1.705 .6 1.805 .12|-1.25 -1.21 1.78 0 1.67 .6 1.74 1.2 1.66 1.8 1.72 2.56 1.76 2.56 1.7 1.8 1.78 1.2 1.71 .6 1.82 0|-1.27 -1.21 1.79 0 1.67 .8 1.75 1.6 1.69 2.55 1.74 2.55 1.8 1.6 1.72 .8 1.84 0|-1.3375 -1.2125 1.66 0 1.785 0 1.785 2.55 1.66 2.55
slab rose-cane cane-side V@rose-cane|.005 .03 .12 0 .7 .09 1.3 .01 1.9 .1 2.56 .04 2.56 .065 1.9 .125 1.3 .035 .7 .115 .12 .025|-|-|-
sail rose-cane spray-1 O@rose-leaf|-1.26 -1.235 1.56 .5 1.66 .46 1.74 .56 1.68 .68 1.58 .64|-|-|-
sail rose-cane spray-2 O@rose-leaf|-1.26 -1.235 1.72 1.12 1.84 1.1 1.88 1.24 1.8 1.34 1.7 1.26|-|-|-
sail rose-cane spray-3 O@rose-leaf|-1.26 -1.235 1.57 1.82 1.68 1.78 1.75 1.9 1.69 2.02 1.58 1.98|-|-|-
sail rose-crown leader V@rose-cane|-1.03 -1 .45 2.55 1.78 2.55 1.78 2.58 .45 2.58|-|-|-
cross rose-crown branch-1 V@rose-cane|.3375 .3625 -.022 -.3 .008 -.3 .008 1.3 -.022 1.3|-|-|-
cross rose-crown branch-2 V@rose-cane|.8075 .8325 -.022 -.3 .008 -.3 .008 .9 -.022 .9|-|-|-
sail rose-crown hang-gap O@rose-leaf|-.85 -.83 1.12 2.56 1.28 2.56 1.24 2.25 1.17 2.05|-.86 -.82 1.1 2.56 1.3 2.56 1.25 2.25 1.17 2|-.88 -.82 1.08 2.55 1.32 2.55 1.2 2.05|-
sail rose-crown hang-end O@rose-leaf|-1.2 -1.18 2 2.56 2.12 2.56 2.1 2.3 2.04 2.12|-|-|-
sail rose-cane bloom-4 M@rose-petal|-1.275 -1.26 1.755 1.24 1.8 1.195 1.845 1.24 1.8 1.285|-|-|-
sail rose-crown bloom-5 M@rose-petal|-.865 -.85 1.155 2.2 1.2 2.155 1.245 2.2 1.2 2.245|-|-|-
""")
from bench_c import r4

CROWN_Y = 2.558


def facet_block(sheet, sid, swatch, material, centre, half, corner, y0, y1, low, high):
    """💎 One tier of the rose crown on `rose-crown` (u = -x, v = -y): a chamfered rectangle about `centre` (u, w) with the half sizes `half`, pushed from the height `y0` to `y1` and scaled by `low` at the bottom and `high` at the top; trapezoids in both elevations, the girdle outline in plan."""
    (cu, cw), (a, b) = centre, half
    ring = [[r4(cu + du), r4(cw + dw)] for du, dw in ((-a, -b + corner), (-a + corner, -b), (a - corner, -b), (a, -b + corner), (a, b - corner), (a - corner, b), (-a + corner, b), (-a, b - corner))]
    top, bottom = CROWN_Y - y1, CROWN_Y - y0
    sheet._solid("rose-crown", sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": [[w, u] for u, w in ring], "from": r4(top), "to": r4(bottom), "taperTo": [high, low]})
    order = sheet._order("rose-crown", [[cu + s * du, v, cw + s * dw] for v, s in ((top, high), (bottom, low)) for du in (-a, a) for dw in (-b, b)], 0)
    lateral = sheet.fig.frames["rose-crown"]["o"][2]
    side = [[cu - low * a, bottom], [cu + low * a, bottom], [cu + high * a, top], [cu - high * a, top]]
    front = [[bottom, cw - low * b], [bottom, cw + low * b], [top, cw + high * b], [top, cw - high * b]]
    for view, points, sweep, span in (("e", side, "w", (lateral + cw - b, lateral + cw + b)), ("f", front, "u", (cu - a, cu + a)), ("p", ring, "v", (top, bottom))):
        sheet._shape("rose-crown", sid, swatch, "body", order, {"kind": "poly", "points": [[r4(p), r4(q)] for p, q in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(span[0]), "z1": r4(span[1])}}, view)


def bloom(sheet, sid, u, w, half, y0, y1):
    """🌹 A magenta bloom diamond on `rose-crown` between the heights `y0` and `y1`."""
    sheet.slab("rose-crown", sid, "magenta", [(u - half, w), (u, w - half), (u + half, w), (u, w + half)], CROWN_Y - y1, CROWN_Y - y0, role="body", mat="rose-petal")


def gem(sheet, sid, swatch, x0, x1, z0, z1, corner, y0, y1, low, high, material="rose-leaf"):
    """💠 A crystal of the rose in world metres: the chamfered footprint `x0..x1` by `z0..z1` between the heights `y0` and `y1`, scaled by `low` at the bottom and `high` at the top."""
    facet_block(sheet, sid, swatch, material, (1.76 - (x0 + x1) / 2, (z0 + z1) / 2 + 1.17), ((x1 - x0) / 2, (z1 - z0) / 2), corner, y0, y1, low, high)


def leaf(sheet, sid, y0, y1, outline):
    """🍃 A loose shard lying flat on a rafter or cane: its plan outline (x, z) in world metres between the heights `y0` and `y1`."""
    sheet.slab("rose-crown", sid, "holo", [(1.76 - x, z + 1.17) for x, z in outline], CROWN_Y - y1, CROWN_Y - y0, role="body", mat="rose-leaf")


def fin(sheet, sid, x0, x1, outline):
    """🔹 A standing shard seen in the front view: its outline (z, y) in world metres, `x0..x1` thick."""
    sheet.bar("rose-crown", sid, "holo", [(CROWN_Y - y, z + 1.17) for z, y in outline], 1.76 - x1, 1.76 - x0, role="body", mat="rose-leaf")


fine, panel, module, glyph = s.sheets
gem(fine, "bed-corner", "visor", 1.5, 2.155, -1.655, -.75, .15, 2.55, 2.68, 1, .75)
gem(fine, "bed-inner", "visor", .98, 1.5, -1.4, -.45, .13, 2.55, 2.68, 1, .75)
gem(fine, "bed-tail", "visor", .7, .98, -1.25, -.8, .08, 2.55, 2.66, 1, .7)
gem(fine, "shard-high", "holo", 1.42, 1.98, -1.4, -.76, .14, 2.68, 2.905, 1, .3)
gem(fine, "shard-low", "holo", 1.02, 1.42, -1.12, -.6, .1, 2.68, 2.85, 1, .35)
fin(fine, "shard-edge", 2.01, 2.06, [(-1.45, 2.68), (-1.2, 2.68), (-1.15, 2.74), (-1.27, 2.84), (-1.4, 2.77)])
leaf(fine, "loose-1", 2.55, 2.585, [(.86, -.4), (.94, -.48), (1.03, -.38), (.96, -.24), (.88, -.28)])
leaf(fine, "loose-2", 2.58, 2.615, [(1.33, -.22), (1.42, -.3), (1.5, -.18), (1.43, -.04), (1.35, -.08)])
leaf(fine, "loose-3", 2.55, 2.585, [(1.8, -.5), (1.89, -.58), (1.97, -.47), (1.9, -.33), (1.82, -.36)])
leaf(fine, "loose-4", 2.58, 2.615, [(.44, -1.02), (.52, -1.1), (.62, -1.03), (.56, -.93), (.47, -.95)])
gem(fine, "bloom-1", "magenta", 1.985, 2.075, -1.045, -.955, .03, 2.68, 2.75, 1, .3, "rose-petal")
gem(fine, "bloom-2", "magenta", 1.905, 1.995, -1.53, -1.44, .03, 2.68, 2.75, 1, .3, "rose-petal")
gem(fine, "bloom-3", "magenta", 1.155, 1.245, -1.265, -1.175, .03, 2.68, 2.75, 1, .3, "rose-petal")
gem(panel, "bed-corner", "visor", 1.48, 2.155, -1.655, -.72, .16, 2.55, 2.7, 1, .75)
gem(panel, "bed-inner", "visor", .7, 1.48, -1.34, -.45, .16, 2.55, 2.68, 1, .75)
gem(panel, "shard-high", "holo", 1.44, 1.94, -1.4, -.78, .14, 2.7, 2.905, 1, .3)
gem(panel, "shard-low", "holo", .92, 1.4, -1.1, -.62, .12, 2.68, 2.84, 1, .35)
leaf(panel, "loose-1", 2.55, 2.61, [(.84, -.38), (.94, -.48), (1.05, -.36), (.96, -.2), (.86, -.24)])
leaf(panel, "loose-3", 2.55, 2.61, [(1.78, -.5), (1.89, -.6), (1.99, -.46), (1.9, -.3), (1.8, -.34)])
gem(panel, "bloom-1", "magenta", 1.95, 2.07, -1.06, -.94, .04, 2.7, 2.78, 1, .3, "rose-petal")
gem(panel, "bloom-2", "magenta", 1.79, 1.91, -1.53, -1.41, .04, 2.7, 2.78, 1, .3, "rose-petal")
gem(panel, "bloom-3", "magenta", 1.04, 1.16, -1.225, -1.105, .04, 2.68, 2.76, 1, .3, "rose-petal")
gem(module, "crown-high", "holo", 1.25, 2.155, -1.655, -.7, .25, 2.55, 2.905, 1, .4)
gem(module, "crown-low", "visor", .7, 1.4, -1.3, -.45, .2, 2.55, 2.76, 1, .5)
leaf(module, "loose-3", 2.55, 2.61, [(1.76, -.5), (1.89, -.62), (2.02, -.46), (1.9, -.26), (1.78, -.32)])
gem(module, "bloom-1", "magenta", .965, 1.135, -1.035, -.865, .055, 2.76, 2.86, 1, .3, "rose-petal")
gem(glyph, "crown-keel", "visor", .9, 2.155, -1.655, -.6, .2, 2.55, 2.65, 1, 1)
gem(glyph, "crown-body", "holo", .9, 2.155, -1.655, -.6, .2, 2.65, 2.85, 1, .4)
bloom(glyph, "bloom-1", .2325, .0425, .106, 2.85, 2.905)

s.finish(
    ["A used larch pergola 4 m by 3 m: nine rafters over two beams on six posts, the one replaced rafter the cyan light in the grid, a climbing rose as a holo crystal over one corner.",
     "Eine gebrauchte Lärchenpergola von 4 m mal 3 m: neun Sparren über zwei Pfetten auf sechs Pfosten, der eine ersetzte Sparren das Zyanlicht im Raster, eine Kletterrose als Holo-Kristall über einer Ecke.",
     "Posts 120 mm standing 108 mm off the ground on steel pins, beams with cut end corners at 2.30 m, eight 45° knee braces, rafters 0.47 m apart with 0.35 m overhang; the rose lies on the rafters, rises 0.35 m above them and hangs 0.155 m past two edges.",
     "Pfosten von 120 mm, 108 mm über dem Boden auf Stahldornen, Pfetten mit abgeschnittenen Endecken auf 2,30 m, acht Kopfbänder unter 45°, Sparren im Abstand von 0,47 m mit 0,35 m Überstand; die Rose steigt 0,35 m über die Sparren und hängt 0,155 m über zwei Kanten."],
    [["Shoe as octagonal pin and one U plate of 12.5 mm; rot at the foot of post B1 as a dark necked block; each beam as two shells mitred at 45° over their whole depth with an open seam over the middle post; braces as gussets tapering from 180 mm at the post to 130 mm at the beam; rose as stool, two zigzag canes that run into the crown, three leaf shards, a leader and two branches on the rafters; the crown as three visor crystals lying on the rafters, two holo crystals and a standing shard on them, four loose shards on rafters and canes, two hanging shards and five magenta bloom gems of 90 mm.",
      "Schuh als achteckiger Dorn und eine U-Platte von 12,5 mm; Fäule am Fuss von Pfosten B1 als dunkler eingeschnürter Block; jede Pfette als zwei Schalen, über die ganze Höhe unter 45° auf Gehrung geschnitten, mit offener Fuge über dem Mittelpfosten; Kopfbänder als Zwickel, die sich von 180 mm am Pfosten auf 130 mm an der Pfette verjüngen; Rose als Stock, zwei Zickzack-Triebe, die in die Krone laufen, drei Blattsplitter, ein Leittrieb und zwei Äste auf den Sparren; die Krone als drei Visier-Kristalle, die auf den Sparren liegen, darauf zwei Holo-Kristalle und ein stehender Splitter, vier lose Splitter auf Sparren und Trieben, zwei hängende Splitter und fünf magentafarbene Blütensteine von 90 mm.",
      "Bolts, pegs, cogs, drying checks, rust runs, single leaves and twigs.",
      "Bolzen, Holznägel, Kämme, Trockenrisse, Rostläufer, einzelne Blätter und Zweige."],
     ["Shoe one T plate with a pin of 60 mm; beams in one piece with mitred ends, braces 220 mm at the post; rose as one cane of 40 mm, the crown as two visor crystals on the rafters with one holo crystal on each, two loose shards, one hanging shard and three bloom gems of 120 mm.",
      "Schuh eine T-Platte mit Dorn von 60 mm; Pfetten in einem Stück mit Gehrungsenden, Kopfbänder 220 mm am Pfosten; Rose als ein Trieb von 40 mm, die Krone als zwei Visier-Kristalle auf den Sparren mit je einem Holo-Kristall darauf, zwei lose Splitter, ein hängender Splitter und drei Blütensteine von 120 mm.",
      "Shoe straps, stool, second cane, leader, branches, leaf shards on the cane, beam seam.",
      "Schuhlaschen, Stock, zweiter Trieb, Leittrieb, Äste, Blattsplitter am Trieb, Pfettenfuge."],
     ["Each row one frame plate of 120 mm: beam, three posts on pin feet and the four braces as filled gussets; plain rafters; rot as a dark block of 160 mm; rose as cane of 50 mm, a high holo crystal and a lower visor crystal standing with their full base on the rafters, one loose shard, one hanging shard and one bloom gem of 170 mm.",
      "Jede Reihe eine Rahmenplatte von 120 mm: Pfette, drei Pfosten auf Dornfüssen und die vier Kopfbänder als gefüllte Zwickel; glatte Sparren; Fäule als dunkler Block von 160 mm; Rose als Trieb von 50 mm, ein hoher Holo-Kristall und ein niedrigerer Visier-Kristall, die mit ganzer Grundfläche auf den Sparren stehen, ein loser Splitter, ein hängender Splitter und ein Blütenstein von 170 mm.",
      "Shoes, braces and posts as parts of their own, cut end corners of the rafters.",
      "Schuhe, Kopfbänder und Pfosten als eigene Teile, abgeschnittene Sparrenenden."],
     ["Two frame plates of 125 mm with posts down to the ground; rafters typified to five of 125 mm at 0.94 m, the middle one the cyan light; rose as cane bar of 125 mm against the post, one crown crystal with a visor keel on the rafters and a tapering holo body, and one bloom node of 210 mm.",
      "Zwei Rahmenplatten von 125 mm mit Pfosten bis zum Boden; Sparren typisiert auf fünf von 125 mm im Abstand von 0,94 m, der mittlere das Zyanlicht; Rose als Triebstab von 125 mm am Pfosten, ein Kronenkristall mit Visier-Kiel auf den Sparren und sich verjüngendem Holo-Körper, und ein Blütenknoten von 210 mm.",
      "Pin feet, rot, four of the nine rafters, hanging shoots, loose shards.",
      "Dornfüsse, Fäule, vier der neun Sparren, hängende Triebe, lose Splitter."]])
from fine_lines import fine_lines
from paint_order import paint_order
fine_lines(s, {200: 0.09, 500: 0.04}, {500: 0.08})
paint_order(s)
