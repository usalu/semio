"""🏊 The courtyard pool house as numbers: every hand-chosen dimension of the house and the solids of each scale built from them.

Local coordinates of the design: X runs from the north facade to the south (world x, ahead), Y up (world y), Z from the west facade to the east
(world z = Z - ZO, the asset's left). World origin: the foot of the north facade at the centre of the entrance door, on the finished ground.

@see ../../design.md — the normative house contract
"""
import math

ZO = 3.0
PLOT = (-7.0, 25.0, -5.0, 27.0)
DATUM = -3.5
FFL = 0.90
SLAB_B = 0.50
CEIL = 3.70
ROOF = 4.15
PAR = 4.45
HEAD = 3.50
XS = 15.5
XE = 19.5
ZW = 5.5
ZE = 15.5
ZT = 21.0
XB = 6.5
CAN = 2.0
DECK = 0.87
RISE = DECK / 5
TREAD = 0.30
CELLAR_FFL = -2.10
CELLAR_B = -2.40
PLINTH_B = -0.80
POOL_W = -0.10
POOL_F = -1.50
POOL_B = -1.75
TOP = 0.15
PIPE_D = 0.089
RAIL_Y = 5.2555
STAIR_R = 3.0 / 17
STAIR_G = 0.277
STAIR_X0 = 1.6
STAIR_Z = (0.45, 1.45)
XST_R = PAR / 25
XST_G = 0.274
XST_TOP = 11.4
BALC_X0 = 11.5
LOGGIA = XE - 1.6
CHEEK = 0.3
LOGGIA_TRAVEL = 2.3
LEVEL_AT = (12.3, 19.3)
LEVEL_GAP = (LEVEL_AT[0] - 0.2, LEVEL_AT[0] + 0.5, LEVEL_AT[1] - 0.2, LEVEL_AT[1] + 0.2)

POOL_OUT = [(9.7, 8.7), (19.3, 8.7), (19.3, 20.5), (16.0, 20.5), (16.0, 12.3), (9.7, 12.3)]
POOL_IN = [(10.0, 9.0), (19.0, 9.0), (19.0, 20.2), (16.3, 20.2), (16.3, 12.0), (10.0, 12.0)]
ROOF_OUTLINE = [(0, 0), (XS, 0), (XS, 7.5), (8.5, 7.5), (8.5, 13.5), (XS, 13.5), (XS, ZE), (XE, ZE), (XE, ZT), (0, ZT)]


class Part(dict):
    """🧱 One solid in local design coordinates with everything the lists of a volume need."""


def box(pid, x0, x1, y0, y1, z0, z1, mat, **kw):
    return Part(id=pid, kind="box", b=(min(x0, x1), max(x0, x1), min(y0, y1), max(y0, y1), min(z0, z1), max(z0, z1)), mat=mat, **kw)


def prism(pid, plane, pts, a, b, mat, holes=None, **kw):
    return Part(id=pid, kind="prism", plane=plane, pts=[tuple(p) for p in pts], a=min(a, b), bb=max(a, b), holes=[[tuple(p) for p in h] for h in (holes or [])], mat=mat, **kw)


def pipe(pid, pts, d, mat, **kw):
    return Part(id=pid, kind="pipe", pts=[tuple(p) for p in pts], d=d, mat=mat, **kw)


