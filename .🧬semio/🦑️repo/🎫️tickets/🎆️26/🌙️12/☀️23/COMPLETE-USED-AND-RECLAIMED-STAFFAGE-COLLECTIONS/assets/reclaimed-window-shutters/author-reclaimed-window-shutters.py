"""🪟 Authoritative chisel of the staffage asset `reclaimed-window-shutters`: every hand-chosen number of the pair of louvred pine shutters stacked on bearers, written out as the asset document `🔣️.json` next to this script.

Run: `python3 author-reclaimed-window-shutters.py` (prints the reference measurements of the model).

See ../../brief.md for the contract and ../../reports/reclaimed-window-shutters.md for the reference table.
"""
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
TAGS = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))

LEAF_L = 1.50
LEAF_W = 0.55
LEAF_T = 0.036
HALF = LEAF_W / 2
STILE = 0.07
FIELD_W = HALF - STILE
F_OUT = 0.005
F_IN = F_OUT - LEAF_T
VC = (F_OUT + F_IN) / 2
RAILS = ((0.0, 0.11), (0.725, 0.805), (1.42, 1.50))
FIELDS = ((0.11, 0.725), (0.805, 1.42))
AXIS = 0.289
BAND_U = (0.055, 1.46)
BAND_T = 0.006
EYE_R = 0.011
EYE_BORE = 0.0065
BEARER = 0.06
BEARER_L = 0.70
BEARER_X = (0.28, 1.22)
SPACER_H = 0.024
SPACER_B = 0.048
SPACER_L = 0.60
Y_LOW = BEARER - F_IN
Y_FACE_LOW = Y_LOW + F_OUT
Y_UP = Y_FACE_LOW + SPACER_H - F_IN
DOG_X = (0.55, 0.95)
DOG_Z = -AXIS + 0.049
DOG_T = 0.008
HANG_Y = 0.95
PINTLE_Z = 0.566
DOG_WALL = (DOG_T - F_IN, HANG_Y - 0.035, PINTLE_Z + 0.40)
LIFT = 0.80
RHO_PINE = 520.0
RHO_SOFT = 420.0
RHO_IRON = 7700.0
FEATURE = {"50": 0.0075, "100": 0.015, "200": 0.03, "500": 0.075}
SIDES = (("left", 1), ("right", -1))
REST = {
    "stack": (0.0, 0.0, 0.0), "spacers": (0.0, Y_FACE_LOW, 0.0),
    "hinge-left": (0.0, Y_LOW, -AXIS), "leaf-left": (0.0, Y_LOW, 0.0), "louvres-left": (0.0, Y_LOW, 0.0),
    "hinge-right": (0.0, Y_UP, AXIS), "leaf-right": (0.0, Y_UP, 0.0), "louvres-right": (0.0, Y_UP, 0.0),
    "dog-left": (DOG_X[0], Y_FACE_LOW, DOG_Z), "dog-right": (DOG_X[1], Y_FACE_LOW, DOG_Z),
}


