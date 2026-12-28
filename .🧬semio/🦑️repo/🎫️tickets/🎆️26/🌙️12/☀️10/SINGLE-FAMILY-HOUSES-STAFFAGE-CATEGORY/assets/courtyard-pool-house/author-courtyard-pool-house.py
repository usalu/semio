"""🏊 The courtyard pool house as numbers: every hand-chosen dimension of the house, its layout and the solids of each scale built from them.

Local coordinates of the design: X runs from the north facade to the south (world x, ahead), Y up (world y), Z from the west facade to the east
(world z = Z - ZO, the asset's left). World origin: the foot of the north facade at the centre of the entrance door, on the finished ground.

@see ../../design.md — the normative house contract
@see ../../perfection/brief.md — the layout block and what a good plan is
"""
import bisect
import math

ZO = 11.75
PLOT = (-7.0, 26.0, -5.0, 28.5)
FFL = 0.90
SLAB_B = 0.50
CEIL = 3.70
ROOF = 4.15
PAR = 4.45
COPING = 0.03
HEAD = 3.30
SILL = 1.80
HIGH = 2.50
XB, XS, XE = 7.5, 16.5, 20.5
ZW, ZE, ZT = 6.0, 17.5, 23.0
ZC = 11.0
CAN = 2.0
DECK = 0.87
RISE = DECK / 5
TREAD = 0.28
CELLAR_FFL = -2.10
CELLAR_B = -2.40
PLINTH_B = -0.80
POOL_W = -0.10
POOL_F = -1.50
POOL_B = -1.75
DATUM = CELLAR_B - 0.5
BAND = 1.85
FIELD = 1.05
GLASS_Z = (6.35, 9.5, 10.55, 13.0, 17.05)
STRIP = 0.4
TOP = 0.15
PIPE_D = 0.089
RAIL_Y = 5.2555
RAIL_R = 0.15
STAIR_N = 17
STAIR_R = (FFL - CELLAR_FFL) / STAIR_N
STAIR_G = 0.28
STAIR_X = (1.42, 1.42 + (STAIR_N - 1) * STAIR_G)
STAIR_Z = (9.6, 10.6)
BALCONY = 4.20
XST_N = (10, 9)
XST_R = (BALCONY - DECK) / sum(XST_N)
XST_G = 0.28
XST_X0 = 9.3
XST_HALF = DECK + XST_N[0] * XST_R
XST_MID = XST_X0 + (XST_N[0] - 1) * XST_G
XST_UP = XST_MID + 1.2
XST_TOP = XST_UP + (XST_N[1] - 1) * XST_G
XST_END = XST_TOP + 1.2
XST_Z = (ZT, ZT + 1.0)
GATE = (XST_TOP + 0.1, XST_END - 0.1)
BALC_X0 = 11.3
FASCIA = 0.05
BDECK = (3.5, XST_X0, ZT, ZT + 2.62)
LOGGIA = XE - 3.05
CHEEK = 0.3
LOGGIA_TRAVEL = (ZT - ZE) / 2 - CHEEK - 0.05
ENTRY = (11.2, 12.3)
PORCH = (ENTRY[0] - 0.45, ENTRY[1] + 0.45)
LEVEL_AT = (BALC_X0 + 1.2, ZT - 1.3)
LEVEL_GAP = (LEVEL_AT[0] - 0.2, LEVEL_AT[0] + 0.5, LEVEL_AT[1] - 0.2, LEVEL_AT[1] + 0.2)

CELLAR = [(0, 0), (XS, 0), (XS, ZW), (XB, ZW), (XB, ZC), (0, ZC)]
CELLAR_IN = [(0.4, 0.4), (XS - 0.4, 0.4), (XS - 0.4, ZW - 0.4), (XB - 0.4, ZW - 0.4), (XB - 0.4, ZC - 0.4), (0.4, ZC - 0.4)]
POOL_OUT = [(11.6, 10.05), (20.2, 10.05), (20.2, 22.5), (16.9, 22.5), (16.9, 13.45), (11.6, 13.45)]
POOL_IN = [(11.9, 10.35), (19.9, 10.35), (19.9, 22.2), (17.2, 22.2), (17.2, 13.15), (11.9, 13.15)]
TERRACE = [(XB, ZW), (XS, ZW), (XS, 4.0), (21.0, 4.0), (21.0, ZT + 0.5), (XS, ZT + 0.5), (XS, ZE), (XB, ZE)]
BREAKFAST = [(BDECK[0] - 1.4, ZT), (XS, ZT), (XS, XST_Z[1] + 0.1), (XST_X0 + 1.4, XST_Z[1] + 0.1), (XST_X0 + 1.4, BDECK[3] + 1.4), (BDECK[0] - 1.4, BDECK[3] + 1.4)]
INNER = (-1.0, 22.0, -1.0, 24.6)
PIER = (XST_MID + 0.5, XST_MID + 0.7, ZT + 0.05, ZT + 0.95)
PROP = (XST_END - 0.35, XST_Z[1] - 0.2)
FOOTING = (PROP[0] - 0.2, PROP[0] + 0.2, PROP[1] - 0.2, PROP[1] + 0.2)
BASE = [(0, 0), (XS, 0), (XS, 4.0), (21.0, 4.0), (21.0, ZT + 0.5), (XS, ZT + 0.5), (XS, ZT), (0, ZT)]
ROOF_OUTLINE = [(0, 0), (XS, 0), (XS, ZW + CAN), (XB + CAN, ZW + CAN), (XB + CAN, ZE - CAN), (XS, ZE - CAN), (XS, ZE), (XE, ZE), (XE, ZT), (0, ZT)]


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


def spread(a, b, most):
    """📍 Stations from `a` to `b`, both included, at most `most` apart."""
    n = max(1, math.ceil(abs(b - a) / most - 1e-9))
    return [a + (b - a) * i / n for i in range(n + 1)]


#region 🗺️ Plan
def walls(t=0.2):
    """🧱 The exterior walls: run axis, outer face, outward sign, skin range with its two ends (`o` owns the outer corner, `b` butts against the wall that owns it, `-` any other end) and top (with the step where the canopy ends), cores (suffix, from, to, depth, bone), region and openings (from, to, sill, head, fill, room)."""
    tiny = lambda xs, room: [(x, x + 0.4, 2.4, 2.8, "fixed", room) for x in xs]
    lever = lambda: tiny([XS + 0.3 + 0.7 * k for k in range(5) if XS + 0.7 + 0.7 * k < LOGGIA - 0.1], "living") + tiny([XS + 0.3 + 0.7 * k for k in range(5) if XS + 0.3 + 0.7 * k > LOGGIA], "loggia")
    cores = lambda a0: [("", a0, XS, 0.2, 0.4, "house"), ("-lever", XS, LOGGIA - 0.1, 0.2, 0.4, "east-cantilever"), ("-cheek", LOGGIA - 0.1, XE - 0.2, 0.2, CHEEK, "east-cantilever")]
    return [
        dict(id="wall-north", run="z", face=0.0, out=-1, skin=(0.0, ZT), ends="oo", top=ROOF, region="wall-north", cores=[("", 0.2, ZT - 0.2, 0.2, 0.4, "house")],
             openings=[(4.6, 5.4, FFL, HEAD, "fixed", "corridor"), (6.4, 9.2, BAND, HEAD, "fixed", "study"), (*ENTRY, FFL, HEAD, "door", "hall"),
                       (13.7, 14.5, HIGH, HEAD, "fixed", "pantry"), (16.2, 21.8, BAND, HEAD, "fixed", "kitchen")]),
        dict(id="wall-west", run="x", face=0.0, out=-1, skin=(t, XS), ends="bo", top=ROOF, region="wall-west", cores=[("", 0.4, XS - 0.2, 0.2, 0.4, "house")],
             openings=[(1.1, 2.7, SILL, HEAD, "fixed", "child-1"), (4.8, 6.4, SILL, HEAD, "fixed", "child-2"), (7.65, 8.85, HIGH, HEAD, "fixed", "bath"), (10.05, 11.25, HIGH, HEAD, "fixed", "master-bath")]),
        dict(id="wall-west-leg-south", run="z", face=XS, out=1, skin=(t, ZW - t), ends="bb", top=ROOF, region="wall-south", cores=[("", 0.4, ZW - 0.4, 0.2, 0.4, "house")],
             openings=[(1.2, 4.8, FFL, HEAD, "fixed", "master")]),
        dict(id="wall-west-leg-court", run="x", face=ZW, out=1, skin=(XB, XS), ends="-o", top=CEIL, step=(XS - t, ROOF), region="wall-east", cores=[("", XB - 0.2, XS - 0.2, 0.2, 0.4, "house")],
             openings=[(8.0, 11.0, FFL, HEAD, "slider:gallery-slider", "corridor"), (12.8, 15.8, FFL, HEAD, "slider:master-slider", "master")]),
        dict(id="wall-bar-court", run="z", face=XB, out=1, skin=(ZW - t, ZE + t), ends="--", top=CEIL, region="wall-south", cores=[("", ZW - 0.4, ZE + 0.4, 0.2, 0.4, "house")],
             openings=[(GLASS_Z[0], GLASS_Z[1], FFL, HEAD, "mullioned", "corridor"), (GLASS_Z[1], GLASS_Z[2], FFL, HEAD, "fixed", "hall"), (GLASS_Z[2], GLASS_Z[3], FFL, HEAD, "slider:hall-slider", "hall"), (GLASS_Z[3], GLASS_Z[4], FFL, HEAD, "mullioned", "dining")]),
        dict(id="wall-east-leg-court", run="x", face=ZE, out=-1, skin=(XB, XE), ends="-o", top=CEIL, step=(XS, ROOF), region="wall-west", cores=cores(XB - 0.2),
             openings=[(8.0, 11.0, FFL, HEAD, "slider:living-slider", "living"), (12.8, 15.8, FFL, HEAD, "fixed", "living")] + lever()),
        dict(id="wall-east", run="x", face=ZT, out=1, skin=(t, XE), ends="bo", top=ROOF, region="wall-east", cores=cores(0.4),
             openings=[(1.3, 3.3, SILL, HEAD, "fixed", "kitchen"), (3.9, 6.5, FFL, HEAD, "slider:dining-slider", "dining"), (7.3, 9.1, FFL, HEAD, "slider:morning-slider", "living")] + lever()),
        dict(id="wall-cantilever-tip", run="z", face=XE, out=1, skin=(ZE + t, ZT - t), ends="bb", top=ROOF, region="wall-south", cores=[],
             openings=[(ZE + CHEEK, ZT - CHEEK, FFL, CEIL, "open", "loggia")]),
    ]


def bone_of(wall, at):
    return "east-cantilever" if wall["id"] == "wall-cantilever-tip" or (wall["id"] in ("wall-east", "wall-east-leg-court") and at >= XS) else "house"


SLIDERS = {"gallery-slider": ("wall-west-leg-court", 8.0, 11.0, "Sliding glass panel of the bedroom gallery", "Glasschiebeflügel der Schlafgalerie"),
           "master-slider": ("wall-west-leg-court", 12.8, 15.8, "Sliding glass panel of the master bedroom", "Glasschiebeflügel des Elternzimmers"),
           "living-slider": ("wall-east-leg-court", 8.0, 11.0, "Sliding glass panel of the living room", "Glasschiebeflügel des Wohnraums"),
           "dining-slider": ("wall-east", 3.9, 6.5, "Sliding glass panel of the dining area to the morning terrace", "Glasschiebeflügel des Essplatzes zur Morgenterrasse"),
           "morning-slider": ("wall-east", 7.3, 9.1, "Sliding glass panel of the living room to the morning terrace", "Glasschiebeflügel des Wohnraums zur Morgenterrasse"),
           "hall-slider": ("wall-bar-court", GLASS_Z[2], GLASS_Z[3], "Sliding glass panel of the entrance hall to the veranda", "Glasschiebeflügel der Eingangshalle zur Veranda")}

G, C = (FFL, CEIL), (CELLAR_FFL, SLAB_B)
PARTITIONS = [
    ("partition-corridor-west", "x", 4.3, 4.4, 0.4, 11.9, *G, [(0.6, 1.5, "corridor", "child-1", "child-1", "s"), (6.0, 6.9, "corridor", "child-2", "child-2", "e"), (7.5, 8.3, "corridor", "bath", "bath", "s")]),
    ("partition-corridor-east", "x", 5.6, 5.7, 0.4, 5.9, *G, [(2.3, 3.2, "corridor", "study", "study", "s"), (4.4, 5.3, "corridor", "laundry", "laundry", "s")]),
    ("partition-children", "z", 3.7, 3.8, 0.4, 4.3, *G, []),
    ("partition-child-bath", "z", 7.1, 7.2, 0.4, 4.3, *G, []),
    ("partition-bath", "z", 9.3, 9.4, 0.4, 4.3, *G, []),
    ("partition-master", "z", 11.9, 12.0, 0.4, 5.6, *G, [(3.3, 4.1, "master", "master-bath", "master-bath", "s"), (4.55, 5.45, "corridor", "master", "master", "e")]),
    ("partition-study-laundry", "z", 3.5, 3.6, 5.7, 9.5, *G, []),
    ("partition-link", "z", 5.8, 5.9, 5.7, 9.5, *G, []),
    ("partition-night", "x", 9.5, 9.6, 0.4, 7.1, *G, [(6.1, 7.0, "hall", "corridor", "corridor", "s")]),
    ("partition-hall", "x", 13.0, 13.1, 0.4, 5.0, *G, [(3.6, 4.4, "hall", "wc", "wc", "e")]),
    ("partition-band", "x", 15.1, 15.2, 0.4, 5.0, *G, [(1.5, 2.4, "kitchen", "pantry", "pantry", "s")]),
    ("partition-pantry", "z", 2.6, 2.7, 13.1, 15.1, *G, []),
    ("partition-wc", "z", 4.9, 5.0, 13.1, 15.1, *G, []),
    ("balustrade-stair", "x", 10.6, 10.7, STAIR_X[0], STAIR_X[1] + 0.1, FFL, FFL + 1.0, []),
    ("balustrade-stair-end", "z", STAIR_X[1], STAIR_X[1] + 0.1, 9.6, 10.6, FFL, FFL + 1.0, []),
    ("cellar-partition-corridor-west", "x", 4.3, 4.4, 0.4, 11.9, *C, [(4.8, 5.7, "cellar-corridor", "storage", "storage", "e"), (6.4, 7.3, "cellar-corridor", "hobby", "hobby", "s")]),
    ("cellar-partition-corridor-east", "x", 5.6, 5.7, 0.4, 5.9, *C, [(2.5, 3.4, "cellar-corridor", "technical", "technical", "s")]),
    ("cellar-partition-hobby", "z", 5.8, 5.9, 0.4, 4.3, *C, []),
    ("cellar-partition-cellar", "z", 11.9, 12.0, 0.4, 5.6, *C, [(4.55, 5.45, "cellar-corridor", "cellar", "cellar", "e")]),
    ("cellar-partition-link", "z", 5.8, 5.9, 5.7, 9.6, *C, []),
    ("cellar-partition-stair", "x", 9.5, 9.6, 0.4, 5.8, *C, []),
]

L = lambda *pts: [tuple(p) for p in pts]
ROOMS = [
    ("ground-floor", "hall", "Entrance hall", "Eingangshalle", "entrance", rect(0.4, 7.1, 9.6, 13.0), (4.6, 11.9), None),
    ("ground-floor", "wc", "WC", "WC", "wc", rect(2.7, 4.9, 13.1, 15.1), (4.2, 14.25), None),
    ("ground-floor", "pantry", "Pantry", "Vorratsraum", "pantry", rect(0.4, 2.6, 13.1, 15.1), (1.75, 13.9), None),
    ("ground-floor", "kitchen", "Kitchen", "Kochen", "kitchen", rect(0.4, 3.6, 15.2, 22.6), (2.1, 21.6), None),
    ("ground-floor", "dining", "Dining", "Essen", "dining", L((3.6, 15.2), (5.0, 15.2), (5.0, 13.0), (7.1, 13.0), (7.1, 22.6), (3.6, 22.6)), (5.35, 16.1), None),
    ("ground-floor", "living", "Living", "Wohnen", "living", rect(7.1, LOGGIA - 0.1, 17.9, 22.6), (10.6, 20.2), None),
    ("ground-floor", "loggia", "Loggia", "Loggia", "loggia", rect(LOGGIA, XE - 0.1, ZE + CHEEK, ZT - CHEEK), (19.4, 21.3), None),
    ("ground-floor", "corridor", "Corridor", "Flur", "corridor", L((0.4, 4.4), (11.9, 4.4), (11.9, 5.6), (7.1, 5.6), (7.1, 9.5), (5.9, 9.5), (5.9, 5.6), (0.4, 5.6)), (8.6, 5.0), None),
    ("ground-floor", "child-1", "Child's room 1", "Kinderzimmer 1", "bedroom", rect(0.4, 3.7, 0.4, 4.3), (2.45, 3.1), None),
    ("ground-floor", "child-2", "Child's room 2", "Kinderzimmer 2", "bedroom", rect(3.8, 7.1, 0.4, 4.3), (5.05, 3.1), None),
    ("ground-floor", "bath", "Bath", "Bad", "bathroom", rect(7.2, 9.3, 0.4, 4.3), (8.05, 2.45), None),
    ("ground-floor", "master-bath", "Master bath", "Elternbad", "bathroom", rect(9.4, 11.9, 0.4, 4.3), (10.7, 2.6), "master"),
    ("ground-floor", "master", "Master bedroom", "Elternzimmer", "bedroom", rect(12.0, 16.1, 0.4, 5.6), (14.4, 3.7), None),
    ("ground-floor", "study", "Study", "Arbeitszimmer", "study", rect(0.4, 3.5, 5.7, 9.5), (2.3, 8.9), None),
    ("ground-floor", "laundry", "Laundry", "Waschküche", "laundry", rect(3.6, 5.8, 5.7, 9.5), (4.65, 7.6), None),
    ("cellar", "cellar-corridor", "Cellar corridor", "Kellerflur", "corridor", L((0.4, 4.4), (11.9, 4.4), (11.9, 5.6), (7.1, 5.6), (7.1, 10.6), (5.9, 10.6), (5.9, 5.6), (0.4, 5.6)), (9.4, 5.0), None),
    ("cellar", "storage", "Storage", "Abstellraum", "storage", rect(0.4, 5.8, 0.4, 4.3), (2.1, 2.6), None),
    ("cellar", "hobby", "Hobby room", "Hobbyraum", "hobby", rect(5.9, 11.9, 0.4, 4.3), (8.9, 2.7), None),
    ("cellar", "cellar", "Cellar", "Keller", "storage", rect(12.0, 16.1, 0.4, 5.6), (13.9, 3.2), None),
    ("cellar", "technical", "Technical room", "Technikraum", "technical", rect(0.4, 5.8, 5.7, 9.5), (4.4, 7.7), None),
]