def rect(x0, x1, z0, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def arc_pts(c, r, a0, a1, n):
    return [(c[0] + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), c[1] + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def bow(foot, y0, y1, direction, sag, n):
    length = math.hypot(*direction)
    ux, uz = direction[0] / length, direction[1] / length
    return [(foot[0] + ux * sag * math.sin(math.pi * i / n), y0 + (y1 - y0) * i / n, foot[1] + uz * sag * math.sin(math.pi * i / n)) for i in range(n + 1)]


def walls(t):
    """🧱 The exterior walls: run axis, outer face, outward sign, skin range, core range, skin top, bone, region, openings (from, to, sill, head, fill)."""
    tiny = lambda xs: [(x, x + 0.4, 2.4, 2.8, "fixed") for x in xs]
    return [
        dict(id="wall-north", run="z", face=0.0, out=-1, skin=(0.0, ZT), core=(0.2, ZT - 0.2), top=ROOF, bone="house", region="wall-north",
             openings=[(2.5, 3.5, FFL, 3.10, "door"), (4.3, 4.9, 2.4, 3.0, "fixed"), (6.5, 10.5, 1.95, 3.2, "fixed"), (12.0, 18.0, 1.8, 3.2, "fixed")]),
        dict(id="wall-west", run="x", face=0.0, out=-1, skin=(t, XS), core=(0.4, XS - 0.2), top=ROOF, bone="house", region="wall-west",
             openings=[(2.4, 4.8, 2.4, 3.2, "fixed")] + tiny([7.0, 8.2, 9.4, 10.6, 11.8]) + [(13.0, 14.6, 1.5, 3.2, "fixed")]),
        dict(id="wall-west-leg-south", run="z", face=XS, out=1, skin=(t, ZW - t), core=(0.4, ZW - 0.4), top=ROOF, bone="house", region="wall-south",
             openings=[(1.2, 4.4, FFL, HEAD, "fixed")]),
        dict(id="wall-west-leg-court", run="x", face=ZW, out=1, skin=(XB, XS), core=(XB - 0.2, XS - 0.2), top=CEIL, bone="house", region="wall-east",
             openings=[(6.7, 9.7, FFL, HEAD, "slider:bed-slider"), (10.5, 11.7, 1.8, 3.2, "fixed"), (12.7, 14.7, FFL, HEAD, "fixed")]),
        dict(id="wall-bar-court", run="z", face=XB, out=1, skin=(ZW, ZE), core=(ZW - 0.2, ZE + 0.2), top=CEIL, bone="house", region="wall-south",
             openings=[(6.0, 15.0, FFL, HEAD, "mullioned")]),
        dict(id="wall-east-leg-court", run="x", face=ZE, out=-1, skin=(XB, XS), core=(XB - 0.2, XS), top=CEIL, bone="house", region="wall-west",
             openings=[(7.0, 10.0, FFL, HEAD, "slider:study-slider"), (11.0, 12.2, 1.8, 3.2, "fixed")] + tiny([13.7, 14.9])),
        dict(id="wall-east", run="x", face=ZT, out=1, skin=(t, XS), core=(0.4, XS), top=ROOF, bone="house", region="wall-east",
             openings=[(1.2, 3.8, 1.8, 3.2, "fixed")] + tiny([7.0, 8.2, 9.4, 10.6, 11.8, 13.7, 14.9])),
        dict(id="wall-cantilever-court", run="x", face=ZE, out=-1, skin=(XS, XE), core=(XS, XE - 0.2), cheek=True, top=ROOF, bone="east-cantilever", region="wall-west",
             openings=tiny([15.8, 16.5, 17.2, 17.9, 18.6])),
        dict(id="wall-cantilever-east", run="x", face=ZT, out=1, skin=(XS, XE), core=(XS, XE - 0.2), cheek=True, top=ROOF, bone="east-cantilever", region="wall-east",
             openings=tiny([15.8, 16.5, 17.2, 17.9, 18.6])),
        dict(id="wall-cantilever-tip", run="z", face=XE, out=1, skin=(ZE + t, ZT - t), core=None, top=ROOF, bone="east-cantilever", region="wall-south",
             openings=[(ZE + CHEEK, ZT - CHEEK, FFL, CEIL, "open")]),
    ]


PARTITIONS = [
    ("partition-stair-balustrade", "x", 1.45, 1.55, STAIR_X0, 6.1, FFL, FFL + 1.1, []),
    ("partition-wc-south", "x", 3.8, 3.9, 0.4, 2.3, FFL, CEIL, []),
    ("partition-wc-east", "z", 2.2, 2.3, 3.9, 5.4, FFL, CEIL, [(4.3, 5.1)]),
    ("partition-hall-living", "x", 5.4, 5.5, 0.4, 6.1, FFL, CEIL, [(3.2, 4.8)]),
    ("partition-hall-west-leg", "z", 6.1, 6.2, 0.4, 5.1, FFL, CEIL, [(0.5, 1.4)]),
    ("partition-west-corridor", "x", 1.5, 1.6, 6.2, 12.2, FFL, CEIL, [(8.8, 9.7), (10.5, 11.4)]),
    ("partition-bed-bath", "z", 9.9, 10.0, 1.6, 5.1, FFL, CEIL, []),
    ("partition-bath-bed", "z", 12.2, 12.3, 0.4, 5.1, FFL, CEIL, [(0.5, 1.4)]),
    ("partition-living-study", "z", 6.5, 6.6, 15.9, 19.5, FFL, CEIL, []),
    ("partition-east-corridor", "x", 19.4, 19.5, 6.6, 12.9, FFL, CEIL, [(8.8, 9.7), (11.0, 11.9)]),
    ("partition-study-bath", "z", 10.2, 10.3, 15.9, 19.4, FFL, CEIL, []),
    ("partition-bath-master", "z", 12.9, 13.0, 15.9, 20.6, FFL, CEIL, [(19.6, 20.5)]),
    ("cellar-partition-corridor", "x", 1.5, 1.6, 0.4, 15.1, CELLAR_FFL, SLAB_B, [(6.6, 7.5), (11.3, 12.2)]),
    ("cellar-partition-hobby", "z", 6.2, 6.3, 1.6, 5.1, CELLAR_FFL, SLAB_B, [(1.8, 2.7)]),
    ("cellar-partition-storage", "z", 10.9, 11.0, 1.6, 5.1, CELLAR_FFL, SLAB_B, []),
]

ROOMS = [
    ("ground-floor", "Entrance hall", "Eingangshalle", 0.4, 6.1, 1.55, 5.4, 3.2, 2.9),
    ("ground-floor", "WC", "WC", 0.4, 2.2, 3.9, 5.4, 1.75, 4.95),
    ("ground-floor", "Kitchen and dining", "Kochen und Essen", 0.4, 6.1, 5.5, 11.0, 3.2, 8.55),
    ("ground-floor", "Living room", "Wohnen", 0.4, 6.1, 11.0, 20.6, 3.2, 15.8),
    ("ground-floor", "Corridor", "Flur", 6.2, 12.2, 0.4, 1.5, 7.5, 0.95),
    ("ground-floor", "Bedroom 1", "Schlafzimmer 1", 6.2, 9.9, 1.6, 5.1, 8.9, 4.3),
    ("ground-floor", "Bath", "Bad", 10.0, 12.2, 1.6, 5.1, 11.1, 3.3),
    ("ground-floor", "Bedroom 2", "Schlafzimmer 2", 12.3, 15.1, 0.4, 5.1, 13.7, 3.6),
    ("ground-floor", "Study", "Arbeitszimmer", 6.6, 10.2, 15.9, 19.4, 8.4, 17.6),
    ("ground-floor", "Master bath", "Bad", 10.3, 12.9, 15.9, 19.4, 11.6, 17.6),
    ("ground-floor", "Gallery", "Galerie", 6.6, 12.9, 19.5, 20.6, 9.7, 20.05),
    ("ground-floor", "Master bedroom", "Elternzimmer", 13.0, LOGGIA - 0.1, 15.9, 20.6, 14.7, 17.0),
    ("ground-floor", "Loggia", "Loggia", LOGGIA, XE, ZE + CHEEK, ZT - CHEEK, 18.5, 17.2),
    ("cellar", "Cellar corridor", "Kellerflur", 0.4, 15.1, 0.4, 1.5, 9.4, 0.95),
    ("cellar", "Hobby room", "Hobbyraum", 0.4, 6.2, 1.6, 5.1, 3.3, 3.3),
    ("cellar", "Technical room", "Technikraum", 6.3, 10.9, 1.6, 5.1, 8.6, 3.3),
    ("cellar", "Storage", "Abstellraum", 11.0, 15.1, 1.6, 5.1, 13.0, 3.3),
]

OUTWARD = {"partition-wc-east"}

COLUMNS = [((8.25, 7.25), (1, 1)), ((8.25, 9.4), (1, 0)), ((8.25, 11.6), (1, 0)), ((8.25, 13.75), (1, -1)), ((10.55, 7.25), (0, 1)), ((12.95, 7.25), (0, 1)), ((15.25, 7.25), (0, 1)),
           ((10.55, 13.75), (0, -1)), ((12.95, 13.75), (0, -1)), ((15.25, 13.75), (0, -1))]

RAIL_R = 0.25
RAIL = dict(x0=BALC_X0 + 0.15, x1=XE - 0.15, z0=ZE + 0.15, z1=ZT - 0.15, start=12.75)
K45 = RAIL_R * (1 - math.sqrt(0.5))
POSTS = [((12.75, 20.85), (0, 1)), ((14.4, 20.85), (0, 1)), ((16.05, 20.85), (0, 1)), ((17.7, 20.85), (0, 1)), ((19.1, 20.85), (0, 1)), ((19.35 - K45, 20.85 - K45), (1, 1)),
         ((19.35, 20.6), (1, 0)), ((19.35, 19.425), (1, 0)), ((19.35, 18.25), (1, 0)), ((19.35, 17.075), (1, 0)), ((19.35, 15.9), (1, 0)), ((19.35 - K45, 15.65 + K45), (1, -1)),
         ((19.1, 15.65), (0, -1)), ((17.7, 15.65), (0, -1)), ((16.05, 15.65), (0, -1)), ((14.4, 15.65), (0, -1)), ((12.75, 15.65), (0, -1)), ((11.9, 15.65), (0, -1)), ((11.65 + K45, 15.65 + K45), (-1, -1)),
         ((11.65, 15.9), (-1, 0)), ((11.65, 17.55), (-1, 0)), ((11.65, 19.2), (-1, 0)), ((11.65, 20.85), (-1, 0))]


def wall_profile(a0, a1, y0, y1, openings):
    """🪟 The face of a wall as an outer ring with door notches and window holes."""
    ring = [(a0, y0)]
    holes = []
    for s, e, sill, head in sorted(o[:4] for o in openings):
        if not (s > a0 and e < a1) or head <= y0 or sill >= y1:
            continue
        if sill <= y0 + 1e-9:
            ring += [(s, y0), (s, head), (e, head), (e, y0)]
        else:
            holes.append([(s, sill), (e, sill), (e, head), (s, head)])
    ring += [(a1, y0), (a1, y1), (a0, y1)]
    return ring, holes


def slab_wall(pid, run, lo, hi, a0, a1, y0, y1, openings, mat, **kw):
    """🧱 A wall plate between two faces `lo` and `hi` across its run with its openings."""
    ring, holes = wall_profile(a0, a1, y0, y1, openings)
    if run == "x":
        return prism(pid, "xy", ring, lo, hi, mat, holes, **kw)
    return prism(pid, "yz", [(y, a) for a, y in ring], lo, hi, mat, [[(y, a) for a, y in h] for h in holes], **kw)


def depth(wall, d0, d1):
    a, b = wall["face"] - wall["out"] * d0, wall["face"] - wall["out"] * d1
    return min(a, b), max(a, b)


def pane(pid, wall, s, e, y0, y1, d0, d1, mat, **kw):
    lo, hi = depth(wall, d0, d1)
    return box(pid, s, e, y0, y1, lo, hi, mat, **kw) if wall["run"] == "x" else box(pid, lo, hi, y0, y1, s, e, mat, **kw)


def ring_frame(pid, wall, s, e, y0, y1, w, d0, d1, mat, **kw):
    lo, hi = depth(wall, d0, d1)
    outer = [(s, y0), (e, y0), (e, y1), (s, y1)]
    inner = [(s + w, y0 + w), (e - w, y0 + w), (e - w, y1 - w), (s + w, y1 - w)]
    if wall["run"] == "x":
        return prism(pid, "xy", outer, lo, hi, mat, [inner], **kw)
    return prism(pid, "yz", [(y, a) for a, y in outer], lo, hi, mat, [[(y, a) for a, y in inner]], **kw)


def envelope(lod):
    """🏠 Walls, glazing and doors of the ground floor."""
    t = 0.2
    out = []
    g = (LOGGIA - 0.1, LOGGIA - 0.052, LOGGIA - 0.004) if lod < 500 else (LOGGIA - 0.2, LOGGIA - 0.1, LOGGIA)
    for wall in walls(t):
        openings = wall["openings"]
        common = dict(bone=wall["bone"], role="body")
        lo, hi = depth(wall, 0, t)
        out.append(slab_wall(wall["id"], wall["run"], lo, hi, wall["skin"][0], wall["skin"][1], SLAB_B, wall["top"], openings, "insulated-render", tone=0.86, region=wall["region"], layer="wall-wool", member=50, **common))
        lo, hi = depth(wall, 0.2, 0.4)
        if wall["core"]:
            concrete = dict(tone=0.6, hidden=True, member=500, region=wall["region"], layer="wall-concrete", **common)
            end = g[0] if wall.get("cheek") else wall["core"][1]
            out.append(slab_wall(wall["id"] + "-core", wall["run"], lo, hi, wall["core"][0], end, 0.75 if lod <= 100 else FFL, CEIL, openings, "concrete", **concrete))
            if wall.get("cheek"):
                out.append(slab_wall(wall["id"] + "-cheek", wall["run"], *depth(wall, 0.2, CHEEK), end, wall["core"][1], 0.75 if lod <= 100 else FFL, CEIL, openings, "concrete", **concrete))
        for index, (s, e, sill, head, fill) in enumerate(openings):
            small = e - s < 0.5
            name = ("tiny-window-" if small else "") + f"{wall['id'].replace('wall-', '')}-{index + 1}"
            fw = 0.04 if small else 0.06
            g0, g1 = (0.15, 0.198) if lod < 500 else (0.2, 0.3)
            glass = dict(bone=wall["bone"], role="glazing", tone=0.25, region="glazing", layer="glazing-unit")
            if fill == "open":
                continue
            if fill == "door":
                out.append(pane(f"door-{name}", wall, s, e, sill, head, 0.13, 0.2 if lod < 500 else 0.23, "oak", bone=wall["bone"], role="body", tone=0.45, region="glazing", layer="glazing-unit"))
                continue
            if fill.startswith("slider"):
                bone = fill.split(":")[1]
                mid = (s + e) / 2
                f = fw if lod <= 100 else 0
                if lod <= 100:
                    out.append(ring_frame(f"frame-{name}", wall, s, e, sill, head, fw, 0.10, 0.26, "aluminium", bone=wall["bone"], role="detail", tone=0.35, region="glazing", layer="glazing-unit", member=100))
                d = (0.13, 0.178, 0.226) if lod < 500 else (0.1, 0.2, 0.3)
                out.append(pane(f"glass-{name}-fixed", wall, s + f, mid + 0.05, sill + f, head - f, d[0], d[1], "glass", **glass))
                out.append(pane(f"glass-{name}-sliding", wall, mid - 0.05, e - f, sill + f, head - f, d[1], d[2], "glass", role="glazing", tone=0.25, region="glazing", layer="glazing-unit", bone=bone, member=500, slides=True))
                continue
            f = fw if lod <= 100 else 0
            if lod <= 100:
                out.append(ring_frame(f"frame-{name}", wall, s, e, sill, head, fw, 0.13, 0.20, "aluminium", bone=wall["bone"], role="detail", tone=0.35, region="glazing", layer="glazing-unit"))
            out.append(pane(f"glass-{name}", wall, s + f, e - f, sill + f, head - f, g0, g1, "glass", **glass))
            if fill == "mullioned" and lod <= 200:
                for k in range(1, 4):
                    c = s + (e - s) * k / 4
                    out.append(pane(f"mullion-{name}-{k}", wall, c - 0.05, c + 0.05, sill, head, 0.10, 0.26, "aluminium", bone=wall["bone"], role="detail", tone=0.35, region="glazing", layer="glazing-unit"))
    back = dict(role="glazing", tone=0.25, region="glazing", layer="glazing-unit")
    mid = (ZE + ZT) / 2
    out.append(box("glass-loggia-fixed", g[0], g[1], FFL, CEIL, ZE + CHEEK, mid + 0.05, "glass", bone="east-cantilever", **back))
    out.append(box("glass-loggia-sliding", g[1], g[2], FFL, CEIL, mid - 0.05, ZT - CHEEK, "glass", bone="loggia-slider", member=500, slides=True, **back))
    plate = 0.012 if lod < 500 else 0.1
    out.append(box("rail-glass-loggia", XE - 0.06 - plate, XE - 0.06, FFL, FFL + 1.1, ZE + CHEEK, ZT - CHEEK, "safety-glass", bone="east-cantilever", role="glazing", tone=0.3, region="pipes", **({"sheet": True} if lod < 500 else {})))
    return out, t


def plates(lod, t):
    """🧇 Floor slabs, roof plates, parapets and the soffit of the cantilever."""
    out = []
    floor = [(t, t), (XS - t, t), (XS - t, ZW - t), (XB - t, ZW - t), (XB - t, ZE + t), (XS, ZE + t), (XS, ZT - t), (t, ZT - t)]
    stair_hole = [rect(STAIR_X0, STAIR_X0 + 16 * STAIR_G, *STAIR_Z)]
    roof = [(t, t), (XS - t, t), (XS - t, ZW - t), (XS, ZW - t), (XS, 7.5), (8.5, 7.5), (8.5, 13.5), (XS, 13.5), (XS, ZT - t), (t, ZT - t)]
    cant = rect(XS, XE - t, ZE + t, ZT - t)
    house, lever = dict(bone="house", role="body"), dict(bone="east-cantilever", role="body")
    roof_layer, wool = dict(region="roof", layer="roof-concrete"), dict(region="roof", layer="roof-wool")
    soffit = dict(region="cantilever-soffit", layer="soffit-concrete")
    if lod <= 100:
        out.append(prism("floor-slab", "zx", floor, SLAB_B, 0.75, "concrete", stair_hole, tone=0.6, hidden=True, member=500, **house))
        c = 0.4
        inner = [(c, c), (XS - c, c), (XS - c, ZW - c), (XB - c, ZW - c), (XB - c, ZE + c), (XS, ZE + c), (XS, ZT - c), (c, ZT - c)]
        out.append(prism("floor-build-up", "zx", inner, 0.75, FFL, "screed", stair_hole, tone=0.75, hidden=True, **house))
        out.append(prism("cantilever-floor-slab", "zx", cant, SLAB_B, 0.75, "concrete", tone=0.6, hidden=True, member=500, **soffit, **lever))
        out.append(prism("cantilever-floor-build-up", "zx", rect(XS, LOGGIA - 0.1, ZE + c, ZT - c), 0.75, FFL, "screed", tone=0.75, hidden=True, **lever))
        out.append(prism("loggia-threshold", "zx", rect(LOGGIA - 0.1, LOGGIA, ZE + CHEEK, ZT - CHEEK), 0.75, FFL, "insulated-render", tone=0.86, hidden=True, region="wall-south", layer="wall-wool", **lever))
        out.append(prism("loggia-deck", "zx", rect(LOGGIA, XE - t, ZE + CHEEK, ZT - CHEEK), 0.75, FFL, "larch", tone=0.55, hidden=True, **lever))
    else:
        out.append(prism("floor-slab", "zx", floor, SLAB_B, FFL, "concrete", stair_hole, tone=0.6, hidden=True, member=500, **house))
        out.append(prism("cantilever-floor-slab", "zx", cant, SLAB_B, FFL, "concrete", tone=0.6, hidden=True, member=500, **soffit, **lever))
    out.append(prism("roof-slab", "zx", roof, CEIL, 3.92, "concrete", tone=0.6, member=500, **roof_layer, **house))
    out.append(prism("cantilever-roof-slab", "zx", cant, CEIL, 3.92, "concrete", tone=0.6, hidden=True, member=500, **roof_layer, **lever))
    if lod == 50:
        out.append(prism("roof-insulation", "zx", roof, 3.92, 4.12, "roof-insulation", tone=0.8, **wool, **house))
        out.append(prism("roof-gravel", "zx", roof, 4.12, ROOF, "gravel", tone=0.7, **wool, **house))
        out.append(prism("cantilever-roof-insulation", "zx", cant, 3.92, 4.12, "roof-insulation", tone=0.8, hidden=True, **wool, **lever))
        out.append(prism("cantilever-roof-gravel", "zx", cant, 4.12, ROOF, "gravel", tone=0.7, **wool, **lever))
    else:
        out.append(prism("roof-build-up", "zx", roof, 3.92, ROOF, "roof-insulation", tone=0.72, **wool, **house))
        out.append(prism("cantilever-roof-build-up", "zx", cant, 3.92, ROOF, "roof-insulation", tone=0.72, **wool, **lever))
    band = [(XB, ZW), (XS, ZW), (XS, 7.5), (8.5, 7.5), (8.5, 13.5), (XS, 13.5), (XS, ZE), (XB, ZE)]
    out.append(prism("canopy-soffit", "zx", band, CEIL - 0.08, CEIL, "larch", tone=0.6, region="canopy-soffit", **house))
    kerb = [(BALC_X0, ZE), (XS - 0.3, ZE), (XS - 0.3, ZE + 0.3), (BALC_X0 + 0.3, ZE + 0.3), (BALC_X0 + 0.3, ZT - 0.3), (BALC_X0, ZT - 0.3)]
    out.append(prism("balcony-kerb", "zx", kerb, ROOF, PAR, "insulated-render", tone=0.86, **wool, **house))
    out.append(prism("cantilever-soffit", "zx", rect(XS, XE, ZE, ZT), 0.34, SLAB_B, "insulated-render", tone=0.8, region="cantilever-soffit", layer="soffit-wool", **lever))
    parapet = [(XS, ZT), (0, ZT), (0, 0), (XS, 0), (XS, 7.5), (8.5, 7.5), (8.5, 13.5), (XS, 13.5), (XS, ZE + 0.3),
               (XS - 0.3, ZE + 0.3), (XS - 0.3, 13.8), (8.2, 13.8), (8.2, 7.2), (XS - 0.3, 7.2), (XS - 0.3, 0.3), (0.3, 0.3), (0.3, ZT - 0.3), (XS, ZT - 0.3)]
    out.append(prism("parapet", "zx", parapet, ROOF, PAR, "insulated-render", tone=0.86, **wool, **house))
    lever_parapet = [(XS, ZE), (XE, ZE), (XE, ZT), (XS, ZT), (XS, ZT - 0.3), (XE - 0.3, ZT - 0.3), (XE - 0.3, ZE + 0.3), (XS, ZE + 0.3)]
    out.append(prism("cantilever-parapet", "zx", lever_parapet, ROOF, PAR, "insulated-render", tone=0.86, **wool, **lever))
    return out


def sawtooth(x0, y0, direction, rise, going, count, waist):
    """🪜 The side profile of a flight: `count` risers down from the upper floor edge at (x0, y0), stepping along `direction`, over an inclined soffit."""
    ring = []
    for i in range(count - 1):
        ring += [(x0 + direction * i * going, y0 - (i + 1) * rise), (x0 + direction * (i + 1) * going, y0 - (i + 1) * rise)]
    end = x0 + direction * (count - 1) * going
    return ring + [(end, y0 - count * rise), (end - direction * 0.3, y0 - count * rise), (x0, y0 - rise - waist)]


def fillet(points, radius, n):
    """〰️ A polyline with every inner corner rounded by an arc of `radius`, so a pipe can follow it."""
    out = [points[0]]
    for a, b, c in zip(points, points[1:], points[2:]):
        u = [a[k] - b[k] for k in range(3)]
        v = [c[k] - b[k] for k in range(3)]
        lu, lv = math.sqrt(sum(x * x for x in u)), math.sqrt(sum(x * x for x in v))
        u, v = [x / lu for x in u], [x / lv for x in v]
        half = math.acos(max(-1.0, min(1.0, sum(p * q for p, q in zip(u, v))))) / 2
        cut = min(radius / math.tan(half), lu / 2, lv / 2)
        start, end = [b[k] + u[k] * cut for k in range(3)], [b[k] + v[k] * cut for k in range(3)]
        for i in range(n + 1):
            s = i / n
            out.append(tuple((1 - s) ** 2 * start[k] + 2 * s * (1 - s) * b[k] + s * s * end[k] for k in range(3)))
    return out + [points[-1]]


def interior(lod):
    """🚪 Partitions, the cellar and the stair to it."""
    out = []
    house = dict(bone="house", role="body", hidden=True)
    out.append(prism("cellar-walls", "zx", rect(0, XS, 0, ZW), CELLAR_FFL, SLAB_B, "concrete", [rect(0.4, XS - 0.4, 0.4, ZW - 0.4)], tone=0.6, region="plinth", member=500, bone="house", role="body"))
    if True:
        out.append(prism("cellar-slab", "zx", rect(0, XS, 0, ZW), CELLAR_B, CELLAR_FFL, "concrete", tone=0.6, member=500, **house))
    plinth = [(0, ZW), (0, ZT), (XS, ZT), (XS, ZE), (XB, ZE), (XB, ZW), (XB - 0.4, ZW), (XB - 0.4, ZE + 0.4), (XS - 0.4, ZE + 0.4), (XS - 0.4, ZT - 0.4), (0.4, ZT - 0.4), (0.4, ZW)]
    out.append(prism("plinth", "zx", plinth, PLINTH_B, SLAB_B, "concrete", tone=0.6, region="plinth", member=500, bone="house", role="body"))
    if lod == 500:
        return out
    for pid, run, lo, hi, a0, a1, y0, y1, doors in PARTITIONS:
        out.append(slab_wall(pid, run, lo, hi, a0, a1, y0, y1, [(s, e, y0, y0 + (2.4 if e - s > 1 else 2.1)) for s, e in doors], "plaster", tone=0.8, **house))
    if lod <= 100:
        ring = sawtooth(STAIR_X0, FFL, 1, STAIR_R, STAIR_G, 17, 0.28)
    else:
        ring = [(STAIR_X0, FFL - STAIR_R), (STAIR_X0 + 16 * STAIR_G, CELLAR_FFL + STAIR_R), (STAIR_X0 + 16 * STAIR_G, CELLAR_FFL), (STAIR_X0 + 16 * STAIR_G - 0.4, CELLAR_FFL), (STAIR_X0, FFL - STAIR_R - 0.3)]
    out.append(prism("cellar-stair", "xy", ring, STAIR_Z[0], STAIR_Z[1], "concrete", tone=0.65, **house))
    return out


def veranda(lod):
    """🪵 The larch veranda along the three inner faces of the U with its steps to the pool."""
    out = []
    site = dict(bone="site", role="body", region="veranda")
    frame = dict(bone="site", role="body")
    strips = [("north", XB, XB + CAN, ZW, ZE, "z"), ("west", XB + CAN, XS, ZW, ZW + CAN, "x"), ("east", XB + CAN, XS, ZE - CAN, ZE, "x")]
    for name, x0, x1, z0, z1, along in strips:
        if lod >= 200:
            out.append(box(f"deck-{name}", x0, x1, 0.0, DECK, z0, z1, "larch", tone=0.55, **site))
            continue
        if lod == 50 and along == "z":
            out.append(box(f"deck-{name}-boards", x0, x0 + 0.148, 0.84, DECK, z0, z1, "larch", tone=0.55, repeat=(13, (0.154, 0, 0)), boards="x", **site))
            out.append(box(f"deck-{name}-joists", x0, x1, 0.68, 0.84, z0 + 0.02, z0 + 0.08, "larch", tone=0.5, repeat=(17, (0, 0, 0.62)), hidden=True, **frame))
        elif lod == 50:
            out.append(box(f"deck-{name}-boards", x0, x1, 0.84, DECK, z0, z0 + 0.148, "larch", tone=0.55, repeat=(13, (0, 0, 0.154)), boards="z", **site))
            out.append(box(f"deck-{name}-joists", x0 + 0.02, x0 + 0.08, 0.68, 0.84, z0, z1, "larch", tone=0.5, repeat=(12, (0.628, 0, 0)), hidden=True, **frame))
        else:
            out.append(box(f"deck-{name}-boards", x0, x1, 0.84, DECK, z0, z1, "larch", tone=0.55, **site))
            out.append(box(f"deck-{name}-joists", x0, x1, 0.68, 0.84, z0, z1, "larch", tone=0.5, **frame))
        for k in (1, 2):
            if along == "z":
                x = x0 + 0.3 if k == 1 else x1 - 0.4
                out.append(box(f"deck-{name}-bearer-{k}", x, x + 0.1, 0.48, 0.68, z0, z1, "larch", tone=0.5, hidden=True, **frame))
                out.append(box(f"deck-{name}-sleeper-{k}", x - 0.01, x + 0.11, 0.0, 0.48, z0, z1, "concrete", tone=0.6, hidden=True, **frame))
            else:
                z = z0 + 0.3 if k == 1 else z1 - 0.4
                out.append(box(f"deck-{name}-bearer-{k}", x0, x1, 0.48, 0.68, z, z + 0.1, "larch", tone=0.5, **frame))
                out.append(box(f"deck-{name}-sleeper-{k}", x0, x1, 0.0, 0.48, z - 0.01, z + 0.11, "concrete", tone=0.6, **frame))
    steps = [1, 2, 3, 4] if lod < 500 else [2, 4]
    previous = 0
    for k in steps:
        a, b = previous * TREAD, k * TREAD
        x, z0, z1 = XB + CAN, ZW + CAN, ZE - CAN
        ring = [(x + a, z0 + a), (XS, z0 + a), (XS, z0 + b), (x + b, z0 + b), (x + b, z1 - b), (XS, z1 - b), (XS, z1 - a), (x + a, z1 - a)]
        out.append(prism(f"deck-step-{k}", "zx", ring, 0.0, DECK - (previous + 1) * RISE, "larch", tone=0.55 - 0.03 * k, **site))
        previous = k
    return out


def pool(lod):
    """🏊 The L-shaped lap pool: shell, coping, water and its steps."""
    site = dict(bone="site", role="body")
    out = [prism("pool-floor", "zx", POOL_OUT, POOL_B, POOL_F, "concrete", tone=0.6, hidden=True, **site),
           prism("pool-walls", "zx", POOL_OUT, POOL_F, 0.0, "concrete", [POOL_IN], tone=0.6, hidden=True, **site),
           prism("pool-coping", "zx", POOL_OUT, 0.0, 0.08 if lod == 500 else 0.05, "stone", [POOL_IN], tone=0.85, region="terrain", **site),
           prism("pool-water", "zx", POOL_IN, POOL_F, POOL_W, "water", tone=0.35, region="pool-water", bone="pool-water", role="body", member=500)]
    if lod < 500:
        ring = [(10.0, POOL_F), (11.2, POOL_F), (11.2, -1.22), (10.9, -1.22), (10.9, -0.94), (10.6, -0.94), (10.6, -0.66), (10.3, -0.66), (10.3, -0.38), (10.0, -0.38)]
        out.append(prism("pool-steps", "xy", ring, 9.0, 12.0, "concrete", tone=0.6, hidden=True, **site))
    return out


def terrain(lod):
    """🌱 The plot as a site model: soil strata cut by cellar and pool, lawn, the entrance path and the gravel of the courtyard."""
    x0, x1, z0, z1 = PLOT
    cut = ["-u", "+u", "-w", "+w"]
    site = dict(bone="site", role="ground", region="terrain", member=500)
    hole = [(0, 0), (XS, 0), (XS, 8.7), (19.3, 8.7), (19.3, 20.5), (16.0, 20.5), (16.0, 12.3), (XS, 12.3), (XS, ZT), (0, ZT)]
    lawn = [(x0, 4.0), (x0, z1), (x1, z1), (x1, z0), (x0, z0), (x0, 2.0), (0, 2.0)] + hole + [(0, 4.0)]
    court = [(XB, ZW), (XS, ZW), (XS, 8.7), (9.7, 8.7), (9.7, 12.3), (XS, 12.3), (XS, ZE), (XB, ZE)]
    fill = [(0.4, ZW), (0.4, ZT - 0.4), (XS - 0.4, ZT - 0.4), (XS - 0.4, ZE + 0.4), (XB - 0.4, ZE + 0.4), (XB - 0.4, ZW)]
    out = [prism("terrain-bed", "zx", rect(*PLOT), DATUM, CELLAR_B, "soil", tone=0.5, sectionFaces=cut + ["-v"], **site),
           prism("terrain-subsoil", "zx", rect(*PLOT), CELLAR_B, POOL_B, "soil", [rect(0, XS, 0, ZW)], tone=0.52, sectionFaces=cut, **site),
           prism("terrain-soil", "zx", rect(*PLOT), POOL_B, PLINTH_B, "soil", [rect(0, XS, 0, ZW), POOL_OUT], tone=0.54, sectionFaces=cut, **site),
           prism("terrain-topsoil", "zx", rect(*PLOT), PLINTH_B, -TOP, "soil", [hole], tone=0.56, sectionFaces=cut, **site),
           prism("terrain-lawn", "zx", lawn, -TOP, 0.0, "lawn", tone=0.78, sectionFaces=cut, **site),
           prism("terrain-path", "zx", rect(x0, 0, 2.0, 4.0), -TOP, 0.0, "paving", tone=0.88, sectionFaces=["-u"], **site),
           prism("terrain-courtyard", "zx", court, PLINTH_B, 0.0, "gravel", tone=0.7, **site),
           prism("terrain-fill", "zx", fill, PLINTH_B, SLAB_B, "gravel", tone=0.7, hidden=True, **site)]
    return out


def pipes(lod):
    """🩷 The magenta pipes: the bowed columns of the veranda canopy and the railing of the roof balcony."""
    out = []
    n = 8 if lod <= 100 else 6 if lod == 200 else 4
    steel = dict(role="body", tone=0.3, region="pipes")
    for k, (foot, direction) in enumerate(COLUMNS):
        out.append(pipe(f"column-{k + 1}", bow(foot, DECK - 0.02, CEIL - 0.06, direction, 0.40, n), PIPE_D, "magenta-steel", bone="house", **steel))
    r = RAIL
    c = RAIL_R
    east = [(r["start"], r["z1"]), (XS, r["z1"])]
    tip = [(XS, r["z1"])] + arc_pts((r["x1"] - c, r["z1"] - c), c, 90, 0, n)[:] + arc_pts((r["x1"] - c, r["z0"] + c), c, 0, -90, n) + [(XS, r["z0"])]
    back = [(XS, r["z0"])] + arc_pts((r["x0"] + c, r["z0"] + c), c, -90, -180, n) + [(r["x0"], r["z1"])]
    for name, path, bone in (("east", east, "house"), ("tip", tip, "east-cantilever"), ("court", back, "house")):
        out.append(pipe(f"rail-{name}", [(x, RAIL_Y, z) for x, z in path], PIPE_D, "magenta-steel", bone=bone, **steel))
    for k, (foot, direction) in enumerate(POSTS):
        out.append(pipe(f"rail-post-{k + 1}", bow(foot, PAR - 0.02, RAIL_Y, direction, 0.10, max(4, n - 2)), PIPE_D, "magenta-steel", bone="east-cantilever" if foot[0] > XS else "house", **steel))
    if True:
        glass = dict(role="glazing", tone=0.3, region="pipes", sheet=True)
        for k in range(len(POSTS) - 1):
            (a, _), (b, _) = POSTS[k], POSTS[k + 1]
            bone = "east-cantilever" if (a[0] + b[0]) / 2 > XS else "house"
            if abs(a[0] - b[0]) < 1e-9:
                out.append(box(f"rail-glass-{k + 1}", a[0] - 0.006, a[0] + 0.006, PAR, 5.15, min(a[1], b[1]) + 0.06, max(a[1], b[1]) - 0.06, "safety-glass", bone=bone, **glass))
            elif abs(a[1] - b[1]) < 1e-9:
                out.append(box(f"rail-glass-{k + 1}", min(a[0], b[0]) + 0.06, max(a[0], b[0]) - 0.06, PAR, 5.15, a[1] - 0.006, a[1] + 0.006, "safety-glass", bone=bone, **glass))
    return out


def outside(lod):
    """🚶 The roof stair, the entrance steps, the balcony deck, the door canopy and the heat pump."""
    out = []
    house = dict(bone="house", role="body")
    if lod <= 200:
        ring = sawtooth(XST_TOP, PAR, -1, XST_R, XST_G, 25, 0.28)
    else:
        low = XST_TOP - 24 * XST_G
        ring = [(XST_TOP, PAR - XST_R), (low, 0.0), (low + 0.35, 0.0), (XST_TOP, PAR - XST_R - 0.3)]
    out.append(prism("balcony-stair", "xy", ring, ZT, ZT + 1.0, "concrete", tone=0.7, region="balcony-stair", **house))
    out.append(box("balcony-stair-landing", XST_TOP, XST_TOP + 1.2, PAR - 0.2, PAR, ZT, ZT + 1.0, "concrete", tone=0.7, region="balcony-stair", **house))
    n = 8 if lod <= 100 else 6 if lod == 200 else 4
    steel = dict(role="body", tone=0.3, region="pipes", bone="house")
    out.append(pipe("balcony-stair-prop", bow((XST_TOP + 0.9, ZT + 0.75), -0.02, PAR - 0.18, (-1, 0), 0.35, n), PIPE_D, "magenta-steel", **steel))
    foot = XST_TOP - 24 * XST_G
    z = ZT + 0.95
    top = 0.95 + 24 * XST_R
    rail = fillet([(foot, -0.02, z), (foot, 0.95, z), (XST_TOP, top, z), (XST_TOP + 1.15, top, z), (XST_TOP + 1.15, PAR - 0.02, z)], 0.25, 3 if lod <= 200 else 2)
    out.append(pipe("balcony-stair-rail", rail, PIPE_D, "magenta-steel", **steel))
    deck = dict(role="body", tone=0.55, region="veranda")
    if lod == 50:
        out.append(box("balcony-deck", BALC_X0, BALC_X0 + 0.148, ROOF, 4.20, ZE + 0.3, ZT - 0.3, "larch", bone="house", repeat=(26, (0.154, 0, 0)), boards="x", **deck))
        out.append(box("cantilever-balcony-deck", XS + 0.004, XS + 0.152, ROOF, 4.20, ZE + 0.3, ZT - 0.3, "larch", bone="east-cantilever", repeat=(24, (0.154, 0, 0)), boards="x", **deck))
    elif lod <= 200:
        out.append(box("balcony-deck", BALC_X0, XS, ROOF, 4.20, ZE + 0.3, ZT - 0.3, "larch", bone="house", **deck))
        out.append(box("cantilever-balcony-deck", XS, XE - 0.3, ROOF, 4.20, ZE + 0.3, ZT - 0.3, "larch", bone="east-cantilever", **deck))
    if lod <= 200:
        ring = [(0.0, 0.0), (-2.7, 0.0), (-2.7, 0.18), (-2.4, 0.18), (-2.4, 0.36), (-2.1, 0.36), (-2.1, 0.54), (-1.8, 0.54), (-1.8, 0.72), (-1.5, 0.72), (-1.5, FFL), (0.0, FFL)]
    else:
        ring = [(0.0, 0.0), (-2.7, 0.0), (-1.5, FFL), (0.0, FFL)]
    out.append(prism("entrance-steps", "xy", ring, 2.0, 4.0, "concrete", tone=0.75, region="balcony-stair", bone="site", role="body"))
    out.append(box("entrance-canopy", -1.5, 0.0, 3.25, 3.37 if lod < 500 else 3.40, 2.0, 4.0, "concrete", tone=0.75, region="balcony-stair", **house))
    out.append(box("heat-pump", -0.8, -0.25, 0.0, 1.0, 0.5, 1.7, "aluminium", tone=0.5, region="heat-pump", bone="site", role="body"))
    return out


def tiny_panes():
    """🪟 The wall of every tiny window pane and frame, by the id of the pane or frame."""
    out = {}
    for wall in walls(0.2):
        for index, opening in enumerate(wall["openings"]):
            if opening[1] - opening[0] < 0.5:
                for kind in ("glass", "frame"):
                    out[f"{kind}-tiny-window-{wall['id'].replace('wall-', '')}-{index + 1}"] = wall["id"]
    return out


PANE_WALL = tiny_panes()
PIERCED = set(PANE_WALL.values())
FACE = {"xy": "elevation", "yz": "front", "zx": "plan"}


def pierced(pid):
    """🧱 The wall with tiny windows a wall leaf belongs to (skin, core or cheek), else None."""
    base = pid.removesuffix("-core").removesuffix("-cheek")
    return base if base in PIERCED else None


def blind(loops):
    """⬜ The loops of a wall face without the holes of its tiny windows: seen face on, such a wall hides what stands behind them and its panes lie on its face."""
    return loops[:1] + [hole for hole in loops[1:] if max(max(p[k] for p in hole) - min(p[k] for p in hole) for k in (0, 1)) >= 0.5]


def painted(items, fronts):
    """🎨 Items `(nearness, index, part, …)` far to near, the tiny window panes and frames right after the nearest leaf of their wall in `fronts`."""
    rank = lambda item: (fronts[PANE_WALL[item[2]["id"]]], 1, item[0], item[1]) if PANE_WALL.get(item[2]["id"]) in fronts else (item[0], 0, 0.0, item[1])
    return sorted(items, key=rank)


def build(lod):
    """🏗️ Every solid of the house at one scale."""
    shell, t = envelope(lod)
    return terrain(lod) + interior(lod) + plates(lod, t) + shell + veranda(lod) + pool(lod) + pipes(lod) + outside(lod)


#region 🦴 Rig
def T(en, de):
    return {"en": en, "de": de}


def wz(z):
    return z - ZO


BED_SLIDER = (8.15, 2.2, wz(ZW - 0.202))
STUDY_SLIDER = (8.45, 2.2, wz(ZE + 0.202))
LOGGIA_SLIDER = (LOGGIA - 0.028, 2.3, wz((ZE + ZT) / 2 - 0.05))
TURNED = ("loggia-slider",)
ORIGINS = {"site": (0.0, 0.0, 0.0), "house": (0.0, 0.0, 0.0), "east-cantilever": (XS, 2.3, wz(ZE + 0.1)), "bed-slider": BED_SLIDER, "study-slider": STUDY_SLIDER, "loggia-slider": LOGGIA_SLIDER, "pool-water": (10.0, -0.8, wz(10.5))}
DENSITY = {"concrete": 2500, "insulated-render": 150, "wall": 1325, "screed": 2000, "roof-insulation": 250, "gravel": 1800, "glass": 625, "safety-glass": 2500, "aluminium": 2700, "appliance": 180,
           "oak": 700, "larch": 600, "plaster": 900, "stone": 2600, "magenta-steel": 1668, "soil": 1800, "lawn": 1500, "paving": 2300, "water": 1000}


def r4(v):
    return round(v + 0.0, 4)


def area(ring):
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))) / 2


