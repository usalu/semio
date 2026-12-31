"""🏠️ Authors the staffage asset `stacked-box-house`: three boxes of ochre yellow concrete turned 15 degrees against each other about one stair, on a 15 % slope.

Every number of the house is a named parameter below; the helpers only repeat what an architect repeats with a CAD template
(a wall with its layers, an opening with its frame, a stair flight, the cut and the projection of a prism).
Run: `python3 author-stacked-box-house.py` writes `🔣️.json`, `🗑️generated/probe.json` and `🗑️generated/facts.json` next to it.
See ../../design.md and ../../brief.md.
"""
import json
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "shell"))
import shell
import shear
import stability
import ties
import visible

EPS = 1e-9
SCALES = (50, 100, 200, 500)

# ---------------------------------------------------------------- site
SLOPE = 0.15
Z_ENTRANCE = 4.0
PLOT_X = (-15.0, 17.0)
PLOT_Z = (-21.0, 14.0)
TERRACE_Y = -3.05
TERRACE_Z_HOUSE = -2.0
PAVING_T = 0.10
LAWN_T = 0.15
PATH_Z = (4.0, 6.5)
KERB_W = 0.10
GARDEN_STAIR_X = (8.8, 10.0)
GARDEN_STAIR_RISERS = 20
STRING_W = 0.15
BASTION_X = (-10.0, -7.0)
BASTION_WALL = 0.20
BASTION_FOOT = 0.80
SPLASH_W = 0.40
PAVED_X = (-7.6, 7.6)
PAVED_WALK_Z = -4.4
POOL_X = (-6.5, 3.5)
POOL_Z = (-12.5, -8.5)
POOL_WALL = 0.25
POOL_DEPTH = 1.55
POOL_FREEBOARD = 0.15
DATUM = round(TERRACE_Y - POOL_FREEBOARD - POOL_DEPTH + 0.15 - POOL_WALL - 0.5, 2)
GARDEN_STAIR_GOING = (PATH_Z[0] - TERRACE_Z_HOUSE) / (GARDEN_STAIR_RISERS - 1)
DECK_POLY = [(-7.0, -2.0), (-7.0, -8.0), (7.0, -4.25), (7.0, -2.0)]
DECK_TOP = -2.75
BOARD_W = 0.145
BOARD_T = 0.028
JOIST_W = 0.06
JOIST_H = 0.12
JOIST_PITCH = 0.60
BEARER_W = 0.10
STEP_GOING = 0.30

# ---------------------------------------------------------------- house
PIVOT = (0.5, 2.5)
WALL_T = shell.WALL
SKIN_T = shell.OUTER
CORE_END = shell.WALL - shell.INNER
"""🥪️ The outer wall: pigmented skin of 60 mm, EPS up to CORE_END, fair-faced inner skin of 60 mm."""
SLAB_T = 0.40
"""🍞️ Every floor and roof from the underside of its lower skin to its finished surface: skin 60, EPS, skin 60, finish 70 mm (roof 80 mm)."""
LINING_T = 0.03
"""🪟️ The concrete lining of every opening between the two skins."""
INNER_WALL = (0.06, 0.08, 0.06)
"""🧱️ A bearing wall inside the house: skin, EPS, skin."""
WEB_T = 0.12
WEB_S = (-3.467, -1.65, 0.2875, 2.225, 4.1625)
"""🦴️ Concrete webs that tie the two skins of the ribbed floor and roof of the ground-floor box over the veranda: thickness and axes; the one at -1.65 stands on the cellar wall."""
CLEAR_H = 2.70
PARAPET_H = 0.25
KERB_UP = 0.10
CAP_T = 0.05
PARTITION_T = 0.15
FRAME_W = 0.06
FRAME_SMALL = 0.04
FRAME_D = (0.165, 0.235)
GLASS_D = (0.176, 0.224)
"""🪟️ Frame and pane stand in the middle of the wall, so that outside only the cut-out in the concrete shows."""
STAIR_GOING = 0.28
CORE_S = (-1.75, 1.75)
CORE_T = (-1.3, 1.3)
CORE_WALL = 0.20
STAIR_S = (-1.55, 1.74)
STAIR_T = (-1.1, 1.1)
LANE_W = 1.0
STAIR_TURN = 1.05
STAIR_FIRST = 9
SPINE_S = (-0.5, 1.74)
HANDRAIL_D = 0.042
DOOR_H = 2.10
LEAF_T = 0.04
COLUMN_R = 0.15
PLATE_R = 0.18
LOGGIA_S = 9.75
LOGGIA_T = (-3.53, 1.71)
LOGGIA_MULLIONS = (-1.3, 0.7)
LOGGIA_RAIL_H = 1.05
PIPE_D = 0.1683
PIPE_BEND = 1.2
PIPE_STEP = {50: 0.08, 100: 0.08, 200: 0.1, 500: 0.12}
"""〰️ Radius of every bend of the violet pipe (7 diameters) and the length of a piece of a bend at each scale."""
RAIL_IN = 0.20
"""📏️ The pipe and the glass guards stand on the middle of the 400 mm wall below them."""
RAIL_H = 1.05
RAIL_GLASS_T = 0.02
GROOVE = 0.04
SMALL = 0.6
SUPPORT_CLEAR = 1.0
CHORD = 0.45
HUNG = (("middle", "E"), ("top", "E"), ("top", "W"))
"""🌉️ Largest side of a window in the free end of a bridge wall, closed length on both sides of every point where the wall bears or is loaded, and depth of the concrete above and below a window; the glazed ends of the boxes in HUNG hang between the two bridge walls and bear on nothing."""
LOGGIA_HALF = {50: 0.05, 100: 0.05, 200: 0.04, 500: 0.10}

BOXES = {
    "cellar": dict(ang=0.0, s=(-7.5, 6.5), t=(-4.5, 1.5), ffl=-2.75, clear=2.50, roof=False),
    "ground": dict(ang=0.0, s=(-7.5, 6.5), t=(-7.5, 1.5), ffl=0.15, clear=CLEAR_H, roof=True),
    "middle": dict(ang=15.0, s=(-5.8, 11.3), t=(-3.93, 2.11), ffl=3.25, clear=CLEAR_H, roof=True),
    "top": dict(ang=30.0, s=(-9.3, 7.3), t=(-3.6, 2.41), ffl=6.35, clear=CLEAR_H, roof=True),
}
ORDER = ["cellar", "ground", "middle", "top"]
BURIED = {("cellar", "W")}
"""🪨️ The walls that stand wholly in the ground behind the filled kitchen terrace: they have no outer surface and belong to no thermal region."""
SUPPORT = {"ground": ("t", -4.5, -1), "middle": ("s", 6.3, 1), "top": ("s", -5.2, -1)}
CANT = {"ground": "valley-cantilever", "middle": "east-cantilever", "top": "west-cantilever"}

BEAM_WINDOWS = {
    ("ground", "W"): [("dining", -6.2, 0.6, 0.6, 0.8)],
    ("ground", "E"): [("living", -6.2, 0.6, 0.6, 0.8)],
    ("middle", "S"): [("child-1", -4.45, 0.6, 0.6, 0.9), ("shower", 3.75, 0.6, 0.9, 1.2), ("child-2", 8.3, 0.6, 0.4, 1.1), ("loggia", 10.35, 0.6, 0.6, 0.8)],
    ("middle", "N"): [("child-1", -4.4, 0.6, 0.4, 1.1), ("bath", 3.7, 0.6, 0.9, 1.2), ("child-2", 8.4, 0.6, 0.6, 0.9), ("loggia", 10.35, 0.6, 0.6, 0.8)],
    ("top", "S"): [("master", -7.35, 0.6, 0.6, 0.8), ("top-bath", -3.9, 0.6, 0.6, 1.2), ("top-hall", 2.0, 1.4, 1.4, 0.9)],
    ("top", "N"): [("master", -3.4, 1.0, 1.2, 0.9), ("guest", 5.4, 0.6, 0.4, 1.1)],
}
"""🔲️ The windows of the bridge walls, each chosen for its room: room, centre along the wall, width, height, sill over the floor. Dining: evening sun over the table; living: morning sun at the corner of the sofa. Child 1: over the desk, and a slot over the bed; the two baths: beside the basin, above eye level from outside. Child 2: a slot over the pillow and a square over the desk; loggia: low enough to look out from the bench. Master: beside the armchair to the valley, and beside the dresser; the large square of the top box stands where one steps out of the stair; guest: a slot over the pillow. A wall stays closed within a metre of every point where it bears or is loaded, and its free ends carry small windows only."""


def r4(v):
    return round(v + 0.0, 4)


def beam_windows(name):
    return [(side, r4(c - w / 2), r4(c + w / 2), sill, r4(sill + h), "window", [], room, "window") for (box, side), windows in BEAM_WINDOWS.items() if box == name for room, c, w, h, sill in windows]


# openings: side, local range along the side axis (s for S/N, t for E/W), sill, head, kind, mullions (local positions)
OPENINGS = {
    "cellar": [
        ("S", -6.6, -2.4, 0.0, 2.3, "slider", [-5.2, -3.8], "hobby", "sliding"),
        ("S", -1.2, -0.5, 1.2, 2.3, "window", [], "cellar-wc", "window"),
        ("S", 1.15, 2.15, 0.0, 2.3, "door", [], "cellar-hall", "door"),
        ("S", 4.0, 5.6, 0.9, 2.3, "window", [4.8], "laundry", "window"),
    ],
    "ground": [
        ("S", -7.0, -1.85, 0.0, 2.5, "window", [-5.28, -3.57], "dining", "window"),
        ("S", -1.45, 6.0, 0.0, 2.5, "window", [0.41, 2.27, 4.14], "living", "window"),
        ("W", -1.8, -0.9, 0.0, 2.2, "french", [], "kitchen", "door"),
        ("N", -6.2, -3.8, 1.05, 2.2, "window", [-5.0], "kitchen", "window"),
        ("N", 2.9, 4.0, 0.0, 2.2, "door", [], "hall", "door"),
        ("N", 5.3, 5.9, 1.2, 2.2, "window", [], "wc", "window"),
    ] + beam_windows("ground"),
    "middle": [
        ("W", -3.1, -0.3, 0.0, 2.5, "window", [-1.7], "child-1", "sliding"),
        ("E", LOGGIA_T[0], LOGGIA_T[1], 0.0, CLEAR_H, "loggia", [], "loggia", None),
        ("S", 1.3, 2.3, 0.0, 2.3, "french", [], "middle-hall", "door"),
    ] + beam_windows("middle"),
    "top": [
        ("W", -2.8, 1.6, 0.0, 2.5, "window", [-1.35, 0.15], "master", "window"),
        ("E", -2.8, 1.6, 0.0, 2.5, "window", [-1.35, 0.15], "guest", "sliding"),
    ] + beam_windows("top"),
}
"""🪟️ The glazed ends of the boxes and the openings of their short and earthbound sides: the front of the ground-floor box is glass between its two side walls; the west end of the middle box opens to the terrace beside the bed, and the wall over which the top box bears stays closed."""
HEAT_PUMP = (11.0, 12.2, 5.9, 6.4, 0.0, 1.1)
DENSITY = {"concrete": 2400, "skin": 2400, "eps": 25, "triple-glazing": 625, "glass": 2500, "aluminium": 600, "frame": 600, "violet-steel": 7850, "steel": 7850,
           "larch": 600, "screed": 1400, "pavers": 2200, "roof-gravel": 1800, "gravel": 1800, "partition": 420, "joinery": 300, "ceramic": 900, "steel-grey": 500, "fabric": 120,
           "water": 1000, "soil": 1800, "lawn": 1500, "paving": 2200}
TONE = {"concrete": 0.72, "skin": 0.86, "eps": 0.97, "triple-glazing": 0.42, "glass": 0.6, "aluminium": 0.5, "frame": 0.38, "violet-steel": 0.3, "steel": 0.55,
        "larch": 0.66, "screed": 0.86, "pavers": 0.8, "roof-gravel": 0.74, "gravel": 0.76, "partition": 0.9, "joinery": 0.8, "ceramic": 0.97, "steel-grey": 0.55, "fabric": 0.7,
        "water": 0.58, "soil": 0.62, "lawn": 0.84, "paving": 0.78}
CUT_TONE = {"concrete": 0.25, "skin": 0.25, "eps": 0.92, "triple-glazing": 0.55, "glass": 0.5, "aluminium": 0.2, "frame": 0.2, "violet-steel": 0.15, "steel": 0.2,
            "larch": 0.45, "screed": 0.7, "pavers": 0.55, "roof-gravel": 0.6, "gravel": 0.6, "partition": 0.4, "joinery": 0.6, "ceramic": 0.8, "steel-grey": 0.4, "fabric": 0.6,
            "water": 0.7, "soil": 0.5, "lawn": 0.55, "paving": 0.5}
PRIORITY = {"eps": 1, "screed": 2, "soil": 0, "lawn": 1, "concrete": 5, "skin": 5, "partition": 4}


# ---------------------------------------------------------------- geometry helpers
def ground_y(z):
    return SLOPE * (z - Z_ENTRANCE)


def surface_y(z):
    """⛰️ The finished ground beside the house at z: the natural slope above the forecourt and below the garden terrace, the forecourt, the planted bank down to the garden terrace and the terrace."""
    daylight = Z_ENTRANCE + TERRACE_Y / SLOPE
    if z >= PATH_Z[1] + KERB_W or z <= daylight:
        return ground_y(z)
    if z >= PATH_Z[0]:
        return 0.0
    return TERRACE_Y * (PATH_Z[0] - z) / (PATH_Z[0] - TERRACE_Z_HOUSE) if z > TERRACE_Z_HOUSE else TERRACE_Y


def area(poly):
    return 0.5 * sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly)))


def centroid(poly):
    a = area(poly)
    if abs(a) < EPS:
        return (sum(p[0] for p in poly) / len(poly), sum(p[1] for p in poly) / len(poly))
    cx = sum((poly[i][0] + poly[(i + 1) % len(poly)][0]) * (poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1]) for i in range(len(poly))) / (6 * a)
    cy = sum((poly[i][1] + poly[(i + 1) % len(poly)][1]) * (poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1]) for i in range(len(poly))) / (6 * a)
    return (cx, cy)


def dedupe(poly):
    out = []
    for p in poly:
        if not out or abs(p[0] - out[-1][0]) > 1e-7 or abs(p[1] - out[-1][1]) > 1e-7:
            out.append(p)
    if len(out) > 1 and abs(out[0][0] - out[-1][0]) < 1e-7 and abs(out[0][1] - out[-1][1]) < 1e-7:
        out.pop()
    return out


def clip(poly, a, b, c):
    """✂️ Keeps the part of a polygon with a*x + b*y <= c."""
    out = []
    n = len(poly)
    for i in range(n):
        p, q = poly[i], poly[(i + 1) % n]
        fp, fq = a * p[0] + b * p[1] - c, a * q[0] + b * q[1] - c
        if fp <= 1e-9:
            out.append(p)
        if (fp < -1e-9 and fq > 1e-9) or (fp > 1e-9 and fq < -1e-9):
            t = fp / (fp - fq)
            out.append((p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])))
    out = dedupe(out)
    return out if len(out) >= 3 and abs(area(out)) > 1e-6 else []


def ccw(poly):
    return poly if area(poly) > 0 else poly[::-1]


def inter(a, b):
    """🔗️ Intersection of a polygon with a convex polygon."""
    b = ccw(b)
    out = a
    for i in range(len(b)):
        if not out:
            return []
        p, q = b[i], b[(i + 1) % len(b)]
        nx, ny = q[1] - p[1], -(q[0] - p[0])
        out = clip(out, nx, ny, nx * p[0] + ny * p[1])
    return out


def crossings(poly, idx, c):
    """📏️ Sorted interval pairs of the other coordinate where a polygon crosses coordinate idx = c."""
    c = c + 1.3e-7
    vals = []
    n = len(poly)
    for i in range(n):
        p, q = poly[i], poly[(i + 1) % n]
        if (p[idx] - c) * (q[idx] - c) < 0:
            t = (c - p[idx]) / (q[idx] - p[idx])
            vals.append(p[1 - idx] + t * (q[1 - idx] - p[1 - idx]))
    vals.sort()
    return [(vals[i], vals[i + 1]) for i in range(0, len(vals) - 1, 2) if vals[i + 1] - vals[i] > 1e-6]


def subtract(intervals, holes):
    out = []
    for a, b in intervals:
        parts = [(a, b)]
        for ha, hb in holes:
            nxt = []
            for pa, pb in parts:
                if hb <= pa or ha >= pb:
                    nxt.append((pa, pb))
                else:
                    if ha > pa:
                        nxt.append((pa, ha))
                    if hb < pb:
                        nxt.append((hb, pb))
            parts = nxt
        out += parts
    return out


def seg_x(p, q, a, b):
    """✖️ The parameters (along p-q, along a-b) of the proper crossing of two segments, or nothing."""
    d = (q[0] - p[0]) * (b[1] - a[1]) - (q[1] - p[1]) * (b[0] - a[0])
    if abs(d) < 1e-12:
        return None
    t = ((a[0] - p[0]) * (b[1] - a[1]) - (a[1] - p[1]) * (b[0] - a[0])) / d
    u = ((a[0] - p[0]) * (q[1] - p[1]) - (a[1] - p[1]) * (q[0] - p[0])) / d
    return (t, u) if -1e-9 <= t <= 1 + 1e-9 and -1e-9 <= u <= 1 + 1e-9 else None


def within(p, poly):
    """📍️ Whether a point lies inside a simple polygon."""
    odd = False
    for i in range(len(poly)):
        a, b = poly[i], poly[(i + 1) % len(poly)]
        if (a[1] > p[1]) != (b[1] > p[1]) and p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]):
            odd = not odd
    return odd


def minus(a, b):
    """➖ A convex polygon without a convex polygon that crosses its edge: one simple piece per run of its edge outside the other, closed along the edge of the other."""
    a, b = ccw(a), ccw(b)
    nodes = []
    for i in range(len(a)):
        p, q = a[i], a[(i + 1) % len(a)]
        nodes.append((p, None))
        hits = sorted((x[0], j, x[1]) for j in range(len(b)) for x in [seg_x(p, q, b[j], b[(j + 1) % len(b)])] if x)
        nodes += [((p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])), (j, u)) for t, j, u in hits]
    cuts = [i for i, n in enumerate(nodes) if n[1]]
    if not cuts:
        return [] if within(a[0], b) else [a]
    out = []
    for k, i0 in enumerate(cuts):
        i1 = cuts[(k + 1) % len(cuts)]
        run = [nodes[(i0 + d) % len(nodes)] for d in range((i1 - i0) % len(nodes) + 1)] if i1 != i0 else nodes[i0:] + nodes[:i0 + 1]
        mid = run[1][0] if len(run) > 2 else ((run[0][0][0] + run[1][0][0]) / 2, (run[0][0][1] + run[1][0][1]) / 2)
        if within(mid, b):
            continue
        (j1, u1), (j0, u0) = run[-1][1], run[0][1]
        back = []
        if not (j1 == j0 and u1 >= u0):
            j = j1
            while True:
                back.append(b[j])
                j = (j - 1) % len(b)
                if j == j0:
                    break
        piece = dedupe([n[0] for n in run] + back)
        if len(piece) >= 3 and abs(area(piece)) > 1e-5:
            out.append(piece)
    return out


def outside_runs(line, poly):
    """✂️ The runs of a closed line that lie outside a polygon, cut at its edge and joined across the start of the line."""
    runs, cur = [], []
    for i in range(len(line)):
        p, q = line[i], line[(i + 1) % len(line)]
        ts = sorted(x[0] for j in range(len(poly)) for x in [seg_x(p, q, poly[j], poly[(j + 1) % len(poly)])] if x)
        stops = [0.0] + ts + [1.0]
        for t0, t1 in zip(stops[:-1], stops[1:]):
            if t1 - t0 < 1e-9:
                continue
            m = (p[0] + (t0 + t1) / 2 * (q[0] - p[0]), p[1] + (t0 + t1) / 2 * (q[1] - p[1]))
            a, b = (p[0] + t0 * (q[0] - p[0]), p[1] + t0 * (q[1] - p[1])), (p[0] + t1 * (q[0] - p[0]), p[1] + t1 * (q[1] - p[1]))
            if within(m, poly):
                if cur:
                    runs.append(cur)
                cur = []
            else:
                cur = cur + [b] if cur else [a, b]
    if cur:
        if runs and math.dist(cur[-1], runs[0][0]) < 1e-6:
            runs[0] = cur + runs[0][1:]
        else:
            runs.append(cur)
    return [dedupe(r) if math.dist(r[0], r[-1]) > 1e-6 else r for r in runs]


class Box:
    """📦️ One storey box in the frame of the pivot: s along its axis, t across."""

    def __init__(self, name, ang, s, t, ffl, clear, roof):
        self.name, self.ang, self.s, self.t, self.ffl, self.clear, self.roof = name, ang, s, t, ffl, clear, roof
        self.c, self.sn = math.cos(math.radians(ang)), math.sin(math.radians(ang))
        self.ceil = ffl + clear
        self.top = self.ceil + SLAB_T if roof else self.ceil

    def w(self, s, t):
        return (PIVOT[0] + s * self.c - t * self.sn, PIVOT[1] + s * self.sn + t * self.c)

    def local(self, x, z):
        dx, dz = x - PIVOT[0], z - PIVOT[1]
        return (dx * self.c + dz * self.sn, -dx * self.sn + dz * self.c)

    def rect(self, s0, s1, t0, t1):
        return [self.w(s0, t0), self.w(s1, t0), self.w(s1, t1), self.w(s0, t1)]

    def foot(self, inset=0.0):
        return self.rect(self.s[0] + inset, self.s[1] - inset, self.t[0] + inset, self.t[1] - inset)

    def side(self, side):
        (s0, s1), (t0, t1) = self.s, self.t
        return {"S": ((s0, t0), (1, 0), (0, 1), s1 - s0), "E": ((s1, t0), (0, 1), (-1, 0), t1 - t0), "N": ((s1, t1), (-1, 0), (0, -1), s1 - s0), "W": ((s0, t1), (0, -1), (1, 0), t1 - t0)}[side]

    def q_of(self, side, a, b):
        (s0, s1), (t0, t1) = self.s, self.t
        return {"S": (a - s0, b - s0), "E": (a - t0, b - t0), "N": (s1 - b, s1 - a), "W": (t1 - b, t1 - a)}[side]

    def quad(self, side, q0, q1, d0, d1, mitre=True):
        o, d, n, length = self.side(side)
        pts = [(max(q0, d0), d0), (min(q1, length - d0), d0), (min(q1, length - d1), d1), (max(q0, d1), d1)] if mitre else [(q0, d0), (q1, d0), (q1, d1), (q0, d1)]
        return [self.w(o[0] + q * d[0] + dd * n[0], o[1] + q * d[1] + dd * n[1]) for q, dd in pts]

    def region(self, side):
        if (self.name, side) in BURIED:
            return None
        _, _, n, _ = self.side(side)
        ox, oz = -(n[0] * self.c - n[1] * self.sn), -(n[0] * self.sn + n[1] * self.c)
        return ("wall-east" if ox > 0 else "wall-west") if abs(ox) > abs(oz) else ("wall-north" if oz > 0 else "wall-south")


BX = {k: Box(k, v["ang"], v["s"], v["t"], v["ffl"], v["clear"], v["roof"]) for k, v in BOXES.items()}
def rect4(s0, s1, t0, t1):
    return [(s0, t0), (s1, t0), (s1, t1), (s0, t1)]


def core(name, s, t):
    """🧭️ A point of the stair core, which keeps the direction of the ground-floor box on every storey, in the frame of a box."""
    return BX[name].local(*BX["ground"].w(s, t))


WELL = BX["ground"].rect(STAIR_S[0], STAIR_S[1], STAIR_T[0], STAIR_T[1])
WELL_REACH = BX["ground"].rect(STAIR_S[0], STAIR_S[1], STAIR_T[0], STAIR_T[1] + 0.05)
WELL_BEAM_S = (CORE_S[0], 1.86)
WELL_BEAM = BX["ground"].rect(*WELL_BEAM_S, CORE_T[0], CORE_T[1] + 0.05)
"""🕳️ The stair well, the same reaching into the wall it touches in the two lower boxes, and the outline of the concrete beam round it inside every floor."""
MOUTH = {n: (core(n, CORE_S[1], CORE_T[0]), core(n, CORE_S[1], CORE_T[1])) for n in BOXES}
CORE_SW = {n: core(n, CORE_S[0], CORE_T[0]) for n in BOXES}
MID_W, TOP_W = CORE_SW["middle"][0], CORE_SW["top"][0]
ALCOVE_S = -0.15
STRIP_T = MOUTH["top"][0][1]


def core_south(name, s):
    """🧭️ The valley face of the stair core in the frame of a box: t at s."""
    (s0, t0), (s1, t1) = CORE_SW[name], MOUTH[name][0]
    return t0 + (s - s0) * (t1 - t0) / (s1 - s0)


def core_south_s(name, t):
    (s0, t0), (s1, t1) = CORE_SW[name], MOUTH[name][0]
    return s0 + (t - t0) * (s1 - s0) / (t1 - t0)