def t(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r(v):
    """🎯 Rounds a coordinate to a hundredth of a millimetre."""
    return round(v + 0.0, 5)


def area(pts):
    """📏 Signed shoelace area of a polygon."""
    return sum(pts[i][0] * pts[(i + 1) % len(pts)][1] - pts[(i + 1) % len(pts)][0] * pts[i][1] for i in range(len(pts))) / 2


def perimeter(pts):
    """🧵 Length of the closed outline of a polygon."""
    return sum(math.dist(pts[i], pts[(i + 1) % len(pts)]) for i in range(len(pts)))


def ccw(pts):
    """🔄 The polygon in counter-clockwise order."""
    pts = [[r(a), r(b)] for a, b in pts]
    return pts if area(pts) > 0 else pts[::-1]


def circle(ca, cb, rad, n):
    """⭕ A circle as an n-gon."""
    return [[ca + rad * math.cos(2 * math.pi * (k + 0.5) / n), cb + rad * math.sin(2 * math.pi * (k + 0.5) / n)] for k in range(n)]


def rect(a0, a1, b0, b1):
    """▭ A rectangle in profile coordinates."""
    return [[a0, b0], [a1, b0], [a1, b1], [a0, b1]]


def part(id_, bone, plane, profile, lo, hi, material, tone, region, role="body", host=None, holes=None, repeat=None, flags=None, d2=True, d3=True, filled=True, pen=None, tone2=None):
    """🧩 One prism of the model: an extrude solid of the volume and, from the same numbers, the extruded 2D shape of every view."""
    return {"id": id_, "bone": bone, "plane": plane, "profile": ccw(profile), "lo": min(lo, hi), "hi": max(lo, hi), "material": material, "tone": tone, "region": region, "role": role, "host": host, "holes": [ccw(h) for h in holes or []], "repeat": repeat, "flags": flags or {}, "d2": d2, "d3": d3, "filled": filled, "pen": pen, "tone2": tone if tone2 is None else tone2}


def slat_profile(c, half_len, half_thick, slope_deg):
    """🪶 Section (u, v) of one louvre slat: the outer edge lies lower so that rain runs off outwards."""
    a = math.radians(slope_deg)
    d = (-math.cos(a) * half_len, math.sin(a) * half_len)
    n = (math.sin(a) * half_thick, math.cos(a) * half_thick)
    return [[c + d[0] + n[0], VC + d[1] + n[1]], [c + d[0] - n[0], VC + d[1] - n[1]], [c - d[0] - n[0], VC - d[1] - n[1]], [c - d[0] + n[0], VC - d[1] + n[1]]]


def mirror_w(pts, s):
    """🪞 Points (w, u) mirrored in w for the right-hand leaf."""
    return [[s * w, u] for w, u in pts]


def band_outline(ub, s, scale):
    """🔩 Outline (w, u) of one strap hinge on the outer face, in the frame of the pintle axis."""
    if scale == "50":
        pts = [[0.006, ub - 0.020], [0.300, ub - 0.013], [0.345, ub], [0.300, ub + 0.013], [0.006, ub + 0.020]]
    elif scale == "100":
        pts = [[0.004, ub - 0.018], [0.330, ub - 0.018], [0.330, ub + 0.018], [0.004, ub + 0.018]]
    else:
        pts = [[-EYE_R, ub - 0.020], [0.330, ub - 0.020], [0.330, ub + 0.020], [-EYE_R, ub + 0.020]]
    return mirror_w(pts, s)


def hook_outline(s):
    """🪝 Outline (w, u) of the storm hook on the inner face of the bottom rail: staple plate on the meeting stile, shank along the rail, returned tip."""
    return mirror_w([[0.543, 0.041], [0.543, 0.069], [0.515, 0.069], [0.515, 0.059], [0.368, 0.059], [0.368, 0.079], [0.360, 0.079], [0.360, 0.051], [0.515, 0.051], [0.515, 0.041]], s)


DOG_S = [(-0.075, -0.008), (-0.066, -0.016), (-0.050, -0.018), (-0.030, -0.012), (-0.016, -0.016), (0.0, -0.018), (0.016, -0.016), (0.030, -0.006), (0.050, -0.008), (0.066, -0.006), (0.075, 0.002),
         (0.075, 0.008), (0.066, 0.016), (0.050, 0.018), (0.030, 0.012), (0.016, 0.016), (0.0, 0.018), (-0.016, 0.016), (-0.030, 0.006), (-0.050, 0.008), (-0.066, 0.006), (-0.075, -0.002)]
DOG_LOZENGE = [(-0.075, 0.0), (-0.040, -0.015), (0.040, -0.015), (0.075, 0.0), (0.040, 0.015), (-0.040, 0.015)]
FLAKES = {
    "left": [[(0.018, 0.100), (0.052, 0.078), (0.088, 0.132), (0.071, 0.192), (0.030, 0.168)], [(0.150, 0.215), (0.262, 0.221), (0.331, 0.246), (0.283, 0.268), (0.172, 0.262)],
             [(0.742, 0.020), (0.768, -0.040), (0.792, 0.012), (0.781, 0.094), (0.752, 0.081)], [(0.610, -0.266), (0.742, -0.258), (0.801, -0.231), (0.700, -0.214), (0.628, -0.229)],
             [(1.262, -0.262), (1.335, -0.268), (1.398, -0.247), (1.371, -0.222), (1.290, -0.228)]],
    "right": [[(0.012, -0.169), (0.044, -0.222), (0.094, -0.188), (0.079, -0.098), (0.036, -0.079)], [(0.090, -0.268), (0.212, -0.262), (0.248, -0.233), (0.161, -0.212), (0.101, -0.226)],
              [(0.905, 0.212), (1.010, 0.219), (1.052, 0.251), (0.982, 0.269), (0.921, 0.257)], [(0.733, -0.142), (0.752, -0.071), (0.796, -0.092), (0.789, -0.168), (0.751, -0.181)],
              [(1.248, 0.214), (1.312, 0.222), (1.401, 0.243), (1.352, 0.268), (1.270, 0.259)]],
}
FLAKES_100 = {"left": [[(0.012, 0.090), (0.060, 0.074), (0.098, 0.160), (0.072, 0.230), (0.024, 0.200)], [(0.140, 0.211), (0.280, 0.216), (0.345, 0.244), (0.290, 0.270), (0.160, 0.266)]],
              "right": [[(0.010, -0.170), (0.046, -0.246), (0.100, -0.204), (0.084, -0.094), (0.032, -0.078)], [(0.890, 0.210), (1.020, 0.215), (1.066, 0.250), (0.990, 0.270), (0.905, 0.262)]]}


def leaf_parts(scale, side, s):
    """🚪 The parts of one shutter leaf with its louvres and fittings at one scale."""
    leaf, louvres, hinge = f"leaf-{side}", f"louvres-{side}", f"hinge-{side}"
    paint, new, iron = "pine-painted", "pine-bare", "wrought-iron"
    out = []
    lower = side == "left"
    if scale == "500":
        v0, v1 = (F_IN, F_IN + 0.048) if lower else (F_OUT - 0.048, F_OUT)
        out.append(part(f"leaf-{side}", leaf, "zx", rect(-HALF, HALF, 0, LEAF_L), v0, v1, paint, 0.42, "frame-paint", pen=0.2))
        return out
    hw = (-HALF, -FIELD_W) if s > 0 else (FIELD_W, HALF)
    fw = (FIELD_W, HALF) if s > 0 else (-HALF, -FIELD_W)
    hinge_stile = rect(hw[0], hw[1], 0, LEAF_L)
    free_stile = rect(fw[0], fw[1], 0, LEAF_L)
    if lower and scale in ("50", "100"):
        free_stile = [[FIELD_W, 0], [HALF - 0.025, 0], [HALF, 0.040], [HALF, LEAF_L], [FIELD_W, LEAF_L]]
    if scale == "200":
        ring = rect(-HALF, HALF, 0, LEAF_L)
        out.append(part(f"frame-{side}", leaf, "zx", ring, F_IN, F_OUT, paint, 0.5, "frame-paint", holes=[rect(-FIELD_W, FIELD_W, a, b) for a, b in FIELDS], d2=False))
        out.append(part(f"stile-hinge-{side}", leaf, "zx", hinge_stile, F_IN, F_OUT, paint, 0.5, "frame-paint", d3=False))
        out.append(part(f"stile-free-{side}", leaf, "zx", free_stile, F_IN, F_OUT, paint, 0.5, "frame-paint", d3=False))
        for name, (a, b) in zip(("bottom", "mid", "top"), RAILS):
            out.append(part(f"rail-{name}-{side}", leaf, "zx", rect(-FIELD_W, FIELD_W, a, b), F_IN, F_OUT, paint, 0.5, "frame-paint", d3=False))
        for i, (a, b) in enumerate(FIELDS):
            out.append(part(f"panel-{side}-{i + 1}", louvres, "zx", rect(-FIELD_W, FIELD_W, a, b), VC - 0.015, VC + 0.015, paint, 0.34, "louvres", flags={"envelope": True}))
            out.append(part(f"slat-edge-{side}-{i + 1}", louvres, "zx", rect(-FIELD_W + 0.004, FIELD_W - 0.004, a + 0.098, a + 0.108), 0.0044, 0.0048, paint, 0.2, "louvres", role="detail", repeat={"count": 5, "du": 0.1025}, d3=False, filled=False, pen=0.1))
            out.append(part(f"slat-back-{side}-{i + 1}", louvres, "zx", rect(-FIELD_W + 0.004, FIELD_W - 0.004, a + 0.092, a + 0.102), F_IN + 0.0002, F_IN + 0.0006, paint, 0.2, "louvres", role="detail", repeat={"count": 5, "du": 0.1025}, d3=False, filled=False, pen=0.1))
        for i, ub in enumerate(BAND_U):
            out.append(part(f"strap-{side}-{i + 1}", hinge, "zx", band_outline(ub, s, scale), 0.0, EYE_R, iron, 0.22, "fittings"))
        return out
    out.append(part(f"stile-hinge-{side}", leaf, "zx", hinge_stile, F_IN, F_OUT, paint, 0.5, "frame-paint"))
    out.append(part(f"stile-free-{side}", leaf, "zx", free_stile, F_IN, F_OUT, paint, 0.5, "frame-paint"))
    for name, (a, b) in zip(("bottom", "mid", "top"), RAILS):
        out.append(part(f"rail-{name}-{side}", leaf, "zx", rect(-FIELD_W, FIELD_W, a, b), F_IN, F_OUT, paint, 0.54, "frame-paint"))
    n, pitch, first, geom = (20, 0.030, 0.0225, (0.020, 0.0045, 45.0)) if scale == "50" else (13, 0.045, 0.0375, (0.023, 0.008, 25.0))
    gone = {("right", 0): 13 if scale == "50" else 8}
    fresh = {("left", 1): 6 if scale == "50" else 4}
    flags = {} if scale == "50" else {"envelope": True}
    for i, (a, _) in enumerate(FIELDS):
        name = ("lower", "upper")[i]
        runs = [(0, n, paint, 0.4, "")]
        cut = gone.get((side, i), fresh.get((side, i)))
        if cut is not None:
            runs = [(0, cut, paint, 0.4, "-a"), (cut + 1, n, paint, 0.4, "-b")]
            if (side, i) in fresh:
                runs.insert(1, (cut, cut + 1, new, 0.8, "-new"))
        for k0, k1, mat, tone, suffix in runs:
            rep = {"count": k1 - k0, "du": pitch} if k1 - k0 > 1 else None
            edge = a + first + pitch * k0 + (0.0127 if scale == "50" else 0.020)
            out.append(part(f"slat-edge-{side}-{name}{suffix}", louvres, "zx", rect(-FIELD_W + 0.004, FIELD_W - 0.004, edge - 0.002, edge + 0.002), 0.0044, 0.0048, mat, 0.2, "louvres", role="texture", repeat=rep, d3=False, filled=False, pen=0.1))
            back = a + first + pitch * k0 - (0.0127 if scale == "50" else 0.020)
            out.append(part(f"slat-back-{side}-{name}{suffix}", louvres, "zx", rect(-FIELD_W + 0.004, FIELD_W - 0.004, back - 0.002, back + 0.002), F_IN + 0.0002, F_IN + 0.0006, mat, 0.2, "louvres", role="texture", repeat=rep, d3=False, filled=False, pen=0.1))
            out.append(part(f"slats-{side}-{name}{suffix}", louvres, "xy", slat_profile(a + first + pitch * k0, *geom), -FIELD_W, FIELD_W, mat, tone, "louvres", repeat=rep, flags=flags, pen=0.13 if scale == "50" else 0.1))
    for i, ub in enumerate(BAND_U):
        out.append(part(f"band-{side}-{i + 1}", hinge, "zx", band_outline(ub, s, scale), F_OUT, F_OUT + BAND_T, iron, 0.22, "fittings", role="detail" if scale == "50" else "body"))
        if scale == "50":
            out.append(part(f"eye-{side}-{i + 1}", hinge, "yz", circle(0, 0, EYE_R, 16), ub - 0.020, ub + 0.020, iron, 0.2, "fittings", role="detail", holes=[circle(0, 0, EYE_BORE, 12)]))
            for j, w in enumerate((0.045, 0.160, 0.270)):
                out.append(part(f"bolt-{side}-{i + 1}-{j + 1}", hinge, "zx", circle(s * w, ub, 0.007, 8), F_OUT + BAND_T, F_OUT + BAND_T + 0.004, iron, 0.15, "fittings", role="detail", host=f"band-{side}-{i + 1}", flags={"texture": True}))
        else:
            out.append(part(f"eye-{side}-{i + 1}", hinge, "yz", circle(0, 0, EYE_R, 8), ub - 0.018, ub + 0.018, iron, 0.2, "fittings"))
    if scale == "50":
        out.append(part(f"hook-{side}", hinge, "zx", hook_outline(s), F_IN - 0.008, F_IN, iron, 0.2, "fittings", role="detail"))
        for j, fl in enumerate(FLAKES[side]):
            out.append(part(f"flake-{side}-{j + 1}", leaf, "zx", [(w, u) for u, w in fl], F_OUT - 0.001, F_OUT, new, 0.75, "frame-paint", role="texture", host="frame", d3=False, filled=False))
        for name, (a, b) in zip(("bottom", "mid", "top"), RAILS):
            for edge, w in (("hinge", -s * HALF), ("free", s * HALF)):
                out.append(part(f"tenon-{name}-{edge}-{side}", leaf, "xy", rect(a + 0.018, b - 0.018, VC - 0.006, VC + 0.006), w - 0.0006, w + 0.0006, new, 0.6, "frame-paint", role="texture", d3=False, filled=False))
        for j, w in enumerate((0.128, 0.150, 0.172)):
            out.append(part(f"pair-mark-{side}-{j + 1}", leaf, "zx", rect(s * w - 0.002, s * w + 0.002, 1.444, 1.476), F_OUT - 0.001, F_OUT, new, 0.2, "frame-paint", role="texture", host="frame", d3=False, filled=False))
    else:
        for j, fl in enumerate(FLAKES_100[side]):
            out.append(part(f"flake-{side}-{j + 1}", leaf, "zx", [(w, u) for u, w in fl], F_OUT - 0.001, F_OUT, new, 0.75, "frame-paint", role="texture", host="frame", d3=False, filled=False))
    return out


def stack_parts(scale):
    """🪵 Bearers, spacers and the two shutter dogs laid between the leaves."""
    soft, iron = "softwood", "wrought-iron"
    out = []
    for name, x in zip(("front", "rear"), BEARER_X):
        out.append(part(f"bearer-{name}", "stack", "xy", rect(x - BEARER / 2, x + BEARER / 2, 0, BEARER), -BEARER_L / 2, BEARER_L / 2, soft, 0.66, "bearers", pen=0.2 if scale == "500" else None))
    if scale == "500":
        return out
    for name, x in zip(("front", "rear"), BEARER_X):
        out.append(part(f"spacer-{name}", "spacers", "xy", rect(x - SPACER_B / 2, x + SPACER_B / 2, 0, SPACER_H), -SPACER_L / 2, SPACER_L / 2, soft, 0.7, "bearers"))
    for side in ("left", "right"):
        if scale == "50":
            out.append(part(f"dog-{side}", f"dog-{side}", "zx", [(w, u) for u, w in DOG_S], 0, DOG_T, iron, 0.2, "fittings", role="detail", holes=[circle(0, 0, 0.006, 10)]))
            out.append(part(f"dog-hole-{side}", f"dog-{side}", "zx", circle(0, 0, 0.006, 10), 0, DOG_T, iron, 0.05, "fittings", role="detail", host=f"dog-{side}", d3=False))
        elif scale == "100":
            out.append(part(f"dog-{side}", f"dog-{side}", "zx", [(w, u) for u, w in DOG_LOZENGE], 0, DOG_T, iron, 0.2, "fittings"))
        else:
            out.append(part(f"dog-{side}", f"dog-{side}", "zx", rect(-0.015, 0.015, -0.075, 0.075), 0, 0.012, iron, 0.2, "fittings"))
    return out


def parts(scale):
    """📋 Every part of one scale."""
    return stack_parts(scale) + [p for side, s in SIDES for p in leaf_parts(scale, side, s)]


def copies(p):
    """🔁 The (profile, lo, hi, suffix) of every copy of a part along u."""
    rep = p["repeat"]
    out = []
    for k in range(rep["count"] if rep else 1):
        du = rep["du"] * k if rep else 0.0
        if p["plane"] == "xy":
            prof, lo, hi = [[a + du, b] for a, b in p["profile"]], p["lo"], p["hi"]
        elif p["plane"] == "zx":
            prof, lo, hi = [[a, b + du] for a, b in p["profile"]], p["lo"], p["hi"]
        else:
            prof, lo, hi = p["profile"], p["lo"] + du, p["hi"] + du
        out.append((prof, lo, hi, f"-{k + 1:02d}" if rep else ""))
    return out


def world_box(p):
    """📦 The box of a part in the rest pose: (min, max) per world axis."""
    ox, oy, oz = REST[p["bone"]]
    lo, hi = [1e9] * 3, [-1e9] * 3
    for prof, a, b, _ in copies(p):
        for q in prof:
            for c in (a, b):
                uvw = {"xy": (q[0], q[1], c), "yz": (c, q[0], q[1]), "zx": (q[1], c, q[0])}[p["plane"]]
                for i, v in enumerate((ox + uvw[0], oy + uvw[1], oz + uvw[2])):
                    lo[i], hi[i] = min(lo[i], v), max(hi[i], v)
    return lo, hi


def solid(p):
    """🧊 The extrude solid of a part."""
    s = {"id": p["id"], "kind": "extrude", "bone": p["bone"], "material": p["material"], "role": p["role"], "tone": p["tone"], "profile": p["profile"], "plane": p["plane"], "from": r(p["lo"]), "to": r(p["hi"])}
    if p["holes"]:
        s["holes"] = p["holes"]
    if p["repeat"]:
        s["repeat"] = {"count": p["repeat"]["count"], "translation": [p["repeat"]["du"], 0, 0]}
    s.update(p["flags"])
    return s


def stroke(id_, z, pts):
    """🖊️ An open texture stroke on the bearers, flat in its view."""
    return {"id": id_, "bone": "stack", "role": "texture", "z": z, "filled": False, "tone": 0.3, "region": "bearers", "material": "softwood", "kind": "poly", "points": [[r(a), r(b)] for a, b in pts], "closed": False}


def bearer_strokes(scale, view, z):
    """🌲 Hand-drawn timber marks of the two bearers, different in every view: growth rings and a drying shake on the end grain (side elevation), grain along the length (front), the arris wane at the ends (plan)."""
    out = []
    if scale == "50":
        for name, x in zip(("front", "rear"), BEARER_X):
            m = 1 if name == "front" else -1
            if view == "elevation":
                out.append(stroke(f"ring-outer-{name}", z, [(x - 0.022 * m, 0.006), (x - 0.006 * m, 0.022), (x + 0.004 * m, 0.040), (x + 0.006 * m, 0.054)]))
                out.append(stroke(f"ring-inner-{name}", z, [(x - 0.004 * m, 0.006), (x + 0.010 * m, 0.020), (x + 0.018 * m, 0.036), (x + 0.021 * m, 0.054)]))
                out.append(stroke(f"shake-{name}", z, [(x + 0.012 * m, 0.006), (x + 0.016 * m, 0.016), (x + 0.014 * m, 0.024)]))
            elif view == "front" and name == "rear":
                out.append(stroke("grain-upper", z, [(-0.335, 0.043), (-0.12, 0.046), (0.05, 0.041), (0.21, 0.045), (0.335, 0.043)]))
                out.append(stroke("grain-lower", z, [(-0.335, 0.019), (-0.20, 0.016), (-0.02, 0.021), (0.16, 0.017), (0.335, 0.020)]))
                out.append(stroke("knot", z, [(0.095, 0.026), (0.108, 0.034), (0.124, 0.030), (0.116, 0.022), (0.100, 0.023)]))
            elif view == "plan":
                for sz in (1, -1):
                    out.append(stroke(f"wane-{name}-{'left' if sz > 0 else 'right'}", z, [(x - 0.018 * m, sz * 0.344), (x - 0.010 * m, sz * 0.310), (x - 0.014 * m, sz * 0.282)]))
    elif scale == "100":
        for name, x in zip(("front", "rear"), BEARER_X):
            if view == "elevation":
                out.append(stroke(f"ring-{name}", z, [(x - 0.016, 0.012), (x + 0.004, 0.030), (x + 0.012, 0.048)]))
            elif view == "front" and name == "rear":
                out.append(stroke("grain", z, [(-0.32, 0.030), (0.0, 0.033), (0.32, 0.029)]))
    return out


def shapes(scale, view):
    """✏️ The drawing of one view: every part as the prism it is, ordered far to near for the stored pose so that the paint order hides what the pose hides."""
    key = {"elevation": lambda b: -b[0][2], "front": lambda b: b[1][0], "plan": lambda b: b[1][1]}[view]
    ps = [p for p in parts(scale) if p["d2"]]
    main = sorted((p for p in ps if p["host"] is None), key=lambda p: round(key(world_box(p)), 4))
    order = []
    for p in main:
        order.append(p)
        order += [q for q in ps if q["host"] == p["id"]]
    order += [q for q in ps if q["host"] == "frame"]
    out, z, last = [], 0.0, None
    for p in order:
        group = (p["bone"], p["id"].rsplit("-", 1)[0] if p["host"] else p["id"])
        if group != last:
            z, last = z + 1, group
        for prof, lo, hi, suffix in copies(p):
            if p["plane"] == "xy":
                pts, sweep, z0, z1 = prof, "w", lo + REST[p["bone"]][2], hi + REST[p["bone"]][2]
            elif p["plane"] == "yz":
                pts, sweep, z0, z1 = prof, "u", lo, hi
            else:
                pts, sweep, z0, z1 = [[u, w] for w, u in prof], "v", lo, hi
            sh = {"id": p["id"] + suffix, "bone": p["bone"], "role": p["role"], "z": z, "filled": p["filled"], "tone": p["tone2"], "region": p["region"], "material": p["material"], "kind": "poly", "points": [[r(a), r(b)] for a, b in pts], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r(z0), "z1": r(z1)}}
            if scale == "500" and p["region"] == "frame-paint":
                del sh["region"]
                sh["regions"] = ["frame-paint", "louvres", "fittings"]
            if p["pen"]:
                sh["penMm"] = p["pen"]
            out.append(sh)
    return out + bearer_strokes(scale, view, z + 1)