def volume_of(part):
    count = part.get("repeat", (1,))[0]
    if part["kind"] == "box":
        x0, x1, y0, y1, z0, z1 = part["b"]
        return (x1 - x0) * (y1 - y0) * (z1 - z0) * count
    if part["kind"] == "prism":
        return (area(part["pts"]) - sum(area(h) for h in part["holes"])) * (part["bb"] - part["a"]) * count
    length = sum(math.dist(a, b) for a, b in zip(part["pts"], part["pts"][1:]))
    return math.pi * (part["d"] / 2) ** 2 * length


def bounds_of(part):
    """📦 The world box (x0, x1, y0, y1, z0, z1) of a part with its copies, z already in world metres."""
    if part["kind"] == "box":
        x0, x1, y0, y1, z0, z1 = part["b"]
    elif part["kind"] == "prism":
        us, vs = [p[0] for p in part["pts"]], [p[1] for p in part["pts"]]
        a, b = part["a"], part["bb"]
        x0, x1, y0, y1, z0, z1 = {"xy": (min(us), max(us), min(vs), max(vs), a, b), "yz": (a, b, min(us), max(us), min(vs), max(vs)), "zx": (min(us), max(us), a, b, min(vs), max(vs))}[part["plane"]]
    else:
        r = part["d"] / 2
        xs, ys, zs = zip(*part["pts"])
        x0, x1, y0, y1, z0, z1 = min(xs) - r, max(xs) + r, min(ys), max(ys), min(zs) - r, max(zs) + r
    if "repeat" in part:
        n, (dx, dy, dz) = part["repeat"]
        x1, y1, z1 = x1 + (n - 1) * dx, y1 + (n - 1) * dy, z1 + (n - 1) * dz
    return (x0, x1, y0, y1, wz(z0), wz(z1))


def centre_of(part):
    b = bounds_of(part)
    return ((b[0] + b[1]) / 2, (b[2] + b[3]) / 2, (b[4] + b[5]) / 2)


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


def solid_of(part):
    """🧊 The schema solid of a part in the rest frame of its bone; a bone of `TURNED` runs along world z, so its frame is (z, y, -x)."""
    ox, oy, oz = ORIGINS[part["bone"]]
    out = {"id": part["id"], "kind": None, "bone": part["bone"], "material": part["mat"], "role": part["role"], "tone": part["tone"]}
    for flag in ("slender", "sheet"):
        if part.get(flag):
            out[flag] = True
    if part.get("sectionFaces"):
        out["sectionFaces"] = part["sectionFaces"]
    if part["kind"] == "box":
        x0, x1, y0, y1, z0, z1 = part["b"]
        size, at = [x1 - x0, y1 - y0, z1 - z0], [(x0 + x1) / 2 - ox, (y0 + y1) / 2 - oy, wz((z0 + z1) / 2) - oz]
        if part["bone"] in TURNED:
            size, at = [size[2], size[1], size[0]], [at[2], at[1], -at[0]]
        out.update(kind="box", size=[r4(v) for v in size], transform={"translation": [r4(v) for v in at]})
    elif part["kind"] == "prism":
        plane, a, b = part["plane"], part["a"], part["bb"]
        if plane == "xy":
            conv, lo, hi = (lambda p: [r4(p[0] - ox), r4(p[1] - oy)]), wz(a) - oz, wz(b) - oz
        elif plane == "yz":
            conv, lo, hi = (lambda p: [r4(p[0] - oy), r4(wz(p[1]) - oz)]), a - ox, b - ox
        else:
            conv, lo, hi = (lambda p: [r4(wz(p[1]) - oz), r4(p[0] - ox)]), a - oy, b - oy
        out.update(kind="extrude", profile=[conv(p) for p in part["pts"]], plane=plane)
        if part["holes"]:
            out["holes"] = [[conv(p) for p in h] for h in part["holes"]]
        out["from"], out["to"] = r4(lo), r4(hi)
    else:
        r = r4(part["d"] / 2)
        at = [[r4(x - ox), r4(y - oy), r4(wz(z) - oz)] for x, y, z in part["pts"]]
        out.update(kind="loft", sections=[{"at": a, "rx": r, "ry": r, "rotation": q} for a, q in zip(at, untwisted(at))], capStart=True, capEnd=True)
    if "repeat" in part:
        n, step = part["repeat"]
        out["repeat"] = {"count": n, "translation": [r4(v) for v in step]}
    return out