CHAIRS = [("dining-chair-%d" % (k + 1), "chair", "dining", x, x + 0.45, z, z + 0.45) for k, (x, z) in enumerate([(4.05, 17.25), (4.05, 18.08), (4.05, 18.9), (5.7, 17.25), (5.7, 18.08), (5.7, 18.9), (4.88, 16.5), (4.88, 19.65)])]
FITTINGS = [("ground-floor",) + f for f in [
    ("coats", "wardrobe", "hall", 0.5, 2.5, 12.4, 13.0), ("hall-sideboard", "shelf", "hall", 2.2, 4.6, 10.7, 11.1),
    ("wc-toilet", "toilet", "wc", 3.0, 3.4, 14.5, 15.1), ("wc-basin", "basin", "wc", 3.9, 4.4, 14.7, 15.1), ("wc-shaft", "other", "wc", 2.7, 2.98, 14.7, 15.1),
    ("pantry-shelf-north", "shelf", "pantry", 0.4, 0.8, 13.1, 15.1), ("pantry-shelf-west", "shelf", "pantry", 0.9, 2.6, 13.1, 13.5),
    ("kitchen-run", "kitchen-run", "kitchen", 0.4, 1.0, 15.2, 22.6), ("island", "island", "kitchen", 2.2, 3.2, 17.4, 20.4),
    ("dining-table", "table", "dining", 4.6, 5.6, 17.05, 19.55), ("dining-sideboard", "shelf", "dining", 5.0, 5.45, 13.3, 14.9)] + CHAIRS + [
    ("sofa", "sofa", "living", 12.9, 15.7, 21.7, 22.6), ("armchair-1", "armchair", "living", 13.2, 14.0, 18.3, 19.1), ("armchair-2", "armchair", "living", 14.6, 15.4, 18.3, 19.1),
    ("coffee-table", "other", "living", 13.6, 15.0, 20.2, 20.9), ("bookshelf", "shelf", "living", 9.6, 12.4, 22.2, 22.6),
    ("loggia-table", "other", "loggia", 18.9, 19.5, 18.75, 19.35), ("loggia-chair-1", "armchair", "loggia", 17.9, 18.6, 18.25, 18.95), ("loggia-chair-2", "armchair", "loggia", 17.9, 18.6, 19.15, 19.85),
    ("child-1-bed", "bed", "child-1", 2.8, 3.7, 0.4, 2.4), ("child-1-desk", "desk", "child-1", 1.1, 2.1, 0.4, 1.0), ("child-1-chair", "chair", "child-1", 1.38, 1.83, 1.05, 1.5), ("child-1-wardrobe", "wardrobe", "child-1", 0.4, 1.0, 0.4, 2.2),
    ("child-2-bed", "bed", "child-2", 3.8, 4.7, 0.4, 2.4), ("child-2-desk", "desk", "child-2", 5.4, 6.4, 0.4, 1.0), ("child-2-chair", "chair", "child-2", 5.67, 6.12, 1.05, 1.5), ("child-2-wardrobe", "wardrobe", "child-2", 6.5, 7.1, 0.4, 2.2),
    ("bath-tub", "bath", "bath", 7.3, 9.1, 0.4, 1.2), ("bath-toilet", "toilet", "bath", 8.7, 9.3, 1.75, 2.15), ("bath-basin", "basin", "bath", 7.2, 7.7, 1.7, 2.9), ("bath-shower", "shower", "bath", 8.4, 9.3, 2.5, 3.4), ("bath-shaft", "other", "bath", 8.95, 9.3, 1.25, 1.65),
    ("master-tub", "bath", "master-bath", 9.6, 11.4, 0.4, 1.2), ("master-toilet", "toilet", "master-bath", 9.4, 10.0, 1.75, 2.15), ("master-basin", "basin", "master-bath", 11.4, 11.9, 1.6, 2.8), ("master-shower", "shower", "master-bath", 9.4, 10.4, 3.3, 4.3),
    ("master-bed", "bed", "master", 13.5, 15.3, 0.4, 2.4), ("master-wardrobe", "wardrobe", "master", 12.0, 12.6, 0.4, 3.1),
    ("desk", "desk", "study", 0.5, 1.3, 6.8, 8.4), ("desk-chair", "chair", "study", 1.35, 1.8, 7.38, 7.83), ("study-shelf", "shelf", "study", 3.1, 3.5, 6.8, 9.4),
    ("washer", "washer", "laundry", 5.2, 5.8, 8.1, 8.7), ("dryer", "washer", "laundry", 5.2, 5.8, 8.8, 9.4), ("laundry-shelf", "shelf", "laundry", 3.6, 4.0, 6.8, 9.4), ("laundry-shaft", "other", "laundry", 5.45, 5.8, 5.7, 6.1)]] + [("cellar",) + f for f in [
    ("heat-pump-unit", "heat-pump", "technical", 0.6, 1.4, 5.9, 6.7), ("heat-store", "tank", "technical", 0.6, 1.4, 7.0, 7.8), ("ventilation-unit", "other", "technical", 0.6, 1.2, 8.3, 9.3),
    ("storage-shelf-north", "shelf", "storage", 0.4, 0.9, 0.5, 4.2), ("storage-shelf-west", "shelf", "storage", 1.2, 5.6, 0.4, 0.9),
    ("workbench", "desk", "hobby", 9.0, 11.6, 0.4, 1.1), ("hobby-shelf", "shelf", "hobby", 11.4, 11.9, 1.6, 4.0),
    ("cellar-shelf-west", "shelf", "cellar", 12.2, 15.9, 0.4, 0.9), ("cellar-shelf-south", "shelf", "cellar", 15.6, 16.1, 1.4, 5.2)]]

COLUMNS = ([((XB + CAN - 0.25, ZW + CAN - 0.25), (1, 1))] + [((XB + CAN - 0.25, z), (1, 0)) for z in spread(ZW + CAN - 0.25, ZE - CAN + 0.25, 2.7)[1:-1]] + [((XB + CAN - 0.25, ZE - CAN + 0.25), (1, -1))]
           + [((x, ZW + CAN - 0.25), (0, 1)) for x in spread(XB + CAN - 0.25, XS - 0.25, 2.4)[1:]] + [((x, ZE - CAN + 0.25), (0, -1)) for x in spread(XB + CAN - 0.25, XS - 0.25, 2.4)[1:]])
#endregion 🗺️ Plan


def wall_profile(a0, a1, y0, y1, openings, step=None):
    """🪟 The face of a wall as an outer ring with door notches and window holes; `step` (from, top) raises the top from there on."""
    ring = [(a0, y0)]
    holes = []
    for s, e, sill, head in sorted(o[:4] for o in openings):
        if not (s > a0 and e < a1) or head <= y0 or sill >= (y1 if not step or s < step[0] else step[1]):
            continue
        if sill <= y0 + 1e-9:
            ring += [(s, y0), (s, head), (e, head), (e, y0)]
        else:
            holes.append([(s, sill), (e, sill), (e, head), (s, head)])
    ring += [(a1, y0)] + ([(a1, step[1]), (step[0], step[1]), (step[0], y1)] if step else [(a1, y1)]) + [(a0, y1)]
    return ring, holes


def slab_wall(pid, run, lo, hi, a0, a1, y0, y1, openings, mat, step=None, **kw):
    """🧱 A wall plate between two faces `lo` and `hi` across its run with its openings."""
    ring, holes = wall_profile(a0, a1, y0, y1, openings, step)
    if run == "x":
        return prism(pid, "xy", ring, lo, hi, mat, holes, **kw)
    return prism(pid, "yz", [(y, a) for a, y in ring], lo, hi, mat, [[(y, a) for a, y in h] for h in holes], **kw)


def merged(openings):
    """🪟 The openings of a wall as its plates see them: units that stand side by side in one opening are one hole."""
    out = []
    for s, e, sill, head, *_ in sorted(openings):
        if out and abs(out[-1][1] - s) < 1e-9 and out[-1][2:] == (sill, head):
            out[-1] = (out[-1][0], e, sill, head)
        else:
            out.append((s, e, sill, head))
    return out


def depth(wall, d0, d1):
    a, b = wall["face"] - wall["out"] * d0, wall["face"] - wall["out"] * d1
    return min(a, b), max(a, b)


def pane(pid, wall, s, e, y0, y1, d0, d1, mat, **kw):
    lo, hi = depth(wall, d0, d1)
    return box(pid, s, e, y0, y1, lo, hi, mat, **kw) if wall["run"] == "x" else box(pid, lo, hi, y0, y1, s, e, mat, **kw)


def ring_frame(pid, run, lo, hi, s, e, y0, y1, w, mat, sill=True, **kw):
    """🖼️ A frame of width `w` around an opening in a wall plane; without `sill` it is a door frame open at the floor."""
    outer = [(s, y0), (e, y0), (e, y1), (s, y1)]
    inner = [(s + w, y0 + w), (e - w, y0 + w), (e - w, y1 - w), (s + w, y1 - w)]
    ring, holes = (outer, [inner]) if sill else ([(s, y0), (s + w, y0), (s + w, y1 - w), (e - w, y1 - w), (e - w, y0), (e, y0), (e, y1), (s, y1)], [])
    if run == "x":
        return prism(pid, "xy", ring, lo, hi, mat, holes, **kw)
    return prism(pid, "yz", [(y, a) for a, y in ring], lo, hi, mat, [[(y, a) for a, y in h] for h in holes], **kw)


def envelope(lod):
    """🏠 Walls (the render coat `c` thick runs to the outer corners, so no joint shows beside a corner; the wool behind it), glazing, frames, sills and the entrance door of the ground floor."""
    t, out = 0.2, []
    c = {50: 0.02, 100: 0.03, 200: 0.08, 500: t}[lod]
    g = (LOGGIA - 0.1, LOGGIA - 0.052, LOGGIA - 0.004) if lod < 500 else (LOGGIA - 0.2, LOGGIA - 0.1, LOGGIA)
    for wall in walls(t):
        openings, run = wall["openings"], wall["run"]
        holes = merged(openings)
        (s0, s1), (e0, e1) = wall["skin"], wall["ends"]
        coat = (s0 - (t - c if e0 == "b" else 0), s1 + (t - c if e1 == "b" else 0))
        wool = (s0 + (c if e0 == "o" else 0), s1 - (c if e1 == "o" else 0))
        skin = dict(bone="house", role="body", tone=0.86, region=wall["region"], layer="wall-wool", member=50)
        out.append(slab_wall(wall["id"], run, *depth(wall, 0, c), *coat, SLAB_B, wall["top"], holes, "render", wall.get("step"), **skin))
        if c < t:
            out.append(slab_wall(f"{wall['id']}-wool", run, *depth(wall, c, t), *wool, SLAB_B, wall["top"], holes, "insulation", wall.get("step"), hidden=True, **skin))
        for suffix, a0, a1, d0, d1, bone in wall["cores"]:
            out.append(slab_wall(f"{wall['id']}-core{suffix}", run, *depth(wall, d0, d1), a0, a1, 0.75 if lod <= 100 else FFL, CEIL, holes, "concrete", bone=bone, role="body", tone=0.6, hidden=True, member=500, region=wall["region"], layer="wall-concrete"))
        for index, (s, e, sill, head, fill, _) in enumerate(openings):
            small = e - s < 0.5
            name = ("tiny-window-" if small else "") + f"{wall['id'].replace('wall-', '')}-{index + 1}"
            fw = 0.04 if small else 0.06
            bone = bone_of(wall, s)
            unit = dict(bone=bone, region="glazing", layer="glazing-unit")
            glass = dict(role="glazing", tone=0.25, **unit)
            metal = dict(role="detail", tone=0.35, **unit)
            frame = lambda d0, d1, **kw: ring_frame(f"frame-{name}", run, *depth(wall, d0, d1), s, e, sill, head, fw, "frame", **metal, **kw)
            if fill == "open":
                continue
            if lod <= 100 and sill > FFL + 0.1:
                out.append(pane(f"sill-{name}", wall, s, e, sill, sill + 0.04, -0.04, 0.13, "aluminium", **metal))
            if fill == "door":
                if lod <= 100:
                    out.append(frame(0.10, 0.26, sill=False))
                f = fw if lod <= 100 else 0
                out.append(pane(f"door-{name}", wall, s + f, e - f, sill, head - f, 0.13, 0.2 if lod < 500 else 0.23, "oak", bone=bone, role="body", tone=0.45, region="glazing", layer="glazing-unit"))
                continue
            if fill.startswith("slider"):
                mid = (s + e) / 2
                f = fw if lod <= 100 else 0
                if lod <= 100:
                    out.append(frame(0.10, 0.26, member=100))
                d = (0.13, 0.178, 0.226) if lod < 500 else (0.1, 0.2, 0.3)
                out.append(pane(f"glass-{name}-fixed", wall, s + f, mid + 0.05, sill + f, head - f, d[0], d[1], "glass", **glass))
                out.append(pane(f"glass-{name}-sliding", wall, mid - 0.05, e - f, sill + f, head - f, d[1], d[2], "glass", role="glazing", tone=0.25, region="glazing", layer="glazing-unit", bone=fill.split(":")[1], member=500, slides=True))
                continue
            f = fw if lod <= 100 else 0
            if lod <= 100:
                out.append(frame(0.13, 0.20))
            out.append(pane(f"glass-{name}", wall, s + f, e - f, sill + f, head - f, *((0.15, 0.198) if lod < 500 else (0.2, 0.3)), "glass", **glass))
            if fill == "mullioned" and lod <= 100:
                for k, m in enumerate(spread(s, e, FIELD + 0.01)[1:-1]):
                    out.append(pane(f"mullion-{name}-{k + 1}", wall, m - 0.06, m + 0.06, sill + f, head - f, 0.10, 0.26, "frame", **metal))
    back = dict(role="glazing", tone=0.25, region="glazing", layer="glazing-unit")
    mid = (ZE + ZT) / 2
    out.append(box("glass-loggia-fixed", g[0], g[1], FFL, CEIL, ZE + CHEEK, mid + 0.05, "glass", bone="east-cantilever", **back))
    out.append(box("glass-loggia-sliding", g[1], g[2], FFL, CEIL, mid - 0.05, ZT - CHEEK, "glass", bone="loggia-slider", member=500, slides=True, **back))
    plate = 0.012 if lod < 500 else 0.1
    out.append(box("rail-glass-loggia", XE - 0.06 - plate, XE - 0.06, FFL, FFL + 1.1, ZE + CHEEK, ZT - CHEEK, "safety-glass", bone="east-cantilever", role="glazing", tone=0.3, region="pipes", **({"sheet": True} if lod < 500 else {})))
    return out, t


