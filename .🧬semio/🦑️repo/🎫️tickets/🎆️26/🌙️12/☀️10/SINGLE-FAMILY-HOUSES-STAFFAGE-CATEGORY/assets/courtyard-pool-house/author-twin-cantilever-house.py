#!/usr/bin/env python3
"""🏠️ Author script of the Twin Cantilever House (`twin-cantilever-house`): states every hand-chosen number of the house
as a named parameter and writes the asset document `🔣️.json` next to itself and the probe copy under `🗑️generated`.

World frame: x ahead, y up, z left. The ground bar runs along x, the upper bar along z; the street lies on -z (north), the garden on +z (south).
Run: python3 author-twin-cantilever-house.py
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
SLUG = "twin-cantilever-house"
SCALES = (50, 100, 200, 500)

PLOT = (-6.0, 22.0, -12.0, 23.0)
DATUM = -3.0
BAR = (0.0, 16.0, 0.0, 8.0)
ENT = (4.0, 11.0, -3.0, 0.0)
UP = (4.0, 11.0, -7.0, 15.0)
WALL = 0.40
CORE, INSUL, RENDER = 0.20, 0.18, 0.02
RAFT = (-0.35, -0.05)
FFL0, CEIL0 = 0.30, 3.00
SLAB1 = (3.00, 3.25)
FFL1, CEIL1 = 3.40, 6.10
ROOF_RC = (6.10, 6.35)
DECK1 = 6.55
PAR1 = 6.85
GROOF = 3.45
PAR0 = 3.75
COPE = 0.03
SOFFIT = 2.85
HEAD0, HEAD1 = 2.70, 5.90
STAIR_X = (9.6, 10.6)
STAIR_Z0 = -1.2
RISERS = 18
GOING = 0.28
RISE0 = (FFL1 - FFL0) / RISERS
RISE1 = (DECK1 - FFL1) / RISERS
STAIR_Z1 = round(STAIR_Z0 + (RISERS - 1) * GOING, 3)
WELL_Z0 = -0.36
HH = (9.4, 10.6, -0.5, 5.0)
HH_CURB, HH_TOP, HH_ROOF = 6.70, 8.75, 8.95
GUARD = 1.05
VER_STRIP = (0.0, 16.0, 8.0, 11.2)
VER_TONGUE = (4.0, 11.0, 11.2, 13.4)
VER_TOP = 0.28
POOL_DECK = (1.65, 14.35, 13.75, 15.75)
POOL_DECK_TOP = 0.04
BOARD, BOARD_GAP, BOARD_T = 0.14, 0.008, 0.027
JOIST_W, JOIST_H = 0.06, 0.10
POOL = (2.0, 14.0, 16.1, 19.7)
POOL_FLOOR = -1.50
WATER = -0.10
COPING = 0.35
COPING_TOP = 0.04
SHELL = 0.25
PIPE_D = 0.1397
PIPE_R = PIPE_D / 2
RAIL_Y = DECK1 + 1.10 - PIPE_R
POST_D = 0.06
GLASS_T = 0.048
RAIL_GLASS = 0.0175
FRAME_W, FRAME_D = 0.06, 0.08
SWING = (7.5, SOFFIT, 12.3)
SWING_L = 2.10
ROPE_D = 0.016
TINY = 0.40
TINY_Y = (4.30, 4.70)
TINY_Z = [round(-5.9 + 1.4 * k, 3) for k in range(14)]
TINY_SKIP = {"e": (6, 7), "w": (5, 8, 9)}
LOG_Z = 13.3
LOG_FLOOR = 3.30
LOG_RAIL_Z = 14.90
LOG_PANES = ((4.4, 6.48), (6.42, 8.58), (8.52, 10.6))
LOG_TRAVEL = 2.0
SEC_A_X = 10.1
SEC_B_Z = 1.8
SEC_C_Z = 11.6
WIN = (-3.2, 19.2, -10.2, 20.8)
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
THIN = {50: 0.015, 100: 0.030, 200: 0.070, 500: 0.200}
PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.25},
    500: {"body": 0.13, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.18},
}
CUT_PEN = {50: 0.5, 100: 0.35, 200: 0.25, 500: 0.18}
RANGE = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def T(en, de):
    """🌍️ A bilingual text."""
    return {"en": en, "de": de}


def R(v):
    """🔢️ A number rounded to a tenth of a millimetre."""
    return round(v + 0.0, 4)


MATS = {
    "concrete": (T("Reinforced concrete C30/37", "Stahlbeton C30/37"), 0.62, 0.9, 0.6, 2500, 2.3, 1000, 33e9, None, "en-1992-1-1"),
    "mineral-wool": (T("Mineral wool facade insulation", "Mineralwolle-Fassadendämmung"), 0.9, 0.9, 0.5, 100, 0.035, 840, None, None, "en-iso-10456"),
    "render": (T("White mineral render", "Weisser mineralischer Putz"), 0.95, 0.9, 0.3, 1800, 0.87, 1000, None, None, "en-iso-10456"),
    "screed": (T("Floor build-up: insulation, screed and oak boards", "Bodenaufbau: Dämmung, Estrich und Eichendielen"), 0.8, 0.9, 0.6, 1100, 0.4, 1000, None, None, "en-iso-10456"),
    "roofing": (T("Roof build-up: insulation, membrane and gravel or terrace slabs", "Dachaufbau: Dämmung, Abdichtung und Kies oder Terrassenplatten"), 0.7, 0.9, 0.7, 700, 0.1, 1000, None, None, "en-iso-10456"),
    "glass": (T("Triple glazing unit 4-18-4-18-4", "Dreifach-Isolierglas 4-18-4-18-4"), 0.86, 0.84, 0.15, 625, 0.03, 840, 70e9, None, "en-673"),
    "safety-glass": (T("Laminated safety glass 8.8.4", "Verbundsicherheitsglas 8.8.4"), 0.9, 0.84, 0.1, 2500, 1.0, 840, 70e9, None, "en-iso-10456"),
    "frame": (T("Timber-aluminium window frame, anthracite", "Holz-Aluminium-Fensterrahmen, anthrazit"), 0.3, 0.85, 0.8, 700, 0.16, 1600, None, None, "en-iso-10077-1"),
    "plasterboard": (T("Lightweight partition, plasterboard on studs", "Leichtbauwand, Gipskarton auf Ständern"), 0.85, 0.9, 0.4, 600, 0.25, 1000, None, None, "en-iso-10456"),
    "furniture": (T("Furniture board, oak veneer", "Möbelplatte, Eiche furniert"), 0.75, 0.9, 0.6, 650, 0.14, 1700, None, None, "en-iso-10456"),
    "ceramic": (T("Sanitary ceramic", "Sanitärkeramik"), 0.95, 0.9, 0.3, 2000, 1.3, 840, None, None, "en-iso-10456"),
    "larch": (T("Larch decking and joists", "Lärchendielen und Unterkonstruktion"), 0.7, 0.9, 0.65, 600, 0.13, 1600, 11e9, None, "en-338"),
    "steel-pure-orange": (T("Steel S355, coated pure orange RAL 2004", "Stahl S355, beschichtet Reinorange RAL 2004"), 0.45, 0.9, 0.6, 7850, 50, 450, 210e9, 355e6, "en-10210-2"),
    "steel": (T("Galvanised steel", "Verzinkter Stahl"), 0.4, 0.3, 0.5, 7850, 50, 450, 210e9, 235e6, "en-10210-2"),
    "rope": (T("Polyester swing rope", "Schaukelseil aus Polyester"), 0.35, 0.9, 0.7, 1380, 0.3, 1200, 5e9, None, "authored"),
    "soil": (T("Soil", "Erdreich"), 0.5, 0.92, 0.75, 1800, 1.5, 1200, None, None, "en-iso-10456"),
    "lawn": (T("Lawn on topsoil", "Rasen auf Oberboden"), 0.7, 0.95, 0.75, 1500, 1.0, 1500, None, None, "en-iso-10456"),
    "gravel": (T("Gravel bed", "Kiesbett"), 0.65, 0.9, 0.6, 1700, 0.7, 900, None, None, "en-iso-10456"),
    "paving": (T("Concrete paving", "Betonpflaster"), 0.8, 0.9, 0.6, 2300, 1.6, 1000, None, None, "en-iso-10456"),
    "asphalt": (T("Asphalt carriageway", "Asphaltfahrbahn"), 0.3, 0.93, 0.9, 2300, 0.7, 920, None, None, "en-iso-10456"),
    "stone": (T("Granite pool coping", "Poolumrandung aus Granit"), 0.75, 0.9, 0.55, 2700, 2.8, 790, None, None, "en-iso-10456"),
    "water": (T("Pool water", "Poolwasser"), 0.55, 0.96, 0.9, 1000, 0.6, 4180, None, None, "en-iso-10456"),
    "unit": (T("Heat pump casing, powder-coated steel sheet", "Wärmepumpengehäuse, pulverbeschichtetes Stahlblech"), 0.55, 0.9, 0.5, 250, 50, 450, None, None, "authored"),
}
TONE = {k: v[1] for k, v in MATS.items()}
DENS = {k: v[4] for k, v in MATS.items()}

CAT = {
    "soil": ("ground", "soil", "soil"), "lawn": ("ground", None, "lawn"), "gravel": ("ground", "soil", "gravel"), "paving": ("ground", "concrete", None),
    "asphalt": ("ground", "soil", None), "pool": ("ground", "concrete", None), "coping": ("ground", "concrete", None), "water": ("ground", None, None), "raft": ("ground", "concrete", None),
    "wall": ("body", "concrete", None), "ins": ("body", "insulation", None), "render": ("body", None, None), "slab": ("body", "concrete", None),
    "floor": ("body", "insulation", "floor"), "roof": ("body", "insulation", None), "parapet": ("body", "concrete", None), "soffit": ("body", "insulation", None),
    "glass": ("glazing", None, None), "frame": ("detail", None, None), "door": ("detail", None, None), "sill": ("detail", None, None), "iwall": ("body", "partition", None),
    "stair": ("body", "concrete", None), "furn": ("detail", None, None), "deck": ("body", "timber", None), "joist": ("detail", "timber", None), "step": ("body", "timber", None),
    "pipe": ("body", None, None), "post": ("detail", None, None), "railglass": ("glazing", None, None), "hatch": ("body", "concrete", None), "unit": ("body", None, None),
    "swing": ("detail", None, None), "cope": ("body", None, None), "canopy": ("body", None, None), "curb": ("body", "concrete", None),
}
ZC = 5.5
BONES = {"site": (0.0, 0.0, ZC), "house": (0.0, 0.0, ZC), "sliding-door": (7.5, FFL0, 7.82), "loggia-door": (LOG_PANES[1][0], LOG_FLOOR, LOG_Z - 1.5 * GLASS_T - 0.014), "pool-water": (POOL[0], WATER, 16.5), "swing-seat": SWING}


class Sol:
    """🧱️ A prism in world metres: a profile in the plane across `axis` (x: (y,z), y: (z,x), z: (x,y)) pushed from `lo` to `hi`."""

    def __init__(s, id, axis, prof, lo, hi, mat, cat, holes=(), **kw):
        s.id, s.axis, s.prof, s.lo, s.hi, s.mat, s.cat, s.holes = id, axis, [tuple(p) for p in prof], lo, hi, mat, cat, [list(map(tuple, h)) for h in holes]
        s.bone = kw.get("bone", "site" if CAT[cat][0] == "ground" else "house")
        s.tone = kw.get("tone", TONE[mat])
        s.inside, s.buried, s.region, s.sf = kw.get("inside", False), kw.get("buried", False), kw.get("region"), kw.get("sf")
        s.sheet, s.rep, s.d2, s.d3, s.ub = kw.get("sheet", False), kw.get("rep"), kw.get("d2", True), kw.get("d3", True), kw.get("ub", False)
        s.ug, s.isbox, s.mass, s.th = kw.get("ug", CAT[cat][2]), kw.get("isbox", False), kw.get("mass", True), kw.get("th", False)
        s.cg, s.hid, s.noplan = kw.get("cg"), kw.get("hid", 0), kw.get("noplan", False)
        a = [p[0] for p in s.prof]
        b = [p[1] for p in s.prof]
        r = {"x": (lo, hi), "y": (lo, hi), "z": (lo, hi)}
        n1, n2 = {"x": ("y", "z"), "y": ("z", "x"), "z": ("x", "y")}[axis]
        r[n1], r[n2] = (min(a), max(a)), (min(b), max(b))
        s.bb = {k: v for k, v in r.items()}

    def area(s):
        """📐️ Profile area without holes."""
        return abs(shoelace(s.prof)) - sum(abs(shoelace(h)) for h in s.holes)

    def volume(s):
        """🧊️ Volume including repeats."""
        return s.area() * (s.hi - s.lo) * (s.rep[0] if s.rep else 1)


class Cap:
    """💊️ A round bar between two world points (rope, post)."""

    def __init__(s, id, p0, p1, r, mat, cat, **kw):
        s.id, s.p0, s.p1, s.r, s.mat, s.cat = id, p0, p1, r, mat, cat
        s.bone, s.tone, s.region, s.slender = kw.get("bone", "house"), TONE[mat], kw.get("region"), kw.get("slender", False)
        s.inside = s.buried = False


class Pipe:
    """🪈️ A round pipe swept along a smooth world path."""

    def __init__(s, id, pts, r, mat, cat, **kw):
        s.id, s.pts, s.r, s.mat, s.cat = id, pts, r, mat, cat
        s.bone, s.tone, s.region = "house", TONE[mat], kw.get("region")
        s.inside = s.buried = False


def shoelace(p):
    """🔺️ Signed area of a polygon."""
    return sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1] for i in range(len(p))) / 2


def ccw(p):
    """🔄️ The polygon in counter-clockwise order."""
    return list(p) if shoelace(p) > 0 else list(reversed(p))


def rect(a0, a1, b0, b1):
    """⬛️ A rectangle ring."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def box(id, x0, x1, y0, y1, z0, z1, mat, cat, **kw):
    """📦️ An axis-aligned box."""
    return Sol(id, "y", rect(z0, z1, x0, x1), y0, y1, mat, cat, isbox=True, **kw)


def plate(id, pts_xz, y0, y1, mat, cat, holes_xz=(), **kw):
    """🍽️ A horizontal plate over a footprint given in (x, z)."""
    return Sol(id, "y", [(z, x) for x, z in pts_xz], y0, y1, mat, cat, holes=[[(z, x) for x, z in h] for h in holes_xz], **kw)


def tile(outer, holes):
    """🧩️ Rectangles (x0, x1, z0, z1) that tile `outer` without the `holes`."""
    xs = sorted({outer[0], outer[1]} | {v for h in holes for v in h[:2] if outer[0] < v < outer[1]})
    zs = sorted({outer[2], outer[3]} | {v for h in holes for v in h[2:] if outer[2] < v < outer[3]})
    free = lambda i, j: not any(h[0] <= xs[i] and xs[i + 1] <= h[1] and h[2] <= zs[j] and zs[j + 1] <= h[3] for h in holes)
    runs, out = {}, []
    for j in range(len(zs) - 1):
        i, row = 0, []
        while i < len(xs) - 1:
            if free(i, j):
                k = i
                while k + 1 < len(xs) - 1 and free(k + 1, j):
                    k += 1
                row.append((xs[i], xs[k + 1]))
                i = k + 1
            else:
                i += 1
        nxt = {}
        for run in row:
            if run in runs:
                nxt[run] = runs.pop(run)
            else:
                nxt[run] = zs[j]
        out += [(a, b, z0, zs[j]) for (a, b), z0 in runs.items()]
        runs = nxt
    return sorted(out + [(a, b, z0, zs[-1]) for (a, b), z0 in runs.items()])


def union_loops(rects):
    """🪢️ The boundary loops of the union of axis-aligned rectangles (a0, b0, a1, b1)."""
    xs = sorted({v for r in rects for v in (r[0], r[2])})
    ys = sorted({v for r in rects for v in (r[1], r[3])})
    occ = [[any(r[0] <= xs[i] and xs[i + 1] <= r[2] and r[1] <= ys[j] and ys[j + 1] <= r[3] for r in rects) for j in range(len(ys) - 1)] for i in range(len(xs) - 1)]
    get = lambda i, j: 0 <= i < len(xs) - 1 and 0 <= j < len(ys) - 1 and occ[i][j]
    edges = {}
    for i in range(len(xs) - 1):
        for j in range(len(ys) - 1):
            if not occ[i][j]:
                continue
            if not get(i, j - 1):
                edges.setdefault((i, j), []).append((i + 1, j))
            if not get(i + 1, j):
                edges.setdefault((i + 1, j), []).append((i + 1, j + 1))
            if not get(i, j + 1):
                edges.setdefault((i + 1, j + 1), []).append((i, j + 1))
            if not get(i - 1, j):
                edges.setdefault((i, j + 1), []).append((i, j))
    loops = []
    while edges:
        start = next(iter(edges))
        loop, cur = [start], start
        while True:
            nxt = edges[cur].pop()
            if not edges[cur]:
                del edges[cur]
            if nxt == start:
                break
            loop.append(nxt)
            cur = nxt
        pts = [(xs[i], ys[j]) for i, j in loop]
        keep = [p for k, p in enumerate(pts) if not ((pts[k - 1][0] == p[0] == pts[(k + 1) % len(pts)][0]) or (pts[k - 1][1] == p[1] == pts[(k + 1) % len(pts)][1]))]
        loops.append(keep)
    return loops


def crossings(ring, idx, c):
    """✂️ Where the line `coordinate idx = c` crosses a ring, as values of the other coordinate."""
    out = []
    for k in range(len(ring)):
        p, q = ring[k], ring[(k + 1) % len(ring)]
        if (p[idx] <= c) != (q[idx] <= c):
            t = (c - p[idx]) / (q[idx] - p[idx])
            out.append(p[1 - idx] + t * (q[1 - idx] - p[1 - idx]))
    return out


def clip_len(ring, idx, lo, hi):
    """🪚️ Area of a ring between two values of one coordinate (Sutherland-Hodgman)."""
    def half(pts, lim, keep_below):
        res = []
        for k in range(len(pts)):
            p, q = pts[k], pts[(k + 1) % len(pts)]
            pin, qin = (p[idx] <= lim) == keep_below or p[idx] == lim, (q[idx] <= lim) == keep_below or q[idx] == lim
            if pin:
                res.append(p)
            if pin != qin:
                t = (lim - p[idx]) / (q[idx] - p[idx])
                res.append(tuple(p[m] + t * (q[m] - p[m]) for m in range(2)))
        return res
    pts = half(list(ring), lo, False)
    pts = half(pts, hi, True) if pts else []
    return abs(shoelace(pts)) if len(pts) > 2 else 0.0


def zone_volume(s, z0, z1):
    """⚖️ Volume of a solid between two world z."""
    if s.axis == "z":
        return s.area() * max(0.0, min(s.hi, z1) - max(s.lo, z0))
    idx = 1 if s.axis == "x" else 0
    return (clip_len(s.prof, idx, z0, z1) - sum(clip_len(h, idx, z0, z1) for h in s.holes)) * (s.hi - s.lo) * (s.rep[0] if s.rep else 1)


def arc(c, a, b, n):
    """🌈️ Points of a quarter turn from `a` to `b` about the corner `c` (both radii vectors), without the first point."""
    return [tuple(c[k] + a[k] * math.cos(t) + b[k] * math.sin(t) for k in range(3)) for t in [math.pi / 2 * i / n for i in range(1, n + 1)]]


def clean(p):
    """🧹️ A ring without repeated and collinear points."""
    q = [a for k, a in enumerate(p) if math.dist(a, p[k - 1]) > 1e-9]
    return [b for k, b in enumerate(q) if abs((b[0] - q[k - 1][0]) * (q[(k + 1) % len(q)][1] - b[1]) - (b[1] - q[k - 1][1]) * (q[(k + 1) % len(q)][0] - b[0])) > 1e-12]


