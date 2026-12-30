"""🐴 Used board-built rocking horse on its folded moving blanket in aquarell at 1:50, 1:100, 1:200 and 1:500: a pale neutral horse with a neutral touch under belly and jaw, alizarin rockers worn to sienna at the tips, the saddle as the one full red, the replaced yarn mane, sisal tail and bare dowels in ochre, the blanket a pale ultramarine sheet. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, cut

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
from garden import Garden

PATH, ROOT = "🪑️objects/used-rocking-horse", "ground"
INK = {
    "grey": ("softwood-painted", "neutral-tint-pale", .88), "grey2": ("softwood-painted", "neutral-tint", .62), "cool": ("softwood-painted", "shadow-blue", .75), "bare": ("softwood-painted", "burnt-sienna-pale", .85),
    "red": ("beech-painted", "alizarin-pale", .86), "red2": ("beech-painted", "alizarin", .66), "worn": ("beech-painted", "burnt-sienna", .7), "core": ("beech-painted", "sepia", .5),
    "vinyl": ("vinyl-foam", "alizarin", .72), "vinyl2": ("vinyl-foam", "sepia", .5),
    "yarn": ("wool-yarn", "yellow-ochre", .8), "yarn2": ("wool-yarn", "burnt-sienna", .68),
    "dowel": ("beech-bare", "yellow-ochre", .82), "sisal": ("sisal", "yellow-ochre", .76), "sisal2": ("sisal", "burnt-sienna", .66),
    "felt": ("felt-blanket", "ultramarine-pale", .86), "felt2": ("felt-blanket", "neutral-tint", .64), "zinc": ("zinc-steel", "ultramarine-pale", .8),
}
NOTES = text("Used rocking horse standing on its folded moving blanket, painted wet: the dapple-grey board horse is a pale neutral wash with a neutral touch under belly and jaw, the bow rockers are pale alizarin with the full red low and the paint worn to sienna at the tips, the cracked vinyl saddle is the one full red, the replaced yarn mane, the sisal tail and the bare dowels are ochre, the felt blanket a pale ultramarine sheet with a neutral fold.", "Gebrauchtes Schaukelpferd auf seiner gefalteten Umzugsdecke, nass gemalt: das apfelgraue Brettpferd ist eine helle Neutraltinte mit einem neutralen Tupfer unter Bauch und Kinn, die Bogenkufen sind helles Alizarin mit dem vollen Rot unten und an den Spitzen zu Siena abgewetzter Farbe, der rissige Kunstledersattel ist das eine volle Rot, die ersetzte Garnmähne, der Sisalschweif und die rohen Rundstäbe sind Ocker, die Filzdecke ein helles ultramarinblaues Tuch mit einer neutralen Falte.")
XC, CY = 0.024, 1.32


def on(radius, deg, z=None):
    """🌙 A world point on the rocker bow: radius from the arc centre, degrees ahead of the contact."""
    x, y = XC + radius * math.sin(math.radians(deg)), CY - radius * math.cos(math.radians(deg))
    return (x, y) if z is None else (x, y, z)


def line(p, id, bone, ink, z, *points, **how):
    """🖌️ One brush line through world points (x, y, z, half thickness in the side view, half width across[, exponent])."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), *q[3:]) for q in points], swatch, material, tone, z, **how)


def body(p, id, bone, ink, z, sections, **how):
    """🫧 A soft body along its bone: sections (u, v, w, half depth, half width[, exponent])."""
    material, swatch, tone = INK[ink]
    p.soft(id, bone, sections, swatch, material, tone, z, **how)


def rounded(outline, steps=3):
    """🪢 The curve of the brush through the placed points of a wash, lifted corners kept, for the plate that carries it."""
    out, count = [], len(outline)
    for i in range(count):
        a, b, c, d = (outline[(i + j) % count] for j in (-1, 0, 1, 2))
        for step in range(steps):
            t = step / steps
            hard = len(b) > 2 or len(c) > 2
            out.append(tuple(b[m] + (c[m] - b[m]) * t if hard else 0.5 * (2 * b[m] + (c[m] - a[m]) * t + (2 * a[m] - 5 * b[m] + 4 * c[m] - d[m]) * t * t + (3 * b[m] - a[m] - 3 * c[m] + d[m]) * t ** 3) for m in (0, 1)))
    return out


def board_(p, id, bone, ink, z, outline, half, role="body", holes=(), hatch=None):
    """🪚 A board sawn to a hand-drawn side outline (world x, y): the wash in the elevation and the plate of that outline, `half` thick to either side."""
    material, swatch, tone = INK[ink]
    p.s.wash(E_, id, bone, outline, swatch, tone, z, role=role, holes=holes, hatch=hatch)
    p.add(cut(id, bone, material, swatch, [p.local(bone, (q[0], q[1], 0))[:2] for q in rounded(outline)], "xy", -half, half, role=role, tone=tone - .15))


def touch(p, id, bone, ink, z, outline, half):
    """💧 A second touch on the face of a board (world x, y): the glaze in the elevation and a thin plate of its curve standing proud on both faces."""
    material, swatch, tone = INK[ink]
    p.s.glaze(E_, id, bone, outline, swatch, tone, z)
    p.add(cut(id, bone, material, swatch, [p.local(bone, (q[0], q[1], 0))[:2] for q in rounded(outline)], "xy", -half, half, role="texture", tone=tone - .12))


def sheet(p, id, ink, z, outline, lo, hi, role="body"):
    """🧺 A lying sheet on the blanket bone: the plan wash of a hand-drawn outline (x, z) and its plate between two heights."""
    material, swatch, tone = INK[ink]
    p.s.wash(P_, id, "blanket", outline, swatch, tone, z, role=role)
    p.add(cut(id, "blanket", material, swatch, [(q[1], q[0] + 0.556) for q in rounded(outline)], "zx", lo, hi, role=role, tone=tone - .12))


