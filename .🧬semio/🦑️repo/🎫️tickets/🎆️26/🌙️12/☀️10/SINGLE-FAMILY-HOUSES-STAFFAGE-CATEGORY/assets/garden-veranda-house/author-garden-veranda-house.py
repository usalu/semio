#!/usr/bin/env python3
"""🏡 Author script of the staffage house `garden-veranda-house`: states every hand-chosen number of the house as a named parameter and writes the asset document `🔣️.json` next to itself (and the probe copy under `🗑️generated/`).

Run: python3 author-garden-veranda-house.py
"""
import json, math, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))

# ───────────────────────── parameters (metres, house-local: lx along the bar, lz across, y up) ─────────────────────────
PLOT_X = (-16.0, 16.0)          # world x of the plot (32 m)
PLOT_Z = (-14.0, 14.0)          # world z of the plot (28 m)
HX, HZ = -9.0, 1.5              # world position of the house-local origin (lx = 0, lz = 0)
DATUM = -2.0                    # bottom of the terrain block
FOUND = -0.8                    # underside of the plinth foundation (frost depth)
TOPSOIL = 0.15                  # lawn, gravel and paving layer
BAR_L, BAR_W = 18.0, 6.5        # living bar along lx, lz 0..6.5
WING_L, WING_W = 9.5, 6.5       # bedroom wing lx 0..6.5, lz -9.5..0
CANT = 5.0                      # cantilever of the bar
CX = BAR_L - CANT               # lx where the cantilever starts (13.0)
PLINTH_IN = 0.5                 # plinth set back behind the facade
SLAB_BOT, SLAB_TOP = 0.55, 0.80 # reinforced-concrete floor slab
FFL = 1.00                      # finished floor level (drawings: ±0.00)
CEIL = 3.70                     # underside of the roof slab (clear height 2.70)
ROOF_RC = 3.95                  # top of the roof slab
ROOF_INS = 4.11                 # top of the roof insulation
ROOF_TOP = 4.15                 # top of the roof finish
PARAPET = 4.65                  # top of the parapet of the plain roof
UPSTAND = 4.30                  # top of the low upstand of the roof balcony
GUARD = 5.20                    # top of the raised north parapet and of the east glass plate
GUARD_TOP = GUARD
T_RENDER, T_INS, T_RC = 0.04, 0.16, 0.20
T_WALL = T_RENDER + T_INS + T_RC
T_PART = 0.12                   # partitions
PIPE_D = 0.1683                 # CHS 168.3 x 10, EN 10210
PIPE_T = 0.010
PIPE_Y = 5.15                   # centre line of the handrail run
PIPE_R = 0.60                   # bend radius
PIPE_ARC_R = 5.0                # radius of the rising arc
PIPE_FOOT_OUT = 1.0             # foot of the pipe south of the corner line
PIPE_END_Z = 4.65               # lz where the pipe comes down to the roof beside the hatch
DECK_TOP = 0.98
DECK_W = 3.0
BOARD_W, BOARD_T, BOARD_GAP = 0.143, 0.028, 0.007
RISE_OUT, GOING_OUT = DECK_TOP / 6, 0.30   # outside steps: 6 risers of 163 mm, going 300 mm
RISE_IN, GOING_IN, N_RISE = 0.175, 0.28, 18  # roof stair: 18 risers of 175 mm, going 280 mm
STAIR_X0, STAIR_Z = 8.0, (5.00, 5.95)
HATCH_X, HATCH_T = (9.1, 12.9), 0.15
HATCH_UP, HATCH_LID = 4.45, 4.55
HP_X, HP_Z = (-0.55, -0.10), (-2.6, -1.5)   # outdoor unit of the heat pump at the west wall of the wing
HEAD = 3.40                     # head of the storey-high glazing
LOGGIA = 1.5                    # the glass front of the cantilever stands this far behind its east face
GLASS_X = BAR_L - LOGGIA        # lx of the glass front (16.5)
RAIL_H = 1.10                   # glass-plate railing of the loggia above the finished floor
TINY = [(13.6, 14.1), (14.6, 15.1), (15.6, 16.1), (16.6, 17.1)]   # tiny windows 0.5 x 0.5 m in both bridge walls of the cantilever
TINY_Y = (2.5, 3.0)

FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}

def T(en, de):
    return {"en": en, "de": de}

def W(lx, lz):
    return (lx + HX, lz + HZ)

def r5(v):
    return round(v + 0.0, 5)

# ───────────────────────── bones (world rest origins; every bone lies along +x) ─────────────────────────
BONES = {
    "site": (0.0, 0.0, 0.0),
    "house": (HX + 0.5, 0.675, HZ + 6.2),
    "cantilever": (HX + CX, 0.675, HZ + 6.2),
    "slider": (HX + 9.75, FFL, HZ + 0.165),
    "hatch-lid": (HX + 8.95, HATCH_UP, HZ + 5.475),
}

# ───────────────────────── materials ─────────────────────────
MATS = {
    # id: (en, de, emissivity, absorptivity, density, conductivity, cp, E, reference, tone)
    "concrete": ("Reinforced concrete C30/37", "Stahlbeton C30/37", 0.9, 0.6, 2500, 2.3, 1000, 33e9, "en-1992-1-1", 0.66),
    "insulation": ("Mineral wool insulation 035", "Mineralwolledämmung 035", 0.9, 0.6, 60, 0.035, 1030, None, "en-iso-10456", 0.93),
    "render": ("White mineral render on the insulation", "Weisser mineralischer Putz auf der Dämmung", 0.9, 0.3, 1800, 0.87, 1000, None, "en-iso-10456", 0.95),
    "glass": ("Triple glazing 4/18/4/18/4, argon, low-e", "Dreifachverglasung 4/18/4/18/4, Argon, Low-E", 0.84, 0.15, 625, 0.03, 800, 70e9, "en-673", 0.42),
    "rail-glass": ("Laminated safety glass 2 x 10 mm of the railing", "Verbundsicherheitsglas 2 x 10 mm der Brüstung", 0.84, 0.1, 2500, 1.0, 750, 70e9, "en-16612", 0.8),
    "aluminium": ("Anodised aluminium window frame, thermally broken", "Eloxierter Aluminium-Fensterrahmen, thermisch getrennt", 0.8, 0.4, 2700, 160, 880, 70e9, "en-iso-10077-2", 0.3),
    "larch": ("Larch, untreated, weathering silver grey", "Lärche, unbehandelt, silbergrau verwitternd", 0.9, 0.6, 600, 0.13, 1600, 11e9, "en-338", 0.74),
    "pipe-steel": ("Steel S355 circular hollow section, coated traffic yellow RAL 1023", "Stahl S355 Rundhohlprofil, verkehrsgelb RAL 1023 beschichtet", 0.9, 0.5, 7850, 50, 480, 210e9, "en-10210-2", 0.86),
    "steel": ("Galvanised steel plates and brackets", "Verzinkte Stahlplatten und Konsolen", 0.6, 0.5, 7850, 50, 480, 210e9, "en-10210-2", 0.35),
    "screed": ("Floor build-up: screed on impact-sound and thermal insulation", "Bodenaufbau: Estrich auf Trittschall- und Wärmedämmung", 0.9, 0.6, 1100, 0.08, 1000, None, "en-iso-10456", 0.82),
    "roof-finish": ("Roof finish: pavers and gravel on the membrane", "Dachbelag: Platten und Kies auf der Abdichtung", 0.9, 0.65, 1900, 1.4, 1000, None, "en-iso-10456", 0.6),
    "gypsum": ("Plasterboard partition on studs", "Gipskarton-Ständerwand", 0.9, 0.4, 700, 0.25, 1000, None, "en-iso-10456", 0.9),
    "soil": ("Soil of the site", "Erdreich des Grundstücks", 0.93, 0.8, 1800, 1.5, 1200, None, "en-iso-13370", 0.5),
    "lawn": ("Lawn on topsoil", "Rasen auf Oberboden", 0.95, 0.75, 1500, 1.0, 1500, None, "en-iso-13370", 0.7),
    "gravel": ("Gravel bed", "Kiesbett", 0.92, 0.6, 1700, 0.7, 900, None, "en-iso-10456", 0.78),
    "paving": ("Concrete paving slabs", "Betonplattenbelag", 0.9, 0.65, 2300, 1.6, 1000, None, "en-iso-10456", 0.84),
    "unit-steel": ("Powder-coated steel casing of the heat pump", "Pulverbeschichtetes Stahlgehäuse der Wärmepumpe", 0.9, 0.5, 400, 50, 480, None, "vdi-4645", 0.5),
}
HATCH_OF = {"concrete": "concrete", "insulation": "insulation", "soil": "soil", "lawn": "soil", "gravel": "soil", "paving": "concrete", "larch": "timber", "screed": "screed", "roof-finish": "screed", "gypsum": "gypsum", "render": None, "glass": None, "rail-glass": None, "aluminium": None, "pipe-steel": None, "steel": None, "unit-steel": None}

# ───────────────────────── elements ─────────────────────────
class El:
    """🧱 One prismatic part in world metres: the polygon `prof` in the two axes after `axis` (x: (y, z), y: (z, x), z: (x, y)) pushed from `a0` to `a1` along `axis`."""
    def __init__(s, id, axis, prof, a0, a1, mat, bone="house", role="body", region=None, layer=None, tone=None, holes=None, rep=None, sheet=False, faces=None, glass=False, note=None):
        s.id, s.axis, s.prof, s.a0, s.a1, s.mat, s.bone, s.role = id, axis, [tuple(p) for p in prof], min(a0, a1), max(a0, a1), mat, bone, role
        s.region, s.layer, s.holes, s.rep, s.sheet, s.faces, s.glass = region, layer, holes or [], rep, sheet, faces, glass
        s.tone = MATS[mat][9] if tone is None else tone
        s.pipe = None
    def copies(s):
        if not s.rep:
            return [s]
        n, (dx, dy, dz) = s.rep
        out = []
        for k in range(n):
            c = El(s.id, s.axis, s.prof, s.a0, s.a1, s.mat, s.bone, s.role, s.region, s.layer, s.tone, s.holes, None, s.sheet, s.faces, s.glass)
            c.shift(dx * k, dy * k, dz * k)
            c.k = k
            out.append(c)
        return out
    def shift(s, dx, dy, dz):
        d = {"x": dx, "y": dy, "z": dz}
        o = {"x": (dy, dz), "y": (dz, dx), "z": (dx, dy)}[s.axis]
        s.prof = [(a + o[0], b + o[1]) for a, b in s.prof]
        s.holes = [[(a + o[0], b + o[1]) for a, b in h] for h in s.holes]
        s.a0 += d[s.axis]; s.a1 += d[s.axis]
    def box(s):
        a = [p[0] for p in s.prof]; b = [p[1] for p in s.prof]
        e = {"x": {"x": (s.a0, s.a1), "y": (min(a), max(a)), "z": (min(b), max(b))},
             "y": {"y": (s.a0, s.a1), "z": (min(a), max(a)), "x": (min(b), max(b))},
             "z": {"z": (s.a0, s.a1), "x": (min(a), max(a)), "y": (min(b), max(b))}}[s.axis]
        return e
    def isrect(s):
        if len(s.prof) != 4 or s.holes:
            return False
        xs = sorted(set(round(p[0], 9) for p in s.prof)); ys = sorted(set(round(p[1], 9) for p in s.prof))
        return len(xs) == 2 and len(ys) == 2
    def area(s):
        def A(p):
            return abs(sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1] for i in range(len(p)))) / 2
        return A(s.prof) - sum(A(h) for h in s.holes)
    def volume(s):
        return s.area() * (s.a1 - s.a0) * (s.rep[0] if s.rep else 1)
    def centroid(s):
        e = s.box()
        c = [(e[k][0] + e[k][1]) / 2 for k in "xyz"]
        if s.rep:
            n, d = s.rep
            c = [c[i] + d[i] * (n - 1) / 2 for i in range(3)]
        return c

def BX(id, x0, x1, y0, y1, z0, z1, mat, **kw):
    """📦 A box given by its world extents."""
    return El(id, "y", [(z0, x0), (z1, x0), (z1, x1), (z0, x1)], y0, y1, mat, **kw)

def LB(id, lx0, lx1, y0, y1, lz0, lz1, mat, **kw):
    """🏠 A box given in house-local plan coordinates."""
    return BX(id, lx0 + HX, lx1 + HX, y0, y1, lz0 + HZ, lz1 + HZ, mat, **kw)

def LP(id, pts, y0, y1, mat, holes=None, **kw):
    """🔷 A vertical prism over a house-local plan polygon [(lx, lz), ...]."""
    f = lambda q: [(lz + HZ, lx + HX) for lx, lz in q]
    return El(id, "y", f(pts), y0, y1, mat, holes=[f(h) for h in (holes or [])], **kw)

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

def solid_of(e):
    """🧊 The volume solid of an element in the rest frame of its bone."""
    ox, oy, oz = BONES[e.bone]
    s = {"id": e.id, "bone": e.bone, "material": e.mat, "role": e.role, "tone": e.tone}
    if e.pipe is not None:
        s["kind"] = "loft"
        s["sections"] = [{"at": [r5(x - ox), r5(y - oy), r5(z - oz)], "rx": r5(e.pipe[1]), "ry": r5(e.pipe[1]), "rotation": q} for (x, y, z), q in zip(e.pipe[0], untwisted(e.pipe[0]))]
        s["capStart"] = True; s["capEnd"] = True
        return s
    if e.isrect():
        b = e.box()
        s["kind"] = "box"
        s["size"] = [r5(b[k][1] - b[k][0]) for k in "xyz"]
        s["transform"] = {"translation": [r5((b["x"][0] + b["x"][1]) / 2 - ox), r5((b["y"][0] + b["y"][1]) / 2 - oy), r5((b["z"][0] + b["z"][1]) / 2 - oz)]}
    else:
        off = {"x": (oy, oz, ox), "y": (oz, ox, oy), "z": (ox, oy, oz)}[e.axis]
        s["kind"] = "extrude"
        s["profile"] = [[r5(a - off[0]), r5(b - off[1])] for a, b in e.prof]
        if e.holes:
            s["holes"] = [[[r5(a - off[0]), r5(b - off[1])] for a, b in h] for h in e.holes]
        s["plane"] = {"x": "yz", "y": "zx", "z": "xy"}[e.axis]
        s["from"] = r5(e.a0 - off[2]); s["to"] = r5(e.a1 - off[2])
    if e.rep:
        s["repeat"] = {"count": e.rep[0], "translation": [r5(v) for v in e.rep[1]]}
    if e.sheet:
        s["sheet"] = True
    if e.faces:
        s["sectionFaces"] = e.faces
    return s

# ───────────────────────── the house, scale by scale ─────────────────────────
HO = [(0, -WING_L), (WING_W, -WING_L), (WING_W, 0), (BAR_L, 0), (BAR_L, BAR_W), (0, BAR_W)]

def inset_house(d, x1=None):
    """📐 The house outline moved inwards by d, the bar ending at lx = x1 (default: its own end)."""
    e = BAR_L - d if x1 is None else x1
    return [(d, -WING_L + d), (WING_W - d, -WING_L + d), (WING_W - d, d), (e, d), (e, BAR_W - d), (d, BAR_W - d)]

PLINTH = [(PLINTH_IN, -WING_L + PLINTH_IN), (WING_W - PLINTH_IN, -WING_L + PLINTH_IN), (WING_W - PLINTH_IN, PLINTH_IN), (CX - PLINTH_IN, PLINTH_IN), (CX - PLINTH_IN, BAR_W - PLINTH_IN), (PLINTH_IN, BAR_W - PLINTH_IN)]
DECK = [(WING_W, 0), (CX, 0), (CX, -DECK_W), (WING_W + DECK_W, -DECK_W), (WING_W + DECK_W, -WING_L), (WING_W, -WING_L)]
GRAVEL = [(6.0, -WING_L), (WING_W + DECK_W, -WING_L), (WING_W + DECK_W, -DECK_W), (CX, -DECK_W), (CX, PLINTH_IN), (6.0, PLINTH_IN)]
PAVING = (-7.0, PLINTH_IN, 3.5, 5.5)
PLOT_L = (PLOT_X[0] - HX, PLOT_X[1] - HX, PLOT_Z[0] - HZ, PLOT_Z[1] - HZ)
LAWN = [(PLOT_L[0], PLOT_L[2]), (PLOT_L[1], PLOT_L[2]), (PLOT_L[1], PLOT_L[3]), (PLOT_L[0], PLOT_L[3]), (PLOT_L[0], 5.5), (0.5, 5.5), (0.5, 6.0), (12.5, 6.0), (12.5, 0.5), (13.0, 0.5), (13.0, -3.0), (9.5, -3.0), (9.5, -9.5), (6.0, -9.5), (6.0, -9.0), (0.5, -9.0), (0.5, 3.5), (PLOT_L[0], 3.5)]