# rooms: id, English, German, use, outline in the frame of the box (counter-clockwise), ensuite of
ROOMS = {
    "cellar": [
        ("hobby", "Hobby room", "Hobbyraum", "hobby", [(-7.1, -4.1), (-1.75, -4.1), (-1.75, 1.1), (-4.45, 1.1), (-4.45, -0.7), (-7.1, -0.7)], None),
        ("storage", "Storage", "Abstellraum", "storage", rect4(-7.1, -4.6, -0.55, 1.1), None),
        ("cellar-hall", "Cellar hall", "Kellerflur", "corridor", [(-1.55, -2.6), (0.05, -2.6), (0.05, -4.1), (3.05, -4.1), (3.05, 1.1), (1.75, 1.1), (1.75, -1.3), (-1.55, -1.3)], None),
        ("cellar-wc", "WC", "WC", "wc", rect4(-1.55, -0.1, -4.1, -2.75), None),
        ("laundry", "Laundry", "Waschküche", "laundry", rect4(3.2, 6.1, -4.1, -1.3), None),
        ("technical", "Technical room", "Technikraum", "technical", rect4(3.2, 6.1, -1.1, 1.1), None),
    ],
    "ground": [
        ("hall", "Entrance hall", "Eingangshalle", "entrance", rect4(1.75, 5.0, -1.1, 1.1), None),
        ("wc", "WC", "WC", "wc", rect4(5.15, 6.1, -1.1, 1.1), None),
        ("kitchen", "Kitchen", "Kochen", "kitchen", rect4(-7.1, -1.75, -2.2, 1.1), None),
        ("dining", "Dining", "Essen", "dining", rect4(-7.1, -1.75, -7.1, -2.2), None),
        ("living", "Living", "Wohnen", "living", rect4(-1.55, 6.1, -7.1, -1.3), None),
    ],
    "middle": [
        ("child-1", "Child's room 1", "Kinderzimmer 1", "bedroom", [(-5.4, -3.53), (ALCOVE_S, -3.53), (ALCOVE_S, core_south("middle", ALCOVE_S)), CORE_SW["middle"], (MID_W - PARTITION_T, CORE_SW["middle"][1]), (MID_W - PARTITION_T, 1.71), (-5.4, 1.71)], None),
        ("middle-hall", "Corridor", "Flur", "corridor", [(ALCOVE_S + PARTITION_T, -3.53), (3.2, -3.53), (3.2, -1.4), (5.85, -1.4), (5.85, -0.35), (3.2, -0.35), (3.2, 1.71), (2.18, 1.71), (2.18, MOUTH["middle"][1][1]), MOUTH["middle"][1], MOUTH["middle"][0], (ALCOVE_S + PARTITION_T, core_south("middle", ALCOVE_S + PARTITION_T))], None),
        ("bath", "Bathroom", "Bad", "bathroom", rect4(3.35, 5.85, -0.2, 1.71), None),
        ("shower", "Shower room", "Duschbad", "bathroom", rect4(3.35, 5.85, -3.53, -1.55), None),
        ("child-2", "Child's room 2", "Kinderzimmer 2", "bedroom", rect4(6.05, 9.7, -3.53, 1.71), None),
        ("loggia", "Loggia", "Loggia", "loggia", rect4(9.8, 10.9, -3.53, 1.71), None),
    ],
    "top": [
        ("master", "Master bedroom", "Elternzimmer", "bedroom", [(-8.9, -3.2), (-6.2, -3.2), (-6.2, -0.75), (-3.4, -0.75), (-3.4, STRIP_T + PARTITION_T), (core_south_s("top", STRIP_T + PARTITION_T), STRIP_T + PARTITION_T), CORE_SW["top"], (TOP_W - PARTITION_T, CORE_SW["top"][1]), (TOP_W - PARTITION_T, 2.01), (-8.9, 2.01)], None),
        ("top-hall", "Corridor", "Flur", "corridor", [(-3.4, -3.2), (3.25, -3.2), (3.25, 2.01), (2.32, 2.01), (2.32, MOUTH["top"][1][1]), MOUTH["top"][1], MOUTH["top"][0], (-3.4, STRIP_T)], None),
        ("top-bath", "Bathroom", "Bad", "bathroom", rect4(-6.05, -3.55, -3.2, -0.9), None),
        ("guest", "Guest room", "Gästezimmer", "guest", rect4(3.4, 6.9, -3.2, 2.01), None),
    ],
}
# interior walls: id, frame ("box" or "core"), centre line from, to, thickness, material
CORE_WALLS = [("core-west", "core", (-1.65, CORE_T[0]), (-1.65, CORE_T[1]), CORE_WALL, "concrete"), ("core-south", "core", (STAIR_S[0], -1.2), (CORE_S[1], -1.2), CORE_WALL, "concrete"), ("core-north", "core", (STAIR_S[0], 1.2), (CORE_S[1], 1.2), CORE_WALL, "concrete")]
WALLS = {
    "cellar": [
        ("core-west", "box", (-1.65, -4.1), (-1.65, 1.1), CORE_WALL, "concrete"),
        ("core-south", "box", (-1.55, -1.2), (1.75, -1.2), CORE_WALL, "concrete"),
        ("spine", "box", (3.2, -1.2), (6.1, -1.2), CORE_WALL, "concrete"),
        ("wall-east", "box", (3.125, -4.1), (3.125, 1.1), PARTITION_T, "partition"),
        ("wall-wc-east", "box", (-0.025, -4.1), (-0.025, -2.6), PARTITION_T, "partition"),
        ("wall-wc-north", "box", (-1.55, -2.675), (-0.1, -2.675), PARTITION_T, "partition"),
        ("wall-storage-east", "box", (-4.525, -0.7), (-4.525, 1.1), PARTITION_T, "partition"),
        ("wall-storage-south", "box", (-7.1, -0.625), (-4.6, -0.625), PARTITION_T, "partition"),
    ],
    "ground": [
        ("core-west", "box", (-1.65, -2.2), (-1.65, 1.1), CORE_WALL, "concrete"),
        ("spine", "box", (-1.55, -1.2), (6.1, -1.2), CORE_WALL, "concrete"),
        ("pier", "box", (-1.65, -4.6), (-1.65, -4.0), CORE_WALL, "concrete"),
        ("wall-wc", "box", (5.075, -1.1), (5.075, 1.1), PARTITION_T, "partition"),
    ],
    "middle": CORE_WALLS + [
        ("wall-child-1", "box", (MID_W - PARTITION_T / 2, CORE_SW["middle"][1]), (MID_W - PARTITION_T / 2, 1.71), PARTITION_T, "partition"),
        ("wall-alcove", "box", (ALCOVE_S + PARTITION_T / 2, -3.53), (ALCOVE_S + PARTITION_T / 2, core_south("middle", ALCOVE_S + PARTITION_T / 2) + 0.03), PARTITION_T, "partition"),
        ("wall-shaft", "box", (2.105, MOUTH["middle"][1][1]), (2.105, 1.71), PARTITION_T, "partition"),
        ("wall-shower-west", "box", (3.275, -3.53), (3.275, -1.4), PARTITION_T, "partition"),
        ("wall-bath-west", "box", (3.275, -0.35), (3.275, 1.71), PARTITION_T, "partition"),
        ("wall-shower-north", "box", (3.35, -1.475), (5.85, -1.475), PARTITION_T, "partition"),
        ("wall-bath-south", "box", (3.35, -0.275), (5.85, -0.275), PARTITION_T, "partition"),
        ("wall-child-2", "box", (5.95, -3.53), (5.95, 1.71), CORE_WALL, "concrete"),
    ],
    "top": CORE_WALLS + [
        ("wall-guest", "box", (3.325, -3.2), (3.325, 2.01), PARTITION_T, "partition"),
        ("wall-shaft", "box", (2.245, MOUTH["top"][1][1]), (2.245, 2.01), PARTITION_T, "partition"),
        ("wall-pocket", "box", (TOP_W - PARTITION_T / 2, CORE_SW["top"][1]), (TOP_W - PARTITION_T / 2, 2.01), PARTITION_T, "partition"),
        ("wall-strip", "box", (-3.4, STRIP_T + PARTITION_T / 2), (core_south_s("top", STRIP_T + PARTITION_T / 2) + 0.05, STRIP_T + PARTITION_T / 2), PARTITION_T, "partition"),
        ("wall-bath-west", "box", (-6.125, -3.2), (-6.125, -0.75), PARTITION_T, "partition"),
        ("wall-bath-north", "box", (-6.05, -0.825), (-3.55, -0.825), PARTITION_T, "partition"),
        ("wall-bath-east", "box", (-3.475, -3.2), (-3.475, -0.75), PARTITION_T, "partition"),
    ],
}
# interior openings: id, kind, the two rooms, clear line from, to, head, hinge end of the line, room the leaf opens into
DOORS = {
    "cellar": [
        ("door-hobby", "door", ("cellar-hall", "hobby"), (-1.65, -2.45), (-1.65, -1.55), DOOR_H, "start", "hobby"),
        ("door-cellar-wc", "door", ("cellar-hall", "cellar-wc"), (-1.45, -2.675), (-0.65, -2.675), DOOR_H, "start", "cellar-wc"),
        ("door-storage", "door", ("hobby", "storage"), (-6.2, -0.625), (-5.3, -0.625), DOOR_H, "start", "storage"),
        ("door-laundry", "door", ("cellar-hall", "laundry"), (3.125, -2.5), (3.125, -1.6), DOOR_H, "end", "laundry"),
        ("door-technical", "door", ("cellar-hall", "technical"), (3.125, -0.5), (3.125, 0.4), DOOR_H, "start", "technical"),
    ],
    "ground": [
        ("passage-living", "passage", ("hall", "living"), (2.4, -1.2), (4.2, -1.2), 2.3, None, None),
        ("door-wc", "door", ("hall", "wc"), (5.075, -1.0), (5.075, -0.2), DOOR_H, "start", "hall"),
        ("passage-kitchen", "passage", ("kitchen", "dining"), (-7.1, -2.2), (-1.75, -2.2), CLEAR_H, None, None),
        ("passage-dining-valley", "passage", ("dining", "living"), (-1.65, -7.1), (-1.65, -4.6), CLEAR_H, None, None),
        ("passage-dining-hill", "passage", ("dining", "living"), (-1.65, -4.0), (-1.65, -2.2), CLEAR_H, None, None),
    ],
    "middle": [
        ("door-child-1", "door", ("middle-hall", "child-1"), (ALCOVE_S + PARTITION_T / 2, -2.25), (ALCOVE_S + PARTITION_T / 2, -1.45), DOOR_H, "end", "child-1"),
        ("door-bath", "door", ("middle-hall", "bath"), (3.275, 0.2), (3.275, 1.0), DOOR_H, "start", "bath"),
        ("door-shower", "door", ("middle-hall", "shower"), (3.275, -2.6), (3.275, -1.8), DOOR_H, "end", "shower"),
        ("door-child-2", "door", ("middle-hall", "child-2"), (5.95, -1.275), (5.95, -0.475), DOOR_H, "end", "child-2"),
        ("loggia-glass-valley", "window", ("child-2", "loggia"), (LOGGIA_S, LOGGIA_T[0]), (LOGGIA_S, LOGGIA_MULLIONS[0]), CLEAR_H, None, None),
        ("loggia-sliding", "sliding", ("child-2", "loggia"), (LOGGIA_S, LOGGIA_MULLIONS[0]), (LOGGIA_S, LOGGIA_MULLIONS[1]), CLEAR_H, None, None),
        ("loggia-glass-hill", "window", ("child-2", "loggia"), (LOGGIA_S, LOGGIA_MULLIONS[1]), (LOGGIA_S, LOGGIA_T[1]), CLEAR_H, None, None),
    ],
    "top": [
        ("door-guest", "door", ("top-hall", "guest"), (3.325, -3.0), (3.325, -2.1), DOOR_H, "start", "guest"),
        ("door-top-bath", "door", ("top-hall", "top-bath"), (-3.475, -3.05), (-3.475, -2.25), DOOR_H, "end", "top-bath"),
        ("door-master", "door", ("top-hall", "master"), (-3.3, STRIP_T + PARTITION_T / 2), (-2.4, STRIP_T + PARTITION_T / 2), DOOR_H, "start", "master"),
    ],
}
# outer openings the layout states in parts: by storey and index in OPENINGS the parts from, to, kind (the guest room slides open only over the roof terrace, the pane beyond it is fixed)
LAYOUT_PARTS = {("top", 1): [(-2.8, 0.15, "sliding"), (0.15, 1.6, "window")]}
# hinge end and room of the leaf of the outer doors, by storey and index in OPENINGS
OUTER_SWING = {("cellar", 2): ("start", "cellar-hall"), ("ground", 4): ("end", "hall"), ("ground", 2): ("start", "kitchen"), ("middle", 2): ("start", "middle-hall")}
# furniture and equipment: id, kind, room, rectangle s0 s1 t0 t1 in the frame of the box, height, material
FIXTURES = {
    "cellar": [
        ("hobby-sofa", "sofa", "hobby", -7.1, -6.15, -3.8, -1.6, 0.8, "fabric"),
        ("hobby-table", "table", "hobby", -5.2, -3.2, -2.9, -2.0, 0.75, "joinery"),
        ("hobby-chair-0", "chair", "hobby", -4.85, -4.4, -3.4, -2.95, 0.45, "joinery"),
        ("hobby-chair-1", "chair", "hobby", -4.0, -3.55, -3.4, -2.95, 0.45, "joinery"),
        ("hobby-chair-2", "chair", "hobby", -4.85, -4.4, -1.95, -1.5, 0.45, "joinery"),
        ("hobby-chair-3", "chair", "hobby", -4.0, -3.55, -1.95, -1.5, 0.45, "joinery"),
        ("hobby-workbench", "bench", "hobby", -2.4, -1.75, -1.0, 1.0, 0.9, "joinery"),
        ("hobby-shelf", "shelf", "hobby", -7.1, -6.7, -1.5, -0.75, 2.1, "joinery"),
        ("storage-shelf", "shelf", "storage", -7.1, -4.6, 0.6, 1.1, 2.1, "joinery"),
        ("cellar-wc-toilet", "toilet", "cellar-wc", -0.55, -0.15, -4.1, -3.5, 0.42, "ceramic"),
        ("cellar-wc-basin", "basin", "cellar-wc", -1.55, -1.2, -4.05, -3.6, 0.85, "ceramic"),
        ("cellar-hall-bench", "bench", "cellar-hall", 0.05, 0.5, -4.0, -2.8, 0.45, "joinery"),
        ("cellar-hall-wardrobe", "wardrobe", "cellar-hall", 2.45, 3.05, -4.0, -2.8, 2.1, "joinery"),
        ("laundry-washer", "washer", "laundry", 5.5, 6.1, -1.9, -1.3, 0.85, "steel-grey"),
        ("laundry-dryer", "washer", "laundry", 5.5, 6.1, -2.55, -1.95, 0.85, "steel-grey"),
        ("laundry-bench", "bench", "laundry", 3.9, 5.7, -4.1, -3.5, 0.9, "joinery"),
        ("heat-pump-unit", "heat-pump", "technical", 5.4, 6.1, 0.2, 1.0, 1.8, "steel-grey"),
        ("heat-store", "tank", "technical", 5.3, 6.1, -0.9, -0.1, 1.9, "steel-grey"),
        ("technical-shelf", "shelf", "technical", 3.6, 4.8, 0.7, 1.1, 2.1, "joinery"),
    ],
    "ground": [
        ("hall-wardrobe", "wardrobe", "hall", 4.4, 5.0, 0.0, 1.1, 2.3, "joinery"),
        ("wc-toilet", "toilet", "wc", 5.425, 5.825, 0.5, 1.1, 0.42, "ceramic"),
        ("wc-basin", "basin", "wc", 5.75, 6.1, -0.9, -0.45, 0.85, "ceramic"),
        ("kitchen-run", "kitchen-run", "kitchen", -7.1, -2.35, 0.5, 1.1, 0.9, "joinery"),
        ("kitchen-tall", "kitchen-run", "kitchen", -2.35, -1.75, -2.2, 1.1, 2.3, "joinery"),
        ("kitchen-island", "island", "kitchen", -6.0, -3.4, -1.55, -0.65, 0.9, "joinery"),
        ("kitchen-stool-0", "chair", "kitchen", -5.6, -5.2, -2.1, -1.7, 0.65, "joinery"),
        ("kitchen-stool-1", "chair", "kitchen", -4.9, -4.5, -2.1, -1.7, 0.65, "joinery"),
        ("kitchen-stool-2", "chair", "kitchen", -4.2, -3.8, -2.1, -1.7, 0.65, "joinery"),
        ("dining-table", "table", "dining", -5.65, -3.25, -5.15, -4.15, 0.75, "joinery"),
    ] + [("dining-chair-%d" % (2 * i + j), "chair", "dining", -5.4 + 0.8 * i - 0.225, -5.4 + 0.8 * i + 0.225, (-5.75, -4.0)[j], (-5.3, -3.55)[j], 0.45, "joinery") for i in range(3) for j in range(2)] + [
        ("dining-chair-6", "chair", "dining", -6.25, -5.8, -4.875, -4.425, 0.45, "joinery"),
        ("dining-chair-7", "chair", "dining", -3.1, -2.65, -4.875, -4.425, 0.45, "joinery"),
        ("living-sofa", "sofa", "living", 1.0, 4.0, -3.9, -2.95, 0.8, "fabric"),
        ("living-sofa-side", "sofa", "living", 4.4, 5.35, -6.1, -3.9, 0.8, "fabric"),
        ("living-armchair", "armchair", "living", -0.4, 0.5, -5.9, -5.0, 0.8, "fabric"),
        ("living-low-table", "other", "living", 1.9, 3.1, -5.3, -4.6, 0.4, "joinery"),
        ("living-sideboard", "shelf", "living", -1.0, 1.8, -1.75, -1.3, 0.75, "joinery"),
    ],
    "middle": [
        ("child-1-bed", "bed", "child-1", -5.4, -3.4, 0.81, 1.71, 0.5, "fabric"),
        ("child-1-wardrobe", "wardrobe", "child-1", MID_W - PARTITION_T - 0.6, MID_W - PARTITION_T, -0.7, 1.5, 2.3, "joinery"),
        ("child-1-desk", "desk", "child-1", -5.2, -3.7, -3.53, -2.93, 0.75, "joinery"),
        ("child-1-chair", "chair", "child-1", -4.675, -4.225, -2.85, -2.4, 0.45, "joinery"),
        ("child-1-shelf", "shelf", "child-1", -3.1, -1.5, -3.53, -3.13, 0.75, "joinery"),
        ("middle-hall-cupboard", "wardrobe", "middle-hall", 2.25, 3.15, 1.26, 1.71, 2.3, "joinery"),
        ("bath-tub", "bath", "bath", 5.05, 5.85, -0.15, 1.65, 0.58, "ceramic"),
        ("bath-toilet", "toilet", "bath", 4.3, 4.7, -0.2, 0.4, 0.42, "ceramic"),
        ("bath-basin", "basin", "bath", 4.0, 4.95, 1.26, 1.71, 0.85, "ceramic"),
        ("shower-tray", "shower", "shower", 4.95, 5.85, -2.75, -1.55, 0.05, "ceramic"),
        ("shower-toilet", "toilet", "shower", 4.3, 4.7, -2.15, -1.55, 0.42, "ceramic"),
        ("shower-basin", "basin", "shower", 4.1, 4.9, -3.53, -3.08, 0.85, "ceramic"),
        ("child-2-wardrobe", "wardrobe", "child-2", 6.05, 6.65, 0.2, 1.71, 2.3, "joinery"),
        ("child-2-bed", "bed", "child-2", 7.6, 9.0, -3.53, -1.53, 0.5, "fabric"),
        ("child-2-desk", "desk", "child-2", 7.6, 9.2, 1.11, 1.71, 0.75, "joinery"),
        ("child-2-chair", "chair", "child-2", 8.175, 8.625, 0.55, 1.0, 0.45, "joinery"),
        ("child-2-shelf", "shelf", "child-2", 6.05, 6.45, -3.4, -1.7, 0.75, "joinery"),
        ("loggia-bench", "bench", "loggia", 9.95, 10.4, -3.3, -1.9, 0.45, "larch"),
    ],
    "top": [
        ("master-bed", "bed", "master", -5.9, -4.1, -0.75, 1.25, 0.5, "fabric"),
        ("master-wardrobe", "wardrobe", "master", -6.8, -6.2, -3.0, -0.9, 2.3, "joinery"),
        ("master-wardrobe-entry", "wardrobe", "master", -2.1, -0.6, STRIP_T + PARTITION_T + 0.01, STRIP_T + PARTITION_T + 0.61, 2.3, "joinery"),
        ("master-dresser", "shelf", "master", TOP_W - PARTITION_T - 0.5, TOP_W - PARTITION_T, 0.85, 2.01, 0.9, "joinery"),
        ("master-armchair", "armchair", "master", -7.75, -6.95, -3.1, -2.3, 0.8, "fabric"),
        ("master-table", "other", "master", -8.55, -7.95, -3.0, -2.4, 0.45, "joinery"),
        ("top-hall-bench", "bench", "top-hall", 2.45, 3.15, 1.56, 2.01, 0.45, "joinery"),
        ("top-bath-tub", "bath", "top-bath", -6.05, -4.25, -1.7, -0.9, 0.58, "ceramic"),
        ("top-bath-toilet", "toilet", "top-bath", -6.05, -5.45, -2.6, -2.2, 0.42, "ceramic"),
        ("top-bath-basin", "basin", "top-bath", -5.3, -4.5, -3.2, -2.75, 0.85, "ceramic"),
        ("guest-bed", "bed", "guest", 4.6, 6.2, 0.01, 2.01, 0.5, "fabric"),
        ("guest-wardrobe", "wardrobe", "guest", 3.4, 4.0, -1.9, -0.2, 2.3, "joinery"),
        ("guest-desk", "desk", "guest", 5.2, 6.4, -3.2, -2.6, 0.75, "joinery"),
        ("guest-chair", "chair", "guest", 5.575, 6.025, -2.5, -2.05, 0.45, "joinery"),
    ],
}
# ---------------------------------------------------------------- the model of one scale
class Model:
    """🧱️ The solids of one scale: vertical prisms, wall panels with their openings, strips extruded along x and round lofts."""

    def __init__(self, scale):
        self.L = scale
        self.solids = []
        self.ids = set()

    def add(self, sol):
        assert sol["id"] not in self.ids, sol["id"]
        assert len(sol["id"]) <= 64, sol["id"]
        self.ids.add(sol["id"])
        self.solids.append(sol)
        return sol

    def prism(self, sid, fp, y0, y1, mat, cat="ext", region=None, layer=None, role="body", bone="house", holes=None, member=None, part="member", anchor=None, sheet=False, storey=None, tone=None, panel=None, seen=None):
        fp = dedupe([(p[0], p[1]) for p in fp])
        if len(fp) < 3 or abs(area(fp)) < 1e-5 or y1 - y0 < 1e-6:
            return None
        return self.add(dict(id=sid, kind="prism", fp=ccw(fp), holes=holes or [], y0=y0, y1=y1, mat=mat, cat=cat, region=region, layer=layer, role=role, bone=bone, member=member, part=part, anchor=anchor, sheet=sheet, storey=storey, tone=TONE[mat] if tone is None else tone, panel=panel, seen=seen))

    def panel(self, sid, o, d, q0, q1, d0, d1, y0, y1, mat, openings=(), notches=(), seen=(), **kw):
        """🧱️ One layer of a wall with its openings as one solid: from `o` along the unit direction `d` between q0 and q1, d0 to d1 thick along the left normal, y0 to y1 high; openings are (q from, q to, y from, y to), notches the stretches of its head where the box above takes its place, `seen` the same stretches on its outer face."""
        op = [(max(a, q0), min(b, q1), max(ya, y0), min(yb, y1)) for a, b, ya, yb in openings]
        op = sorted(h for h in op if h[1] - h[0] > 1e-6 and h[3] - h[2] > 1e-6)
        for a, b, ya, yb in op:
            if a <= q0 + 1e-6 and b >= q1 - 1e-6:
                rest = [h for h in op if h != (a, b, ya, yb)]
                return [self.panel(sid + tag, o, d, q0, q1, d0, d1, low, high, mat, rest, notches if high == y1 else (), seen if high == y1 else (), **kw) for tag, low, high in (("-foot", y0, ya), ("-head", yb, y1)) if high - low > 1e-6]
        n = (-d[1], d[0])
        fp = [(o[0] + q * d[0] + t * n[0], o[1] + q * d[1] + t * n[1]) for q, t in ((q0, d0), (q1, d0), (q1, d1), (q0, d1))]
        return self.prism(sid, fp, y0, y1, mat, panel=dict(o=o, d=d, n=n, q=(q0, q1), t=(d0, d1), open=op, notch=list(notches), seen=list(seen)), **kw)

    def strip(self, sid, x0, x1, prof, mat, region, role="ground", bone="site", faces=None, cat="ext", member=None):
        return self.add(dict(id=sid, kind="strip", x0=x0, x1=x1, prof=prof, mat=mat, cat=cat, region=region, layer=None, role=role, bone=bone, member=member, part="member", anchor=None, sheet=False, storey=None, tone=TONE[mat], faces=faces, panel=None))

    def loft(self, sid, pts, d, mat="violet-steel", region="pipes", member=None, bone="house", cat="ext", role="body", storey=None):
        return self.add(dict(id=sid, kind="loft", pts=pts, r=d / 2, mat=mat, cat=cat, region=region, layer=None, role=role, bone=bone, member=member, part="member", anchor=None, sheet=False, storey=storey, tone=TONE[mat], panel=None))


def garden_stair():
    """🪜️ The garden stair in the bank east of the house from the garden terrace up to the forecourt: rise, the (y, z) line of its steps from the foot to the head and the height of its underside at z. Its nosings lie one rise over the bank."""
    rise = -TERRACE_Y / GARDEN_STAIR_RISERS
    z0 = TERRACE_Z_HOUSE
    line = [(TERRACE_Y, z0)]
    for k in range(GARDEN_STAIR_RISERS - 1):
        z = z0 + k * GARDEN_STAIR_GOING
        line += [(TERRACE_Y + (k + 1) * rise, z), (TERRACE_Y + (k + 1) * rise, z + GARDEN_STAIR_GOING)]
    line += [(0.0, PATH_Z[0])]
    under = lambda z: surface_y(z) - 0.3
    return rise, line, under


def build_terrain(m):
    """🌱️ The plot: every strip runs over the whole width where the ground does, split only where its slope or level changes; lawn, paving and gravel are one solid per connected surface."""
    L = m.L
    lawn = LAWN_T if L != 500 else 0.0
    zmin, zmax = PLOT_Z
    X0, X1 = PLOT_X
    daylight = Z_ENTRANCE + TERRACE_Y / SLOPE
    soil_top = TERRACE_Y - PAVING_T
    pz0, pz1 = POOL_Z[0] - POOL_WALL, POOL_Z[1] + POOL_WALL
    px0, px1 = POOL_X[0] - POOL_WALL, POOL_X[1] + POOL_WALL
    pool_bottom = TERRACE_Y - POOL_FREEBOARD - POOL_DEPTH + 0.15 - POOL_WALL
    mat = "soil" if L != 500 else "lawn"
    g = ground_y
    zh, zp = TERRACE_Z_HOUSE, PATH_Z[0]
    x_w, x_e = BX["ground"].w(BX["ground"].s[0], 0)[0], BX["ground"].w(BX["ground"].s[1], 0)[0]
    north = PATH_Z[1] + KERB_W
    rise, steps, under = garden_stair()
    sx0, sx1 = GARDEN_STAIR_X
    bx0, bx1 = BASTION_X
    bw = bx0 - BASTION_WALL
    bz = zh + BASTION_WALL
    foot = TERRACE_Y - BASTION_FOOT

    def soil(sid, x0, x1, prof, faces):
        m.strip(sid, x0, x1, prof, mat, "terrain", faces=faces, cat="sub")

    def cover(sid, x0, x1, za, zc, material="lawn"):
        if lawn and x1 - x0 > 1e-6:
            m.strip(sid, x0, x1, [(surface_y(za) - lawn, za), (surface_y(zc) - lawn, zc), (surface_y(zc), zc), (surface_y(za), za)], material, "terrain")

    bank = lambda top: [(DATUM, zh), (DATUM, zp), (top - (0.0 if top else lawn), zp), (TERRACE_Y + top - (0.0 if top else lawn), zh)]
    soil("terrain-north", X0, X1, [(DATUM, zp), (DATUM, zmax), (g(zmax) - lawn, zmax), (g(north) - lawn, north), (-PAVING_T, north), (-PAVING_T, zp)], ["-u", "+u", "-v", "+w"])
    cover("terrain-north-lawn", X0, X1, north, zmax)
    m.strip("path-kerb", X0, X1, [(-PAVING_T, PATH_Z[1]), (-PAVING_T, north), (g(north), north), (g(north), PATH_Z[1])], "concrete", "hardscape", role="body", member="site")
    m.prism("forecourt-paving", [(X0, zp), (bx0, zp), (bx0, bz), (bx1, bz), (bx1, zp), (X1, zp), (X1, PATH_Z[1]), (X0, PATH_Z[1])], -PAVING_T, 0.0, "paving", region="hardscape", role="ground", bone="site", member="site")
    soil("terrain-bank-west", X0, bw, bank(0.0), ["-u", "-v"])
    cover("terrain-bank-west-lawn", X0, bw, zh, zp)
    soil("terrain-under-terrace", bw, bx1, [(DATUM, zh), (DATUM, zp), (foot, zp), (foot, zh)], ["-v"])
    m.prism("kitchen-terrace-fill", [(bx0, bz), (bx1, bz), (bx1, zp), (bx0, zp)], foot, -PAVING_T, mat, cat="sub", region="terrain", role="ground", bone="site")
    m.prism("kitchen-terrace-wall", [(bw, zh), (bx1, zh), (bx1, bz), (bx0, bz), (bx0, zp), (bw, zp)], foot, 0.0, "concrete", region="hardscape", bone="site")
    glass_run(m, "kitchen-terrace-guard", [(bx1, zh + BASTION_WALL / 2), (bw + BASTION_WALL / 2, zh + BASTION_WALL / 2), (bw + BASTION_WALL / 2, zp)], 0.0, RAIL_H, bone="site")
    cellar_bottom = BX["cellar"].ffl - SLAB_T
    soil("terrain-under-house", x_w, x_e, [(DATUM, zh), (DATUM, zp), (cellar_bottom, zp), (cellar_bottom, zh)], ["-v"])
    ka, kb = sx0 - STRING_W, sx1 + STRING_W
    soil("terrain-bank-east", x_e, ka, bank(0.0), ["-v"])
    cover("terrain-bank-splash", x_e, x_e + SPLASH_W, zh, zp, "gravel")
    cover("terrain-bank-east-lawn", x_e + SPLASH_W, ka, zh, zp)
    soil("terrain-under-stair", ka, kb, bank(-0.3), ["-v"])
    soil("terrain-bank-far", kb, X1, bank(0.0), ["+u", "-v"])
    cover("terrain-bank-far-lawn", kb, X1, zh, zp)
    m.strip("garden-stair", sx0, sx1, [(under(zh), zh), (under(zp), zp)] + steps[-2::-1], "concrete", "hardscape", role="body", member="site")
    string = [(under(zh), zh), (under(zp), zp), (0.0, zp), (0.0, zp - GARDEN_STAIR_GOING), (TERRACE_Y + rise, zh)]
    for tag, x0, x1 in (("west", ka, sx0), ("east", sx1, kb)):
        m.strip("garden-stair-string-" + tag, x0, x1, string, "concrete", "hardscape", role="body", member="site")
    if L != 500:
        xr, top = sx1 + STRING_W / 2, zp - GARDEN_STAIR_GOING
        nose = lambda z: TERRACE_Y + rise + (z - zh) * rise / GARDEN_STAIR_GOING
        m.loft("garden-stair-handrail", [(xr, nose(z) + 0.9, z) for z in (zh, (zh + top) / 2, top)], HANDRAIL_D, mat="steel", region=None, bone="site", role="detail")
        if L in (50, 100):
            for k, z in enumerate((zh + 0.05, (zh + top) / 2, top - 0.05)):
                m.prism("garden-stair-post-%d" % k, [(xr - 0.02, z - 0.02), (xr + 0.02, z - 0.02), (xr + 0.02, z + 0.02), (xr - 0.02, z + 0.02)], nose(z), nose(z) + 0.9 - HANDRAIL_D / 2, "steel", region=None, bone="site", role="detail")
    pool_outer = [(px0, pz0), (px1, pz0), (px1, pz1), (px0, pz1)]
    inner = [(POOL_X[0], POOL_Z[0]), (POOL_X[1], POOL_Z[0]), (POOL_X[1], POOL_Z[1]), (POOL_X[0], POOL_Z[1])]
    m.prism("terrain-terrace", [(X0, daylight), (X1, daylight), (X1, zh), (X0, zh)], DATUM, soil_top, mat, cat="sub", region="terrain", role="ground", bone="site", holes=[pool_outer])
    m.prism("pool-bed", pool_outer, DATUM, pool_bottom, "gravel" if L != 500 else "lawn", cat="sub", region="terrain", role="ground", bone="site")
    soil("terrain-front", X0, X1, [(DATUM, zmin), (DATUM, daylight), (soil_top, daylight), (g(zmin) - lawn, zmin)], ["-u", "+u", "-v", "-w"])
    if lawn:
        m.strip("terrain-front-lawn", X0, X1, [(g(zmin) - lawn, zmin), (soil_top, daylight), (TERRACE_Y, daylight), (g(zmin), zmin)], "lawn", "terrain")
    zs = POOL_Z[0] - 1.2
    paved = [(PAVED_X[0], zs), (PAVED_X[1], zs), (PAVED_X[1], PAVED_WALK_Z), (kb, PAVED_WALK_Z), (kb, zh), (PAVED_X[0], zh)]
    grass = [(X0, daylight), (X1, daylight), (X1, zh), (kb, zh), (kb, PAVED_WALK_Z), (PAVED_X[1], PAVED_WALK_Z), (PAVED_X[1], zs), (PAVED_X[0], zs), (PAVED_X[0], zh), (X0, zh)]
    m.prism("terrace-lawn", grass, soil_top, TERRACE_Y, "lawn", region="terrain", role="ground", bone="site")
    m.prism("terrace-paving", paved, soil_top, TERRACE_Y, "paving", region="hardscape", role="ground", bone="site", holes=[pool_outer])
    water_top = TERRACE_Y - POOL_FREEBOARD
    floor_top = water_top - POOL_DEPTH + 0.15
    if L == 500:
        m.prism("pool-shell", pool_outer, pool_bottom, soil_top - 0.6, "concrete", region="hardscape", bone="site")
        m.prism("pool-wall", pool_outer, soil_top - 0.6, soil_top, "concrete", region="hardscape", bone="site", holes=[inner])
    else:
        m.prism("pool-floor", pool_outer, pool_bottom, floor_top, "concrete", region="hardscape", bone="site")
        m.prism("pool-wall", pool_outer, floor_top, soil_top, "concrete", region="hardscape", bone="site", holes=[inner])
        if L in (50, 100):
            for i in range(4):
                m.prism("pool-step-%d" % i, [(POOL_X[1] - 0.3 * (i + 1), POOL_Z[1] - 1.5), (POOL_X[1] - 0.3 * i, POOL_Z[1] - 1.5), (POOL_X[1] - 0.3 * i, POOL_Z[1]), (POOL_X[1] - 0.3 * (i + 1), POOL_Z[1])], floor_top, water_top - 0.15 - 0.25 * i, "concrete", cat="pool", region=None, bone="site")
    m.prism("pool-coping", pool_outer, soil_top, TERRACE_Y, "pavers" if L != 500 else "paving", region="hardscape", bone="site", holes=[inner])
    m.prism("pool-water", inner, floor_top if L != 500 else soil_top - 0.6, water_top, "water", region="pool-water", role="ground", bone="pool-water")
    ang = math.radians(BOXES["middle"]["ang"])
    ux, uz = math.cos(ang), math.sin(ang)

    def bands(direction, width, pitch, start):
        dx, dz = direction
        nx, nz = -dz, dx
        vals = [p[0] * nx + p[1] * nz for p in DECK_POLY]
        lo, hi = min(vals), max(vals)
        out, k = [], 0
        while lo + start + k * pitch < hi:
            a, b = lo + start + k * pitch, min(lo + start + k * pitch + width, hi)
            piece = clip(clip(DECK_POLY, nx, nz, b), -nx, -nz, -a)
            if piece:
                out.append(piece)
            k += 1
        return out

    if L == 50:
        for i, piece in enumerate(bands((ux, uz), BOARD_W, BOARD_W, 0.0)):
            m.prism("veranda-board-%02d" % i, piece, DECK_TOP - BOARD_T, DECK_TOP, "larch", region="veranda", bone="site")
        for i, piece in enumerate(bands((-uz, ux), JOIST_W, JOIST_PITCH, 0.05)):
            m.prism("veranda-joist-%02d" % i, piece, DECK_TOP - BOARD_T - JOIST_H, DECK_TOP - BOARD_T, "larch", region="veranda", bone="site")
        for i, piece in enumerate(bands((ux, uz), BEARER_W, 1.2, 0.05)):
            m.prism("veranda-bearer-%d" % i, piece, TERRACE_Y, DECK_TOP - BOARD_T - JOIST_H, "larch", region="veranda", bone="site")
    elif L == 100:
        m.prism("veranda-deck", DECK_POLY, DECK_TOP - BOARD_T - JOIST_H, DECK_TOP, "larch", region="veranda", bone="site")
        for i, piece in enumerate(bands((ux, uz), BEARER_W, 1.2, 0.05)):
            m.prism("veranda-bearer-%d" % i, piece, TERRACE_Y, DECK_TOP - BOARD_T - JOIST_H, "larch", region="veranda", bone="site")
    else:
        m.prism("veranda-deck", DECK_POLY, TERRACE_Y, DECK_TOP, "larch", region="veranda", bone="site")
    a, b = DECK_POLY[1], DECK_POLY[2]
    nx, nz = uz, -ux
    a, b = (a[0] - 0.05 * nx, a[1] - 0.05 * nz), (b[0] - 0.05 * nx, b[1] - 0.05 * nz)
    step = [(a[0] + 0.5 * ux, a[1] + 0.5 * uz), (b[0] - 0.5 * ux, b[1] - 0.5 * uz), (b[0] - 0.5 * ux + (STEP_GOING + 0.05) * nx, b[1] - 0.5 * uz + (STEP_GOING + 0.05) * nz), (a[0] + 0.5 * ux + (STEP_GOING + 0.05) * nx, a[1] + 0.5 * uz + (STEP_GOING + 0.05) * nz)]
    m.prism("veranda-step", step, TERRACE_Y, DECK_TOP - BOARD_T - JOIST_H, "larch", region="veranda", bone="site")
    x0, x1, z0, z1, y0, y1 = HEAT_PUMP
    m.prism("heat-pump", [(x0, z0), (x1, z0), (x1, z1), (x0, z1)], y0, y1, "steel-grey", region="heat-pump", bone="site")


def layers_of(L):
    """🥪️ The layers of an outer wall from outside to inside: id, from, to, material."""
    if L in (50, 100):
        return [("skin", 0.0, SKIN_T, "skin"), ("eps", SKIN_T, CORE_END, "eps"), ("inner-skin", CORE_END, WALL_T, "concrete")]
    return [("wall", 0.0, WALL_T, "skin")]


def side_openings(bx):
    out = {"S": [], "E": [], "N": [], "W": []}
    for k, (side, a, b, sill, head, kind, mull, room, lkind) in enumerate(OPENINGS[bx.name]):
        q0, q1 = bx.q_of(side, a, b)
        mq = sorted(bx.q_of(side, v, v)[0] for v in mull)
        out[side].append(dict(q0=q0, q1=q1, sill=sill, head=head, kind=kind, mull=mq, room=room, lkind=lkind, k=k, a=a, b=b))
    for side in out:
        out[side].sort(key=lambda o: o["q0"])
    return out


def world_dir(bx, d):
    return (d[0] * bx.c - d[1] * bx.sn, d[0] * bx.sn + d[1] * bx.c)


def beyond(name, fp, cantilever=True):
    """🌉️ The part of a footprint beyond the support line of the cantilever of a box, or the part behind it."""
    bx = BX[name]
    axis, val, sign = SUPPORT[name]
    a, b = (bx.c, bx.sn) if axis == "s" else (-bx.sn, bx.c)
    c = a * PIVOT[0] + b * PIVOT[1] + val
    k = -sign if cantilever else sign
    return clip(fp, a * k, b * k, c * k)


def over(bx, other, inset=0.0, inset_other=0.0):
    """🧩️ The pieces of the footprint of a box that lie outside the footprint of the box below or above it."""
    if abs(bx.ang - other.ang) < 1e-9:
        return [bx.rect(bx.s[0] + inset, bx.s[1] - inset, bx.t[0] + inset, other.t[0] + inset_other)]
    return minus(bx.foot(inset), other.foot(inset_other))


def frame_pt(name, frame, p):
    return BX["ground" if frame == "core" else name].w(*p)


def quad_on(a, b, half, e0=0.0, e1=0.0):
    """▭️ The rectangle about the line a-b, `half` to each side, lengthened by e0 and e1 at its ends."""
    ln = math.dist(a, b)
    d = ((b[0] - a[0]) / ln, (b[1] - a[1]) / ln)
    n = (-d[1], d[0])
    return [(a[0] - e0 * d[0] - half * n[0], a[1] - e0 * d[1] - half * n[1]), (b[0] + e1 * d[0] - half * n[0], b[1] + e1 * d[1] - half * n[1]),
            (b[0] + e1 * d[0] + half * n[0], b[1] + e1 * d[1] + half * n[1]), (a[0] - e0 * d[0] + half * n[0], a[1] - e0 * d[1] + half * n[1])]


def side_is_cantilever(bx, side):
    if bx.name not in SUPPORT:
        return False
    axis, val, sign = SUPPORT[bx.name]
    return (axis == "s" and side == ("E" if sign > 0 else "W")) or (axis == "t" and side == ("N" if sign > 0 else "S"))


def below_of(name):
    return BX[ORDER[ORDER.index(name) - 1]] if name != "cellar" else None


def above_of(name):
    """📦️ The turned box that takes the place of the head of the walls and of the roof below its footprint."""
    return BX[ORDER[ORDER.index(name) + 1]] if name in ("ground", "middle") else None


def run_over(bx, side, depth, fp):
    """📏️ The stretch of the line at a depth of an outer wall that lies inside a convex footprint, measured along the wall."""
    o, d, n, length = bx.side(side)
    p, q = (bx.w(o[0] + u * d[0] + depth * n[0], o[1] + u * d[1] + depth * n[1]) for u in (0, length))
    stops = [0.0] + sorted(x[0] * length for i in range(len(fp)) for x in [seg_x(p, q, fp[i], fp[(i + 1) % len(fp)])] if x) + [length]
    mid = lambda a, b: (p[0] + (a + b) / 2 / length * (q[0] - p[0]), p[1] + (a + b) / 2 / length * (q[1] - p[1]))
    runs = [(a, b) for a, b in zip(stops, stops[1:]) if b - a > 1e-6 and within(mid(a, b), fp)]
    return (runs[0][0], runs[-1][1]) if runs else None


def without(fp, hole):
    """🕳️ A footprint without the stair well or the beam round it: a hole where it lies inside, a notch where it reaches an outer wall. Returns (outline, holes)."""
    if all(within(p, fp) and edge_distance(p, fp) > 1e-3 for p in hole):
        return [(fp, [hole])]
    c = centroid(hole)
    if not within(c, fp):
        return [(fp, [])]
    return [(piece, []) for piece in minus(fp, hole)]


def beside(bx, below, inset):
    """🌉️ The parts of the footprint of a box, `inset` within its edge, that do not lie over the rooms of the box below: its soffits."""
    if abs(bx.ang - below.ang) < 1e-9:
        return [bx.rect(bx.s[0] + inset, bx.s[1] - inset, bx.t[0] + inset, below.t[0] + WALL_T)]
    return minus(bx.foot(inset), below.foot(WALL_T))


def member_of(name, fp):
    """⚖️ The member a slab belongs to: the cantilever where most of it lies beyond the support."""
    return CANT[name] if name in CANT and abs(area(beyond(name, fp) or [(0, 0)] * 3)) > abs(area(fp)) / 2 else "house"


def pipe_head():
    """🟣️ Where the violet pipe hangs: under the axis of the valley wall of the top box, over the middle of the valley wall of the ground-floor box."""
    top, g = BX["top"], BX["ground"]
    (a, b), (c, d) = ((bx.w(bx.s[0], bx.t[0] + off), bx.w(bx.s[1], bx.t[0] + off)) for bx, off in ((top, WALL_T / 2), (g, RAIL_IN)))
    t = seg_x(a, b, c, d)[0]
    return (a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]))


def solid_blocks(name, side):
    """🧱️ The solid concrete between the two skins of a wall: the edge beam inside the slab where a turned box stands on the box below, the block that holds the head of the violet pipe and the block over the entrance column. Returns (id, from, to, bottom, top) along the wall."""
    bx, below, out = BX[name], below_of(name), []
    low, high = bx.ffl - SLAB_T + SKIN_T, bx.ffl - shell.FLOOR_FINISH - shell.INNER
    if name in ("middle", "top") and side in "SN":
        runs = [run_over(bx, side, depth, below.foot(0)) for depth in (SKIN_T, CORE_END)]
        out.append(("%s-edge-beam-%s" % (name, side.lower()), max(SKIN_T, *(r[0] for r in runs)), min(bx.side(side)[3] - SKIN_T, *(r[1] for r in runs)), low, high))
    for box, face, point, y0, y1 in (("top", "S", pipe_head(), low, high), ("middle", "N", entrance_column(), low, high)):
        if (box, face) == (name, side):
            s = bx.local(*point)[0]
            q = bx.q_of(side, s, s)[0]
            out.append(("%s-bearing-%s" % (name, side.lower()), q - 0.25, q + 0.25, y0, y1))
    return out


