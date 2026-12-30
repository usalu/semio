"""🪴 Goofy used balcony furniture set: every number placed by hand in the frame of its bone (metres along the leg or board, off its face, left).

Usage: python3 used-balcony-furniture-set.py [50 100 200 500]
Chair B is the mirror image of chair A: the sign m flips every number off the face.
See ../style-notes-goofy.md and ../reports/used-balcony-furniture-set.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import LIMB, n, quaternion
from objects_board import Board, text

SLUG = "🪑️objects/used-balcony-furniture-set"
OLD, FRESH, ZINC = "hardwood-weathered", "hardwood-oiled", "steel-galvanised"
SIDES = (("l", 1), ("r", -1))
CHAIRS = (("chair-b", -1), ("chair-a", 1))
SHOE = {
    "table-legs": ((-0.008, 0.0140, 0.0035), (0.000, 0.0085, 0.0090), (0.013, 0.0010, 0.0165)),
    "table-cross": ((-0.4602, -0.0140, 0.0035), (-0.4522, -0.0085, 0.0090), (-0.4392, -0.0010, 0.0165)),
    "back": ((-0.006, -0.0140, 0.0035), (0.001, -0.0080, 0.0095), (0.010, -0.0010, 0.0165)),
    "legs": ((-0.4581, 0.0110, 0.0030), (-0.4476, 0.0060, 0.0080), (-0.4336, 0.0010, 0.0130)),
}


def leg(k, id, bone, sw, z, half, rows, m=1):
    """🦵 A flat hose along its bone on a foot cut level with the floor: rows of (along, half depth), `half` its half width."""
    shoe = SHOE.get(bone) or SHOE[bone.rsplit("-", 1)[1]]
    k.own(id, bone, sw, OLD, [(u, m * v, r, half * s) for (u, v, r), s in zip(shoe, (0.6, 0.85, 1.0))] + [(u, 0.0, r, half) for u, r in rows[:-2]] + [(rows[-2][0], 0.0, rows[-2][1], half * 0.9), (rows[-1][0], 0.0, rows[-1][1], half * 0.65)], w=z, exponent=2.6)


def plank(k, id, bone, sw, mat, u0, u1, v, thick, half, near=None):
    """🫓 A soap-bar board across its bone from u0 to u1."""
    k.own(id, bone, sw, mat, [(u0, v, thick * 0.72, half * 0.985), (u0 + 0.010, v, thick, half), (u1 - 0.010, v, thick, half), (u1, v, thick * 0.72, half * 0.985)], near=near, exponent=7)


def bitten(k, id, sw, v, thick, rows):
    """🍪 The far table board with its corner broken off: rows of (along, right edge, left edge)."""
    k._both(id, "table-top", sw, OLD, "body", [{"at": [n(u), n(v), n((a + b) / 2)], "rx": n(thick * s), "ry": n((b - a) / 2), "exponent": 7, "rotation": LIMB} for (u, a, b), s in zip(rows, (0.72, 1, 1, 1, 0.72))], k.world("table-top", (rows[1][0], v, 0.0)), None)


def rung(k, id, bone, sw, u, v, half, r, near=None):
    """➖ A round rail or dowel from the right to the left leg."""
    k.own_rope(id, bone, sw, OLD, (u, v, -half), (u, v, half), r, near=near)


def stain(k, id, bone, sw, skin, rows, near):
    """🩹 A flat stain lying in the face of its board: rows of (along, left, half width), `skin` the height of its face, a hair over the wood."""
    sections = []
    for i, (u, w, r) in enumerate(rows):
        a, c = rows[max(i - 1, 0)], rows[min(i + 1, len(rows) - 1)]
        length = math.hypot(c[0] - a[0], c[1] - a[1])
        tu, tw = (c[0] - a[0]) / length, (c[1] - a[1]) / length
        sections.append({"at": [n(u), n(skin + 0.004), n(w)], "rx": n(r), "ry": 0.004, "exponent": 6, "rotation": quaternion([(tw, 0.0, -tu), (0.0, 1.0, 0.0), (tu, 0.0, tw)])})
    k._both(id, bone, sw, OLD, "body", sections, k.world(bone, (sum(r[0] for r in rows) / len(rows), skin, sum(r[1] for r in rows) / len(rows))), near)


def character(k):
    k.pen = 0.09
    bitten(k, "table-slat-0", "shade", -0.025, 0.011, [(0.425, -0.296, 0.296), (0.433, -0.300, 0.300), (0.452, -0.300, 0.300), (0.512, -0.300, 0.236), (0.520, -0.296, 0.228)])
    for i, u0, u1 in ((1, 0.324, 0.419), (2, 0.223, 0.318), (4, 0.021, 0.116), (5, -0.080, 0.015)):
        plank(k, "table-slat-%d" % i, "table-top", "shade", OLD, u0, u1, -0.025, 0.011, 0.300)
    plank(k, "table-slat-3", "table-top", "sunflower", FRESH, 0.122, 0.217, -0.025, 0.011, 0.300)
    for side, s in SIDES:
        k.own("table-cleat-" + side, "table-top", "cream", OLD, [(-0.066, -0.006, 0.009, 0.010), (-0.050, -0.006, 0.013, 0.014), (0.488, -0.006, 0.013, 0.014), (0.504, -0.006, 0.009, 0.010)], w=s * 0.275, exponent=4, near=dict(p=-0.40))
        leg(k, "table-leg-c-" + side, "table-legs", "shade", s * 0.250, 0.0120, [(0.045, 0.0215), (0.120, 0.0180), (0.454, 0.0165), (0.800, 0.0185), (0.836, 0.0185), (0.855, 0.0145), (0.865, 0.0070)])
        leg(k, "table-leg-d-" + side, "table-cross", "cream", s * 0.228, 0.0115, [(-0.407, 0.0215), (-0.332, 0.0180), (0.002, 0.0165), (0.320, 0.0185), (0.356, 0.0185), (0.374, 0.0145), (0.383, 0.0070)])
        k.own_bead("table-bolt-x-" + side, "table-legs", "sky", ZINC, (0.4538, 0.0, s * 0.264), (0.0165, 0.0165, 0.010))
        k.own_bead("table-bolt-hinge-" + side, "table-legs", "sky", ZINC, (0.8481, 0.0, s * 0.291), (0.0145, 0.0145, 0.008))
        k.own_bead("table-rust-" + side, "table-legs", "cherry", ZINC, (0.372, 0.0, s * 0.2615), (0.056, 0.0115, 0.004))
    k.own("table-rack", "table-top", "cream", OLD, [(0.236, 0.001, 0.014, 0.020), (0.252, 0.006, 0.024, 0.027), (0.392, 0.007, 0.026, 0.027), (0.408, -0.002, 0.016, 0.027), (0.430, -0.003, 0.014, 0.027), (0.444, 0.007, 0.026, 0.027), (0.466, 0.006, 0.024, 0.027), (0.478, 0.001, 0.014, 0.020)], exponent=4, near=dict(p=-0.40))
    rung(k, "table-rail-c", "table-legs", "shade", 0.1175, 0.0260, 0.250, 0.0150)
    rung(k, "table-rail-d", "table-cross", "cream", -0.3450, 0.0, 0.219, 0.0145)
    rung(k, "table-dowel", "table-cross", "cream", 0.3666, 0.0, 0.219, 0.0145)
    stain(k, "table-ring", "table-top", "cherry", -0.0366, [(0.236 + 0.062 * math.cos(math.radians(a)), 0.100 + 0.062 * math.sin(math.radians(a)), r) for a, r in ((20, 0.007), (36, 0.011), (54, 0.013), (72, 0.013), (90, 0.013), (108, 0.013), (126, 0.013), (144, 0.013), (162, 0.013), (180, 0.013), (198, 0.013), (216, 0.013), (234, 0.013), (252, 0.013), (270, 0.013), (288, 0.013), (306, 0.011), (322, 0.007))], dict(p=0.10, f=-0.20, e=-1.0))
    stain(k, "table-crack", "table-top", "ink", -0.0366, [(0.0655, -0.290, 0.003), (0.066, -0.282, 0.005), (0.074, -0.138, 0.005), (0.0745, -0.130, 0.003)], dict(p=0.04, f=-0.20, e=-1.0))
    for piece, m in CHAIRS:
        back, legs, seat = piece + "-back", piece + "-legs", piece + "-seat"
        for side, s in SIDES:
            leg(k, "%s-stile-%s" % (piece, side), back, "shade", s * 0.190, 0.0115, [(0.045, 0.0215), (0.120, 0.0180), (0.356, 0.0165), (0.880, 0.0185), (0.936, 0.0185), (0.957, 0.0145), (0.967, 0.0070)], m)
            leg(k, "%s-leg-%s" % (piece, side), legs, "cream", s * 0.168, 0.0110, [(-0.400, 0.0185), (-0.330, 0.0155), (0.000, 0.0150), (0.110, 0.0160), (0.146, 0.0160), (0.162, 0.0125), (0.171, 0.0060)], m)
            k.own("%s-seat-rail-%s" % (piece, side), seat, "cream", OLD, [(-0.044, 0.0, 0.009, 0.007), (-0.030, 0.0, 0.0135, 0.0105), (0.300, 0.0, 0.0135, 0.0105), (0.314, 0.0, 0.009, 0.007)], w=s * 0.147, exponent=4, near=dict(p=-0.40, f=-0.10 * m))
            k.own_bead("%s-bolt-x-%s" % (piece, side), back, "sky", ZINC, (0.3560, 0.0, s * 0.2035), (0.0165, 0.0165, 0.009))
            k.own_bead("%s-rust-%s" % (piece, side), back, "cherry", ZINC, (0.278, 0.0, s * 0.2010), (0.052, 0.0110, 0.004))
        plank(k, piece + "-back-slat-0", back, "sunflower" if m < 0 else "cream", FRESH if m < 0 else OLD, 0.888, 0.946, 0.0, 0.0115, 0.181)
        plank(k, piece + "-back-slat-1", back, "cream", OLD, 0.822, 0.876, 0.0, 0.0115, 0.181)
        rung(k, piece + "-front-rail", back, "shade", 0.1075, -0.0240 * m, 0.190, 0.0145)
        rung(k, piece + "-rear-rail", legs, "cream", -0.3440, 0.0, 0.159, 0.0140)
        for j, u0 in enumerate((-0.047, 0.027, 0.101, 0.175, 0.249)):
            plank(k, "%s-seat-slat-%d" % (piece, j), seat, "shade", OLD, u0, u0 + 0.067, -0.0190 * m, 0.0105, 0.160)
    stain(k, "chair-a-crack", "chair-a-seat", "ink", -0.0301, [(0.1275, -0.153, 0.003), (0.128, -0.145, 0.005), (0.137, -0.013, 0.005), (0.1375, -0.005, 0.003)], dict(p=0.03, e=-1.0))
    return (
        text("The character: three thin packs of cocoa and cream slats leaning on the wall like tired sandwiches, a butter-yellow board glowing in the brown table and another in the back of chair B; set up, three fat X on cut feet, each pinned by a sky button that weeps cherry rust.", "Die Figur: drei dünne Pakete aus kakaobraunen und cremeweißen Latten lehnen wie müde Butterbrote an der Wand, ein buttergelbes Brett leuchtet im braunen Tisch und eines in der Lehne von Stuhl B; aufgestellt drei dicke X auf geraden Füßen, jedes von einem himmelblauen Knopf gehalten, der kirschroten Rost weint."),
        text("Boards 22 mm thick instead of 12 to 15 mm, legs as flat hoses with feet swollen to 43 mm, rails and dowel 29 mm, bolts swollen from 10 to 33 mm, the notched rack 54 mm wide, the broken corner 68 by 64 mm; pen 0.09 (0.225 mm contour); the outer box is the realistic one.", "Bretter 22 mm dick statt 12 bis 15 mm, Beine als flache Schläuche mit auf 43 mm geschwollenen Füßen, Stege und Rundholz 29 mm, Bolzen von 10 auf 33 mm geschwollen, die gekerbte Raste 54 mm breit, die abgebrochene Ecke 68 mal 64 mm; Stift 0,09 (0,225 mm Kontur); der Außenkasten ist der realistische."),
        text("Cocoa and cream tell the two frames of each scissor apart, although both are the same weathered wood. Traces of use: the two fresh boards in sunflower, the broken corner of the far table board, a cherry flowerpot ring on the table, one ink crack on the table and one on the seat of chair A, a cherry rust tear below each of the six scissor bolts.", "Kakaobraun und Cremeweiß unterscheiden die zwei Rahmen jeder Schere, obwohl beide dasselbe verwitterte Holz sind. Gebrauchsspuren: die zwei frischen Bretter in Sonnengelb, die abgebrochene Ecke des äußersten Tischbretts, ein kirschroter Blumentopfring auf dem Tisch, je ein Tuscheriss im Tisch und im Sitz von Stuhl A, eine kirschrote Rostträne unter jedem der sechs Scherenbolzen."),
        text("Hinge bolts and seat pins of the chairs, two of the three cracks at the table edge.", "Drehbolzen und Sitzstifte der Stühle, zwei der drei Risse am Tischrand."),
    )


def toy(k):
    k.pen = 0.07
    bitten(k, "table-slat-0", "shade", -0.027, 0.015, [(0.382, -0.295, 0.295), (0.392, -0.300, 0.300), (0.436, -0.300, 0.300), (0.510, -0.300, 0.222), (0.520, -0.295, 0.212)])
    plank(k, "table-slat-1", "table-top", "shade", OLD, 0.236, 0.374, -0.027, 0.015, 0.300)
    plank(k, "table-slat-3", "table-top", "sunflower", FRESH, 0.108, 0.228, -0.027, 0.015, 0.300)
    plank(k, "table-slat-5", "table-top", "shade", OLD, -0.080, 0.100, -0.027, 0.015, 0.300)
    for side, s in SIDES:
        k.own("table-cleat-" + side, "table-top", "cream", OLD, [(-0.066, -0.004, 0.011, 0.012), (-0.048, -0.004, 0.017, 0.018), (0.486, -0.004, 0.017, 0.018), (0.504, -0.004, 0.011, 0.012)], w=s * 0.272, exponent=4, near=dict(p=-0.40))
        leg(k, "table-leg-c-" + side, "table-legs", "shade", s * 0.252, 0.0150, [(0.050, 0.0250), (0.130, 0.0210), (0.454, 0.0195), (0.836, 0.0210), (0.855, 0.0160), (0.866, 0.0080)])
        leg(k, "table-leg-d-" + side, "table-cross", "cream", s * 0.226, 0.0145, [(-0.402, 0.0250), (-0.322, 0.0210), (0.002, 0.0195), (0.354, 0.0210), (0.373, 0.0160), (0.384, 0.0080)])
        k.own_bead("table-bolt-x-" + side, "table-legs", "sky", ZINC, (0.4538, 0.0, s * 0.268), (0.0230, 0.0230, 0.011))
        k.own_bead("table-rust-" + side, "table-legs", "cherry", ZINC, (0.352, 0.0, s * 0.2655), (0.066, 0.0165, 0.005))
    k.own("table-rack", "table-top", "cream", OLD, [(0.232, 0.004, 0.017, 0.026), (0.250, 0.008, 0.026, 0.034), (0.452, 0.008, 0.026, 0.034), (0.470, 0.004, 0.017, 0.026)], exponent=4, near=dict(p=-0.40))
    rung(k, "table-rail-c", "table-legs", "shade", 0.1200, 0.0260, 0.250, 0.0185)
    rung(k, "table-rail-d", "table-cross", "cream", -0.3400, 0.0, 0.219, 0.0180)
    rung(k, "table-dowel", "table-cross", "cream", 0.3640, 0.0, 0.219, 0.0180)
    stain(k, "table-ring", "table-top", "cherry", -0.0428, [(0.232 + 0.070 * math.cos(math.radians(a)), 0.100 + 0.070 * math.sin(math.radians(a)), r) for a, r in ((20, 0.010), (40, 0.017), (62, 0.018), (84, 0.018), (106, 0.018), (128, 0.018), (150, 0.018), (172, 0.018), (194, 0.018), (216, 0.018), (238, 0.018), (260, 0.018), (282, 0.017), (302, 0.010))], dict(p=0.12, f=-0.20, e=-1.0))
    for piece, m in CHAIRS:
        back, legs, seat = piece + "-back", piece + "-legs", piece + "-seat"
        for side, s in SIDES:
            leg(k, "%s-stile-%s" % (piece, side), back, "shade", s * 0.188, 0.0145, [(0.050, 0.0250), (0.130, 0.0210), (0.356, 0.0195), (0.934, 0.0210), (0.956, 0.0160), (0.967, 0.0080)], m)
            leg(k, "%s-leg-%s" % (piece, side), legs, "cream", s * 0.164, 0.0140, [(-0.396, 0.0220), (-0.320, 0.0185), (0.000, 0.0180), (0.144, 0.0185), (0.161, 0.0140), (0.171, 0.0070)], m)
            k.own_bead("%s-bolt-x-%s" % (piece, side), back, "sky", ZINC, (0.3560, 0.0, s * 0.2030), (0.0230, 0.0230, 0.010))
        plank(k, piece + "-back-slat-0", back, "sunflower" if m < 0 else "cream", FRESH if m < 0 else OLD, 0.886, 0.948, 0.0, 0.0150, 0.182)
        plank(k, piece + "-back-slat-1", back, "cream", OLD, 0.814, 0.874, 0.0, 0.0150, 0.182)
        rung(k, piece + "-front-rail", back, "shade", 0.1100, -0.0230 * m, 0.188, 0.0180)
        rung(k, piece + "-rear-rail", legs, "cream", -0.3400, 0.0, 0.159, 0.0175)
        for j, u0, u1 in ((0, -0.048, 0.066), (2, 0.074, 0.194), (4, 0.202, 0.318)):
            plank(k, "%s-seat-slat-%d" % (piece, j), seat, "shade", OLD, u0, u1, -0.0100 * m, 0.0165, 0.160)
    k.own_bead("chair-a-rust-r", "chair-a-back", "cherry", ZINC, (0.262, 0.0, -0.2010), (0.058, 0.0165, 0.005))
    k.own_bead("chair-b-rust-r", "chair-b-back", "cherry", ZINC, (0.262, 0.0, -0.2010), (0.058, 0.0165, 0.005))
    return (
        text("The toy: three leaning packs with four fat table boards, one of them butter-yellow, and a yellow back board on chair B; set up, three X in cocoa and cream with a sky button in the middle.", "Das Spielzeug: drei lehnende Pakete mit vier dicken Tischbrettern, eines davon buttergelb, und einem gelben Lehnenbrett an Stuhl B; aufgestellt drei X in Kakaobraun und Cremeweiß mit einem himmelblauen Knopf in der Mitte."),
        text("Boards 30 to 33 mm thick, legs 42 mm with 50 mm feet, rails and dowel 36 mm, bolts 46 mm, the broken corner 84 by 88 mm; pen 0.07 (0.175 mm contour).", "Bretter 30 bis 33 mm dick, Beine 42 mm mit 50 mm Füßen, Stege und Rundholz 36 mm, Bolzen 46 mm, die abgebrochene Ecke 84 mal 88 mm; Stift 0,07 (0,175 mm Kontur)."),
        text("Four table boards for six and three seat boards for five, the seat rails merged into the thicker seat, the rack without its notch. Traces of use: both fresh boards, the broken corner, the flowerpot ring, rust tears on both table legs and on the right side of each chair.", "Vier Tischbretter für sechs und drei Sitzbretter für fünf, die Sitzleisten mit dem dickeren Sitz verschmolzen, die Raste ohne Kerbe. Gebrauchsspuren: beide frischen Bretter, die abgebrochene Ecke, der Blumentopfring, Rosttränen an beiden Tischbeinen und an der rechten Seite jedes Stuhls."),
        text("Hinge bolts, cracks, the rust on the left side of the chairs and everything omitted at 1:50.", "Drehbolzen, Risse, der Rost an der linken Seite der Stühle und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.04
    bitten(k, "table-slat-0", "shade", -0.024, 0.022, [(0.244, -0.294, 0.294), (0.256, -0.300, 0.300), (0.440, -0.300, 0.300), (0.510, -0.300, 0.222), (0.520, -0.294, 0.210)])
    plank(k, "table-slat-3", "table-top", "sunflower", FRESH, 0.104, 0.236, -0.024, 0.022, 0.300)
    plank(k, "table-slat-5", "table-top", "shade", OLD, -0.080, 0.096, -0.024, 0.022, 0.300)
    for side, s in SIDES:
        leg(k, "table-leg-c-" + side, "table-legs", "shade", s * 0.250, 0.0200, [(0.060, 0.0270), (0.454, 0.0235), (0.830, 0.0235), (0.854, 0.0180), (0.866, 0.0090)])
        leg(k, "table-leg-d-" + side, "table-cross", "cream", s * 0.222, 0.0200, [(-0.392, 0.0270), (0.002, 0.0235), (0.348, 0.0235), (0.372, 0.0180), (0.384, 0.0090)])
        k.own_bead("table-bolt-x-" + side, "table-legs", "sky", ZINC, (0.4538, 0.0, s * 0.272), (0.0320, 0.0320, 0.014))
    rung(k, "table-rail-c", "table-legs", "shade", 0.1250, 0.0220, 0.246, 0.0230)
    rung(k, "table-dowel", "table-cross", "cream", 0.3600, 0.0, 0.219, 0.0230)
    for piece, m in CHAIRS:
        back, legs, seat = piece + "-back", piece + "-legs", piece + "-seat"
        for side, s in SIDES:
            leg(k, "%s-stile-%s" % (piece, side), back, "shade", s * 0.184, 0.0195, [(0.060, 0.0270), (0.356, 0.0235), (0.930, 0.0235), (0.955, 0.0180), (0.967, 0.0090)], m)
            leg(k, "%s-leg-%s" % (piece, side), legs, "cream", s * 0.158, 0.0195, [(-0.388, 0.0250), (0.000, 0.0220), (0.140, 0.0220), (0.160, 0.0165), (0.171, 0.0080)], m)
        plank(k, piece + "-back-slat-0", back, "sunflower" if m < 0 else "cream", FRESH if m < 0 else OLD, 0.812, 0.950, 0.0, 0.0220, 0.184)
        plank(k, piece + "-seat-slat-0", seat, "shade", OLD, -0.048, 0.318, -0.0060 * m, 0.0220, 0.160)
        rung(k, piece + "-front-rail", back, "shade", 0.1150, -0.0200 * m, 0.184, 0.0225)
    k.own_bead("chair-a-bolt-x-r", "chair-a-back", "sky", ZINC, (0.3560, 0.0, -0.2050), (0.0310, 0.0310, 0.013))
    k.own_bead("chair-b-bolt-x-r", "chair-b-back", "sky", ZINC, (0.3560, 0.0, -0.2050), (0.0310, 0.0310, 0.013))
    return (
        text("The pictogram: a brown top with one yellow stripe and a bitten corner on a cocoa and cream X, two chairs of one seat, one back board and one X each, the back of chair B yellow.", "Das Piktogramm: eine braune Platte mit einem gelben Streifen und angebissener Ecke auf einem X aus Kakaobraun und Cremeweiß, zwei Stühle aus je einem Sitz, einem Lehnenbrett und einem X, die Lehne von Stuhl B gelb."),
        text("Boards 44 mm thick, legs 47 mm deep and 40 mm wide, dowel and rails 46 mm, bolts 62 to 64 mm, the broken corner 80 by 90 mm; pen 0.04 (0.1 mm contour).", "Bretter 44 mm dick, Beine 47 mm tief und 40 mm breit, Rundholz und Stege 46 mm, Bolzen 62 bis 64 mm, die abgebrochene Ecke 80 mal 90 mm; Stift 0,04 (0,1 mm Kontur)."),
        text("The top is two brown boards with the fresh one between them, cleats and rack merged into it, the seat one board, the two back slats one board. Traces of use: both fresh boards and the broken corner.", "Die Platte besteht aus zwei braunen Brettern mit dem frischen dazwischen, Leisten und Raste sind darin verschmolzen, der Sitz ist ein Brett, die zwei Lehnenlatten sind eines. Gebrauchsspuren: beide frischen Bretter und die abgebrochene Ecke."),
        text("Rust, flowerpot ring, the foot rails of the inner frames, the left bolts of the chairs.", "Rost, Blumentopfring, die Fußstege der inneren Rahmen, die linken Bolzen der Stühle."),
    )


def confetti(k):
    k.pen = 0.04
    plank(k, "table-slat-0", "table-top", "shade", OLD, 0.246, 0.520, -0.020, 0.030, 0.300)
    plank(k, "table-slat-3", "table-top", "sunflower", FRESH, 0.090, 0.244, -0.020, 0.030, 0.300)
    plank(k, "table-slat-5", "table-top", "shade", OLD, -0.080, 0.088, -0.020, 0.030, 0.300)
    for side, s in SIDES:
        leg(k, "table-leg-c-" + side, "table-legs", "shade", s * 0.254, 0.0360, [(0.060, 0.0320), (0.454, 0.0300), (0.820, 0.0300), (0.850, 0.0230), (0.866, 0.0110)])
        leg(k, "table-leg-d-" + side, "table-cross", "cream", s * 0.236, 0.0360, [(-0.392, 0.0320), (0.002, 0.0300), (0.338, 0.0300), (0.368, 0.0230), (0.384, 0.0110)])
    for piece, m in CHAIRS:
        back, legs, seat = piece + "-back", piece + "-legs", piece + "-seat"
        for side, s in SIDES:
            leg(k, "%s-stile-%s" % (piece, side), back, "shade", s * 0.164, 0.0360, [(0.060, 0.0320), (0.356, 0.0300), (0.920, 0.0300), (0.950, 0.0230), (0.967, 0.0110)], m)
            leg(k, "%s-leg-%s" % (piece, side), legs, "cream", s * 0.150, 0.0360, [(-0.388, 0.0310), (0.000, 0.0290), (0.130, 0.0290), (0.156, 0.0220), (0.171, 0.0100)], m)
        plank(k, piece + "-back-slat-0", back, "sunflower" if m < 0 else "cream", FRESH if m < 0 else OLD, 0.790, 0.964, 0.0, 0.0310, 0.200)
        plank(k, piece + "-seat-slat-0", seat, "shade", OLD, -0.050, 0.320, -0.0060 * m, 0.0300, 0.176)
    return (
        text("The confetti: a brown patch with a yellow stripe between two small chairs, one of them with a yellow back; folded, three leaning strokes.", "Das Konfetti: ein brauner Fleck mit gelbem Streifen zwischen zwei kleinen Stühlen, einer davon mit gelber Lehne; gefaltet drei lehnende Striche."),
        text("Boards 60 mm thick, legs 60 mm deep and 72 mm wide, back boards 174 mm high; pen 0.04 (0.1 mm contour).", "Bretter 60 mm dick, Beine 60 mm tief und 72 mm breit, Lehnenbretter 174 mm hoch; Stift 0,04 (0,1 mm Kontur)."),
        text("Per piece a top or seat on four legs, per chair one back board. Trace of use: the two fresh boards.", "Je Stück eine Platte oder ein Sitz auf vier Beinen, je Stuhl ein Lehnenbrett. Gebrauchsspur: die zwei frischen Bretter."),
        text("Bolts, rails, dowel and the broken corner.", "Bolzen, Stege, Rundholz und die abgebrochene Ecke."),
    )


def behind(k):
    """🥪 Paints the packs of the stack from the wall outwards: chair B, chair A, the table."""
    for id, near in k.near.items():
        depth = {"chair-b": 1.6, "chair-a": 0.8}.get(id[:7], 0.0)
        k.near[id] = {**near, "f": near.get("f", 0.0) - depth, "p": near.get("p", 0.0) - depth}


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    behind(k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
