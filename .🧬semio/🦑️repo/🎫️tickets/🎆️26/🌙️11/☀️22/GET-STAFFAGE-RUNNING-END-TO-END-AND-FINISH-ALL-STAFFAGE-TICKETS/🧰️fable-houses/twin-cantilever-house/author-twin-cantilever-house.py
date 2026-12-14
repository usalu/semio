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
SOFFIT = 2.85
STAIR_X = (4.4, 5.4)
STAIR_Z0 = 1.5
RISERS = 18
GOING = 0.28
RISE0 = (FFL1 - FFL0) / RISERS
RISE1 = (DECK1 - FFL1) / RISERS
STAIR_Z1 = STAIR_Z0 + (RISERS - 1) * GOING
HATCH_Z0 = 2.5
VER_STRIP = (0.0, 16.0, 8.0, 11.2)
VER_TONGUE = (4.0, 11.0, 11.2, 15.3)
VER_TOP = 0.28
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
SWING = (7.5, SOFFIT, 12.5)
SWING_L = 2.35
ROPE_D = 0.016
TINY = 0.40
TINY_Y = (4.70, 5.10)
TINY_Z = [round(-5.8 + 1.6 * k, 3) for k in range(12)]
LOG_Z = 13.5
LOG_FLOOR = 3.30
LOG_RAIL_Z = 14.90
LOG_PANES = ((4.4, 6.48), (6.42, 8.58), (8.52, 10.6))
LOG_TRAVEL = 2.0
SEC_A_X = 4.9
SEC_B_Z = 4.4
SEC_C_Z = 12.07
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
    "swing": ("detail", None, None), "column": ("body", "concrete", None),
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
        s.sheet, s.rep, s.d2, s.d3, s.ub, s.seen = kw.get("sheet", False), kw.get("rep"), kw.get("d2", True), kw.get("d3", True), kw.get("ub", False), kw.get("seen", "xyz")
        s.ug, s.isbox, s.mass, s.th = kw.get("ug", CAT[cat][2]), kw.get("isbox", False), kw.get("mass", True), kw.get("th", False)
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


def walls(out, L, name, x0, x1, z0, z1, y0, y1, sides, openings, regions, ub=False):
    """🧱️ The layered outer walls of a box volume: `sides` of "z0", "z1" (through walls along x) and "x0", "x1" (walls between them)."""
    layers = {0: [("render", 0.0, RENDER, "render", "render"), ("insulation", RENDER, RENDER + INSUL, "mineral-wool", "ins"), ("core", RENDER + INSUL, WALL, "concrete", "wall")], 1: [("insulation", 0.0, WALL - CORE, "mineral-wool", "ins"), ("core", WALL - CORE, WALL, "concrete", "wall")]}.get(L, [("wall", 0.0, WALL, "concrete", "wall")])
    for side in sides:
        for lname, d0, d1, mat, cat in layers:
            holes = [rect(a0, a1, b0, b1) for a0, a1, b0, b1, *_ in openings.get(side, [])]
            sid = f"{name}-{side}-{lname}"
            if side in ("z0", "z1"):
                t0, t1 = (z0 + d0, z0 + d1) if side == "z0" else (z1 - d1, z1 - d0)
                out.append(Sol(sid, "z", rect(x0 + d0, x1 - d0, y0, y1), t0, t1, mat, cat, holes=holes, region=regions[side], ub=ub))
            else:
                t0, t1 = (x0 + d0, x0 + d1) if side == "x0" else (x1 - d1, x1 - d0)
                za = z0 + d1 if "z0" in sides else z0
                zb = z1 - d1 if "z1" in sides else z1
                out.append(Sol(sid, "x", rect(y0, y1, za, zb), t0, t1, mat, cat, holes=[[(b, a) for a, b in h] for h in holes], region=regions[side], ub=ub))


def glazing(out, L, wid, side, pos, a0, a1, b0, b1, kind="win", bone="house", depth=0.12, ub=False):
    """🪟️ The filling of a wall opening: glass with its frame, a door leaf or nothing; `pos` is the outer face coordinate of the wall."""
    sign = {"z0": 1, "x0": 1, "z1": -1, "x1": -1}[side]
    c = pos + sign * depth
    ax = "z" if side in ("z0", "z1") else "x"
    mk = lambda id, a0, a1, b0, b1, t, mat, cat, holes=(), **kw: out.append(Sol(id, ax, rect(a0, a1, b0, b1) if ax == "z" else rect(b0, b1, a0, a1), min(c - t / 2, c + t / 2), max(c - t / 2, c + t / 2), mat, cat, holes=[h if ax == "z" else [(q, p) for p, q in h] for h in holes], bone=bone, ub=ub, region="glazing", **kw))
    if kind == "door":
        mk(f"{wid}-leaf", a0, a1, b0, b1, 0.07 if L < 3 else 0.10, "frame", "door")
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


def iwall(out, id, axis, t0, t1, a0, a1, storey, doors=(), mat="plasterboard", thick=None):
    """🚪️ An interior wall across `axis` between `a0` and `a1` with door openings; returns the door records for the plans."""
    y0, y1 = (FFL0 - 0.01, CEIL0) if storey == 0 else (FFL1 - 0.01, CEIL1)
    ffl = FFL0 if storey == 0 else FFL1
    holes = [rect(d0, d1, ffl, ffl + 2.1) for d0, d1 in doors]
    cat = "iwall" if mat == "plasterboard" else "wall"
    if axis == "x":
        out.append(Sol(id, "x", rect(y0, y1, a0, a1), t0, t1, mat, cat, holes=[[(b, a) for a, b in h] for h in holes], inside=True, ub=storey == 1))
    else:
        out.append(Sol(id, "z", rect(a0, a1, y0, y1), t0, t1, mat, cat, holes=holes, inside=True, ub=storey == 1))