def build_walls(m, name):
    """🥪️ The outer walls of a box from the lower skin of its floor to the top of its parapet, one solid per layer and side: the skin of the long sides runs through at the corners, that of the short sides butts against it, EPS and inner skin butt behind it. Where the box above takes the place of the parapet the head is notched along its edge."""
    L, bx = m.L, BX[name]
    fine = L in (50, 100)
    foot = bx.ffl - SLAB_T + (SKIN_T if fine and name != "cellar" else 0.0)
    head = (bx.top + (PARAPET_H if name == "top" else KERB_UP) + (CAP_T if L == 500 else 0.0)) if bx.roof else bx.ceil
    above, ops = above_of(name), side_openings(bx)
    for side in "SENW":
        o, d, n, length = bx.side(side)
        region, member = bx.region(side), CANT[name] if side_is_cantilever(bx, side) else "house"
        blocks = solid_blocks(name, side) if fine else []
        for lname, d0, d1, mat in layers_of(L):
            qa, qb = (d0, length - d0) if side in "SN" else (d1, length - d1)
            grow = LINING_T if mat == "eps" else 0.0
            holes = [(p["q0"] - grow, p["q1"] + grow, bx.ffl + p["sill"] - grow, bx.ffl + p["head"] + grow) for p in ops[side]]
            notches, seen = [], []
            if above:
                runs = [run_over(bx, side, depth, above.foot(0)) for depth in (d0, d1)]
                if any(runs):
                    notches = [(max(qa, min(r[0] for r in runs if r) - 0.02), min(qb, max(r[1] for r in runs if r) + 0.02), bx.ceil, head)]
                    seen = [(max(qa, runs[0][0]), min(qb, runs[0][1]), bx.ceil, head)] if runs[0] else []
            if mat == "eps":
                holes += [b[1:] for b in blocks]
            base = "%s-%s-%s" % (name, side.lower(), lname)
            m.panel(base, bx.w(*o), world_dir(bx, d), qa, qb, d0, d1, foot + (shell.INNER if fine and name == "cellar" and d0 else 0.0), head, mat, holes, notches, seen, region=region, layer=lname if fine else None, member=member if mat != "eps" else None, storey=name)
            for a, b, y0, y1 in notches:
                for i, piece in enumerate(minus(bx.quad(side, a, b, d0, d1, False), above.foot(0))):
                    m.prism("%s-wedge-%d" % (base, i), piece, y0, y1, mat, region=region, layer=lname if fine else None, storey=name)
        for sid, a, b, y0, y1 in blocks:
            m.prism(sid, bx.quad(side, a, b, SKIN_T, CORE_END, False), y0, y1, "concrete", cat="int", member="house", storey=name)
        for op in ops[side]:
            build_infill(m, bx, side, op["k"], op, region)
            if fine:
                y0, y1 = bx.ffl + op["sill"], bx.ffl + op["head"]
                m.panel("%s-%s-opening-%d-lining" % (name, side.lower(), op["k"]), bx.w(*o), world_dir(bx, d), op["q0"] - LINING_T, op["q1"] + LINING_T, SKIN_T, CORE_END, y0 - LINING_T, y1 + LINING_T, "skin", [(op["q0"], op["q1"], y0, y1)], region=region, layer="skin", storey=name)
            if L == 50 and op["kind"] == "loggia":
                m.prism("%s-loggia-sill" % name, bx.quad(side, op["q0"], op["q1"], 0.0, WALL_T, False), bx.ffl, bx.ffl + 0.03, "aluminium", region="roof", layer="roof-finish", storey=name)
        if bx.roof and L != 500:
            quad = bx.quad(side, 0, length, 0, WALL_T)
            if name == "ground" and side in "SE":
                (a, _, b), arc = (corner := terrace_corner(L))[:3], corner[3:]
                half = len(arc) // 2
                quad = quad[:2] + arc[half:] + [a] + quad[3:] if side == "S" else quad[:3] + [b] + arc[:half + 1]
            for i, piece in enumerate(minus(quad, above.foot(0)) if above else [quad]):
                m.prism("%s-%s-cap-%d" % (name, side.lower(), i), piece, head, head + CAP_T, "aluminium", region="roof", layer="roof-finish" if fine else None, storey=name)


def webbed(bx, piece, tag):
    """🦴️ A field of a ribbed slab divided at the webs along the box: (id, footprint, whether it is a web)."""
    line = lambda sign, s: (sign * bx.c, sign * bx.sn, sign * (bx.c * PIVOT[0] + bx.sn * PIVOT[1] + s))
    out, start = [], bx.s[0]
    for i, s in enumerate(WEB_S):
        half = (CORE_WALL if s == -1.65 else WEB_T) / 2
        out += [("%s-eps-%d" % (tag, i), clip(clip(piece, *line(-1, start)), *line(1, s - half)), False), ("%s-web-%d" % (tag, i), clip(clip(piece, *line(-1, s - half)), *line(1, s + half)), True)]
        start = s + half
    return out + [("%s-eps-%d" % (tag, len(WEB_S)), clip(piece, *line(-1, start)), False)]


def floor_core(name):
    """🥪️ The filling between the two skins of a floor: EPS, the concrete beam round the stair well that hands the load of the stair walls down, and in the ground-floor box the webs over the veranda and the beam under its middle wall."""
    bx = BX[name]
    inner = bx.foot(WALL_T)
    if name == "cellar":
        return [("cellar-floor-eps", inner, [], False)]
    beam = [("%s-floor-well-beam-%d" % (name, i), fp, holes, True) for i, (fp, holes) in enumerate(without(inter(inner, WELL_BEAM), WELL_REACH if name == "ground" else WELL))]
    if name == "ground":
        (s0, s1), t0, t1 = (bx.s[0] + WALL_T, bx.s[1] - WALL_T), bx.t[0] + WALL_T, bx.t[1] - WALL_T
        cut, east = SUPPORT["ground"][1], WELL_BEAM_S[1]
        fields = webbed(bx, bx.rect(s0, s1, t0, cut), "ground-floor-cantilever") + webbed(bx, bx.rect(s0, s1, cut, CORE_T[0]), "ground-floor-back")
        fields += [("ground-floor-eps-west", bx.rect(s0, CORE_S[0], CORE_T[0], t1), False), ("ground-floor-beam", bx.rect(east, s1, CORE_T[0], -1.1), True), ("ground-floor-eps-east", bx.rect(east, s1, -1.1, t1), False)]
        return beam + [(sid, fp, [], solid) for sid, fp, solid in fields]
    return beam + [("%s-floor-eps-%s" % (name, tag), fp, holes, False) for tag, part in (("back", beyond(name, inner, False)), ("cantilever", beyond(name, inner))) for fp, holes in without(part, WELL_BEAM)]


def build_floor(m, name):
    """🍞️ The floor of a box between its inner skins: lower skin, EPS, upper skin and finish. The lower skin runs from outer face to outer face under the walls: pigmented wherever it is the soffit, fair-faced as the ceiling of the rooms below; that of the cellar runs under the walls to their outer skin."""
    L, bx, below = m.L, BX[name], below_of(name)
    base, inner = bx.ffl - SLAB_T, bx.foot(WALL_T)
    well = WELL_REACH if name == "ground" else WELL
    rooms = lambda fp: without(inter(fp, below.foot(WALL_T)), WELL_REACH if name in ("ground", "middle") else WELL)
    if L not in (50, 100):
        if below is None:
            m.prism("cellar-floor-slab", inner, base, bx.ffl, "concrete", cat="int", member="house", storey=name)
            return
        for i, piece in enumerate(beside(bx, below, WALL_T)):
            m.prism("%s-soffit-%d" % (name, i), piece, base, bx.ffl, "skin", region="soffit", member=member_of(name, piece), storey=name)
        for i, (fp, holes) in enumerate(rooms(inner)):
            m.prism("%s-floor-slab-%d" % (name, i), fp, base, bx.ffl, "concrete", cat="int", holes=holes, member="house", storey=name)
        return
    (_, u0, u1), (_, c0, c1), (_, v0, v1), (_, f0, f1) = shell.slab(base, bx.ffl)
    if below is None:
        m.prism("cellar-floor-under", bx.foot(SKIN_T), u0, u1, "concrete", cat="int", member="house", storey=name)
        m.prism("cellar-floor-over", inner, v0, v1, "concrete", cat="int", member="house", storey=name)
    else:
        soffits = [(bx.foot(0), [below.foot(WALL_T)])] if abs(bx.ang - below.ang) < 1e-9 else [(fp, []) for fp in beside(bx, below, 0.0)]
        for i, (fp, holes) in enumerate(soffits):
            open_air = max(minus(fp, below.foot(0)), key=lambda q: abs(area(q))) if not holes else None
            m.prism("%s-soffit-skin-%d" % (name, i), fp, u0, u1, "skin", region="soffit", layer="soffit-skin", holes=holes, member=CANT[name] if holes else member_of(name, fp), storey=name, seen=open_air)
        for i, (fp, holes) in enumerate(rooms(bx.foot(0))):
            m.prism("%s-floor-under-%d" % (name, i), fp, u0, u1, "concrete", cat="int", holes=holes, member="house", storey=name)
        for tag, part in (("back", beyond(name, inner, False)), ("cantilever", beyond(name, inner))):
            for fp, holes in without(part, well):
                m.prism("%s-floor-over-%s" % (name, tag), fp, v0, v1, "concrete", cat="int", region="soffit" if tag == "cantilever" else None, layer="soffit-upper-skin" if tag == "cantilever" else None, holes=holes, member=CANT[name] if tag == "cantilever" else "house", storey=name)
    for sid, fp, holes, solid in floor_core(name):
        reach = "cantilever" in sid
        m.prism(sid, fp, c0, c1, "concrete" if solid else "eps", cat="int", region="soffit" if reach and not solid else None, layer="soffit-eps" if reach and not solid else None, holes=holes, member=(CANT[name] if reach else "house") if solid else None, storey=name)
    if name == "middle":
        half = LOGGIA_HALF[L]
        (s0, s1), (t0, t1) = (bx.s[0] + WALL_T, bx.s[1] - WALL_T), (bx.t[0] + WALL_T, bx.t[1] - WALL_T)
        m.prism("middle-floor-finish", bx.rect(s0, LOGGIA_S - half, t0, t1), f0, f1, "screed", cat="int", holes=[WELL], storey=name)
        m.prism("middle-loggia-threshold", bx.rect(LOGGIA_S - half, LOGGIA_S + half, t0, t1), f0, f1, "aluminium", region="glazing", storey=name)
        m.prism("middle-loggia-deck", bx.rect(LOGGIA_S + half, s1, t0, t1), f0, f1, "pavers", region="roof", layer="roof-finish", storey=name)
    else:
        for fp, holes in without(inner, well) if name != "cellar" else [(inner, [])]:
            m.prism("%s-floor-finish" % name, fp, f0, f1, "screed", cat="int", holes=holes, storey=name)


def build_roof(m, name):
    """🏔️ The roof of a box where no box stands on it: lower skin as the ceiling, EPS, upper skin, membrane with gravel or the pavers of the roof terrace. The roof of the ground-floor box hangs with its webs on the bridge wall that crosses it."""
    L, bx, above = m.L, BX[name], above_of(name)
    for i, piece in enumerate(minus(bx.foot(WALL_T), above.foot(0)) if above else [bx.foot(WALL_T)]):
        terrace = above is not None and abs(area(piece)) >= 8.0
        finish, member = "pavers" if terrace else "roof-gravel", member_of(name, piece)
        tag = "%s-%s-%d" % (name, "terrace" if terrace else "roof", i)
        if L not in (50, 100):
            m.prism(tag, piece, bx.ceil, bx.top, finish, region="roof", member=member, storey=name)
            continue
        (_, u0, u1), (_, c0, c1), (_, v0, v1), (_, f0, f1) = shell.slab(bx.ceil, bx.top, True)
        m.prism(tag + "-under", piece, u0, u1, "concrete", cat="int", region="roof", layer="roof-skins", member=member, storey=name)
        for sid, fp, solid in webbed(bx, piece, tag) if name == "ground" and terrace else [(tag + "-eps", piece, False)]:
            m.prism(sid, fp, c0, c1, "concrete" if solid else "eps", cat="int", region=None if solid else "roof", layer=None if solid else "roof-eps", member=member if solid else None, storey=name)
        m.prism(tag + "-over", piece, v0, v1, "concrete", cat="int", region="roof", layer="roof-skins", member=member, storey=name)
        if name == "ground" and terrace:
            corner = terrace_corner(L)
            at = next(k for k, q in enumerate(piece) if math.dist(q, corner[1]) < 1e-6)
            piece = ccw(piece)[:at] + [corner[0]] + corner[:2:-1] + [corner[2]] + ccw(piece)[at + 1:]
        m.prism("%s-%s" % (tag, finish), piece, f0, f1, finish, region="roof", layer="roof-finish", storey=name)


def build_box(m, name):
    if name == "middle":
        build_loggia(m)
    build_walls(m, name)
    build_floor(m, name)
    if BX[name].roof:
        build_roof(m, name)
    if m.L != 500:
        build_interior(m, name)


def bearing_wall(m, sid, a, d, ln, th, y0, y1, openings, storey):
    """🧱️ A bearing wall inside the house: two concrete skins on an EPS core, closed with concrete at both ends and lined round its doors."""
    if m.L not in (50, 100):
        m.panel(sid, a, d, 0.0, ln, -th / 2, th / 2, y0, y1, "concrete", openings, cat="int", member="house", storey=storey)
        return
    t, half = INNER_WALL[0], th / 2
    lined = [(q0 - LINING_T, q1 + LINING_T, ya, yb + LINING_T) for q0, q1, ya, yb in openings]
    for tag, d0, d1 in (("a", -half, t - half), ("b", half - t, half)):
        m.panel("%s-skin-%s" % (sid, tag), a, d, 0.0, ln, d0, d1, y0, y1, "concrete", openings, cat="int", member="house", storey=storey)
    m.panel(sid + "-eps", a, d, t, ln - t, t - half, half - t, y0, y1, "eps", lined, cat="int", storey=storey)
    for tag, q0, q1 in (("start", 0.0, t), ("end", ln - t, ln)):
        m.panel("%s-%s" % (sid, tag), a, d, q0, q1, t - half, half - t, y0, y1, "concrete", cat="int", storey=storey)
    for i, ((q0, q1, ya, yb), hole) in enumerate(zip(lined, openings)):
        m.panel("%s-lining-%d" % (sid, i), a, d, q0, q1, t - half, half - t, ya, yb, "concrete", [hole], cat="int", storey=storey)


def build_interior(m, name):
    """🚪️ The inner walls with their door openings, the door leaves and frames, the furniture and the equipment of a storey."""
    L, bx = m.L, BX[name]
    ffl, ceil = bx.ffl, bx.ceil
    host = {}
    for wid, frame, p0, p1, th, mat in WALLS[name]:
        a, b = frame_pt(name, frame, p0), frame_pt(name, frame, p1)
        ln = math.dist(a, b)
        d = ((b[0] - a[0]) / ln, (b[1] - a[1]) / ln)
        openings = []
        for did, kind, rooms, q0, q1, head, hinge, into in DOORS[name]:
            u = [((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1], abs((p[0] - a[0]) * d[1] - (p[1] - a[1]) * d[0])) for p in (bx.w(*q0), bx.w(*q1))]
            if kind in ("door", "passage") and max(v[1] for v in u) < 0.02 and min(v[0] for v in u) > -0.01 and max(v[0] for v in u) < ln + 0.01:
                openings.append((min(v[0] for v in u), max(v[0] for v in u), ffl, ffl + head))
                host[did] = th
        if mat == "concrete":
            bearing_wall(m, "%s-%s" % (name, wid), a, d, ln, th, ffl, ceil, openings, name)
        else:
            m.panel("%s-%s" % (name, wid), a, d, 0.0, ln, -th / 2, th / 2, ffl, ceil, mat, openings, cat="int", storey=name)
    if L not in (50, 100):
        return
    for did, kind, rooms, q0, q1, head, hinge, into in DOORS[name]:
        if kind != "door":
            continue
        a, b = bx.w(*q0), bx.w(*q1)
        jamb, ln = 0.03, math.dist(a, b)
        m.prism("%s-%s-leaf" % (name, did), quad_on(a, b, LEAF_T / 2, -jamb, -jamb), ffl, ffl + head - jamb, "joinery", cat="int", role="detail", storey=name)
        if L == 50:
            m.prism("%s-%s-frame-0" % (name, did), quad_on(a, b, host[did] / 2 + 0.01, 0.0, jamb - ln), ffl, ffl + head, "joinery", cat="int", role="detail", storey=name)
            m.prism("%s-%s-frame-1" % (name, did), quad_on(a, b, host[did] / 2 + 0.01, jamb - ln, 0.0), ffl, ffl + head, "joinery", cat="int", role="detail", storey=name)
            m.prism("%s-%s-frame-head" % (name, did), quad_on(a, b, host[did] / 2 + 0.01, -jamb, -jamb), ffl + head - jamb, ffl + head, "joinery", cat="int", role="detail", storey=name)
    furnish(m, name)


def fixture_parts(name, f):
    """🛋️ A piece of furniture or equipment as its parts: tag, rectangle in the frame of the box, bottom and top above the floor, material. The back of a seat, the head of a bed and the cistern of a toilet stand on the side nearest a wall of the room; chairs turn their back away from their table."""
    fid, kind, room, s0, s1, t0, t1, h, mat = f
    outline = next(r[4] for r in ROOMS[name] if r[0] == room)
    mids = {"s0": (s0, (t0 + t1) / 2), "s1": (s1, (t0 + t1) / 2), "t0": ((s0 + s1) / 2, t0), "t1": ((s0 + s1) / 2, t1)}
    long_ = ("t0", "t1") if s1 - s0 >= t1 - t0 else ("s0", "s1")
    short = ("s0", "s1") if long_[0] == "t0" else ("t0", "t1")
    near = lambda sides: min(sides, key=lambda k: edge_distance(mids[k], outline))

    def strip(side, d, lo=0.0):
        return {"s0": (s0 + lo, s0 + lo + d, t0, t1), "s1": (s1 - lo - d, s1 - lo, t0, t1), "t0": (s0, s1, t0 + lo, t0 + lo + d), "t1": (s0, s1, t1 - lo - d, t1 - lo)}[side]

    def legs(top, d=0.05, inset=0.04):
        return [("-leg-%d" % i, (a, a + d, b, b + d), 0.0, top, mat) for i, (a, b) in enumerate(((s0 + inset, t0 + inset), (s1 - inset - d, t0 + inset), (s1 - inset - d, t1 - inset - d), (s0 + inset, t1 - inset - d)))]

    full = (s0, s1, t0, t1)
    if kind in ("sofa", "armchair"):
        back = near(long_ if kind == "sofa" else list(mids))
        ends = short if back in long_ else long_
        return [("-seat", full, 0.0, 0.42, mat), ("-back", strip(back, 0.2), 0.42, h, mat)] + [("-arm-%d" % i, strip(e, 0.15), 0.42, 0.6, mat) for i, e in enumerate(ends)]
    if kind == "bed":
        head = near(short)
        a, b, c, d = strip(head, 0.4, 0.12)
        wide = (t1 - t0) if head in ("s0", "s1") else (s1 - s0)
        n = 2 if wide >= 1.4 else 1
        pillows = [("-pillow-%d" % i, (a, b, c + 0.08 + i * (d - c) / n, c + (i + 1) * (d - c) / n - 0.08) if head in ("s0", "s1") else (a + 0.08 + i * (b - a) / n, a + (i + 1) * (b - a) / n - 0.08, c, d), 0.5, 0.6, "fabric") for i in range(n)]
        return [("-frame", full, 0.0, 0.3, "joinery"), ("-mattress", full, 0.3, 0.5, "fabric"), ("-head", strip(head, 0.06), 0.5, 0.95, "joinery")] + pillows
    if kind in ("table", "desk", "other"):
        return [("-top", full, h - 0.04, h, mat)] + legs(h - 0.04)
    if kind == "chair":
        tops = [g for g in FIXTURES[name] if g[2] == room and g[1] in ("table", "desk", "island")]
        seat = [("-seat", full, min(h, 0.45) - 0.04, min(h, 0.45), mat)] + legs(min(h, 0.45) - 0.04, 0.035, 0.02)
        if h > 0.5 or not tops:
            return [("-seat", full, h - 0.04, h, mat)] + legs(h - 0.04, 0.035, 0.02)
        c = min((((g[3] + g[4]) / 2, (g[5] + g[6]) / 2) for g in tops), key=lambda p: math.dist(p, ((s0 + s1) / 2, (t0 + t1) / 2)))
        back = max(mids, key=lambda k: math.dist(mids[k], c))
        return seat + [("-back", strip(back, 0.04), 0.45, 0.85, mat)]
    if kind in ("kitchen-run", "island") and h < 1.5:
        return [("-plinth", (s0 + 0.05, s1 - 0.05, t0 + 0.05, t1 - 0.05), 0.0, 0.1, mat), ("-carcass", full, 0.1, h - 0.04, mat), ("-worktop", full, h - 0.04, h, "concrete")]
    if kind == "toilet":
        wall = near(short)
        return [("-cistern", strip(wall, 0.14), 0.0, 1.1, "partition"), ("-bowl", {"s0": (s0 + 0.14, s1, t0, t1), "s1": (s0, s1 - 0.14, t0, t1), "t0": (s0, s1, t0 + 0.14, t1), "t1": (s0, s1, t0, t1 - 0.14)}[wall], 0.1, h, mat)]
    if kind == "basin":
        return [("-vanity", full, 0.3, h - 0.06, "joinery"), ("-bowl", full, h - 0.06, h, mat)]
    if kind == "bath":
        return [("-floor", full, 0.0, 0.12, mat), ("-rim", full, 0.12, h, mat, (s0 + 0.08, s1 - 0.08, t0 + 0.08, t1 - 0.08))]
    if kind == "bench" and h < 0.6:
        return [("-top", full, h - 0.04, h, mat), ("-side-0", strip(short[0], 0.04), 0.0, h - 0.04, mat), ("-side-1", strip(short[1], 0.04), 0.0, h - 0.04, mat)]
    return [("", full, 0.0, h, mat)]


def furnish(m, name):
    """🛋️ The furniture and equipment of a storey: in its parts at 1:50, one block a piece at 1:100."""
    bx = BX[name]
    for f in FIXTURES[name]:
        fid, kind, h, mat = f[0], f[1], f[7], f[8]
        if m.L != 50:
            m.prism(fid, disc(bx.w((f[3] + f[4]) / 2, (f[5] + f[6]) / 2), (f[4] - f[3]) / 2) if kind == "tank" else bx.rect(*f[3:7]), bx.ffl, bx.ffl + h, mat, cat="int", role="detail", part="fixture", storey=name)
            continue
        if kind == "tank":
            m.prism(fid, disc(bx.w((f[3] + f[4]) / 2, (f[5] + f[6]) / 2), (f[4] - f[3]) / 2), bx.ffl, bx.ffl + h, mat, cat="int", role="detail", storey=name)
            continue
        for part in fixture_parts(name, f):
            tag, r, y0, y1, pm = part[:5]
            m.prism(fid + tag, bx.rect(*r), bx.ffl + y0, bx.ffl + y1, pm, cat="int", role="detail", part="fixture", storey=name, holes=[bx.rect(*part[5])] if len(part) > 5 else None)


def stair_steps(name):
    """🪜️ Risers and rise of the stair that starts on a storey."""
    rise = BX[ORDER[ORDER.index(name) + 1]].ffl - BX[name].ffl
    n = round(rise / 0.172)
    return n, rise / n


def build_stairs(m):
    """🪜️ The one stair of the house: per storey two flights about a spine wall with a half landing, each tread a solid, handrails on the core walls."""
    L, g = m.L, BX["ground"]
    group = 1 if L in (50, 100) else 3
    waist = 0.14
    mouth, turn = STAIR_S[1], STAIR_S[0] + STAIR_TURN
    lanes = ((STAIR_T[0], STAIR_T[0] + LANE_W), (STAIR_T[1] - LANE_W, STAIR_T[1]))
    for name in ORDER[:-1]:
        bx, up = BX[name], BX[ORDER[ORDER.index(name) + 1]]
        n, R = stair_steps(name)
        na, nb = STAIR_FIRST, n - STAIR_FIRST
        for flight, count in (("a", na), ("b", nb)):
            i = 1
            while i <= count - 1:
                j = min(i + group - 1, count - 1)
                s0, s1 = (mouth - j * STAIR_GOING, mouth - (i - 1) * STAIR_GOING) if flight == "a" else (turn + (i - 1) * STAIR_GOING, turn + j * STAIR_GOING)
                ytop = bx.ffl + (j if flight == "a" else na + j) * R
                m.prism("%s-stair-%s-%02d" % (name, flight, i), g.rect(s0, s1, *lanes[0 if flight == "a" else 1]), ytop - R * (j - i + 1) - waist, ytop, "concrete", cat="int", storey=name, member="house")
                i = j + 1
        m.prism("%s-stair-landing" % name, g.rect(STAIR_S[0], turn, STAIR_T[0], STAIR_T[1]), bx.ffl + na * R - 0.20, bx.ffl + na * R, "concrete", cat="int", storey=name, member="house")
        head = turn + (nb - 1) * STAIR_GOING
        if mouth - head > 1e-6:
            m.prism("%s-stair-head" % name, g.rect(head, mouth, *lanes[1]), up.ffl - SLAB_T, up.ffl, "concrete", cat="int", storey=name, member="house")
        if L in (50, 100):
            for flight, t, s0, s1, y0, y1 in (("a", STAIR_T[0] + 0.06, mouth, turn, bx.ffl, bx.ffl + (na - 1) * R), ("b", STAIR_T[1] - 0.06, turn, head, bx.ffl + na * R, bx.ffl + (n - 1) * R)):
                (xa, za), (xb, zb) = g.w(s0, t), g.w(s1, t)
                m.loft("%s-stair-handrail-%s" % (name, flight), [(xa, y0 + 0.95, za), ((xa + xb) / 2, (y0 + y1) / 2 + 0.95, (za + zb) / 2), (xb, y1 + 0.95, zb)], HANDRAIL_D, mat="steel", region=None, cat="int", role="detail", storey=name)
                for k, f in enumerate((1 / 6, 1 / 2, 5 / 6)):
                    sb, yb = s0 + f * (s1 - s0), y0 + f * (y1 - y0) + 0.95
                    m.prism("%s-stair-handrail-%s-bracket-%d" % (name, flight, k), g.rect(sb - 0.02, sb + 0.02, *sorted((t, STAIR_T[0 if flight == "a" else 1]))), yb - 0.06, yb, "steel", cat="int", role="detail", storey=name)
    m.prism("stair-spine", g.rect(SPINE_S[0], SPINE_S[1], -CORE_WALL / 2, CORE_WALL / 2), BX["cellar"].ffl, BX["top"].ffl + 1.0, "concrete", cat="int", member="house")
    m.prism("top-well-guard", g.rect(mouth - 0.1, mouth, STAIR_T[0], -CORE_WALL / 2), BX["top"].ffl, BX["top"].ffl + 1.0, "concrete", cat="int", storey="top")


def disc(c, r, n=16):
    return [(c[0] + r * math.cos(2 * math.pi * i / n), c[1] + r * math.sin(2 * math.pi * i / n)) for i in range(n)]


def build_infill(m, bx, side, k, op, region):
    """🪟️ The filling of an opening in the middle of its wall: one frame with its mullions, the panes and a metal sill in the reveal; without frames from 1:200."""
    L, name = m.L, bx.name
    if op["kind"] == "loggia":
        return
    q0, q1, ys, yh = op["q0"], op["q1"], bx.ffl + op["sill"], bx.ffl + op["head"]
    base = "%s-%s-opening-%d" % (name, side.lower(), k)
    pane = dict(region="glazing", role="glazing", storey=name)
    if L in (200, 500):
        g0, g1 = (0.16, 0.24) if L == 200 else (0.1, 0.3)
        if op["kind"] == "slider":
            ma, mb = op["mull"]
            for j, (a, b) in enumerate(((q0, ma), (mb, q1))):
                m.prism("%s-glass-%d" % (base, j), bx.quad(side, a, b, g0, g1, False), ys, yh, "triple-glazing", **pane)
            slider_leaf(m, bx, side, ma - 0.03, mb + 0.03, ys, yh, g1, g1 + (0.08 if L == 200 else 0.1), False)
        elif op["kind"] == "door":
            m.prism(base + "-leaf", bx.quad(side, q0, q1, g0, g1, False), ys, yh, "frame", region="glazing", storey=name)
        else:
            m.prism(base + "-glass", bx.quad(side, q0, q1, g0, g1, False), ys, yh, "triple-glazing", **pane)
        return
    fw = FRAME_SMALL if min(q1 - q0, yh - ys) <= SMALL else FRAME_W
    o, d, n, length = bx.side(side)
    posts = [(q0, q0 + fw)] + [(v - fw / 2, v + fw / 2) for v in op["mull"]] + [(q1 - fw, q1)]
    fields = [(a[1], b[0]) for a, b in zip(posts, posts[1:])]
    m.panel(base + "-frame", bx.w(*o), world_dir(bx, d), q0, q1, *FRAME_D, ys, yh, "frame", [(a, b, ys + fw, yh - fw) for a, b in fields], region="glazing", storey=name)
    if op["sill"] > 0:
        m.prism(base + "-sill", bx.quad(side, q0, q1, 0.0, FRAME_D[0], False), ys, ys + 0.02, "aluminium", region="glazing", storey=name)
    for i, (a, b) in enumerate(fields):
        if op["kind"] == "slider" and i == 1:
            slider_leaf(m, bx, side, a - 0.03, b + 0.03, ys + 0.03, yh - 0.03, FRAME_D[1], FRAME_D[1] + 0.05, True)
        elif op["kind"] == "door":
            m.prism(base + "-leaf", bx.quad(side, a, b, 0.17, 0.23, False), ys + fw, yh - fw, "frame", region="glazing", storey=name)
        else:
            m.prism("%s-glass-%d" % (base, i), bx.quad(side, a, b, *GLASS_D, False), ys + fw, yh - fw, "triple-glazing", **pane)


def panel_outline(q0, q1, y0, y1, openings):
    """🪟️ The face of a wall slab as one outline: openings that reach its foot or its head are notches of the outline, the others are holes."""
    foot = sorted(h for h in openings if h[2] <= y0 + 1e-6)
    head = sorted((h for h in openings if h[3] >= y1 - 1e-6 and h[2] > y0 + 1e-6), reverse=True)
    pts = [(q0, y0)]
    for a, b, ya, yb in foot:
        pts += [(a, y0), (a, yb), (b, yb), (b, y0)]
    pts += [(q1, y0), (q1, y1)]
    for a, b, ya, yb in head:
        pts += [(b, y1), (b, ya), (a, ya), (a, y1)]
    pts += [(q0, y1)]
    flat = lambda a, b, c: abs((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])) < 1e-9
    pts, i = dedupe(pts), 0
    while i < len(pts):
        if flat(pts[i - 1], pts[i], pts[(i + 1) % len(pts)]):
            pts.pop(i)
            pts, i = dedupe(pts), 0
        else:
            i += 1
    return pts, [[(a, ya), (b, ya), (b, yb), (a, yb)] for a, b, ya, yb in openings if ya > y0 + 1e-6 and yb < y1 - 1e-6]


def build_loggia(m):
    """🪟️ The loggia at the tip of the east cantilever: the glass front from floor to ceiling between posts, set back from the end of the box on its threshold, and the glass-plate railing in the open end."""
    L, bx = m.L, BX["middle"]
    ffl, ceil = bx.ffl, bx.ceil
    t0, t1 = LOGGIA_T
    half = LOGGIA_HALF[L]
    if L in (50, 100):
        fw = FRAME_W
        front = lambda a, b, d=half: bx.rect(LOGGIA_S - d, LOGGIA_S + d, a, b)
        posts = [(t0, t0 + fw)] + [(v - fw / 2, v + fw / 2) for v in LOGGIA_MULLIONS] + [(t1 - fw, t1)]
        for i, (a, b) in enumerate(posts):
            m.prism("middle-loggia-frame-post-%d" % i, front(a, b), ffl, ceil, "frame", region="glazing", storey="middle")
        for i in range(len(posts) - 1):
            m.prism("middle-loggia-glass-%d" % i, front(posts[i][1], posts[i + 1][0], (GLASS_D[1] - GLASS_D[0]) / 2), ffl, ceil, "triple-glazing", region="glazing", role="glazing", storey="middle")
    else:
        m.prism("middle-loggia-glass", bx.rect(LOGGIA_S - half, LOGGIA_S + half, t0, t1), ffl, ceil, "triple-glazing", region="glazing", role="glazing", storey="middle")
    edge = bx.s[1] - WALL_T / 2
    glass_run(m, "middle-loggia-railing", [bx.w(edge, t0), bx.w(edge, t1)], ffl + 0.03, ffl + LOGGIA_RAIL_H)


def goal_evidence(models):
    """🔎️ The measurements of the goal's cantilever type on the model: the glass share of the front face of the east cantilever, the panes of the small windows in its bridge walls, the glass plate of the loggia railing and the terrain beyond the footprint."""
    bx = BX["middle"]
    face = (bx.t[1] - bx.t[0]) * (bx.top + KERB_UP - (bx.ffl - SLAB_T))
    out = {"frontFaceM2": round(face, 2), "scales": {}}
    for L, m in models.items():
        sols = {s["id"]: s for s in m.solids}
        size = lambda s: sorted((max(v) - min(v) for v in zip(*[bx.local(x, z) for x, z in s["fp"]])), reverse=True) + [s["y1"] - s["y0"]]
        front = [s for i, s in sols.items() if i.startswith("middle-loggia-glass")]
        glass = sum(size(s)[0] * size(s)[2] for s in front)
        small = [s for i, s in sols.items() if re.match(r"middle-[sn]-opening-\d+-glass", i) and max(size(s)[0], size(s)[2]) <= 0.6 + EPS]
        rail = [s for i, s in sols.items() if i.startswith("middle-loggia-railing")]
        out["scales"][str(L)] = dict(frontGlassM2=round(glass, 2), frontGlassShare=round(glass / face, 3), frontGlassSolids=len(front), smallPanes=len(small),
                                     smallPaneMaxM=round(max((max(size(s)[0], size(s)[2]) for s in small), default=0.0), 3), railingGlassSolids=len(rail),
                                     railingGlassM=[round(size(rail[0])[0], 2), round(size(rail[0])[2], 2)] if rail else None, railingMaterial=rail[0]["mat"] if rail else None)
    pts = [p for n in ORDER for p in BX[n].foot(0)] + list(DECK_POLY) + [(POOL_X[0], POOL_Z[0]), (POOL_X[1], POOL_Z[1])]
    out["terrainBeyondFootprintM"] = dict(west=round(min(p[0] for p in pts) - PLOT_X[0], 2), east=round(PLOT_X[1] - max(p[0] for p in pts), 2), south=round(min(p[1] for p in pts) - PLOT_Z[0], 2), north=round(PLOT_Z[1] - max(p[1] for p in pts), 2))
    out["loggiaDepthM"] = round(bx.s[1] - WALL_T - LOGGIA_S - 0.05, 2)
    return out