def body(scale):
    """🧱 The body list of one scale."""
    return [solid(p) for p in parts(scale) if p["d3"]]


def box(id_, bone, size, at, material, tone, **kw):
    """📦 A box solid centred at `at` in its bone frame."""
    s = {"id": id_, "kind": "box", "bone": bone, "material": material, "role": "body", "tone": tone, "size": [r(v) for v in size], "transform": {"translation": [r(v) for v in at]}}
    s.update(kw)
    return s


def thermal(scale):
    """🌡️ The thermal list of one scale: every surface part bound to its region."""
    if scale != "500":
        return [{"id": "th-" + p["id"], "of": p["id"], "region": p["region"]} for p in parts(scale) if p["d3"] and not p["flags"].get("texture")]
    out = [{"id": "th-bearer-front", "of": "bearer-front", "region": "bearers"}, {"id": "th-bearer-rear", "of": "bearer-rear", "region": "bearers"}]
    for side, s in SIDES:
        v0, v1 = (F_IN, F_IN + 0.048) if side == "left" else (F_OUT - 0.048, F_OUT)
        fields = [rect(-FIELD_W, FIELD_W, a, b) for a, b in ((0.11, 0.69), (0.84, 1.42))]
        out.append({**solid(part(f"th-frame-{side}", f"leaf-{side}", "zx", rect(-HALF, HALF, 0, LEAF_L), v0, v1, "pine-painted", 0.5, "frame-paint", holes=fields)), "region": "frame-paint"})
        for i, f in enumerate(fields):
            out.append({**solid(part(f"th-field-{side}-{i + 1}", f"leaf-{side}", "zx", f, v0, v1, "pine-painted", 0.32, "louvres")), "region": "louvres"})
        out.append(box(f"th-straps-{side}", f"leaf-{side}", [LEAF_L, 0.048, 0.075], [LEAF_L / 2, (v0 + v1) / 2, -s * (HALF + 0.0375)], "wrought-iron", 0.22, region="fittings"))
    return out


def structure(scale):
    """🏗️ The structure list of one scale: bearers and spacers as members of the stack, the two stiles of each leaf as its member, joints at the pintle eyes."""
    f = FEATURE[scale]
    out = [{"id": "m-bearer-front", "of": "bearer-front", "member": "stack", "part": "member"}, {"id": "m-bearer-rear", "of": "bearer-rear", "member": "stack", "part": "member"}]
    if scale != "500":
        out += [{"id": "m-spacer-front", "of": "spacer-front", "member": "spacers", "part": "member"}, {"id": "m-spacer-rear", "of": "spacer-rear", "member": "spacers", "part": "member"}]
    for side, s in SIDES:
        if scale in ("50", "100"):
            out += [{"id": f"m-stile-hinge-{side}", "of": f"stile-hinge-{side}", "member": f"leaf-{side}", "part": "member"}, {"id": f"m-stile-free-{side}", "of": f"stile-free-{side}", "member": f"leaf-{side}", "part": "member"}]
            if scale == "50":
                out += [{"id": f"m-rail-{name}-{side}", "of": f"rail-{name}-{side}", "member": f"leaf-{side}", "part": "member"} for name in ("bottom", "mid", "top")]
        else:
            v0, v1 = (F_IN, F_OUT) if scale == "200" else ((F_IN, F_IN + 0.048) if side == "left" else (F_OUT - 0.048, F_OUT))
            for name, w in (("hinge", -s * (HALF - STILE / 2)), ("free", s * (HALF - STILE / 2))):
                out.append(box(f"m-stile-{name}-{side}", f"leaf-{side}", [LEAF_L, v1 - v0, STILE], [LEAF_L / 2, (v0 + v1) / 2, w], "pine-painted", 0.5, member=f"leaf-{side}", part="member", slender=True))
        g = max(f, 0.03)
        for i, ub in enumerate(BAND_U):
            out.append(box(f"j-pintle-{side}-{i + 1}", f"hinge-{side}", [max(f, 0.04), f, g], [ub, 0 if scale != "500" else VC, s * (g / 2 - 0.005)], "wrought-iron", 0.3, member=f"hinge-{side}", part="joint"))
    return out