def skin(out, L, id, side, pos, ring, ops, region, ub=False):
    """🧥️ The outermost wall layer of one facade plane as one continuous sheet over slab edges and parapets: render at 1:50, insulation at 1:100, the whole wall at 1:200 and 1:500; `ring(t)` is its outline in (run, y) for the layer thickness `t`."""
    lname, t, mat, cat, cg = [("render", RENDER, "render", "render", "render"), ("insulation", WALL - CORE, "mineral-wool", "ins", "ins"), ("wall", WALL, "concrete", "wall", "rc"), ("wall", WALL, "concrete", "wall", "rc")][L]
    lo, hi = sorted((pos, pos + (t if side[1] == "0" else -t)))
    prof, holes = clean(ring(t)), [rect(a0, a1, b0, b1) for a0, a1, b0, b1, *_ in ops]
    if side[0] == "z":
        out.append(Sol(f"{id}-{lname}", "z", prof, lo, hi, mat, cat, holes=holes, region=region, ub=ub, cg=cg))
    else:
        out.append(Sol(f"{id}-{lname}", "x", [(y, a) for a, y in prof], lo, hi, mat, cat, holes=[[(b, a) for a, b in h] for h in holes], region=region, ub=ub, cg=cg))


def run(out, L, id, side, pos, a0, a1, y0, y1, ops=(), e0="-", e1="-", ub=False, only=None, yc=None):
    """🧱️ The wall layers behind the skin along one run: insulation and concrete core at 1:50, the core at 1:100. Ends: O owns a convex corner, B butts into it, o owns a re-entrant corner, b butts into it, - ends square; `yc` is the height range of the core."""
    layers = {0: [("insulation", RENDER, WALL - CORE, "mineral-wool", "ins", 2), ("core", WALL - CORE, WALL, "concrete", "wall", 1)], 1: [("core", WALL - CORE, WALL, "concrete", "wall", 1)]}.get(L, [])
    sign = 1 if side[1] == "0" else -1
    for lname, d0, d1, mat, cat, hid in layers:
        if only and lname != only:
            continue
        off = {"O": d0, "B": d1, "o": -d1, "b": -d0, "-": 0.0}
        b0, b1 = a0 + off[e0], a1 - off[e1]
        ya, yb = yc if yc and lname == "core" else (y0, y1)
        lo, hi = sorted((pos + sign * d0, pos + sign * d1))
        holes = [rect(h0, h1, v0, v1) for h0, h1, v0, v1, *_ in ops]
        kw = {"ub": ub, "hid": hid, "cg": "ins" if cat == "ins" else "rc"}
        if side[0] == "z":
            out.append(Sol(f"{id}-{lname}", "z", rect(b0, b1, ya, yb), lo, hi, mat, cat, holes=holes, **kw))
        else:
            out.append(Sol(f"{id}-{lname}", "x", rect(ya, yb, b0, b1), lo, hi, mat, cat, holes=[[(b, a) for a, b in h] for h in holes], **kw))


def glazing(out, L, wid, side, pos, a0, a1, b0, b1, kind="win", bone="house", depth=0.12, ub=False):
    """🪟️ The filling of a wall opening: glass with its frame, a door leaf or nothing; `pos` is the outer face coordinate of the wall."""
    sign = {"z0": 1, "x0": 1, "z1": -1, "x1": -1}[side]
    c = pos + sign * depth
    ax = "z" if side in ("z0", "z1") else "x"
    mk = lambda id, a0, a1, b0, b1, t, mat, cat, holes=(), **kw: out.append(Sol(id, ax, rect(a0, a1, b0, b1) if ax == "z" else rect(b0, b1, a0, a1), min(c - t / 2, c + t / 2), max(c - t / 2, c + t / 2), mat, cat, holes=[h if ax == "z" else [(q, p) for p, q in h] for h in holes], bone=bone, ub=ub, region="glazing", **kw))
    if kind == "door":
        mk(f"{wid}-leaf", a0, a1, b0, b1, 0.07 if L < 3 else 0.10, "frame", "door", noplan=True)
        return
    gt = GLASS_T if L < 3 else 0.10
    if L == 0:
        mk(f"{wid}-frame", a0, a1, b0, b1, FRAME_D, "frame", "frame", holes=[rect(a0 + FRAME_W, a1 - FRAME_W, b0 + FRAME_W, b1 - FRAME_W)])
        mk(f"{wid}-glass", a0 + FRAME_W, a1 - FRAME_W, b0 + FRAME_W, b1 - FRAME_W, gt, "glass", "glass")
    else:
        mk(f"{wid}-glass", a0, a1, b0, b1, gt, "glass", "glass")
    if L == 0 and b0 > FFL0 + 0.05 and b0 < 3.0 or L == 0 and b0 > FFL1 + 0.05:
        o = pos - sign * 0.03
        lo, hi = min(o, pos + sign * (depth - FRAME_D / 2)), max(o, pos + sign * (depth - FRAME_D / 2))
        out.append(Sol(f"{wid}-sill", ax, rect(a0, a1, b0, b0 + 0.03) if ax == "z" else rect(b0, b0 + 0.03, a0, a1), lo, hi, "frame", "sill", region="glazing", ub=ub))


def iwall(out, id, axis, t0, t1, a0, a1, storey, doors=(), mat="plasterboard"):
    """🚪️ An interior wall across `axis` between `a0` and `a1` with its door and passage openings (from, to, height)."""
    ffl, top = (FFL0, CEIL0) if storey == 0 else (FFL1, CEIL1)
    holes = [rect(d0, d1, ffl + 0.01, ffl + h) for d0, d1, h in doors]
    kw = {"inside": True, "ub": storey == 1, "cg": "partition" if mat == "plasterboard" else "rc"}
    cat = "iwall" if mat == "plasterboard" else "wall"
    if axis == "x":
        out.append(Sol(id, "x", rect(ffl, top, a0, a1), t0, t1, mat, cat, holes=[[(b, a) for a, b in h] for h in holes], **kw))
    else:
        out.append(Sol(id, "z", rect(a0, a1, ffl, top), t0, t1, mat, cat, holes=holes, **kw))


PLANES = {"bar-s": ("z1", 8.0), "bar-ne": ("z0", 0.0), "bar-nw": ("z0", 0.0), "bar-e": ("x0", 0.0), "bar-w": ("x1", 16.0), "ent-n": ("z0", -3.0), "up-n": ("z0", -7.0), "up-e": ("x0", 4.0), "up-w": ("x1", 11.0), "up-s": ("z1", 15.0)}
OPEN = {
    "bar-s": [(1.2, 3.6, FFL0, HEAD0, "slide", "kitchen-sliding"), (5.0, 10.0, FFL0, HEAD0, "slide", "dining-sliding"), (11.6, 15.2, FFL0, HEAD0, "slide", "living-sliding")],
    "bar-ne": [(1.5, 2.5, FFL0, FFL0 + 2.1, "door", "service-door")],
    "bar-nw": [(11.8, 15.0, 1.90, HEAD0, "win", "living-clerestory")],
    "bar-e": [(3.4, 6.6, 1.20, HEAD0, "win", "kitchen-window")],
    "bar-w": [(2.4, 6.8, FFL0, HEAD0, "win", "living-west-glazing")],
    "ent-n": [(4.9, 5.7, 1.90, HEAD0, "win", "bath-window"), (6.6, 7.7, FFL0, HEAD0, "door", "front-door"), (7.9, 9.3, FFL0, HEAD0, "win", "hall-sidelight")],
    "up-n": [(4.7, 7.2, 4.30, HEAD1, "win", "child-1-window"), (7.8, 10.3, 4.30, HEAD1, "win", "child-2-window")],
    "up-e": [(z - TINY / 2, z + TINY / 2, *TINY_Y, "win", f"tiny-e-{k + 1:02d}") for k, z in enumerate(TINY_Z) if k not in TINY_SKIP["e"]] + [(2.3, 4.1, FFL1, HEAD1, "win", "east-terrace-door")],
    "up-w": [(z - TINY / 2, z + TINY / 2, *TINY_Y, "win", f"tiny-w-{k + 1:02d}") for k, z in enumerate(TINY_Z) if k not in TINY_SKIP["w"]] + [(5.1, 6.9, FFL1, HEAD1, "win", "west-terrace-door")],
    "up-s": [(4.4, 10.6, LOG_FLOOR, CEIL1, "void", "loggia-opening")],
}
HINGE = {"front-door": "start", "service-door": "start"}
IWALLS = [
    ("gf-east-line", "x", 4.2, 4.4, 0.4, 7.6, 0, "concrete"), ("gf-west-line", "x", 10.6, 10.8, 0.4, 7.6, 0, "concrete"), ("gf-hall-wall", "z", 0.2, 0.4, 4.4, 7.7, 0, "concrete"),
    ("gf-bath-wall", "x", 6.3, 6.4, -2.6, 0.2, 0, "plasterboard"), ("gf-pantry-wall", "x", 5.8, 5.9, 0.4, 3.5, 0, "plasterboard"), ("gf-cloakroom-wall", "x", 7.7, 7.8, 0.2, 3.5, 0, "plasterboard"),
    ("gf-dining-wall", "z", 3.5, 3.6, 4.4, 10.6, 0, "plasterboard"), ("gf-stair-wall", "x", 9.5, 9.6, STAIR_Z0, 3.5, 0, "plasterboard"), ("gf-utility-wall", "z", 2.2, 2.3, 0.4, 4.2, 0, "plasterboard"),
    ("uf-children-wall", "x", 7.45, 7.55, -6.6, -2.4, 1, "plasterboard"), ("uf-children-hall-wall", "z", -2.4, -2.3, 4.4, 10.6, 1, "plasterboard"), ("uf-stair-wall", "x", 9.5, 9.6, STAIR_Z0, STAIR_Z1, 1, "plasterboard"),
    ("uf-bath-north-wall", "z", -1.2, -1.1, 4.4, 8.4, 1, "plasterboard"), ("uf-spine-wall", "x", 8.3, 8.4, -1.1, 4.95, 1, "plasterboard"), ("uf-bath-study-wall", "z", 1.5, 1.6, 4.4, 8.3, 1, "plasterboard"),
    ("uf-study-suite-wall", "z", 4.85, 4.95, 4.4, 8.3, 1, "plasterboard"), ("uf-suite-north-wall", "z", 4.85, 4.95, 8.4, 9.4, 1, "plasterboard"), ("uf-suite-wall", "x", 9.3, 9.4, 4.95, 8.9, 1, "plasterboard"),
    ("uf-dressing-wall", "z", 7.1, 7.2, 4.4, 9.3, 1, "plasterboard"), ("uf-master-wall", "z", 8.9, 9.0, 4.4, 10.6, 1, "plasterboard"),
]
INNER = [
    ("bath-door", 0, "x", 6.35, -0.9, -0.1, 2.1, "door", ("hall", "shower-bath"), "end", "shower-bath"),
    ("cloakroom-door", 0, "x", 7.75, 0.7, 1.6, 2.1, "door", ("hall", "cloakroom"), "end", "cloakroom"),
    ("dining-door", 0, "z", 3.55, 8.15, 9.15, 2.1, "door", ("hall", "dining"), "end", "dining"),
    ("pantry-door", 0, "x", 4.3, 2.5, 3.4, 2.1, "sliding", ("kitchen", "pantry"), None, None),
    ("kitchen-passage", 0, "x", 4.3, 4.4, 7.0, 2.4, "passage", ("kitchen", "dining"), None, None),
    ("living-passage", 0, "x", 10.7, 4.0, 7.0, 2.4, "passage", ("dining", "living"), None, None),
    ("utility-door", 0, "z", 2.25, 2.6, 3.4, 2.1, "door", ("kitchen", "utility"), "end", "utility"),
    ("child-1-door", 1, "z", -2.35, 5.4, 6.3, 2.1, "door", ("corridor", "child-1"), "end", "child-1"),
    ("child-2-door", 1, "z", -2.35, 8.7, 9.6, 2.1, "door", ("corridor", "child-2"), "start", "child-2"),
    ("bathroom-door", 1, "x", 8.35, -0.9, -0.1, 2.1, "door", ("corridor", "bathroom"), "start", "bathroom"),
    ("study-door", 1, "x", 8.35, 3.85, 4.75, 2.1, "door", ("corridor", "study"), "end", "study"),
    ("master-door", 1, "z", 8.95, 9.5, 10.4, 2.1, "door", ("corridor", "master-bedroom"), "end", "master-bedroom"),
    ("dressing-passage", 1, "z", 8.95, 4.5, 5.4, 2.1, "passage", ("master-bedroom", "dressing"), None, None),
    ("master-bath-door", 1, "z", 7.15, 4.6, 5.4, 2.1, "door", ("dressing", "master-bath"), "start", "master-bath"),
]
ROOMS = [
    ("hall", T("Entrance hall", "Eingangshalle"), "entrance", 0, [(6.4, -2.6), (10.6, -2.6), (10.6, -1.2), (9.5, -1.2), (9.5, 3.5), (7.8, 3.5), (7.8, 0.2), (6.4, 0.2)], (8.4, -0.8), None),
    ("shower-bath", T("Shower bath", "Duschbad"), "bathroom", 0, rect(4.4, 6.3, -2.6, 0.2), (5.65, -1.35), None),
    ("pantry", T("Pantry", "Vorrat"), "pantry", 0, rect(4.4, 5.8, 0.4, 3.5), (4.9, 2.0), None),
    ("cloakroom", T("Cloakroom", "Garderobe"), "storage", 0, rect(5.9, 7.7, 0.4, 3.5), (7.1, 2.4), None),
    ("dining", T("Dining", "Essen"), "dining", 0, rect(4.4, 10.6, 3.6, 7.6), (7.5, 4.5), None),
    ("kitchen", T("Kitchen", "Küche"), "kitchen", 0, rect(0.4, 4.2, 2.3, 7.6), (2.7, 3.45), None),
    ("utility", T("Utility room", "Hauswirtschaft"), "technical", 0, rect(0.4, 4.2, 0.4, 2.2), (2.9, 0.95), None),
    ("living", T("Living", "Wohnen"), "living", 0, rect(10.8, 15.6, 0.4, 7.6), (13.2, 4.6), None),
    ("child-1", T("Children's room 1", "Kinderzimmer 1"), "bedroom", 1, rect(4.4, 7.45, -6.6, -2.4), (6.1, -5.0), None),
    ("child-2", T("Children's room 2", "Kinderzimmer 2"), "bedroom", 1, rect(7.55, 10.6, -6.6, -2.4), (8.9, -5.0), None),
    ("corridor", T("Hallway", "Flur"), "corridor", 1, [(4.4, -2.3), (10.6, -2.3), (10.6, -1.2), (9.5, -1.2), (9.5, STAIR_Z1), (10.6, STAIR_Z1), (10.6, 8.9), (9.4, 8.9), (9.4, 4.85), (8.4, 4.85), (8.4, -1.2), (4.4, -1.2)], (6.4, -1.75), None),
    ("bathroom", T("Bathroom", "Bad"), "bathroom", 1, rect(4.4, 8.3, -1.1, 1.5), (6.4, 0.3), None),
    ("study", T("Study", "Arbeitszimmer"), "study", 1, rect(4.4, 8.3, 1.6, 4.85), (6.2, 3.1), None),
    ("master-bath", T("Master bathroom", "Elternbad"), "bathroom", 1, rect(4.4, 9.3, 4.95, 7.1), (6.9, 6.2), "master-bedroom"),
    ("dressing", T("Dressing room", "Ankleide"), "dressing", 1, rect(4.4, 9.3, 7.2, 8.9), (7.0, 8.35), "master-bedroom"),
    ("master-bedroom", T("Master bedroom", "Elternzimmer"), "bedroom", 1, rect(4.4, 10.6, 9.0, 13.2), (7.4, 12.2), None),
    ("loggia", T("Loggia", "Loggia"), "loggia", 1, rect(4.4, 10.6, LOG_Z, LOG_RAIL_Z), (7.5, 14.1), None),
    ("east-terrace", T("East roof terrace", "Dachterrasse Ost"), "terrace", 1, rect(0.4, 4.0, 0.4, 7.6), (2.2, 4.0), None),
    ("west-terrace", T("West roof terrace", "Dachterrasse West"), "terrace", 1, rect(11.0, 15.6, 0.4, 7.6), (13.3, 4.0), None),
]
CHAIRS = [(x, x + 0.45, z, z + 0.45) for z in (4.82, 6.33) for x in (6.5, 7.275, 8.05)] + [(5.82, 6.27, 5.575, 6.025), (8.73, 9.18, 5.575, 6.025)]
FIX = [
    ("shower-tray", "shower", 0, "shower-bath", 4.4, 5.3, -2.6, -1.7, 0.0, 0.05, "ceramic", 1), ("gf-wc", "toilet", 0, "shower-bath", 4.4, 4.98, -1.5, -1.12, 0.0, 0.42, "ceramic", 1), ("gf-basin", "basin", 0, "shower-bath", 4.6, 5.2, -0.25, 0.2, 0.75, 0.9, "ceramic", 1),
    ("pantry-shelf-long", "shelf", 0, "pantry", 5.4, 5.8, 0.4, 3.5, 0.0, 2.1, "furniture", 0), ("pantry-shelf-short", "shelf", 0, "pantry", 4.4, 5.4, 0.4, 0.8, 0.0, 2.1, "furniture", 0),
    ("cloakroom-wardrobe", "wardrobe", 0, "cloakroom", 5.9, 6.5, 0.4, 3.5, 0.0, 2.1, "furniture", 1),
    ("dining-table", "table", 0, "dining", 6.3, 8.7, 5.3, 6.3, 0.71, 0.75, "furniture", 1), ("dining-table-leg-a", None, 0, "dining", 6.5, 6.58, 5.4, 6.2, 0.0, 0.71, "furniture", 0), ("dining-table-leg-b", None, 0, "dining", 8.42, 8.5, 5.4, 6.2, 0.0, 0.71, "furniture", 0),
    *[(f"dining-chair-{k + 1}", "chair", 0, "dining", *c, 0.0, 0.45, "furniture", 0) for k, c in enumerate(CHAIRS)],
    ("sideboard", "shelf", 0, "dining", 5.0, 7.0, 3.6, 4.05, 0.0, 0.8, "furniture", 0),
    ("kitchen-tall-units", "kitchen-run", 0, "kitchen", 0.4, 2.4, 2.3, 2.9, 0.0, 2.1, "furniture", 1), ("kitchen-counter", "kitchen-run", 0, "kitchen", 0.4, 1.0, 2.9, 7.2, 0.0, 0.9, "furniture", 1), ("kitchen-island", "island", 0, "kitchen", 2.1, 3.1, 4.0, 6.4, 0.0, 0.9, "furniture", 1),
    ("washer", "washer", 0, "utility", 0.4, 1.0, 0.5, 1.1, 0.0, 0.85, "unit", 1), ("dryer", "washer", 0, "utility", 0.4, 1.0, 1.15, 1.75, 0.0, 0.85, "unit", 1),
    ("heat-pump-indoor-unit", "heat-pump", 0, "utility", 3.5, 4.2, 0.4, 1.1, 0.0, 1.9, "unit", 1), ("buffer-tank", "tank", 0, "utility", 3.5, 4.2, 1.2, 1.9, 0.0, 1.9, "unit", 1),
    ("sofa", "sofa", 0, "living", 11.6, 14.4, 0.6, 1.55, 0.0, 0.42, "furniture", 1), ("sofa-back", None, 0, "living", 11.6, 14.4, 0.4, 0.6, 0.0, 0.8, "furniture", 0), ("coffee-table", "other", 0, "living", 12.4, 13.6, 2.3, 2.9, 0.0, 0.35, "furniture", 0),
    ("armchair", "armchair", 0, "living", 14.6, 15.4, 2.2, 3.0, 0.0, 0.42, "furniture", 0), ("media-shelf", "shelf", 0, "living", 10.8, 11.2, 0.6, 3.4, 0.0, 1.2, "furniture", 0),
    ("bed-1", "bed", 1, "child-1", 4.4, 5.3, -5.6, -3.6, 0.0, 0.45, "furniture", 1), ("wardrobe-1", "wardrobe", 1, "child-1", 6.85, 7.45, -4.4, -2.4, 0.0, 2.3, "furniture", 1), ("desk-1", "desk", 1, "child-1", 5.6, 7.0, -6.6, -6.0, 0.0, 0.74, "furniture", 0),
    ("bed-2", "bed", 1, "child-2", 9.7, 10.6, -5.6, -3.6, 0.0, 0.45, "furniture", 1), ("wardrobe-2", "wardrobe", 1, "child-2", 7.55, 8.15, -4.4, -2.4, 0.0, 2.3, "furniture", 1), ("desk-2", "desk", 1, "child-2", 8.0, 9.4, -6.6, -6.0, 0.0, 0.74, "furniture", 0),
    ("bathtub", "bath", 1, "bathroom", 4.4, 5.2, -1.1, 0.7, 0.0, 0.55, "ceramic", 1), ("uf-shower-tray", "shower", 1, "bathroom", 4.4, 5.3, 0.7, 1.5, 0.0, 0.05, "ceramic", 1),
    ("uf-basin", "basin", 1, "bathroom", 6.0, 7.2, 1.0, 1.5, 0.75, 0.9, "ceramic", 1), ("uf-wc", "toilet", 1, "bathroom", 6.4, 6.78, -1.1, -0.52, 0.0, 0.42, "ceramic", 1),
    ("study-desk", "desk", 1, "study", 5.4, 7.0, 1.6, 2.3, 0.0, 0.74, "furniture", 1), ("study-shelf", "shelf", 1, "study", 7.9, 8.3, 1.6, 3.6, 0.0, 2.0, "furniture", 0), ("study-daybed", "sofa", 1, "study", 5.0, 7.0, 3.95, 4.85, 0.0, 0.42, "furniture", 0),
    ("master-tub", "bath", 1, "master-bath", 6.5, 8.3, 4.95, 5.75, 0.0, 0.55, "ceramic", 1), ("master-shower-tray", "shower", 1, "master-bath", 8.4, 9.3, 4.95, 5.85, 0.0, 0.05, "ceramic", 1),
    ("master-basin", "basin", 1, "master-bath", 6.2, 7.6, 6.6, 7.1, 0.75, 0.9, "ceramic", 1), ("master-wc", "toilet", 1, "master-bath", 4.4, 4.98, 5.2, 5.58, 0.0, 0.42, "ceramic", 1),
    ("dressing-wardrobe-long", "wardrobe", 1, "dressing", 5.6, 9.3, 7.2, 7.8, 0.0, 2.3, "furniture", 1), ("dressing-wardrobe-short", "wardrobe", 1, "dressing", 8.7, 9.3, 7.8, 8.9, 0.0, 2.3, "furniture", 0),
    ("master-bed", "bed", 1, "master-bedroom", 6.5, 8.3, 9.0, 11.0, 0.0, 0.45, "furniture", 1), ("master-bench", "bench", 1, "master-bedroom", 6.7, 8.1, 11.3, 11.7, 0.0, 0.45, "furniture", 0), ("master-armchair", "armchair", 1, "master-bedroom", 5.0, 5.8, 12.0, 12.8, 0.0, 0.42, "furniture", 0),
]
PAVED = [
    ("terrain-path", (6.3, 8.0, -9.5, -4.25), 0.0), ("terrain-entrance-step", (5.9, 8.4, -4.25, -3.9), 0.15), ("terrain-entrance-podium", (5.9, 8.4, -3.9, -3.0), VER_TOP), ("terrain-link-path", (8.0, 11.6, -6.0, -4.9), 0.0),
    ("terrain-drive", (11.6, 14.6, -9.5, -3.9), 0.0), ("terrain-service-step", (1.2, 2.8, -1.0, 0.0), 0.14), ("heat-pump-plinth", (-1.35, -0.6, 0.6, 2.0), 0.10),
]


