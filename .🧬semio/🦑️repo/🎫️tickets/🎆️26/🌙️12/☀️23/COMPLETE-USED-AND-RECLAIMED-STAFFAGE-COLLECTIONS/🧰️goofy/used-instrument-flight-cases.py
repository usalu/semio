"""🧳 Goofy stack of used flight cases: every number placed by hand (trunk, upper case, small base: rest-pose metres ahead, up, left; small lid: metres from the hinge, from the joint to the top, left).

Usage: python3 used-instrument-flight-cases.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-instrument-flight-cases.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-instrument-flight-cases"
PLY, ALU, ZINC, GRIP, WHEEL, RUBBER, FOAM, TAPE, PAINT = "laminate-ply", "aluminium", "zinc-steel", "grip-pvc", "wheel-pu", "wheel-rubber", "pe-foam", "tape", "stencil-paint"
ENDS = (("r", -1), ("l", 1))
TIPS = (("rear", -1), ("front", 1))


def bag(k, id, bone, sw, x, rows):
    """🎈 An overstuffed case body: rows of (up, half length, half width) with nearly square corners."""
    k.egg(id, bone, sw, PLY, "y", [(y, x, rx, rz) for y, rx, rz in rows], exponent=14)


def belt(k, id, bone, sw, mat, x, y, rx, ry, rz):
    """🎀 A band around a case, or a flat sheet that reaches into its corners."""
    k.egg(id, bone, sw, mat, "y", [(y - ry, x, rx * 0.985, rz * 0.985), (y - ry * 0.6, x, rx, rz), (y + ry * 0.6, x, rx, rz), (y + ry, x, rx * 0.985, rz * 0.985)], exponent=18)


def piping(k, name, bone, x, y, half, side, r, short):
    """🥨 The four cream hoses around the upper edge of a case."""
    for end, s in ENDS:
        k.bar("%s-edge-%s" % (name, end), bone, "cream", ALU, (x - half + short, y, s * side), (x + half - short, y, s * side), r)
    for tip, t in TIPS:
        k.bar("%s-edge-%s" % (name, tip), bone, "cream", ALU, (x + t * half, y, short - side), (x + t * half, y, side - short), r)


def posts(k, name, bone, x, half, side, y0, y1, r):
    """🦵 The four cream hoses down the corners of a case."""
    for tip, t in TIPS:
        for end, s in ENDS:
            k.bar("%s-post-%s-%s" % (name, tip, end), bone, "cream", ALU, (x + t * half, y0, s * side), (x + t * half, y1, s * side), r)


def balls(k, name, bone, x, half, side, heights, r):
    """🔵 The ball corners of a case at the given heights."""
    for level, y in heights:
        for tip, t in TIPS:
            for end, s in ENDS:
                k.bead("%s-ball-%s-%s-%s" % (name, level, tip, end), bone, "sky", ZINC, (x + t * half, y, s * side), (r, r, r))


def tile(k, id, bone, sw, mat, u, v, w, hu, hv, hw, exponent=7):
    """🧼 A soap bar in the frame of its bone: centre and half sizes along, normal, left."""
    k.own(id, bone, sw, mat, [(u - hu, v, hv * 0.96, hw * 0.96), (u - hu * 0.7, v, hv, hw), (u + hu * 0.7, v, hv, hw), (u + hu, v, hv * 0.96, hw * 0.96)], w=w, exponent=exponent)


def bow(k, id, bone, x, y, z, half, rise, deep):
    """🦋 The butterfly of a latch as one pinched bow tie on a side face."""
    k.egg(id, bone, "cream", ZINC, "x", [(x - half, y, rise * 0.78, deep * 0.7), (x - half * 0.62, y, rise, deep), (x, y, rise * 0.34, deep), (x + half * 0.62, y, rise, deep), (x + half, y, rise * 0.78, deep * 0.7)], cz=z)


def bow_front(k, id, bone, x, y, z, half, rise, deep):
    """🦋 The same bow tie on a front face."""
    k.egg(id, bone, "cream", ZINC, "z", [(z - half, x, deep * 0.7, rise * 0.78), (z - half * 0.62, x, deep, rise), (z, x, deep, rise * 0.34), (z + half * 0.62, x, deep, rise), (z + half, x, deep * 0.7, rise * 0.78)], cz=y)


def arrow(k, id, x, z, foot, neck, tip, shaft, head, deep):
    """⬆️ A stencilled arrow pointing up on the trunk side."""
    k.egg(id, "trunk", "cream", PAINT, "y", [(foot, x, shaft, deep), (neck, x, shaft, deep), (neck + 0.006, x, head, deep), (tip, x, head * 0.12, deep)], exponent=4, cz=z)


def arc(k, id, bone, sw, at, a0, a1, rx, ry, r, face):
    """🌙 Half a stencilled zero as a bent hose on a side ("z") or front ("x") face."""
    points = []
    for i in range(9):
        a = math.radians(a0 + (a1 - a0) * i / 8)
        c, s = rx * math.cos(a), ry * math.sin(a)
        points.append((at[0] + c, at[1] + s, at[2], r) if face == "z" else (at[0], at[1] + s, at[2] + c, r))
    k.bend(id, bone, sw, PAINT, points, sagittal=face == "z")


def nearest(k):
    """🔭 Ranks every part by its nearest point to the eye of each view, so that the paint order at rest agrees with the depth in every pose."""
    for id in k.centre:
        shape = k.flat[("p", id)][0]
        _, *frame = k.frame(shape["bone"])
        low, high = [math.inf] * 3, [-math.inf] * 3
        for section in shape["sections"]:
            at, reach = k.world(shape["bone"], section["at"]), [section["rx"]] * 3
            if "rotation" in section:
                x, y, z, w = section["rotation"]
                columns = ((1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w)), (2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w)))
                reach = [math.hypot(*(r * sum(c[j] * frame[j][i] for j in range(3)) for r, c in zip((section["rx"], section["ry"]), columns))) for i in range(3)]
            low, high = [min(low[i], at[i] - reach[i]) for i in range(3)], [max(high[i], at[i] + reach[i]) for i in range(3)]
        k.centre[id] = (high[0], high[1], low[2])


def character(k):
    k.pen = 0.06
    bag(k, "trunk-body", "trunk", "cherry", 0.0, [(0.134, 0.562, 0.264), (0.200, 0.584, 0.284), (0.390, 0.596, 0.296), (0.600, 0.586, 0.286), (0.722, 0.570, 0.270)])
    belt(k, "trunk-foot", "trunk", "cream", ALU, 0.0, 0.152, 0.596, 0.020, 0.296)
    belt(k, "trunk-band-low", "trunk", "cream", ALU, 0.0, 0.561, 0.602, 0.014, 0.302)
    belt(k, "trunk-band-lid", "trunk", "cream", ALU, 0.0, 0.595, 0.602, 0.014, 0.302)
    piping(k, "trunk", "trunk", 0.0, 0.706, 0.576, 0.276, 0.023, 0.030)
    posts(k, "trunk", "trunk", 0.0, 0.576, 0.276, 0.180, 0.680, 0.023)
    balls(k, "trunk", "trunk", 0.0, 0.576, 0.276, (("low", 0.156), ("top", 0.702)), 0.035)
    for i, x in enumerate((-0.330, 0.330)):
        k.box("trunk-latch-%d" % (i + 1), "trunk", "sky", ZINC, x, 0.578, -0.303, 0.092, 0.066, 0.006)
        bow(k, "trunk-bow-%d" % (i + 1), "trunk", x, 0.578, -0.309, 0.070, 0.042, 0.006)
        k.bead("trunk-knot-%d" % (i + 1), "trunk", "ink", ZINC, (x, 0.578, -0.312), (0.015, 0.018, 0.005))
    for tip, t in TIPS:
        for end, s in ENDS:
            k.box("trunk-dish-%s-%s" % (tip, end), "trunk", "sky", ZINC, t * 0.596, 0.290, s * 0.135, 0.007, 0.054, 0.080)
            k.bar("trunk-grip-%s-%s" % (tip, end), "trunk", "ink", GRIP, (t * 0.605, 0.284, s * 0.135 - 0.046), (t * 0.605, 0.284, s * 0.135 + 0.046), 0.011)
    for tip, x in (("rear", -0.510), ("front", 0.510)):
        for end, s in ENDS:
            k.box("castor-plate-%s-%s" % (tip, end), "trunk", "sky", ZINC, x, 0.119, s * 0.220, 0.058, 0.014, 0.050)
            k.bar("castor-fork-%s-%s" % (tip, end), "trunk", "sky", ZINC, (x + 0.004, 0.106, s * 0.254), (x - 0.035, 0.050, s * 0.254), 0.016, 0.009)
    k.wheel("wheel-front-r", "wheels-front", "ink", WHEEL, (0.475, 0.050, -0.220), 0.050, 0.050, 0.026)
    k.wheel("wheel-front-l", "wheels-front", "ink", WHEEL, (0.475, 0.050, 0.220), 0.050, 0.050, 0.026)
    k.wheel("wheel-rear-l", "wheels-rear", "ink", WHEEL, (-0.545, 0.050, 0.220), 0.050, 0.050, 0.026)
    k.egg("wheel-rear-spare", "wheels-rear", "shade", RUBBER, "z", [(-0.252, -0.545, 0.045, 0.045), (-0.246, -0.545, 0.050, 0.050), (-0.194, -0.545, 0.050, 0.050), (-0.188, -0.545, 0.045, 0.045)], cz=0.050)
    for tip, x in (("rear", -0.545), ("front", 0.475)):
        for end, s in ENDS:
            k.bead("hub-%s-%s" % (tip, end), "wheels-" + tip, "cream", WHEEL, (x + 0.007, 0.046, s * 0.247), (0.031, 0.027, 0.006))

    arc(k, "zero-07-a", "trunk", "cream", (-0.075, 0.355, -0.297), 101, 259, 0.052, 0.094, 0.012, "z")
    arc(k, "zero-07-b", "trunk", "cream", (-0.053, 0.355, -0.297), -79, 79, 0.052, 0.094, 0.012, "z")
    k.bar("seven-07-a", "trunk", "cream", PAINT, (0.052, 0.442, -0.297), (0.158, 0.442, -0.297), 0.012)
    k.bar("seven-07-b", "trunk", "cream", PAINT, (0.152, 0.404, -0.298), (0.090, 0.264, -0.294), 0.012, 0.015)
    arrow(k, "arrow-1", 0.310, -0.297, 0.290, 0.376, 0.470, 0.016, 0.050, 0.005)
    arrow(k, "arrow-2", 0.440, -0.297, 0.272, 0.358, 0.452, 0.016, 0.050, 0.005)
    k.box("ghost-trunk", "trunk", "cream", PLY, -0.385, 0.330, -0.296, 0.098, 0.058, 0.004)
    k.bar("ghost-tear", "trunk", "cherry", PLY, (-0.455, 0.352, -0.299), (-0.330, 0.312, -0.299), 0.008, 0.004)
    k.egg("tape-side", "trunk", "sunflower", TAPE, "x", [(-0.140, 0.660, 0.018, 0.010), (-0.122, 0.656, 0.026, 0.011), (0.076, 0.652, 0.026, 0.011), (0.104, 0.660, 0.012, 0.010)], exponent=5, cz=-0.2865)
    k.egg("tape-top", "trunk", "sunflower", TAPE, "z", [(-0.180, 0.090, 0.018, 0.004), (-0.160, 0.092, 0.028, 0.004), (0.030, 0.090, 0.028, 0.004), (0.062, 0.084, 0.012, 0.004)], exponent=5, cz=0.725)
    for i, (x0, y0, x1, y1, r0, r1) in enumerate(((-0.300, 0.196, -0.180, 0.222, 0.005, 0.012), (0.020, 0.224, 0.120, 0.200, 0.012, 0.005), (0.360, 0.200, 0.450, 0.230, 0.006, 0.013))):
        k.bar("scuff-%d" % (i + 1), "trunk", "cream", PLY, (x0, y0, -0.287), (x1, y1, -0.287), r0, r1)

    bag(k, "case-body", "case-b", "grass", -0.270, [(0.744, 0.264, 0.218), (0.790, 0.285, 0.236), (0.900, 0.295, 0.247), (1.050, 0.286, 0.238), (1.132, 0.272, 0.224)])
    belt(k, "case-foot", "case-b", "cream", ALU, -0.270, 0.757, 0.296, 0.017, 0.247)
    belt(k, "case-band-low", "case-b", "cream", ALU, -0.270, 1.024, 0.300, 0.012, 0.251)
    belt(k, "case-band-lid", "case-b", "cream", ALU, -0.270, 1.053, 0.300, 0.012, 0.251)
    piping(k, "case", "case-b", -0.270, 1.119, 0.278, 0.229, 0.020, 0.026)
    posts(k, "case", "case-b", -0.270, 0.278, 0.229, 0.780, 1.095, 0.020)
    balls(k, "case", "case-b", -0.270, 0.279, 0.230, (("low", 0.758), ("top", 1.119)), 0.0305)
    for i, x in enumerate((-0.420, -0.120)):
        k.box("case-latch-%d" % (i + 1), "case-b", "sky", ZINC, x, 1.038, -0.252, 0.060, 0.054, 0.006)
        bow(k, "case-bow-%d" % (i + 1), "case-b", x, 1.038, -0.258, 0.047, 0.034, 0.006)
        k.bead("case-knot-%d" % (i + 1), "case-b", "ink", ZINC, (x, 1.038, -0.261), (0.012, 0.014, 0.005))
    for tip, t in TIPS:
        k.box("case-dish-" + tip, "case-b", "sky", ZINC, -0.270 + t * 0.296, 0.890, 0.0, 0.006, 0.052, 0.078)
        k.bar("case-grip-" + tip, "case-b", "ink", GRIP, (-0.270 + t * 0.303, 0.884, -0.044), (-0.270 + t * 0.303, 0.884, 0.044), 0.010)
    k.bar("one-12", "case-b", "cream", PAINT, (-0.345, 0.965, -0.249), (-0.345, 0.830, -0.249), 0.011, 0.014)
    k.bend("two-12-a", "case-b", "cream", PAINT, [(-0.272, 0.930, -0.249, 0.011), (-0.262, 0.956, -0.249, 0.011), (-0.234, 0.968, -0.249, 0.011), (-0.205, 0.954, -0.249, 0.011), (-0.200, 0.924, -0.249, 0.011), (-0.222, 0.890, -0.249, 0.011), (-0.262, 0.856, -0.249, 0.011)])
    k.bar("two-12-b", "case-b", "cream", PAINT, (-0.268, 0.826, -0.249), (-0.196, 0.826, -0.249), 0.011)
    k.bead("ghost-case-side", "case-b", "cream", PLY, (-0.270, 1.084, -0.238), (0.066, 0.015, 0.011))
    k.box("ghost-case-top", "case-b", "cream", PLY, -0.400, 1.133, 0.100, 0.072, 0.004, 0.058)
    k.egg("cross-a", "case-b", "sunflower", TAPE, "x", [(-0.330, 1.1335, 0.004, 0.012), (-0.314, 1.1335, 0.004, 0.024), (-0.116, 1.1335, 0.004, 0.024), (-0.092, 1.1335, 0.004, 0.014)], exponent=5, cz=-0.060)
    k.egg("cross-b", "case-b", "sunflower", TAPE, "z", [(-0.176, -0.210, 0.014, 0.004), (-0.156, -0.212, 0.024, 0.004), (0.036, -0.214, 0.024, 0.004), (0.058, -0.206, 0.012, 0.004)], exponent=5, cz=1.1365)

    belt(k, "small-floor", "case-c", "cream", ALU, 0.370, 0.7515, 0.200, 0.012, 0.270)
    belt(k, "small-foam", "case-c", "shade", FOAM, 0.370, 0.772, 0.180, 0.012, 0.250)
    k.bead("small-print", "case-c", "cherry", FOAM, (0.370, 0.784, 0.020), (0.090, 0.004, 0.165))
    for tip, t in TIPS:
        k.box("small-wall-" + tip, "case-c", "sunflower", PLY, 0.370 + t * 0.188, 0.823, 0.0, 0.012, 0.070, 0.264)
        k.bar("small-rim-" + tip, "case-c", "cream", ALU, (0.370 + t * 0.187, 0.8945, -0.246), (0.370 + t * 0.187, 0.8945, 0.246), 0.014)
        for end, s in ENDS:
            k.bead("small-ball-%s-%s" % (tip, end), "case-c", "sky", ZINC, (0.370 + t * 0.196, 0.758, s * 0.266), (0.030, 0.030, 0.030))
    for end, s in ENDS:
        k.box("small-wall-" + end, "case-c", "sunflower", PLY, 0.370, 0.823, s * 0.258, 0.194, 0.070, 0.012)
        k.bar("small-rim-" + end, "case-c", "cream", ALU, (0.194, 0.8945, s * 0.257), (0.546, 0.8945, s * 0.257), 0.014)
        k.box("small-dish-" + end, "case-c", "sky", ZINC, 0.370, 0.822, s * 0.272, 0.076, 0.044, 0.006)
        k.bar("small-grip-" + end, "case-c", "ink", GRIP, (0.326, 0.817, s * 0.279), (0.414, 0.817, s * 0.279), 0.010)
        k.box("small-latch-" + end, "case-c", "sky", ZINC, 0.573, 0.877, s * 0.150, 0.006, 0.030, 0.056)
        bow_front(k, "small-bow-" + end, "case-c", 0.580, 0.874, s * 0.150, 0.044, 0.024, 0.006)
    k.bar("small-hinge", "case-c", "sky", ZINC, (0.162, 0.9085, -0.170), (0.162, 0.9085, 0.170), 0.008)
    arc(k, "zero-03-a", "case-c", "ink", (0.571, 0.822, -0.050), 103, 257, 0.022, 0.038, 0.007, "x")
    arc(k, "zero-03-b", "case-c", "ink", (0.571, 0.822, -0.038), -77, 77, 0.022, 0.038, 0.007, "x")
    k.bend("three-03", "case-c", "ink", PAINT, [(0.571, 0.852, 0.024, 0.007), (0.571, 0.861, 0.044, 0.007), (0.571, 0.850, 0.062, 0.007), (0.571, 0.834, 0.058, 0.007), (0.571, 0.824, 0.040, 0.007), (0.571, 0.814, 0.060, 0.007), (0.571, 0.796, 0.064, 0.007), (0.571, 0.783, 0.044, 0.007), (0.571, 0.792, 0.022, 0.007)], sagittal=False)

    tile(k, "lid-top", "lid-c", "sunflower", PLY, 0.208, 0.066, 0.0, 0.198, 0.010, 0.266, 14)
    tile(k, "lid-foam", "lid-c", "shade", FOAM, 0.208, 0.050, 0.0, 0.176, 0.008, 0.246, 9)
    for tip, u in (("rear", 0.021), ("front", 0.395)):
        tile(k, "lid-wall-" + tip, "lid-c", "sunflower", PLY, u, 0.042, 0.0, 0.012, 0.032, 0.262)
        k.own_rope("lid-rim-" + tip, "lid-c", "cream", ALU, (u, 0.014, -0.246), (u, 0.014, 0.246), 0.014)
        k.own_rope("lid-edge-" + tip, "lid-c", "cream", ALU, (u - 0.002, 0.066, -0.240), (u - 0.002, 0.066, 0.240), 0.015)
        for end, s in ENDS:
            k.own_bead("lid-ball-%s-%s" % (tip, end), "lid-c", "sky", ZINC, (0.012 if tip == "rear" else 0.404, 0.061, s * 0.266), (0.030, 0.030, 0.030))
    for end, s in ENDS:
        tile(k, "lid-wall-" + end, "lid-c", "sunflower", PLY, 0.208, 0.042, s * 0.258, 0.194, 0.032, 0.012)
        k.own_rope("lid-rim-" + end, "lid-c", "cream", ALU, (0.032, 0.014, s * 0.257), (0.384, 0.014, s * 0.257), 0.014)
        k.own_rope("lid-edge-" + end, "lid-c", "cream", ALU, (0.040, 0.066, s * 0.255), (0.376, 0.066, s * 0.255), 0.015)
        tile(k, "lid-keeper-" + end, "lid-c", "sky", ZINC, 0.411, 0.022, s * 0.150, 0.006, 0.019, 0.046)
    k.own_bead("ghost-lid", "lid-c", "cream", PLY, (0.225, 0.076, 0.070), (0.062, 0.004, 0.110))
    return (
        text("The character: three overstuffed suitcases ride piggyback, a cherry trunk, a grass case and a sunflower box, laced in cream piping, with sky marbles on every corner, bow ties for latches and tiny wheels that can hardly carry them.", "Die Figur: drei überfüllte Koffer reiten huckepack, eine kirschrote Truhe, ein grasgrünes Case und eine sonnengelbe Kiste, in cremeweiße Wülste geschnürt, mit himmelblauen Murmeln an jeder Ecke, Fliegen als Verschlüssen und winzigen Rollen, die sie kaum tragen."),
        text("Edge angles are hoses of 40 to 46 mm, ball corners 60 to 70 mm instead of 52 mm, the walls belly out by 26 mm, wheels 52 mm wide instead of 32 mm; the outer box stays the realistic one; pen 0.06 (0.15 mm contour).", "Die Kantenwinkel sind Wülste von 40 bis 46 mm, die Kugelecken 60 bis 70 mm statt 52 mm, die Wände bauchen sich 26 mm aus, die Räder sind 52 statt 32 mm breit; der Außenkasten bleibt der realistische; Stift 0,06 (0,15 mm Kontur)."),
        text("The dark film takes one primary per case so that the three stay apart; the trunk and the upper case are closed bodies, the small case is hollow with foam in base and lid. Traces of use: the stencilled 07, 12 and 03 with their bridges, two arrows, the brown replacement wheel at the rear right, tape on the trunk and as a cross on the upper case, label ghosts, scuffs along the foot, the pressed print in the foam.", "Der dunkle Film bekommt je Case eine Grundfarbe, damit die drei auseinanderbleiben; Truhe und oberes Case sind geschlossene Körper, das kleine Case ist hohl mit Schaum in Unterteil und Deckel. Gebrauchsspuren: die schablonierten 07, 12 und 03 mit ihren Stegen, zwei Pfeile, das braune Ersatzrad hinten rechts, Klebeband auf der Truhe und als Kreuz auf dem oberen Case, Etikettenschatten, Schrammen am Fuß, der Abdruck im Schaum."),
        text("Rivets, hinges of the two closed cases, brake pedals, the arrow on the trunk end, latch keepers of the closed cases.", "Nieten, Scharniere der zwei geschlossenen Cases, Bremspedale, der Pfeil an der Truhenstirn, Gegenplatten der geschlossenen Cases."),
    )


def toy(k):
    k.pen = 0.05
    bag(k, "trunk-body", "trunk", "cherry", 0.0, [(0.134, 0.556, 0.258), (0.215, 0.584, 0.284), (0.390, 0.597, 0.297), (0.590, 0.584, 0.284), (0.720, 0.562, 0.262)])
    belt(k, "trunk-foot", "trunk", "cream", ALU, 0.0, 0.154, 0.594, 0.024, 0.294)
    belt(k, "trunk-band-low", "trunk", "cream", ALU, 0.0, 0.578, 0.602, 0.026, 0.302)
    piping(k, "trunk", "trunk", 0.0, 0.700, 0.570, 0.270, 0.029, 0.034)
    posts(k, "trunk", "trunk", 0.0, 0.570, 0.270, 0.190, 0.670, 0.029)
    balls(k, "trunk", "trunk", 0.0, 0.568, 0.268, (("low", 0.164), ("top", 0.696)), 0.043)
    for i, x in enumerate((-0.330, 0.330)):
        k.box("trunk-latch-%d" % (i + 1), "trunk", "sky", ZINC, x, 0.578, -0.302, 0.104, 0.074, 0.006)
        bow(k, "trunk-bow-%d" % (i + 1), "trunk", x, 0.578, -0.307, 0.080, 0.050, 0.006)
    for tip, t in TIPS:
        for end, s in ENDS:
            k.box("trunk-dish-%s-%s" % (tip, end), "trunk", "sky", ZINC, t * 0.596, 0.300, s * 0.130, 0.007, 0.062, 0.086)
            k.bar("trunk-grip-%s-%s" % (tip, end), "trunk", "ink", GRIP, (t * 0.601, 0.294, s * 0.130 - 0.046), (t * 0.601, 0.294, s * 0.130 + 0.046), 0.013)
    for tip, x in (("rear", -0.510), ("front", 0.510)):
        for end, s in ENDS:
            k.bar("castor-fork-%s-%s" % (tip, end), "trunk", "sky", ZINC, (x + 0.002, 0.112, s * 0.246), (x - 0.033, 0.054, s * 0.254), 0.024, 0.013)
    k.wheel("wheel-front-r", "wheels-front", "ink", WHEEL, (0.475, 0.050, -0.215), 0.050, 0.050, 0.033)
    k.wheel("wheel-front-l", "wheels-front", "ink", WHEEL, (0.475, 0.050, 0.215), 0.050, 0.050, 0.033)
    k.wheel("wheel-rear-l", "wheels-rear", "ink", WHEEL, (-0.545, 0.050, 0.215), 0.050, 0.050, 0.033)
    k.egg("wheel-rear-spare", "wheels-rear", "shade", RUBBER, "z", [(-0.252, -0.545, 0.045, 0.045), (-0.244, -0.545, 0.050, 0.050), (-0.186, -0.545, 0.050, 0.050), (-0.178, -0.545, 0.045, 0.045)], cz=0.050)

    arc(k, "zero-07-a", "trunk", "cream", (-0.090, 0.355, -0.297), 102, 258, 0.060, 0.100, 0.017, "z")
    arc(k, "zero-07-b", "trunk", "cream", (-0.054, 0.355, -0.297), -78, 78, 0.060, 0.100, 0.017, "z")
    k.bar("seven-07-a", "trunk", "cream", PAINT, (0.070, 0.447, -0.297), (0.180, 0.447, -0.297), 0.017)
    k.bar("seven-07-b", "trunk", "cream", PAINT, (0.172, 0.398, -0.298), (0.104, 0.262, -0.294), 0.017, 0.020)
    arrow(k, "arrow-1", 0.380, -0.297, 0.262, 0.360, 0.480, 0.023, 0.068, 0.006)
    k.box("ghost-trunk", "trunk", "cream", PLY, -0.375, 0.330, -0.296, 0.105, 0.064, 0.005)
    k.egg("tape-side", "trunk", "sunflower", TAPE, "x", [(-0.150, 0.640, 0.018, 0.012), (-0.128, 0.637, 0.026, 0.013), (0.086, 0.636, 0.026, 0.013), (0.116, 0.642, 0.013, 0.012)], exponent=5, cz=-0.2855)
    k.bar("scuff-1", "trunk", "cream", PLY, (-0.010, 0.206, -0.288), (0.130, 0.198, -0.288), 0.016, 0.007)

    bag(k, "case-body", "case-b", "grass", -0.270, [(0.744, 0.258, 0.212), (0.800, 0.285, 0.236), (0.900, 0.295, 0.247), (1.045, 0.284, 0.236), (1.130, 0.266, 0.218)])
    belt(k, "case-foot", "case-b", "cream", ALU, -0.270, 0.760, 0.294, 0.020, 0.245)
    belt(k, "case-band-low", "case-b", "cream", ALU, -0.270, 1.038, 0.300, 0.022, 0.251)
    piping(k, "case", "case-b", -0.270, 1.114, 0.273, 0.224, 0.025, 0.030)
    posts(k, "case", "case-b", -0.270, 0.273, 0.224, 0.785, 1.090, 0.025)
    balls(k, "case", "case-b", -0.270, 0.273, 0.224, (("low", 0.765), ("top", 1.1125)), 0.037)
    for i, x in enumerate((-0.420, -0.120)):
        k.box("case-latch-%d" % (i + 1), "case-b", "sky", ZINC, x, 1.038, -0.252, 0.072, 0.060, 0.006)
        bow(k, "case-bow-%d" % (i + 1), "case-b", x, 1.038, -0.257, 0.056, 0.042, 0.006)
    for tip, t in TIPS:
        k.box("case-dish-" + tip, "case-b", "sky", ZINC, -0.270 + t * 0.296, 0.890, 0.0, 0.006, 0.060, 0.088)
        k.bar("case-grip-" + tip, "case-b", "ink", GRIP, (-0.270 + t * 0.300, 0.884, -0.046), (-0.270 + t * 0.300, 0.884, 0.046), 0.013)
    k.bar("one-12", "case-b", "cream", PAINT, (-0.355, 0.955, -0.249), (-0.355, 0.835, -0.249), 0.016, 0.019)
    k.bend("two-12-a", "case-b", "cream", PAINT, [(-0.272, 0.918, -0.249, 0.015), (-0.260, 0.948, -0.249, 0.015), (-0.228, 0.960, -0.249, 0.015), (-0.196, 0.942, -0.249, 0.015), (-0.194, 0.910, -0.249, 0.015), (-0.268, 0.840, -0.249, 0.015)])
    k.bar("two-12-b", "case-b", "cream", PAINT, (-0.260, 0.826, -0.249), (-0.184, 0.826, -0.249), 0.015)
    k.box("cross-a", "case-b", "sunflower", TAPE, -0.250, 1.1325, -0.020, 0.150, 0.005, 0.032)
    k.box("cross-b", "case-b", "sunflower", TAPE, -0.250, 1.1355, -0.020, 0.032, 0.005, 0.140)

    belt(k, "small-floor", "case-c", "cream", ALU, 0.370, 0.754, 0.200, 0.015, 0.270)
    belt(k, "small-foam", "case-c", "shade", FOAM, 0.370, 0.776, 0.176, 0.013, 0.246)
    k.bead("small-print", "case-c", "cherry", FOAM, (0.370, 0.788, 0.020), (0.092, 0.005, 0.165))
    for tip, t in TIPS:
        k.box("small-wall-" + tip, "case-c", "sunflower", PLY, 0.370 + t * 0.184, 0.822, 0.0, 0.016, 0.066, 0.262)
        k.bar("small-rim-" + tip, "case-c", "cream", ALU, (0.370 + t * 0.184, 0.8895, -0.242), (0.370 + t * 0.184, 0.8895, 0.242), 0.019)
        for end, s in ENDS:
            k.bead("small-ball-%s-%s" % (tip, end), "case-c", "sky", ZINC, (0.370 + t * 0.198, 0.765, s * 0.268), (0.037, 0.037, 0.037))
    for end, s in ENDS:
        k.box("small-wall-" + end, "case-c", "sunflower", PLY, 0.370, 0.822, s * 0.254, 0.192, 0.066, 0.016)
        k.bar("small-rim-" + end, "case-c", "cream", ALU, (0.200, 0.8895, s * 0.253), (0.540, 0.8895, s * 0.253), 0.019)
        k.box("small-dish-" + end, "case-c", "sky", ZINC, 0.370, 0.820, s * 0.273, 0.086, 0.044, 0.006)
        k.bar("small-grip-" + end, "case-c", "ink", GRIP, (0.324, 0.816, s * 0.278), (0.416, 0.816, s * 0.278), 0.013)
        k.box("small-latch-" + end, "case-c", "sky", ZINC, 0.573, 0.868, s * 0.150, 0.006, 0.037, 0.066)
        bow_front(k, "small-bow-" + end, "case-c", 0.578, 0.864, s * 0.150, 0.052, 0.030, 0.006)

    tile(k, "lid-top", "lid-c", "sunflower", PLY, 0.208, 0.066, 0.0, 0.198, 0.012, 0.266, 14)
    tile(k, "lid-foam", "lid-c", "shade", FOAM, 0.208, 0.048, 0.0, 0.172, 0.009, 0.242, 9)
    for tip, u in (("rear", 0.024), ("front", 0.392)):
        tile(k, "lid-wall-" + tip, "lid-c", "sunflower", PLY, u, 0.046, 0.0, 0.016, 0.030, 0.260)
        k.own_rope("lid-rim-" + tip, "lid-c", "cream", ALU, (u, 0.019, -0.242), (u, 0.019, 0.242), 0.019)
        for end, s in ENDS:
            k.own_bead("lid-ball-%s-%s" % (tip, end), "lid-c", "sky", ZINC, (0.010 if tip == "rear" else 0.406, 0.054, s * 0.268), (0.037, 0.037, 0.037))
    for end, s in ENDS:
        tile(k, "lid-wall-" + end, "lid-c", "sunflower", PLY, 0.208, 0.046, s * 0.254, 0.192, 0.030, 0.016)
        k.own_rope("lid-rim-" + end, "lid-c", "cream", ALU, (0.038, 0.019, s * 0.253), (0.378, 0.019, s * 0.253), 0.019)
        tile(k, "lid-keeper-" + end, "lid-c", "sky", ZINC, 0.411, 0.025, s * 0.150, 0.006, 0.022, 0.054)
    k.own_bead("ghost-lid", "lid-c", "cream", PLY, (0.225, 0.078, 0.060), (0.074, 0.005, 0.120))
    return (
        text("The toy: cherry trunk, grass case and sunflower box in cream piping with fat sky marbles, bow-tie latches, big numbers and brown foam in the little box.", "Das Spielzeug: kirschrote Truhe, grasgrünes Case und sonnengelbe Kiste in cremeweißen Wülsten mit dicken himmelblauen Murmeln, Fliegenverschlüssen, großen Zahlen und braunem Schaum in der kleinen Kiste."),
        text("Piping 50 to 58 mm, ball corners 74 to 86 mm, stencil strokes 30 to 40 mm, small-case walls 32 mm; the double band is one of 44 to 52 mm; pen 0.05 (0.125 mm contour).", "Wülste 50 bis 58 mm, Kugelecken 74 bis 86 mm, Schablonenstriche 30 bis 40 mm, Wände des kleinen Cases 32 mm; das Doppelband ist eines von 44 bis 52 mm; Stift 0,05 (0,125 mm Kontur)."),
        text("Castor plate and fork are one hose, the latches have no knot, one arrow stands for two, the small lid has no upper piping. Traces of use: 07 and 12, the arrow, the brown replacement wheel, tape on the trunk and the cross, label ghosts on trunk and small lid, one scuff, the print in the foam.", "Rollenplatte und Gabel sind ein Wulst, die Verschlüsse haben keinen Knoten, ein Pfeil steht für zwei, der kleine Deckel hat keinen oberen Wulst. Gebrauchsspuren: 07 und 12, der Pfeil, das braune Ersatzrad, Klebeband auf der Truhe und das Kreuz, Etikettenschatten auf Truhe und kleinem Deckel, eine Schramme, der Abdruck im Schaum."),
        text("The number 03, the small hinge, hub caps, tape on the trunk top, both label ghosts of the upper case, two scuffs.", "Die Zahl 03, das kleine Scharnier, Nabenkappen, Klebeband auf der Truhenoberseite, beide Etikettenschatten des oberen Cases, zwei Schrammen."),
    )


def pictogram(k):
    k.pen = 0.045
    bag(k, "trunk-body", "trunk", "cherry", 0.0, [(0.130, 0.560, 0.262), (0.215, 0.588, 0.288), (0.380, 0.598, 0.298), (0.570, 0.588, 0.288), (0.700, 0.570, 0.270)])
    belt(k, "trunk-band-low", "trunk", "cream", ALU, 0.0, 0.560, 0.603, 0.034, 0.303)
    belt(k, "trunk-rim", "trunk", "cream", ALU, 0.0, 0.698, 0.596, 0.026, 0.296)
    belt(k, "trunk-top", "trunk", "cherry", PLY, 0.0, 0.722, 0.528, 0.006, 0.228)
    posts(k, "trunk", "trunk", 0.0, 0.562, 0.262, 0.190, 0.660, 0.037)
    balls(k, "trunk", "trunk", 0.0, 0.556, 0.256, (("low", 0.176), ("top", 0.686)), 0.055)
    for i, x in enumerate((-0.300, 0.300)):
        k.box("trunk-latch-%d" % (i + 1), "trunk", "sky", ZINC, x, 0.560, -0.302, 0.110, 0.080, 0.008)
    for tip, t in TIPS:
        k.box("trunk-dish-" + tip, "trunk", "sky", ZINC, t * 0.598, 0.330, 0.0, 0.008, 0.080, 0.130)
        k.bar("trunk-grip-" + tip, "trunk", "ink", GRIP, (t * 0.600, 0.322, -0.070), (t * 0.600, 0.322, 0.070), 0.016)
    for tip, x in (("rear", -0.545), ("front", 0.475)):
        for end, s in ENDS:
            k.bar("castor-fork-%s-%s" % (tip, end), "trunk", "sky", ZINC, (x + 0.036, 0.112, s * 0.210), (x + 0.020, 0.090, s * 0.210), 0.036, 0.026)
    k.wheel("wheel-front-r", "wheels-front", "ink", WHEEL, (0.475, 0.050, -0.210), 0.050, 0.050, 0.045)
    k.wheel("wheel-front-l", "wheels-front", "ink", WHEEL, (0.475, 0.050, 0.210), 0.050, 0.050, 0.045)
    k.wheel("wheel-rear-l", "wheels-rear", "ink", WHEEL, (-0.545, 0.050, 0.210), 0.050, 0.050, 0.045)
    k.wheel("wheel-rear-spare", "wheels-rear", "shade", RUBBER, (-0.545, 0.050, -0.210), 0.050, 0.050, 0.045)
    arrow(k, "arrow-1", 0.300, -0.299, 0.210, 0.320, 0.450, 0.034, 0.088, 0.007)
    k.box("ghost-trunk", "trunk", "cream", PLY, -0.250, 0.330, -0.298, 0.130, 0.080, 0.006)

    bag(k, "case-body", "case-b", "grass", -0.270, [(0.740, 0.262, 0.214), (0.810, 0.288, 0.240), (0.890, 0.296, 0.248), (1.030, 0.288, 0.240), (1.110, 0.272, 0.224)])
    belt(k, "case-band-low", "case-b", "cream", ALU, -0.270, 1.012, 0.302, 0.029, 0.252)
    belt(k, "case-rim", "case-b", "cream", ALU, -0.270, 1.114, 0.294, 0.023, 0.245)
    belt(k, "case-top", "case-b", "grass", PLY, -0.270, 1.135, 0.232, 0.006, 0.184)
    posts(k, "case", "case-b", -0.270, 0.267, 0.218, 0.795, 1.070, 0.031)
    balls(k, "case", "case-b", -0.270, 0.264, 0.216, (("low", 0.774), ("top", 1.1015)), 0.047)
    for i, x in enumerate((-0.400, -0.140)):
        k.box("case-latch-%d" % (i + 1), "case-b", "sky", ZINC, x, 1.012, -0.251, 0.076, 0.062, 0.008)
    k.box("cross-a", "case-b", "sunflower", TAPE, -0.270, 1.142, 0.0, 0.160, 0.005, 0.045)
    k.box("cross-b", "case-b", "sunflower", TAPE, -0.270, 1.145, 0.0, 0.045, 0.005, 0.140)

    belt(k, "small-floor", "case-c", "sunflower", PLY, 0.370, 0.755, 0.198, 0.018, 0.268)
    belt(k, "small-foam", "case-c", "shade", FOAM, 0.370, 0.780, 0.168, 0.015, 0.238)
    for tip, t in TIPS:
        k.box("small-wall-" + tip, "case-c", "sunflower", PLY, 0.370 + t * 0.176, 0.812, 0.0, 0.024, 0.066, 0.260)
        k.bar("small-rim-" + tip, "case-c", "cream", ALU, (0.370 + t * 0.176, 0.8825, -0.240), (0.370 + t * 0.176, 0.8825, 0.240), 0.026)
        for end, s in ENDS:
            k.bead("small-ball-%s-%s" % (tip, end), "case-c", "sky", ZINC, (0.370 + t * 0.196, 0.775, s * 0.262), (0.047, 0.047, 0.047))
    for end, s in ENDS:
        k.box("small-wall-" + end, "case-c", "sunflower", PLY, 0.370, 0.812, s * 0.246, 0.190, 0.066, 0.024)
        k.bar("small-rim-" + end, "case-c", "cream", ALU, (0.210, 0.8825, s * 0.246), (0.530, 0.8825, s * 0.246), 0.026)
        k.bar("small-grip-" + end, "case-c", "ink", GRIP, (0.325, 0.816, s * 0.272), (0.415, 0.816, s * 0.272), 0.017)
    tile(k, "lid-top", "lid-c", "sunflower", PLY, 0.208, 0.064, 0.0, 0.198, 0.016, 0.266, 14)
    tile(k, "lid-foam", "lid-c", "shade", FOAM, 0.208, 0.042, 0.0, 0.162, 0.010, 0.232, 9)
    for tip, u in (("rear", 0.032), ("front", 0.384)):
        tile(k, "lid-wall-" + tip, "lid-c", "sunflower", PLY, u, 0.038, 0.0, 0.024, 0.036, 0.260)
        for end, s in ENDS:
            k.own_bead("lid-ball-%s-%s" % (tip, end), "lid-c", "sky", ZINC, (0.014 if tip == "rear" else 0.402, 0.044, s * 0.262), (0.047, 0.047, 0.047))
    for end, s in ENDS:
        tile(k, "lid-wall-" + end, "lid-c", "sunflower", PLY, 0.208, 0.038, s * 0.246, 0.190, 0.036, 0.024)
    return (
        text("The pictogram: a red, a green and a yellow brick stacked in steps, each with a cream belt and blue marbles, on four dots.", "Das Piktogramm: ein roter, ein grüner und ein gelber Klotz als Treppe gestapelt, jeder mit cremeweißem Gürtel und blauen Murmeln, auf vier Punkten."),
        text("Ball corners 94 to 110 mm, posts 62 to 74 mm, belts 58 to 68 mm, wheels 90 mm wide, small-case walls 48 mm; pen 0.045 (0.1125 mm contour).", "Kugelecken 94 bis 110 mm, Pfosten 62 bis 74 mm, Gürtel 58 bis 68 mm, Räder 90 mm breit, Wände des kleinen Cases 48 mm; Stift 0,045 (0,1125 mm Kontur)."),
        text("The upper piping is one cream rim with a coloured field, a latch is one blue plate, one handle stands for two at each end, the small case stays hollow. Traces of use: the brown replacement wheel, one arrow, one label ghost, the tape cross on the upper case.", "Der obere Wulst ist ein cremeweißer Rand mit farbigem Feld, ein Verschluss ist eine blaue Platte, ein Griff steht je Stirn für zwei, das kleine Case bleibt hohl. Gebrauchsspuren: das braune Ersatzrad, ein Pfeil, ein Etikettenschatten, das Klebebandkreuz auf dem oberen Case."),
        text("The numbers, bow ties, foot belts, handles of the upper case, latches of the small case, tape on the trunk, scuff, print in the foam.", "Die Zahlen, Fliegen, Fußgürtel, Griffe des oberen Cases, Verschlüsse des kleinen Cases, Klebeband der Truhe, Schramme, Abdruck im Schaum."),
    )


def confetti(k):
    k.pen = 0.04
    bag(k, "trunk-body", "trunk", "cherry", 0.0, [(0.120, 0.566, 0.266), (0.220, 0.596, 0.296), (0.400, 0.604, 0.304), (0.600, 0.596, 0.296), (0.720, 0.574, 0.274)])
    belt(k, "trunk-band-low", "trunk", "cream", ALU, 0.0, 0.560, 0.609, 0.052, 0.309)
    for level, y in (("low", 0.196), ("top", 0.664)):
        for tip, t in TIPS:
            for end, s in ENDS:
                k.bead("trunk-ball-%s-%s-%s" % (level, tip, end), "trunk", "sky", ZINC, (t * 0.538, y, s * 0.238), (0.075, 0.075, 0.075))
    k.wheel("wheel-front-r", "wheels-front", "ink", WHEEL, (0.475, 0.050, -0.200), 0.050, 0.050, 0.070)
    k.wheel("wheel-front-l", "wheels-front", "ink", WHEEL, (0.475, 0.050, 0.200), 0.050, 0.050, 0.070)
    k.wheel("wheel-rear-l", "wheels-rear", "ink", WHEEL, (-0.545, 0.050, 0.200), 0.050, 0.050, 0.070)
    k.wheel("wheel-rear-spare", "wheels-rear", "shade", RUBBER, (-0.545, 0.050, -0.200), 0.050, 0.050, 0.070)

    bag(k, "case-body", "case-b", "grass", -0.270, [(0.735, 0.270, 0.222), (0.820, 0.294, 0.246), (0.900, 0.300, 0.252), (1.040, 0.292, 0.244), (1.132, 0.274, 0.226)])
    belt(k, "case-band-low", "case-b", "cream", ALU, -0.270, 0.960, 0.304, 0.045, 0.256)
    for tip, t in TIPS:
        for end, s in ENDS:
            k.bead("case-ball-top-%s-%s" % (tip, end), "case-b", "sky", ZINC, (-0.270 + t * 0.244, 1.076, s * 0.198), (0.062, 0.062, 0.062))
    k.box("cross-a", "case-b", "sunflower", TAPE, -0.270, 1.134, 0.0, 0.160, 0.007, 0.062)
    k.box("cross-b", "case-b", "sunflower", TAPE, -0.270, 1.137, 0.0, 0.062, 0.007, 0.140)

    k.box("small-base", "case-c", "sunflower", PLY, 0.375, 0.822, 0.0, 0.205, 0.086, 0.274)
    k.box("small-foam", "case-c", "shade", FOAM, 0.375, 0.908, 0.0, 0.140, 0.006, 0.200)
    tile(k, "lid-top", "lid-c", "cream", ALU, 0.213, 0.046, 0.0, 0.205, 0.040, 0.274, 9)
    tile(k, "lid-foam", "lid-c", "shade", FOAM, 0.213, 0.006, 0.0, 0.140, 0.006, 0.200, 9)
    tile(k, "lid-field", "lid-c", "sunflower", PLY, 0.213, 0.087, 0.0, 0.135, 0.006, 0.200, 9)
    return (
        text("The confetti: a red, a green and a yellow block in steps, blue dots at the corners, dots below.", "Das Konfetti: ein roter, ein grüner und ein gelber Block in Stufen, blaue Punkte an den Ecken, Punkte darunter."),
        text("Ball corners 124 to 150 mm, belts 90 and 104 mm, wheels round on their axles, 100 mm across and 140 mm wide; pen 0.04, the thinnest that prints (0.1 mm contour).", "Kugelecken 124 bis 150 mm, Gürtel 90 und 104 mm, Räder rund auf ihren Achsen, 100 mm Durchmesser und 140 mm breit; Stift 0,04, der dünnste druckbare (0,1 mm Kontur)."),
        text("The small case is two closed bars with foam fields that show when it opens; its cream lid stands for the lid profile. Traces of use: the brown replacement wheel and the tape cross on the upper case.", "Das kleine Case sind zwei geschlossene Riegel mit Schaumfeldern, die sich beim Öffnen zeigen; sein cremeweißer Deckel steht für das Deckelprofil. Gebrauchsspuren: das braune Ersatzrad und das Klebebandkreuz auf dem oberen Case."),
        text("Posts and rims, latches, handles, forks, lower balls of the upper case, all balls of the small case, arrow, label ghost.", "Pfosten und Ränder, Verschlüsse, Griffe, Gabeln, untere Kugeln des oberen Cases, alle Kugeln des kleinen Cases, Pfeil, Etikettenschatten."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    nearest(k)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