def plates(lod, t):
    """🧇 Floor slabs, roof plates, the parapet with its coping and the soffit of the cantilever."""
    out = []
    floor = [(t, t), (XS - t, t), (XS - t, ZW - t), (XB - t, ZW - t), (XB - t, ZE + t), (XS, ZE + t), (XS, ZT - t), (t, ZT - t)]
    well = [rect(*STAIR_X, *STAIR_Z)]
    f = FASCIA
    edge = [(XS, ZW), (XS, ZW + CAN), (XB + CAN, ZW + CAN), (XB + CAN, ZE - CAN), (XS, ZE - CAN), (XS, ZE)]
    inner = [(XS - f, ZW), (XS - f, ZW + CAN - f), (XB + CAN - f, ZW + CAN - f), (XB + CAN - f, ZE - CAN + f), (XS - f, ZE - CAN + f), (XS - f, ZE)]
    slab = [(t, t), (XS - t, t), (XS - t, ZW)] + inner + [(XS, ZE), (XS, ZT - t), (t, ZT - t)]
    cover = slab[:10] + [(XS, ZE + t), (XE - t, ZE + t), (XE - t, ZT - t), (t, ZT - t)]
    cant = rect(XS, XE - t, ZE + t, ZT - t)
    house, lever = dict(bone="house", role="body"), dict(bone="east-cantilever", role="body")
    roof_layer, wool = dict(region="roof", layer="roof-concrete"), dict(region="roof", layer="roof-wool")
    soffit = dict(region="cantilever-soffit", layer="soffit-concrete")
    if lod <= 100:
        out.append(prism("floor-slab", "zx", floor, SLAB_B, 0.75, "concrete", well, tone=0.6, hidden=True, member=500, **house))
        c = 0.4
        screed = [(c, c), (XS - c, c), (XS - c, ZW - c), (XB - c, ZW - c), (XB - c, ZE + c), (XS, ZE + c), (XS, ZT - c), (c, ZT - c)]
        out.append(prism("floor-build-up", "zx", screed, 0.75, FFL, "screed", well, tone=0.75, hidden=True, **house))
        out.append(prism("cantilever-floor-slab", "zx", cant, SLAB_B, 0.75, "concrete", tone=0.6, hidden=True, member=500, **soffit, **lever))
        out.append(prism("cantilever-floor-build-up", "zx", rect(XS, LOGGIA - 0.1, ZE + c, ZT - c), 0.75, FFL, "screed", tone=0.75, hidden=True, **lever))
        out.append(prism("loggia-threshold", "zx", rect(LOGGIA - 0.1, LOGGIA, ZE + CHEEK, ZT - CHEEK), 0.75, FFL, "insulation", tone=0.86, hidden=True, region="wall-south", layer="wall-wool", **lever))
        out.append(prism("loggia-floor-insulation", "zx", rect(LOGGIA, XE - t, ZE + CHEEK, ZT - CHEEK), 0.75, 0.81, "insulation", tone=0.8, hidden=True, region="cantilever-soffit", layer="soffit-wool", **lever))
        out.append(prism("loggia-deck", "zx", rect(LOGGIA, XE - t, ZE + CHEEK, ZT - CHEEK), 0.81, FFL, "larch", tone=0.55, hidden=True, **lever))
    else:
        out.append(prism("floor-slab", "zx", floor, SLAB_B, FFL, "concrete", well, tone=0.6, hidden=True, member=500, **house))
        out.append(prism("cantilever-floor-slab", "zx", cant, SLAB_B, FFL, "concrete", tone=0.6, hidden=True, member=500, **soffit, **lever))
    out.append(prism("roof-slab", "zx", slab, CEIL, 3.92, "concrete", tone=0.6, member=500, **roof_layer, **house))
    out.append(prism("cantilever-roof-slab", "zx", cant, CEIL, 3.92, "concrete", tone=0.6, hidden=True, member=500, **roof_layer, **lever))
    if lod == 50:
        out.append(prism("roof-insulation", "zx", cover, 3.92, 4.12, "roof-insulation", tone=0.8, **wool, **house))
        out.append(prism("roof-gravel", "zx", cover, 4.12, ROOF, "roof-gravel", tone=0.7, **wool, **house))
    else:
        out.append(prism("roof-build-up", "zx", cover, 3.92, ROOF, "roof-insulation", tone=0.72, **wool, **house))
    out.append(prism("canopy-soffit", "zx", [(XB, ZW)] + inner + [(XB, ZE)], CEIL - 0.08, CEIL, "larch", tone=0.6, region="canopy-soffit", **house))
    out.append(prism("canopy-fascia", "zx", edge + inner[::-1], CEIL - 0.08, ROOF, "render", tone=0.86, region="roof", **house))
    out.append(prism("cantilever-soffit", "zx", rect(XS, XE, ZE, ZT), 0.34, SLAB_B, "render", tone=0.8, region="cantilever-soffit", layer="soffit-wool", **lever))
    p = 0.3
    ring = [(GATE[1], ZT), (XE, ZT), (XE, ZE), (XS, ZE), (XS, ZE - CAN), (XB + CAN, ZE - CAN), (XB + CAN, ZW + CAN), (XS, ZW + CAN), (XS, 0), (0, 0), (0, ZT), (GATE[0], ZT),
            (GATE[0], ZT - p), (BALC_X0 + p, ZT - p), (BALC_X0 + p, ZE + p), (XE - p, ZE + p), (XE - p, ZT - p), (GATE[1], ZT - p)]
    gravel = [(p, p), (XS - p, p), (XS - p, ZW + CAN - p), (XB + CAN - p, ZW + CAN - p), (XB + CAN - p, ZE - CAN + p), (XS - p, ZE - CAN + p), (XS - p, ZE), (BALC_X0, ZE), (BALC_X0, ZT - p), (p, ZT - p)]
    out.append(prism("parapet", "zx", ring, ROOF, PAR, "render", [gravel], tone=0.86, **wool, **house))
    if lod <= 100:
        out.append(prism("parapet-coping", "zx", ring, PAR, PAR + COPING, "aluminium", [gravel], tone=0.5, region="roof", **house))
    return out


def sawtooth(x0, y0, direction, rise, going, count, waist):
    """🪜 The side profile of a flight: `count` risers down from the upper floor edge at (x0, y0), stepping along `direction`, over an inclined soffit."""
    ring = []
    for i in range(count - 1):
        ring += [(x0 + direction * i * going, y0 - (i + 1) * rise), (x0 + direction * (i + 1) * going, y0 - (i + 1) * rise)]
    end = x0 + direction * (count - 1) * going
    return ring + [(end, y0 - count * rise), (end - direction * 0.3, y0 - count * rise), (x0, y0 - rise - waist)]


def ramp(x0, y0, direction, rise, going, count, waist):
    """📐 A flight generalised to its pitch line for the coarse scales."""
    end = x0 + direction * (count - 1) * going
    return [(x0, y0 - rise), (end, y0 - count * rise + rise), (end, y0 - count * rise), (end - direction * 0.35, y0 - count * rise), (x0, y0 - rise - waist)]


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
    """🚪 The cellar box, the plinth, partitions with door leaves and frames, and the stair to the cellar with its handrail."""
    out = []
    house = dict(bone="house", role="body", hidden=True)
    out.append(prism("cellar-walls", "zx", CELLAR, CELLAR_FFL, SLAB_B, "concrete", [CELLAR_IN], tone=0.6, region="plinth", member=500, bone="house", role="body"))
    finish = 0.06 if lod <= 100 else 0.0
    out.append(prism("cellar-slab", "zx", CELLAR, CELLAR_B, CELLAR_FFL - finish, "concrete", tone=0.6, member=500, **house))
    if finish:
        out.append(prism("cellar-floor-finish", "zx", CELLAR_IN, CELLAR_FFL - finish, CELLAR_FFL, "screed", tone=0.75, **house))
    plinth = [(0, ZC), (0, ZT), (XS, ZT), (XS, ZE), (XB, ZE), (XB, ZC), (XB - 0.4, ZC), (XB - 0.4, ZE + 0.4), (XS - 0.4, ZE + 0.4), (XS - 0.4, ZT - 0.4), (0.4, ZT - 0.4), (0.4, ZC)]
    out.append(prism("plinth", "zx", plinth, PLINTH_B, SLAB_B, "concrete", tone=0.6, region="plinth", member=500, bone="house", role="body"))
    if lod == 500:
        return out
    for pid, run, lo, hi, a0, a1, y0, y1, doors in PARTITIONS:
        mat = "concrete" if pid.startswith("cellar") else "plaster"
        out.append(slab_wall(pid, run, lo, hi, a0, a1, y0, y1, [(s, e, y0, y0 + 2.1) for s, e, *_ in doors], mat, tone=0.6 if mat == "concrete" else 0.8, **house))
        for k, (s, e, *_) in enumerate(doors if lod <= 100 else []):
            mid = (lo + hi) / 2
            out.append(ring_frame(f"frame-{pid}-{k + 1}", run, lo - 0.01, hi + 0.01, s, e, y0, y0 + 2.1, 0.04, "oak", sill=False, tone=0.5, **dict(house, role="detail")))
            leaf = (s + 0.04, e - 0.04, y0, y0 + 2.06, mid - 0.02, mid + 0.02)
            out.append(box(f"leaf-{pid}-{k + 1}", *(leaf if run == "x" else (leaf[4], leaf[5], leaf[2], leaf[3], leaf[0], leaf[1])), "oak", tone=0.45, **house))
    flight = (STAIR_X[0], FFL, 1, STAIR_R, STAIR_G, STAIR_N, 0.2)
    out.append(prism("cellar-stair", "xy", sawtooth(*flight) if lod <= 100 else ramp(*flight), *STAIR_Z, "concrete", tone=0.65, **house))
    if lod <= 100:
        rail = [(STAIR_X[0], FFL + 0.9), (STAIR_X[1], CELLAR_FFL + STAIR_R + 0.9), (STAIR_X[1], CELLAR_FFL + STAIR_R + 0.95), (STAIR_X[0], FFL + 0.95)]
        out.append(prism("cellar-stair-handrail", "xy", rail, STAIR_Z[0] + 0.04, STAIR_Z[0] + 0.09, "oak", tone=0.45, **dict(house, role="detail")))
    return out


def veranda(lod):
    """🪵 The larch veranda along the three inner faces of the U with its steps down to the pool terrace."""
    out = []
    site = dict(bone="site", role="body", region="veranda")
    frame = dict(bone="site", role="body")
    strips = [("north", XB, XB + CAN, ZW, ZE, "z"), ("west", XB + CAN, XS, ZW, ZW + CAN, "x"), ("east", XB + CAN, XS, ZE - CAN, ZE, "x"), ("breakfast", *BDECK, "x")]
    for name, x0, x1, z0, z1, along in strips:
        if lod >= 200:
            out.append(box(f"deck-{name}", x0, x1, 0.0, DECK, z0, z1, "larch", tone=0.55, **site))
            continue
        boards = round(((x1 - x0) if along == "z" else (z1 - z0)) / 0.154)
        if lod == 50 and along == "z":
            out.append(box(f"deck-{name}-boards", x0, x0 + 0.148, 0.84, DECK, z0, z1, "larch", tone=0.55, repeat=(boards, (0.154, 0, 0)), boards="x", **site))
            out.append(box(f"deck-{name}-joists", x0, x1, 0.68, 0.84, z0 + 0.02, z0 + 0.08, "larch", tone=0.5, repeat=(int((z1 - z0 - 0.1) / 0.6) + 1, (0, 0, 0.6)), hidden=True, **frame))
        elif lod == 50:
            edge = 0.02 if name == "breakfast" else 0.0
            out.append(box(f"deck-{name}-boards", x0 + edge, x1 - edge, 0.84, DECK, z0, z0 + 0.148, "larch", tone=0.55, repeat=(boards, (0, 0, 0.154)), boards="z", **site))
            out.append(box(f"deck-{name}-joists", x0 + 0.02, x0 + 0.08, 0.68, 0.84, z0, z1, "larch", tone=0.5, repeat=(int((x1 - x0 - 0.1) / 0.6) + 1, (0.6, 0, 0)), hidden=True, **frame))
            if name == "breakfast":
                out += [box(f"deck-{name}-fascia-{k + 1}", x, x + 0.02, 0.68, DECK, z0, z1, "larch", tone=0.5, **frame) for k, x in enumerate((x0, x1 - 0.02))]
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
    previous = 0
    for k in [1, 2, 3, 4] if lod < 500 else [2, 4]:
        a, b = previous * TREAD, k * TREAD
        x, z0, z1 = XB + CAN, ZW + CAN, ZE - CAN
        ring = [(x + a, z0 + a), (XS, z0 + a), (XS, z0 + b), (x + b, z0 + b), (x + b, z1 - b), (XS, z1 - b), (XS, z1 - a), (x + a, z1 - a)]
        out.append(prism(f"deck-step-{k}", "zx", ring, 0.0, DECK - (previous + 1) * RISE, "larch", tone=0.55 - 0.03 * k, **site))
        n, s, e, w = BDECK[0], BDECK[1], BDECK[3], XST_Z[1]
        ring = [(n - a, ZT), (n - b, ZT), (n - b, e + b), (s + b, e + b), (s + b, w), (s + a, w), (s + a, e + a), (n - a, e + a)]
        out.append(prism(f"breakfast-step-{k}", "zx", ring, 0.0, DECK - (previous + 1) * RISE, "larch", tone=0.55 - 0.03 * k, **site))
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
        x = POOL_IN[0][0]
        ring = [(x, POOL_F)] + [p for k in range(4) for p in ((x + 1.2 - 0.3 * k, POOL_F + 0.28 * k), (x + 1.2 - 0.3 * k, POOL_F + 0.28 * (k + 1)))] + [(x, POOL_F + 1.12)]
        out.append(prism("pool-steps", "xy", ring, POOL_IN[0][1], POOL_IN[-1][1], "concrete", tone=0.6, hidden=True, **site))
    return out


def region(plus, minus=()):
    """🧩 The outer ring and the holes of rectilinear regions joined, less other rectilinear regions."""
    xs = sorted({round(p[0], 6) for ring in list(plus) + list(minus) for p in ring})
    zs = sorted({round(p[1], 6) for ring in list(plus) + list(minus) for p in ring})
    cells = lambda rings: {(i, j) for ring in rings for i in range(len(xs) - 1) for s, e in inside(ring, [], 0, (xs[i] + xs[i + 1]) / 2) for j in range(bisect.bisect_left(zs, round(s, 6)), bisect.bisect_left(zs, round(e, 6)))}
    kept = cells(plus) - cells(minus)
    rings = union([[rect(xs[i], xs[i + 1], zs[j], zs[j + 1])] for i, j in sorted(kept)])
    signed = lambda ring: sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))
    outer = [ring for ring in rings if signed(ring) > 0]
    assert len(outer) == 1, len(outer)
    return outer[0], [ring for ring in rings if signed(ring) < 0]


def gravel_strips():
    """🪨 The splash strips of gravel along the outer walls, one ring per connected strip."""
    g = STRIP
    west = [rect(-g, 0, -g, PORCH[0]), rect(-g, XS + g, -g, 0), rect(XS, XS + g, 0, 4.0)]
    east = [rect(-g, 0, PORCH[1], ZT + g), rect(0, BDECK[0] - 1.4, ZT, ZT + g)]
    return [region(west)[0], region(east)[0]]


def terrain(lod):
    """🌱 The plot as a slim site model: one ring of soil round the house without a joint, the strata the cellar and the pool cut inside it, one lawn, the gravel strips along the walls, the entrance path, the paving under the morning terrace and the paved pool terrace of the courtyard."""
    x0, x1, z0, z1 = PLOT
    cut = ["-u", "+u", "-w", "+w"]
    site = dict(bone="site", role="ground", region="terrain", member=500)
    strips, path, feet = gravel_strips(), rect(x0, 0, *PORCH), [rect(*FOOTING), rect(*PIER)]
    lawn, islands = region([rect(*PLOT)], [BASE, BREAKFAST, path] + strips)
    fill = [(0.4, ZC), (0.4, ZT - 0.4), (XS - 0.4, ZT - 0.4), (XS - 0.4, ZE + 0.4), (XB - 0.4, ZE + 0.4), (XB - 0.4, ZC)]
    return ([prism("terrain-soil", "zx", rect(*PLOT), DATUM, -TOP, "soil", [rect(*INNER)], tone=0.5, sectionFaces=cut + ["-v"], **site),
            prism("terrain-bed", "zx", rect(*INNER), DATUM, CELLAR_B, "soil", tone=0.5, sectionFaces=["-v"], hidden=True, **site),
            prism("terrain-subsoil", "zx", rect(*INNER), CELLAR_B, POOL_B, "soil", [CELLAR], tone=0.5, hidden=True, **site),
            prism("terrain-pit", "zx", rect(*INNER), POOL_B, PLINTH_B, "soil", [CELLAR, POOL_OUT], tone=0.5, hidden=True, **site),
            prism("terrain-topsoil", "zx", rect(*INNER), PLINTH_B, -TOP, "soil", [BASE] + feet, tone=0.5, hidden=True, **site),
            prism("terrain-lawn", "zx", lawn, -TOP, 0.0, "lawn", islands, tone=0.78, sectionFaces=cut, **site)]
           + [prism(f"terrain-gravel-{k + 1}", "zx", ring, -TOP, 0.0, "gravel", tone=0.74, **site) for k, ring in enumerate(strips)]
           + [prism("terrain-path", "zx", path, -TOP, 0.0, "paving", tone=0.88, sectionFaces=["-u"], **site),
              prism("terrain-breakfast", "zx", BREAKFAST, -TOP, 0.0, "paving", feet, tone=0.88, **site),
              prism("terrain-courtyard", "zx", TERRACE, PLINTH_B, 0.0, "paving", [POOL_OUT], tone=0.84, **site),
              prism("terrain-fill", "zx", fill, PLINTH_B, SLAB_B, "gravel", tone=0.7, hidden=True, **site)])


def bolts(pid, x, y, z, **kw):
    """🔩 The four anchor bolts of a base plate of 200 mm round (x, z) on top of `y`."""
    return [box(f"{pid}-{k + 1}", x - 0.08, x - 0.06, y, y + 0.02, z + dz - 0.01, z + dz + 0.01, "steel", repeat=(2, (0.14, 0, 0)), **kw) for k, dz in enumerate((-0.07, 0.07))]


def rail_loop(n, whole=False):
    """🩷 The centre line of the balcony railing in plan, from the south post of the stair gate round the cantilever back to its north post, the posts under it (those of the two long sides stand opposite each other) and the glass panels between them (`whole`: one band of glass per straight run, for the scale that draws no posts)."""
    x0, x1, z0, z1, c = BALC_X0 + 0.15, XE - 0.15, ZE + 0.15, ZT - 0.15, RAIL_R
    corners = [((x1 - c, z1 - c), 90, 0), ((x1 - c, z0 + c), 0, -90), ((x0 + c, z0 + c), -90, -180), ((x0 + c, z1 - c), 180, 90)]
    runs = [((GATE[1] + 0.05, z1), (x1 - c, z1)), ((x1, z1 - c), (x1, z0 + c)), ((x1 - c, z0), (x0 + c, z0)), ((x0, z0 + c), (x0, z1 - c)), ((x0 + c, z1), (GATE[0] - 0.05, z1))]
    line, posts, panels = [], [], []
    if whole:
        panels = runs
    for k, (a, b) in enumerate(runs):
        stations = [(x, a[1]) for x in spread(*runs[0][1][:1], runs[0][0][0], 1.5)] + [b] if k == 2 else [(a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s) for s in spread(0, 1, 1.5 / math.dist(a, b))]
        line += [a, b]
        posts += stations
        panels += [] if whole else list(zip(stations, stations[1:]))
        if k < 4:
            centre, a0, a1 = corners[k]
            line += arc_pts(centre, c, a0, a1, n)[1:-1]
            posts += [arc_pts(centre, c, a0, a1, 2)[1]]
    return line, posts, panels


