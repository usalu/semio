"""🍄 Goofy used stainless flue sections: every number placed by hand. Pallet and yokes in rest-pose metres (ahead, up, left), every flue part in the frame of its own bone (along, normal, lateral), since the elements turn upright when they are stacked.

Usage: python3 used-stainless-flue-sections.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-stainless-flue-sections.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import cross, quaternion
from c_kit import X, Y, Z, n
from objects_board import Board, text

SLUG = "🧱️components/used-stainless-flue-sections"
SHELL, LINER, TINT, BAND, WOOD, ROD, LABEL = "stainless-shell", "stainless-liner", "heat-tint", "stainless-band", "softwood", "galvanised-rod", "label-residue"
AXES = {"u": (X, Y, Z), "v": (Y, Z, X), "branch": (Y, Z, X)}
PIPES = ("pipe-1", "pipe-2", "pipe-3", "pipe-4", "pipe-5")
SINK = {"pipe-1": -0.585, "pipe-2": -0.355, "pipe-3": -0.585, "pipe-4": -0.355, "pipe-5": -0.125, "tee": -0.295}


class Yard(Board):
    """🏗️ The board with parts that some views do not show: a bore is drawn only where the eye looks into it."""

    def finish(self):
        for view, axis, sign in (("e", 2, -1), ("f", 0, 1), ("p", 1, 1)):
            seen = [id for id in self.centre if (view, id) in self.flat]
            self.paint(view, *sorted(seen, key=lambda id: sign * self.centre[id][axis] + self.near[id].get(view, 0.0)))


def turn(xs, ys):
    return quaternion([xs, ys, cross(xs, ys)])


FOOT = {"u": (0.0, 0.0, 0.0), "v": (0.0, 0.0, 0.0), "branch": (0.25, 0.0, 0.0)}


def discs(axis, rows):
    """🥞 Round sections across an axis of the bone: rows of (along the axis, radius)."""
    d, xs, ys = AXES[axis]
    c = FOOT[axis]
    return [{"at": [n(c[i] + a * d[i]) for i in range(3)], "rx": n(r), "ry": n(r), "rotation": turn(xs, ys)} for a, r in rows]


def around(axis, a, radius, deg, half, along, exponent=6):
    """🧭 One section on a circle about an axis of the bone: `half` across the skin, `along` the axis; 0 degrees faces the elevation."""
    d, c, t = AXES[axis][0], FOOT[axis], math.radians(deg)
    out = (0.0, math.sin(t), -math.cos(t)) if axis == "u" else (math.sin(t), 0.0, -math.cos(t))
    return {"at": [n(c[i] + a * d[i] + radius * out[i]) for i in range(3)], "rx": n(half), "ry": n(along), "exponent": exponent, "rotation": turn(out, d)}


def ring(axis, a, radius, half, along, exponent=6):
    return [around(axis, a, radius, deg, half, along, exponent) for deg in range(-90, 271, 15)]


def seat(k, id, bone, axis, a, near):
    d, c = AXES[axis][0], FOOT[axis]
    k.centre[id] = k.world(bone, [c[i] + a * d[i] for i in range(3)])
    k.near[id] = near or {}


def loft(k, id, bone, sw, mat, sections):
    k.solid(id, "loft", bone, sw, mat, "body", {"sections": sections, "capStart": True, "capEnd": True})


def show(k, views, id, bone, sw, sections):
    for view in views:
        k._flat(view, {"id": id, "bone": bone, "kind": "loft", "sections": sections}, sw, "body")


def stack(k, id, bone, sw, mat, axis, rows, near=None):
    """🥞 A filled round body along an axis of its bone."""
    sections = discs(axis, rows)
    loft(k, id, bone, sw, mat, sections)
    show(k, "efp", id, bone, sw, sections)
    seat(k, id, bone, axis, (rows[0][0] + rows[-1][0]) / 2, near)


def rod(k, id, bone, sw, mat, axis, a0, a1, radius, near=None):
    """🥖 A filled drum below 1:50: laid around its axis in steps of 15 degrees, since the twelve facets of a stack of discs would print as ink lines; the pinhole left on the axis reads as its mouth."""
    m = (a0 + a1) / 2
    loft(k, id, bone, sw, mat, ring(axis, m, radius / 2 + 0.005, radius / 2 - 0.005, (a1 - a0) / 2, 14))
    show(k, "efp", id, bone, sw, discs(axis, [(a0, radius - 0.004), (a0 + 0.006, radius), (a1 - 0.006, radius), (a1, radius - 0.004)]))
    seat(k, id, bone, axis, m, near)


def tube(k, id, bone, sw, mat, axis, a0, a1, radius, wall, near=None, belly=0.0):
    """🕳️ An open pipe with soft lips: hollow in space, its full flank in the drawing; `belly` swells the middle at 1:50."""
    lip, soft, m = radius - 0.004, 0.006, (a0 + a1) / 2
    flank = [(a0, lip), (a0 + soft, radius), *([(m, radius + belly)] if belly else []), (a1 - soft, radius), (a1, lip)]
    if k.scale == "50":
        k.solid(id, "revolve", bone, sw, mat, "body", {"profile": [[n(a), n(r)] for a, r in (*flank, (a1, radius - wall), (a0, radius - wall), flank[0])], "axis": list(AXES[axis][0]), "origin": list(FOOT[axis])})
    else:
        loft(k, id, bone, sw, mat, ring(axis, m, radius - wall / 2, wall / 2, (a1 - a0) / 2, 14))
    show(k, "efp", id, bone, sw, discs(axis, flank))
    seat(k, id, bone, axis, m, {**({"f": (a1 - a0) / 2} if axis == "u" else {"p": (a1 - a0) / 2}), **(near or {})})


def soot(k, id, bone, axis, a0, a1, radius, floor):
    """🖤 The sooted skin of a bore with a dark floor deep inside; body only."""
    if k.scale == "50":
        r, q, f = radius, radius - 0.004, floor
        k.solid(id, "revolve", bone, "shade", LINER, "body", {"profile": [[n(a), n(b)] for a, b in ((a0, r), (a1, r), (a1, q), (f + 0.008, q), (f + 0.008, 0), (f - 0.008, 0), (f - 0.008, q), (a0, q), (a0, r))], "axis": list(AXES[axis][0]), "origin": list(FOOT[axis])})
    else:
        loft(k, id, bone, "shade", LINER, ring(axis, (a0 + a1) / 2, radius - 0.003, 0.004, (a1 - a0) / 2))
        loft(k, id + "-floor", bone, "shade", LINER, discs(axis, [(floor - 0.01, radius - 0.002), (floor + 0.01, radius - 0.002)]))


def bore(k, id, bone, axis, a, radius, near, sw="shade"):
    """🌑 The dark mouth in the views that look into it, lying or upright; drawing only."""
    show(k, near, id, bone, sw, discs(axis, [(a - 0.004, radius), (a, radius)]))
    seat(k, id, bone, axis, a, near)


def hoop(k, id, bone, sw, mat, axis, a, radius, half, along, near=None):
    """🍩 A fat closed ring about an axis of its bone."""
    k._both(id, bone, sw, mat, "body", ring(axis, a, radius, half, along), (0, 0, 0), None)
    seat(k, id, bone, axis, a, near)


def ghost(k, id, bone, radius, rows, half):
    """🏷️ A label ghost hugging the flank towards the elevation: rows of (degrees, along, half width)."""
    sections = [around("u", a, radius, deg, half, w) for deg, a, w in rows]
    loft(k, id, bone, "cream", LABEL, sections)
    show(k, "e", id, bone, "cream", sections)
    k.centre[id] = k.world(bone, (rows[0][1], 0, 0))
    k.near[id] = dict(e=0.02)


def knee(k, id, bone, radius, leg, steps):
    """🦵 The swollen elbow of the bend: a straight leg, then 45 degrees about a centre 0.21 m beside it."""
    sections = [{"at": [leg, 0, 0], "rx": radius, "ry": radius, "rotation": turn(Y, Z)}]
    for deg in steps:
        t = math.radians(deg)
        sections.append({"at": [n(0.08 + 0.21 * math.sin(t)), n(0.21 - 0.21 * math.cos(t)), 0], "rx": radius, "ry": radius, "rotation": turn((-math.sin(t), math.cos(t), 0.0), Z)})
    k._both(id, bone, "sky", SHELL, "body", sections, k.world(bone, (0.10, 0.02, 0)), None)


def plank(k, id, bone, sw, x, half, rows, near=None):
    """🪵 A yoke timber across the pallet: rows of (left, underside, top), so the round notches are cut by hand."""
    sections = [{"at": k.point(bone, (x, (low + high) / 2, z)), "rx": n(half), "ry": n((high - low) / 2), "exponent": 7, "rotation": k.rotation(bone, X, Y)} for z, low, high in rows]
    k._both(id, bone, sw, WOOD, "body", sections, (x, (rows[0][1] + rows[0][2]) / 2, -0.15), dict(e=0.5, **(near or {})))


def slab(k, id, bone, sw, mat, u, v, w, near=None):
    """🧼 A soap bar in the frame of its bone: (low, high) along, normal and lateral."""
    cu, cw, ru, rw = (u[0] + u[1]) / 2, (w[0] + w[1]) / 2, (u[1] - u[0]) / 2, (w[1] - w[0]) / 2
    h = v[1] - v[0]
    sections = [{"at": [n(cu), n(v[0] + h * t), n(cw)], "rx": n(rw * s), "ry": n(ru * s), "exponent": 7, "rotation": turn(Z, X)} for t, s in ((0, 0.97), (0.16, 1), (0.84, 1), (1, 0.97))]
    k._both(id, bone, sw, mat, "body", sections, k.world(bone, (cu, (v[0] + v[1]) / 2, cw)), near)


def bracket(k, id, side, w, half, rows):
    """📐 A triangular arm of the console: rows of (normal, along from, along to)."""
    sections = [{"at": [n((a + b) / 2), n(v), n(side * w)], "rx": n(half), "ry": n((b - a) / 2), "exponent": 6, "rotation": turn(Z, X)} for v, a, b in rows]
    k._both(id, "console", "cream", SHELL, "body", sections, k.world("console", (-0.05, -0.12, side * w)), None)


def character(k):
    k.pen = 0.08
    for i, z in enumerate((-0.45, -0.30, -0.15, 0.0, 0.15, 0.30, 0.45)):
        k.box("deck-%d" % (i + 1), "pallet", "sunflower", WOOD, 0.6, 0.132, z, 0.600, 0.012, 0.050)
    for i, x in enumerate((0.0725, 0.600, 1.1275)):
        k.box("cross-%d" % (i + 1), "pallet", "sunflower", WOOD, x, 0.110, 0.0, 0.0725, 0.012, 0.498)
        for j, z in enumerate((-0.45, 0.0, 0.45)):
            k.box("block-%d-%d" % (i + 1, j + 1), "pallet", "shade", WOOD, x, 0.061, z, 0.0700, 0.040, 0.048)
    for j, z in enumerate((-0.45, 0.0, 0.45)):
        k.box("skid-%d" % (j + 1), "pallet", "sunflower", WOOD, 0.6, 0.012, z, 0.600, 0.012, 0.050)
    low = [(-0.500, 0.144, 0.240), (-0.478, 0.144, 0.242), (-0.455, 0.144, 0.216), (-0.425, 0.144, 0.198), (-0.385, 0.144, 0.189), (-0.345, 0.144, 0.198), (-0.315, 0.144, 0.216), (-0.292, 0.144, 0.242), (-0.248, 0.144, 0.242), (-0.225, 0.144, 0.216), (-0.195, 0.144, 0.198), (-0.155, 0.144, 0.189), (-0.115, 0.144, 0.198), (-0.085, 0.144, 0.216), (-0.062, 0.144, 0.242), (-0.018, 0.144, 0.242), (0.005, 0.144, 0.216), (0.035, 0.144, 0.198), (0.075, 0.144, 0.189), (0.115, 0.144, 0.198), (0.145, 0.144, 0.216), (0.168, 0.144, 0.242), (0.200, 0.144, 0.240)]
    top = [(-0.500, 0.358, 0.490), (-0.474, 0.358, 0.494), (-0.455, 0.382, 0.476), (-0.425, 0.400, 0.458), (-0.385, 0.408, 0.450), (-0.345, 0.400, 0.458), (-0.315, 0.382, 0.476), (-0.296, 0.358, 0.494), (-0.244, 0.358, 0.494), (-0.225, 0.382, 0.476), (-0.195, 0.400, 0.458), (-0.155, 0.408, 0.450), (-0.115, 0.400, 0.458), (-0.085, 0.382, 0.476), (-0.066, 0.358, 0.494), (-0.014, 0.358, 0.494), (0.005, 0.382, 0.476), (0.035, 0.400, 0.458), (0.075, 0.408, 0.450), (0.115, 0.400, 0.458), (0.145, 0.382, 0.476), (0.164, 0.358, 0.494), (0.200, 0.358, 0.490)]
    for i, x in enumerate((0.28, 0.63, 0.98)):
        plank(k, "yoke-low-%d" % (i + 1), "frames", "shade", x, 0.034, low)
        plank(k, "yoke-top-%d" % (i + 1), "frames", "shade", x, 0.034, top)
        for j, z in enumerate((-0.27, -0.04)):
            k.bar("rod-%d-%d" % (i + 1, j + 1), "frames", "ink", ROD, (x, 0.150, z), (x, 0.505, z), 0.008)
    for id in PIPES:
        tube(k, id + "-spigot", id, "cream", LINER, "u", -0.060, 0.020, 0.0745, 0.016, dict(e=SINK[id], p=-0.01))
        tube(k, id + "-shell", id, "sky", SHELL, "u", 0.045, 0.860, 0.105, 0.028, belly=0.004)
        soot(k, id + "-soot", id, "u", 0.004, 0.936, 0.0785, 0.45)
        tube(k, id + "-tint-foot", id, "cherry", TINT, "u", 0.000, 0.062, 0.1075, 0.029, dict(e=0.004, p=0.004))
        tube(k, id + "-tint-top", id, "cherry", TINT, "u", 0.826, 0.940, 0.1085, 0.030, dict(e=0.004, p=0.004))
        hoop(k, id + "-band", id, "cream", BAND, "u", 0.912, 0.1080, 0.0075, 0.021, dict(e=0.008, p=0.008))
        slab(k, id + "-clasp", id, "ink", BAND, (0.886, 0.938), (0.108, 0.125), (-0.017, 0.017), dict(e=0.010))
        bore(k, id + "-bore", id, "u", 0.940, 0.0760, dict(f=0.02, p=0.006))
        k.own_rope(id + "-seam", id, "ink", SHELL, (0.10, 0.1060, 0.0), (0.79, 0.1060, 0.0), 0.0050, near=dict(e=-0.01, f=-0.6))
    ghost(k, "pipe-1-label", "pipe-1", 0.1085, [(-32, 0.440, 0.066), (-18, 0.430, 0.082), (0, 0.428, 0.080), (16, 0.436, 0.084), (30, 0.426, 0.060)], 0.003)
    ghost(k, "pipe-3-label", "pipe-3", 0.1085, [(-24, 0.644, 0.062), (-10, 0.652, 0.078), (8, 0.648, 0.074), (26, 0.660, 0.050)], 0.003)
    tube(k, "tee-spigot", "tee", "cream", LINER, "u", -0.060, 0.020, 0.0745, 0.016, dict(e=SINK["tee"], p=-0.01))
    tube(k, "tee-shell", "tee", "sky", SHELL, "u", 0.045, 0.420, 0.106, 0.028, belly=0.003)
    soot(k, "tee-soot", "tee", "u", 0.004, 0.496, 0.0785, 0.25)
    tube(k, "tee-tint-foot", "tee", "cherry", TINT, "u", 0.000, 0.062, 0.1075, 0.029, dict(e=0.004, p=0.004))
    tube(k, "tee-tint-top", "tee", "cherry", TINT, "u", 0.388, 0.500, 0.1085, 0.030, dict(e=0.004, p=0.004))
    hoop(k, "tee-band", "tee", "cream", BAND, "u", 0.472, 0.1080, 0.0075, 0.021, dict(e=0.008, p=0.008))
    slab(k, "tee-clasp", "tee", "ink", BAND, (0.446, 0.498), (0.108, 0.125), (-0.017, 0.017), dict(e=0.010))
    bore(k, "tee-bore", "tee", "u", 0.500, 0.0760, dict(f=0.02, p=0.006))
    tube(k, "branch-shell", "tee", "sky", SHELL, "branch", 0.080, 0.165, 0.106, 0.028, dict(e=0.002, f=0.002))
    tube(k, "branch-tint", "tee", "cherry", TINT, "branch", 0.150, 0.250, 0.1085, 0.030, dict(e=0.004, f=0.004))
    tube(k, "branch-spigot", "tee", "cream", LINER, "branch", 0.235, 0.295, 0.0760, 0.016, dict(e=SINK["tee"], f=0.003))
    hoop(k, "branch-band", "tee", "cream", BAND, "branch", 0.250, 0.1070, 0.0070, 0.020, dict(e=0.008, f=0.008, p=0.01))
    slab(k, "branch-clasp", "tee", "ink", BAND, (0.358, 0.374), (0.224, 0.276), (-0.017, 0.017), dict(e=0.010, f=0.010, p=0.01))
    soot(k, "branch-soot", "tee", "branch", 0.100, 0.292, 0.0610, 0.150)
    bore(k, "branch-bore", "tee", "branch", 0.295, 0.0600, dict(p=0.03))
    knee(k, "bend-knee", "bend", 0.1075, 0.045, (0, 9, 18, 27, 36, 45))
    stack(k, "bend-tint", "bend", "cherry", TINT, "u", [(0.000, 0.105), (0.007, 0.1100), (0.055, 0.1100), (0.062, 0.106)], dict(e=0.004, f=0.004, p=-0.02))
    tube(k, "bend-out-shell", "bend-out", "sky", SHELL, "u", 0.000, 0.080, 0.1075, 0.029, dict(e=0.002, f=0.002, p=0.02))
    tube(k, "bend-out-spigot", "bend-out", "cream", LINER, "u", 0.065, 0.140, 0.0760, 0.016, dict(e=0.003, f=0.003, p=0.02))
    soot(k, "bend-out-soot", "bend-out", "u", 0.020, 0.137, 0.0610, 0.040)
    bore(k, "bend-out-bore", "bend-out", "u", 0.140, 0.0600, dict(p=0.05))
    tube(k, "cap-spigot", "cap", "cream", LINER, "u", -0.060, 0.020, 0.0745, 0.016, dict(f=0.0))
    stack(k, "cap-collar", "cap", "sky", SHELL, "u", [(0.000, 0.103), (0.006, 0.107), (0.080, 0.107), (0.084, 0.104)], dict(e=0.004, f=0.004))
    stack(k, "cap-tint", "cap", "cherry", TINT, "u", [(0.076, 0.105), (0.082, 0.109), (0.142, 0.109), (0.148, 0.106)], dict(e=0.008, f=0.008))
    k.solid("cap-cone", "revolve", "cap", "cream", SHELL, "body", {"profile": [[0.144, 0.107], [0.200, 0.082], [0.200, 0.066], [0.144, 0.066], [0.144, 0.107]], "axis": [1, 0, 0], "origin": [0, 0, 0]})
    show(k, "efp", "cap-cone", "cap", "cream", discs("u", [(0.144, 0.107), (0.200, 0.082)]))
    seat(k, "cap-cone", "cap", "u", 0.172, dict(e=0.010, f=0.010))
    loft(k, "cap-soot", "cap", "shade", LINER, discs("u", [(0.150, 0.067), (0.170, 0.067)]))
    for i, (v, w) in enumerate(((1.0, 0.0), (-0.5, -0.866), (-0.5, 0.866))):
        k.own_rope("cap-strap-%d" % (i + 1), "cap", "ink", BAND, (0.180, 0.090 * v, 0.090 * w), (0.272, 0.122 * v, 0.122 * w), 0.0095, near=dict(e=0.012, f=0.012))
    k.solid("hood-brim", "revolve", "cap", "sky", SHELL, "body", {"profile": [[0.256, 0.144], [0.266, 0.150], [0.298, 0.138], [0.290, 0.116], [0.256, 0.128], [0.256, 0.144]], "axis": [1, 0, 0], "origin": [0, 0, 0]})
    show(k, "efp", "hood-brim", "cap", "sky", discs("u", [(0.256, 0.144), (0.266, 0.150), (0.298, 0.138)]))
    seat(k, "hood-brim", "cap", "u", 0.277, dict(e=0.02, f=0.13))
    stack(k, "hood-tint", "cap", "cherry", TINT, "u", [(0.290, 0.143), (0.304, 0.132), (0.316, 0.114)], dict(e=0.024, f=0.134))
    stack(k, "hood-crown", "cap", "sky", SHELL, "u", [(0.312, 0.112), (0.322, 0.094), (0.332, 0.064), (0.338, 0.034), (0.340, 0.012)], dict(e=0.028, f=0.138))
    slab(k, "console-plate", "console", "cream", SHELL, (-0.155, 0.130), (-0.026, 0.000), (-0.130, 0.130))
    for tag, side in (("right", -1), ("left", 1)):
        bracket(k, "console-arm-" + tag, side, 0.116, 0.014, [(-0.300, -0.155, -0.122), (-0.285, -0.155, -0.106), (-0.150, -0.155, 0.020), (-0.030, -0.155, 0.126), (-0.012, -0.155, 0.130)])
    tube(k, "console-stub", "console", "sky", SHELL, "v", -0.004, 0.056, 0.1050, 0.027)
    hoop(k, "console-band", "console", "cream", BAND, "v", 0.056, 0.1060, 0.0070, 0.019, dict(e=0.004, p=0.004))
    loft(k, "console-soot", "console", "shade", LINER, discs("v", [(-0.004, 0.079), (0.010, 0.079)]))
    k.own_rope("console-drain", "console", "ink", SHELL, (0.0, -0.028, 0.0), (0.0, -0.062, 0.0), 0.0130)
    for tag in ("clamp-1", "clamp-2"):
        hoop(k, tag + "-ring", tag, "cream", BAND, "v", 0.020, 0.1180, 0.0085, 0.020, dict(e=0.55, f=0.02))
        slab(k, tag + "-plate", tag, "cream", BAND, (-0.160, -0.138), (0.000, 0.040), (-0.100, 0.100))
        for side, w in (("right", -0.06), ("left", 0.06)):
            k.own_rope("%s-bar-%s" % (tag, side), tag, "ink", BAND, (-0.136, 0.020, w), (-0.102, 0.020, w), 0.0100)
    return (
        text("The character: six fat sky-blue pipes with scorched cherry cuffs, cream belts and cocoa throats lie in two rows in notched cocoa yokes; the tee sticks its short neck up, and in a row beside them sit the console, the crooked bend and a big blue mushroom, the rain cap. Upright they stack to a tall striped candy pole under the mushroom.", "Die Figur: sechs dicke himmelblaue Rohre mit angesengten kirschroten Manschetten, cremeweißen Gürteln und kakaobraunen Schlünden liegen in zwei Reihen in ausgeklinkten kakaobraunen Jochen; das T-Stück reckt seinen kurzen Hals, daneben sitzen in einer Reihe die Konsole, der krumme Bogen und ein großer blauer Pilz, die Regenhaube. Aufgestellt stapeln sie sich zu einer hohen gestreiften Zuckerstange unter dem Pilz."),
        text("Pipe walls 28 to 30 mm instead of 29.5 mm of layered sheet and wool, bellies 4 mm proud, belts 42 mm wide instead of 30 mm, clasps 52 mm, cap straps and clamp bars as hoses of 19 to 20 mm, the flat hood cone puffed up to a dome, console sheets 26 to 28 mm instead of 3 mm. Thin pen of 0.08 (0.2 mm contour) so that cuffs and belts keep their colour.", "Rohrwände 28 bis 30 mm statt 29,5 mm aus Blech und Wolle, Bäuche 4 mm dicker, Gürtel 42 mm breit statt 30 mm, Verschlüsse 52 mm, Haubenstege und Halterstäbe als Schläuche von 19 bis 20 mm, der flache Haubenkegel zur Kuppel aufgeblasen, Konsolenbleche 26 bis 28 mm statt 3 mm. Dünner Stift von 0,08 (Kontur 0,2 mm), damit Manschetten und Gürtel ihre Farbe behalten."),
        text("Every pipe is an open tube with a sooted cocoa skin and a dark floor deep inside. Traces of use: the cherry scorch at both ends of every pipe, on the branch and as a ring on the hood, the soot in the bores, the two cream label ghosts.", "Jedes Rohr ist eine offene Röhre mit verrußter kakaobrauner Innenhaut und einem dunklen Grund tief innen. Gebrauchsspuren: die kirschrote Anlassfarbe an beiden Enden jedes Rohrs, am Abzweig und als Ring auf der Haube, der Ruß in den Bohrungen, die zwei cremeweißen Etikettenschatten."),
        text("Insulation layer, end rings, nuts of the rods, rivets, wall flanges of the console, the bore of the bend behind its spigot.", "Dämmschicht, Endringe, Muttern der Stangen, Nieten, Wandflansche der Konsole, die Bohrung des Bogens hinter dem Einsteckende."),
    )


def toy(k):
    k.pen = 0.06
    for i, z in enumerate((-0.42, -0.21, 0.0, 0.21, 0.42)):
        k.box("deck-%d" % (i + 1), "pallet", "sunflower", WOOD, 0.6, 0.128, z, 0.600, 0.016, 0.080)
    for i, x in enumerate((0.080, 0.600, 1.120)):
        k.box("cross-%d" % (i + 1), "pallet", "sunflower", WOOD, x, 0.099, 0.0, 0.080, 0.016, 0.495)
        for j, z in enumerate((-0.44, 0.0, 0.44)):
            k.box("block-%d-%d" % (i + 1, j + 1), "pallet", "shade", WOOD, x, 0.058, z, 0.078, 0.030, 0.058)
    for j, z in enumerate((-0.44, 0.0, 0.44)):
        k.box("skid-%d" % (j + 1), "pallet", "sunflower", WOOD, 0.6, 0.016, z, 0.600, 0.016, 0.060)
    low = [(-0.500, 0.144, 0.240), (-0.476, 0.144, 0.242), (-0.440, 0.144, 0.204), (-0.385, 0.144, 0.189), (-0.330, 0.144, 0.204), (-0.294, 0.144, 0.242), (-0.246, 0.144, 0.242), (-0.210, 0.144, 0.204), (-0.155, 0.144, 0.189), (-0.100, 0.144, 0.204), (-0.064, 0.144, 0.242), (-0.016, 0.144, 0.242), (0.020, 0.144, 0.204), (0.075, 0.144, 0.189), (0.130, 0.144, 0.204), (0.166, 0.144, 0.242), (0.200, 0.144, 0.240)]
    top = [(-0.500, 0.356, 0.492), (-0.474, 0.356, 0.494), (-0.440, 0.394, 0.464), (-0.385, 0.409, 0.449), (-0.330, 0.394, 0.464), (-0.296, 0.356, 0.494), (-0.244, 0.356, 0.494), (-0.210, 0.394, 0.464), (-0.155, 0.409, 0.449), (-0.100, 0.394, 0.464), (-0.066, 0.356, 0.494), (-0.014, 0.356, 0.494), (0.020, 0.394, 0.464), (0.075, 0.409, 0.449), (0.130, 0.394, 0.464), (0.164, 0.356, 0.494), (0.200, 0.356, 0.492)]
    for i, x in enumerate((0.28, 0.63, 0.98)):
        plank(k, "yoke-low-%d" % (i + 1), "frames", "shade", x, 0.040, low)
        plank(k, "yoke-top-%d" % (i + 1), "frames", "shade", x, 0.040, top)
        for j, z in enumerate((-0.27, -0.04)):
            k.bar("rod-%d-%d" % (i + 1, j + 1), "frames", "ink", ROD, (x, 0.150, z), (x, 0.508, z), 0.011)
    for id in PIPES:
        tube(k, id + "-spigot", id, "cream", LINER, "u", -0.060, 0.020, 0.0760, 0.022, dict(e=SINK[id], p=-0.01))
        tube(k, id + "-shell", id, "sky", SHELL, "u", 0.050, 0.850, 0.1070, 0.036)
        soot(k, id + "-soot", id, "u", 0.006, 0.932, 0.0710, 0.45)
        tube(k, id + "-tint-foot", id, "cherry", TINT, "u", 0.000, 0.075, 0.1090, 0.038, dict(e=0.004, p=0.004))
        tube(k, id + "-tint-top", id, "cherry", TINT, "u", 0.780, 0.940, 0.1095, 0.038, dict(e=0.004, p=0.004))
        hoop(k, id + "-band", id, "cream", BAND, "u", 0.896, 0.1070, 0.0085, 0.028, dict(e=0.008, p=0.008))
        bore(k, id + "-bore", id, "u", 0.940, 0.0680, dict(f=0.02, p=0.006))
    ghost(k, "pipe-1-label", "pipe-1", 0.1095, [(-34, 0.430, 0.080), (-16, 0.420, 0.104), (4, 0.424, 0.098), (32, 0.416, 0.076)], 0.004)
    ghost(k, "pipe-3-label", "pipe-3", 0.1095, [(-26, 0.640, 0.078), (-8, 0.650, 0.096), (28, 0.654, 0.066)], 0.004)
    tube(k, "tee-spigot", "tee", "cream", LINER, "u", -0.060, 0.020, 0.0760, 0.022, dict(e=SINK["tee"], p=-0.01))
    tube(k, "tee-shell", "tee", "sky", SHELL, "u", 0.020, 0.410, 0.1070, 0.036)
    soot(k, "tee-soot", "tee", "u", 0.006, 0.492, 0.0710, 0.25)
    tube(k, "tee-tint-top", "tee", "cherry", TINT, "u", 0.372, 0.500, 0.1095, 0.038, dict(e=0.004, p=0.004))
    hoop(k, "tee-band", "tee", "cream", BAND, "u", 0.456, 0.1070, 0.0085, 0.028, dict(e=0.008, p=0.008))
    bore(k, "tee-bore", "tee", "u", 0.500, 0.0680, dict(f=0.02, p=0.006))
    tube(k, "branch-shell", "tee", "sky", SHELL, "branch", 0.080, 0.160, 0.1070, 0.036, dict(e=0.002, f=0.002))
    tube(k, "branch-tint", "tee", "cherry", TINT, "branch", 0.140, 0.244, 0.1095, 0.038, dict(e=0.004, f=0.004))
    tube(k, "branch-spigot", "tee", "cream", LINER, "branch", 0.225, 0.295, 0.0780, 0.022, dict(e=SINK["tee"], f=0.003))
    hoop(k, "branch-band", "tee", "cream", BAND, "branch", 0.236, 0.1060, 0.0085, 0.026, dict(e=0.008, f=0.008, p=0.01))
    soot(k, "branch-soot", "tee", "branch", 0.100, 0.290, 0.0570, 0.150)
    bore(k, "branch-bore", "tee", "branch", 0.295, 0.0550, dict(p=0.03))
    knee(k, "bend-knee", "bend", 0.1090, 0.055, (0, 15, 30, 45))
    rod(k, "bend-tint", "bend", "cherry", TINT, "u", 0.000, 0.076, 0.1115, dict(e=0.004, f=0.004, p=-0.02))
    tube(k, "bend-out-shell", "bend-out", "sky", SHELL, "u", -0.004, 0.078, 0.1090, 0.038, dict(e=0.002, f=0.002, p=0.02))
    tube(k, "bend-out-spigot", "bend-out", "cream", LINER, "u", 0.060, 0.140, 0.0780, 0.022, dict(e=0.003, f=0.003, p=0.02))
    soot(k, "bend-out-soot", "bend-out", "u", 0.030, 0.135, 0.0570, 0.050)
    bore(k, "bend-out-bore", "bend-out", "u", 0.140, 0.0550, dict(p=0.05))
    tube(k, "cap-spigot", "cap", "cream", LINER, "u", -0.060, 0.020, 0.0760, 0.022, dict(f=0.0))
    rod(k, "cap-collar", "cap", "sky", SHELL, "u", 0.000, 0.088, 0.1080, dict(e=0.004, f=0.004))
    rod(k, "cap-tint", "cap", "cherry", TINT, "u", 0.078, 0.154, 0.1110, dict(e=0.008, f=0.008))
    stack(k, "cap-cone", "cap", "cream", SHELL, "u", [(0.150, 0.104), (0.196, 0.080), (0.206, 0.074)], dict(e=0.010, f=0.010))
    for i, (v, w) in enumerate(((1.0, 0.0), (-0.5, -0.866), (-0.5, 0.866))):
        k.own_rope("cap-strap-%d" % (i + 1), "cap", "ink", BAND, (0.182, 0.088 * v, 0.088 * w), (0.266, 0.116 * v, 0.116 * w), 0.0125, near=dict(e=0.012, f=0.012))
    stack(k, "hood-brim", "cap", "sky", SHELL, "u", [(0.246, 0.142), (0.254, 0.150), (0.278, 0.148), (0.298, 0.134)], dict(e=0.02, f=0.13))
    stack(k, "hood-tint", "cap", "cherry", TINT, "u", [(0.284, 0.146), (0.300, 0.136), (0.314, 0.116)], dict(e=0.024, f=0.134))
    stack(k, "hood-crown", "cap", "sky", SHELL, "u", [(0.310, 0.108), (0.324, 0.084), (0.335, 0.048), (0.340, 0.014)], dict(e=0.028, f=0.138))
    slab(k, "console-plate", "console", "cream", SHELL, (-0.155, 0.130), (-0.032, 0.000), (-0.130, 0.130))
    for tag, side in (("right", -1), ("left", 1)):
        bracket(k, "console-arm-" + tag, side, 0.112, 0.018, [(-0.300, -0.155, -0.114), (-0.280, -0.155, -0.092), (-0.030, -0.155, 0.126), (-0.012, -0.155, 0.130)])
    tube(k, "console-stub", "console", "sky", SHELL, "v", -0.004, 0.050, 0.1060, 0.036)
    hoop(k, "console-band", "console", "cream", BAND, "v", 0.050, 0.1050, 0.0085, 0.025, dict(e=0.004, p=0.004))
    loft(k, "console-soot", "console", "shade", LINER, discs("v", [(-0.004, 0.072), (0.014, 0.072)]))
    for tag in ("clamp-1", "clamp-2"):
        hoop(k, tag + "-ring", tag, "cream", BAND, "v", 0.020, 0.1190, 0.0110, 0.020, dict(e=0.55, f=0.02))
        slab(k, tag + "-plate", tag, "cream", BAND, (-0.164, -0.126), (0.000, 0.040), (-0.100, 0.100))
    return (
        text("The toy: six chubby blue pipes with cherry cuffs and cream belts in two rows, the tee's neck above them, the console, the bend and the blue mushroom beside them.", "Das Spielzeug: sechs pummelige blaue Rohre mit kirschroten Manschetten und cremeweißen Gürteln in zwei Reihen, darüber der Hals des T-Stücks, daneben Konsole, Bogen und der blaue Pilz."),
        text("Pipe walls 36 to 38 mm, belts 56 mm wide, cherry cuffs 160 mm at the socket and 75 mm at the foot, cap straps 25 mm, console sheets 32 to 36 mm, yoke rods 22 mm instead of 12 mm thick, five deck boards of 160 mm for seven of 100 mm; pen 0.06.", "Rohrwände 36 bis 38 mm, Gürtel 56 mm breit, kirschrote Manschetten 160 mm an der Muffe und 75 mm am Fuß, Haubenstege 25 mm, Konsolenbleche 32 bis 36 mm, Jochstangen 22 mm statt 12 mm dick, fünf Deckbretter von 160 mm für sieben von 100 mm; Stift 0,06."),
        text("The pipes stay open tubes with a sooted skin. Scorched cuffs, soot and both label ghosts stay. The bars of the clamps merge into plate and ring, the foot scorch of the tee into its shell.", "Die Rohre bleiben offene Röhren mit verrußter Haut. Anlassfarben, Ruß und beide Etikettenschatten bleiben. Die Stäbe der Wandhalter gehen in Platte und Ring auf, die Fußverfärbung des T-Stücks in seinem Mantel."),
        text("Clasps, seams, condensate drain, open mouth of the cap under its hood.", "Verschlüsse, Nähte, Kondensatablauf, offenes Maul der Haube unter ihrem Dach."),
    )


def pictogram(k):
    k.pen = 0.045
    for i, z in enumerate((-0.35, 0.0, 0.35)):
        k.box("deck-%d" % (i + 1), "pallet", "sunflower", WOOD, 0.6, 0.120, z, 0.600, 0.024, 0.145)
    for i, x in enumerate((0.090, 0.600, 1.110)):
        k.box("cross-%d" % (i + 1), "pallet", "sunflower", WOOD, x, 0.080, 0.0, 0.090, 0.022, 0.485)
    for j, z in enumerate((-0.42, 0.0, 0.42)):
        k.box("runner-%d" % (j + 1), "pallet", "shade", WOOD, 0.6, 0.032, z, 0.590, 0.032, 0.072)
    low = [(-0.500, 0.144, 0.242), (-0.474, 0.144, 0.244), (-0.430, 0.144, 0.198), (-0.385, 0.144, 0.188), (-0.340, 0.144, 0.198), (-0.294, 0.144, 0.244), (-0.246, 0.144, 0.244), (-0.200, 0.144, 0.198), (-0.155, 0.144, 0.188), (-0.110, 0.144, 0.198), (-0.064, 0.144, 0.244), (-0.016, 0.144, 0.244), (0.030, 0.144, 0.198), (0.075, 0.144, 0.188), (0.120, 0.144, 0.198), (0.166, 0.144, 0.244), (0.200, 0.144, 0.242)]
    top = [(-0.500, 0.354, 0.494), (-0.470, 0.354, 0.496), (-0.430, 0.400, 0.458), (-0.385, 0.408, 0.450), (-0.340, 0.400, 0.458), (-0.300, 0.354, 0.496), (-0.240, 0.354, 0.496), (-0.200, 0.400, 0.458), (-0.155, 0.408, 0.450), (-0.110, 0.400, 0.458), (-0.070, 0.354, 0.496), (-0.010, 0.354, 0.496), (0.030, 0.400, 0.458), (0.075, 0.408, 0.450), (0.120, 0.400, 0.458), (0.160, 0.354, 0.496), (0.200, 0.354, 0.494)]
    for i, x in enumerate((0.28, 0.63, 0.98)):
        plank(k, "yoke-low-%d" % (i + 1), "frames", "shade", x, 0.050, low)
        plank(k, "yoke-top-%d" % (i + 1), "frames", "shade", x, 0.050, top)
        for j, z in enumerate((-0.27, -0.04)):
            k.bar("rod-%d-%d" % (i + 1, j + 1), "frames", "ink", ROD, (x, 0.150, z), (x, 0.512, z), 0.016)
    for id in PIPES:
        tube(k, id + "-spigot", id, "cream", LINER, "u", -0.060, 0.030, 0.0800, 0.034, dict(e=SINK[id], p=-0.01))
        tube(k, id + "-shell", id, "sky", SHELL, "u", 0.000, 0.800, 0.1080, 0.048)
        soot(k, id + "-soot", id, "u", 0.010, 0.928, 0.0610, 0.45)
        tube(k, id + "-tint-top", id, "cherry", TINT, "u", 0.700, 0.940, 0.1100, 0.050, dict(e=0.004, p=0.004))
        hoop(k, id + "-band", id, "cream", BAND, "u", 0.872, 0.1050, 0.0100, 0.036, dict(e=0.008, p=0.008))
        bore(k, id + "-bore", id, "u", 0.940, 0.0570, dict(f=0.02, p=0.006))
    ghost(k, "pipe-1-label", "pipe-1", 0.1100, [(-34, 0.420, 0.100), (-12, 0.412, 0.130), (12, 0.414, 0.128), (34, 0.408, 0.096)], 0.005)
    tube(k, "tee-spigot", "tee", "cream", LINER, "u", -0.060, 0.030, 0.0800, 0.034, dict(e=SINK["tee"], p=-0.01))
    tube(k, "tee-shell", "tee", "sky", SHELL, "u", 0.000, 0.400, 0.1080, 0.048)
    soot(k, "tee-soot", "tee", "u", 0.010, 0.488, 0.0610, 0.25)
    tube(k, "tee-tint-top", "tee", "cherry", TINT, "u", 0.340, 0.500, 0.1100, 0.050, dict(e=0.004, p=0.004))
    hoop(k, "tee-band", "tee", "cream", BAND, "u", 0.432, 0.1050, 0.0100, 0.036, dict(e=0.008, p=0.008))
    bore(k, "tee-bore", "tee", "u", 0.500, 0.0570, dict(f=0.02, p=0.006))
    tube(k, "branch-tint", "tee", "cherry", TINT, "branch", 0.080, 0.240, 0.1090, 0.050, dict(e=0.004, f=0.004))
    tube(k, "branch-spigot", "tee", "cream", LINER, "branch", 0.215, 0.295, 0.0850, 0.034, dict(e=SINK["tee"], f=0.006))
    soot(k, "branch-soot", "tee", "branch", 0.110, 0.286, 0.0520, 0.150)
    bore(k, "branch-bore", "tee", "branch", 0.295, 0.0490, dict(p=0.03))
    knee(k, "bend-knee", "bend", 0.1100, 0.000, (0, 15, 30, 45))
    tube(k, "bend-out-shell", "bend-out", "sky", SHELL, "u", -0.010, 0.074, 0.1100, 0.050, dict(e=0.002, f=0.002, p=0.02))
    tube(k, "bend-out-spigot", "bend-out", "cream", LINER, "u", 0.050, 0.140, 0.0850, 0.034, dict(e=0.003, f=0.003, p=0.02))
    soot(k, "bend-out-soot", "bend-out", "u", 0.030, 0.132, 0.0520, 0.050)
    bore(k, "bend-out-bore", "bend-out", "u", 0.140, 0.0490, dict(p=0.05))
    rod(k, "cap-spigot", "cap", "cream", LINER, "u", -0.060, 0.030, 0.0820)
    rod(k, "cap-collar", "cap", "cherry", TINT, "u", 0.000, 0.158, 0.1110, dict(e=0.004, f=0.004))
    rod(k, "cap-neck", "cap", "cream", SHELL, "u", 0.150, 0.250, 0.0780, dict(e=0.010, f=0.010))
    stack(k, "hood", "cap", "sky", SHELL, "u", [(0.232, 0.138), (0.244, 0.150), (0.276, 0.147), (0.308, 0.118), (0.330, 0.070), (0.340, 0.020)], dict(e=0.02, f=0.13))
    slab(k, "console-plate", "console", "cream", SHELL, (-0.155, 0.130), (-0.046, 0.000), (-0.130, 0.130))
    for tag, side in (("right", -1), ("left", 1)):
        bracket(k, "console-arm-" + tag, side, 0.104, 0.026, [(-0.300, -0.155, -0.098), (-0.270, -0.155, -0.070), (-0.030, -0.155, 0.128)])
    tube(k, "console-stub", "console", "sky", SHELL, "v", -0.006, 0.064, 0.1080, 0.048)
    loft(k, "console-soot", "console", "shade", LINER, discs("v", [(-0.004, 0.062), (0.018, 0.062)]))
    for tag in ("clamp-1", "clamp-2"):
        hoop(k, tag + "-ring", tag, "cream", BAND, "v", 0.020, 0.1230, 0.0150, 0.020, dict(e=0.55, f=0.02))
        slab(k, tag + "-plate", tag, "cream", BAND, (-0.170, -0.116), (-0.004, 0.044), (-0.100, 0.100))
    return (
        text("The pictogram: two rows of blue pipes with cherry snouts and cream belts, a red neck above, a white triangle, a blue elbow and a blue mushroom on a red stalk beside them.", "Das Piktogramm: zwei Reihen blauer Rohre mit kirschroten Schnauzen und cremeweißen Gürteln, darüber ein roter Hals, daneben ein weißes Dreieck, ein blauer Ellbogen und ein blauer Pilz auf rotem Stiel."),
        text("Pipe walls 48 to 50 mm, belts 72 mm, cherry cuffs 240 mm at the socket, spigots 160 to 170 mm instead of 149 mm thick, clamp rings 30 mm, console sheets 46 to 52 mm, yokes 100 mm wide, their rods 32 mm thick, three planks of 290 mm; pen 0.045.", "Rohrwände 48 bis 50 mm, Gürtel 72 mm, kirschrote Manschetten 240 mm an der Muffe, Einsteckenden 160 bis 170 mm statt 149 mm dick, Halterringe 30 mm, Konsolenbleche 46 bis 52 mm, Joche 100 mm breit, ihre Stangen 32 mm dick, drei Bohlen von 290 mm; Stift 0,045."),
        text("All pipes stay open tubes with a sooted skin. Two traces of use stay, both swollen: the scorched cuffs and one label ghost. Collar and scorch of the cap merge to one red stalk, the hood is one dome, blocks and skids are three runners.", "Alle Rohre bleiben offene Röhren mit verrußter Haut. Zwei Gebrauchsspuren bleiben, beide geschwollen: die angesengten Manschetten und ein Etikettenschatten. Kragen und Anlassfarbe der Haube werden ein roter Stiel, das Dach eine Kuppel, Klötze und Kufen drei Läufer."),
        text("Foot scorch, second label, belts of branch and console, cap straps, ring on the hood.", "Fußverfärbung, zweites Etikett, Gürtel an Abzweig und Konsole, Haubenstege, Ring auf der Haube."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("pallet", "pallet", "sunflower", WOOD, 0.6, 0.072, 0.0, 0.600, 0.072, 0.500)
    for i, x in enumerate((0.28, 0.63, 0.98)):
        k.box("yoke-low-%d" % (i + 1), "frames", "shade", WOOD, x, 0.176, -0.15, 0.055, 0.050, 0.350)
        k.box("yoke-top-%d" % (i + 1), "frames", "shade", WOOD, x, 0.429, -0.15, 0.055, 0.055, 0.350)
        for j, z in enumerate((-0.27, -0.04)):
            k.bar("rod-%d-%d" % (i + 1, j + 1), "frames", "ink", ROD, (x, 0.160, z), (x, 0.470, z), 0.024)
        for level in ("low", "top"):
            k.layers["yoke-%s-%d" % (level, i + 1)] = dict(e=0.5)
    for id in PIPES:
        rod(k, id + "-spigot", id, "cream", LINER, "u", -0.060, 0.040, 0.0860, dict(e=SINK[id], p=-0.01))
        rod(k, id + "-shell", id, "sky", SHELL, "u", 0.000, 0.700, 0.1100, dict(f=0.35))
        rod(k, id + "-tint", id, "cherry", TINT, "u", 0.660, 0.942, 0.1120, dict(e=0.004, f=0.14, p=0.004))
        bore(k, id + "-bore", id, "u", 0.942, 0.014, dict(f=0.02, p=0.006), "ink")
    rod(k, "tee-spigot", "tee", "cream", LINER, "u", -0.060, 0.040, 0.0860, dict(e=SINK["tee"], p=-0.01))
    rod(k, "tee-shell", "tee", "sky", SHELL, "u", 0.000, 0.380, 0.1100, dict(f=0.18))
    rod(k, "tee-tint", "tee", "cherry", TINT, "u", 0.360, 0.502, 0.1120, dict(e=0.004, f=0.08, p=0.004))
    bore(k, "tee-bore", "tee", "u", 0.502, 0.014, dict(f=0.02, p=0.006), "ink")
    rod(k, "branch", "tee", "cherry", TINT, "branch", 0.060, 0.295, 0.1100, dict(e=0.004, f=0.004, p=0.10))
    bore(k, "branch-bore", "tee", "branch", 0.295, 0.014, dict(p=0.03), "ink")
    knee(k, "bend-knee", "bend", 0.1120, 0.000, (0, 22, 45))
    rod(k, "bend-out", "bend-out", "cream", LINER, "u", 0.010, 0.140, 0.0900, dict(e=0.003, f=0.003, p=0.05))
    rod(k, "cap-stalk", "cap", "cherry", TINT, "u", -0.060, 0.230, 0.1000)
    stack(k, "hood", "cap", "sky", SHELL, "u", [(0.170, 0.136), (0.185, 0.150), (0.250, 0.147), (0.305, 0.112), (0.340, 0.040)], dict(e=0.02, f=0.13))
    bracketed = [(-0.300, -0.155, -0.050), (-0.260, -0.155, -0.020), (-0.020, -0.155, 0.130), (0.000, -0.155, 0.130)]
    sections = [{"at": [n((a + b) / 2), n(v), 0], "rx": 0.130, "ry": n((b - a) / 2), "exponent": 6, "rotation": turn(Z, X)} for v, a, b in bracketed]
    k._both("console-wedge", "console", "cream", SHELL, "body", sections, k.world("console", (-0.04, -0.12, 0.0)), None)
    rod(k, "console-stub", "console", "sky", SHELL, "v", -0.010, 0.062, 0.1050)
    for tag in ("clamp-1", "clamp-2"):
        rod(k, tag + "-ring", tag, "cream", BAND, "v", -0.012, 0.052, 0.1280, dict(e=0.55, f=0.02))
        slab(k, tag + "-plate", tag, "cream", BAND, (-0.190, -0.080), (-0.030, 0.070), (-0.100, 0.100), dict(e=-0.02))
    return (
        text("Confetti: blue sausages with cherry snouts in two rows on a yellow slab, a red knob above, a blue mushroom on a red stalk behind; upright a blue and red candy pole.", "Konfetti: blaue Würste mit kirschroten Schnauzen in zwei Reihen auf einer gelben Platte, darüber ein roter Knauf, dahinter ein blauer Pilz auf rotem Stiel; aufgestellt eine blau-rote Zuckerstange."),
        text("Pipes 220 to 224 mm instead of 210 mm thick, a cherry snout of 280 mm on every pipe, spigots 172 to 180 mm, the hood 170 mm high instead of 65 mm, clamps 64 mm high instead of 40 mm, yoke bars 110 mm wide, their rods 48 mm thick; pen 0.04, the thinnest that prints.", "Rohre 220 bis 224 mm statt 210 mm dick, eine kirschrote Schnauze von 280 mm an jedem Rohr, Einsteckenden 172 bis 180 mm, die Haube 170 mm hoch statt 65 mm, Wandhalter 64 mm hoch statt 40 mm, Jochbalken 110 mm breit, ihre Stangen 48 mm dick; Stift 0,04, der dünnste druckbare."),
        text("The pipes are filled sausages with an ink dot for a mouth, since a cocoa one would drown in its own contour. One trace of use stays: the scorched end of every pipe, which now swallows its belt. Every element that is stacked alone keeps its own sausage; the three yoke frames stay as plain bars tied by two ink rods each, one slab for the pallet, one wedge for plate and arms of the console.", "Die Rohre sind volle Würste mit einem Tintenpunkt als Maul, da ein kakaobraunes in der eigenen Kontur unterginge. Eine Gebrauchsspur bleibt: das angesengte Ende jedes Rohrs, das nun seinen Gürtel verschluckt. Jedes einzeln gestapelte Element behält seine eigene Wurst; die drei Jochrahmen bleiben als glatte Balken mit je zwei Tintenstangen, eine Platte für die Palette, ein Keil für Platte und Ausleger der Konsole."),
        text("Open bores and soot, belts, labels, notches of the yokes, boards of the pallet, neck of the cap.", "Offene Bohrungen und Ruß, Gürtel, Etiketten, Ausklinkungen der Joche, Bretter der Palette, Hals der Haube."),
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


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