#endregion 🦴 Rig


#region ✏️ Three standard views
def ring_path(rings):
    return " ".join("M " + " L ".join(f"{r4(x)} {r4(y)}" for x, y in ring) + " Z" for ring in rings)


def copies(part):
    if "repeat" not in part or part.get("boards"):
        return [(part, "")]
    n, (dx, dy, dz) = part["repeat"]
    out = []
    for k in range(n):
        clone = Part(part)
        del clone["repeat"]
        x0, x1, y0, y1, z0, z1 = part["b"]
        clone["b"] = (x0 + k * dx, x1 + k * dx, y0 + k * dy, y1 + k * dy, z0 + k * dz, z1 + k * dz)
        out.append((clone, f"-{k + 1}"))
    return out


def outline(part, view):
    """📐 The geometry of a part in one standard view (world rest metres), as schema shape members."""
    b = bounds_of(part)
    box2 = {"elevation": (b[0], b[2], b[1], b[3]), "front": (b[4], b[2], b[5], b[3]), "plan": (b[0], b[4], b[1], b[5])}[view]
    if part["kind"] == "prism" and FACE[part["plane"]] == view:
        conv = {"xy": lambda p: (p[0], p[1]), "yz": lambda p: (wz(p[1]), p[0]), "zx": lambda p: (p[0], wz(p[1]))}[part["plane"]]
        if part["holes"]:
            return {"kind": "path", "d": ring_path([[conv(p) for p in ring] for ring in [part["pts"]] + part["holes"]])}
        return {"kind": "poly", "points": [[r4(v) for v in conv(p)] for p in part["pts"]], "closed": True}
    if part["kind"] == "pipe":
        r = r4(part["d"] / 2)
        return {"kind": "loft", "sections": [{"at": [r4(x), r4(y), r4(wz(z))], "rx": r, "ry": r} for x, y, z in part["pts"]]}
    return {"kind": "rect", "x": r4(box2[0]), "y": r4(box2[1]), "w": r4(box2[2] - box2[0]), "h": r4(box2[3] - box2[1])}


def nearness(part, view):
    b = bounds_of(part)
    return {"elevation": -b[4], "front": b[1], "plan": b[3]}[view]


OUTLINED = {100: ("frame-east-leg-court-1", "frame-west-leg-court-1"), 500: ("pool-coping", "glass-north-2")}


def views_of(parts, lod):
    """🖼️ The side elevation, front elevation and roof plan of one scale, painted far to near."""
    out = {}
    for view in ("elevation", "front", "plan"):
        drawn, fronts = [], {}
        for part in parts:
            if part.get("hidden"):
                continue
            for clone, suffix in copies(part):
                near, wall = nearness(clone, view), pierced(clone["id"])
                if wall and clone["kind"] == "prism" and FACE[clone["plane"]] == view:
                    clone = Part(clone, holes=blind([clone["pts"]] + clone["holes"])[1:])
                    fronts[wall] = max(fronts.get(wall, near), near)
                drawn.append((near, len(drawn), clone, suffix))
        shapes = []
        for rank, (_, _, part, suffix) in enumerate(painted(drawn, fronts)):
            bone = part["bone"] if part.get("slides") else "site" if part["bone"] in ("site", "pool-water") else "house"
            shape = {"id": part["id"] + suffix, "bone": bone, "role": "body" if part["role"] == "ground" else part["role"], "z": rank + 1, "filled": True, "tone": part["tone"]}
            if part.get("region"):
                shape["region"] = part["region"]
            shape["material"] = part["mat"]
            geometry = {"kind": "body", "of": [part["id"]]} if part["bone"] in TURNED else outline(part, view)
            if part.get("slides") and view == "elevation" and geometry["kind"] == "rect":
                geometry["x"], geometry["y"] = r4(geometry["x"] - ORIGINS[bone][0]), r4(geometry["y"] - ORIGINS[bone][1])
            shape.update(geometry)
            if part["id"] in OUTLINED.get(lod, ()):
                shape["filled"] = False
            shapes.append(shape)
            if part.get("boards") and view == "plan" and lod == 50:
                b = bounds_of(part)
                n, step = part["repeat"]
                for k in range(1, n):
                    if part["boards"] == "x":
                        x = b[0] + k * step[0] - 0.003
                        gap = LEVEL_GAP[0] < x < LEVEL_GAP[1] and b[4] < LEVEL_GAP[2] and LEVEL_GAP[3] < b[5]
                        runs = [(b[4], LEVEL_GAP[2]), (LEVEL_GAP[3], b[5])] if gap else [(b[4], b[5])]
                        runs = [[[r4(x), r4(z0)], [r4(x), r4(z1)]] for z0, z1 in runs]
                    else:
                        z = b[4] + k * step[2] - 0.003
                        runs = [[[r4(b[0]), r4(z)], [r4(b[1]), r4(z)]]]
                    for j, points in enumerate(runs):
                        shapes.append({"id": f"{part['id']}-joint-{k}" + ("" if len(runs) == 1 else f"-{j + 1}"), "bone": bone, "role": "texture", "z": rank + 1.5, "filled": False, "tone": 0.3, "region": part["region"], "kind": "poly", "points": points, "closed": False})
        if view != "plan":
            span = (PLOT[0], PLOT[1]) if view == "elevation" else (wz(PLOT[2]), wz(PLOT[3]))
            shapes.insert(0, {"id": "ground-line", "bone": "site", "role": "ground", "z": 0, "filled": False, "tone": 0.5, "kind": "poly", "points": [[span[0], 0.0], [span[1], 0.0]], "closed": False})
        out[view] = shapes
    return out
#endregion ✏️ Three standard views


#region 🏛️ Drawing set
SECTION_A = 18.25
SECTION_B = 5.0
SECTION_C = 17.5
SECTION_D = 0.95
EDGE = 0.002
TEXT_MM = 1.8
AXES = {"xy": ("X", "y", "Z"), "yz": ("y", "Z", "X"), "zx": ("X", "Z", "y")}
OUT = {"y": ("X", "Z"), "Z": ("X", "y"), "X": ("Z", "y")}
HATCHES = {
    "concrete": ("Reinforced concrete, cut", "Stahlbeton, geschnitten", "lines", 45, 1.0),
    "insulation": ("Insulation, cut", "Dämmung, geschnitten", "cross", 45, 1.2),
    "soil": ("Ground, cut", "Erdreich, geschnitten", "lines", 135, 2.4),
    "gravel": ("Gravel, cut", "Kies, geschnitten", "dots", 0, 1.2),
    "screed": ("Screed, cut", "Estrich, geschnitten", "stipple", 0, 0.9),
    "timber": ("Timber, cut", "Holz, geschnitten", "lines", 0, 0.7),
}
HATCH_OF = {"concrete": "concrete", "insulated-render": "insulation", "roof-insulation": "insulation", "soil": "soil", "lawn": "soil", "gravel": "gravel", "screed": "screed", "larch": "timber", "oak": "timber"}
POCHE = ("concrete", "insulated-render", "roof-insulation", "screed", "plaster", "stone", "paving", "larch", "oak", "aluminium")
FITTINGS = [
    ("ground-floor", "counter", 0.4, 1.0, 5.6, 9.6, 0), ("ground-floor", "island", 2.2, 3.1, 6.0, 8.2, 0), ("ground-floor", "table", 2.6, 4.8, 9.0, 10.4, 0), ("ground-floor", "sofa", 1.2, 2.1, 12.5, 15.3, 0.12),
    ("ground-floor", "wc", 0.5, 1.2, 4.6, 5.0, 0.08), ("ground-floor", "basin", 1.4, 1.9, 3.95, 4.3, 0.06), ("ground-floor", "bed-1", 6.4, 8.4, 1.8, 3.4, 0), ("ground-floor", "tub", 10.15, 11.95, 4.3, 5.05, 0.08),
    ("ground-floor", "bath-wc", 11.5, 12.15, 2.6, 3.0, 0.08), ("ground-floor", "bath-basin", 10.05, 10.5, 2.6, 3.2, 0.06), ("ground-floor", "bed-2", 13.0, 15.0, 0.6, 2.2, 0), ("ground-floor", "desk", 6.8, 7.5, 16.4, 18.2, 0),
    ("ground-floor", "master-tub", 10.5, 12.3, 16.0, 16.75, 0.08), ("ground-floor", "shower", 10.4, 11.4, 18.3, 19.3, 0.05), ("ground-floor", "master-basin", 12.3, 12.85, 17.2, 18.6, 0.06),
    ("ground-floor", "master-bed", 15.7, 17.7, 17.4, 19.2, 0), ("ground-floor", "wardrobe", 13.1, 13.7, 16.2, 19.4, 0),
    ("cellar", "workbench", 0.6, 2.6, 4.4, 5.05, 0), ("cellar", "heat-store", 6.6, 7.4, 4.2, 5.0, 0.1), ("cellar", "washer", 7.6, 8.2, 4.4, 5.0, 0.08), ("cellar", "shelves", 11.2, 14.9, 4.6, 5.05, 0),
]


def number(value, digits, unit=""):
    """🔢 A figure in both languages: decimal point in English, decimal comma in German."""
    text = f"{value:.{digits}f}{unit}"
    return {"en": text, "de": text.replace(".", ",")}


def expand(part):
    """🪜 The single solids of a part: one per copy of its repeat."""
    if "repeat" not in part:
        return [part]
    n, (dx, dy, dz) = part["repeat"]
    out = []
    for k in range(n):
        clone = Part(part)
        del clone["repeat"]
        x0, x1, y0, y1, z0, z1 = part["b"]
        clone["b"] = (x0 + k * dx, x1 + k * dx, y0 + k * dy, y1 + k * dy, z0 + k * dz, z1 + k * dz)
        clone["id"] = f"{part['id']}-{k + 1}"
        out.append(clone)
    return out


def as_prism(part):
    """🧊 A box or prism as (profile axes, ring, holes, extrusion axis, from, to) in local metres."""
    if part["kind"] == "box":
        x0, x1, y0, y1, z0, z1 = part["b"]
        return ("X", "Z"), rect(x0, x1, z0, z1), [], "y", y0, y1
    p, q, e = AXES[part["plane"]]
    return (p, q), part["pts"], part["holes"], e, part["a"], part["bb"]


def inside(ring, holes, k, c):
    """📏 The intervals along the other profile axis where the line `axis k = c` lies inside the ring and outside its holes."""
    hits = []
    for loop in [ring] + holes:
        for a, b in zip(loop, loop[1:] + loop[:1]):
            if (a[k] > c) != (b[k] > c):
                hits.append(a[1 - k] + (b[1 - k] - a[1 - k]) * (c - a[k]) / (b[k] - a[k]))
    hits.sort()
    return [(s, e) for s, e in zip(hits[::2], hits[1::2]) if e - s > 1e-6]


def box2(view, spans):
    """⬜ The rectangle of two spans in the paper axes of a view."""
    (u0, u1), (v0, v1) = spans[OUT[view][0]], spans[OUT[view][1]]
    return [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]


def cut_of(part, view, c):
    """✂️ The rings a plane `view axis = c` cuts out of a part, each a list of loops in the paper axes of the view."""
    if part["kind"] == "pipe":
        k = "XyZ".index(view)
        r, out = part["d"] / 2, []
        for a, b in zip(part["pts"], part["pts"][1:]):
            if (a[k] > c) != (b[k] > c):
                t = (c - a[k]) / (b[k] - a[k])
                p = dict(zip("XyZ", (a[i] + (b[i] - a[i]) * t for i in range(3))))
                u, v = p[OUT[view][0]], p[OUT[view][1]]
                out.append([[(u + r * math.cos(math.radians(45 * i)), v + r * math.sin(math.radians(45 * i))) for i in range(8)]])
        return out
    (p, q), ring, holes, e, lo, hi = as_prism(part)
    if view == e:
        if not lo < c < hi:
            return []
        swap = OUT[view] != (p, q)
        loops = [[(pt[1], pt[0]) if swap else tuple(pt) for pt in loop] for loop in [ring] + holes]
        return [loops]
    k = (p, q).index(view)
    other = (p, q)[1 - k]
    return [[box2(view, {other: (s, t), e: (lo, hi)})] for s, t in inside(ring, holes, k, c)]


def beyond_of(part, view, c, sign):
    """👀 What of a part shows behind the plane, as (depth, loops or pipe points): `sign` +1 keeps the side above `c`, -1 the side below."""
    near = (lambda s, t: max(s, c)) if sign > 0 else (lambda s, t: min(t, c))
    kept = (lambda s, t: t > c + 1e-6) if sign > 0 else (lambda s, t: s < c - 1e-6)
    if part["kind"] == "pipe":
        k = "XyZ".index(view)
        pts = []
        for a, b in zip(part["pts"], part["pts"][1:]):
            ka, kb = (a[k] - c) * sign > 0, (b[k] - c) * sign > 0
            if ka:
                pts.append(a)
            if ka != kb:
                t = (c - a[k]) / (b[k] - a[k])
                pts.append(tuple(a[i] + (b[i] - a[i]) * t for i in range(3)))
        if (part["pts"][-1][k] - c) * sign > 0:
            pts.append(part["pts"][-1])
        if len(pts) < 2:
            return []
        depth = min(p[k] for p in pts) if sign > 0 else max(p[k] for p in pts)
        return [(depth, ("pipe", pts))]
    (p, q), ring, holes, e, lo, hi = as_prism(part)
    if view == e:
        if not kept(lo, hi):
            return []
        swap = OUT[view] != (p, q)
        return [(near(lo, hi), [[(pt[1], pt[0]) if swap else tuple(pt) for pt in loop] for loop in [ring] + holes])]
    k = (p, q).index(view)
    other = (p, q)[1 - k]
    stops = sorted({round(pt[1 - k], 6) for loop in [ring] + holes for pt in loop})
    pieces = []
    for s, t in zip(stops, stops[1:]):
        spans = [span for span in inside(ring, holes, 1 - k, (s + t) / 2) if kept(*span)]
        if not spans:
            continue
        span = min(spans, key=lambda v: v[0]) if sign > 0 else max(spans, key=lambda v: v[1])
        depth = round(near(*span), 6)
        if pieces and pieces[-1][0] == depth and abs(pieces[-1][2] - s) < 1e-9:
            pieces[-1] = (depth, pieces[-1][1], t)
        else:
            pieces.append((depth, s, t))
    return [(depth, [box2(view, {other: (s, t), e: (lo, hi)})]) for depth, s, t in pieces]


def paper(view, loop):
    return [(r4(u - ZO if OUT[view][0] == "Z" else u), r4(v - ZO if OUT[view][1] == "Z" else v)) for u, v in loop]


def geometry_of(view, loops):
    loops = [paper(view, loop) for loop in loops]
    if len(loops) == 1:
        return {"kind": "poly", "points": [list(p) for p in loops[0]], "closed": True}
    return {"kind": "path", "d": ring_path(loops)}


def stroke(sid, z, points, tone=0.15, pen=None, role="detail"):
    shape = {"id": sid, "bone": "site", "role": role, "z": z, "filled": False, "tone": tone, "kind": "poly", "points": [[r4(x), r4(y)] for x, y in points], "closed": False}
    if pen:
        shape["penMm"] = pen
    return shape


def dashed(sid, z, points, mm):
    """➖ A hidden edge as one path of dashes: 1.5 mm strokes with 1.0 mm gaps on paper."""
    on, off = 1.5 * mm, 1.0 * mm
    parts = []
    for (ax, ay), (bx, by) in zip(points, points[1:]):
        length = math.hypot(bx - ax, by - ay)
        count = max(1, round((length + off) / (on + off)))
        dash = (length - (count - 1) * off * length / (count * on + (count - 1) * off)) / count if count > 1 else length
        gap = (length - count * dash) / (count - 1) if count > 1 else 0.0
        for i in range(count):
            t0, t1 = i * (dash + gap) / length, (i * (dash + gap) + dash) / length
            parts.append(f"M {r4(ax + (bx - ax) * t0)} {r4(ay + (by - ay) * t0)} L {r4(ax + (bx - ax) * t1)} {r4(ay + (by - ay) * t1)}")
    return {"id": sid, "bone": "site", "role": "detail", "z": z, "filled": False, "tone": 0.1, "penMm": 0.18, "kind": "path", "d": " ".join(parts)}