def room_at(storey, x, z):
    """🔎️ The room of a storey that holds a plan point, or the outdoors."""
    for id, _, _, st, ring, *_ in ROOMS:
        if st == storey and sum(1 for k in range(len(ring)) if (ring[k][1] > z) != (ring[k - 1][1] > z) and x < ring[k][0] + (z - ring[k][1]) / (ring[k - 1][1] - ring[k][1]) * (ring[k - 1][0] - ring[k][0])) % 2:
            return id
    return "outside"


def openings(storey):
    """🕳️ Every opening of a storey as one record: the interior doors and passages and the windows, doors and sliding doors of the facades with the rooms they join."""
    ffl = FFL0 if storey == 0 else FFL1
    out = []
    for id, st, axis, c, d0, d1, h, kind, between, hinge, into in INNER:
        if st == storey:
            t0, t1 = next((w[2], w[3]) for w in IWALLS if w[6] == st and w[1] == axis and w[2] < c < w[3])
            out.append({"id": id, "kind": kind, "axis": axis, "c": c, "d0": d0, "d1": d1, "h": h, "sill": 0.0, "between": between, "hinge": hinge, "into": into, "faces": (t0, t1)})
    for key, ops in OPEN.items():
        side, pos = PLANES[key]
        if key.startswith("up") != (storey == 1):
            continue
        sign = 1 if side[1] == "0" else -1
        c = pos + sign * WALL / 2
        for a0, a1, b0, b1, kind, wid in ops:
            m = (a0 + a1) / 2
            at = lambda d: room_at(storey, m, c + d) if side[0] == "z" else room_at(storey, c + d, m)
            inner, outer = at(sign * 0.45), at(-sign * 0.45)
            if kind == "void" or inner == "outside":
                continue
            lkind = "sliding" if kind == "slide" or wid.endswith("terrace-door") else "door" if kind == "door" else "window"
            out.append({"id": wid, "kind": lkind, "axis": side[0], "c": c, "d0": a0, "d1": a1, "h": R(b1 - ffl), "sill": R(max(0.0, b0 - ffl)), "between": (inner, outer), "hinge": HINGE.get(wid), "into": inner if wid in HINGE else None, "faces": tuple(sorted((pos, pos + sign * WALL)))})
    if storey == 1:
        out.append({"id": "loggia-sliding", "kind": "sliding", "axis": "z", "c": LOG_Z - 0.05, "d0": 4.4, "d1": 10.6, "h": R(CEIL1 - FFL1), "sill": 0.0, "between": ("master-bedroom", "loggia"), "hinge": None, "into": None, "faces": (LOG_Z - 0.1, LOG_Z)})
    return out


def swing(d):
    """🌀️ The hinge point of a door on the wall face of the room it opens into and the points of its quarter turn from closed to open."""
    ring = next(r[4] for r in ROOMS if r[0] == d["into"])
    k = 0 if d["axis"] == "x" else 1
    s = 1 if sum(p[k] for p in ring) / len(ring) > d["c"] else -1
    hv, other = (d["d0"], d["d1"]) if d["hinge"] == "start" else (d["d1"], d["d0"])
    face, w, u = d["faces"][1] if s > 0 else d["faces"][0], abs(other - hv), 1 if other > hv else -1
    pt = lambda t: (face + s * w * math.sin(t), hv + u * w * math.cos(t)) if d["axis"] == "x" else (hv + u * w * math.cos(t), face + s * w * math.sin(t))
    return ((face, hv) if d["axis"] == "x" else (hv, face)), [pt(math.pi / 2 * i / 16) for i in range(17)]


def layout(storey):
    """🗺️ The machine-readable floor plan of one storey in the plan frame (x, z minus the plan centre)."""
    p = lambda x, z: [R(x), R(z - ZC)]
    rooms = [{"id": id, "title": title, "use": use, "outline": [p(*q) for q in ccw(ring)], "areaM2": round(abs(shoelace(ring)), 2), **({"ensuiteOf": of} if of else {})} for id, title, use, st, ring, _, of in ROOMS if st == storey]
    ops = []
    for d in openings(storey):
        line = [p(d["c"], d["d0"]), p(d["c"], d["d1"])] if d["axis"] == "x" else [p(d["d0"], d["c"]), p(d["d1"], d["c"])]
        ops.append({"id": d["id"], "kind": d["kind"], "between": list(d["between"]), "line": line, "headM": d["h"], **({"sillM": d["sill"]} if d["sill"] else {}), **({"swing": {"hinge": d["hinge"], "into": d["into"]}} if d["kind"] == "door" else {})})
    fixtures = [{"id": id, "kind": kind, "room": room, "outline": [p(*q) for q in rect(x0, x1, z0, z1)]} for id, kind, st, room, x0, x1, z0, z1, *_ in FIX if st == storey and kind]
    return {"rooms": rooms, "openings": ops, "fixtures": fixtures}


def stair(out, L, id, y0, rise, storey):
    """🪜️ One straight flight of 18 risers along +z between the bridge wall and the stair wall."""
    top = y0 + RISERS * rise
    if L == 3:
        return
    if L == 2:
        prof = [(y0, STAIR_Z0), (top - rise, STAIR_Z1), (top - 0.42, STAIR_Z1), (y0, STAIR_Z0 + 0.45)]
    else:
        prof = [(y0, STAIR_Z0)]
        for i in range(1, RISERS):
            prof += [(y0 + i * rise, STAIR_Z0 + (i - 1) * GOING), (y0 + i * rise, STAIR_Z0 + i * GOING)]
        prof += [(top - 0.42, STAIR_Z1), (y0, STAIR_Z0 + 0.45)]
    out.append(Sol(id, "x", prof, STAIR_X[0], STAIR_X[1], "concrete", "stair", inside=True, ub=storey == 1, noplan=True))


def pipe_path(n):
    """🧡️ The centre line of the orange railing pipe: up from the east parapet, round the balcony tip and down onto the west parapet."""
    rv, rh = RAIL_Y - PAR1, 0.9
    xe, xw, zt, zf = UP[0] + WALL / 2, UP[1] - WALL / 2, UP[3] - WALL / 2, 8.3
    pts = [(xe, PAR1 - 0.05, zf), (xe, PAR1, zf)]
    pts += arc((xe, PAR1, zf + rv), (0, 0, -rv), (0, rv, 0), n)
    pts = [pts[0]] + [(xe, PAR1 + rv * math.sin(t), zf + rv * (1 - math.cos(t))) for t in [math.pi / 2 * i / n for i in range(0, n + 1)]]
    pts.append((xe, RAIL_Y, zt - rh))
    pts += [(xe + rh * (1 - math.cos(t)), RAIL_Y, zt - rh + rh * math.sin(t)) for t in [math.pi / 2 * i / n for i in range(1, n + 1)]]
    pts.append((xw - rh, RAIL_Y, zt))
    pts += [(xw - rh + rh * math.sin(t), RAIL_Y, zt - rh * (1 - math.cos(t))) for t in [math.pi / 2 * i / n for i in range(1, n + 1)]]
    pts.append((xw, RAIL_Y, zf + rv))
    pts += [(xw, PAR1 + rv * math.cos(t), zf + rv * (1 - math.sin(t))) for t in [math.pi / 2 * i / n for i in range(1, n + 1)]]
    pts.append((xw, PAR1 - 0.05, zf))
    return [tuple(R(v) for v in p) for p in pts]