# openings: run -> [(pos0, pos1, sill, head, kind)]
OPENINGS = {
    "s-bar": [(7.3, 12.3, FFL, HEAD, "slider")] + [(a, b, *TINY_Y, "window") for a, b in TINY],
    "e-tip": [(T_WALL, BAR_W - T_WALL, FFL, CEIL, "loggia")],
    "n-bar": [(1.0, 2.5, 2.5, 3.0, "window"), (7.0, 7.5, 2.5, 3.0, "window")] + [(a, b, *TINY_Y, "window") for a, b in TINY],
    "w": [(-8.5, -6.9, 1.9, HEAD, "window"), (-5.0, -3.0, 2.4, 3.0, "window"), (-1.4, -0.4, 2.4, 3.0, "window"), (4.0, 5.1, FFL, 3.2, "door")],
    "s-wing": [(1.5, 5.0, FFL, HEAD, "window")],
    "e-wing": [(-8.6, -6.4, FFL, HEAD, "window"), (-5.0, -2.8, FFL, HEAD, "window"), (-1.5, -0.7, 2.2, 3.0, "window")],
}
RUNS = {
    # name: (pos axis, outer face, inward sign, pos range of a layer [a, b], region)
    "s-bar": ("x", 0.0, +1, lambda a, b: (WING_W - b, BAR_L - a), "wall-south"),
    "e-tip": ("z", BAR_L, -1, lambda a, b: (b, BAR_W - b), "wall-east"),
    "n-bar": ("x", BAR_W, -1, lambda a, b: (a, BAR_L - a), "wall-north"),
    "w": ("z", 0.0, +1, lambda a, b: (-WING_L + b, BAR_W - b), "wall-west"),
    "s-wing": ("x", -WING_L, +1, lambda a, b: (a, WING_W - a), "wall-south"),
    "e-wing": ("z", WING_W, -1, lambda a, b: (-WING_L + b, a), "wall-east"),
}

def run_top(run, pos):
    if run == "s-bar":
        return PARAPET if pos < CX else UPSTAND
    if run == "n-bar":
        return PARAPET if pos < CX else GUARD_TOP
    if run == "e-tip":
        return UPSTAND
    return PARAPET

def wall_layer(out, run, name, a, b, mat, yb, yt, openings, layer):
    """🧱 The boxes of one layer [a, b] (from the outer face inwards) of one wall run between yb and yt (None: the top of the run), around its openings."""
    axis, face, sign, rng, region = RUNS[run]
    p0, p1 = rng(a, b)
    d0, d1 = sorted((face + sign * a, face + sign * b))
    cuts = {p0, p1}
    for o in openings:
        cuts.update((o[0], o[1]))
    if axis == "x" and run in ("s-bar", "n-bar") and p0 < CX < p1:
        cuts.add(CX)
    cuts = sorted(c for c in cuts if p0 - 1e-9 <= c <= p1 + 1e-9)
    spans = []
    for q0, q1 in zip(cuts, cuts[1:]):
        mid = (q0 + q1) / 2
        top = run_top(run, mid) if yt is None else yt
        o = next((o for o in openings if o[0] < mid < o[1]), None)
        segs = [(yb, top)] if o is None else [s for s in ((yb, min(o[2], top)), (max(o[3], yb), top)) if s[1] - s[0] > 1e-6]
        cant = (run == "e-tip") or (run in ("s-bar", "n-bar") and mid > CX)
        if spans and spans[-1][2] == segs and spans[-1][3] == cant and abs(spans[-1][1] - q0) < 1e-9:
            spans[-1] = (spans[-1][0], q1, segs, cant)
        else:
            spans.append((q0, q1, segs, cant))
    n = 0
    for q0, q1, segs, cant in spans:
        for y0, y1 in segs:
            n += 1
            ext = (q0, q1, y0, y1, d0, d1) if axis == "x" else (d0, d1, y0, y1, q0, q1)
            out.append(LB(f"{run}-{name}-{n}", *ext, mat, bone="cantilever" if cant else "house", region=region, layer=layer))
            out[-1].merge = f"{run}-{name}-{'tip' if cant else 'back'}"

def window(out, scale, run, i, o):
    """🪟 The frame and glass (or the infill of the scale) of one opening."""
    axis, face, sign, rng, region = RUNS[run]
    p0, p1, sill, head, kind = o
    cant = run == "e-tip" or (run in ("s-bar", "n-bar") and p0 >= CX)
    bone = "cantilever" if cant else "house"
    def slab(id, q0, q1, a, b, mat, frame=None, bone=bone, tone=None, glass=False):
        d0, d1 = sorted((face + sign * a, face + sign * b))
        if frame is None:
            ext = (q0, q1, sill, head, d0, d1) if axis == "x" else (d0, d1, sill, head, q0, q1)
            out.append(LB(id, *ext, mat, bone=bone, region="glazing", role="glazing" if glass else "body", tone=tone, glass=glass))
            return
        if axis == "x":
            prof = [(q0 + HX, sill), (q1 + HX, sill), (q1 + HX, head), (q0 + HX, head)]
            hole = [(q0 + HX + frame, sill + frame), (q1 + HX - frame, sill + frame), (q1 + HX - frame, head - frame), (q0 + HX + frame, head - frame)]
            out.append(El(id, "z", prof, d0 + HZ, d1 + HZ, mat, bone=bone, region="glazing", holes=[hole]))
        else:
            prof = [(sill, q0 + HZ), (head, q0 + HZ), (head, q1 + HZ), (sill, q1 + HZ)]
            hole = [(sill + frame, q0 + HZ + frame), (head - frame, q0 + HZ + frame), (head - frame, q1 + HZ - frame), (sill + frame, q1 + HZ - frame)]
            out.append(El(id, "x", prof, d0 + HX, d1 + HX, mat, bone=bone, region="glazing", holes=[hole]))
    w = f"{run}-o{i}"
    if kind == "loggia":
        return
    if kind == "door":
        slab(f"{w}-door", p0, p1, 0.10, 0.18, "larch", tone=0.5)
        return
    if scale == 500:
        if kind == "slider":
            slab(f"{w}-fixed-glass", p0, 9.85, 0.15, 0.40, "glass", tone=0.3, glass=True)
            slab(f"{w}-slide-glass", 9.85, p1, 0.15, 0.40, "glass", bone="slider", tone=0.3, glass=True)
        else:
            slab(f"{w}-glass", p0, p1, 0.15, 0.40, "glass", tone=0.3, glass=True)
        return
    if kind == "slider":
        parts = [("fixed", p0, 9.85, 0.06, 0.13, bone), ("slide", 9.75, p1, 0.13, 0.20, "slider")]
    else:
        parts = [("", p0, p1, 0.08, 0.18, bone)]
    for tag, q0, q1, a, b, bn in parts:
        t = f"{w}-{tag}" if tag else w
        if scale == 200:
            slab(f"{t}-glass", q0, q1, a, b, "glass", bone=bn, glass=True)
        else:
            fw = 0.07
            slab(f"{t}-frame", q0, q1, a, b, "aluminium", frame=fw, bone=bn)
            c = (a + b) / 2
            d0, d1 = sorted((face + sign * (c - 0.024), face + sign * (c + 0.024)))
            ext = (q0 + fw, q1 - fw, sill + fw, head - fw, d0, d1) if axis == "x" else (d0, d1, sill + fw, head - fw, q0 + fw, q1 - fw)
            out.append(LB(f"{t}-glass", *ext, "glass", bone=bn, region="glazing", role="glazing", glass=True))

def partition(out, id, axis, c0, c1, p0, p1, doors=()):
    """🚪 One partition from p0 to p1 along `axis` (lx or lz), c0..c1 across, with door openings 2.1 m high."""
    cuts = sorted({p0, p1, *[v for d in doors for v in d]})
    n = 0
    for q0, q1 in zip(cuts, cuts[1:]):
        mid = (q0 + q1) / 2
        indoor = any(d[0] < mid < d[1] for d in doors)
        y0 = FFL + 2.1 if indoor else FFL
        n += 1
        ext = (q0, q1, y0, CEIL, c0, c1) if axis == "x" else (c0, c1, y0, CEIL, q0, q1)
        out.append(LB(f"{id}-{n}", *ext, "gypsum"))

def steps_profile(x0, direction, top, n, going, rise, back):
    """🪜 The stepped side profile [(x, y)] of a solid flight of n treads falling from `top` at x0 in `direction` (+1/-1), closed down to y = 0 behind x = back."""
    pts = [(back, 0.0), (back, top)] if back != x0 else [(x0, 0.0)]
    x, y = x0, top
    if back != x0:
        pts.append((x0, top))
    for k in range(n):
        y = top - (k + 1) * rise
        pts.append((x, y))
        x = x0 + direction * (k + 1) * going
        pts.append((x, y))
    pts.append((x, 0.0))
    return pts

def pipe_path(na=8, nb=6, pz=T_WALL / 2):
    """➰ The centre line of the yellow pipe in world metres as four runs that share their end points: rising arc, corner riser with the bend into the handrail, handrail along the south edge with the plan bend, handrail across the roof with the bend down to the roof."""
    px = BAR_L + 0.15
    a0 = math.asin(3.0 / PIPE_ARC_R)
    yb = PIPE_Y - PIPE_R
    ze = PIPE_END_Z
    q = lambda i: math.radians(90 * i / nb)
    runs = [
        [(px, 3.0 - PIPE_ARC_R * math.sin(a0 * (1 - i / na)), pz - PIPE_ARC_R + PIPE_ARC_R * math.cos(a0 * (1 - i / na))) for i in range(na + 1)],
        [(px, 3.0, pz)] + [(px - PIPE_R + PIPE_R * math.cos(q(i)), yb + PIPE_R * math.sin(q(i)), pz) for i in range(nb + 1)],
        [(px - PIPE_R, PIPE_Y, pz)] + [(CX + PIPE_R - PIPE_R * math.sin(q(i)), PIPE_Y, pz + PIPE_R - PIPE_R * math.cos(q(i))) for i in range(nb + 1)],
        [(CX, PIPE_Y, pz + PIPE_R)] + [(CX, yb + PIPE_R * math.cos(q(i)), ze - PIPE_R + PIPE_R * math.sin(q(i))) for i in range(nb + 1)] + [(CX, ROOF_TOP, ze)],
    ]
    return [[(x + HX, y, z + HZ) for x, y, z in r] for r in runs]