OPENINGS = {
    "bar": {
        "z1": [(0.9, 3.5, FFL0, 2.70, "win", "office-glazing"), (5.0, 10.0, FFL0, 2.70, "slide", "dining-sliding"), (11.6, 15.2, FFL0, 2.70, "win", "living-glazing")],
        "z0": [(1.2, 2.8, 1.90, 2.60, "win", "bath-window"), (5.6, 6.5, FFL0, FFL0 + 2.1, "idoor", "hall-door"), (11.8, 15.0, 1.90, 2.60, "win", "living-clerestory")],
        "x0": [(4.6, 6.8, 1.20, 2.60, "win", "office-window")],
        "x1": [(2.0, 6.0, FFL0, 2.70, "win", "living-west-glazing")],
    },
    "ent": {"z0": [(5.4, 6.4, FFL0, FFL0 + 2.1, "door", "front-door"), (8.4, 9.6, 1.90, 2.60, "win", "technical-window")]},
    "up": {
        "z0": [(4.6, 7.3, FFL1, 5.90, "win", "bedroom-2-glazing"), (7.7, 10.4, FFL1, 5.90, "win", "bedroom-3-glazing")],
        "x0": [(z - TINY / 2, z + TINY / 2, TINY_Y[0], TINY_Y[1], "win", f"tiny-e-{k + 1:02d}") for k, z in enumerate(TINY_Z)],
        "x1": [(z - TINY / 2, z + TINY / 2, TINY_Y[0], TINY_Y[1], "win", f"tiny-w-{k + 1:02d}") for k, z in enumerate(TINY_Z)],
    },
}
IWALLS = [
    ("gf-cross-wall", "x", 4.2, 4.4, 0.4, 7.6, 0, [(0.5, 1.4), (6.6, 7.5)], "concrete"),
    ("gf-stair-wall", "x", 5.4, 5.5, STAIR_Z0, STAIR_Z1, 0, [], "plasterboard"),
    ("gf-bath-wall", "z", 3.18, 3.30, 0.4, 4.2, 0, [], "plasterboard"),
    ("gf-technical-wall", "x", 7.40, 7.52, -2.6, 0.0, 0, [(-1.7, -0.8)], "plasterboard"),
    ("uf-bedroom-wall", "x", 7.44, 7.56, -6.6, -2.0, 1, [], "plasterboard"),
    ("uf-bedrooms-wall", "z", -2.0, -1.88, 4.4, 10.6, 1, [(6.3, 7.2), (7.8, 8.7)], "plasterboard"),
    ("uf-bath-wall-a", "x", 6.70, 6.82, -1.88, 1.0, 1, [(-1.0, -0.1)], "plasterboard"),
    ("uf-bath-wall-b", "z", 1.0, 1.12, 6.70, 10.6, 1, [], "plasterboard"),
    ("uf-stair-wall", "x", 5.4, 5.5, STAIR_Z0, STAIR_Z1, 1, [], "plasterboard"),
    ("uf-suite-wall", "z", 7.38, 7.50, 4.4, 10.6, 1, [(5.6, 6.5)], "plasterboard"),
    ("uf-master-bath-wall", "x", 6.70, 6.82, 7.50, 10.5, 1, [(8.3, 9.2)], "plasterboard"),
    ("uf-master-wall", "z", 10.5, 10.62, 4.4, 10.6, 1, [(5.0, 5.9)], "plasterboard"),
]
FURNITURE = [
    ("kitchen-counter", 6.9, 10.4, 0.4, 1.0, 0, 0.0, 0.9, "furniture", 1), ("kitchen-tall-units", 5.6, 6.9, 0.4, 1.0, 0, 0.0, 2.1, "furniture", 1), ("kitchen-island", 7.2, 9.6, 2.2, 3.2, 0, 0.0, 0.9, "furniture", 1),
    ("dining-table-top", 6.4, 8.8, 5.3, 6.3, 0, 0.71, 0.75, "furniture", 1), ("dining-table-leg-a", 6.6, 6.68, 5.4, 6.2, 0, 0.0, 0.71, "furniture", 0), ("dining-table-leg-b", 8.52, 8.6, 5.4, 6.2, 0, 0.0, 0.71, "furniture", 0),
    ("sofa-seat", 11.8, 14.6, 1.2, 2.15, 0, 0.0, 0.42, "furniture", 1), ("sofa-back", 11.8, 14.6, 1.0, 1.2, 0, 0.0, 0.8, "furniture", 0), ("coffee-table", 12.6, 13.8, 3.0, 3.6, 0, 0.0, 0.35, "furniture", 0),
    ("gf-shower-tray", 0.4, 1.8, 0.4, 1.3, 0, 0.0, 0.05, "ceramic", 1), ("gf-wc", 3.1, 3.48, 0.4, 0.98, 0, 0.0, 0.42, "ceramic", 1), ("gf-basin", 2.0, 2.8, 2.7, 3.18, 0, 0.75, 0.9, "ceramic", 1),
    ("office-desk", 0.5, 2.1, 6.8, 7.5, 0, 0.0, 0.74, "furniture", 1), ("office-daybed", 0.5, 1.4, 3.4, 5.4, 0, 0.0, 0.45, "furniture", 1),
    ("hall-wardrobe", 4.4, 5.0, -2.6, -1.0, 0, 0.0, 2.1, "furniture", 1), ("buffer-tank", 9.8, 10.5, -2.5, -1.8, 0, 0.0, 1.9, "unit", 1), ("hydraulic-module", 8.9, 9.5, -0.6, 0.0, 0, 0.5, 1.7, "unit", 1),
    ("master-bed", 8.5, 10.5, 11.0, 12.8, 1, 0.0, 0.45, "furniture", 1), ("master-wardrobe", 4.4, 5.0, 7.6, 10.3, 1, 0.0, 2.3, "furniture", 1), ("master-tub", 8.6, 10.4, 7.7, 8.5, 1, 0.0, 0.55, "ceramic", 1),
    ("master-wc", 10.02, 10.6, 9.6, 9.98, 1, 0.0, 0.42, "ceramic", 1), ("master-basin", 7.0, 8.2, 9.98, 10.5, 1, 0.75, 0.9, "ceramic", 1),
    ("bed-2", 4.5, 5.4, -6.4, -4.4, 1, 0.0, 0.45, "furniture", 1), ("wardrobe-2", 4.4, 6.0, -2.6, -2.0, 1, 0.0, 2.3, "furniture", 1), ("bed-3", 9.6, 10.5, -6.4, -4.4, 1, 0.0, 0.45, "furniture", 1), ("wardrobe-3", 9.0, 10.6, -2.6, -2.0, 1, 0.0, 2.3, "furniture", 1),
    ("uf-shower-tray", 9.2, 10.6, -1.88, -0.98, 1, 0.0, 0.05, "ceramic", 1), ("uf-wc", 10.02, 10.6, 0.3, 0.68, 1, 0.0, 0.42, "ceramic", 1), ("uf-basin", 7.4, 8.6, 0.52, 1.0, 1, 0.75, 0.9, "ceramic", 1),
    ("study-desk", 8.4, 10.5, 3.0, 3.8, 1, 0.0, 0.74, "furniture", 1), ("study-shelf", 6.6, 10.2, 6.98, 7.38, 1, 0.0, 2.0, "furniture", 0),
]
DOORS = [
    ("front-door", 5.4, -2.88, 1.0, 0, 90, 0), ("hall-door", 5.6, 0.2, 0.9, 0, 90, 0), ("bath-door", 4.3, 0.5, 0.9, 90, 180, 0), ("office-door", 4.3, 7.5, 0.9, 180, 270, 0), ("technical-door", 7.46, -1.7, 0.9, 0, 90, 0),
    ("bedroom-2-door", 6.3, -1.94, 0.9, 270, 360, 1), ("bedroom-3-door", 8.7, -1.94, 0.9, 180, 270, 1), ("uf-bath-door", 6.76, -1.0, 0.9, 0, 90, 1), ("suite-door", 5.6, 7.44, 0.9, 0, 90, 1),
    ("master-bath-door", 6.76, 8.3, 0.9, 0, 90, 1), ("master-door", 5.0, 10.56, 0.9, 0, 90, 1),
]
ROOMS = [
    ("living", T("Living", "Wohnen"), 0, 36.0), ("kitchen-dining", T("Kitchen and dining", "Kochen und Essen"), 0, 39.4), ("office", T("Study", "Arbeitszimmer"), 0, 16.3), ("gf-bath", T("Shower bath", "Duschbad"), 0, 10.6),
    ("hall", T("Entrance hall", "Eingangshalle"), 0, 7.8), ("technical", T("Technical room", "Technikraum"), 0, 8.0), ("bedroom-2", T("Children's room 1", "Kinderzimmer 1"), 1, 14.0), ("bedroom-3", T("Children's room 2", "Kinderzimmer 2"), 1, 14.0),
    ("lobby", T("Hallway", "Flur"), 1, 7.8), ("uf-bath", T("Bathroom", "Bad"), 1, 10.9), ("gallery", T("Gallery", "Galerie"), 1, 31.9), ("dressing", T("Dressing room", "Ankleide"), 1, 6.9),
    ("master-bath", T("Master bathroom", "Elternbad"), 1, 11.3), ("master-bedroom", T("Master bedroom", "Elternzimmer"), 1, 17.2), ("loggia", T("Loggia", "Loggia"), 1, 8.7),
]