SLIDER = {}


def slider_leaf(m, bx, side, qa, qb, ya, yb, d0, d1, framed):
    o = bx.quad(side, qa, qb, d0, d1, False)
    SLIDER.update(origin=(o[0][0], ya), travel=qb - qa - 0.06, q=(qa, qb), y=(ya, yb))
    if framed:
        fw = 0.05
        m.prism("slider-rail-bottom", bx.quad(side, qa, qb, d0, d1, False), ya, ya + fw, "frame", region="glazing", bone="slider", storey=bx.name)
        m.prism("slider-rail-top", bx.quad(side, qa, qb, d0, d1, False), yb - fw, yb, "frame", region="glazing", bone="slider", storey=bx.name)
        m.prism("slider-stile-0", bx.quad(side, qa, qa + fw, d0, d1, False), ya + fw, yb - fw, "frame", region="glazing", bone="slider", storey=bx.name)
        m.prism("slider-stile-1", bx.quad(side, qb - fw, qb, d0, d1, False), ya + fw, yb - fw, "frame", region="glazing", bone="slider", storey=bx.name)
        m.prism("slider-glass", bx.quad(side, qa + fw, qb - fw, d0, d1, False), ya + fw, yb - fw, "triple-glazing", region="glazing", role="glazing", bone="slider", storey=bx.name)
    else:
        m.prism("slider-glass", bx.quad(side, qa, qb, d0, d1, False), ya, yb, "triple-glazing", region="glazing", role="glazing", bone="slider", storey=bx.name)


def glass_run(m, sid, pts, y0, y1, bone="house"):
    """🪟️ Glass plates standing on their foot along a line."""
    th = {50: RAIL_GLASS_T, 100: RAIL_GLASS_T, 200: 0.032, 500: 0.08}[m.L]
    for i, (a, b) in enumerate(zip(pts, pts[1:])):
        m.prism("%s-%d" % (sid, i), quad_on(a, b, th / 2), y0, y1, "glass", region="railing-glass", role="glazing", bone=bone)


def meet(a, b, fp, into=0.0):
    """🎯️ Where the line from a towards b first enters a footprint, carried `into` metres further."""
    t = min(x[0] for i in range(len(fp)) for x in [seg_x(a, b, fp[i], fp[(i + 1) % len(fp)])] if x) + into / math.dist(a, b)
    return (a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]))


def pipe_corners():
    """🟣️ The corners of the one violet line: the head under the top box, the bend down into the handrail, the corner of the roof terrace and the wall of the middle box."""
    g, mid, top = BX["ground"], BX["middle"], BX["top"]
    head, corner = pipe_head(), g.w(g.s[1] - RAIL_IN, g.t[0] + RAIL_IN)
    wall, yr = meet(corner, g.w(g.s[1] - RAIL_IN, g.t[1]), mid.foot(0)), g.top + KERB_UP + CAP_T + 1.0
    return [(head[0], top.ffl - SLAB_T, head[1]), (head[0], yr, head[1]), (corner[0], yr, corner[1]), (wall[0], yr, wall[1])]


def terrace_corner(L):
    """🌙️ The inner edge of the parapet at the corner of the roof terrace, rounded about the centre of the bend of the pipe so that the glass under it stands on the parapet: the outline of the piece that fills the square corner, its thin tips cut off at the smallest feature of the scale."""
    g = BX["ground"]
    r, inner = PIPE_BEND - (WALL_T - RAIL_IN), (g.s[1] - WALL_T, g.t[0] + WALL_T)
    skip = {50: 1, 100: 2, 200: 2, 500: 3}[L]
    arc = [(inner[0] - r * (1 - math.sin(math.radians(a))), inner[1] + r * (1 - math.cos(math.radians(a)))) for a in (7.5 * k for k in range(skip, 13 - skip))]
    return [g.w(*q) for q in [(arc[0][0], inner[1]), inner, (inner[0], arc[-1][1])] + arc[::-1]]


def build_railings(m):
    """🟣️ The violet pipe and the glass guards of the two roof terraces: one bent line from its round plate on the middle box as the handrail along the east and the valley edge of the terrace, up in one bend and plumb into the head plate under the top box, which holds it. Glass stands under the handrail and, at the same height without a rail, on every other edge."""
    g, mid, top = BX["ground"], BX["middle"], BX["top"]
    corners = pipe_corners()
    line = shell.pipe_line(corners, [PIPE_BEND, PIPE_BEND], PIPE_STEP[m.L])
    assert not shell.pipe_faults(line, PIPE_D), shell.pipe_faults(line, PIPE_D)
    (x, soffit, z), yr, wall = corners[0], corners[1][1], corners[3]
    deck, plate = yr - 1.0, 0.02 if m.L in (50, 100) else 0.0
    m.loft("violet-pipe", [(x, soffit - plate, z)] + line[1:], PIPE_D)
    if plate:
        m.prism("violet-pipe-head", disc((x, z), PLATE_R), soffit - plate, soffit, "violet-steel", region="pipes")
        n = (-mid.sn, mid.c)
        m.loft("violet-pipe-wall-plate", [(wall[0] - k * plate * n[0], yr, wall[2] - k * plate * n[1]) for k in (1, 0.5, 0)], 2 * PLATE_R)
    if m.L == 50:
        for k in range(4):
            b = (x + 0.13 * math.cos(math.pi / 4 + k * math.pi / 2), z + 0.13 * math.sin(math.pi / 4 + k * math.pi / 2))
            m.prism("violet-pipe-head-bolt-%d" % k, disc(b, 0.018, 6), soffit - plate - 0.03, soffit - plate, "steel", region="pipes", role="detail")
    top_edge = yr - PIPE_D / 2
    west, valley, hill = g.s[0] + RAIL_IN, g.t[0] + RAIL_IN, g.t[1] - RAIL_IN
    bend = [(p[0], p[2]) for p in shell.pipe_line(corners, [PIPE_BEND, PIPE_BEND], 0.3) if abs(p[1] - yr) < 1e-6][1:-1]
    glass_run(m, "ground-terrace-glass-valley", [g.w(west, valley)] + bend + [meet(bend[-1], g.w(g.s[1] - RAIL_IN, g.t[1]), mid.foot(0), GROOVE)], deck, top_edge)
    glass_run(m, "ground-terrace-glass-west", [g.w(west, valley), g.w(west, hill), meet(g.w(west, hill), g.w(g.s[1], hill), mid.foot(0), GROOVE)], deck, top_edge)
    low = shell.slab(g.ceil, g.top, True)[3][1] if plate else g.top
    head = g.top + KERB_UP + (CAP_T if m.L == 500 else 0.0)
    m.prism("ground-parapet-corner", terrace_corner(m.L), low, head, "skin", region="roof", layer="roof-finish" if plate else None, storey="ground")
    (s0, s1), (t0, t1) = mid.s, mid.t
    south, east, north = mid.w(s1 - RAIL_IN, t0 + RAIL_IN), mid.w(s1 - RAIL_IN, t1 - RAIL_IN), mid.w(s0, t1 - RAIL_IN)
    deck = mid.top + KERB_UP + CAP_T
    glass_run(m, "middle-terrace-glass", [meet(south, mid.w(s0, t0 + RAIL_IN), top.foot(0), GROOVE), south, east, meet(east, north, top.foot(0), GROOVE)], deck, deck + 1.0 + PIPE_D / 2)


def build_supports(m):
    c = BX["cellar"]
    y1 = c.ffl - SLAB_T
    for i, (s, t) in enumerate([(c.s[0] + 1, c.t[0] + 1), (c.s[1] - 1, c.t[0] + 1), (c.s[1] - 1, c.t[1] - 1), (c.s[0] + 1, c.t[1] - 1)]):
        m.prism("foundation-%d" % i, c.rect(s - 0.6, s + 0.6, t - 0.6, t + 0.6), y1 - 0.4, y1, "concrete", cat="int", member="house", part="support", anchor="foundation-%d" % i)
    mid = BX["middle"]
    p = entrance_column()
    m.prism("entrance-column-footing", [(p[0] - 0.5, p[1] - 0.5), (p[0] + 0.5, p[1] - 0.5), (p[0] + 0.5, p[1] + 0.5), (p[0] - 0.5, p[1] + 0.5)], -1.0, -0.6, "concrete", cat="int", member="house")
    m.prism("entrance-column", disc(p, COLUMN_R), -0.6, mid.ffl - SLAB_T, "concrete", member="house")


def entrance_column():
    """🏛️ The round column beside the entrance: under the hill-side bridge wall of the middle box, in the line of the east wall of the ground-floor box."""
    g, mid = BX["ground"], BX["middle"]
    t = mid.t[1] - WALL_T / 2
    a, b = mid.w(mid.s[0], t), mid.w(mid.s[1], t)
    x = g.w(g.s[1] - WALL_T / 2, 0)[0]
    f = (x - a[0]) / (b[0] - a[0])
    return (x, a[1] + f * (b[1] - a[1]))


def build(scale):
    SLIDER.clear()
    m = Model(scale)
    build_terrain(m)
    for name in ORDER:
        build_box(m, name)
    if scale != 500:
        build_stairs(m)
    build_railings(m)
    build_supports(m)
    m.solids = [s for s in m.solids if s is not None]
    for s in m.solids:
        if s["member"] is None and s["bone"] in ("slider", "pool-water"):
            s["member"] = s["bone"]
        if s["member"] is None and s["bone"] == "site" and s["region"] in ("hardscape", "veranda", "heat-pump") and s["role"] == "body":
            s["member"] = "site"
    return m


# ---------------------------------------------------------------- volumes
BONE_ORIGIN = {}


def local_xy(sol, x, y):
    ox, oy = BONE_ORIGIN.get(sol["bone"], (0.0, 0.0))
    return x - ox, y - oy


def solid_json(sol):
    ox, oy = BONE_ORIGIN.get(sol["bone"], (0.0, 0.0))
    base = dict(id=sol["id"], bone=sol["bone"], material=sol["mat"], role=sol["role"], tone=sol["tone"])
    if sol["kind"] == "prism" and sol["panel"]:
        p = sol["panel"]
        outline, holes = panel_outline(p["q"][0], p["q"][1], sol["y0"], sol["y1"], p["open"] + p["notch"])
        turn_ = math.atan2(-p["d"][1], p["d"][0])
        base.update(kind="extrude", profile=[[r4(q), r4(y)] for q, y in outline], plane="xy")
        base["from"], base["to"] = r4(p["t"][0]), r4(p["t"][1])
        if holes:
            base["holes"] = [[[r4(q), r4(y)] for q, y in h] for h in holes]
        base["transform"] = dict(translation=[r4(p["o"][0]), 0, r4(p["o"][1])], rotation=[0, round(math.sin(turn_ / 2), 9), 0, round(math.cos(turn_ / 2), 9)])
    elif sol["kind"] == "prism":
        base.update(kind="extrude", profile=[[r4(z), r4(x - ox)] for x, z in sol["fp"]], plane="zx")
        base["from"], base["to"] = r4(sol["y0"] - oy), r4(sol["y1"] - oy)
        if sol["holes"]:
            base["holes"] = [[[r4(z), r4(x - ox)] for x, z in h] for h in sol["holes"]]
        if sol["sheet"]:
            base["sheet"] = True
    elif sol["kind"] == "strip":
        base.update(kind="extrude", profile=[[r4(y), r4(z)] for y, z in sol["prof"]], plane="yz")
        base["from"], base["to"] = r4(sol["x0"]), r4(sol["x1"])
        if sol.get("faces"):
            base["sectionFaces"] = sol["faces"]
    else:
        base.update(kind="loft", sections=[dict(at=[r4(x - ox), r4(y - oy), r4(z)], rx=r4(sol["r"]), ry=r4(sol["r"])) for x, y, z in sol["pts"]], capStart=True, capEnd=True)
    return base


def volume_json(m):
    body = [solid_json(s) for s in m.solids]
    thermal = []
    for s in m.solids:
        if s["region"]:
            t = dict(id="th-" + s["id"] if len(s["id"]) < 60 else "t-" + s["id"][:60], of=s["id"], region=s["region"])
            if s["layer"] and m.L in (50, 100):
                t["layer"] = s["layer"]
            thermal.append(t)
    structure = []
    for s in m.solids:
        if s["member"]:
            e = dict(id="st-" + s["id"] if len(s["id"]) < 60 else "s-" + s["id"][:60], of=s["id"], member=s["member"], part=s["part"])
            if s["part"] == "support":
                e["anchor"] = s["anchor"]
            structure.append(e)
    return body, thermal, structure


def sol_volume(s):
    if s["kind"] == "prism" and s["panel"]:
        p = s["panel"]
        return (p["t"][1] - p["t"][0]) * ((p["q"][1] - p["q"][0]) * (s["y1"] - s["y0"]) - sum((h[1] - h[0]) * (h[3] - h[2]) for h in p["open"] + p["notch"]))
    if s["kind"] == "prism":
        return (abs(area(s["fp"])) - sum(abs(area(h)) for h in s["holes"])) * (s["y1"] - s["y0"])
    if s["kind"] == "strip":
        return abs(area(s["prof"])) * (s["x1"] - s["x0"])
    return 0.0


def sol_centre(s):
    if s["kind"] == "prism":
        c = centroid(s["fp"])
        return (c[0], (s["y0"] + s["y1"]) / 2, c[1])
    if s["kind"] == "strip":
        c = centroid(s["prof"])
        centre = ((s["x0"] + s["x1"]) / 2, c[0], c[1])
        return centre if "turn" not in s else turned((centre[0], centre[2]), s["turn"])[:1] + (centre[1],) + turned((centre[0], centre[2]), s["turn"])[1:]
    n = len(s["pts"])
    return tuple(sum(p[k] for p in s["pts"]) / n for k in range(3))


def sol_bounds(s):
    if s["kind"] == "prism":
        xs, zs = [p[0] for p in s["fp"]], [p[1] for p in s["fp"]]
        return (min(xs), max(xs), s["y0"], s["y1"], min(zs), max(zs))
    if s["kind"] == "strip" and "turn" in s:
        foot = strip_foot(s)
        return (min(q[0] for q in foot), max(q[0] for q in foot), min(p[0] for p in s["prof"]), max(p[0] for p in s["prof"]), min(q[1] for q in foot), max(q[1] for q in foot))
    if s["kind"] == "strip":
        ys, zs = [p[0] for p in s["prof"]], [p[1] for p in s["prof"]]
        return (s["x0"], s["x1"], min(ys), max(ys), min(zs), max(zs))
    r = s["r"]
    return (min(p[0] for p in s["pts"]) - r, max(p[0] for p in s["pts"]) + r, min(p[1] for p in s["pts"]) - r, max(p[1] for p in s["pts"]) + r, min(p[2] for p in s["pts"]) - r, max(p[2] for p in s["pts"]) + r)


# ---------------------------------------------------------------- 2D
def turned(p, ang):
    """🧭️ A plan point (x, z) in the frame of a view turned by `ang` degrees about the vertical axis through the origin: (along the cut, across it)."""
    c, sn = math.cos(math.radians(ang)), math.sin(math.radians(ang))
    return (p[0] * c + p[1] * sn, -p[0] * sn + p[1] * c)


def loft_runs(s):
    """🪢️ A pipe cut where a level straight run meets a level bend, so that an elevation sorts every run by its own depth; any other solid as it is."""
    if s["kind"] != "loft" or len(s["pts"]) < 4:
        return [s]
    pts = s["pts"]
    level = [abs(a[1] - b[1]) < 1e-6 for a, b in zip(pts, pts[1:])]
    long_ = [math.dist(a, b) > 0.5 for a, b in zip(pts, pts[1:])]
    cuts = [0] + [i for i in range(1, len(pts) - 1) if level[i - 1] and level[i] and long_[i - 1] != long_[i]] + [len(pts) - 1]
    return [dict(s, id="%s-%d" % (s["id"], k) if k else s["id"], pts=pts[i:j + 1], **({"world": s["world"][i:j + 1]} if "world" in s else {})) for k, (i, j) in enumerate(zip(cuts, cuts[1:]))]


def faces_viewer(s, seen_from):
    """👁️ Whether the wall of a box a solid belongs to faces the viewer of an elevation enough to show its openings; a solid of no box side counts as facing."""
    part = s["id"].split("-")
    if part[0] not in BX or len(part) < 2 or part[1].upper() not in "SENW" or len(part[1]) != 1:
        return True
    bx = BX[part[0]]
    n = bx.side(part[1].upper())[2]
    return -(n[0] * bx.c - n[1] * bx.sn) * seen_from[0] - (n[0] * bx.sn + n[1] * bx.c) * seen_from[1] >= 0.25


def hidden_part(s, seen_from, drawing, cut):
    """🙈️ Whether a solid stands out of sight inside the build-up of a wall or a slab: the filling of the slabs, the roof finish behind its parapet and, of the layers of an outer wall, the inner skin of an elevation and in a section all but the skin that faces the viewer."""
    if s["id"].endswith("-lining") or re.search(r"-(edge-beam|bearing|web|eps|over|under|well-beam|floor-beam)(-|$)", s["id"]) or drawing and re.search(r"-(terrace|roof)-\d", s["id"]):
        return True
    if not cut:
        return s["layer"] == "inner-skin"
    return s["layer"] in ("skin", "inner-skin") and s.get("panel") is not None and "-opening-" not in s["id"] and (s["layer"] == "skin") != face_turned(s["id"], seen_from)


def face_turned(sid, seen_from):
    """🧭️ Whether the outer face of the wall a solid belongs to looks towards the viewer."""
    bx = BX[sid.split("-")[0]]
    n = bx.side(sid.split("-")[1].upper())[2]
    return -(n[0] * bx.c - n[1] * bx.sn) * seen_from[0] - (n[0] * bx.sn + n[1] * bx.c) * seen_from[1] > -1e-9


def opening_stretch(sid, axis, seen_from):
    """🪟️ The stretch of the paper axis an opening takes on the face of its wall that the viewer sees: what stands in the depth of the wall shows only inside it."""
    name, side, _, k = sid.split("-")[:4]
    bx = BX[name]
    o, d, n, length = bx.side(side.upper())
    wall = OPENINGS[name][int(k)]
    depth = 0.0 if face_turned(sid, seen_from) else WALL_T
    return sorted(bx.w(o[0] + q * d[0] + depth * n[0], o[1] + q * d[1] + depth * n[1])[axis] for q in bx.q_of(side.upper(), wall[1], wall[2]))


def turned_solid(s, ang):
    """🔄️ A solid as the turned view sees it: prisms and pipes in the turned frame (a pipe keeps its world points for the loft shape), a strip with the turn it is cut and projected by."""
    if s["kind"] == "prism":
        p = s["panel"]
        return dict(s, fp=[turned(q, ang) for q in s["fp"]], holes=[[turned(q, ang) for q in h] for h in s["holes"]], panel=dict(p, o=turned(p["o"], ang), d=turned(p["d"], ang), n=turned(p["n"], ang)) if p else None)
    if s["kind"] == "strip":
        return dict(s, turn=ang)
    return dict(s, world=s["pts"], pts=[turned((x, z), ang)[:1] + (y,) + turned((x, z), ang)[1:] for x, y, z in s["pts"]])


def panel_quad(p, qa, qb):
    return [(p["o"][0] + q * p["d"][0] + t * p["n"][0], p["o"][1] + q * p["d"][1] + t * p["n"][1]) for q, t in ((qa, p["t"][0]), (qb, p["t"][0]), (qb, p["t"][1]), (qa, p["t"][1]))]


def holed(geom, holes):
    """🕳️ A rectangle with rectangular holes as one path; the holes run against the outline."""
    x0, y0, x1, y1 = geom["x"], geom["y"], geom["x"] + geom["w"], geom["y"] + geom["h"]
    ring_ = lambda pts: "M" + " L".join("%s %s" % (r4(a), r4(b)) for a, b in pts) + " Z"
    return dict(kind="path", d=" ".join([ring_([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])] + [ring_([(a, ya), (a, yb), (b, yb), (b, ya)]) for a, b, ya, yb in holes]))


def rect_union(rects):
    """🧩️ The outline rings of a union of axis-parallel rectangles (x0, y0, x1, y1): outer rings counter-clockwise, holes clockwise."""
    k = lambda v: round(v, 4)
    xs, ys = sorted({k(v) for r in rects for v in (r[0], r[2])}), sorted({k(v) for r in rects for v in (r[1], r[3])})
    cells = {(i, j) for r in rects for i in range(xs.index(k(r[0])), xs.index(k(r[2]))) for j in range(ys.index(k(r[1])), ys.index(k(r[3])))}
    nxt = {}
    for i, j in cells:
        for free, a, b in (((i, j - 1), (xs[i], ys[j]), (xs[i + 1], ys[j])), ((i + 1, j), (xs[i + 1], ys[j]), (xs[i + 1], ys[j + 1])), ((i, j + 1), (xs[i + 1], ys[j + 1]), (xs[i], ys[j + 1])), ((i - 1, j), (xs[i], ys[j + 1]), (xs[i], ys[j]))):
            if free not in cells:
                nxt.setdefault(a, []).append(b)
    rings = []
    while nxt:
        start = next(iter(nxt))
        ring_, p = [start], start
        while True:
            q = nxt[p].pop()
            if not nxt[p]:
                del nxt[p]
            if q == start:
                break
            ring_.append(q)
            p = q
        n = len(ring_)
        rings.append([ring_[i] for i in range(n) if abs((ring_[i][0] - ring_[i - 1][0]) * (ring_[(i + 1) % n][1] - ring_[i][1]) - (ring_[i][1] - ring_[i - 1][1]) * (ring_[(i + 1) % n][0] - ring_[i][0])) > 1e-9])
    return rings


def rings_path(rings):
    return dict(kind="path", d=" ".join("M" + " L".join("%s %s" % (r4(a), r4(b)) for a, b in ring_) + " Z" for ring_ in rings))


def strip_foot(s):
    """🟫️ The plan rectangle of a strip in the frame of its turn."""
    zs = [q[1] for q in s["prof"]]
    return [turned(q, s["turn"]) for q in ((s["x0"], min(zs)), (s["x1"], min(zs)), (s["x1"], max(zs)), (s["x0"], max(zs)))]


def strip_beyond(s, plane):
    """🏔️ What a turned view shows of a strip beyond its cut plane: the extent along the cut of the part of its plan rectangle behind the plane by the heights of its profile over that part."""
    c, sn = math.cos(math.radians(s["turn"])), math.sin(math.radians(s["turn"]))
    foot = strip_foot(s) if plane is None else clip(strip_foot(s), 0, -1, -plane)
    if not foot:
        return None
    zs = [q[0] * sn + q[1] * c for q in foot]
    prof = clip(clip(s["prof"], 0, 1, max(zs)), 0, -1, -min(zs))
    if not prof:
        return None
    return rect(min(q[0] for q in foot), min(q[0] for q in prof), max(q[0] for q in foot), max(q[0] for q in prof))


def strip_cut(s, plane):
    """🔪️ The cut face of a strip in a turned view: its profile stretched along the cut line (z = plane cos + along sin), between the two ends of the strip."""
    c, sn = math.cos(math.radians(s["turn"])), math.sin(math.radians(s["turn"]))
    face = [((z - plane * c) / sn, y) for y, z in s["prof"]]
    return clip(clip(face, 1, 0, (s["x1"] + plane * sn) / c), -1, 0, -(s["x0"] + plane * sn) / c)


def shape(sid, sol, role, z, tone, geom, filled=True, cut=False, hatch=None, pen=None, region=True, bone=None):
    out = dict(id=sid, bone=bone or (sol["bone"] if sol else "house"), role=role, z=round(z, 3), filled=filled, tone=tone)
    if sol and region and sol["region"] and role != "detail":
        out["region"] = sol["region"]
    if sol:
        out["material"] = sol["mat"]
    if hatch:
        out["hatch"] = hatch
    if pen:
        out["penMm"] = pen
    if cut:
        out["cut"] = True
    out.update(geom)
    return out


def rect(x0, y0, x1, y1):
    return dict(kind="rect", x=r4(x0), y=r4(y0), w=r4(x1 - x0), h=r4(y1 - y0))


def poly(pts, closed=True):
    return dict(kind="poly", points=[[r4(a), r4(b)] for a, b in pts], closed=closed)


def loft_geom(sol, elevation):
    ox, oy = BONE_ORIGIN.get(sol["bone"], (0.0, 0.0))
    return dict(kind="loft", sections=[dict(at=[r4(x - ox), r4(y - oy), r4(z)], rx=r4(sol["r"]), ry=r4(sol["r"])) for x, y, z in sol.get("world", sol["pts"])])


def min_feature(L):
    """🖨️ The smallest drawable width in metres: 0.21 mm of paper at the far end of the scale band."""
    return 0.21 * RANGES[L][1] / 1000.0


def fatten(fp, least):
    """🪟️ A thin quadrilateral footprint widened about its long axis to the smallest drawable width."""
    if len(fp) != 4:
        return fp
    e = [math.hypot(fp[(i + 1) % 4][0] - fp[i][0], fp[(i + 1) % 4][1] - fp[i][1]) for i in range(4)]
    i = 0 if e[0] + e[2] < e[1] + e[3] else 1
    thick = (e[i] + e[(i + 2) % 4]) / 2
    if thick >= least or thick < 1e-9:
        return fp
    a, b, c, d = fp[i], fp[(i + 1) % 4], fp[(i + 2) % 4], fp[(i + 3) % 4]
    k = (least / thick - 1) / 2
    return [(a[0] - (b[0] - a[0]) * k, a[1] - (b[1] - a[1]) * k), (b[0] + (b[0] - a[0]) * k, b[1] + (b[1] - a[1]) * k),
            (c[0] + (c[0] - d[0]) * k, c[1] + (c[1] - d[1]) * k), (d[0] - (c[0] - d[0]) * k, d[1] - (c[1] - d[1]) * k)]


def role_of(sol):
    return {"glazing": "glazing", "detail": "detail"}.get(sol["role"], "body")


def faces_of(fp, ui, viewer):
    """🎲️ The vertical faces of a convex footprint that face the viewer: the extent of each along the paper axis and the cosine between its normal and the line of sight; nothing for a footprint that is not convex."""
    n = len(fp)
    out = []
    for i in range(n):
        a, b, c = fp[i], fp[(i + 1) % n], fp[(i + 2) % n]
        if (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) < -1e-9:
            return []
        length = math.hypot(b[0] - a[0], b[1] - a[1])
        if length < 1e-9:
            continue
        dot = ((b[1] - a[1]) * viewer[0] - (b[0] - a[0]) * viewer[1]) / length
        if dot > 1e-6 and abs(b[ui] - a[ui]) > 1e-9:
            out.append((min(a[ui], b[ui]), max(a[ui], b[ui]), dot))
    return sorted(out)


def reveals(m, ax, depth_ix, near_sign, viewer):
    """🪟️ The concrete jamb of every opening in a wall seen at an angle: the strip between the outer face and the frame on the far side of the opening, as wide as the foreshortened depth of the reveal."""
    by_id = {s["id"]: s for s in m.solids}
    ui, di = (0 if ax == 0 else 1), (1 if depth_ix == 2 else 0)
    depth = FRAME_D[0] if m.L in (50, 100) else 0.16
    out = []
    for name in ORDER:
        bx = BX[name]
        for side, ops in side_openings(bx).items():
            o, d, n, length = bx.side(side)
            wn = (-(n[0] * bx.c - n[1] * bx.sn), -(n[0] * bx.sn + n[1] * bx.c))
            wd = (d[0] * bx.c - d[1] * bx.sn, d[0] * bx.sn + d[1] * bx.c)
            base = "%s-%s-%s" % (name, side.lower(), layers_of(m.L)[0][0])
            carrier = by_id.get(base) or by_id.get(base + "-foot")
            along = wd[0] * viewer[0] + wd[1] * viewer[1]
            if wn[0] * viewer[0] + wn[1] * viewer[1] < 0.25 or carrier is None:
                continue
            for op in ops:
                if op["kind"] == "loggia":
                    continue
                q = op["q1"] if along < 0 else op["q0"]
                pa = bx.w(o[0] + q * d[0], o[1] + q * d[1])
                pb = bx.w(o[0] + q * d[0] + depth * n[0], o[1] + q * d[1] + depth * n[1])
                if abs(pb[ui] - pa[ui]) < 1e-6:
                    continue
                if abs(pb[ui] - pa[ui]) < 1.2 * min_feature(m.L):
                    pb = tuple(pa[k] + (pb[k] - pa[k]) * 1.2 * min_feature(m.L) / abs(pb[ui] - pa[ui]) for k in (0, 1))
                wide = abs((op["q1"] - op["q0"]) * wd[ui])
                if abs(pb[ui] - pa[ui]) > wide:
                    pb = tuple(pa[k] + (pb[k] - pa[k]) * wide / abs(pb[ui] - pa[ui]) for k in (0, 1))
                out.append(((pa[di] + pb[di]) / 2 * near_sign, carrier, rect(min(pa[ui], pb[ui]), bx.ffl + op["sill"], max(pa[ui], pb[ui]), bx.ffl + op["head"]), carrier["tone"] * (0.88 + 0.12 * abs(along)), "%s-%s-opening-%d-reveal" % (name, side.lower(), op["k"])))
    return out


def is_ground(s):
    """🌍️ Whether a solid is part of the ground surface a view draws as one outline: soil, lawn, gravel and the paving of the forecourt."""
    return s["region"] == "terrain" or s["id"] == "forecourt-paving"