def scene(scale):
    """🏗️ Every part of the house and its site at one scale, in world metres."""
    E = []
    fine, mid, coarse, mass = scale == 50, scale == 100, scale == 200, scale == 500
    global GUARD_TOP
    GUARD_TOP = PIPE_Y + PIPE_D / 2 if mass else GUARD
    FACES = ["-u", "+u", "-v", "-w", "+w"]
    # terrain
    E.append(BX("terrain-soil", PLOT_X[0], PLOT_X[1], DATUM, FOUND, PLOT_Z[0], PLOT_Z[1], "soil", bone="site", role="ground", region="terrain", faces=FACES))
    E.append(LP("terrain-subsoil", [(PLOT_L[0], PLOT_L[2]), (PLOT_L[1], PLOT_L[2]), (PLOT_L[1], PLOT_L[3]), (PLOT_L[0], PLOT_L[3])], FOUND, -TOPSOIL, "soil", holes=[PLINTH], bone="site", role="ground", region="terrain", faces=FACES[:2] + FACES[3:]))
    E.append(LP("terrain-lawn", LAWN, -TOPSOIL, 0.0, "lawn", bone="site", role="ground", region="terrain", faces=FACES[:2] + FACES[3:]))
    E.append(LP("terrain-gravel", GRAVEL, -TOPSOIL, 0.0, "gravel", bone="site", role="ground", region="terrain"))
    E.append(LB("terrain-paving", PAVING[0], PAVING[1], -TOPSOIL, 0.0, PAVING[2], PAVING[3], "paving", bone="site", role="ground", region="terrain", faces=["-u"]))
    # plinth and floor
    E.append(LP("plinth", PLINTH, FOUND, SLAB_BOT, "concrete", region="plinth", tone=0.55))
    si = 0.2 if (fine or mid) else T_WALL
    if fine or mid:
        E.append(LP("floor-slab", inset_house(si, CX), SLAB_BOT, SLAB_TOP, "concrete", region="soffit", layer="slab"))
        E.append(LB("cantilever-floor-slab", CX, BAR_L - si, SLAB_BOT, SLAB_TOP, si, BAR_W - si, "concrete", bone="cantilever", region="soffit", layer="slab"))
        E.append(LP("floor-build-up", inset_house(T_WALL, CX), SLAB_TOP, FFL, "screed", region="soffit", layer="build-up"))
        E.append(LB("cantilever-floor-build-up", CX, BAR_L - T_WALL, SLAB_TOP, FFL, T_WALL, BAR_W - T_WALL, "screed", bone="cantilever", region="soffit", layer="build-up"))
    else:
        E.append(LP("floor-slab", inset_house(si, CX), SLAB_BOT, FFL, "concrete", region="soffit"))
        E.append(LB("cantilever-floor-slab", CX, BAR_L - si, SLAB_BOT, FFL, si, BAR_W - si, "concrete", bone="cantilever", region="soffit"))
    # walls
    for run, ops in OPENINGS.items():
        if fine:
            wall_layer(E, run, "render", 0.0, T_RENDER, "render", SLAB_BOT, None, ops, "render")
            wall_layer(E, run, "insulation", T_RENDER, T_RENDER + T_INS, "insulation", SLAB_BOT, None, ops, "insulation")
            wall_layer(E, run, "rc", T_RENDER + T_INS, T_WALL, "concrete", SLAB_TOP, CEIL, ops, "rc")
            wall_layer(E, run, "parapet", T_RENDER + T_INS, T_WALL, "concrete", ROOF_RC, None, [], "rc")
        elif mid:
            wall_layer(E, run, "insulation", 0.0, T_RENDER + T_INS, "render", SLAB_BOT, None, ops, None)
            n0 = len(E)
            wall_layer(E, run, "rc", T_RENDER + T_INS, T_WALL, "concrete", SLAB_TOP, CEIL, ops, None)
            wall_layer(E, run, "parapet", T_RENDER + T_INS, T_WALL, "concrete", ROOF_RC, None, [], None)
            del n0
        else:
            wall_layer(E, run, "wall", 0.0, T_WALL, "render", SLAB_BOT, None, ops, None)
        for i, o in enumerate(ops):
            window(E, scale, run, i + 1, o)
    # glass front of the cantilever behind the loggia, frameless, and the glass-plate railing in the open east face
    gt = 0.25 if mass else 0.10 if coarse else 0.048
    gw = (BAR_W - 2 * T_WALL) / 3
    for n in range(3):
        E.append(LB(f"front-glass-{n + 1}", GLASS_X - gt / 2, GLASS_X + gt / 2, FFL, CEIL, T_WALL + n * gw, T_WALL + (n + 1) * gw, "glass", bone="cantilever", region="glazing", role="glazing", tone=0.3 if mass else None, glass=True))
    E.append(LB("loggia-railing", BAR_L - 0.21, BAR_L - 0.19, FFL, FFL + RAIL_H, T_WALL, BAR_W - T_WALL, "rail-glass", bone="cantilever", sheet=True, role="glazing", glass=True))
    E[-1].clear = True
    # roof
    hole = [(HATCH_X[0], STAIR_Z[0]), (HATCH_X[1], STAIR_Z[0]), (HATCH_X[1], STAIR_Z[1]), (HATCH_X[0], STAIR_Z[1])]
    if fine or mid:
        E.append(LP("roof-slab", inset_house(si, CX), CEIL, ROOF_RC, "concrete", holes=[hole], region="roof", layer="slab"))
        E.append(LB("cantilever-roof-slab", CX, BAR_L - si, CEIL, ROOF_RC, si, BAR_W - si, "concrete", bone="cantilever", region="roof", layer="slab"))
        if fine:
            E.append(LP("roof-insulation", inset_house(T_WALL, CX), ROOF_RC, ROOF_INS, "insulation", holes=[hole], region="roof", layer="insulation"))
            E.append(LB("cantilever-roof-insulation", CX, BAR_L - T_WALL, ROOF_RC, ROOF_INS, T_WALL, BAR_W - T_WALL, "insulation", bone="cantilever", region="roof", layer="insulation"))
            E.append(LP("roof-finish", inset_house(T_WALL, CX), ROOF_INS, ROOF_TOP, "roof-finish", holes=[hole], region="roof", layer="finish"))
            E.append(LB("cantilever-roof-finish", CX, BAR_L - T_WALL, ROOF_INS, ROOF_TOP, T_WALL, BAR_W - T_WALL, "roof-finish", bone="cantilever", region="roof", layer="finish", tone=0.7))
        else:
            E.append(LP("roof-finish", inset_house(T_WALL, CX), ROOF_RC, ROOF_TOP, "roof-finish", holes=[hole], region="roof"))
            E.append(LB("cantilever-roof-finish", CX, BAR_L - T_WALL, ROOF_RC, ROOF_TOP, T_WALL, BAR_W - T_WALL, "roof-finish", bone="cantilever", region="roof", tone=0.7))
    else:
        E.append(LP("roof-slab", inset_house(si, CX), CEIL, ROOF_TOP, "roof-finish", holes=[] if mass else [hole], region="roof"))
        E.append(LB("cantilever-roof-slab", CX, BAR_L - si, CEIL, ROOF_TOP, si, BAR_W - si, "roof-finish", bone="cantilever", region="roof", tone=0.7))
    # roof hatch
    hx0, hx1, hz0, hz1 = HATCH_X[0] - HATCH_T, HATCH_X[1] + HATCH_T, STAIR_Z[0] - HATCH_T, BAR_W - T_WALL
    ring = [(hx0, hz0), (hx1, hz0), (hx1, hz1), (hx0, hz1)]
    if mass:
        E.append(LB("hatch-upstand", hx0, hx1, ROOF_TOP, HATCH_UP + 0.2, hz0, hz1, "aluminium", region="glazing"))
        E.append(LB("hatch-lid-glass", hx0, hx1, HATCH_UP + 0.2, HATCH_UP + 0.42, hz0, hz1, "glass", bone="hatch-lid", region="glazing", role="glazing", glass=True))
    else:
        E.append(LP("hatch-upstand", ring, ROOF_TOP, HATCH_UP, "aluminium", holes=[hole], region="glazing"))
        if coarse:
            E.append(LB("hatch-lid-glass", hx0, hx1, HATCH_UP, HATCH_LID, hz0, hz1, "glass", bone="hatch-lid", region="glazing", role="glazing", glass=True))
        else:
            inner = [(hx0 + 0.08, hz0 + 0.08), (hx1 - 0.08, hz0 + 0.08), (hx1 - 0.08, hz1 - 0.08), (hx0 + 0.08, hz1 - 0.08)]
            E.append(LP("hatch-lid-frame", ring, HATCH_UP, HATCH_LID, "aluminium", holes=[inner], bone="hatch-lid", region="glazing"))
            E.append(LB("hatch-lid-glass", hx0 + 0.08, hx1 - 0.08, HATCH_UP + 0.026, HATCH_LID - 0.026, hz0 + 0.08, hz1 - 0.08, "glass", bone="hatch-lid", region="glazing", role="glazing", glass=True))
    # interior
    if not mass:
        partition(E, "partition-master", "x", -5.72, -5.60, 0.4, 6.1, [(0.55, 1.45)])
        partition(E, "partition-corridor", "z", 1.60, 1.72, -5.60, 0.40, [(-3.4, -2.5), (-1.3, -0.4)])
        partition(E, "partition-bath", "x", -2.02, -1.90, 1.72, 6.1)
        partition(E, "partition-hall-south", "x", 0.40, 0.52, 1.72, 6.1)
        partition(E, "partition-kitchen", "z", 6.40, 6.52, 0.40, 6.1, [(1.2, 3.2)])
        partition(E, "partition-technical-south", "x", 3.58, 3.70, 3.08, 6.40)
        partition(E, "partition-technical-west", "z", 3.08, 3.20, 3.70, 6.1, [(4.6, 5.5)])
        prof = [(STAIR_X0, FFL)]
        for k in range(1, N_RISE + 1):
            prof.append((STAIR_X0 + (k - 1) * GOING_IN, FFL + k * RISE_IN))
            if k < N_RISE:
                prof.append((STAIR_X0 + k * GOING_IN, FFL + k * RISE_IN))
        prof += [(HATCH_X[1], ROOF_TOP), (HATCH_X[1], ROOF_TOP - 0.4825), (STAIR_X0 + 0.632, FFL)]
        E.append(El("terrace-stair", "z", [(x + HX, y) for x, y in prof], STAIR_Z[0] + HZ, STAIR_Z[1] + HZ, "concrete", tone=0.78))
    # veranda
    y_b, y_j, y_m = DECK_TOP - BOARD_T, DECK_TOP - BOARD_T - 0.16, DECK_TOP - BOARD_T - 0.36
    pitch = BOARD_W + BOARD_GAP
    d_top, d_bot = (FFL, SLAB_BOT) if mass else (DECK_TOP, y_m)
    if fine:
        E.append(LB("deck-boards-bar", WING_W, CX, y_b, DECK_TOP, -DECK_W, -DECK_W + BOARD_W, "larch", bone="site", rep=(20, (0, 0, pitch))))
        E.append(LB("deck-boards-wing", WING_W, WING_W + BOARD_W, y_b, DECK_TOP, -WING_L, -DECK_W, "larch", bone="site", rep=(20, (pitch, 0, 0))))
        E.append(LB("deck-joists-bar", WING_W + 0.05, WING_W + 0.11, y_j, y_b, -DECK_W, 0.0, "larch", bone="site", rep=(13, (0.53, 0, 0)), tone=0.6))
        E.append(LB("deck-joists-wing", WING_W, WING_W + DECK_W, y_j, y_b, -WING_L + 0.05, -WING_L + 0.11, "larch", bone="site", rep=(13, (0, 0, 0.53)), tone=0.6))
    elif mid:
        E.append(LP("deck", DECK, y_j, DECK_TOP, "larch", bone="site"))
    else:
        E.append(LP("deck", DECK, d_bot, d_top, "larch", bone="site"))
    if fine or mid:
        E.append(LB("deck-beam-bar-outer", WING_W, CX, y_m, y_j, -2.70, -2.60, "larch", bone="site", tone=0.55))
        E.append(LB("deck-beam-bar-inner", WING_W, CX, y_m, y_j, -0.50, -0.40, "larch", bone="site", tone=0.55))
        E.append(LB("deck-beam-wing-inner", 6.80, 6.90, y_m, y_j, -WING_L, -DECK_W, "larch", bone="site", tone=0.55))
        E.append(LB("deck-beam-wing-outer", 9.10, 9.20, y_m, y_j, -WING_L, -DECK_W, "larch", bone="site", tone=0.55))
        for tag, z0 in (("outer", -2.71), ("inner", -0.51)):
            E.append(LB(f"deck-posts-bar-{tag}", 6.60, 6.72, 0.0, y_m, z0, z0 + 0.12, "larch", bone="site", rep=(4, (2.09, 0, 0)), tone=0.5))
        for tag, x0 in (("inner", 6.79), ("outer", 9.09)):
            E.append(LB(f"deck-posts-wing-{tag}", x0, x0 + 0.12, 0.0, y_m, -9.45, -9.33, "larch", bone="site", rep=(4, (0, 0, 2.07)), tone=0.5))
    else:
        s = 0.2
        E.append(LB("deck-posts-bar-outer", 6.60, 6.60 + s, 0.0, d_bot, -2.75, -2.75 + s, "larch", bone="site", rep=(3, (3.1, 0, 0)), tone=0.5))
        E.append(LB("deck-posts-wing-outer", 9.05, 9.05 + s, 0.0, d_bot, -9.45, -9.45 + s, "larch", bone="site", rep=(3, (0, 0, 2.2)), tone=0.5))
    ex = CX + HX
    sz = -WING_L + HZ
    if fine or mid:
        E.append(LB("steps-east-treads", CX, CX + GOING_OUT, DECK_TOP - RISE_OUT - 0.04, DECK_TOP - RISE_OUT, -DECK_W, 0.0, "larch", bone="site", rep=(5, (GOING_OUT, -RISE_OUT, 0))))
        E.append(El("steps-east-stringers", "z", [(ex, 0.64), (ex + 1.176, 0.0), (ex + 1.727, 0.0), (ex, 0.94)], -2.95 + HZ, -2.90 + HZ, "larch", bone="site", rep=(2, (0, 0, 2.85)), tone=0.55))
        E.append(LB("steps-south-treads", WING_W, WING_W + DECK_W, DECK_TOP - RISE_OUT - 0.04, DECK_TOP - RISE_OUT, -WING_L - GOING_OUT, -WING_L, "larch", bone="site", rep=(5, (0, -RISE_OUT, -GOING_OUT))))
        E.append(El("steps-south-stringers", "x", [(0.64, sz), (0.94, sz), (0.0, sz - 1.727), (0.0, sz - 1.176)], 6.55 + HX, 6.60 + HX, "larch", bone="site", rep=(2, (2.85, 0, 0)), tone=0.55))
    elif coarse:
        E.append(El("steps-east", "z", steps_profile(ex, +1, DECK_TOP, 5, GOING_OUT, RISE_OUT, ex), -DECK_W + HZ, HZ, "larch", bone="site"))
        E.append(El("steps-south", "x", [(y, z) for z, y in steps_profile(sz, -1, DECK_TOP, 5, GOING_OUT, RISE_OUT, sz)][::-1], WING_W + HX, WING_W + DECK_W + HX, "larch", bone="site"))
    else:
        E.append(El("steps-east", "z", [(ex, 0.0), (ex + 1.727, 0.0), (ex, d_top)], -DECK_W + HZ, HZ, "larch", bone="site"))
        E.append(El("steps-south", "x", [(0.0, sz), (d_top, sz), (0.0, sz - 1.727)], WING_W + HX, WING_W + DECK_W + HX, "larch", bone="site"))
    # entrance stair
    if mass:
        E.append(LB("entrance-podium", -1.4, 0.0, 0.0, d_top, 3.5, 5.5, "concrete", bone="site"))
        E.append(El("entrance-steps", "z", [(HX - 1.4, 0.0), (HX - 1.4, d_top), (HX - 2.9, 0.0)], 3.5 + HZ, 5.5 + HZ, "concrete", bone="site"))
    else:
        E.append(El("entrance-stair", "z", steps_profile(HX - 1.4, -1, DECK_TOP, 5, GOING_OUT, RISE_OUT, HX)[::-1], 3.5 + HZ, 5.5 + HZ, "concrete", bone="site", tone=0.8))
    # pipe, railing glass, brackets
    p = El("yellow-pipe", "y", [(0, 0), (1, 0), (1, 1)], 0, 1, "pipe-steel", bone="cantilever")
    pz = PIPE_D / 2 if mass else T_WALL / 2
    runs = pipe_path(*{50: (8, 6), 100: (6, 4), 200: (4, 3), 500: (3, 2)}[scale], pz)
    p.runs = runs
    p.pipe = (runs[0] + runs[1][1:] + runs[2][1:] + runs[3][1:], PIPE_D / 2)
    E.append(p)
    gy = PIPE_Y - PIPE_D / 2 + 0.0002
    E.append(LB("rail-glass-south", CX + PIPE_R + 0.1, BAR_L - 0.5, UPSTAND, gy, pz - 0.01, pz + 0.01, "rail-glass", bone="cantilever", sheet=True, role="glazing", glass=True))
    E.append(LB("rail-glass-west", CX - 0.01, CX + 0.01, ROOF_TOP, gy, 0.42, PIPE_END_Z - PIPE_R, "rail-glass", bone="cantilever", sheet=True, role="glazing", glass=True))
    E.append(LB("rail-glass-east", BAR_L - 0.21, BAR_L - 0.19, UPSTAND, GUARD, 0.42, BAR_W - T_WALL, "rail-glass", bone="cantilever", sheet=True, role="glazing", glass=True))
    if fine or mid:
        E.append(LB("pipe-fin-plate", BAR_L, BAR_L + 0.15, 3.60, 4.00, 0.19, 0.21, "steel", bone="cantilever"))
        E.append(LB("pipe-foot-plate", BAR_L - 0.03, BAR_L + 0.33, 0.0, 0.02, -0.98, -0.62, "steel", bone="site"))
        E.append(LB("pipe-footing", BAR_L - 0.2, BAR_L + 0.5, FOUND, -TOPSOIL, -1.15, -0.45, "concrete", bone="site", tone=0.6))
    # heat pump
    if fine or mid:
        E.append(LB("heat-pump-pad", HP_X[0] - 0.1, 0.0, 0.0, 0.10, HP_Z[0] - 0.1, HP_Z[1] + 0.1, "concrete", bone="site", tone=0.7))
    E.append(LB("heat-pump-unit", HP_X[0], HP_X[1], 0.10 if (fine or mid) else 0.0, 1.0 if mass else 1.05, HP_Z[0], HP_Z[1], "unit-steel", bone="site", region="heat-pump"))
    ids = [e.id for e in E]
    assert len(ids) == len(set(ids)), [i for i in ids if ids.count(i) > 1]
    return E

# ───────────────────────── projection of the scene into the drawings ─────────────────────────
VIEW_AXES = {"elevation": ("z", "x", "y", -1), "front": ("x", "z", "y", +1), "plan": ("y", "x", "z", +1)}
PROF_AXES = {"x": ("y", "z"), "y": ("z", "x"), "z": ("x", "y")}

def clip_half(poly, i, c, keep_ge):
    """✂️ Sutherland-Hodgman clip of a polygon against the half plane coordinate i >= c (or <= c)."""
    inside = (lambda p: p[i] >= c - 1e-12) if keep_ge else (lambda p: p[i] <= c + 1e-12)
    out = []
    for k in range(len(poly)):
        a, b = poly[k], poly[(k + 1) % len(poly)]
        if inside(a):
            out.append(a)
        if inside(a) != inside(b):
            t = (c - a[i]) / (b[i] - a[i])
            out.append(tuple(a[j] + t * (b[j] - a[j]) for j in range(2)))
    return out

def crossings(rings, i, c):
    """📏 The intervals of the other coordinate in which the line coordinate i = c runs inside the rings (even-odd)."""
    v = []
    for poly in rings:
        for k in range(len(poly)):
            a, b = poly[k], poly[(k + 1) % len(poly)]
            if (a[i] <= c) != (b[i] <= c):
                t = (c - a[i]) / (b[i] - a[i])
                v.append(a[1 - i] + t * (b[1 - i] - a[1 - i]))
    v.sort()
    return [(v[k], v[k + 1]) for k in range(0, len(v) - 1, 2) if v[k + 1] - v[k] > 1e-6]

def rect(x0, x1, y0, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]

def thick(pts, r, b0=0.0, b1=0.0, n=8):
    """〰️ The outline of a polyline of half width r (mitred joins); each end is flat (a cut) or bulges by `b0`, `b1`: the half ellipse of an end face that is turned towards the viewer, or the half circle of radius r that closes a joint between two runs of one pipe."""
    P = [pts[0]]
    for p in pts[1:]:
        if math.hypot(p[0] - P[-1][0], p[1] - P[-1][1]) > 1e-4:
            P.append(p)
    if len(P) < 2:
        return None
    left, right = [], []
    for k, p in enumerate(P):
        a = P[k - 1] if k > 0 else None
        b = P[k + 1] if k < len(P) - 1 else None
        dirs = []
        for u, v in ((a, p), (p, b)):
            if u is not None and v is not None:
                L = math.hypot(v[0] - u[0], v[1] - u[1])
                dirs.append(((v[0] - u[0]) / L, (v[1] - u[1]) / L))
        nx = sum(-d[1] for d in dirs); ny = sum(d[0] for d in dirs)
        L = math.hypot(nx, ny)
        if L < 1e-9:
            nx, ny, L = -dirs[0][1], dirs[0][0], 1.0
        nx, ny = nx / L, ny / L
        m = r / max(0.3, nx * -dirs[0][1] + ny * dirs[0][0])
        left.append((p[0] + nx * m, p[1] + ny * m)); right.append((p[0] - nx * m, p[1] - ny * m))
    def cap(c, o, g, bulge):
        L = math.hypot(g[0] - o[0], g[1] - o[1])
        t = ((g[0] - o[0]) / L, (g[1] - o[1]) / L)
        return [(c[0] - t[1] * r * math.cos(math.pi * k / n) + t[0] * bulge * math.sin(math.pi * k / n), c[1] + t[0] * r * math.cos(math.pi * k / n) + t[1] * bulge * math.sin(math.pi * k / n)) for k in range(1, n)] if bulge > 1e-6 else []
    return left + cap(P[-1], P[-2], P[-1], b1) + right[::-1] + cap(P[0], P[1], P[0], b0)