def stair(out, L, id, y0, rise, storey):
    """🪜️ One straight flight of 18 risers along +z in the stair slot."""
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
    out.append(Sol(id, "x", prof, STAIR_X[0], STAIR_X[1], "concrete", "stair", inside=True, ub=storey == 1))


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
    gravel = [(0.0, 16.0, 8.0, 11.55), (4.0, 11.0, 11.55, cop[2])]
    paved = [(5.0, 6.8, -4.55, -3.0), (5.2, 6.6, -9.5, -4.55)]

    def face(r, bottom=False):
        f = (["-u"] if r[0] == px0 else []) + (["+u"] if r[1] == px1 else []) + (["-w"] if r[2] == pz0 else []) + (["+w"] if r[3] == pz1 else []) + (["-v"] if bottom else [])
        return f or None

    o.append(box("terrain-soil-deep", px0, px1, DATUM, POOL_FLOOR - SHELL, pz0, pz1, "soil", "soil", sf=face(PLOT, True), region="terrain"))
    for k, r in enumerate(tile(PLOT, [shell])):
        o.append(box(f"terrain-soil-mid-{k + 1:02d}", r[0], r[1], POOL_FLOOR - SHELL, RAFT[0], r[2], r[3], "soil", "soil", sf=face(r), region="terrain"))
    for k, r in enumerate(tile((px0, px1, -11.0, pz1), raft + [shell])):
        o.append(box(f"terrain-soil-top-{k + 1:02d}", r[0], r[1], RAFT[0], -0.10, r[2], r[3], "soil", "soil", sf=face(r), region="terrain"))
    for k, r in enumerate(tile((px0, px1, -9.5, pz1), raft + gravel + paved + [cop])):
        o.append(box(f"terrain-lawn-{k + 1:02d}", r[0], r[1], -0.10, 0.0, r[2], r[3], "lawn", "lawn", sf=face(r), region="terrain"))
    for k, r in enumerate(gravel):
        o.append(box(f"terrain-gravel-{k + 1}", r[0], r[1], -0.10, 0.0, r[2], r[3], "gravel", "gravel", region="terrain"))
    o.append(box("terrain-street", px0, px1, RAFT[0], -0.12, pz0, -11.0, "asphalt", "asphalt", sf=["-u", "+u", "-w"], region="terrain"))
    o.append(box("terrain-sidewalk", px0, px1, -0.10, 0.0, -11.0, -9.5, "paving", "paving", sf=["-u", "+u"], region="terrain"))
    o.append(box("terrain-path", 5.2, 6.6, -0.10, 0.0, -9.5, -4.55, "paving", "paving", region="terrain"))
    o.append(box("terrain-entrance-step", 5.0, 6.8, -0.10, 0.14, -4.55, -4.2, "paving", "paving", region="terrain"))
    o.append(box("terrain-entrance-podium", 5.0, 6.8, -0.10, VER_TOP, -4.2, -3.0, "paving", "paving", region="terrain"))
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
    o.append(box("pool-technology-box", 14.8, 15.6, 0.0, 0.6, 16.3, 17.1, "larch", "step", bone="site", region="veranda"))

    if L == 0:
        n = int(round((VER_STRIP[3] - VER_STRIP[2]) / (BOARD + BOARD_GAP)))
        o.append(box("veranda-boards-strip", VER_STRIP[0], VER_STRIP[1], VER_TOP - BOARD_T, VER_TOP, VER_STRIP[2] + 0.004, VER_STRIP[2] + 0.004 + BOARD, "larch", "deck", bone="site", rep=(n, (0, 0, BOARD + BOARD_GAP)), d2=False))
        m = int((VER_TONGUE[3] - VER_TONGUE[2]) / (BOARD + BOARD_GAP))
        z0 = VER_STRIP[2] + 0.004 + n * (BOARD + BOARD_GAP)
        o.append(box("veranda-boards-tongue", VER_TONGUE[0], VER_TONGUE[1], VER_TOP - BOARD_T, VER_TOP, z0, z0 + BOARD, "larch", "deck", bone="site", rep=(m, (0, 0, BOARD + BOARD_GAP)), d2=False))
        o.append(box("veranda-board-closing", VER_TONGUE[0], VER_TONGUE[1], VER_TOP - BOARD_T, VER_TOP, z0 + m * (BOARD + BOARD_GAP), VER_TONGUE[3], "larch", "deck", bone="site", d2=False))
        o.append(box("veranda-deck-strip", *VER_STRIP[:2], VER_TOP - BOARD_T, VER_TOP, *VER_STRIP[2:], "larch", "deck", bone="site", d3=False, seen="yz"))
        o.append(box("veranda-deck-tongue", *VER_TONGUE[:2], VER_TOP - BOARD_T, VER_TOP, *VER_TONGUE[2:], "larch", "deck", bone="site", d3=False, seen="yz"))
        for k in range(n + m + 1):
            a = VER_STRIP[2] + 0.004 + k * (BOARD + BOARD_GAP)
            o.append(box(f"veranda-board-end-{k + 1:02d}", *(VER_STRIP if k < n else VER_TONGUE)[:2], VER_TOP - BOARD_T, VER_TOP, a, a + BOARD if k < n + m else VER_TONGUE[3], "larch", "deck", bone="site", d3=False, seen="x"))
        o.append(box("veranda-joists-strip", 0.02, 0.02 + JOIST_W, 0.0, VER_TOP - BOARD_T, VER_STRIP[2], VER_STRIP[3], "larch", "joist", bone="site", rep=(27, (0.612, 0, 0))))
        o.append(box("veranda-block-strip", *VER_STRIP[:2], 0.0, VER_TOP, *VER_STRIP[2:], "larch", "deck", bone="site", d2=False, d3=False, th=True, region="veranda"))
        o.append(box("veranda-block-tongue", *VER_TONGUE[:2], 0.0, VER_TOP, *VER_TONGUE[2:], "larch", "deck", bone="site", d2=False, d3=False, th=True, region="veranda"))
        o.append(box("veranda-joists-tongue", 4.02, 4.02 + JOIST_W, 0.0, VER_TOP - BOARD_T, VER_TONGUE[2], VER_TONGUE[3], "larch", "joist", bone="site", rep=(12, (0.628, 0, 0))))
    else:
        o.append(box("veranda-deck-strip", *VER_STRIP[:2], 0.0, VER_TOP, *VER_STRIP[2:], "larch", "deck", bone="site", region="veranda"))
        o.append(box("veranda-deck-tongue", *VER_TONGUE[:2], 0.0, VER_TOP, *VER_TONGUE[2:], "larch", "deck", bone="site", region="veranda"))
    o.append(box("veranda-step-east", 0.0, 4.0, 0.0, 0.14, 11.2, 11.55, "larch", "step", bone="site", region="veranda"))
    o.append(box("veranda-step-west", 11.0, 16.0, 0.0, 0.14, 11.2, 11.55, "larch", "step", bone="site", region="veranda"))
    o.append(box("veranda-step-pool", 4.0, 11.0, 0.0, 0.14, 15.3, cop[2], "larch", "step", bone="site", region="veranda"))

    cross = [(0, 0), (4, 0), (4, -7), (11, -7), (11, 0), (16, 0), (16, 8), (11, 8), (11, 15), (4, 15), (4, 8), (0, 8)]
    stair_hole = rect(STAIR_X[0], STAIR_X[1], STAIR_Z0, STAIR_Z1)
    o.append(plate("raft", [(0, 0), (4, 0), (4, -3), (11, -3), (11, 0), (16, 0), (16, 8), (0, 8)], RAFT[0], RAFT[1], "concrete", "raft", buried=True, region="terrain", bone="house"))
    reg_bar = {"z0": "wall-north", "z1": "wall-south", "x0": "wall-east", "x1": "wall-west"}
    walls(o, L, "bar-wall", *BAR[:2], *BAR[2:], RAFT[1], CEIL0, ["z0", "z1", "x0", "x1"], OPENINGS["bar"], reg_bar)
    walls(o, L, "entrance-wall", *ENT[:2], *ENT[2:], RAFT[1], CEIL0, ["z0", "x0", "x1"], OPENINGS["ent"], reg_bar)
    walls(o, L, "upper-wall", *UP[:2], *UP[2:], SLAB1[1], CEIL1, ["z0", "x0", "x1"], OPENINGS["up"], reg_bar, ub=True)
    for name, vol in (("bar", BAR), ("ent", ENT), ("up", UP)):
        for side, ops in OPENINGS[name].items():
            pos = {"z0": vol[2], "z1": vol[3], "x0": vol[0], "x1": vol[1]}[side]
            for a0, a1, b0, b1, kind, wid in ops:
                if kind == "idoor":
                    if L < 2:
                        o.append(Sol(f"{wid}-leaf", "z", rect(a0, a1, b0, b1), pos + 0.18, pos + 0.225, "furniture", "door", inside=True))
                elif kind == "slide":
                    mid = (a0 + a1) / 2
                    glazing(o, L, f"{wid}-fixed", side, pos, a0, mid, b0, b1, depth=0.10 if L == 0 else 0.10)
                    glazing(o, L, f"{wid}-panel", side, pos, mid - 0.06, a1, b0, b1, bone="sliding-door", depth=0.18 if L == 0 else 0.10 + (GLASS_T if L < 3 else 0.10))
                else:
                    glazing(o, L, wid, side, pos, a0, a1, b0, b1, kind=kind, ub=name == "up")

    gt = GLASS_T if L < 3 else 0.10
    zin = LOG_Z - 2 * gt - 0.014
    if L == 0:
        o.append(plate("slab-upper", cross, *SLAB1, "concrete", "slab", holes_xz=[stair_hole], region="roof", ub=True))
        o.append(box("floor-ground-bar", 0.4, 15.6, RAFT[1], FFL0, 0.4, 7.6, "screed", "floor", inside=True))
        o.append(box("floor-ground-entrance", 4.4, 10.6, RAFT[1], FFL0, -2.6, 0.0, "screed", "floor", inside=True))
        o.append(plate("floor-upper", [(4.4, -6.6), (10.6, -6.6), (10.6, zin), (4.4, zin), (4.4, STAIR_Z1), (5.4, STAIR_Z1), (5.4, STAIR_Z0), (4.4, STAIR_Z0)], SLAB1[1], FFL1, "screed", "floor", inside=True, ub=True))
        o.append(plate("roof-upper-slab", rect(*UP), *ROOF_RC, "concrete", "slab", holes_xz=[rect(STAIR_X[0], STAIR_X[1], HATCH_Z0, STAIR_Z1)], region="roof", ub=True))
        o.append(plate("roof-upper-deck", [(4.4, -6.6), (10.6, -6.6), (10.6, 14.6), (4.4, 14.6), (4.4, STAIR_Z1 + 0.15), (5.55, STAIR_Z1 + 0.15), (5.55, HATCH_Z0 - 0.15), (4.4, HATCH_Z0 - 0.15)], ROOF_RC[1], DECK1, "roofing", "roof", region="roof", ub=True))
        y0p, yg = ROOF_RC[1], SLAB1[1]
    else:
        o.append(plate("slab-upper", cross, SLAB1[0], FFL1 if False else SLAB1[1], "concrete", "slab", holes_xz=[stair_hole], region="roof", ub=True))
        o.append(box("floor-ground-bar", 0.4, 15.6, RAFT[1], FFL0, 0.4, 7.6, "screed", "floor", inside=True))
        o.append(box("floor-ground-entrance", 4.4, 10.6, RAFT[1], FFL0, -2.6, 0.0, "screed", "floor", inside=True))
        o.append(plate("floor-upper", [(4.4, -6.6), (10.6, -6.6), (10.6, zin), (4.4, zin), (4.4, STAIR_Z1), (5.4, STAIR_Z1), (5.4, STAIR_Z0), (4.4, STAIR_Z0)], SLAB1[1], FFL1, "screed", "floor", inside=True, ub=True))
        o.append(plate("roof-upper-slab", rect(*UP), ROOF_RC[0], ROOF_RC[1], "concrete", "slab", holes_xz=[rect(STAIR_X[0], STAIR_X[1], HATCH_Z0, STAIR_Z1)], region="roof", ub=True))
        o.append(plate("roof-upper-deck", [(4.4, -6.6), (10.6, -6.6), (10.6, 14.6), (4.4, 14.6), (4.4, STAIR_Z1 + 0.15), (5.55, STAIR_Z1 + 0.15), (5.55, HATCH_Z0 - 0.15), (4.4, HATCH_Z0 - 0.15)], ROOF_RC[1], DECK1, "roofing", "roof", region="roof", ub=True))
        y0p, yg = ROOF_RC[1], SLAB1[1]
    o.append(box("roof-ground-east", 0.4, 4.0, yg, GROOF, 0.4, 7.6, "roofing", "roof", region="roof"))
    o.append(box("roof-ground-west", 11.0, 15.6, yg, GROOF, 0.4, 7.6, "roofing", "roof", region="roof"))
    for id, a in (("parapet-ground-east-n", (0, 4, 0, 0.4)), ("parapet-ground-east-s", (0, 4, 7.6, 8)), ("parapet-ground-east-end", (0, 0.4, 0.4, 7.6)), ("parapet-ground-west-n", (11, 16, 0, 0.4)), ("parapet-ground-west-s", (11, 16, 7.6, 8)), ("parapet-ground-west-end", (15.6, 16, 0.4, 7.6))):
        o.append(box(id, a[0], a[1], yg, PAR0, a[2], a[3], "concrete", "parapet", region="roof"))
    for id, a in (("parapet-upper-east", (4, 4.4, -7, 15)), ("parapet-upper-west", (10.6, 11, -7, 15)), ("parapet-upper-north", (4.4, 10.6, -7, -6.6)), ("parapet-upper-south", (4.4, 10.6, 14.6, 15))):
        o.append(box(id, a[0], a[1], y0p, PAR1, a[2], a[3], "concrete", "parapet", region="roof", ub=True))
    if L < 3:
        o.append(box("loggia-deck", 4.4, 10.6, SLAB1[1], LOG_FLOOR, zin, LOG_RAIL_Z - 0.02, "larch", "deck", region="veranda", ub=True))
    for k, (id, bone) in enumerate((("loggia-glass-east", "house"), ("loggia-door-glass", "loggia-door"), ("loggia-glass-west", "house"))):
        z1 = LOG_Z if k != 1 else LOG_Z - gt - 0.014
        o.append(Sol(id, "z", rect(*LOG_PANES[k], LOG_FLOOR if L < 3 else SLAB1[1], CEIL1), z1 - gt, z1, "glass", "glass", bone=bone, ub=bone == "house", region="glazing"))
    o.append(Sol("loggia-railing", "z", rect(4.4, 10.6, SLAB1[1], LOG_FLOOR + 1.10), LOG_RAIL_Z, LOG_RAIL_Z + RAIL_GLASS, "safety-glass", "railglass", sheet=True, region="railing-glass", ub=True))
    o.append(box("soffit-garden", 4.0, 11.0, SOFFIT, SLAB1[0], 8.0, 15.0, "mineral-wool", "soffit", region="soffit", ub=True))
    o.append(box("soffit-street", 4.0, 11.0, SOFFIT, SLAB1[0], -7.0, -3.0, "mineral-wool", "soffit", region="soffit", ub=True))
    if L < 3:
        o.append(box("hatch-curb-north", 4.4, 5.55, ROOF_RC[1], PAR1, HATCH_Z0 - 0.15, HATCH_Z0, "concrete", "hatch", region="roof", ub=True))
        o.append(box("hatch-curb-south", 4.4, 5.55, ROOF_RC[1], PAR1, STAIR_Z1, STAIR_Z1 + 0.15, "concrete", "hatch", region="roof", ub=True))
        o.append(box("hatch-curb-west", 5.4, 5.55, ROOF_RC[1], PAR1, HATCH_Z0, STAIR_Z1, "concrete", "hatch", region="roof", ub=True))
        o.append(box("hatch-lid", 4.3, 5.6, PAR1, PAR1 + 0.05, HATCH_Z0 - 0.2, STAIR_Z1 + 0.2, "safety-glass", "glass", region="glazing", ub=True))
    else:
        o.append(box("hatch-lid", 4.4, 5.55, ROOF_RC[1], PAR1, HATCH_Z0 - 0.15, STAIR_Z1 + 0.15, "safety-glass", "glass", region="glazing", ub=True))

    if L < 3:
        for id, ax, t0, t1, a0, a1, st, doors, mat in IWALLS:
            iwall(o, id, ax, t0, t1, a0, a1, st, doors if L < 3 else (), mat)
        if L < 2:
            for id, hx, hz, w, a_closed, a_open, st in DOORS[2:]:
                key = lambda r: (hz if r[1] == "x" else hx)
                rec, d = next((r, d) for r in IWALLS if r[6] == st and abs((r[2] + r[3]) / 2 - (hx if r[1] == "x" else hz)) < 0.07 for d in r[7] if abs(d[0] - key(r)) < 0.02 or abs(d[1] - key(r)) < 0.02)
                ffl = FFL0 if st == 0 else FFL1
                c = (rec[2] + rec[3]) / 2
                if rec[1] == "x":
                    o.append(Sol(f"{id}-leaf", "x", rect(ffl, ffl + 2.1, d[0], d[1]), c - 0.0225, c + 0.0225, "furniture", "door", inside=True, ub=st == 1))
                else:
                    o.append(Sol(f"{id}-leaf", "z", rect(d[0], d[1], ffl, ffl + 2.1), c - 0.0225, c + 0.0225, "furniture", "door", inside=True, ub=st == 1))
    o.append(box("column-west", 10.6, 11.0, RAFT[1], CEIL0, 3.8, 4.2, "concrete", "column", inside=True))
    stair(o, L, "stair-ground", FFL0, RISE0, 0)
    stair(o, L, "stair-upper", FFL1, RISE1, 1)
    if L < 2:
        for id, x0, x1, z0, z1, st, h0, h1, mat, keep in FURNITURE:
            if L == 0 or keep:
                ffl = FFL0 if st == 0 else FFL1
                o.append(box(id, x0, x1, ffl + h0, ffl + h1, z0, z1, mat, "furn", inside=True, ub=st == 1))
            if h0 > 0.4 and (L == 0 or keep) and ("table" not in id or L > 0):
                ffl = FFL0 if st == 0 else FFL1
                o.append(box(f"{id}-base", x0 + 0.05, x1 - 0.05, ffl, ffl + h0, z0 + 0.05, z1 - 0.05, mat, "furn", inside=True, ub=st == 1))

    o.append(box("heat-pump-plinth", 3.0, 3.65, 0.0, 0.10, -2.1, -0.8, "paving", "paving", region="terrain"))
    o.append(box("heat-pump-unit", 3.1, 3.55, 0.10, 1.0, -2.0, -0.9, "unit", "unit", region="heat-pump"))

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
    g = RAIL_GLASS / 2
    rtop = RAIL_Y - PIPE_R
    for id, x in (("balcony-glass-east", xe), ("balcony-glass-west", xw)):
        o.append(Sol(id, "x", rect(PAR1, rtop, 9.2, UP[3] - WALL), x - g, x + g, "safety-glass", "railglass", sheet=True, region="railing-glass", ub=True))
    o.append(Sol("balcony-glass-tip", "z", rect(UP[0] + WALL, UP[1] - WALL, PAR1, rtop), zt - g, zt + g, "safety-glass", "railglass", sheet=True, region="railing-glass", ub=True))
    for id, x in (("terrace-glass-east", xe), ("terrace-glass-west", xw)):
        o.append(Sol(id, "x", rect(PAR1, DECK1 + 1.10, 0.0, 8.2), x - g, x + g, "safety-glass", "railglass", sheet=True, region="railing-glass", ub=True))
    o.append(Sol("terrace-glass-end", "z", rect(UP[0] + WALL, UP[1] - WALL, DECK1, DECK1 + 1.10), -g, g, "safety-glass", "railglass", sheet=True, region="railing-glass", ub=True))

    sx, sy, sz = SWING
    seat_t = 0.04 if L < 3 else 0.10
    o.append(box("swing-seat-board", sx - 0.09, sx + 0.09, sy - SWING_L, sy - SWING_L + seat_t, sz - 0.25, sz + 0.25, "larch", "swing", bone="swing-seat"))
    for id, z in (("swing-rope-near", sz - 0.21), ("swing-rope-far", sz + 0.21)):
        o.append(Cap(id, (sx, sy, z), (sx, sy - SWING_L + seat_t / 2, z), ROPE_D / 2, "rope", "swing", bone="swing-seat", slender=True))
    return o


