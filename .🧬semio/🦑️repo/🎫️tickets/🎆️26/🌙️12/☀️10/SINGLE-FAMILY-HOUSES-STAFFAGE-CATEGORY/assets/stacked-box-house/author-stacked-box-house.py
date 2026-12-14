"""🏠️ Authors the staffage asset `stacked-box-house`: three boxes turned 15 degrees against each other about one stair, on a 15 % slope.

Every number of the house is a named parameter below; the helpers only repeat what an architect repeats with a CAD template
(a wall with its layers, an opening with its frame, a stair flight, the cut and the projection of a prism).
Run: `python3 author-stacked-box-house.py` writes `🔣️.json`, `🗑️generated/probe.json` and `🗑️generated/facts.json` next to it.
See ../../design.md and ../../brief.md.
"""
import json
import math
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
EPS = 1e-9
SCALES = (50, 100, 200, 500)

# ---------------------------------------------------------------- site
SLOPE = 0.15
Z_ENTRANCE = 4.0
PLOT_X = (-15.0, 17.0)
PLOT_Z = (-20.0, 14.0)
DATUM = -6.0
TERRACE_Y = -3.05
TERRACE_X = (-10.0, 10.0)
TERRACE_Z_HOUSE = -1.0
PAVING_T = 0.10
LAWN_T = 0.15
RETAIN_T = 0.25
PATH_Z = (4.0, 5.5)
PATH_X = (-7.0, 17.0)
POOL_X = (-6.5, 3.5)
POOL_Z = (-11.5, -7.5)
POOL_WALL = 0.25
POOL_DEPTH = 1.55
POOL_FREEBOARD = 0.15
COPING_W = 0.40
DECK_POLY = [(-7.0, -1.0), (-7.0, -7.0), (7.0, -3.25), (7.0, -1.0)]
DECK_TOP = -2.75
BOARD_W = 0.145
BOARD_T = 0.028
JOIST_W = 0.06
JOIST_H = 0.12
JOIST_PITCH = 0.60
BEARER_W = 0.10
STEP_GOING = 0.30

# ---------------------------------------------------------------- house
PIVOT = (0.5, 1.5)
WALL_T = 0.40
RENDER_T = 0.02
INSUL_T = 0.18
SLAB_T = 0.25
FLOOR_FINISH_T = 0.15
SOFFIT_T = 0.20
CLEAR_H = 2.70
PARAPET_H = 0.50
CAP_T = 0.05
PARTITION_T = 0.15
FRAME_W = 0.06
FRAME_D = (0.08, 0.18)
GLASS_D = (0.106, 0.154)
STAIR_CORE = (-1.7, 1.7, -1.1, 1.1)
STAIR_START = -1.58
STAIR_GOING = 0.285
STAIR_LANDING = 1.0
FLIGHT_W = 1.05
PIPE_BIG_D = 0.1683
PIPE_SMALL_D = 0.0889
RAIL_H = 0.95
RAIL_GLASS_T = 0.02
RAIL_GLASS_H = 0.85
TINY = 0.50
TINY_SILL = 1.50
TINY_S = (7.3, 8.0, 8.7, 9.4, 10.5)
TINY_GLASS_500 = 0.10
LOGGIA_S = 9.85
LOGGIA_T = (-3.1, 2.6)
LOGGIA_MULLIONS = (-1.2, 0.7)
LOGGIA_RAIL_H = 1.00
LOGGIA_HALF = {50: 0.05, 100: 0.05, 200: 0.04, 500: 0.10}

BOXES = {
    "cellar": dict(ang=0.0, s=(-7.5, 6.5), t=(-2.5, 2.5), ffl=-2.75, clear=2.50, roof=False),
    "ground": dict(ang=0.0, s=(-7.5, 6.5), t=(-5.5, 2.5), ffl=0.15, clear=CLEAR_H, roof=True),
    "middle": dict(ang=15.0, s=(-5.0, 11.5), t=(-3.5, 3.0), ffl=3.25, clear=CLEAR_H, roof=True),
    "top": dict(ang=30.0, s=(-9.5, 5.5), t=(-3.0, 3.0), ffl=6.35, clear=CLEAR_H, roof=True),
}
ORDER = ["cellar", "ground", "middle", "top"]
SUPPORT = {"ground": ("t", -2.5, -1), "middle": ("s", 6.73, 1), "top": ("s", -5.18, -1)}
CANT = {"ground": "valley-cantilever", "middle": "east-cantilever", "top": "west-cantilever"}

# openings: side, local range along the side axis (s for S/N, t for E/W), sill, head, kind, mullions (local positions)
OPENINGS = {
    "cellar": [("S", -6.5, 1.5, 0.0, 2.3, "slider", [-3.833, -1.167])],
    "ground": [
        ("S", -7.0, 6.0, 0.0, 2.5, "window", [-3.75, -0.5, 2.75]),
        ("N", 2.3, 3.4, 0.0, 2.2, "door", []),
        ("N", -6.0, -3.0, 1.0, 2.2, "window", [-4.5]),
        ("N", 4.7, 5.7, 1.4, 2.2, "window", []),
    ],
    "middle": [
        ("W", -3.0, 2.5, 0.0, 2.5, "window", [-1.17, 0.67]),
        ("E", LOGGIA_T[0], LOGGIA_T[1], 0.0, CLEAR_H, "loggia", []),
        ("S", -3.6, -2.4, 0.9, 2.3, "window", []),
        ("S", 3.4, 4.6, 0.9, 2.3, "window", []),
        ("S", 5.5, 6.3, 1.4, 2.3, "window", []),
        ("N", -3.6, -2.4, 0.9, 2.3, "window", []),
        ("N", 4.0, 5.2, 0.9, 2.3, "window", []),
    ] + [(side, c - TINY / 2, c + TINY / 2, TINY_SILL, TINY_SILL + TINY, "tiny", []) for side in "SN" for c in TINY_S],
    "top": [
        ("W", -2.5, 2.5, 0.0, 2.5, "window", [-0.83, 0.83]),
        ("E", -2.5, 2.5, 0.0, 2.5, "window", [-0.83, 0.83]),
        ("S", -7.6, -6.4, 0.9, 2.3, "window", []),
        ("S", -3.7, -2.9, 1.4, 2.3, "window", []),
        ("S", 3.2, 4.4, 0.9, 2.3, "window", []),
        ("N", -7.6, -6.4, 0.9, 2.3, "window", []),
        ("N", -1.0, 0.2, 0.9, 2.3, "window", []),
    ],
}
# partitions: axis ("s" wall runs along s at t0..t1 thick, "t" runs along t), fixed centre, from, to, doors [(a, b)]
PARTITIONS = {
    "cellar": [("t", 1.775, -2.1, 2.1, [(-2.0, -1.1)]), ("t", 3.675, -2.1, 2.1, [(-0.45, 0.45)])],
    "ground": [
        ("s", -1.175, -1.7, 6.1, [(2.4, 3.3)]),
        ("t", 1.775, -1.1, 1.1, []),
        ("t", 4.375, -1.1, 2.1, [(0.2, 1.1)]),
    ],
    "middle": [
        ("t", 2.275, -3.1, 2.6, [(1.6, 2.5)]),
        ("s", 1.425, 2.35, 6.6, [(3.9, 4.8), (5.5, 6.4)]),
        ("t", 5.075, -3.1, 1.35, []),
        ("t", 6.675, -3.1, 2.6, [(1.6, 2.5)]),
    ],
    "top": [
        ("t", -4.225, -2.6, 2.6, [(0.6, 1.5)]),
        ("t", -2.475, -2.6, -0.4, []),
        ("s", -0.325, -4.15, -2.4, [(-3.7, -2.8)]),
        ("t", 2.425, -2.6, 2.6, [(1.6, 2.5)]),
    ],
}
ROOMS = {
    "cellar": [("Hobby room", "Hobbyraum", -7.1, 1.7, -2.1, 2.1, 7.48), ("Laundry", "Waschküche", 1.85, 3.6, -2.1, 2.1, 0), ("Technical room", "Technikraum", 3.75, 6.1, -2.1, 2.1, 0)],
    "ground": [("Living and dining", "Wohnen und Essen", -7.1, 6.1, -5.1, -1.25, 0), ("Kitchen", "Küche", -7.1, -1.7, -1.25, 2.1, 0), ("Entrance hall", "Eingangshalle", 1.85, 4.3, -1.1, 2.1, 0), ("WC", "WC", 4.45, 6.1, -1.1, 2.1, 0)],
    "middle": [("Gallery", "Galerie", -4.6, 2.2, -3.1, 2.6, 7.48), ("Bedroom", "Schlafzimmer", 2.35, 5.0, -3.1, 1.35, 0), ("Bathroom", "Bad", 5.15, 6.6, -3.1, 1.35, 0), ("Corridor", "Flur", 2.35, 6.6, 1.5, 2.6, 0),
               ("Master bedroom", "Elternzimmer", 6.75, LOGGIA_S - 0.05, -3.1, 2.6, 0), ("Loggia", "Loggia", LOGGIA_S + 0.05, 11.1, -3.1, 2.6, 0)],
    "top": [("Study", "Arbeitszimmer", -9.1, -4.3, -2.6, 2.6, 0), ("Shower room", "Duschbad", -4.15, -2.55, -2.6, -0.4, 0), ("Stair", "Treppe", -4.15, 2.35, -2.6, 2.6, 7.48 + 1.6 * 2.2 + 0.15 * 4.0), ("Guest room", "Gästezimmer", 2.5, 5.1, -2.6, 2.6, 0)],
}
# fittings: box, id, local rect s0 s1 t0 t1, height, material
FITTINGS = [
    ("ground", "kitchen-counter", -7.1, -2.5, 1.5, 2.1, 0.9, "joinery"),
    ("ground", "kitchen-island", -6.2, -3.2, -0.6, 0.4, 0.9, "joinery"),
    ("ground", "wc-bowl", 5.4, 6.1, 1.2, 1.6, 0.42, "ceramic"),
    ("ground", "wc-basin", 4.45, 4.95, -1.0, -0.5, 0.85, "ceramic"),
    ("ground", "cloak-cupboard", 4.45, 6.1, -1.1, -0.5 + 0.0, 0.0, "joinery"),
    ("middle", "bathtub", 5.15, 6.6, -3.1, -2.3, 0.58, "ceramic"),
    ("middle", "bath-basin", 5.15, 6.15, 0.8, 1.35, 0.85, "ceramic"),
    ("middle", "bath-wc", 5.9, 6.6, -1.3, -0.9, 0.42, "ceramic"),
    ("middle", "wardrobe-bedroom", 2.35, 2.95, -3.1, -0.6, 2.3, "joinery"),
    ("middle", "wardrobe-master", 6.75, 7.35, -3.1, -0.3, 2.3, "joinery"),
    ("top", "shower-tray", -4.15, -3.25, -2.6, -1.7, 0.08, "ceramic"),
    ("top", "shower-basin", -3.2, -2.55, -1.0, -0.4, 0.85, "ceramic"),
    ("top", "studio-shelf", -9.1, -4.3, 2.2, 2.6, 2.1, "joinery"),
    ("cellar", "heat-store", 5.3, 6.1, 1.2, 2.0, 1.9, "steel-grey"),
    ("cellar", "wash-bench", 1.85, 2.45, -0.9, 2.1, 0.9, "joinery"),
]
HEAT_PUMP = (9.0, 10.2, 4.9, 5.4, 0.0, 1.0)

DENSITY = {"concrete": 2400, "insulation": 100, "render": 1800, "triple-glazing": 625, "glass": 2500, "aluminium": 600, "violet-steel": 7850,
           "larch": 600, "screed": 2000, "pavers": 2200, "gravel": 1800, "partition": 420, "joinery": 300, "ceramic": 900, "steel-grey": 500,
           "water": 1000, "soil": 1800, "lawn": 1500, "paving": 2200}
TONE = {"concrete": 0.72, "insulation": 0.9, "render": 0.96, "triple-glazing": 0.42, "glass": 0.6, "aluminium": 0.5, "violet-steel": 0.3,
        "larch": 0.66, "screed": 0.86, "pavers": 0.8, "gravel": 0.74, "partition": 0.9, "joinery": 0.8, "ceramic": 0.97, "steel-grey": 0.55,
        "water": 0.58, "soil": 0.62, "lawn": 0.84, "paving": 0.78}
CUT_TONE = {"concrete": 0.25, "insulation": 0.85, "render": 0.4, "triple-glazing": 0.55, "glass": 0.5, "aluminium": 0.2, "violet-steel": 0.15,
            "larch": 0.45, "screed": 0.7, "pavers": 0.55, "gravel": 0.6, "partition": 0.4, "joinery": 0.6, "ceramic": 0.8, "steel-grey": 0.4,
            "water": 0.7, "soil": 0.5, "lawn": 0.55, "paving": 0.5}
PRIORITY = {"insulation": 1, "render": 2, "screed": 2, "soil": 0, "lawn": 1, "concrete": 5, "partition": 4}


# ---------------------------------------------------------------- geometry helpers
def r4(v):
    return round(v + 0.0, 4)


def ground_y(z):
    return SLOPE * (z - Z_ENTRANCE)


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


def diff(a, b):
    """➖ Convex pieces of a convex polygon outside a convex polygon."""
    b = ccw(b)
    rest, out = a, []
    for i in range(len(b)):
        if not rest:
            break
        p, q = b[i], b[(i + 1) % len(b)]
        nx, ny = q[1] - p[1], -(q[0] - p[0])
        c = nx * p[0] + ny * p[1]
        piece = clip(rest, -nx, -ny, -c)
        if piece:
            out.append(piece)
        rest = clip(rest, nx, ny, c)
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
        _, _, n, _ = self.side(side)
        ox, oz = -(n[0] * self.c - n[1] * self.sn), -(n[0] * self.sn + n[1] * self.c)
        return ("wall-east" if ox > 0 else "wall-west") if abs(ox) > abs(oz) else ("wall-north" if oz > 0 else "wall-south")


BX = {k: Box(k, v["ang"], v["s"], v["t"], v["ffl"], v["clear"], v["roof"]) for k, v in BOXES.items()}
HOLE = [(STAIR_START + PIVOT[0], STAIR_CORE[2] + PIVOT[1]), (STAIR_CORE[1] + PIVOT[0], STAIR_CORE[2] + PIVOT[1]), (STAIR_CORE[1] + PIVOT[0], STAIR_CORE[3] + PIVOT[1]), (STAIR_START + PIVOT[0], STAIR_CORE[3] + PIVOT[1])]


# ---------------------------------------------------------------- the model of one scale
class Model:
    """🧱️ The solids of one scale: vertical prisms, strips extruded along x and round lofts."""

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

    def prism(self, sid, fp, y0, y1, mat, cat="ext", region=None, layer=None, role="body", bone="house", holes=None, member=None, part="member", anchor=None, sheet=False, storey=None, tone=None, run=None, through=False):
        fp = dedupe([(p[0], p[1]) for p in fp])
        if len(fp) < 3 or abs(area(fp)) < 1e-5 or y1 - y0 < 1e-6:
            return None
        return self.add(dict(id=sid, kind="prism", fp=ccw(fp), holes=holes or [], y0=y0, y1=y1, mat=mat, cat=cat, region=region, layer=layer, role=role, bone=bone, member=member, part=part, anchor=anchor, sheet=sheet, storey=storey, tone=TONE[mat] if tone is None else tone, run=run, through=through))

    def strip(self, sid, x0, x1, prof, mat, region, role="ground", bone="site", faces=None, cat="ext"):
        return self.add(dict(id=sid, kind="strip", x0=x0, x1=x1, prof=prof, mat=mat, cat=cat, region=region, layer=None, role=role, bone=bone, member=None, part="member", anchor=None, sheet=False, storey=None, tone=TONE[mat], faces=faces))

    def loft(self, sid, pts, d, mat="violet-steel", region="pipes", member=None, bone="house"):
        return self.add(dict(id=sid, kind="loft", pts=pts, r=d / 2, mat=mat, cat="ext", region=region, layer=None, role="body", bone=bone, member=member, part="member", anchor=None, sheet=False, storey=None, tone=TONE[mat]))


def profile_natural(za, zb, drop=0.0, bottom=DATUM):
    return [(bottom, za), (bottom, zb), (ground_y(zb) - drop, zb), (ground_y(za) - drop, za)]