PENS = {
    "50": {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    "100": {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    "200": {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25},
    "500": {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18},
}
RANGES = {"50": (20, 75), "100": (75, 150), "200": (150, 350), "500": (350, 1000)}

REP_DECISIONS = {
    "50": {
        "silhouette": t("Side elevation of the stack: two 60 x 60 mm bearers, the lower leaf (36 mm, 0.72 mm on paper), two 24 mm spacer battens, the upper leaf, 1.50 m long, with the strap hinges and their rolled eyes standing 6 mm proud of the outer faces. Front view: the top ends of both leaves over the 700 mm bearer, the pintle eyes at opposite edges. Plan: the outer face of the upper leaf with stiles, three rails, two louvre fields of twenty slats each and the two strap hinges; the lower leaf lies exactly under it.",
                        "Seitenansicht des Stapels: zwei Lagerhölzer 60 x 60 mm, der untere Laden (36 mm, 0,72 mm auf Papier), zwei Stapelleisten von 24 mm, der obere Laden, 1,50 m lang, mit den Langbändern und ihren gerollten Augen, die 6 mm über die Außenflächen vorstehen. Vorderansicht: die oberen Enden beider Läden über dem 700 mm langen Lagerholz, die Bandaugen an gegenüberliegenden Kanten. Draufsicht: die Außenseite des oberen Ladens mit Längsfriesen, drei Querfriesen, zwei Lamellenfeldern mit je zwanzig Lamellen und den zwei Langbändern; der untere Laden liegt genau darunter."),
        "retained": t("Every slat at its true section (9 x 40 mm at 45 degrees, pitch 30 mm), the gap of the missing slat in the lower field of the upper leaf, the unpainted replacement slat of the lower leaf, the broken horn of its meeting stile (25 x 40 mm), the strap hinges with three coach-bolt heads each, the storm hooks under the bottom rails, the two S-shaped shutter dogs laid between the leaves with their empty pivot holes, flaked paint patches and the chiselled pair mark III on the top rails.",
                      "Jede Lamelle im wahren Querschnitt (9 x 40 mm unter 45 Grad, Teilung 30 mm), die Lücke der fehlenden Lamelle im unteren Feld des oberen Ladens, die ungestrichene Ersatzlamelle des unteren Ladens, das abgebrochene Horn seines Schlagfrieses (25 x 40 mm), die Langbänder mit je drei Schlossschraubenköpfen, die Sturmhaken unter den unteren Querfriesen, die zwei S-förmigen Ladenhalter zwischen den Läden mit ihren leeren Drehpunktlöchern, abgeblätterte Farbstellen und das eingestemmte Paarzeichen III auf den oberen Querfriesen."),
        "merged": t("The housings of the slats in the stiles are not shown, a slat ends at the stile face; the through tenons of the rails are texture marks on the stile edges, not solids.", "Die Nuten der Lamellen in den Längsfriesen sind nicht dargestellt, eine Lamelle endet an der Friesfläche; die Durchgangszapfen der Querfriese sind Texturzeichen an den Frieskanten, keine Körper."),
        "omitted": t("Screw slots, the bore of the hinge eye in the drawing, the staple of the storm hook and the wood grain of the painted timber.", "Schraubenschlitze, die Bohrung des Bandauges in der Zeichnung, die Krampe des Sturmhakens und die Maserung des gestrichenen Holzes."),
        "thinElements": t("Strap hinges (6 mm), hooks and dogs (8 mm) are filled shapes with the 0.18 mm detail pen; flaked paint and pair marks are unfilled outlines with the 0.1 mm texture pen.", "Langbänder (6 mm), Haken und Ladenhalter (8 mm) sind gefüllte Formen mit der Detailfeder 0,18 mm; Farbabplatzungen und Paarzeichen sind ungefüllte Umrisse mit der Texturfeder 0,1 mm."),
        "hatching": t("No hatch: no view is a cut. Inner line work by hand per view: one 0.1 mm edge line per slat on the outer and on the inner face (the overlapping slats share one outline otherwise), the wedged through tenons of the three rails on the stile edges, growth rings and a drying shake on the end grain of the bearers in the side elevation, grain and a knot along the bearer in the front view, wane at the bearer ends in the plan.", "Keine Schraffur: keine Ansicht ist ein Schnitt. Innenzeichnung von Hand je Ansicht: je Lamelle eine Kantenlinie 0,1 mm auf der Außen- und auf der Innenseite (die überlappenden Lamellen teilen sonst einen Umriss), die verkeilten Durchgangszapfen der drei Querfriese an den Kanten der Längsfriese, Jahresringe und ein Trockenriss im Hirnholz der Lagerhölzer in der Seitenansicht, Maserung und ein Ast längs des Lagerholzes in der Vorderansicht, Waldkante an den Lagerholzenden in der Draufsicht."),
        "styles": t("Outline 0.35 mm, fittings 0.18 mm, texture 0.1 mm; painted timber mid grey, slats darker, the replacement slat pale, iron dark.", "Kontur 0,35 mm, Beschläge 0,18 mm, Textur 0,1 mm; gestrichenes Holz mittelgrau, Lamellen dunkler, die Ersatzlamelle hell, Eisen dunkel."),
        "overlays": t("Every frame member, slat, fitting, bearer and spacer is its own cell, each an extruded solid placement, so that the three views stay true when a leaf stands on its pintles and swings.", "Jedes Friesholz, jede Lamelle, jeder Beschlag, jedes Lagerholz und jede Leiste ist eine eigene Zelle, jeweils als extrudierter Körper platziert, damit die drei Ansichten stimmen, wenn ein Laden auf seinen Kloben steht und schwenkt."),
    },
    "100": {
        "silhouette": t("The stack as bearers, lower leaf, spacers and upper leaf (0.36 mm each on paper) with the strap hinges as a thin dark line on the faces. Plan: frame with two louvre fields of thirteen typified slats each and the two straps.", "Der Stapel als Lagerhölzer, unterer Laden, Leisten und oberer Laden (je 0,36 mm auf Papier) mit den Langbändern als dünne dunkle Linie auf den Flächen. Draufsicht: Rahmen mit zwei Lamellenfeldern aus je dreizehn typisierten Lamellen und den zwei Bändern."),
        "retained": t("Frame members at true size, the broken horn, the gap of the missing slat and the pale replacement slat, straps with solid eyes, the dogs as lozenges, two flaked patches per leaf.", "Frieshölzer in wahrer Größe, das abgebrochene Horn, die Lücke der fehlenden Lamelle und die helle Ersatzlamelle, Bänder mit vollen Augen, die Ladenhalter als Rauten, zwei Farbabplatzungen je Laden."),
        "merged": t("Twenty slats of 9 mm become thirteen typified slats of 16 mm at 25 degrees and 45 mm pitch per field; the tapered strap with its spear point becomes a plain bar.", "Zwanzig Lamellen von 9 mm werden je Feld zu dreizehn typisierten Lamellen von 16 mm unter 25 Grad mit 45 mm Teilung; das verjüngte Band mit Spitze wird ein gerader Flachstab."),
        "omitted": t("Bolt heads, storm hooks (8 mm), the pivot holes of the dogs and the pair marks.", "Schraubenköpfe, Sturmhaken (8 mm), die Drehpunktlöcher der Ladenhalter und die Paarzeichen."),
        "thinElements": t("Straps (6 mm) and dogs (8 mm) are filled shapes closed by the 0.25 mm outline pen; flaked paint is an unfilled 0.1 mm outline.", "Bänder (6 mm) und Ladenhalter (8 mm) sind gefüllte Formen, geschlossen durch die Konturfeder 0,25 mm; Farbabplatzungen sind ungefüllte Umrisse von 0,1 mm."),
        "hatching": t("No hatch. One 0.1 mm edge line per typified slat on both faces, one growth ring on each bearer end in the side elevation and one grain line along the bearer in the front view.", "Keine Schraffur. Je typisierter Lamelle eine Kantenlinie 0,1 mm auf beiden Seiten, ein Jahresring an jedem Lagerholzende in der Seitenansicht und eine Maserlinie längs des Lagerholzes in der Vorderansicht."),
        "styles": t("Outline 0.25 mm, texture 0.1 mm.", "Kontur 0,25 mm, Textur 0,1 mm."),
        "overlays": t("Frame members, typified slats, straps, dogs, bearers and spacers are their own cells.", "Frieshölzer, typisierte Lamellen, Bänder, Ladenhalter, Lagerhölzer und Leisten sind eigene Zellen."),
    },
    "200": {
        "silhouette": t("Two leaves (0.18 mm each on paper) with 24 mm spacers on two bearers; plan: frame with two darker louvre panels and two strap hinges (7.5 x 2.75 mm on paper).", "Zwei Läden (je 0,18 mm auf Papier) mit 24-mm-Leisten auf zwei Lagerhölzern; Draufsicht: Rahmen mit zwei dunkleren Lamellenfeldern und zwei Langbändern (7,5 x 2,75 mm auf Papier)."),
        "retained": t("Stiles, three rails, the two fields, the straps and the two dogs between the leaves.", "Längsfriese, drei Querfriese, die zwei Felder, die Bänder und die zwei Ladenhalter zwischen den Läden."),
        "merged": t("Each louvre field is one recessed panel of 30 mm; strap and eye are one bar of 11 mm; the dog is a plain bar of 12 mm.", "Jedes Lamellenfeld ist eine zurückgesetzte Platte von 30 mm; Band und Auge sind ein Stab von 11 mm; der Ladenhalter ist ein gerader Stab von 12 mm."),
        "omitted": t("Single slats, the missing and the replaced slat, the broken horn (25 mm), hooks, flaked paint.", "Einzelne Lamellen, die fehlende und die ersetzte Lamelle, das abgebrochene Horn (25 mm), Haken, Farbabplatzungen."),
        "thinElements": t("Straps and dogs are filled bars closed by the 0.18 mm outline pen.", "Bänder und Ladenhalter sind gefüllte Stäbe, geschlossen durch die Konturfeder 0,18 mm."),
        "hatching": t("No hatch. Five 0.1 mm slat lines per louvre field on both faces stand for the louvre texture.", "Keine Schraffur. Fünf Lamellenlinien 0,1 mm je Feld auf beiden Seiten stehen für die Jalousietextur."),
        "styles": t("Outline 0.18 mm; louvre panels darker than the frame.", "Kontur 0,18 mm; Lamellenfelder dunkler als der Rahmen."),
        "overlays": t("Frame members, panels, straps, dogs, bearers and spacers are their own cells.", "Frieshölzer, Felder, Bänder, Ladenhalter, Lagerhölzer und Leisten sind eigene Zellen."),
    },
    "500": {
        "silhouette": t("Two slabs of 1.50 x 0.55 m lying on each other on two bearers (3 x 1.1 mm in plan, 0.31 mm high on paper), each leaf one filled shape per view.", "Zwei Platten von 1,50 x 0,55 m aufeinander auf zwei Lagerhölzern (3 x 1,1 mm in der Draufsicht, 0,31 mm hoch auf Papier), jeder Laden eine gefüllte Form je Ansicht."),
        "retained": t("Length, width, the stacked pair and the bearers; the leaf tone lies between frame and louvre tone.", "Länge, Breite, das gestapelte Paar und die Lagerhölzer; der Ton des Ladens liegt zwischen Rahmen- und Lamellenton."),
        "merged": t("Widened: each leaf is drawn 48 mm thick instead of 36 mm and takes in its strap hinges and half of the 24 mm spacer gap, so the stack keeps its true height of 156 mm; the louvre fields (0.8 x 1.2 mm on paper with a 0.14 mm frame at 1:500) are below the print limit and are part of the leaf shape.", "Verbreitert: jeder Laden ist 48 statt 36 mm dick gezeichnet und nimmt seine Langbänder und die Hälfte des 24-mm-Leistenspalts auf, so dass der Stapel seine wahre Höhe von 156 mm behält; die Lamellenfelder (0,8 x 1,2 mm auf Papier mit 0,14 mm Rahmen bei 1:500) liegen unter der Druckgrenze und sind Teil der Ladenform."),
        "omitted": t("Spacers, shutter dogs, hinges, hooks, the louvre fields and every slat.", "Leisten, Ladenhalter, Bänder, Haken, die Lamellenfelder und jede Lamelle."),
        "thinElements": t("Leaves and bearers carry a 0.2 mm pen so that the 48 and 60 mm parts print over the whole band to 1:1000.", "Läden und Lagerhölzer tragen eine Feder von 0,2 mm, damit die Teile von 48 und 60 mm im ganzen Band bis 1:1000 drucken."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.2 mm on leaves and bearers; the louvre fields are fills without outline.", "Kontur 0,2 mm an Läden und Lagerhölzern; die Lamellenfelder sind Füllungen ohne Kontur."),
        "overlays": t("Each leaf, each field and each bearer is its own cell.", "Jeder Laden, jedes Feld und jedes Lagerholz ist eine eigene Zelle."),
    },
}

VOL_DECISIONS = {
    "50": [
        t("Body: each leaf is a mortised frame of two 70 x 36 mm stiles and three rails (110, 80 and 80 mm) with twenty fixed slats of 9 x 40 mm per field as repeated extrudes of the true inclined section; the upper leaf lacks one slat, the lower leaf has one unpainted replacement slat and a broken horn at the foot of its meeting stile. The strap hinges are tapered 6 mm bars with a spear point on the outer face of the bottom and top rail, their rolled eyes hollow tubes of 22 mm about the pintle axis, which is the origin of the hinge bone; a storm hook of 8 mm iron lies under each bottom rail.",
          "Körper: jeder Laden ist ein gezapfter Rahmen aus zwei Längsfriesen 70 x 36 mm und drei Querfriesen (110, 80 und 80 mm) mit zwanzig festen Lamellen 9 x 40 mm je Feld als wiederholte Extrusionen des wahren schrägen Querschnitts; dem oberen Laden fehlt eine Lamelle, der untere hat eine ungestrichene Ersatzlamelle und ein abgebrochenes Horn am Fuß seines Schlagfrieses. Die Langbänder sind verjüngte Flachstäbe von 6 mm mit Spitze auf der Außenseite des unteren und oberen Querfrieses, ihre gerollten Augen hohle Rohre von 22 mm um die Klobenachse, die der Ursprung des Bandknochens ist; unter jedem unteren Querfries liegt ein Sturmhaken aus 8-mm-Eisen."),
        t("Stack: two 60 x 60 x 700 mm bearers on the root bone, two 24 x 48 x 600 mm spacer battens on their own bone (they drop onto the bearers when the lower leaf is taken away), the two S-shaped shutter dogs of 8 mm flat iron with their empty pivot holes laid on the hinge stile of the lower leaf, each on its own bone that carries it to the wall.",
          "Stapel: zwei Lagerhölzer 60 x 60 x 700 mm am Wurzelknochen, zwei Stapelleisten 24 x 48 x 600 mm an einem eigenen Knochen (sie fallen auf die Lagerhölzer, wenn der untere Laden weggenommen wird), die zwei S-förmigen Ladenhalter aus 8-mm-Flacheisen mit ihren leeren Drehpunktlöchern auf dem Bandfries des unteren Ladens, jeder an einem eigenen Knochen, der ihn an die Wand trägt."),
        t("Thermal: frame timber, louvres (an exchange area that the frame envelope cannot show), iron fittings and the softwood of bearers and spacers are four regions that reference the body solids. Structure: the two stiles are the member of each leaf, bearers and spacers the members of the stack, a joint block sits at each pintle eye.",
          "Thermisch: Rahmenholz, Lamellen (eine Austauschfläche, die die Rahmenhülle nicht zeigen kann), Eisenbeschläge und das Nadelholz von Lagerhölzern und Leisten sind vier Regionen, die auf die Körper verweisen. Tragwerk: die zwei Längsfriese sind das Glied jedes Ladens, Lagerhölzer und Leisten die Glieder des Stapels, an jedem Bandauge sitzt ein Gelenkblock."),
    ],
    "100": [
        t("Body: the frame members keep their true sections; the louvres are typified for the 15 mm feature, thirteen slats of 16 x 46 mm at 25 degrees and 45 mm pitch per field as envelope solids on the louvre bone, with the gap of the missing slat and the pale replacement slat kept; straps are plain 6 mm bars with solid eyes, the dogs lozenges; bolt heads and storm hooks are left out.",
          "Körper: die Frieshölzer behalten ihre wahren Querschnitte; die Lamellen sind für die Einzelheit von 15 mm typisiert, je Feld dreizehn Lamellen 16 x 46 mm unter 25 Grad mit 45 mm Teilung als Hüllkörper am Lamellenknochen, die Lücke der fehlenden und die helle Ersatzlamelle bleiben; die Bänder sind gerade Stäbe von 6 mm mit vollen Augen, die Ladenhalter Rauten; Schraubenköpfe und Sturmhaken entfallen."),
        t("Thermal and structure follow the body as at 1:50; the joint blocks grow to 15 mm.", "Thermik und Tragwerk folgen dem Körper wie bei 1:50; die Gelenkblöcke wachsen auf 15 mm."),
    ],
    "200": [
        t("Body: each frame is one ring with two openings, each louvre field one 30 mm envelope panel set back 3 mm, strap and eye one 11 mm bar, each dog a plain bar of 12 mm; horn, slats and hooks are below the 30 mm feature.",
          "Körper: jeder Rahmen ist ein Ring mit zwei Öffnungen, jedes Lamellenfeld eine um 3 mm zurückgesetzte Hüllplatte von 30 mm, Band und Auge ein Stab von 11 mm, jeder Ladenhalter ein gerader Stab von 12 mm; Horn, Lamellen und Haken liegen unter der Einzelheit von 30 mm."),
        t("Structure: the stiles are separate slender members of the true 70 x 36 mm section inside the frame ring; joints of 30 mm.", "Tragwerk: die Längsfriese sind eigene schlanke Glieder im wahren Querschnitt 70 x 36 mm innerhalb des Rahmenrings; Gelenke von 30 mm."),
    ],
    "500": [
        t("Body: one slab of 1.50 x 0.55 x 0.048 m per leaf, widened from 36 mm so that it takes in the hinges and half the spacer gap and the stack keeps its height, on two 60 mm bearers; spacers, dogs and fittings are left out.",
          "Körper: je Laden eine Platte 1,50 x 0,55 x 0,048 m, von 36 mm verbreitert, so dass sie die Bänder und den halben Leistenspalt aufnimmt und der Stapel seine Höhe behält, auf zwei Lagerhölzern von 60 mm; Leisten, Ladenhalter und Beschläge entfallen."),
        t("Thermal: the slab is divided into a frame ring and two field panels so that every region keeps a solid; the fittings are one strip along the hinge edge at the size floor. Structure: stiles as slender members of the slab thickness, joints of 75 mm at the pintles.",
          "Thermisch: die Platte ist in einen Rahmenring und zwei Feldplatten geteilt, damit jede Region einen Körper behält; die Beschläge sind ein Streifen entlang der Bandkante an der Größenuntergrenze. Tragwerk: Längsfriese als schlanke Glieder in Plattendicke, Gelenke von 75 mm an den Kloben."),
    ],
}


def volume_of(p):
    """⚖️ Net volume of a part with its copies."""
    a = abs(area(p["profile"])) - sum(abs(area(h)) for h in p["holes"])
    return a * (p["hi"] - p["lo"]) * (p["repeat"]["count"] if p["repeat"] else 1)


def surface_of(p):
    """📐 Total surface of a part with its copies (both faces and the edge band, bores included)."""
    a = abs(area(p["profile"])) - sum(abs(area(h)) for h in p["holes"])
    edge = perimeter(p["profile"]) + sum(perimeter(h) for h in p["holes"])
    return (2 * a + edge * (p["hi"] - p["lo"])) * (p["repeat"]["count"] if p["repeat"] else 1)


P50 = [p for p in parts("50") if p["d3"] and not p["flags"].get("texture")]
RHO = {"pine-painted": RHO_PINE, "pine-bare": RHO_PINE, "softwood": RHO_SOFT, "wrought-iron": RHO_IRON}


def mass_on(*bones):
    """⚖️ Mass of the 1:50 solids on the named bones."""
    return round(sum(volume_of(p) * RHO[p["material"]] for p in P50 if p["bone"] in bones), 2)


M = {"stack": mass_on("stack"), "spacers": mass_on("spacers"), "dog": mass_on("dog-left")}
for _side in ("left", "right"):
    M[f"leaf-{_side}"] = mass_on(f"leaf-{_side}", f"louvres-{_side}")
    M[f"hinge-{_side}"] = mass_on(f"hinge-{_side}")
M_TOTAL = round(M["stack"] + M["spacers"] + 2 * M["dog"] + sum(M[f"{b}-{s}"] for b in ("leaf", "hinge") for s in ("left", "right")), 1)


def areas():
    """📐 Hand areas of the real object per region (m²): frame faces without the buried rail ends, slats all round, fittings and softwood all round."""
    frame = 0.0
    for p in P50:
        if p["region"] == "frame-paint":
            frame += surface_of(p)
    frame -= 2 * 2 * 2 * sum(b - a for a, b in RAILS) * LEAF_T
    return {"frame-paint": frame, "louvres": sum(surface_of(p) for p in P50 if p["region"] == "louvres"), "fittings": sum(surface_of(p) for p in P50 if p["region"] == "fittings"), "bearers": sum(surface_of(p) for p in P50 if p["region"] == "bearers")}


AREAS = areas()
I_LEAF = 2 * STILE * LEAF_T ** 3 / 12
WIND_CLOSED = 0.52 * LEAF_W * 1000
WIND_OPEN = 0.33 * LEAF_W * 1000


def bind(frame, louvres, fittings, bearers):
    """🌤️ The thermal binding of the four regions."""
    return {"regions": {"frame-paint": frame, "louvres": louvres, "fittings": fittings, "bearers": bearers}, "emitters": {}}


GROUND = {"exposedFraction": 1, "sunlitFraction": 0.2, "contact": {"fraction": 0.16, "tempC": 16}}
YARD = bind({"exposedFraction": 1, "sunlitFraction": 0.25, "contact": {"fraction": 0.05, "tempC": 18}}, {"exposedFraction": 1, "sunlitFraction": 0.2}, {"exposedFraction": 1, "sunlitFraction": 0.3, "contact": {"fraction": 0.4, "tempC": 20}}, GROUND)
CARRIED = bind({"exposedFraction": 1, "sunlitFraction": 0.3, "contact": {"fraction": 0.03, "tempC": 18}}, {"exposedFraction": 1, "sunlitFraction": 0.3}, {"exposedFraction": 1, "sunlitFraction": 0.35, "contact": {"fraction": 0.4, "tempC": 20}}, GROUND)
OPEN = bind({"exposedFraction": 1, "sunlitFraction": 0.45}, {"exposedFraction": 1, "sunlitFraction": 0.35}, {"exposedFraction": 1, "sunlitFraction": 0.15, "contact": {"fraction": 0.4, "tempC": 22}}, GROUND)
CLOSED = bind({"exposedFraction": 1, "sunlitFraction": 0.45}, {"exposedFraction": 1, "sunlitFraction": 0.4}, {"exposedFraction": 1, "sunlitFraction": 0.5, "contact": {"fraction": 0.4, "tempC": 24}}, GROUND)

DOG_TRAVEL = {}
for _side, _x, _sz in (("left", DOG_X[0], 1), ("right", DOG_X[1], -1)):
    _dx, _dy = DOG_WALL[0] - _x, DOG_WALL[1] - Y_FACE_LOW
    DOG_TRAVEL[_side] = {"axis": round(math.degrees(math.atan2(_dy, _dx)), 4), "dist": math.hypot(_dx, _dy), "dx": _dx, "dy": _dy, "dz": _sz * DOG_WALL[2] - DOG_Z}


def hung(twist_left, twist_right, dog_turn):
    """🪟 Bone offsets of the pair hung on its pintles: `twist` swings a leaf about its pintle axis, `dog_turn` turns the dogs in the wall plane."""
    out = {
        "spacers": {"dy": -LEAF_T},
        "carrier-left": {"dy": r(HANG_Y - Y_LOW), "dz": r(PINTLE_Z + AXIS)}, "hinge-left": {"angleDeg": 90, "twistDeg": twist_left},
        "carrier-right": {"dy": r(HANG_Y - Y_UP), "dz": r(-PINTLE_Z - AXIS)}, "hinge-right": {"angleDeg": 90, "twistDeg": twist_right},
    }
    for side, sign in (("left", 1), ("right", -1)):
        tr = DOG_TRAVEL[side]
        a = math.radians(tr["axis"])
        out[f"dog-carrier-{side}"] = {"dx": tr["dist"] * math.cos(a), "dy": tr["dist"] * math.sin(a), "dz": r(tr["dz"])}
        out[f"dog-{side}"] = {"angleDeg": 90, "abductionDeg": sign * dog_turn}
    return out


def wind(side, w, en, de):
    """🌬️ A wind line load along one leaf, world x."""
    return {"id": f"wind-{side}", "kind": "wind", "title": t(en, de), "fxN": 0, "fyN": 0, "distributed": {"bone": f"leaf-{side}", "fromM": 0, "toM": LEAF_L, "wxNPerM": round(w, 1), "wyNPerM": 0}, "source": "authored-estimate", "reference": "en-1991-1-4"}


PINTLES = ["pintle-left-lower", "pintle-left-upper", "pintle-right-lower", "pintle-right-upper"]
POSES = [
    {"id": "stored", "title": t("Stored on bearers", "Gelagert auf Lagerhölzern"), "description": t("The pair lies in the yard of the component exchange, outer faces up, on two bearers with two spacer battens between the leaves so that the strap hinges do not mark the paint; the two shutter dogs lie between the leaves.", "Das Paar liegt im Lager der Bauteilbörse, Außenseiten oben, auf zwei Lagerhölzern mit zwei Stapelleisten zwischen den Läden, damit die Langbänder den Anstrich nicht drücken; die zwei Ladenhalter liegen zwischen den Läden."), "bones": {}, "ground": "authored", "contacts": ["ground-front", "ground-rear"], "thermal": YARD, "loads": []},
    {"id": "lifted", "title": t("Upper leaf carried", "Oberer Laden getragen"), "description": t("The upper leaf is lifted 0.80 m off the stack, held level with one hand under each stile; spacers, dogs, the lower leaf and the bearers stay where they lie.", "Der obere Laden ist 0,80 m vom Stapel abgehoben, waagerecht gehalten mit je einer Hand unter jedem Längsfries; Leisten, Ladenhalter, der untere Laden und die Lagerhölzer bleiben liegen."), "bones": {"carrier-right": {"dy": LIFT}}, "ground": "authored", "contacts": ["grip-near", "grip-far"], "thermal": CARRIED, "loads": []},
    {"id": "reinstalled", "title": t("Reinstalled, open beside the window", "Wieder eingebaut, offen neben dem Fenster"), "description": t("Both leaves hang on their pintles beside a window opening of 1.13 m, folded back against the wall and held by the shutter dogs, with their bottom edges 0.95 m above the ground; wind suction of 0.33 kN/m² pulls them off the wall.", "Beide Läden hängen auf ihren Kloben neben einer Fensteröffnung von 1,13 m, an die Wand zurückgeklappt und von den Ladenhaltern gehalten, die Unterkanten 0,95 m über dem Boden; Windsog von 0,33 kN/m² zieht sie von der Wand."), "bones": hung(0, 0, 0), "ground": "authored", "contacts": PINTLES + ["dog-catch-left", "dog-catch-right"], "thermal": OPEN,
     "loads": [wind("left", WIND_OPEN, "Wind suction 182 N/m on the left leaf", "Windsog 182 N/m am linken Laden"), wind("right", WIND_OPEN, "Wind suction 182 N/m on the right leaf", "Windsog 182 N/m am rechten Laden")]},
    {"id": "reinstalled-closed", "title": t("Reinstalled, closed", "Wieder eingebaut, geschlossen"), "description": t("Both leaves are swung through 180 degrees over the window and hooked; the dogs hang turned aside; wind pressure of 0.52 kN/m² presses the leaves against the frame.", "Beide Läden sind um 180 Grad vor das Fenster geschwenkt und eingehakt; die Ladenhalter hängen zur Seite gedreht; Winddruck von 0,52 kN/m² drückt die Läden gegen den Rahmen."), "bones": hung(-180, 180, 90), "ground": "authored", "contacts": PINTLES + ["hook-catch-left", "hook-catch-right"], "thermal": CLOSED,
     "loads": [wind("left", -WIND_CLOSED, "Wind pressure 286 N/m on the left leaf", "Winddruck 286 N/m am linken Laden"), wind("right", -WIND_CLOSED, "Wind pressure 286 N/m on the right leaf", "Winddruck 286 N/m am rechten Laden")]},
]

CLIPS = [
    {"id": "lift", "title": t("Lift the upper leaf", "Oberen Laden abheben"), "description": t("Two hands take the upper leaf under its stiles and raise it 0.80 m off the spacers.", "Zwei Hände fassen den oberen Laden unter seinen Längsfriesen und heben ihn 0,80 m von den Leisten."), "durationS": 4, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 4, "pose": "lifted", "ease": "smooth"}],
     "contacts": [{"anchor": "ground-front", "fromS": 0, "toS": 0.3}, {"anchor": "ground-rear", "fromS": 0, "toS": 0.3}, {"anchor": "grip-near", "fromS": 0.3, "toS": 4}, {"anchor": "grip-far", "fromS": 0.3, "toS": 4}],
     "phases": [{"id": "take-up", "fromS": 0, "toS": 0.3, "title": t("Hands take the weight", "Hände übernehmen das Gewicht")}, {"id": "raise", "fromS": 0.3, "toS": 4, "title": t("Raise", "Anheben")}],
     "events": [{"t": 0.3, "kind": "contact-off", "title": t("Leaf leaves the spacers", "Laden verlässt die Leisten"), "target": "ground-front"}, {"t": 4, "kind": "motion", "title": t("Leaf held 0.80 m above the stack", "Laden 0,80 m über dem Stapel gehalten")}], "tracks": []},
    {"id": "closing", "title": t("Closing the shutters", "Läden schließen"), "description": t("The dogs are turned aside, both leaves swing through 180 degrees about their pintles and meet over the window, where the storm hooks catch.", "Die Ladenhalter werden zur Seite gedreht, beide Läden schwenken um 180 Grad um ihre Kloben und treffen sich vor dem Fenster, wo die Sturmhaken greifen."), "durationS": 8, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "reinstalled", "ease": "smooth"}, {"t": 1.5, "pose": "reinstalled", "ease": "smooth", "bones": hung(0, 0, 90)}, {"t": 4.5, "pose": "reinstalled", "ease": "smooth", "bones": hung(-90, 90, 90)}, {"t": 7.5, "pose": "reinstalled-closed", "ease": "smooth"}, {"t": 8, "pose": "reinstalled-closed", "ease": "smooth"}],
     "contacts": [*[{"anchor": a, "fromS": 0, "toS": 8} for a in PINTLES], {"anchor": "dog-catch-left", "fromS": 0, "toS": 1.5}, {"anchor": "dog-catch-right", "fromS": 0, "toS": 1.5}, {"anchor": "hook-catch-left", "fromS": 7.5, "toS": 8}, {"anchor": "hook-catch-right", "fromS": 7.5, "toS": 8}],
     "phases": [{"id": "release", "fromS": 0, "toS": 1.5, "title": t("Turn the dogs aside", "Ladenhalter wegdrehen")}, {"id": "swing", "fromS": 1.5, "toS": 7.5, "title": t("Swing the leaves", "Läden schwenken")}, {"id": "hook", "fromS": 7.5, "toS": 8, "title": t("Hook", "Einhaken")}],
     "events": [{"t": 1.5, "kind": "contact-off", "title": t("Dogs release the leaves", "Ladenhalter geben die Läden frei"), "target": "dog-catch-left"}, {"t": 4.5, "kind": "motion", "title": t("Leaves stand square to the wall", "Läden stehen rechtwinklig zur Wand")}, {"t": 7.5, "kind": "contact-on", "title": t("Storm hooks catch", "Sturmhaken greifen"), "target": "hook-catch-left"}], "tracks": []},
]