def inside(pt, poly):
    x, y = pt
    c = False
    for k in range(len(poly)):
        a, b = poly[k], poly[(k + 1) % len(poly)]
        if (a[1] > y) != (b[1] > y) and x < a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]):
            c = not c
    return c

def refine(values, step):
    """🪜 Sorted breakpoints with further ones in between so that no gap is wider than the step."""
    out = []
    for a, b in zip(values, values[1:]):
        n = max(1, math.ceil((b - a) / step))
        out.extend(a + (b - a) * k / n for k in range(n))
    return out + values[-1:]

def merged_faces(pieces):
    """🧩 The pieces with the uncut rectangles of one wall layer at one depth joined into one face with its openings as holes, so a rendered facade shows no joints at the jambs."""
    groups, out = {}, []
    for p in pieces:
        name = getattr(p["el"], "merge", None)
        if name is None or p["cut"] or len(p["pts"]) != 4 or p["holes"]:
            out.append(p)
        else:
            groups.setdefault((name, round(p["key"], 6)), []).append(p)
    for (name, key), group in groups.items():
        if len(group) == 1:
            out.append(group[0])
            continue
        boxes = [(min(q[0] for q in p["pts"]), min(q[1] for q in p["pts"]), max(q[0] for q in p["pts"]), max(q[1] for q in p["pts"])) for p in group]
        xs = sorted({round(v, 6) for b in boxes for v in (b[0], b[2])})
        ys = sorted({round(v, 6) for b in boxes for v in (b[1], b[3])})
        full = {(i, j) for i in range(len(xs) - 1) for j in range(len(ys) - 1) if any(b[0] - 1e-6 <= (xs[i] + xs[i + 1]) / 2 <= b[2] + 1e-6 and b[1] - 1e-6 <= (ys[j] + ys[j + 1]) / 2 <= b[3] + 1e-6 for b in boxes)}
        edges = {}
        for i, j in full:
            for a, b, n in (((i, j), (i + 1, j), (i, j - 1)), ((i + 1, j), (i + 1, j + 1), (i + 1, j)), ((i + 1, j + 1), (i, j + 1), (i, j + 1)), ((i, j + 1), (i, j), (i - 1, j))):
                if n not in full:
                    edges.setdefault(a, []).append(b)
        rings = []
        while edges:
            start = next(iter(edges))
            ring, at = [start], start
            while True:
                nxt = edges[at].pop()
                if not edges[at]:
                    del edges[at]
                if nxt == start:
                    break
                ring.append(nxt)
                at = nxt
            pts = [(xs[i], ys[j]) for i, j in ring]
            slim = [q for k, q in enumerate(pts) if not ((pts[k - 1][0] == q[0] == pts[(k + 1) % len(pts)][0]) or (pts[k - 1][1] == q[1] == pts[(k + 1) % len(pts)][1]))]
            area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(slim, slim[1:] + slim[:1])) / 2
            rings.append((area, slim))
        outers = [r for a, r in rings if a > 0]
        holes = [r for a, r in rings if a < 0]
        for n, outer in enumerate(outers):
            mine = [h for h in holes if inside(h[0], outer) or inside(((h[0][0] + h[2][0]) / 2, (h[0][1] + h[2][1]) / 2), outer)]
            out.append({"el": group[0]["el"], "pts": outer, "holes": mine, "cut": False, "key": key, "tag": name + ("" if len(outers) == 1 else f"-{n + 1}")})
    return out

def project(E, view, facing="forward", cut=None, ground_cut=False, every_region=False):
    """🎞️ The parts of a scene as painted pieces of one drawing, far to near: dicts with el, pts, holes, cut, key, tag."""
    d, ax, ay, sign = VIEW_AXES[view]
    if facing == "reverse":
        sign = -sign
    keep_ge = sign < 0
    pieces = []
    for e0 in E:
        for e in e0.copies():
            k = getattr(e, "k", None)
            tag = e.id if k is None else f"{e.id}-{k + 1}"
            if e0.pipe is not None:
                r = e0.pipe[1]
                for n, run in enumerate(e0.runs):
                    idx = "xyz".index(d)
                    parts, cur = [], []
                    for a, b in zip(run, run[1:]):
                        ia = cut is None or (a[idx] >= cut if keep_ge else a[idx] <= cut)
                        ib = cut is None or (b[idx] >= cut if keep_ge else b[idx] <= cut)
                        if ia and ib:
                            cur = cur or [a]
                            cur.append(b)
                        else:
                            if ia != ib:
                                t = (cut - a[idx]) / (b[idx] - a[idx])
                                m = tuple(a[j] + t * (b[j] - a[j]) for j in range(3))
                                cur = (cur or [a]) + [m] if ia else [m, b]
                                mm = ("xyz".index(ax), "xyz".index(ay))
                                c8 = [(m[mm[0]] + r * math.cos(math.radians(22.5 + 45 * q)), m[mm[1]] + r * math.sin(math.radians(22.5 + 45 * q))) for q in range(8)]
                                pieces.append({"el": e0, "pts": c8, "holes": [], "cut": True, "key": 1e9, "tag": f"{tag}-cut-{n + 1}"})
                                if ia:
                                    parts.append(cur); cur = []
                            elif cur:
                                parts.append(cur); cur = []
                    if cur:
                        parts.append(cur)
                    for m, part in enumerate(parts):
                        mm = ("xyz".index(ax), "xyz".index(ay))
                        towards = lambda a, b: r * abs(b[idx] - a[idx]) / math.dist(a, b)
                        b0 = 0.0 if part[0] is not run[0] else r if n else towards(part[0], part[1])
                        b1 = 0.0 if part[-1] is not run[-1] else r if n < len(e0.runs) - 1 else towards(part[-2], part[-1])
                        pl = thick([(p[mm[0]], p[mm[1]]) for p in part], r, b0, b1)
                        if pl is None:
                            c0 = part[0]
                            pl = [(c0[mm[0]] + r * math.cos(math.radians(22.5 + 45 * q)), c0[mm[1]] + r * math.sin(math.radians(22.5 + 45 * q))) for q in range(8)]
                        near = (max if sign > 0 else min)(p[idx] for p in part)
                        pieces.append({"el": e0, "pts": pl, "holes": [], "cut": False, "key": sign * near, "tag": f"{tag}-run-{n + 1}" + (f"-{m + 1}" if len(parts) > 1 else "")})
                continue
            b = e.box()
            lo, hi = b[d]
            straddle = False
            if cut is not None:
                if keep_ge:
                    if hi <= cut + 1e-9:
                        continue
                    straddle = lo < cut - 1e-9
                else:
                    if lo >= cut - 1e-9:
                        continue
                    straddle = hi > cut + 1e-9
            near = cut if straddle else (hi if sign > 0 else lo)
            key = sign * near
            cut_key = key
            far = e.glass and e.sheet and not getattr(e0, "clear", False)
            if far:
                key = -1e9 + 1
            names = PROF_AXES[e.axis]
            if e.axis == d:
                m = (names.index(ax), names.index(ay))
                f = lambda ring: [(q[m[0]], q[m[1]]) for q in ring]
                pieces.append({"el": e, "pts": f(e.prof), "holes": [f(h) for h in e.holes], "cut": straddle, "key": cut_key if straddle else key, "tag": tag})
            else:
                i = names.index(d)
                o = names[1 - i]
                poly = clip_half(e.prof, i, cut, keep_ge) if straddle else e.prof
                if len(poly) >= 3:
                    stops = sorted({round(q[1 - i], 9) for q in poly})
                    bands = []
                    for oa, ob in zip(stops, stops[1:]):
                        mid = (oa + ob) / 2
                        hits = [qa[i] + (mid - qa[1 - i]) * (qb[i] - qa[i]) / (qb[1 - i] - qa[1 - i]) for qa, qb in zip(poly, poly[1:] + poly[:1]) if (qa[1 - i] > mid) != (qb[1 - i] > mid)]
                        if not hits:
                            continue
                        near_band = round(max(hits) if sign > 0 else min(hits), 6)
                        if bands and abs(bands[-1][2] - near_band) < 1e-6 and abs(bands[-1][1] - oa) < 1e-9:
                            bands[-1][1] = ob
                        else:
                            bands.append([oa, ob, near_band])
                    for n, (oa, ob, near_band) in enumerate(bands):
                        R = rect(oa, ob, e.a0, e.a1) if o == ax else rect(e.a0, e.a1, oa, ob)
                        pieces.append({"el": e, "pts": R, "holes": [], "cut": False, "key": -1e9 + 1 if far else sign * near_band - (1e-6 if straddle else 0), "tag": tag if len(bands) == 1 else f"{tag}-face-{n + 1}"})
                if straddle:
                    for n, (u0, u1) in enumerate(crossings([e.prof] + e.holes, i, cut)):
                        R = rect(u0, u1, e.a0, e.a1) if o == ax else rect(e.a0, e.a1, u0, u1)
                        pieces.append({"el": e, "pts": R, "holes": [], "cut": True, "key": cut_key, "tag": f"{tag}-cut-{n + 1}"})
    if ground_cut:
        for p in pieces:
            if p["el"].role == "ground" and view != "plan":
                p["cut"] = True
    pieces = merged_faces(pieces)
    pieces.sort(key=lambda p: p["key"])
    def bbox(pts):
        return (min(q[0] for q in pts), min(q[1] for q in pts), max(q[0] for q in pts), max(q[1] for q in pts))
    boxes = [bbox(p["pts"]) for p in pieces]
    opaque = [not (p["el"].glass and p["el"].sheet) for p in pieces]
    keep = []
    for n, p in enumerate(pieces):
        if os.environ.get("NOCULL"):
            keep.append(p)
            continue
        x0, y0, x1, y1 = boxes[n]
        hidden = True
        cand = [m for m in range(n + 1, len(pieces)) if opaque[m] and pieces[m]["key"] > p["key"] + 1e-9 and boxes[m][0] < x1 and boxes[m][2] > x0 and boxes[m][1] < y1 and boxes[m][3] > y0]
        if not cand:
            hidden = False
        else:
            cand.sort(key=lambda m: -(boxes[m][2] - boxes[m][0]) * (boxes[m][3] - boxes[m][1]))
            xs = sorted({x0, x1} | {v for m in cand for v in (boxes[m][0], boxes[m][2]) if x0 < v < x1})
            ys = sorted({y0, y1} | {v for m in cand for v in (boxes[m][1], boxes[m][3]) if y0 < v < y1})
            if len(p["pts"]) != 4 or any(len(pieces[m]["pts"]) != 4 or pieces[m]["holes"] for m in cand):
                xs = refine(xs, 0.05)
                ys = refine(ys, 0.05)
            for xa, xb in zip(xs, xs[1:]):
                for ya, yb in zip(ys, ys[1:]):
                    pt = ((xa + xb) / 2, (ya + yb) / 2)
                    if len(p["pts"]) != 4 and not inside(pt, p["pts"]):
                        continue
                    if not any(boxes[m][0] <= pt[0] <= boxes[m][2] and boxes[m][1] <= pt[1] <= boxes[m][3] and inside(pt, pieces[m]["pts"]) and not any(inside(pt, h) for h in pieces[m]["holes"]) for m in cand):
                        hidden = False
                        break
                if not hidden:
                    break
        if not hidden:
            keep.append(p)
        p["hidden"] = hidden
    if every_region:
        drawn = {p["el"].region for p in keep}
        for region in sorted({p["el"].region for p in pieces if p["el"].region} - drawn):
            keep.append(max((p for p in pieces if p["el"].region == region), key=lambda p: p["key"]))
        keep.sort(key=lambda p: p["key"])
    return keep

CUT_PEN = {50: 0.5, 100: 0.35, 200: 0.25, 500: 0.18}

def shapes_of(pieces, view, scale, prefix=""):
    """✏️ The shapes of painted pieces in the frame of their bone (side elevation: bone-local; front and plan: rest coordinates)."""
    out = []
    for n, p in enumerate(pieces):
        e = p["el"]
        ox, oy, _ = BONES[e.bone] if view == "elevation" else (0.0, 0.0, 0.0)
        s = {"id": prefix + p["tag"], "bone": e.bone, "role": "glazing" if (e.glass and not p["cut"]) else "body", "z": n + 1, "filled": True, "tone": e.tone}
        if e.region:
            s["region"] = e.region
        s["material"] = e.mat
        if getattr(e, "clear", False) and not p["cut"]:
            s["filled"] = False
        if p["cut"]:
            s["cut"] = True
            s["penMm"] = CUT_PEN[scale]
            h = HATCH_OF.get(e.mat)
            if h and scale != 500:
                s["hatch"] = h
            s["tone"] = 0.97 if h and scale != 500 else min(e.tone, 0.45)
            if e.glass:
                s["role"] = "body"
        pts = [(r5(x - ox), r5(y - oy)) for x, y in p["pts"]]
        xs = sorted(set(q[0] for q in pts)); ys = sorted(set(q[1] for q in pts))
        if len(pts) == 4 and len(xs) == 2 and len(ys) == 2 and not p["holes"]:
            s.update({"kind": "rect", "x": xs[0], "y": ys[0], "w": r5(xs[1] - xs[0]), "h": r5(ys[1] - ys[0])})
        elif p["holes"]:
            d = ""
            for ring in [pts] + [[(r5(x - ox), r5(y - oy)) for x, y in h] for h in p["holes"]]:
                d += "M " + " L ".join(f"{x} {y}" for x, y in ring) + " Z "
            s.update({"kind": "path", "d": d.strip()})
        else:
            s.update({"kind": "poly", "points": [list(q) for q in pts], "closed": True})
        if e.glass and not e.sheet and not p["cut"]:
            back = {**s, "id": s["id"] + "-interior", "role": "body", "tone": 0.3}
            if e.bone in ("slider", "hatch-lid"):
                hx, hy, _ = BONES["house"] if view == "elevation" else (0.0, 0.0, 0.0)
                rest = [(r5(x - hx), r5(y - hy)) for x, y in p["pts"]]
                back.update({"bone": "house", "kind": "poly", "points": [list(q) for q in rest], "closed": True})
                for k in ("x", "y", "w", "h", "d"):
                    back.pop(k, None)
            out.append(back)
        out.append(s)
    for n, s in enumerate(out):
        s["z"] = n + 1
    return out

# ───────────────────────── annotations of the architectural drawings (world metres, bone site) ─────────────────────────
def ann(id, pts, role="texture", closed=False, filled=False, tone=0.1, pen=None, z=9000):
    s = {"id": id, "bone": "site", "role": role, "z": z, "filled": filled, "tone": tone, "kind": "poly", "points": [[r5(x), r5(y)] for x, y in pts], "closed": closed}
    if pen:
        s["penMm"] = pen
    return s

def arc(cx, cy, r, a0, a1, n=8):
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * k / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * k / n))) for k in range(n + 1)]

# hinged doors: (id, hinge lx, hinge lz, angle of the closed leaf, angle of the open leaf, leaf width)
DOORS = [
    ("entrance", 0.40, 4.10, 90, 0, 0.9), ("master", 0.55, -5.72, 0, -90, 0.9), ("bedroom", 1.72, -3.40, 90, 0, 0.9), ("bath", 1.72, -1.30, 90, 0, 0.9),
    ("technical", 3.08, 4.60, 90, 180, 0.9),
]
# fittings drawn in the floor plan below the cut plane: (id, lx0, lx1, lz0, lz1)
FITTINGS = [
    ("kitchen-counter", 6.52, 7.12, 3.40, 6.10), ("kitchen-island", 8.30, 9.20, 1.80, 4.20), ("dining-table", 9.80, 10.70, 0.90, 3.10), ("sofa", 13.40, 15.90, 4.90, 5.80), ("sofa-return", 15.00, 15.90, 3.40, 4.90),
    ("bathtub", 4.30, 6.10, -1.90, -1.10), ("washbasin", 2.60, 3.80, -0.15, 0.40), ("toilet", 5.45, 6.10, -0.60, -0.20), ("master-bed", 2.30, 4.30, -8.90, -7.10), ("master-wardrobe", 0.40, 1.00, -9.10, -6.40),
    ("bedroom-bed", 4.00, 6.00, -4.90, -3.50), ("bedroom-wardrobe", 1.72, 2.32, -5.50, -3.60), ("hall-wardrobe", 3.30, 5.80, 2.98, 3.58), ("buffer-tank", 5.50, 6.30, 5.20, 6.00), ("heat-pump-indoor", 3.40, 4.40, 5.40, 6.10),
]
def label(id, en, de, x, y, size, anchor="middle", weight=None, turn=0):
    """🔤 A text of the drawing in both languages: anchor (x, y) on the baseline in metres, size is the paper height in millimetres, turn the counter-clockwise rotation about the anchor in degrees."""
    t = {"kind": "text", "id": id, "x": r5(x), "y": r5(y), "text": T(en, de), "sizeMm": size, "anchor": anchor}
    if weight:
        t["weight"] = weight
    if turn:
        t["rotationDeg"] = turn
    return t