def pipes(lod):
    """🩷 The magenta pipes: the bowed columns of the veranda canopy on their base plates and the railing of the roof balcony with its posts and glass."""
    out = []
    n = 8 if lod <= 100 else 6 if lod == 200 else 4
    steel = dict(role="body", tone=0.3, region="pipes", bone="house")
    for k, (foot, direction) in enumerate(COLUMNS):
        up = 0.02 if lod <= 100 else 0.0
        out.append(pipe(f"column-{k + 1}", bow(foot, DECK + up, CEIL - 0.08, direction, 0.40, n), PIPE_D, "magenta-steel", **steel))
        if lod <= 100:
            out.append(box(f"column-pier-{k + 1}", foot[0] - 0.14, foot[0] + 0.14, 0.0, DECK + up, foot[1] - 0.14, foot[1] + 0.14, "concrete", tone=0.7, bone="house", role="body"))
            out.append(box(f"column-base-{k + 1}", foot[0] - 0.1, foot[0] + 0.1, DECK + up, DECK + up + lod * 0.0004, foot[1] - 0.1, foot[1] + 0.1, "magenta-steel", **dict(steel, role="detail")))
        if lod == 50:
            out += bolts(f"column-bolt-{k + 1}", foot[0], DECK + up + 0.02, foot[1], tone=0.4, bone="house", role="detail")
    line, posts, panels = rail_loop(max(3, n // 2), lod == 500)
    top = PAR + (COPING if lod <= 100 else 0)
    out.append(pipe("rail", [(x, RAIL_Y, z) for x, z in line], PIPE_D, "magenta-steel", **steel))
    for k, (x, z) in enumerate(posts if lod <= 200 else []):
        out.append(pipe(f"rail-post-{k + 1}", [(x, top, z), (x, (top + RAIL_Y) / 2, z), (x, RAIL_Y, z)], PIPE_D, "magenta-steel", **steel))
    glass = dict(role="glazing", tone=0.3, region="pipes", bone="house", **({"sheet": True} if lod < 500 else {}))
    half, gap = (0.006, 0.05) if lod < 500 else (0.055, 0.0)
    for k, (a, b) in enumerate(panels):
        if abs(a[0] - b[0]) < 1e-9:
            out.append(box(f"rail-glass-{k + 1}", a[0] - half, a[0] + half, top, RAIL_Y - 0.04, min(a[1], b[1]) + gap, max(a[1], b[1]) - gap, "safety-glass", **glass))
        else:
            out.append(box(f"rail-glass-{k + 1}", min(a[0], b[0]) + gap, max(a[0], b[0]) - gap, top, RAIL_Y - 0.04, a[1] - half, a[1] + half, "safety-glass", **glass))
    return out


def outside(lod):
    """🚶 The stair to the roof balcony with its landings, pier and railing, the covered entrance with its steps and handrail, the balcony deck and the heat pump."""
    out = []
    house = dict(bone="house", role="body")
    concrete = dict(tone=0.7, region="balcony-stair", **house)
    profile = sawtooth if lod <= 200 else ramp
    out.append(prism("balcony-stair-lower", "xy", profile(XST_MID, XST_HALF, -1, XST_R, XST_G, XST_N[0], 0.2), *XST_Z, "concrete", **concrete))
    out.append(prism("balcony-stair-upper", "xy", profile(XST_TOP, BALCONY, -1, XST_R, XST_G, XST_N[1], 0.2), *XST_Z, "concrete", **concrete))
    out.append(box("balcony-stair-landing", XST_MID, XST_UP, XST_HALF - 0.2, XST_HALF, *XST_Z, "concrete", **concrete))
    out.append(box("balcony-stair-pier", PIER[0], PIER[1], PLINTH_B, XST_HALF - 0.2, PIER[2], PIER[3], "concrete", **concrete) if lod <= 100 else box("balcony-stair-pier", PIER[0], PIER[1], 0.0, XST_HALF - 0.2, *XST_Z, "concrete", **concrete))
    out.append(box("balcony-stair-prop-footing", FOOTING[0], FOOTING[1], PLINTH_B, 0.0, FOOTING[2], FOOTING[3], "concrete", **concrete))
    out.append(box("balcony-stair-footing", XST_X0, XST_X0 + 0.3, 0.0, DECK, *XST_Z, "concrete", **concrete))
    out.append(box("balcony-stair-head", XST_TOP, XST_END, BALCONY - 0.2, BALCONY, *XST_Z, "concrete", **concrete))
    n = 8 if lod <= 100 else 6 if lod == 200 else 4
    steel = dict(role="body", tone=0.3, region="pipes", bone="house")
    out.append(pipe("balcony-stair-prop", bow(PROP, 0.02 if lod <= 100 else 0.0, BALCONY - 0.2, (-1, 0), 0.35, n), PIPE_D, "magenta-steel", **steel))
    z, h, x0 = XST_Z[1] - 0.05, RAIL_Y - BALCONY, XST_X0 + 0.1
    line = [(x0, DECK, z), (x0, DECK + XST_R + h, z), (XST_MID, XST_HALF + h, z), (XST_UP, XST_HALF + XST_R + h, z), (XST_TOP, RAIL_Y, z), (XST_END - 0.05, RAIL_Y, z), (XST_END - 0.05, RAIL_Y, ZT - 0.15)]
    out.append(pipe("balcony-stair-rail", fillet(line, 0.25, 3 if lod <= 200 else 2), PIPE_D, "magenta-steel", **steel))
    out.append(pipe("balcony-stair-post", [(XST_END - 0.05, BALCONY, z), (XST_END - 0.05, (BALCONY + RAIL_Y) / 2, z), (XST_END - 0.05, RAIL_Y, z)], PIPE_D, "magenta-steel", **steel))
    if lod <= 100:
        for k, (x, y, dz) in enumerate([(x0, DECK, 0.0), (XST_END - 0.05, BALCONY, 0.0), (PROP[0], 0.0, -0.15)]):
            out.append(box(f"balcony-stair-base-{k + 1}", x - 0.1, x + 0.1, y, y + lod * 0.0004, z + dz - 0.1, z + dz + (0.05 if y else 0.1), "magenta-steel", **dict(steel, role="detail")))
    if lod == 50:
        out += bolts("balcony-stair-bolt", PROP[0], 0.02, PROP[1], tone=0.4, bone="house", role="detail")
    if lod <= 200:
        glass = dict(role="glazing", tone=0.3, region="pipes", sheet=True, bone="house")
        for k, ((xa, ya, _), (xb, yb, _)) in enumerate(zip(line[1:5], line[2:6])):
            top = lambda x, xa=xa, ya=ya, xb=xb, yb=yb: ya + (yb - ya) * (x - xa) / (xb - xa) - 0.04
            a, b = xa + 0.06, xb - 0.06
            foot = (lambda x: XST_HALF + 0.06) if (xa, xb) == (XST_MID, XST_UP) else (lambda x, top=top: top(x) - h + 0.1)
            out.append(prism(f"balcony-stair-glass-{k + 1}", "xy", [(a, foot(a)), (b, foot(b)), (b, top(b)), (a, top(a))], z - 0.006, z + 0.006, "safety-glass", **glass))
        out.append(box("balcony-stair-glass-5", XST_END - 0.056, XST_END - 0.044, BALCONY + 0.12, RAIL_Y - 0.04, ZT + 0.02, z - 0.08, "safety-glass", **glass))
    deck = dict(role="body", tone=0.55, region="veranda", bone="house")
    span = (BALC_X0 + 0.3, XE - 0.3, ZE + 0.3, ZT - 0.3)
    if lod == 50:
        count = int((span[1] - span[0]) / 0.154)
        out.append(box("balcony-deck", span[0], span[0] + 0.148, ROOF, BALCONY, span[2], span[3], "larch", repeat=(count, ((span[1] - span[0] - 0.148) / (count - 1), 0, 0)), boards="x", **deck))
    elif lod <= 200:
        out.append(box("balcony-deck", span[0], span[1], ROOF, BALCONY, span[2], span[3], "larch", **deck))
    if lod <= 200:
        out.append(box("balcony-threshold", *GATE, ROOF, BALCONY, ZT - 0.3, ZT, "larch", **deck))
    rise = FFL / 5
    ring = [(0.0, 0.0), (-2.7, 0.0)] + ([p for k in range(4) for p in ((-2.7 + 0.3 * k, rise * (k + 1)), (-2.4 + 0.3 * k, rise * (k + 1)))] if lod <= 200 else []) + [(-1.5, FFL), (0.0, FFL)]
    out.append(prism("entrance-steps", "xy", ring, *PORCH, "concrete", tone=0.75, region="balcony-stair", bone="site", role="body"))
    out.append(box("entrance-canopy", -1.6, 0.0, HEAD + 0.1, HEAD + (0.22 if lod < 500 else 0.25), PORCH[0] - 0.2, PORCH[1] + 0.2, "concrete", tone=0.75, region="balcony-stair", **house))
    for k, zr in enumerate((PORCH[1] - 0.1, PORCH[0] + 0.1)):
        out.append(pipe(f"entrance-rail-{k + 1}", fillet([(-2.7, 0.0, zr), (-2.7, rise + 0.95, zr), (-1.5, FFL + 0.95, zr), (-0.25, FFL + 0.95, zr), (-0.25, FFL, zr)], 0.2, 3 if lod <= 200 else 2), PIPE_D, "magenta-steel", **dict(steel, bone="site")))
    out.append(box("heat-pump", -1.0, -0.45, 0.0, 0.85, 13.5, 14.7, "appliance", tone=0.5, region="heat-pump", bone="site", role="body"))
    return out


def furnishing():
    """🛋️ The furniture and equipment of the layout as solids, each on the very footprint the plan draws."""
    out = []
    centre = lambda f: ((f[4] + f[5]) / 2, (f[6] + f[7]) / 2)
    for fit in FITTINGS:
        storey, fid, kind, room, x0, x1, z0, z1 = fit
        y = FFL if storey == "ground-floor" else CELLAR_FFL
        kw = dict(bone="east-cantilever" if room == "loggia" else "house", role="detail", tone=0.8, furniture=True, hidden=room != "loggia")
        part = lambda name, a, b, c, d, lo, hi, mat="furniture", **more: out.append(box(f"furniture-{fid}{name}", a, b, y + lo, y + hi, c, d, mat, **dict(kw, **more)))
        legs = lambda h, w=0.05: [part(f"-legs-{k + 1}", x0 + 0.03, x0 + 0.03 + w, z, z + w, 0.0, h, repeat=(2, (x1 - x0 - 0.06 - w, 0, 0))) for k, z in enumerate((z0 + 0.03, z1 - 0.03 - w))]
        others = [centre(f) for f in FITTINGS if f[0] == storey and f[3] == room and f[2] in ("table", "desk", "other") and f[1] != fid]
        cx, cz = centre(fit)
        tx, tz = min(others, key=lambda c: math.dist(c, (cx, cz))) if others else (cx, cz + 1)
        side = ("x0" if tx > cx else "x1") if abs(tx - cx) > abs(tz - cz) else ("z0" if tz > cz else "z1")
        back = lambda t, lo, hi: part("-back", *{"x0": (x0, x0 + t, z0, z1), "x1": (x1 - t, x1, z0, z1), "z0": (x0, x1, z0, z0 + t), "z1": (x0, x1, z1 - t, z1)}[side], lo, hi)
        if kind == "bed":
            part("", x0, x1, z0, z1, 0.0, 0.3)
            part("-mattress", x0 + 0.02, x1 - 0.02, z0 + 0.02, z1 - 0.02, 0.3, 0.5, "textile")
            n = 2 if x1 - x0 > 1.4 else 1
            part("-pillow", x0 + 0.1, x0 + (x1 - x0) / n - 0.1, z0 + 0.08, z0 + 0.45, 0.5, 0.6, "textile", **({"repeat": (2, ((x1 - x0) / 2, 0, 0))} if n == 2 else {}))
        elif kind in ("wardrobe", "shelf"):
            part("", x0, x1, z0, z1, 0.0, 0.85 if "sideboard" in fid else 2.1)
        elif kind in ("desk", "table") or fid.endswith("-table"):
            h = 0.42 if fid == "coffee-table" else 0.74
            part("", x0, x1, z0, z1, h - 0.04, h)
            legs(h - 0.04)
        elif kind == "chair":
            part("", x0, x1, z0, z1, 0.41, 0.45)
            legs(0.41, 0.04)
            back(0.04, 0.45, 0.85)
        elif kind == "sofa":
            part("", x0, x1, z0, z1 - 0.2, 0.0, 0.42, "textile")
            part("-back", x0, x1, z1 - 0.2, z1, 0.0, 0.8, "textile")
            part("-arms", x0, x0 + 0.2, z0, z1 - 0.2, 0.42, 0.6, "textile", repeat=(2, (x1 - x0 - 0.2, 0, 0)))
        elif kind == "armchair":
            part("", x0, x1, z0, z1, 0.0, 0.42, "textile")
            back(0.15, 0.42, 0.8)
        elif kind in ("kitchen-run", "island"):
            part("", x0, x1, z0, z1, 0.0, 0.86)
            part("-top", x0, x1, z0, z1, 0.86, 0.9, "stone")
        elif kind in ("toilet", "bath", "basin", "shower"):
            lo, hi = {"toilet": (0.0, 0.4), "bath": (0.0, 0.56), "basin": (0.7, 0.86), "shower": (0.0, 0.04)}[kind]
            part("", x0, x1, z0, z1, lo, hi, "ceramic")
        elif kind == "tank":
            out.append(pipe(f"furniture-{fid}", [(cx, y, cz), (cx, y + 0.9, cz), (cx, y + 1.8, cz)], min(x1 - x0, z1 - z0), "appliance", **kw))
        elif fid.endswith("-shaft"):
            part("", x0, x1, z0, z1, 0.0, CEIL - FFL, "plaster")
        else:
            part("", x0, x1, z0, z1, 0.0, {"washer": 0.85, "heat-pump": 1.6}.get(kind, 1.2), "appliance")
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
    base = pid.split("-core")[0].removesuffix("-wool")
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
    return terrain(lod) + interior(lod) + plates(lod, t) + shell + veranda(lod) + pool(lod) + pipes(lod) + outside(lod) + (furnishing() if lod == 50 else [])


#region 🦴 Rig
def T(en, de):
    return {"en": en, "de": de}


def wz(z):
    return z - ZO


LOGGIA_SLIDER = (LOGGIA - 0.028, 2.3, wz((ZE + ZT) / 2 - 0.05))
TURNED = ("loggia-slider", "hall-slider")
ROOM = {room[1]: room for room in ROOMS}


def slider_origin(wall, s, e):
    w = next(w for w in walls() if w["id"] == wall)
    across = w["face"] - w["out"] * 0.202
    return ((s + 3 * e) / 4, 2.1, wz(across)) if w["run"] == "x" else (across, 2.1, wz((s + 3 * e) / 4))


ORIGINS = {"site": (0.0, 0.0, 0.0), "house": (0.0, 0.0, 0.0), "east-cantilever": (XS, 2.3, wz(ZE + 0.1)), "loggia-slider": LOGGIA_SLIDER, "pool-water": (15.0, -0.8, wz(ZO)),
           **{bone: slider_origin(wall, s, e) for bone, (wall, s, e, _, _) in SLIDERS.items()}}
DENSITY = {"concrete": 2500, "render": 1800, "insulation": 120, "screed": 2000, "roof-insulation": 250, "roof-gravel": 1800, "gravel": 1800, "glass": 625, "safety-glass": 2500, "frame": 900, "aluminium": 2700, "steel": 7850,
           "appliance": 180, "oak": 700, "larch": 600, "furniture": 300, "textile": 120, "ceramic": 900, "plaster": 900, "stone": 2600, "magenta-steel": 1668, "soil": 1800, "lawn": 1500, "paving": 2300, "water": 1000}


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


OUTLINED = {500: ("pool-coping", "glass-bar-court-1", "glass-bar-court-2", "glass-bar-court-3")}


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
SECTION_A = 20.25
SECTION_B = 3.15
SECTION_C = 18.75
SECTION_D = 10.45
EDGE = 0.002
TEXT_MM = 1.8
NAME = 2.5 / TEXT_MM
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
HATCH_OF = {"concrete": "concrete", "insulation": "insulation", "roof-insulation": "insulation", "soil": "soil", "lawn": "soil", "gravel": "gravel", "roof-gravel": "gravel", "screed": "screed", "larch": "timber", "oak": "timber"}
POCHE = ("concrete", "render", "insulation", "roof-insulation", "roof-gravel", "screed", "plaster", "stone", "paving", "larch", "oak", "aluminium", "frame")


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


def above(loop, level):
    """✂️ The part of a loop in paper axes (u, height) that stands above a level."""
    out = []
    for a, b in zip(loop, loop[1:] + loop[:1]):
        if a[1] >= level:
            out.append(a)
        if (a[1] >= level) != (b[1] >= level):
            out.append((a[0] + (b[0] - a[0]) * (level - a[1]) / (b[1] - a[1]), level))
    return out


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
        self.across, self.along, self.upright = across, along, False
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

    def solid(self, part, view, loops, cut, pen=None):
        lod, mat = self.lod, part["mat"]
        shape = {"id": ("cut-" if cut else "") + part["id"], "bone": "site" if part["bone"] in ("site", "pool-water") else "house", "role": "body" if part["role"] == "ground" else part["role"], "z": 0, "filled": True,
                 "tone": round(0.55 + 0.45 * part["tone"], 3), "material": mat}
        if cut:
            shape["cut"] = True
            if lod >= 200 and mat in POCHE:
                shape["tone"] = 0.05
            elif mat in HATCH_OF:
                shape["hatch"] = HATCH_OF[mat]
                shape["tone"] = 0.94
                self.hatches.add(HATCH_OF[mat])
            else:
                shape["tone"] = {"plaster": 1.0, "render": 1.0, "aluminium": 0.2, "frame": 0.2, "glass": 0.6, "safety-glass": 0.6, "water": 0.8, "magenta-steel": 0.3}.get(mat, 0.5)
        elif mat == "magenta-steel":
            shape["tone"] = 0.3
        if not cut and part.get("furniture"):
            shape["penMm"] = 0.1
        elif not cut and pen and shape["role"] == "body":
            shape["penMm"] = pen
        if loops[0] == "pipe":
            r = r4(part["d"] / 2)
            shape.update(kind="loft", sections=[{"at": [r4(x), r4(y), r4(wz(z))], "rx": r, "ry": r} for x, y, z in loops[1]])
        else:
            shape.update(geometry_of(view, loops))
            if not cut and not self.fills(part, loops):
                shape["filled"] = False
            elif not cut and self.upright and mat == "glass":
                self.add({**shape, "id": part["id"] + "-room", "role": "body"})
        self.add(shape)

    def fills(self, part, loops):
        """🎨 Whether a seen face is painted as a filled face: not a pipe, not glass seen from above, and not thinner than a pen stroke; a window pane seen upright lies on the dark of its room (`-room`), which closes the view through the house."""
        if loops[0] == "pipe" or part["role"] == "glazing" and not (self.upright and part["mat"] == "glass") or part["id"] in OUTLINED.get(self.lod, ()):
            return False
        us, vs = [p[0] for p in loops[0]], [p[1] for p in loops[0]]
        return min(max(us) - min(us), max(vs) - min(vs)) >= 0.3 * self.mm

    def project(self, parts, view, c, sign, cuts=True, skip=lambda part: False, floor=None):
        """🎞️ Paints what lies behind the plane far to near, then what the plane cuts; with a `floor` only what stands above that level, the outlines the thinner the farther they lie behind the nearest."""
        seen, fronts, self.upright = [], {}, view != "y"
        for part in parts:
            if skip(part):
                continue
            for single in expand(part):
                wall = pierced(single["id"])
                for depth, loops in beyond_of(single, view, c, sign):
                    near = -depth * sign
                    if floor is not None and loops[0] != "pipe":
                        loops = [loop for loop in (above(loop, floor) for loop in loops) if len(loop) > 2 and area(loop) > 1e-9]
                        if not loops:
                            continue
                    if wall and loops[0] != "pipe" and len(loops) > 1:
                        loops = blind(loops)
                        fronts[wall] = max(fronts.get(wall, near), near)
                    seen.append((near, len(seen), single, loops))
        plain = lambda order, part, loops: (round(order[0], 4), part["mat"], part["tone"], part["bone"] in ("site", "pool-water")) if self.fills(part, loops) and not pierced(part["id"]) and part["id"] not in PANE_WALL else None
        front, body = max((item[0] for item in seen), default=0.0), PENS[self.lod]["body"]
        thin = lambda near: None if floor is None or self.lod > 100 or front - near <= 0.6 else max(0.18, round(body * (0.7 if front - near <= 7.0 else 0.5), 2))
        for near, _, single, loops in painted([(*order, part, loops) for order, part, loops in fused([((near, at), part, loops) for near, at, part, loops in seen], plain)], fronts):
            self.solid(single, view, loops, False, thin(near))
        if not cuts:
            return
        sliced = [(0, single, loops) for part in parts if not skip(part) and not part.get("furniture") for single in expand(part) for loops in cut_of(single, view, c)]
        for _, single, loops in fused(sliced, lambda order, part, loops: (part["mat"], part["bone"] in ("site", "pool-water"), part["role"] == "ground")):
            self.solid(single, view, loops, True)

    def chain(self, sid, values, at, turned):
        """📐 A dimension chain in metres: `values` along paper x at paper y `at`, or turned along paper y at paper x `at` with its figures standing on the paper left, readable from the right."""
        values = sorted(values)
        tick = 0.53 * self.mm
        place = (lambda v, o: (at + o, v)) if turned else (lambda v, o: (v, at + o))
        self.line(f"{sid}-line", [place(values[0] - 2 * tick, 0), place(values[-1] + 2 * tick, 0)], pen=0.13)
        for i, v in enumerate(values):
            a, b = place(v, 0), place(v, 0)
            self.line(f"{sid}-tick-{i + 1}", [(a[0] - tick, a[1] - tick), (b[0] + tick, b[1] + tick)], pen=0.25)
        raised = False
        for i, (a, b) in enumerate(zip(values, values[1:])):
            size = b - a
            label = number(size, 2 if self.lod <= 100 or abs(size * 10 - round(size * 10)) > 1e-6 else 1)
            length = len(label["en"]) * 0.55 * TEXT_MM * self.mm
            if size < 2.2 * self.mm:
                raised = False
                continue
            middle, half = (a + b) / 2, length / 2 + 0.8 * self.mm
            for line in self.along if turned else self.across:
                if abs(middle - line) < half and a + half <= (line + half if middle >= line else line - half) <= b - half:
                    middle = line + half if middle >= line else line - half
            raised = length + 1.0 * self.mm > size and not raised
            off = (2.9 if raised else 0.7) * self.mm
            if turned:
                self.text(f"{sid}-value-{i + 1}", label, at + (off if self.flip else -off), middle, turned=True)
            else:
                self.text(f"{sid}-value-{i + 1}", label, middle, at + off)

    def level(self, sid, x, y, anchor="start", at=None, lift=0.0):
        """🔻 A level mark in metres above the finished ground floor (±0); `lift` raises its figure on a leader clear of the mark below."""
        s = 1.2 * self.mm
        self.line(f"{sid}-mark", [(x, y), (x - s, y + s), (x + s, y + s), (x, y)], pen=0.18)
        self.line(f"{sid}-leader", [(x - 2.5 * s, y), (x + 2.5 * s, y)], pen=0.13)
        value = (y if at is None else at) - FFL
        sign = "±" if abs(value) < 5e-4 else "+" if value > 0 else "−"
        label = {language: sign + figure for language, figure in number(abs(value), 2).items()}
        side = (1 if anchor == "start" else -1) * (-1 if self.flip else 1)
        if lift:
            self.line(f"{sid}-spread", [(x + side * 2.5 * s, y), (x + side * 3.5 * s, y + lift + 0.9 * s), (x + side * 8.5 * s, y + lift + 0.9 * s)], pen=0.13)
        self.text(f"{sid}-value", label, x + side * (4.0 if lift else 1.6) * s, y + lift + 1.3 * s, anchor=anchor)

    def north(self, x, y):
        """🧭 The north arrow of a plan, the same on every sheet: a ring of 8 mm, one needle through its centre with one half filled and the N beyond its tip; north is paper left (−x)."""
        r = 4.0 * self.mm
        self.line("north-ring", [(x + r * math.cos(math.radians(15 * i)), y + r * math.sin(math.radians(15 * i))) for i in range(25)], pen=0.18)
        self.line("north-needle-outline", [(x - r, y), (x, y + 0.28 * r), (x + r, y), (x, y - 0.28 * r), (x - r, y)], pen=0.18)
        self.add({"id": "north-needle", "bone": "site", "role": "body", "z": 0, "filled": True, "tone": 0.1, "kind": "poly", "points": [[r4(x - r), r4(y)], [r4(x), r4(y + 0.28 * r)], [r4(x + r), r4(y)]], "closed": True})
        self.text("north-letter", "N", x - r - 0.8 * self.mm, y - 0.35 * 2.5 * self.mm, anchor="end", scale=NAME, bold=True)

    def label(self, sid, text, x, y, size=2.2):
        """🏷️ The name of a terrace or garden field on a masked patch, so no board joint runs through it."""
        w, h = max(len(t) for t in text.values()) * 0.6 * size * self.mm + 1.5 * self.mm, 1.7 * size * self.mm
        self.add({"id": f"{sid}-mask", "bone": "site", "role": "detail", "z": 0, "filled": True, "tone": 1.0, "mask": True, "kind": "poly", "points": [[r4(x + a * w / 2), r4(y + 0.35 * size * self.mm + b * h / 2)] for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], "closed": True})
        self.text(sid, text, x, y, scale=size / TEXT_MM)

    def arrow(self, sid, points, head=True):
        self.line(sid, points, pen=0.18)
        (ax, ay), (bx, by) = points[-2], points[-1]
        length = math.hypot(bx - ax, by - ay)
        ux, uy = (bx - ax) / length, (by - ay) / length
        s = 1.5 * self.mm
        if head:
            self.line(f"{sid}-head", [(bx - s * ux - 0.5 * s * uy, by - s * uy + 0.5 * s * ux), (bx, by), (bx - s * ux + 0.5 * s * uy, by - s * uy - 0.5 * s * ux)], pen=0.18)
        x0, y0 = points[0]
        d = 0.5 * self.mm
        self.add({"id": f"{sid}-start", "bone": "site", "role": "detail", "z": 0, "filled": True, "tone": 0.1, "kind": "poly", "points": [[r4(x0 + d * math.cos(math.radians(30 * i))), r4(y0 + d * math.sin(math.radians(30 * i)))] for i in range(12)], "closed": True})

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
        self.line(f"{sid}-arc", [(hx + r * math.cos(a0 + (a1 - a0) * i / 24), hy + r * math.sin(a0 + (a1 - a0) * i / 24)) for i in range(25)], pen=0.1)


def rectilinear(loops):
    return all(abs(a[0] - b[0]) < 1e-9 or abs(a[1] - b[1]) < 1e-9 for loop in loops for a, b in zip(loop, loop[1:] + loop[:1]))


def union(regions):
    """🧩 The boundary rings of the union of rectilinear regions (each a ring with its holes), so that pieces of one material read as one body without joints."""
    xs = sorted({round(p[0], 6) for loops in regions for loop in loops for p in loop})
    ys = sorted({round(p[1], 6) for loops in regions for loop in loops for p in loop})
    cells = set()
    for loops in regions:
        us = [p[0] for p in loops[0]]
        for i in range(bisect.bisect_left(xs, round(min(us), 6)), bisect.bisect_left(xs, round(max(us), 6))):
            for s, e in inside(loops[0], loops[1:], 0, (xs[i] + xs[i + 1]) / 2):
                cells.update((i, j) for j in range(bisect.bisect_left(ys, round(s, 6)), bisect.bisect_left(ys, round(e, 6))))
    after = {}
    for i, j in cells:
        for (di, dj), a, b in (((0, -1), (i, j), (i + 1, j)), ((1, 0), (i + 1, j), (i + 1, j + 1)), ((0, 1), (i + 1, j + 1), (i, j + 1)), ((-1, 0), (i, j + 1), (i, j))):
            if (i + di, j + dj) not in cells:
                after.setdefault(a, []).append(b)
    rings = []
    while after:
        start = at = next(iter(after))
        ring = []
        while True:
            ring.append(at)
            ends = after[at]
            nxt = ends.pop()
            if not ends:
                del after[at]
            at = nxt
            if at == start:
                break
        pts = [(xs[i], ys[j]) for i, j in ring]
        rings.append([p for k, p in enumerate(pts) if (pts[k - 1][0] == p[0]) != (p[0] == pts[(k + 1) % len(pts)][0])])
    return rings


def fused(items, key):
    """🫧 Items `(order, part, loops)` in order, the rectilinear ones of one key fused into one region at the place of the first."""
    out, groups = [], {}
    for order, part, loops in items:
        k = key(order, part, loops)
        if k is None or loops[0] == "pipe" or not rectilinear(loops):
            out.append([order, part, loops, None])
        elif k in groups:
            groups[k][3].append(loops)
        else:
            groups[k] = [order, part, loops, [loops]]
            out.append(groups[k])
    return [(order, part, union(group) if group and len(group) > 1 else loops) for order, part, loops, group in out]


CROP = {"ground-floor": (-3.2, XE + 3.0, -3.0, BDECK[3] + 1.6), "cellar": (-3.0, XS + 3.0, -3.0, ZC + 3.0)}
INSET = {"toilet": 0.07, "basin": 0.06, "bath": 0.08, "shower": 0.05, "washer": 0.08, "armchair": 0.1, "tank": 0.1, "heat-pump": 0.1}


def surroundings(sheet, storey, before):
    """🌿 The ground round a floor plan: the lawn (the soil at the cellar) under everything, and afterwards four paper masks over its edge, so that it ends without a frame line."""
    x0, x1, z0, z1 = CROP[storey]
    if before:
        sheet.add({"id": "surroundings", "bone": "site", "role": "body", "z": 0, "filled": True, "tone": 0.9, "material": "lawn" if storey == "ground-floor" else "soil", "penMm": 0.1, "kind": "poly",
                   "points": [[r4(x), r4(wz(z))] for x, z in rect(x0 - 0.2, x1 + 0.2, z0 - 0.2, z1 + 0.2)], "closed": True})
        return
    for k, (a, b, c, d) in enumerate(((x0 - 0.4, x0, z0 - 0.4, z1 + 0.4), (x1, x1 + 0.4, z0 - 0.4, z1 + 0.4), (x0 - 0.4, x1 + 0.4, z0 - 0.4, z0), (x0 - 0.4, x1 + 0.4, z1, z1 + 0.4))):
        sheet.add({"id": f"surroundings-mask-{k + 1}", "bone": "site", "role": "detail", "z": 0, "filled": True, "tone": 1.0, "mask": True, "kind": "poly", "points": [[r4(x), r4(wz(z))] for x, z in rect(a, b, c, d)], "closed": True})


def plan_parts(parts, storey):
    """🔪 The solids a floor plan slices: without door leaves and stairs (drawn as symbols) and with the ground only as the paved surfaces inside the crop."""
    out = []
    for part in parts:
        pid = part["id"]
        if part.get("furniture") or pid.startswith(("leaf-", "cellar-stair", "balcony-stair")) or (storey == "cellar" and (part["bone"] != "house" or pid.startswith("terrain"))):
            continue
        if part["role"] == "ground" and pid not in ("terrain-courtyard", "terrain-breakfast", "terrain-path", "terrain-gravel-1", "terrain-gravel-2"):
            continue
        out.append(Part(part, pts=rect(CROP[storey][0], 0, *PORCH)) if pid == "terrain-path" else part)
    return out


def flight(sheet, sid, foot, head, z0, z1, risers, going, below=None, rail=None):
    """🪜 A straight flight along x as a symbol: risers and strings solid up to the cut and dashed above it, the break line, and the walking line from the foot to its arrow, which points up."""
    d = 1 if head > foot else -1
    at = lambda k: foot + d * k * going
    stop = head if below is None or below >= risers - 1 else foot if below < 0 else at(below + 0.5)
    for k in range(risers):
        if below is None or k <= below:
            sheet.line(f"{sid}-riser-{k + 1}", [(at(k), wz(z0)), (at(k), wz(z1))], pen=0.18)
        else:
            sheet.dash(f"{sid}-riser-{k + 1}", [(at(k), wz(z0)), (at(k), wz(z1))])
    for name, z in (("a", z0), ("b", z1)):
        if stop != foot:
            sheet.line(f"{sid}-string-{name}", [(foot, wz(z)), (stop, wz(z))], pen=0.25)
        if stop != head:
            sheet.dash(f"{sid}-string-{name}-above", [(stop, wz(z)), (head, wz(z))])
    mid, w = (z0 + z1) / 2, 0.12
    if rail is not None and stop != foot:
        sheet.line(f"{sid}-handrail", [(foot, wz(rail)), (stop, wz(rail))], pen=0.13)
    if stop not in (foot, head):
        sheet.line(f"{sid}-break", [(stop - w, wz(z0)), (stop - w * 0.3, wz(mid - 0.12)), (stop - w * 1.2, wz(mid - 0.04)), (stop + w * 1.2, wz(mid + 0.04)), (stop + w * 0.3, wz(mid + 0.12)), (stop + w, wz(z1))], pen=0.18)
    if stop != foot:
        sheet.arrow(f"{sid}-walk", [(foot + d * 0.1, wz(mid)), (stop - d * (0.08 if stop == head else 0.35), wz(mid))])


def furniture(sheet, storey):
    """🛋️ The furniture and equipment of a storey as plan symbols, from the very footprints of the layout."""
    for fid, kind, x0, x1, z0, z1 in [(f[1], f[2], *f[4:]) for f in FITTINGS if f[0] == storey]:
        material = "ceramic" if kind in ("toilet", "basin", "bath", "shower") else "appliance" if kind in ("washer", "heat-pump", "tank") or fid == "ventilation-unit" else "plaster" if fid.endswith("-shaft") else "textile" if kind in ("sofa", "armchair", "bed") else "furniture"
        sheet.add({"id": f"fitting-{fid}", "bone": "house", "role": "detail", "z": 0, "filled": True, "tone": 1.0, "material": material, "penMm": 0.1, "kind": "poly", "points": [[r4(x), r4(wz(z))] for x, z in rect(x0, x1, z0, z1)], "closed": True})
        loop = lambda i, j=None: [(x, wz(z)) for x, z in rect(x0 + i, x1 - i, z0 + (i if j is None else j), z1 - i)] + [(x0 + i, wz(z0 + (i if j is None else j)))]
        if kind in INSET:
            sheet.line(f"fitting-{fid}-inner", loop(INSET[kind]), pen=0.1)
        if kind == "bed":
            sheet.line(f"fitting-{fid}-cover", [(x0, wz(z0 + 0.55)), (x1, wz(z0 + 0.55))], pen=0.1)
            for k in range(2 if x1 - x0 > 1.4 else 1):
                w = (x1 - x0) / (2 if x1 - x0 > 1.4 else 1)
                sheet.line(f"fitting-{fid}-pillow-{k + 1}", [(x, wz(z)) for x, z in rect(x0 + k * w + 0.1, x0 + (k + 1) * w - 0.1, z0 + 0.08, z0 + 0.45)] + [(x0 + k * w + 0.1, wz(z0 + 0.08))], pen=0.1)
        elif kind in ("wardrobe", "shower"):
            sheet.line(f"fitting-{fid}-cross", [(x0, wz(z0)), (x1, wz(z1))], pen=0.1)
            if kind == "shower":
                sheet.line(f"fitting-{fid}-cross-2", [(x0, wz(z1)), (x1, wz(z0))], pen=0.1)
        elif kind == "sofa":
            sheet.line(f"fitting-{fid}-back", [(x0, wz(z1 - 0.2)), (x1, wz(z1 - 0.2))], pen=0.1)
            for k, x in enumerate((x0 + 0.2, x1 - 0.2)):
                sheet.line(f"fitting-{fid}-arm-{k + 1}", [(x, wz(z0)), (x, wz(z1 - 0.2))], pen=0.1)
        elif kind == "kitchen-run":
            for name, a, b in (("sink", z0 + 2.4, z0 + 3.4), ("hob", z0 + 4.6, z0 + 5.4)):
                sheet.line(f"fitting-{fid}-{name}", [(x, wz(z)) for x, z in rect(x0 + 0.08, x1 - 0.08, a, b)] + [(x0 + 0.08, wz(a))], pen=0.1)
            sheet.line(f"fitting-{fid}-hob-cross", [(x0 + 0.08, wz(z0 + 4.6)), (x1 - 0.08, wz(z0 + 5.4))], pen=0.1)
            sheet.line(f"fitting-{fid}-fridge", [(x0, wz(z0 + 0.7)), (x1, wz(z0 + 0.7))], pen=0.1)
        elif fid.endswith("-shaft"):
            sheet.line(f"fitting-{fid}-cross", [(x0, wz(z0)), (x1, wz(z1))], pen=0.1)
            sheet.line(f"fitting-{fid}-cross-2", [(x0, wz(z1)), (x1, wz(z0))], pen=0.1)
        elif kind == "shelf":
            a, b = ((x0 + x1) / 2, (x0 + x1) / 2, z0, z1) if z1 - z0 > x1 - x0 else (x0, x1, (z0 + z1) / 2, (z0 + z1) / 2), None
            sheet.line(f"fitting-{fid}-axis", [(a[0], wz(a[2])), (a[1], wz(a[3]))], pen=0.1)


def side_of(room, run, lo, hi):
    """↔️ The face of a partition (run, lo, hi) that looks into a room and the direction into it."""
    k = 1 if run == "x" else 0
    centre = sum(p[k] for p in ROOM[room][5]) / len(ROOM[room][5])
    return (hi, 1) if centre > hi else (lo, -1)


def doors_of(storey):
    """🚪 Every door of a storey: (id, between, run, line position, from, to, into, hinge at the end, height, face, direction of the swing)."""
    base = FFL if storey == "ground-floor" else CELLAR_FFL
    out = []
    for pid, run, lo, hi, a0, a1, y0, y1, doors in PARTITIONS:
        for k, (s, e, a, b, into, hinge) in enumerate(doors if abs(y0 - base) < 1e-9 else []):
            out.append((f"door-{into}" if into != a else f"door-{b}-{a}", (a, b), run, (lo + hi) / 2, s, e, into, hinge == "e", 2.1, *side_of(into, run, lo, hi)))
    if storey == "ground-floor":
        out.append(("door-entrance", ("outside", "hall"), "z", 0.2, *ENTRY, "hall", False, HEAD - FFL, 0.4, 1))
    return out


def plan_notes(sheet, storey):
    """🏷️ Furniture, door swings, stairs, room names with areas, what lies above the cut (dashed), dimension chains, levels and the north arrow of a floor plan."""
    lod, mm = sheet.lod, sheet.mm
    ground = storey == "ground-floor"
    x0, x1, z0, z1 = CROP[storey]
    if lod <= 100:
        furniture(sheet, storey)
    if lod < 500:
        for did, _, run, _, s, e, _, at_end, _, face, d in doors_of(storey):
            h, c, w = (e, s, e - s) if at_end else (s, e, e - s)
            if run == "x":
                sheet.swing(f"swing-{did}", (h, wz(face)), (c, wz(face)), (h, wz(face + d * w)))
            else:
                sheet.swing(f"swing-{did}", (face, wz(h)), (face, wz(c)), (face + d * w, wz(h)))
        flight(sheet, "stair-cellar", STAIR_X[1], STAIR_X[0], *STAIR_Z, STAIR_N, STAIR_G, None if ground else int(1.0 / STAIR_R), STAIR_Z[0] + 0.065)
        sheet.text("stair-cellar-up", T("up", "auf"), STAIR_X[1] + 0.12, wz(STAIR_Z[1]) + 0.6 * mm, anchor="start")
    if ground and lod < 500:
        flight(sheet, "stair-balcony-lower", XST_X0, XST_MID, *XST_Z, XST_N[0], XST_G, int((FFL + 1.0 - DECK) / XST_R), XST_Z[1] - 0.05)
        flight(sheet, "stair-balcony-upper", XST_UP, XST_TOP, *XST_Z, XST_N[1], XST_G, -1)
        sheet.dash("stair-balcony-landing", [(XST_MID, wz(XST_Z[1])), (XST_UP, wz(XST_Z[1]))])
        sheet.dash("stair-balcony-head", [(XST_TOP, wz(XST_Z[1])), (XST_END, wz(XST_Z[1])), (XST_END, wz(XST_Z[0]))])
        sheet.text("stair-balcony-up", T("up", "auf"), XST_X0 - 0.12, wz(XST_Z[1]) + 0.6 * mm, anchor="end")
        for bone, (wall, s, e, _, _) in SLIDERS.items():
            w = next(w for w in walls() if w["id"] == wall)
            c = w["face"] - w["out"] * 0.75
            sheet.arrow(f"slide-{bone}", [(e - 0.2, wz(c)), ((s + e) / 2 - 0.1, wz(c))] if w["run"] == "x" else [(c, wz(e - 0.2)), (c, wz((s + e) / 2 - 0.1))])
        sheet.arrow("slide-loggia", [(LOGGIA - 0.4, wz(ZT - CHEEK - 0.3)), (LOGGIA - 0.4, wz((ZE + ZT) / 2 + 0.2))])
        sheet.arrow("steps-veranda", [(XB + CAN + 4 * TREAD + 0.3, wz(ZO)), (XB + CAN - 0.25, wz(ZO))])
        sheet.arrow("steps-entrance", [(-2.9, wz(ZO)), (-0.3, wz(ZO))])
        sheet.arrow("steps-breakfast", [((BDECK[0] + BDECK[1]) / 2, wz(BDECK[3] + 4 * TREAD + 0.3)), ((BDECK[0] + BDECK[1]) / 2, wz(BDECK[3] - 0.25))])
        sheet.dash("above-canopy", [(XS, wz(ZW + CAN)), (XB + CAN, wz(ZW + CAN)), (XB + CAN, wz(ZE - CAN)), (XS, wz(ZE - CAN))])
        sheet.dash("above-door-canopy", [(0, wz(PORCH[0] - 0.2)), (-1.6, wz(PORCH[0] - 0.2)), (-1.6, wz(PORCH[1] + 0.2)), (0, wz(PORCH[1] + 0.2))])
        for wall in walls() if lod <= 100 else []:
            across = (wall["face"], wall["face"] - wall["out"] * 0.4)
            for k, (s, e, sill, *_) in enumerate(wall["openings"]):
                if sill > FFL + 1.0:
                    loop = [(s, across[0]), (e, across[0]), (e, across[1]), (s, across[1]), (s, across[0])]
                    sheet.dash(f"high-window-{wall['id']}-{k + 1}", [(a, wz(b)) if wall["run"] == "x" else (b, wz(a)) for a, b in loop])
        hidden_pool(sheet)
    for k, (_, rid, en, de, use, ring, (lx, lz), _) in enumerate(room for room in ROOMS if room[0] == storey and lod < 500):
        h = TEXT_MM * mm
        size = number(area(ring), 1, " m²")
        if lod <= 100:
            sheet.text(f"room-{rid}-name", T(en, de), lx, wz(lz) + 0.25 * h, scale=NAME, bold=True)
            sheet.text(f"room-{rid}-area", size, lx, wz(lz) - 1.25 * h)
        else:
            tag = f"0{k + 1:02d}" if ground else f"-{k + 1:02d}"
            sheet.text(f"room-{rid}-number", tag, lx, wz(lz) - 0.35 * h)
            sheet.text(f"legend-{rid}", T(f"{tag}  {en}  {size['en']}", f"{tag}  {de}  {size['de']}"), x0 + 0.5 + 11.0 * (k // 8), wz(z0) - 22 * mm - (k % 8) * 3.2 * mm, anchor="start")
    if ground and lod <= 100:
        sheet.label("label-veranda", T("Veranda", "Veranda"), XB + 1.0, wz(ZO + 3.0))
        sheet.label("label-terrace", T("Terrace", "Terrasse"), 18.9, wz(7.0))
        sheet.label("label-morning-terrace", T("Terrace", "Terrasse"), sum(BDECK[:2]) / 2 - 1.6, wz(ZT + 1.3))
        sheet.label("label-pool", T("Pool", "Pool"), 15.0, wz(11.75))
    sheet.level("level-floor", *((2.9 if sheet.lod < 500 else 2.6, wz(11.75)) if ground else (3.0, wz(5.0))), at=FFL if ground else CELLAR_FFL)
    step, first = 7.0 * mm, 10.0 * mm
    span = lambda wall, most: sorted({v for w in walls() if w["id"] in wall for s, e, *_ in w["openings"] if e - s >= 0.5 for v in (s, e)} | set(most))
    if ground:
        top, left, bottom, right = wz(BDECK[3] + 4 * TREAD) + first, -2.7 - first, wz(-STRIP) - first, 21.0 + first
        if lod <= 200:
            sheet.chain("chain-openings-east", span(("wall-east",), (0, XE)), top, False)
            sheet.chain("chain-openings-north", [wz(v) for v in span(("wall-north",), (0, ZT))], left, True)
            sheet.chain("chain-openings-west", span(("wall-west",), (0, XS)), bottom, False)
            sheet.chain("chain-rooms-x", [0, 0.4, 3.6, 7.1, LOGGIA - 0.1, LOGGIA, XE - 0.2, XE], top + step, False)
            sheet.chain("chain-rooms-z", [wz(v) for v in (0, 0.4, 4.3, 4.4, 5.6, 5.7, 9.5, 9.6, 13.0, 13.1, 15.1, 15.2, ZT - 0.4, ZT)], left - step, True)
            sheet.chain("chain-wings-x", [0, XB, XS], bottom - step, False)
            sheet.chain("chain-wings-z", [wz(v) for v in (0, ZW, ZE, ZT)], right, True)
            top, left = top + 2 * step, left - 2 * step
        sheet.chain("chain-overall-x", [0, XE], top, False)
        sheet.chain("chain-overall-z", [wz(0), wz(ZT)], left, True)
        sheet.north(XE + first + 5 * mm, top - step)
    else:
        top, left = wz(ZC) + first, -first
        if lod <= 200:
            sheet.chain("chain-rooms-x", [0, 0.4, 5.8, 5.9, 11.9, 12.0, XS - 0.4, XS], top, False)
            sheet.chain("chain-rooms-z", [wz(v) for v in (0, 0.4, 4.3, 4.4, 5.6, 5.7, 9.5, 9.6, ZC - 0.4, ZC)], left, True)
            sheet.chain("chain-wings-x", [0, XB, XS], top + step, False)
            sheet.chain("chain-wings-z", [wz(v) for v in (0, ZW, ZC)], left - step, True)
            top, left = top + 2 * step, left - 2 * step
        sheet.chain("chain-overall-x", [0, XS], top, False)
        sheet.chain("chain-overall-z", [wz(0), wz(ZC)], left, True)
        sheet.north(XS + first + 5 * mm, top - step)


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
    step = 7.0 * mm
    top, left = wz(PLOT[3]) + 10.0 * mm, PLOT[0] - 10.0 * mm
    sheet.level("level-roof", 3.4, wz(ZO + 3.0) if site else wz(3.0), at=ROOF)
    if not site:
        sheet.level("level-balcony", LEVEL_AT[0], wz(LEVEL_AT[1]), at=BALCONY)
        sheet.level("level-pool", 14.5, wz(ZO), at=POOL_W)
        sheet.level("level-veranda", XB + 1.0, wz(ZO + 1.2), at=DECK)
        sheet.arrow("stair-balcony-run", [(XST_X0 + 0.1, wz(ZT + 0.5)), (XST_END - 0.3, wz(ZT + 0.5))])
        hidden_pool(sheet)
        if sheet.lod <= 100:
            sheet.label("label-roof-balcony", T("Roof terrace", "Dachterrasse"), BALC_X0 + 4.6, wz(ZT - 3.6))
    sheet.line("plot-boundary", [(PLOT[0], wz(PLOT[2])), (PLOT[1], wz(PLOT[2])), (PLOT[1], wz(PLOT[3])), (PLOT[0], wz(PLOT[3])), (PLOT[0], wz(PLOT[2]))], pen=0.35)
    if site:
        for k, (x, z) in enumerate([(PLOT[0] + 2, PLOT[2] + 2), (PLOT[1] - 3.5, PLOT[3] - 2), (PLOT[0] + 2, PLOT[3] - 2)]):
            sheet.level(f"level-terrain-{k + 1}", x, wz(z), at=0.0)
        sheet.arrow("access", [(PLOT[0] - 1.2, wz(ZO)), (PLOT[0] + 1.8, wz(ZO))])
        sheet.text("house-name", T("Courtyard Pool House", "Patiohaus mit Pool"), XS / 2, wz(-2.5), bold=True)
    sheet.chain("chain-plot-x", [PLOT[0], 0, XS, XE, PLOT[1]], top, False)
    sheet.chain("chain-plot-z", [wz(v) for v in (PLOT[2], 0, ZW, ZE, ZT, PLOT[3])], left, True)
    sheet.north(PLOT[1] + 14 * mm, top)


def upright_notes(sheet, view, levels, cut):
    """📏 Level marks and the height chain of a section or an elevation."""
    mm = sheet.mm
    lo, hi = (PLOT[0], PLOT[1]) if view == "Z" else (wz(PLOT[2]), wz(PLOT[3]))
    if sheet.flip:
        lo, hi, mm = hi, lo, -mm
    figure = None
    for k, y in enumerate(sorted(set(levels))):
        figure = y if figure is None else max(y, figure + 3.4 * sheet.mm)
        sheet.level(f"level-{k + 1}", lo - 10 * mm, y, anchor="end", lift=figure - y)
    if cut:
        sheet.chain("chain-heights", [CELLAR_FFL, FFL, CEIL, PAR], hi + 10 * mm, True)
        sheet.chain("chain-overall", [CELLAR_B, RAIL_Y + PIPE_D / 2], hi + 17 * mm, True)
    else:
        sheet.chain("chain-heights", [0.0, FFL, PAR, RAIL_Y + PIPE_D / 2] if sheet.lod < 500 else [0.0, RAIL_Y + PIPE_D / 2], hi + 10 * mm, True)


def drawings_of(lod, parts):
    """🏛️ The hatches and the architectural drawing set of one scale, sliced out of the very solids of that scale."""
    drawings, used = [], set()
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
    surroundings(sheet, "cellar", True)
    sheet.project(plan_parts(parts, "cellar"), "y", CELLAR_FFL + 1.0, -1)
    surroundings(sheet, "cellar", False)
    plan_notes(sheet, "cellar")
    emit("cellar-plan", "floor-plan", "Cellar floor plan", "Grundriss Keller", "plan", "forward", sheet, (CELLAR_FFL + 1.0, "Cellar", "Keller"), "cellar")
    sheet = Sheet(lod, **lines)
    surroundings(sheet, "ground-floor", True)
    sheet.project(plan_parts(parts, "ground-floor"), "y", FFL + 1.0, -1)
    surroundings(sheet, "ground-floor", False)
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
    for did, letter, view, c, sign, en, de in (("section-a", "A-A", "Z", SECTION_A, 1, "through kitchen, dining and living room, the loggia of the cantilever and the pool", "durch Kochen, Essen, Wohnen, die Loggia der Auskragung und das Becken"),
                                               ("section-b", "B-B", "X", SECTION_B, -1, "through the bedroom wing, the cellar stair, the hall and the kitchen", "durch Schlaftrakt, Kellertreppe, Halle und Küche"),
                                               ("section-c", "C-C", "X", SECTION_C, -1, "through the cantilever and the pool", "durch Auskragung und Becken"),
                                               ("section-d", "D-D", "Z", SECTION_D, 1, "along the cellar stair, through the hall, the veranda and the pool", "längs der Kellertreppe, durch Halle, Veranda und Becken"))[:4 if lod < 500 else 1]:
        sheet = Sheet(lod, along=(FFL + 1.0, CELLAR_FFL + 1.0))
        sheet.project(parts, view, c, sign)
        upright_notes(sheet, view, levels, True)
        emit(did, "section", f"Section {letter}", f"Schnitt {letter}", "elevation" if view == "Z" else "front", "forward", sheet, (wz(c) if view == "Z" else c, letter, letter))
    heights = [FFL, PAR, 0.0, RAIL_Y + PIPE_D / 2]
    for did, view, c, sign, viewpoint, facing, en, de in (("elevation-west", "Z", PLOT[2] + EDGE, 1, "elevation", "forward", "West elevation (bedrooms)", "Ansicht West (Schlafen)"),
                                                          ("elevation-east", "Z", PLOT[3] - EDGE, -1, "elevation", "reverse", "East elevation (garden)", "Ansicht Ost (Garten)"),
                                                          ("elevation-south", "X", PLOT[1] - EDGE, -1, "front", "forward", "South elevation (courtyard)", "Ansicht Süd (Hof)"),
                                                          ("elevation-north", "X", PLOT[0] + EDGE, 1, "front", "reverse", "North elevation (entrance)", "Ansicht Nord (Eingang)")):
        sheet = Sheet(lod, facing == "reverse")
        sheet.project(parts, view, c, sign, cuts=False, skip=lambda part: shown(part) or part["role"] == "ground", floor=0.0)
        u0, u1 = (PLOT[0], PLOT[1]) if view == "Z" else (wz(PLOT[2]), wz(PLOT[3]))
        under = (0.0, XS) if view == "Z" else (wz(0.0), wz(ZC))
        sheet.add({"id": "ground-strip", "bone": "site", "role": "body", "z": 0, "filled": True, "tone": 0.7, "hatch": "soil", "penMm": 0.1, "material": "soil", "kind": "poly", "points": [[u0, -0.4], [u1, -0.4], [u1, -TOP], [u0, -TOP]], "closed": True})
        sheet.add({"id": "ground-lawn", "bone": "site", "role": "body", "z": 0, "filled": True, "tone": 0.9, "penMm": 0.1, "material": "lawn", "kind": "poly", "points": [[u0, -TOP], [u1, -TOP], [u1, 0.0], [u0, 0.0]], "closed": True})
        sheet.hatches.add("soil")
        sheet.line("ground-line", [(u0, 0.0), (u1, 0.0)], pen=PENS[lod]["ground"], role="ground")
        if lod <= 200:
            sheet.dash("cellar-below", [(under[0], -0.4), (under[0], CELLAR_B), (under[1], CELLAR_B), (under[1], -0.4)])
        upright_notes(sheet, view, heights, False)
        emit(did, "elevation", en, de, viewpoint, facing, sheet)
    hatches = [{"id": hid, "title": T(en, de), "pattern": pattern, "angleDeg": angle, "spacingMm": spacing, "penMm": 0.1} for hid, (en, de, pattern, angle, spacing) in HATCHES.items() if hid in used]
    return hatches, drawings
#endregion 🏛️ Drawing set


#region 🌡️ Physics
MATERIALS = [
    ("concrete", "Reinforced concrete C30/37", "Stahlbeton C30/37", 0.9, 0.6, 2.3, 1000, 33e9, 30e6, "en-1992-1-1", "#b9b7b0", None),
    ("render", "White mineral render on the facade insulation", "Weißer mineralischer Putz auf der Fassadendämmung", 0.9, 0.3, 0.87, 1000, None, None, "en-iso-10456", "#efece4", None),
    ("insulation", "Mineral wool facade insulation", "Mineralwolle-Fassadendämmung", 0.9, 0.35, 0.035, 840, None, None, "en-iso-10456", "#e6d28a", None),
    ("screed", "Floor build-up: insulation and cement screed", "Bodenaufbau: Dämmung und Zementestrich", 0.9, 0.6, 0.3, 1000, None, None, "en-iso-10456", "#c9b694", None),
    ("roof-insulation", "Flat roof build-up: insulation and membrane", "Flachdachaufbau: Dämmung und Abdichtung", 0.9, 0.6, 0.04, 1000, None, None, "en-iso-10456", "#a9a79f", None),
    ("roof-gravel", "Roof gravel", "Dachkies", 0.9, 0.65, 2.0, 840, None, None, "en-iso-10456", "#a9a79f", None),
    ("gravel", "Gravel", "Kies", 0.9, 0.65, 2.0, 840, None, None, "en-iso-10456", "#bdb5a4", None),
    ("glass", "Triple glazing unit 48 mm (3 x 4 mm glass, 2 x 18 mm argon), effective density", "Dreifachverglasung 48 mm (3 x 4 mm Glas, 2 x 18 mm Argon), effektive Dichte", 0.84, 0.12, 0.03, 750, 70e9, None, "en-iso-10077-1", "#9fc3cc", 0.35),
    ("safety-glass", "Laminated safety glass 2 x 6 mm", "Verbundsicherheitsglas 2 x 6 mm", 0.84, 0.1, 1.0, 750, 70e9, None, "en-iso-10456", "#b5d6d8", 0.25),
    ("frame", "Thermally broken aluminium window profile, anthracite, effective density", "Thermisch getrenntes Aluminium-Fensterprofil, anthrazit, effektive Dichte", 0.9, 0.8, 5.0, 880, 70e9, None, "en-iso-10077-1", "#3a3f43", None),
    ("aluminium", "Aluminium sheet, anodised: copings and window sills", "Aluminiumblech, eloxiert: Attikaabdeckung und Fensterbänke", 0.8, 0.4, 160, 880, 70e9, 150e6, "en-iso-10456", "#a7abad", None),
    ("steel", "Galvanised steel: anchor bolts", "Verzinkter Stahl: Ankerbolzen", 0.3, 0.5, 50, 450, 210e9, 235e6, "en-iso-10456", "#8d9296", None),
    ("appliance", "Casings of heat pump, store and appliances, effective density", "Gehäuse von Wärmepumpe, Speicher und Geräten, effektive Dichte", 0.85, 0.5, 5.0, 500, None, None, "en-14511", "#6f767b", None),
    ("oak", "Oak, oiled", "Eiche, geölt", 0.9, 0.6, 0.18, 1600, 11e9, None, "en-iso-10456", "#b88a5b", None),
    ("larch", "Larch, untreated", "Lärche, unbehandelt", 0.9, 0.6, 0.13, 1600, 11e9, 24e6, "en-iso-10456", "#c08a56", None),
    ("furniture", "Oak furniture and joinery, effective density of the hollow piece", "Möbel und Einbauten in Eiche, effektive Dichte des hohlen Stücks", 0.9, 0.6, 0.18, 1600, None, None, "en-iso-10456", "#b88a5b", None),
    ("textile", "Upholstery and bedding, effective density", "Polster und Bettzeug, effektive Dichte", 0.9, 0.5, 0.06, 1300, None, None, "en-iso-10456", "#d9d4c7", None),
    ("ceramic", "Sanitary ceramic, effective density of the hollow piece", "Sanitärkeramik, effektive Dichte des hohlen Stücks", 0.9, 0.3, 1.3, 840, None, None, "en-iso-10456", "#f7f7f4", None),
    ("plaster", "Drywall partition with plasterboard, effective density", "Trockenbauwand mit Gipsplatten, effektive Dichte", 0.9, 0.3, 0.25, 1000, None, None, "en-iso-10456", "#ebe8e1", None),
    ("stone", "Natural stone: pool coping and worktops", "Naturstein: Beckenrand und Arbeitsplatten", 0.9, 0.5, 2.8, 1000, None, None, "en-iso-10456", "#d3ccbd", None),
    ("magenta-steel", "Circular hollow section 88.9 x 5.0 mm S355, coated telemagenta RAL 4010, effective density of the solid rod", "Rundrohr 88,9 x 5,0 mm S355, beschichtet Telemagenta RAL 4010, effektive Dichte des Vollstabs", 0.9, 0.7, 50, 450, 210e9, 355e6, "en-10210-2", "#bc4077", None),
    ("soil", "Soil", "Erdreich", 0.92, 0.7, 1.5, 1400, None, None, "en-iso-10456", "#8a7560", None),
    ("lawn", "Lawn on topsoil", "Rasen auf Oberboden", 0.95, 0.75, 1.0, 1800, None, None, "en-iso-10456", "#7f9f5a", None),
    ("paving", "Concrete paving slabs", "Betonplattenbelag", 0.9, 0.6, 1.6, 1000, None, None, "en-iso-10456", "#c4c0b6", None),
    ("water", "Pool water", "Beckenwasser", 0.96, 0.9, 0.6, 4186, None, None, "en-iso-10456", "#4fa9bf", 0.75),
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
    dict(id="wall-wool", title=T("Mineral wool 180 mm with 20 mm render", "Mineralwolle 180 mm mit 20 mm Putz"), kind="insulation", material="insulation", thicknessM=0.2, resistanceM2KW=5.168, heatCapacityJM2K=51000, source="literature", reference="en-iso-10456"),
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
    dict(id="soffit-wool", title=T("Soffit insulation 160 mm, rendered", "Untersichtdämmung 160 mm, verputzt"), kind="insulation", material="insulation", thicknessM=0.16, resistanceM2KW=4.5, heatCapacityJM2K=20000, source="literature", reference="en-iso-10456"),
]

REGIONS = [
    ("wall-north", "North facade", "Nordfassade", "wall", "conditioned", "render", "vertical-plate", 0.5, 3.6, WALL_LAYERS, 36000, 0.25),
    ("wall-south", "South-facing walls", "Südwände", "wall", "conditioned", "render", "vertical-plate", 0.5, 3.6, WALL_LAYERS, 36000, 0.9),
    ("wall-east", "East-facing walls", "Ostwände", "wall", "conditioned", "render", "vertical-plate", 0.5, 3.6, WALL_LAYERS, 36000, 0.5),
    ("wall-west", "West-facing walls", "Westwände", "wall", "conditioned", "render", "vertical-plate", 0.5, 3.6, WALL_LAYERS, 36000, 0.5),
    ("glazing", "Triple glazing, frames and entrance door", "Dreifachverglasung, Rahmen und Haustür", "glazing", "conditioned", "glass", "vertical-plate", 0.5, 2.6, GLASS_LAYERS, 22500, 0.6),
    ("roof", "Flat roof, parapets and roof balcony", "Flachdach, Attika und Dachbalkon", "surface", "conditioned", "roof-insulation", "horizontal-plate-up", 1.0, 15.0, ROOF_LAYERS, 60000, 1.0),
    ("canopy-soffit", "Larch soffit of the veranda canopy with the recessed lighting", "Lärchenuntersicht des Verandadachs mit der Einbaubeleuchtung", "lamp", "passive", "larch", "horizontal-plate-down", 0.0, 2.0, [], 40000, 0.0),
    ("cantilever-soffit", "Insulated soffit of the cantilever over the pool", "Gedämmte Untersicht der Auskragung über dem Pool", "wall", "conditioned", "render", "horizontal-plate-down", 0.0, 4.0, SOFFIT_LAYERS, 20000, 0.0),
    ("plinth", "Concrete plinth and cellar walls", "Betonsockel und Kellerwände", "surface", "passive", "concrete", "vertical-plate", 0.3, 0.5, [], 500000, 0.4),
    ("terrain", "Lawn, path, courtyard gravel and pool coping", "Rasen, Weg, Hofkies und Beckenrand", "surface", "passive", "lawn", "horizontal-plate-up", 0.9, 30.0, [], 300000, 0.85),
    ("pool-water", "Pool water with its circulation pump", "Beckenwasser mit seiner Umwälzpumpe", "water", "passive", "water", "horizontal-plate-up", 0.8, 3.0, [], 5860000, 0.7),
    ("veranda", "Larch veranda and steps", "Lärchenveranda und Stufen", "surface", "passive", "larch", "horizontal-plate-up", 0.4, 2.0, [], 30000, 0.35),
    ("pipes", "Magenta pipes and railing glass", "Magenta Rohre und Geländerglas", "surface", "passive", "magenta-steel", "cylinder", 0.6, 0.089, [], 20000, 0.7),
    ("balcony-stair", "Exterior concrete: roof stair, entrance steps and door canopy", "Sichtbeton außen: Dachtreppe, Eingangsstufen und Vordach", "surface", "passive", "concrete", "vertical-plate", 0.6, 1.0, [], 400000, 0.6),
    ("heat-pump", "Air-to-water heat pump, outdoor unit", "Luft-Wasser-Wärmepumpe, Außeneinheit", "surface", "passive", "appliance", "vertical-plate", 0.5, 1.0, [], 20000, 0.2),
]
RATED = {"heat-pump": 3000, "pool-water": 750, "canopy-soffit": 600}
AREAS = {"wall-north": 88.0, "wall-south": 55.0, "wall-east": 110.2, "wall-west": 110.2, "glazing": 135.1, "roof": 478.3, "canopy-soffit": 51.8, "cantilever-soffit": 44.0, "plinth": 442.5, "terrain": 2602.5, "pool-water": 149.2, "veranda": 303.9, "pipes": 86.9, "balcony-stair": 54.3, "heat-pump": 4.8}
EXPOSED = {"wall-north": 0.8, "wall-south": 0.67, "wall-east": 0.77, "wall-west": 0.81, "glazing": 0.9, "roof": 0.78, "canopy-soffit": 0.96, "cantilever-soffit": 0.87, "plinth": 0.19, "terrain": 0.46, "pool-water": 0.31, "veranda": 0.72, "pipes": 0.99, "balcony-stair": 0.86, "heat-pump": 0.88}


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
        if part["role"] == "ground":
            continue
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
    slide = lambda bid: bone(bid, "house", *SLIDERS[bid][3:], ORIGINS[bid], TRAVEL[bid], {"type": "prismatic", "axisDeg": 0, "minM": -TRAVEL[bid], "maxM": 0}, "point")

    def turned(bid, parent, en, de, travel):
        origin = ORIGINS[bid]
        return [{"id": bid.replace("slider", "track"), "parent": parent, "title": T(f"Track of the {en}", f"Schiene: {de}"), **dict(zip("xyz", (r4(a - b) for a, b in zip(origin, ORIGINS[parent])))), "angleDeg": 0, "abductionDeg": 90, "lengthM": 0, "joint": fixed},
                {"id": bid, "parent": bid.replace("slider", "track"), "title": T(en[0].upper() + en[1:], de), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -travel, "maxM": 0},
                 "mass": {"kg": round(mass[bid][0], 1), "comX": r4(mass[bid][3] - origin[2]), "comY": r4(mass[bid][2] - origin[1]), "distribution": "point", "source": "authored-estimate", "reference": "en-1991-1-1"}}]
    return {"kind": "structural", "root": "site", "bones": [
        bone("site", None, "Site: terrain, pool shell, veranda and morning terrace (fixed root)", "Grundstück: Gelände, Becken, Veranda und Morgenterrasse (feste Wurzel)", ORIGINS["site"], 0, fixed, "point"),
        bone("house", "site", "House on its cellar and plinth (fixed)", "Haus auf Keller und Sockel (fest)", ORIGINS["house"], 0, fixed, "point"),
        lever,
        *[slide(bid) for bid in SLIDERS if bid not in TURNED],
        *turned("hall-slider", "house", "sliding glass panel of the entrance hall to the veranda", "Glasschiebeflügel der Eingangshalle zur Veranda", TRAVEL["hall-slider"]),
        *turned("loggia-slider", "east-cantilever", "sliding glass leaf of the living room to the loggia", "Glasschiebeflügel des Wohnraums zur Loggia", LOGGIA_TRAVEL),
        bone("pool-water", "site", "Pool water", "Beckenwasser", ORIGINS["pool-water"], 8.0, fixed, "point"),
    ]}


TRAVEL = {bid: round((e - s) / 2 - 0.05, 3) for bid, (_, s, e, _, _) in SLIDERS.items()}
OPEN = {**{bid: {"dx": -travel} for bid, travel in TRAVEL.items()}, "loggia-slider": {"dx": -LOGGIA_TRAVEL}}
SHUT = {bid: {"dx": 0} for bid in OPEN}
FLOORS_M2 = round(sum(area(room[5]) for room in ROOMS if room[0] == "ground-floor") - (XE - XS) * (ZT - ZE - 0.8))
BALCONY_M2 = round((XS - BALC_X0 - 0.3) * (ZT - ZE - 0.6))
ROOF_M2 = round(area(ROOF_OUTLINE) - (XE - XS) * (ZT - ZE))
ANCHORS = [
    {"id": "bed", "bone": "site", "x": 9.5, "y": DATUM, "z": 0.0, "kind": "support", "title": T("Bed of the site model, fixed", "Sohle des Geländemodells, eingespannt"), "support": "fixed"},
    {"id": "house-centre", "bone": "house", "x": XS / 2, "y": ROOF, "z": 0.0, "kind": "load", "title": T("Resultant of the loads on the supported house", "Resultierende der Lasten auf dem gestützten Haus")},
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
              load("house-live", "live", f"Floors 2.0 kN/m² on {FLOORS_M2} m² and balcony 4.0 kN/m² on {BALCONY_M2} m²", f"Böden 2,0 kN/m² auf {FLOORS_M2} m² und Balkon 4,0 kN/m² auf {BALCONY_M2} m²", "en-1991-1-1", fy=-(2000 * FLOORS_M2 + 4000 * BALCONY_M2))]),
        pose("snow", "Snow", "Schnee", "Snow of EN 1991-1-3 on the flat roof, 1.0 kN/m² as an illustrative lowland value, under an overcast sky.", "Schnee nach EN 1991-1-3 auf dem Flachdach, 1,0 kN/m² als beispielhafter Flachlandwert, unter bedecktem Himmel.", {},
             [load("cantilever-snow", "snow", "Snow 1.0 kN/m² on the cantilever roof", "Schnee 1,0 kN/m² auf dem Dach der Auskragung", "en-1991-1-3", wy=SNOW_LEVER),
              load("house-snow", "snow", f"Snow 1.0 kN/m² on {ROOF_M2} m² of roof", f"Schnee 1,0 kN/m² auf {ROOF_M2} m² Dach", "en-1991-1-3", fy=-1000 * ROOF_M2)], sun=0.0),
        pose("wind", "Wind", "Wind", "Wind of EN 1991-1-4 from the east, an illustrative peak pressure of 0.6 kN/m² on the east facade.", "Wind nach EN 1991-1-4 aus Osten, beispielhafter Spitzendruck 0,6 kN/m² auf der Ostfassade.", {},
             [load("cantilever-wind", "wind", "Wind 0.6 kN/m² on the east wall of the cantilever", "Wind 0,6 kN/m² auf die Ostwand der Auskragung", "en-1991-1-4", wy=-1.0, wz_=WIND_LEVER),
              load("house-wind", "wind", "Wind 0.6 kN/m² on 16.5 m of east facade", "Wind 0,6 kN/m² auf 16,5 m Ostfassade", "en-1991-1-4", fz=WIND_LEVER * XS)], sun=0.6),
        pose("glazing-open", "Glazing open", "Verglasung offen", "The sliding panels of the hall, the bedroom gallery, the master bedroom and the living room stand open to the veranda, the panels of dining and living room to the morning terrace and the living room leaf to the loggia.", "Die Schiebeflügel von Halle, Schlafgalerie, Elternzimmer und Wohnraum stehen zur Veranda offen, die Flügel von Essplatz und Wohnraum zur Morgenterrasse und der Flügel des Wohnraums zur Loggia.",
             OPEN, []),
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
        {"id": "doors-open", "title": T("Sliding panels open", "Schiebeflügel öffnen"), "description": T("The glass panels to the veranda slide 1.45 m (hall 1.18 m), those to the morning terrace 1.25 m and 0.85 m and the loggia leaf of the living room 2.4 m along their tracks behind the fixed panes and close again.", "Die Glasflügel zur Veranda gleiten 1,45 m (Halle 1,18 m), die zur Morgenterrasse 1,25 m und 0,85 m und der Loggiaflügel des Wohnraums 2,4 m in ihren Schienen hinter die Festverglasung und schließen wieder."),
         "durationS": 8, "fps": 30, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "glazing-open", "ease": "smooth", "bones": SHUT}, {"t": 4, "pose": "glazing-open", "ease": "smooth"}, {"t": 8, "pose": "glazing-open", "ease": "smooth", "bones": SHUT}],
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
        "omitted": T("Furniture and sanitary fittings appear in the floor plans of the drawing set only, where the door leaves, solids at 1:50 and 1:100, are drawn open with their swing and the stairs as symbols with break line and walking line; interior parts hidden by the envelope are not drawn in the three standard views.", "Möbel und Sanitärobjekte erscheinen nur in den Grundrissen des Plansatzes, wo die Türblätter, bei 1:50 und 1:100 Körper, offen mit ihrem Aufschlag und die Treppen als Symbole mit Bruchlinie und Lauflinie gezeichnet sind; vom Gebäude verdeckte Innenteile werden in den drei Standardansichten nicht gezeichnet."),
        "thinElements": T("Pipes of 89 mm and the 12 mm railing glass keep their true size; at 1:500 a pipe is 0.18 mm on paper, a single stroke.", "Rohre von 89 mm und das 12-mm-Geländerglas behalten ihre wahre Größe; bei 1:500 ist ein Rohr 0,18 mm auf dem Papier, ein einzelner Strich."),
        "hatching": T("Cut concrete, insulation and ground are hatched in the plans and sections of the drawing set; the standard views are unhatched tone drawings.", "Geschnittener Beton, Dämmung und Erdreich sind in Grundrissen und Schnitten des Plansatzes schraffiert; die Standardansichten sind unschraffierte Tonzeichnungen."),
        "styles": T("Realistic; the pipes carry the dark tone of telemagenta RAL 4010.", "Realistisch; die Rohre tragen den dunklen Ton von Telemagenta RAL 4010."),
        "overlays": T("Thermal regions follow the orientation of the walls; force and moment diagrams lie on the cantilever bone in the side elevation.", "Die Wärmeregionen folgen der Orientierung der Wände; Kraft- und Momentenverläufe liegen in der Seitenansicht auf dem Knochen der Auskragung."),
    }


