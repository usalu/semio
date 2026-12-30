"""🍬 Goofy used spiral duct bundle: every number placed by hand (rest-pose metres: ahead, up, left; degrees about a duct: 0 faces the elevation, 90 up).

Usage: python3 used-spiral-duct-bundle.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-spiral-duct-bundle.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import X, Y, Z, n
from objects_board import Board, text

SLUG = "🧱️components/used-spiral-duct-bundle"
ZINC, PET, TAPE, WOOD, PAINT = "galvanised-steel-white-rust", "pet-strap", "sealing-tape", "yard-softwood", "painted-truck-steel"
VIEWS = {"elevation": "e", "front": "f", "plan": "p"}
SIGHT = {"e": (-90, 90), "p": (0, 180)}


class Yard(Board):
    """🏗️ The board with parts that a view may not see: a liner shows in no drawing, a stripe only its near half."""

    def finish(self):
        for view, axis, sign in (("e", 2, -1), ("f", 0, 1), ("p", 1, 1)):
            seen = [id for id in self.centre if (view, id) in self.flat]
            self.paint(view, *sorted(seen, key=lambda id: sign * self.centre[id][axis] + self.near[id].get(view, 0.0)))


def show(k, view, id, bone, sw, sections):
    k._flat(view, {"id": id, "bone": bone, "kind": "loft", "sections": sections}, sw, "body")


def around(k, bone, c, radius, deg, half, along, up, exponent):
    """🧭 One section on a circle about the length (or, `up`, about the height): `half` across the skin, `along` the axis."""
    a = math.radians(deg)
    out = (-math.cos(a), 0.0, math.sin(a)) if up else (0.0, math.sin(a), -math.cos(a))
    return {"at": k.point(bone, [c[i] + radius * out[i] for i in range(3)]), "rx": n(half), "ry": n(along), "exponent": exponent, "rotation": k.rotation(bone, out, Y if up else X)}


def hoop(k, id, bone, sw, mat, c, radius, half, along, up=False, near=None, exponent=3):
    """🍩 A fat closed ring about the length or the height through c."""
    k._both(id, bone, sw, mat, "body", [around(k, bone, c, radius, d, half, along, up, exponent) for d in range(-90, 271, 15)], tuple(c), near)


def pipe(k, id, bone, sw, mat, c, radius, wall, a0, a1, up=False, near=None, liner=None):
    """🕳️ An open pipe about the length (or the height) from a0 to a1: hollow in space, a ring where the eye looks into it; `liner` is the dark skin of its bore. Below 1:50 it is laid around in steps of 15 degrees, since a turned pipe would show its facets as ink lines."""
    axis, i = (Y, 1) if up else (X, 0)
    origin, soft, lip = list(c), 0.010, radius - 0.35 * wall
    origin[i] = 0.0
    place = lambda a: [a if j == i else origin[j] for j in range(3)]
    outer = [(a0, lip), (a0 + soft, radius), (a1 - soft, radius), (a1, lip)]
    skin = lambda id, sw, middle, half, b0, b1: k.solid(id, "loft", bone, sw, mat, "body", {"sections": [around(k, bone, place((b0 + b1) / 2), middle, d, half, (b1 - b0) / 2, up, 7) for d in range(-90, 271, 15)], "capStart": True, "capEnd": True})
    if k.scale != "50":
        skin(id, sw, radius - wall / 2, wall / 2, a0, a1)
        if liner:
            skin(id + "-bore", liner, radius - wall - 0.002, 0.004, a0 + 0.015, a1 - 0.015)
    else:
        k.lathe(id, bone, sw, mat, tuple(origin), axis, [*outer, (a1, radius - wall), (a0, radius - wall), outer[0]])
    if liner and k.scale == "50":
        k.lathe(id + "-bore", bone, liner, mat, tuple(origin), axis, [(a0 + 0.015, radius - wall + 0.002), (a1 - 0.015, radius - wall + 0.002), (a1 - 0.015, radius - wall - 0.005), (a0 + 0.015, radius - wall - 0.005), (a0 + 0.015, radius - wall + 0.002)])
    turn = k.rotation(bone, *((X, Z) if up else (Y, Z)))
    side = [{"at": k.point(bone, place(a)), "rx": n(r), "ry": n(r), "rotation": turn} for a, r in outer]
    mouth = [around(k, bone, place(a1 - 0.012), radius - wall / 2, d, wall / 2, 0.012, up, 3) for d in range(-90, 271, 15)]
    for view in "efp":
        show(k, view, id, bone, sw, mouth if view == ("p" if up else "f") else side)
    k.centre[id] = tuple(place((a0 + a1) / 2))
    k.near[id] = {("p" if up else "f"): (a1 - a0) / 2, **(near or {})}


def patch(k, id, bone, sw, mat, y, z, radius, rows, half=0.004, near=None, whole=False):
    """🩹 A strip hugging a duct: rows of (degrees, ahead, half width); each view draws the part that faces it."""
    dense = []
    for (d0, x0, w0), (d1, x1, w1) in zip(rows, rows[1:]):
        steps = max(1, math.ceil(abs(d1 - d0) / 15))
        dense += [(d0 + (d1 - d0) * s / steps, x0 + (x1 - x0) * s / steps, w0 + (w1 - w0) * s / steps) for s in range(steps)]
    dense.append(rows[-1])
    cut = lambda row: around(k, bone, (row[1], y, z), radius, row[0], half, row[2], False, 5)
    k.solid(id, "loft", bone, sw, mat, "body", {"sections": [cut(row) for row in dense], "capStart": True, "capEnd": True})
    for view, (low, high) in SIGHT.items():
        seen = [row for row in dense if low - 0.1 <= row[0] <= high + 0.1]
        if len(seen) > 2:
            show(k, view, id, bone, sw, [cut(row) for row in seen])
    k.centre[id] = (sum(row[1] for row in rows) / len(rows), y, z)
    k.near[id] = {"e": 0.010, "p": 0.010, **(near or {})}


def candy(k, name, bone, y, z, radius, starts, lead, half):
    """🍭 The lock seam as a candy stripe: one full turn from every start, bottom to bottom."""
    for i, x in enumerate(starts):
        patch(k, "%s-seam-%d" % (name, i + 1), bone, "cream", ZINC, y, z, radius + 0.001, [(-90, x, half), (90, x + lead / 2, half), (270, x + lead, half)])


def strap(k, id, x, sw, stations, half, wide):
    """🎀 A taut strap hugging the pyramid: stations of (up, left, reach, degrees)."""
    sections = [around(k, "bundle", (x, y, z), r, d, half, wide, False, 5) for y, z, r, d in stations]
    k._both(id, "bundle", sw, PET, "body", sections, (x, 0.35, 0.2), dict(e=0.36, p=0.32))


def wedge(k, id, bone, x, half, rows):
    """🧀 A wedge on its bearer: rows of (left, height above 0.075)."""
    turn = k.rotation(bone, X, Y)
    sections = [{"at": k.point(bone, (x, 0.075 + h / 2, z)), "rx": half, "ry": n(h / 2), "exponent": 5, "rotation": turn} for z, h in rows]
    k._both(id, bone, "sunflower", WOOD, "body", sections, (x, 0.09, rows[1][0]), None)


def disc(k, id, bone, sw, mat, rows, y, z):
    """🛞 A fat wheel about the length: rows of (ahead, radius)."""
    k.egg(id, bone, sw, mat, "x", [(x, y, r, r) for x, r in rows], cz=z)


def frame(k, bone, y, half, sill, head, plank, post, inner):
    """🪜 One lying hanger frame: sill and head by their middle ahead, posts between them; the far post keeps behind the run."""
    a, b = sorted((sill, head))
    front = 1.2 if bone == "frame-b" else 0.0
    for tag, z, e in (("right", -1.28 + post, 0.0), ("left", -0.76 - post, -0.5)):
        k.box("%s-post-%s" % (bone, tag), bone, "sunflower", WOOD, (a + b) / 2, y, z, (b - a) / 2 - inner, half, post)
        k.layers["%s-post-%s" % (bone, tag)] = dict(e=e, f=front)
    k.box(bone + "-sill", bone, "shade", WOOD, sill, y, -1.02, plank, half, 0.26)
    k.box(bone + "-head", bone, "sunflower", WOOD, head, y, -1.02, plank, half, 0.26)
    k.layers[bone + "-sill"] = dict(f=front if bone == "frame-b" else 0.0, p=0.002)
    k.layers[bone + "-head"] = dict(f=front, p=0.6)


def character(k):
    k.pen = 0.10
    for tag, x in (("a", 0.5), ("b", 2.5)):
        bone = "bearer-" + tag
        k.box(bone, bone, "shade", WOOD, x, 0.040, 0.05, 0.042, 0.040, 0.725)
        wedge(k, "wedge-%s-1" % tag, bone, x, 0.040, [(0.560, 0.010), (0.650, 0.052), (0.722, 0.086), (0.732, 0.078)])
        wedge(k, "wedge-%s-2" % tag, bone, x, 0.040, [(-0.160, 0.010), (-0.250, 0.052), (-0.312, 0.082), (-0.322, 0.074)])
        wedge(k, "wedge-%s-3" % tag, bone, x, 0.040, [(-0.436, 0.010), (-0.385, 0.036), (-0.340, 0.058), (-0.332, 0.052)])
        wedge(k, "wedge-%s-4" % tag, bone, x, 0.040, [(-0.492, 0.010), (-0.545, 0.038), (-0.598, 0.062), (-0.606, 0.056)])
    pipe(k, "duct-315-left", "bundle", "sky", ZINC, (0, 0.2381, 0.5162), 0.1581, 0.028, 0.0, 3.0, liner="shade")
    pipe(k, "duct-315-middle", "bundle", "sky", ZINC, (0, 0.2381, 0.2000), 0.1581, 0.028, 0.0, 3.0, liner="shade")
    pipe(k, "duct-315-right", "bundle", "sky", ZINC, (0, 0.2381, -0.1162), 0.1581, 0.028, 0.0, 3.0, liner="shade")
    pipe(k, "duct-250-left", "bundle", "sky", ZINC, (0, 0.4735, 0.3581), 0.1255, 0.027, 0.0, 3.0, liner="shade")
    pipe(k, "duct-250-right", "bundle", "sky", ZINC, (0, 0.4735, 0.0419), 0.1255, 0.027, 0.0, 2.80, liner="shade")
    pipe(k, "duct-160-apex", "bundle", "sky", ZINC, (0, 0.6056, 0.2000), 0.0805, 0.025, 0.0, 3.0, liner="shade")
    knocked = [(-90, 0.1125), (-70, 0.1125), (-50, 0.1125), (-30, 0.1125), (-10, 0.1130), (5, 0.1140), (18, 0.1120), (30, 0.0960), (42, 0.0740), (54, 0.0700), (66, 0.0840), (78, 0.1040), (90, 0.1130), (105, 0.1130), (120, 0.1125), (140, 0.1125), (160, 0.1125), (180, 0.1125), (200, 0.1125), (220, 0.1125), (240, 0.1125), (255, 0.1125), (270, 0.1125)]
    k._both("duct-250-right-knocked", "bundle", "sky", ZINC, "body", [around(k, "bundle", (2.895, 0.4735, 0.0419), r, d, 0.0130, 0.105, False, 7) for d, r in knocked], (2.895, 0.4735, 0.0419), dict(f=0.1))
    candy(k, "left", "bundle", 0.2381, 0.5162, 0.1581, (0.18, 0.68, 1.18, 1.68, 2.18), 0.50, 0.024)
    candy(k, "right", "bundle", 0.2381, -0.1162, 0.1581, (0.12, 0.62, 1.62, 2.12), 0.50, 0.024)
    candy(k, "second-left", "bundle", 0.4735, 0.3581, 0.1255, (0.06, 0.51, 0.96, 1.41, 1.86, 2.31), 0.45, 0.022)
    candy(k, "second-right", "bundle", 0.4735, 0.0419, 0.1255, (0.02, 0.47, 0.92, 1.37, 1.82, 2.27), 0.45, 0.022)
    candy(k, "apex", "bundle", 0.6056, 0.2000, 0.0805, (0.10, 0.50, 0.90, 1.30, 1.70, 2.10, 2.50), 0.40, 0.020)
    patch(k, "dent", "bundle", "shade", ZINC, 0.2381, -0.1162, 0.1590, [(-8, 1.33, 0.09), (8, 1.31, 0.19), (25, 1.30, 0.23), (42, 1.32, 0.18), (58, 1.34, 0.08)], half=0.005, near=dict(e=0.016, p=0.016))
    patch(k, "dent-end", "bundle", "shade", ZINC, 0.4735, 0.0419, 0.0940, [(30, 2.90, 0.045), (48, 2.885, 0.085), (66, 2.90, 0.045)], half=0.004, near=dict(e=0.016, p=0.016))
    patch(k, "bloom-right", "bundle", "cream", ZINC, 0.2381, -0.1162, 0.1595, [(28, 2.58, 0.03), (42, 2.60, 0.10), (58, 2.63, 0.12), (74, 2.60, 0.05)], near=dict(e=0.016, p=0.016))
    patch(k, "bloom-second", "bundle", "cream", ZINC, 0.4735, 0.0419, 0.1270, [(12, 0.22, 0.04), (30, 0.24, 0.11), (52, 0.21, 0.08), (66, 0.23, 0.03)], near=dict(e=0.016, p=0.016))
    pipe(k, "tee", "bundle", "cream", ZINC, (0, 0.4735, 0.3581), 0.1240, 0.027, 2.990, 3.300, liner="shade")
    hoop(k, "tee-bead-a", "bundle", "cream", ZINC, (3.012, 0.4735, 0.3581), 0.1230, 0.012, 0.016)
    hoop(k, "tee-bead-b", "bundle", "cream", ZINC, (3.258, 0.4735, 0.3581), 0.1230, 0.012, 0.016)
    pipe(k, "tee-branch", "bundle", "cream", ZINC, (3.135, 0, 0.3581), 0.0780, 0.024, 0.576, 0.6885, up=True, liner="shade")
    k.bead("tee-branch-floor", "bundle", "shade", ZINC, (3.135, 0.604, 0.3581), (0.058, 0.006, 0.058), near=dict(e=-0.01, f=-0.01))
    hoop(k, "tee-branch-bead", "bundle", "cream", ZINC, (3.135, 0.650, 0.3581), 0.0780, 0.011, 0.013, up=True)
    pipe(k, "sleeve-a", "bundle", "cream", ZINC, (0, 0.2381, 0.2000), 0.1560, 0.028, 2.995, 3.054, liner="shade")
    hoop(k, "sleeve-a-bead", "bundle", "cream", ZINC, (3.012, 0.2381, 0.2000), 0.1520, 0.012, 0.014)
    pipe(k, "sleeve-b", "bundle", "cream", ZINC, (0, 0.2381, 0.5162), 0.1560, 0.028, -0.054, 0.005, liner="shade")
    hoop(k, "sleeve-b-bead", "bundle", "cream", ZINC, (-0.012, 0.2381, 0.5162), 0.1520, 0.012, 0.014)
    hug = [(0.2381, -0.1162, 0.162, d) for d in (-90, -70, -50, -30, -10, 10, 26, 40.5)] + [(0.4735, 0.0419, 0.1294, d) for d in (40.5, 52, 62.7)] + [(0.6056, 0.2, 0.0844, d) for d in (62.7, 80, 100, 117.3)] + [(0.4735, 0.3581, 0.1294, d) for d in (117.3, 128, 139.5)] + [(0.2381, 0.5162, 0.162, d) for d in (139.5, 154, 170, 190, 210, 230, 250, 270)] + [(0.2381, -0.1162, 0.162, 270)]
    strap(k, "strap-a", 0.9, "grass", hug, 0.0055, 0.026)
    strap(k, "strap-b", 2.1, "grass", hug, 0.0055, 0.026)
    patch(k, "tape-315", "bundle", "cherry", TAPE, 0.2381, -0.1162, 0.1600, [(-60, 0.070, 0.020), (-40, 0.062, 0.036), (0, 0.066, 0.034), (45, 0.060, 0.036), (62, 0.074, 0.030), (76, 0.056, 0.014)], near=dict(e=0.018, p=0.018))
    patch(k, "tape-250", "bundle", "cherry", TAPE, 0.4735, 0.3581, 0.1275, [(60, 2.930, 0.016), (74, 2.946, 0.034), (120, 2.940, 0.036), (180, 2.946, 0.034), (208, 2.936, 0.016)], near=dict(e=0.018, p=0.018))
    pipe(k, "run-duct", "run", "sky", ZINC, (0, 0.1605, -0.4639), 0.0805, 0.025, 0.0, 3.0, liner="shade")
    candy(k, "run", "run", 0.1605, -0.4639, 0.0805, (0.08, 0.48, 0.88, 1.28, 1.68, 2.08, 2.48), 0.40, 0.020)
    k.bead("run-end", "run", "shade", ZINC, (0.030, 0.1605, -0.4639), (0.008, 0.060, 0.060), near=dict(e=-0.02, p=-0.02))
    k.bend("bend", "run", "cream", ZINC, [(0.012, 0.1605, -0.4639, 0.0790), (-0.013, 0.1605, -0.4639, 0.0800), (-0.0445, 0.1636, -0.4639, 0.0800), (-0.0742, 0.1727, -0.4639, 0.0800), (-0.1019, 0.1875, -0.4639, 0.0800), (-0.1261, 0.2074, -0.4639, 0.0800), (-0.1460, 0.2316, -0.4639, 0.0800), (-0.1608, 0.2593, -0.4639, 0.0800), (-0.1699, 0.2893, -0.4639, 0.0800), (-0.1730, 0.3205, -0.4639, 0.0800)])
    pipe(k, "bend-collar", "run", "cream", ZINC, (-0.1730, 0, -0.4639), 0.0800, 0.024, 0.315, 0.3735, up=True, liner="shade")
    k.bead("bend-floor", "run", "shade", ZINC, (-0.1730, 0.328, -0.4639), (0.059, 0.006, 0.059), near=dict(e=-0.01, f=-0.01))
    hoop(k, "bend-bead-a", "run", "cream", ZINC, (-0.010, 0.1605, -0.4639), 0.0790, 0.011, 0.013)
    hoop(k, "bend-bead-b", "run", "cream", ZINC, (-0.1730, 0.342, -0.4639), 0.0750, 0.011, 0.013, up=True)
    patch(k, "tape-run", "run", "cherry", TAPE, 0.1605, -0.4639, 0.0825, [(-30, 2.936, 0.014), (-12, 2.950, 0.032), (60, 2.944, 0.036), (130, 2.950, 0.033), (190, 2.942, 0.034), (208, 2.952, 0.014)], near=dict(e=0.018, p=0.018))
    for tag, x in (("a", 0.6), ("b", 2.4)):
        hoop(k, "hanger-%s-ring" % tag, "run", "ink", ZINC, (x, 0.1605, -0.4639), 0.0835, 0.008, 0.017, near=dict(e=0.03, p=0.03))
        for side, z in (("near", -0.562), ("far", -0.366)):
            k.bead("hanger-%s-lug-%s" % (tag, side), "run", "ink", ZINC, (x, 0.1605, z), (0.019, 0.015, 0.014))
        k.bar("hanger-%s-rod" % tag, "run", "ink", ZINC, (x, 0.250, -0.4639), (x, 0.392, -0.4639), 0.010)
        k.bead("hanger-%s-cut" % tag, "run", "cherry", ZINC, (x, 0.399, -0.4639), (0.019, 0.014, 0.019))
    for tag, x, rim in (("a", 1.2, 1.130), ("b", 1.8, 1.870)):
        k.box("truck-mast-" + tag, "truck", "cherry", PAINT, x, 0.500, 0.83, 0.032, 0.500, 0.032)
        k.box("truck-leg-" + tag, "truck", "cherry", PAINT, x, 0.015, 0.28, 0.032, 0.015, 0.520)
        k.box("fork-tine-" + tag, "fork", "sunflower", PAINT, x, 0.056, 0.26, 0.050, 0.024, 0.500)
        disc(k, "truck-wheel-" + tag, "truck", "ink", PAINT, [(rim - 0.024, 0.060), (rim - 0.014, 0.075), (rim + 0.014, 0.075), (rim + 0.024, 0.060)], 0.075, 0.875)
        out = -0.026 if tag == "a" else 0.026
        k.bead("truck-hub-" + tag, "truck", "sunflower", PAINT, (rim + out, 0.075, 0.875), (0.008, 0.030, 0.030))
    k.box("truck-tie-low", "truck", "cherry", PAINT, 1.5, 0.060, 0.83, 0.272, 0.030, 0.030)
    k.box("truck-tie-top", "truck", "cherry", PAINT, 1.5, 0.965, 0.83, 0.272, 0.033, 0.030)
    k.box("truck-winch", "truck", "cream", PAINT, 1.5, 0.925, 0.912, 0.085, 0.070, 0.058)
    k.box("fork-plate", "fork", "sunflower", PAINT, 1.5, 0.132, 0.778, 0.360, 0.100, 0.022)
    frame(k, "frame-a", 0.020, 0.020, 0.662, 3.171, 0.042, 0.042, 0.040)
    frame(k, "frame-b", 0.060, 0.020, 2.298, -0.211, 0.042, 0.042, 0.040)
    return (
        text("The character: six fat sky-blue pipes with cream candy stripes lie stacked three, two, one, a cocoa bore with daylight behind every ring, held by two grass-green straps; a cream tee sticks its short neck out of one end. In front the lone striped pipe turns its cream swan neck up and wears two ink collars with cherry-tipped rods, behind stands the cherry winch truck.", "Die Figur: sechs dicke himmelblaue Rohre mit cremeweißen Zuckerstreifen liegen drei, zwei, eins gestapelt, hinter jedem Ring eine kakaobraune Bohrung mit Tageslicht, gehalten von zwei grasgrünen Bändern; ein cremeweißes T-Stück streckt seinen kurzen Hals aus einem Ende. Davor reckt das einzelne gestreifte Rohr seinen cremeweißen Schwanenhals und trägt zwei Tintenkragen mit kirschroten Stangenspitzen, dahinter steht der kirschrote Windenstapler."),
        text("Pipe walls 25 to 28 mm instead of 0.5 mm, the lock seam a stripe of 40 to 48 mm with a turn every 0.40 to 0.50 m instead of 8 mm every 0.125 m, straps 52 mm wide instead of 16 mm, hanger rods 20 mm instead of 8 mm. Thin pen of 0.10 (0.25 mm contour) so that rings and stripes keep their colour.", "Rohrwände 25 bis 28 mm statt 0,5 mm, der Falz ein Streifen von 40 bis 48 mm mit einer Windung alle 0,40 bis 0,50 m statt 8 mm alle 0,125 m, Bänder 52 mm statt 16 mm breit, Hängestangen 20 mm statt 8 mm. Dünner Stift von 0,10 (0,25 mm Kontur), damit Ringe und Streifen ihre Farbe behalten."),
        text("Every pipe is an open tube with a cocoa skin inside. Traces of use: the cocoa dent in the flank of the lower right pipe, the knocked-in mouth of the right middle pipe, three torn cherry tape remnants, two cream clouds of white rust growing out of the seams, the cherry cut ends of the rods, fittings left plugged in.", "Jedes Rohr ist eine offene Röhre mit kakaobrauner Innenhaut. Gebrauchsspuren: die kakaobraune Beule in der Flanke des unteren rechten Rohrs, das eingeschlagene Maul des rechten mittleren Rohrs, drei abgerissene kirschrote Klebebandreste, zwei cremeweiße Weißrostwolken an den Falzen, die kirschroten Schnittenden der Stangen, stecken gebliebene Formstücke."),
        text("Three of four turns of the seam, the seam of the hidden middle pipe, screws of the clamps, rope and crank of the winch.", "Drei von vier Windungen des Falzes, der Falz des verdeckten mittleren Rohrs, Schrauben der Schellen, Seil und Kurbel der Winde."),
    )


def toy(k):
    k.pen = 0.075
    for tag, x in (("a", 0.5), ("b", 2.5)):
        bone = "bearer-" + tag
        k.box(bone, bone, "shade", WOOD, x, 0.040, 0.05, 0.048, 0.040, 0.725)
        wedge(k, "wedge-%s-1" % tag, bone, x, 0.044, [(0.570, 0.012), (0.660, 0.060), (0.725, 0.092), (0.735, 0.084)])
        wedge(k, "wedge-%s-2" % tag, bone, x, 0.044, [(-0.170, 0.012), (-0.260, 0.060), (-0.318, 0.088), (-0.328, 0.080)])
        wedge(k, "wedge-%s-4" % tag, bone, x, 0.044, [(-0.500, 0.012), (-0.555, 0.044), (-0.604, 0.070), (-0.614, 0.064)])
    pipe(k, "duct-315-left", "bundle", "sky", ZINC, (0, 0.2381, 0.5162), 0.1581, 0.038, 0.0, 3.0, liner="shade")
    pipe(k, "duct-315-middle", "bundle", "sky", ZINC, (0, 0.2381, 0.2000), 0.1581, 0.038, 0.0, 3.0, liner="shade")
    pipe(k, "duct-315-right", "bundle", "sky", ZINC, (0, 0.2381, -0.1162), 0.1581, 0.038, 0.0, 3.0, liner="shade")
    pipe(k, "duct-250-left", "bundle", "sky", ZINC, (0, 0.4735, 0.3581), 0.1255, 0.036, 0.0, 3.0, liner="shade")
    pipe(k, "duct-250-right", "bundle", "sky", ZINC, (0, 0.4735, 0.0419), 0.1255, 0.036, 0.0, 2.76, liner="shade")
    pipe(k, "duct-160-apex", "bundle", "sky", ZINC, (0, 0.6056, 0.2000), 0.0805, 0.034, 0.0, 3.0, liner="shade")
    knocked = [(-90, 0.1075), (-65, 0.1075), (-40, 0.1075), (-15, 0.1080), (5, 0.1090), (20, 0.1040), (34, 0.0820), (50, 0.0640), (66, 0.0800), (80, 0.1030), (95, 0.1080), (115, 0.1075), (140, 0.1075), (165, 0.1075), (190, 0.1075), (215, 0.1075), (240, 0.1075), (270, 0.1075)]
    k._both("duct-250-right-knocked", "bundle", "sky", ZINC, "body", [around(k, "bundle", (2.875, 0.4735, 0.0419), r, d, 0.0175, 0.125, False, 7) for d, r in knocked], (2.875, 0.4735, 0.0419), dict(f=0.12))
    candy(k, "left", "bundle", 0.2381, 0.5162, 0.1581, (0.25, 0.95, 1.65), 0.70, 0.034)
    candy(k, "right", "bundle", 0.2381, -0.1162, 0.1581, (0.22, 1.62, 2.22), 0.70, 0.034)
    candy(k, "second-left", "bundle", 0.4735, 0.3581, 0.1255, (0.10, 0.73, 1.36, 1.99), 0.63, 0.032)
    candy(k, "second-right", "bundle", 0.4735, 0.0419, 0.1255, (0.05, 0.68, 1.31, 1.94), 0.63, 0.032)
    candy(k, "apex", "bundle", 0.6056, 0.2000, 0.0805, (0.12, 0.67, 1.22, 1.77, 2.32), 0.55, 0.030)
    patch(k, "dent", "bundle", "shade", ZINC, 0.2381, -0.1162, 0.1595, [(-6, 1.33, 0.11), (12, 1.31, 0.22), (28, 1.30, 0.26), (46, 1.32, 0.21), (62, 1.34, 0.10)], half=0.005, near=dict(e=0.016, p=0.016))
    patch(k, "bloom-right", "bundle", "cream", ZINC, 0.2381, -0.1162, 0.1600, [(26, 2.60, 0.05), (44, 2.62, 0.13), (62, 2.64, 0.13), (78, 2.60, 0.06)], near=dict(e=0.016, p=0.016))
    pipe(k, "tee", "bundle", "cream", ZINC, (0, 0.4735, 0.3581), 0.1255, 0.036, 2.985, 3.300, liner="shade")
    hoop(k, "tee-bead", "bundle", "cream", ZINC, (3.020, 0.4735, 0.3581), 0.1210, 0.016, 0.024)
    pipe(k, "tee-branch", "bundle", "cream", ZINC, (3.155, 0, 0.3581), 0.0820, 0.032, 0.572, 0.6885, up=True, liner="shade")
    k.bead("tee-branch-floor", "bundle", "shade", ZINC, (3.155, 0.604, 0.3581), (0.054, 0.007, 0.054), near=dict(e=-0.01, f=-0.01))
    pipe(k, "sleeve-a", "bundle", "cream", ZINC, (0, 0.2381, 0.2000), 0.1600, 0.038, 2.980, 3.054, liner="shade")
    pipe(k, "sleeve-b", "bundle", "cream", ZINC, (0, 0.2381, 0.5162), 0.1600, 0.038, -0.054, 0.020, liner="shade")
    hug = [(0.2381, -0.1162, 0.163, d) for d in (-90, -65, -40, -15, 10, 40.5)] + [(0.4735, 0.0419, 0.1304, d) for d in (40.5, 62.7)] + [(0.6056, 0.2, 0.0854, d) for d in (62.7, 90, 117.3)] + [(0.4735, 0.3581, 0.1304, d) for d in (117.3, 139.5)] + [(0.2381, 0.5162, 0.163, d) for d in (139.5, 165, 190, 215, 240, 270)] + [(0.2381, -0.1162, 0.163, 270)]
    strap(k, "strap-a", 0.9, "grass", hug, 0.007, 0.036)
    strap(k, "strap-b", 2.1, "grass", hug, 0.007, 0.036)
    patch(k, "tape-315", "bundle", "cherry", TAPE, 0.2381, -0.1162, 0.1605, [(-58, 0.080, 0.028), (-36, 0.074, 0.048), (45, 0.070, 0.048), (72, 0.080, 0.022)], near=dict(e=0.018, p=0.018))
    patch(k, "tape-250", "bundle", "cherry", TAPE, 0.4735, 0.3581, 0.1280, [(60, 2.900, 0.022), (78, 2.916, 0.048), (180, 2.912, 0.048), (206, 2.904, 0.022)], near=dict(e=0.018, p=0.018))
    pipe(k, "run-duct", "run", "sky", ZINC, (0, 0.1605, -0.4639), 0.0805, 0.034, 0.0, 3.0, liner="shade")
    candy(k, "run", "run", 0.1605, -0.4639, 0.0805, (0.08, 0.63, 1.18, 1.73, 2.28), 0.55, 0.030)
    k.bead("run-end", "run", "shade", ZINC, (0.030, 0.1605, -0.4639), (0.010, 0.052, 0.052), near=dict(e=-0.02, p=-0.02))
    k.bend("bend", "run", "cream", ZINC, [(0.020, 0.1605, -0.4639, 0.0800), (-0.013, 0.1605, -0.4639, 0.0805), (-0.0560, 0.1660, -0.4639, 0.0820), (-0.0960, 0.1830, -0.4639, 0.0830), (-0.1280, 0.2090, -0.4639, 0.0830), (-0.1540, 0.2450, -0.4639, 0.0830), (-0.1700, 0.2850, -0.4639, 0.0830), (-0.1740, 0.3250, -0.4639, 0.0830)])
    pipe(k, "bend-collar", "run", "cream", ZINC, (-0.1740, 0, -0.4639), 0.0850, 0.032, 0.315, 0.3735, up=True, liner="shade")
    k.bead("bend-floor", "run", "shade", ZINC, (-0.1740, 0.330, -0.4639), (0.055, 0.007, 0.055), near=dict(e=-0.01, f=-0.01))
    patch(k, "tape-run", "run", "cherry", TAPE, 0.1605, -0.4639, 0.0830, [(-30, 2.916, 0.022), (-10, 2.930, 0.046), (190, 2.926, 0.046), (206, 2.934, 0.022)], near=dict(e=0.018, p=0.018))
    for tag, x in (("a", 0.6), ("b", 2.4)):
        hoop(k, "hanger-%s-ring" % tag, "run", "ink", ZINC, (x, 0.1605, -0.4639), 0.0840, 0.010, 0.020, near=dict(e=0.03, p=0.03))
        k.bar("hanger-%s-rod" % tag, "run", "ink", ZINC, (x, 0.250, -0.4639), (x, 0.386, -0.4639), 0.013)
        k.bead("hanger-%s-cut" % tag, "run", "cherry", ZINC, (x, 0.394, -0.4639), (0.026, 0.019, 0.026))
    for tag, x, rim in (("a", 1.2, 1.134), ("b", 1.8, 1.866)):
        k.box("truck-mast-" + tag, "truck", "cherry", PAINT, x, 0.500, 0.83, 0.038, 0.500, 0.036)
        k.box("truck-leg-" + tag, "truck", "cherry", PAINT, x, 0.016, 0.28, 0.038, 0.016, 0.520)
        k.box("fork-tine-" + tag, "fork", "sunflower", PAINT, x, 0.056, 0.26, 0.056, 0.024, 0.500)
        disc(k, "truck-wheel-" + tag, "truck", "ink", PAINT, [(rim - 0.028, 0.062), (rim - 0.016, 0.078), (rim + 0.016, 0.078), (rim + 0.028, 0.062)], 0.078, 0.875)
    k.box("truck-tie-low", "truck", "cherry", PAINT, 1.5, 0.060, 0.83, 0.270, 0.036, 0.034)
    k.box("truck-tie-top", "truck", "cherry", PAINT, 1.5, 0.960, 0.83, 0.270, 0.038, 0.034)
    k.box("truck-winch", "truck", "cream", PAINT, 1.5, 0.912, 0.906, 0.100, 0.082, 0.064)
    k.box("fork-plate", "fork", "sunflower", PAINT, 1.5, 0.132, 0.774, 0.360, 0.100, 0.026)
    frame(k, "frame-a", 0.021, 0.021, 0.670, 3.163, 0.050, 0.050, 0.045)
    frame(k, "frame-b", 0.061, 0.021, 2.290, -0.203, 0.050, 0.050, 0.045)
    return (
        text("The toy: the pyramid of striped sky-blue pipes with fat rings, two green straps, the cream tee and the lone pipe with its swan neck.", "Das Spielzeug: die Pyramide gestreifter himmelblauer Rohre mit dicken Ringen, zwei grüne Bänder, das cremeweiße T-Stück und das einzelne Rohr mit seinem Schwanenhals."),
        text("Pipe walls 34 to 38 mm, stripes 60 to 68 mm with a turn every 0.55 to 0.70 m, straps 72 mm wide, tape 96 mm, hanger rods 26 mm with cherry ends of 52 mm; pen 0.075.", "Rohrwände 34 bis 38 mm, Streifen 60 bis 68 mm mit einer Windung alle 0,55 bis 0,70 m, Bänder 72 mm breit, Klebeband 96 mm, Hängestangen 26 mm mit kirschroten Enden von 52 mm; Stift 0,075."),
        text("The pipes stay open tubes with a cocoa skin. The dent, the deeper knocked-in mouth, one cloud of white rust, the three tape remnants and the cut rods stay.", "Die Rohre bleiben offene Röhren mit kakaobrauner Haut. Die Beule, das tiefer eingeschlagene Maul, eine Weißrostwolke, die drei Klebebandreste und die geschnittenen Stangen bleiben."),
        text("Beads of sleeves and bend, lugs of the clamps, inner wedges under the lone pipe, wheel hubs, second cloud of white rust.", "Sicken von Muffen und Bogen, Laschen der Schellen, innere Keile unter dem einzelnen Rohr, Radnaben, zweite Weißrostwolke."),
    )


def pictogram(k):
    k.pen = 0.05
    for tag, x in (("a", 0.5), ("b", 2.5)):
        bone = "bearer-" + tag
        k.box(bone, bone, "shade", WOOD, x, 0.040, 0.05, 0.060, 0.040, 0.725)
        wedge(k, "wedge-%s-1" % tag, bone, x, 0.056, [(0.580, 0.016), (0.665, 0.074), (0.730, 0.110), (0.745, 0.100)])
        wedge(k, "wedge-%s-2" % tag, bone, x, 0.056, [(-0.180, 0.016), (-0.265, 0.074), (-0.325, 0.106), (-0.340, 0.096)])
    pipe(k, "duct-315-left", "bundle", "sky", ZINC, (0, 0.2381, 0.5162), 0.1581, 0.052, 0.0, 3.0, liner="shade")
    pipe(k, "duct-315-middle", "bundle", "sky", ZINC, (0, 0.2381, 0.2000), 0.1581, 0.052, 0.0, 3.0, liner="shade")
    pipe(k, "duct-315-right", "bundle", "sky", ZINC, (0, 0.2381, -0.1162), 0.1581, 0.052, 0.0, 3.0, liner="shade")
    pipe(k, "duct-250-left", "bundle", "sky", ZINC, (0, 0.4735, 0.3581), 0.1255, 0.050, 0.0, 3.0, liner="shade")
    pipe(k, "duct-250-right", "bundle", "sky", ZINC, (0, 0.4735, 0.0419), 0.1255, 0.050, 0.0, 3.0, liner="shade")
    pipe(k, "duct-160-apex", "bundle", "sky", ZINC, (0, 0.6000, 0.2000), 0.0860, 0.046, 0.0, 3.0, liner="shade")
    candy(k, "left", "bundle", 0.2381, 0.5162, 0.1581, (0.20, 1.70), 1.00, 0.050)
    candy(k, "right", "bundle", 0.2381, -0.1162, 0.1581, (0.15, 1.80), 1.00, 0.050)
    candy(k, "second-left", "bundle", 0.4735, 0.3581, 0.1255, (0.10, 1.00, 1.90), 0.90, 0.048)
    candy(k, "second-right", "bundle", 0.4735, 0.0419, 0.1255, (0.05, 0.95, 1.85), 0.90, 0.048)
    candy(k, "apex", "bundle", 0.6000, 0.2000, 0.0860, (0.15, 1.00, 1.85), 0.85, 0.046)
    patch(k, "dent", "bundle", "shade", ZINC, 0.2381, -0.1162, 0.1600, [(4, 1.44, 0.16), (24, 1.42, 0.27), (44, 1.42, 0.27), (64, 1.44, 0.15)], half=0.006, near=dict(e=0.016, p=0.016))
    pipe(k, "tee", "bundle", "cream", ZINC, (0, 0.4735, 0.3581), 0.1280, 0.050, 2.970, 3.300, liner="shade")
    pipe(k, "tee-branch", "bundle", "cream", ZINC, (3.170, 0, 0.3581), 0.0920, 0.046, 0.560, 0.6885, up=True, liner="shade")
    k.bead("tee-branch-floor", "bundle", "shade", ZINC, (3.170, 0.610, 0.3581), (0.050, 0.009, 0.050), near=dict(e=-0.01, f=-0.01))
    pipe(k, "sleeve-a", "bundle", "cream", ZINC, (0, 0.2381, 0.2000), 0.1620, 0.054, 2.950, 3.054, liner="shade")
    pipe(k, "sleeve-b", "bundle", "cream", ZINC, (0, 0.2381, 0.5162), 0.1620, 0.054, -0.054, 0.060, liner="shade")
    hug = [(0.2381, -0.1162, 0.164, d) for d in (-90, -60, -30, 0, 40.5)] + [(0.4735, 0.0419, 0.1314, d) for d in (40.5, 62)] + [(0.6000, 0.2, 0.0920, d) for d in (62, 90, 118)] + [(0.4735, 0.3581, 0.1314, d) for d in (118, 139.5)] + [(0.2381, 0.5162, 0.164, d) for d in (139.5, 180, 210, 240, 270)] + [(0.2381, -0.1162, 0.164, 270)]
    strap(k, "strap-a", 0.9, "grass", hug, 0.010, 0.050)
    strap(k, "strap-b", 2.1, "grass", hug, 0.010, 0.050)
    pipe(k, "run-duct", "run", "sky", ZINC, (0, 0.1660, -0.4639), 0.0860, 0.046, 0.0, 3.0, liner="shade")
    candy(k, "run", "run", 0.1660, -0.4639, 0.0860, (0.90, 1.55), 0.65, 0.046)
    k.bead("run-end", "run", "shade", ZINC, (0.050, 0.1660, -0.4639), (0.012, 0.046, 0.046), near=dict(e=-0.02, p=-0.02))
    k.bend("bend", "run", "cream", ZINC, [(0.060, 0.1660, -0.4639, 0.0870), (-0.013, 0.1660, -0.4639, 0.0880), (-0.0650, 0.1720, -0.4639, 0.0900), (-0.1150, 0.1980, -0.4639, 0.0900), (-0.1500, 0.2400, -0.4639, 0.0900), (-0.1660, 0.2880, -0.4639, 0.0900), (-0.1680, 0.3200, -0.4639, 0.0900)])
    pipe(k, "bend-collar", "run", "cream", ZINC, (-0.1680, 0, -0.4639), 0.0910, 0.046, 0.305, 0.3735, up=True, liner="shade")
    k.bead("bend-floor", "run", "shade", ZINC, (-0.1680, 0.326, -0.4639), (0.049, 0.009, 0.049), near=dict(e=-0.01, f=-0.01))
    patch(k, "tape-run", "run", "cherry", TAPE, 0.1660, -0.4639, 0.0885, [(-34, 2.860, 0.036), (-8, 2.880, 0.066), (190, 2.874, 0.066), (206, 2.884, 0.036)], near=dict(e=0.018, p=0.018))
    for tag, x in (("a", 0.6), ("b", 2.4)):
        hoop(k, "hanger-%s-ring" % tag, "run", "ink", ZINC, (x, 0.1660, -0.4639), 0.0870, 0.012, 0.026, near=dict(e=0.03, p=0.03))
        k.bar("hanger-%s-rod" % tag, "run", "ink", ZINC, (x, 0.255, -0.4639), (x, 0.398, -0.4639), 0.018)
    for tag, x, rim in (("a", 1.2, 1.140), ("b", 1.8, 1.860)):
        k.box("truck-mast-" + tag, "truck", "cherry", PAINT, x, 0.500, 0.83, 0.050, 0.500, 0.046)
        k.box("fork-tine-" + tag, "fork", "sunflower", PAINT, x, 0.056, 0.26, 0.064, 0.024, 0.500)
        k.box("truck-leg-" + tag, "truck", "cherry", PAINT, x, 0.017, 0.28, 0.050, 0.017, 0.520)
        disc(k, "truck-wheel-" + tag, "truck", "ink", PAINT, [(rim - 0.034, 0.066), (rim - 0.020, 0.082), (rim + 0.020, 0.082), (rim + 0.034, 0.066)], 0.082, 0.882)
    k.box("truck-tie-top", "truck", "cherry", PAINT, 1.5, 0.950, 0.83, 0.262, 0.050, 0.044)
    k.box("truck-winch", "truck", "cream", PAINT, 1.5, 0.885, 0.900, 0.120, 0.100, 0.070)
    k.box("fork-plate", "fork", "sunflower", PAINT, 1.5, 0.130, 0.770, 0.360, 0.100, 0.034)
    frame(k, "frame-a", 0.021, 0.021, 0.682, 3.151, 0.062, 0.062, 0.055)
    frame(k, "frame-b", 0.061, 0.021, 2.278, -0.191, 0.062, 0.062, 0.055)
    return (
        text("The pictogram: six fat blue rings in a triangle under two green straps, one candy pipe with a swan neck in front, a red truck behind.", "Das Piktogramm: sechs dicke blaue Ringe im Dreieck unter zwei grünen Bändern, davor ein Zuckerrohr mit Schwanenhals, dahinter ein roter Stapler."),
        text("Pipe walls 46 to 54 mm, stripes 92 to 100 mm with two or three turns per pipe, straps 100 mm wide, the small pipes 172 mm instead of 161 mm thick, frame planks 124 mm; pen 0.05.", "Rohrwände 46 bis 54 mm, Streifen 92 bis 100 mm mit zwei oder drei Windungen je Rohr, Bänder 100 mm breit, die kleinen Rohre 172 mm statt 161 mm dick, Rahmenbohlen 124 mm; Stift 0,05."),
        text("All pipes stay open tubes. Two traces of use stay, both swollen: the cocoa dent and the cherry tape at the mouth of the lone pipe.", "Alle Rohre bleiben offene Röhren. Zwei Gebrauchsspuren bleiben, beide geschwollen: die kakaobraune Beule und das kirschrote Klebeband am Maul des einzelnen Rohrs."),
        text("Knocked-in mouth, white rust, tape of the pyramid, cherry rod ends, wedges of the lone pipe, lower tie of the truck.", "Eingeschlagenes Maul, Weißrost, Klebeband der Pyramide, kirschrote Stangenenden, Keile des einzelnen Rohrs, untere Traverse des Staplers."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, x in (("a", 0.5), ("b", 2.5)):
        k.box("bearer-" + tag, "bearer-" + tag, "shade", WOOD, x, 0.050, 0.05, 0.080, 0.050, 0.725)
    pipe(k, "duct-left", "bundle", "sky", ZINC, (0, 0.2850, 0.4690), 0.2050, 0.105, 0.0, 3.0)
    pipe(k, "duct-right", "bundle", "sky", ZINC, (0, 0.2850, -0.0690), 0.2050, 0.105, 0.0, 3.0)
    pipe(k, "duct-top", "bundle", "sky", ZINC, (0, 0.4960, 0.2000), 0.1900, 0.095, 0.0, 3.0)
    for name, y, z, reach in (("left", 0.2850, 0.4690, 0.104), ("right", 0.2850, -0.0690, 0.104), ("top", 0.4960, 0.2000, 0.099)):
        k.egg("bore-" + name, "bundle", "shade", ZINC, "x", [(0.020, y, reach, reach), (2.980, y, reach, reach)], cz=z, near=dict(e=-0.05, f=1.3, p=-0.05))
    k.egg("tee", "bundle", "cream", ZINC, "x", [(2.940, 0.490, 0.120, 0.120), (2.970, 0.490, 0.135, 0.135), (3.270, 0.490, 0.135, 0.135), (3.300, 0.490, 0.115, 0.115)], cz=0.340)
    k.egg("tee-branch", "bundle", "cream", ZINC, "y", [(0.560, 3.150, 0.100, 0.100), (0.670, 3.150, 0.100, 0.100), (0.6885, 3.150, 0.085, 0.085)], cz=0.340)
    k.bead("tee-mouth", "bundle", "shade", ZINC, (3.294, 0.490, 0.340), (0.010, 0.062, 0.062))
    hug = [(0.2850, -0.0690, 0.214, d) for d in (-90, -60, -30, 0, 30, 49)] + [(0.4960, 0.2000, 0.199, d) for d in (54, 72, 90, 108, 126)] + [(0.2850, 0.4690, 0.214, d) for d in (131, 150, 180, 210, 240, 270)] + [(0.2850, -0.0690, 0.214, 270)]
    strap(k, "strap", 1.5, "grass", hug, 0.012, 0.085)
    pipe(k, "run-duct", "run", "sky", ZINC, (0, 0.1800, -0.4640), 0.0980, 0.096, 0.0, 3.0)
    k.bend("bend", "run", "cream", ZINC, [(0.120, 0.180, -0.464, 0.100), (-0.020, 0.180, -0.464, 0.104), (-0.100, 0.205, -0.464, 0.104), (-0.148, 0.262, -0.464, 0.104), (-0.155, 0.340, -0.464, 0.104), (-0.155, 0.3735, -0.464, 0.092)])
    k.layers["bend"] = dict(e=0.01, p=0.03)
    patch(k, "tape-run", "run", "cherry", TAPE, 0.180, -0.464, 0.100, [(-90, 2.780, 0.110), (0, 2.790, 0.110), (180, 2.780, 0.110), (270, 2.780, 0.110)], half=0.006, near=dict(e=0.018, p=0.018))
    for tag, x in (("a", 0.6), ("b", 2.4)):
        k.bar("hanger-" + tag, "run", "ink", ZINC, (x, 0.250, -0.464), (x, 0.383, -0.464), 0.034)
    for tag, x in (("a", 1.2), ("b", 1.8)):
        k.box("truck-mast-" + tag, "truck", "cherry", PAINT, x, 0.500, 0.87, 0.075, 0.500, 0.080)
        k.box("fork-tine-" + tag, "fork", "sunflower", PAINT, x, 0.060, 0.26, 0.080, 0.028, 0.500)
    k.box("truck-tie-top", "truck", "cherry", PAINT, 1.5, 0.915, 0.87, 0.240, 0.082, 0.080)
    k.box("fork-plate", "fork", "sunflower", PAINT, 1.5, 0.140, 0.775, 0.360, 0.105, 0.045)
    frame(k, "frame-a", 0.0375, 0.0375, 0.715, 3.118, 0.095, 0.090, 0.080)
    frame(k, "frame-b", 0.1125, 0.0375, 2.245, -0.158, 0.095, 0.090, 0.080)
    return (
        text("Confetti: three fat blue sausages in a triangle under one green strap, a cream tee knob, one small sausage with a cream swan neck, a red portal.", "Konfetti: drei dicke blaue Würste im Dreieck unter einem grünen Band, ein cremeweißer T-Knauf, eine kleine Wurst mit cremeweißem Schwanenhals, ein rotes Portal."),
        text("Three pipes 380 to 410 mm thick stand for six, the lone pipe is 196 mm thick instead of 161 mm, the strap 170 mm wide, truck and frame bars 150 to 190 mm; pen 0.04, the thinnest that prints.", "Drei 380 bis 410 mm dicke Rohre stehen für sechs, das einzelne Rohr ist 196 mm statt 161 mm dick, das Band 170 mm breit, Stäbe von Stapler und Rahmen 150 bis 190 mm; Stift 0,04, der dünnste druckbare."),
        text("The bores are cocoa mouths. One trace of use stays: the cherry tape at the end of the lone pipe, a full ring here. The hangers are ink pegs that still reach the frame heads.", "Die Bohrungen sind kakaobraune Mäuler. Eine Gebrauchsspur bleibt: das kirschrote Klebeband am Ende des einzelnen Rohrs, hier ein voller Ring. Die Hänger sind Tintenstifte, die weiterhin bis zu den Rahmenköpfen reichen."),
        text("Seam stripes, dent, sleeves, wedges, clamps, wheels, ground legs and winch.", "Falzstreifen, Beule, Muffen, Keile, Schellen, Räder, Radarme und Winde."),
    )


def build(scale):
    k = Yard(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for id, views in k.layers.items():
        k.near[id].update(views)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")
    print(scale, len(k.solids), {VIEWS[v]: len(g) for v, g in k.geometry.items()}, k.data["real"][str(scale)]["box3d"])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