def hide(p, view, ids):
    """🙈 Takes the twin behind its sibling out of one view, so the wash does not double."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def dapple(p, id, at, radius, side=-1):
    """🔘 One dapple on the flank of the barrel: a round touch in the elevation and a small lens on the flank (u, v along the barrel)."""
    u, v = at
    body(p, id, "barrel", "grey2", 4.2, [(u - radius, v, side * 0.094, radius * .5, 0.008), (u, v + 0.002, side * 0.097, radius, 0.012), (u + radius, v, side * 0.094, radius * .5, 0.008)], line=False, views=(E_,) if side < 0 else (), cap=(0.004, 0.004), flow=0)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.64, 0.0), (-0.3, 0.004), (0.2, 0.002), (0.68, 0.0), (0.7, -0.016), (0.3, -0.03), (-0.2, -0.027), (-0.62, -0.014)])
    s.ground(F_, "ground", ROOT, [(-0.32, 0.0), (0.0, 0.004), (0.33, 0.0), (0.36, -0.016), (0.1, -0.03), (-0.3, -0.018)])
    s.ground(P_, "ground", ROOT, [(0.3, -0.262), (0.61, -0.23), (0.616, 0.14), (0.648, -0.02), (0.64, -0.27), (0.42, -0.296)])
    s.wash(E_, "blanket", "blanket", [(-0.556, 0.0, K), (-0.553, 0.02, K), (-0.2, 0.022), (0.2, 0.018), (0.6, 0.021, K), (0.604, 0.0, K)], "ultramarine-pale", .86, 1, curve=False)
    s.wash(F_, "blanket", "blanket", [(-0.25, 0.0, K), (-0.248, 0.021, K), (0.02, 0.018), (0.248, 0.021, K), (0.25, 0.0, K)], "ultramarine-pale", .86, 1, curve=False)
    sheet(p, "blanket", "felt", 1, [(-0.556, -0.215), (-0.548, -0.243), (-0.52, -0.25), (-0.2, -0.247), (0.2, -0.25), (0.57, -0.248), (0.598, -0.24), (0.604, -0.21), (0.601, 0.0), (0.604, 0.214), (0.596, 0.243), (0.566, 0.25), (0.1, 0.246), (-0.3, 0.25), (-0.524, 0.248), (-0.55, 0.24), (-0.556, 0.2), (-0.553, 0.0)], 0.0, 0.02)
    sheet(p, "blanket-fold", "felt2", 1.1, [(0.26, -0.24), (0.42, -0.238), (0.578, -0.237), (0.595, -0.205), (0.594, -0.09), (0.59, 0.02), (0.583, -0.08), (0.578, -0.19), (0.55, -0.222), (0.42, -0.226), (0.33, -0.23)], 0.016, 0.024, role="texture")
    s.pencil(P_, "blanket-seam", "blanket", [(-0.55, 0.012), (-0.2, 0.004), (0.2, 0.01), (0.598, 0.002)], 1.2)
    for j, x in enumerate((-0.44, -0.02, 0.4)):
        s.pencil(P_, f"quilt-{j}", "blanket", [(x, 0.235), (x + 0.03, 0.19), (x, 0.15), (x + 0.03, 0.105), (x + 0.002, 0.06)], 1.2, curve=False)
        s.pencil(P_, f"quilt-low-{j}", "blanket", [(x + 0.06, -0.06), (x + 0.09, -0.105), (x + 0.06, -0.15), (x + 0.09, -0.2)], 1.2, curve=False)
    line(p, "crossbar-f", "crossbar-f", "red", (1.5, 4.4, 2.2), (*on(1.271, 19), -0.126, 0.012, 0.03), (*on(1.271, 19), 0.126, 0.012, 0.03), tips=False)
    line(p, "crossbar-r", "crossbar-r", "red", (1.5, 0.8, 2.2), (*on(1.271, -19), -0.126, 0.012, 0.03), (*on(1.271, -19), 0.126, 0.012, 0.03), tips=False)
    for side, z in (("l", 0.139), ("r", -0.139)):
        line(p, f"rocker-{side}", f"rocker-{side}", "red", (5, 4.45, 2), *((*on(r, a, z), 0.029, 0.013, 4) for a, r in ((-21.7, 1.271), (-15, 1.273), (-7.5, 1.27), (0, 1.271), (7, 1.272), (14.5, 1.27), (21.7, 1.271))))
        line(p, f"leg-f{side}", f"leg-f{side}", "grey", (4.5, 4.5, 2.5), (0.303, 0.076, z * .813, 0.027, 0.013, 4), (0.27, 0.16, z * .813, 0.027, 0.013, 4), (0.215, 0.3, z * .813, 0.034, 0.013, 4), (0.15, 0.434, z * .813, 0.047, 0.013, 4))
        line(p, f"leg-r{side}", f"leg-r{side}", "grey", (4.5, 2.4, 2.5), (-0.29, 0.076, z * .813, 0.027, 0.013, 4), (-0.256, 0.16, z * .813, 0.028, 0.013, 4), (-0.2, 0.3, z * .813, 0.034, 0.013, 4), (-0.147, 0.434, z * .813, 0.047, 0.013, 4))
    line(p, "rocker-deep", "rocker-r", "red2", 5.1, *((*on(1.288, a, -0.142), 0.011, 0.014) for a in (-3, 3, 9, 14.5, 19)), line=False, views=(E_,))
    line(p, "tip-worn", "rocker-r", "worn", 5.2, *((*on(1.268, a, -0.141), r, 0.015) for a, r in ((19.6, 0.012), (21.4, 0.022), (23, 0.02))), line=False, views=(E_,))
    line(p, "heel-worn", "rocker-r", "worn", 5.2, *((*on(1.276, a, -0.141), r, 0.015) for a, r in ((-23, 0.018), (-21.4, 0.017), (-19.4, 0.009))), line=False, views=(E_,))
    plate = [on(1.286, -11.4), on(1.288, -6.6), on(1.256, -6.5), on(1.255, -11.5)]
    s.wash(E_, "mending-plate", "rocker-r", [(*q, K) for q in plate], "ultramarine-pale", .8, 5.4, role="detail", curve=False)
    p.add(cut("mending-plate", "rocker-r", "zinc-steel", "ultramarine-pale", [p.local("rocker-r", (*q, 0))[:2] for q in plate], "xy", -0.158, -0.15, role="detail", tone=.6))
    s.pencil(E_, "rocker-crack", "rocker-r", [on(1.247, -8.4), on(1.262, -9.2), on(1.278, -8.6), on(1.296, -9.3)], 5.35)
    line(p, "leg-fr-shade", "leg-fr", "grey2", 4.6, (0.296, 0.15, -0.118, 0.005, 0.012), (0.258, 0.25, -0.118, 0.008, 0.012), (0.212, 0.37, -0.118, 0.009, 0.012), (0.19, 0.424, -0.118, 0.006, 0.012), line=False, views=(E_,))
    line(p, "leg-rr-shade", "leg-rr", "grey2", 4.6, (-0.264, 0.11, -0.118, 0.005, 0.012), (-0.228, 0.2, -0.118, 0.008, 0.012), (-0.176, 0.31, -0.118, 0.009, 0.012), (-0.124, 0.42, -0.118, 0.006, 0.012), line=False, views=(E_,))
    s.glaze(E_, "hoof-scuff-f", "leg-fr", [(0.282, 0.068), (0.325, 0.07), (0.33, 0.09), (0.305, 0.108), (0.284, 0.094)], "burnt-sienna-pale", .85, 4.7)
    s.glaze(E_, "hoof-scuff-r", "leg-rr", [(-0.312, 0.07), (-0.27, 0.068), (-0.268, 0.094), (-0.29, 0.106), (-0.314, 0.09)], "burnt-sienna-pale", .85, 4.7)
    line(p, "footrest", "footrest", "dowel", (5.6, 4.6, 2.8), (0.245, 0.235, -0.18, 0.013, 0.013), (0.245, 0.235, 0.18, 0.013, 0.013), tips=False)
    line(p, "tail", "tail", "sisal", (3.8, 0.5, 3), (-0.266, 0.456, 0, 0.011, 0.011), (-0.278, 0.416, 0, 0.021, 0.021), (-0.306, 0.31, 0, 0.028, 0.03), (-0.326, 0.236, 0, 0.024, 0.026), (-0.334, 0.208, 0, 0.012, 0.012))
    line(p, "tail-deep", "tail", "sisal2", 3.9, (-0.284, 0.33, -0.012, 0.005, 0.02), (-0.298, 0.28, -0.014, 0.009, 0.022), (-0.314, 0.232, -0.012, 0.007, 0.018), line=False, views=(E_,))
    for j, (x, y) in enumerate(((-0.296, 0.38),)):
        s.pencil(E_, f"tail-strand-{j}", "tail", [(x, y), (x - 0.016, y - 0.07), (x - 0.03, y - 0.13)], 3.95)
    body(p, "barrel", "barrel", "grey", 4, [(0.02, 0.0, 0, 0.05, 0.06, 3), (0.05, 0.002, 0, 0.074, 0.09, 3), (0.1, 0.003, 0, 0.084, 0.101, 3), (0.28, -0.003, 0, 0.086, 0.103, 3), (0.46, 0.002, 0, 0.084, 0.1, 3), (0.51, 0.0, 0, 0.072, 0.088, 3), (0.535, 0.0, 0, 0.05, 0.06, 3)], flow=0)
    body(p, "barrel-shade", "barrel", "grey2", 4.1, [(0.3, -0.058, -0.04, 0.014, 0.05), (0.36, -0.054, -0.036, 0.026, 0.072), (0.44, -0.046, -0.034, 0.034, 0.076), (0.505, -0.03, -0.03, 0.03, 0.064)], line=False, proud=(-0.008, 0), views=(E_,))
    s.glaze(F_, "barrel-shade", "barrel", [(0.0, 0.345), (0.05, 0.348), (0.085, 0.375), (0.092, 0.43), (0.08, 0.4), (0.05, 0.368)], "neutral-tint", .62, 4.1)
    body(p, "barrel-shade-plan", "barrel", "grey2", 4.1, [(0.3, 0, -0.07, 0.01, 0.014), (0.4, 0, -0.068, 0.01, 0.024), (0.5, 0, -0.05, 0.01, 0.026)], line=False, views=(P_,), solid=False)
    s.glaze(E_, "belly-cool", "barrel", [(-0.2, 0.345), (-0.12, 0.338), (-0.11, 0.36), (-0.17, 0.372), (-0.215, 0.366)], "shadow-blue", .75, 4.15)
    for j, (at, radius) in enumerate((((0.05, 0.03), 0.02), ((0.095, -0.012), 0.024), ((0.135, 0.036), 0.017), ((0.44, 0.026), 0.019))):
        dapple(p, f"dapple-{j}", at, radius)
    for j, (at, radius) in enumerate((((0.07, 0.02), 0.022), ((0.12, -0.02), 0.018), ((0.45, 0.02), 0.018))):
        dapple(p, f"dapple-left-{j}", at, radius, side=1)
    body(p, "saddle", "saddle", "vinyl", (4.3, 3.8, 5), [(0.004, 0.004, 0, 0.091, 0.108, 3), (0.06, 0.008, 0, 0.094, 0.11, 3), (0.14, 0.006, 0, 0.093, 0.11, 3), (0.192, 0.004, 0, 0.091, 0.108, 3)], cap=(0.006, 0.006), flow=0)
    body(p, "saddle-pool", "saddle", "vinyl2", (4.4, 3.9, 5.1), [(0.07, -0.074, 0, 0.007, 0.1), (0.12, -0.07, 0, 0.014, 0.113), (0.165, -0.058, 0, 0.022, 0.113), (0.186, -0.03, 0, 0.012, 0.11)], line=False, views=(E_,))
    s.glaze(E_, "saddle-scuff", "saddle", [(-0.07, 0.49), (-0.02, 0.494), (-0.03, 0.47), (-0.075, 0.462)], "paper", .95, 4.45)
    s.glaze(P_, "saddle-pool-plan", "saddle", [(0.02, -0.102), (0.088, -0.1), (0.09, -0.05), (0.078, -0.082), (0.05, -0.092)], "sepia", .5, 5.1)
    s.pencil(E_, "saddle-crack", "saddle", [(-0.01, 0.505), (0.004, 0.47), (-0.008, 0.44), (0.006, 0.405)], 4.5, curve=False)
    s.pencil(E_, "saddle-seam", "saddle", [(-0.082, 0.5), (-0.085, 0.42), (-0.082, 0.335)], 4.5)
    s.pencil(P_, "saddle-crack", "saddle", [(-0.01, 0.09), (0.006, 0.03), (-0.006, -0.03)], 5.2, curve=False)
    head = [(0.1, 0.49, K), (0.128, 0.58), (0.178, 0.668), (0.228, 0.722), (0.247, 0.737, K), (0.25, 0.768), (0.258, 0.777, K), (0.265, 0.768, K), (0.272, 0.776, K), (0.284, 0.742, K), (0.312, 0.724), (0.365, 0.662), (0.41, 0.606), (0.442, 0.57), (0.449, 0.548), (0.44, 0.526), (0.418, 0.516, K), (0.384, 0.536), (0.348, 0.562), (0.318, 0.566), (0.297, 0.54), (0.284, 0.49), (0.262, 0.414, K)]
    board_(p, "head", "head", "grey", 6, head, 0.017)
    line(p, "head", "head", "grey", 6, (0.185, 0.45, 0, 0.075, 0.017, 6), (0.215, 0.58, 0, 0.06, 0.017, 6), (0.25, 0.7, 0, 0.04, 0.017, 6), (0.262, 0.766, 0, 0.012, 0.017, 6), views=(F_, P_), solid=False)
    line(p, "muzzle", "head", "grey", 5.9, (0.27, 0.72, 0, 0.03, 0.017, 6), (0.35, 0.63, 0, 0.045, 0.017, 6), (0.44, 0.548, 0, 0.03, 0.017, 6), views=(P_,), solid=False)
    touch(p, "jaw-shade", "head", "grey2", 6.1, [(0.31, 0.572), (0.345, 0.584), (0.385, 0.572), (0.415, 0.556), (0.438, 0.544), (0.432, 0.528), (0.415, 0.524), (0.385, 0.543), (0.348, 0.568)], 0.022)
    touch(p, "neck-shade", "head", "grey2", 6.1, [(0.215, 0.44), (0.25, 0.428), (0.268, 0.47), (0.283, 0.53), (0.268, 0.56), (0.25, 0.5), (0.235, 0.462)], 0.022)
    s.glaze(E_, "muzzle-scuff", "head", [(0.424, 0.552), (0.442, 0.56), (0.445, 0.54), (0.432, 0.528)], "burnt-sienna-pale", .85, 6.2)
    s.glaze(E_, "ear-chip", "head", [(0.254, 0.762), (0.262, 0.772), (0.27, 0.77), (0.268, 0.757)], "burnt-sienna-pale", .85, 6.2)
    s.glaze(E_, "eye", "head", ring(0.32, 0.688, [0.011, 0.009, 0.011, 0.008, 0.01]), "sepia", .5, 6.3)
    s.pencil(E_, "noseband", "head", [(0.372, 0.652), (0.386, 0.6), (0.392, 0.534)], 6.4)
    s.pencil(E_, "cheek-strap", "head", [(0.376, 0.63), (0.345, 0.648), (0.3, 0.7), (0.286, 0.738)], 6.4)
    line(p, "mane", "mane", "yarn", (6.2, 5.5, 6.2), (0.093, 0.492, 0, 0.016, 0.03), (0.12, 0.58, 0, 0.02, 0.031), (0.168, 0.668, 0, 0.021, 0.03), (0.222, 0.727, 0, 0.02, 0.03), (0.25, 0.744, 0, 0.014, 0.028))
    line(p, "mane-deep", "mane", "yarn2", 6.25, (0.11, 0.5, -0.02, 0.007, 0.014), (0.136, 0.58, -0.022, 0.01, 0.015), (0.176, 0.65, -0.02, 0.007, 0.014), line=False, views=(E_,))
    line(p, "forelock", "mane", "yarn", (6.3, 6.3, 6.3), (0.274, 0.742, 0, 0.012, 0.022), (0.302, 0.72, 0, 0.014, 0.022), (0.326, 0.688, 0, 0.009, 0.02), line=False)
    for j, (x, y) in enumerate(((0.108, 0.555), (0.14, 0.63), (0.2, 0.716))):
        s.pencil(E_, f"mane-strand-{j}", "mane", [(x - 0.012, y + 0.012), (x + 0.004, y - 0.01), (x + 0.012, y - 0.045)], 6.35)
    line(p, "handle", "handle", "dowel", (6.5, 6.5, 5.6), (0.328, 0.635, -0.13, 0.012, 0.012), (0.328, 0.635, 0.13, 0.012, 0.012), tips=False)
    hide(p, E_, {"rocker-l", "leg-fl", "leg-rl", "crossbar-f", "crossbar-r"})
    hide(p, F_, {"leg-rl", "leg-rr"})


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.65, 0.0), (-0.2, 0.006), (0.3, 0.004), (0.69, 0.0), (0.72, -0.026), (0.3, -0.05), (-0.25, -0.046), (-0.63, -0.024)])
    s.ground(F_, "ground", ROOT, [(-0.32, 0.0), (0.0, 0.006), (0.33, 0.0), (0.37, -0.026), (0.1, -0.05), (-0.3, -0.03)])
    s.ground(P_, "ground", ROOT, [(0.28, -0.265), (0.61, -0.23), (0.618, 0.13), (0.67, -0.03), (0.66, -0.29), (0.42, -0.33)])
    s.wash(E_, "blanket", "blanket", [(-0.556, 0.0, K), (-0.552, 0.026, K), (-0.1, 0.023), (0.3, 0.027), (0.6, 0.025, K), (0.604, 0.0, K)], "ultramarine-pale", .86, 1, role="texture", curve=False)
    s.wash(F_, "blanket", "blanket", [(-0.25, 0.0, K), (-0.247, 0.026, K), (0.02, 0.023), (0.248, 0.026, K), (0.25, 0.0, K)], "ultramarine-pale", .86, 1, role="texture", curve=False)
    sheet(p, "blanket", "felt", 1, [(-0.556, -0.2), (-0.53, -0.247), (-0.2, -0.25), (0.25, -0.247), (0.57, -0.25), (0.604, -0.205), (0.6, 0.02), (0.603, 0.21), (0.565, 0.25), (0.05, 0.246), (-0.52, 0.25), (-0.554, 0.2), (-0.552, 0.0)], 0.0, 0.02)
    sheet(p, "blanket-fold", "felt2", 1.1, [(0.3, -0.238), (0.575, -0.235), (0.594, -0.2), (0.59, 0.0), (0.578, -0.1), (0.55, -0.205), (0.42, -0.22)], 0.014, 0.03, role="texture")
    s.pencil(P_, "blanket-seam", "blanket", [(-0.548, 0.012), (-0.1, 0.002), (0.3, 0.012), (0.597, 0.004)], 1.2)
    line(p, "crossbar-f", "crossbar-f", "red", (1.5, 4.4, 2.2), (*on(1.271, 19), -0.126, 0.015, 0.03), (*on(1.271, 19), 0.126, 0.015, 0.03), tips=False, line=False)
    line(p, "crossbar-r", "crossbar-r", "red", (1.5, 0.8, 2.2), (*on(1.271, -19), -0.126, 0.015, 0.03), (*on(1.271, -19), 0.126, 0.015, 0.03), tips=False, line=False)
    for side, z in (("l", 0.139), ("r", -0.139)):
        line(p, f"rocker-{side}", f"rocker-{side}", "red", (5, 4.45, 2), *((*on(r, a, z), 0.029, 0.016, 4) for a, r in ((-21.8, 1.27), (-11, 1.273), (0, 1.27), (10.5, 1.272), (21.8, 1.27))))
        line(p, f"leg-f{side}", f"leg-f{side}", "grey", (4.5, 4.5, 2.5), (0.302, 0.08, z * .813, 0.03, 0.016, 4), (0.24, 0.24, z * .813, 0.03, 0.016, 4), (0.152, 0.432, z * .813, 0.046, 0.016, 4))
        line(p, f"leg-r{side}", f"leg-r{side}", "grey", (4.5, 2.4, 2.5), (-0.29, 0.08, z * .813, 0.03, 0.016, 4), (-0.228, 0.24, z * .813, 0.031, 0.016, 4), (-0.148, 0.432, z * .813, 0.046, 0.016, 4))
    line(p, "rocker-deep", "rocker-r", "red2", 5.1, *((*on(1.287, a, -0.143), 0.013, 0.02) for a in (0, 7, 13.5, 19)), line=False, views=(E_,))
    line(p, "tip-worn", "rocker-r", "worn", 5.2, *((*on(1.268, a, -0.143), r, 0.02) for a, r in ((19.4, 0.014), (21.4, 0.024), (23.1, 0.02))), line=False, views=(E_,))
    line(p, "heel-worn", "rocker-r", "worn", 5.2, *((*on(1.276, a, -0.143), r, 0.02) for a, r in ((-23, 0.018), (-21, 0.016), (-19.2, 0.01))), line=False, views=(E_,))
    line(p, "leg-fr-shade", "leg-fr", "grey2", 4.6, (0.286, 0.17, -0.122, 0.01, 0.016), (0.236, 0.3, -0.122, 0.014, 0.016), (0.19, 0.415, -0.122, 0.01, 0.016), line=False, views=(E_,))
    line(p, "footrest", "footrest", "dowel", (5.6, 4.6, 2.8), (0.245, 0.235, -0.18, 0.016, 0.016), (0.245, 0.235, 0.18, 0.016, 0.016), line=False)
    line(p, "tail", "tail", "sisal", (3.8, 0.5, 3), (-0.267, 0.455, 0, 0.014, 0.014), (-0.284, 0.4, 0, 0.024, 0.024), (-0.312, 0.29, 0, 0.03, 0.03), (-0.333, 0.21, 0, 0.016, 0.016))
    line(p, "tail-deep", "tail", "sisal2", 3.9, (-0.29, 0.34, -0.014, 0.01, 0.022), (-0.306, 0.28, -0.016, 0.015, 0.024), (-0.32, 0.23, -0.014, 0.01, 0.02), line=False, views=(E_,))
    body(p, "barrel", "barrel", "grey", 4, [(0.022, 0.0, 0, 0.052, 0.062, 3), (0.075, 0.003, 0, 0.083, 0.1, 3), (0.27, -0.003, 0, 0.087, 0.103, 3), (0.475, 0.003, 0, 0.083, 0.1, 3), (0.53, 0.0, 0, 0.052, 0.062, 3)])
    body(p, "barrel-shade", "barrel", "grey2", 4.1, [(0.3, -0.055, -0.04, 0.018, 0.055), (0.39, -0.05, -0.034, 0.032, 0.082), (0.5, -0.032, -0.03, 0.03, 0.07)], line=False, proud=(-0.014, 0), views=(E_,))
    s.glaze(F_, "barrel-shade", "barrel", [(0.0, 0.343), (0.06, 0.35), (0.092, 0.39), (0.094, 0.44), (0.07, 0.385)], "neutral-tint", .62, 4.1)
    s.glaze(E_, "belly-cool", "barrel", [(-0.21, 0.35), (-0.12, 0.342), (-0.11, 0.37), (-0.2, 0.38)], "shadow-blue", .75, 4.15)
    dapple(p, "dapple-0", (0.06, 0.02), 0.028)
    dapple(p, "dapple-1", (0.12, -0.02), 0.022)
    body(p, "saddle", "saddle", "vinyl", (4.3, 3.8, 5), [(0.006, 0.004, 0, 0.092, 0.109, 3), (0.1, 0.008, 0, 0.095, 0.112, 3), (0.19, 0.004, 0, 0.092, 0.109, 3)], cap=(0.008, 0.008))
    body(p, "saddle-pool", "saddle", "vinyl2", (4.4, 3.9, 5.1), [(0.08, -0.07, 0, 0.01, 0.104), (0.135, -0.064, 0, 0.02, 0.12), (0.184, -0.045, 0, 0.022, 0.118)], line=False, views=(E_,))
    s.pencil(E_, "saddle-crack", "saddle", [(-0.01, 0.505), (0.006, 0.46), (-0.008, 0.415), (0.004, 0.37)], 4.5, curve=False)
    board_(p, "head", "head", "grey", 6, [(0.102, 0.485, K), (0.14, 0.6), (0.2, 0.695), (0.248, 0.738, K), (0.262, 0.776, K), (0.282, 0.74, K), (0.33, 0.706), (0.4, 0.618), (0.448, 0.552), (0.438, 0.522), (0.414, 0.512, K), (0.35, 0.56), (0.31, 0.558), (0.288, 0.5), (0.262, 0.414, K)], 0.02)
    line(p, "head", "head", "grey", 6, (0.185, 0.455, 0, 0.075, 0.02, 5), (0.225, 0.6, 0, 0.055, 0.02, 5), (0.26, 0.755, 0, 0.02, 0.02, 5), views=(F_, P_), solid=False)
    line(p, "muzzle", "head", "grey", 5.9, (0.27, 0.72, 0, 0.03, 0.02, 5), (0.35, 0.63, 0, 0.045, 0.02, 5), (0.438, 0.548, 0, 0.03, 0.02, 5), views=(P_,), solid=False)
    touch(p, "jaw-shade", "head", "grey2", 6.1, [(0.3, 0.556), (0.34, 0.586), (0.4, 0.578), (0.436, 0.546), (0.418, 0.524), (0.35, 0.57)], 0.03)
    s.glaze(E_, "eye", "head", ring(0.322, 0.69, [0.016, 0.013, 0.016, 0.012, 0.015]), "sepia", .5, 6.3)
    s.pencil(E_, "noseband", "head", [(0.376, 0.652), (0.39, 0.595), (0.396, 0.53)], 6.4)
    line(p, "mane", "mane", "yarn", (6.2, 5.5, 6.2), (0.095, 0.495, 0, 0.018, 0.032), (0.14, 0.61, 0, 0.022, 0.033), (0.2, 0.705, 0, 0.022, 0.032), (0.25, 0.745, 0, 0.016, 0.03))
    line(p, "mane-deep", "mane", "yarn2", 6.25, (0.112, 0.5, -0.02, 0.009, 0.018), (0.142, 0.585, -0.022, 0.013, 0.019), (0.18, 0.65, -0.02, 0.009, 0.018), line=False, views=(E_,))
    line(p, "forelock", "mane", "yarn", (6.3, 6.3, 6.3), (0.276, 0.742, 0, 0.015, 0.024), (0.325, 0.69, 0, 0.015, 0.024), line=False)
    s.pencil(E_, "mane-strand", "mane", [(0.13, 0.63), (0.15, 0.6), (0.16, 0.54)], 6.35)
    line(p, "handle", "handle", "dowel", (6.5, 6.5, 5.6), (0.328, 0.635, -0.13, 0.015, 0.015), (0.328, 0.635, 0.13, 0.015, 0.015), line=False)
    hide(p, E_, {"rocker-l", "leg-fl", "leg-rl", "crossbar-f", "crossbar-r"})
    hide(p, F_, {"leg-rl", "leg-rr"})


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.66, 0.0), (-0.1, 0.012), (0.5, 0.006), (0.7, 0.0), (0.74, -0.05), (0.3, -0.1), (-0.3, -0.09), (-0.64, -0.05)])
    s.ground(F_, "ground", ROOT, [(-0.33, 0.0), (0.0, 0.01), (0.34, 0.0), (0.4, -0.05), (0.1, -0.1), (-0.3, -0.06)])
    s.ground(P_, "ground", ROOT, [(0.25, -0.27), (0.62, -0.23), (0.625, 0.12), (0.7, -0.04), (0.69, -0.31), (0.4, -0.37)])
    s.wash(E_, "blanket", "blanket", [(-0.556, 0.0, K), (-0.55, 0.034, K), (-0.1, 0.03), (0.3, 0.036), (0.6, 0.032, K), (0.604, 0.0, K)], "ultramarine-pale", .86, 1, role="texture", curve=False)
    s.wash(F_, "blanket", "blanket", [(-0.25, 0.0, K), (-0.246, 0.034, K), (0.02, 0.03), (0.247, 0.035, K), (0.25, 0.0, K)], "ultramarine-pale", .86, 1, role="texture", curve=False)
    sheet(p, "blanket", "felt", 1, [(-0.556, -0.18), (-0.5, -0.247), (0.02, -0.25), (0.55, -0.246), (0.604, -0.19), (0.6, 0.2), (0.545, 0.25), (0.05, 0.245), (-0.5, 0.25), (-0.552, 0.19)], 0.0, 0.02)
    sheet(p, "blanket-fold", "felt2", 1.1, [(0.34, -0.236), (0.56, -0.232), (0.592, -0.18), (0.588, -0.04), (0.57, -0.14), (0.52, -0.208)], 0.012, 0.036, role="texture")
    for side, z in (("l", 0.139), ("r", -0.139)):
        line(p, f"rocker-{side}", f"rocker-{side}", "red", (5, 4.45, 2), *((*on(1.266, a, z), 0.033, 0.03) for a in (-21.5, -11, 0.5, 11.5, 22)), line=False)
        line(p, f"leg-f{side}", f"leg-f{side}", "grey", (4.5, 4.5, 2.5), (0.3, 0.09, z * .82, 0.03, 0.03), (0.225, 0.27, z * .82, 0.032, 0.03), (0.16, 0.43, z * .82, 0.038, 0.03), line=False)
        line(p, f"leg-r{side}", f"leg-r{side}", "grey", (4.5, 2.4, 2.5), (-0.29, 0.09, z * .82, 0.03, 0.03), (-0.215, 0.27, z * .82, 0.032, 0.03), (-0.155, 0.43, z * .82, 0.038, 0.03), line=False)
    line(p, "rocker-deep", "rocker-r", "red2", 5.1, *((*on(1.284, a, -0.143), 0.019, 0.032) for a in (-3, 5, 12, 19)), line=False, views=(E_,))
    line(p, "tip-worn", "rocker-r", "worn", 5.2, *((*on(1.262, a, -0.141), 0.022, 0.033) for a in (19.5, 21.5, 23.2)), line=False, views=(E_,))
    line(p, "footrest", "footrest", "dowel", (5.6, 4.6, 2.8), (0.245, 0.235, -0.18, 0.03, 0.03), (0.245, 0.235, 0.18, 0.03, 0.03), line=False)
    line(p, "tail", "tail", "sisal", (3.8, 0.5, 3), (-0.268, 0.455, 0, 0.018, 0.018), (-0.292, 0.37, 0, 0.03, 0.03), (-0.322, 0.26, 0, 0.032, 0.032), (-0.335, 0.2, 0, 0.018, 0.018), line=False)
    body(p, "barrel", "barrel", "grey", 4, [(0.03, 0.0, 0, 0.055, 0.066, 3), (0.09, 0.003, 0, 0.086, 0.1, 3), (0.28, -0.003, 0, 0.09, 0.104, 3), (0.47, 0.003, 0, 0.085, 0.1, 3), (0.525, 0.0, 0, 0.056, 0.066, 3)])
    body(p, "barrel-shade", "barrel", "grey2", 4.1, [(0.3, -0.05, -0.04, 0.026, 0.06), (0.4, -0.047, -0.034, 0.04, 0.09), (0.5, -0.03, -0.03, 0.03, 0.07)], line=False, proud=(-0.022, 0), views=(E_,))
    s.glaze(F_, "barrel-shade", "barrel", [(0.0, 0.34), (0.07, 0.352), (0.096, 0.44), (0.06, 0.39)], "neutral-tint", .62, 4.1)
    body(p, "saddle", "saddle", "vinyl", (4.3, 3.8, 5), [(0.012, 0.004, 0, 0.094, 0.11, 3), (0.1, 0.007, 0, 0.097, 0.113, 3), (0.186, 0.004, 0, 0.094, 0.11, 3)], line=False, cap=(0.012, 0.012))
    board_(p, "head", "head", "grey", 6, [(0.115, 0.47, K), (0.16, 0.6), (0.228, 0.71), (0.262, 0.768, K), (0.292, 0.716), (0.37, 0.64), (0.447, 0.548, K), (0.412, 0.5, K), (0.335, 0.548), (0.288, 0.5), (0.26, 0.415, K)], 0.03)
    line(p, "head", "head", "grey", 6, (0.19, 0.46, 0, 0.07, 0.03, 4), (0.23, 0.6, 0, 0.055, 0.03, 4), (0.262, 0.745, 0, 0.03, 0.03, 4), views=(F_, P_), solid=False)
    line(p, "muzzle", "head", "grey", 5.9, (0.27, 0.71, 0, 0.04, 0.03, 4), (0.35, 0.62, 0, 0.045, 0.03, 4), (0.43, 0.54, 0, 0.03, 0.03, 4), views=(P_,), solid=False)
    touch(p, "jaw-shade", "head", "grey2", 6.1, [(0.3, 0.552), (0.35, 0.585), (0.4, 0.575), (0.432, 0.54), (0.41, 0.512), (0.345, 0.552)], 0.05)
    line(p, "mane", "mane", "yarn", (6.2, 5.5, 6.2), (0.1, 0.5, 0, 0.026, 0.045), (0.155, 0.63, 0, 0.03, 0.045), (0.238, 0.74, 0, 0.026, 0.045), line=False)
    line(p, "handle", "handle", "dowel", (6.5, 6.5, 5.6), (0.328, 0.635, -0.13, 0.024, 0.024), (0.328, 0.635, 0.13, 0.024, 0.024), line=False)
    hide(p, E_, {"rocker-l", "leg-fl", "leg-rl"})
    hide(p, F_, {"leg-rl", "leg-rr"})


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.68, 0.0), (0.0, 0.03), (0.72, 0.0), (0.8, -0.12), (0.1, -0.2), (-0.62, -0.12)])
    s.ground(F_, "ground", ROOT, [(-0.36, 0.0), (0.02, 0.03), (0.38, 0.0), (0.46, -0.12), (0.05, -0.2), (-0.32, -0.12)])
    s.ground(P_, "ground", ROOT, [(0.2, -0.3), (0.64, -0.24), (0.65, 0.1), (0.78, -0.1), (0.7, -0.4), (0.35, -0.44)])
    s.wash(E_, "blanket", "blanket", [(-0.556, 0.0, K), (-0.55, 0.05, K), (0.0, 0.04), (0.6, 0.05, K), (0.604, 0.0, K)], "ultramarine-pale", .86, 1, role="texture", curve=False)
    s.wash(F_, "blanket", "blanket", [(-0.25, 0.0, K), (-0.246, 0.05, K), (0.247, 0.05, K), (0.25, 0.0, K)], "ultramarine-pale", .86, 1, role="texture", curve=False)
    sheet(p, "blanket", "felt", 1, [(-0.556, -0.17), (-0.48, -0.25), (0.54, -0.247), (0.604, -0.18), (0.6, 0.19), (0.53, 0.25), (-0.49, 0.248), (-0.553, 0.18)], 0.0, 0.03, role="texture")
    for side, z in (("l", 0.125), ("r", -0.125)):
        line(p, f"rocker-{side}", f"rocker-{side}", "red", (5, 4.45, 2), *((*on(1.25, a, z), 0.045, 0.04) for a in (-21, -7, 8, 22)), line=False)
        line(p, f"leg-f{side}", f"leg-f{side}", "grey", (4.5, 4.5, 2.5), (0.29, 0.13, z * .8, 0.04, 0.038), (0.17, 0.42, z * .8, 0.048, 0.038), line=False)
        line(p, f"leg-r{side}", f"leg-r{side}", "grey", (4.5, 2.4, 2.5), (-0.28, 0.13, z * .8, 0.04, 0.038), (-0.17, 0.42, z * .8, 0.048, 0.038), line=False)
    line(p, "rocker-deep", "rocker-r", "red2", 5.1, *((*on(1.266, a, -0.13), 0.03, 0.045) for a in (4, 12, 20)), line=False, views=(E_,))
    line(p, "tail", "tail", "sisal", (3.8, 0.5, 3), (-0.275, 0.44, 0, 0.035, 0.035), (-0.31, 0.32, 0, 0.045, 0.045), (-0.335, 0.21, 0, 0.03, 0.03), line=False)
    body(p, "barrel", "barrel", "grey", 4, [(0.04, 0.0, 0, 0.07, 0.08, 3), (0.27, 0.0, 0, 0.095, 0.105, 3), (0.51, 0.0, 0, 0.07, 0.08, 3)])
    body(p, "saddle", "saddle", "vinyl", (4.3, 3.8, 5), [(0.0, 0.008, 0, 0.1, 0.115, 3), (0.1, 0.01, 0, 0.104, 0.118, 3), (0.2, 0.008, 0, 0.1, 0.115, 3)], line=False, cap=(0.02, 0.02))
    board_(p, "head", "head", "grey", 6, [(0.1, 0.46, K), (0.18, 0.64), (0.262, 0.77, K), (0.36, 0.67), (0.447, 0.55, K), (0.4, 0.48, K), (0.3, 0.52), (0.27, 0.41, K)], 0.0375, role="texture")
    line(p, "head", "head", "grey", 6, (0.2, 0.47, 0, 0.08, 0.0375, 4), (0.262, 0.74, 0, 0.04, 0.0375, 4), views=(F_, P_), solid=False, line=False)
    line(p, "muzzle", "head", "grey", 5.9, (0.28, 0.7, 0, 0.05, 0.0375, 4), (0.42, 0.54, 0, 0.04, 0.0375, 4), views=(P_,), solid=False, line=False)
    touch(p, "jaw-drop", "head", "grey2", 6.1, [(0.31, 0.56), (0.39, 0.6), (0.43, 0.545), (0.395, 0.5), (0.33, 0.535)], 0.07)
    line(p, "handle", "handle", "dowel", (6.5, 6.5, 5.6), (0.328, 0.635, -0.13, 0.04, 0.04), (0.328, 0.635, 0.13, 0.04, 0.04), line=False)
    hide(p, E_, {"rocker-l", "leg-fl", "leg-rl", "handle"})
    hide(p, F_, {"leg-rl", "leg-rr"})


SHEETS = [
    (50, s50,
     [("The horse as built, part by part: the rounded barrel with a neutral touch under the belly and four dapples, the board-cut head held high with ear, eye, bridle and a shaded jaw, stiff splayed leg boards lapped inside the bow rockers, the red vinyl saddle with a sepia pool, a crack and a seam, the yarn mane and forelock in ochre with sienna and three strands, the sisal tail, handle and footrest dowels, and the folded blanket with its seam and quilting.", "Das Pferd wie gebaut, Teil für Teil: der gerundete Rumpf mit einem neutralen Tupfer unter dem Bauch und vier Apfelflecken, der hoch getragene Brettkopf mit Ohr, Auge, Zaum und beschattetem Kinn, steife gespreizte Beinbretter innen an den Bogenkufen, der rote Kunstledersattel mit einer Sepia-Lache, einem Riss und einer Naht, Garnmähne und Stirnschopf in Ocker mit Siena und drei Strähnen, der Sisalschweif, Griff- und Fussstange und die gefaltete Decke mit Naht und Steppung."),
      ("True sizes: rockers 58 by 26 mm, leg boards 26 mm, head board 34 mm, dowels 24 and 26 mm, blanket 20 mm.", "Wahre Masse: Kufen 58 auf 26 mm, Beinbretter 26 mm, Kopfbrett 34 mm, Rundstäbe 24 und 26 mm, Decke 20 mm."),
      ("The traces of use are touches: paint worn to sienna at both rocker tips, the zinc mending plate over a pencil crack on the right rocker, the chipped ear tip and the scuffed muzzle and hooves as bare warm wood, the saddle scuff as paper.", "Die Gebrauchsspuren sind Tupfer: an beiden Kufenspitzen zu Siena abgewetzte Farbe, die Zinklasche über einem Bleistiftriss an der rechten Kufe, die abgesplitterte Ohrspitze sowie abgestossenes Maul und Hufe als warmes rohes Holz, die Scheuerstelle am Sattel als Papier."),
      ("Bolts and staples, the girth, the far rocker and far legs in the side view (they would double the wash), strokes on the moving parts in front and plan.", "Schrauben und Klammern, der Sattelgurt, die hintere Kufe und die hinteren Beine in der Seitenansicht (sie würden die Lavierung verdoppeln), Striche auf den bewegten Teilen in Vorderansicht und Grundriss.")],
     [("A soft barrel with a neutral lens under the belly and seven dapple lenses, the head as a 34 mm plate of its hand-drawn outline with jaw and neck touches 5 mm proud, four leg strokes with two shaded edges, two bow rockers with the full red low, worn tips and the zinc plate, saddle with its sepia pool, mane with a sienna rub, forelock, tail with a sienna strand, two dowels, two cross bars and the blanket sheet with its fold.", "Ein weicher Rumpf mit einer neutralen Linse unter dem Bauch und sieben Apfelflecken als Linsen, der Kopf als 34 mm starke Platte seines handgezeichneten Umrisses mit 5 mm vorstehenden Tupfern an Kinn und Hals, vier Beinstriche mit zwei beschatteten Kanten, zwei Bogenkufen mit dem vollen Rot unten, abgewetzten Spitzen und der Zinklasche, Sattel mit Sepia-Lache, Mähne mit Siena-Reibstelle, Stirnschopf, Schweif mit Siena-Strähne, zwei Rundstäbe, zwei Querleisten und das Deckentuch mit seiner Falte."),
      ("As the 1:50 drawing; the cross bars are 60 by 24 mm strokes.", "Wie die Zeichnung 1:50; die Querleisten sind Striche von 60 auf 24 mm."),
      ("Legs and rockers are brush strokes with a softened board section, not sawn profiles; the saddle is a solid cushion round the barrel.", "Beine und Kufen sind Pinselstriche mit weichem Brettquerschnitt, keine gesägten Profile; der Sattel ist ein volles Polster um den Rumpf."),
      ("Ground wash, pencil strokes, eye, scuffs, blanket quilting (paint and pencil on the paper).", "Bodenlavierung, Bleistiftstriche, Auge, Scheuerstellen, Steppung der Decke (Farbe und Bleistift auf dem Papier).")]),
    (100, s100,
     [("Small forms merged: barrel with one neutral touch, a cool glaze and two dapples, the head with a plain ear, a sepia eye, one bridle stroke and the shaded jaw, legs with one shaded edge, rockers with the full red low and both tips worn, saddle with pool and one crack, mane with one strand, forelock, tail, the dowels as ochre lines.", "Kleine Formen vereint: Rumpf mit einem neutralen Tupfer, einer kühlen Lasur und zwei Apfelflecken, der Kopf mit schlichtem Ohr, Sepia-Auge, einem Zaumstrich und beschattetem Kinn, Beine mit einer beschatteten Kante, Kufen mit dem vollen Rot unten und beiden abgewetzten Spitzen, Sattel mit Lache und einem Riss, Mähne mit einer Strähne, Stirnschopf, Schweif, die Rundstäbe als Ockerlinien."),
      ("Rockers and legs painted 32 mm wide, head board 40 mm, dowels 30 to 32 mm, blanket 26 mm (0.26 mm on paper).", "Kufen und Beine 32 mm breit gemalt, Kopfbrett 40 mm, Rundstäbe 30 bis 32 mm, Decke 26 mm (0,26 mm auf dem Papier)."),
      ("Cross bars and dowels are line-less brush lines; the blanket edge carries no pencil in the elevations.", "Querleisten und Rundstäbe sind Pinsellinien ohne Kontur; die Deckenkante trägt in den Ansichten keinen Bleistift."),
      ("Mending plate (dropped by the asset at this scale), ear chip, scuffs, quilting, saddle seam.", "Flicklasche (vom Asset in diesem Massstab weggelassen), Ohrkerbe, Scheuerstellen, Steppung, Sattelnaht.")],
     [("Barrel with a lens 14 mm proud and two dapples, the head plate 40 mm with a jaw touch 10 mm proud, four leg strokes and one shaded edge, rockers with the red stroke low and two worn tips, saddle with pool, mane with rub, forelock, tail with strand, dowels, cross bars, blanket with fold.", "Rumpf mit einer 14 mm vorstehenden Linse und zwei Apfelflecken, die Kopfplatte 40 mm mit einem 10 mm vorstehenden Kinntupfer, vier Beinstriche und eine beschattete Kante, Kufen mit dem roten Strich unten und zwei abgewetzten Spitzen, Sattel mit Lache, Mähne mit Reibstelle, Stirnschopf, Schweif mit Strähne, Rundstäbe, Querleisten, Decke mit Falte."),
      ("Boards 32 mm, head 40 mm, dowels 30 to 32 mm round.", "Bretter 32 mm, Kopf 40 mm, Rundstäbe 30 bis 32 mm rund."),
      ("The legs are three-point strokes without a hoof; the ear is the point of the head plate.", "Die Beine sind Striche aus drei Punkten ohne Huf; das Ohr ist die Spitze der Kopfplatte."),
      ("Mending plate, ground wash, eye, bridle and crack strokes.", "Flicklasche, Bodenlavierung, Auge, Zaum- und Rissstriche.")]),
    (200, s200,
     [("One wash per mass: the barrel and the head in pencil, legs, rockers, tail, mane and dowels as line-less brush lines, the saddle as the one full red, a neutral touch under the belly and at the jaw, the full red low on the front of the rocker and one worn sienna tip, the blanket with one fold.", "Eine Lavierung je Masse: Rumpf und Kopf in Bleistift, Beine, Kufen, Schweif, Mähne und Rundstäbe als Pinsellinien ohne Kontur, der Sattel als das eine volle Rot, ein neutraler Tupfer unter dem Bauch und am Kinn, das volle Rot unten vorn an der Kufe und eine abgewetzte Spitze in Siena, die Decke mit einer Falte."),
      ("Everything thin painted 60 mm wide (0.3 mm on paper): rockers 66 by 60 mm, legs, head board, dowels 48 to 60 mm, mane 90 mm; blanket 34 mm.", "Alles Dünne 60 mm breit gemalt (0,3 mm auf dem Papier): Kufen 66 auf 60 mm, Beine, Kopfbrett, Rundstäbe 48 bis 60 mm, Mähne 90 mm; Decke 34 mm."),
      ("Ear and forelock merge into the pointed poll; the handle is one dot on the cheek in the side view.", "Ohr und Stirnschopf gehen in der spitzen Genickpartie auf; der Griff ist in der Seitenansicht ein Punkt auf der Wange."),
      ("Cross bars, dapples, eye, bridle, saddle pool, every pencil detail.", "Querleisten, Apfelflecken, Auge, Zaum, Sattellache, alle Bleistiftdetails.")],
     [("Barrel with a lens 22 mm proud, head plate 60 mm with a jaw touch 20 mm proud, four leg strokes, two rockers with one red stroke and one worn tip, saddle cushion, mane, tail, two dowels, blanket with a fold plate 16 mm proud.", "Rumpf mit einer 22 mm vorstehenden Linse, Kopfplatte 60 mm mit einem 20 mm vorstehenden Kinntupfer, vier Beinstriche, zwei Kufen mit einem roten Strich und einer abgewetzten Spitze, Sattelpolster, Mähne, Schweif, zwei Rundstäbe, Decke mit einer 16 mm vorstehenden Faltenplatte."),
      ("Strokes 60 mm round, head plate 60 mm, mane 90 mm wide.", "Striche 60 mm rund, Kopfplatte 60 mm, Mähne 90 mm breit."),
      ("Rockers and legs are round strokes; the rockers are not joined by bars.", "Kufen und Beine sind runde Striche; die Kufen sind nicht durch Leisten verbunden."),
      ("Cross bars, forelock, dapples, ground wash.", "Querleisten, Stirnschopf, Apfelflecken, Bodenlavierung.")]),
    (500, s500,
     [("The sign of the rocking horse: the barrel as the one shape in pencil, the head as a pale pointed wedge with a neutral drop at the jaw, the saddle as a red drop, two pale leg strokes on a pale red bow with one full red stroke, an ochre tail, the handle as an ochre bar in front and plan, the blanket as a blue sheet on the blue dash.", "Das Zeichen des Schaukelpferds: der Rumpf als einzige Form in Bleistift, der Kopf als heller spitzer Keil mit einem neutralen Tropfen am Kinn, der Sattel als roter Tropfen, zwei helle Beinstriche auf einem hellroten Bogen mit einem vollroten Strich, ein ockerfarbener Schweif, der Griff als Ockerbalken in Vorderansicht und Grundriss, die Decke als blaues Tuch auf dem blauen Strich."),
      ("Legs, rockers, tail and handle painted 75 to 90 mm wide, head board 75 mm, blanket 50 mm.", "Beine, Kufen, Schweif und Griff 75 bis 90 mm breit gemalt, Kopfbrett 75 mm, Decke 50 mm."),
      ("Ear, mane and forelock merge into the head wedge; the rockers move in to 125 mm from the axis so that the legs meet them.", "Ohr, Mähne und Stirnschopf gehen im Kopfkeil auf; die Kufen rücken auf 125 mm an die Achse, damit die Beine sie treffen."),
      ("Footrest, cross bars, blanket fold, worn tips, the handle in the side view, every pencil detail.", "Fussstange, Querleisten, Deckenfalte, abgewetzte Spitzen, der Griff in der Seitenansicht, alle Bleistiftdetails.")],
     [("A barrel, the head wedge as a 75 mm plate with a jaw drop 32 mm proud, a saddle cushion, four leg strokes, two rockers with one red stroke, tail, handle and the blanket sheet.", "Ein Rumpf, der Kopfkeil als 75 mm starke Platte mit einem 32 mm vorstehenden Kinntropfen, ein Sattelpolster, vier Beinstriche, zwei Kufen mit einem roten Strich, Schweif, Griff und das Deckentuch."),
      ("Strokes 76 to 90 mm round, blanket 30 mm.", "Striche 76 bis 90 mm rund, Decke 30 mm."),
      ("The tail keeps its own body on its swinging bone; the legs are two-point strokes.", "Der Schweif behält seinen eigenen Körper am schwingenden Knochen; die Beine sind Striche aus zwei Punkten."),
      ("Footrest, cross bars, mane, ground wash.", "Fussstange, Querleisten, Mähne, Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