class Sheet:
    """📄 The shapes of one drawing with a running paint order."""

    def __init__(self, lod, flip=False, across=(), along=()):
        self.lod, self.shapes, self.ids, self.hatches, self.flip = lod, [], {}, set(), flip
        self.across, self.along = across, along
        self.mm = lod / 1000

    def name(self, base):
        n = self.ids.get(base, 0)
        self.ids[base] = n + 1
        return base if n == 0 else f"{base}-p{n + 1}"

    def add(self, shape):
        shape["z"] = len(self.shapes) + 1
        shape["id"] = self.name(shape["id"])
        self.shapes.append(shape)

    def line(self, sid, points, **kw):
        self.add(stroke(sid, 0, points, **kw))

    def dash(self, sid, points):
        self.add(dashed(sid, 0, points, self.mm))

    def text(self, sid, text, x, y, anchor="middle", scale=1.0, bold=False, turned=False):
        """🔤 A text of the drawing; `anchor` is stated as it reads on paper, also in a mirrored drawing."""
        if self.flip:
            anchor = {"start": "end", "middle": "middle", "end": "start"}[anchor]
        shape = {"id": self.name(sid), "kind": "text", "x": r4(x), "y": r4(y), "text": text if isinstance(text, dict) else T(text, text), "sizeMm": round(TEXT_MM * scale, 2), "anchor": anchor}
        if bold:
            shape["weight"] = "bold"
        if turned:
            shape["rotationDeg"] = 90
        self.shapes.append(shape)

    def solid(self, part, view, loops, cut):
        lod, mat = self.lod, part["mat"]
        shape = {"id": ("cut-" if cut else "") + part["id"], "bone": "site" if part["bone"] in ("site", "pool-water") else "house", "role": "body" if part["role"] == "ground" else part["role"], "z": 0, "filled": True,
                 "tone": round(0.55 + 0.45 * part["tone"], 3), "material": mat}
        if cut:
            shape["cut"] = True
            if lod >= 200 and mat in POCHE:
                shape["tone"] = 0.15
            elif mat in HATCH_OF:
                shape["hatch"] = HATCH_OF[mat]
                shape["tone"] = 0.94
                self.hatches.add(HATCH_OF[mat])
            else:
                shape["tone"] = {"plaster": 0.45, "aluminium": 0.2, "glass": 0.6, "safety-glass": 0.6, "water": 0.8, "magenta-steel": 0.3}.get(mat, 0.5)
        elif mat == "magenta-steel":
            shape["tone"] = 0.3
        if loops[0] == "pipe":
            r = r4(part["d"] / 2)
            shape.update(kind="loft", sections=[{"at": [r4(x), r4(y), r4(wz(z))], "rx": r, "ry": r} for x, y, z in loops[1]])
        else:
            shape.update(geometry_of(view, loops))
            us, vs = [p[0] for p in loops[0]], [p[1] for p in loops[0]]
            thin = min(max(us) - min(us), max(vs) - min(vs)) < 0.3 * self.mm
            if not cut and (thin or part["role"] == "glazing" or part["id"].split("-p")[0] in OUTLINED.get(lod, ())):
                shape["filled"] = False
        self.add(shape)

    def project(self, parts, view, c, sign, cuts=True, skip=lambda part: False):
        """🎞️ Paints what lies behind the plane far to near, then what the plane cuts."""
        seen, fronts = [], {}
        for part in parts:
            if skip(part):
                continue
            for single in expand(part):
                wall = pierced(single["id"])
                for depth, loops in beyond_of(single, view, c, sign):
                    near = -depth * sign
                    if wall and loops[0] != "pipe" and len(loops) > 1:
                        loops = blind(loops)
                        fronts[wall] = max(fronts.get(wall, near), near)
                    seen.append((near, len(seen), single, loops))
        for _, _, single, loops in painted(seen, fronts):
            self.solid(single, view, loops, False)
        if not cuts:
            return
        for part in parts:
            if skip(part):
                continue
            for single in expand(part):
                for loops in cut_of(single, view, c):
                    self.solid(single, view, loops, True)

    def chain(self, sid, values, at, turned):
        """📐 A dimension chain in metres: `values` along paper x at paper y `at`, or turned along paper y at paper x `at` with its figures standing on the paper left, readable from the right."""
        values = sorted(values)
        tick = 0.9 * self.mm
        place = (lambda v, o: (at + o, v)) if turned else (lambda v, o: (v, at + o))
        self.line(f"{sid}-line", [place(values[0] - tick, 0), place(values[-1] + tick, 0)], pen=0.13)
        for i, v in enumerate(values):
            a, b = place(v, 0), place(v, 0)
            self.line(f"{sid}-tick-{i + 1}", [(a[0] - tick, a[1] - tick), (b[0] + tick, b[1] + tick)], pen=0.25)
        for i, (a, b) in enumerate(zip(values, values[1:])):
            size = b - a
            label = number(size, 2 if self.lod <= 100 or abs(size * 10 - round(size * 10)) > 1e-6 else 1)
            length = len(label["en"]) * 0.55 * TEXT_MM * self.mm
            small = length + 2.2 * self.mm > size
            if size < 2.2 * self.mm or length * 0.75 > size:
                continue
            for scale in ([] if small else [1.0]) + [0.75]:
                middle, half = (a + b) / 2, length * scale / 2 + 0.8 * self.mm
                for line in self.along if turned else self.across:
                    if abs(middle - line) < half:
                        middle = line + half if middle >= line else line - half
                if a + 1.2 * self.mm <= middle - length * scale / 2 and middle + length * scale / 2 <= b - 1.2 * self.mm:
                    break
            small = scale < 1.0
            off = (2.5 if small else 0.7) * self.mm
            if turned:
                self.text(f"{sid}-value-{i + 1}", label, at + (off if self.flip else -off), middle, scale=scale, turned=True)
            else:
                self.text(f"{sid}-value-{i + 1}", label, middle, at + off, scale=scale)

    def level(self, sid, x, y, anchor="start", at=None):
        """🔻 A level mark in metres above the finished ground floor (±0)."""
        s = 1.2 * self.mm
        self.line(f"{sid}-mark", [(x, y), (x - s, y + s), (x + s, y + s), (x, y)], pen=0.18)
        self.line(f"{sid}-leader", [(x - 2.5 * s, y), (x + 2.5 * s, y)], pen=0.13)
        value = (y if at is None else at) - FFL
        sign = "±" if abs(value) < 5e-4 else "+" if value > 0 else "−"
        label = {language: sign + figure for language, figure in number(abs(value), 2).items()}
        side = (1 if anchor == "start" else -1) * (-1 if self.flip else 1)
        self.text(f"{sid}-value", label, x + side * 1.6 * s, y + 1.3 * s, anchor=anchor)

    def north(self, x, y):
        """🧭 The north arrow of a plan: north is paper left (−x)."""
        r = 4.0 * self.mm
        self.line("north-ring", [(x + r * math.cos(math.radians(15 * i)), y + r * math.sin(math.radians(15 * i))) for i in range(25)], pen=0.18)
        self.add({"id": "north-needle", "bone": "site", "role": "body", "z": 0, "filled": True, "tone": 0.1, "kind": "poly", "points": [[r4(x - r), r4(y)], [r4(x + 0.7 * r), r4(y - 0.45 * r)], [r4(x + 0.3 * r), r4(y)], [r4(x + 0.7 * r), r4(y + 0.45 * r)]], "closed": True})
        self.text("north-letter", "N", x - 1.3 * r, y - 0.35 * TEXT_MM * self.mm, anchor="end", bold=True)

    def arrow(self, sid, points, head=True):
        self.line(sid, points, pen=0.18)
        (ax, ay), (bx, by) = points[-2], points[-1]
        length = math.hypot(bx - ax, by - ay)
        ux, uy = (bx - ax) / length, (by - ay) / length
        s = 1.5 * self.mm
        if head:
            self.line(f"{sid}-head", [(bx - s * ux - 0.5 * s * uy, by - s * uy + 0.5 * s * ux), (bx, by), (bx - s * ux + 0.5 * s * uy, by - s * uy - 0.5 * s * ux)], pen=0.18)
        x0, y0 = points[0]
        d = 0.4 * self.mm
        self.line(f"{sid}-start", [(x0 - d, y0 - d), (x0 + d, y0 - d), (x0 + d, y0 + d), (x0 - d, y0 + d), (x0 - d, y0 - d)], pen=0.18)

    def swing(self, sid, hinge, closed, opened):
        """🚪 A door leaf drawn open with its quarter arc from the closed to the open position."""
        hx, hy = hinge
        a0 = math.atan2(closed[1] - hy, closed[0] - hx)
        a1 = math.atan2(opened[1] - hy, opened[0] - hx)
        if a1 - a0 > math.pi:
            a1 -= 2 * math.pi
        if a0 - a1 > math.pi:
            a1 += 2 * math.pi
        r = math.hypot(closed[0] - hx, closed[1] - hy)
        self.line(f"{sid}-leaf", [hinge, opened], pen=0.25)
        self.line(f"{sid}-arc", [(hx + r * math.cos(a0 + (a1 - a0) * i / 12), hy + r * math.sin(a0 + (a1 - a0) * i / 12)) for i in range(13)], pen=0.1)