def view_shapes(m, view, reverse=False, cutplane=None, hatches=None, include_int=False, prefix="", ang=0.0, ground_cut=None, drawing=False):
    """🖼️ The shapes of an elevation ("elevation": paper x = world x, "front": paper x = world z), painted far to near; with a cut plane the near half is removed and the cut faces are drawn on top, with a ground cut only the site is cut. `ang` turns the side elevation and its cut plane about the vertical axis: the solids are seen in the turned frame and the shapes are its paper coordinates."""
    solids = m.solids if ang == 0.0 else [turned_solid(s, ang) for s in m.solids]
    if cutplane is None and m.L != 500:
        solids = [r for s in solids for r in loft_runs(s)]
    by_id = {s["id"]: s for s in m.solids}
    ax = 0 if view == "elevation" else 2
    depth_ix = 2 if view == "elevation" else 0
    near_sign = 1 if (view == "elevation") != reverse else -1
    if view == "front":
        near_sign = -1 if not reverse else 1
    items, cuts, earth, faces_cut, hills = [], [], [], {}, []
    viewer = {("elevation", False): (0.0, -1.0), ("elevation", True): (0.0, 1.0), ("front", False): (1.0, 0.0), ("front", True): (-1.0, 0.0)}[(view, reverse)]
    seen_from = viewer if ang == 0.0 else (viewer[0] * math.cos(math.radians(ang)) - viewer[1] * math.sin(math.radians(ang)), viewer[0] * math.sin(math.radians(ang)) + viewer[1] * math.cos(math.radians(ang)))
    merged = view == "elevation" and ang == 0.0 and cutplane is None and ground_cut is None
    glass = {}
    for s in solids:
        plane = cutplane if cutplane is not None else (ground_cut if s["bone"] in ("site", "pool-water") else None)
        gl = is_ground(s) or (drawing and ground_cut is not None and s["role"] == "ground" and s["bone"] == "site")
        if s["cat"] == "int" and (not include_int or m.L == 100 and s["id"].endswith("-leaf")):
            continue
        if s["cat"] == "pool" and plane is None:
            continue
        if merged and is_ground(s):
            continue
        if not include_int and ("-opening-" in s["id"] and not faces_viewer(s, seen_from) or s["id"].startswith("middle-loggia-") and not faces_viewer({"id": "middle-e"}, seen_from)):
            continue
        b = sol_bounds(s)
        dmin, dmax = (b[4], b[5]) if depth_ix == 2 else (b[0], b[1])
        cen = sol_centre(s)[depth_ix]
        key = cen * near_sign + (20.0 if cutplane is None and re.search(r"-(soffit|terrace|roof)-\d", s["id"]) else 0.0)
        heads = s["panel"]["seen"] if s.get("panel") else []
        if heads:
            along = abs(s["panel"]["d"][0 if ax == 0 else 1])
            ends = sorted((centroid(panel_quad(s["panel"], a, b))[1 if depth_ix == 2 else 0] * near_sign, a, b) for a, b in subtract([s["panel"]["q"]], [h[:2] for h in heads]))
            if along > 0.7 or len(ends) > 1:
                key = min(key, ends[0][0])
            if along < 0.7:
                heads = [(a, b) + heads[0][2:] for a, b in subtract([s["panel"]["q"]], [e[1:] for e in ends[:1]])]
        geom, extra, tone = None, None, s["tone"]
        if plane is not None:
            if near_sign > 0:
                if dmax <= plane + 1e-6:
                    continue
                straddle = dmin < plane - 1e-6
            else:
                if dmin >= plane - 1e-6:
                    continue
                straddle = dmax > plane + 1e-6
        else:
            straddle = False
        if (cutplane is not None or drawing) and not straddle and (s["cat"] == "sub" or s["mat"] == "eps" or "-wedge-" in s["id"]):
            continue
        if not straddle and hidden_part(s, seen_from, cutplane is not None or drawing, cutplane is not None):
            continue
        if s["kind"] == "prism" and gl and (straddle or plane is None and view == "front"):
            di = 1 if depth_ix == 2 else 0
            if straddle:
                iv = subtract(crossings(s["fp"], di, plane), [h for hole in s["holes"] for h in crossings(hole, di, plane)])
                earth += [[(a, s["y0"]), (b2, s["y0"]), (b2, s["y1"]), (a, s["y1"])] for a, b2 in iv]
            else:
                zs = [q[1] for q in s["fp"]]
                hills.append((key, s, [(min(zs), s["y0"]), (max(zs), s["y0"]), (max(zs), s["y1"]), (min(zs), s["y1"])]))
            continue
        if s["kind"] == "prism":
            fp, p = s["fp"] if straddle or not s.get("seen") else s["seen"], s["panel"]
            if straddle:
                fp = clip(fp, 0, -1, -plane) if (depth_ix == 2 and near_sign > 0) else clip(fp, 0, 1, plane) if depth_ix == 2 else clip(fp, 1, 0, plane) if near_sign < 0 else clip(fp, -1, 0, -plane)
                if not fp:
                    continue
            vals = [q[0] if ax == 0 else q[1] for q in fp]
            if straddle:
                iv = crossings(s["fp"], 1 if depth_ix == 2 else 0, plane)
                iv = subtract(iv, [h for hole in s["holes"] for h in crossings(hole, 1 if depth_ix == 2 else 0, plane)])
                q_at = lambda u: ((u - p["o"][0]) * p["d"][0] + (plane - p["o"][1]) * p["d"][1]) if depth_ix == 2 else ((plane - p["o"][0]) * p["d"][0] + (u - p["o"][1]) * p["d"][1])
                for a, b2 in iv if s["region"] != "railing-glass" else []:
                    stops = [a, b2]
                    if p and abs(q_at(b2) - q_at(a)) > 1e-9:
                        stops += [u for h in p["open"] + p["notch"] for e in h[:2] for u in [a + (b2 - a) * (e - q_at(a)) / (q_at(b2) - q_at(a))] if a + 1e-6 < u < b2 - 1e-6]
                    stops = sorted(stops)
                    for u0, u1 in zip(stops[:-1], stops[1:]):
                        spans = [(s["y0"], s["y1"])]
                        if p:
                            spans = subtract(spans, [(h[2], h[3]) for h in p["open"] + p["notch"] if h[0] < q_at((u0 + u1) / 2) < h[1]])
                        for ya, yb in spans:
                            faces_cut.setdefault((PRIORITY.get(s["mat"], 3), s["mat"], s["bone"]), [s]).append((u0, ya, u1, yb))
                if hidden_part(s, seen_from, True, True):
                    continue
                if iv and 0 < min(a for a, _ in iv) - min(vals) < min_feature(m.L):
                    vals = [max(v, min(a for a, _ in iv)) for v in vals]
                if iv and 0 < max(vals) - max(b2 for _, b2 in iv) < min_feature(m.L):
                    vals = [min(v, max(b2 for _, b2 in iv)) for v in vals]
            x0, y0 = local_xy(s, min(vals), s["y0"]) if view == "elevation" and ang == 0.0 else (min(vals), s["y0"])
            x1 = x0 + max(vals) - min(vals)
            if "-opening-" in s["id"] and not straddle and ang == 0.0 and s["kind"] == "prism":
                lo, hi = opening_stretch(s["id"], 0 if ax == 0 else 1, seen_from)
                x0, x1 = max(x0, lo), min(x1, hi)
                if x1 - x0 < min_feature(m.L):
                    continue
            off = (local_xy(s, 0.0, 0.0)[0] if view == "elevation" and ang == 0.0 else 0.0)
            if (straddle or cutplane is not None and s["bone"] == "slider") and x1 - x0 < min_feature(m.L):
                continue
            if x1 - x0 < min_feature(m.L):
                x0, x1 = (x0 + x1) / 2 - min_feature(m.L) / 2, (x0 + x1) / 2 + min_feature(m.L) / 2
            geom = rect(x0, y0, x1, y0 + s["y1"] - s["y0"])
            faces = faces_of(fp, 0 if ax == 0 else 1, viewer)
            if faces:
                wide = max(faces, key=lambda f: f[1] - f[0])
                tone = s["tone"] * (0.88 + 0.12 * wide[2])
                least = max(0.4, 6 * min_feature(m.L))
                if len(faces) == 2 and min(f[1] - f[0] for f in faces) >= least and len(s["id"]) <= 60 and s["region"] != "railing-glass" and "-opening-" not in s["id"]:
                    geom = rect(faces[0][0] + off, y0, faces[0][1] + off, y0 + s["y1"] - s["y0"])
                    extra = (rect(faces[1][0] + off, y0, faces[1][1] + off, y0 + s["y1"] - s["y0"]), s["tone"] * (0.88 + 0.12 * faces[1][2]))
                    tone = s["tone"] * (0.88 + 0.12 * faces[0][2])
            if p and (p["open"] and (include_int or faces_viewer(s, seen_from)) or heads and abs(p["d"][0 if ax == 0 else 1]) > 0.2):
                ui, tm = (0 if ax == 0 else 1), p["t"][0]
                u_of = lambda q: p["o"][ui] + q * p["d"][ui] + tm * p["n"][ui] + off

                def pierced(g):
                    lo, hi = g["x"], g["x"] + g["w"]
                    hs = [(max(min(u_of(h[0]), u_of(h[1])), lo), min(max(u_of(h[0]), u_of(h[1])), hi), h[2], h[3]) for h in p["open"] if (include_int or faces_viewer(s, seen_from)) and lo < (u_of(h[0]) + u_of(h[1])) / 2 < hi]
                    hs = [h for h in hs if h[1] - h[0] >= min_feature(m.L)]
                    if drawing and cutplane is None and s["id"].split("-")[2:3] == [layers_of(m.L)[0][0]]:
                        voids.extend(hs)
                    low = [(max(min(u_of(h[0]), u_of(h[1])), lo), min(max(u_of(h[0]), u_of(h[1])), hi), h[2], g["y"] + g["h"]) for h in heads] if abs(p["d"][ui]) > 0.2 else []
                    low = [(lo if h[0] - lo < 0.1 else h[0], hi if hi - h[1] < 0.1 else h[1]) + h[2:] for h in low if h[1] - h[0] > 1e-6]
                    if low:
                        outline, inside = panel_outline(lo, hi, g["y"], g["y"] + g["h"], hs + low)
                        return rings_path([outline] + [h[::-1] for h in inside])
                    return holed(g, hs) if hs else g

                voids = []

                geom = pierced(geom)
                if extra:
                    extra = (pierced(extra[0]), extra[1])
                items += [(key, s, rect(h[0], h[2], h[1], h[3]), tone, "%s-void-%d" % (s["id"], n)) for n, h in enumerate(voids)]
            if s["region"] == "railing-glass":
                g = glass.setdefault(s["id"].rsplit("-", 1)[0], [s, x0, x1, y0, y0 + s["y1"] - s["y0"], key, s["tone"]])
                g[1], g[2], g[5] = min(g[1], x0), max(g[2], x1), max(g[5], key)
                continue
        elif s["kind"] == "strip" and "turn" in s:
            geom = strip_beyond(s, plane)
            if geom is None:
                continue
            face = strip_cut(s, plane) if straddle else []
            if face and gl:
                earth.append(face)
            elif face:
                cuts.append((s, poly(face)))
        elif s["kind"] == "strip":
            prof = s["prof"]
            if view == "elevation":
                if straddle:
                    prof = clip(prof, 0, -1, -plane) if near_sign > 0 else clip(prof, 0, 1, plane)
                    for a, b2 in crossings(s["prof"], 1, plane):
                        if gl:
                            earth.append([(s["x0"], a), (s["x1"], a), (s["x1"], b2), (s["x0"], b2)])
                        else:
                            cuts.append((s, rect(s["x0"], a, s["x1"], b2)))
                    if not prof or gl:
                        continue
                ys = [q[0] for q in prof]
                geom = rect(s["x0"], min(ys), s["x1"], max(ys))
            else:
                if plane is None and (s["region"] == "terrain" or s["id"] == "path-kerb"):
                    hills.append((key, s, [(z, y) for y, z in prof]))
                    continue
                geom = poly([(z, y) for y, z in prof])
                if straddle and gl:
                    earth.append([(z, y) for y, z in prof])
                    continue
                if straddle:
                    cuts.append((s, poly([(z, y) for y, z in prof])))
        else:
            if plane is not None and (cen - plane) * near_sign < 0:
                continue
            if cutplane is None and max(math.dist((q[ax], q[1]), (s["pts"][0][ax], s["pts"][0][1])) for q in s["pts"]) < 1e-6:
                continue
            geom = loft_geom(s, view == "elevation")
            if m.L == 500:
                key = -1e9
        items.append((key, s, geom, tone, s["id"]))
        if extra:
            items.append((key, s, extra[0], extra[1], s["id"] + "-f2"))
    if merged:
        hill = by_id.get("terrain-north-lawn", by_id["terrain-north"])
        far = PLOT_Z[1] if near_sign > 0 else PLOT_Z[0]
        items.append((far * near_sign + 1.0, hill, rect(PLOT_X[0], DATUM, PLOT_X[1], ground_y(PLOT_Z[1])), hill["tone"], hill["id"]))
        if near_sign > 0:
            items.append((PLOT_Z[0], by_id["terrain-front"], rect(PLOT_X[0], DATUM, PLOT_X[1], ground_y(PLOT_Z[0])), by_id["terrain-front"]["tone"], "terrain-front"))
    for carrier, gx0, gx1, gy0, gy1, key, tone in glass.values():
        items.append((key, carrier, rect(gx0, gy0, gx1, gy1), tone, carrier["id"]))
    if cutplane is None and m.L != 500:
        items += reveals(m, ax, depth_ix, near_sign, viewer)
    if hills:
        near = min(hills, key=lambda t: t[0])
        carrier = min((t for t in hills if t[1]["mat"] == "lawn"), key=lambda t: t[0], default=near)[1]
        items.append((near[0], carrier, poly(envelope([t[2] for t in hills])), carrier["tone"], carrier["id"]))
    items = after_walls(items, seen_from)
    items.sort(key=lambda t: -t[0])
    out = []
    for i, (key, s, geom, tone, sid) in enumerate(items):
        if "-void-" in sid:
            out.append(dict(id=prefix + sid, bone=s["bone"], role="detail", z=round(1 + i * 0.01, 3), filled=True, tone=1.0, mask=True, **geom))
            continue
        out.append(shape(prefix + sid, s, role_of(s), 1 + i * 0.01, round(tone, 4), geom, pen=PENS[m.L]["texture"] if s["part"] == "fixture" else None))
    soil = by_id["terrain-north"]
    if earth and drawing and cutplane is None:
        line = envelope(earth)[1:-1]
        low = min(sol_bounds(q)[2] for q in m.solids) - 1.0
        out.append(mask(prefix + "ground-mask", [(line[0][0] - 0.5, line[0][1])] + line + [(line[-1][0] + 0.5, line[-1][1]), (line[-1][0] + 0.5, low), (line[0][0] - 0.5, low)], 96.0))
        if m.L != 500:
            out.append(shape(prefix + "ground-strip", soil, "ground", 97.0, 0.7, poly(line + [(x, y - 0.4) for x, y in reversed(line)]), hatch=hatches.get("soil") if hatches else None, pen=0.1, region=False))
            out.append(shape(prefix + "ground-lawn", by_id["terrace-lawn"], "ground", 97.5, 0.84, poly(line + [(x, y - 0.08 * m.L / 50) for x, y in reversed(line)]), pen=0.1, region=False))
        out.append({**stroke(prefix + "ground-line", line, role="body", z=98.0, tone=0.0, bone="site"), "penMm": PENS[m.L]["ground"]})
    elif earth:
        face = envelope(earth)
        if cutplane is not None:
            lowest = min([q[1] for group in faces_cut.values() for q in group[1:]] + [0.0])
            face = clip(face, 0, -1, -max(DATUM, lowest - 1.0))
        out.append(shape(prefix + "cut-ground", soil, "body", 99.0, CUT_TONE[soil["mat"]], poly(face), cut=True, hatch=hatches.get("soil") if hatches else None, region=False))
    cuts.sort(key=lambda t: PRIORITY.get(t[0]["mat"], 3))
    seen = {}
    for i, (s, geom) in enumerate(cuts):
        k = seen.get(s["id"], 0)
        seen[s["id"]] = k + 1
        out.append(shape("%scut-%s-%d" % (prefix, s["id"], k) if len(s["id"]) < 54 else "%sc%d-%s" % (prefix, k, s["id"][:54]), s, "body", 100 + i * 0.01, cut_tone(s["mat"], m.L), geom, cut=True, hatch=hatches.get(s["mat"]) if hatches else None, region=False))
    for i, (key, group) in enumerate(sorted(faces_cut.items())):
        s = group[0]
        out.append(shape("%scut-%s-%s" % (prefix, key[1], key[2]), s, "body", 110 + i * 0.01, cut_tone(s["mat"], m.L), rings_path(rect_union(group[1:])), cut=True, hatch=hatches.get(s["mat"]) if hatches else None, region=False))
    return out


def after_walls(items, seen_from):
    """🎨️ The paint order of an elevation with the parts of every opening straight after the slabs of their wall (the sliding leaf before them where its wall is seen end-on, so the end of the wall hides it), the wall plate of the violet pipe on its wall, and the loggia fittings of a box before its walls that face the viewer: a long wall seen at an angle lies partly nearer than what it holds or hides, and its centre alone would paint it under them."""
    wall, far = {}, {}
    for key, s, geom, tone, sid in items:
        if s.get("panel") and "-opening-" not in sid:
            w = "-".join(sid.split("-")[:2])
            wall[w] = min(wall.get(w, key), key)
            far[w] = max(far.get(w, key), key)
    n = BX["cellar"].side("S")[2]
    end_on = abs((n[0] * BX["cellar"].c - n[1] * BX["cellar"].sn) * seen_from[0] + (n[0] * BX["cellar"].sn + n[1] * BX["cellar"].c) * seen_from[1]) < 0.5
    order = sorted((t for t in items if "-opening-" in t[4] and "-".join(t[4].split("-")[:2]) in wall), key=lambda t: -t[0])
    rank = {t[4]: i for i, t in enumerate(order)}
    facing = {}
    for w, key in wall.items():
        name, side = w.split("-")
        if name in BX and side.upper() in "SENW":
            n = BX[name].side(side.upper())[2]
            if -(n[0] * BX[name].c - n[1] * BX[name].sn) * seen_from[0] - (n[0] * BX[name].sn + n[1] * BX[name].c) * seen_from[1] > 0:
                facing[name] = max(facing.get(name, key), key)
    held = lambda t: t[4].split("-")[0] in facing and t[4].split("-")[1] == "loggia"
    out = []
    for t in items:
        w = "-".join(t[4].split("-")[:2])
        if t[4] in rank:
            out.append((wall[w] - 1e-3 - 1e-6 * rank[t[4]],) + t[1:])
        elif "-void-" in t[4] and w in wall:
            out.append((wall[w] - 5e-4,) + t[1:])
        elif t[4].startswith("slider-") and "cellar-s" in wall:
            out.append((far["cellar-s"] + 2e-3 if end_on else wall["cellar-s"] - 2e-3,) + t[1:])
        elif t[4] == "violet-pipe-wall-plate" and faces_viewer({"id": "middle-s"}, seen_from):
            out.append((min(t[0], wall["middle-s"] - 2e-3),) + t[1:])
        elif held(t):
            out.append((max(t[0], facing[t[4].split("-")[0]] + 1e-3),) + t[1:])
        else:
            out.append(t)
    return out


def envelope(polys):
    """⛰️ The cut faces of the ground, which lie side by side under one surface, as one outline: the highest edge over every stretch, closed along the lowest."""
    us = sorted({round(p[0], 4) for q in polys for p in q})
    low = min(p[1] for q in polys for p in q)
    top = []
    for ua, ub in zip(us[:-1], us[1:]):
        if ub - ua < 1e-4:
            continue
        ends = []
        for u in (ua + 1e-5, ub - 1e-5):
            ys = [b for q in polys for a, b in crossings(q, 0, u)]
            ends.append(max(ys) if ys else None)
        if None not in ends:
            top += [(ua, ends[0]), (ub, ends[1])]
    line = []
    for p in top:
        if len(line) >= 2 and abs((line[-1][0] - line[-2][0]) * (p[1] - line[-2][1]) - (line[-1][1] - line[-2][1]) * (p[0] - line[-2][0])) < 1e-7:
            line[-1] = p
        elif not line or math.dist(line[-1], p) > 1e-6:
            line.append(p)
    return [(line[0][0], low)] + line + [(line[-1][0], low)]


def cropped(geom, crop):
    """✂️ A plan shape cut to the frame of the drawing, or nothing where it lies outside."""
    if crop is None:
        return geom
    x0, z0, x1, z1 = crop
    cut = lambda pts: clip(clip(clip(clip(pts, 1, 0, x1), -1, 0, -x0), 0, 1, z1), 0, -1, -z0)
    if geom["kind"] == "poly":
        pts = cut([tuple(q) for q in geom["points"]])
        return poly(pts) if pts else None
    if geom["kind"] == "path":
        rings = []
        for part in geom["d"].split("M")[1:]:
            nums = part.replace("Z", " ").replace("L", " ").split()
            pts = cut([(float(nums[i]), float(nums[i + 1])) for i in range(0, len(nums), 2)])
            if pts:
                rings.append(pts)
        return rings_path(rings) if rings else None
    if geom["kind"] == "loft":
        return geom if all(x0 <= s["at"][0] <= x1 and z0 <= s["at"][2] <= z1 for s in geom["sections"]) else None
    return geom


def pipe_below(pts, cut_y):
    """🟣️ The longest run of a pipe below the cut height of a plan, ended where the plane cuts it."""
    runs, cur = [], []
    for a, b in zip(pts, pts[1:]):
        t = (cut_y - a[1]) / (b[1] - a[1]) if (a[1] - cut_y) * (b[1] - cut_y) < 0 else None
        at = tuple(p + t * (q - p) for p, q in zip(a, b)) if t is not None else None
        if a[1] <= cut_y:
            cur = cur or [a]
            cur.append(at or b)
        elif at:
            cur = [at, b]
        if at and a[1] <= cut_y:
            runs, cur = runs + [cur], []
    return max(runs + [cur], key=len)


def plan_shapes(m, cut_y=None, hatches=None, storey=None, prefix="", deck=False, crop=None):
    """🗺️ The shapes of a plan: everything below the cut height painted bottom to top, the cut faces on top. A floor plan (`storey`) shows its own interior, the site only on the two lower storeys and the cut ground as one face; the stair is drawn by the annotations."""
    items, cuts, earth, walls = [], [], [], {}
    for s in m.solids:
        if deck and (s["id"].startswith(("veranda-joist-", "veranda-bearer-")) or s["id"].startswith("veranda-board-") and s["id"] != "veranda-board-00"):
            continue
        b = sol_bounds(s)
        if cut_y is not None and b[2] >= cut_y - 1e-6:
            continue
        if storey and storey != "cellar" and re.match(storey + r"-(soffit|floor-slab)-\d", s["id"]):
            if s["id"] == storey + "-floor-slab-0":
                items.append((b[3], s, poly(BX[storey].foot(WALL_T)), False))
            continue
        if storey:
            if s["cat"] == "int" and (s["storey"] not in (storey, None) or b[3] <= BX[storey].ffl + 1e-6 and s["storey"] is None):
                continue
            if "-stair-" in s["id"] or s["id"].endswith("-leaf"):
                continue
        elif s["cat"] == "int":
            continue
        ytop = b[3] if cut_y is None else min(b[3], cut_y)
        straddle = cut_y is not None and b[3] > cut_y + 1e-6 and not (s["cat"] == "int" and s["role"] == "detail")
        if s["cat"] == "sub":
            if straddle:
                earth += [(s["x0"], a, s["x1"], b2) for a, b2 in crossings(s["prof"], 0, cut_y)] if s["kind"] == "strip" else [(b[0], b[4], b[1], b[5])]
            continue
        if s["kind"] == "prism":
            p = s["panel"]
            if p and straddle:
                ang = math.degrees(math.atan2(p["d"][1], p["d"][0])) % 90.0
                ang = 0.0 if ang > 89.999 else round(ang, 3)
                for qa, qb in subtract([p["q"]], [(h[0], h[1]) for h in p["open"] if h[2] < cut_y < h[3]]):
                    quad = [turned(q, ang) for q in panel_quad(p, qa, qb)]
                    walls.setdefault((PRIORITY.get(s["mat"], 3), s["mat"], ang), [s]).append((min(q[0] for q in quad), min(q[1] for q in quad), max(q[0] for q in quad), max(q[1] for q in quad)))
                for k, h in enumerate(p["open"]):
                    if h[2] < cut_y < h[3] and h[2] > s["y0"] + 1e-6:
                        items.append((h[2], dict(s, id="%s-sill-%d" % (s["id"], k)), poly(panel_quad(p, h[0], h[1])), False))
                continue
            if p and p["notch"]:
                gone = [h[:2] for h in p["notch"]]
                items += [(y, s if k == 0 and y == ytop else dict(s, id="%s-%s-%d" % (s["id"], tag, k)), poly(panel_quad(p, qa, qb)), False) for y, tag, runs in ((ytop, "head", subtract([p["q"]], gone)), (min(ytop, p["notch"][0][2]), "foot", gone)) for k, (qa, qb) in enumerate(runs)]
                continue
            if s["holes"]:
                geom = rings_path([s["fp"]] + [ccw(h)[::-1] for h in s["holes"]])
            elif deck and s["id"] == "veranda-board-00":
                geom = poly(DECK_POLY)
            else:
                geom = poly(fatten(s["fp"], min_feature(m.L)))
            if straddle:
                cuts.append((s, geom))
        elif s["kind"] == "strip":
            if straddle:
                for a, b2 in crossings(s["prof"], 0, cut_y):
                    cuts.append((s, poly([(s["x0"], a), (s["x1"], a), (s["x1"], b2), (s["x0"], b2)])))
                zs = [q[1] for q in clip(s["prof"], 1, 0, cut_y)]
            else:
                zs = [q[1] for q in s["prof"]]
            if not zs:
                continue
            geom = poly([(s["x0"], min(zs)), (s["x1"], min(zs)), (s["x1"], max(zs)), (s["x0"], max(zs))])
        else:
            if cut_y is not None:
                s = dict(s, pts=pipe_below(s["pts"], cut_y))
            geom = loft_geom(s, False)
        if s["cat"] == "pool":
            ytop = TERRACE_Y - 0.01
        items.append((ytop, s, geom, straddle))
    by_id = {s["id"]: s for s in m.solids}
    if storey is None:
        items.append((DATUM, by_id["terrain-north"], poly([(PLOT_X[0], PLOT_Z[0]), (PLOT_X[1], PLOT_Z[0]), (PLOT_X[1], PLOT_Z[1]), (PLOT_X[0], PLOT_Z[1])]), False))
    items.sort(key=lambda t: t[0])
    out = []
    for i, (ytop, s, geom, straddle) in enumerate(items):
        geom = None if straddle and s["kind"] == "prism" else cropped(geom, crop)
        if geom:
            out.append(shape(prefix + ("veranda-deck" if deck and s["id"] == "veranda-board-00" else s["id"]), s, role_of(s), 1 + i * 0.01, s["tone"], geom, pen=PENS[m.L]["texture"] if s["part"] == "fixture" else None))
    if crop:
        e = 0.6 * m.L / 1000.0
        x0, z0, x1, z1 = crop
        out += [mask("%sframe-mask-%d" % (prefix, i), [(a, b), (c, b), (c, d), (a, d)], 99.5) for i, (a, b, c, d) in enumerate(((x0 - e, z0 - e, x0 + e / 3, z1 + e), (x1 - e / 3, z0 - e, x1 + e, z1 + e), (x0 - e, z0 - e, x1 + e, z0 + e / 3), (x0 - e, z1 - e / 3, x1 + e, z1 + e)))]
    if storey is None and cut_y is None and m.L == 500:
        z_of = {o["id"]: o["z"] for o in out}
        out += [stroke("%s%s-roof-edge" % (prefix, name), BX[name].foot(0) + BX[name].foot(0)[:1], role="detail", z=max(z for sid, z in z_of.items() if sid.startswith("%s%s-" % (prefix, name))) + 0.005, tone=0.15, bone="house") for name in ORDER[1:]]
    if earth:
        if crop:
            earth = [(max(r[0], crop[0]), max(r[1], crop[1]), min(r[2], crop[2]), min(r[3], crop[3])) for r in earth]
        earth = [r for r in earth if r[2] - r[0] > 1e-6 and r[3] - r[1] > 1e-6]
    if earth:
        soil = by_id["terrain-north"]
        out.append(shape(prefix + "cut-ground", soil, "body", 99.0, CUT_TONE[soil["mat"]], rings_path(rect_union(earth)), cut=True, hatch=hatches.get("soil") if hatches else None, region=False))
    cuts.sort(key=lambda t: PRIORITY.get(t[0]["mat"], 3))
    seen = {}
    for i, (s, geom) in enumerate(cuts):
        geom = cropped(geom, crop)
        if geom is None:
            continue
        k = seen.get(s["id"], 0)
        seen[s["id"]] = k + 1
        out.append(shape("%scut-%s-%d" % (prefix, s["id"], k) if len(s["id"]) < 54 else "%sc%d-%s" % (prefix, k, s["id"][:54]), s, "body", 100 + i * 0.01, cut_tone(s["mat"], m.L), geom, cut=True, hatch=hatches.get(s["mat"]) if hatches else None, region=False))
    for i, (key, group) in enumerate(sorted(walls.items())):
        s = group[0]
        rings = [[turned(q, -key[2]) for q in ring_] for ring_ in rect_union(group[1:])]
        out.append(shape("%scut-walls-%s-%d" % (prefix, key[1], round(key[2])), s, "body", 110 + i * 0.01, cut_tone(s["mat"], m.L), rings_path(rings), cut=True, hatch=hatches.get(s["mat"]) if hatches else None, region=False))
    return out


def T(en, de):
    return {"en": en, "de": de}


# ---------------------------------------------------------------- document
MATERIALS = [
    ("concrete", "Inner skins and solid parts: fair-faced concrete C30/37, one light mesh", "Innenschalen und massive Teile: Sichtbeton C30/37, eine leichte Matte", 0.93, 0.65, 2400, 2.3, 1000, 33e9, 30e6),
    ("skin", "Outer skin: 60 mm smooth reinforced concrete C30/37, pigmented ochre yellow", "Aussenschale: 60 mm glatter Stahlbeton C30/37, ockergelb pigmentiert", 0.93, 0.6, 2400, 2.3, 1000, 33e9, 30e6),
    ("eps", "Expanded polystyrene EPS 150, core of every wall, floor and roof", "Expandiertes Polystyrol EPS 150, Kern jeder Wand, Decke und jedes Dachs", 0.9, 0.3, 25, 0.034, 1450, None, None),
    ("triple-glazing", "Triple glazing unit 4-18-4-18-4, Ug 0.6 W/m2K", "Dreifach-Isolierglas 4-18-4-18-4, Ug 0,6 W/m2K", 0.84, 0.12, 625, 0.03, 750, 70e9, None),
    ("glass", "Laminated safety glass 2 x 10 mm", "Verbundsicherheitsglas 2 x 10 mm", 0.84, 0.1, 2500, 1.0, 750, 70e9, None),
    ("aluminium", "Aluminium sheet of copings, sills and thresholds, anodised", "Aluminiumblech der Abdeckungen, Fensterbänke und Schwellen, eloxiert", 0.8, 0.5, 600, 160, 880, 70e9, 150e6),
    ("violet-steel", "Steel S355 circular hollow section, coated signal violet RAL 4008", "Stahlrohr S355, signalviolett RAL 4008 beschichtet", 0.9, 0.75, 7850, 50, 470, 210e9, 355e6),
    ("larch", "Larch boards and joists", "Lärchendielen und -balken", 0.9, 0.6, 600, 0.13, 1600, 11e9, 24e6),
    ("screed", "Floor finish 70 mm: parquet on heated screed", "Bodenaufbau 70 mm: Parkett auf Heizestrich", 0.9, 0.6, 1400, 1.0, 1000, None, None),
    ("pavers", "Membrane and concrete pavers, 80 mm", "Abdichtung und Betonplatten, 80 mm", 0.93, 0.6, 2200, 1.5, 1000, None, None),
    ("roof-gravel", "Membrane and roof gravel 16/32, 80 mm", "Abdichtung und Dachkies 16/32, 80 mm", 0.92, 0.65, 1800, 0.7, 840, None, None),
    ("gravel", "Gravel 16/32 of the splash strip and the pool bed", "Kies 16/32 des Spritzschutzstreifens und des Poolbetts", 0.92, 0.65, 1800, 0.7, 840, None, None),
    ("frame", "Thermally broken aluminium window frame, anthracite", "Thermisch getrennter Aluminium-Fensterrahmen, anthrazit", 0.9, 0.85, 600, 160, 880, 70e9, 150e6),
    ("steel", "Galvanised steel handrail tube and brackets", "Verzinktes Stahlrohr und Halter der Handläufe", 0.3, 0.6, 7850, 50, 470, 210e9, 235e6),
    ("partition", "Plasterboard stud partition", "Gipskarton-Ständerwand", 0.9, 0.4, 420, 0.25, 1000, None, None),
    ("joinery", "Joinery and furniture, lacquered board", "Schreinerarbeit und Möbel, lackierte Platte", 0.9, 0.4, 300, 0.14, 1700, None, None),
    ("fabric", "Upholstery and bedding", "Polster und Bettzeug", 0.9, 0.5, 120, 0.06, 1300, None, None),
    ("ceramic", "Sanitary ceramic", "Sanitärkeramik", 0.92, 0.3, 900, 1.3, 840, None, None),
    ("steel-grey", "Powder-coated sheet steel casing", "Pulverbeschichtetes Stahlblechgehäuse", 0.85, 0.5, 500, 50, 470, None, None),
    ("water", "Pool water", "Poolwasser", 0.96, 0.9, 1000, 0.6, 4180, None, None),
    ("soil", "Compacted subsoil", "Gewachsener Boden", 0.93, 0.7, 1800, 1.5, 1000, None, None),
    ("lawn", "Lawn on topsoil", "Rasen auf Oberboden", 0.95, 0.75, 1500, 1.0, 1200, None, None),
    ("paving", "Concrete paving slabs", "Betonplattenbelag", 0.93, 0.6, 2200, 1.5, 1000, None, None),
]
REFS = [
    ("en-1991-1-1", "EN 1991-1-1:2002 Actions on structures, densities, self-weight, imposed loads for buildings (category A floors 2.0 kN/m2, balconies 4.0 kN/m2)."),
    ("en-1991-1-3", "EN 1991-1-3:2003 Snow loads (illustrative lowland value 1.0 kN/m2 on the roof)."),
    ("en-1991-1-4", "EN 1991-1-4:2005 Wind actions (illustrative peak velocity pressure 0.6 kN/m2)."),
    ("en-1992-1-1", "EN 1992-1-1:2004 Design of concrete structures (C30/37, Ecm 33 GPa, a third of it for long-term loads, deflection limit span/250, deep beams)."),
    ("en-10210-2", "EN 10210-2:2006 Hot finished structural hollow sections, CHS 168.3 x 10 (A 49.7 cm2, I 1297 cm4, 39.0 kg/m)."),
    ("din-18065", "DIN 18065:2020 Stairs in buildings: rise 140 to 190 mm, going 260 to 370 mm, step rule 2R + G = 590 to 650 mm, clear width 1.0 m."),
    ("en-iso-10077-1", "EN ISO 10077-1:2017 Thermal performance of windows: triple glazing Ug 0.6 W/m2K, frames Uf 1.3 W/m2K."),
    ("en-iso-6946", "EN ISO 6946:2017 Building components, thermal resistance and transmittance (surface resistances Rsi 0.13, Rse 0.04 m2K/W)."),
    ("ral-4008", "RAL 840-HR classic colour collection: RAL 4008 Signalviolett."),
    ("neufert", "Neufert, Bauentwurfslehre, 42nd edition 2019: room sizes of dwellings, door 0.9 x 2.1 m, private pools, verandas."),
    ("heat-pump-catalogue", "Manufacturer catalogues of air-to-water heat pumps for single-family houses (8 to 10 kW heating capacity, 3 kW electrical input at A-7/W35), pool circulation pumps 0.75 kW; catalogue-typical values."),
]


COLOUR = {"concrete": "#b9b7b0", "skin": "#d2b36a", "eps": "#f3f3ee", "triple-glazing": ("#9fc3cc", 0.35), "glass": ("#b5d6d8", 0.25), "aluminium": "#a7abad", "frame": "#3a3f43",
          "violet-steel": "#844c82", "steel": "#8d9296", "larch": "#c08a56", "screed": "#c9b694", "pavers": "#c4c0b6", "roof-gravel": "#a9a79f", "gravel": "#bdb5a4", "partition": "#ebe8e1",
          "joinery": "#b88a5b", "fabric": "#d8d2c4", "ceramic": "#f7f7f4", "steel-grey": "#6f767b", "water": ("#4fa9bf", 0.75), "soil": "#8a7560", "lawn": "#7f9f5a", "paving": "#c4c0b6"}


def materials_json(bars):
    out = []
    for mid, en, de, eps, a, rho, lam, cp, e, f in MATERIALS:
        if mid == "concrete":
            en, de = ("%s, %s" % pair for pair in zip((en, de), bar_text(bars)))
        colour = COLOUR[mid]
        mjs = dict(id=mid, title=T(en, de), **(dict(colour=colour) if isinstance(colour, str) else dict(colour=colour[0], opacity=colour[1])), emissivity=eps, solarAbsorptivity=a, densityKgM3=rho, conductivityWmK=lam, specificHeatJKgK=cp)
        if e:
            mjs["elasticModulusPa"] = e
        if f:
            mjs["strengthPa"] = f
        mjs["source"] = "literature" if mid in ("concrete", "skin", "eps", "violet-steel", "triple-glazing") else "authored-estimate"
        if mid in ("concrete", "skin"):
            mjs["reference"] = "en-1992-1-1"
        if mid == "eps":
            mjs["reference"] = "en-iso-6946"
        if mid == "violet-steel":
            mjs["reference"] = "en-10210-2"
        if mid == "triple-glazing":
            mjs["reference"] = "en-iso-10077-1"
        out.append(mjs)
    return out


PIPE_KG_M = {PIPE_D: 39.0}


def loft_length(s):
    return sum(math.dist(s["pts"][i], s["pts"][i + 1]) for i in range(len(s["pts"]) - 1))


def sol_mass(s):
    if s["kind"] == "loft":
        return loft_length(s) * PIPE_KG_M.get(round(s["r"] * 2, 4), 3.0)
    return sol_volume(s) * DENSITY[s["mat"]]


def mass_shares(s):
    """⚖️ The mass of a solid on the bones that carry it: (bone, kg, centre). What a cantilevered box holds is divided at its support line."""
    kg, c, name = sol_mass(s), sol_centre(s), s["storey"]
    if s["member"] not in (None, "house") or s["bone"] != "house" or s["kind"] != "prism" or name not in CANT:
        return [(s["member"] or s["bone"], kg, c)]
    out = []
    for bone, part in ((CANT[name], beyond(name, s["fp"])), ("house", beyond(name, s["fp"], False))):
        if part:
            x, z = centroid(part)
            out.append((bone, kg * abs(area(part) / area(s["fp"])), (x, c[1], z)))
    return out


def bone_frames(m):
    g, mid, top = BX["ground"], BX["middle"], BX["top"]
    f = {}
    f["site"] = ((0, 0, 0), (1, 0, 0), PLOT_X[1])
    f["house"] = ((0, 0, 0), (1, 0, 0), 7.0)
    f["pool-water"] = ((0, 0, 0), (1, 0, 0), POOL_X[1])
    cz = PIVOT[1] + SUPPORT["ground"][1]
    f["valley-cantilever"] = ((PIVOT[0], g.ffl - SLAB_T / 2, cz), (0, 0, -1), cz - g.w(0, g.t[0])[1])
    o = mid.w(SUPPORT["middle"][1], 0)
    f["east-cantilever"] = ((o[0], mid.ffl - SLAB_T / 2, o[1]), (mid.c, 0, mid.sn), mid.s[1] - SUPPORT["middle"][1])
    o = top.w(SUPPORT["top"][1], 0)
    f["west-cantilever"] = ((o[0], top.ffl - SLAB_T / 2, o[1]), (-top.c, 0, -top.sn), SUPPORT["top"][1] - top.s[0])
    f["slider"] = ((SLIDER["origin"][0], SLIDER["origin"][1], 0), (1, 0, 0), SLIDER["q"][1] - SLIDER["q"][0])
    return f


BONE_TITLES = {
    "site": T("Plot with terrain, pool and veranda (fixed root)", "Grundstück mit Gelände, Pool und Veranda (feste Wurzel)"),
    "house": T("House: cellar, the three boxes over their supports and the stair core", "Haus: Keller, die drei Boxen über ihren Auflagern und der Treppenkern"),
    "valley-cantilever": T("Ground-floor box cantilevering 3 m over the veranda (ribbed floor and roof of two skins)", "Erdgeschossbox, 3 m über die Veranda auskragend (Rippenboden und Rippendach aus zwei Schalen)"),
    "east-cantilever": T("Middle box cantilevering east as a storey-high bridge wall", "Mittlere Box, als geschosshohe Brückenwand nach Osten auskragend"),
    "west-cantilever": T("Top box cantilevering west on its two storey-high bridge walls", "Obere Box, auf ihren zwei geschosshohen Brückenwänden nach Westen auskragend"),
    "slider": T("Sliding glass panel of the hobby room", "Glasschiebeflügel des Hobbyraums"),
    "pool-water": T("Pool water", "Poolwasser"),
}
def world_room(name, room):
    """🧭️ The outline of a room in the plan frame (x, z), counter-clockwise, and its area to one decimal."""
    pts = ccw([BX[name].w(*p) for p in room[4]])
    return pts, round(abs(area(pts)) + 1e-6, 1)