def local(bone, p):
    """🦴️ A world point in the rest frame of its bone."""
    ox, oy, oz = BONES[bone]
    if bone == "swing-seat":
        return (R(-(p[1] - oy)), R(p[0] - ox), R(p[2] - oz))
    return (R(p[0] - ox), R(p[1] - oy), R(p[2] - oz))


def untwisted(pts):
    """🌀 One rotation per station of a round pipe, [x, y, z, w]: the section stands across the centre line (central difference, as the loft does on its own) and its x axis is carried from station to station without turning about the pipe, so that no stretch of the tube is wrung to a waist where the centre line passes the bone axis."""
    out, x = [], None
    for k in range(len(pts)):
        a, b = pts[max(k - 1, 0)], pts[min(k + 1, len(pts) - 1)]
        L = math.dist(a, b)
        t = [(b[i] - a[i]) / L for i in range(3)]
        if x is None:
            x = [1 - t[0] * t[0], -t[1] * t[0], -t[2] * t[0]]
            if math.hypot(*x) < 1e-6:
                x = [-t[0] * t[2], -t[1] * t[2], 1 - t[2] * t[2]]
        d = sum(x[i] * t[i] for i in range(3))
        x = [x[i] - d * t[i] for i in range(3)]
        L = math.hypot(*x)
        x = [v / L for v in x]
        y = [t[1] * x[2] - t[2] * x[1], t[2] * x[0] - t[0] * x[2], t[0] * x[1] - t[1] * x[0]]
        m = [[x[0], y[0], t[0]], [x[1], y[1], t[1]], [x[2], y[2], t[2]]]
        tr = m[0][0] + m[1][1] + m[2][2]
        if tr > 0:
            q = [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1], 1 + tr]
        elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
            q = [1 + m[0][0] - m[1][1] - m[2][2], m[0][1] + m[1][0], m[0][2] + m[2][0], m[2][1] - m[1][2]]
        elif m[1][1] > m[2][2]:
            q = [m[0][1] + m[1][0], 1 + m[1][1] - m[0][0] - m[2][2], m[1][2] + m[2][1], m[0][2] - m[2][0]]
        else:
            q = [m[0][2] + m[2][0], m[1][2] + m[2][1], 1 + m[2][2] - m[0][0] - m[1][1], m[1][0] - m[0][1]]
        L = math.sqrt(sum(v * v for v in q))
        out.append([round(v / L + 0.0, 6) for v in q])
    return out