def figure(v, signed=False):
    """🔢 A length or level in metres with two decimals as text of both languages (decimal point, decimal comma; a level carries its sign, the minus is the true minus sign)."""
    en = ("±0.00" if signed and abs(v) < 5e-3 else f"{v:+.2f}" if signed else f"{v:.2f}").replace("-", "−")
    return en, en.replace(".", ",")

NAME_EN, NAME_DE = "Garden Veranda House", "Gartenhaus mit Veranda"
ROOMS = [  # (id, en, de, short en, short de, net area m2, label lx, label lz)
    ("living", "Living", "Wohnen", "Living", "Wohnen", 31.2, 13.75, 2.4), ("kitchen-dining", "Kitchen and dining", "Kochen und Essen", "Kitchen", "Kochen", 25.5, 11.8, 2.4), ("hall", "Entrance hall", "Eingangshalle", "Hall", "Eingangshalle", 25.2, 3.2, 1.2), ("technical", "Technical room", "Technikraum", "Plant", "Technikraum", 7.7, 4.7, 4.5),
    ("corridor", "Corridor", "Flur", "Corridor", "Flur", 7.2, 1.06, -2.6), ("bath", "Bathroom", "Bad", "Bath", "Bad", 10.1, 3.6, -1.0), ("bedroom", "Bedroom", "Schlafzimmer", "Bedroom", "Schlafzimmer", 15.7, 4.0, -2.9), ("master", "Master bedroom", "Elternzimmer", "Master", "Elternzimmer", 19.3, 4.2, -6.4), ("loggia", "Loggia", "Loggia", "Loggia", "Loggia", 7.2, 17.16, 3.25),
]
SIZE = {50: 1.8, 100: 1.4, 200: 1.2, 500: 1.8}        # paper height of the lettering in millimetres
SIZE_MINOR = {50: 1.4, 100: 1.2, 200: 1.2, 500: 1.4}  # opening chains and level figures

def mm(scale, v):
    return v * scale / 1000

SECTION_A_Z = HZ + 5.6     # longitudinal section through stair, hatch and cantilever (world z)
SECTION_B_X = HX + 10.5    # cross section through stair, hatch and veranda (world x)
SECTION_C_X = HX + 15.5    # cross section through the cantilever, the roof balcony and the pipe handrail (world x)

def chain(id, axis, at, stops, scale, size, tick=0.25, side=-1, avoid=(), nudge=None, reverse=False):
    """📏 A dimension chain: base line with ticks at the stops and the lengths in metres as text along each field that has room for its figure (above a horizontal chain; turned by 90 degrees left of a vertical one, right of it with side 1, and placed for the mirrored paper of a reverse drawing with reverse); a figure of a narrow field stands clear of the ticks, a figure steps aside of the section lines listed in avoid without leaving its field and by the metres nudge gives for its field."""
    out = []
    ordered = sorted(set(stops))
    h = mm(scale, size)
    for n, (p, q) in enumerate(zip(ordered, ordered[1:])):
        en, de = figure(q - p)
        width = len(en) * 0.6 * h
        half = width / 2 + mm(scale, 0.6)
        mid = (p + q) / 2 + (nudge or {}).get(n, 0.0)
        for cut in avoid:
            if abs(mid - cut) < half:
                gap = width + mm(scale, 0.8)
                mid = cut - half if cut - 2 * half > p else cut + half if cut + 2 * half < q else (p + cut) / 2 if cut - p >= max(gap, q - cut) else (cut + q) / 2 if q - cut >= gap else mid
        if q - p > width + 0.7 * tick + 0.1:
            off = mm(scale, 0.6)
        elif q - p > width + mm(scale, 1.0):
            off = tick / 2 + mm(scale, 0.4)
        else:
            raise ValueError(f"{id}: no room for the figure {en} at 1:{scale}")
        if axis == "x":
            out.append(label(f"{id}-figure-{n + 1}", en, de, mid, at + off, size))
        else:
            out.append(label(f"{id}-figure-{n + 1}", en, de, at + off if reverse else at - off if side < 0 else at + off + h, mid, size, turn=90))
    a, b = min(stops), max(stops)
    out.append(ann(f"{id}-line", [(a, at), (b, at)] if axis == "x" else [(at, a), (at, b)]))
    for n, s in enumerate(ordered):
        p = [(s - tick / 2, at - tick / 2), (s + tick / 2, at + tick / 2)] if axis == "x" else [(at - tick / 2, s - tick / 2), (at + tick / 2, s + tick / 2)]
        out.append(ann(f"{id}-tick-{n + 1}", p, pen=0.25))
        e = [(s, at - tick), (s, at + tick)] if axis == "x" else [(at - tick, s), (at + tick, s)]
        out.append(ann(f"{id}-ext-{n + 1}", e))
    return out

def north_arrow(cx, cz, scale, r=1.0):
    """🧭 The north arrow of a plan with its letter as text."""
    return [label("north-letter", "N", "N", cx, cz + r + mm(scale, 0.6), SIZE[scale], weight="bold"), ann("north-circle", arc(cx, cz, r, 0, 360, 24), closed=True), ann("north-needle", [(cx - 0.35 * r, cz - 0.6 * r), (cx, cz + r), (cx + 0.35 * r, cz - 0.6 * r), (cx, cz - 0.3 * r)], closed=True, filled=True, tone=0.1)]

def plan_annotations(scale, floor):
    out = []
    w = lambda lx, lz: (lx + HX, lz + HZ)
    if floor:
        if scale <= 100:
            for id, x0, x1, z0, z1 in FITTINGS:
                out.append(ann(f"fitting-{id}", [w(x0, z0), w(x1, z0), w(x1, z1), w(x0, z1)], role="detail", closed=True, filled=True, tone=0.97, z=8000))
            out.append(ann("fitting-sink", arc(*w(6.82, 4.7), 0.2, 0, 360, 12), closed=True, z=8001))
            out.append(ann("fitting-hob", [w(6.62, 5.2), w(7.02, 5.2), w(7.02, 5.8), w(6.62, 5.8)], closed=True, z=8001))
            out.append(ann("fitting-basin-bowl", arc(*w(3.2, 0.12), 0.2, 0, 360, 12), closed=True, z=8001))
            out.append(ann("fitting-tub-inner", [w(4.4, -1.8), w(6.0, -1.8), w(6.0, -1.2), w(4.4, -1.2)], closed=True, z=8001))
            out.append(ann("fitting-bed-pillow", [w(2.4, -8.8), w(4.2, -8.8), w(4.2, -8.3), w(2.4, -8.3)], closed=True, z=8001))
        for id, hx, hz, ac, ao, lw in DOORS:
            h = w(hx, hz)
            out.append(ann(f"door-{id}-leaf", [h, (h[0] + lw * math.cos(math.radians(ao)), h[1] + lw * math.sin(math.radians(ao)))], role="detail", z=8100))
            if scale <= 100:
                out.append(ann(f"door-{id}-swing", arc(h[0], h[1], lw, ac, ao, 8), z=8100))
        z0, z1 = STAIR_Z
        ncut = 6
        for k in range(N_RISE):
            x = STAIR_X0 + k * GOING_IN
            if scale == 200 and k % 2:
                continue
            out.append(ann(f"stair-riser-{k + 1}", [w(x, z0), w(x, z1)], z=8200) if k <= ncut else ann(f"stair-riser-{k + 1}", [w(x, z0), w(x, z0 + 0.3)], z=8200))
        xc = STAIR_X0 + ncut * GOING_IN + 0.1
        out.append(ann("stair-break", [w(xc - 0.1, z0), w(xc + 0.1, z1)], pen=0.25, z=8201))
        zm = (z0 + z1) / 2
        out.append(ann("stair-arrow", [w(STAIR_X0, zm), w(xc, zm)], z=8202))
        out.append(ann("stair-arrow-head", [w(xc, zm), w(xc - 0.3, zm + 0.12), w(xc - 0.3, zm - 0.12)], closed=True, filled=True, tone=0.1, z=8202))
        out.append(ann("stair-start", arc(*w(STAIR_X0, zm), 0.06, 0, 360, 8), closed=True, filled=True, tone=0.1, z=8202))
        out.append(ann("slider-direction", [w(12.2, 0.5), w(10.2, 0.5)], z=8203))
        out.append(ann("slider-direction-head", [w(10.2, 0.5), w(10.5, 0.6), w(10.5, 0.4)], closed=True, filled=True, tone=0.1, z=8203))
        out.append(ann("level-ffl", [w(3.0, 2.0), w(3.3, 2.3), w(2.7, 2.3)], closed=True, z=8204))
        out.append(label("level-ffl-figure", *figure(0.0, True), w(3.0, 2.0)[0], w(3.0, 2.0)[1] + 0.3 + mm(scale, 0.5), SIZE_MINOR[scale]))
        h = mm(scale, SIZE[scale])
        for id, en, de, short_en, short_de, area, lx, lz in ROOMS:
            x, z = w(lx, lz)
            if scale == 200:
                out.append(label(f"room-{id}-name", short_en, short_de, x, z - 0.35 * h, SIZE[scale]))
            else:
                out.append(label(f"room-{id}-name", en, de, x, z + 0.2 * h, SIZE[scale]))
                out.append(label(f"room-{id}-area", f"{area:.1f} m²", f"{area:.1f} m²".replace(".", ","), x, z - 0.25 * h - mm(scale, SIZE_MINOR[scale]), SIZE_MINOR[scale]))
    stops_x = [HX, HX + WING_W, HX + CX, HX + BAR_L]
    stops_z = [HZ - WING_L, HZ, HZ + BAR_W]
    out += chain("dim-south-outer", "x", HZ - WING_L - 4.0, stops_x, scale, SIZE[scale], avoid=(SECTION_B_X, SECTION_C_X))
    out += chain("dim-west-outer", "z", HX - 5.0, stops_z, scale, SIZE[scale], avoid=(SECTION_A_Z,), nudge={1: -1.0})
    if floor and scale <= 100:
        ox = sorted({HX, HX + BAR_L, *[HX + v for o in OPENINGS["n-bar"] for v in o[:2]]})
        out += chain("dim-north-openings", "x", HZ + BAR_W + 1.4, ox, scale, SIZE_MINOR[scale], avoid=(SECTION_B_X, SECTION_C_X))
        oz = sorted({HZ - WING_L, HZ + BAR_W, *[HZ + v for o in OPENINGS["w"] for v in o[:2]]})
        out += chain("dim-west-openings", "z", HX - 3.7, oz, scale, SIZE_MINOR[scale], avoid=(SECTION_A_Z,), nudge={len(oz) - 2: 0.25})
        oe = sorted({HZ, HZ + BAR_W, *[HZ + v for o in OPENINGS["e-tip"] for v in o[:2]]})
        out += chain("dim-loggia", "x", HZ - 3.9, [HX + CX, HX + GLASS_X, HX + BAR_L], scale, SIZE_MINOR[scale], avoid=(SECTION_C_X,))
        out += chain("dim-east-openings", "z", HX + BAR_L + 1.6, oe, scale, SIZE_MINOR[scale], avoid=(SECTION_A_Z,))
    else:
        if not floor:
            x, z = w(4.0, 3.2)
            out.append(ann("level-roof", [(x, z), (x + 0.3, z + 0.3), (x - 0.3, z + 0.3)], closed=True, z=8204))
            out.append(label("level-roof-figure", *figure(ROOF_TOP - FFL, True), x, z + 0.3 + mm(scale, 0.5), SIZE_MINOR[scale]))
    out += north_arrow(PLOT_X[1] - 2.6, PLOT_Z[1] - 3.4, scale)
    return out

def level_marks(view, levels, scale, reverse=False):
    """📶 Level triangles with their figures as text beside a section or elevation (±0.00 is the finished ground floor) and, on the other side, the chain of the storey heights with the overall height from the terrain to the top of the pipe rail; a reverse drawing flips them together with its geometry."""
    out = []
    lo, hi = PLOT_X if view == "elevation" else PLOT_Z
    x = lo + 1.2
    k = 2.4 if scale == 500 else 1.0
    small = 1.2 if scale == 500 else SIZE_MINOR[scale]
    for n, y in enumerate(levels):
        out.append(label(f"level-figure-{n + 1}", *figure(y - FFL, True), x + 0.45 * k, y + mm(scale, 0.4), small, "start"))
        out.append(ann(f"level-{n + 1}", [(x, y), (x - 0.25 * k, y + 0.35 * k), (x + 0.25 * k, y + 0.35 * k)], closed=True, filled=abs(y - FFL) < 1e-9, tone=0.1))
        out.append(ann(f"level-line-{n + 1}", [(x - 0.6 * k, y), (x + 0.45 * k + mm(scale, 0.62 * 5 * small), y)]))
    top = PIPE_Y + PIPE_D / 2
    tick = 0.6 if scale == 500 else 0.25
    if scale != 500:
        out += chain("dim-heights", "z", hi - 2.4, [0.0, FFL, ROOF_TOP, PARAPET] if scale <= 100 else [0.0, FFL, PARAPET], scale, SIZE_MINOR[scale], tick, reverse=reverse)
    out += chain("dim-height-overall", "z", hi - 1.2, [0.0, top], scale, SIZE_MINOR[scale], tick, reverse=reverse)
    return out

ZONES = [  # rooms named in the schematic floor plan of 1:500: (id, en, de, label lx, label lz, turn)
    ("hall", "Entrance hall", "Eingangshalle", 3.3, 1.2, 0), ("kitchen-dining", "Kitchen", "Kochen", 8.75, 2.9, 0), ("living", "Living", "Wohnen", 14.75, 2.9, 0), ("loggia", "Loggia", "Loggia", 17.45, 3.25, 90),
    ("bath", "Bathroom", "Bad", 3.25, -1.2, 0), ("bedroom", "Bedroom", "Schlafzimmer", 3.25, -3.9, 0), ("master", "Master bedroom", "Elternzimmer", 3.25, -7.6, 0),
]

def schematic_plan_annotations():
    """🗺️ The lettering of the schematic floor plan of 1:500: room names without partitions, the floor level, the outer dimensions and north."""
    x, z = HX + 3.3, HZ + 3.6
    out = [ann("level-ffl", [(x, z), (x + 0.6, z + 0.6), (x - 0.6, z + 0.6)], closed=True, z=8204), label("level-ffl-figure", *figure(0.0, True), x, z + 0.6 + mm(500, 0.5), 1.2)]
    for id, en, de, lx, lz, turn in ZONES:
        out.append(label(f"room-{id}-name", en, de, HX + lx, HZ + lz, 1.2, turn=turn))
    out += chain("dim-south-outer", "x", HZ - WING_L - 3.0, [HX, HX + WING_W, HX + CX, HX + BAR_L], 500, SIZE_MINOR[500], 0.6)
    out += chain("dim-west-outer", "z", HX - 4.6, [HZ - WING_L, HZ, HZ + BAR_W], 500, SIZE_MINOR[500], 0.6, nudge={1: -1.6})
    out += north_arrow(PLOT_X[1] - 3.0, PLOT_Z[1] - 4.5, 500, 1.4)
    return out

def site_annotations():
    out = [ann("plot-boundary", [(PLOT_X[0] + 0.05, PLOT_Z[0] + 0.05), (PLOT_X[1] - 0.05, PLOT_Z[0] + 0.05), (PLOT_X[1] - 0.05, PLOT_Z[1] - 0.05), (PLOT_X[0] + 0.05, PLOT_Z[1] - 0.05)], role="detail", closed=True, pen=0.25)]
    out += north_arrow(PLOT_X[1] - 3.0, PLOT_Z[1] - 4.5, 500, 1.4)
    out.append(label("house-name", NAME_EN, NAME_DE, 6.5, -6.0, SIZE[500], weight="bold"))
    out.append(ann("access-arrow", [(PLOT_X[0] + 0.5, HZ + 4.5), (PLOT_X[0] + 3.5, HZ + 4.5)], role="detail"))
    out.append(ann("access-arrow-head", [(PLOT_X[0] + 3.5, HZ + 4.5), (PLOT_X[0] + 2.6, HZ + 4.9), (PLOT_X[0] + 2.6, HZ + 4.1)], role="detail", closed=True, filled=True, tone=0.1))
    out += chain("dim-plot-south", "x", PLOT_Z[0] + 1.2, [PLOT_X[0], HX, HX + BAR_L, PLOT_X[1]], 500, SIZE[500], 0.6)
    out += chain("dim-plot-west", "z", PLOT_X[0] + 1.6, [PLOT_Z[0], HZ - WING_L, HZ + BAR_W, PLOT_Z[1]], 500, SIZE[500], 0.6, side=1, nudge={0: 1.0})
    for n, (x, z) in enumerate(((PLOT_X[0] + 5.5, PLOT_Z[0] + 4), (PLOT_X[1] - 4, PLOT_Z[0] + 4), (PLOT_X[1] - 4, PLOT_Z[1] - 8), (PLOT_X[0] + 5.5, PLOT_Z[1] - 3))):
        out.append(ann(f"spot-level-{n + 1}", [(x - 0.5, z), (x + 0.5, z), (x, z), (x, z - 0.5), (x, z + 0.5)], role="detail"))
        out.append(label(f"spot-level-figure-{n + 1}", *figure(0.0 - FFL, True), x + 0.8, z + 0.3, SIZE_MINOR[500], "start"))
    return out