def outer_line(bx, side, a, b):
    """🚪️ The line of an opening in an outer wall, on the axis of the wall, in the frame of the box."""
    mid = {"S": bx.t[0] + WALL_T / 2, "N": bx.t[1] - WALL_T / 2, "W": bx.s[0] + WALL_T / 2, "E": bx.s[1] - WALL_T / 2}[side]
    return ((a, mid), (b, mid)) if side in "SN" else ((mid, a), (mid, b))


def swings(name):
    """🚪️ Every hinged door of a storey: id, hinge point and closing point on the axis of its wall, the room it opens into and the thickness of its wall."""
    bx = BX[name]
    out = []
    for k, (side, a, b, sill, head, kind, mull, room, lkind) in enumerate(OPENINGS[name]):
        if (name, k) in OUTER_SWING:
            hinge, into = OUTER_SWING[(name, k)]
            p, q = outer_line(bx, side, a, b)
            out.append(("outer-%d" % k, p if hinge == "start" else q, q if hinge == "start" else p, into, WALL_T))
    on = lambda v, w: abs((v[0] - w[2][0]) * (w[3][1] - w[2][1]) - (v[1] - w[2][1]) * (w[3][0] - w[2][0])) < 1e-6
    for did, kind, rooms, p, q, head, hinge, into in DOORS[name]:
        if kind == "door":
            th = next((w[4] for w in WALLS[name] if w[1] == "box" and on(p, w) and on(q, w)), PARTITION_T)
            out.append((did, p if hinge == "start" else q, q if hinge == "start" else p, into, th))
    return out


def layout_json(name):
    """🗺️ The layout of a storey from the tables the solids and the drawings are built from: rooms, openings and fixtures in the plan frame."""
    bx = BX[name]
    pt = lambda p: [r4(v) for v in bx.w(*p)]
    rooms = []
    for room in ROOMS[name]:
        pts, a = world_room(name, room)
        r = dict(id=room[0], title=T(room[1], room[2]), use=room[3], outline=[[r4(x), r4(z)] for x, z in pts], areaM2=a)
        if room[5]:
            r["ensuiteOf"] = room[5]
        rooms.append(r)
    openings = []
    for k, (side, a, b, sill, head, kind, mull, room, lkind) in enumerate(OPENINGS[name]):
        if lkind is None:
            continue
        for j, (a, b, lkind) in enumerate(LAYOUT_PARTS.get((name, k), [(a, b, lkind)])):
            p, q = outer_line(bx, side, a, b)
            o = dict(id="%s-%s-opening-%d%s" % (name, side.lower(), k, "-%d" % j if (name, k) in LAYOUT_PARTS else ""), kind=lkind, between=[room, "outside"], line=[pt(p), pt(q)], headM=head, sillM=sill)
            if (name, k) in OUTER_SWING:
                o["swing"] = dict(hinge=OUTER_SWING[(name, k)][0], into=OUTER_SWING[(name, k)][1])
            openings.append(o)
    for did, kind, between, p, q, head, hinge, into in DOORS[name]:
        o = dict(id=did, kind=kind, between=list(between), line=[pt(p), pt(q)], headM=head, sillM=0)
        if kind == "door":
            o["swing"] = dict(hinge=hinge, into=into)
        openings.append(o)
    fixtures = [dict(id=f[0], kind=f[1], room=f[2], outline=[[r4(x), r4(z)] for x, z in ccw(bx.rect(*f[3:7]))]) for f in FIXTURES[name]]
    return dict(rooms=rooms, openings=openings, fixtures=fixtures)


STAIR_ROOM = {"cellar": "cellar-hall", "ground": "hall", "middle": "middle-hall", "top": "top-hall"}
def stairs_json():
    out = []
    ring_ = [[r4(x), r4(z)] for x, z in ccw(WELL)]
    for name in ORDER[:-1]:
        up = ORDER[ORDER.index(name) + 1]
        n, rise = stair_steps(name)
        out.append(dict(id="stair-" + STOREY_ID[name], to=dict(storey=STOREY_ID[up], room=STAIR_ROOM[up]), outline=ring_, widthM=LANE_W, risers=n, riseM=round(rise, 4), goingM=STAIR_GOING, well=ring_))
        out[-1]["from"] = dict(storey=STOREY_ID[name], room=STAIR_ROOM[name])
    return out


def dashes(sid, pts, L, z=205.0, tone=0.3, bone="house", role="detail"):
    """➖ A dashed line as one open path: dashes of 1.6 mm and gaps of 1.0 mm of paper along a polyline."""
    dash, gap = 1.6 * L / 1000.0, 1.0 * L / 1000.0
    parts = []
    for a, b in zip(pts[:-1], pts[1:]):
        ln = math.dist(a, b)
        if ln < 1e-6:
            continue
        n = max(1, int(round((ln + gap) / (dash + gap))))
        step = (ln + gap) / n
        for i in range(n):
            u0, u1 = i * step / ln, min(1.0, (i * step + step - gap) / ln)
            parts.append("M%s %s L%s %s" % (r4(a[0] + u0 * (b[0] - a[0])), r4(a[1] + u0 * (b[1] - a[1])), r4(a[0] + u1 * (b[0] - a[0])), r4(a[1] + u1 * (b[1] - a[1]))))
    return dict(id=sid, bone=bone, role=role, z=z, filled=False, tone=tone, kind="path", d=" ".join(parts))


def label(tid, lines, c, L, ang):
    """🏷️ Lines of lettering (en, de, size) stacked about a point and turned with their room: the text shapes and the box they fill before the turn."""
    mm = L / 1000.0
    heights = [size * mm for en, de, size in lines]
    w = max(max(len(en), len(de)) * TEXT_ASPECT * h for (en, de, size), h in zip(lines, heights))
    total = sum(1.45 * h for h in heights) - 0.45 * heights[-1]
    up = (-math.sin(math.radians(ang)), math.cos(math.radians(ang)))
    shapes, top = [], total / 2
    for i, ((en, de, size), h) in enumerate(zip(lines, heights)):
        off = top - h / 2
        x, y = baseline((c[0] + up[0] * off, c[1] + up[1] * off), h, ang)
        shapes.append(text_shape("%s-%d" % (tid, i), x, y, en, de, size, rot=ang))
        top -= 1.45 * h
    return shapes, (c[0] - w / 2, c[1] - total / 2, c[0] + w / 2, c[1] + total / 2)


def edge_distance(p, ring_):
    best = 1e9
    for i in range(len(ring_)):
        a, b = ring_[i], ring_[(i + 1) % len(ring_)]
        ln = math.dist(a, b)
        t = max(0.0, min(1.0, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / (ln * ln)))
        best = min(best, math.dist(p, (a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]))))
    return best


BRIDGE_DEPTH = CLEAR_H + 2 * SLAB_T
"""🌉️ Depth of a bridge wall from the soffit of its box to the surface of its roof."""


def bridge_section(name):
    """🌉️ Area and second moment of the four skins of the two bridge walls of a box, less the tallest window in the free end of each."""
    a, i = shell.stiffness(BRIDGE_DEPTH)
    sign, val = SUPPORT[name][2], SUPPORT[name][1]
    for side in "SN":
        free = [(h, SLAB_T + sill + h / 2 - BRIDGE_DEPTH / 2) for _, c, w, h, sill in BEAM_WINDOWS[(name, side)] if (c - val) * sign > 0]
        h, e = max(free, default=(0.0, 0.0))
        a, i = a - 2 * SKIN_T * h, i - 2 * SKIN_T * (h ** 3 / 12 + h * e * e)
    return a, i


def ribbed_section():
    """🦴️ Area and second moment of the floor and the roof of the ground-floor box, each two skins of 14 m width tied by webs."""
    width, arm = BOXES["ground"]["s"][1] - BOXES["ground"]["s"][0], (SLAB_T - shell.FLOOR_FINISH - SKIN_T) / 2
    return 4 * width * SKIN_T, 4 * width * (SKIN_T ** 3 / 12 + SKIN_T * arm ** 2)


BRIDGE_TITLE = T("Two bridge walls of two 60 mm skins each, 3500 mm high, C30/37, less their windows", "Zwei Brückenwände aus je zwei 60-mm-Schalen, 3500 mm hoch, C30/37, abzüglich ihrer Fenster")
SECTIONS = {
    "house": (4.3, 5.8, 1.55, "concrete", T("Skins of the outer and the core walls over the cellar, C30/37 (effective)", "Schalen der Aussen- und Kernwände über dem Keller, C30/37 (wirksam)")),
    "valley-cantilever": (*ribbed_section(), 0.165, "concrete", T("Ribbed floor and roof, each two 60 mm skins 330 mm apart over all, 14 m wide, C30/37", "Rippenboden und Rippendach, je zwei 60-mm-Schalen, zusammen 330 mm hoch, 14 m breit, C30/37")),
    "east-cantilever": (*bridge_section("middle"), BRIDGE_DEPTH / 2, "concrete", BRIDGE_TITLE),
    "west-cantilever": (*bridge_section("top"), BRIDGE_DEPTH / 2, "concrete", BRIDGE_TITLE),
}


IMPOSED = {"east-cantilever": 6000 * 6.04, "west-cantilever": 2000 * 6.01, "valley-cantilever": 6000 * 14.0}
"""🧍️ Characteristic imposed line loads of the cantilevers in N/m: 2.0 kN/m2 on the floor and 4.0 kN/m2 on a roof terrace."""
SLAB_BARS = (10, 200)
"""🔩️ Bars added to the mesh in the upper skin of the floor and the roof over the support of the valley cantilever: diameter and spacing in mm."""


def support_bars(frames, masses):
    """🔩️ The bars over the supports of the cantilevers from the characteristic moments: per bridge wall count, diameter and required area, and for the ribbed slabs the required and the provided area per metre. The valley wall of the top box leaves the middle box farther back than the hill wall, so the bars of both are those of its longer free length."""
    out = {}
    for bid, imposed in IMPOSED.items():
        ln = frames[bid][2]
        g, q = masses[bid][0] * 9.81 * ln / 2, imposed * ln ** 2 / 2
        if bid == "west-cantilever":
            free = min(p for p in bearings("top", "S") if p > SUPPORT["top"][1]) - BX["top"].s[0]
            g, q = g * (free / ln) ** 2, q * (free / ln) ** 2
            a, i = bridge_section("top")
            w = 2 * (g + q) / free ** 2
            out["valley-wall"] = dict(freeM=round(free, 2), tipDeflectionMm=round((w * free ** 4 / (8 * 11e9 * i) + w * free ** 2 / (2 * 11e9 / 2.4 * a / 1.2)) * 1000, 1), limitMm=round(free / 250 * 1000, 1))
        if bid == "valley-cantilever":
            need = (1.35 * g + 1.5 * q) / 2 / 14.0 / (SLAB_T - shell.FLOOR_FINISH - SKIN_T) / 435e6 * 1e4
            have = 1.88 + math.pi * SLAB_BARS[0] ** 2 / 400 * 1000 / SLAB_BARS[1]
            assert have >= need, (bid, need, have)
            out[bid] = dict(permanentKNm=round(g / 1000), imposedKNm=round(q / 1000), needCm2PerM=round(need, 2), haveCm2PerM=round(have, 2))
        else:
            count, d, need = shell.chord(g, q, BRIDGE_DEPTH)
            out[bid] = dict(permanentKNm=round(g / 1000), imposedKNm=round(q / 1000), count=count, diameterMm=d, needCm2=need, haveCm2=round(count * math.pi * d * d / 400, 1))
    return out


def bar_text(bars):
    """🔩️ The bars over the supports in words, English and German."""
    e, w = bars["east-cantilever"], bars["west-cantilever"]
    return (f"over the supports in the upper chord of each bridge wall, half in each skin, {e['count']} bars of {e['diameterMm']} mm (middle box) and {w['count']} bars of {w['diameterMm']} mm (top box), in the upper skins of the valley cantilever {SLAB_BARS[0]} mm bars every {SLAB_BARS[1]} mm",
            f"über den Auflagern im Obergurt jeder Brückenwand, je zur Hälfte in jeder Schale, {e['count']} Stäbe {e['diameterMm']} mm (mittlere Box) und {w['count']} Stäbe {w['diameterMm']} mm (obere Box), in den oberen Schalen der Talauskragung Stäbe {SLAB_BARS[0]} mm alle {SLAB_BARS[1]} mm")


def bearings(name, side):
    """🎯️ Where a wall bears or is loaded, along its side: the support line of its cantilever, the axes of the walls below and above that cross it and the entrance column."""
    bx = BX[name]
    a, b = (bx.w(*p) for p in outer_line(bx, side, *(bx.s if side in "SN" else bx.t)))
    k = 0 if side in "SN" else 1
    lines = []
    for other in ORDER[max(0, ORDER.index(name) - 1):ORDER.index(name) + 2]:
        if abs(BX[other].ang - bx.ang) > 1e-9:
            lines += [[BX[other].w(*p) for p in outer_line(BX[other], face, *(BX[other].s if face in "SN" else BX[other].t))] for face in "SENW"]
            if ORDER.index(other) < ORDER.index(name):
                lines += [[frame_pt(other, w[1], w[2]), frame_pt(other, w[1], w[3])] for w in WALLS[other] if w[5] == "concrete"]
    out = [bx.local(a[0] + x[0] * (b[0] - a[0]), a[1] + x[0] * (b[1] - a[1]))[k] for p, q in lines for x in [seg_x(a, b, p, q)] if x]
    axis, val, _ = SUPPORT[name]
    out += [val] if (axis == "s") == (side in "SN") else []
    out += [bx.local(*entrance_column())[k]] if (name, side) == ("middle", "N") else []
    return sorted(out)


def check_beams():
    """🌉️ Refuses a window that weakens a wall which works as a beam: too near to a bearing, too large in a free end, without its chord, or without a post as wide as the wider of two neighbours."""
    for name in ("ground", "middle", "top"):
        axis, val, sign = SUPPORT[name]
        for side in (side for side in "SENW" if (name, side) not in HUNG):
            holes = sorted(o[1:5] + (o[5],) for o in OPENINGS[name] if o[0] == side and o[5] != "loggia")
            points = bearings(name, side)
            real = [p for p in points if abs(p - val) > 1e-9] or points
            for a, b, sill, head, kind in holes:
                near = min((max(a - p, p - b) for p in points), default=9.0)
                assert near >= SUPPORT_CLEAR - 1e-3, (name, side, a, b, "bearing", round(near, 3))
                bridge = (name, side) in BEAM_WINDOWS
                free = bridge and ((axis == "s") == (side in "SN") and ((a + b) / 2 - val) * sign > 0 or name != "ground" and not real[0] < (a + b) / 2 < real[-1])
                assert not free or max(b - a, head - sill) <= SMALL + 1e-9, (name, side, a, b, "free end")
                assert kind != "window" or not bridge or sill >= CHORD and CLEAR_H + SLAB_T - head >= CHORD, (name, side, a, b, "chord")
            for (a, b, *_), (c, d, *_) in zip(holes, holes[1:]):
                assert (name, side) not in BEAM_WINDOWS or c - b >= max(b - a, d - c), (name, side, b, c, "post")


def rig_json(m, masses):
    frames = bone_frames(m)
    bones = []
    for bid in ["site", "house", "valley-cantilever", "east-cantilever", "west-cantilever", "slider", "pool-water"]:
        o, d, ln = frames[bid]
        abd = math.degrees(math.asin(max(-1, min(1, d[2]))))
        ang = math.degrees(math.atan2(d[1], d[0])) if abs(d[0]) + abs(d[1]) > 1e-9 else 0.0
        if d[0] < 0 and abs(d[1]) < 1e-9:
            ang, abd = 0.0, (180 - abd if abd >= 0 else -180 - abd)
        b = dict(id=bid, parent=None if bid == "site" else ("site" if bid in ("house", "pool-water") else "house"), title=BONE_TITLES[bid], x=r4(o[0]), y=r4(o[1]))
        if abs(o[2]) > 1e-9:
            b["z"] = r4(o[2])
        b["angleDeg"] = r4(ang)
        if abs(abd) > 1e-9:
            b["abductionDeg"] = r4(abd)
        b["lengthM"] = r4(ln)
        b["joint"] = dict(type="prismatic", axisDeg=0, minM=0, maxM=r4(SLIDER["travel"])) if bid == "slider" else dict(type="fixed")
        if bid in masses and masses[bid][0] > 0:
            kg, c = masses[bid]
            rel = [c[k] - o[k] for k in range(3)]
            along = sum(rel[k] * d[k] for k in range(3))
            b["mass"] = dict(kg=round(kg, 1), comX=r4(along), comY=r4(rel[1] - along * d[1]), distribution="uniform" if bid.endswith("cantilever") else "point", source="authored-estimate", reference="en-1991-1-1")
        if bid in SECTIONS:
            a, i, e, mat, title = SECTIONS[bid]
            b["section"] = dict(areaM2=round(a, 5), secondMomentM4=float("%.5g" % i), extremeFibreM=e, material=mat, title=title)
        bones.append(b)
    return dict(kind="structural", root="site", bones=bones), frames


REGIONS = [
    ("roof", "Flat roofs and roof terraces", "Flachdächer und Dachterrassen", "surface", "conditioned", "roof-gravel", "horizontal-plate-up", 1.0, 8.0,
     [("roof-skins", "Two concrete skins of 60 mm", "Zwei Betonschalen von 60 mm", "masonry", "concrete", 0.12, 0.05), ("roof-eps", "EPS core 200 mm", "EPS-Kern 200 mm", "insulation", "eps", 0.20, 5.88), ("roof-finish", "Membrane with gravel or pavers 80 mm", "Abdichtung mit Kies oder Platten 80 mm", "shell", "roof-gravel", 0.08, 0.11)]),
    ("wall-south", "Concrete walls facing the valley (south)", "Betonwände zur Talseite (Süd)", "wall", "conditioned", "skin", "vertical-plate", 0.5, 3.0, "wall"),
    ("wall-north", "Concrete walls facing the hill (north)", "Betonwände zur Bergseite (Nord)", "wall", "conditioned", "skin", "vertical-plate", 0.5, 3.0, "wall"),
    ("wall-east", "Concrete walls facing east", "Betonwände nach Osten", "wall", "conditioned", "skin", "vertical-plate", 0.5, 3.0, "wall"),
    ("wall-west", "Concrete walls facing west", "Betonwände nach Westen", "wall", "conditioned", "skin", "vertical-plate", 0.5, 3.0, "wall"),
    ("glazing", "Windows and glazed fronts: triple glazing Ug 0.6 in thermally broken frames, Uw 0.8 W/m2K", "Fenster und Glasfronten: Dreifachverglasung Ug 0,6 in thermisch getrennten Rahmen, Uw 0,8 W/m2K", "glazing", "conditioned", "triple-glazing", "vertical-plate", 0.5, 2.4,
     [("triple-unit", "Triple glazing unit 48 mm", "Dreifach-Isolierglas 48 mm", "glass", "triple-glazing", 0.048, 1.5)]),
    ("soffit", "Exposed undersides of the cantilevers with their downlights", "Freie Untersichten der Auskragungen mit ihren Einbauleuchten", "surface", "conditioned", "skin", "horizontal-plate-down", 0.0, 5.0,
     [("soffit-upper-skin", "Upper concrete skin 60 mm", "Obere Betonschale 60 mm", "masonry", "concrete", 0.06, 0.03), ("soffit-eps", "EPS core 210 mm", "EPS-Kern 210 mm", "insulation", "eps", 0.21, 6.18), ("soffit-skin", "Lower concrete skin 60 mm, pigmented", "Untere Betonschale 60 mm, pigmentiert", "shell", "skin", 0.06, 0.03)]),
    ("terrain", "Lawn and soil of the plot", "Rasen und Boden des Grundstücks", "surface", "passive", "lawn", "horizontal-plate-up", 1.0, 30.0, []),
    ("hardscape", "Paving, pool shell and retaining walls", "Beläge, Poolbecken und Stützmauern", "surface", "passive", "paving", "horizontal-plate-up", 1.0, 10.0, []),
    ("pool-water", "Pool water with its circulation pump", "Poolwasser mit seiner Umwälzpumpe", "water", "passive", "water", "horizontal-plate-up", 1.0, 4.0, []),
    ("veranda", "Larch veranda", "Lärchenveranda", "surface", "passive", "larch", "horizontal-plate-up", 0.6, 6.0, []),
    ("pipes", "Violet steel pipe", "Violettes Stahlrohr", "surface", "passive", "violet-steel", "cylinder", 0.8, 0.17, []),
    ("railing-glass", "Glass plates of the balcony railings", "Glasscheiben der Balkongeländer", "glazing", "passive", "glass", "vertical-plate", 0.8, 0.85, []),
    ("heat-pump", "Air-to-water heat pump, outdoor unit", "Luft-Wasser-Wärmepumpe, Ausseneinheit", "surface", "passive", "steel-grey", "vertical-plate", 0.5, 1.0, []),
]
WALL_LAYERS = [("inner-skin", "Inner concrete skin 60 mm, fair-faced", "Innere Betonschale 60 mm, Sichtbeton", "masonry", "concrete", 0.06, 0.03), ("eps", "EPS core 280 mm", "EPS-Kern 280 mm", "insulation", "eps", 0.28, 8.24), ("skin", "Outer concrete skin 60 mm, pigmented", "Äussere Betonschale 60 mm, pigmentiert", "shell", "skin", 0.06, 0.03)]
RATED = {"heat-pump": 3000, "pool-water": 750, "soffit": 400}
AREAS = {"roof": 230.0, "wall-south": 205.0, "wall-north": 230.0, "wall-east": 84.0, "wall-west": 65.0, "glazing": 127.0, "soffit": 131.0, "terrain": 2711.0, "hardscape": 750.0,
         "pool-water": 40.0, "veranda": 160.0, "pipes": 9.5, "railing-glass": 134.0, "heat-pump": 4.9}


def regions_json():
    out = []
    for rid, en, de, kind, model, mat, geom, sky, lc, layers in REGIONS:
        if layers == "wall":
            layers = WALL_LAYERS
        r = dict(id=rid, title=T(en, de), kind=kind, model=model, material=mat, areaM2=AREAS.get(rid, 10.0), characteristicLengthM=lc, geometry=geom, skyViewFactor=sky,
                 layers=[dict(id=l[0], title=T(l[1], l[2]), kind=l[3], material=l[4], thicknessM=l[5], resistanceM2KW=l[6], source="literature", reference="en-iso-6946") for l in layers],
                 heatCapacityJM2K=sum(DENSITY[l[4]] * l[5] * 1000 for l in layers) if layers else 50000)
        if model == "conditioned":
            r["conditioned"] = dict(interiorTempC=20, interiorFilmM2KW=0.13)
        r["ratedPowerW"] = RATED.get(rid, 0)
        r["ratedPowerBasis"] = "electrical-input" if rid in RATED else "passive"
        r["source"] = "authored-estimate"
        r["reference"] = "heat-pump-catalogue" if rid in RATED else "en-iso-6946"
        out.append(r)
    return out


SUN = {"roof": 1.0, "wall-south": 0.9, "wall-north": 0.0, "wall-east": 0.4, "wall-west": 0.4, "glazing": 0.6, "soffit": 0.0, "terrain": 0.8, "hardscape": 0.7, "pool-water": 0.9, "veranda": 0.6, "pipes": 0.7, "railing-glass": 0.7, "heat-pump": 0.1}


def binding(scale=1.0):
    return dict(regions={r[0]: dict(exposedFraction=1, sunlitFraction=round(SUN[r[0]] * scale, 3)) for r in REGIONS}, emitters={})


def dist_load(lid, kind, en, de, bone, ln, wy, ref, wz=None):
    d = dict(bone=bone, fromM=0, toM=r4(ln), wxNPerM=0, wyNPerM=wy)
    if wz is not None:
        d["wzNPerM"] = wz
    return dict(id=lid, kind=kind, title=T(en, de), fxN=0, fyN=0, distributed=d, source="literature", reference=ref)


def poses_json(frames):
    le, lw, lv = frames["east-cantilever"][2], frames["west-cantilever"][2], frames["valley-cantilever"][2]
    mid, top, g = BX["middle"], BX["top"], BX["ground"]
    wm, wt, wg = mid.t[1] - mid.t[0], top.t[1] - top.t[0], g.s[1] - g.s[0]
    live = [
        dist_load("live-east-cantilever", "live", "Floor 2.0 kN/m2 and roof balcony 4.0 kN/m2 on the east cantilever", "Decke 2,0 kN/m2 und Dachbalkon 4,0 kN/m2 auf der Ostauskragung", "east-cantilever", le, -6000 * wm, "en-1991-1-1"),
        dist_load("live-west-cantilever", "live", "Floor 2.0 kN/m2 on the west cantilever", "Decke 2,0 kN/m2 auf der Westauskragung", "west-cantilever", lw, -2000 * wt, "en-1991-1-1"),
        dist_load("live-valley-cantilever", "live", "Floor 2.0 kN/m2 and roof balcony 4.0 kN/m2 on the valley cantilever", "Decke 2,0 kN/m2 und Dachbalkon 4,0 kN/m2 auf der Talauskragung", "valley-cantilever", lv, -6000 * wg, "en-1991-1-1"),
        dist_load("live-house", "live", "Floors 2.0 kN/m2 over the supported part", "Decken 2,0 kN/m2 über dem aufgelagerten Teil", "house", 7.0, -2000 * 36, "en-1991-1-1"),
    ]
    snow = [
        dist_load("snow-east-cantilever", "snow", "Snow 1.0 kN/m2 on the east cantilever roof", "Schnee 1,0 kN/m2 auf dem Dach der Ostauskragung", "east-cantilever", le, -1000 * wm, "en-1991-1-3"),
        dist_load("snow-west-cantilever", "snow", "Snow 1.0 kN/m2 on the west cantilever roof", "Schnee 1,0 kN/m2 auf dem Dach der Westauskragung", "west-cantilever", lw, -1000 * wt, "en-1991-1-3"),
        dist_load("snow-valley-cantilever", "snow", "Snow 1.0 kN/m2 on the valley cantilever roof", "Schnee 1,0 kN/m2 auf dem Dach der Talauskragung", "valley-cantilever", lv, -1000 * wg, "en-1991-1-3"),
    ]
    wind = [
        dist_load("wind-east-cantilever", "wind", "Wind 0.6 kN/m2 from the valley on the wall of the east cantilever", "Wind 0,6 kN/m2 von der Talseite auf die Wand der Ostauskragung", "east-cantilever", le, 0, "en-1991-1-4", 600 * 3.35),
        dist_load("wind-west-cantilever", "wind", "Wind 0.6 kN/m2 from the valley on the wall of the west cantilever", "Wind 0,6 kN/m2 von der Talseite auf die Wand der Westauskragung", "west-cantilever", lw, 0, "en-1991-1-4", 600 * 3.35),
        dist_load("wind-house", "wind", "Wind 0.6 kN/m2 from the valley on the valley fronts", "Wind 0,6 kN/m2 von der Talseite auf die Talfassaden", "house", 7.0, 0, "en-1991-1-4", 600 * 12.0),
    ]

    def pose(pid, en, de, den, dde, loads, bones=None, sun=1.0):
        return dict(id=pid, title=T(en, de), description=T(den, dde), bones=bones or {}, ground="authored", contacts=[], thermal=binding(sun), loads=loads)

    return [
        pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight on a clear winter day, all glazing closed.", "Das Haus unter Eigengewicht an einem klaren Wintertag, alle Verglasungen geschlossen.", []),
        pose("live-load", "Imposed load", "Nutzlast", "Imposed loads of EN 1991-1-1 category A: 2.0 kN/m2 on the floors and 4.0 kN/m2 on the roof balconies of the cantilevers.", "Nutzlasten nach EN 1991-1-1 Kategorie A: 2,0 kN/m2 auf den Decken und 4,0 kN/m2 auf den Dachbalkonen der Auskragungen.", live),
        pose("snow", "Snow", "Schnee", "Snow of 1.0 kN/m2 on the flat roofs and roof terraces, overcast sky.", "Schnee von 1,0 kN/m2 auf den Flachdächern und Dachterrassen, bedeckter Himmel.", snow, sun=0.1),
        pose("wind", "Wind from the valley", "Wind von der Talseite", "Wind with a peak velocity pressure of 0.6 kN/m2 blowing up the slope on the valley fronts.", "Wind mit einem Spitzengeschwindigkeitsdruck von 0,6 kN/m2, der den Hang hinauf auf die Talfassaden bläst.", wind, sun=0.5),
        pose("glazing-open", "Hobby room open", "Hobbyraum geöffnet", "The sliding glass panel of the hobby room stands open towards the veranda and the pool.", "Der Glasschiebeflügel des Hobbyraums steht zur Veranda und zum Pool offen.", [], bones={"slider": {"dx": r4(SLIDER["travel"])}}),
    ]


def clips_json():
    def clip_(cid, en, de, den, dde, dur, loop, keys, tracks, phases, events):
        return dict(id=cid, title=T(en, de), description=T(den, dde), durationS=dur, fps=30, loop=loop, rootMotion="none", keys=keys, contacts=[], phases=phases, events=events, tracks=tracks)

    sun_tracks = []
    for rid, f in SUN.items():
        if f > 0:
            morning, noon, evening = {"wall-east": (1.0, 0.4, 0.0), "wall-west": (0.0, 0.4, 1.0)}.get(rid, (0.3 * f, f, 0.3 * f))
            sun_tracks.append(dict(target="region:%s:sunlitFraction" % rid, ease="smooth", keys=[dict(t=0, v=round(morning, 3)), dict(t=6, v=round(noon, 3)), dict(t=12, v=round(evening, 3))]))
    return [
        clip_("sun-and-shade", "Sun and shade", "Sonne und Schatten", "One day of sun passes over the house: the east fronts in the morning, roofs and valley fronts at noon, the west fronts in the evening.", "Ein Sonnentag zieht über das Haus: morgens die Ostfassaden, mittags Dächer und Talfassaden, abends die Westfassaden.", 12, False,
              [dict(t=0, pose="self-weight", ease="smooth"), dict(t=12, pose="self-weight", ease="smooth")], sun_tracks,
              [dict(id="morning", fromS=0, toS=6, title=T("Morning", "Vormittag")), dict(id="afternoon", fromS=6, toS=12, title=T("Afternoon", "Nachmittag"))], [dict(t=6, kind="thermal", title=T("Solar noon", "Sonnenhöchststand"))]),
        clip_("doors-open", "Sliding panel opens", "Schiebeflügel öffnet", "The glass panel of the hobby room slides open along its track and closes again.", "Der Glasflügel des Hobbyraums gleitet in seiner Schiene auf und wieder zu.", 8, True,
              [dict(t=0, pose="glazing-open", ease="smooth", bones={"slider": {"dx": 0}}), dict(t=4, pose="glazing-open", ease="smooth"), dict(t=8, pose="glazing-open", ease="smooth", bones={"slider": {"dx": 0}})], [],
              [dict(id="opening", fromS=0, toS=4, title=T("Opening", "Öffnen")), dict(id="closing", fromS=4, toS=8, title=T("Closing", "Schliessen"))], [dict(t=4, kind="motion", title=T("Panel fully open", "Flügel ganz offen"))]),
        clip_("load-ramp", "Imposed load ramps up", "Nutzlast baut sich auf", "The imposed load on floors and roof balconies ramps from zero to its full value and holds.", "Die Nutzlast auf Decken und Dachbalkonen steigt von null auf den vollen Wert und hält.", 6, False,
              [dict(t=0, pose="live-load", ease="smooth"), dict(t=6, pose="live-load", ease="smooth")],
              [dict(target="load:%s" % lid, ease="smooth", keys=[dict(t=0, v=0), dict(t=4, v=1), dict(t=6, v=1)]) for lid in ("live-east-cantilever", "live-west-cantilever", "live-valley-cantilever", "live-house")],
              [dict(id="ramp", fromS=0, toS=4, title=T("Ramp", "Aufbau")), dict(id="hold", fromS=4, toS=6, title=T("Hold", "Halten"))], [dict(t=4, kind="load-on", title=T("Imposed load at full value", "Nutzlast vollständig"))]),
    ]


PENS = {50: dict(body=0.35, detail=0.18, texture=0.1, glazing=0.13, ground=0.5), 100: dict(body=0.25, detail=0.13, texture=0.1, glazing=0.13, ground=0.35),
        200: dict(body=0.18, detail=0.13, texture=None, glazing=0.1, ground=0.25), 500: dict(body=0.13, detail=0.1, texture=None, glazing=0.1, ground=0.18)}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES = {
    50: [("concrete", "Reinforced concrete", "Stahlbeton", "lines", 45, 1.0, 0.1), ("eps", "EPS core", "EPS-Kern", "cross", 45, 1.2, 0.1), ("soil", "Soil", "Erdreich", "lines", -45, 1.6, 0.1), ("larch", "Timber", "Holz", "lines", 0, 0.8, 0.1)],
    100: [("concrete", "Reinforced concrete", "Stahlbeton", "lines", 45, 0.8, 0.1), ("eps", "EPS core", "EPS-Kern", "cross", 45, 1.0, 0.1), ("soil", "Soil", "Erdreich", "lines", -45, 1.4, 0.1)],
    200: [("soil", "Soil", "Erdreich", "lines", -45, 1.2, 0.1)],
    500: [],
}
SECTION_A_ANG = 0.0
SECTION_A_T = -0.6
SECTION_A_D = round(-math.sin(math.radians(SECTION_A_ANG)) * PIVOT[0] + math.cos(math.radians(SECTION_A_ANG)) * PIVOT[1] + SECTION_A_T, 4)
SECTION_B_X = 3.0
MARKER_MAX_L = 200


def section_a_line(reach=60.0):
    """✂️ Two points far out on the cut line of section A-A in the plan: the long axis of the middle box."""
    c, sn = math.cos(math.radians(SECTION_A_ANG)), math.sin(math.radians(SECTION_A_ANG))
    return (-sn * SECTION_A_D - c * reach, c * SECTION_A_D - sn * reach), (-sn * SECTION_A_D + c * reach, c * SECTION_A_D + sn * reach)
STOREY_ID = {"cellar": "cellar", "ground": "ground-floor", "middle": "middle-floor", "top": "top-floor"}
STOREY_TITLE = {"cellar": T("Cellar", "Keller"), "ground": T("Ground floor", "Erdgeschoss"), "middle": T("Middle floor", "Mittelgeschoss"), "top": T("Top floor", "Obergeschoss")}


def stroke(sid, pts, role="detail", z=200.0, closed=False, tone=0.1, bone="house", filled=False):
    return dict(id=sid, bone=bone, role=role, z=z, filled=filled, tone=tone, kind="poly", points=[[r4(a), r4(b)] for a, b in pts], closed=closed)


TEXT_ASPECT = 0.6
GLYPH_ADVANCE = 0.55


def mask(sid, pts, z, bone="site"):
    """⬜️ A paper mask of a drawing: filled in the paper tone and never stroked, it hides what lies below it."""
    return dict(id=sid, bone=bone, role="detail", z=z, filled=True, tone=1.0, mask=True, kind="poly", points=[[r4(a), r4(b)] for a, b in pts], closed=True)