def solid_json(s):
    """🧊️ The volume solid of one model object."""
    base = {"id": s.id, "bone": s.bone, "material": s.mat, "role": CAT[s.cat][0], "tone": s.tone}
    if isinstance(s, Pipe):
        at = [list(local(s.bone, p)) for p in s.pts]
        return {**base, "kind": "loft", "sections": [{"at": a, "rx": R(s.r), "ry": R(s.r), "rotation": q} for a, q in zip(at, untwisted(at))], "capStart": True, "capEnd": True}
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


def draw(objs, vp, L, facing="forward", cut=None, keep=lambda s: True, members=True):
    """🖼️ The shapes of one view of the model: everything beyond the cut plane in painter's order, the cut faces on top."""
    den = SCALES[L]
    d, pa, pb = VIEW[vp]
    fwd_near_low = {"elevation": True, "front": False, "plan": False}[vp]
    near_low = fwd_near_low if facing == "forward" else not fwd_near_low
    items, cuts, groups, cgroups = [], [], {}, {}
    for s in objs:
        if not keep(s):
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
        if not s.d2 or d not in s.seen or (cut is None and vp != "plan" and s.bb["y"][1] <= 1e-9 and not (CAT[s.cat][0] == "ground" and s.bone == "site")):
            if s.d2 and s.region == "pool-water":
                level = [(s.bb[pa][0], s.bb["y"][1]), (s.bb[pa][1], s.bb["y"][1])]
                items.append((-1e9, {"id": s.id, "bone": s.bone, "role": "texture", "filled": False, "tone": 0.3, "penMm": PENS[den]["texture"], "region": s.region, "kind": "poly", "points": paper(vp, s.bone, level), "closed": False}))
            continue
        lo, hi = s.bb[d]
        if cut is not None and ((near_low and hi <= cut + 1e-9) or (not near_low and lo >= cut - 1e-9)):
            continue
        crossing = cut is not None and lo < cut < hi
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
                if s.ug and kind == "r":
                    cgroups.setdefault(s.ug, (s, []))[1].append(g)
                else:
                    cuts.append(shape_of(f"{s.id}-cut-{k + 1}" if len(pieces) > 1 else f"{s.id}-cut", s, vp, L, rings=g if kind == "f" else None, rc=g if kind == "r" else None, cut=True))
            if s.axis == d:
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