def drawings(E, scale):
    """🗂️ The architectural drawing set of one scale."""
    D = []
    def add(id, kind, en, de, view, facing="forward", cut=None, label=None, storey=None, extra=()):
        pieces = project(E, view, facing, cut, ground_cut=view != "plan")
        d = {"id": id, "kind": kind, "title": T(en, de), "viewpoint": view, "facing": facing}
        if cut is not None:
            d["section"] = {"plane": r5(cut), "label": label, "retained": "far"}
        if storey:
            d["storey"] = storey
        d["geometry"] = shapes_of(pieces, view, scale) + list(extra)
        D.append(d)
    lv = [0.0, FFL, ROOF_TOP, PARAPET, PIPE_Y + PIPE_D / 2]
    if scale != 500:
        add("ground-floor-plan", "floor-plan", "Ground floor plan", "Grundriss Erdgeschoss", "plan", cut=FFL + 1.0, label=T("Ground floor", "Erdgeschoss"), storey="ground-floor", extra=plan_annotations(scale, True))
        add("roof-plan", "roof-plan", "Roof plan", "Dachaufsicht", "plan", extra=plan_annotations(scale, False))
        add("section-a", "section", "Longitudinal section A-A", "Längsschnitt A-A", "elevation", cut=SECTION_A_Z, label=T("A-A", "A-A"), extra=level_marks("elevation", lv, scale))
        add("section-b", "section", "Cross section B-B", "Querschnitt B-B", "front", cut=SECTION_B_X, label=T("B-B", "B-B"), extra=level_marks("front", lv, scale))
        add("section-c", "section", "Cross section C-C", "Querschnitt C-C", "front", cut=SECTION_C_X, label=T("C-C", "C-C"), extra=level_marks("front", lv, scale))
    marks = lambda view, reverse=False: level_marks(view, lv if scale != 500 else [0.0, FFL, PARAPET], scale, reverse)
    if scale == 500:
        add("site-plan", "site-plan", "Site plan", "Lageplan", "plan", extra=site_annotations())
        add("ground-floor-plan", "floor-plan", "Ground floor plan", "Grundriss Erdgeschoss", "plan", cut=FFL + 1.0, label=T("Ground floor", "Erdgeschoss"), storey="ground-floor", extra=schematic_plan_annotations())
        add("section-a", "section", "Longitudinal section A-A", "Längsschnitt A-A", "elevation", cut=SECTION_A_Z, label=T("A-A", "A-A"), extra=marks("elevation"))
    add("elevation-south", "elevation", "South elevation", "Ansicht Süd", "elevation", extra=marks("elevation"))
    add("elevation-north", "elevation", "North elevation", "Ansicht Nord", "elevation", "reverse", extra=marks("elevation", True))
    add("elevation-east", "elevation", "East elevation", "Ansicht Ost", "front", extra=marks("front"))
    add("elevation-west", "elevation", "West elevation", "Ansicht West", "front", "reverse", extra=marks("front", True))
    return D

# ───────────────────────── physics: masses, thermal regions, loads ─────────────────────────
PLINTH_FILL = 0.30               # share of the plinth envelope that is concrete (footings, upstand walls, ground slab)
PIPE_KG_M = 39.0                 # CHS 168.3 x 10, EN 10210-2
PIPE_A, PIPE_I = 49.7e-4, 1564e-8
WALL_BEAM_A, WALL_BEAM_I, WALL_BEAM_C = 0.2 * 3.6, 0.2 * 3.6 ** 3 / 12, 1.8
# outer surfaces of the thermal regions as the validator measures them on the model (measure-garden-veranda-house.ts, 1:50 and 1:100)
AREAS = {"roof": 160.0, "wall-north": 110.0, "wall-east": 67.5, "wall-south": 89.0, "wall-west": 83.0, "glazing": 76.7, "soffit": 182.0, "plinth": 191.0, "terrain": 780.0, "heat-pump": 3.9}
SUN = {"roof": 1.0, "wall-north": 0.0, "wall-east": 0.2, "wall-south": 0.9, "wall-west": 0.1, "glazing": 0.5, "soffit": 0.0, "plinth": 0.1, "terrain": 0.8, "heat-pump": 0.0}

def masses():
    E = scene(50)
    m = {}
    c = {}
    for e in E:
        if e.role == "ground":
            continue
        if e.pipe is not None:
            L = sum(math.dist(a, b) for a, b in zip(e.pipe[0], e.pipe[0][1:]))
            kg = L * PIPE_KG_M
            cen = [sum(p[i] for p in e.pipe[0]) / len(e.pipe[0]) for i in range(3)]
        else:
            kg = e.volume() * MATS[e.mat][4] * (PLINTH_FILL if e.id == "plinth" else 1.0)
            cen = e.centroid()
        b = "house" if e.bone == "site" else e.bone
        m[b] = m.get(b, 0.0) + kg
        c[b] = [c.get(b, [0, 0, 0])[i] + kg * cen[i] for i in range(3)]
    return {b: (round(m[b], 1), [c[b][i] / m[b] for i in range(3)]) for b in m}

def regions():
    cond = {"interiorTempC": 20, "interiorFilmM2KW": 0.13}
    L = lambda id, en, de, kind, mat, t, lam, cap, ref: {"id": id, "title": T(en, de), "kind": kind, "material": mat, "thicknessM": t, "resistanceM2KW": round(t / lam, 4), "heatCapacityJM2K": cap, "source": "literature", "reference": ref}
    wall_layers = lambda: [{"id": "build-up", "title": T("Wall build-up 400 mm: concrete 200, mineral wool 160, render 40", "Wandaufbau 400 mm: Beton 200, Mineralwolle 160, Putz 40"), "kind": "masonry", "material": "render", "thicknessM": 0.40, "resistanceM2KW": round(0.20 / 2.3 + 0.16 / 0.035 + 0.04 / 0.87, 4), "heatCapacityJM2K": 581900, "source": "literature", "reference": "en-iso-10456"}]
    R = []
    for o, en, de in (("north", "North walls", "Nordwände"), ("east", "East walls", "Ostwände"), ("south", "South walls", "Südwände"), ("west", "West walls", "Westwände")):
        R.append({"id": f"wall-{o}", "title": T(f"{en} with parapets (U 0.20 W/m²K)", f"{de} mit Attiken (U 0,20 W/m²K)"), "kind": "wall", "model": "conditioned", "material": "render", "areaM2": AREAS[f"wall-{o}"], "characteristicLengthM": 3.6, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": wall_layers(), "heatCapacityJM2K": 72000, "conditioned": cond, "source": "literature", "reference": "en-iso-6946"})
    R.append({"id": "roof", "title": T("Flat roof with roof balcony (U 0.20 W/m²K)", "Flachdach mit Dachbalkon (U 0,20 W/m²K)"), "kind": "surface", "model": "conditioned", "material": "roof-finish", "areaM2": AREAS["roof"], "characteristicLengthM": 6.5, "geometry": "horizontal-plate-up", "skyViewFactor": 1.0, "layers": [L("slab", "Reinforced-concrete roof slab 250 mm", "Stahlbeton-Dachdecke 250 mm", "masonry", "concrete", 0.25, 2.3, 625000, "en-iso-10456"), L("insulation", "Roof insulation 160 mm", "Dachdämmung 160 mm", "insulation", "insulation", 0.16, 0.035, 9900, "en-iso-10456"), L("finish", "Pavers and gravel 40 mm", "Platten und Kies 40 mm", "shell", "roof-finish", 0.04, 1.4, 76000, "en-iso-10456")], "heatCapacityJM2K": 76000, "conditioned": cond, "source": "literature", "reference": "en-iso-6946"})
    R.append({"id": "glazing", "title": T("Triple glazing with frames, entrance door and roof hatch (U_g 0.6 W/m²K)", "Dreifachverglasung mit Rahmen, Haustür und Dachausstieg (U_g 0,6 W/m²K)"), "kind": "glazing", "model": "conditioned", "material": "glass", "areaM2": AREAS["glazing"], "characteristicLengthM": 2.4, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": [{"id": "unit", "title": T("Triple glazing unit 48 mm, argon, two low-e coatings", "Dreifach-Isolierglas 48 mm, Argon, zwei Low-E-Schichten"), "kind": "glass", "material": "glass", "thicknessM": 0.048, "resistanceM2KW": 1.497, "heatCapacityJM2K": 22500, "source": "literature", "reference": "en-673"}], "heatCapacityJM2K": 22500, "conditioned": cond, "source": "literature", "reference": "en-673"})
    R.append({"id": "soffit", "title": T("Floor slab with the exposed soffit of the cantilever, LED lighting of the house fed from here", "Bodenplatte mit der freien Untersicht der Auskragung, LED-Beleuchtung des Hauses hier gespeist"), "kind": "surface", "model": "conditioned", "material": "concrete", "areaM2": AREAS["soffit"], "characteristicLengthM": 5.0, "geometry": "horizontal-plate-down", "skyViewFactor": 0.0, "layers": [L("build-up", "Screed on 130 mm insulation, 200 mm", "Estrich auf 130 mm Dämmung, 200 mm", "insulation", "screed", 0.20, 0.08, 140000, "en-iso-10456"), L("slab", "Reinforced-concrete floor slab 250 mm", "Stahlbeton-Bodenplatte 250 mm", "masonry", "concrete", 0.25, 2.3, 625000, "en-iso-10456")], "heatCapacityJM2K": 625000, "conditioned": cond, "ratedPowerW": 600, "ratedPowerBasis": "electrical-input", "source": "authored-estimate", "reference": "en-iso-6946"})
    R.append({"id": "plinth", "title": T("Recessed concrete plinth", "Zurückgesetzter Betonsockel"), "kind": "wall", "model": "passive", "material": "concrete", "areaM2": AREAS["plinth"], "characteristicLengthM": 0.55, "geometry": "vertical-plate", "skyViewFactor": 0.2, "layers": [], "heatCapacityJM2K": 500000, "source": "authored-estimate", "reference": "en-iso-13370"})
    R.append({"id": "terrain", "title": T("Garden: lawn, gravel bed and paved path", "Garten: Rasen, Kiesbett und Plattenweg"), "kind": "surface", "model": "passive", "material": "lawn", "areaM2": AREAS["terrain"], "characteristicLengthM": 28.0, "geometry": "horizontal-plate-up", "skyViewFactor": 0.9, "layers": [], "heatCapacityJM2K": 450000, "source": "authored-estimate", "reference": "en-iso-13370"})
    R.append({"id": "heat-pump", "title": T("Air-to-water heat pump, outdoor unit (2.8 kW electrical input)", "Luft-Wasser-Wärmepumpe, Ausseneinheit (2,8 kW elektrische Aufnahme)"), "kind": "surface", "model": "passive", "material": "unit-steel", "areaM2": AREAS["heat-pump"], "characteristicLengthM": 0.95, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": 8000, "ratedPowerW": 2800, "ratedPowerBasis": "electrical-input", "source": "authored-estimate", "reference": "vdi-4645"})
    return R

def binding(scale_sun=1.0):
    return {"regions": {k: {"exposedFraction": 1, "sunlitFraction": round(v * scale_sun, 3)} for k, v in SUN.items()}, "emitters": {}}

def dist_load(id, kind, en, de, bone, to, w, ref):
    return {"id": id, "kind": kind, "title": T(en, de), "fxN": 0, "fyN": 0, "distributed": {"bone": bone, "fromM": 0, "toM": to, "wxNPerM": 0, "wyNPerM": w}, "source": "literature", "reference": ref}

def poses():
    P = []
    def pose(id, en, de, den, dde, bones=None, loads=()):
        P.append({"id": id, "title": T(en, de), "description": T(den, dde), "bones": bones or {}, "ground": "authored", "contacts": [], "thermal": binding(), "loads": list(loads)})
    pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight, glazing closed, winter sun from the south.", "Das Haus unter Eigengewicht, Verglasung geschlossen, Wintersonne von Süden.")
    pose("live-load", "Imposed load", "Nutzlast", "EN 1991-1-1: 2.0 kN/m² on the floor (category A) and 4.0 kN/m² on the roof balcony over the cantilever, as line loads on the 6.1 m wide bar.", "EN 1991-1-1: 2,0 kN/m² auf dem Boden (Kategorie A) und 4,0 kN/m² auf dem Dachbalkon über der Auskragung, als Linienlasten auf dem 6,1 m breiten Riegel.",
         loads=[dist_load("live-floor", "live", "Imposed floor load 2.0 kN/m² x 6.1 m", "Nutzlast Boden 2,0 kN/m² x 6,1 m", "house", 12.5, -12200, "en-1991-1-1"), dist_load("live-cantilever", "live", "Imposed load on the cantilever: floor 2.0 and balcony 4.0 kN/m² x 6.1 m", "Nutzlast auf der Auskragung: Boden 2,0 und Balkon 4,0 kN/m² x 6,1 m", "cantilever", 4.8, -36600, "en-1991-1-1")])
    pose("snow", "Snow", "Schnee", "EN 1991-1-3, illustrative lowland value of 1.0 kN/m² on the flat roof of the 6.5 m wide bar.", "EN 1991-1-3, beispielhafter Flachlandwert von 1,0 kN/m² auf dem Flachdach des 6,5 m breiten Riegels.",
         loads=[dist_load("snow-roof", "snow", "Snow 1.0 kN/m² x 6.5 m", "Schnee 1,0 kN/m² x 6,5 m", "house", 12.5, -6500, "en-1991-1-3"), dist_load("snow-cantilever", "snow", "Snow on the cantilever 1.0 kN/m² x 6.5 m", "Schnee auf der Auskragung 1,0 kN/m² x 6,5 m", "cantilever", 4.8, -6500, "en-1991-1-3")])
    pose("wind", "Wind", "Wind", "EN 1991-1-4, illustrative peak pressure of 0.6 kN/m² on the 6.5 x 4.1 m tip facade, as one force at the cantilever tip.", "EN 1991-1-4, beispielhafter Spitzendruck von 0,6 kN/m² auf die 6,5 x 4,1 m grosse Stirnfassade, als eine Kraft an der Kragspitze.",
         loads=[{"id": "wind-tip", "kind": "wind", "title": T("Wind on the tip facade 16 kN", "Wind auf die Stirnfassade 16 kN"), "anchor": "tip-facade", "fxN": -16000, "fyN": 0, "source": "illustrative", "reference": "en-1991-1-4"}])
    pose("glazing-open", "Glazing open", "Verglasung offen", "The sliding panel of the living room stands open in front of the fixed panel and the roof hatch has slid back over the roof.", "Der Schiebeflügel des Wohnraums steht offen vor dem Festfeld und der Dachausstieg ist über das Dach zurückgeschoben.", bones={"slider": {"dx": -2.45}, "hatch-lid": {"dx": -3.8}})
    return P

def clips():
    sun = lambda rid, vals: {"target": f"region:{rid}:sunlitFraction", "ease": "smooth", "keys": [{"t": t, "v": v} for t, v in zip((0, 3, 6, 9, 12), vals)]}
    return [
        {"id": "sun-and-shade", "title": T("Sun and shade", "Sonne und Schatten"), "description": T("One day of sun over the house: the east walls in the morning, roof, south walls and garden at noon, the west walls in the evening; soffit and north walls stay in the shade.", "Ein Sonnentag über dem Haus: die Ostwände am Morgen, Dach, Südwände und Garten am Mittag, die Westwände am Abend; Untersicht und Nordwände bleiben im Schatten."), "durationS": 12, "fps": 30, "loop": True, "rootMotion": "none", "keys": [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 12, "pose": "self-weight", "ease": "smooth"}], "contacts": [],
         "phases": [{"id": "morning", "fromS": 0, "toS": 4, "title": T("Morning", "Morgen")}, {"id": "noon", "fromS": 4, "toS": 8, "title": T("Noon", "Mittag")}, {"id": "evening", "fromS": 8, "toS": 12, "title": T("Evening", "Abend")}], "events": [{"t": 6, "kind": "thermal", "title": T("Solar noon", "Sonnenhöchststand")}],
         "tracks": [sun("roof", (1.0, 0.6, 1.0, 0.6, 1.0)), sun("wall-east", (0.2, 0.9, 0.3, 0.0, 0.2)), sun("wall-south", (0.9, 0.4, 1.0, 0.4, 0.9)), sun("wall-west", (0.1, 0.0, 0.3, 0.9, 0.1)), sun("glazing", (0.5, 0.6, 0.7, 0.4, 0.5)), sun("terrain", (0.8, 0.5, 0.9, 0.5, 0.8))]},
        {"id": "doors-open", "title": T("Sliding glazing opens", "Schiebeverglasung öffnet"), "description": T("The sliding panel runs in its track in front of the fixed panel and the roof hatch slides back.", "Der Schiebeflügel läuft in seiner Schiene vor das Festfeld und der Dachausstieg fährt zurück."), "durationS": 6, "fps": 30, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 5, "pose": "glazing-open", "ease": "smooth"}, {"t": 6, "pose": "glazing-open", "ease": "smooth"}], "contacts": [],
         "phases": [{"id": "slide", "fromS": 0, "toS": 5, "title": T("Slide", "Schieben")}, {"id": "open", "fromS": 5, "toS": 6, "title": T("Open", "Offen")}], "events": [{"t": 5, "kind": "motion", "title": T("Glazing fully open", "Verglasung ganz offen")}], "tracks": []},
        {"id": "load-ramp", "title": T("Load ramp on the cantilever", "Lastaufbau auf der Auskragung"), "description": T("The imposed load on floor and roof balcony rises smoothly to its full value and holds.", "Die Nutzlast auf Boden und Dachbalkon steigt weich auf ihren vollen Wert und hält."), "durationS": 6, "fps": 30, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "live-load", "ease": "smooth"}, {"t": 6, "pose": "live-load", "ease": "smooth"}], "contacts": [],
         "phases": [{"id": "ramp", "fromS": 0, "toS": 4, "title": T("Ramp", "Aufbau")}, {"id": "hold", "fromS": 4, "toS": 6, "title": T("Hold", "Halten")}], "events": [{"t": 4, "kind": "load-on", "title": T("Imposed load at full value", "Nutzlast vollständig")}],
         "tracks": [{"target": "load:live-floor", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 6, "v": 1}]}, {"target": "load:live-cantilever", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 6, "v": 1}]}]},
    ]