REFERENCES = [
    {"id": "din-18357", "citation": "DIN 18357:2019-09 VOB/C Mounting of door and window hardware, with DIN 18355:2019-09 Joinery work: hinged timber shutters (Klappläden), frame thickness 32 to 40 mm, bands and pintles (Ladenband, Stützkloben), shutter holders."},
    {"id": "reitmayer-holzfenster", "citation": "Reitmayer, U.: Holzfenster in handwerklicher Konstruktion. 7th ed., Julius Hoffmann, Stuttgart 1980, chapter on shutters: louvred shutters (Jalousieläden) with frame timbers about 35 x 70 mm, fixed slats about 9 to 10 x 40 to 45 mm housed at 45 degrees at about 30 mm pitch, bottom rail deeper than top and mid rail."},
    {"id": "din-68364", "citation": "DIN 68364:2003-05 Properties of wood species: Scots pine (Pinus sylvestris) mean density 520 kg/m³ at 12 % moisture content, modulus of elasticity 11 000 N/mm²."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes, Table 1 (C24: fm,k 24 N/mm², E0,mean 11.0 kN/mm², rho mean 420 kg/m³)."},
    {"id": "en-1991-1-4", "citation": "EN 1991-1-4:2005 Eurocode 1, wind actions, 4.5 and 7.2.2: peak velocity pressure about 0.65 kN/m² (terrain category III, 8 m, vb 25 m/s), cpe,10 +0.8 on the windward wall; the suction on a leaf folded against the wall is an authored estimate of half that pressure."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, Table 3: timber 500 kg/m³ lambda 0.13 W/mK, specific heat 1600 J/kgK; iron lambda 50 W/mK, 450 J/kgK."},
    {"id": "en-iso-13786", "citation": "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics: effective heat capacity of a layer exposed on both faces taken over half its thickness."},
    {"id": "emissivity-literature", "citation": "ASHRAE Handbook Fundamentals (2021), chapter 4, radiation properties: oil paints emissivity 0.92 to 0.96, dark green paint solar absorptance about 0.88, weathered and chalked lower; rusted iron emissivity 0.6 to 0.85. Values used are rounded authored estimates guided by this chapter."},
    {"id": "wrought-iron", "citation": "Bates, W.: Historical Structural Steelwork Handbook. BCSA, London 1984, section 2: wrought iron density 7700 kg/m³, modulus about 190 kN/mm², yield about 220 N/mm²."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (scales, line groups)."},
]

MATERIALS = [
    {"id": "pine-painted", "title": t("Pine, old green oil paint, chalked and flaking", "Kiefer, alter grüner Ölfarbanstrich, kreidend und abblätternd"), "emissivity": 0.93, "solarAbsorptivity": 0.78, "densityKgM3": RHO_PINE, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11.0e9, "strengthPa": 24.0e6, "source": "authored-estimate", "reference": "emissivity-literature"},
    {"id": "pine-bare", "title": t("Pine, bare: replacement slat and flaked patches", "Kiefer, roh: Ersatzlamelle und abgeblätterte Stellen"), "emissivity": 0.9, "solarAbsorptivity": 0.55, "densityKgM3": RHO_PINE, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11.0e9, "strengthPa": 24.0e6, "source": "authored-estimate", "reference": "emissivity-literature"},
    {"id": "wrought-iron", "title": t("Wrought iron fittings, rusted under old paint", "Schmiedeeiserne Beschläge, unter altem Anstrich angerostet"), "emissivity": 0.8, "solarAbsorptivity": 0.85, "densityKgM3": RHO_IRON, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 190.0e9, "strengthPa": 220.0e6, "source": "literature", "reference": "wrought-iron"},
    {"id": "softwood", "title": t("Softwood bearers and spacers C24, weathered", "Lagerhölzer und Leisten aus Nadelholz C24, verwittert"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_SOFT, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11.0e9, "strengthPa": 24.0e6, "source": "literature", "reference": "en-338"},
]


def regions():
    """🌡️ The four thermal regions."""
    return [
        {"id": "frame-paint", "title": t("Painted frame timber of both leaves", "Gestrichenes Rahmenholz beider Läden"), "kind": "surface", "model": "passive", "material": "pine-painted", "areaM2": round(AREAS["frame-paint"], 3), "characteristicLengthM": 0.55, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": 15000, "source": "authored-estimate", "reference": "en-iso-13786"},
        {"id": "louvres", "title": t("Louvre slats, all round", "Lamellen, rundum"), "kind": "surface", "model": "passive", "material": "pine-painted", "areaM2": round(AREAS["louvres"], 3), "areaBasis": "exchange", "characteristicLengthM": 0.04, "geometry": "vertical-plate", "skyViewFactor": 0.3, "layers": [], "heatCapacityJM2K": 3700, "source": "authored-estimate", "reference": "en-iso-13786"},
        {"id": "fittings", "title": t("Iron fittings: strap hinges, storm hooks, shutter dogs", "Eisenbeschläge: Langbänder, Sturmhaken, Ladenhalter"), "kind": "surface", "model": "passive", "material": "wrought-iron", "areaM2": round(AREAS["fittings"], 4), "characteristicLengthM": 0.04, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": 20800, "source": "authored-estimate", "reference": "en-iso-13786"},
        {"id": "bearers", "title": t("Softwood bearers and spacers", "Lagerhölzer und Leisten aus Nadelholz"), "kind": "surface", "model": "passive", "material": "softwood", "areaM2": round(AREAS["bearers"], 3), "characteristicLengthM": 0.06, "geometry": "vertical-plate", "skyViewFactor": 0.3, "layers": [], "heatCapacityJM2K": 20000, "source": "authored-estimate", "reference": "en-iso-13786"},
    ]


def anchors():
    """🪝 Ground contacts, hand grips, pintles, dog and hook catches."""
    out = []
    for name, de, x in (("front", "vorn", BEARER_X[0]), ("rear", "hinten", BEARER_X[1])):
        out.append({"id": f"ground-{name}", "bone": "stack", "x": x, "y": 0, "kind": "contact", "title": t(f"Bearer {name} on the ground", f"Lagerholz {de} auf dem Boden"), "support": "contact", "footprintLengthM": BEARER, "footprintWidthM": BEARER_L, "frictionCoefficient": 0.5})
    out.append({"id": "grip-near", "bone": "leaf-right", "x": 0.75, "y": F_IN, "z": -0.24, "kind": "support", "title": t("Hand under the near stile", "Hand unter dem vorderen Längsfries"), "support": "pin"})
    out.append({"id": "grip-far", "bone": "leaf-right", "x": 0.75, "y": F_IN, "z": 0.24, "kind": "support", "title": t("Hand under the far stile", "Hand unter dem hinteren Längsfries"), "support": "roller", "normalDeg": 90})
    for side, de, s in (("left", "links", 1), ("right", "rechts", -1)):
        out.append({"id": f"pintle-{side}-lower", "bone": f"hinge-{side}", "x": BAND_U[0], "y": 0, "kind": "support", "title": t(f"Lower pintle {side}", f"Unterer Kloben {de}"), "support": "pin"})
        out.append({"id": f"pintle-{side}-upper", "bone": f"hinge-{side}", "x": BAND_U[1], "y": 0, "kind": "support", "title": t(f"Upper pintle {side}", f"Oberer Kloben {de}"), "support": "pin"})
        out.append({"id": f"dog-catch-{side}", "bone": f"leaf-{side}", "x": 0.02, "y": F_IN, "z": s * 0.111, "kind": "support", "title": t(f"Shutter dog holding the {side} leaf", f"Ladenhalter am Laden {de}"), "support": "roller", "normalDeg": 0})
        out.append({"id": f"hook-catch-{side}", "bone": f"leaf-{side}", "x": 0.055, "y": F_IN, "z": s * 0.24, "kind": "support", "title": t(f"Storm hook of the {side} leaf in its eye", f"Sturmhaken des Ladens {de} in seiner Öse"), "support": "roller", "normalDeg": 0})
        out.append({"id": f"dog-pivot-{side}", "bone": f"dog-{side}", "x": 0, "y": 0, "kind": "attachment", "title": t(f"Pivot bolt of the {side} dog in the wall", f"Drehbolzen des Ladenhalters {de} in der Wand")})
    return out


def rig():
    """🦴 Stack as root, spacers that drop, a carrier and a pintle-axis bone per leaf with leaf and louvres on it, a carrier and a bone per shutter dog."""
    bones = [
        {"id": "stack", "parent": None, "title": t("Bearers of the stack (stay on the ground)", "Lagerhölzer des Stapels (bleiben am Boden)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": LEAF_L, "joint": {"type": "fixed"}, "mass": {"kg": M["stack"], "comX": 0.75, "comY": BEARER / 2, "distribution": "point", "source": "literature", "reference": "en-338"}},
        {"id": "spacers", "parent": "stack", "title": t("Spacer battens (drop onto the bearers when the lower leaf is gone)", "Stapelleisten (fallen auf die Lagerhölzer, wenn der untere Laden fehlt)"), "x": 0, "y": r(Y_FACE_LOW), "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -LEAF_T, "maxM": 0}, "mass": {"kg": M["spacers"], "comX": 0.75, "comY": SPACER_H / 2, "distribution": "point", "source": "literature", "reference": "en-338"}},
    ]
    for side, de, s, y in (("left", "links", 1, Y_LOW), ("right", "rechts", -1, Y_UP)):
        twist = {"twistMinDeg": -180, "twistMaxDeg": 0} if s > 0 else {"twistMinDeg": 0, "twistMaxDeg": 180}
        bones += [
            {"id": f"carrier-{side}", "parent": "stack", "title": t(f"Carrier of the {side} leaf (lifts it and moves it to its pintles)", f"Träger des Ladens {de} (hebt ihn und bringt ihn zu seinen Kloben)"), "x": 0, "y": r(y), "z": -s * AXIS, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.2, "swayMinM": -1.0, "swayMaxM": 1.0}},
            {"id": f"hinge-{side}", "parent": f"carrier-{side}", "title": t(f"Pintle axis of the {side} leaf with strap hinges and storm hook", f"Klobenachse des Ladens {de} mit Langbändern und Sturmhaken"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 90, **twist}, "mass": {"kg": M[f"hinge-{side}"], "comX": 0.70, "comY": F_OUT, "distribution": "point", "source": "literature", "reference": "wrought-iron"}},
            {"id": f"leaf-{side}", "parent": f"hinge-{side}", "title": t(f"Frame of the {side} leaf", f"Rahmen des Ladens {de}"), "x": 0, "y": 0, "z": s * AXIS, "angleDeg": 0, "lengthM": LEAF_L, "joint": {"type": "fixed"}, "mass": {"kg": M[f"leaf-{side}"], "comX": 0.75, "comY": r(VC), "distribution": "uniform", "source": "literature", "reference": "din-68364"}, "section": {"areaM2": round(2 * STILE * LEAF_T, 5), "secondMomentM4": round(I_LEAF, 10), "extremeFibreM": LEAF_T / 2, "material": "pine-painted", "title": t("Two pine stiles 70 x 36 mm", "Zwei Kiefern-Längsfriese 70 x 36 mm")}},
            {"id": f"louvres-{side}", "parent": f"leaf-{side}", "title": t(f"Louvre slats of the {side} leaf", f"Lamellen des Ladens {de}"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
        ]
    for side, de, x in (("left", "links", DOG_X[0]), ("right", "rechts", DOG_X[1])):
        tr = DOG_TRAVEL[side]
        bones += [
            {"id": f"dog-carrier-{side}", "parent": "stack", "title": t(f"Carrier of the {side} shutter dog (takes it from the stack to the wall)", f"Träger des Ladenhalters {de} (bringt ihn vom Stapel an die Wand)"), "x": x, "y": r(Y_FACE_LOW), "z": DOG_Z, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": tr["axis"], "minM": 0, "maxM": round(tr["dist"] + 0.001, 4), "swayMinM": -1.5, "swayMaxM": 1.5}},
            {"id": f"dog-{side}", "parent": f"dog-carrier-{side}", "title": t(f"Shutter dog {side}", f"Ladenhalter {de}"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 90}, "mass": {"kg": M["dog"], "comX": 0, "comY": DOG_T / 2, "distribution": "point", "source": "literature", "reference": "wrought-iron"}},
        ]
    return {"kind": "structural", "root": "stack", "bones": bones}


def tag(id_, en=None, de=None):
    """🏷️ A tag with the title of the archive, or a new handwritten one."""
    return {"id": id_, "title": TAGS[id_] if id_ in TAGS else t(en, de)}


def document():
    """📄 The whole asset document."""
    asset = {
        "id": "reclaimed-window-shutters",
        "category": "components",
        "title": t("Reclaimed Window Shutters", "Gebrauchte Fensterläden"),
        "summary": t(
            "A pair of louvred pine shutters, 55 x 150 cm each, from a dismantled house, as a component exchange stores them: lying on two bearers with spacer battens between the leaves, strap hinges and storm hooks still screwed on, the two shutter dogs laid in between, green oil paint flaking, one slat missing and one replaced; carried one leaf at a time and hung again on pintles beside a window, where they swing shut.",
            "Ein Paar Jalousieläden aus Kiefer, je 55 x 150 cm, aus einem rückgebauten Haus, wie eine Bauteilbörse sie lagert: liegend auf zwei Lagerhölzern mit Stapelleisten zwischen den Läden, Langbänder und Sturmhaken noch angeschraubt, die zwei Ladenhalter dazwischengelegt, grüne Ölfarbe abblätternd, eine Lamelle fehlend und eine ersetzt; einzeln getragen und wieder auf Kloben neben ein Fenster gehängt, wo sie zuschwenken."),
        "tags": [tag("component"), tag("reclaimed"), tag("timber"), tag("softwood"), tag("pine"), tag("window"), tag("shutter", "shutter", "Fensterladen"), tag("louvre"), tag("shading"), tag("pair"), tag("facade"), tag("weathered"), tag("historic")],
        "provenance": {"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": t(
            "Leaf 550 x 1500 x 36 mm, stiles 70 mm, rails 110/80/80 mm, 20 slats 9 x 40 mm per field; timber %.2f and %.2f kg at 520 kg/m³, fittings %.2f kg per leaf, dogs %.2f kg each, bearers %.2f kg, spacers %.2f kg. All positions of traces are authored estimates of a typical shutter pair of about 1900 to 1930. Standards and literature are cited from general knowledge; the documents were not opened for this model." % (M["leaf-left"], M["leaf-right"], M["hinge-left"], M["dog"], M["stack"], M["spacers"]),
            "Laden 550 x 1500 x 36 mm, Längsfriese 70 mm, Querfriese 110/80/80 mm, 20 Lamellen 9 x 40 mm je Feld; Holz %.2f und %.2f kg bei 520 kg/m³, Beschläge %.2f kg je Laden, Ladenhalter je %.2f kg, Lagerhölzer %.2f kg, Leisten %.2f kg. Alle Lagen der Spuren sind Schätzungen eines typischen Ladenpaars von etwa 1900 bis 1930. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet." % (M["leaf-left"], M["leaf-right"], M["hinge-left"], M["dog"], M["stack"], M["spacers"]))},
        "dimensions": {"heightM": r(Y_UP + EYE_R), "widthM": LEAF_L, "depthM": BEARER_L, "massKg": M_TOTAL},
        "materials": MATERIALS,
        "rig": rig(),
        "anchors": anchors(),
        "representations": {s: {"status": "authored", "denominator": int(s), "validRange": {"minDenominator": RANGES[s][0], "maxDenominator": RANGES[s][1]}, "pens": PENS[s], "hatches": [], "geometry": {v: shapes(s, v) for v in ("elevation", "front", "plan")}, "decisions": REP_DECISIONS[s]} for s in ("50", "100", "200", "500")},
        "symbols": [],
        "poses": POSES,
        "clips": CLIPS,
        "thermal": {"environment": {"airTempC": 20, "meanRadiantTempC": 20, "skyTempC": 8, "groundTempC": 18, "relativeHumidity": 0.5, "windMS": 1, "windDirectionDeg": 0, "solarWM2": 500, "diffuseFraction": 0.2, "pressurePa": 101325}, "operating": [], "regions": regions(), "emitters": [], "assumptions": [
            t("The frame timber (36 mm, exposed on both faces) stores heat over half its thickness, 18 mm x 520 kg/m³ x 1600 J/kgK = 15 kJ/m²K; a 9 mm slat 3.7 kJ/m²K; the 6 mm iron lying on timber over its whole thickness.", "Das Rahmenholz (36 mm, beidseitig frei) speichert Wärme über die halbe Dicke, 18 mm x 520 kg/m³ x 1600 J/kgK = 15 kJ/m²K; eine 9-mm-Lamelle 3,7 kJ/m²K; das 6-mm-Eisen auf dem Holz über seine ganze Dicke."),
            t("Chalked dark green oil paint absorbs 0.78 of the sunlight and emits 0.93, bare pine where the paint has flaked and the unpainted replacement slat absorb 0.55; the values are authored estimates. The flaked patches (about 4 % of the frame) are part of the frame region.", "Kreidende dunkelgrüne Ölfarbe absorbiert 0,78 des Sonnenlichts und emittiert 0,93, rohe Kiefer an den abgeblätterten Stellen und die ungestrichene Ersatzlamelle absorbieren 0,55; die Werte sind Schätzungen. Die abgeblätterten Stellen (etwa 4 % des Rahmens) gehören zur Rahmenregion."),
            t("The louvre area is the whole surface of the 79 slats, an exchange area like a fin pack that the coarse envelopes cannot show; the frame area is the total outer surface of stiles and rails.", "Die Lamellenfläche ist die ganze Oberfläche der 79 Lamellen, eine Austauschfläche wie ein Rippenpaket, die die groben Hüllen nicht zeigen können; die Rahmenfläche ist die gesamte Außenfläche der Friese."),
            t("Stored and carried the pair is in the open yard on a mild sunny day; reinstalled it hangs on a sunlit facade.", "Gelagert und getragen ist das Paar im offenen Lager an einem milden sonnigen Tag; wieder eingebaut hängt es an einer besonnten Fassade."),
        ], "passengers": []},
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "assumptions": [
            t("Each leaf is carried by its two stiles (pine, taken as C24: E 11.0 GPa, fm,k 24 MPa; A 50.4 cm², I 54.4 cm⁴ about the leaf plane); the rails and slats only space them.", "Jeder Laden wird von seinen zwei Längsfriesen getragen (Kiefer, als C24 angesetzt: E 11,0 GPa, fm,k 24 MPa; A 50,4 cm², I 54,4 cm⁴ um die Ladenebene); Querfriese und Lamellen halten sie nur auf Abstand."),
            t("Each pose names its own contacts: stored, the stack bears through the two bearers on the ground; carried, two hands under the stiles of the upper leaf; hung, two pintles per leaf plus the shutter dog (open) or the storm hook (closed), which stops the leaf from swinging.", "Jede Pose nennt ihre eigenen Kontakte: gelagert trägt der Stapel über die zwei Lagerhölzer auf den Boden ab; getragen zwei Hände unter den Längsfriesen des oberen Ladens; gehängt zwei Kloben je Laden und der Ladenhalter (offen) oder der Sturmhaken (geschlossen), der das Schwenken verhindert."),
            t("The whole asset is one rigid body for the reactions, so the parts left on the ground in the carried and hung poses are carried by the active supports through the rig; in the carried pose this adds the weight of the stack to the two hands, which really carry only the upper leaf of about 10 kg.", "Das ganze Asset ist für die Reaktionen ein starrer Körper, daher werden die in den getragenen und gehängten Posen am Boden gebliebenen Teile über das Skelett von den aktiven Auflagern getragen; in der getragenen Pose kommt so das Gewicht des Stapels zu den zwei Händen hinzu, die tatsächlich nur den oberen Laden von etwa 10 kg tragen."),
            t("Wind: 0.52 kN/m² pressure on the closed leaves (0.8 x 0.65 kN/m²), 0.33 kN/m² suction on the open leaves, over the full leaf area without a reduction for the louvre gaps.", "Wind: 0,52 kN/m² Druck auf die geschlossenen Läden (0,8 x 0,65 kN/m²), 0,33 kN/m² Sog auf die offenen Läden, über die volle Ladenfläche ohne Abminderung für die Lamellenspalte."),
        ], "clinical": False},
        "volumes": {s: {"status": "authored", "denominator": int(s), "body": body(s), "thermal": thermal(s), "structure": structure(s), "decisions": VOL_DECISIONS[s]} for s in ("50", "100", "200", "500")},
        "presentation": {"defaultPose": "stored", "defaultClip": "closing", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


if __name__ == "__main__":
    doc = document()
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print("[DEBUG] masses", M, "total", M_TOTAL)
    print("[DEBUG] areas", {k: round(v, 4) for k, v in AREAS.items()})
    print("[DEBUG] stack heights", r(Y_LOW), r(Y_FACE_LOW), r(Y_UP), r(Y_UP + EYE_R))
    for s in ("50", "100", "200", "500"):
        v = doc["asset"]["volumes"][s]
        print(f"[DEBUG] 1:{s} solids body {sum(x.get('repeat', {}).get('count', 1) for x in v['body'])} ({len(v['body'])} entries), thermal {len(v['thermal'])}, structure {len(v['structure'])}; shapes " + "/".join(str(len(doc['asset']['representations'][s]['geometry'][w])) for w in ("elevation", "front", "plan")))