LABEL_AT = {
    "living": (13.3, 5.4), "kitchen-dining": (8.4, 3.75), "office": (2.4, 5.9), "gf-bath": (2.3, 2.1), "hall": (6.3, -1.1), "technical": (9.2, -1.5), "technical-coarse": (9.15, -0.6), "hall-coarse": (5.9, -1.0),
    "bedroom-2": (5.92, -3.6), "bedroom-3": (9.08, -3.6), "lobby": (5.55, -0.4), "uf-bath": (8.6, -0.3), "gallery": (8.0, 5.3), "dressing": (5.85, 9.2), "master-bath": (8.7, 9.2), "master-bedroom": (6.6, 12.6), "loggia": (7.5, 14.25),
}
OUTDOOR = [("veranda", T("Veranda", "Veranda"), 13.5, 9.6, (VER_STRIP[1] - VER_STRIP[0]) * (VER_STRIP[3] - VER_STRIP[2]) + (VER_TONGUE[1] - VER_TONGUE[0]) * (VER_TONGUE[3] - VER_TONGUE[2])), ("pool", T("Pool", "Pool"), 8.0, 18.1, (POOL[1] - POOL[0]) * (POOL[3] - POOL[2]))]


def plan_texts(L, storey, site=False):
    """🏷️ The lettering of a plan: room names with areas, outdoor areas, finished levels and the north letter."""
    den = SCALES[L]
    h = text_mm(L) * den / 1000
    out = []

    def room(id, title, x, z, area):
        out.append(label(f"{id}-name", x, z + 0.25 * h, title["en"], title["de"], L))
        out.append(label(f"{id}-area", x, z - 1.1 * h, f"{area:.1f} m²", None, L, size=max(1.0, text_mm(L) - 0.3)))

    def level(id, x, z, y):
        out.append(label(f"level-{id}", x, z, level_text(y), None, L, bold=True))

    if storey is not None:
        for id, title, st, area in ROOMS:
            if st == storey and L < 3:
                room(id, title, *LABEL_AT[f"{id}-coarse" if L == 2 and f"{id}-coarse" in LABEL_AT else id], area)
        level("floor", *((13.3, 6.9, FFL0) if storey == 0 else (9.0, 2.2, FFL1)))
    if storey == 0 or site:
        for id, title, x, z, area in OUTDOOR:
            if site or L == 3:
                out.append(label(f"{id}-name", x, z - 0.4 * h, title["en"], title["de"], L))
            else:
                room(id, title, x, z, area)
    if storey == 0 and L < 3:
        out.append(label("swing-name", 9.0, 12.5 - 0.4 * h, "Swing", "Schaukel", L, anchor="start"))
        level("veranda", 13.5, 10.7, VER_TOP)
    if storey is None:
        out.append(label("roof-balcony-name", 7.5, 11.6, "Roof terrace", "Dachterrasse", L))
        out.append(label("upper-roof-name", 7.5, -4.0, "Flat roof", "Flachdach", L))
        level("roof-balcony", 7.5, 11.6 - 1.5 * h, DECK1)
        level("upper-roof", 7.5, -4.0 - 1.5 * h, DECK1)
        level("ground-roof-west", 13.5, 5.5, GROOF)
        level("ground-roof-east", 2.0, 5.5, GROOF)
        level("lawn", 18.0, 14.0, 0.0)
        if site:
            out.append(label("street-name", -3.5, PLOT[2] - 0.8 * den / 1000 - h, "Street", "Strasse", L))
            out.append(label("house-name", PLOT[0] + 1.0, PLOT[3] - 1.0 - h, "Twin Cantilever House", "Haus mit Doppelauskragung", L, anchor="start", bold=True))
    return out