VOLUME_DECISIONS = {
    50: ("Smallest feature 7.5 mm: walls as 200 mm insulated skin over a 200 mm concrete core, 60 mm window frames around 48 mm triple glazing, roof as slab, insulation and gravel, 148 mm deck boards with 6 mm joints, joists, bearers and sleepers of the veranda, every step of both stairs, base plates with their bolts, and the furniture of the plan.",
         "Kleinstes Merkmal 7,5 mm: Wände als 200-mm-Dämmschale vor 200-mm-Betonkern, 60-mm-Fensterrahmen um 48-mm-Dreifachverglasung, Dach als Decke, Dämmung und Kies, 148-mm-Dielen mit 6-mm-Fugen, Rost, Unterzüge und Schwellen der Veranda, jede Stufe beider Treppen, Fussplatten mit ihren Bolzen und die Möbel des Grundrisses."),
    100: ("Smallest feature 15 mm: boards are one 30 mm plate per deck, joists one layer, roof insulation and gravel one build-up; skin, core, frames and steps stay.",
          "Kleinstes Merkmal 15 mm: die Dielen sind eine 30-mm-Platte je Deck, der Rost eine Lage, Dachdämmung und Kies ein Aufbau; Schale, Kern, Rahmen und Stufen bleiben."),
    200: ("Smallest feature 30 mm: skin and core of the walls stay 200 mm plates, the floor is one plate without build-up, glass stands without frames, the veranda is three blocks, the cellar stair a ramp; partitions of 100 mm and the 89 mm pipes stay true. The structure drops the lawn and the path.",
          "Kleinstes Merkmal 30 mm: Schale und Kern der Wände bleiben 200-mm-Scheiben, der Boden ist eine Platte ohne Aufbau, Glas steht ohne Rahmen, die Veranda sind drei Blöcke, die Kellertreppe eine Rampe; 100-mm-Trennwände und die 89-mm-Rohre bleiben wahr. Das Tragwerk lässt Rasen und Weg weg."),
    500: ("Smallest feature 75 mm: every opening, the tiny 400 mm windows included, is a 200 mm recess with 100 mm glass; partitions, frames, mullions and balcony boards are left out, the veranda steps are merged in pairs, the balcony stair is a ramp, the coping 80 mm. The structure drops the topsoil, the courtyard gravel and the fill.",
          "Kleinstes Merkmal 75 mm: jede Öffnung, auch die kleinen 400-mm-Fenster, ist eine 200-mm-Nische mit 100-mm-Glas; Trennwände, Rahmen, Pfosten und Balkondielen entfallen, die Verandastufen sind paarweise zusammengefasst, die Balkontreppe ist eine Rampe, der Beckenrand 80 mm. Das Tragwerk lässt Oberboden, Hofkies und Auffüllung weg."),
}