def build_terrain(m):
    L = m.L
    lawn = LAWN_T if L != 500 else 0.0
    zmin, zmax = PLOT_Z
    daylight = Z_ENTRANCE + TERRACE_Y / SLOPE
    soil_top = TERRACE_Y - PAVING_T
    pz0, pz1 = POOL_Z[0] - POOL_WALL, POOL_Z[1] + POOL_WALL
    pool_bottom = TERRACE_Y - POOL_FREEBOARD + 0.0 - POOL_DEPTH + 0.15 - POOL_WALL
    mat = "soil" if L != 500 else "lawn"

    def natural(sid, x0, x1, za, zb, path, faces):
        pts = [(DATUM, za), (DATUM, zb), (ground_y(zb) - lawn, zb)]
        top = [(ground_y(zb), zb)]
        if path and za < PATH_Z[0] < zb:
            pts += [(ground_y(PATH_Z[1]) - lawn, PATH_Z[1]), (-PAVING_T, PATH_Z[1]), (-PAVING_T, PATH_Z[0]), (ground_y(PATH_Z[0]) - lawn, PATH_Z[0])]
            top += [(ground_y(PATH_Z[1]), PATH_Z[1])]
        pts += [(ground_y(za) - lawn, za)]
        m.strip(sid, x0, x1, pts, mat, "terrain", faces=faces)
        if lawn:
            if path and za < PATH_Z[0] < zb:
                m.strip(sid + "-lawn-up", x0, x1, [(ground_y(PATH_Z[1]) - lawn, PATH_Z[1]), (ground_y(zb) - lawn, zb), (ground_y(zb), zb), (ground_y(PATH_Z[1]), PATH_Z[1])], "lawn", "terrain")
                m.strip(sid + "-lawn", x0, x1, [(ground_y(za) - lawn, za), (ground_y(PATH_Z[0]) - lawn, PATH_Z[0]), (ground_y(PATH_Z[0]), PATH_Z[0]), (ground_y(za), za)], "lawn", "terrain")
            else:
                m.strip(sid + "-lawn", x0, x1, [(ground_y(za) - lawn, za), (ground_y(zb) - lawn, zb), (ground_y(zb), zb), (ground_y(za), za)], "lawn", "terrain")

    def front(sid, x0, x1, pool):
        pts = [(DATUM, zmin), (DATUM, TERRACE_Z_HOUSE), (soil_top, TERRACE_Z_HOUSE)]
        if pool:
            pts += [(soil_top, pz1), (pool_bottom, pz1), (pool_bottom, pz0), (soil_top, pz0)]
        pts += [(soil_top, daylight), (ground_y(zmin) - lawn, zmin)]
        m.strip(sid, x0, x1, pts, mat, "terrain", faces=["-v", "-w"])
        if lawn:
            m.strip(sid + "-lawn", x0, x1, [(ground_y(zmin) - lawn, zmin), (soil_top, daylight), (TERRACE_Y, daylight), (ground_y(zmin), zmin)], "lawn", "terrain")

    natural("terrain-west", PLOT_X[0], TERRACE_X[0] - RETAIN_T, zmin, zmax, False, ["-u", "-v", "-w", "+w"])
    natural("terrain-east", TERRACE_X[1] + RETAIN_T, PLOT_X[1], zmin, zmax, True, ["+u", "-v", "-w", "+w"])
    bx = BX["ground"]
    x_w, x_e = bx.w(bx.s[0], 0)[0], bx.w(bx.s[1], 0)[0]
    px0, px1 = POOL_X[0] - POOL_WALL, POOL_X[1] + POOL_WALL
    front("terrain-front-west", TERRACE_X[0], px0, False)
    front("terrain-front-pool", px0, px1, True)
    front("terrain-front-east", px1, TERRACE_X[1], False)
    natural("terrain-back-west", TERRACE_X[0], x_w, TERRACE_Z_HOUSE + RETAIN_T, zmax, False, ["-v", "+w"])
    natural("terrain-back-east", x_e, TERRACE_X[1], TERRACE_Z_HOUSE + RETAIN_T, zmax, True, ["-v", "+w"])
    natural("terrain-back-house", x_w, x_e, Z_ENTRANCE, zmax, True, ["-v", "+w"])
    cellar_bottom = BX["cellar"].ffl - FLOOR_FINISH_T - SLAB_T
    m.strip("terrain-under-house", x_w, x_e, [(DATUM, TERRACE_Z_HOUSE), (DATUM, Z_ENTRANCE), (cellar_bottom, Z_ENTRANCE), (cellar_bottom, TERRACE_Z_HOUSE)], mat, "terrain", faces=["-v"])
    for tag, x0, x1 in (("west", TERRACE_X[0] - RETAIN_T, TERRACE_X[0]), ("east", TERRACE_X[1], TERRACE_X[1] + RETAIN_T)):
        zb = TERRACE_Z_HOUSE + RETAIN_T
        m.strip("retaining-wall-" + tag, x0, x1, [(DATUM, zmin), (DATUM, zb), (ground_y(zb), zb), (ground_y(zmin), zmin)] if False else [(soil_top - 0.3, daylight), (soil_top - 0.3, zb), (ground_y(zb), zb), (ground_y(daylight), daylight)], "concrete", "hardscape", role="body")
        m.strip("terrain-below-wall-" + tag, x0, x1, [(DATUM, zmin), (DATUM, zmax), (ground_y(zmax) - lawn, zmax), (ground_y(zb) - lawn, zb), (soil_top - 0.3, zb), (soil_top - 0.3, daylight), (ground_y(daylight) - lawn, daylight), (ground_y(zmin) - lawn, zmin)], mat, "terrain", faces=["-v", "-w", "+w"])
        if lawn:
            m.strip("terrain-below-wall-" + tag + "-lawn-up", x0, x1, [(ground_y(zb) - lawn, zb), (ground_y(zmax) - lawn, zmax), (ground_y(zmax), zmax), (ground_y(zb), zb)], "lawn", "terrain")
            m.strip("terrain-below-wall-" + tag + "-lawn", x0, x1, [(ground_y(zmin) - lawn, zmin), (ground_y(daylight) - lawn, daylight), (ground_y(daylight), daylight), (ground_y(zmin), zmin)], "lawn", "terrain")
    for tag, x0, x1 in (("west", TERRACE_X[0], x_w), ("east", x_e, TERRACE_X[1])):
        m.prism("retaining-wall-back-" + tag, [(x0, TERRACE_Z_HOUSE), (x1, TERRACE_Z_HOUSE), (x1, TERRACE_Z_HOUSE + RETAIN_T), (x0, TERRACE_Z_HOUSE + RETAIN_T)], soil_top, ground_y(TERRACE_Z_HOUSE + RETAIN_T), "concrete", region="hardscape", bone="site")
        m.strip("terrain-under-back-wall-" + tag, x0, x1, [(DATUM, TERRACE_Z_HOUSE), (DATUM, TERRACE_Z_HOUSE + RETAIN_T), (soil_top, TERRACE_Z_HOUSE + RETAIN_T), (soil_top, TERRACE_Z_HOUSE)], mat, "terrain", faces=["-v"])
    terrace = [(TERRACE_X[0], daylight), (TERRACE_X[1], daylight), (TERRACE_X[1], TERRACE_Z_HOUSE), (TERRACE_X[0], TERRACE_Z_HOUSE)]
    paved = [(-7.6, POOL_Z[0] - 1.2), (7.6, POOL_Z[0] - 1.2), (7.6, TERRACE_Z_HOUSE), (-7.6, TERRACE_Z_HOUSE)]
    pool_outer = [(px0, pz0), (px1, pz0), (px1, pz1), (px0, pz1)]
    for i, piece in enumerate(diff(terrace, paved)):
        m.prism("terrace-lawn-%d" % i, piece, soil_top, TERRACE_Y, "lawn", region="terrain", role="ground", bone="site")
    for i, piece in enumerate(diff(paved, pool_outer)):
        m.prism("terrace-paving-%d" % i, piece, soil_top, TERRACE_Y, "paving", region="hardscape", role="ground", bone="site")
    m.prism("entrance-path", [(PATH_X[0], PATH_Z[0]), (PATH_X[1], PATH_Z[0]), (PATH_X[1], PATH_Z[1]), (PATH_X[0], PATH_Z[1])], -PAVING_T, 0.0, "paving", region="hardscape", role="ground", bone="site")
    m.prism("path-kerb", [(PATH_X[0] - 0.0, PATH_Z[1]), (PATH_X[1], PATH_Z[1]), (PATH_X[1], PATH_Z[1] + 0.0001), (PATH_X[0], PATH_Z[1] + 0.0001)], 0, 0, "paving")
    # pool
    water_top = TERRACE_Y - POOL_FREEBOARD
    floor_top = water_top - POOL_DEPTH + 0.15
    inner = [(POOL_X[0], POOL_Z[0]), (POOL_X[1], POOL_Z[0]), (POOL_X[1], POOL_Z[1]), (POOL_X[0], POOL_Z[1])]
    if L == 500:
        m.prism("pool-shell", pool_outer, pool_bottom, soil_top, "concrete", region="hardscape", bone="site", holes=None)
        m.prism("pool-coping", pool_outer, soil_top, TERRACE_Y, "paving", region="hardscape", bone="site", holes=[inner])
    else:
        m.prism("pool-floor", pool_outer, pool_bottom, floor_top, "concrete", region="hardscape", bone="site")
        for i, piece in enumerate(diff(pool_outer, inner)):
            m.prism("pool-wall-%d" % i, piece, floor_top, soil_top, "concrete", region="hardscape", bone="site")
        co = [(POOL_X[0] - COPING_W, POOL_Z[0] - COPING_W), (POOL_X[1] + COPING_W, POOL_Z[0] - COPING_W), (POOL_X[1] + COPING_W, POOL_Z[1] + COPING_W), (POOL_X[0] - COPING_W, POOL_Z[1] + COPING_W)]
        for i, piece in enumerate(diff(pool_outer, inner)):
            m.prism("pool-coping-%d" % i, piece, soil_top, TERRACE_Y, "pavers", region="hardscape", bone="site")
        if L in (50, 100):
            for i in range(4):
                m.prism("pool-step-%d" % i, [(POOL_X[1] - 0.3 * (i + 1), POOL_Z[1] - 1.5), (POOL_X[1] - 0.3 * i, POOL_Z[1] - 1.5), (POOL_X[1] - 0.3 * i, POOL_Z[1]), (POOL_X[1] - 0.3 * (i + 1), POOL_Z[1])], floor_top, water_top - 0.15 - 0.25 * i, "concrete", cat="pool", region=None, bone="site")
    m.prism("pool-water", inner, floor_top if L != 500 else soil_top - 0.6, water_top, "water", region="pool-water", role="ground", bone="pool-water")
    # veranda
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
    step = [(a[0] + 0.5 * ux, a[1] + 0.5 * uz), (b[0] - 0.5 * ux, b[1] - 0.5 * uz), (b[0] - 0.5 * ux + STEP_GOING * nx, b[1] - 0.5 * uz + STEP_GOING * nz), (a[0] + 0.5 * ux + STEP_GOING * nx, a[1] + 0.5 * uz + STEP_GOING * nz)]
    m.prism("veranda-step", step, TERRACE_Y, DECK_TOP - BOARD_T - JOIST_H, "larch", region="veranda", bone="site")
    x0, x1, z0, z1, y0, y1 = HEAT_PUMP
    m.prism("heat-pump", [(x0, z0), (x1, z0), (x1, z1), (x0, z1)], y0, y1, "steel-grey", region="heat-pump", bone="site")


def layers_of(L):
    if L == 50:
        return [("render", 0.0, RENDER_T, "render"), ("insulation", RENDER_T, RENDER_T + INSUL_T, "insulation"), ("concrete", RENDER_T + INSUL_T, WALL_T, "concrete")]
    if L == 100:
        return [("insulation", 0.0, RENDER_T + INSUL_T, "insulation"), ("concrete", RENDER_T + INSUL_T, WALL_T, "concrete")]
    return [("wall", 0.0, WALL_T, "concrete")]


def side_openings(bx):
    out = {"S": [], "E": [], "N": [], "W": []}
    for side, a, b, sill, head, kind, mull in OPENINGS[bx.name]:
        q0, q1 = bx.q_of(side, a, b)
        mq = sorted(bx.q_of(side, v, v)[0] for v in mull)
        out[side].append(dict(q0=q0, q1=q1, sill=sill, head=head, kind=kind, mull=mq))
    for side in out:
        out[side].sort(key=lambda o: o["q0"])
    return out


def support_q(bx, side):
    """🌉️ Where a side crosses the support line of its cantilever, and which end is the cantilever."""
    if bx.name not in SUPPORT:
        return None
    axis, val, sign = SUPPORT[bx.name]
    if axis == "s" and side in ("S", "N"):
        q = bx.q_of(side, val, val)[0]
        return (q, (sign > 0) == (side == "S"))
    if axis == "t" and side in ("E", "W"):
        q = bx.q_of(side, val, val)[0]
        return (q, (sign > 0) == (side == "E"))
    return None


def side_is_cantilever(bx, side):
    if bx.name not in SUPPORT:
        return False
    axis, val, sign = SUPPORT[bx.name]
    return (axis == "s" and side == ("E" if sign > 0 else "W")) or (axis == "t" and side == ("N" if sign > 0 else "S"))