def build(L):
    """🏗️ Every solid of the house at detail level `L` (0 = 1:50, 1 = 1:100, 2 = 1:200, 3 = 1:500)."""
    o = []
    px0, px1, pz0, pz1 = PLOT
    raft = [BAR, ENT]
    shell = (POOL[0] - SHELL, POOL[1] + SHELL, POOL[2] - SHELL, POOL[3] + SHELL)
    cop = (POOL[0] - COPING, POOL[1] + COPING, POOL[2] - COPING, POOL[3] + COPING)
    gravel = [(0.0, 16.0, 8.0, 11.55), (4.0, 11.0, 11.55, POOL_DECK[2]), POOL_DECK]

    def face(r, bottom=False):
        f = (["-u"] if r[0] == px0 else []) + (["+u"] if r[1] == px1 else []) + (["-w"] if r[2] == pz0 else []) + (["+w"] if r[3] == pz1 else []) + (["-v"] if bottom else [])
        return f or None

    o.append(box("terrain-soil-deep", px0, px1, DATUM, POOL_FLOOR - SHELL, pz0, pz1, "soil", "soil", sf=face(PLOT, True), region="terrain"))
    for k, r in enumerate(tile(PLOT, [shell])):
        o.append(box(f"terrain-soil-mid-{k + 1:02d}", r[0], r[1], POOL_FLOOR - SHELL, RAFT[0], r[2], r[3], "soil", "soil", sf=face(r), region="terrain"))
    for k, r in enumerate(tile((px0, px1, -11.0, pz1), raft + [shell])):
        o.append(box(f"terrain-soil-top-{k + 1:02d}", r[0], r[1], RAFT[0], -0.10, r[2], r[3], "soil", "soil", sf=face(r), region="terrain"))
    for k, r in enumerate(tile((px0, px1, -9.5, pz1), raft + gravel + [p[1] for p in PAVED] + [cop])):
        o.append(box(f"terrain-lawn-{k + 1:02d}", r[0], r[1], -0.10, 0.0, r[2], r[3], "lawn", "lawn", sf=face(r), region="terrain"))
    for k, r in enumerate(gravel):
        o.append(box(f"terrain-gravel-{k + 1}", r[0], r[1], -0.10, 0.0, r[2], r[3], "gravel", "gravel", region="terrain"))
    o.append(box("terrain-street", px0, px1, RAFT[0], -0.12, pz0, -11.0, "asphalt", "asphalt", sf=["-u", "+u", "-w"], region="terrain"))
    o.append(box("terrain-sidewalk", px0, px1, -0.10, 0.0, -11.0, -9.5, "paving", "paving", sf=["-u", "+u"], region="terrain"))
    for id, r, top in PAVED:
        o.append(box(id, r[0], r[1], -0.10, top, r[2], r[3], "paving", "paving", region="terrain"))
    o.append(box("pool-floor", shell[0], shell[1], POOL_FLOOR - SHELL, POOL_FLOOR, shell[2], shell[3], "concrete", "pool", buried=True, region="terrain"))
    o.append(plate("pool-walls", rect(shell[0], shell[1], shell[2], shell[3]), POOL_FLOOR, -0.10, "concrete", "pool", holes_xz=[rect(*POOL)], buried=True, region="terrain"))
    o.append(plate("pool-coping", rect(cop[0], cop[1], cop[2], cop[3]), -0.10, COPING_TOP, "stone", "coping", holes_xz=[rect(*POOL)], region="terrain"))
    if L < 2:
        prof = [(POOL[0], POOL_FLOOR)]
        for i in range(4):
            prof += [(POOL[0] + 0.3 * i, -0.38 - 0.28 * i), (POOL[0] + 0.3 * (i + 1), -0.38 - 0.28 * i)]
        prof += [(POOL[0] + 1.2, POOL_FLOOR)]
        o.append(Sol("pool-steps", "z", prof, POOL[2], POOL[3], "concrete", "pool", buried=True, bone="site"))
    o.append(box("pool-water", POOL[0], POOL[1], POOL_FLOOR, WATER, POOL[2], POOL[3], "water", "water", bone="pool-water", region="pool-water", mass=False))
    o.append(box("pool-technology-box", 14.35, 15.15, 0.0, 0.45, 16.3, 17.1, "larch", "step", bone="site", region="veranda"))

    pitch = BOARD + BOARD_GAP
    if L == 0:
        n = int(round((VER_STRIP[3] - VER_STRIP[2]) / pitch))
        z0 = VER_STRIP[2] + 0.004 + n * pitch
        m = int((VER_TONGUE[3] - z0) / pitch)
        k = int((POOL_DECK[3] - POOL_DECK[2] - 0.004) / pitch)
        o.append(box("veranda-boards-strip", VER_STRIP[0], VER_STRIP[1], VER_TOP - BOARD_T, VER_TOP, VER_STRIP[2] + 0.004, VER_STRIP[2] + 0.004 + BOARD, "larch", "deck", bone="site", rep=(n, (0, 0, pitch)), d2=False))
        o.append(box("veranda-boards-tongue", VER_TONGUE[0], VER_TONGUE[1], VER_TOP - BOARD_T, VER_TOP, z0, z0 + BOARD, "larch", "deck", bone="site", rep=(m, (0, 0, pitch)), d2=False))
        o.append(box("veranda-board-closing", VER_TONGUE[0], VER_TONGUE[1], VER_TOP - BOARD_T, VER_TOP, z0 + m * pitch, VER_TONGUE[3], "larch", "deck", bone="site", d2=False))
        o.append(box("pool-deck-boards", POOL_DECK[0], POOL_DECK[1], 0.0, POOL_DECK_TOP, POOL_DECK[2] + 0.004, POOL_DECK[2] + 0.004 + BOARD, "larch", "deck", bone="site", rep=(k, (0, 0, pitch)), d2=False))
        o.append(box("pool-deck-board-closing", POOL_DECK[0], POOL_DECK[1], 0.0, POOL_DECK_TOP, POOL_DECK[2] + 0.004 + k * pitch, POOL_DECK[3], "larch", "deck", bone="site", d2=False))
        o.append(box("veranda-deck-strip", *VER_STRIP[:2], VER_TOP - BOARD_T, VER_TOP, *VER_STRIP[2:], "larch", "deck", bone="site", d3=False))
        o.append(box("veranda-deck-tongue", *VER_TONGUE[:2], VER_TOP - BOARD_T, VER_TOP, *VER_TONGUE[2:], "larch", "deck", bone="site", d3=False))
        o.append(box("pool-deck", *POOL_DECK[:2], 0.0, POOL_DECK_TOP, *POOL_DECK[2:], "larch", "deck", bone="site", d3=False))
        o.append(box("veranda-joists-strip", 0.02, 0.02 + JOIST_W, 0.0, VER_TOP - BOARD_T, VER_STRIP[2], VER_STRIP[3], "larch", "joist", bone="site", rep=(27, (0.612, 0, 0))))
        o.append(box("veranda-joists-tongue", 4.02, 4.02 + JOIST_W, 0.0, VER_TOP - BOARD_T, VER_TONGUE[2], VER_TONGUE[3], "larch", "joist", bone="site", rep=(12, (0.628, 0, 0))))
        for nm, a in (("strip", VER_STRIP), ("tongue", VER_TONGUE)):
            o.append(box(f"veranda-block-{nm}", *a[:2], 0.0, VER_TOP, *a[2:], "larch", "deck", bone="site", d2=False, d3=False, th=True, region="veranda"))
        o.append(box("pool-deck-block", *POOL_DECK[:2], 0.0, POOL_DECK_TOP, *POOL_DECK[2:], "larch", "deck", bone="site", d2=False, d3=False, th=True, region="veranda"))
    else:
        o.append(box("veranda-deck-strip", *VER_STRIP[:2], 0.0, VER_TOP, *VER_STRIP[2:], "larch", "deck", bone="site", region="veranda"))
        o.append(box("veranda-deck-tongue", *VER_TONGUE[:2], 0.0, VER_TOP, *VER_TONGUE[2:], "larch", "deck", bone="site", region="veranda"))
        o.append(box("pool-deck", *POOL_DECK[:2], 0.0, POOL_DECK_TOP, *POOL_DECK[2:], "larch", "deck", bone="site", region="veranda", sheet=L == 3))
    o.append(box("veranda-step-east", 0.0, 4.0, 0.0, 0.14, 11.2, 11.55, "larch", "step", bone="site", region="veranda"))
    o.append(box("veranda-step-west", 11.0, 16.0, 0.0, 0.14, 11.2, 11.55, "larch", "step", bone="site", region="veranda"))
    o.append(box("veranda-step-pool", 4.0, 11.0, 0.0, 0.14, VER_TONGUE[3], POOL_DECK[2], "larch", "step", bone="site", region="veranda"))

    t = WALL - CORE if L < 2 else WALL
    yp0, yp1 = (PAR0 - COPE, PAR1 - COPE) if L < 2 else (PAR0, PAR1)
    y0, S, m = RAFT[1], SOFFIT, SOFFIT if L == 0 else CEIL0
    reg = {"z0": "wall-north", "z1": "wall-south", "x0": "wall-east", "x1": "wall-west"}
    side = lambda u: [(-7 + u, S), (-3 + u, S), (-3 + u, y0), (0, y0), (0, S), (u, S), (u, SLAB1[1]), (8 - u, SLAB1[1]), (8 - u, S), (15 - u, S), (15 - u, yp1), (-7 + u, yp1)]
    rings = {
        "bar-s": lambda u: [(0, y0), (16, y0), (16, yp0), (11, yp0), (11, S), (11 - u, S), (11 - u, m), (4 + u, m), (4 + u, S), (4, S), (4, yp0), (0, yp0)],
        "bar-ne": lambda u: [(0, y0), (4 + u, y0), (4 + u, S), (4, S), (4, yp0), (0, yp0)],
        "bar-nw": lambda u: [(11 - u, y0), (16, y0), (16, yp0), (11, yp0), (11, S), (11 - u, S)],
        "bar-e": lambda u: rect(u, 8 - u, y0, yp0), "bar-w": lambda u: rect(u, 8 - u, y0, yp0),
        "ent-n": lambda u: [(4, y0), (11, y0), (11, S), (11 - u, S), (11 - u, m), (4 + u, m), (4 + u, S), (4, S)],
        "up-n": lambda u: rect(4, 11, S, yp1), "up-s": lambda u: rect(4, 11, S, yp1), "up-e": side, "up-w": side,
    }
    names = {"bar-s": "bar-wall-south", "bar-ne": "bar-wall-north-east", "bar-nw": "bar-wall-north-west", "bar-e": "bar-wall-east", "bar-w": "bar-wall-west", "ent-n": "entrance-wall-north", "up-n": "upper-wall-north", "up-s": "upper-wall-south", "up-e": "upper-wall-east", "up-w": "upper-wall-west"}
    for key, ring in rings.items():
        sd, pos = PLANES[key]
        skin(o, L, names[key], sd, pos, ring, OPEN[key], reg[sd], ub=key.startswith("up"))
    for key, a0, a1, e0, e1 in (("bar-s", 0, 16, "O", "O"), ("bar-e", 0, 8, "B", "B"), ("bar-w", 0, 8, "B", "B"), ("bar-ne", 0, 4, "O", "o"), ("bar-nw", 11, 16, "o", "O"), ("ent-n", 4, 11, "O", "O")):
        run(o, L, names[key], *PLANES[key], a0, a1, y0, CEIL0, OPEN[key], e0, e1)
    run(o, L, "entrance-wall-east", "x0", 4.0, -3, 0, y0, CEIL0, (), "B", "b")
    run(o, L, "entrance-wall-west", "x1", 11.0, -3, 0, y0, CEIL0, (), "B", "b")
    for nm, xa, xb, ea, eb in (("east", 0, 4, "O", "-"), ("west", 11, 16, "-", "O")):
        run(o, L, f"parapet-ground-{nm}-south", "z1", 8.0, xa, xb, CEIL0, yp0, (), ea, eb, yc=(SLAB1[1], yp0))
        run(o, L, f"parapet-ground-{nm}-north", "z0", 0.0, xa, xb, CEIL0, yp0, (), ea, eb, yc=(SLAB1[1], yp0))
        run(o, L, f"parapet-ground-{nm}-end", "x0" if nm == "east" else "x1", 0.0 if nm == "east" else 16.0, 0, 8, CEIL0, yp0, (), "B", "B", yc=(SLAB1[1], yp0))
    for nm, key in (("east", "up-e"), ("west", "up-w")):
        run(o, L, names[key], *PLANES[key], -7, 15, SLAB1[1], yp1, OPEN[key], "B", "B", ub=True, only="insulation")
        run(o, L, names[key], *PLANES[key], -7, 15, SLAB1[1], CEIL1, OPEN[key], "B", "O", ub=True, only="core")
        run(o, L, f"upper-edge-{nm}-street", *PLANES[key], -7, 0.2, CEIL0, SLAB1[1], (), "B", "-", ub=True, only="insulation")
        run(o, L, f"upper-edge-{nm}-garden", *PLANES[key], 7.8, 15, CEIL0, SLAB1[1], (), "-", "B", ub=True, only="insulation")
    run(o, L, names["up-n"], *PLANES["up-n"], 4, 11, CEIL0, yp1, OPEN["up-n"], "O", "O", ub=True, yc=(SLAB1[1], CEIL1))
    run(o, L, names["up-s"], *PLANES["up-s"], 4, 11, CEIL0, yp1, OPEN["up-s"], "O", "O", ub=True, only="insulation")
    for key, ops in OPEN.items():
        sd, pos = PLANES[key]
        for a0, a1, b0, b1, kind, wid in ops:
            if kind == "slide":
                mid = (a0 + a1) / 2
                glazing(o, L, f"{wid}-fixed", sd, pos, a0, mid, b0, b1, depth=0.10)
                glazing(o, L, f"{wid}-panel", sd, pos, mid - 0.06, a1, b0, b1, bone="sliding-door" if wid == "dining-sliding" else "house", depth=0.18 if L == 0 else 0.10 + (GLASS_T if L < 3 else 0.10))
            elif kind != "void":
                glazing(o, L, wid, sd, pos, a0, a1, b0, b1, kind=kind, ub=key.startswith("up"))

    cross = [(t, t), (4 + t, t), (4 + t, -7 + t), (11 - t, -7 + t), (11 - t, t), (16 - t, t), (16 - t, 8 - t), (11 - t, 8 - t), (11 - t, 15 - t), (4 + t, 15 - t), (4 + t, 8 - t), (t, 8 - t)]
    well = rect(STAIR_X[0], STAIR_X[1], WELL_Z0, STAIR_Z1)
    notch = lambda z1: [(4.4, -6.6), (10.6, -6.6), (10.6, WELL_Z0), (STAIR_X[0], WELL_Z0), (STAIR_X[0], STAIR_Z1), (10.6, STAIR_Z1), (10.6, z1), (4.4, z1)]
    gt = GLASS_T if L < 3 else 0.10
    zin = LOG_Z - 2 * gt - 0.014
    o.append(plate("raft", [(0, 0), (4, 0), (4, -3), (11, -3), (11, 0), (16, 0), (16, 8), (0, 8)], RAFT[0], RAFT[1], "concrete", "raft", buried=True, region="terrain", bone="house"))
    o.append(plate("slab-upper", cross, *SLAB1, "concrete", "slab", holes_xz=[well], ub=True, cg="rc"))
    o.append(plate("floor-ground", [(0.4, 0.4), (4.4, 0.4), (4.4, -2.6), (10.6, -2.6), (10.6, 0.4), (15.6, 0.4), (15.6, 7.6), (0.4, 7.6)], RAFT[1], FFL0, "screed", "floor", inside=True))
    o.append(plate("floor-upper", notch(zin), SLAB1[1], FFL1, "screed", "floor", inside=True, ub=True))
    o.append(plate("roof-upper-slab", rect(4 + t, 11 - t, -7 + t, 15 - t), *ROOF_RC, "concrete", "slab", holes_xz=[well], ub=True, cg="rc"))
    o.append(plate("roof-upper-deck", notch(14.6), ROOF_RC[1], DECK1, "roofing", "roof", region="roof", ub=True))
    o.append(box("roof-ground-east", 0.4, 4.0, SLAB1[1], GROOF, 0.4, 7.6, "roofing", "roof", region="roof"))
    o.append(box("roof-ground-west", 11.0, 15.6, SLAB1[1], GROOF, 0.4, 7.6, "roofing", "roof", region="roof"))
    if L < 2:
        o.append(plate("parapet-upper", rect(4.2, 10.8, -6.8, 14.8), ROOF_RC[1], yp1, "concrete", "parapet", holes_xz=[rect(4.4, 10.6, -6.6, 14.6)], ub=True, cg="rc"))
        o.append(plate("coping-upper", rect(*UP), yp1, PAR1, "steel", "cope", holes_xz=[rect(4.4, 10.6, -6.6, 14.6)], region="roof", ub=True))
        o.append(plate("coping-ground-east", [(0, 0), (4, 0), (4, 0.4), (0.4, 0.4), (0.4, 7.6), (4, 7.6), (4, 8), (0, 8)], yp0, PAR0, "steel", "cope", region="roof"))
        o.append(plate("coping-ground-west", [(11, 0), (16, 0), (16, 8), (11, 8), (11, 7.6), (15.6, 7.6), (15.6, 0.4), (11, 0.4)], yp0, PAR0, "steel", "cope", region="roof"))
    if L == 0:
        for nm, z0, z1 in (("garden", 8 - RENDER, 15 - RENDER), ("street", -7 + RENDER, -3 + RENDER)):
            o.append(box(f"soffit-{nm}-render", 4 + RENDER, 11 - RENDER, S, S + RENDER, z0, z1, "render", "render", region="soffit", ub=True, cg="render"))
            o.append(box(f"soffit-{nm}", 4 + RENDER, 11 - RENDER, S + RENDER, CEIL0, z0, z1, "mineral-wool", "soffit", ub=True, cg="ins"))
    else:
        o.append(box("soffit-garden", 4 + t, 11 - t, S, CEIL0, 8.0, 15 - t, "mineral-wool", "soffit", region="soffit", ub=True, cg="ins"))
        o.append(box("soffit-street", 4 + t, 11 - t, S, CEIL0, -7 + t, -3.0, "mineral-wool", "soffit", region="soffit", ub=True, cg="ins"))
    if L < 3:
        o.append(box("loggia-deck", 4.4, 10.6, SLAB1[1], LOG_FLOOR, zin, 15 - t, "larch", "deck", region="veranda", ub=True))
    for k, (id, bone) in enumerate((("loggia-glass-east", "house"), ("loggia-door-glass", "loggia-door"), ("loggia-glass-west", "house"))):
        z1 = LOG_Z if k != 1 else LOG_Z - gt - 0.014
        o.append(Sol(id, "z", rect(*LOG_PANES[k], LOG_FLOOR if L < 3 else SLAB1[1], CEIL1), z1 - gt, z1, "glass", "glass", bone=bone, ub=bone == "house", region="glazing"))
    g = RAIL_GLASS / 2
    sheet = lambda id, ax, prof, c, ub=True: o.append(Sol(id, ax, prof, c - g, c + g, "safety-glass", "railglass", sheet=True, region="railing-glass", ub=ub))
    sheet("loggia-railing", "z", rect(4.4, 10.6, SLAB1[1], LOG_FLOOR + 1.10), LOG_RAIL_Z + g)

    hx0, hx1, hz0, hz1 = HH
    if L < 3:
        o.append(plate("stair-house-curb", rect(hx0, hx1, hz0, hz1), DECK1, HH_CURB, "concrete", "curb", holes_xz=[rect(hx0 + 0.1, hx1 - 0.1, hz0 + 0.1, hz1 - 0.1)], region="roof", ub=True))
        pane = lambda id, ax, prof, lo: o.append(Sol(id, ax, prof, lo, lo + gt, "glass", "glass", region="glazing", ub=True))
        pane("stair-house-glass-east", "x", rect(HH_CURB, HH_TOP, hz0, hz1), hx0)
        pane("stair-house-glass-west", "x", rect(HH_CURB, HH_TOP, hz0 + gt, hz1 - gt), hx1 - gt)
        pane("stair-house-glass-north", "z", rect(hx0 + gt, hx1, HH_CURB, HH_TOP), hz0)
        pane("stair-house-door", "z", rect(hx0 + gt, hx1, HH_CURB, HH_TOP), hz1 - gt)
    else:
        o.append(box("stair-house-glass", hx0, hx1, DECK1, HH_TOP, hz0, hz1, "glass", "glass", region="glazing", ub=True))
    o.append(plate("stair-house-roof", rect(hx0 - 0.1, hx1 + 0.1, hz0 - 0.1, hz1 + 0.1), HH_TOP, HH_ROOF, "frame", "canopy", region="roof", ub=True))

    if L < 3:
        for id, ax, t0, t1, a0, a1, st, mat in IWALLS:
            iwall(o, id, ax, t0, t1, a0, a1, st, [(d[4], d[5], d[6]) for d in INNER if d[1] == st and d[2] == ax and t0 < d[3] < t1], mat)
        if L < 2:
            for id, st, ax, c, d0, d1, h, kind, *_ in INNER:
                if kind != "passage":
                    ffl = FFL0 if st == 0 else FFL1
                    prof = rect(ffl + 0.01, ffl + h, d0, d1) if ax == "x" else rect(d0, d1, ffl + 0.01, ffl + h)
                    o.append(Sol(f"{id}-leaf", ax, prof, c - 0.0225, c + 0.0225, "furniture", "door", inside=True, ub=st == 1, noplan=True))
    stair(o, L, "stair-ground", FFL0, RISE0, 0)
    stair(o, L, "stair-upper", FFL1, RISE1, 1)
    if L < 2:
        for id, kind, st, room, x0, x1, z0, z1, h0, h1, mat, keep in FIX:
            if L == 0 or keep:
                ffl = FFL0 if st == 0 else FFL1
                o.append(box(id, x0, x1, ffl + h0, ffl + h1, z0, z1, mat, "furn", inside=True, ub=st == 1))
                if kind == "basin":
                    o.append(box(f"{id}-base", x0 + 0.05, x1 - 0.05, ffl, ffl + h0, z0 + 0.05, z1 - 0.05, "furniture", "furn", inside=True, ub=st == 1))
    o.append(box("heat-pump-unit", -1.25, -0.7, 0.10, 1.0, 0.7, 1.9, "unit", "unit", region="heat-pump"))

    n = {0: 10, 1: 8, 2: 5, 3: 3}[L]
    o.append(Pipe("orange-pipe", pipe_path(n), PIPE_R, "steel-pure-orange", "pipe", region="pipe"))
    xe, xw, zt = UP[0] + WALL / 2, UP[1] - WALL / 2, UP[3] - WALL / 2
    if L < 3:
        k = 0
        for x in (xe, xw):
            for z in (9.03 + (RAIL_Y - PAR1 - 0.73), 10.6, 12.2, 13.9):
                k += 1
                o.append(Cap(f"pipe-post-{k:02d}", (x, PAR1 + POST_D / 2 - 0.01, z), (x, RAIL_Y - 0.03, z), POST_D / 2, "steel-pure-orange", "post", region="pipe"))
        for x in (5.1, 7.5, 9.9):
            k += 1
            o.append(Cap(f"pipe-post-{k:02d}", (x, PAR1 + POST_D / 2 - 0.01, zt), (x, RAIL_Y - 0.03, zt), POST_D / 2, "steel-pure-orange", "post", region="pipe"))
    rtop = RAIL_Y - PIPE_R
    sheet("balcony-glass-east", "x", rect(PAR1, rtop, 9.2, UP[3] - WALL), xe)
    sheet("balcony-glass-west", "x", rect(PAR1, rtop, 9.2, UP[3] - WALL), xw)
    sheet("balcony-glass-tip", "z", rect(UP[0] + WALL, UP[1] - WALL, PAR1, rtop), zt)
    sheet("terrace-glass-east", "x", rect(PAR1, DECK1 + 1.10, hz0, 8.2), xe)
    sheet("terrace-glass-west", "x", rect(PAR1, DECK1 + 1.10, hz1, 8.2), xw)
    sheet("terrace-glass-end", "z", rect(UP[0] + WALL, hx0, DECK1, DECK1 + 1.10), hz0 + g)
    for nm, xa, xb, xo in (("east", 0.2, 4.0, 0.2), ("west", 11.0, 15.8, 15.8)):
        sheet(f"{nm}-terrace-glass-north", "z", rect(xa, xb, PAR0, GROOF + GUARD), 0.2, False)
        sheet(f"{nm}-terrace-glass-south", "z", rect(xa, xb, PAR0, GROOF + GUARD), 7.8, False)
        sheet(f"{nm}-terrace-glass-end", "x", rect(PAR0, GROOF + GUARD, 0.2 + g, 7.8 - g), xo, False)

    sx, sy, sz = SWING
    seat_t = 0.04 if L < 3 else 0.10
    o.append(box("swing-seat-board", sx - 0.09, sx + 0.09, sy - SWING_L, sy - SWING_L + seat_t, sz - 0.25, sz + 0.25, "larch", "swing", bone="swing-seat"))
    for id, z in (("swing-rope-near", sz - 0.21), ("swing-rope-far", sz + 0.21)):
        o.append(Cap(id, (sx, sy, z), (sx, sy - SWING_L + seat_t / 2, z), ROPE_D / 2, "rope", "swing", bone="swing-seat", slender=True))
    return o


def frames(pts):
    """🧭️ Unit quaternions (x, y, z, w) that turn +z into the path tangent at every point, carried along the path without twist."""
    def turn(u, v):
        c = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        w = 1 + sum(a * b for a, b in zip(u, v))
        n = math.sqrt(sum(a * a for a in c) + w * w)
        return (c[0] / n, c[1] / n, c[2] / n, w / n) if n > 1e-9 else (0.0, 1.0, 0.0, 0.0)

    def mul(a, b):
        return (a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2])

    tans = []
    for k in range(len(pts)):
        d = [b - a for a, b in zip(pts[max(k - 1, 0)], pts[min(k + 1, len(pts) - 1)])]
        n = math.sqrt(sum(v * v for v in d))
        tans.append(tuple(v / n for v in d))
    q = turn((0.0, 0.0, 1.0), tans[0])
    out = [q]
    for a, b in zip(tans, tans[1:]):
        q = mul(turn(a, b), q)
        out.append(q)
    return [[round(v + 0.0, 6) for v in q] for q in out]


def local(bone, p):
    """🦴️ A world point in the rest frame of its bone."""
    ox, oy, oz = BONES[bone]
    if bone == "swing-seat":
        return (R(-(p[1] - oy)), R(p[0] - ox), R(p[2] - oz))
    return (R(p[0] - ox), R(p[1] - oy), R(p[2] - oz))


def solid_json(s):
    """🧊️ The volume solid of one model object."""
    base = {"id": s.id, "bone": s.bone, "material": s.mat, "role": CAT[s.cat][0], "tone": s.tone}
    if isinstance(s, Pipe):
        at = [local(s.bone, p) for p in s.pts]
        return {**base, "kind": "loft", "sections": [{"at": list(p), "rx": R(s.r), "ry": R(s.r), "rotation": q} for p, q in zip(at, frames(at))], "capStart": True, "capEnd": True}
    if isinstance(s, Cap):
        return {**base, "kind": "capsule", "p0": list(local(s.bone, s.p0)), "p1": list(local(s.bone, s.p1)), "r0": s.r, "r1": s.r, **({"slender": True} if s.slender else {})}
    ox, oy, oz = BONES[s.bone]
    extra = {}
    if s.sheet:
        extra["sheet"] = True
    if s.sf:
        extra["sectionFaces"] = s.sf
    if s.rep:
        extra["repeat"] = {"count": s.rep[0], "translation": [R(v) for v in s.rep[1]]}
    if s.isbox:
        b = s.bb
        size = [b["x"][1] - b["x"][0], b["y"][1] - b["y"][0], b["z"][1] - b["z"][0]]
        centre = local(s.bone, tuple((b[k][0] + b[k][1]) / 2 for k in "xyz"))
        if s.bone == "swing-seat":
            size = [size[1], size[0], size[2]]
        return {**base, "kind": "box", "size": [R(v) for v in size], "transform": {"translation": list(centre)}, **extra}
    off = {"x": (oy, oz, ox), "y": (oz, ox, oy), "z": (ox, oy, oz)}[s.axis]
    ring = lambda r: [[R(a - off[0]), R(b - off[1])] for a, b in ccw(r)]
    out = {**base, "kind": "extrude", "profile": ring(s.prof), "plane": {"x": "yz", "y": "zx", "z": "xy"}[s.axis], "from": R(s.lo - off[2]), "to": R(s.hi - off[2]), **extra}
    if s.holes:
        out["holes"] = [ring(h) for h in s.holes]
    return out


VIEW = {"elevation": ("z", "x", "y"), "front": ("x", "z", "y"), "plan": ("y", "x", "z")}


def paper(vp, bone, pts):
    """📄️ Paper points of a view in the frame the shapes of a bone are authored in."""
    if vp == "elevation":
        ox, oy, _ = BONES[bone]
        return [[R(a - ox), R(b - oy)] for a, b in pts]
    if vp == "front":
        return [[R(a - ZC), R(b)] for a, b in pts]
    return [[R(a), R(b - ZC)] for a, b in pts]