MEMBER_MAX = {"terrain-lawn": 100, "terrain-path": 100, "terrain-breakfast": 100, "terrain-gravel-1": 100, "terrain-gravel-2": 100, "terrain-courtyard": 200, "terrain-fill": 200, "terrain-topsoil": 200}


def volume_of_scale(parts, lod):
    thermal = [dict({"id": "th-" + p["id"], "of": p["id"], "region": p["region"]}, **({"layer": p["layer"]} if p.get("layer") else {})) for p in parts if p.get("region")]
    structure = [{"id": "m-" + p["id"], "of": p["id"], "member": p["bone"], "part": "member"} for p in parts if p.get("member") and lod <= MEMBER_MAX.get(p["id"], p["member"]) and p["id"] != "terrain-bed"]
    structure.append({"id": "support-bed", "of": "terrain-bed", "member": "site", "part": "support", "anchor": "bed"})
    return {"status": "authored", "denominator": lod, "body": [solid_of(p) for p in parts], "thermal": thermal, "structure": structure, "decisions": [T(*VOLUME_DECISIONS[lod])]}


def layout_of(storey):
    """🗺️ The machine-readable floor plan of a storey in the frame of the plan drawings, from the very numbers the solids and the drawings use."""
    pt = lambda x, z: [r4(x), r4(wz(z))]
    turn = lambda ring: ring if sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1])) > 0 else ring[::-1]
    along = lambda run, c, s, e: [pt(s, c), pt(e, c)] if run == "x" else [pt(c, s), pt(c, e)]
    rooms = [dict({"id": rid, "title": T(en, de), "use": use, "outline": [pt(*p) for p in turn(ring)], "areaM2": round(area(ring), 2)}, **({"ensuiteOf": of} if of else {})) for level, rid, en, de, use, ring, _, of in ROOMS if level == storey]
    openings = []
    for wall in walls() if storey == "ground-floor" else []:
        for k, (s, e, sill, head, fill, room) in enumerate(wall["openings"]):
            if fill in ("open", "door"):
                continue
            kind = "sliding" if fill.startswith("slider") else "window"
            reach = [p[0 if wall["run"] == "x" else 1] for p in ROOM[room][5]]
            s, e = max(s, min(reach)), min(e, max(reach))
            openings.append({"id": f"{kind}-{wall['id'].replace('wall-', '')}-{k + 1}", "kind": kind, "between": [room, "outside"], "line": along(wall["run"], wall["face"] - wall["out"] * 0.2, s, e), "headM": r4(head - FFL), "sillM": r4(sill - FFL)})
    for oid, kind, a, b, run, c, s, e in PASSAGES if storey == "ground-floor" else []:
        openings.append({"id": oid, "kind": kind, "between": [a, b], "line": along(run, c, s, e), "headM": CEIL - FFL})
    for did, between, run, c, s, e, into, at_end, height, _, _ in doors_of(storey):
        openings.append({"id": did, "kind": "door", "between": list(between), "line": along(run, c, s, e), "headM": r4(height), "swing": {"hinge": "end" if at_end else "start", "into": into}})
    fixtures = [{"id": fid, "kind": kind, "room": room, "outline": [pt(*p) for p in rect(x0, x1, z0, z1)]} for level, fid, kind, room, x0, x1, z0, z1 in FITTINGS if level == storey]
    return {"rooms": rooms, "openings": openings, "fixtures": fixtures}