def plan_notes(L, storey, site=False):
    """🧭️ The annotations of a plan: door swings, stair arrow and treads, dimension chains with figures, north arrow, lettering and the outline above; the depiction draws the section markers."""
    den = SCALES[L]
    out = []
    mm = den / 1000
    if storey is not None and L < 3:
        for id, hx, hz, w, a0, a1, st in DOORS:
            if st != storey:
                continue
            pts = [(hx + w * math.cos(math.radians(a0 + (a1 - a0) * k / 8)), hz + w * math.sin(math.radians(a0 + (a1 - a0) * k / 8))) for k in range(9)]
            out.append(stroke(f"{id}-swing", pts, "plan", L, "texture"))
            out.append(stroke(f"{id}-open-leaf", [(hx, hz), pts[-1]], "plan", L, "detail"))
        xm = (STAIR_X[0] + STAIR_X[1]) / 2
        out.append(stroke("stair-run", [(xm, STAIR_Z0 + 0.1), (xm, STAIR_Z1 - 0.1)], "plan", L))
        out.append(stroke("stair-arrow", [(xm - 0.15, STAIR_Z1 - 0.4), (xm, STAIR_Z1 - 0.1), (xm + 0.15, STAIR_Z1 - 0.4)], "plan", L))
        if L < 2:
            for i in range(1, RISERS):
                out.append(stroke(f"stair-tread-{i:02d}", [(STAIR_X[0], STAIR_Z0 + i * GOING), (STAIR_X[1], STAIR_Z0 + i * GOING)], "plan", L, "texture"))
        if storey == 0:
            out.append(stroke("sliding-direction", [(9.6, 7.45), (7.7, 7.45), (7.95, 7.55), (7.7, 7.45), (7.95, 7.35)], "plan", L, "texture"))
        else:
            out.append(stroke("loggia-sliding-direction", [(8.2, LOG_Z + 0.3), (9.8, LOG_Z + 0.3), (9.55, LOG_Z + 0.4), (9.8, LOG_Z + 0.3), (9.55, LOG_Z + 0.2)], "plan", L, "texture"))
    if storey == 0:
        out.append(stroke("upper-bar-above-north", [(UP[0], -3.0), (UP[0], UP[2]), (UP[1], UP[2]), (UP[1], -3.0)], "plan", L, "texture"))
        out.append(stroke("upper-bar-above-south", [(UP[0], 8.0), (UP[0], UP[3]), (UP[1], UP[3]), (UP[1], 8.0)], "plan", L, "texture"))
    t = 1.5 * mm
    h = text_mm(L) * mm
    gx = gz = max(0.6, h + 1.6 * mm)
    far = site or L == 3
    cx, cz = (PLOT[2] + 1.4 + gx if far else -8.3), -2.2
    chains = [("x", [BAR[0], UP[0], UP[1], BAR[1]], cx), ("x", [BAR[0], BAR[1]], cx - gx), ("z", [UP[2], ENT[2], BAR[2], BAR[3], UP[3]], cz), ("z", [UP[2], UP[3]], cz - gz)]
    if storey == 0 and L < 2:
        chains.append(("x", [0.0, 0.9, 3.5, 5.0, 10.0, 11.6, 15.2, 16.0], -7.7))
    for k, (ax, vals, off) in enumerate(chains):
        line = [(vals[0], off), (vals[-1], off)] if ax == "x" else [(off, vals[0]), (off, vals[-1])]
        out.append(stroke(f"dimension-{k + 1}", line, "plan", L, "texture"))
        for j, v in enumerate(vals):
            c = (v, off) if ax == "x" else (off, v)
            out.append(stroke(f"dimension-{k + 1}-tick-{j + 1}", [(c[0] - t, c[1] - t), (c[0] + t, c[1] + t)], "plan", L, "detail"))
        for j, (a, b) in enumerate(zip(vals, vals[1:])):
            if ax == "x":
                out.append(label(f"dimension-{k + 1}-{j + 1}", (a + b) / 2, off + 0.6 * mm, figure(b - a, L), None, L))
            else:
                out.append(label(f"dimension-{k + 1}-{j + 1}", off - 0.6 * mm, (a + b) / 2, figure(b - a, L), None, L, turn=90))
    nx, nz, r = PLOT[1] - 2.2, PLOT[2] + 4.2 if far else -9.4, 3.5 * mm
    nx = nx if far else 18.5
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
    for k, y in enumerate((FFL0, FFL1, DECK1, PAR1, RAIL_Y + PIPE_R)):
        if L >= 2 and k == 3:
            continue
        x = lo - 0.2
        out.append(stroke(f"level-{k + 1}", [(x - 4 * mm, y), (x, y)], vp, L, "texture"))
        out.append(stroke(f"level-{k + 1}-mark", [(x - 3 * mm, y + 1.5 * mm), (x - 2 * mm, y), (x - 1 * mm, y + 1.5 * mm)], vp, L, "detail", closed=True))
        out.append(label(f"level-{k + 1}", x - 4.6 * mm, y - 0.4 * text_mm(L) * mm, level_text(y), None, L, anchor="end", vp=vp))
    t, g = 1.5 * mm, max(0.6, (text_mm(L) + 1.6) * mm)
    chains = [[0.0, PAR1]] if L == 3 else [[FFL0, FFL1, DECK1], [0.0, PAR1]]
    for c, vals in enumerate(chains):
        x = hi + 0.2 + 4 * mm + c * g
        out.append(stroke(f"height-{c + 1}", [(x, vals[0]), (x, vals[-1])], vp, L, "texture"))
        for j, v in enumerate(vals):
            out.append(stroke(f"height-{c + 1}-tick-{j + 1}", [(x - t, v - t), (x + t, v + t)], vp, L, "detail"))
        for j, (a, b) in enumerate(zip(vals, vals[1:])):
            out.append(label(f"height-{c + 1}-{j + 1}", x + (0.6 if facing == "reverse" else -0.6) * mm, a + (0.73 if len(vals) == 2 else 0.7) * (b - a), figure(b - a, L), None, L, vp=vp, turn=90))
    return out