def plan_notes(sheet, storey):
    """🏷️ Doors, stair arrows, fittings, room names with areas, dashed high windows, dimension chains and the north arrow of a floor plan."""
    lod, mm = sheet.lod, sheet.mm
    ground = storey == "ground-floor"
    base = FFL if ground else CELLAR_FFL
    if lod <= 100:
        for sid, x0, x1, z0, z1, inset in [f[1:] for f in FITTINGS if f[0] == storey]:
            sheet.add({"id": f"fitting-{sid}", "bone": "house", "role": "detail", "z": 0, "filled": True, "tone": 0.97, "kind": "poly", "points": [[x0, wz(z0)], [x1, wz(z0)], [x1, wz(z1)], [x0, wz(z1)]], "closed": True})
            if inset:
                sheet.line(f"fitting-{sid}-bowl", [(x0 + inset, wz(z0 + inset)), (x1 - inset, wz(z0 + inset)), (x1 - inset, wz(z1 - inset)), (x0 + inset, wz(z1 - inset)), (x0 + inset, wz(z0 + inset))], pen=0.1)
            elif sid.startswith(("bed", "master-bed")):
                sheet.line(f"fitting-{sid}-pillow", [(x0 + 0.5, wz(z0)), (x0 + 0.5, wz(z1))], pen=0.1)
    for pid, run, lo, hi, a0, a1, y0, y1, doors in PARTITIONS:
        if abs(y0 - base) > 1e-9 or lod == 500:
            continue
        for k, (s, e) in enumerate(doors):
            if e - s > 1:
                continue
            w = e - s
            if run == "x":
                sheet.swing(f"swing-{pid}-{k + 1}", (s, wz(lo)), (e, wz(lo)), (s, wz(lo - w)))
            else:
                side, turn = (hi, w) if pid in OUTWARD else (lo, -w)
                sheet.swing(f"swing-{pid}-{k + 1}", (side, wz(s)), (side, wz(e)), (side + turn, wz(s)))
    if ground and lod < 500:
        sheet.swing("swing-entrance", (0.4, wz(2.5)), (0.4, wz(3.5)), (1.4, wz(2.5)))
        sheet.arrow("slide-bed", [(9.55, wz(ZW - 0.55)), (8.3, wz(ZW - 0.55))])
        sheet.arrow("slide-study", [(9.85, wz(ZE + 0.55)), (8.6, wz(ZE + 0.55))])
        sheet.arrow("slide-loggia", [(LOGGIA - 0.3, wz(20.4)), (LOGGIA - 0.3, wz(19.4))])
        low = XST_TOP - 24 * XST_G
        sheet.arrow("stair-balcony-run", [(low + 0.1, wz(ZT + 0.5)), (XST_TOP + 0.6, wz(ZT + 0.5))])
        sheet.arrow("stair-veranda-run", [(XB + CAN + 4 * TREAD + 0.25, wz(10.5)), (XB + CAN - 0.3, wz(10.5))])
        sheet.arrow("stair-entrance-run", [(-2.6, wz(3.0)), (-0.4, wz(3.0))])
    if lod < 500:
        sheet.arrow("stair-cellar-run", [(STAIR_X0 + 16 * STAIR_G - 0.1, wz(0.95)), (STAIR_X0 + 0.15, wz(0.95))])
    for k, (level, en, de, x0, x1, z0, z1, lx, lz) in enumerate(room for room in ROOMS if room[0] == storey and lod < 500):
        h = TEXT_MM * mm
        tag = f"0{k + 1:02d}" if ground else f"-{k + 1:02d}"
        area = number((x1 - x0) * (z1 - z0), 1, " m²")
        lined = any(abs(wz(lz) - line) < 1e-6 for line in sheet.along)
        up, down = (0.9 * mm, -0.9 * mm - 0.75 * 0.85 * h) if z1 - z0 < 1.2 else (0.3 * h, -1.3 * h)
        if lod <= 100:
            sheet.text(f"room-{k + 1}-name", T(en, de), lx, wz(lz) + up, bold=True)
            sheet.text(f"room-{k + 1}-area", area if x1 - x0 < 2.0 else {language: f"{tag} · {figure}" for language, figure in area.items()}, lx, wz(lz) + down, scale=0.85)
        else:
            sheet.text(f"room-{k + 1}-number", tag, lx, wz(lz) + (0.9 * mm if lined else -0.35 * h))
            sheet.text(f"legend-{k + 1}", T(f"{tag}  {en}  {area['en']}", f"{tag}  {de}  {area['de']}"), 5.6 + 5.6 * (k // 7), wz(-0.8) - (k % 7) * 2.8 * mm, anchor="start", scale=0.85)
    sheet.level("level-floor", 2.0 if ground else 1.1, wz(11.6 if ground else 2.0), at=base)
    if ground:
        if lod <= 100:
            for wall in walls(0.2):
                across = (wall["face"], wall["face"] - wall["out"] * 0.4)
                for k, (s, e, sill, head, fill) in enumerate(wall["openings"]):
                    if sill <= FFL + 1.0:
                        continue
                    loop = [(s, across[0]), (e, across[0]), (e, across[1]), (s, across[1]), (s, across[0])]
                    sheet.dash(f"high-window-{wall['id']}-{k + 1}", [(a, wz(b)) if wall["run"] == "x" else (b, wz(a)) for a, b in loop])
        hidden_pool(sheet)
    step, wide = 4.5 * mm, 5.0 * mm
    top, left = wz(PLOT[3]) + step, PLOT[0] - step
    if ground:
        sheet.chain("chain-wings-x", [0, XB, XS, XE], top, False)
        sheet.chain("chain-overall-x", [0, XE], top + step, False)
        if lod < 500:
            sheet.chain("chain-openings-z", [wz(v) for v in (0, 2.5, 3.5, 4.3, 4.9, 6.5, 10.5, 12.0, 18.0, ZT)], left, True)
            left -= wide
        sheet.chain("chain-wings-z", [wz(v) for v in (0, ZW, ZE, ZT)], left, True)
        sheet.chain("chain-overall-z", [wz(0), wz(ZT)], left - wide, True)
    else:
        if lod < 500:
            sheet.chain("chain-rooms-x", [0, 0.4, 6.2, 6.3, 10.9, 11.0, XS - 0.4, XS], top, False)
            sheet.chain("chain-rooms-z", [wz(v) for v in (0, 0.4, 1.5, 1.6, ZW - 0.4, ZW)], left, True)
            top, left = top + step, left - wide
        sheet.chain("chain-overall-x", [0, XS], top, False)
        sheet.chain("chain-overall-z", [wz(0), wz(ZW)], left, True)
    sheet.north(PLOT[1] - 6 * mm - 0.5, wz(PLOT[3]) - 6 * mm - 0.5)


def hidden_pool(sheet):
    """🏊 The pool edges that lie under the cantilever, dashed."""
    for name, outline in (("coping", POOL_OUT), ("water", POOL_IN)):
        for k, ((ax, az), (bx, bz)) in enumerate(zip(outline, outline[1:] + outline[:1])):
            x0, x1 = max(min(ax, bx), XS), min(max(ax, bx), XE)
            z0, z1 = max(min(az, bz), ZE), min(max(az, bz), ZT)
            if x1 - x0 < 0 or z1 - z0 < 0 or (x1 - x0) + (z1 - z0) < 1e-6:
                continue
            sheet.dash(f"hidden-pool-{name}-{k + 1}", [(x0, wz(z0)), (x1, wz(z1))])


def roof_notes(sheet, site):
    """🧭 Levels, plot dimensions and the north arrow of the roof plan and the site plan."""
    mm = sheet.mm
    step = 4.5 * mm
    top, left = wz(PLOT[3]) + step, PLOT[0] - step
    sheet.level("level-roof", 3.0, wz(10.5) if site else wz(3.0), at=ROOF)
    if not site:
        sheet.level("level-balcony", LEVEL_AT[0], wz(LEVEL_AT[1]), at=4.2)
        sheet.level("level-pool", 14.0, wz(10.5), at=POOL_W)
        sheet.arrow("stair-balcony-run", [(XST_TOP - 24 * XST_G + 0.1, wz(ZT + 0.5)), (XST_TOP + 0.6, wz(ZT + 0.5))])
        hidden_pool(sheet)
    sheet.line("plot-boundary", [(PLOT[0], wz(PLOT[2])), (PLOT[1], wz(PLOT[2])), (PLOT[1], wz(PLOT[3])), (PLOT[0], wz(PLOT[3])), (PLOT[0], wz(PLOT[2]))], pen=0.35)
    if site:
        for k, (x, z) in enumerate([(PLOT[0] + 2, PLOT[2] + 2), (PLOT[1] - 5.5, PLOT[2] + 2), (PLOT[0] + 2, PLOT[3] - 2)]):
            sheet.level(f"level-terrain-{k + 1}", x, wz(z), at=0.0)
        sheet.arrow("access", [(PLOT[0] - 1.2, wz(3.0)), (PLOT[0] + 1.8, wz(3.0))])
        sheet.text("house-name", T("Courtyard Pool House", "Patiohaus mit Pool"), 7.75, wz(-2.5), bold=True)
    sheet.chain("chain-plot-x", [PLOT[0], 0, XS, XE, PLOT[1]], top, False)
    sheet.chain("chain-plot-z", [wz(v) for v in (PLOT[2], 0, ZW, ZE, ZT, PLOT[3])], left, True)
    sheet.north(PLOT[1] - 6 * mm - 0.5, wz(PLOT[3]) - 6 * mm - 0.5)


def upright_notes(sheet, view, levels, cut):
    """📏 Level marks and the height chain of a section or an elevation."""
    mm = sheet.mm
    lo, hi = (PLOT[0], PLOT[1]) if view == "Z" else (wz(PLOT[2]), wz(PLOT[3]))
    if sheet.flip:
        lo, hi, mm = hi, lo, -mm
    kept = []
    for y in levels:
        if all(abs(y - other) >= 3.2 * sheet.mm for other in kept):
            kept.append(y)
    for k, y in enumerate(sorted(kept)):
        sheet.level(f"level-{k + 1}", lo - 5 * mm, y, anchor="end")
    if cut:
        sheet.chain("chain-heights", [CELLAR_FFL, FFL, CEIL, PAR], hi + 5 * mm, True)
        sheet.chain("chain-overall", [CELLAR_B, RAIL_Y + PIPE_D / 2], hi + 10 * mm, True)
    else:
        sheet.chain("chain-heights", [0.0, FFL, PAR, RAIL_Y + PIPE_D / 2] if sheet.lod < 500 else [0.0, RAIL_Y + PIPE_D / 2], hi + 5 * mm, True)


def drawings_of(lod, parts):
    """🏛️ The hatches and the architectural drawing set of one scale, sliced out of the very solids of that scale."""
    drawings, used = [], set()
    ground = lambda part: part["role"] == "ground"
    shown = lambda part: bool(part.get("hidden"))

    def emit(did, kind, en, de, viewpoint, facing, sheet, section=None, storey=None):
        drawing = {"id": did, "kind": kind, "title": T(en, de), "viewpoint": viewpoint, "facing": facing}
        if section:
            drawing["section"] = {"plane": section[0], "label": T(section[1], section[2]), "retained": "far"}
        if storey:
            drawing["storey"] = storey
        drawing["geometry"] = sheet.shapes
        used.update(sheet.hatches)
        drawings.append(drawing)

    lines = dict(across=(SECTION_B, SECTION_C), along=(wz(SECTION_A), wz(SECTION_D))) if lod < 500 else dict(along=(wz(SECTION_A),))
    sheet = Sheet(lod, **lines)
    sheet.project(parts, "y", CELLAR_FFL + 1.0, -1, skip=lambda part: ground(part) or part["id"].startswith("terrain"))
    plan_notes(sheet, "cellar")
    emit("cellar-plan", "floor-plan", "Cellar floor plan", "Grundriss Keller", "plan", "forward", sheet, (CELLAR_FFL + 1.0, "Cellar", "Keller"), "cellar")
    sheet = Sheet(lod, **lines)
    sheet.project(parts, "y", FFL + 1.0, -1)
    plan_notes(sheet, "ground-floor")
    emit("ground-floor-plan", "floor-plan", "Ground floor plan", "Grundriss Erdgeschoss", "plan", "forward", sheet, (FFL + 1.0, "Ground floor", "Erdgeschoss"), "ground-floor")
    sheet = Sheet(lod, **lines)
    sheet.project(parts, "y", 100.0, -1, cuts=False, skip=shown)
    roof_notes(sheet, lod == 500)
    if lod < 500:
        emit("roof-plan", "roof-plan", "Roof plan", "Dachaufsicht", "plan", "forward", sheet)
    else:
        emit("site-plan", "site-plan", "Site plan", "Lageplan", "plan", "forward", sheet)
    levels = [FFL, CELLAR_FFL, PAR, CEIL, 0.0, POOL_F, ROOF, RAIL_Y + PIPE_D / 2]
    for did, letter, view, c, sign, en, de in (("section-a", "A-A", "Z", SECTION_A, 1, "through the cantilever, the pool and the east arm", "durch Auskragung, Becken und Ostflügel"),
                                               ("section-b", "B-B", "X", SECTION_B, -1, "through the cellar stair, the bar and the balcony stair", "durch Kellertreppe, Riegel und Balkontreppe"),
                                               ("section-c", "C-C", "X", SECTION_C, -1, "through the cantilever and the pool", "durch Auskragung und Becken"),
                                               ("section-d", "D-D", "Z", SECTION_D, 1, "along the cellar stair and the west arm", "längs der Kellertreppe und des Westflügels"))[:4 if lod < 500 else 1]:
        sheet = Sheet(lod, along=(FFL + 1.0, CELLAR_FFL + 1.0))
        sheet.project(parts, view, c, sign)
        upright_notes(sheet, view, levels, True)
        emit(did, "section", f"Section {letter} {en}", f"Schnitt {letter} {de}", "elevation" if view == "Z" else "front", "forward", sheet, (wz(c) if view == "Z" else c, letter, letter))
    heights = [FFL, PAR, 0.0, RAIL_Y + PIPE_D / 2]
    for did, view, c, sign, viewpoint, facing, en, de in (("elevation-west", "Z", PLOT[2] + EDGE, 1, "elevation", "forward", "West elevation", "Ansicht West"),
                                                          ("elevation-east", "Z", PLOT[3] - EDGE, -1, "elevation", "reverse", "East elevation", "Ansicht Ost"),
                                                          ("elevation-south", "X", PLOT[1] - EDGE, -1, "front", "forward", "South elevation", "Ansicht Süd"),
                                                          ("elevation-north", "X", PLOT[0] + EDGE, 1, "front", "reverse", "North elevation", "Ansicht Nord")):
        sheet = Sheet(lod, facing == "reverse")
        sheet.project(parts, view, c, sign, skip=shown)
        upright_notes(sheet, view, heights, False)
        emit(did, "elevation", en, de, viewpoint, facing, sheet)
    hatches = [{"id": hid, "title": T(en, de), "pattern": pattern, "angleDeg": angle, "spacingMm": spacing, "penMm": 0.1} for hid, (en, de, pattern, angle, spacing) in HATCHES.items() if hid in used]
    return hatches, drawings
#endregion 🏛️ Drawing set


#region 🌡️ Physics
MATERIALS = [
    ("concrete", "Reinforced concrete C30/37", "Stahlbeton C30/37", 0.9, 0.6, 2.3, 1000, 33e9, 30e6, "en-1992-1-1"),
    ("insulated-render", "Mineral wool facade insulation with mineral render", "Mineralwolle-Fassadendämmung mit mineralischem Putz", 0.9, 0.35, 0.04, 840, None, None, "en-iso-10456"),
    ("screed", "Floor build-up: insulation and cement screed", "Bodenaufbau: Dämmung und Zementestrich", 0.9, 0.6, 0.3, 1000, None, None, "en-iso-10456"),
    ("roof-insulation", "Flat roof build-up: insulation, membrane and gravel", "Flachdachaufbau: Dämmung, Abdichtung und Kies", 0.9, 0.6, 0.04, 1000, None, None, "en-iso-10456"),
    ("gravel", "Gravel", "Kies", 0.9, 0.65, 2.0, 840, None, None, "en-iso-10456"),
    ("glass", "Triple glazing unit 48 mm (3 x 4 mm glass, 2 x 18 mm argon), effective density", "Dreifachverglasung 48 mm (3 x 4 mm Glas, 2 x 18 mm Argon), effektive Dichte", 0.84, 0.12, 0.03, 750, 70e9, None, "en-iso-10077-1"),
    ("safety-glass", "Laminated safety glass 2 x 6 mm", "Verbundsicherheitsglas 2 x 6 mm", 0.84, 0.1, 1.0, 750, 70e9, None, "en-iso-10456"),
    ("aluminium", "Thermally broken aluminium profile, anodised", "Thermisch getrenntes Aluminiumprofil, eloxiert", 0.8, 0.4, 160, 880, 70e9, 150e6, "en-iso-10077-1"),
    ("appliance", "Heat pump outdoor unit, sheet steel casing, effective density", "Wärmepumpen-Außeneinheit, Stahlblechgehäuse, effektive Dichte", 0.85, 0.5, 5.0, 500, None, None, "en-14511"),
    ("oak", "Oak, oiled", "Eiche, geölt", 0.9, 0.6, 0.18, 1600, 11e9, None, "en-iso-10456"),
    ("larch", "Larch, untreated", "Lärche, unbehandelt", 0.9, 0.6, 0.13, 1600, 11e9, 24e6, "en-iso-10456"),
    ("plaster", "Drywall partition with plasterboard, effective density", "Trockenbauwand mit Gipsplatten, effektive Dichte", 0.9, 0.3, 0.25, 1000, None, None, "en-iso-10456"),
    ("stone", "Natural stone coping", "Natursteinabdeckung", 0.9, 0.5, 2.8, 1000, None, None, "en-iso-10456"),
    ("magenta-steel", "Circular hollow section 88.9 x 5.0 mm S355, coated telemagenta RAL 4010, effective density of the solid rod", "Rundrohr 88,9 x 5,0 mm S355, beschichtet Telemagenta RAL 4010, effektive Dichte des Vollstabs", 0.9, 0.7, 50, 450, 210e9, 355e6, "en-10210-2"),
    ("soil", "Soil", "Erdreich", 0.92, 0.7, 1.5, 1400, None, None, "en-iso-10456"),
    ("lawn", "Lawn on topsoil", "Rasen auf Oberboden", 0.95, 0.75, 1.0, 1800, None, None, "en-iso-10456"),
    ("paving", "Concrete paving slabs", "Betonplattenbelag", 0.9, 0.6, 1.6, 1000, None, None, "en-iso-10456"),
    ("water", "Pool water", "Beckenwasser", 0.96, 0.9, 0.6, 4186, None, None, "en-iso-10456"),
]

REFERENCES = [
    ("en-1991-1-1", "EN 1991-1-1:2002 Actions on structures, densities, self-weight and imposed loads (category A floors 2.0 kN/m², balconies 4.0 kN/m²)."),
    ("en-1991-1-3", "EN 1991-1-3:2003 Actions on structures, snow loads."),
    ("en-1991-1-4", "EN 1991-1-4:2005 Actions on structures, wind actions."),
    ("en-1992-1-1", "EN 1992-1-1:2004 Design of concrete structures, general rules (C30/37, deep beams, deflection limit span/250)."),
    ("en-10210-2", "EN 10210-2:2006 Hot finished structural hollow sections, dimensions and sectional properties (CHS 88.9 x 5.0: A = 13.2 cm², I = 116 cm⁴, 10.3 kg/m)."),
    ("en-iso-6946", "EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance."),
    ("en-iso-10077-1", "EN ISO 10077-1:2017 Thermal performance of windows, doors and shutters (triple glazing U_g about 0.6 W/m²K)."),
    ("en-iso-10456", "EN ISO 10456:2007 Building materials and products, tabulated design values."),
    ("en-14511", "EN 14511:2018 Heat pumps for space heating, rating conditions."),
    ("din-18065", "DIN 18065:2020 Stairs in buildings (rise at most 190 mm, going at least 260 mm, 2 rises + going = 590 to 650 mm)."),
    ("din-18008-4", "DIN 18008-4:2013 Glass in building, barrier glazing (railing height 1.0 m and more)."),
    ("en-16582-1", "EN 16582-1:2015 Domestic swimming pools, general requirements."),
    ("ral-4010", "RAL 4010 Telemagenta, RAL Classic colour collection."),
    ("neufert", "Neufert, Bauentwurfslehre, 42nd edition 2019 (room sizes, doors, corridors, lap pools)."),
]

WALL_LAYERS = [
    dict(id="wall-concrete", title=T("Concrete core 200 mm", "Betonkern 200 mm"), kind="masonry", material="concrete", thicknessM=0.2, resistanceM2KW=0.087, heatCapacityJM2K=500000, source="literature", reference="en-iso-10456"),
    dict(id="wall-wool", title=T("Mineral wool 180 mm with 20 mm render", "Mineralwolle 180 mm mit 20 mm Putz"), kind="insulation", material="insulated-render", thicknessM=0.2, resistanceM2KW=5.168, heatCapacityJM2K=51000, source="literature", reference="en-iso-10456"),
]
GLASS_LAYERS = [
    dict(id="glazing-unit", title=T("Triple glazing unit 4-18-4-18-4, argon, two low-e coatings", "Dreifachverglasung 4-18-4-18-4, Argon, zwei Low-E-Schichten"), kind="glass", material="glass", thicknessM=0.048, resistanceM2KW=1.497, heatCapacityJM2K=22500, source="literature", reference="en-iso-10077-1"),
]
ROOF_LAYERS = [
    dict(id="roof-concrete", title=T("Concrete slab 220 mm", "Betondecke 220 mm"), kind="masonry", material="concrete", thicknessM=0.22, resistanceM2KW=0.096, heatCapacityJM2K=550000, source="literature", reference="en-iso-10456"),
    dict(id="roof-wool", title=T("Insulation 200 mm with membrane and gravel", "Dämmung 200 mm mit Abdichtung und Kies"), kind="insulation", material="roof-insulation", thicknessM=0.23, resistanceM2KW=5.9, heatCapacityJM2K=60000, source="literature", reference="en-iso-10456"),
]
SOFFIT_LAYERS = [
    dict(id="soffit-concrete", title=T("Concrete slab 250 mm", "Betondecke 250 mm"), kind="masonry", material="concrete", thicknessM=0.25, resistanceM2KW=0.109, heatCapacityJM2K=625000, source="literature", reference="en-iso-10456"),
    dict(id="soffit-wool", title=T("Soffit insulation 160 mm, rendered", "Untersichtdämmung 160 mm, verputzt"), kind="insulation", material="insulated-render", thicknessM=0.16, resistanceM2KW=4.5, heatCapacityJM2K=20000, source="literature", reference="en-iso-10456"),
]

REGIONS = [
    ("wall-north", "North facade", "Nordfassade", "wall", "conditioned", "insulated-render", "vertical-plate", 0.5, 3.6, WALL_LAYERS, 36000, 0.25),
    ("wall-south", "South-facing walls", "Südwände", "wall", "conditioned", "insulated-render", "vertical-plate", 0.5, 3.6, WALL_LAYERS, 36000, 0.9),
    ("wall-east", "East-facing walls", "Ostwände", "wall", "conditioned", "insulated-render", "vertical-plate", 0.5, 3.6, WALL_LAYERS, 36000, 0.5),
    ("wall-west", "West-facing walls", "Westwände", "wall", "conditioned", "insulated-render", "vertical-plate", 0.5, 3.6, WALL_LAYERS, 36000, 0.5),
    ("glazing", "Triple glazing, frames and entrance door", "Dreifachverglasung, Rahmen und Haustür", "glazing", "conditioned", "glass", "vertical-plate", 0.5, 2.6, GLASS_LAYERS, 22500, 0.6),
    ("roof", "Flat roof, parapets and roof balcony", "Flachdach, Attika und Dachbalkon", "surface", "conditioned", "roof-insulation", "horizontal-plate-up", 1.0, 15.0, ROOF_LAYERS, 60000, 1.0),
    ("canopy-soffit", "Larch soffit of the veranda canopy with the recessed lighting", "Lärchenuntersicht des Verandadachs mit der Einbaubeleuchtung", "lamp", "passive", "larch", "horizontal-plate-down", 0.0, 2.0, [], 40000, 0.0),
    ("cantilever-soffit", "Insulated soffit of the cantilever over the pool", "Gedämmte Untersicht der Auskragung über dem Pool", "wall", "conditioned", "insulated-render", "horizontal-plate-down", 0.0, 4.0, SOFFIT_LAYERS, 20000, 0.0),
    ("plinth", "Concrete plinth and cellar walls", "Betonsockel und Kellerwände", "surface", "passive", "concrete", "vertical-plate", 0.3, 0.5, [], 500000, 0.4),
    ("terrain", "Lawn, path, courtyard gravel and pool coping", "Rasen, Weg, Hofkies und Beckenrand", "surface", "passive", "lawn", "horizontal-plate-up", 0.9, 30.0, [], 300000, 0.85),
    ("pool-water", "Pool water with its circulation pump", "Beckenwasser mit seiner Umwälzpumpe", "water", "passive", "water", "horizontal-plate-up", 0.8, 3.0, [], 5860000, 0.7),
    ("veranda", "Larch veranda and steps", "Lärchenveranda und Stufen", "surface", "passive", "larch", "horizontal-plate-up", 0.4, 2.0, [], 30000, 0.35),
    ("pipes", "Magenta pipes and railing glass", "Magenta Rohre und Geländerglas", "surface", "passive", "magenta-steel", "cylinder", 0.6, 0.089, [], 20000, 0.7),
    ("balcony-stair", "Exterior concrete: roof stair, entrance steps and door canopy", "Sichtbeton außen: Dachtreppe, Eingangsstufen und Vordach", "surface", "passive", "concrete", "vertical-plate", 0.6, 1.0, [], 400000, 0.6),
    ("heat-pump", "Air-to-water heat pump, outdoor unit", "Luft-Wasser-Wärmepumpe, Außeneinheit", "surface", "passive", "appliance", "vertical-plate", 0.5, 1.0, [], 20000, 0.2),
]
RATED = {"heat-pump": 3000, "pool-water": 750, "canopy-soffit": 600}
AREAS = {"wall-north": 89.4, "wall-south": 50.7, "wall-east": 111.3, "wall-west": 113.5, "glazing": 109.4, "roof": 439.7, "canopy-soffit": 98.0, "cantilever-soffit": 31.5, "plinth": 209.2, "terrain": 2408.6,
         "pool-water": 154.8, "veranda": 214.5, "pipes": 65.4, "balcony-stair": 47.5, "heat-pump": 4.8}
EXPOSED = {"wall-north": 0.73, "wall-south": 0.6, "wall-east": 0.74, "wall-west": 0.77, "glazing": 0.9, "roof": 0.78, "canopy-soffit": 0.51, "cantilever-soffit": 0.8, "plinth": 0.2, "terrain": 0.46,
           "pool-water": 0.32, "veranda": 0.65, "pipes": 0.98, "balcony-stair": 0.87, "heat-pump": 0.87}


def regions_of():
    out = []
    for rid, en, de, kind, model, material, geometry, sky, length, layers, capacity, _ in REGIONS:
        region = {"id": rid, "title": T(en, de), "kind": kind, "model": model, "material": material, "areaM2": AREAS.get(rid, 1.0), "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky,
                  "layers": layers, "heatCapacityJM2K": capacity}
        if rid in RATED:
            region["ratedPowerW"], region["ratedPowerBasis"] = RATED[rid], "electrical-input"
        if model == "conditioned":
            region["conditioned"] = {"interiorTempC": 21, "interiorFilmM2KW": 0.13}
        region["source"], region["reference"] = "authored-estimate", "en-iso-6946"
        out.append(region)
    return out


def binding(sun=1.0, overrides=None):
    return {"regions": {rid: {"exposedFraction": EXPOSED[rid], "sunlitFraction": round(row[-1] * sun, 3), **((overrides or {}).get(rid, {}))} for rid, *row in REGIONS}, "emitters": {}}
#endregion 🌡️ Physics


#region 📄 Document
SPAN = XE - XS
LEVER_WIDTH = ZT - ZE
SECTION = {"areaM2": 0.96, "secondMomentM4": 0.7128, "extremeFibreM": 1.45, "material": "concrete",
           "title": T("Two wall beams 200 x 2800 mm (the side walls of the cantilever), net section at a 400 mm tiny window", "Zwei Wandscheiben 200 x 2800 mm (die Seitenwände der Auskragung), Nettoquerschnitt an einem 400-mm-Kleinfenster")}
LIVE_LEVER = -(2000 * (LEVER_WIDTH - 0.8) + 4000 * (LEVER_WIDTH - 0.6))
SNOW_LEVER = -1000 * LEVER_WIDTH
WIND_LEVER = -600 * (PAR - 0.34)


def masses(parts):
    out = {}
    for part in parts:
        kg = volume_of(part) * DENSITY[part["mat"]]
        c = centre_of(part)
        m = out.setdefault(part["bone"], [0.0, 0.0, 0.0, 0.0])
        m[0] += kg
        for k in range(3):
            m[k + 1] += kg * c[k]
    return {bone: (m[0], m[1] / m[0], m[2] / m[0], m[3] / m[0]) for bone, m in out.items()}


def rig_of(mass):
    def bone(bid, parent, en, de, origin, length, joint, distribution):
        kg, cx, cy, _ = mass[bid]
        ox, oy, oz = origin
        out = {"id": bid, "parent": parent, "title": T(en, de), "x": r4(ox), "y": r4(oy), "z": r4(oz), "angleDeg": 0, "lengthM": length, "joint": joint,
               "mass": {"kg": round(kg, 1), "comX": r4(cx - ox) if distribution == "point" else r4(length / 2), "comY": r4(cy - oy), "distribution": distribution, "source": "authored-estimate", "reference": "en-1991-1-1"}}
        if oz == 0:
            del out["z"]
        return out
    fixed = {"type": "fixed"}
    lever = bone("east-cantilever", "house", "East cantilever over the pool (bridge walls, fixed)", "Ostauskragung über dem Pool (Wandscheiben, fest)", ORIGINS["east-cantilever"], SPAN, fixed, "uniform")
    lever["section"] = SECTION
    slide = {"type": "prismatic", "axisDeg": 0, "minM": -1.45, "maxM": 0}
    return {"kind": "structural", "root": "site", "bones": [
        bone("site", None, "Site: terrain, pool shell and veranda (fixed root)", "Grundstück: Gelände, Becken und Veranda (feste Wurzel)", ORIGINS["site"], 0, fixed, "point"),
        bone("house", "site", "House on its cellar and plinth (fixed)", "Haus auf Keller und Sockel (fest)", ORIGINS["house"], 0, fixed, "point"),
        lever,
        bone("bed-slider", "house", "Sliding glass panel of bedroom 1", "Glasschiebeflügel von Zimmer 1", BED_SLIDER, 1.45, slide, "point"),
        bone("study-slider", "house", "Sliding glass panel of the study", "Glasschiebeflügel des Arbeitszimmers", STUDY_SLIDER, 1.45, slide, "point"),
        {"id": "loggia-track", "parent": "east-cantilever", "title": T("Track of the loggia glazing across the cantilever", "Schiene der Loggiaverglasung quer zur Auskragung"), **dict(zip("xyz", (r4(a - b) for a, b in zip(LOGGIA_SLIDER, ORIGINS["east-cantilever"])))),
         "angleDeg": 0, "abductionDeg": 90, "lengthM": 0, "joint": fixed},
        {"id": "loggia-slider", "parent": "loggia-track", "title": T("Sliding glass leaf of the master bedroom to the loggia", "Glasschiebeflügel des Elternzimmers zur Loggia"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0,
         "joint": {"type": "prismatic", "axisDeg": 0, "minM": -LOGGIA_TRAVEL, "maxM": 0},
         "mass": {"kg": round(mass["loggia-slider"][0], 1), "comX": r4(mass["loggia-slider"][3] - LOGGIA_SLIDER[2]), "comY": r4(mass["loggia-slider"][2] - LOGGIA_SLIDER[1]), "distribution": "point", "source": "authored-estimate", "reference": "en-1991-1-1"}},
        bone("pool-water", "site", "Pool water", "Beckenwasser", ORIGINS["pool-water"], 9.0, fixed, "point"),
    ]}


ANCHORS = [
    {"id": "bed", "bone": "site", "x": 9.5, "y": DATUM, "z": 8.0, "kind": "support", "title": T("Bed of the site model, fixed", "Sohle des Geländemodells, eingespannt"), "support": "fixed"},
    {"id": "house-centre", "bone": "house", "x": 7.75, "y": ROOF, "z": 7.5, "kind": "load", "title": T("Resultant of the loads on the supported house", "Resultierende der Lasten auf dem gestützten Haus")},
    {"id": "cantilever-tip", "bone": "east-cantilever", "x": SPAN, "y": 0, "z": 0, "kind": "load", "title": T("Tip of the cantilever", "Spitze der Auskragung")},
]


def load(lid, kind, en, de, reference, wy=0.0, wz_=0.0, fy=0.0, fz=0.0):
    out = {"id": lid, "kind": kind, "title": T(en, de), "fxN": 0, "fyN": fy}
    if wy or wz_:
        out["distributed"] = {"bone": "east-cantilever", "fromM": 0, "toM": SPAN, "wxNPerM": 0, "wyNPerM": wy}
        if wz_:
            out["distributed"]["wzNPerM"] = wz_
    else:
        out["anchor"] = "house-centre"
        if fz:
            out["fzN"] = fz
    out["source"], out["reference"] = "literature", reference
    return out


def poses_of():
    def pose(pid, en, de, den, dde, bones, loads, sun=1.0):
        return {"id": pid, "title": T(en, de), "description": T(den, dde), "bones": bones, "ground": "authored", "contacts": [], "thermal": binding(sun), "loads": loads}
    return [
        pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight in the afternoon sun; the cantilever hangs on its two wall beams.", "Das Haus unter Eigengewicht in der Nachmittagssonne; die Auskragung hängt an ihren zwei Wandscheiben.", {}, []),
        pose("live-load", "Live load", "Nutzlast", "Imposed loads of EN 1991-1-1: 2.0 kN/m² on the floors (category A) and 4.0 kN/m² on the roof balcony.", "Nutzlasten nach EN 1991-1-1: 2,0 kN/m² auf den Böden (Kategorie A) und 4,0 kN/m² auf dem Dachbalkon.", {},
             [load("cantilever-live", "live", "Floor 2.0 kN/m² and balcony 4.0 kN/m² on the cantilever", "Boden 2,0 kN/m² und Balkon 4,0 kN/m² auf der Auskragung", "en-1991-1-1", wy=LIVE_LEVER),
              load("house-live", "live", "Floors 2.0 kN/m² on 245 m² and balcony 4.0 kN/m² on 18 m²", "Böden 2,0 kN/m² auf 245 m² und Balkon 4,0 kN/m² auf 18 m²", "en-1991-1-1", fy=-(2000 * 245 + 4000 * 18))]),
        pose("snow", "Snow", "Schnee", "Snow of EN 1991-1-3 on the flat roof, 1.0 kN/m² as an illustrative lowland value, under an overcast sky.", "Schnee nach EN 1991-1-3 auf dem Flachdach, 1,0 kN/m² als beispielhafter Flachlandwert, unter bedecktem Himmel.", {},
             [load("cantilever-snow", "snow", "Snow 1.0 kN/m² on the cantilever roof", "Schnee 1,0 kN/m² auf dem Dach der Auskragung", "en-1991-1-3", wy=SNOW_LEVER),
              load("house-snow", "snow", "Snow 1.0 kN/m² on 305 m² of roof", "Schnee 1,0 kN/m² auf 305 m² Dach", "en-1991-1-3", fy=-1000 * 305)], sun=0.0),
        pose("wind", "Wind", "Wind", "Wind of EN 1991-1-4 from the east, an illustrative peak pressure of 0.6 kN/m² on the east facade.", "Wind nach EN 1991-1-4 aus Osten, beispielhafter Spitzendruck 0,6 kN/m² auf der Ostfassade.", {},
             [load("cantilever-wind", "wind", "Wind 0.6 kN/m² on the east wall of the cantilever", "Wind 0,6 kN/m² auf die Ostwand der Auskragung", "en-1991-1-4", wy=-1.0, wz_=WIND_LEVER),
              load("house-wind", "wind", "Wind 0.6 kN/m² on 15.5 m of east facade", "Wind 0,6 kN/m² auf 15,5 m Ostfassade", "en-1991-1-4", fz=WIND_LEVER * XS)], sun=0.6),
        pose("glazing-open", "Glazing open", "Verglasung offen", "The sliding panels of bedroom 1 and of the study stand open to the veranda, the sliding leaf of the master bedroom stands open to the loggia.", "Die Schiebeflügel von Zimmer 1 und Arbeitszimmer stehen zur Veranda offen, der Schiebeflügel des Elternzimmers steht zur Loggia offen.",
             {"bed-slider": {"dx": -1.45}, "study-slider": {"dx": -1.45}, "loggia-slider": {"dx": -LOGGIA_TRAVEL}}, []),
    ]


def clips_of():
    sunny = [row[0] for row in REGIONS if row[-1] > 0]
    tracks = []
    for rid in sunny:
        base = next(row[-1] for row in REGIONS if row[0] == rid)
        east, west = rid in ("wall-east",), rid in ("wall-west",)
        values = [(0, base * (1.0 if east else 0.1 if west else 0.4)), (4, base * (0.6 if east else 0.3 if west else 1.0)), (8, base * (0.1 if east else 1.0 if west else 0.9)), (12, base * (1.0 if east else 0.1 if west else 0.4))]
        tracks.append({"target": f"region:{rid}:sunlitFraction", "ease": "smooth", "keys": [{"t": t, "v": round(min(1.0, v), 3)} for t, v in values]})
    return [
        {"id": "sun-and-shade", "title": T("Sun and shade", "Sonne und Schatten"), "description": T("A day of sun over the house: the east walls warm in the morning, roof and south walls at noon, the west walls in the evening; the soffits stay shaded.", "Ein Sonnentag über dem Haus: morgens erwärmen sich die Ostwände, mittags Dach und Südwände, abends die Westwände; die Untersichten bleiben im Schatten."),
         "durationS": 12, "fps": 30, "loop": True, "rootMotion": "none", "keys": [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 12, "pose": "self-weight", "ease": "smooth"}], "contacts": [],
         "phases": [{"id": "morning", "fromS": 0, "toS": 4, "title": T("Morning", "Morgen")}, {"id": "noon", "fromS": 4, "toS": 8, "title": T("Noon", "Mittag")}, {"id": "evening", "fromS": 8, "toS": 12, "title": T("Evening", "Abend")}],
         "events": [{"t": 4, "kind": "thermal", "title": T("Sun at its highest", "Sonnenhöchststand")}], "tracks": tracks},
        {"id": "doors-open", "title": T("Sliding panels open", "Schiebeflügel öffnen"), "description": T("The two glass panels to the veranda slide 1.45 m and the loggia leaf of the master bedroom 2.3 m along their tracks behind the fixed panes and close again.", "Die zwei Glasflügel zur Veranda gleiten 1,45 m und der Loggiaflügel des Elternzimmers 2,3 m in ihren Schienen hinter die Festverglasung und schließen wieder."),
         "durationS": 8, "fps": 30, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "glazing-open", "ease": "smooth", "bones": {"bed-slider": {"dx": 0}, "study-slider": {"dx": 0}, "loggia-slider": {"dx": 0}}}, {"t": 4, "pose": "glazing-open", "ease": "smooth"}, {"t": 8, "pose": "glazing-open", "ease": "smooth", "bones": {"bed-slider": {"dx": 0}, "study-slider": {"dx": 0}, "loggia-slider": {"dx": 0}}}],
         "contacts": [], "phases": [{"id": "open", "fromS": 0, "toS": 4, "title": T("Opening", "Öffnen")}, {"id": "close", "fromS": 4, "toS": 8, "title": T("Closing", "Schließen")}],
         "events": [{"t": 4, "kind": "motion", "title": T("Panels fully open", "Flügel ganz offen")}], "tracks": []},
        {"id": "load-ramp", "title": T("Live load ramp", "Lastaufbau"), "description": T("The live load on the cantilever and on the house rises smoothly from zero to its full value and holds.", "Die Nutzlast auf Auskragung und Haus steigt weich von null auf den vollen Wert und hält."),
         "durationS": 6, "fps": 30, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "live-load", "ease": "smooth"}, {"t": 6, "pose": "live-load", "ease": "smooth"}], "contacts": [],
         "phases": [{"id": "ramp", "fromS": 0, "toS": 4, "title": T("Ramp", "Aufbau")}, {"id": "hold", "fromS": 4, "toS": 6, "title": T("Hold", "Halten")}],
         "events": [{"t": 4, "kind": "load-on", "title": T("Live load at full value", "Nutzlast vollständig")}],
         "tracks": [{"target": f"load:{lid}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 6, "v": 1}]} for lid in ("cantilever-live", "house-live")]},
    ]


PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
        200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": 0.1, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REP_DECISIONS = {
    50: ("U-shaped single-storey house on its site model: every wall with skin and core, window frames, the veranda canopy on ten bowed magenta columns, parapets, the railing of the roof balcony with its glass, the balcony stair with every step and the deck boards.",
         "U-förmiges eingeschossiges Haus auf seinem Geländemodell: jede Wand mit Dämmschale und Kern, Fensterrahmen, das Verandadach auf zehn gebogenen magentafarbenen Stützen, Attiken, das Geländer des Dachbalkons mit Glas, die Balkontreppe mit jeder Stufe und die Dielen."),
    100: ("The same house with skin and core walls and frames; decks are plates without single boards, the veranda frame is one layer of joists.",
          "Dasselbe Haus mit Dämmschale, Kern und Rahmen; die Decks sind Platten ohne Einzeldielen, der Verandarost eine Lage."),
    200: ("Walls as skin and core plates of 200 mm each, floor one plate, glass without frames, decks as blocks, the stair to the cellar as a ramp; pipes at their true 89 mm.",
          "Wände als Schale und Kern von je 200 mm, Boden eine Platte, Glas ohne Rahmen, Decks als Blöcke, die Kellertreppe als Rampe; Rohre in wahren 89 mm."),
    500: ("Massing: wall plates with every opening, the tiny 400 mm windows included, as 200 mm recesses with 100 mm glass, roof plate, parapet, veranda and pool as blocks, the balcony stair as a ramp, the pipes as single strokes.",
          "Baumasse: Wandscheiben mit allen Öffnungen, auch den kleinen 400-mm-Fenstern, als 200-mm-Nischen mit 100-mm-Glas, Dachplatte, Attika, Veranda und Becken als Blöcke, die Balkontreppe als Rampe, die Rohre als einzelne Striche."),
}