def face(s, vp):
    """🎭️ The rings of a prism seen along its own axis, in paper axes."""
    d, pa, pb = VIEW[vp]
    n1 = {"x": "y", "y": "z", "z": "x"}[s.axis]
    swap = n1 != pa
    return [[(q, p) if swap else (p, q) for p, q in ring] for ring in [s.prof] + s.holes]


def shape_of(sid, s, vp, L, rings=None, rc=None, cut=False, zrank=0.0):
    """✏️ One 2D shape for a face (rings) or a rectangle `rc` = (a0, b0, a1, b1) of a solid."""
    den = SCALES[L]
    role, hatch, _ = CAT[s.cat]
    role = {"ground": "body" if s.cat == "soil" or vp != "plan" else "detail"}.get(role, role)
    sh = {"id": sid, "bone": s.bone, "role": role, "z": zrank, "filled": True, "tone": s.tone, "material": s.mat}
    if s.region:
        sh["region"] = s.region
    if cut:
        sh["cut"] = True
        sh["penMm"] = CUT_PEN[den]
        if hatch and (L < 2 or hatch == "soil"):
            sh["hatch"] = hatch
        elif hatch:
            sh["tone"] = 0.25
    if rc is not None:
        a0, b0, a1, b1 = rc
        w, h = a1 - a0, b1 - b0
        if min(w, h) < THIN[den]:
            if max(w, h) < THIN[den]:
                return None
            pen = max(R(min(w, h) * 1000 / den), 0.13)
            pts = [(a0, (b0 + b1) / 2), (a1, (b0 + b1) / 2)] if w > h else [((a0 + a1) / 2, b0), ((a0 + a1) / 2, b1)]
            sh.update({"filled": False, "penMm": pen, "kind": "poly", "points": paper(vp, s.bone, pts), "closed": False})
            sh.pop("hatch", None)
            return sh
        p = paper(vp, s.bone, [(a0, b0)])[0]
        sh.update({"kind": "rect", "x": p[0], "y": p[1], "w": R(w), "h": R(h)})
        return sh
    if len(rings) == 1:
        sh.update({"kind": "poly", "points": paper(vp, s.bone, rings[0]), "closed": True})
    else:
        sh.update({"kind": "path", "d": " ".join("M " + " L ".join(f"{p[0]} {p[1]}" for p in paper(vp, s.bone, ring)) + " Z" for ring in rings)})
    return sh


def beyond(s, vp, c, near_low):
    """🔭️ The extent, across the prism axis and the view axis, of the part of a prism that lies beyond a cut plane."""
    d = VIEW[vp][0]
    n1, n2 = {"x": ("y", "z"), "y": ("z", "x"), "z": ("x", "y")}[s.axis]
    idx = 0 if n1 == d else 1
    vals = []
    ring = s.prof
    for k, p in enumerate(ring):
        q = ring[(k + 1) % len(ring)]
        if (p[idx] >= c) == near_low or abs(p[idx] - c) < 1e-9:
            vals.append(p[1 - idx])
        if (p[idx] - c) * (q[idx] - c) < 0:
            t = (c - p[idx]) / (q[idx] - p[idx])
            vals.append(p[1 - idx] + t * (q[1 - idx] - p[1 - idx]))
    return (min(vals), max(vals)) if vals and max(vals) - min(vals) > 1e-6 else None


def cut_rects(s, vp, c):
    """🔪️ The rectangles a plane across the view axis cuts out of a prism that does not run along that axis."""
    d, pa, pb = VIEW[vp]
    n1, n2 = {"x": ("y", "z"), "y": ("z", "x"), "z": ("x", "y")}[s.axis]
    idx = 0 if n1 == d else 1
    e = n2 if idx == 0 else n1
    vals = sorted(v for ring in [s.prof] + s.holes for v in crossings(ring, idx, c))
    out = []
    for k in range(0, len(vals) - 1, 2):
        span = {e: (vals[k], vals[k + 1]), s.axis: (s.lo, s.hi)}
        if vals[k + 1] - vals[k] > 1e-6:
            out.append((span[pa][0], span[pb][0], span[pa][1], span[pb][1]))
    return out


def draw(objs, vp, L, facing="forward", cut=None, keep=lambda s: True, members=True, clip=None):
    """🖼️ The shapes of one view of the model: everything beyond the cut plane in painter's order, the cut faces on top."""
    den = SCALES[L]
    d, pa, pb = VIEW[vp]
    fwd_near_low = {"elevation": True, "front": False, "plan": False}[vp]
    near_low = fwd_near_low if facing == "forward" else not fwd_near_low
    items, cuts, groups, cgroups = [], [], {}, {}
    for s in objs:
        if not keep(s):
            continue
        if isinstance(s, Sol) and ((s.noplan and vp == "plan" and cut is not None) or (s.hid and cut is None)):
            continue
        if isinstance(s, (Cap, Pipe)):
            segs = [(s.p0, s.p1)] if isinstance(s, Cap) else list(zip(s.pts[:-1], s.pts[1:]))
            ax = "xyz".index(d)
            lo, hi = min(min(p[ax], q[ax]) for p, q in segs), max(max(p[ax], q[ax]) for p, q in segs)
            if cut is not None and ((near_low and hi <= cut) or (not near_low and lo >= cut)):
                continue
            pr = lambda p: (p["xyz".index(pa)], p["xyz".index(pb)])
            depth = lo if near_low else -hi
            role = CAT[s.cat][0]
            base = {"bone": s.bone, "role": role, "tone": s.tone, "material": s.mat, **({"region": s.region} if s.region else {})}
            if s.bone == "swing-seat":
                if members:
                    items.append((depth, {**base, "id": s.id, "filled": L < 2, "kind": "member", "from": dict(zip("xyz", local(s.bone, s.p0))), "to": dict(zip("xyz", local(s.bone, s.p1))), "section": {"kind": "circle", "d": 2 * s.r}}))
                continue
            if 2 * s.r >= THIN[den] and L < 2:
                for k, (p, q) in enumerate(segs):
                    a, b = pr(p), pr(q)
                    if math.dist(a, b) < 1e-6:
                        items.append((depth, {**base, "id": f"{s.id}-{k:02d}", "filled": True, "kind": "ellipse", "cx": paper(vp, s.bone, [a])[0][0], "cy": paper(vp, s.bone, [a])[0][1], "rx": R(s.r), "ry": R(s.r)}))
                    else:
                        (x0, y0), (x1, y1) = paper(vp, s.bone, [a, b])
                        items.append((depth, {**base, "id": f"{s.id}-{k:02d}", "filled": True, "kind": "capsule", "x0": x0, "y0": y0, "x1": x1, "y1": y1, "r0": R(s.r), "r1": R(s.r)}))
            else:
                pts = [pr(segs[0][0])] + [pr(q) for _, q in segs]
                clean = [pts[0]] + [p for k, p in enumerate(pts[1:]) if math.dist(p, pts[k]) > 1e-6]
                if len(clean) > 1:
                    items.append((depth, {**base, "id": s.id, "filled": False, "penMm": max(R(2 * s.r * 1000 / den), 0.18), "kind": "poly", "points": paper(vp, s.bone, clean), "closed": False}))
            continue
        if not s.d2 or (cut is None and vp != "plan" and s.bb["y"][1] <= 1e-9 and not (CAT[s.cat][0] == "ground" and s.bone == "site")):
            if s.d2 and s.region == "pool-water":
                level = [(s.bb[pa][0], s.bb["y"][1]), (s.bb[pa][1], s.bb["y"][1])]
                items.append((-1e9, {"id": s.id, "bone": s.bone, "role": "texture", "filled": False, "tone": 0.3, "penMm": PENS[den]["texture"], "region": s.region, "kind": "poly", "points": paper(vp, s.bone, level), "closed": False}))
            continue
        lo, hi = s.bb[d]
        if cut is not None and ((near_low and hi <= cut + 1e-9) or (not near_low and lo >= cut - 1e-9)):
            continue
        crossing = cut is not None and lo < cut < hi
        if s.hid == 2 and not crossing:
            continue
        depth = (max(lo, cut) if crossing else lo) if near_low else -(min(hi, cut) if crossing else hi)
        if s.bone == "swing-seat":
            if members:
                b = s.bb
                c0 = local(s.bone, (b["x"][0], (b["y"][0] + b["y"][1]) / 2, (b["z"][0] + b["z"][1]) / 2))
                c1 = local(s.bone, (b["x"][1], (b["y"][0] + b["y"][1]) / 2, (b["z"][0] + b["z"][1]) / 2))
                items.append((depth, {"id": s.id, "bone": s.bone, "role": "detail", "tone": s.tone, "material": s.mat, "filled": True, "kind": "member", "from": dict(zip("xyz", c0)), "to": dict(zip("xyz", c1)), "section": {"kind": "rect", "w": R(b["z"][1] - b["z"][0]), "h": R(b["y"][1] - b["y"][0])}}))
            continue
        rc = (s.bb[pa][0], s.bb[pb][0], s.bb[pa][1], s.bb[pb][1])
        if crossing and s.axis != d:
            span = beyond(s, vp, cut, near_low)
            if span is None:
                continue
            rc = (span[0], rc[1], span[1], rc[3]) if pa != s.axis else (rc[0], span[0], rc[2], span[1])
        if crossing:
            pieces = [("f", face(s, vp))] if s.axis == d else [("r", r) for r in cut_rects(s, vp, cut)]
            for k, (kind, g) in enumerate(pieces):
                if (s.cg or s.ug) and kind == "r":
                    cgroups.setdefault(s.cg or s.ug, (s, []))[1].append(g)
                else:
                    cuts.append(shape_of(f"{s.id}-cut-{k + 1}" if len(pieces) > 1 else f"{s.id}-cut", s, vp, L, rings=g if kind == "f" else None, rc=g if kind == "r" else None, cut=True))
            if s.axis == d:
                continue
        if clip and s.isbox and s.bone == "site":
            rc = (max(rc[0], clip[0]), max(rc[1], clip[2]), min(rc[2], clip[1]), min(rc[3], clip[3]))
            if rc[0] >= rc[2] or rc[1] >= rc[3]:
                continue
        ug = "soil" if vp != "plan" and CAT[s.cat][0] == "ground" and cut is None and s.bone == "site" else s.ug
        if ug:
            groups.setdefault(ug, (s, [], []))
            groups[ug][1].append(rc)
            groups[ug][2].append(depth)
            continue
        if s.axis == d and not s.isbox:
            items.append((depth, shape_of(s.id, s, vp, L, rings=face(s, vp))))
        else:
            items.append((depth, shape_of(s.id, s, vp, L, rc=rc)))
    for ug, (s, rcs, depths) in groups.items():
        items.append((max(depths) if ug in ("soil", "lawn", "gravel", "floor") else min(depths), shape_of(f"{ug}-union", s, vp, L, rings=union_loops(rcs))))
    for ug, (s, rcs) in cgroups.items():
        cuts.append(shape_of(f"{ug}-cut", s, vp, L, rings=union_loops(rcs), cut=True))
    items = [(dp, sh) for dp, sh in items if sh is not None]
    items.sort(key=lambda t: -t[0])
    out = []
    for rank, (_, sh) in enumerate(items):
        sh.setdefault("z", 0)
        sh["z"] = rank
        out.append(sh)
    for sh in cuts:
        if sh is not None:
            sh["z"] = len(items) + 1
            out.append(sh)
    return out


def stroke(id, pts, vp, L, role="detail", pen=None, z=9000, closed=False, tone=0.0):
    """🖊️ An annotation stroke on the site bone."""
    sh = {"id": id, "bone": "site", "role": role, "z": z, "filled": False, "tone": tone, "kind": "poly", "points": paper(vp, "site", pts) if vp != "elevation" else [[R(a), R(b)] for a, b in pts], "closed": closed}
    if pen:
        sh["penMm"] = pen
    return sh


def text_mm(L):
    """🔠️ The paper height of drawing text at a scale in millimetres."""
    return (1.8, 1.8, 1.2, 1.4)[L]


def label(id, x, y, en, de=None, L=0, anchor="middle", vp="plan", bold=False, size=None, turn=0):
    """🔤️ A `text` shape of a drawing at a world point of its view; figures get the German decimal comma."""
    px, py = paper(vp, "site", [(x, y)])[0] if vp != "elevation" else (R(x), R(y))
    t = {"id": f"text-{id}", "kind": "text", "x": px, "y": py, "text": T(en, en.replace(".", ",") if de is None else de), "sizeMm": text_mm(L) if size is None else size, "anchor": anchor}
    if bold:
        t["weight"] = "bold"
    if turn:
        t["rotationDeg"] = turn
    return t


def level_text(y):
    """📶️ The figure of a level above the finished ground floor: metres with sign and two decimals."""
    return "±0.00" if abs(y - FFL0) < 1e-9 else f"{y - FFL0:+.2f}".replace("-", "−")


def figure(v, L):
    """📏️ A dimension figure in metres: two decimals at 1:50 and 1:100, shortest form at 1:200 and 1:500."""
    return f"{v:.2f}" if L < 2 else f"{round(v, 2):g}"


OUTDOOR = [("veranda", T("Veranda", "Veranda"), 13.5, 9.6, (VER_STRIP[1] - VER_STRIP[0]) * (VER_STRIP[3] - VER_STRIP[2]) + (VER_TONGUE[1] - VER_TONGUE[0]) * (VER_TONGUE[3] - VER_TONGUE[2])), ("pool-deck", T("Pool deck", "Pooldeck"), 4.2, 14.75, (POOL_DECK[1] - POOL_DECK[0]) * (POOL_DECK[3] - POOL_DECK[2])), ("pool", T("Pool", "Pool"), 8.0, 18.1, (POOL[1] - POOL[0]) * (POOL[3] - POOL[2]))]


def plan_texts(L, storey, site=False):
    """🏷️ The lettering of a plan: room names with areas, outdoor areas, finished levels and the north letter."""
    den = SCALES[L]
    h = text_mm(L) * den / 1000
    out = []

    def room(id, title, x, z, area):
        out.append(label(f"{id}-name", x, z + 0.25 * h, title["en"], title["de"], L))
        out.append(label(f"{id}-area", x, z - 1.1 * h, f"{area:.2f} m²", None, L, size=max(1.0, text_mm(L) - 0.3)))

    def level(id, x, z, y):
        out.append(label(f"level-{id}", x, z, level_text(y), None, L, bold=True))

    if storey is not None:
        for id, title, use, st, ring, at, _ in ROOMS:
            if st == storey and L < 2:
                room(id, title, *at, round(abs(shoelace(ring)), 2))
            elif st == storey and L == 2 and abs(shoelace(ring)) >= 10:
                out.append(label(f"{id}-name", at[0], at[1] - 0.4 * h, title["en"], title["de"], L))
        level("floor", *((13.2, 6.7, FFL0) if storey == 0 else (9.6, 12.4, FFL1)))
        if storey == 1 and L < 3:
            level("terrace-east", 2.2, 2.2, GROOF)
            level("terrace-west", 13.3, 2.2, GROOF)
    if storey == 0 or site:
        for id, title, x, z, area in OUTDOOR:
            if site or L >= 2:
                if id != "pool-deck":
                    out.append(label(f"{id}-name", x, z - 0.4 * h, title["en"], title["de"], L))
            else:
                room(id, title, x, z, area)
    if storey == 0 and L < 3:
        out.append(label("swing-name", 8.3, SWING[2] - 0.4 * h, "Swing", "Schaukel", L, anchor="start"))
        out.append(label("drive-name", 13.1, -6.7, "Drive", "Zufahrt", L))
        out.append(label("entrance-name", 7.15, -3.55, "Entrance", "Eingang", L))
        level("veranda", 13.5, 10.7, VER_TOP)
    if storey is None:
        out.append(label("roof-balcony-name", 7.0, 11.6, "Roof terrace", "Dachterrasse", L))
        out.append(label("upper-roof-name", 7.5, -4.0, "Flat roof", "Flachdach", L))
        level("roof-balcony", 7.0, 11.6 - 1.5 * h, DECK1)
        level("upper-roof", 7.5, -4.0 - 1.5 * h, DECK1)
        level("ground-roof-west", 13.5, 4.0, GROOF)
        level("ground-roof-east", 2.2, 4.0, GROOF)
        level("stair-house", 7.9, 2.2, HH_ROOF)
        level("lawn", 18.0, 14.0, 0.0)
        if site:
            out.append(label("street-name", -3.5, PLOT[2] - 0.8 * den / 1000 - h, "Street", "Strasse", L))
            out.append(label("house-name", PLOT[0] + 1.0, PLOT[3] - 1.0 - h, "Twin Cantilever House", "Haus mit Doppelauskragung", L, anchor="start", bold=True))
    return out


def stair_symbol(L, storey):
    """🪜️ The stair of a floor plan: risers up to the break line, the flight beyond it (above the cut and dashed on the ground floor, the arriving flight seen in the well on the upper floor) and the walking line from the first riser to the arrow at the last."""
    x0, x1 = STAIR_X
    xm = (x0 + x1) / 2
    zr = lambda i: STAIR_Z0 + i * GOING
    out = [stroke("stair-break-a", [(x0, zr(5.3)), (x1, zr(6.3))], "plan", L), stroke("stair-break-b", [(x0, zr(5.6)), (x1, zr(6.6))], "plan", L)]
    if L < 2:
        for i in list(range(0, 6)) + list(range(7, RISERS)):
            if i < 6 or storey == 1:
                out.append(stroke(f"stair-riser-{i:02d}", [(x0, zr(i)), (x1, zr(i))], "plan", L))
            elif L == 0:
                out += [stroke(f"stair-riser-{i:02d}-{k}", [(x0 + (0.05 + 0.2 * k), zr(i)), (x0 + (0.15 + 0.2 * k), zr(i))], "plan", L, "texture", tone=0.45) for k in range(5)]
            else:
                out.append(stroke(f"stair-riser-{i:02d}", [(x0, zr(i)), (x1, zr(i))], "plan", L, "texture", tone=0.6))
    r = 0.05
    out.append(stroke("stair-start", [(xm + r * math.cos(a * math.pi / 4), zr(0) + r * math.sin(a * math.pi / 4)) for a in range(8)], "plan", L, closed=True))
    out.append(stroke("stair-run", [(xm, zr(0)), (xm, zr(RISERS - 1))], "plan", L))
    out.append(stroke("stair-arrow", [(xm - 0.12, zr(RISERS - 1) - 0.3), (xm, zr(RISERS - 1)), (xm + 0.12, zr(RISERS - 1) - 0.3)], "plan", L))
    if L < 2:
        out.append(label(f"stair-up-{storey}", xm, zr(0) - 3.2 * SCALES[L] / 1000, "up", "auf", L, size=max(1.0, text_mm(L) - 0.3)))
    return out