def deck_lines(L, vp, above=False):
    """🪵️ The board joints of the veranda in plan at 1:50, without the part the upper bar covers when seen from above it and, in the ground floor plan, broken around the lettering on the boards."""
    if L > 0 or vp != "plan":
        return []
    clear = [] if above else [(13.1, 13.9, 9.43, 9.78), (13.2, 13.8, 10.64, 10.84), (8.93, 9.6, 12.4, 12.6)]
    out, z, k = [], VER_STRIP[2] + 0.148, 0
    while z < VER_TONGUE[3] - 0.05:
        k += 1
        span = VER_STRIP[:2] if z < VER_STRIP[3] else VER_TONGUE[:2]
        spans = [span] if not above or z > UP[3] else [(a, b) for a, b in ((span[0], UP[0]), (UP[1], span[1])) if b - a > 0.01]
        for x0, x1, z0, z1 in clear:
            if z0 <= z <= z1:
                spans = [piece for a, b in spans for piece in (((a, x0), (x1, b)) if a < x0 and x1 < b else ((a, b),))]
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
        add(f"{sid}-plan", "floor-plan", title, "plan", "forward", draw(objs, "plan", L, cut=ffl + 1.0, keep=keep, members=False) + deck_lines(L, "plan", st == 1) + plan_notes(L, st), {"plane": R(ffl + 1.0), "label": T(title["en"].replace(" plan", ""), title["de"].replace("Grundriss ", "")), "retained": "far"}, sid)
    if L < 3:
        add("roof-plan", "roof-plan", T("Roof plan", "Dachaufsicht"), "plan", "forward", draw(objs, "plan", L, keep=lambda s: not s.inside, members=False) + deck_lines(L, "plan", True) + plan_notes(L, None))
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
    sb("joint-swing-hanger", 4.4, 10.6, SOFFIT, SLAB1[1], 12.2, 12.8, "swing-seat", "joint")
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
    if L == 0:
        for id, a in (("pier-east-entrance", (4.2, 4.4, -2.8, 0.2)), ("pier-west-entrance", (10.6, 10.8, -2.8, 0.2)), ("pier-east-cross-wall", (4.2, 4.4, 0.4, 7.6)), ("pier-west-column", (10.6, 11.0, 3.8, 4.2)), ("pier-west-north", (10.6, 10.8, 0.2, 0.4)), ("pier-west-south", (10.6, 10.8, 7.6, 7.8)), ("pier-bar-north-wall", (0.2, 15.8, 0.2, 0.4)), ("pier-bar-south-wall", (0.2, 15.8, 7.6, 7.8))):
            sb(id, a[0], a[1], g0, g1, a[2], a[3], "house")
    elif L == 1:
        for id, a in (("pier-east-line", (4.2, 4.4, -2.8, 7.8)), ("pier-west-entrance", (10.6, 10.8, -2.8, 0.4)), ("pier-west-column", (10.6, 11.0, 3.8, 4.2)), ("pier-west-south", (10.6, 10.8, 7.6, 7.8))):
            sb(id, a[0], a[1], g0, g1, a[2], a[3], "house")
    elif L == 2:
        for id, a in (("pier-east-line", (4.0, 4.4, -3.0, 8.0)), ("pier-west-entrance", (10.6, 11.0, -3.0, 0.4)), ("pier-west-column", (10.6, 11.0, 3.8, 4.2)), ("pier-west-south", (10.6, 11.0, 7.6, 8.0))):
            sb(id, a[0], a[1], g0, g1, a[2], a[3], "house")
    else:
        sb("ground-storey-block", 4.0, 11.0, g0, SOFFIT, -3.0, 8.0, "house")
    decisions = {
        0: [T("Body for a 7.5 mm feature: three wall layers, frames around every pane, 34 stair treads, board by board veranda on joists, fittings and furniture as plain blocks; the terrain is tiled into prisms around the pool, the raft and the paved areas.", "Body für 7,5 mm: drei Wandschichten, Rahmen um jede Scheibe, 34 Stufen, Veranda Diele für Diele auf Unterkonstruktion, Einbauten und Möbel als schlichte Blöcke; das Gelände ist um Pool, Bodenplatte und Beläge in Prismen geteilt."), T("Structure: the two bridge walls as 200 mm concrete webs over the whole storey height with the floor and roof slabs as flanges, split at the support lines z = -3 m and z = 8 m; the ground storey walls below them and the raft as the support.", "Tragwerk: die zwei Brückenwände als 200 mm Betonstege über die ganze Geschosshöhe mit Boden- und Dachplatte als Gurte, geteilt an den Auflagerlinien z = -3 m und z = 8 m; darunter die Erdgeschosswände und die Bodenplatte als Auflager.")],
        1: [T("Body for a 15 mm feature: render merged into the insulation layer, frames merged into the panes, sills and loose furniture left out, the veranda as one deck block on the gravel bed.", "Body für 15 mm: Putz in der Dämmschicht, Rahmen in den Scheiben aufgegangen, Fensterbänke und lose Möbel entfallen, die Veranda als ein Deckblock auf dem Kiesbett."), T("Structure: the roof slab flanges are merged into the webs.", "Tragwerk: die Dachplattengurte gehen in den Stegen auf.")],
        2: [T("Body for a 30 mm feature: walls as one 400 mm layer, stairs as ramps, no door leaves, no furniture, no pool steps; glass railings stay declared sheets at their true 17.5 mm.", "Body für 30 mm: Wände als eine 400 mm Schicht, Treppen als Rampen, keine Türblätter, keine Möbel, keine Poolstufen; Glasgeländer bleiben erklärte Scheiben mit wahren 17,5 mm."), T("Structure: the long ground walls are left to the body; the bridge webs, their piers and the floor flanges remain.", "Tragwerk: die langen Erdgeschosswände bleiben dem Body; Brückenstege, ihre Pfeiler und die Bodengurte bleiben.")],
        3: [T("Body for a 75 mm feature: the massing of the two bars as shells with 100 mm panes set back in their openings, no partitions, no stairs, the roof hatch as one block, the pipe with 3 stations per bend and without posts, the swing seat thickened to 75 mm.", "Body für 75 mm: die Baumasse der zwei Riegel als Schalen mit 100 mm Scheiben in den Öffnungen, keine Trennwände, keine Treppen, der Dachausstieg als ein Block, das Rohr mit 3 Stationen je Bogen und ohne Pfosten, der Schaukelsitz auf 75 mm verstärkt."), T("Structure: webs and piers only.", "Tragwerk: nur Stege und Pfeiler.")],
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
        clip("swing", T("Swing", "Schaukeln"), T("The swing as a pendulum of 2.35 m length with its natural period of 3.08 s.", "Die Schaukel als Pendel von 2,35 m Länge mit ihrer Eigenperiode von 3,08 s."), period, True, [{"t": 0, "pose": "swing-out", "ease": "smooth"}, {"t": R(period / 2), "pose": "swing-out", "ease": "smooth", "bones": {"swing-seat": {"angleDeg": -25}}}, {"t": period, "pose": "swing-out", "ease": "smooth"}], [{"id": "forth", "fromS": 0, "toS": R(period / 2), "title": T("Forth", "Hin")}, {"id": "back", "fromS": R(period / 2), "toS": period, "title": T("Back", "Zurück")}], [{"t": R(period / 4), "kind": "motion", "title": T("Lowest point, highest speed", "Tiefster Punkt, höchste Geschwindigkeit")}], []),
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
        "provenance": {"author": "Semio staffage house authors (04)", "method": "handcrafted", "created": "2026-12-10", "references": refs, "notes": T("Plot 28 x 35 m, terrain block down to -3.00 m. Finished ground floor at +0.30 m above the lawn (drawing level 0.00), upper floor at +3.40 m, roof terrace at +6.55 m, parapet +6.85 m, railing pipe top +7.65 m. The mass counts the building on its raft (bones house, both cantilevers, swing and sliding panel); the soil of the terrain block, the veranda, the pool shell and the pool water are not counted.", "Grundstück 28 x 35 m, Geländeblock bis -3,00 m. Fertigboden Erdgeschoss +0,30 m über dem Rasen (Zeichnungskote 0,00), Obergeschoss +3,40 m, Dachterrasse +6,55 m, Attika +6,85 m, Oberkante Geländerrohr +7,65 m. Die Masse zählt das Gebäude auf seiner Bodenplatte (Knochen Haus, beide Auskragungen, Schaukel und Schiebeflügel); das Erdreich des Geländeblocks, die Veranda, die Poolschale und das Poolwasser sind nicht gezählt.")},
        "dimensions": {"heightM": R(RAIL_Y + PIPE_R - DATUM), "widthM": PLOT[1] - PLOT[0], "depthM": PLOT[3] - PLOT[2], "massKg": total},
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
                {"id": "ground-floor", "title": T("Ground floor", "Erdgeschoss"), "floorLevelM": FFL0, "heightM": R(CEIL0 - FFL0), "belowGrade": False},
                {"id": "upper-floor", "title": T("Upper floor", "Obergeschoss"), "floorLevelM": FFL1, "heightM": R(CEIL1 - FFL1), "belowGrade": False},
            ],
            "cantilevers": [
                {"id": "garden-cantilever", "storey": "upper-floor", "spanM": 7.0, "structure": "bridge-wall", "roof": "balcony"},
                {"id": "street-cantilever", "storey": "upper-floor", "spanM": 4.0, "structure": "bridge-wall", "roof": "plain"},
            ],
            "pipes": [{"id": "orange-pipe", "role": "railing", "colour": T("pure orange", "Reinorange"), "ral": "RAL 2004", "outerDiameterM": PIPE_D}],
            "features": ["pool", "veranda", "swing", "loggia", "roof-balcony"],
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