def build_box(m, name):
    L, bx = m.L, BX[name]
    ffl, ceil, top = bx.ffl, bx.ceil, bx.top
    cant = CANT.get(name)
    below = BX[ORDER[ORDER.index(name) - 1]] if name != "cellar" else None
    above = BX[ORDER[ORDER.index(name) + 1]] if name != "top" else None
    slab0, slab1 = ffl - FLOOR_FINISH_T - SLAB_T, ffl - FLOOR_FINISH_T
    wall_top = top + (PARAPET_H if name == "top" else 0.0)
    if name == "middle":
        build_loggia(m)
    if L == 500:
        build_box_massing(m, name)
        return
    ops = side_openings(bx)
    for side in "SENW":
        _, _, _, length = bx.side(side)
        region = bx.region(side)
        sup = support_q(bx, side)
        whole = side_is_cantilever(bx, side)
        cuts = sorted(set([0.0, length] + [v for o in ops[side] for v in (o["q0"], o["q1"])] + ([sup[0]] if sup else [])))
        for lname, d0, d1, mat in layers_of(L):
            structural = mat == "concrete"
            if L in (50, 100) and structural:
                ya, yb = slab1, ceil + (PARAPET_H if name == "top" else 0.0) + (SLAB_T if name == "top" else 0.0)
            else:
                ya, yb = slab0, wall_top
            n = 0
            for a, b in zip(cuts[:-1], cuts[1:]):
                op = next((o for o in ops[side] if a >= o["q0"] - EPS and b <= o["q1"] + EPS), None)
                spans = [(ya, yb)] if op is None else [(ya, ffl + op["sill"]), (ffl + op["head"], yb)]
                member = None
                if structural or L == 200:
                    member = cant if (whole or (sup and ((a >= sup[0] - EPS) == sup[1]))) and cant else "house"
                for y0, y1 in spans:
                    if y1 - y0 > 1e-6:
                        m.prism("%s-%s-%s-%d" % (name, side.lower(), lname, n), bx.quad(side, a, b, d0, d1), y0, y1, mat, region=region, layer=lname if lname != "wall" else None, member=member, storey=name)
                        n += 1
        for k, op in enumerate(ops[side]):
            build_infill(m, bx, side, k, op, region)
    if name == "top":
        if L in (50, 100):
            for side in "SENW":
                _, _, _, length = bx.side(side)
                m.prism("top-%s-parapet-cap" % side.lower(), bx.quad(side, 0, length, 0, WALL_T), wall_top, wall_top + CAP_T, "aluminium", region="roof", layer="roof-finish", storey=name)
        else:
            for side in "SENW":
                _, _, _, length = bx.side(side)
                m.prism("top-%s-parapet-cap" % side.lower(), bx.quad(side, 0, length, 0, WALL_T), wall_top, wall_top + CAP_T, "concrete", region="roof", storey=name)
    # floor
    fin_mat = "screed"
    inner = bx.foot(WALL_T)
    slabfoot = bx.foot(RENDER_T + INSUL_T)
    hole = [HOLE] if name != "cellar" else []
    if below is None or name == "ground":
        if name == "ground":
            axis, val, sign = SUPPORT[name]
            cz = PIVOT[1] + val
            m.prism("ground-floor-slab", clip(slabfoot, 0, -1, -cz), slab0, slab1, "concrete", cat="int", region="soffit", layer="soffit-slab", member="house", holes=hole, storey=name)
            m.prism("ground-floor-slab-cantilever", clip(slabfoot, 0, 1, cz), slab0, slab1, "concrete", cat="int", region="soffit", layer="soffit-slab", member=cant, storey=name)
        else:
            m.prism("cellar-floor-slab", slabfoot, slab0, slab1, "concrete", cat="int", member="house", storey=name)
    else:
        for i, piece in enumerate(diff(slabfoot, below.foot(RENDER_T + INSUL_T))):
            if name == "middle":
                edge = bx.c * PIVOT[0] + bx.sn * PIVOT[1] + LOGGIA_S + LOGGIA_HALF[L]
                m.prism("middle-loggia-slab-%d" % i, clip(piece, -bx.c, -bx.sn, -edge), slab0, slab1, "concrete", cat="int", region="roof", layer="roof-slab", member=cant, storey=name)
                piece = clip(piece, bx.c, bx.sn, edge)
            m.prism("%s-floor-slab-cantilever-%d" % (name, i), piece, slab0, slab1, "concrete", cat="int", region="soffit", layer="soffit-slab", member=cant, storey=name)
    if name == "middle":
        half = LOGGIA_HALF[L]
        m.prism("middle-floor-finish", bx.rect(bx.s[0] + WALL_T, LOGGIA_S - half, bx.t[0] + WALL_T, bx.t[1] - WALL_T), slab1, ffl, fin_mat, cat="int", holes=hole, storey=name)
        m.prism("middle-loggia-threshold", bx.rect(LOGGIA_S - half, LOGGIA_S + half, bx.t[0] + WALL_T, bx.t[1] - WALL_T), slab1, ffl, "aluminium", region="glazing", storey=name)
        m.prism("middle-loggia-deck", bx.rect(LOGGIA_S + half, bx.s[1] - WALL_T, bx.t[0] + WALL_T, bx.t[1] - WALL_T), slab1, ffl, "pavers", region="roof", layer="roof-finish", storey=name)
    else:
        m.prism("%s-floor-finish" % name, inner, slab1, ffl, fin_mat, cat="int", holes=hole, storey=name)
    # soffit of what hangs over the box below
    if below is not None:
        for i, piece in enumerate(diff(bx.foot(0), below.foot(0))):
            if L == 50:
                m.prism("%s-soffit-insulation-%d" % (name, i), piece, slab0 - SOFFIT_T + RENDER_T, slab0, "insulation", region="soffit", layer="soffit-insulation", storey=name)
                m.prism("%s-soffit-render-%d" % (name, i), piece, slab0 - SOFFIT_T, slab0 - SOFFIT_T + RENDER_T, "render", region="soffit", layer="soffit-render", storey=name)
            else:
                m.prism("%s-soffit-%d" % (name, i), piece, slab0 - SOFFIT_T, slab0, "insulation", region="soffit", layer="soffit-insulation", storey=name)
    # roof slab and roof build-up
    if bx.roof:
        hole_r = [HOLE] if above is not None else []
        if name in SUPPORT:
            axis, val, sign = SUPPORT[name]
            a_, b_ = (bx.c, bx.sn) if axis == "s" else (-bx.sn, bx.c)
            c_ = a_ * PIVOT[0] + b_ * PIVOT[1] + val
            keep_c = clip(slabfoot, -a_ * sign, -b_ * sign, -c_ * sign)
            keep_h = clip(slabfoot, a_ * sign, b_ * sign, c_ * sign)
            m.prism("%s-roof-slab" % name, keep_h, ceil, top, "concrete", cat="int", region="roof", layer="roof-slab", member="house", holes=hole_r, storey=name)
            m.prism("%s-roof-slab-cantilever" % name, keep_c, ceil, top, "concrete", cat="int", region="roof", layer="roof-slab", member=cant, storey=name)
        if above is None:
            if L in (50, 100):
                m.prism("top-roof-insulation", inner, top, top + 0.20, "insulation", cat="int", region="roof", layer="roof-insulation", storey=name)
                m.prism("top-roof-gravel", inner, top + 0.20, top + 0.25, "gravel", region="roof", layer="roof-finish", storey=name)
            else:
                m.prism("top-roof-gravel", inner, top, top + 0.25, "gravel", region="roof", layer="roof-finish", storey=name)
        else:
            for i, piece in enumerate(diff(bx.foot(0), above.foot(0))):
                if L == 50:
                    m.prism("%s-terrace-insulation-%d" % (name, i), piece, top, top + 0.10, "insulation", region="roof", layer="roof-insulation", storey=name)
                    m.prism("%s-terrace-pavers-%d" % (name, i), piece, top + 0.10, top + 0.15, "pavers", region="roof", layer="roof-finish", storey=name)
                else:
                    m.prism("%s-terrace-pavers-%d" % (name, i), piece, top, top + 0.15, "pavers", region="roof", layer="roof-finish", storey=name)
    # partitions, stair, fittings
    for k, (axis, c, a, b, doors) in enumerate(PARTITIONS[name]):
        cutsp = sorted(set([a, b] + [v for d in doors for v in d]))
        n = 0
        for u0, u1 in zip(cutsp[:-1], cutsp[1:]):
            door = any(u0 >= d[0] - EPS and u1 <= d[1] + EPS for d in doors)
            fp = bx.rect(u0, u1, c - PARTITION_T / 2, c + PARTITION_T / 2) if axis == "s" else bx.rect(c - PARTITION_T / 2, c + PARTITION_T / 2, u0, u1)
            m.prism("%s-partition-%d-%d" % (name, k, n), fp, ffl + (2.1 if door else 0.0), ceil, "partition", cat="int", storey=name)
            n += 1
    if name != "top":
        build_stair(m, name)
    if L in (50, 100):
        for box, fid, s0, s1, t0, t1, h, mat in FITTINGS:
            if box == name and h > 0 and (L == 50 or h >= 0.5):
                m.prism(fid, bx.rect(s0, s1, t0, t1), ffl, ffl + h, mat, cat="int", role="detail", storey=name)


def build_stair(m, name):
    L, bx = m.L, BX[name]
    up = BX[ORDER[ORDER.index(name) + 1]]
    rise_total = up.ffl - bx.ffl
    n = round(rise_total / 0.172)
    R = rise_total / n
    na = 9
    x0 = PIVOT[0] + STAIR_START
    xl = x0 + (na - 1) * STAIR_GOING
    z0, z1, z2, z3 = PIVOT[1] + STAIR_CORE[2], PIVOT[1] + STAIR_CORE[2] + FLIGHT_W, PIVOT[1] + STAIR_CORE[3] - FLIGHT_W, PIVOT[1] + STAIR_CORE[3]
    group = 1 if L in (50, 100) else 3
    waist = 0.14

    def tread(sid, xa, xb, za, zb, ytop, risers):
        m.prism(sid, [(xa, za), (xb, za), (xb, zb), (xa, zb)], ytop - R * risers - waist, ytop, "concrete", cat="int", storey=name, member="house" if L != 500 else None)

    i = 1
    while i <= na - 1:
        j = min(i + group - 1, na - 1)
        tread("%s-stair-a-%02d" % (name, i), x0 + (i - 1) * STAIR_GOING, x0 + j * STAIR_GOING, z0, z1, bx.ffl + j * R, j - i + 1)
        i = j + 1
    m.prism("%s-stair-landing" % name, [(xl, z0), (xl + STAIR_LANDING, z0), (xl + STAIR_LANDING, z3), (xl, z3)], bx.ffl + na * R - 0.20, bx.ffl + na * R, "concrete", cat="int", storey=name, member="house")
    nb = n - na
    i = 1
    while i <= nb - 1:
        j = min(i + group - 1, nb - 1)
        tread("%s-stair-b-%02d" % (name, i), xl - j * STAIR_GOING, xl - (i - 1) * STAIR_GOING, z2, z3, bx.ffl + (na + j) * R, j - i + 1)
        i = j + 1
    return n, R


def build_infill(m, bx, side, k, op, region):
    L, name, ffl = m.L, bx.name, bx.ffl
    q0, q1, ys, yh = op["q0"], op["q1"], ffl + op["sill"], ffl + op["head"]
    base = "%s-%s-opening-%d" % (name, side.lower(), k)
    f0, f1 = FRAME_D
    if op["kind"] == "loggia":
        return
    flush = op["kind"] == "tiny"
    if flush:
        f0, f1 = 0.0, 0.10
    if L == 200:
        g0, g1 = (0.0, 0.08) if flush else (0.09, 0.17)
        if op["kind"] == "slider":
            ma, mb = op["mull"]
            m.prism(base + "-glass-0", bx.quad(side, q0, ma, g0, g1, False), ys, yh, "triple-glazing", region="glazing", role="glazing", storey=name)
            m.prism(base + "-glass-2", bx.quad(side, mb, q1, g0, g1, False), ys, yh, "triple-glazing", region="glazing", role="glazing", storey=name)
            slider_leaf(m, bx, side, ma, mb, ys, yh, g1, g1 + 0.08, False)
        else:
            m.prism(base + "-glass", bx.quad(side, q0, q1, g0, g1, False), ys, yh, "triple-glazing" if op["kind"] != "door" else "aluminium", region="glazing", role="glazing" if op["kind"] != "door" else "body", storey=name)
        return
    fw = FRAME_W
    m.prism(base + "-frame-sill", bx.quad(side, q0, q1, f0, f1, False), ys, ys + fw, "aluminium", region="glazing", storey=name)
    m.prism(base + "-frame-head", bx.quad(side, q0, q1, f0, f1, False), yh - fw, yh, "aluminium", region="glazing", storey=name)
    posts = [(q0, q0 + fw)] + [(v - fw / 2, v + fw / 2) for v in op["mull"]] + [(q1 - fw, q1)]
    for i, (a, b) in enumerate(posts):
        m.prism(base + "-frame-post-%d" % i, bx.quad(side, a, b, f0, f1, False), ys + fw, yh - fw, "aluminium", region="glazing", storey=name)
    for i in range(len(posts) - 1):
        a, b = posts[i][1], posts[i + 1][0]
        if op["kind"] == "slider" and i == 1:
            slider_leaf(m, bx, side, a - 0.03, b + 0.03, ys + 0.03, yh - 0.03, f1, f1 + 0.05, True)
        elif op["kind"] == "door":
            m.prism(base + "-leaf", bx.quad(side, a, b, 0.10, 0.16, False), ys + fw, yh - fw, "aluminium", region="glazing", storey=name, tone=0.38)
        else:
            m.prism(base + "-glass-%d" % i, bx.quad(side, a, b, 0.0 if flush else GLASS_D[0], GLASS_D[1] - GLASS_D[0] if flush else GLASS_D[1], False), ys + fw, yh - fw, "triple-glazing", region="glazing", role="glazing", storey=name)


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
            m.prism("middle-loggia-frame-post-%d" % i, front(a, b), ffl, ceil, "aluminium", region="glazing", storey="middle")
        for i in range(len(posts) - 1):
            m.prism("middle-loggia-glass-%d" % i, front(posts[i][1], posts[i + 1][0], (GLASS_D[1] - GLASS_D[0]) / 2), ffl, ceil, "triple-glazing", region="glazing", role="glazing", storey="middle")
    else:
        m.prism("middle-loggia-glass", bx.rect(LOGGIA_S - half, LOGGIA_S + half, t0, t1), ffl, ceil, "triple-glazing", region="glazing", role="glazing", storey="middle")
    edge = bx.s[1] - WALL_T / 2
    glass_run(m, "middle-loggia-railing", [bx.w(edge, t0 + 0.02), bx.w(edge, t1 - 0.02)], ffl, ffl + LOGGIA_RAIL_H)