def decisions_of(lod):
    en, de = REP_DECISIONS[lod]
    feature = {50: 7.5, 100: 15, 200: 30, 500: 75}[lod]
    return {
        "silhouette": T(en + " Convention: the side elevation is the west facade seen from the west, the front elevation the south side with the open courtyard seen from the south, the plan the roof seen from above.",
                        de + " Konvention: die Seitenansicht ist die Westfassade von Westen, die Vorderansicht die Südseite mit dem offenen Hof von Süden, die Draufsicht das Dach von oben."),
        "retained": T(f"Everything of at least {feature} mm: the tiny 400 mm windows of the bridge walls, the magenta pipes, the pool with coping, the veranda steps and the terrain block down to its datum.",
                      f"Alles ab {feature} mm: die kleinen 400-mm-Fenster der Wandscheiben, die magentafarbenen Rohre, das Becken mit Rand, die Verandastufen und der Geländeblock bis zu seiner Sohle."),
        "merged": T("Wall layers, roof layers and deck boards are merged as the scale gets coarser; the drawing shows exactly the solids of the volume of this scale.", "Wandschichten, Dachschichten und Dielen werden mit gröberem Maßstab zusammengefasst; die Zeichnung zeigt genau die Körper des Volumens dieses Maßstabs."),
        "omitted": T("Furniture, sanitary fittings and door leaves appear in the floor plans of the drawing set only; interior parts hidden by the envelope are not drawn in the three standard views.", "Möbel, Sanitärobjekte und Türblätter erscheinen nur in den Grundrissen des Plansatzes; vom Gebäude verdeckte Innenteile werden in den drei Standardansichten nicht gezeichnet."),
        "thinElements": T("Pipes of 89 mm and the 12 mm railing glass keep their true size; at 1:500 a pipe is 0.18 mm on paper, a single stroke.", "Rohre von 89 mm und das 12-mm-Geländerglas behalten ihre wahre Größe; bei 1:500 ist ein Rohr 0,18 mm auf dem Papier, ein einzelner Strich."),
        "hatching": T("Cut concrete, insulation and ground are hatched in the plans and sections of the drawing set; the standard views are unhatched tone drawings.", "Geschnittener Beton, Dämmung und Erdreich sind in Grundrissen und Schnitten des Plansatzes schraffiert; die Standardansichten sind unschraffierte Tonzeichnungen."),
        "styles": T("Realistic; the pipes carry the dark tone of telemagenta RAL 4010.", "Realistisch; die Rohre tragen den dunklen Ton von Telemagenta RAL 4010."),
        "overlays": T("Thermal regions follow the orientation of the walls; force and moment diagrams lie on the cantilever bone in the side elevation.", "Die Wärmeregionen folgen der Orientierung der Wände; Kraft- und Momentenverläufe liegen in der Seitenansicht auf dem Knochen der Auskragung."),
    }