# ───────────────────────── representations and volumes ─────────────────────────
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
        200: {"body": 0.18, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

def hatches(scale):
    if scale == 500:
        return []
    k = {50: 1.0, 100: 0.8, 200: 0.65}[scale]
    H = lambda id, en, de, pattern, angle, spacing: {"id": id, "title": T(en, de), "pattern": pattern, "angleDeg": angle, "spacingMm": round(spacing * k, 2), "penMm": 0.1}
    return [H("concrete", "Reinforced concrete, cut", "Stahlbeton, geschnitten", "lines", 45, 1.2), H("insulation", "Insulation, cut", "Dämmung, geschnitten", "cross", 45, 1.4), H("soil", "Ground, cut", "Erdreich, geschnitten", "lines", 135, 2.0),
            H("timber", "Timber, cut", "Holz, geschnitten", "lines", 0, 0.8), H("screed", "Screed and roof finish, cut", "Estrich und Dachbelag, geschnitten", "dots", 0, 1.0), H("gypsum", "Light partition, cut", "Leichte Trennwand, geschnitten", "lines", 90, 0.7)]

DEC = {
    50: ("three wall layers (render, mineral wool, concrete), three roof layers, floor slab and build-up, window frames with their glass, the eight tiny windows of the two wall beams, the frameless glass front and the glass-plate railing of the loggia, every larch board, joist, beam and post of the veranda, the treads and stringers of the steps, the stepped roof stair, the pipe with fin plate, foot plate and footing",
         "drei Wandschichten (Putz, Mineralwolle, Beton), drei Dachschichten, Bodenplatte und Bodenaufbau, Fensterrahmen mit ihrem Glas, die acht kleinen Fenster der zwei Wandscheiben, die rahmenlose Glasfront und die Glasbrüstung der Loggia, jedes Lärchenbrett, jeder Unterzug, Balken und Pfosten der Veranda, die Tritte und Wangen der Treppen, die gestufte Dachtreppe, das Rohr mit Fahnenblech, Fussplatte und Fundament"),
    100: ("two wall layers (insulated render shell and concrete), roof slab and one roof build-up, window frames with glass, the tiny windows of the wall beams, the glass front and the glass-plate railing of the loggia, the veranda as one board-and-joist plate on beams and posts, treads and stringers, the stepped roof stair, the pipe with its plates",
          "zwei Wandschichten (gedämmte Putzschale und Beton), Dachdecke und ein Dachaufbau, Fensterrahmen mit Glas, die kleinen Fenster der Wandscheiben, die Glasfront und die Glasbrüstung der Loggia, die Veranda als eine Platte aus Brettern und Balken auf Unterzügen und Pfosten, Tritte und Wangen, die gestufte Dachtreppe, das Rohr mit seinen Platten"),
    200: ("solid walls of full thickness, one roof plate, one floor plate, windows as glass panels without frames, the tiny windows of the wall beams, the glass front and the railing plate of the loggia, the veranda as one plate on six posts, the outside steps as stepped blocks, partitions and the roof stair, the pipe",
          "massive Wände in voller Dicke, eine Dachplatte, eine Bodenplatte, Fenster als Glasfelder ohne Rahmen, die kleinen Fenster der Wandscheiben, die Glasfront und die Brüstungsplatte der Loggia, die Veranda als eine Platte auf sechs Pfosten, die Aussentreppen als gestufte Blöcke, Trennwände und die Dachtreppe, das Rohr"),
    500: ("the massing: solid walls with the openings as dark recesses 150 mm behind the facade, one roof plate with its parapets, the open loggia with its glass front and railing plate, the veranda as one plate, steps as ramps, the pipe as one stroke of its true 168 mm, the terrain block",
          "die Baumasse: massive Wände mit den Öffnungen als dunkle Rücksprünge 150 mm hinter der Fassade, eine Dachplatte mit Attiken, die offene Loggia mit Glasfront und Brüstungsplatte, die Veranda als eine Platte, Treppen als Rampen, das Rohr als ein Strich seiner wahren 168 mm, der Geländeblock"),
}

def decisions(scale):
    en, de = DEC[scale]
    return {
        "silhouette": T(f"True orthographic views of the 1:{scale} model, painted far to near: the L-shaped bungalow on its recessed plinth with the bar cantilevering 5 m over the lawn between two wall beams and ending in a glazed loggia, the larch veranda in the inner corner, the yellow pipe rising at the tip and running round the roof balcony, on the flat garden plot cut as a site block.", f"Wahre orthogonale Ansichten des Modells 1:{scale}, von hinten nach vorn gemalt: der L-förmige Bungalow auf zurückgesetztem Sockel mit dem 5 m über den Rasen auskragenden, in einer verglasten Loggia endenden Riegel zwischen zwei Wandscheiben, die Lärchenveranda in der Innenecke, das gelbe Rohr, das an der Spitze aufsteigt und den Dachbalkon umläuft, auf dem ebenen, als Geländeblock geschnittenen Gartengrundstück."),
        "retained": T(f"Retained at this scale: {en}.", f"In diesem Massstab erhalten: {de}."),
        "merged": T("Parts hidden completely behind nearer parts are not drawn; every drawn piece is one prismatic part of the model, so drawing and model are one definition." if scale == 50 else "Layers and small parts are merged as stated under retained; parts hidden completely behind nearer parts are not drawn.", "Vollständig hinter näheren Teilen verborgene Teile sind nicht gezeichnet; jedes gezeichnete Stück ist ein prismatisches Teil des Modells, Zeichnung und Modell sind eine Definition." if scale == 50 else "Schichten und Kleinteile sind wie unter Erhaltenes genannt zusammengefasst; vollständig hinter näheren Teilen verborgene Teile sind nicht gezeichnet."),
        "omitted": T("Membranes, sealants, fixings, gutters, the interior finishes and furniture in the three standard views; furniture and fittings appear in the floor plan only.", "Abdichtungen, Fugen, Befestigungen, Rinnen, der Innenausbau und die Möblierung in den drei Standardansichten; Möbel und Einbauten erscheinen nur im Grundriss."),
        "thinElements": T("The 20 mm glass plates of the railings keep their true thickness as declared sheets; the pipe keeps its true diameter of 168.3 mm at every scale.", "Die 20 mm starken Glasplatten der Brüstungen behalten als deklarierte Platten ihre wahre Dicke; das Rohr behält in jedem Massstab seinen wahren Durchmesser von 168,3 mm."),
        "hatching": T("Cut parts of the sections and of the floor plan carry the heavy section pen and the hatch of their material; the cut ground is hatched in every elevation." if scale != 500 else "No hatches at 1:500: cut parts are filled dark.", "Geschnittene Teile der Schnitte und des Grundrisses tragen den schweren Schnittstift und die Schraffur ihres Materials; das geschnittene Erdreich ist in jeder Ansicht schraffiert." if scale != 500 else "Keine Schraffuren bei 1:500: Geschnittenes ist dunkel gefüllt."),
        "styles": T("Realistic style: white render, grey concrete, dark glass, silver-grey larch, the pipe in the light tone of traffic yellow.", "Realistischer Stil: weisser Putz, grauer Beton, dunkles Glas, silbergraue Lärche, das Rohr im hellen Ton von Verkehrsgelb."),
        "overlays": T("Thermal regions are bound to the envelope parts (roof, walls per orientation, glazing, soffit, plinth, terrain, heat pump); the structural views read the floor slab of the bar and of the cantilever.", "Thermische Regionen sind an die Hüllteile gebunden (Dach, Wände je Orientierung, Verglasung, Untersicht, Sockel, Gelände, Wärmepumpe); die Tragwerksansichten lesen die Bodenplatte von Riegel und Auskragung."),
    }

def representation(scale, E):
    g = {v: shapes_of(project(E, v, every_region=True), v, scale) for v in ("elevation", "front", "plan")}
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale], "hatches": hatches(scale), "geometry": g, "drawings": drawings(E, scale), "decisions": decisions(scale)}

def volume(scale, E, M):
    body = [solid_of(e) for e in E]
    multi = {"roof", "soffit"}
    thermal = []
    for e in E:
        if e.region:
            t = {"id": "th-" + e.id, "of": e.id, "region": e.region}
            if scale == 50 and e.region in multi and e.layer:
                t["layer"] = e.layer
            if e.faces:
                t["sectionFaces"] = e.faces
            thermal.append(t)
    ids = {e.id for e in E}
    def own(id, bone, x0, x1, y0, y1, z0, z1, mat, **kw):
        s = solid_of(LB(id, x0, x1, y0, y1, z0, z1, mat, bone=bone))
        s.update(kw)
        return s
    st = [{"id": "member-house", "of": "floor-slab", "member": "house", "part": "member"}, {"id": "member-cantilever", "of": "cantilever-floor-slab", "member": "cantilever", "part": "member"}]
    sw = {50: 0.4, 100: 0.5, 200: 0.7, 500: 1.0}[scale]
    jw = {50: 0.1, 100: 0.15, 200: 0.2, 500: 0.3}[scale]
    st.insert(0, {"id": "member-site", "of": "terrain-soil", "member": "site", "part": "member"})
    st.append(own("joint-cantilever", "cantilever", CX - jw, CX + jw, SLAB_BOT, SLAB_TOP, T_WALL, BAR_W - T_WALL, "concrete", member="cantilever", part="joint"))
    st.append(own("support-foundation-west", "house", 0.5, 0.5 + sw, 0.0, SLAB_BOT, 0.5, 6.0, "concrete", member="house", part="support", anchor="foundation-west"))
    st.append(own("support-foundation-east", "house", 12.5 - sw, 12.5, 0.0, SLAB_BOT, 0.5, 6.0, "concrete", member="house", part="support", anchor="foundation-east"))
    st.append(own("support-foundation-south", "house", 0.5, 6.0, 0.0, SLAB_BOT, -9.0, -9.0 + sw, "concrete", member="house", part="support", anchor="foundation-south"))
    st.append({"id": "support-pipe", "of": "yellow-pipe", "member": "cantilever", "part": "support", "anchor": "pipe-prop"})
    for b in ("house", "cantilever"):
        c = M[b][1]
        ox, oy, oz = BONES[b]
        r = {50: 0.2, 100: 0.25, 200: 0.35, 500: 0.5}[scale]
        st.append({"id": f"mass-{b}", "kind": "ellipsoid", "bone": b, "material": "concrete", "role": "detail", "tone": 0.4, "radii": [r, r, r], "transform": {"translation": [r5(c[0] - ox), r5(c[1] - oy), r5(c[2] - oz)]}, "member": b, "part": "mass"})
    st.append(own("member-house-wall", "house", 0.2, CX, SLAB_TOP, PARAPET, BAR_W - T_WALL, BAR_W - T_RENDER - T_INS, "concrete", member="house", part="member"))
    st.append(own("member-cantilever-wall", "cantilever", CX, BAR_L - 0.2, SLAB_TOP, PARAPET, BAR_W - T_WALL, BAR_W - T_RENDER - T_INS, "concrete", member="cantilever", part="member"))
    st.append(own("joint-slider-track", "slider", 9.85, 12.3, SLAB_TOP, FFL, 0.15 if scale == 500 else 0.13, 0.45 + jw / 10, "steel", member="slider", part="joint"))
    st.append({"id": "joint-hatch-rail", "of": "hatch-upstand", "member": "hatch-lid", "part": "joint"})
    st.append({"id": "member-slider", "of": "s-bar-o1-slide-frame" if scale <= 100 else "s-bar-o1-slide-glass", "member": "slider", "part": "member"})
    st.append({"id": "member-hatch-lid", "of": "hatch-lid-frame" if scale <= 100 else "hatch-lid-glass", "member": "hatch-lid", "part": "member"})
    assert all(s.get("of", next(iter(ids))) in ids for s in st)
    en, de = DEC[scale]
    dec = [T(f"Body at 1:{scale} (smallest feature {FEATURE[scale] * 1000:g} mm): {en}. Every part is an exact prism of the plan and level numbers of the author script; the terrain is a flat site block of 32 x 28 m cut 2 m below the garden with the pocket of the plinth.", f"Body bei 1:{scale} (kleinstes Merkmal {FEATURE[scale] * 1000:g} mm): {de}. Jedes Teil ist ein exaktes Prisma aus den Grundriss- und Höhenzahlen des Autorenskripts; das Gelände ist ein ebener Grundstücksblock von 32 x 28 m, 2 m unter dem Garten geschnitten, mit der Tasche des Sockels."),
           T("Thermal: the envelope parts of the body are the thermal solids of their region (walls per orientation, roof, glazing with frames, door and hatch, floor slab with the exposed soffit, plinth, terrain, heat pump); at 1:50 the layered regions name their layers. Structure: the floor slabs of bar and cantilever are the members, three foundation strips in the plinth and the pipe are the supports, the joint lies at the plinth edge where the cantilever starts.", "Thermik: die Hüllteile des Body sind die thermischen Körper ihrer Region (Wände je Orientierung, Dach, Verglasung mit Rahmen, Tür und Ausstieg, Bodenplatte mit der freien Untersicht, Sockel, Gelände, Wärmepumpe); bei 1:50 nennen die geschichteten Regionen ihre Schichten. Tragwerk: die Bodenplatten von Riegel und Auskragung sind die Stäbe, drei Fundamentstreifen im Sockel und das Rohr die Auflager, der Knoten liegt an der Sockelkante, wo die Auskragung beginnt.")]
    if scale == 500:
        dec.append(T("The model is minimal for this scale: massing, recesses, plate, ramps and one pipe.", "Das Modell ist für diesen Massstab minimal: Baumasse, Rücksprünge, Platte, Rampen und ein Rohr."))
    return {"status": "authored", "denominator": scale, "body": body, "thermal": thermal, "structure": st, "decisions": dec}