def goal_evidence(models):
    """🔎️ The measurements of the goal's cantilever type on the model: the glass share of the front face of the east cantilever, the panes of the tiny windows in its bridge walls, the glass plate of the loggia railing and the terrain beyond the footprint."""
    bx = BX["middle"]
    face = (bx.t[1] - bx.t[0]) * (bx.top + 0.15 - (bx.ffl - FLOOR_FINISH_T - SLAB_T - SOFFIT_T))
    out = {"frontFaceM2": round(face, 2), "scales": {}}
    for L, m in models.items():
        sols = {s["id"]: s for s in m.solids}
        size = lambda s: sorted((max(v) - min(v) for v in zip(*[bx.local(x, z) for x, z in s["fp"]])), reverse=True) + [s["y1"] - s["y0"]]
        front = [s for i, s in sols.items() if i.startswith("middle-loggia-glass")]
        glass = sum(size(s)[0] * size(s)[2] for s in front)
        tiny = [s for i, s in sols.items() if re.match(r"middle-[sn]-opening-\d+-glass", i) and max(size(s)[0], size(s)[2]) <= 0.6 + EPS]
        rail = [s for i, s in sols.items() if i.startswith("middle-loggia-railing")]
        out["scales"][str(L)] = dict(frontGlassM2=round(glass, 2), frontGlassShare=round(glass / face, 3), frontGlassSolids=len(front), tinyPanes=len(tiny),
                                     tinyPaneMaxM=round(max((max(size(s)[0], size(s)[2]) for s in tiny), default=0.0), 3), railingGlassSolids=len(rail),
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
        m.prism("slider-rail-bottom", bx.quad(side, qa, qb, d0, d1, False), ya, ya + fw, "aluminium", region="glazing", bone="slider", storey=bx.name)
        m.prism("slider-rail-top", bx.quad(side, qa, qb, d0, d1, False), yb - fw, yb, "aluminium", region="glazing", bone="slider", storey=bx.name)
        m.prism("slider-stile-0", bx.quad(side, qa, qa + fw, d0, d1, False), ya + fw, yb - fw, "aluminium", region="glazing", bone="slider", storey=bx.name)
        m.prism("slider-stile-1", bx.quad(side, qb - fw, qb, d0, d1, False), ya + fw, yb - fw, "aluminium", region="glazing", bone="slider", storey=bx.name)
        m.prism("slider-glass", bx.quad(side, qa + fw, qb - fw, d0, d1, False), ya + fw, yb - fw, "triple-glazing", region="glazing", role="glazing", bone="slider", storey=bx.name)
    else:
        m.prism("slider-glass", bx.quad(side, qa, qb, d0, d1, False), ya, yb, "triple-glazing", region="glazing", role="glazing", bone="slider", storey=bx.name)


def build_box_massing(m, name):
    bx = BX[name]
    ffl, ceil, top = bx.ffl, bx.ceil, bx.top
    below = BX[ORDER[ORDER.index(name) - 1]] if name != "cellar" else None
    cant = CANT.get(name)
    rec = 0.30
    ops = side_openings(bx)
    for side in "SENW":
        _, _, _, length = bx.side(side)
        region = bx.region(side)
        glazed = [o for o in ops[side] if o["head"] - o["sill"] > 2.0 and o["kind"] != "door"]
        cuts = sorted(set([0.0, length] + [v for o in glazed for v in (o["q0"], o["q1"])]))
        n = 0
        for a, b in zip(cuts[:-1], cuts[1:]):
            op = next((o for o in glazed if a >= o["q0"] - EPS and b <= o["q1"] + EPS), None)
            if op is None:
                tiny = sorted((o for o in ops[side] if o["kind"] == "tiny" and a <= o["q0"] and o["q1"] <= b), key=lambda o: o["q0"])
                run = "%s-%s-wall-%d" % (name, side.lower(), n) if tiny else None
                sill, head = (ffl + tiny[0]["sill"], ffl + tiny[0]["head"]) if tiny else (ceil, ceil)
                edges = [a] + [v for o in tiny for v in (o["q0"], o["q1"])] + [b]
                for q0, q1, y0, y1 in [(a, b, ffl, sill), (a, b, head, ceil)] + [(q0, q1, sill, head) for q0, q1 in zip(edges[0::2], edges[1::2])]:
                    if m.prism("%s-%s-wall-%d" % (name, side.lower(), n), bx.quad(side, q0, q1, 0, WALL_T), y0, y1, "render", region=region, member="house", storey=name, run=run):
                        n += 1
                for o in tiny:
                    m.prism("%s-%s-opening-%d-glass" % (name, side.lower(), ops[side].index(o)), bx.quad(side, o["q0"], o["q1"], 0.0, TINY_GLASS_500, False), sill, head, "triple-glazing", region="glazing", role="glazing", storey=name, through=True)
            elif op["kind"] == "loggia":
                continue
            elif op["kind"] == "slider":
                ma, mb = op["mull"]
                m.prism("%s-%s-opening-0-glass" % (name, side.lower()), bx.quad(side, a, b, 0.2, rec, False), ffl, ceil, "triple-glazing", region="glazing", role="glazing", storey=name)
                slider_leaf(m, bx, side, ma, mb, ffl, ceil, 0.1, 0.2, False)
            else:
                m.prism("%s-%s-opening-0-glass" % (name, side.lower()), bx.quad(side, a, b, 0.1, rec, False), ffl, ceil, "triple-glazing", region="glazing", role="glazing", storey=name)
    core = bx.foot(0)
    if below is None:
        m.prism("%s-floor-plate" % name, core, ffl - 0.40, ffl, "concrete", cat="int", member="house", storey=name)
    else:
        m.prism("%s-floor-plate" % name, inter(core, below.foot(0)), ffl - 0.40, ffl, "render", region=bx.region("E"), member="house", storey=name)
        for i, piece in enumerate(diff(core, below.foot(0))):
            m.prism("%s-soffit-%d" % (name, i), piece, ffl - 0.60, ffl, "render", region="soffit", member=cant, storey=name)
    if bx.roof:
        m.prism("%s-roof-plate" % name, core, ceil, top + (PARAPET_H + CAP_T if name == "top" else 0.15), "render", region="roof", member="house", storey=name)


def arc_pts(c, r, a0, a1, y, n=6):
    return [(c[0] + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), y, c[1] + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def rise_pts(p, direction, y0, y1, r, up=True, n=6):
    """⤴️ A quarter arc in a vertical plane: from the deck at p rising along direction to rail height (or the reverse)."""
    dx, dz = direction
    out = []
    for i in range(n + 1):
        a = math.radians(90.0 * i / n)
        out.append((p[0] + dx * r * (1 - math.cos(a)), y0 + (y1 - y0) * math.sin(a), p[1] + dz * r * (1 - math.cos(a))))
    return out if up else out[::-1]


def bezier(p0, p1, p2, p3, n=12):
    out = []
    for i in range(n + 1):
        t = i / n
        out.append(tuple((1 - t) ** 3 * p0[k] + 3 * (1 - t) ** 2 * t * p1[k] + 3 * (1 - t) * t * t * p2[k] + t ** 3 * p3[k] for k in range(3)))
    return out


def glass_run(m, sid, pts, y0, y1):
    for i in range(len(pts) - 1):
        (ax, az), (bxx, bz) = pts[i], pts[i + 1]
        ln = math.hypot(bxx - ax, bz - az)
        th = {50: RAIL_GLASS_T, 100: RAIL_GLASS_T, 200: 0.032, 500: 0.08}[m.L]
        nx, nz = -(bz - az) / ln * th / 2, (bxx - ax) / ln * th / 2
        m.prism("%s-%d" % (sid, i), [(ax - nx, az - nz), (bxx - nx, bz - nz), (bxx + nx, bz + nz), (ax + nx, az + nz)], y0, y1, "glass", region="railing-glass", role="glazing")


PIPES = {}


def build_railings(m):
    L = m.L
    g, mid, top = BX["ground"], BX["middle"], BX["top"]
    deck = mid.ffl
    yr = deck + RAIL_H
    e = 0.15
    x0, x1 = g.w(g.s[0], 0)[0] + e, g.w(g.s[1], 0)[0] - e
    z0, z1 = g.w(0, g.t[0])[1] + e, g.w(0, g.t[1])[1] - e
    rc = 0.8
    emb = 0.08
    big = rise_pts((x1, -0.9), (0, -1), deck - emb, yr, RAIL_H + emb) + [(x1, yr, z0 + rc)] + arc_pts((x1 - rc, z0 + rc), rc, 0, -90, yr)[1:] + [(x0 + rc, yr, z0)] + arc_pts((x0 + rc, z0 + rc), rc, 270, 180, yr)[1:] + [(x0, yr, -2.9)]
    m.loft("violet-pipe-rail", big, PIPE_BIG_D)
    tl = top.w(-8.6, 1.5)
    ty = top.ffl - FLOOR_FINISH_T - SLAB_T + 0.05
    sweep = bezier((x0, yr, -2.9), (x0, yr, -2.0), (tl[0], yr + 0.7, tl[1]), (tl[0], ty, tl[1]))
    m.loft("violet-pipe-column", sweep, PIPE_BIG_D, member="violet-column")
    m.loft("violet-pipe-post", [(x0, deck - FLOOR_FINISH_T - 0.05, -2.9), (x0, yr, -2.9)], PIPE_BIG_D, member="violet-column")
    PIPES.update(foot=(x0, deck - FLOOR_FINISH_T, -2.9), tip=(tl[0], ty, tl[1]), sweep_len=sum(math.dist(sweep[i], sweep[i + 1]) for i in range(len(sweep) - 1)))
    small = rise_pts((x0, -2.6), (0, 1), deck - emb, yr, RAIL_H + emb) + [(x0, yr, z1 - rc)] + arc_pts((x0 + rc, z1 - rc), rc, 180, 90, yr)[1:] + [(-2.9, yr, z1)] + rise_pts((-2.9 + RAIL_H + emb, z1), (-1, 0), deck - emb, yr, RAIL_H + emb, up=False)[1:]
    m.loft("violet-rail-west", small, PIPE_SMALL_D)
    mdeck = top.ffl
    myr = mdeck + RAIL_H
    s1, t0, t1 = mid.s[1] - e, mid.t[0] + e, mid.t[1] - e

    def W(s, t, y):
        p = mid.w(s, t)
        return (p[0], y, p[1])

    def arc_local(cs, ct, a0, a1, n=6):
        return [W(cs + rc * math.cos(math.radians(a0 + (a1 - a0) * i / n)), ct + rc * math.sin(math.radians(a0 + (a1 - a0) * i / n)), myr) for i in range(n + 1)]

    sa, sb = 6.1, 5.0
    r = RAIL_H + emb
    start = [W(sa + r * (1 - math.cos(math.radians(15 * i))), t0, mdeck - emb + r * math.sin(math.radians(15 * i))) for i in range(7)]
    end = [W(sb + r * (1 - math.cos(math.radians(15 * i))), t1, mdeck - emb + r * math.sin(math.radians(15 * i))) for i in range(7)][::-1]
    eastp = start + [W(s1 - rc, t0, myr)] + arc_local(s1 - rc, t0 + rc, -90, 0)[1:] + [W(s1, t1 - rc, myr)] + arc_local(s1 - rc, t1 - rc, 0, 90)[1:] + end
    m.loft("violet-rail-east", eastp, PIPE_SMALL_D)
    if True:
        gy0, gy1 = deck, deck + RAIL_GLASS_H
        corner = lambda c, a0, a1: [(c[0] + rc * math.cos(math.radians(a0 + (a1 - a0) * i / 3)), c[1] + rc * math.sin(math.radians(a0 + (a1 - a0) * i / 3))) for i in range(4)]
        run = [(x1, -0.6), (x1, z0 + rc)] + corner((x1 - rc, z0 + rc), 0, -90)[1:] + [(x0 + rc, z0)] + corner((x0 + rc, z0 + rc), 270, 180)[1:] + [(x0, z1 - rc)] + corner((x0 + rc, z1 - rc), 180, 90)[1:] + [(-2.2, z1)]
        glass_run(m, "middle-balcony-glass", run, gy0, gy1)
        loc = lambda pts: [mid.w(s, t) for s, t in pts]
        lc = lambda cs, ct, a0, a1: [(cs + rc * math.cos(math.radians(a0 + (a1 - a0) * i / 3)), ct + rc * math.sin(math.radians(a0 + (a1 - a0) * i / 3))) for i in range(4)]
        run2 = [(6.1, -1.48), (6.1, t0), (s1 - rc, t0)] + lc(s1 - rc, t0 + rc, -90, 0)[1:] + [(s1, t1 - rc)] + lc(s1 - rc, t1 - rc, 0, 90)[1:] + [(5.0, t1)]
        glass_run(m, "top-balcony-glass", loc(run2), mdeck, mdeck + RAIL_GLASS_H)


def build_supports(m):
    c = BX["cellar"]
    y1 = c.ffl - FLOOR_FINISH_T - SLAB_T
    for i, (s, t) in enumerate([(c.s[0] + 1, c.t[0] + 1), (c.s[1] - 1, c.t[0] + 1), (c.s[1] - 1, c.t[1] - 1), (c.s[0] + 1, c.t[1] - 1)]):
        m.prism("foundation-%d" % i, c.rect(s - 0.6, s + 0.6, t - 0.6, t + 0.6), y1 - 0.4, y1, "concrete", cat="int", member="house", part="support", anchor="foundation-%d" % i)


def build(scale):
    SLIDER.clear()
    m = Model(scale)
    build_terrain(m)
    for name in ORDER:
        build_box(m, name)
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
    if sol["kind"] == "prism":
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


def turned_solid(s, ang):
    """🔄️ A solid as the turned view sees it: prisms and pipes in the turned frame (a pipe keeps its world points for the loft shape), a strip with the turn it is cut and projected by."""
    if s["kind"] == "prism":
        return dict(s, fp=[turned(q, ang) for q in s["fp"]], holes=[[turned(q, ang) for q in h] for h in s["holes"]])
    if s["kind"] == "strip":
        return dict(s, turn=ang)
    return dict(s, world=s["pts"], pts=[turned((x, z), ang)[:1] + (y,) + turned((x, z), ang)[1:] for x, y, z in s["pts"]])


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
    """🪟️ The rendered jamb of every opening in a wall seen at an angle: the strip between the outer face and the frame on the far side of the opening, as wide as the foreshortened depth of the reveal."""
    by_id = {s["id"]: s for s in m.solids}
    ui, di = (0 if ax == 0 else 1), (1 if depth_ix == 2 else 0)
    depth = FRAME_D[0] if m.L in (50, 100) else 0.09
    out = []
    for name in ORDER:
        bx = BX[name]
        for side, ops in side_openings(bx).items():
            o, d, n, length = bx.side(side)
            wn = (-(n[0] * bx.c - n[1] * bx.sn), -(n[0] * bx.sn + n[1] * bx.c))
            wd = (d[0] * bx.c - d[1] * bx.sn, d[0] * bx.sn + d[1] * bx.c)
            carrier = by_id.get("%s-%s-%s-0" % (name, side.lower(), layers_of(m.L)[0][0]))
            along = wd[0] * viewer[0] + wd[1] * viewer[1]
            if wn[0] * viewer[0] + wn[1] * viewer[1] < 0.25 or carrier is None:
                continue
            for k, op in enumerate(ops):
                q = op["q1"] if along < 0 else op["q0"]
                pa = bx.w(o[0] + q * d[0], o[1] + q * d[1])
                pb = bx.w(o[0] + q * d[0] + depth * n[0], o[1] + q * d[1] + depth * n[1])
                if abs(pb[ui] - pa[ui]) < 1.2 * min_feature(m.L):
                    continue
                out.append(((pa[di] + pb[di]) / 2 * near_sign, carrier, rect(min(pa[ui], pb[ui]), bx.ffl + op["sill"], max(pa[ui], pb[ui]), bx.ffl + op["head"]), carrier["tone"] * (0.88 + 0.12 * abs(along)), "%s-%s-opening-%d-reveal" % (name, side.lower(), k)))
    return out


def view_shapes(m, view, reverse=False, cutplane=None, hatches=None, include_int=False, prefix="", ang=0.0):
    """🖼️ The shapes of an elevation ("elevation": paper x = world x, "front": paper x = world z), painted far to near; with a cut plane the near half is removed and the cut faces are drawn on top. `ang` turns the side elevation and its cut plane about the vertical axis: the solids are seen in the turned frame and the shapes are its paper coordinates."""
    solids = m.solids if ang == 0.0 else [turned_solid(s, ang) for s in m.solids]
    ax = 0 if view == "elevation" else 2
    depth_ix = 2 if view == "elevation" else 0
    near_sign = 1 if (view == "elevation") != reverse else -1
    if view == "front":
        near_sign = -1 if not reverse else 1
    items, cuts = [], []
    viewer = {("elevation", False): (0.0, -1.0), ("elevation", True): (0.0, 1.0), ("front", False): (1.0, 0.0), ("front", True): (-1.0, 0.0)}[(view, reverse)]
    seen_from = viewer if ang == 0.0 else (viewer[0] * math.cos(math.radians(ang)) - viewer[1] * math.sin(math.radians(ang)), viewer[0] * math.sin(math.radians(ang)) + viewer[1] * math.cos(math.radians(ang)))
    glass = {}
    for s in solids:
        if s["cat"] == "int" and not include_int:
            continue
        if s["cat"] == "pool" and cutplane is None:
            continue
        if not include_int and "-opening-" in s["id"] and s["id"].split("-")[0] in BX:
            bx = BX[s["id"].split("-")[0]]
            n = bx.side(s["id"].split("-")[1].upper())[2]
            if -(n[0] * bx.c - n[1] * bx.sn) * seen_from[0] - (n[0] * bx.sn + n[1] * bx.c) * seen_from[1] < 0.25:
                continue
        b = sol_bounds(s)
        dmin, dmax = (b[4], b[5]) if depth_ix == 2 else (b[0], b[1])
        cen = sol_centre(s)[depth_ix]
        if s["kind"] == "terrain":
            pass
        key = cen * near_sign - (WALL_T if s.get("through") else 0.0)
        if s.get("through") and max(abs(q[min(ax, 1)] - r[min(ax, 1)]) for q, r in zip(s["fp"], s["fp"][1:] + s["fp"][:1])) < min_feature(m.L):
            continue
        if s["role"] == "ground" and s["kind"] == "strip":
            key = (dmax if near_sign > 0 else dmin) * near_sign if (dmax - dmin) > 12 and view == "elevation" and s["id"].startswith("terrain-back") else key
        geom, extra, tone = None, None, s["tone"]
        if cutplane is not None:
            if near_sign > 0:
                if dmax <= cutplane + 1e-6:
                    continue
                straddle = dmin < cutplane - 1e-6
            else:
                if dmin >= cutplane - 1e-6:
                    continue
                straddle = dmax > cutplane + 1e-6
        else:
            straddle = False
        if s["kind"] == "prism":
            fp = s["fp"]
            if straddle:
                fp = clip(fp, 0, -1, -cutplane) if (depth_ix == 2 and near_sign > 0) else clip(fp, 0, 1, cutplane) if depth_ix == 2 else clip(fp, 1, 0, cutplane) if near_sign < 0 else clip(fp, -1, 0, -cutplane)
                if not fp:
                    continue
            vals = [p[0] if ax == 0 else p[1] for p in fp]
            if straddle:
                iv = crossings(s["fp"], 1 if depth_ix == 2 else 0, cutplane)
                iv = subtract(iv, [h for hole in s["holes"] for h in crossings(hole, 1 if depth_ix == 2 else 0, cutplane)])
                for a, b2 in iv if s["region"] != "railing-glass" else []:
                    cuts.append((s, rect(a, s["y0"], b2, s["y1"])))
                if iv and 0 < min(a for a, _ in iv) - min(vals) < min_feature(m.L):
                    vals = [max(v, min(a for a, _ in iv)) for v in vals]
                if iv and 0 < max(vals) - max(b2 for _, b2 in iv) < min_feature(m.L):
                    vals = [min(v, max(b2 for _, b2 in iv)) for v in vals]
            x0, y0 = local_xy(s, min(vals), s["y0"]) if view == "elevation" and ang == 0.0 else (min(vals), s["y0"])
            x1 = x0 + max(vals) - min(vals)
            if x1 - x0 < min_feature(m.L):
                x0, x1 = (x0 + x1) / 2 - min_feature(m.L) / 2, (x0 + x1) / 2 + min_feature(m.L) / 2
            geom = rect(x0, y0, x1, y0 + s["y1"] - s["y0"])
            faces = faces_of(fp, 0 if ax == 0 else 1, viewer)
            if faces:
                wide = max(faces, key=lambda f: f[1] - f[0])
                tone = s["tone"] * (0.88 + 0.12 * wide[2])
                least = max(0.4, 6 * min_feature(m.L))
                if len(faces) == 2 and min(f[1] - f[0] for f in faces) >= least and len(s["id"]) <= 60 and s["region"] != "railing-glass":
                    off = x0 - min(vals)
                    geom = rect(faces[0][0] + off, y0, faces[0][1] + off, y0 + s["y1"] - s["y0"])
                    extra = (rect(faces[1][0] + off, y0, faces[1][1] + off, y0 + s["y1"] - s["y0"]), s["tone"] * (0.88 + 0.12 * faces[1][2]))
                    tone = s["tone"] * (0.88 + 0.12 * faces[0][2])
            if s["region"] == "railing-glass" or s.get("run"):
                g = glass.setdefault(s.get("run") or s["id"].rsplit("-", 1)[0], [s, x0, x1, y0, y0 + s["y1"] - s["y0"], key, s["tone"] if s["region"] == "railing-glass" else tone])
                g[1], g[2], g[5] = min(g[1], x0), max(g[2], x1), max(g[5], key)
                g[3], g[4] = (min(g[3], y0), max(g[4], y0 + s["y1"] - s["y0"])) if s.get("run") else (g[3], g[4])
                continue
        elif s["kind"] == "strip" and "turn" in s:
            geom = strip_beyond(s, cutplane)
            if geom is None:
                continue
            face = strip_cut(s, cutplane) if straddle else []
            if face:
                cuts.append((s, poly(face)))
        elif s["kind"] == "strip":
            prof = s["prof"]
            if view == "elevation":
                if straddle:
                    prof = clip(prof, 0, -1, -cutplane) if near_sign > 0 else clip(prof, 0, 1, cutplane)
                    if not prof:
                        continue
                    for a, b2 in crossings(s["prof"], 1, cutplane):
                        cuts.append((s, rect(s["x0"], a, s["x1"], b2)))
                ys = [p[0] for p in prof]
                geom = rect(s["x0"], min(ys), s["x1"], max(ys))
            else:
                geom = poly([(z, y) for y, z in prof])
                if straddle:
                    cuts.append((s, poly([(z, y) for y, z in prof])))
        else:
            if cutplane is not None and (cen - cutplane) * near_sign < 0:
                continue
            geom = loft_geom(s, view == "elevation")
            if m.L == 500:
                key = -1e9
        items.append((key, s, geom, tone, s["id"]))
        if extra:
            items.append((key, s, extra[0], extra[1], s["id"] + "-f2"))
    for carrier, gx0, gx1, gy0, gy1, key, tone in glass.values():
        items.append((key, carrier, rect(gx0, gy0, gx1, gy1), tone, carrier["id"]))
    if cutplane is None and m.L != 500:
        items += reveals(m, ax, depth_ix, near_sign, viewer)
    items.sort(key=lambda t: -t[0])
    out = []
    for i, (key, s, geom, tone, sid) in enumerate(items):
        out.append(shape(prefix + sid, s, role_of(s), 1 + i * 0.01, round(tone, 4), geom))
    cuts.sort(key=lambda t: PRIORITY.get(t[0]["mat"], 3))
    seen = {}
    for i, (s, geom) in enumerate(cuts):
        k = seen.get(s["id"], 0)
        seen[s["id"]] = k + 1
        out.append(shape("%scut-%s-%d" % (prefix, s["id"], k) if len(s["id"]) < 54 else "%sc%d-%s" % (prefix, k, s["id"][:54]), s, "body", 100 + i * 0.01, CUT_TONE[s["mat"]], geom, cut=True, hatch=hatches.get(s["mat"]) if hatches else None, region=False))
    return out


def plan_shapes(m, cut_y=None, hatches=None, storey=None, prefix="", deck=False):
    """🗺️ The shapes of a plan: everything below the cut height painted bottom to top, the cut faces on top."""
    items, cuts = [], []
    box = BX.get(storey) if storey else None
    for s in m.solids:
        if s["region"] == "railing-glass" or (deck and s["id"].startswith("veranda-board-") and s["id"] != "veranda-board-00"):
            continue
        b = sol_bounds(s)
        if cut_y is not None and b[2] >= cut_y - 1e-6:
            continue
        if s["cat"] == "int":
            if cut_y is None or (box and b[3] < box.ffl - 0.45):
                continue
        ytop = b[3] if cut_y is None else min(b[3], cut_y)
        straddle = cut_y is not None and b[3] > cut_y + 1e-6
        if s["kind"] == "prism":
            if s["holes"]:
                d = "".join("M" + " L".join("%s %s" % (r4(x), r4(z)) for x, z in ring) + " Z " for ring in [s["fp"]] + s["holes"]).strip()
                geom = dict(kind="path", d=d)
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
                zs = [p[1] for p in clip(s["prof"], 1, 0, cut_y)]
            else:
                zs = [p[1] for p in s["prof"]]
            if not zs:
                continue
            geom = poly([(s["x0"], min(zs)), (s["x1"], min(zs)), (s["x1"], max(zs)), (s["x0"], max(zs))])
        else:
            if cut_y is not None and sol_centre(s)[1] > cut_y:
                continue
            geom = loft_geom(s, False)
        if s["cat"] == "pool":
            ytop = TERRACE_Y - 0.01
        items.append((ytop, s, geom, straddle))
    items.sort(key=lambda t: t[0])
    out = []
    for i, (ytop, s, geom, straddle) in enumerate(items):
        if straddle and s["kind"] == "prism":
            continue
        out.append(shape(prefix + ("veranda-deck" if deck and s["id"] == "veranda-board-00" else s["id"]), s, role_of(s), 1 + i * 0.01, s["tone"], geom))
    cuts.sort(key=lambda t: PRIORITY.get(t[0]["mat"], 3))
    seen = {}
    for i, (s, geom) in enumerate(cuts):
        k = seen.get(s["id"], 0)
        seen[s["id"]] = k + 1
        out.append(shape("%scut-%s-%d" % (prefix, s["id"], k) if len(s["id"]) < 54 else "%sc%d-%s" % (prefix, k, s["id"][:54]), s, "body", 100 + i * 0.01, CUT_TONE[s["mat"]], geom, cut=True, hatch=hatches.get(s["mat"]) if hatches else None, region=False))
    return out


def T(en, de):
    return {"en": en, "de": de}


# ---------------------------------------------------------------- document
MATERIALS = [
    ("concrete", "Reinforced concrete C30/37", "Stahlbeton C30/37", 0.93, 0.65, 2400, 2.3, 1000, 33e9, 30e6),
    ("insulation", "Mineral wool insulation, 0.035 W/mK", "Mineralwolledämmung, 0,035 W/mK", 0.9, 0.6, 100, 0.035, 1030, None, None),
    ("render", "White mineral render", "Weisser mineralischer Putz", 0.9, 0.3, 1800, 0.87, 1000, None, None),
    ("triple-glazing", "Triple glazing unit 4-18-4-18-4, Ug 0.6 W/m2K", "Dreifach-Isolierglas 4-18-4-18-4, Ug 0,6 W/m2K", 0.84, 0.12, 625, 0.03, 750, 70e9, None),
    ("glass", "Laminated safety glass 2 x 10 mm", "Verbundsicherheitsglas 2 x 10 mm", 0.84, 0.1, 2500, 1.0, 750, 70e9, None),
    ("aluminium", "Thermally broken aluminium profile, anodised", "Thermisch getrenntes Aluminiumprofil, eloxiert", 0.8, 0.5, 600, 160, 880, 70e9, 150e6),
    ("violet-steel", "Steel S355 circular hollow section, coated signal violet RAL 4008", "Stahlrohr S355, signalviolett RAL 4008 beschichtet", 0.9, 0.75, 7850, 50, 470, 210e9, 355e6),
    ("larch", "Larch boards and joists", "Lärchendielen und -balken", 0.9, 0.6, 600, 0.13, 1600, 11e9, 24e6),
    ("screed", "Floating screed on impact insulation with parquet", "Schwimmender Estrich auf Trittschalldämmung mit Parkett", 0.9, 0.6, 2000, 1.4, 1000, None, None),
    ("pavers", "Concrete pavers on pedestals", "Betonplatten auf Stelzlagern", 0.93, 0.6, 2200, 1.5, 1000, None, None),
    ("gravel", "Roof gravel 16/32", "Dachkies 16/32", 0.92, 0.65, 1800, 0.7, 840, None, None),
    ("partition", "Plasterboard stud partition", "Gipskarton-Ständerwand", 0.9, 0.4, 420, 0.25, 1000, None, None),
    ("joinery", "Built-in joinery, lacquered board", "Einbaumöbel, lackierte Platte", 0.9, 0.4, 300, 0.14, 1700, None, None),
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
    ("en-1992-1-1", "EN 1992-1-1:2004 Design of concrete structures (C30/37, Ecm 33 GPa, deflection limit span/250, deep beams)."),
    ("en-10210-2", "EN 10210-2:2006 Hot finished structural hollow sections, CHS 168.3 x 10 (A 49.7 cm2, I 1297 cm4, 39.0 kg/m) and CHS 88.9 x 5 (A 13.2 cm2, 10.3 kg/m)."),
    ("din-18065", "DIN 18065:2020 Stairs in buildings: rise 140 to 190 mm, going 260 to 370 mm, step rule 2R + G = 590 to 650 mm, clear width 1.0 m."),
    ("en-iso-10077-1", "EN ISO 10077-1:2017 Thermal performance of windows: triple glazing Ug 0.6 W/m2K, frames Uf 1.3 W/m2K."),
    ("en-iso-6946", "EN ISO 6946:2017 Building components, thermal resistance and transmittance (surface resistances Rsi 0.13, Rse 0.04 m2K/W)."),
    ("ral-4008", "RAL 840-HR classic colour collection: RAL 4008 Signalviolett."),
    ("neufert", "Neufert, Bauentwurfslehre, 42nd edition 2019: room sizes of dwellings, door 0.9 x 2.1 m, private pools, verandas."),
    ("heat-pump-catalogue", "Manufacturer catalogues of air-to-water heat pumps for single-family houses (8 to 10 kW heating capacity, 3 kW electrical input at A-7/W35), pool circulation pumps 0.75 kW; catalogue-typical values."),
]


def materials_json():
    out = []
    for mid, en, de, eps, a, rho, lam, cp, e, f in MATERIALS:
        mjs = dict(id=mid, title=T(en, de), emissivity=eps, solarAbsorptivity=a, densityKgM3=rho, conductivityWmK=lam, specificHeatJKgK=cp)
        if e:
            mjs["elasticModulusPa"] = e
        if f:
            mjs["strengthPa"] = f
        mjs["source"] = "literature" if mid in ("concrete", "violet-steel", "triple-glazing") else "authored-estimate"
        if mid == "concrete":
            mjs["reference"] = "en-1992-1-1"
        if mid == "violet-steel":
            mjs["reference"] = "en-10210-2"
        if mid == "triple-glazing":
            mjs["reference"] = "en-iso-10077-1"
        out.append(mjs)
    return out


PIPE_KG_M = {PIPE_BIG_D: 39.0, PIPE_SMALL_D: 10.3}


def loft_length(s):
    return sum(math.dist(s["pts"][i], s["pts"][i + 1]) for i in range(len(s["pts"]) - 1))


def sol_mass(s):
    if s["kind"] == "loft":
        return loft_length(s) * PIPE_KG_M[round(s["r"] * 2, 4)]
    return sol_volume(s) * DENSITY[s["mat"]]


def mass_bone(s):
    if s["member"]:
        return s["member"]
    return s["bone"]


def bone_frames(m):
    g, mid, top = BX["ground"], BX["middle"], BX["top"]
    f = {}
    f["site"] = ((0, 0, 0), (1, 0, 0), PLOT_X[1])
    f["house"] = ((0, 0, 0), (1, 0, 0), 7.0)
    f["pool-water"] = ((0, 0, 0), (1, 0, 0), POOL_X[1])
    cz = PIVOT[1] + SUPPORT["ground"][1]
    f["valley-cantilever"] = ((PIVOT[0], g.ffl - FLOOR_FINISH_T - SLAB_T / 2, cz), (0, 0, -1), cz - g.w(0, g.t[0])[1])
    o = mid.w(SUPPORT["middle"][1], 0)
    f["east-cantilever"] = ((o[0], mid.ffl - FLOOR_FINISH_T - SLAB_T / 2, o[1]), (mid.c, 0, mid.sn), mid.s[1] - SUPPORT["middle"][1])
    o = top.w(SUPPORT["top"][1], 0)
    f["west-cantilever"] = ((o[0], top.ffl - FLOOR_FINISH_T - SLAB_T / 2, o[1]), (-top.c, 0, -top.sn), SUPPORT["top"][1] - top.s[0])
    F, Tp = PIPES["foot"], PIPES["tip"]
    ln = math.dist(F, Tp)
    f["violet-column"] = (F, tuple((Tp[k] - F[k]) / ln for k in range(3)), ln)
    f["slider"] = ((SLIDER["origin"][0], SLIDER["origin"][1], 0), (1, 0, 0), SLIDER["q"][1] - SLIDER["q"][0])
    return f


BONE_TITLES = {
    "site": T("Plot with terrain, pool and veranda (fixed root)", "Grundstück mit Gelände, Pool und Veranda (feste Wurzel)"),
    "house": T("House: cellar, the three boxes over their supports and the stair", "Haus: Keller, die drei Boxen über ihren Auflagern und die Treppe"),
    "valley-cantilever": T("Ground-floor box cantilevering 3 m over the veranda (post-tensioned slab)", "Erdgeschossbox, 3 m über die Veranda auskragend (vorgespannte Platte)"),
    "east-cantilever": T("Middle box cantilevering east as a storey-high bridge wall", "Mittlere Box, als geschosshohe Brückenwand nach Osten auskragend"),
    "west-cantilever": T("Top box cantilevering west, propped by the violet pipe", "Obere Box, nach Westen auskragend, vom violetten Rohr gestützt"),
    "violet-column": T("Violet pipe column CHS 168.3 x 10 under the top box", "Violette Rohrstütze CHS 168,3 x 10 unter der oberen Box"),
    "slider": T("Sliding glass panel of the hobby room", "Glasschiebeflügel des Hobbyraums"),
    "pool-water": T("Pool water", "Poolwasser"),
}
SECTIONS = {
    "house": (9.0, 12.0, 1.6, "concrete", T("Core walls of the boxes over the cellar, 200 mm concrete (effective)", "Kernwände der Boxen über dem Keller, 200 mm Beton (wirksam)")),
    "valley-cantilever": (14.0 * 0.25, 14.0 * 0.25 ** 3 / 12, 0.125, "concrete", T("Post-tensioned slab 250 mm, 14 m wide", "Vorgespannte Platte 250 mm, 14 m breit")),
    "east-cantilever": (2 * 0.2 * 3.35 + 2 * 6.1 * 0.25, 0.5 * 2 * 0.2 * 3.35 ** 3 / 12, 1.675, "concrete", T("Two bridge walls 200 x 3350 mm with window openings (half the gross stiffness) and two slabs", "Zwei Brückenwände 200 x 3350 mm mit Fensteröffnungen (halbe Bruttosteifigkeit) und zwei Platten")),
    "west-cantilever": (2 * 0.2 * 3.35 + 2 * 5.6 * 0.25, 0.5 * 2 * 0.2 * 3.35 ** 3 / 12, 1.675, "concrete", T("Two bridge walls 200 x 3350 mm with window openings (half the gross stiffness) and two slabs", "Zwei Brückenwände 200 x 3350 mm mit Fensteröffnungen (halbe Bruttosteifigkeit) und zwei Platten")),
    "violet-column": (49.7e-4, 1297e-8, 0.08415, "violet-steel", T("CHS 168.3 x 10, S355", "CHS 168,3 x 10, S355")),
}


def rig_json(m, masses):
    frames = bone_frames(m)
    bones = []
    for bid in ["site", "house", "valley-cantilever", "east-cantilever", "west-cantilever", "violet-column", "slider", "pool-water"]:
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
            b["mass"] = dict(kg=round(kg, 1), comX=r4(along), comY=r4(rel[1] - along * d[1]), distribution="uniform" if bid.endswith("cantilever") or bid == "violet-column" else "point", source="authored-estimate", reference="en-1991-1-1")
        if bid in SECTIONS:
            a, i, e, mat, title = SECTIONS[bid]
            b["section"] = dict(areaM2=round(a, 5), secondMomentM4=float("%.5g" % i), extremeFibreM=e, material=mat, title=title)
        bones.append(b)
    return dict(kind="structural", root="site", bones=bones), frames


REGIONS = [
    ("roof", "Flat roofs and roof terraces", "Flachdächer und Dachterrassen", "surface", "conditioned", "gravel", "horizontal-plate-up", 1.0, 8.0,
     [("roof-slab", "Concrete slab 250 mm", "Betonplatte 250 mm", "masonry", "concrete", 0.25, 0.11), ("roof-insulation", "Roof insulation 200 mm (100 mm vacuum panels under the terraces)", "Dachdämmung 200 mm (100 mm Vakuumpaneele unter den Terrassen)", "insulation", "insulation", 0.20, 5.7), ("roof-finish", "Gravel or pavers", "Kies oder Platten", "shell", "gravel", 0.05, 0.07)]),
    ("wall-south", "Rendered walls facing the valley (south)", "Verputzte Wände zur Talseite (Süd)", "wall", "conditioned", "render", "vertical-plate", 0.5, 3.0, "wall"),
    ("wall-north", "Rendered walls facing the hill (north)", "Verputzte Wände zur Bergseite (Nord)", "wall", "conditioned", "render", "vertical-plate", 0.5, 3.0, "wall"),
    ("wall-east", "Rendered walls facing east", "Verputzte Wände nach Osten", "wall", "conditioned", "render", "vertical-plate", 0.5, 3.0, "wall"),
    ("wall-west", "Rendered walls facing west", "Verputzte Wände nach Westen", "wall", "conditioned", "render", "vertical-plate", 0.5, 3.0, "wall"),
    ("glazing", "Windows and glazed fronts: triple glazing Ug 0.6 in thermally broken frames, Uw 0.8 W/m2K", "Fenster und Glasfronten: Dreifachverglasung Ug 0,6 in thermisch getrennten Rahmen, Uw 0,8 W/m2K", "glazing", "conditioned", "triple-glazing", "vertical-plate", 0.5, 2.4,
     [("triple-unit", "Triple glazing unit 48 mm", "Dreifach-Isolierglas 48 mm", "glass", "triple-glazing", 0.048, 1.5)]),
    ("soffit", "Exposed undersides of the cantilevers with their downlights", "Freie Untersichten der Auskragungen mit ihren Einbauleuchten", "surface", "conditioned", "render", "horizontal-plate-down", 0.0, 5.0,
     [("soffit-slab", "Concrete slab 250 mm", "Betonplatte 250 mm", "masonry", "concrete", 0.25, 0.11), ("soffit-insulation", "Soffit insulation 180 mm", "Untersichtdämmung 180 mm", "insulation", "insulation", 0.18, 5.1), ("soffit-render", "Render 20 mm", "Putz 20 mm", "shell", "render", 0.02, 0.02)]),
    ("terrain", "Lawn and soil of the plot", "Rasen und Boden des Grundstücks", "surface", "passive", "lawn", "horizontal-plate-up", 1.0, 30.0, []),
    ("hardscape", "Paving, pool shell and retaining walls", "Beläge, Poolbecken und Stützmauern", "surface", "passive", "paving", "horizontal-plate-up", 1.0, 10.0, []),
    ("pool-water", "Pool water with its circulation pump", "Poolwasser mit seiner Umwälzpumpe", "water", "passive", "water", "horizontal-plate-up", 1.0, 4.0, []),
    ("veranda", "Larch veranda", "Lärchenveranda", "surface", "passive", "larch", "horizontal-plate-up", 0.6, 6.0, []),
    ("pipes", "Violet steel pipes", "Violette Stahlrohre", "surface", "passive", "violet-steel", "cylinder", 0.8, 0.17, []),
    ("railing-glass", "Glass plates of the balcony railings", "Glasscheiben der Balkongeländer", "glazing", "passive", "glass", "vertical-plate", 0.8, 0.85, []),
    ("heat-pump", "Air-to-water heat pump, outdoor unit", "Luft-Wasser-Wärmepumpe, Ausseneinheit", "surface", "passive", "steel-grey", "vertical-plate", 0.5, 1.0, []),
]
WALL_LAYERS = [("concrete", "Concrete wall 200 mm", "Betonwand 200 mm", "masonry", "concrete", 0.20, 0.09), ("insulation", "Mineral wool 180 mm", "Mineralwolle 180 mm", "insulation", "insulation", 0.18, 5.14), ("render", "Mineral render 20 mm", "Mineralputz 20 mm", "shell", "render", 0.02, 0.02)]
RATED = {"heat-pump": 3000, "pool-water": 750, "soffit": 400}
AREAS = {"roof": 224.0, "wall-south": 150.0, "wall-north": 196.0, "wall-east": 64.5, "wall-west": 64.0, "glazing": 146.0, "soffit": 131.5, "terrain": 2809.6, "hardscape": 676.3,
         "pool-water": 40.0, "veranda": 177.9, "pipes": 18.8, "railing-glass": 93.5, "heat-pump": 4.6}


def regions_json(hidden):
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
        if rid in hidden:
            r["hidden"] = hidden[rid]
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
    50: [("concrete", "Reinforced concrete", "Stahlbeton", "lines", 45, 1.0, 0.1), ("insulation", "Insulation", "Dämmung", "cross", 45, 1.2, 0.1), ("soil", "Soil", "Erdreich", "lines", -45, 1.6, 0.1), ("larch", "Timber", "Holz", "lines", 0, 0.8, 0.1)],
    100: [("concrete", "Reinforced concrete", "Stahlbeton", "lines", 45, 0.8, 0.1), ("insulation", "Insulation", "Dämmung", "cross", 45, 1.0, 0.1), ("soil", "Soil", "Erdreich", "lines", -45, 1.4, 0.1)],
    200: [("soil", "Soil", "Erdreich", "lines", -45, 1.2, 0.1)],
    500: [],
}
SECTION_A_ANG = BOXES["middle"]["ang"]
SECTION_A_T = (BOXES["middle"]["t"][0] + BOXES["middle"]["t"][1]) / 2
SECTION_A_D = round(-math.sin(math.radians(SECTION_A_ANG)) * PIVOT[0] + math.cos(math.radians(SECTION_A_ANG)) * PIVOT[1] + SECTION_A_T, 4)
SECTION_B_X = 0.3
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
        self.view, self.ang, self.segs, self.grid, self.fills, self.hatched, self.boxes = view, ang, [], {}, [], [], []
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
            rings = []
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
        for bb, rings, z in self.hatched:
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


def split_two(s):
    words = s.split(" ")
    if len(words) < 2:
        return None
    k = min(range(1, len(words)), key=lambda i: max(len(" ".join(words[:i])), len(" ".join(words[i:]))))
    return " ".join(words[:k]), " ".join(words[k:])


def room_labels(m, name, prefix, scene):
    """🏷️ The rooms of a floor plan as two texts each, the bilingual name above and the smaller area below, at the free place nearest the middle of the room; a room too small for its name carries its number, and the legend of the drawing names the numbered rooms."""
    L, bx = m.L, BX[name]
    mm = L / 1000.0
    pad, step = 0.5 * mm, max(0.1, 0.9 * mm)
    out, legend = [], []
    for k, (en, de, s0, s1, t0, t1, sub) in enumerate(ROOMS[name]):
        area = figure((s1 - s0) * (t1 - t0) - sub, "%.1f m²")
        variants = [[(en, de, size), area + (size - 0.4,)] for size in ((1.8, 1.4) if L in (50, 100) else (1.4,))] + [[(str(k + 1), str(k + 1), 1.4)]]
        pref = (s0 + (s1 - s0) * (0.22 if sub else 0.5), (t0 + t1) / 2)
        cands = sorted(((s0 + i * step, t0 + j * step) for i in range(int((s1 - s0) / step) + 1) for j in range(int((t1 - t0) / step) + 1)), key=lambda c: (c[0] - pref[0]) ** 2 + (c[1] - pref[1]) ** 2)
        done = False
        for lines in variants:
            for s, t in cands:
                c = bx.w(s, t)
                shapes, box = text_block("%sroom-%d" % (prefix, k), lines, c[0], c[1], L)
                corners = [bx.local(x, y) for x, y in ((box[0], box[1]), (box[2], box[1]), (box[2], box[3]), (box[0], box[3]))]
                if all(s0 + pad <= ls <= s1 - pad and t0 + pad <= lt <= t1 - pad for ls, lt in corners) and scene.free(box, pad):
                    out += shapes
                    scene.reserve(box)
                    done = True
                    break
            if done:
                if len(lines) == 1:
                    legend.append(("%d  %s  %s" % (k + 1, en, area[0]), "%d  %s  %s" % (k + 1, de, area[1]), 1.4))
                break
    return out, legend


def plan_level(m, name, prefix, scene):
    """🎚️ The finished floor level of a storey, written once in its first room."""
    L, bx = m.L, BX[name]
    en, de, s0, s1, t0, t1, sub = ROOMS[name][0]
    pad = 0.5 * L / 1000.0
    inside = lambda box: all(s0 + pad <= ls <= s1 - pad and t0 + pad <= lt <= t1 - pad for ls, lt in (bx.local(x, y) for x, y in ((box[0], box[1]), (box[2], box[1]), (box[2], box[3]), (box[0], box[3]))))
    lv = level_figure(bx.ffl - BX["ground"].ffl)
    shapes = place(scene, prefix + "level", [lv + (1.4,)], bx.w(s0 + (s1 - s0) * (0.22 if sub else 0.5), t0 + 0.3 * (t1 - t0)), L, 3.0, keep=inside)
    for sh in shapes:
        sh["weight"] = "bold"
    return shapes


def plan_legend(m, name, prefix, scene, legend):
    """📋️ The legend of the numbered rooms, set beside the storey box where the drawing is free."""
    if not legend:
        return []
    foot = BX[name].foot(0)
    x0, z0, x1, z1 = min(p[0] for p in foot) - 0.5, min(p[1] for p in foot) - 0.5, max(p[0] for p in foot) + 0.5, max(p[1] for p in foot) + 0.5
    outside = lambda box: box[2] < x0 or box[0] > x1 or box[3] < z0 or box[1] > z1
    return place(scene, prefix + "legend", legend, (x1 + 2.5, (z0 + z1) / 2), m.L, max(12.0, 0.07 * m.L), anchor="start", keep=outside)


def dimension_chains(m, name, prefix, scene):
    """📐️ The dimension chains of a floor plan in metres: per direction the side and the distance from the wall are chosen as near the wall as every figure stays free of lines; the figures are text that runs along its chain."""
    L, bx = m.L, BX[name]
    mm = L / 1000.0
    size = 1.4
    h, pad, tick = size * mm, 0.4 * mm, 0.7 * mm
    gap = h + 2.4 * mm
    ops = side_openings(bx)
    out = []
    for pi, pair in enumerate((("S", "N"), ("E", "W"))):
        best = None
        for side in pair:
            o, d, n, length = bx.side(side)
            ang = turn(bx.ang + (0 if side in "SN" else 90))
            up = (-math.sin(math.radians(ang)), math.cos(math.radians(ang)))
            pt = lambda q, off, o=o, d=d, n=n: bx.w(o[0] + q * d[0] - off * n[0], o[1] + q * d[1] - off * n[1])
            stops = sorted(set([0.0, length] + [v for op in ops[side] for v in (op["q0"], op["q1"])]))
            chains = ([stops] if L in (50, 100) and len(stops) > 2 else []) + [[0.0, length]]
            for j in range(10):
                off = 5 * mm + j * 2 * mm
                figures, bad, cross = [], 0, 0
                for ci, chain in enumerate(chains):
                    oc = off + ci * gap
                    cross += scene.crossings(pt(chain[0], oc), pt(chain[-1], oc))
                    for i, (a, b) in enumerate(zip(chain[:-1], chain[1:])):
                        en, de = figure(b - a)
                        w = len(en) * TEXT_ASPECT * h
                        if w + 2 * pad > b - a:
                            continue
                        room = (b - a - w - 2 * pad) / 2
                        spots = [pt((a + b) / 2 + f * room, oc) for f in (0.0, -0.5, 0.5, -1.0, 1.0)]
                        spots = [(c[0] + up[0] * (h / 2 + 0.6 * mm), c[1] + up[1] * (h / 2 + 0.6 * mm)) for c in spots]
                        c = next((c for c in spots if scene.free((c[0] - w / 2, c[1] - h / 2, c[0] + w / 2, c[1] + h / 2), pad, ang)), None)
                        if c:
                            figures.append((ci, i, en, de, c, (c[0] - w / 2, c[1] - h / 2, c[0] + w / 2, c[1] + h / 2)))
                        else:
                            bad += 1
                cost = 1000 * bad + 0.2 * cross + 4 * j
                if best is None or cost < best[0]:
                    best = (cost, side, off, chains, figures, pt, ang)
        cost, side, off, chains, figures, pt, ang = best
        base = "%sdim-%d" % (prefix, pi)
        if not any(f[0] == len(chains) - 1 for f in figures):
            out += clear_chain(m, name, base, scene, pi == 0)
            continue
        strokes = []
        for ci, chain in enumerate(chains):
            oc = off + ci * gap
            strokes.append(stroke("%s-%d-line" % (base, ci), [pt(chain[0] - tick, oc), pt(chain[-1] + tick, oc)], z=235, tone=0.0))
            for i, q in enumerate(chain):
                strokes.append(stroke("%s-%d-tick-%d" % (base, ci, i), [pt(q - tick, oc - tick), pt(q + tick, oc + tick)], z=235, tone=0.0))
        for i, q in enumerate(chains[0]):
            ends = q in (chains[-1][0], chains[-1][-1])
            strokes.append(stroke("%s-witness-%d" % (base, i), [pt(q, 1.5 * mm), pt(q, off + ((len(chains) - 1) * gap if ends else 0.0) + 1.0 * mm)], role="texture" if L in (50, 100) else "detail", z=234, tone=0.3))
        for st in strokes:
            scene.shape(st)
        out += strokes
        for ci, i, en, de, c, box in figures:
            x, y = baseline(c, h, ang)
            out.append(text_shape("%s-%d-figure-%d" % (base, ci, i), x, y, en, de, size, rot=ang))
            scene.reserve(box, ang)
    return out


def clear_chain(m, name, base, scene, along):
    """📏️ The clear dimension of the first room of a storey, drawn inside the room: the chain of a direction whose outside is cut ground on every side."""
    L, bx = m.L, BX[name]
    mm = L / 1000.0
    size = 1.4
    h, pad, tick = size * mm, 0.4 * mm, 0.7 * mm
    en, de, s0, s1, t0, t1, sub = ROOMS[name][0]
    ang = turn(bx.ang + (0 if along else 90))
    d = (math.cos(math.radians(ang)), math.sin(math.radians(ang)))
    up = (-d[1], d[0])
    label = figure((s1 - s0) if along else (t1 - t0))
    w = len(label[0]) * TEXT_ASPECT * h
    best = None
    for j in range(60):
        o = 5 * mm + j * 2 * mm
        a, b = (bx.w(s0, t0 + o), bx.w(s1, t0 + o)) if along else (bx.w(s0 + o, t0), bx.w(s0 + o, t1))
        if (b[0] - a[0]) * d[0] + (b[1] - a[1]) * d[1] < 0:
            a, b = b, a
        c = ((a[0] + b[0]) / 2 + up[0] * (h / 2 + 0.6 * mm), (a[1] + b[1]) / 2 + up[1] * (h / 2 + 0.6 * mm))
        box = (c[0] - w / 2, c[1] - h / 2, c[0] + w / 2, c[1] + h / 2)
        inner = ((a[0] + d[0] * 2 * tick, a[1] + d[1] * 2 * tick), (b[0] - d[0] * 2 * tick, b[1] - d[1] * 2 * tick))
        if scene.free(box, pad, ang):
            cost = scene.crossings(*inner) + 0.05 * j
            if best is None or cost < best[0]:
                best = (cost, a, b, c, box)
    if best is None:
        return []
    cost, a, b, c, box = best
    strokes = [stroke(base + "-clear-line", [a, b], z=235, tone=0.0)]
    strokes += [stroke("%s-clear-tick-%d" % (base, i), [(q[0] - tick * (d[0] + up[0]), q[1] - tick * (d[1] + up[1])), (q[0] + tick * (d[0] + up[0]), q[1] + tick * (d[1] + up[1]))], z=235, tone=0.0) for i, q in enumerate((a, b))]
    for st in strokes:
        scene.shape(st)
    scene.reserve(box, ang)
    x, y = baseline(c, h, ang)
    return strokes + [text_shape(base + "-clear-figure", x, y, label[0], label[1], size, rot=ang)]


def height_chain(m, view, scene, markers, reverse=False):
    """🪜️ The heights of a section or an elevation beside the figure: a chain of the storey heights and one of the overall height with figures that run up the chain, and the level of every stop as text on its own level line; ±0.00 is the finished ground floor."""
    L = m.L
    mm = L / 1000.0
    size = 1.4
    h, pad, tick = size * mm, 0.4 * mm, 0.7 * mm
    gap = h + 2.4 * mm
    zero = BX["ground"].ffl
    stops = [BX[n].ffl for n in ORDER] + [BX["top"].top + PARAPET_H + CAP_T]
    edge = max(max(s[0], s[2]) for s in scene.segs if s[4] < 1e8)
    if markers:
        for y in stops[:-1]:
            scene.reserve((edge, y + 1.0 - 3.5 * mm, edge + 32 * mm, y + 1.0 + 2.0 * mm))
    texts = None
    for k in range(40):
        u = edge + (4 + k) * mm + gap + h
        texts, ok = [], True
        for ci, chain in enumerate((stops, [stops[0], stops[-1]])):
            x = u - ci * gap
            for i, (a, b) in enumerate(zip(chain[:-1], chain[1:])):
                en, de = figure(b - a)
                w = len(en) * TEXT_ASPECT * h
                room = max(0.0, (b - a - w - 2 * pad) / 2)
                spots = [(x - h / 2 - 0.6 * mm, (a + b) / 2 + f * room) for f in (0.0, -0.5, 0.5, -1.0, 1.0)]
                c = next((c for c in spots if scene.free((c[0] - w / 2, c[1] - h / 2, c[0] + w / 2, c[1] + h / 2), pad, 90.0)), None)
                ok = ok and c is not None
                if c:
                    texts.append(("height-%d-figure-%d" % (ci, i), en, de, c, (c[0] - w / 2, c[1] - h / 2, c[0] + w / 2, c[1] + h / 2), 90.0, "middle"))
        for i, y in enumerate(stops):
            en, de = level_figure(y - zero)
            w = len(en) * TEXT_ASPECT * h
            c = (u + 1.2 * mm + w / 2, y + 0.6 * mm + h / 2)
            ok = ok and scene.free((c[0] - w / 2, c[1] - h / 2, c[0] + w / 2, c[1] + h / 2), pad)
            texts.append(("height-level-%d" % i, en, de, c, (c[0] - w / 2, c[1] - h / 2, c[0] + w / 2, c[1] + h / 2), 0.0, "middle"))
        if ok:
            break
    out = []
    for ci, chain in enumerate((stops, [stops[0], stops[-1]])):
        x = u - ci * gap
        out.append(stroke("height-%d-line" % ci, [(x, chain[0] - tick), (x, chain[-1] + tick)], z=235, tone=0.0, bone="site"))
        for i, y in enumerate(chain):
            out.append(stroke("height-%d-tick-%d" % (ci, i), [(x - tick, y - tick), (x + tick, y + tick)], z=235, tone=0.0, bone="site"))
    for i, y in enumerate(stops):
        out.append(stroke("height-level-line-%d" % i, [(u - 1.0 * mm, y), (u + 1.2 * mm + 5 * TEXT_ASPECT * h, y)], role="texture" if L in (50, 100) else "detail", z=234, tone=0.3, bone="site"))
    for st in out:
        scene.shape(st)
    for tid, en, de, c, box, ang, anchor in texts:
        x, y = baseline(c, h, -ang if reverse else ang)
        out.append(text_shape(tid, x, y, en, de, size, rot=ang))
        scene.reserve(box, ang)
    return out


def outdoor_labels(m, scene, site):
    """🌳️ The lettering of a roof plan or a site plan: the house name on a site plan, the roofs and outdoor places with their levels on a roof plan."""
    L = m.L
    zero = BX["ground"].ffl
    lv = lambda y: level_figure(y - zero)
    name = 1.8 if L in (50, 100) else 1.4
    if site:
        items = [("house-name", ("Stacked Box House", "Haus aus gestapelten Boxen"), None, (PLOT_X[0] + 9.0, PLOT_Z[1] - 2.0), 14.0),
                 ("roof", None, BX["top"].top + PARAPET_H + CAP_T, BX["top"].w(-2.0, 0.0), 4.0),
                 ("terrace", None, TERRACE_Y, (8.6, -6.0), 5.0), ("entrance", None, 0.0, (14.5, (PATH_Z[0] + PATH_Z[1]) / 2), 5.0)]
    else:
        items = [("roof", ("Flat roof", "Flachdach"), BX["top"].top + PARAPET_H + CAP_T, BX["top"].w(-2.0, 0.0), 4.0),
                 ("terrace-east", ("Roof terrace", "Dachterrasse"), BX["top"].ffl, BX["middle"].w(9.8, -0.2), 3.0),
                 ("terrace-valley", ("Roof terrace", "Dachterrasse"), BX["middle"].ffl, BX["ground"].w(-5.6, -4.4), 3.0),
                 ("veranda", ("Veranda", "Veranda"), DECK_TOP, (-4.6, -5.2), 2.5), ("pool", ("Pool", "Pool"), TERRACE_Y - POOL_FREEBOARD, ((POOL_X[0] + POOL_X[1]) / 2 - 1.0, (POOL_Z[0] + POOL_Z[1]) / 2), 2.0),
                 ("terrace", ("Terrace", "Terrasse"), TERRACE_Y, (8.6, -6.0), 5.0), ("entrance", ("Entrance", "Eingang"), 0.0, (14.5, (PATH_Z[0] + PATH_Z[1]) / 2), 5.0)]
    feet = [BX[n].foot(0) for n in ORDER]
    open_air = lambda box: not any(scene.inside(p, [f]) for f in feet for p in ((box[0], box[1]), (box[2], box[1]), (box[2], box[3]), (box[0], box[3]), ((box[0] + box[2]) / 2, (box[1] + box[3]) / 2)))
    out = []
    for tid, title, y, pref, reach in items:
        lines = ([title + (name,)] if title else []) + ([lv(y) + (max(1.4, name - 0.4),)] if y is not None else [])
        out += place(scene, "label-" + tid, lines, pref, L, reach, keep=None if tid in ("roof", "terrace-east", "terrace-valley", "house-name") else open_air)
    return out


def north_mark(prefix, scene, L):
    """🧭️ The north arrow with its letter, set at the free place nearest the north-east corner of the plot."""
    mm = L / 1000.0
    size = 2.5 if L != 500 else 1.8
    h, pad = size * mm, 0.5 * mm
    shaft = max(2.4, 6 * mm)
    cands = sorted(((PLOT_X[0] + 1.5 + 0.25 * i, PLOT_Z[0] + 2.0 + 0.25 * j) for i in range(4 * int(PLOT_X[1] - PLOT_X[0]) - 11) for j in range(4 * int(PLOT_Z[1] - PLOT_Z[0] - shaft) - 11 + (28 if L == 500 else 0))), key=lambda c: (c[0] - PLOT_X[1]) ** 2 + (c[1] - PLOT_Z[1]) ** 2)
    letter = lambda x, z: (x - 0.4 * h, z - 0.5 * mm - h, x + 0.4 * h, z - 0.5 * mm)
    spot = next(((x, z) for x, z in cands if scene.free((x - 0.5, z - 0.5 * mm - h, x + 0.5, z + shaft), pad)), None) or next(((x, z) for x, z in cands if scene.free(letter(x, z), pad)), cands[0])
    x, z = spot
    box = letter(x, z)
    scene.reserve(box)
    scene.reserve((x - 0.5, z, x + 0.5, z + shaft))
    return [stroke(prefix + "north-arrow", [(x, z), (x, z + shaft), (x - 0.45, z + shaft - 0.9), (x + 0.45, z + shaft - 0.9), (x, z + shaft)], z=220, tone=0.0, bone="site"),
            text_shape(prefix + "north-letter", x, box[1] + 0.14 * h, "N", "N", size, bold=True)]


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


def plan_annotations(m, name, prefix, scene):
    """🧭️ The drawing-only marks of a floor plan: door swings, the stair arrow, the outline of the box above, the north arrow, the room names and the dimension chains; the depiction draws the section markers."""
    out = []
    bx = BX[name]
    for k, (axis, c, a, b, doors) in enumerate(PARTITIONS[name]):
        for j, (d0, d1) in enumerate(doors):
            w = d1 - d0
            if axis == "s":
                hinge, tip, closed_end = bx.w(d0, c), bx.w(d0, c + w), bx.w(d1, c)
            else:
                hinge, tip, closed_end = bx.w(c, d0), bx.w(c + w, d0), bx.w(c, d1)
            out.append(stroke("%sdoor-%d-%d-leaf" % (prefix, k, j), [hinge, tip], z=210))
            a0 = math.atan2(closed_end[1] - hinge[1], closed_end[0] - hinge[0])
            a1 = math.atan2(tip[1] - hinge[1], tip[0] - hinge[0])
            da = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
            arc = [(hinge[0] + w * math.cos(a0 + da * i / 8), hinge[1] + w * math.sin(a0 + da * i / 8)) for i in range(9)]
            out.append(stroke("%sdoor-%d-%d-swing" % (prefix, k, j), arc, role="texture" if m.L == 50 else "detail", z=210))
    if name != "top":
        x0 = PIVOT[0] + STAIR_START
        xl = x0 + 8 * STAIR_GOING
        za = PIVOT[1] + STAIR_CORE[2] + FLIGHT_W / 2
        zb = PIVOT[1] + STAIR_CORE[3] - FLIGHT_W / 2
        out.append(stroke(prefix + "stair-arrow", [(x0, za), (xl + 0.5, za), (xl + 0.5, zb), (x0 + 0.3, zb)], z=211))
        out.append(stroke(prefix + "stair-arrow-head", [(x0 + 0.6, zb + 0.15), (x0 + 0.3, zb), (x0 + 0.6, zb - 0.15)], z=211))
        up = BX[ORDER[ORDER.index(name) + 1]]
        out.append(stroke(prefix + "outline-above", up.foot(0), z=205, closed=True, tone=0.45))
    for st in out:
        scene.shape(st)
    labels, legend = room_labels(m, name, prefix, scene)
    out += labels + plan_level(m, name, prefix, scene)
    out += dimension_chains(m, name, prefix, scene)
    out += north_mark(prefix, scene, m.L)
    out += plan_legend(m, name, prefix, scene, legend)
    return out


def contours(prefix, step):
    """⛰️ Contour lines of the natural slope outside the levelled terrace and the house."""
    out = []
    daylight = Z_ENTRANCE + TERRACE_Y / SLOPE
    y = math.ceil(ground_y(PLOT_Z[0]) / step) * step
    k = 0
    while y <= ground_y(PLOT_Z[1]) + 1e-9:
        z = Z_ENTRANCE + y / SLOPE
        segs = [(PLOT_X[0], PLOT_X[1])]
        if daylight < z < TERRACE_Z_HOUSE + RETAIN_T:
            segs = [(PLOT_X[0], TERRACE_X[0] - RETAIN_T), (TERRACE_X[1] + RETAIN_T, PLOT_X[1])]
        elif TERRACE_Z_HOUSE + RETAIN_T <= z < Z_ENTRANCE:
            segs = [(PLOT_X[0], -7.0), (7.0, PLOT_X[1])]
        elif PATH_Z[0] <= z <= PATH_Z[1]:
            segs = [(PLOT_X[0], PATH_X[0])]
        for i, (a, b) in enumerate(segs):
            out.append(stroke("%scontour-%d-%d" % (prefix, k, i), [(a, z), (b, z)], bone="site", z=150, tone=0.4))
        y += step
        k += 1
    return out


def level_marks(m, view, scene, cutplane, ang=0.0):
    """📏️ The finished levels of a section as text over a mark that stands on the level it names: inside the cut storey where it touches no line, smaller where the storey is crowded, otherwise beside the house on a level line of its own; ±0.00 is the finished ground floor."""
    L = m.L
    mm = L / 1000.0
    t, pad = 1.4 * mm, 0.4 * mm
    zero = BX["ground"].ffl
    ui = 0 if view == "elevation" else 1
    out = []
    for name, y, bx in [(n, BX[n].ffl, BX[n]) for n in ORDER] + [("roof", BX["top"].top + PARAPET_H + CAP_T, BX["top"])]:
        foot = [turned(q, ang) for q in bx.foot(WALL_T + 0.1)]
        spans = crossings(foot, 1 - ui, cutplane) or [(min(p[ui] for p in foot), max(p[ui] for p in foot))]
        en, de = level_figure(y - zero)
        base = y + t + 0.6 * mm
        spot = None
        for size in ((1.8, 1.4) if L != 200 else (1.4,)):
            h = size * mm
            w = len(en) * TEXT_ASPECT * h
            box = lambda u: (u - w / 2, y + 0.9 * mm, u + w / 2, base + 0.8 * h)
            inner = [lo + w / 2 + pad + 0.1 * k for lo, hi in spans for k in range(int(max(0.0, hi - lo - w - 2 * pad) / 0.1) + 1)]
            spot = next(((u, False) for u in inner if scene.free(box(u), pad)), None)
            if spot:
                break
        if spot is None:
            lo, hi = min(turned(p, ang)[ui] for p in bx.foot(0)), max(turned(p, ang)[ui] for p in bx.foot(0))
            outer = [v for k in range(4, 60) for v in (lo - 0.1 * k - w / 2, hi + 0.1 * k + w / 2)]
            spot = next(((u, True) for u in outer if scene.free((u - w / 2 - 0.3, y - 0.3 * mm, u + w / 2 + 0.3, base + 0.8 * h), pad)), None)
        if spot is None:
            continue
        u, lined = spot
        marks = [stroke("level-%s" % name, [(u, y), (u - t / 2, y + 0.8 * t), (u + t / 2, y + 0.8 * t)], z=230, tone=0.0, closed=True)]
        if lined:
            marks.append(stroke("level-%s-line" % name, [(u - w / 2 - 0.3, y), (u + w / 2 + 0.3, y)], z=230, tone=0.0))
        for mark in marks:
            scene.shape(mark)
        scene.reserve((u - w / 2, base - 0.2 * h, u + w / 2, base + 0.8 * h))
        out += marks + [text_shape("level-%s-figure" % name, u, base, en, de, size)]
    return out


def drawings_json(m, hatches):
    L = m.L
    out = []

    def drawing(did, kind, en, de, viewpoint, facing, geometry, section=None, storey=None):
        d = dict(id=did, kind=kind, title=T(en, de), viewpoint=viewpoint, facing=facing)
        if section:
            d["section"] = section
        if storey:
            d["storey"] = storey
        d["geometry"] = geometry
        out.append(d)

    def site_plan():
        geo = plan_shapes(m, deck=L == 50) + contours("", 0.5)
        scene = Scene(geo, "plan")
        if L <= MARKER_MAX_L:
            scene.seg(*section_a_line())
            scene.seg((SECTION_B_X, PLOT_Z[0] - 5), (SECTION_B_X, PLOT_Z[1] + 5))
        geo += outdoor_labels(m, scene, L == 500) + north_mark("", scene, L)
        return geo + (deck_joints(geo, scene.boxes, L) if L == 50 else [])

    def section(view, plane, ang=0.0):
        geo = view_shapes(m, view, False, plane, hatches, True, ang=ang)
        scene = Scene(geo, view, ang)
        x0, x1 = min(min(g[0], g[2]) for g in scene.segs) - 0.032 * L, max(max(g[0], g[2]) for g in scene.segs) + 0.032 * L
        for name in ORDER if L != 500 else []:
            scene.seg((x0, BX[name].ffl + 1.0), (x1, BX[name].ffl + 1.0))
        return geo + level_marks(m, view, scene, plane, ang) + height_chain(m, view, scene, L != 500)

    def elevation(view, reverse):
        geo = view_shapes(m, view, reverse)
        return geo + height_chain(m, view, Scene(geo, view), False, reverse)

    for name in ORDER:
        cut = BX[name].ffl + 1.0
        pre = ""
        geo = plan_shapes(m, cut, hatches, name, pre, deck=True)
        scene = Scene(geo, "plan")
        if L <= MARKER_MAX_L:
            scene.seg(*section_a_line())
            scene.seg((SECTION_B_X, PLOT_Z[0] - 5), (SECTION_B_X, PLOT_Z[1] + 5))
        geo += plan_annotations(m, name, pre, scene)
        if L == 50:
            geo += deck_joints(geo, scene.boxes, L)
        drawing("%s-plan" % STOREY_ID[name], "floor-plan", "%s plan" % STOREY_TITLE[name]["en"], "Grundriss %s" % STOREY_TITLE[name]["de"], "plan", "forward", geo,
                section=dict(plane=r4(cut), label=STOREY_TITLE[name], retained="far"), storey=STOREY_ID[name])
    if L == 500:
        drawing("site-plan", "site-plan", "Site plan", "Lageplan", "plan", "forward", site_plan())
    else:
        drawing("roof-plan", "roof-plan", "Roof plan", "Dachaufsicht", "plan", "forward", site_plan())
    drawing("section-a", "section", "Longitudinal section A-A", "Längsschnitt A-A", "elevation", "forward", section("elevation", SECTION_A_D, SECTION_A_ANG), section=dict(plane=SECTION_A_D, angleDeg=SECTION_A_ANG, label=T("A-A", "A-A"), retained="far"))
    drawing("section-b", "section", "Cross section B-B", "Querschnitt B-B", "front", "forward", section("front", SECTION_B_X), section=dict(plane=SECTION_B_X, label=T("B-B", "B-B"), retained="far"))
    drawing("elevation-south", "elevation", "South elevation (valley side)", "Ansicht Süd (Talseite)", "elevation", "forward", elevation("elevation", False))
    drawing("elevation-north", "elevation", "North elevation (hill side)", "Ansicht Nord (Bergseite)", "elevation", "reverse", elevation("elevation", True))
    drawing("elevation-east", "elevation", "East elevation", "Ansicht Ost", "front", "forward", elevation("front", False))
    drawing("elevation-west", "elevation", "West elevation", "Ansicht West", "front", "reverse", elevation("front", True))
    return out


DECISIONS = {
    50: ("At 1:50 the house is built as it is built: every wall with render, mineral wool and concrete, every opening with its frame, mullions and triple glazing, every stair tread, every board of the veranda.", "Bei 1:50 ist das Haus gebaut, wie es gebaut wird: jede Wand mit Putz, Mineralwolle und Beton, jede Öffnung mit Rahmen, Pfosten und Dreifachverglasung, jede Treppenstufe, jede Diele der Veranda."),
    100: ("At 1:100 the render joins the insulation, the veranda is one deck on its bearers, the roof terraces are one layer of pavers; frames, glazing, treads, partitions and the main fittings stay.", "Bei 1:100 geht der Putz in der Dämmung auf, die Veranda ist ein Deck auf seinen Lagerhölzern, die Dachterrassen sind eine Plattenlage; Rahmen, Verglasung, Stufen, Trennwände und die wichtigsten Einbauten bleiben."),
    200: ("At 1:200 every wall is one solid poché of 400 mm, the openings hold their glass without frames, the stair has three risers to a step, the veranda is one block, fittings are left out.", "Bei 1:200 ist jede Wand eine massive Poché von 400 mm, die Öffnungen tragen ihr Glas ohne Rahmen, die Treppe fasst drei Steigungen zu einer Stufe, die Veranda ist ein Block, Einbauten entfallen."),
    500: ("At 1:500 each storey is one massing box between its floor and roof plates with the glazed fronts as recesses 300 mm deep; the pipes are single strokes at their true diameter, the interior is not modelled.", "Bei 1:500 ist jedes Geschoss eine Baumasse zwischen Boden- und Dachplatte mit den verglasten Fronten als 300 mm tiefen Rücksprüngen; die Rohre sind einzelne Striche in wahrem Durchmesser, das Innere ist nicht modelliert."),
}


def decisions_json(L):
    en, de = DECISIONS[L]
    return dict(
        silhouette=T("Three boxes turned 15 degrees against each other about one stair, on a slope falling 15 % towards the valley (south). The side elevation is the south elevation seen from the valley, the front elevation the east elevation, the plan the roof plan with the plot. " + en,
                     "Drei um je 15 Grad gegeneinander um eine Treppe gedrehte Boxen an einem mit 15 % nach Süden zum Tal fallenden Hang. Die Seitenansicht ist die Südansicht vom Tal, die Vorderansicht die Ostansicht, die Draufsicht die Dachaufsicht mit dem Grundstück. " + de),
        retained=T("The cantilevers, the violet pipes at their true diameter, the glazed box ends, the pool, the veranda with its 15 degree edge and the cut terrace of the garden level.", "Die Auskragungen, die violetten Rohre in wahrem Durchmesser, die verglasten Boxenenden, der Pool, die Veranda mit ihrer 15-Grad-Kante und die eingeschnittene Terrasse des Gartengeschosses."),
        merged=T(en, de),
        omitted=T("Door leaves inside (drawn as swing arcs in the plans only), stair balustrades, roof drainage, lighting and loose furniture.", "Innentürblätter (nur als Aufschlagbögen in den Grundrissen), Treppengeländer, Dachentwässerung, Leuchten und lose Möbel."),
        thinElements=T("Pipes are lofts of 168.3 and 88.9 mm, declared slender; the railing glass of 20 mm is a declared sheet where it falls below the feature.", "Rohre sind Lofts von 168,3 und 88,9 mm, als schlank deklariert; das Geländerglas von 20 mm ist als Scheibe deklariert, wo es unter die Merkmalsgrösse fällt."),
        hatching=T("Cut concrete is hatched at 45 degrees, cut insulation cross-hatched, cut ground hatched against it; from 1:200 cut parts are solid tones.", "Geschnittener Beton ist unter 45 Grad schraffiert, geschnittene Dämmung kreuzschraffiert, geschnittenes Erdreich gegenläufig; ab 1:200 sind Schnittflächen Volltöne."),
        styles=T("Realistic only.", "Nur realistisch."),
        overlays=T("Section markers A-A and B-B, north arrow, contour lines every 0.5 m, level marks at every finished floor, door swings and the stair arrow are drawing-only strokes.", "Schnittmarken A-A und B-B, Nordpfeil, Höhenlinien alle 0,5 m, Höhenkoten an jedem Fertigfussboden, Türaufschläge und der Treppenpfeil sind reine Zeichnungsstriche."),
    )


def facts(models, frames, masses):
    """🧮️ The numbers of the report: rooms, stair, cantilevers with their hand calculation."""
    f = {"rooms": {}, "stair": {}, "cantilevers": {}, "counts": {}}
    for name in ORDER:
        f["rooms"][name] = [dict(en=en, de=de, areaM2=round((s1 - s0) * (t1 - t0) - sub, 1)) for en, de, s0, s1, t0, t1, sub in ROOMS[name]]
    for name in ORDER[:-1]:
        rise = BX[ORDER[ORDER.index(name) + 1]].ffl - BX[name].ffl
        n = round(rise / 0.172)
        f["stair"][name] = dict(risers=n, riseM=round(rise / n, 4), goingM=STAIR_GOING, stepRule=round(2 * rise / n + STAIR_GOING, 3))
    E = 33e9
    for bid, width, extra in (("east-cantilever", 6.5, 4000), ("west-cantilever", 6.0, 0), ("valley-cantilever", 14.0, 4000)):
        ln = frames[bid][2]
        kg = masses[bid][0]
        g = kg * 9.81 / ln
        q = (2000 + extra) * width
        w = g + q
        a, i, e, mat, _ = SECTIONS[bid]
        m_sup = w * ln ** 2 / 2
        if bid == "valley-cantilever":
            ei = E / 3.0 * i
            d = w * ln ** 4 / (8 * ei)
            note = "slab 250 mm, long-term modulus Ecm/3, 60 % of the self-weight balanced by post-tensioning"
            d = (0.4 * g + q) * ln ** 4 / (8 * ei)
        else:
            ei = E * i
            shear = w * ln ** 2 / (2 * (E / 2.4) * (2 * 0.2 * 3.35) / 1.2)
            d = w * ln ** 4 / (8 * ei) + shear
            note = "two bridge walls, half the gross stiffness for the window openings, bending plus shear deflection"
        f["cantilevers"][bid] = dict(spanM=round(ln, 2), massKg=round(kg), selfWeightNPerM=round(g), imposedNPerM=round(q), supportMomentKNm=round(-m_sup / 1000), tipDeflectionMm=round(d * 1000, 2), limitMm=round(ln / 250 * 1000, 1), note=note)
    ln = frames["west-cantilever"][2]
    c = f["cantilevers"]["west-cantilever"]
    w = c["selfWeightNPerM"] + c["imposedNPerM"]
    f["cantilevers"]["west-cantilever"]["propForceKN"] = round(3 * w * ln / 8 / 1000 * 0.25)
    f["cantilevers"]["west-cantilever"]["propNote"] = "the pipe is a curved, slender prop: taken with a quarter of the rigid prop reaction 3wL/8, it relieves the tip; the bridge walls alone satisfy span/250"
    for L, m in models.items():
        body, th, st = volume_json(m)
        f["counts"][str(L)] = dict(body=len(body), thermal=len(th), structure=len(st))
    f["goal"] = goal_evidence(models)
    return f


def main():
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
        b = mass_bone(s)
        kg = sol_mass(s)
        c = sol_centre(s)
        tot, cen = masses.get(b, (0.0, (0.0, 0.0, 0.0)))
        masses[b] = (tot + kg, tuple(cen[k] + kg * c[k] for k in range(3)))
    masses = {b: (kg, tuple(v / kg for v in c)) for b, (kg, c) in masses.items() if kg > 0}
    rig, frames = rig_json(m50, masses)
    BONE_ORIGIN["slider"] = SLIDER["origin"]
    total = sum(b["mass"]["kg"] for b in rig["bones"] if "mass" in b)
    bounds = [sol_bounds(s) for s in m50.solids]
    dims = dict(heightM=round(max(b[3] for b in bounds) - min(b[2] for b in bounds), 2), widthM=round(max(b[1] for b in bounds) - min(b[0] for b in bounds), 2), depthM=round(max(b[5] for b in bounds) - min(b[4] for b in bounds), 2), massKg=round(total, 1))
    reps, vols = {}, {}
    drawn = {}
    for L in SCALES:
        m = models[L]
        hatches = {h[0]: h[0] for h in HATCHES[L]}
        elev = view_shapes(m, "elevation")
        front = view_shapes(m, "front")
        plan = plan_shapes(m)
        drawn[L] = {s.get("region") for s in elev}
        reps[str(L)] = dict(status="authored", denominator=L, validRange=dict(minDenominator=RANGES[L][0], maxDenominator=RANGES[L][1]), pens=PENS[L],
                            hatches=[dict(id=h[0], title=T(h[1], h[2]), pattern=h[3], angleDeg=h[4], spacingMm=h[5], penMm=h[6]) for h in HATCHES[L]],
                            geometry=dict(elevation=elev, front=front, plan=plan), drawings=drawings_json(m, hatches), decisions=decisions_json(L))
        body, th, st = volume_json(m)
        vols[str(L)] = dict(status="authored", denominator=L, body=body, thermal=th, structure=st, decisions=[T(*DECISIONS[L])])
    hidden = {}
    for r in REGIONS:
        if False and any(r[0] not in drawn[L] for L in SCALES):
            hidden[r[0]] = T("Faces away from the valley side of the side elevation or lies behind nearer parts; it is drawn in the north elevation, the plans and the sections.", "Liegt von der Talseite der Seitenansicht abgewandt oder hinter näheren Teilen; gezeichnet in der Nordansicht, den Grundrissen und den Schnitten.")
    c = BX["cellar"]
    anchors = []
    for i, (s, t) in enumerate([(c.s[0] + 1, c.t[0] + 1), (c.s[1] - 1, c.t[0] + 1), (c.s[1] - 1, c.t[1] - 1), (c.s[0] + 1, c.t[1] - 1)]):
        p = c.w(s, t)
        anchors.append(dict(id="foundation-%d" % i, bone="house", x=r4(p[0]), y=r4(c.ffl - FLOOR_FINISH_T - SLAB_T - 0.4), z=r4(p[1]), kind="support", title=T("Raft foundation under the cellar, quarter %d" % (i + 1), "Plattenfundament unter dem Keller, Viertel %d" % (i + 1)), support="fixed", footprintLengthM=1.2, footprintWidthM=1.2))
    terrain_ids = [s["id"] for s in m50.solids if s["region"] == "terrain" and s["kind"] == "strip" and all(s["id"] in models[L].ids for L in SCALES)]
    gfa = sum((BX[n].s[1] - BX[n].s[0]) * (BX[n].t[1] - BX[n].t[0]) for n in ORDER)
    fr = bone_frames(m50)
    building = dict(
        site=dict(terrain="slope", access="garden", slopePercent=15, terrainSolids=terrain_ids),
        storeys=[dict(id=STOREY_ID[n], title=STOREY_TITLE[n], floorLevelM=BX[n].ffl, heightM=BX[n].clear, belowGrade=n == "cellar") for n in ORDER],
        cantilevers=[dict(id="valley-cantilever", storey="ground-floor", spanM=r4(fr["valley-cantilever"][2]), structure="slab", roof="balcony"),
                     dict(id="east-cantilever", storey="middle-floor", spanM=r4(fr["east-cantilever"][2]), structure="bridge-wall", roof="balcony"),
                     dict(id="west-cantilever", storey="top-floor", spanM=r4(fr["west-cantilever"][2]), structure="pipe-supported", roof="plain")],
        pipes=[dict(id="violet-pipe", role="column-and-railing", colour=T("signal violet", "Signalviolett"), ral="RAL 4008", outerDiameterM=PIPE_BIG_D),
               dict(id="violet-rails", role="railing", colour=T("signal violet", "Signalviolett"), ral="RAL 4008", outerDiameterM=PIPE_SMALL_D)],
        features=["cellar", "pool", "veranda", "roof-balcony"],
        grossFloorAreaM2=round(gfa, 1),
    )
    tags = [("house", "house", "Haus"), ("single-family", "single-family", "Einfamilienhaus"), ("slope", "slope", "Hang"), ("garden", "garden", "Garten"), ("stacked-boxes", "stacked boxes", "gestapelte Boxen"), ("cantilever", "cantilever", "Auskragung"), ("bridge-wall", "bridge wall", "Brückenwand"), ("violet-pipe", "violet pipe", "violettes Rohr"), ("pool", "pool", "Pool"), ("veranda", "veranda", "Veranda"), ("cellar", "cellar", "Keller"), ("roof-balcony", "roof balcony", "Dachbalkon"), ("flat-roof", "flat roof", "Flachdach"), ("triple-glazing", "triple glazing", "Dreifachverglasung")]
    asset = dict(
        id="stacked-box-house", category="houses", title=T("Stacked Box House", "Haus aus gestapelten Boxen"),
        summary=T("A single-family house of three white boxes stacked on a slope falling 15 % to the valley, each turned 15 degrees against the one below about one common stair: the ground-floor box reaches 3 m over the larch veranda of the garden level, the middle box cantilevers 4.8 m east as a storey-high bridge wall and the top box 4.3 m west, propped by a signal-violet pipe that first is the railing of the middle balcony. Every cantilever roof is the balcony of the storey above; a 10 m pool lies parallel to the bottom box, the cellar opens to the veranda with a sliding glass front. Triple glazing, flat roofs, air-to-water heat pump.",
                  "Ein Einfamilienhaus aus drei weissen Boxen, gestapelt an einem mit 15 % zum Tal fallenden Hang, jede um 15 Grad gegen die untere um eine gemeinsame Treppe gedreht: die Erdgeschossbox ragt 3 m über die Lärchenveranda des Gartengeschosses, die mittlere Box kragt als geschosshohe Brückenwand 4,8 m nach Osten und die obere Box 4,3 m nach Westen aus, gestützt von einem signalvioletten Rohr, das zuvor das Geländer des mittleren Balkons ist. Jedes Auskragungsdach ist der Balkon des Geschosses darüber; ein 10-m-Pool liegt parallel zur unteren Box, der Keller öffnet sich mit einer Glasschiebefront zur Veranda. Dreifachverglasung, Flachdächer, Luft-Wasser-Wärmepumpe."),
        tags=[dict(id=t[0], title=T(t[1], t[2])) for t in tags],
        provenance=dict(author="Semio staffage house authors (08)", method="handcrafted", created="2026-12-10", references=[dict(id=r[0], citation=r[1]) for r in REFS],
                        notes=T("Authored from the named parameters of author-stacked-box-house.py; the model coordinates are world metres with x east, y up, z north (uphill), y = 0 at the entrance. The dimensions are those of the site model: the house with its terrain block of 32 m by 34 m down to the datum 6 m below the entrance; the terrain projections of the three standard views carry the role body so the 2D extents agree.", "Verfasst aus den benannten Parametern von author-stacked-box-house.py; die Modellkoordinaten sind Weltmeter mit x nach Osten, y nach oben, z nach Norden (bergwärts), y = 0 am Eingang. Die Abmessungen sind die des Geländemodells: das Haus mit seinem Geländeblock von 32 m mal 34 m bis zur Bezugsebene 6 m unter dem Eingang; die Geländeprojektionen der drei Standardansichten tragen die Rolle body, damit die 2D-Ausdehnungen übereinstimmen.")),
        dimensions=dims, materials=materials_json(), rig=rig, anchors=anchors, representations=reps, symbols=[], poses=poses_json(frames), clips=clips_json(),
        thermal=dict(environment=dict(airTempC=0, meanRadiantTempC=0, skyTempC=-12, groundTempC=4, relativeHumidity=0.8, windMS=3, windDirectionDeg=90, solarWM2=400, diffuseFraction=0.25, pressurePa=101325),
                     passengers=[], operating=[], regions=regions_json(hidden), emitters=[],
                     assumptions=[T("Winter reference case: air 0 degC, clear sky -12 degC, wind 3 m/s up the slope, 400 W/m2 normal irradiance; interior 20 degC behind every conditioned surface (Rsi 0.13 m2K/W). Walls U 0.18, roofs 0.16, triple glazing 0.6, frames 1.3 W/m2K.", "Winter-Referenzfall: Luft 0 °C, klarer Himmel -12 °C, Wind 3 m/s hangaufwärts, 400 W/m2 Normalstrahlung; innen 20 °C hinter jeder konditionierten Fläche (Rsi 0,13 m2K/W). Wände U 0,18, Dächer 0,16, Dreifachverglasung 0,6, Rahmen 1,3 W/m2K."),
                                  T("Nameplates: heat pump 3.0 kW electrical input, pool circulation pump 0.75 kW (stated on the pool water), soffit and facade lighting 0.4 kW (stated on the soffits); all catalogue-typical estimates.", "Typenschilder: Wärmepumpe 3,0 kW elektrische Aufnahme, Pool-Umwälzpumpe 0,75 kW (am Poolwasser angegeben), Untersicht- und Fassadenbeleuchtung 0,4 kW (an den Untersichten angegeben); alles katalogtypische Schätzwerte.")]),
        structure=dict(gravityMS2=9.81, dynamics="quasi-static", supports=[a["id"] for a in anchors],
                       assumptions=[T("Each cantilever is one rigid member fixed to the house over its support line: the middle and top boxes are storey-high box girders whose long walls are the bridge walls (back span at least 1.5 times the cantilever), the ground-floor box reaches 3 m over the veranda on a post-tensioned 250 mm slab between its end walls. The violet pipe is a slender curved prop under the tip of the top box; the member results show the cantilever without it.", "Jede Auskragung ist ein starres Bauteil, über seiner Auflagerlinie im Haus eingespannt: mittlere und obere Box sind geschosshohe Kastenträger, deren Längswände die Brückenwände sind (Rückspannweite mindestens das 1,5-Fache der Auskragung), die Erdgeschossbox ragt auf einer vorgespannten 250-mm-Platte zwischen ihren Stirnwänden 3 m über die Veranda. Das violette Rohr ist eine schlanke gekrümmte Stütze unter der Spitze der oberen Box; die Bauteilergebnisse zeigen die Auskragung ohne sie."),
                                    T("Masses are volumes times densities of the 1:50 model; soil and lawn are the subgrade and carry no mass, paving, pool shell, retaining walls and veranda belong to the site, the pool water to its own bone.", "Massen sind Volumen mal Dichten des 1:50-Modells; Boden und Rasen sind Baugrund und tragen keine Masse, Beläge, Poolbecken, Stützmauern und Veranda gehören zum Grundstück, das Poolwasser zu seinem eigenen Knochen.")],
                       clinical=False),
        volumes=vols, presentation=dict(defaultPose="self-weight", defaultClip="sun-and-shade", defaultScale=100),
        exports=["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        building=building, completion="authored",
    )
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    gen = os.path.join(HERE, "🗑️generated")
    os.makedirs(gen, exist_ok=True)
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