VOLUME_DECISIONS = {
    50: ("Smallest feature 7.5 mm: walls as 200 mm insulated skin over a 200 mm concrete core, 60 mm window frames around 48 mm triple glazing, roof as slab, insulation and gravel, 148 mm deck boards with 6 mm joints, joists, bearers and sleepers of the veranda, every step of both stairs.",
         "Kleinstes Merkmal 7,5 mm: Wände als 200-mm-Dämmschale vor 200-mm-Betonkern, 60-mm-Fensterrahmen um 48-mm-Dreifachverglasung, Dach als Decke, Dämmung und Kies, 148-mm-Dielen mit 6-mm-Fugen, Rost, Unterzüge und Schwellen der Veranda, jede Stufe beider Treppen."),
    100: ("Smallest feature 15 mm: boards are one 30 mm plate per deck, joists one layer, roof insulation and gravel one build-up; skin, core, frames and steps stay.",
          "Kleinstes Merkmal 15 mm: die Dielen sind eine 30-mm-Platte je Deck, der Rost eine Lage, Dachdämmung und Kies ein Aufbau; Schale, Kern, Rahmen und Stufen bleiben."),
    200: ("Smallest feature 30 mm: skin and core of the walls stay 200 mm plates, the floor is one plate without build-up, glass stands without frames, the veranda is three blocks, the cellar stair a ramp; partitions of 100 mm and the 89 mm pipes stay true. The structure drops the lawn and the path.",
          "Kleinstes Merkmal 30 mm: Schale und Kern der Wände bleiben 200-mm-Scheiben, der Boden ist eine Platte ohne Aufbau, Glas steht ohne Rahmen, die Veranda sind drei Blöcke, die Kellertreppe eine Rampe; 100-mm-Trennwände und die 89-mm-Rohre bleiben wahr. Das Tragwerk lässt Rasen und Weg weg."),
    500: ("Smallest feature 75 mm: every opening, the tiny 400 mm windows included, is a 200 mm recess with 100 mm glass; partitions, frames, mullions and balcony boards are left out, the veranda steps are merged in pairs, the balcony stair is a ramp, the coping 80 mm. The structure drops the topsoil, the courtyard gravel and the fill.",
          "Kleinstes Merkmal 75 mm: jede Öffnung, auch die kleinen 400-mm-Fenster, ist eine 200-mm-Nische mit 100-mm-Glas; Trennwände, Rahmen, Pfosten und Balkondielen entfallen, die Verandastufen sind paarweise zusammengefasst, die Balkontreppe ist eine Rampe, der Beckenrand 80 mm. Das Tragwerk lässt Oberboden, Hofkies und Auffüllung weg."),
}


MEMBER_MAX = {"terrain-lawn": 100, "terrain-path": 100, "terrain-courtyard": 200, "terrain-fill": 200, "terrain-topsoil": 200}


def volume_of_scale(parts, lod):
    thermal = [dict({"id": "th-" + p["id"], "of": p["id"], "region": p["region"]}, **({"layer": p["layer"]} if p.get("layer") else {})) for p in parts if p.get("region")]
    structure = [{"id": "m-" + p["id"], "of": p["id"], "member": p["bone"], "part": "member"} for p in parts if p.get("member") and lod <= MEMBER_MAX.get(p["id"], p["member"]) and p["id"] != "terrain-bed"]
    structure.append({"id": "support-bed", "of": "terrain-bed", "member": "site", "part": "support", "anchor": "bed"})
    return {"status": "authored", "denominator": lod, "body": [solid_of(p) for p in parts], "thermal": thermal, "structure": structure, "decisions": [T(*VOLUME_DECISIONS[lod])]}


def building_of():
    return {
        "site": {"terrain": "plain", "access": "garden", "slopePercent": 0, "terrainSolids": ["terrain-bed", "terrain-subsoil", "terrain-soil", "terrain-topsoil", "terrain-lawn", "terrain-path", "terrain-courtyard", "terrain-fill"]},
        "storeys": [{"id": "cellar", "title": T("Cellar", "Keller"), "floorLevelM": CELLAR_FFL, "heightM": 2.6, "belowGrade": True},
                    {"id": "ground-floor", "title": T("Ground floor", "Erdgeschoss"), "floorLevelM": FFL, "heightM": 2.8, "belowGrade": False}],
        "cantilevers": [{"id": "east-cantilever", "storey": "ground-floor", "spanM": SPAN, "structure": "bridge-wall", "roof": "balcony"}],
        "pipes": [{"id": "canopy-columns", "role": "column", "colour": T("telemagenta", "Telemagenta"), "ral": "RAL 4010", "outerDiameterM": PIPE_D},
                  {"id": "balcony-railing", "role": "railing", "colour": T("telemagenta", "Telemagenta"), "ral": "RAL 4010", "outerDiameterM": PIPE_D}],
        "features": ["cellar", "pool", "veranda", "roof-balcony", "loggia"],
        "grossFloorAreaM2": 356,
    }


def document(drawings_of=None):
    scales = {lod: build(lod) for lod in (50, 100, 200, 500)}
    mass = masses(scales[50])
    xs = [bounds_of(p) for p in scales[50]]
    height = max(b[3] for b in xs) + PIPE_D / 2 - min(b[2] for b in xs)
    representations, volumes = {}, {}
    for lod, parts in scales.items():
        rep = {"status": "authored", "denominator": lod, "validRange": {"minDenominator": RANGES[lod][0], "maxDenominator": RANGES[lod][1]}, "pens": PENS[lod], "hatches": [], "geometry": views_of(parts, lod)}
        if drawings_of:
            hatches, drawings = drawings_of(lod, parts)
            rep["hatches"], rep["drawings"] = hatches, drawings
        rep["decisions"] = decisions_of(lod)
        representations[str(lod)] = rep
        volumes[str(lod)] = volume_of_scale(parts, lod)
    tags = [("house", "house", "Haus"), ("single-family", "single-family", "Einfamilienhaus"), ("courtyard", "courtyard", "Hof"), ("pool", "pool", "Pool"), ("veranda", "veranda", "Veranda"), ("cantilever", "cantilever", "Auskragung"),
            ("bridge-wall", "bridge wall", "Wandscheibe"), ("flat-roof", "flat roof", "Flachdach"), ("cellar", "cellar", "Keller"), ("roof-balcony", "roof balcony", "Dachbalkon"), ("plain-site", "plain site", "ebenes Grundstück"), ("magenta-pipes", "magenta pipes", "magenta Rohre")]
    asset = {
        "id": "courtyard-pool-house", "category": "houses",
        "title": T("Courtyard Pool House", "Patiohaus mit Pool"),
        "summary": T("A single-storey U-shaped house of 21 x 19.5 m around a courtyard with an L-shaped lap pool: the east arm cantilevers 4 m over the pool end on its two storey-high wall beams, a larch veranda under a canopy on ten bowed telemagenta pipes follows the three inner faces and steps down to the water, the roof of the east arm is a balcony with a magenta pipe railing, and a cellar lies under the west arm; modelled with its 31 x 32 m plot.",
                     "Ein eingeschossiges U-förmiges Haus von 21 x 19,5 m um einen Hof mit L-förmigem Schwimmbecken: der Ostflügel kragt auf zwei geschosshohen Wandscheiben 4 m über das Beckenende aus, eine Lärchenveranda unter einem Vordach auf zehn gebogenen telemagenta Rohren folgt den drei Innenseiten und stuft sich zum Wasser ab, das Dach des Ostflügels ist ein Balkon mit magenta Rohrgeländer, und unter dem Westflügel liegt ein Keller; modelliert mit seinem Grundstück von 31 x 32 m."),
        "tags": [{"id": tid, "title": T(en, de)} for tid, en, de in tags],
        "provenance": {"author": "Semio staffage house authors (06)", "method": "handcrafted", "created": "2026-12-10", "references": [{"id": rid, "citation": text} for rid, text in REFERENCES],
                       "notes": T("Origin at the foot of the north facade in the axis of the entrance door, x to the south, z to the east; finished ground floor at +0.90 m (the ±0.00 of the drawings), cellar floor at -2.10 m, roof at +4.15 m, parapet +4.45 m, railing +5.30 m, terrain datum -3.50 m. The dimensions are those of the site model, the house together with its 32 x 32 x 3.5 m terrain block, and the mass includes that block.",
                                  "Ursprung am Fuß der Nordfassade in der Achse der Haustür, x nach Süden, z nach Osten; Fertigfußboden Erdgeschoss auf +0,90 m (±0,00 der Pläne), Kellerboden auf -2,10 m, Dach +4,15 m, Attika +4,45 m, Geländer +5,30 m, Geländesohle -3,50 m. Die Abmessungen sind die des Geländemodells, also des Hauses mit seinem Geländeblock von 32 x 32 x 3,5 m, und die Masse enthält diesen Block.")},
        "dimensions": {"heightM": round(height, 3), "widthM": PLOT[1] - PLOT[0], "depthM": PLOT[3] - PLOT[2], "massKg": round(sum(round(m[0], 1) for m in mass.values()), 1)},
        "materials": [dict({"id": mid, "title": T(en, de), "emissivity": e, "solarAbsorptivity": a, "densityKgM3": DENSITY[mid], "conductivityWmK": k, "specificHeatJKgK": c}, **({"elasticModulusPa": em} if em else {}), **({"strengthPa": st} if st else {}), source="literature", reference=ref)
                      for mid, en, de, e, a, k, c, em, st, ref in MATERIALS],
        "rig": rig_of(mass),
        "anchors": ANCHORS,
        "representations": representations,
        "symbols": [],
        "poses": poses_of(),
        "clips": clips_of(),
        "thermal": {"environment": {"airTempC": 24, "meanRadiantTempC": 24, "skyTempC": 10, "groundTempC": 18, "relativeHumidity": 0.5, "windMS": 2, "windDirectionDeg": 270, "solarWM2": 700, "diffuseFraction": 0.2, "pressurePa": 101325},
                    "operating": [], "regions": regions_of(), "emitters": [], "passengers": [],
                    "assumptions": [T("Summer afternoon reference case: air 24 degC, sky 10 degC, wind 2 m/s from the east, 700 W/m2 normal irradiance; interior 21 degC with R_si 0.13 m2K/W.", "Referenzfall Sommernachmittag: Luft 24 °C, Himmel 10 °C, Wind 2 m/s aus Osten, 700 W/m2 Normalstrahlung; Innenraum 21 °C mit R_si 0,13 m2K/W."),
                                    T("Walls U = 0.18, roof 0.16, soffit of the cantilever 0.21, triple glazing 0.6 W/m2K; the nameplates are the heat pump (3 kW electrical input), the pool pump (0.75 kW) and the lighting (0.6 kW), all authored estimates.", "Wände U = 0,18, Dach 0,16, Untersicht der Auskragung 0,21, Dreifachverglasung 0,6 W/m2K; die Typenschilder sind Wärmepumpe (3 kW elektrisch), Poolpumpe (0,75 kW) und Beleuchtung (0,6 kW), alles Schätzwerte.")]},
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": ["bed"],
                      "assumptions": [T("The 4 m cantilever of the east arm is a storey-high bridge wall: its two side walls (200 mm concrete, 100 mm as the cheeks of the loggia at the tip, 2.8 m deep, pierced only by 400 mm windows) are wall beams that run on 9 m over the supported arm (back span 2.25 times the span) and are held down by it; the stiffness is the two wall sections, I = 0.73 m4, E = 33 GPa.", "Die 4-m-Auskragung des Ostflügels ist eine geschosshohe Wandscheibe: ihre zwei Seitenwände (200 mm Beton, 100 mm als Wangen der Loggia an der Spitze, 2,8 m hoch, nur von 400-mm-Fenstern durchbrochen) laufen 9 m über den gestützten Flügel weiter (Rückspannweite 2,25-fach) und werden von ihm gehalten; die Steifigkeit sind die zwei Wandquerschnitte, I = 0,73 m4, E = 33 GPa."),
                                      T("Site, pool and house are one rigid body on the bed of the site model; the loads on the supported house act as resultants at one anchor, the loads on the cantilever as line loads along its bone.", "Grundstück, Becken und Haus sind ein starrer Körper auf der Sohle des Geländemodells; die Lasten auf dem gestützten Haus wirken als Resultierende an einem Anker, die Lasten auf der Auskragung als Linienlasten entlang ihres Knochens.")],
                      "clinical": False},
        "volumes": volumes,
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": building_of(),
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


def write(path, doc):
    import json
    import os
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(doc, handle, ensure_ascii=False, separators=(",", ":"))
        handle.write("\n")


def main():
    import copy
    import os
    here = os.path.dirname(os.path.abspath(__file__))
    doc = document(globals().get("drawings_of"))
    write(os.path.join(here, "🔣️.json"), doc)
    probe = copy.deepcopy(doc)
    probe["asset"]["category"] = "components"
    probe["asset"].pop("building")
    for rep in probe["asset"]["representations"].values():
        rep.pop("drawings", None)
    write(os.path.join(here, "🗑️generated", "courtyard-pool-house-probe", "🔣️.json"), probe)
    asset = doc["asset"]
    print("dimensions", asset["dimensions"], {k: len(v["body"]) for k, v in asset["volumes"].items()})
#endregion 📄 Document


if __name__ == "__main__":
    main()