# ───────────────────────── the document ─────────────────────────
REFS = [
    ("en-1991-1-1", "EN 1991-1-1:2002 Eurocode 1, Part 1-1: densities, self-weight, imposed loads for buildings (category A floors 2.0 kN/m², balconies 4.0 kN/m², reinforced concrete 25 kN/m³)."),
    ("en-1991-1-3", "EN 1991-1-3:2003 Eurocode 1, Part 1-3: snow loads (illustrative lowland value 1.0 kN/m²)."),
    ("en-1991-1-4", "EN 1991-1-4:2005 Eurocode 1, Part 1-4: wind actions (illustrative peak velocity pressure 0.6 kN/m²)."),
    ("en-1992-1-1", "EN 1992-1-1:2004 Eurocode 2, Part 1-1, Table 3.1: C30/37, E_cm = 33 GPa; 7.4.1 deflection limit span/250."),
    ("en-10210-2", "EN 10210-2:2019 Hot finished structural hollow sections, dimensions and sectional properties: CHS 168.3 x 10 (A 49.7 cm², I 1564 cm⁴, 39.0 kg/m), S355."),
    ("en-iso-6946", "EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance (surface resistances R_si 0.13, R_se 0.04 m²K/W)."),
    ("en-iso-10456", "EN ISO 10456:2007 Building materials and products, tabulated design values (concrete 2.3 W/mK, mineral wool 0.035 W/mK, render 0.87 W/mK)."),
    ("en-iso-13370", "EN ISO 13370:2017 Thermal performance of buildings, heat transfer via the ground (soil 1.5 W/mK)."),
    ("en-673", "EN 673:2011 Glass in building, determination of thermal transmittance: triple glazing 4/18/4/18/4 argon with two low-e coatings, U_g 0.6 W/m²K."),
    ("en-iso-10077-2", "EN ISO 10077-2:2017 Thermal performance of windows, doors and shutters, numerical method for frames."),
    ("en-16612", "EN 16612:2019 Glass in building, load resistance of glass panes (laminated safety glass 2 x 10 mm of free-standing barriers)."),
    ("en-338", "EN 338:2016 Structural timber, strength classes (larch C24: mean density about 600 kg/m³ incl. moisture, E 11 GPa)."),
    ("din-18065", "DIN 18065:2020 Stairs in buildings: rise at most 190 mm, going at least 260 mm, step rule 2 R + G = 590 to 650 mm."),
    ("sia-358", "SIA 358:2010 Railings and parapets: guards from a fall height of 1.0 m, height at least 1.0 m."),
    ("vdi-4645", "VDI 4645:2018 Heat pump systems in single- and multi-family houses (air-to-water unit of 8 kW heating capacity, about 2.8 kW electrical input)."),
    ("ral-1023", "RAL 1023 Verkehrsgelb / traffic yellow, RAL Classic colour collection."),
    ("din-1356-1", "DIN 1356-1:1995 Construction drawings, kinds, contents and principles of presentation (floor plans cut 1 m above the floor, section pens, hatches)."),
]

def document():
    M = masses()
    scenes = {s: scene(s) for s in (50, 100, 200, 500)}
    hx, hy, hz = BONES["house"]
    total = round(sum(v[0] for v in M.values()), 1)
    sec = {"areaM2": WALL_BEAM_A, "secondMomentM4": round(WALL_BEAM_I, 4), "extremeFibreM": WALL_BEAM_C, "material": "concrete", "title": T("North wall beam, reinforced concrete 200 x 3600 mm", "Nordwand als Wandscheibe, Stahlbeton 200 x 3600 mm")}
    um = lambda b, L, ref: {"kg": M[b][0], "comX": r5(L / 2), "comY": 0, "distribution": "uniform", "source": "authored-estimate", "reference": ref}
    bones = [
        {"id": "site", "parent": None, "title": T("Site (fixed root, the garden plot)", "Grundstück (feste Wurzel, das Gartengrundstück)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 16, "joint": {"type": "fixed"}},
        {"id": "house", "parent": "site", "title": T("House on its plinth (back span of the bar, line of the north wall beam in the floor slab)", "Haus auf seinem Sockel (Rückspannfeld des Riegels, Linie der Nordwandscheibe in der Bodenplatte)"), "x": hx, "y": hy, "z": hz, "angleDeg": 0, "lengthM": 12.5, "joint": {"type": "fixed"}, "mass": um("house", 12.5, "en-1991-1-1"), "section": sec},
        {"id": "cantilever", "parent": "house", "title": T("Cantilever of the bar over the lawn", "Auskragung des Riegels über dem Rasen"), "x": 12.5, "y": 0, "angleDeg": 0, "lengthM": 4.8, "joint": {"type": "fixed"}, "mass": um("cantilever", 4.8, "en-1991-1-1"), "section": sec},
        {"id": "slider", "parent": "house", "title": T("Sliding glass panel of the living room", "Schiebeflügel des Wohnraums"), "x": r5(BONES["slider"][0] - hx), "y": r5(BONES["slider"][1] - hy), "z": r5(BONES["slider"][2] - hz), "angleDeg": 0, "lengthM": 2.55, "joint": {"type": "prismatic", "axisDeg": 180, "minM": 0, "maxM": 2.45}, "mass": {"kg": M["slider"][0], "comX": 1.275, "comY": 1.2, "distribution": "point", "source": "authored-estimate", "reference": "en-673"}},
        {"id": "hatch-lid", "parent": "house", "title": T("Sliding lid of the roof hatch", "Schiebedeckel des Dachausstiegs"), "x": r5(BONES["hatch-lid"][0] - hx), "y": r5(BONES["hatch-lid"][1] - hy), "z": r5(BONES["hatch-lid"][2] - hz), "angleDeg": 0, "lengthM": 4.1, "joint": {"type": "prismatic", "axisDeg": 180, "minM": 0, "maxM": 3.8}, "mass": {"kg": M["hatch-lid"][0], "comX": 2.05, "comY": 0.05, "distribution": "point", "source": "authored-estimate", "reference": "en-673"}},
    ]
    anchors = [
        {"id": "foundation-west", "bone": "house", "x": 0.25, "y": 0, "z": -2.95, "kind": "support", "title": T("Strip foundation under the west end of the bar", "Streifenfundament unter dem Westende des Riegels"), "support": "pin"},
        {"id": "foundation-east", "bone": "house", "x": 11.75, "y": 0, "z": -2.95, "kind": "support", "title": T("Strip foundation at the plinth edge where the cantilever starts", "Streifenfundament an der Sockelkante, wo die Auskragung beginnt"), "support": "pin"},
        {"id": "foundation-south", "bone": "house", "x": 2.75, "y": 0, "z": -14.95, "kind": "support", "title": T("Strip foundation under the south end of the bedroom wing", "Streifenfundament unter dem Südende des Schlaftrakts"), "support": "pin"},
        {"id": "pipe-prop", "bone": "cantilever", "x": 5.15, "y": 3.2, "z": -6.0, "kind": "support", "title": T("The yellow pipe props the south-east roof corner (fin plate)", "Das gelbe Rohr stützt die südöstliche Dachecke (Fahnenblech)"), "support": "roller"},
        {"id": "tip-facade", "bone": "cantilever", "x": 5.0, "y": 1.6, "kind": "load", "title": T("Centre of the tip facade", "Mitte der Stirnfassade")},
    ]
    mats = []
    for id, (en, de, em, ab, rho, lam, cp, Emod, ref, tone) in MATS.items():
        m = {"id": id, "title": T(en, de), "emissivity": em, "solarAbsorptivity": ab, "densityKgM3": rho, "conductivityWmK": lam, "specificHeatJKgK": cp, "source": "literature", "reference": ref}
        if Emod:
            m["elasticModulusPa"] = Emod
        mats.append(m)
    tag = lambda id, de: {"id": id, "title": T(id.replace("-", " "), de)}
    asset = {
        "id": "garden-veranda-house", "category": "houses",
        "title": T(NAME_EN, NAME_DE),
        "summary": T("A single-storey L-shaped bungalow of 179 m² on a flat garden plot: a white rendered living bar of 18 x 6.5 m that floats on a recessed plinth and cantilevers 5 m over the lawn between two storey-high wall beams with a row of four tiny windows each, ending in a loggia behind a frameless glass front of the full width and a glass-plate railing, a bedroom wing of 6.5 x 9.5 m, a larch veranda that follows both inner faces of the L and ends in steps, and one traffic-yellow pipe (CHS 168.3 x 10) that rises from the lawn as the column of the cantilever tip and runs on as the glass-filled railing of the roof balcony; flat roofs, triple glazing, heat pump.",
                     "Ein eingeschossiger L-förmiger Bungalow von 179 m² auf einem ebenen Gartengrundstück: ein weiss verputzter Wohnriegel von 18 x 6,5 m, der auf einem zurückgesetzten Sockel schwebt und zwischen zwei geschosshohen Wandscheiben mit je einer Reihe von vier winzigen Fenstern 5 m über den Rasen auskragt und in einer Loggia hinter einer rahmenlosen Glasfront über die ganze Breite und einer Glasplattenbrüstung endet, ein Schlaftrakt von 6,5 x 9,5 m, eine Lärchenveranda, die beiden Innenseiten des L folgt und in Stufen endet, und ein verkehrsgelbes Rohr (RHP 168,3 x 10), das als Stütze der Kragspitze aus dem Rasen steigt und als glasgefülltes Geländer des Dachbalkons weiterläuft; Flachdächer, Dreifachverglasung, Wärmepumpe."),
        "tags": [tag("house", "Haus"), tag("single-family", "Einfamilienhaus"), tag("bungalow", "Bungalow"), tag("garden", "Garten"), tag("plain", "Ebene"), tag("cantilever", "Auskragung"), tag("veranda", "Veranda"), tag("roof-balcony", "Dachbalkon"), tag("loggia", "Loggia"), tag("pipe-column", "Rohrstütze"), tag("concrete", "Beton"), tag("flat-roof", "Flachdach")],
        "provenance": {"author": "Semio staffage house authors (03)", "method": "handcrafted", "created": "2026-12-10", "references": [{"id": i, "citation": c} for i, c in REFS],
                       "notes": T("Levels in world metres above the lawn: plinth to 0.55, floor slab 0.55 to 0.80, finished floor 1.00 (the ±0.00 of the drawings), ceiling 3.70, roof finish 4.15, parapet 4.65, handrail axis 5.15, guard 5.20; terrain block cut at -2.00. The plan north is +z (up the page), the cantilever points east (+x). dimensions.heightM, widthM and depthM are those of the site model, the house together with its 32 m by 28 m terrain block from -2.00 to the top of the pipe rail at 5.234; dimensions.massKg is the house without the soil of the site block; the plinth counts 30 % of its envelope as concrete.",
                                  "Höhen in Weltmetern über dem Rasen: Sockel bis 0,55, Bodenplatte 0,55 bis 0,80, Fertigboden 1,00 (das ±0,00 der Zeichnungen), Decke 3,70, Dachbelag 4,15, Attika 4,65, Handlaufachse 5,15, Brüstung 5,20; Geländeblock bei -2,00 geschnitten. Plan-Norden ist +z (oben), die Auskragung zeigt nach Osten (+x). dimensions.heightM, widthM und depthM sind die des Geländemodells, das Haus samt seinem Geländeblock von 32 m mal 28 m von -2,00 bis zur Oberkante des Rohrhandlaufs auf 5,234; dimensions.massKg ist das Haus ohne das Erdreich des Geländeblocks; der Sockel zählt 30 % seiner Hülle als Beton.")},
        "dimensions": {"heightM": r5(PIPE_Y + PIPE_D / 2 - DATUM), "widthM": PLOT_X[1] - PLOT_X[0], "depthM": PLOT_Z[1] - PLOT_Z[0], "massKg": total},
        "materials": mats,
        "rig": {"kind": "structural", "root": "site", "bones": bones},
        "anchors": anchors,
        "representations": {str(s): representation(s, scenes[s]) for s in (50, 100, 200, 500)},
        "symbols": [],
        "poses": poses(),
        "clips": clips(),
        "thermal": {"environment": {"airTempC": 0, "meanRadiantTempC": 0, "skyTempC": -12, "groundTempC": 4, "relativeHumidity": 0.8, "windMS": 3, "windDirectionDeg": 180, "solarWM2": 400, "diffuseFraction": 0.25, "pressurePa": 101325},
                    "passengers": [], "operating": [], "regions": regions(), "emitters": [],
                    "assumptions": [T("Winter reference case: air 0 °C, clear sky -12 °C, west wind 3 m/s, 400 W/m² on sunlit surfaces; interior 20 °C behind every conditioned element with R_si 0.13 m²K/W.", "Winter-Referenzfall: Luft 0 °C, klarer Himmel -12 °C, Westwind 3 m/s, 400 W/m² auf besonnten Flächen; Innenraum 20 °C hinter jedem konditionierten Bauteil mit R_si 0,13 m²K/W."),
                                    T("Walls and roof U 0.20 W/m²K (160 mm mineral wool 035), floor over the cantilever U 0.36 W/m²K, triple glazing U_g 0.6 W/m²K; nameplates: heat pump 2.8 kW electrical input, LED lighting 0.6 kW.", "Wände und Dach U 0,20 W/m²K (160 mm Mineralwolle 035), Boden über der Auskragung U 0,36 W/m²K, Dreifachverglasung U_g 0,6 W/m²K; Typenschilder: Wärmepumpe 2,8 kW elektrische Aufnahme, LED-Beleuchtung 0,6 kW.")]},
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": ["foundation-west", "foundation-east", "foundation-south", "pipe-prop"],
                      "assumptions": [T("The house is one rigid body on three strip foundations of the plinth and on the yellow pipe under the south-east roof corner; the member line is the north wall beam (reinforced concrete 200 x 3600 mm, E 33 GPa) that back-spans 12.5 m over the plinth and cantilevers 4.8 m.", "Das Haus ist ein starrer Körper auf drei Streifenfundamenten des Sockels und auf dem gelben Rohr unter der südöstlichen Dachecke; die Stablinie ist die Nordwandscheibe (Stahlbeton 200 x 3600 mm, E 33 GPa), die 12,5 m über dem Sockel rückverankert ist und 4,8 m auskragt."),
                                      T("Loads are line loads of the 6.1 m wide bar; the south wall of the cantilever, a storey-high wall beam with four tiny windows like the north one, spans from the foundation at the plinth edge to the pipe (CHS 168.3 x 10, S355) at the south-east corner.", "Lasten sind Linienlasten des 6,1 m breiten Riegels; die Südwand der Auskragung, eine geschosshohe Wandscheibe mit vier winzigen Fenstern wie die Nordwand, spannt vom Fundament an der Sockelkante zum Rohr (RHP 168,3 x 10, S355) an der Südostecke.")], "clinical": False},
        "volumes": {str(s): volume(s, scenes[s], M) for s in (50, 100, 200, 500)},
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": {
            "site": {"terrain": "plain", "access": "garden", "slopePercent": 0, "terrainSolids": ["terrain-soil", "terrain-subsoil", "terrain-lawn", "terrain-gravel", "terrain-paving"]},
            "storeys": [{"id": "ground-floor", "title": T("Ground floor", "Erdgeschoss"), "floorLevelM": FFL, "heightM": CEIL - FFL, "belowGrade": False}],
            "cantilevers": [{"id": "east-cantilever", "storey": "ground-floor", "spanM": CANT, "structure": "bridge-wall", "roof": "balcony"}],
            "pipes": [{"id": "yellow-pipe", "role": "column-and-railing", "colour": T("traffic yellow", "Verkehrsgelb"), "ral": "RAL 1023", "outerDiameterM": PIPE_D}],
            "features": ["veranda", "loggia", "roof-balcony"],
            "grossFloorAreaM2": BAR_L * BAR_W + WING_L * WING_W,
        },
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}

def probe_of(doc):
    """🧪 The copy the validator accepts until the schema knows houses: category components, no building, no drawings, no cut marks."""
    p = json.loads(json.dumps(doc))
    a = p["asset"]
    a["category"] = "components"
    a.pop("building", None)
    for r in a["representations"].values():
        r.pop("drawings", None)
    return p

if __name__ == "__main__":
    doc = document()
    with open(os.path.join(HERE, "🔣️.json"), "w") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
    os.makedirs(os.path.join(HERE, "🗑️generated"), exist_ok=True)
    with open(os.path.join(HERE, "🗑️generated", "probe.json"), "w") as f:
        json.dump(probe_of(doc), f, ensure_ascii=False, separators=(",", ":"))
    a = doc["asset"]
    print("mass", a["dimensions"]["massKg"], {b["id"]: b.get("mass", {}).get("kg") for b in a["rig"]["bones"]})
    for s in ("50", "100", "200", "500"):
        r, v = a["representations"][s], a["volumes"][s]
        print(s, "body", len(v["body"]), "thermal", len(v["thermal"]), "structure", len(v["structure"]), "views", [len(r["geometry"][k]) for k in ("elevation", "front", "plan")], "drawings", [(d["id"], len(d["geometry"])) for d in r["drawings"]])