PASSAGES = [("passage-hall-dining", "passage", "hall", "dining", "x", 13.0, 5.0, 7.1), ("passage-kitchen-dining", "passage", "kitchen", "dining", "z", 3.6, 15.2, 22.6), ("passage-dining-living", "passage", "dining", "living", "z", 7.1, 17.9, 22.6),
            ("sliding-living-loggia", "sliding", "living", "loggia", "z", LOGGIA - 0.05, 17.9, 22.6)]


def building_of():
    flight = [[r4(x), r4(wz(z))] for x, z in rect(*STAIR_X, *STAIR_Z)]
    return {
        "site": {"terrain": "plain", "access": "garden", "slopePercent": 0, "terrainSolids": [part["id"] for part in terrain(50)]},
        "storeys": [{"id": "cellar", "title": T("Cellar", "Keller"), "floorLevelM": CELLAR_FFL, "heightM": 2.6, "belowGrade": True, "layout": layout_of("cellar")},
                    {"id": "ground-floor", "title": T("Ground floor", "Erdgeschoss"), "floorLevelM": FFL, "heightM": 2.8, "belowGrade": False, "layout": layout_of("ground-floor")}],
        "stairs": [{"id": "cellar-stair", "from": {"storey": "cellar", "room": "cellar-corridor"}, "to": {"storey": "ground-floor", "room": "hall"}, "outline": flight, "widthM": STAIR_Z[1] - STAIR_Z[0], "risers": STAIR_N, "riseM": r4(STAIR_R), "goingM": STAIR_G, "well": flight}],
        "cantilevers": [{"id": "east-cantilever", "storey": "ground-floor", "spanM": SPAN, "structure": "bridge-wall", "roof": "balcony"}],
        "pipes": [{"id": "canopy-columns", "role": "column", "colour": T("telemagenta", "Telemagenta"), "ral": "RAL 4010", "outerDiameterM": PIPE_D},
                  {"id": "balcony-railing", "role": "railing", "colour": T("telemagenta", "Telemagenta"), "ral": "RAL 4010", "outerDiameterM": PIPE_D}],
        "features": ["cellar", "pool", "veranda", "roof-balcony", "loggia"],
        "grossFloorAreaM2": round(area([(0, 0), (XS, 0), (XS, ZW), (XB, ZW), (XB, ZE), (XE, ZE), (XE, ZT), (0, ZT)]) + area(CELLAR)),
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
        "summary": T("A single-storey U-shaped house of 23 x 20.5 m around a courtyard with an L-shaped lap pool: entrance hall, kitchen and dining in the bar, the bedrooms in the west arm, the living room in the east arm, which cantilevers 4 m over the pool end on its two storey-high wall beams and ends in a loggia; a larch veranda under a canopy on ten bowed telemagenta pipes follows the three inner faces and steps down to the water, a stair from the morning terrace in front of dining and living room leads to the roof terrace with its magenta pipe railing, and a cellar lies under the west arm and the hall; modelled with its 33 x 33.5 m plot.",
                     "Ein eingeschossiges U-förmiges Haus von 23 x 20,5 m um einen Hof mit L-förmigem Schwimmbecken: Eingangshalle, Kochen und Essen im Riegel, die Schlafzimmer im Westflügel, der Wohnraum im Ostflügel, der auf zwei geschosshohen Wandscheiben 4 m über das Beckenende auskragt und in einer Loggia endet; eine Lärchenveranda unter einem Vordach auf zehn gebogenen telemagenta Rohren folgt den drei Innenseiten und stuft sich zum Wasser ab, eine Treppe von der Morgenterrasse vor Ess- und Wohnraum führt auf die Dachterrasse mit magenta Rohrgeländer, und unter Westflügel und Halle liegt ein Keller; modelliert mit seinem Grundstück von 33 x 33,5 m."),
        "tags": [{"id": tid, "title": T(en, de)} for tid, en, de in tags],
        "provenance": {"author": "Semio staffage house authors (06)", "method": "handcrafted", "created": "2026-12-10", "references": [{"id": rid, "citation": text} for rid, text in REFERENCES],
                       "notes": T("Origin at the foot of the north facade in the axis of the entrance door, x to the south, z to the east; finished ground floor at +0.90 m (the ±0.00 of the drawings), cellar floor at -2.10 m, roof at +4.15 m, parapet +4.45 m, railing +5.30 m, terrain datum -2.90 m, 0.5 m below the cellar slab. The dimensions are those of the site model, the house together with its 33 x 33.5 x 2.9 m terrain block; the mass counts the building, the pool shell and the veranda, not the soil of that block.",
                                  "Ursprung am Fuß der Nordfassade in der Achse der Haustür, x nach Süden, z nach Osten; Fertigfußboden Erdgeschoss auf +0,90 m (±0,00 der Pläne), Kellerboden auf -2,10 m, Dach +4,15 m, Attika +4,45 m, Geländer +5,30 m, Geländesohle -2,90 m, 0,5 m unter der Kellersohle. Die Abmessungen sind die des Geländemodells, also des Hauses mit seinem Geländeblock von 33 x 33,5 x 2,9 m; die Masse zählt Gebäude, Becken und Veranda, nicht das Erdreich dieses Blocks.")},
        "dimensions": {"heightM": round(height, 3), "widthM": PLOT[1] - PLOT[0], "depthM": PLOT[3] - PLOT[2], "massKg": round(sum(round(m[0], 1) for m in mass.values()), 1)},
        "materials": [dict({"id": mid, "title": T(en, de), "emissivity": e, "solarAbsorptivity": a, "densityKgM3": DENSITY[mid], "conductivityWmK": k, "specificHeatJKgK": c}, **({"elasticModulusPa": em} if em else {}), **({"strengthPa": st} if st else {}), colour=colour, **({"opacity": opacity} if opacity else {}), source="literature", reference=ref)
                      for mid, en, de, e, a, k, c, em, st, ref, colour, opacity in MATERIALS],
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
                      "assumptions": [T("The 4 m cantilever of the east arm is a storey-high bridge wall: its two side walls (200 mm concrete, 100 mm as the cheeks of the loggia over the last 3 m, 2.8 m deep, pierced only by 400 mm windows) are wall beams that run on 9 m over the supported arm (back span 2.25 times the span) and are held down by it; the stiffness is the two wall sections, I = 0.73 m4, E = 33 GPa.", "Die 4-m-Auskragung des Ostflügels ist eine geschosshohe Wandscheibe: ihre zwei Seitenwände (200 mm Beton, 100 mm als Wangen der Loggia auf den letzten 3 m, 2,8 m hoch, nur von 400-mm-Fenstern durchbrochen) laufen 9 m über den gestützten Flügel weiter (Rückspannweite 2,25-fach) und werden von ihm gehalten; die Steifigkeit sind die zwei Wandquerschnitte, I = 0,73 m4, E = 33 GPa."),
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