def cut_tone(mat, L):
    """⬛️ The tone of a cut face: walls are solid black from 1:200."""
    return 0.0 if L >= 200 and mat in ("concrete", "skin", "eps", "partition") else CUT_TONE[mat]


def arrow(sid, a, b, L, z=212.0):
    """➡️ A line from a to b with an open head at b, the head 2 mm of paper long."""
    ln = math.dist(a, b)
    d, k = ((b[0] - a[0]) / ln, (b[1] - a[1]) / ln), L / 1000.0
    return [stroke(sid, [a, b], z=z, tone=0.0), stroke(sid + "-head", [(b[0] - (2.0 * d[0] + 0.8 * d[1]) * k, b[1] - (2.0 * d[1] - 0.8 * d[0]) * k), b, (b[0] - (2.0 * d[0] - 0.8 * d[1]) * k, b[1] - (2.0 * d[1] + 0.8 * d[0]) * k)], z=z, tone=0.0)]


def text_shape(tid, x, y, en, de, size, anchor="middle", bold=False, rot=0.0):
    """🔤️ A `text` shape of a drawing: its baseline anchor in the metres of the forward view, both languages, the paper height in millimetres and the angle of its baseline."""
    out = dict(kind="text", id=tid, x=r4(x), y=r4(y), text=T(en, de), sizeMm=size, anchor=anchor)
    if bold:
        out["weight"] = "bold"
    if abs(rot) > 1e-9:
        out["rotationDeg"] = round(rot, 2)
    return out


def level_figure(v):
    """🎚️ A level in metres with sign and two decimals in both languages; the finished ground floor is ±0.00."""
    en = "±0.00" if abs(v) < 5e-3 else ("+%.2f" % v if v > 0 else "−%.2f" % -v)
    return en, en.replace(".", ",")


def turn(ang):
    """🔄️ An angle folded into (-90, 90], so that text along it reads from the bottom or from the right."""
    while ang > 90.0 + 1e-9:
        ang -= 180.0
    while ang <= -90.0 + 1e-9:
        ang += 180.0
    return ang


def baseline(c, h, ang):
    """⚓️ The middle baseline anchor of a line of text h high whose box is centred on c and turned by ang degrees."""
    a = math.radians(ang)
    return c[0] + 0.36 * h * math.sin(a), c[1] - 0.36 * h * math.cos(a)


def figure(v, fmt="%.2f"):
    """🔢️ A figure in both languages: the decimal point of the English text is the decimal comma of the German one."""
    en = fmt % v
    return en, en.replace(".", ",")


def seg_hits(ax, ay, bx, by, x0, y0, x1, y1):
    if max(ax, bx) < x0 or min(ax, bx) > x1 or max(ay, by) < y0 or min(ay, by) > y1:
        return False
    if (x0 <= ax <= x1 and y0 <= ay <= y1) or (x0 <= bx <= x1 and y0 <= by <= y1):
        return True
    dx, dy, t0, t1 = bx - ax, by - ay, 0.0, 1.0
    for p, q in ((-dx, ax - x0), (dx, x1 - ax), (-dy, ay - y0), (dy, y1 - ay)):
        if abs(p) < 1e-12:
            if q < 0:
                return False
        else:
            t = q / p
            if p < 0:
                t0 = max(t0, t)
            else:
                t1 = min(t1, t)
            if t0 > t1:
                return False
    return True


def seg_cross(a, b, c, d):
    o = lambda p, q, r: (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    return o(a, b, c) * o(a, b, d) < 0 and o(c, d, a) * o(c, d, b) < 0


class Scene:
    """🧹️ What a drawing already shows, so that lettering is set where it touches no line: the edges of every shape with their paint order, the filled shapes that hide the edges below them and the hatched cut faces."""
    CELL = 2.0

    def __init__(self, geo, view, ang=0.0):
        self.view, self.ang, self.segs, self.grid, self.fills, self.hatched, self.boxes, self.hatch_ok = view, ang, [], {}, [], [], [], False
        for sh in geo:
            self.shape(sh)

    def shape(self, sh):
        kind, r, closed = sh["kind"], 0.0, True
        if kind == "rect":
            x, y, w, h = sh["x"], sh["y"], sh["w"], sh["h"]
            rings = [[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]]
        elif kind == "poly":
            rings, closed = [[tuple(p) for p in sh["points"]]], sh["closed"]
        elif kind == "path":
            rings, closed = [], "Z" in sh["d"]
            for part in sh["d"].split("M")[1:]:
                nums = part.replace("Z", " ").replace("L", " ").split()
                rings.append([(float(nums[i]), float(nums[i + 1])) for i in range(0, len(nums), 2)])
        elif kind == "loft":
            i, j = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}[self.view]
            rings, closed, r = [[(s["at"][i], s["at"][j]) if self.ang == 0.0 else (turned((s["at"][0], s["at"][2]), self.ang)[0], s["at"][1]) for s in sh["sections"]]], False, sh["sections"][0]["rx"]
        else:
            return
        for ring in rings:
            for k in range(len(ring) if closed else len(ring) - 1):
                self.seg(ring[k], ring[(k + 1) % len(ring)], sh["z"], r)
        if sh.get("filled") and closed:
            pts = [p for ring in rings for p in ring]
            entry = ((min(p[0] for p in pts), min(p[1] for p in pts), max(p[0] for p in pts), max(p[1] for p in pts)), rings, sh["z"])
            self.fills.append(entry)
            if sh.get("hatch"):
                self.hatched.append(entry)

    def seg(self, a, b, z=1e9, r=0.0):
        self.segs.append((a[0], a[1], b[0], b[1], z, r))
        for cx in range(int(math.floor((min(a[0], b[0]) - r) / self.CELL)), int(math.floor((max(a[0], b[0]) + r) / self.CELL)) + 1):
            for cy in range(int(math.floor((min(a[1], b[1]) - r) / self.CELL)), int(math.floor((max(a[1], b[1]) + r) / self.CELL)) + 1):
                self.grid.setdefault((cx, cy), []).append(len(self.segs) - 1)

    def reserve(self, box, ang=0.0):
        pts = self.corners(box, ang)
        self.boxes.append((min(p[0] for p in pts), min(p[1] for p in pts), max(p[0] for p in pts), max(p[1] for p in pts)))
        for a, b in ((0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)):
            self.seg(pts[a], pts[b])

    @staticmethod
    def corners(box, ang=0.0):
        x0, y0, x1, y1 = box
        cx, cy, c, sn = (x0 + x1) / 2, (y0 + y1) / 2, math.cos(math.radians(ang)), math.sin(math.radians(ang))
        return [(cx + (x - cx) * c - (y - cy) * sn, cy + (x - cx) * sn + (y - cy) * c) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]

    @staticmethod
    def inside(p, rings):
        odd = False
        for ring in rings:
            for k in range(len(ring)):
                a, b = ring[k], ring[(k + 1) % len(ring)]
                if (a[1] > p[1]) != (b[1] > p[1]) and p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]):
                    odd = not odd
        return odd

    def cover(self, pts):
        best = -1.0
        x0, y0, x1, y1 = min(p[0] for p in pts), min(p[1] for p in pts), max(p[0] for p in pts), max(p[1] for p in pts)
        for bb, rings, z in self.fills:
            if z > best and bb[0] <= x0 and bb[1] <= y0 and bb[2] >= x1 and bb[3] >= y1 and all(self.inside(p, rings) for p in pts):
                best = z
        return best

    def free(self, box, pad, ang=0.0):
        """✅️ Whether a box, grown by `pad` and turned by `ang` degrees about its centre, touches no visible edge, no other lettering and no hatched cut face."""
        x0, y0, x1, y1 = box[0] - pad, box[1] - pad, box[2] + pad, box[3] + pad
        cx, cy, c, sn = (x0 + x1) / 2, (y0 + y1) / 2, math.cos(math.radians(ang)), math.sin(math.radians(ang))
        pts = self.corners((x0, y0, x1, y1), ang) + [(cx, cy)]
        ax0, ay0, ax1, ay1 = min(p[0] for p in pts), min(p[1] for p in pts), max(p[0] for p in pts), max(p[1] for p in pts)
        for bb, rings, z in ([] if self.hatch_ok else self.hatched):
            if bb[0] <= ax1 and bb[2] >= ax0 and bb[1] <= ay1 and bb[3] >= ay0 and any(self.inside(p, rings) for p in pts):
                return False
        local = lambda x, y: (cx + (x - cx) * c + (y - cy) * sn, cy - (x - cx) * sn + (y - cy) * c)
        cover, seen = None, set()
        for gx in range(int(math.floor(ax0 / self.CELL)), int(math.floor(ax1 / self.CELL)) + 1):
            for gy in range(int(math.floor(ay0 / self.CELL)), int(math.floor(ay1 / self.CELL)) + 1):
                for idx in self.grid.get((gx, gy), ()):
                    if idx in seen:
                        continue
                    seen.add(idx)
                    sx0, sy0, sx1, sy1, z, r = self.segs[idx]
                    (px, py), (qx, qy) = local(sx0, sy0), local(sx1, sy1)
                    if seg_hits(px, py, qx, qy, x0 - r, y0 - r, x1 + r, y1 + r):
                        if cover is None:
                            cover = self.cover(pts)
                        if z >= cover:
                            return False
        return True

    def crossings(self, a, b):
        return sum(1 for s in self.segs if seg_cross(a, b, (s[0], s[1]), (s[2], s[3])))


def text_block(tid, lines, cx, cy, L, anchor="middle"):
    """🧾️ Lines of lettering, each (en, de, size), stacked about a point: one text shape per line and the box they fill in the metres of the drawing."""
    mm = L / 1000.0
    heights = [size * mm for en, de, size in lines]
    w = max(max(len(en), len(de)) * TEXT_ASPECT * h for (en, de, size), h in zip(lines, heights))
    total = sum(1.45 * h for h in heights) - 0.45 * heights[-1]
    x = cx - w / 2 if anchor == "start" else cx
    shapes, top = [], cy + total / 2
    for i, ((en, de, size), h) in enumerate(zip(lines, heights)):
        shapes.append(text_shape("%s-%d" % (tid, i), x, top - h / 2 - 0.36 * h, en, de, size, anchor))
        top -= 1.45 * h
    return shapes, (cx - w / 2, cy - total / 2, cx + w / 2, cy + total / 2)


def place(scene, tid, lines, pref, L, reach, anchor="middle", keep=None):
    """📍️ Lettering set at the free place nearest a preferred point within `reach` metres; nothing where no place is free."""
    mm = L / 1000.0
    step, pad = max(0.1, 0.9 * mm), 0.5 * mm
    n = int(reach / step)
    for i, j in sorted(((i, j) for i in range(-n, n + 1) for j in range(-n, n + 1)), key=lambda c: c[0] ** 2 + c[1] ** 2):
        shapes, box = text_block(tid, lines, pref[0] + i * step, pref[1] + j * step, L, anchor)
        if (keep is None or keep(box)) and scene.free(box, pad):
            scene.reserve(box)
            return shapes
    return []


def meets(ring_, line, closed):
    """✂️ Whether a line, closed to an outline or open, crosses or enters a ring, or surrounds it."""
    edges = lambda p, c: [(p[i], p[(i + 1) % len(p)]) for i in range(len(p) if c else len(p) - 1)]
    return any(within(q, ring_) for q in line) or (closed and any(within(q, line) for q in ring_)) or any(seg_cross(a, b, c, d) for a, b in edges(ring_, True) for c, d in edges(line, closed))


def room_labels(m, name, prefix, scene):
    """🏷️ Every room of a floor plan with its name and, at 1:50 and 1:100, its area below: turned with its box and set inside its outline at the free place nearest its middle, clear of furniture and door swings."""
    L, bx = m.L, BX[name]
    mm = L / 1000.0
    pad, step = 0.4 * mm, max(0.1, 0.8 * mm)
    out = []
    furniture = [(ccw(bx.rect(*f[3:7])), True) for f in FIXTURES[name]] if L in (50, 100) else []
    keep = furniture + ([(sh["points"], False) for sh in door_marks(m, name, prefix) if sh["kind"] == "poly"] if L in (50, 100) else [])
    keep += [(list(section_a_line()), False), ([(SECTION_B_X, PLOT_Z[0] - 5), (SECTION_B_X, PLOT_Z[1] + 5)], False)] if L <= MARKER_MAX_L else []
    for room in ROOMS[name]:
        pts, a = world_room(name, room)
        xs, zs = [p[0] for p in pts], [p[1] for p in pts]
        grid = [(min(xs) + i * step, min(zs) + j * step) for i in range(int((max(xs) - min(xs)) / step) + 1) for j in range(int((max(zs) - min(zs)) / step) + 1)]
        grid = [p for p in grid if within(p, pts)]
        heart = max(grid, key=lambda p: edge_distance(p, pts))
        cands = sorted(grid, key=lambda p: math.dist(p, heart))
        figure_ = figure(a, "%.1f m²")
        sets = [[(room[1], room[2], size), figure_ + (1.8,)] for size in (2.5, 1.8)] if L in (50, 100) else [[(room[1], room[2], 2.5)], [(room[1], room[2], 1.8)]]
        done = None
        fine = [(min(xs) + i * 0.02, min(zs) + j * 0.02) for i in range(int((max(xs) - min(xs)) / 0.02) + 1) for j in range(int((max(zs) - min(zs)) / 0.02) + 1)]
        for strict, spots, snug in ((True, cands, False), (False, cands, False), (False, None, False), (False, None, True)):
            spots = spots or sorted((p for p in fine if within(p, pts)), key=lambda p: math.dist(p, heart))
            for ang in (bx.ang, bx.ang + 90 if bx.ang <= 0 else bx.ang - 90):
                for lines in sets:
                    for c in spots:
                        shapes, box = label("%sroom-%s" % (prefix, room[0]), lines, c, L, ang)
                        trim = (box[2] - box[0]) * (1 - GLYPH_ADVANCE / TEXT_ASPECT) / 2 if snug else -pad
                        corners = Scene.corners((box[0] + trim, box[1] - (0 if snug else pad), box[2] - trim, box[3] + (0 if snug else pad)), ang)
                        if all(within(q, pts) for q in corners) and not any(meets(corners, line, closed) for line, closed in keep) and (not strict or scene.free(box, pad, ang)):
                            done = (shapes if strict else [mask("%sroom-%s-mask" % (prefix, room[0]), corners, 213.0, "house")] + shapes, box, ang)
                            break
                    if done:
                        break
                if done:
                    break
            if done:
                break
        if done is None and L not in (50, 100):
            continue
        if done is None:
            done = label("%sroom-%s" % (prefix, room[0]), sets[-1], heart, L, bx.ang) + (bx.ang,)
            print("NOFIT", name, room[0], L)
        out += done[0]
        scene.reserve(done[1], done[2])
    return out


def plan_level(m, name, prefix, scene):
    """🎚️ The finished floor level of a storey, written once in the room its stair lands in: a small triangle standing on its tip with the figure beside it."""
    L, bx = m.L, BX[name]
    mm = L / 1000.0
    pts = world_room(name, next(r for r in ROOMS[name] if r[0] == STAIR_ROOM[name]))[0]
    inside = lambda box: all(within(q, pts) for q in ((box[0] - 3 * mm, box[1]), (box[2], box[1]), (box[2], box[3]), (box[0] - 3 * mm, box[3])))
    lv = level_figure(bx.ffl - BX["ground"].ffl)
    shapes = place(scene, prefix + "level", [lv + (1.8,)], centroid(pts), L, 4.0, keep=inside)
    for sh in shapes[:1]:
        x = sh["x"] - len(lv[0]) * TEXT_ASPECT * 1.8 * mm / 2 - 1.6 * mm
        shapes = shapes + [stroke(prefix + "level-mark", [(x - 0.9 * mm, sh["y"] + 1.6 * mm), (x, sh["y"]), (x + 0.9 * mm, sh["y"] + 1.6 * mm)], z=230, closed=True, tone=0.0)]
        scene.reserve((x - mm, sh["y"], x + mm, sh["y"] + 1.6 * mm))
    return shapes


def partition_axes(name, side):
    """📏️ Where the inner walls of a storey meet one of its outer walls: the positions of their axes along that wall."""
    bx = BX[name]
    face = {"S": bx.t[0] + WALL_T, "N": bx.t[1] - WALL_T, "W": bx.s[0] + WALL_T, "E": bx.s[1] - WALL_T}[side]
    k = 1 if side in "SN" else 0
    return sorted(bx.q_of(side, p0[1 - k], p0[1 - k])[0] for wid, frame, p0, p1, th, mat in WALLS[name] if frame == "box" and abs(p0[1 - k] - p1[1 - k]) < 1e-6 and min(abs(p0[k] - face), abs(p1[k] - face)) < 0.3)


def dimension_chains(m, name, prefix, scene):
    """📐️ The dimension chains of a floor plan in metres, along one long and one short side of the box, each on the side where they cross less: the openings, the axes of the partitions and the overall length, the first chain 10 mm from the wall and the chains 7 mm apart, ticks of 1.5 mm at 45 degrees, figures of 1.8 mm over their chain; a figure too wide for its stretch stands one row higher."""
    L, bx = m.L, BX[name]
    mm = L / 1000.0
    size = 1.8
    h, pad, tick = size * mm, 0.4 * mm, 0.53 * mm
    first, pitch = 10 * mm, 7 * mm
    ops = side_openings(bx)
    out = []
    for pi, pair in enumerate((("S", "N"), ("E", "W"))):
        best = None
        for side in pair:
            o, d, n, length = bx.side(side)
            ang = turn(bx.ang + (0 if side in "SN" else 90))
            pt = lambda q, off, o=o, d=d, n=n: bx.w(o[0] + q * d[0] - off * n[0], o[1] + q * d[1] - off * n[1])
            least = 4 * TEXT_ASPECT * h + 2 * pad
            stops = sorted(set([0.0, length] + [v for op in ops[side] if op["kind"] != "loggia" for v in (op["q0"], op["q1"])]))
            narrow = [b - a < least for a, b in zip(stops, stops[1:])]
            stops = [v for i, v in enumerate(stops) if i in (0, len(stops) - 1) or not (narrow[i - 1] and narrow[i])]
            axes = sorted(set([0.0, length] + partition_axes(name, side)))
            chains = ([stops] if L in (50, 100) and len(stops) > 2 else []) + ([axes] if L != 500 and len(axes) > 2 else []) + [[0.0, length]]
            cost = sum(scene.crossings(pt(c[0], first + ci * pitch), pt(c[-1], first + ci * pitch)) for ci, c in enumerate(chains))
            if best is None or cost < best[0]:
                best = (cost, chains, pt, ang)
        cost, chains, pt, ang = best
        up = (-math.sin(math.radians(ang)), math.cos(math.radians(ang)))
        base = "%sdim-%d" % (prefix, pi)
        strokes = []
        for ci, chain in enumerate(chains):
            oc = first + ci * pitch
            strokes.append(stroke("%s-%d-line" % (base, ci), [pt(chain[0] - 2 * tick, oc), pt(chain[-1] + 2 * tick, oc)], z=235, tone=0.0))
            strokes += [stroke("%s-%d-tick-%d" % (base, ci, i), [pt(q - tick, oc - tick), pt(q + tick, oc + tick)], z=235, tone=0.0) for i, q in enumerate(chain)]
        for i, q in enumerate(chains[0]):
            ends = q in (chains[-1][0], chains[-1][-1])
            strokes.append(stroke("%s-witness-%d" % (base, i), [pt(q, 2.0 * mm), pt(q, first + ((len(chains) - 1) * pitch if ends else 0.0) + 1.5 * mm)], z=234, tone=0.3))
        for st in strokes:
            scene.shape(st)
        out += strokes
        for ci, chain in enumerate(chains):
            for i, (a, b) in enumerate(zip(chain, chain[1:])):
                en, de = figure(b - a)
                w = len(en) * TEXT_ASPECT * h
                lift = h / 2 + 0.6 * mm + (0.0 if w + 2 * pad <= b - a else h + 0.6 * mm)
                c = pt((a + b) / 2, first + ci * pitch)
                c = (c[0] + up[0] * lift, c[1] + up[1] * lift)
                out.append(text_shape("%s-%d-figure-%d" % (base, ci, i), *baseline(c, h, ang), en, de, size, rot=ang))
                scene.reserve((c[0] - w / 2, c[1] - h / 2, c[0] + w / 2, c[1] + h / 2), ang)
    return out


def side_levels(scene, L):
    """🔻️ The levels of a section or an elevation on its left side: per finished floor and for the roof edge a short line with a triangle standing on it and the height above the finished ground floor over it."""
    mm = L / 1000.0
    h = 1.8 * mm
    zero = BX["ground"].ffl
    edge = min(min(g[0], g[2]) for g in scene.segs if g[4] < 1e8) - 4 * mm
    out = []
    for i, y in enumerate([BX[n].ffl for n in ORDER] + [BX["top"].top + PARAPET_H + CAP_T]):
        en, de = level_figure(y - zero)
        xa, xt = edge - 10 * mm, edge - 1.8 * mm
        out += [stroke("level-%d-line" % i, [(xa, y), (edge, y)], z=230, tone=0.0, bone="site"), stroke("level-%d-mark" % i, [(xt - 0.9 * mm, y + 1.6 * mm), (xt, y), (xt + 0.9 * mm, y + 1.6 * mm)], z=230, closed=True, tone=0.0, bone="site"),
                text_shape("level-%d-figure" % i, *baseline((xa + 3.4 * mm, y + 0.6 * mm + h / 2), h, 0.0), en, de, 1.8)]
    return out


def height_chain(m, view, scene, markers, reverse=False):
    """🪜️ The heights of a section or an elevation on its right side: a chain of the storey heights and one of the overall height, 7 mm apart, with figures of 1.8 mm that run up the chain."""
    L = m.L
    mm = L / 1000.0
    size = 1.8
    h, tick = size * mm, 0.53 * mm
    stops = [BX[n].ffl for n in ORDER] + [BX["top"].top + PARAPET_H + CAP_T]
    edge = max(max(s[0], s[2]) for s in scene.segs if s[4] < 1e8) + ((34 if markers else 10) * mm)
    out = []
    for ci, chain in enumerate((stops, [stops[0], stops[-1]])):
        x = edge + ci * 7 * mm
        out.append(stroke("height-%d-line" % ci, [(x, chain[0] - 2 * tick), (x, chain[-1] + 2 * tick)], z=235, tone=0.0, bone="site"))
        out += [stroke("height-%d-tick-%d" % (ci, i), [(x - tick, y - tick), (x + tick, y + tick)], z=235, tone=0.0, bone="site") for i, y in enumerate(chain)]
        for i, (a, b) in enumerate(zip(chain, chain[1:])):
            en, de = figure(b - a)
            c = (x - h / 2 - 0.6 * mm, (a + b) / 2)
            out.append(text_shape("height-%d-figure-%d" % (ci, i), *baseline(c, h, -90.0 if reverse else 90.0), en, de, size, rot=90.0))
    return out


def outdoor_labels(m, scene, site, frame=None):
    """🌳️ The lettering of a roof plan or a site plan: the house name on a site plan, the roofs and outdoor places with their levels on a roof plan."""
    L = m.L
    zero = BX["ground"].ffl
    lv = lambda y: level_figure(y - zero)
    name = 2.2
    path = (13.5, (PATH_Z[0] + PATH_Z[1]) / 2)
    if site:
        items = [("house-name", ("Stacked Box House", "Haus aus gestapelten Boxen"), None, (PLOT_X[0] + 9.0, PLOT_Z[1] - 2.0), 14.0),
                 ("roof", None, BX["top"].top + PARAPET_H + CAP_T, BX["top"].w(-2.0, -0.6), 4.0),
                 ("terrace", None, TERRACE_Y, (8.7, -8.0), 5.0), ("entrance", None, 0.0, path, 5.0)]
    else:
        items = [("roof", ("Flat roof", "Flachdach"), BX["top"].top + PARAPET_H + CAP_T, BX["top"].w(-2.0, -0.6), 4.0),
                 ("terrace-east", ("Roof terrace", "Dachterrasse"), BX["top"].ffl, BX["middle"].w(9.4, -0.9), 3.0),
                 ("terrace-valley", ("Roof terrace", "Dachterrasse"), BX["middle"].ffl, BX["ground"].w(2.5, -6.2), 3.0),
                 ("veranda", ("Veranda", "Veranda"), DECK_TOP, (-4.2, -6.2), 2.5), ("pool", ("Pool", "Pool"), TERRACE_Y - POOL_FREEBOARD, ((POOL_X[0] + POOL_X[1]) / 2, (POOL_Z[0] + POOL_Z[1]) / 2), 2.0),
                 ("terrace", ("Garden", "Garten"), TERRACE_Y, (8.7, -8.0), 5.0), ("entrance", ("Forecourt", "Vorplatz"), 0.0, path, 5.0),
                 ("kitchen-terrace", ("Terrace", "Terrasse"), 0.0, ((BASTION_X[0] + BASTION_X[1]) / 2, 1.0), 2.0)]
    feet = [BX[n].foot(0) for n in ORDER]
    open_air = lambda box: not any(scene.inside(p, [f]) for f in feet for p in ((box[0], box[1]), (box[2], box[1]), (box[2], box[3]), (box[0], box[3]), ((box[0] + box[2]) / 2, (box[1] + box[3]) / 2)))
    out = []
    for tid, title, y, pref, reach in items:
        if frame and not (frame[0] + 1.0 < pref[0] < frame[2] - 1.0 and frame[1] + 1.0 < pref[1] < frame[3] - 1.0):
            continue
        lines = ([title + (name,)] if title else []) + ([lv(y) + (1.8,)] if y is not None else [])
        out += place(scene, "label-" + tid, lines, pref, L, reach, keep=None if tid in ("roof", "terrace-east", "terrace-valley", "house-name") else open_air)
    return out


def north_mark(prefix, scene, L, corner):
    """🧭️ The north arrow, the same on every plan: a circle of 8 mm at the top right of the sheet, one dart-shaped needle through its centre with its west half filled and the letter N outside the circle at the tip; north is up. The floor plans at 1:500 carry it at the bottom right, where it keeps off the house."""
    mm = L / 1000.0
    r, h = 4 * mm, 2.5 * mm
    x, z = corner[0] - r - 3 * mm, corner[1] - r - h - 4 * mm
    box = (x - r - mm, z - r - mm, x + r + mm, z + r + 2 * mm + h)
    scene.reserve(box)
    w, barb, notch = 0.5 * r, z - 0.85 * r, z - 0.55 * r
    ring_ = [(x + r * math.cos(2 * math.pi * i / 32), z + r * math.sin(2 * math.pi * i / 32)) for i in range(32)]
    return [mask(prefix + "north-mask", [(box[0], box[1]), (box[2], box[1]), (box[2], box[3]), (box[0], box[3])], 219.0),
            stroke(prefix + "north-ring", ring_, z=220, closed=True, tone=0.0, bone="site"),
            stroke(prefix + "north-needle", [(x, z + r), (x + w, barb), (x, notch), (x - w, barb)], z=220, closed=True, tone=0.0, bone="site"),
            stroke(prefix + "north-half", [(x, z + r), (x - w, barb), (x, notch)], z=221, closed=True, tone=0.0, bone="site", filled=True),
            text_shape(prefix + "north-letter", x, z + r + 1.0 * mm, "N", "N", 2.5, bold=True)]


def door_marks(m, name, prefix):
    """🚪️ Every hinged door of a floor plan standing open at a right angle: the leaf from its hinge on the face of the wall and the exact quarter circle its edge sweeps."""
    bx = BX[name]
    centres = {r[0]: centroid(world_room(name, r)[0]) for r in ROOMS[name]}
    out = []
    for did, hinge, close, into, th in swings(name):
        h, c = bx.w(*hinge), bx.w(*close)
        w = math.dist(h, c)
        d = ((c[0] - h[0]) / w, (c[1] - h[1]) / w)
        n = (-d[1], d[0])
        if (centres[into][0] - h[0]) * n[0] + (centres[into][1] - h[1]) * n[1] < 0:
            n = (-n[0], -n[1])
        h = (h[0] + n[0] * th / 2, h[1] + n[1] * th / 2)
        out.append(stroke("%s%s-leaf-open" % (prefix, did), [h, (h[0] + n[0] * w, h[1] + n[1] * w)], role="body" if m.L == 50 else "detail", z=210, tone=0.0))
        arc = [(h[0] + w * (d[0] * math.cos(a) + n[0] * math.sin(a)), h[1] + w * (d[1] * math.cos(a) + n[1] * math.sin(a))) for a in (math.pi / 2 * i / 24 for i in range(25))]
        out.append(stroke("%s%s-swing" % (prefix, did), arc, role="texture" if m.L in (50, 100) else "detail", z=210, tone=0.2))
    inward = {"S": (0, 1), "N": (0, -1), "W": (1, 0), "E": (-1, 0)}
    off = WALL_T / 2 + 3 * m.L / 1000.0
    slides = [("outer-%d" % k, outer_line(bx, side, *((mull[0], mull[1]) if len(mull) > 1 else (a, mull[0]) if mull else (a, b))), inward[side]) for k, (side, a, b, sill, head, kind, mull, room, lkind) in enumerate(OPENINGS[name]) if lkind == "sliding"]
    slides += [(did, (p, q), (-1, 0)) for did, kind, rooms, p, q, head, hinge, into in DOORS[name] if kind == "sliding"]
    for sid, (p, q), n in slides if m.L in (50, 100) else []:
        a, b = ((p[0] + n[0] * off + 0.25 * (q[0] - p[0]), p[1] + n[1] * off + 0.25 * (q[1] - p[1])), (p[0] + n[0] * off + 0.75 * (q[0] - p[0]), p[1] + n[1] * off + 0.75 * (q[1] - p[1])))
        out += arrow("%s%s-slide" % (prefix, sid), bx.w(*a), bx.w(*b), m.L, 210.0)
    return out