def plan_notes(L, storey, site=False):
    """🧭️ The annotations of a plan: door leaves with their swings, the stair, sliding directions, high windows, the outline above, dimension chains with figures, north arrow and lettering; the depiction draws the section markers."""
    den = SCALES[L]
    out = []
    mm = den / 1000
    h = text_mm(L) * mm
    if storey is not None and L < 3:
        out += stair_symbol(L, storey)
    if storey is not None and L < 2:
        for d in openings(storey):
            if d["kind"] == "door":
                hinge, pts = swing(d)
                out.append(stroke(f"{d['id']}-swing", pts, "plan", L, "texture"))
                out.append(stroke(f"{d['id']}-open-leaf", [hinge, pts[-1]], "plan", L, "detail", pen=0.35 if L == 0 else 0.25))
        if storey == 0:
            out.append(stroke("pantry-door-open-leaf", [(4.17, 3.45), (4.17, 4.35)], "plan", L, "detail", pen=0.35 if L == 0 else 0.25))
            for a0, a1, b0, b1, kind, wid in OPEN["bar-s"]:
                e = (a0 + a1) / 2 + 0.2
                out.append(stroke(f"{wid}-direction", [(a1 - 0.4, 7.45), (e, 7.45), (e + 0.25, 7.55), (e, 7.45), (e + 0.25, 7.35)], "plan", L, "texture"))
            for key in ("ent-n", "bar-nw"):
                for a0, a1, b0, b1, kind, wid in OPEN[key]:
                    if b0 > FFL0 + 1.0:
                        z = PLANES[key][1]
                        out.append(stroke(f"{wid}-above", [(a0, z), (a1, z), (a1, z + WALL), (a0, z + WALL)], "plan", L, "texture", closed=True, tone=0.6))
        else:
            out.append(stroke("loggia-sliding-direction", [(8.2, LOG_Z + 0.3), (9.8, LOG_Z + 0.3), (9.55, LOG_Z + 0.4), (9.8, LOG_Z + 0.3), (9.55, LOG_Z + 0.2)], "plan", L, "texture"))
    if storey == 0:
        out.append(stroke("upper-bar-above-north", [(UP[0], -3.0), (UP[0], UP[2]), (UP[1], UP[2]), (UP[1], -3.0)], "plan", L, "texture"))
        out.append(stroke("upper-bar-above-south", [(UP[0], 8.0), (UP[0], UP[3]), (UP[1], UP[3]), (UP[1], 8.0)], "plan", L, "texture"))
    t = 1.5 * mm
    g = max(0.6, h + 1.6 * mm)
    far = site or L == 3
    xs, zs = [BAR[0], UP[0], UP[1], BAR[1]], [UP[2], ENT[2], BAR[2], BAR[3], UP[3]]
    if far:
        cx = PLOT[2] + 1.4 + g
        chains = [("x", xs, cx), ("x", [xs[0], xs[-1]], cx - g), ("z", zs, -2.2), ("z", [zs[0], zs[-1]], -2.2 - g)]
    else:
        cx, cz = WIN[2] - 0.5, WIN[0] - 0.5
        fine = {0: [("x", [0.0, 1.5, 2.5, 4.0, 4.9, 5.7, 6.6, 7.7, 7.9, 9.3, 11.0, 11.8, 15.0, 16.0]), ("z", [0.0, 3.4, 6.6, 8.0])], 1: [("x", [4.0, 4.7, 7.2, 7.8, 10.3, 11.0]), ("z", [-7.0, 2.3, 4.1, 15.0])]}.get(storey, []) if L < 2 else []
        chains = [(ax, vals, (cx if ax == "x" else cz)) for ax, vals in fine] + [("x", xs, cx - g * bool(fine)), ("x", [xs[0], xs[-1]], cx - g * (1 + bool(fine))), ("z", zs, cz - g * bool(fine)), ("z", [zs[0], zs[-1]], cz - g * (1 + bool(fine)))]
    for k, (ax, vals, off) in enumerate(chains):
        line = [(vals[0], off), (vals[-1], off)] if ax == "x" else [(off, vals[0]), (off, vals[-1])]
        out.append(stroke(f"dimension-{k + 1}", line, "plan", L, "texture"))
        for j, v in enumerate(vals):
            c = (v, off) if ax == "x" else (off, v)
            out.append(stroke(f"dimension-{k + 1}-tick-{j + 1}", [(c[0] - t, c[1] - t), (c[0] + t, c[1] + t)], "plan", L, "detail"))
        for j, (a, b) in enumerate(zip(vals, vals[1:])):
            if b - a < 2.6 * h and not far:
                continue
            if ax == "x":
                out.append(label(f"dimension-{k + 1}-{j + 1}", (a + b) / 2, off + 0.6 * mm, figure(b - a, L), None, L))
            else:
                out.append(label(f"dimension-{k + 1}-{j + 1}", off - 0.6 * mm, (a + b) / 2, figure(b - a, L), None, L, turn=90))
    r = 3.5 * mm
    nx, nz = (PLOT[1] - 2.2, PLOT[2] + 4.2) if far else (WIN[1] - 1.0, WIN[2] - 0.5 - 1.5 * r)
    out.append(stroke("north-circle", [(nx + r * math.cos(a * math.pi / 8), nz + r * math.sin(a * math.pi / 8)) for a in range(16)], "plan", L, "texture", closed=True))
    out.append(stroke("north-arrow", [(nx - 0.5 * r, nz + 0.4 * r), (nx, nz - 1.5 * r), (nx + 0.5 * r, nz + 0.4 * r), (nx, nz + 0.1 * r)], "plan", L, "detail", closed=True))
    out.append(label("north", nx, nz - 1.5 * r - 0.8 * mm - h, "N", "N", L, bold=True))
    out.extend(plan_texts(L, storey, site))
    return out


def level_notes(L, vp, facing="forward"):
    """📏️ Level marks with figures at the finished floors and roofs, the ground line and the chains of storey and overall heights of a section or elevation."""
    den = SCALES[L]
    mm = den / 1000
    lo, hi = (PLOT[0], PLOT[1]) if vp == "elevation" else (PLOT[2], PLOT[3])
    out = [stroke("ground-line", [(lo, 0.0), (hi, 0.0)], vp, L, "ground")]
    for k, y in enumerate((FFL0, FFL1, DECK1, PAR1, RAIL_Y + PIPE_R, HH_ROOF)):
        if L >= 2 and k == 3:
            continue
        x = lo - 0.2
        out.append(stroke(f"level-{k + 1}", [(x - 4 * mm, y), (x, y)], vp, L, "texture"))
        out.append(stroke(f"level-{k + 1}-mark", [(x - 3 * mm, y + 1.5 * mm), (x - 2 * mm, y), (x - 1 * mm, y + 1.5 * mm)], vp, L, "detail", closed=True))
        out.append(label(f"level-{k + 1}", x - 4.6 * mm, y - 0.4 * text_mm(L) * mm, level_text(y), None, L, anchor="end", vp=vp))
    t, g = 1.5 * mm, max(0.6, (text_mm(L) + 1.6) * mm)
    chains = [[0.0, HH_ROOF]] if L == 3 else [[FFL0, FFL1, DECK1], [0.0, HH_ROOF]]
    for c, vals in enumerate(chains):
        x = hi + 0.2 + 4 * mm + c * g
        out.append(stroke(f"height-{c + 1}", [(x, vals[0]), (x, vals[-1])], vp, L, "texture"))
        for j, v in enumerate(vals):
            out.append(stroke(f"height-{c + 1}-tick-{j + 1}", [(x - t, v - t), (x + t, v + t)], vp, L, "detail"))
        for j, (a, b) in enumerate(zip(vals, vals[1:])):
            out.append(label(f"height-{c + 1}-{j + 1}", x + (0.6 if facing == "reverse" else -0.6) * mm, a + (0.73 if len(vals) == 2 else 0.7) * (b - a), figure(b - a, L), None, L, vp=vp, turn=90))
    return out


def deck_lines(L, vp, above=False):
    """🪵️ The board joints of the veranda and the pool deck in plan at 1:50, without the part the upper bar covers when seen from above it and, in the ground floor plan, broken around the lettering on the boards."""
    if L > 0 or vp != "plan":
        return []
    clear = [] if above else [(13.0, 14.0, 9.43, 9.78), (13.2, 13.8, 10.64, 10.84), (8.2, 9.2, SWING[2] - 0.1, SWING[2] + 0.1), (3.5, 4.9, 14.55, 14.9)]
    out, k = [], 0
    for x0, x1, z0, z1 in (VER_STRIP, VER_TONGUE, POOL_DECK):
        z = z0 + 0.148
        while z < z1 - 0.05:
            k += 1
            spans = [(x0, x1)] if not above or z > UP[3] else [(a, b) for a, b in ((x0, min(x1, UP[0])), (max(x0, UP[1]), x1)) if b - a > 0.01]
            for c0, c1, d0, d1 in clear:
                if d0 <= z <= d1:
                    spans = [piece for a, b in spans for piece in (((a, c0), (c1, b)) if a < c0 and c1 < b else ((a, b),))]
            for j, (a, b) in enumerate(spans):
                out.append({"id": f"veranda-joint-{k:02d}" + ("" if len(spans) == 1 else "-" + "ab"[j]), "bone": "site", "role": "texture", "z": 8000, "filled": False, "tone": 0.3, "kind": "poly", "points": [[a, R(z - ZC)], [b, R(z - ZC)]], "closed": False, "region": "veranda"})
            z += 0.148
    return out


def facade(vp, facing):
    """🪟️ The filter of one elevation: the outside view without the walls, openings and units of the facades turned away, which lie behind the near ones and only show through the glazing, where they read as openings of the near facade."""
    d = VIEW[vp][0]
    mid = {"x": 8.0, "z": 4.0}[d]
    near_low = {"elevation": True, "front": False}[vp] == (facing == "forward")
    away = lambda s: not isinstance(s, (Cap, Pipe)) and s.cat in ("wall", "ins", "render", "glass", "frame", "sill", "door", "unit") and (s.bb[d][0] > mid if near_low else s.bb[d][1] < mid)
    return lambda s: exterior(s) and not away(s)


def exterior(s):
    """🌤️ Whether an object shows in an outside view."""
    return not s.inside and not s.buried