def fixture_marks(m, name, prefix):
    """🚿️ The drawing-only marks of the furniture: the bowls of toilets and basins, sink and hob of the kitchen run, the diagonal of a cupboard, the cross of a shower tray, the drum of a washer; at 1:100, where a piece is one block, also the lines of its parts."""
    bx = BX[name]
    out = []
    oval = lambda sid, r, n=20: stroke(prefix + sid, [bx.w((r[0] + r[1]) / 2 + (r[1] - r[0]) / 2 * math.cos(2 * math.pi * i / n), (r[2] + r[3]) / 2 + (r[3] - r[2]) / 2 * math.sin(2 * math.pi * i / n)) for i in range(n)], role="texture", z=209, closed=True, tone=0.2)
    box = lambda sid, r: stroke(prefix + sid, bx.rect(*r), role="texture", z=209, closed=True, tone=0.2)
    grow = lambda r, d: (r[0] - d, r[1] + d, r[2] - d, r[3] + d)
    for f in FIXTURES[name]:
        fid, kind, room, s0, s1, t0, t1, h, mat = f
        parts = {p[0]: p for p in fixture_parts(name, f)}
        if m.L == 100:
            out += [box("%s%s-line" % (fid, tag), p[1]) for tag, p in parts.items() if tag.startswith(("-back", "-arm", "-pillow", "-cistern"))]
            out += [box(fid + "-inner", p[5]) for p in parts.values() if len(p) > 5]
        if kind == "toilet":
            out.append(oval(fid + "-oval", grow(parts["-bowl"][1], -0.04)))
        elif kind == "basin":
            out.append(oval(fid + "-oval", grow((s0, s1, t0, t1), -0.07)))
        elif kind in ("wardrobe", "shelf"):
            out.append(stroke("%s%s-diagonal" % (prefix, fid), [bx.w(s0, t0), bx.w(s1, t1)], role="texture", z=209, tone=0.2))
        elif kind == "shower":
            out += [stroke("%s%s-cross-%d" % (prefix, fid, i), [bx.w(*a), bx.w(*b)], role="texture", z=209, tone=0.2) for i, (a, b) in enumerate((((s0, t0), (s1, t1)), ((s0, t1), (s1, t0))))]
        elif kind == "washer":
            out.append(oval(fid + "-drum", grow((s0, s1, t0, t1), -0.12)))
        elif fid == "kitchen-run":
            out += [box("%s-sink-%d" % (fid, i), (s0 + 1.2 + 0.45 * i, s0 + 1.6 + 0.45 * i, t0 + 0.1, t1 - 0.12)) for i in range(2)]
            out += [oval("%s-hob-%d" % (fid, i), (s0 + 3.05 + 0.3 * (i % 2), s0 + 3.25 + 0.3 * (i % 2), t0 + 0.07 + 0.26 * (i // 2), t0 + 0.27 + 0.26 * (i // 2)), 12) for i in range(4)]
    return out


def garden_stair_marks(m, prefix, below=1e9):
    """🪜️ The garden stair beside the house in a plan: its risers and the arrow pointing up to the forecourt."""
    rise, steps, under = garden_stair()
    x0, x1 = GARDEN_STAIR_X
    k = 1 if m.L in (50, 100) else 3
    out = [stroke("%sgarden-stair-%d" % (prefix, i), [(x0, TERRACE_Z_HOUSE + i * GARDEN_STAIR_GOING), (x1, TERRACE_Z_HOUSE + i * GARDEN_STAIR_GOING)], role="detail", z=211, tone=0.15, bone="site") for i in range(0, GARDEN_STAIR_RISERS, k) if TERRACE_Y + i * rise < below]
    out.append(stroke(prefix + "veranda-edge", [DECK_POLY[1], DECK_POLY[2]], role="detail", z=211, tone=0.15, bone="site"))
    xm, top = (x0 + x1) / 2, PATH_Z[0]
    r = m.L / 1000.0
    out.append(stroke(prefix + "garden-stair-dot", [(xm + r * math.cos(2 * math.pi * i / 10), TERRACE_Z_HOUSE + r * math.sin(2 * math.pi * i / 10)) for i in range(10)], z=212, closed=True, tone=0.0, bone="site", filled=True))
    out += arrow(prefix + "garden-stair-up", (xm, TERRACE_Z_HOUSE), (xm, top - 0.02), m.L)
    if m.L in (50, 100):
        out.append(text_shape(prefix + "garden-stair-word", *baseline((xm, TERRACE_Z_HOUSE - 2.5 * r), 1.8 * r, 0.0), "up", "auf", 1.8))
    return out


def plan_outdoors(m, name, prefix, scene):
    """🌳️ The names and levels of the outdoor places a floor plan shows."""
    L = m.L
    lv = lambda y: level_figure(y - BX["ground"].ffl)
    size = 2.2
    items = {
        "cellar": [("veranda", ("Veranda", "Veranda"), DECK_TOP, (-3.5, -4.3)), ("garden", ("Garden", "Garten"), TERRACE_Y, (8.3, -6.5))],
        "ground": [("forecourt", ("Forecourt", "Vorplatz"), 0.0, (-3.0, 6.0)), ("kitchen-terrace", ("Terrace", "Terrasse"), 0.0, ((BASTION_X[0] + BASTION_X[1]) / 2 + (0.95 if L == 200 else -0.9), 1.0)), ("veranda", ("Veranda", "Veranda"), DECK_TOP, (-3.5, -6.2))],
        "middle": [("roof-terrace", ("Roof terrace", "Dachterrasse"), BX["middle"].ffl, BX["ground"].w(2.5, -6.0))],
        "top": [("roof-terrace", ("Roof terrace", "Dachterrasse"), BX["top"].ffl, BX["middle"].w(9.3, -0.9))],
    }[name]
    feet = [BX[name].foot(0)]
    open_air = lambda box: not any(scene.inside(p, feet) for p in ((box[0], box[1]), (box[2], box[1]), (box[2], box[3]), (box[0], box[3])))
    out = []
    for tid, title, y, pref in items:
        out += place(scene, "%souter-%s" % (prefix, tid), [title + (1.8 if tid == "kitchen-terrace" and L == 200 else size,), lv(y) + (1.8,)], pref, L, 3.0, keep=open_air)
    return out


def stair_marks(m, name, prefix):
    """🪜️ The stair of a floor plan drawn from its numbers: one walking line from the dot at the lowest riser over the half landing to the arrow at the highest riser with the word at the dot, one break line across the first flight where the plan cuts it, the risers above the cut dashed where no flight shows below them, and the handrails. The top storey shows the stair that arrives."""
    L, g = m.L, BX["ground"]
    mm = L / 1000.0
    k = 1 if L in (50, 100) else 3
    mouth, turn_ = STAIR_S[1], STAIR_S[0] + STAIR_TURN
    ta, tb = (STAIR_T[0], STAIR_T[0] + LANE_W), (STAIR_T[1] - LANE_W, STAIR_T[1])
    top = name == "top"
    nb = stair_steps(ORDER[ORDER.index(name) - 1] if top else name)[0] - STAIR_FIRST
    cut = STAIR_FIRST - 2.5
    line = lambda sid, a, b, solid=True: stroke(prefix + sid, [g.w(*a), g.w(*b)], role="detail", z=211, tone=0.15) if solid else dashes(prefix + sid, [g.w(*a), g.w(*b)], L, z=211)
    out = [line("stair-a-%d" % i, (mouth - i * STAIR_GOING, ta[0]), (mouth - i * STAIR_GOING, ta[1]), top or i < cut) for i in range(0, STAIR_FIRST, k)]
    out += [line("stair-b-%d" % i, (turn_ + i * STAIR_GOING, tb[0]), (turn_ + i * STAIR_GOING, tb[1]), name != "cellar") for i in range(0, nb, k)]
    mid = ((ta[0] + ta[1]) / 2, (tb[0] + tb[1]) / 2)
    if not top:
        sc = mouth - cut * STAIR_GOING
        out.append(stroke(prefix + "stair-break", [g.w(sc + 0.14, ta[0]), g.w(sc + 0.03, mid[0] - 0.1), g.w(sc + 0.1, mid[0] - 0.03), g.w(sc - 0.1, mid[0] + 0.03), g.w(sc - 0.03, mid[0] + 0.1), g.w(sc - 0.14, ta[1])], role="detail", z=212, tone=0.0))
    way = [g.w(mouth, mid[0]), g.w(turn_ - STAIR_TURN / 2, mid[0]), g.w(turn_ - STAIR_TURN / 2, mid[1])]
    out.append(stroke(prefix + "stair-way", way, z=212, tone=0.0))
    out += arrow(prefix + "stair-up", way[-1], g.w(mouth - 0.03, mid[1]), L)
    c = g.w(mouth, mid[0])
    out.append(stroke(prefix + "stair-dot", [(c[0] + mm * math.cos(2 * math.pi * i / 10), c[1] + mm * math.sin(2 * math.pi * i / 10)) for i in range(10)], z=212, closed=True, tone=0.0, filled=True))
    if L != 500:
        w = 3 * TEXT_ASPECT * 1.8 * mm
        out.append(text_shape(prefix + "stair-up-word", *baseline((c[0] + 2 * mm + w / 2, c[1] + 2.2 * mm), 1.8 * mm, 0.0), "up", "auf", 1.8))
    if L in (50, 100):
        out += [stroke("%sstair-handrail-%d" % (prefix, i), [g.w(mouth, t), g.w(turn_, t)], role="texture", z=211, tone=0.2) for i, t in enumerate((ta[0] + 0.06, tb[1] - 0.06))]
    return out


def deck_joints(geo, boxes, L):
    """🪵️ The board joints of the veranda in a 1:50 floor plan, drawn as lines over the deck and interrupted where lettering stands."""
    deck = next((sh for sh in geo if sh.get("id") == "veranda-deck"), None)
    if deck is None:
        return []
    ang = math.radians(BOXES["middle"]["ang"])
    ux, uz = math.cos(ang), math.sin(ang)
    nx, nz = -uz, ux
    vals = [p[0] * nx + p[1] * nz for p in DECK_POLY]
    pad = 0.5 * L / 1000.0
    out, k = [], 1
    while min(vals) + k * BOARD_W < max(vals) - 1e-6:
        c = min(vals) + k * BOARD_W
        hits = []
        for i in range(len(DECK_POLY)):
            a, b = DECK_POLY[i], DECK_POLY[(i + 1) % len(DECK_POLY)]
            da, db = a[0] * nx + a[1] * nz - c, b[0] * nx + b[1] * nz - c
            if (da > 0) != (db > 0):
                t = da / (da - db)
                p = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
                hits.append(p[0] * ux + p[1] * uz)
        if len(hits) == 2:
            runs = [(min(hits), max(hits))]
            for x0, y0, x1, y1 in boxes:
                cut = [(px * ux + py * uz) for px, py in ((x0 - pad, y0 - pad), (x1 + pad, y0 - pad), (x1 + pad, y1 + pad), (x0 - pad, y1 + pad))]
                across = [(px * nx + py * nz) - c for px, py in ((x0 - pad, y0 - pad), (x1 + pad, y0 - pad), (x1 + pad, y1 + pad), (x0 - pad, y1 + pad))]
                if min(across) < 0 < max(across):
                    runs = subtract(runs, [(min(cut), max(cut))])
            for i, (a, b) in enumerate(runs):
                if b - a > 0.05:
                    out.append(stroke("veranda-joint-%02d-%d" % (k, i), [(a * ux + c * nx, a * uz + c * nz), (b * ux + c * nx, b * uz + c * nz)], role="texture", z=deck["z"] + 0.001, tone=0.35, bone="site"))
        k += 1
    return out


def plan_annotations(m, name, prefix, scene, crop):
    """🧭️ The drawing-only marks of a floor plan: doors standing open, the stair, the dashed outline of the box above where it sails over the open air, the room names with their areas, the level, the dimension chains on two sides and the north arrow; the depiction draws the section markers."""
    L, bx = m.L, BX[name]
    out = []
    if L != 500:
        out += stair_marks(m, name, prefix)
        if L != 200:
            out += door_marks(m, name, prefix) + fixture_marks(m, name, prefix)
    if name in ("cellar", "ground") and L != 500:
        out += garden_stair_marks(m, prefix, BX[name].ffl + PLAN_CUT)
    if name != "top":
        up = BX[ORDER[ORDER.index(name) + 1]]
        runs = outside_runs(up.foot(0), bx.foot(0))
        for i, run in enumerate(runs):
            out.append(dashes("%soutline-above-%d" % (prefix, i), run, L, tone=0.35))
    for st in out:
        scene.shape(st)
    out += north_mark(prefix, scene, L, (crop[2], crop[3] if L != 500 else crop[1] + 8.5))
    if L != 500:
        out += room_labels(m, name, prefix, scene) + plan_level(m, name, prefix, scene) + plan_outdoors(m, name, prefix, scene)
    out += dimension_chains(m, name, prefix, scene)
    return out


def contours(prefix, step, crop=None, below=1e9, over=()):
    """⛰️ Contour lines of the lawn: on the natural slope above the forecourt and below the garden terrace and on the planted banks beside the house."""
    out = []
    level = max([sh["z"] for sh in over if sh.get("material") == "lawn"] + [1.0]) + 0.005
    daylight = Z_ENTRANCE + TERRACE_Y / SLOPE
    x_e = BX["ground"].w(BX["ground"].s[1], 0)[0]
    banks = [(PLOT_X[0], BASTION_X[0] - BASTION_WALL), (x_e + SPLASH_W, GARDEN_STAIR_X[0] - STRING_W), (GARDEN_STAIR_X[1] + STRING_W, PLOT_X[1])]
    y = math.ceil(ground_y(PLOT_Z[0]) / step) * step
    k = 0
    while y <= min(ground_y(PLOT_Z[1]), below) + 1e-9:
        z = Z_ENTRANCE + y / SLOPE
        lines = [(z, [(PLOT_X[0], PLOT_X[1])])] if z < daylight - 1e-6 or z > PATH_Z[1] + KERB_W + 1e-6 else []
        if TERRACE_Y + 1e-6 < y < -1e-6:
            lines.append((PATH_Z[0] + y / TERRACE_Y * (TERRACE_Z_HOUSE - PATH_Z[0]), banks))
        for z, segs in lines:
            for i, (a, b) in enumerate(segs):
                if crop:
                    a, b = max(a, crop[0]), min(b, crop[2])
                    if b - a < 1e-6 or not crop[1] <= z <= crop[3]:
                        continue
                out.append(stroke("%scontour-%d-%d" % (prefix, k, i), [(a, z), (b, z)], bone="site", z=level, tone=0.4))
            k += 1
        y += step
    return out


PLAN_CUT = 1.3
def house_crop():
    """🖼️ The frame of the floor plans: three metres around everything the house covers, the same on every storey so that the plans lie over each other."""
    pts = [p for n in ORDER for p in BX[n].foot(0)]
    return (min(p[0] for p in pts) - 3.0, min(min(p[1] for p in pts) - 3.0, min(p[1] for p in DECK_POLY) - 1.2), max(p[0] for p in pts) + 3.0, max(p[1] for p in pts) + 3.0)


def drawings_json(m, hatches):
    L = m.L
    out = []
    crop = house_crop()

    def drawing(did, kind, en, de, viewpoint, facing, geometry, section=None, storey=None):
        d = dict(id=did, kind=kind, title=T(en, de), viewpoint=viewpoint, facing=facing)
        if section:
            d["section"] = section
        if storey:
            d["storey"] = storey
        d["geometry"] = geometry
        out.append(d)

    def site_plan():
        frame = None if L == 500 else crop
        geo = plan_shapes(m, deck=L == 50, crop=frame)
        geo += contours("", 0.5, frame, over=geo)
        scene = Scene(geo, "plan")
        if L <= MARKER_MAX_L:
            scene.seg(*section_a_line())
            scene.seg((SECTION_B_X, PLOT_Z[0] - 5), (SECTION_B_X, PLOT_Z[1] + 5))
        geo += north_mark("", scene, L, (frame[2], frame[3]) if frame else (PLOT_X[1], PLOT_Z[1]))
        geo += outdoor_labels(m, scene, L == 500, frame)
        return geo + (deck_joints(geo, scene.boxes, L) if L == 50 else [])

    def section(view, plane, ang=0.0):
        geo = view_shapes(m, view, False, plane, hatches, True, ang=ang)
        scene = Scene(geo, view, ang)
        return geo + side_levels(scene, L) + height_chain(m, view, scene, L != 500)

    def elevation(view, reverse, ground_cut=None):
        geo = view_shapes(m, view, reverse, ground_cut=ground_cut, hatches=hatches, drawing=True)
        scene = Scene(geo, view)
        return geo + side_levels(scene, L) + height_chain(m, view, scene, False, reverse)

    for name in ORDER:
        cut = BX[name].ffl + PLAN_CUT
        geo = plan_shapes(m, cut, hatches, name, "", deck=True, crop=crop)
        geo += contours("", 0.5, crop, cut - 0.01, geo)
        scene = Scene(geo, "plan")
        if L <= MARKER_MAX_L:
            scene.seg(*section_a_line())
            scene.seg((SECTION_B_X, PLOT_Z[0] - 5), (SECTION_B_X, PLOT_Z[1] + 5))
        geo += plan_annotations(m, name, "", scene, crop)
        if L == 50 and name in ("cellar", "ground"):
            geo += deck_joints(geo, scene.boxes, L)
        drawing("%s-plan" % STOREY_ID[name], "floor-plan", "%s plan" % STOREY_TITLE[name]["en"], "Grundriss %s" % STOREY_TITLE[name]["de"], "plan", "forward", geo,
                section=dict(plane=r4(cut), label=STOREY_TITLE[name], retained="far"), storey=STOREY_ID[name])
    if L == 500:
        drawing("site-plan", "site-plan", "Site plan", "Lageplan", "plan", "forward", site_plan())
    else:
        drawing("roof-plan", "roof-plan", "Roof plan", "Dachaufsicht", "plan", "forward", site_plan())
    drawing("section-a", "section", "Section A-A", "Schnitt A-A", "elevation", "forward", section("elevation", SECTION_A_D, SECTION_A_ANG), section=dict(plane=SECTION_A_D, angleDeg=SECTION_A_ANG, label=T("A-A", "A-A"), retained="far"))
    drawing("section-b", "section", "Section B-B", "Schnitt B-B", "front", "forward", section("front", SECTION_B_X), section=dict(plane=SECTION_B_X, label=T("B-B", "B-B"), retained="far"))
    drawing("elevation-south", "elevation", "South elevation (valley)", "Ansicht Süd (Talseite)", "elevation", "forward", elevation("elevation", False, POOL_Z[1] + POOL_WALL + 0.1))
    drawing("elevation-north", "elevation", "North elevation (hill side)", "Ansicht Nord (Bergseite)", "elevation", "reverse", elevation("elevation", True, PATH_Z[1] - 0.5))
    drawing("elevation-east", "elevation", "East elevation", "Ansicht Ost", "front", "forward", elevation("front", False, GARDEN_STAIR_X[1] + 0.3))
    drawing("elevation-west", "elevation", "West elevation", "Ansicht West", "front", "reverse", elevation("front", True, BASTION_X[0] - 0.5))
    return out


DECISIONS = {
    50: ("At 1:50 the house is built as it is built: every outer wall, floor and roof is an EPS core between two 60 mm concrete skins, one solid per layer, the outer skin pigmented ochre yellow; every opening is lined with 30 mm of concrete that ties the skins and holds its frame, mullions and triple glazing in the middle of the wall; concrete beams and webs stand inside the slabs where a box bears; every door has its leaf and frame; every stair tread and handrail, every piece of furniture and every board of the veranda is there.", "Bei 1:50 ist das Haus gebaut, wie es gebaut wird: jede Aussenwand, jeder Boden und jedes Dach ist ein EPS-Kern zwischen zwei 60-mm-Betonschalen, ein Körper je Schicht, die äussere Schale ockergelb pigmentiert; jede Öffnung ist mit 30 mm Beton ausgekleidet, der die Schalen verbindet und Rahmen, Pfosten und Dreifachverglasung in der Wandmitte hält; wo eine Box aufliegt, stehen Betonbalken und Rippen in den Decken; jede Tür hat Blatt und Zarge; jede Treppenstufe und jeder Handlauf, jedes Möbel und jede Diele der Veranda ist vorhanden."),
    100: ("At 1:100 the skins, the EPS core and the linings stay, the door frames join the leaves, the veranda is one deck on its bearers; window frames, glazing, treads, handrails, partitions and furniture stay.", "Bei 1:100 bleiben Schalen, EPS-Kern und Auskleidungen, die Zargen gehen im Türblatt auf, die Veranda ist ein Deck auf seinen Lagerhölzern; Fensterrahmen, Verglasung, Stufen, Handläufe, Trennwände und Möbel bleiben."),
    200: ("At 1:200 every wall is one solid slab of 400 mm with its openings, the openings hold their glass without frames, the stair has three risers to a step, the veranda is one block; partitions stay, door leaves and furniture are left out.", "Bei 1:200 ist jede Wand eine massive Scheibe von 400 mm mit ihren Öffnungen, die Öffnungen tragen ihr Glas ohne Rahmen, die Treppe fasst drei Steigungen zu einer Stufe, die Veranda ist ein Block; Trennwände bleiben, Türblätter und Möbel entfallen."),
    500: ("At 1:500 the house is a shell of 400 mm walls, floors and roofs whose openings hold blocks of glass 200 mm thick; the pipe is a single stroke at its true diameter, the interior is not modelled.", "Bei 1:500 ist das Haus eine Schale aus 400 mm dicken Wänden, Böden und Dächern, deren Öffnungen 200 mm dicke Glaskörper tragen; das Rohr ist ein einzelner Strich in wahrem Durchmesser, das Innere ist nicht modelliert."),
}
def decisions_json(L):
    en, de = DECISIONS[L]
    return dict(
        silhouette=T("Three boxes of ochre yellow concrete turned 15 degrees against each other about one stair core, on a slope falling 15 % towards the valley (south). The side elevation is the south elevation seen from the valley, the front elevation the east elevation, the plan the roof plan with the plot. " + en,
                     "Drei Boxen aus ockergelbem Beton, um je 15 Grad gegeneinander um einen Treppenkern gedreht, an einem mit 15 % nach Süden zum Tal fallenden Hang. Die Seitenansicht ist die Südansicht vom Tal, die Vorderansicht die Ostansicht, die Draufsicht die Dachaufsicht mit dem Grundstück. " + de),
        retained=T("The cantilevers, the violet pipe at its true diameter, the glazed box ends, the small windows of the bridge walls, the pool, the veranda with its 15 degree edge, the garden terrace and the planted banks beside the house.", "Die Auskragungen, das violette Rohr in wahrem Durchmesser, die verglasten Boxenenden, die kleinen Fenster der Brückenwände, der Pool, die Veranda mit ihrer 15-Grad-Kante, die Gartenterrasse und die bepflanzten Böschungen neben dem Haus."),
        merged=T(en, de),
        omitted=T("Roof drainage, lighting, switches, door handles, kitchen appliances inside the runs, loose objects.", "Dachentwässerung, Leuchten, Schalter, Türdrücker, Küchengeräte in den Zeilen, lose Gegenstände."),
        thinElements=T("The violet pipe is a loft of 168.3 mm, handrails lofts of 42 mm, declared slender; the railing glass of 20 mm is a declared sheet where it falls below the feature.", "Das violette Rohr ist ein Loft von 168,3 mm, Handläufe Lofts von 42 mm, als schlank deklariert; das Geländerglas von 20 mm ist als Scheibe deklariert, wo es unter die Merkmalsgrösse fällt."),
        hatching=T("Cut concrete is hatched at 45 degrees and drawn as one face per skin, cut EPS cross-hatched, cut ground hatched against it as one face; from 1:200 cut parts are solid tones.", "Geschnittener Beton ist unter 45 Grad schraffiert und je Schale als eine Fläche gezeichnet, geschnittenes EPS kreuzschraffiert, geschnittenes Erdreich gegenläufig als eine Fläche; ab 1:200 sind Schnittflächen Volltöne."),
        styles=T("Realistic only.", "Nur realistisch."),
        overlays=T("Section markers A-A and B-B, north arrow, contour lines every 0.5 m, level marks at every finished floor, dimension chains, the open door leaves with their quarter circles, the stair risers with break line and arrows and the dashed outline of the box above are drawing-only strokes.", "Schnittmarken A-A und B-B, Nordpfeil, Höhenlinien alle 0,5 m, Höhenkoten an jedem Fertigfussboden, Masskette, die offenen Türblätter mit ihren Viertelkreisen, die Treppensteigungen mit Bruchlinie und Pfeilen und der gestrichelte Umriss der Box darüber sind reine Zeichnungsstriche."),
    )


def facts(models, frames, masses):
    """🧮️ The numbers of the report: rooms, stair, cantilevers with their hand calculation."""
    f = {"rooms": {}, "stair": {}, "cantilevers": {}, "counts": {}}
    for name in ORDER:
        f["rooms"][name] = [dict(id=r[0], en=r[1], de=r[2], use=r[3], areaM2=world_room(name, r)[1]) for r in ROOMS[name]]
    for name in ORDER[:-1]:
        n, rise = stair_steps(name)
        f["stair"][name] = dict(risers=n, riseM=round(rise, 4), goingM=STAIR_GOING, stepRule=round(2 * rise + STAIR_GOING, 3), widthM=LANE_W)
    long_term = 33e9 / 3
    for bid, q in IMPOSED.items():
        ln, kg = frames[bid][2], masses[bid][0]
        g = kg * 9.81 / ln
        w, (a, i, e, mat, _) = g + q, SECTIONS[bid]
        shear = 0.0 if bid == "valley-cantilever" else w * ln ** 2 / (2 * long_term / 2.4 * a / 1.2)
        f["cantilevers"][bid] = dict(spanM=round(ln, 2), massKg=round(kg), selfWeightNPerM=round(g), imposedNPerM=round(q), supportMomentKNm=round(-w * ln ** 2 / 2000), areaM2=round(a, 4), secondMomentM4=round(i, 4),
                                     edgeStressMPa=round(w * ln ** 2 / 2 * e / i / 1e6, 2), tipDeflectionMm=round((w * ln ** 4 / (8 * long_term * i) + shear) * 1000, 2), limitMm=round(ln / 250 * 1000, 1), bars=support_bars(frames, masses)[bid], note="uncracked skins, long-term modulus Ecm/3, bending" + ("" if bid == "valley-cantilever" else " plus shear"))
    f["valleyWallOfTopBox"] = support_bars(frames, masses)["valley-wall"]
    for L, m in models.items():
        body, th, st = volume_json(m)
        f["counts"][str(L)] = dict(body=len(body), thermal=len(th), structure=len(st))
    f["goal"] = goal_evidence(models)
    return f


def main():
    check_beams()
    models = {50: build(50)}
    slider = dict(SLIDER)
    for L in SCALES[1:]:
        models[L] = build(L)
    SLIDER.clear()
    SLIDER.update(slider)
    m50 = models[50]
    masses = {}
    for s in m50.solids:
        if s["region"] == "terrain" or s["mat"] in ("soil", "lawn"):
            continue
        for b, kg, c in mass_shares(s):
            tot, cen = masses.get(b, (0.0, (0.0, 0.0, 0.0)))
            masses[b] = (tot + kg, tuple(cen[k] + kg * c[k] for k in range(3)))
    masses = {b: (kg, tuple(v / kg for v in c)) for b, (kg, c) in masses.items() if kg > 0}
    rig, frames = rig_json(m50, masses)
    bars = support_bars(frames, masses)
    BONE_ORIGIN["slider"] = SLIDER["origin"]
    total = sum(b["mass"]["kg"] for b in rig["bones"] if "mass" in b)
    bounds = [sol_bounds(s) for s in m50.solids]
    dims = dict(heightM=round(max(b[3] for b in bounds) - min(b[2] for b in bounds), 2), widthM=round(max(b[1] for b in bounds) - min(b[0] for b in bounds), 2), depthM=round(max(b[5] for b in bounds) - min(b[4] for b in bounds), 2), massKg=round(total, 1))
    reps, vols = {}, {}
    for L in SCALES:
        m = models[L]
        hatches = {h[0]: h[0] for h in HATCHES[L]}
        if "concrete" in hatches:
            hatches["skin"] = "concrete"
        elev = view_shapes(m, "elevation")
        front = view_shapes(m, "front")
        plan = plan_shapes(m)
        reps[str(L)] = dict(status="authored", denominator=L, validRange=dict(minDenominator=RANGES[L][0], maxDenominator=RANGES[L][1]), pens=PENS[L],
                            hatches=[dict(id=h[0], title=T(h[1], h[2]), pattern=h[3], angleDeg=h[4], spacingMm=h[5], penMm=h[6]) for h in HATCHES[L]],
                            geometry=dict(elevation=elev, front=front, plan=plan), drawings=drawings_json(m, hatches), decisions=decisions_json(L))
        body, th, st = volume_json(m)
        vols[str(L)] = dict(status="authored", denominator=L, body=body, thermal=th, structure=st, decisions=[T(*DECISIONS[L])])
    c = BX["cellar"]
    anchors = []
    for i, (s, t) in enumerate([(c.s[0] + 1, c.t[0] + 1), (c.s[1] - 1, c.t[0] + 1), (c.s[1] - 1, c.t[1] - 1), (c.s[0] + 1, c.t[1] - 1)]):
        p = c.w(s, t)
        anchors.append(dict(id="foundation-%d" % i, bone="house", x=r4(p[0]), y=r4(c.ffl - SLAB_T - 0.4), z=r4(p[1]), kind="support", title=T("Raft foundation under the cellar, quarter %d" % (i + 1), "Plattenfundament unter dem Keller, Viertel %d" % (i + 1)), support="fixed", footprintLengthM=1.2, footprintWidthM=1.2))
    terrain_ids = [s["id"] for s in m50.solids if s["region"] == "terrain" and s["kind"] == "strip" and all(s["id"] in models[L].ids for L in SCALES)]
    gfa = sum((BX[n].s[1] - BX[n].s[0]) * (BX[n].t[1] - BX[n].t[0]) for n in ORDER)
    fr = bone_frames(m50)
    building = dict(
        site=dict(terrain="slope", access="garden", slopePercent=15, terrainSolids=terrain_ids),
        storeys=[dict(id=STOREY_ID[n], title=STOREY_TITLE[n], floorLevelM=BX[n].ffl, heightM=BX[n].clear, belowGrade=n == "cellar", layout=layout_json(n)) for n in ORDER],
        stairs=stairs_json(),
        cantilevers=[dict(id="valley-cantilever", storey="ground-floor", spanM=r4(fr["valley-cantilever"][2]), structure="slab", roof="balcony"),
                     dict(id="east-cantilever", storey="middle-floor", spanM=r4(fr["east-cantilever"][2]), structure="bridge-wall", roof="balcony"),
                     dict(id="west-cantilever", storey="top-floor", spanM=r4(fr["west-cantilever"][2]), structure="bridge-wall", roof="plain")],
        pipes=[dict(id="violet-pipe", role="railing", colour=T("signal violet", "Signalviolett"), ral="RAL 4008", outerDiameterM=PIPE_D)],
        features=["cellar", "pool", "veranda", "roof-balcony"],
        grossFloorAreaM2=round(gfa, 1),
    )
    tags = [("house", "house", "Haus"), ("single-family", "single-family", "Einfamilienhaus"), ("slope", "slope", "Hang"), ("garden", "garden", "Garten"), ("stacked-boxes", "stacked boxes", "gestapelte Boxen"), ("cantilever", "cantilever", "Auskragung"), ("bridge-wall", "bridge wall", "Brückenwand"), ("coloured-concrete", "coloured concrete", "farbiger Beton"), ("eps-shell", "EPS shell", "EPS-Schale"), ("violet-pipe", "violet pipe", "violettes Rohr"), ("pool", "pool", "Pool"), ("veranda", "veranda", "Veranda"), ("cellar", "cellar", "Keller"), ("roof-balcony", "roof balcony", "Dachbalkon"), ("flat-roof", "flat roof", "Flachdach"), ("triple-glazing", "triple glazing", "Dreifachverglasung")]
    asset = dict(
        id="stacked-box-house", category="houses", title=T("Stacked Box House", "Haus aus gestapelten Boxen"),
        summary=T("A single-family house of three boxes of smooth ochre yellow concrete stacked on a slope falling 15 % to the valley, each turned 15 degrees against the one below about one common stair: the ground-floor box reaches 3 m over the larch veranda of the garden level, the middle box cantilevers 5.0 m east on its two bridge walls and the top box 4.1 m west on theirs. One signal-violet pipe is the handrail of the roof terrace between them: it starts on the middle box, follows the east and the valley edge and rises in one bend to the underside of the top box, which holds it. Walls, floors and roofs are EPS cores between two thin concrete skins. The boxes open at their glazed ends; their long walls are beams and carry small windows, each placed for its room. Every cantilever roof is the terrace of the storey above; a 10 m pool lies parallel to the bottom box, the cellar opens to the veranda with a sliding glass front. Triple glazing, flat roofs, air-to-water heat pump.",
                  "Ein Einfamilienhaus aus drei Boxen aus glattem ockergelbem Beton, gestapelt an einem mit 15 % zum Tal fallenden Hang, jede um 15 Grad gegen die untere um eine gemeinsame Treppe gedreht: die Erdgeschossbox ragt 3 m über die Lärchenveranda des Gartengeschosses, die mittlere Box kragt auf ihren zwei Brückenwänden 5,0 m nach Osten und die obere Box auf den ihren 4,1 m nach Westen aus. Ein signalviolettes Rohr ist der Handlauf der Dachterrasse dazwischen: es beginnt an der mittleren Box, folgt der Ost- und der Talkante und steigt in einem Bogen zur Untersicht der oberen Box, die es hält. Wände, Böden und Dächer sind EPS-Kerne zwischen zwei dünnen Betonschalen. Die Boxen öffnen sich an ihren verglasten Enden; ihre Längswände sind Träger und haben kleine Fenster, jedes für seinen Raum gesetzt. Jedes Auskragungsdach ist die Terrasse des Geschosses darüber; ein 10-m-Pool liegt parallel zur unteren Box, der Keller öffnet sich mit einer Glasschiebefront zur Veranda. Dreifachverglasung, Flachdächer, Luft-Wasser-Wärmepumpe."),
        tags=[dict(id=t[0], title=T(t[1], t[2])) for t in tags],
        provenance=dict(author="Semio staffage house authors (08)", method="handcrafted", created="2026-12-10", references=[dict(id=r[0], citation=r[1]) for r in REFS],
                        notes=T("Authored from the named parameters of author-stacked-box-house.py; the model coordinates are world metres with x east, y up, z north (uphill), y = 0 at the entrance. The dimensions are those of the site model: the house with its terrain block of 32 m by 35 m down to the datum 0.5 m under the pool, 5.35 m below the entrance; the terrain projections of the three standard views carry the role body so the 2D extents agree.", "Verfasst aus den benannten Parametern von author-stacked-box-house.py; die Modellkoordinaten sind Weltmeter mit x nach Osten, y nach oben, z nach Norden (bergwärts), y = 0 am Eingang. Die Abmessungen sind die des Geländemodells: das Haus mit seinem Geländeblock von 32 m mal 35 m bis zur Bezugsebene 0,5 m unter dem Pool, 5,35 m unter dem Eingang; die Geländeprojektionen der drei Standardansichten tragen die Rolle body, damit die 2D-Ausdehnungen übereinstimmen.")),
        dimensions=dims, materials=materials_json(bars), rig=rig, anchors=anchors, representations=reps, symbols=[], poses=poses_json(frames), clips=clips_json(),
        thermal=dict(environment=dict(airTempC=0, meanRadiantTempC=0, skyTempC=-12, groundTempC=4, relativeHumidity=0.8, windMS=3, windDirectionDeg=90, solarWM2=400, diffuseFraction=0.25, pressurePa=101325),
                     passengers=[], operating=[], regions=regions_json(), emitters=[],
                     assumptions=[T("Winter reference case: air 0 degC, clear sky -12 degC, wind 3 m/s up the slope, 400 W/m2 normal irradiance; interior 20 degC behind every conditioned surface (Rsi 0.13 m2K/W). Walls U 0.12, roofs and soffits 0.16, triple glazing 0.6, frames 1.3 W/m2K.", "Winter-Referenzfall: Luft 0 °C, klarer Himmel -12 °C, Wind 3 m/s hangaufwärts, 400 W/m2 Normalstrahlung; innen 20 °C hinter jeder konditionierten Fläche (Rsi 0,13 m2K/W). Wände U 0,12, Dächer und Untersichten 0,16, Dreifachverglasung 0,6, Rahmen 1,3 W/m2K."),
                                  T("Nameplates: heat pump 3.0 kW electrical input, pool circulation pump 0.75 kW (stated on the pool water), soffit and facade lighting 0.4 kW (stated on the soffits); all catalogue-typical estimates.", "Typenschilder: Wärmepumpe 3,0 kW elektrische Aufnahme, Pool-Umwälzpumpe 0,75 kW (am Poolwasser angegeben), Untersicht- und Fassadenbeleuchtung 0,4 kW (an den Untersichten angegeben); alles katalogtypische Schätzwerte.")]),
        structure=dict(gravityMS2=9.81, dynamics="quasi-static", supports=[a["id"] for a in anchors],
                       assumptions=[T("The skins carry every load: each outer wall is two reinforced concrete skins of 60 mm on an EPS core of 280 mm, tied by the concrete linings of the openings. Each skin has one light mesh Q188A; " + bar_text(bars)[0] + " (B500B, EN 1992-1-1). Each cantilever is one rigid member fixed to the house over its support line: middle and top box stand on their storey-high bridge walls (back span at least 1.5 times the cantilever), which bear on the walls below through edge beams inside the slab; the ground-floor box reaches 3 m over the veranda on a floor and a roof of two skins tied by webs. The valley wall of the top box leaves the middle box 7.6 m before its tip; its bars are sized for that length. The violet pipe is a handrail held by the middle and the top box and carries only itself and the glass.", "Die Schalen tragen jede Last: jede Aussenwand besteht aus zwei Stahlbetonschalen von 60 mm auf einem EPS-Kern von 280 mm, verbunden durch die Betonauskleidungen der Öffnungen. Jede Schale hat eine leichte Matte Q188A; " + bar_text(bars)[1] + " (B500B, EN 1992-1-1). Jede Auskragung ist ein starres Bauteil, über seiner Auflagerlinie im Haus eingespannt: mittlere und obere Box stehen auf ihren geschosshohen Brückenwänden (Rückspannweite mindestens das 1,5-Fache der Auskragung), die über Randbalken in der Decke auf den Wänden darunter aufliegen; die Erdgeschossbox ragt auf einem Boden und einem Dach aus je zwei durch Rippen verbundenen Schalen 3 m über die Veranda. Die talseitige Wand der oberen Box verlässt die mittlere Box 7,6 m vor ihrer Spitze; ihre Stäbe sind für diese Länge bemessen. Das violette Rohr ist ein Handlauf, den mittlere und obere Box halten, und trägt nur sich und das Glas."),
                                    T("Masses are volumes times densities of the 1:50 model, divided at the support lines; soil and lawn are the subgrade and carry no mass, paving, pool shell, retaining walls and veranda belong to the site, the pool water to its own bone.", "Massen sind Volumen mal Dichten des 1:50-Modells, an den Auflagerlinien geteilt; Boden und Rasen sind Baugrund und tragen keine Masse, Beläge, Poolbecken, Stützmauern und Veranda gehören zum Grundstück, das Poolwasser zu seinem eigenen Knochen.")],
                       clinical=False),
        volumes=vols, presentation=dict(defaultPose="self-weight", defaultClip="sun-and-shade", defaultScale=100, viewAzimuthDeg=-25),
        exports=["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        building=building, completion="authored",
    )
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    gen = os.path.join(HERE, "🗑️generated")
    os.makedirs(gen, exist_ok=True)
    doc["asset"]["structure"]["assumptions"].append(stability.note("stacked-box-house"))
    shear.set_note(doc, "stacked-box-house")
    ties.set_ties(doc, "stacked-box-house")
    visible.keep_visible(doc)
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as fh:
        json.dump(doc, fh, ensure_ascii=False, separators=(",", ":"))
    probe = json.loads(json.dumps(doc))
    probe["asset"]["category"] = "components"
    del probe["asset"]["building"]
    for rep in probe["asset"]["representations"].values():
        del rep["drawings"]
    with open(os.path.join(gen, "probe.json"), "w", encoding="utf-8") as fh:
        json.dump(probe, fh, ensure_ascii=False, separators=(",", ":"))
    fx = facts(models, frames, masses)
    fx["dimensions"] = dims
    fx["masses"] = {b: round(v[0]) for b, v in masses.items()}
    fx["grossFloorAreaM2"] = round(gfa, 1)
    with open(os.path.join(gen, "facts.json"), "w", encoding="utf-8") as fh:
        json.dump(fx, fh, ensure_ascii=False, indent=1)
    print("written", dims, fx["counts"], "bytes", os.path.getsize(os.path.join(HERE, "🔣️.json")))


if __name__ == "__main__":
    main()