def representation(L, objs):
    """🗺️ The representation of one scale: three standard views and the drawing set."""
    den = SCALES[L]
    hatches = [
        {"id": "concrete", "title": T("Reinforced concrete, cut", "Stahlbeton, geschnitten"), "pattern": "lines", "angleDeg": 45, "spacingMm": 1.2, "penMm": 0.1},
        {"id": "insulation", "title": T("Insulation, cut", "Dämmung, geschnitten"), "pattern": "cross", "angleDeg": 45, "spacingMm": 0.9, "penMm": 0.1},
        {"id": "soil", "title": T("Ground, cut", "Erdreich, geschnitten"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 1.2, "penMm": 0.1},
        {"id": "timber", "title": T("Timber, cut", "Holz, geschnitten"), "pattern": "lines", "angleDeg": 0, "spacingMm": 0.6, "penMm": 0.1},
        {"id": "partition", "title": T("Lightweight partition, cut", "Leichtbauwand, geschnitten"), "pattern": "lines", "angleDeg": -45, "spacingMm": 0.8, "penMm": 0.1},
    ]
    geometry = {vp: draw(objs, vp, L, keep=exterior) for vp in ("elevation", "front")}
    geometry["plan"] = draw(objs, "plan", L, keep=lambda s: not s.inside) + deck_lines(L, "plan", True)
    drawings = []

    def add(id, kind, title, vp, facing, shapes, section=None, storey=None):
        d = {"id": id, "kind": kind, "title": title, "viewpoint": vp, "facing": facing}
        if section:
            d["section"] = section
        if storey:
            d["storey"] = storey
        d["geometry"] = shapes
        drawings.append(d)

    if L == 3:
        add("site-plan", "site-plan", T("Site plan", "Lageplan"), "plan", "forward", draw(objs, "plan", L, keep=lambda s: not s.inside, members=False) + plan_notes(L, None, site=True))
    for st, sid, ffl, title in ((0, "ground-floor", FFL0, T("Ground floor plan", "Grundriss Erdgeschoss")), (1, "upper-floor", FFL1, T("Upper floor plan", "Grundriss Obergeschoss"))):
        keep = lambda s, ffl=ffl: (not s.inside or (not isinstance(s, (Cap, Pipe)) and s.bb["y"][1] > ffl - 0.3))
        add(f"{sid}-plan", "floor-plan", title, "plan", "forward", draw(objs, "plan", L, cut=ffl + 1.0, keep=keep, members=False, clip=WIN if L < 3 else None) + deck_lines(L, "plan", st == 1) + plan_notes(L, st), {"plane": R(ffl + 1.0), "label": T(title["en"].replace(" plan", ""), title["de"].replace("Grundriss ", "")), "retained": "far"}, sid)
    if L < 3:
        add("roof-plan", "roof-plan", T("Roof plan", "Dachaufsicht"), "plan", "forward", draw(objs, "plan", L, keep=lambda s: not s.inside, members=False, clip=WIN) + deck_lines(L, "plan", True) + plan_notes(L, None))
    add("section-a", "section", T("Section A-A along the upper bar through the stair and both cantilevers", "Schnitt A-A längs durch den oberen Riegel, die Treppe und beide Auskragungen"), "front", "forward", draw(objs, "front", L, cut=SEC_A_X, members=False) + level_notes(L, "front"), {"plane": SEC_A_X, "label": T("A-A", "A-A"), "retained": "far"})
    if L < 3:
        add("section-b", "section", T("Section B-B along the ground bar through the stair and across the upper bar", "Schnitt B-B längs durch den Erdgeschossriegel, die Treppe und quer durch den oberen Riegel"), "elevation", "forward", draw(objs, "elevation", L, cut=SEC_B_Z, members=False) + level_notes(L, "elevation"), {"plane": R(SEC_B_Z - ZC), "label": T("B-B", "B-B"), "retained": "far"})
        add("section-c", "section", T("Section C-C across the garden cantilever, the veranda and the swing", "Schnitt C-C quer durch die Gartenauskragung, die Veranda und die Schaukel"), "elevation", "forward", draw(objs, "elevation", L, cut=SEC_C_Z) + level_notes(L, "elevation"), {"plane": R(SEC_C_Z - ZC), "label": T("C-C", "C-C"), "retained": "far"})
    for id, vp, facing, title in (("elevation-north", "elevation", "forward", T("North elevation (street)", "Nordansicht (Strasse)")), ("elevation-south", "elevation", "reverse", T("South elevation (garden)", "Südansicht (Garten)")), ("elevation-west", "front", "forward", T("West elevation", "Westansicht")), ("elevation-east", "front", "reverse", T("East elevation", "Ostansicht"))):
        add(id, "elevation", title, vp, facing, draw(objs, vp, L, facing=facing, keep=facade(vp, facing)) + level_notes(L, vp, facing))
    words = {
        0: (T("1:50: walls in their three layers (concrete core, insulation, render), window frames with triple glazing, sills, door leaves, every tread, the veranda boards on their joists, fittings and furniture.", "1:50: Wände in drei Schichten (Betonkern, Dämmung, Putz), Fensterrahmen mit Dreifachverglasung, Fensterbänke, Türblätter, jede Stufe, Verandadielen auf Unterkonstruktion, Einbauten und Möbel.")),
        1: (T("1:100: walls as structural core and insulation, glazing as one pane per opening, stepped stairs, the main fittings, the veranda as one deck.", "1:100: Wände als Tragschicht und Dämmung, Verglasung als eine Scheibe je Öffnung, gestufte Treppen, die wichtigsten Einbauten, die Veranda als eine Fläche.")),
        2: (T("1:200: walls as solid poché, glazing as panes, stairs as ramps, partitions without door leaves, no furniture.", "1:200: Wände als volle Schnittfläche, Verglasung als Scheiben, Treppen als Rampen, Trennwände ohne Türblätter, keine Möbel.")),
        3: (T("1:500: the massing of the two bars with openings as recesses, the terrain with pool and veranda, the pipe as one stroke; the two floor plans and section A-A are schematic with walls as one poché.", "1:500: die Baumasse der zwei Riegel mit Öffnungen als Rücksprünge, das Gelände mit Pool und Veranda, das Rohr als ein Strich; die zwei Grundrisse und Schnitt A-A sind schematisch mit Wänden als eine Schnittfläche.")),
    }[L]
    decisions = {
        "silhouette": words,
        "retained": T("The two crossing bars, both cantilevers, parapets, the orange railing pipe, glass railings, the terrain block with pool, veranda, steps, path and street edge.", "Die zwei gekreuzten Riegel, beide Auskragungen, Attiken, das orange Geländerrohr, Glasgeländer, der Geländeblock mit Pool, Veranda, Stufen, Weg und Strassenkante."),
        "merged": T("Soil layers and lawn tiles are drawn as one outline each; coarser scales merge wall layers, frames into panes and boards into the deck.", "Erdschichten und Rasenfelder sind je als ein Umriss gezeichnet; gröbere Massstäbe fassen Wandschichten, Rahmen in Scheiben und Dielen in das Deck zusammen."),
        "omitted": T("Interior parts are left out of the outside views; fixings, gutters, reveals and door hardware are not modelled.", "Innenteile fehlen in den Aussenansichten; Befestigungen, Rinnen, Laibungen und Beschläge sind nicht modelliert."),
        "thinElements": T("Glass plates, sills and ropes thinner than the printable feature are drawn as single strokes at their true width or the minimum pen.", "Glasscheiben, Fensterbänke und Seile unter dem druckbaren Merkmal sind als Einzelstriche in wahrer Breite oder mit dem Mindeststift gezeichnet."),
        "hatching": T("Cut concrete is hatched at 45 degrees, insulation cross-hatched, ground stippled and timber lined at 1:50 and 1:100; coarser scales use a solid poché.", "Geschnittener Beton ist unter 45 Grad schraffiert, Dämmung kreuzschraffiert, Erdreich gepunktet und Holz liniert bei 1:50 und 1:100; gröbere Massstäbe nutzen eine volle Schnittfläche."),
        "styles": T("Realistic style; the pipe keeps its pure orange through its material tone.", "Realistischer Stil; das Rohr behält sein Reinorange über den Materialton."),
        "overlays": T("Plans carry door swings, the stair arrow, dimension chains with their figures, room names with areas, finished levels and the north arrow; sections and elevations carry the ground line and level marks with their figures; the section markers are drawn from the sections of the set.", "Grundrisse tragen Türschläge, Treppenpfeil, Massketten mit Masszahlen, Raumnamen mit Flächen, Fertigkoten und Nordpfeil; Schnitte und Ansichten tragen die Geländelinie und Höhenkoten mit Zahlen; die Schnittmarken werden aus den Schnitten des Satzes gezeichnet."),
    }
    return {"status": "authored", "denominator": den, "validRange": {"minDenominator": RANGE[den][0], "maxDenominator": RANGE[den][1]}, "pens": PENS[den], "hatches": hatches, "geometry": geometry, "drawings": drawings, "decisions": decisions}


AREA = {"roof": 440.0, "wall-north": 75.0, "wall-south": 38.0, "wall-east": 114.0, "wall-west": 109.0, "glazing": 99.6, "railing-glass": 70.5, "soffit": 92.9, "terrain": 893.0, "pool-water": 86.9, "veranda": 107.0, "pipe": 9.8, "heat-pump": 3.78}
STRUCT = {
    "garden": (8.0, 15.0), "street": (-7.0, -3.0),
}


def volume(L, objs):
    """🧊️ The volume of one scale: body, thermal and structure lists."""
    den = SCALES[L]
    body = [solid_json(s) for s in objs if isinstance(s, (Cap, Pipe)) or s.d3]
    thermal = [{"id": f"th-{s.id}", "of": s.id, "region": s.region, **({"sectionFaces": s.sf} if getattr(s, "sf", None) else {})} for s in objs if s.region and (isinstance(s, (Cap, Pipe)) or s.d3)]
    thermal += [{**solid_json(s), "id": f"th-{s.id}", "region": s.region} for s in objs if getattr(s, "th", False)]
    structure = [
        {"id": "support-raft", "of": "raft", "member": "house", "part": "support", "anchor": "foundation"},
        {"id": "member-site", "of": "terrain-soil-deep", "member": "site", "part": "member"},
        {"id": "member-pool-water", "of": "pool-water", "member": "pool-water", "part": "member"},
        {"id": "joint-pool-bed", "of": "pool-floor", "member": "pool-water", "part": "joint"},
        {"id": "member-sliding-door", "of": "dining-sliding-panel-glass", "member": "sliding-door", "part": "member"},
        {"id": "member-loggia-door", "of": "loggia-door-glass", "member": "loggia-door", "part": "member"},
        {"id": "member-swing-seat", "of": "swing-seat-board", "member": "swing-seat", "part": "member"},
        {"id": "member-swing-rope-near", "of": "swing-rope-near", "member": "swing-seat", "part": "member"},
        {"id": "member-swing-rope-far", "of": "swing-rope-far", "member": "swing-seat", "part": "member"},
    ]

    def sb(id, x0, x1, y0, y1, z0, z1, member, part="member"):
        structure.append({"id": id, "kind": "box", "bone": "house" if member != "site" else "site", "material": "soil" if member == "site" else "concrete", "role": "body", "tone": 0.5, "size": [R(x1 - x0), R(y1 - y0), R(z1 - z0)], "transform": {"translation": [R((x0 + x1) / 2), R((y0 + y1) / 2), R((z0 + z1) / 2 - ZC)]}, "member": member, "part": part})

    sb("ground-under-raft", 0.0, 16.0, POOL_FLOOR - SHELL, RAFT[0], 0.0, 8.0, "site")
    sb("joint-sliding-track", 5.0, 10.0, RAFT[1], FFL0, 7.6, 8.0, "sliding-door", "joint")
    sb("joint-loggia-track", 4.4, 10.6, SLAB1[1] if L < 3 else SLAB1[1] - 0.10, LOG_FLOOR if L < 3 else SLAB1[1], LOG_Z - 0.25, LOG_Z, "loggia-door", "joint")
    sb("joint-swing-hanger", 4.4, 10.6, SOFFIT, SLAB1[1], SWING[2] - 0.3, SWING[2] + 0.3, "swing-seat", "joint")
    zones = (("back-span", -3.0, 8.0, "house"), ("garden", 8.0, 15.0, "garden-cantilever"), ("street", -7.0, -3.0, "street-cantilever"))
    for zn, z0, z1, member in zones:
        if L == 3:
            sb(f"bridge-tube-{zn}", 4.0, 11.0, SOFFIT, PAR1, z0, z1, member)
            continue
        xa, xb = (4.2, 10.8) if L < 2 else (4.0, 11.0)
        top = ROOF_RC[1] if L == 0 else PAR1
        sb(f"bridge-wall-east-{zn}", xa, 4.4, SLAB1[0], top, z0, z1, member)
        sb(f"bridge-wall-west-{zn}", 10.6, xb, SLAB1[0], top, z0, z1, member)
        if L < 2:
            sb(f"floor-slab-{zn}", 4.4, 10.6, SLAB1[0], SLAB1[1], z0, z1, member)
        if L == 0:
            sb(f"roof-slab-{zn}", 4.4, 10.6, ROOF_RC[0], ROOF_RC[1], z0, z1, member)
    g0, g1 = RAFT[1], SLAB1[0]
    piers = {
        0: (("pier-east-line", (4.2, 4.4, -2.6, 7.8)), ("pier-west-line", (10.6, 10.8, -2.6, 7.8)), ("pier-entrance-north-wall", (4.2, 10.8, -2.8, -2.6)), ("pier-hall-wall", (4.4, 7.7, 0.2, 0.4)), ("pier-bar-north-east-wall", (0.2, 4.2, 0.2, 0.4)), ("pier-bar-north-west-wall", (10.8, 15.8, 0.2, 0.4)), ("pier-bar-south-wall", (0.2, 15.8, 7.6, 7.8))),
        1: (("pier-east-line", (4.2, 4.4, -2.6, 7.8)), ("pier-west-line", (10.6, 10.8, -2.6, 7.8)), ("pier-entrance-north-wall", (4.2, 10.8, -2.8, -2.6))),
        2: (("pier-east-line", (4.0, 4.4, -3.0, 0.4)), ("pier-west-line", (10.6, 11.0, -3.0, 0.4)), ("pier-east-line-bar", (4.2, 4.4, 0.4, 7.6)), ("pier-west-line-bar", (10.6, 10.8, 0.4, 7.6))),
    }
    if L == 3:
        sb("ground-storey-block", 4.0, 11.0, g0, SOFFIT, -3.0, 8.0, "house")
    for id, a in piers.get(L, ()):
        sb(id, a[0], a[1], g0, g1, a[2], a[3], "house")
    decisions = {
        0: [T("Body for a 7.5 mm feature: three wall layers, frames around every pane, 34 stair treads, board by board veranda on joists, fittings and furniture as plain blocks; the terrain is tiled into prisms around the pool, the raft and the paved areas.", "Body für 7,5 mm: drei Wandschichten, Rahmen um jede Scheibe, 34 Stufen, Veranda Diele für Diele auf Unterkonstruktion, Einbauten und Möbel als schlichte Blöcke; das Gelände ist um Pool, Bodenplatte und Beläge in Prismen geteilt."), T("Structure: the two bridge walls as 200 mm concrete webs over the whole storey height with the floor and roof slabs as flanges, split at the support lines z = -3 m and z = 8 m; the ground storey walls below them and the raft as the support.", "Tragwerk: die zwei Brückenwände als 200 mm Betonstege über die ganze Geschosshöhe mit Boden- und Dachplatte als Gurte, geteilt an den Auflagerlinien z = -3 m und z = 8 m; darunter die Erdgeschosswände und die Bodenplatte als Auflager.")],
        1: [T("Body for a 15 mm feature: render merged into the insulation layer, frames merged into the panes, sills and loose furniture left out, the veranda as one deck block on the gravel bed.", "Body für 15 mm: Putz in der Dämmschicht, Rahmen in den Scheiben aufgegangen, Fensterbänke und lose Möbel entfallen, die Veranda als ein Deckblock auf dem Kiesbett."), T("Structure: the roof slab flanges are merged into the webs.", "Tragwerk: die Dachplattengurte gehen in den Stegen auf.")],
        2: [T("Body for a 30 mm feature: walls as one 400 mm layer, stairs as ramps, no door leaves, no furniture, no pool steps; glass railings stay declared sheets at their true 17.5 mm.", "Body für 30 mm: Wände als eine 400 mm Schicht, Treppen als Rampen, keine Türblätter, keine Möbel, keine Poolstufen; Glasgeländer bleiben erklärte Scheiben mit wahren 17,5 mm."), T("Structure: the long ground walls are left to the body; the bridge webs, their piers and the floor flanges remain.", "Tragwerk: die langen Erdgeschosswände bleiben dem Body; Brückenstege, ihre Pfeiler und die Bodengurte bleiben.")],
        3: [T("Body for a 75 mm feature: the massing of the two bars as shells with 100 mm panes set back in their openings, no partitions, no stairs, the stair house as one glass block, the pipe with 3 stations per bend and without posts, the swing seat thickened to 75 mm.", "Body für 75 mm: die Baumasse der zwei Riegel als Schalen mit 100 mm Scheiben in den Öffnungen, keine Trennwände, keine Treppen, das Treppenhaus auf dem Dach als ein Glasblock, das Rohr mit 3 Stationen je Bogen und ohne Pfosten, der Schaukelsitz auf 75 mm verstärkt."), T("Structure: webs and piers only.", "Tragwerk: nur Stege und Pfeiler.")],
    }[L]
    return {"status": "authored", "denominator": den, "body": body, "thermal": thermal, "structure": structure, "decisions": decisions}


def masses(objs):
    """⚖️ Mass and centre of the house bone and the two cantilever bones from the 1:50 solids."""
    zones = {"house": [], "garden-cantilever": [], "street-cantilever": [], "sliding-door": [], "loggia-door": [], "swing-seat": []}
    for s in objs:
        if isinstance(s, Pipe):
            length = sum(math.dist(p, q) for p, q in zip(s.pts[:-1], s.pts[1:]))
            zones["garden-cantilever"].append((length * math.pi * (PIPE_R ** 2 - (PIPE_R - 0.005) ** 2) * 7850, (7.5, RAIL_Y, 11.5)))
            continue
        if isinstance(s, Cap):
            m = math.dist(s.p0, s.p1) * math.pi * s.r ** 2 * DENS[s.mat] * (0.3 if s.cat == "post" else 1)
            zones["swing-seat" if s.bone == "swing-seat" else "garden-cantilever"].append((m, tuple((a + b) / 2 for a, b in zip(s.p0, s.p1))))
            continue
        if not s.d3 or not s.mass or s.bone in ("site", "pool-water"):
            continue
        rho = DENS[s.mat]
        c = tuple((s.bb[k][0] + s.bb[k][1]) / 2 for k in "xyz")
        if s.bone != "house":
            zones[s.bone].append((s.volume() * rho, c))
            continue
        if not s.ub:
            zones["house"].append((s.volume() * rho, c))
            continue
        for bone, (z0, z1) in (("street-cantilever", (-99, -3.0)), ("house", (-3.0, 8.0)), ("garden-cantilever", (8.0, 99))):
            v = zone_volume(s, z0, z1)
            if v > 0:
                zones[bone].append((v * rho, (c[0], c[1], (max(z0, s.bb["z"][0]) + min(z1, s.bb["z"][1])) / 2)))
    out = {}
    for bone, items in zones.items():
        m = sum(i[0] for i in items)
        out[bone] = (m, tuple(sum(i[0] * i[1][k] for i in items) / m for k in range(3)))
    return out


def document():
    """📄️ The whole asset document."""
    models = {L: build(L) for L in range(4)}
    ms = masses(models[0])
    total = R(sum(m for m, _ in ms.values()))
    I_web = 2 * CORE * (ROOF_RC[1] - SLAB1[0]) ** 3 / 12
    A_web = 2 * CORE * (ROOF_RC[1] - SLAB1[0])
    ymid = (ROOF_RC[1] + SLAB1[0]) / 2
    src = {"source": "authored-estimate"}

    def bone_mass(b, com_x, com_y, dist):
        return {"kg": round(ms[b][0], 1), "comX": R(com_x), "comY": R(com_y), "distribution": dist, "source": "authored-estimate", "reference": "en-1991-1-1"}

    sec = {"areaM2": R(A_web), "secondMomentM4": R(I_web), "extremeFibreM": R((ROOF_RC[1] - SLAB1[0]) / 2), "material": "concrete", "title": T("Two bridge walls, 200 mm concrete webs 3.35 m deep", "Zwei Brückenwände, 200 mm Betonstege, 3,35 m hoch")}
    bones = [
        {"id": "site", "parent": None, "title": T("Site (terrain block, fixed root)", "Grundstück (Geländeblock, feste Wurzel)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 16, "joint": {"type": "fixed"}},
        {"id": "house", "parent": "site", "title": T("House: ground storey and the supported back span of the upper bar", "Haus: Erdgeschoss und das aufliegende Rückfeld des oberen Riegels"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 16, "joint": {"type": "fixed"}, "mass": bone_mass("house", ms["house"][1][0], ms["house"][1][1], "point"), "section": {"areaM2": 9.5, "secondMomentM4": 60.0, "extremeFibreM": 4.0, "material": "concrete", "title": T("Ground storey concrete walls in plan (200 mm cores)", "Erdgeschoss-Betonwände im Grundriss (200 mm Kerne)")}},
        {"id": "garden-cantilever", "parent": "house", "title": T("Garden cantilever, 7 m bridge wall", "Gartenauskragung, 7 m Brückenwand"), "x": 7.5, "y": R(ymid), "z": R(8.0 - ZC), "angleDeg": 0, "abductionDeg": 90, "lengthM": 7.0, "joint": {"type": "fixed"}, "mass": bone_mass("garden-cantilever", ms["garden-cantilever"][1][2] - 8.0, ms["garden-cantilever"][1][1] - ymid, "uniform"), "section": sec},
        {"id": "street-cantilever", "parent": "house", "title": T("Street cantilever, 4 m bridge wall", "Strassenauskragung, 4 m Brückenwand"), "x": 7.5, "y": R(ymid), "z": R(-3.0 - ZC), "angleDeg": 0, "abductionDeg": -90, "lengthM": 4.0, "joint": {"type": "fixed"}, "mass": bone_mass("street-cantilever", -3.0 - ms["street-cantilever"][1][2], ms["street-cantilever"][1][1] - ymid, "uniform"), "section": sec},
        {"id": "swing-seat", "parent": "garden-cantilever", "title": T("Swing (pendulum under the garden cantilever)", "Schaukel (Pendel unter der Gartenauskragung)"), "x": R(SWING[2] - 8.0), "y": R(SWING[1] - ymid), "z": R(7.5 - SWING[0]), "angleDeg": -90, "twistDeg": 90, "lengthM": SWING_L, "joint": {"type": "revolute", "minDeg": -40, "maxDeg": 40}, "mass": bone_mass("swing-seat", 2.2, 0, "point")},
        {"id": "sliding-door", "parent": "house", "title": T("Sliding glass panel of the dining room", "Schiebeflügel des Essraums"), "x": 7.5, "y": FFL0, "z": R(7.82 - ZC), "angleDeg": 0, "lengthM": 2.5, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -2.4, "maxM": 0}, "mass": bone_mass("sliding-door", 1.25, 1.2, "point")},
        {"id": "loggia-door", "parent": "house", "title": T("Sliding glass panel of the loggia", "Schiebeflügel der Loggia"), "x": LOG_PANES[1][0], "y": LOG_FLOOR, "z": R(BONES["loggia-door"][2] - ZC), "angleDeg": 0, "lengthM": R(LOG_PANES[1][1] - LOG_PANES[1][0]), "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": LOG_TRAVEL}, "mass": bone_mass("loggia-door", (LOG_PANES[1][1] - LOG_PANES[1][0]) / 2, (CEIL1 - LOG_FLOOR) / 2, "point")},
        {"id": "pool-water", "parent": "site", "title": T("Pool water", "Poolwasser"), "x": POOL[0], "y": WATER, "z": R(16.5 - ZC), "angleDeg": 0, "lengthM": 12, "joint": {"type": "fixed"}},
    ]
    anchors = [
        {"id": "foundation", "bone": "house", "x": 8.0, "y": RAFT[0], "z": R(4.0 - ZC), "kind": "support", "title": T("Raft foundation on the ground", "Bodenplatte auf dem Baugrund"), "support": "fixed", "footprintLengthM": 16, "footprintWidthM": 8},
        {"id": "garden-tip", "bone": "garden-cantilever", "x": 7.0, "y": 0, "z": 0, "kind": "load", "title": T("Tip of the garden cantilever", "Spitze der Gartenauskragung")},
        {"id": "street-tip", "bone": "street-cantilever", "x": 4.0, "y": 0, "z": 0, "kind": "load", "title": T("Tip of the street cantilever", "Spitze der Strassenauskragung")},
        {"id": "swing-hook", "bone": "swing-seat", "x": 0, "y": 0, "z": 0, "kind": "attachment", "title": T("Swing hooks in the soffit", "Schaukelhaken in der Untersicht")},
    ]
    regions_def = [
        ("roof", T("Flat roofs, terrace and parapets", "Flachdächer, Terrasse und Attiken"), "surface", "conditioned", "roofing", 2.0, "horizontal-plate-up", 0.95, 6.0, 250000),
        ("wall-north", T("North walls (street side)", "Nordwände (Strassenseite)"), "wall", "conditioned", "render", 3.0, "vertical-plate", 0.5, 5.3, 400000),
        ("wall-south", T("South walls (garden side)", "Südwände (Gartenseite)"), "wall", "conditioned", "render", 3.0, "vertical-plate", 0.5, 5.3, 400000),
        ("wall-east", T("East walls", "Ostwände"), "wall", "conditioned", "render", 3.0, "vertical-plate", 0.5, 5.3, 400000),
        ("wall-west", T("West walls", "Westwände"), "wall", "conditioned", "render", 3.0, "vertical-plate", 0.5, 5.3, 400000),
        ("glazing", T("Triple glazing with frames and doors", "Dreifachverglasung mit Rahmen und Türen"), "glazing", "conditioned", "glass", 2.4, "vertical-plate", 0.5, 1.54, 30000),
        ("railing-glass", T("Glass railings of terrace, balcony and loggia", "Glasgeländer von Terrasse, Balkon und Loggia"), "glazing", "passive", "safety-glass", 1.0, "vertical-plate", 0.6, 0, 37000),
        ("soffit", T("Cantilever soffits with recessed LED downlights", "Untersichten der Auskragungen mit LED-Einbauleuchten"), "surface", "conditioned", "mineral-wool", 7.0, "horizontal-plate-down", 0.0, 6.5, 60000),
        ("terrain", T("Terrain: lawn, paving, gravel and pool surround", "Gelände: Rasen, Beläge, Kies und Poolumrandung"), "surface", "passive", "lawn", 10.0, "horizontal-plate-up", 0.85, 0, 300000),
        ("pool-water", T("Pool water with circulation pump", "Poolwasser mit Umwälzpumpe"), "water", "passive", "water", 3.6, "horizontal-plate-up", 0.9, 0, 5850000),
        ("veranda", T("Larch veranda, loggia deck, steps and pool box", "Lärchenveranda, Loggiaboden, Stufen und Poolkiste"), "surface", "passive", "larch", 3.2, "horizontal-plate-up", 0.6, 0, 26000),
        ("pipe", T("Pure orange railing pipe", "Reinoranges Geländerrohr"), "surface", "passive", "steel-pure-orange", PIPE_D, "cylinder", 0.7, 0, 17700),
        ("heat-pump", T("Air-to-water heat pump, outdoor unit", "Luft-Wasser-Wärmepumpe, Ausseneinheit"), "surface", "passive", "unit", 0.9, "vertical-plate", 0.4, 0, 8000),
    ]
    rated = {"heat-pump": (2800, "electrical-input"), "pool-water": (750, "electrical-input"), "soffit": (180, "electrical-input")}
    regions = []
    for rid, title, kind, model, mat, cl, geo, sky, res, cap in regions_def:
        r = {"id": rid, "title": title, "kind": kind, "model": model, "material": mat, "areaM2": AREA[rid], "characteristicLengthM": R(cl), "geometry": geo, "skyViewFactor": sky, "layers": [], "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": "en-iso-6946"}
        if model == "conditioned":
            r["layers"] = [{"id": f"{rid}-build-up", "title": T("Whole build-up as one resistance", "Ganzer Aufbau als ein Widerstand"), "kind": "glass" if kind == "glazing" else "insulation", "material": mat, "resistanceM2KW": res, "source": "authored-estimate", "reference": "en-iso-6946"}]
            r["conditioned"] = {"interiorTempC": 21, "interiorFilmM2KW": 0.13}
        if rid in rated:
            r["ratedPowerW"], r["ratedPowerBasis"] = rated[rid]
        regions.append(r)
    sun = {"roof": 1, "wall-north": 0, "wall-south": 0.8, "wall-east": 0.2, "wall-west": 0.2, "glazing": 0.5, "railing-glass": 0.8, "soffit": 0, "terrain": 0.75, "pool-water": 0.9, "veranda": 0.6, "pipe": 0.8, "heat-pump": 0}
    bind = lambda over=None: {"regions": {r: {"exposedFraction": 1, "sunlitFraction": (over or {}).get(r, sun[r])} for r in sun}, "emitters": {}}
    lit = {"source": "literature", "reference": "en-1991-1-1"}

    def dist(id, kind, title, bone, a, b, wy, wx=0, ref="en-1991-1-1"):
        return {"id": id, "kind": kind, "title": title, "fxN": 0, "fyN": 0, "distributed": {"bone": bone, "fromM": a, "toM": b, "wxNPerM": wx, "wyNPerM": wy}, "source": "literature", "reference": ref}

    live = [
        dist("live-garden-cantilever", "live", T("Garden cantilever: floor 2.0 kN/m² and roof balcony 4.0 kN/m² over 6.2 m width", "Gartenauskragung: Boden 2,0 kN/m² und Dachbalkon 4,0 kN/m² auf 6,2 m Breite"), "garden-cantilever", 0, 7, -37200),
        dist("live-street-cantilever", "live", T("Street cantilever: floor 2.0 kN/m² over 6.2 m width", "Strassenauskragung: Boden 2,0 kN/m² auf 6,2 m Breite"), "street-cantilever", 0, 4, -12400),
        dist("live-back-span", "live", T("Back span: upper floor 2.0 kN/m² and roof terrace 4.0 kN/m², placed on the house axis", "Rückfeld: Obergeschoss 2,0 kN/m² und Dachterrasse 4,0 kN/m², auf der Hausachse angesetzt"), "house", 4, 11, -47800),
    ]
    snow = [
        dist("snow-garden-cantilever", "snow", T("Snow 1.0 kN/m² on the 7 m wide roof", "Schnee 1,0 kN/m² auf dem 7 m breiten Dach"), "garden-cantilever", 0, 7, -7000, ref="en-1991-1-3"),
        dist("snow-street-cantilever", "snow", T("Snow 1.0 kN/m² on the 7 m wide roof", "Schnee 1,0 kN/m² auf dem 7 m breiten Dach"), "street-cantilever", 0, 4, -7000, ref="en-1991-1-3"),
        dist("snow-house", "snow", T("Snow 1.0 kN/m² on the back span and the ground bar roofs", "Schnee 1,0 kN/m² auf Rückfeld und Erdgeschossdächern"), "house", 0, 16, -9300, ref="en-1991-1-3"),
    ]
    wind = [
        dist("wind-garden-cantilever", "wind", T("Wind 0.6 kN/m² on the 3.85 m high east face", "Wind 0,6 kN/m² auf die 3,85 m hohe Ostseite"), "garden-cantilever", 0, 7, 0, 2310, ref="en-1991-1-4"),
        dist("wind-street-cantilever", "wind", T("Wind 0.6 kN/m² on the 3.85 m high east face", "Wind 0,6 kN/m² auf die 3,85 m hohe Ostseite"), "street-cantilever", 0, 4, 0, 2310, ref="en-1991-1-4"),
        dist("wind-house", "wind", T("Wind 0.6 kN/m² on the east faces of the back span and the ground bar", "Wind 0,6 kN/m² auf die Ostseiten von Rückfeld und Erdgeschossriegel"), "house", 0, 16, 0, 2700, ref="en-1991-1-4"),
    ]

    def pose(id, title, desc, bones=None, loads=(), over=None):
        return {"id": id, "title": title, "description": desc, "bones": bones or {}, "ground": "authored", "contacts": [], "thermal": bind(over), "loads": list(loads)}

    poses = [
        pose("self-weight", T("Self-weight", "Eigengewicht"), T("The house under its own weight, glazing closed, swing at rest.", "Das Haus unter Eigengewicht, Verglasung geschlossen, Schaukel in Ruhe.")),
        pose("live-load", T("Imposed load", "Nutzlast"), T("EN 1991-1-1 category A: 2.0 kN/m² on the floors and 4.0 kN/m² on the roof terrace and balcony.", "EN 1991-1-1 Kategorie A: 2,0 kN/m² auf den Böden und 4,0 kN/m² auf Dachterrasse und Balkon."), loads=live),
        pose("snow", T("Snow", "Schnee"), T("EN 1991-1-3, illustrative lowland snow of 1.0 kN/m² on every roof.", "EN 1991-1-3, beispielhafter Flachlandschnee von 1,0 kN/m² auf allen Dächern."), loads=snow, over={"roof": 0.3, "terrain": 0.3}),
        pose("wind", T("Wind", "Wind"), T("EN 1991-1-4, illustrative peak pressure of 0.6 kN/m² from the east on the long faces.", "EN 1991-1-4, beispielhafter Böendruck von 0,6 kN/m² von Osten auf die Längsseiten."), loads=wind),
        pose("glazing-open", T("Glazing open", "Verglasung offen"), T("The sliding panels of the dining room and of the loggia stand open over their fixed panes.", "Die Schiebeflügel des Essraums und der Loggia stehen offen vor ihren Festfeldern."), bones={"sliding-door": {"dx": -2.4}, "loggia-door": {"dx": LOG_TRAVEL}}),
        pose("swing-out", T("Swing out", "Schaukel ausgelenkt"), T("The swing at 25 degrees from the vertical.", "Die Schaukel 25 Grad aus dem Lot."), bones={"swing-seat": {"angleDeg": 25}}),
    ]
    period = round(2 * math.pi * math.sqrt(SWING_L / 9.81), 2)

    def clip(id, title, desc, dur, loop, keys, phases, events, tracks):
        return {"id": id, "title": title, "description": desc, "durationS": dur, "fps": 30, "loop": loop, "rootMotion": "none", "keys": keys, "contacts": [], "phases": phases, "events": events, "tracks": tracks}

    day = lambda r, vals: {"target": f"region:{r}:sunlitFraction", "ease": "smooth", "keys": [{"t": t, "v": v} for t, v in zip((0, 6, 12, 18, 24), vals)]}
    clips = [
        clip("sun-and-shade", T("Sun and shade", "Sonne und Schatten"), T("A day of sun in 24 seconds: the east faces light up in the morning, the garden side at noon, the west faces in the evening; the cantilevers shade veranda and entrance.", "Ein Sonnentag in 24 Sekunden: morgens die Ostseiten, mittags die Gartenseite, abends die Westseiten; die Auskragungen beschatten Veranda und Eingang."), 24, True, [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 24, "pose": "self-weight", "ease": "smooth"}], [{"id": "morning", "fromS": 0, "toS": 8, "title": T("Morning", "Morgen")}, {"id": "noon", "fromS": 8, "toS": 16, "title": T("Midday", "Mittag")}, {"id": "evening", "fromS": 16, "toS": 24, "title": T("Evening", "Abend")}], [{"t": 12, "kind": "thermal", "title": T("Solar noon", "Sonnenhöchststand")}], [day("wall-east", (0.2, 0.9, 0.2, 0, 0.2)), day("wall-south", (0.8, 0.4, 0.8, 0.4, 0.8)), day("wall-west", (0.2, 0, 0.2, 0.9, 0.2)), day("glazing", (0.5, 0.4, 0.6, 0.4, 0.5)), day("veranda", (0.6, 0.8, 0.5, 0.8, 0.6)), day("pool-water", (0.9, 0.7, 0.95, 0.7, 0.9))]),
        clip("swing", T("Swing", "Schaukeln"), T(f"The swing as a pendulum of {SWING_L:.2f} m length with its natural period of {period:.2f} s.", "Die Schaukel als Pendel von " + f"{SWING_L:.2f}".replace(".", ",") + " m Länge mit ihrer Eigenperiode von " + f"{period:.2f}".replace(".", ",") + " s."), period, True, [{"t": 0, "pose": "swing-out", "ease": "smooth"}, {"t": R(period / 2), "pose": "swing-out", "ease": "smooth", "bones": {"swing-seat": {"angleDeg": -25}}}, {"t": period, "pose": "swing-out", "ease": "smooth"}], [{"id": "forth", "fromS": 0, "toS": R(period / 2), "title": T("Forth", "Hin")}, {"id": "back", "fromS": R(period / 2), "toS": period, "title": T("Back", "Zurück")}], [{"t": R(period / 4), "kind": "motion", "title": T("Lowest point, highest speed", "Tiefster Punkt, höchste Geschwindigkeit")}], []),
        clip("doors-open", T("Doors open", "Türen öffnen"), T("The sliding glass panels of the dining room and of the loggia run open along their tracks and close again.", "Die Schiebeflügel des Essraums und der Loggia fahren in ihren Schienen auf und wieder zu."), 8, True, [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 4, "pose": "glazing-open", "ease": "smooth"}, {"t": 8, "pose": "self-weight", "ease": "smooth"}], [{"id": "opening", "fromS": 0, "toS": 4, "title": T("Opening", "Öffnen")}, {"id": "closing", "fromS": 4, "toS": 8, "title": T("Closing", "Schliessen")}], [{"t": 4, "kind": "motion", "title": T("Fully open", "Ganz offen")}], []),
        clip("load-ramp", T("Load ramp", "Lastaufbau"), T("The imposed load rises from zero to its full value on both cantilevers and the back span and holds.", "Die Nutzlast steigt auf beiden Auskragungen und dem Rückfeld von null auf den vollen Wert und hält."), 6, False, [{"t": 0, "pose": "live-load", "ease": "smooth"}, {"t": 6, "pose": "live-load", "ease": "smooth"}], [{"id": "ramp", "fromS": 0, "toS": 4, "title": T("Ramp", "Aufbau")}, {"id": "hold", "fromS": 4, "toS": 6, "title": T("Hold", "Halten")}], [{"t": 4, "kind": "load-on", "title": T("Imposed load at full value", "Nutzlast vollständig")}], [{"target": f"load:{l['id']}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 6, "v": 1}]} for l in live]),
    ]
    tags = [("house", "Haus"), ("single-family", "Einfamilienhaus"), ("plain-site", "ebenes Grundstück"), ("street-access", "Zugang von der Strasse"), ("bridge-wall", "Brückenwand"), ("cantilever", "Auskragung"), ("flat-roof", "Flachdach"), ("pool", "Pool"), ("veranda", "Veranda"), ("swing", "Schaukel"), ("loggia", "Loggia"), ("roof-balcony", "Dachbalkon"), ("pipe-railing", "Rohrgeländer")]
    refs = [
        {"id": "en-1991-1-1", "citation": "EN 1991-1-1:2002 Eurocode 1, Part 1-1: densities, self-weight, imposed loads for buildings (category A floors 2.0 kN/m², balconies 4.0 kN/m²; reinforced concrete 25 kN/m³)."},
        {"id": "en-1991-1-3", "citation": "EN 1991-1-3:2003 Eurocode 1, Part 1-3: snow loads."},
        {"id": "en-1991-1-4", "citation": "EN 1991-1-4:2005 Eurocode 1, Part 1-4: wind actions."},
        {"id": "en-1992-1-1", "citation": "EN 1992-1-1:2004 Eurocode 2, Part 1-1, Table 3.1 (C30/37, E_cm = 33 GPa) and 7.4 (deflection limit span/250)."},
        {"id": "en-10210-2", "citation": "EN 10210-2:2019 Hot finished steel structural hollow sections: CHS 139.7 x 5.0 (A 21.2 cm², I 481 cm⁴, 16.6 kg/m)."},
        {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, tabulated design thermal values."},
        {"id": "en-iso-6946", "citation": "EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance."},
        {"id": "en-673", "citation": "EN 673:2011 Glass in building, thermal transmittance (triple glazing U_g about 0.6 W/m²K)."},
        {"id": "en-iso-10077-1", "citation": "EN ISO 10077-1:2017 Thermal performance of windows, doors and shutters."},
        {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes (C24, E 11 GPa)."},
        {"id": "din-18065", "citation": "DIN 18065:2020 Stairs in buildings: rise at most 190 mm in dwellings, going at least 260 mm, 2 R + G = 590 to 650 mm."},
        {"id": "din-18008-4", "citation": "DIN 18008-4:2013 Glass in building, barrier glazing (railing height 1.0 to 1.1 m)."},
        {"id": "ral-2004", "citation": "RAL 2004 Reinorange (pure orange), RAL Classic colour collection."},
        {"id": "authored", "citation": "Dimensions and catalogue-typical values chosen by the author of this house."},
    ]
    mats = []
    for mid, (title, tone, emis, absorb, rho, lam, cp, emod, strength, ref) in MATS.items():
        m = {"id": mid, "title": title, "emissivity": emis, "solarAbsorptivity": absorb, "densityKgM3": rho, "conductivityWmK": lam, "specificHeatJKgK": cp, "source": "authored-estimate" if ref == "authored" else "literature", "reference": ref}
        if emod:
            m["elasticModulusPa"] = emod
        if strength:
            m["strengthPa"] = strength
        mats.append(m)
    ground_ids = [s.id for s in models[3] if not isinstance(s, (Cap, Pipe)) and CAT[s.cat][0] == "ground" and s.bone == "site" and s.d3]
    asset = {
        "id": SLUG, "category": "houses",
        "title": T("Twin Cantilever House", "Haus mit Doppelauskragung"),
        "summary": T("A modern two-storey single-family house of two crossing bars on a plain garden plot: an 8 x 16 m ground-floor bar and a 7 x 22 m upper bar that crosses it and cantilevers 7 m over the veranda and 4 m over the entrance as storey-high bridge walls with rows of tiny windows; the garden end of the long cantilever is a frameless glass front behind a loggia with a glass-plate railing, the roof over it is a balcony with a curved pure orange pipe railing, a lap pool lies parallel to the ground bar beyond a larch veranda, and a swing hangs under the 7 m cantilever.", "Ein modernes zweigeschossiges Einfamilienhaus aus zwei gekreuzten Riegeln auf ebenem Gartengrundstück: ein Erdgeschossriegel von 8 x 16 m und ein oberer Riegel von 7 x 22 m, der ihn kreuzt und als geschosshohe Brückenwände mit Reihen winziger Fenster 7 m über die Veranda und 4 m über den Eingang auskragt; das Gartenende der langen Auskragung ist eine rahmenlose Glasfront hinter einer Loggia mit Glasscheibengeländer, das Dach darüber ist ein Balkon mit geschwungenem reinorangem Rohrgeländer, ein Schwimmbecken liegt parallel zum Erdgeschossriegel hinter einer Lärchenveranda, und unter der 7-m-Auskragung hängt eine Schaukel."),
        "tags": [{"id": i, "title": T(i.replace("-", " "), de)} for i, de in tags],
        "provenance": {"author": "Semio staffage house authors (04)", "method": "handcrafted", "created": "2026-12-10", "references": refs, "notes": T("Plot 28 x 35 m, terrain block down to -3.00 m. Finished ground floor at +0.30 m above the lawn (drawing level 0.00), upper floor at +3.40 m, roof terrace at +6.55 m, parapet +6.85 m, railing pipe top +7.65 m, roof of the glazed stair house +8.95 m. The mass counts the building on its raft (bones house, both cantilevers, swing and sliding panel); the soil of the terrain block, the veranda, the pool shell and the pool water are not counted.", "Grundstück 28 x 35 m, Geländeblock bis -3,00 m. Fertigboden Erdgeschoss +0,30 m über dem Rasen (Zeichnungskote 0,00), Obergeschoss +3,40 m, Dachterrasse +6,55 m, Attika +6,85 m, Oberkante Geländerrohr +7,65 m, Dach des verglasten Treppenhauses +8,95 m. Die Masse zählt das Gebäude auf seiner Bodenplatte (Knochen Haus, beide Auskragungen, Schaukel und Schiebeflügel); das Erdreich des Geländeblocks, die Veranda, die Poolschale und das Poolwasser sind nicht gezählt.")},
        "dimensions": {"heightM": R(HH_ROOF - DATUM), "widthM": PLOT[1] - PLOT[0], "depthM": PLOT[3] - PLOT[2], "massKg": total},
        "materials": mats,
        "rig": {"kind": "structural", "root": "site", "bones": bones},
        "anchors": anchors,
        "representations": {str(SCALES[L]): representation(L, models[L]) for L in range(4)},
        "symbols": [],
        "poses": poses,
        "clips": clips,
        "thermal": {
            "environment": {"airTempC": 24, "meanRadiantTempC": 26, "skyTempC": 8, "groundTempC": 18, "relativeHumidity": 0.5, "windMS": 2, "windDirectionDeg": 0, "solarWM2": 800, "diffuseFraction": 0.2, "pressurePa": 101325},
            "passengers": [], "operating": [], "regions": regions, "emitters": [],
            "assumptions": [
                T("Walls, roofs, soffits and glazing are conditioned elements with an interior at 21 degC: walls U about 0.18 W/m²K, roofs 0.16, soffits 0.15, triple glazing with frame 0.6 W/m²K (EN 673, EN ISO 10077-1); each build-up is one resistance.", "Wände, Dächer, Untersichten und Verglasung sind konditionierte Bauteile mit 21 °C innen: Wände U etwa 0,18 W/m²K, Dächer 0,16, Untersichten 0,15, Dreifachverglasung mit Rahmen 0,6 W/m²K (EN 673, EN ISO 10077-1); jeder Aufbau ist ein Widerstand."),
                T("Installed power: air-to-water heat pump 2.8 kW electrical input, pool circulation pump 0.75 kW, twelve 15 W LED downlights in the cantilever soffits; all authored estimates.", "Installierte Leistung: Luft-Wasser-Wärmepumpe 2,8 kW elektrisch, Pool-Umwälzpumpe 0,75 kW, zwölf LED-Einbauleuchten zu 15 W in den Untersichten; alles Schätzwerte der Autorin."),
            ],
        },
        "structure": {
            "gravityMS2": 9.81, "dynamics": "quasi-static", "supports": ["foundation"], "clinical": False,
            "assumptions": [
                T("Each cantilever is a storey-high bridge wall: two 200 mm reinforced concrete side walls, 3.35 m deep from the underside of the floor slab to the top of the roof slab (I = 2 x 0.2 x 3.35³ / 12 = 1.253 m⁴, E = 33 GPa), pierced only by 0.4 x 0.4 m windows near mid-height; they run on as the back span over the 11 m deep supporting volume (entrance block and ground bar), 1.57 times the 7 m span.", "Jede Auskragung ist eine geschosshohe Brückenwand: zwei 200 mm Stahlbeton-Seitenwände, 3,35 m hoch von Unterkante Bodenplatte bis Oberkante Dachplatte (I = 2 x 0,2 x 3,35³ / 12 = 1,253 m⁴, E = 33 GPa), nur von 0,4 x 0,4 m Fenstern nahe der halben Höhe durchbrochen; sie laufen als Rückfeld über das 11 m tiefe tragende Volumen (Eingangsblock und Erdgeschossriegel) weiter, das 1,57-Fache der Spannweite von 7 m."),
                T("The house bone carries the ground storey and the back span and stands fixed on its raft; the cantilever bones carry everything beyond the support lines z = 8 m and z = -3 m (walls, slabs, finishes, glazing, parapets, railing) as uniform mass.", "Der Knochen Haus trägt Erdgeschoss und Rückfeld und steht eingespannt auf der Bodenplatte; die Auskragungsknochen tragen alles jenseits der Auflagerlinien z = 8 m und z = -3 m (Wände, Platten, Ausbau, Verglasung, Attiken, Geländer) als gleichmässige Masse."),
            ],
        },
        "volumes": {str(SCALES[L]): volume(L, models[L]) for L in range(4)},
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": {
            "site": {"terrain": "plain", "access": "street", "slopePercent": 0, "terrainSolids": ground_ids},
            "storeys": [
                {"id": "ground-floor", "title": T("Ground floor", "Erdgeschoss"), "floorLevelM": FFL0, "heightM": R(CEIL0 - FFL0), "belowGrade": False, "layout": layout(0)},
                {"id": "upper-floor", "title": T("Upper floor", "Obergeschoss"), "floorLevelM": FFL1, "heightM": R(CEIL1 - FFL1), "belowGrade": False, "layout": layout(1)},
            ],
            "cantilevers": [
                {"id": "garden-cantilever", "storey": "upper-floor", "spanM": 7.0, "structure": "bridge-wall", "roof": "balcony"},
                {"id": "street-cantilever", "storey": "upper-floor", "spanM": 4.0, "structure": "bridge-wall", "roof": "plain"},
            ],
            "pipes": [{"id": "orange-pipe", "role": "railing", "colour": T("pure orange", "Reinorange"), "ral": "RAL 2004", "outerDiameterM": PIPE_D}],
            "features": ["pool", "veranda", "swing", "loggia", "roof-balcony"],
            "stairs": [{"id": "main-stair", "from": {"storey": "ground-floor", "room": "hall"}, "to": {"storey": "upper-floor", "room": "corridor"}, "outline": [[R(x), R(z - ZC)] for x, z in rect(*STAIR_X, STAIR_Z0, STAIR_Z1)], "widthM": R(STAIR_X[1] - STAIR_X[0]), "risers": RISERS, "riseM": round(RISE0, 4), "goingM": GOING, "well": [[R(x), R(z - ZC)] for x, z in rect(*STAIR_X, WELL_Z0, STAIR_Z1)]}],
            "grossFloorAreaM2": 303,
        },
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}, ms


def main():
    """🖨️ Writes the full document and the probe copy."""
    doc, ms = document()
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
    probe = json.loads(json.dumps(doc))
    probe["asset"]["category"] = "components"
    probe["asset"].pop("building", None)
    for rep in probe["asset"]["representations"].values():
        rep.pop("drawings", None)
    os.makedirs(os.path.join(HERE, "🗑️generated"), exist_ok=True)
    with open(os.path.join(HERE, "🗑️generated", "probe.json"), "w", encoding="utf-8") as f:
        json.dump(probe, f, ensure_ascii=False, separators=(",", ":"))
    a = doc["asset"]
    print("written", os.path.getsize(os.path.join(HERE, "🔣️.json")), "bytes; mass", a["dimensions"]["massKg"])
    for b, (m, c) in ms.items():
        print(" ", b, round(m), [round(v, 2) for v in c])
    for k, v in a["volumes"].items():
        r = a["representations"][k]
        print(k, "body", len(v["body"]), "thermal", len(v["thermal"]), "structure", len(v["structure"]), "views", [len(r["geometry"][x]) for x in ("elevation", "front", "plan")], "drawings", [(d["id"], len(d["geometry"])) for d in r.get("drawings", [])])


if __name__ == "__main__":
    main()
