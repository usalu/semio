"""🪨 Authoritative chisel of the staffage asset `reclaimed-slate-crate`: every hand-chosen number of the reclaimed roof slates standing on edge in their slatted crate on a EUR pallet, and of the double-lap patch they are nailed again on sarking boards, written out as the asset document `🔣️.json` next to this script.

Run: `python3 author-reclaimed-slate-crate.py` (prints the reference measurements of the model).

See ../../brief.md for the contract and ../../reports/reclaimed-slate-crate.md for the reference table.
"""
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
SLUG = "reclaimed-slate-crate"
SCALES = ("50", "100", "200", "500")

L = 0.300
W = 0.200
T = 0.005
P = 0.0055
N_ROW = 190
GAUGE = 0.100
LAP = L - 2 * GAUGE
SPLIT = L - GAUGE
HOLE_U = 0.090
HOLE_V = 0.025
HOLE_R = 0.002
ALPHA = 30.0
DELTA = math.degrees(math.asin(T / GAUGE))
RHO_SLATE = 2800.0
RHO_PALLET = 520.0
RHO_CRATE = 480.0
RHO_LATH = 450.0
RHO_SARKING = 460.0

DECK = 0.144
X_ROWS = ((0.0, 0.1), (0.3275, 0.4725), (0.7, 0.8))
Z_ROWS = ((-0.6, -0.455), (-0.0725, 0.0725), (0.455, 0.6))
DECK_X = ((0.0, 0.145), (0.18625, 0.28625), (0.3275, 0.4725), (0.51375, 0.61375), (0.655, 0.8))
X_NAME = ("rear", "middle", "front")
SIDE = ("right", "centre", "left")
X_DE = ("hinten", "mitte", "vorn")
SIDE_DE = ("rechts", "mitte", "links")

CX = (0.03, 0.77)
CZ = 0.57
CLEAT_T = 0.025
CLEAT_W = 0.070
SLAT_T = 0.020
CRATE_H = 0.445
SLAT_Y = ((0.0, 0.095), (0.193, 0.288), (0.35, 0.445))
IX = (CX[0] + CLEAT_T + SLAT_T, CX[1] - CLEAT_T - SLAT_T)
IZ = CZ - CLEAT_T - SLAT_T
LONG_CLEAT_Z = ((-CZ, -CZ + CLEAT_W), (-CLEAT_W / 2, CLEAT_W / 2), (CZ - CLEAT_W, CZ))
EX = (CX[0] + CLEAT_T, CX[1] - CLEAT_T)
END_CLEAT_X = ((EX[0], EX[0] + CLEAT_W), (EX[1] - CLEAT_W, EX[1]))

ROW_X = {"a": 0.078, "b": 0.422}
ROW_LEN = N_ROW * P
ROW_Z = (-ROW_LEN / 2, ROW_LEN / 2)
LATH_H = 0.015
LATH_W = 0.045
LATH_U = (0.05, 0.205)
TIER_V = {"1": 0.0, "2": W + LATH_H}
ROWS = [("1", "a"), ("1", "b"), ("2", "a"), ("2", "b")]

BOARD_T = 0.022
BOARD_W = 0.140
BOARD_LEN = 1.04
BOARD_GAP = 0.002
BOARD_PITCH = BOARD_W + BOARD_GAP
SPINE_X = (0.378, 0.400)
BOARD_REST = [(SPINE_X[0], 0), (SPINE_X[0], 1), (SPINE_X[0], 2), (SPINE_X[1], 0), (SPINE_X[1], 1)]
FILLET_T = 0.012
FILLET_W = 0.045
SLOPE = 5 * BOARD_W + 4 * BOARD_GAP
HEAD0 = SLOPE - 0.004 - L
FILLET_S = HEAD0 + FILLET_T / math.tan(math.radians(DELTA))
ROOF_X0 = 1.05
ROOF_Y0 = 1.45
RAFTER_Z = (-0.30, 0.30)
K_EVEN = (30, 67, 104)
K_ODD = (48, 85, 122)
PATCH = [(("2", "a"), K_EVEN), (("2", "a"), K_ODD), (("2", "b"), K_EVEN), (("2", "b"), K_ODD), (("1", "a"), K_EVEN)]
SNOW_KNM2 = 0.8 * 0.85
WIND_KNM2 = 1.5 * 0.65
QK = 1000.0
PATCH_WIDTH = (K_ODD[2] - K_EVEN[0]) * P + W
THICK_500 = 0.075
BOARD_500 = 0.030
BED_500 = 0.030
SKIN_500 = 0.030
COVER_500 = BED_500 + SKIN_500
COVER_Y0 = BOARD_500 - BOARD_T
CRUSTS = {
    "a": [(-0.009, -0.002), (-0.005, -0.007), (0.002, -0.008), (0.008, -0.003), (0.007, 0.004), (0.001, 0.008), (-0.006, 0.006)],
    "b": [(-0.009, -0.006), (0.0, -0.009), (0.009, -0.004), (0.008, 0.007), (-0.002, 0.009), (-0.010, 0.003)],
    "c": [(-0.012, 0.0), (-0.007, -0.008), (0.003, -0.009), (0.011, -0.004), (0.009, 0.007), (-0.001, 0.009), (-0.009, 0.007)],
}
CRUST_SPOTS = [
    [(0.226, 0.048, "a"), (0.262, 0.118, "c"), (0.236, 0.158, "b")],
    [(0.270, 0.040, "b"), (0.232, 0.096, "a"), (0.268, 0.152, "c")],
    [(0.240, 0.036, "c"), (0.276, 0.090, "b"), (0.228, 0.140, "a")],
    [(0.258, 0.060, "a"), (0.226, 0.122, "b"), (0.272, 0.160, "c")],
    [(0.232, 0.064, "b"), (0.266, 0.100, "a"), (0.244, 0.162, "c")],
]


def t(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r(v):
    """🎯 Rounds a coordinate to a thousandth of a millimetre."""
    return round(v + 0.0, 6)


def pts(points):
    """📐 Rounded point list."""
    return [[r(x), r(y)] for x, y in points]


def area(points):
    """📏 Signed shoelace area of a polygon."""
    return sum(points[i][0] * points[(i + 1) % len(points)][1] - points[(i + 1) % len(points)][0] * points[i][1] for i in range(len(points))) / 2


def perimeter(points):
    """🧵 Perimeter of a closed polygon."""
    return sum(math.hypot(points[(i + 1) % len(points)][0] - points[i][0], points[(i + 1) % len(points)][1] - points[i][1]) for i in range(len(points)))


def ccw(points):
    """🔄 The ring counter-clockwise."""
    return list(points) if area(points) > 0 else list(reversed(points))


def clip_u(points, at, keep_low):
    """✂️ The part of a convex ring on one side of the line u = at."""
    out = []
    n = len(points)
    for i in range(n):
        a, b = points[i], points[(i + 1) % n]
        ina = (a[0] <= at + 1e-12) if keep_low else (a[0] >= at - 1e-12)
        inb = (b[0] <= at + 1e-12) if keep_low else (b[0] >= at - 1e-12)
        if ina:
            out.append(a)
        if ina != inb and abs(b[0] - a[0]) > 1e-12:
            f = (at - a[0]) / (b[0] - a[0])
            out.append((at, a[1] + f * (b[1] - a[1])))
    clean = []
    for p in out:
        if not clean or math.hypot(p[0] - clean[-1][0], p[1] - clean[-1][1]) > 1e-9:
            clean.append(p)
    if len(clean) > 1 and math.hypot(clean[0][0] - clean[-1][0], clean[0][1] - clean[-1][1]) < 1e-9:
        clean.pop()
    return clean


FACES = {
    "plain": [(0.0, 0.0), (L, 0.0), (L, W), (0.0, W)],
    "tail-chip": [(0.0, 0.0), (L, 0.0), (L, W - 0.014), (L - 0.020, W), (0.0, W)],
    "shoulder-chip": [(0.012, 0.0), (L - 0.016, 0.0), (L, 0.011), (L, W), (0.0, W), (0.0, 0.016)],
}


def variant(k):
    """🎲 Which of the three hand-drawn outlines slate k of a row has: every fourth has lost its upper tail corner, every fourth both lower corners."""
    return {1: "tail-chip", 3: "shoulder-chip"}.get(k % 4, "plain")


def face(scale, k, part="whole"):
    """🪨 The face outline (u, v) of slate k at a scale: head at u = 0, tail at u = L; the chips are real geometry only at 1:50; `part` cuts it at the end of the lap."""
    ring = FACES[variant(k)] if scale == "50" else FACES["plain"]
    if part == "head":
        ring = clip_u(ring, SPLIT, True)
    elif part == "tail":
        ring = clip_u(ring, SPLIT, False)
    elif part == "top":
        ring = clip_u(ring, GAUGE, True)
    elif part == "middle":
        ring = clip_u(clip_u(ring, GAUGE, False), SPLIT, True)
    return pts(ccw(ring))


def z_of(k):
    """↔️ The lateral position of the back face of slate k of a row (the slate lies from there 5 mm towards the right)."""
    return ROW_Z[0] + T + P * k


PATCH_SLATES = []
for course, (slot, ks) in enumerate(PATCH):
    for j, k in enumerate(ks):
        board = int((HEAD0 - GAUGE * course + HOLE_U) // BOARD_PITCH)
        PATCH_SLATES.append({"id": f"slate-c{course}-{j}", "course": course, "column": j, "tier": slot[0], "row": slot[1], "k": k, "board": board})
PATCH_KEYS = {(p["tier"], p["row"], p["k"]) for p in PATCH_SLATES}


def row_id(tier, row):
    """🏷️ Bone id of a row of a tier."""
    return f"row-t{tier}-{row}"


def row_slates(tier, row):
    """🧮 The slate indices that stay in a row (the patch slates have bones of their own)."""
    return [k for k in range(N_ROW) if (tier, row, k) not in PATCH_KEYS]


def runs(ks):
    """🔁 Arithmetic runs among sorted indices: (first, step, count)."""
    out = []
    i = 0
    while i < len(ks):
        if i + 1 == len(ks):
            out.append((ks[i], 0, 1))
            break
        step = ks[i + 1] - ks[i]
        n = 2
        while i + n < len(ks) and ks[i + n] - ks[i + n - 1] == step:
            n += 1
        out.append((ks[i], step, n))
        i += n
    return out


def ex(id_, bone, material, tone, profile, plane, lo, hi, **kw):
    """🧊 An extrude solid."""
    s = {"id": id_, "kind": "extrude", "bone": bone, "material": material, "role": "body", "tone": tone, "profile": profile, "plane": plane, "from": r(lo), "to": r(hi)}
    s.update(kw)
    return s


def box(id_, bone, material, tone, size, at, **kw):
    """📦 A box solid centred at `at` in its bone frame."""
    s = {"id": id_, "kind": "box", "bone": bone, "material": material, "role": "body", "tone": tone, "size": [r(v) for v in size], "transform": {"translation": [r(v) for v in at]}}
    s.update(kw)
    return s


def wbox(id_, bone, material, tone, x, y, z, origin, **kw):
    """📦 A box given by its world ranges on a bone at `origin` with world-parallel axes."""
    return box(id_, bone, material, tone, [x[1] - x[0], y[1] - y[0], z[1] - z[0]], [(x[0] + x[1]) / 2 - origin[0], (y[0] + y[1]) / 2 - origin[1], (z[0] + z[1]) / 2 - origin[2]], **kw)


PALLET_O = (0.0, DECK, 0.0)
PALLET_TONE = {"bottom": 0.5, "block": 0.46, "cross": 0.54, "deck": 0.58, "runner": 0.5, "plate": 0.56, "foot": 0.47, "slab": 0.52}


def pallet_parts(scale):
    """🪵 The world boxes the pallet of a scale is built and drawn from: part by part at 1:50, runners under a plate at 1:100, a plate on nine feet at 1:200, one slab at 1:500."""
    out = []
    if scale == "50":
        for i, x in enumerate(X_ROWS):
            out.append({"id": f"bottom-board-{X_NAME[i]}", "kind": "bottom", "x": x, "y": (0.0, 0.022), "z": (-0.6, 0.6)})
        for i, x in enumerate(X_ROWS):
            for k, z in enumerate(Z_ROWS):
                out.append({"id": f"block-{X_NAME[i]}-{SIDE[k]}", "kind": "block", "x": x, "y": (0.022, 0.1), "z": z})
        for k, z in enumerate(Z_ROWS):
            out.append({"id": f"cross-board-{SIDE[k]}", "kind": "cross", "x": (0.0, 0.8), "y": (0.1, 0.122), "z": z})
        for i, x in enumerate(DECK_X):
            out.append({"id": f"deck-board-{i + 1}", "kind": "deck", "x": x, "y": (0.122, DECK), "z": (-0.6, 0.6)})
    elif scale == "100":
        for i, x in enumerate(X_ROWS):
            out.append({"id": f"runner-{X_NAME[i]}", "kind": "runner", "x": x, "y": (0.0, 0.1), "z": (-0.6, 0.6)})
        out.append({"id": "upper-plate", "kind": "plate", "x": (0.0, 0.8), "y": (0.1, DECK), "z": (-0.6, 0.6)})
    elif scale == "200":
        out.append({"id": "upper-plate", "kind": "plate", "x": (0.0, 0.8), "y": (0.1, DECK), "z": (-0.6, 0.6)})
        for i, x in enumerate(X_ROWS):
            for k, z in enumerate(Z_ROWS):
                out.append({"id": f"foot-{X_NAME[i]}-{SIDE[k]}", "kind": "foot", "x": x, "y": (0.0, 0.1), "z": z})
    else:
        out.append({"id": "pallet-slab", "kind": "slab", "x": (0.0, 0.8), "y": (0.0, DECK), "z": (-0.6, 0.6)})
    return out


def runner_ring():
    """🪵 The (v, w) outline of a runner of 1:100 in the pallet frame: one bottom board with its three blocks."""
    lo, hi, b = -DECK, 0.1 - DECK, 0.022 - DECK
    return [(lo, -0.6), (lo, 0.6), (hi, 0.6), (hi, Z_ROWS[2][0]), (b, Z_ROWS[2][0]), (b, Z_ROWS[1][1]), (hi, Z_ROWS[1][1]), (hi, Z_ROWS[1][0]), (b, Z_ROWS[1][0]), (b, Z_ROWS[0][1]), (hi, Z_ROWS[0][1]), (hi, -0.6)]


def pallet_body(scale):
    """🪵 Body solids of the pallet."""
    out = []
    for p in pallet_parts(scale):
        if p["kind"] == "runner":
            out.append(ex(p["id"], "pallet", "pallet-timber", PALLET_TONE["runner"], pts(ccw(runner_ring())), "yz", p["x"][0], p["x"][1]))
        else:
            out.append(wbox(p["id"], "pallet", "pallet-timber", PALLET_TONE[p["kind"]], p["x"], p["y"], p["z"], PALLET_O))
    return out


def crate_parts():
    """📦 The true parts of the crate as ranges above the deck: cleats outside, slats inside them (x, y, z)."""
    out = []
    for side, x in (("rear", (CX[0], CX[0] + CLEAT_T)), ("front", (CX[1] - CLEAT_T, CX[1]))):
        for k, z in enumerate(LONG_CLEAT_Z):
            out.append({"id": f"cleat-{side}-{SIDE[k]}", "kind": "cleat", "wall": side, "x": x, "y": (0.0, CRATE_H), "z": z})
    for side, z in (("right", (-CZ, -CZ + CLEAT_T)), ("left", (CZ - CLEAT_T, CZ))):
        for i, x in enumerate(END_CLEAT_X):
            out.append({"id": f"cleat-{side}-{('rear', 'front')[i]}", "kind": "cleat", "wall": side, "x": x, "y": (0.0, CRATE_H), "z": z})
    for side, x in (("rear", (CX[0] + CLEAT_T, IX[0])), ("front", (IX[1], CX[1] - CLEAT_T))):
        for n, y in enumerate(SLAT_Y):
            out.append({"id": f"slat-{side}-{n + 1}", "kind": "slat", "wall": side, "x": x, "y": y, "z": (-IZ, IZ)})
    for side, z in (("right", (-IZ - SLAT_T, -IZ)), ("left", (IZ, IZ + SLAT_T))):
        for n, y in enumerate(SLAT_Y):
            out.append({"id": f"slat-{side}-{n + 1}", "kind": "slat", "wall": side, "x": EX, "y": y, "z": z})
    return out


CRATE = crate_parts()
WALL_500 = [
    {"id": "wall-right", "x": CX, "z": (-CZ, -CZ + THICK_500)}, {"id": "wall-left", "x": CX, "z": (CZ - THICK_500, CZ)},
    {"id": "wall-rear", "x": (CX[0], CX[0] + THICK_500), "z": (-CZ + THICK_500, CZ - THICK_500)}, {"id": "wall-front", "x": (CX[1] - THICK_500, CX[1]), "z": (-CZ + THICK_500, CZ - THICK_500)},
]
END_HOLES = [[(END_CLEAT_X[0][1], SLAT_Y[n][1]), (END_CLEAT_X[1][0], SLAT_Y[n][1]), (END_CLEAT_X[1][0], SLAT_Y[n + 1][0]), (END_CLEAT_X[0][1], SLAT_Y[n + 1][0])] for n in range(2)]
LONG_BAYS = ((LONG_CLEAT_Z[0][1], LONG_CLEAT_Z[1][0]), (LONG_CLEAT_Z[1][1], LONG_CLEAT_Z[2][0]))
LONG_HOLES = [[(SLAT_Y[n][1], z0), (SLAT_Y[n + 1][0], z0), (SLAT_Y[n + 1][0], z1), (SLAT_Y[n][1], z1)] for n in range(2) for z0, z1 in LONG_BAYS]


def crate_body(scale):
    """📦 Body solids of the crate: cleats and slats at 1:50 and 1:100, four ladder frames 45 mm deep at 1:200, four closed walls 75 mm deep at 1:500."""
    out = []
    if scale in ("50", "100"):
        for p in CRATE:
            out.append(wbox(p["id"], "crate", "crate-timber", 0.7 if p["kind"] == "cleat" else 0.64, p["x"], p["y"], p["z"], (0, 0, 0)))
    elif scale == "200":
        outer = [(CX[0], 0.0), (CX[1], 0.0), (CX[1], CRATE_H), (CX[0], CRATE_H)]
        for side, z in (("right", (-CZ, -IZ)), ("left", (IZ, CZ))):
            out.append(ex(f"wall-{side}", "crate", "crate-timber", 0.66, pts(ccw(outer)), "xy", z[0], z[1], holes=[pts(ccw(h)) for h in END_HOLES]))
        ring = [(0.0, -IZ), (CRATE_H, -IZ), (CRATE_H, IZ), (0.0, IZ)]
        for side, x in (("rear", (CX[0], IX[0])), ("front", (IX[1], CX[1]))):
            out.append(ex(f"wall-{side}", "crate", "crate-timber", 0.66, pts(ccw(ring)), "yz", x[0], x[1], holes=[pts(ccw(h)) for h in LONG_HOLES]))
    else:
        for p in WALL_500:
            out.append(wbox(p["id"], "crate", "crate-timber", 0.66, p["x"], (0.0, CRATE_H), p["z"], (0, 0, 0)))
    return out


LATHS = [{"id": f"lath-{row}-{i + 1}", "x": (ROW_X[row] + u, ROW_X[row] + u + LATH_W), "y": (W, W + LATH_H), "z": ROW_Z} for row in ("a", "b") for i, u in enumerate(LATH_U)]


def row_base(scale, tier):
    """⬇️ The lower edge of a row above its bone origin: at 1:200 and 1:500 the upper rows take the 15 mm lath layer in."""
    return -LATH_H if (tier == "2" and scale in ("200", "500")) else 0.0


def row_body(scale, tier, row, thermal=False):
    """🪨 Body solids of a row: every slate at 1:50 as runs of its outline, one packed block at the coarser scales."""
    bone = row_id(tier, row)
    out = []
    if scale == "50":
        by = {}
        for k in row_slates(tier, row):
            by.setdefault(variant(k), []).append(k)
        for name, ks in by.items():
            for k0, step, n in runs(ks):
                kw = {"repeat": {"count": n, "translation": [0, 0, r(step * P)]}} if n > 1 else {}
                out.append(ex(f"{bone}-k{k0:03d}", bone, "slate-clean", {"plain": 0.3, "tail-chip": 0.34, "shoulder-chip": 0.27}[name], face(scale, k0), "xy", z_of(k0) - T, z_of(k0), sheet=True, **kw))
    else:
        v0 = row_base(scale, tier)
        out.append(box(f"{bone}-pack", bone, "slate-clean", 0.3, [L, W - v0, ROW_LEN], [L / 2, (W + v0) / 2, 0.0]))
    return out


def board_solid(i, scale):
    """🪵 A sarking board 22 x 140 x 1040 mm, its origin on the upper edge of its face towards the slates; at 1:500 widened to 30 mm under its slate cover."""
    top = COVER_Y0 if scale == "500" else 0.0
    return box(f"board-{i}", f"board-{i}", "sarking-timber", 0.52, [BOARD_W, BOARD_T + top, BOARD_LEN], [BOARD_W / 2, (top - BOARD_T) / 2, 0.0])


def cover_solid(i):
    """🪨 The slate covering over one sarking board at 1:500: one weathered strip 60 mm thick and as wide as the patch, 706 mm, so the board ends stay bare on both sides."""
    return box(f"cover-{i}", f"board-{i}", "slate-weathered", 0.34, [BOARD_W, COVER_500, PATCH_WIDTH], [BOARD_W / 2, COVER_Y0 + COVER_500 / 2, 0.0])


def cover_layers(i):
    """🌡️ Thermal solids of the slate cover of one board at 1:500: a lapped bed of 30 mm under a weathered skin of 30 mm."""
    bone = f"board-{i}"
    return [
        box(f"th-cover-{i}-bed", bone, "slate-clean", 0.3, [BOARD_W, BED_500, PATCH_WIDTH], [BOARD_W / 2, COVER_Y0 + BED_500 / 2, 0.0], region="patch-lapped"),
        box(f"th-cover-{i}-skin", bone, "slate-weathered", 0.44, [BOARD_W, SKIN_500, PATCH_WIDTH], [BOARD_W / 2, COVER_Y0 + BED_500 + SKIN_500 / 2, 0.0], region="patch-exposed"),
    ]


def fillet_solid(scale):
    """🪵 The tilting fillet, a lath 12 x 45 x 1040 mm."""
    kw = {"slender": True} if scale == "100" else {}
    return box("fillet", "fillet", "sarking-timber", 0.6, [FILLET_W, FILLET_T, BOARD_LEN], [FILLET_W / 2, FILLET_T / 2, 0.0], **kw)


def patch_solids(p, scale, kind):
    """🪨 A patch slate on its own bone: the slate (body), or its lapped head and its weathered tail (thermal)."""
    bone = p["id"]
    if kind == "body":
        return [ex(f"{bone}-slate", bone, "slate-weathered", 0.36, face(scale, p["k"]), "xy", -T, 0.0, sheet=True)]
    tail = ex(f"th-{bone}-tail", bone, "slate-weathered", 0.44, face(scale, p["k"], "tail"), "xy", -T, 0.0, sheet=True, region="patch-exposed", sectionFaces=["-u"])
    if scale == "200":
        return [ex(f"th-{bone}-head", bone, "slate-clean", 0.3, face(scale, p["k"], "head"), "xy", -T, 0.0, sheet=True, region="patch-lapped", sectionFaces=["+u"]), tail]
    return [
        ex(f"th-{bone}-head", bone, "slate-clean", 0.28, face(scale, p["k"], "top"), "xy", -T, 0.0, sheet=True, region="patch-lapped", sectionFaces=["+u"]),
        ex(f"th-{bone}-middle", bone, "slate-clean", 0.32, face(scale, p["k"], "middle"), "xy", -T, 0.0, sheet=True, region="patch-lapped", sectionFaces=["-u", "+u"]),
        tail,
    ]


def body(scale):
    """🧊 The body list of one scale."""
    out = pallet_body(scale) + crate_body(scale)
    if scale in ("50", "100"):
        for p in LATHS:
            out.append(wbox(p["id"], "laths", "lath-timber", 0.72, p["x"], p["y"], p["z"], (0, 0, 0)))
    for tier, row in ROWS:
        out += row_body(scale, tier, row)
    for i in range(5):
        out.append(board_solid(i, scale))
        if scale == "500":
            out.append(cover_solid(i))
    if scale in ("50", "100"):
        out.append(fillet_solid(scale))
    if scale != "500":
        for p in PATCH_SLATES:
            out += patch_solids(p, scale, "body")
    return out


REGION_OF = {"pallet-timber": "pallet-timber", "crate-timber": "crate-timber", "lath-timber": "crate-timber", "sarking-timber": "sarking", "slate-clean": "stack-slate"}


def thermal(scale, bodies):
    """🌡️ The thermal list of one scale: timber and the packed rows by reference, the patch slates split at the end of their lap."""
    out = []
    for s in bodies:
        if scale == "50" and s["material"] == "slate-clean":
            continue
        if s["material"] in REGION_OF:
            out.append({"id": f"th-{s['id']}", "of": s["id"], "region": REGION_OF[s["material"]]})
    if scale == "50":
        for tier, row in ROWS:
            bone = row_id(tier, row)
            out.append(box(f"th-{bone}", bone, "slate-clean", 0.3, [L, W, ROW_LEN], [L / 2, W / 2, 0.0], region="stack-slate"))
    if scale == "500":
        for i in range(5):
            out += cover_layers(i)
    else:
        for p in PATCH_SLATES:
            out += patch_solids(p, scale, "thermal")
    return out


def structure(scale, bodies):
    """🏗️ The structure list of one scale: the pallet deck on its blocks, one member per row, the sarking boards and the patch slates."""
    out = []
    ids = {s["id"] for s in bodies}
    if scale in ("50", "100"):
        if scale == "50":
            for p in pallet_parts("50"):
                if p["kind"] in ("deck", "cross"):
                    out.append(wbox(f"st-{p['id']}", "pallet", "pallet-timber", 0.5, p["x"], p["y"], p["z"], PALLET_O, member="pallet", part="member"))
        else:
            out.append(wbox("st-deck", "pallet", "pallet-timber", 0.5, (0.0, 0.8), (0.122, DECK), (-0.6, 0.6), PALLET_O, member="pallet", part="member"))
            for k, z in enumerate(Z_ROWS):
                out.append(wbox(f"st-cross-{SIDE[k]}", "pallet", "pallet-timber", 0.45, (0.0, 0.8), (0.1, 0.122), z, PALLET_O, member="pallet", part="member"))
        for i, x in enumerate(X_ROWS):
            for k, z in enumerate(Z_ROWS):
                out.append(wbox(f"st-joint-{X_NAME[i]}-{SIDE[k]}", "pallet", "pallet-timber", 0.4, x, (0.0, 0.1), z, PALLET_O, member="pallet", part="joint"))
    elif scale == "200":
        out.append({"id": "st-upper-plate", "of": "upper-plate", "member": "pallet", "part": "member"})
        for i in range(3):
            for k in range(3):
                out.append({"id": f"st-foot-{X_NAME[i]}-{SIDE[k]}", "of": f"foot-{X_NAME[i]}-{SIDE[k]}", "member": "pallet", "part": "joint"})
    else:
        out.append({"id": "st-pallet-slab", "of": "pallet-slab", "member": "pallet", "part": "member"})
    for tier, row in ROWS:
        bone = row_id(tier, row)
        if scale == "50":
            out.append(box(f"st-{bone}", bone, "slate-clean", 0.3, [L, W, ROW_LEN], [L / 2, W / 2, 0.0], member=bone, part="member"))
        else:
            out.append({"id": f"st-{bone}", "of": f"{bone}-pack", "member": bone, "part": "member"})
    for i in range(5):
        out.append({"id": f"st-board-{i}", "of": f"board-{i}", "member": f"board-{i}", "part": "member"})
    for p in PATCH_SLATES:
        if f"{p['id']}-slate" in ids:
            out.append({"id": f"st-{p['id']}", "of": f"{p['id']}-slate", "member": p["id"], "part": "member"})
        else:
            out.append(ex(f"st-{p['id']}", p["id"], "slate-weathered", 0.36, face(scale, p["k"]), "xy", -T, 0.0, sheet=True, member=p["id"], part="member"))
    return out


def shape(id_, bone, role, z, filled, tone, geometry, **kw):
    """✏️ One 2D shape."""
    s = {"id": id_, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone}
    s.update(geometry)
    s.update(kw)
    return s


def poly(points, closed=True):
    """⬠ A poly geometry."""
    return {"kind": "poly", "points": pts(points), "closed": closed}


def rect(x0, x1, y0, y1):
    """▭ A rectangle as a closed poly."""
    return poly([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])


def circle(cx, cy, rad, n=8):
    """⭕ A small circle as a closed poly."""
    return poly([(cx + rad * math.cos(2 * math.pi * i / n), cy + rad * math.sin(2 * math.pi * i / n)) for i in range(n)])


class Rand:
    """🎰 A tiny deterministic generator so the hand strokes are the same on every run."""

    def __init__(self, seed):
        self.s = seed

    def __call__(self):
        self.s = (self.s * 1103515245 + 12345) % 2147483648
        return self.s / 2147483648


PALLET_REG = {"region": "pallet-timber", "material": "pallet-timber"}
CRATE_REG = {"region": "crate-timber", "material": "crate-timber"}
LATH_REG = {"region": "crate-timber", "material": "lath-timber"}
STACK_REG = {"region": "stack-slate", "material": "slate-clean"}
SARK_REG = {"region": "sarking", "material": "sarking-timber"}
PATCH_PEN = {"50": 0.18, "100": 0.18, "200": 0.2}


def moving_shapes(scale, view):
    """🏠 The parts that go to the roof, in every view as `solid` placements of their bone-local profile swept through their length or thickness: five sarking boards, the tilting fillet and fifteen slates with lapped head and weathered tail. In front the head of a slate that lies under two courses is drawn as two parts, one per covering course, because the paint order of parts turned by less than 30 degrees compares only their nearest points."""
    out = []
    zo = {"elevation": 1.4, "front": 2.6, "plan": 3.6}[view]
    span = {"kind": "extruded", "sweep": "w", "z0": r(-BOARD_LEN / 2), "z1": r(BOARD_LEN / 2)}
    zb = 2.8 if view == "elevation" else zo
    for i in range(5):
        if scale == "500":
            out.append(shape(f"board-{i}", f"board-{i}", "body", zb, True, 0.52, rect(0.0, BOARD_W, -BOARD_T, COVER_Y0), solid=dict(span), penMm=0.18, **SARK_REG))
            out.append(shape(f"cover-{i}", f"board-{i}", "body", zb + 0.2, True, 0.34, rect(0.0, BOARD_W, COVER_Y0, COVER_Y0 + COVER_500), solid={"kind": "extruded", "sweep": "w", "z0": r(-PATCH_WIDTH / 2), "z1": r(PATCH_WIDTH / 2)}, regions=["patch-exposed", "patch-lapped"], material="slate-weathered", penMm=0.18))
        else:
            out.append(shape(f"board-{i}", f"board-{i}", "body", zb + (0.5 if scale == "200" and view == "plan" else 0), True, 0.52, rect(0.0, BOARD_W, -BOARD_T, 0.0), solid=dict(span), **SARK_REG, **({"penMm": 0.2} if scale == "200" else {})))
            if scale == "50" and view == "elevation":
                out.append(shape(f"board-{i}-rings", f"board-{i}", "texture", zb + 0.1, False, 0.3, poly([(0.012, -0.004), (0.05, -0.013), (0.09, -0.009), (0.128, -0.018)], closed=False), region="sarking"))
    if scale in ("50", "100"):
        out.append(shape("fillet", "fillet", "body", zb, True, 0.6, rect(0.0, FILLET_W, 0.0, FILLET_T), solid=dict(span), penMm=0.18, **SARK_REG))
    if scale == "500":
        return out
    for p in PATCH_SLATES:
        bone = p["id"]
        zk = z_of(p["k"])
        sol = {"kind": "extruded", "sweep": "w", "z0": r(zk - T), "z1": r(zk)}
        pen = {"penMm": PATCH_PEN[scale]}
        if scale == "200":
            out.append(shape(f"{bone}-slate", bone, "body", zo + 0.3, True, 0.36, poly(face(scale, p["k"])), solid=dict(sol), regions=["patch-lapped", "patch-exposed"], material="slate-weathered", **pen))
            continue
        for part in ("top", "middle") if view == "front" and p["course"] < 3 else ("head",):
            out.append(shape(f"{bone}-{part}", bone, "body", zo + 0.3, True, 0.3, poly(face(scale, p["k"], part)), solid=dict(sol), region="patch-lapped", material="slate-clean", **pen))
        out.append(shape(f"{bone}-tail", bone, "body", zo + 0.3, True, 0.44, poly(face(scale, p["k"], "tail")), solid=dict(sol), region="patch-exposed", material="slate-weathered", **pen))
        if scale == "50" and view != "elevation":
            for n, (cu, cv, name) in enumerate(CRUST_SPOTS[(2 * p["course"] + p["column"]) % 5]):
                out.append(shape(f"{bone}-lichen-{n}", bone, "texture", zo + 0.5, False, 0.6, poly([(cu + du, cv + dv) for du, dv in CRUSTS[name]]), solid=dict(sol), region="patch-exposed", material="slate-weathered"))
        if scale == "50" and p["course"] == 4:
            for n, hv in enumerate((HOLE_V, W - HOLE_V)):
                out.append(shape(f"{bone}-nail-{n}", bone, "detail", zo + 0.5, False, 0.15, circle(HOLE_U, hv, 0.004), solid=dict(sol), region="patch-lapped"))
    return out


def slate_end_face(scale, tier, row, rnd):
    """🪨 The outermost slate of a row seen broadside through the end wall: dark lapped head, paler weathered tail, its two nail holes, the old lap line and the worn edges."""
    bone = row_id(tier, row)
    v0 = row_base(scale, tier)
    out = [shape(f"{bone}-row", bone, "body", 2, True, 0.3, rect(0.0, L, v0, W), **STACK_REG)]
    if scale == "500":
        return out
    if scale == "200":
        out.append(shape(f"{bone}-tail", bone, "body", 2.2, True, 0.42, rect(SPLIT, L, 0.0, W), **STACK_REG))
        return out
    out.append(shape(f"{bone}-tail", bone, "body", 2.2, True, 0.44, poly(face(scale, 0, "tail")), **STACK_REG, penMm=0.13))
    out.append(shape(f"{bone}-lap-line", bone, "texture", 2.5, False, 0.2, poly([(SPLIT, 0.005), (SPLIT - 0.002, W / 2), (SPLIT, W - 0.005)], closed=False), region="stack-slate"))
    if scale == "50":
        for n, hv in enumerate((HOLE_V, W - HOLE_V)):
            out.append(shape(f"{bone}-nail-hole-{n}", bone, "detail", 2.6, False, 0.1, circle(HOLE_U, hv, 0.004), region="stack-slate"))
            out.append(shape(f"{bone}-spall-{n}", bone, "texture", 2.6, False, 0.2, poly([(HOLE_U - 0.009, hv - 0.003), (HOLE_U - 0.004, hv + 0.008), (HOLE_U + 0.006, hv + 0.007), (HOLE_U + 0.01, hv - 0.002)], closed=False), region="stack-slate"))
        for n in range(6):
            cu = SPLIT + 0.012 + rnd() * (GAUGE - 0.03)
            cv = 0.02 + rnd() * (W - 0.04)
            rad = 0.005 + 0.006 * rnd()
            a0 = rnd() * 6.28
            ring = [(cu + rad * math.cos(a0 + 0.95 * j) * (1 + 0.3 * math.sin(2 * j)), cv + rad * math.sin(a0 + 0.95 * j)) for j in range(6)]
            out.append(shape(f"{bone}-lichen-{n}", bone, "texture", 2.7, False, 0.6, poly(ring, closed=False), region="stack-slate"))
        for n in range(4):
            v = 0.03 + n * 0.045 + 0.01 * rnd()
            out.append(shape(f"{bone}-tail-wear-{n}", bone, "texture", 2.7, False, 0.2, poly([(L - 0.004, v), (L - 0.009 - 0.004 * rnd(), v + 0.008), (L - 0.004, v + 0.016)], closed=False), region="stack-slate"))
        out.append(shape(f"{bone}-cleavage", bone, "texture", 2.5, False, 0.22, poly([(0.02, 0.07), (0.075, 0.082), (0.13, 0.074), (0.185, 0.088)], closed=False), region="stack-slate"))
    return out


def pallet_elevation(scale):
    """🪵 The pallet end seen from the right: every part that reaches the near end."""
    out = []
    for p in pallet_parts(scale):
        if p["z"][0] <= -0.6 + 1e-9:
            out.append(shape(p["id"], "pallet", "body", 1 + (0.1 if p["kind"] == "deck" else 0), True, PALLET_TONE[p["kind"]], rect(p["x"][0], p["x"][1], p["y"][0] - DECK, p["y"][1] - DECK), **PALLET_REG))
    if scale == "50":
        for i, (x0, x1) in enumerate(X_ROWS):
            out.append(shape(f"block-grain-{i}", "pallet", "texture", 1.5, False, 0.3, poly([(x0 + 0.018, 0.055 - DECK), ((x0 + x1) / 2, 0.062 - DECK), (x1 - 0.018, 0.057 - DECK)], closed=False), region="pallet-timber"))
        out.append(shape("deck-fork-scuff", "pallet", "texture", 1.5, False, 0.3, poly([(0.2, 0.104 - DECK), (0.26, 0.108 - DECK), (0.31, 0.104 - DECK)], closed=False), region="pallet-timber"))
    return out


def elevation(scale):
    """👁️ Side elevation of one scale (bone-local metres): the pallet end, the end wall of the crate and behind its slats the broadside of the outermost slate of each row."""
    rnd = Rand({"50": 7, "100": 19, "200": 31, "500": 43}[scale])
    out = pallet_elevation(scale)
    for tier, row in ROWS:
        out += slate_end_face(scale, tier, row, rnd)
    if scale in ("50", "100"):
        for p in LATHS:
            out.append(shape(p["id"], "laths", "body", 2.1, True, 0.72, rect(p["x"][0], p["x"][1], p["y"][0], p["y"][1]), **LATH_REG, penMm=0.13))
        for p in CRATE:
            if p["wall"] == "right":
                out.append(shape(p["id"], "crate", "body", 4 if p["kind"] == "slat" else 5, True, 0.64 if p["kind"] == "slat" else 0.7, rect(p["x"][0], p["x"][1], p["y"][0], p["y"][1]), **CRATE_REG))
            elif p["wall"] in ("rear", "front") and p["z"][0] <= -CZ + 1e-9:
                out.append(shape(p["id"], "crate", "body", 4.5 if p["kind"] == "slat" else 5, True, 0.6 if p["kind"] == "slat" else 0.7, rect(p["x"][0], p["x"][1], p["y"][0], p["y"][1]), **CRATE_REG))
        if scale == "50":
            for n, (y0, y1) in enumerate(SLAT_Y):
                for i, (x0, x1) in enumerate(END_CLEAT_X):
                    for m, dy in enumerate((0.025, 0.07)):
                        out.append(shape(f"nail-right-{n}-{i}-{m}", "crate", "detail", 5.5, False, 0.2, circle((x0 + x1) / 2 + (0.012 if m else -0.012), y0 + dy, 0.003, 6), region="crate-timber"))
                out.append(shape(f"slat-right-grain-{n}", "crate", "texture", 4.2, False, 0.4, poly([(0.17, y0 + 0.03 + 0.02 * rnd()), (0.3, y0 + 0.045), (0.44, y0 + 0.03 + 0.03 * rnd()), (0.63, y0 + 0.05)], closed=False), region="crate-timber"))
            out.append(shape("slat-right-split", "crate", "texture", 4.2, False, 0.3, poly([(0.725, 0.262), (0.64, 0.258), (0.585, 0.266)], closed=False), region="crate-timber"))
    elif scale == "200":
        for i, (x0, x1) in enumerate(((CX[0], END_CLEAT_X[0][1]), (END_CLEAT_X[1][0], CX[1]))):
            out.append(shape(f"wall-right-post-{i}", "crate", "body", 5, True, 0.68, rect(x0, x1, 0.0, CRATE_H), **CRATE_REG))
        for n, (y0, y1) in enumerate(SLAT_Y):
            out.append(shape(f"wall-right-rail-{n + 1}", "crate", "body", 4, True, 0.64, rect(END_CLEAT_X[0][1], END_CLEAT_X[1][0], y0, y1), **CRATE_REG))
    else:
        out.append(shape("wall-right", "crate", "body", 4, True, 0.66, rect(CX[0], CX[1], 0.0, CRATE_H), **CRATE_REG))
    out += moving_shapes(scale, "elevation")
    return out


def front(scale):
    """👁️ Front elevation of one scale (asset rest metres, x lateral): the long wall of the crate, behind its slats the tail ends of the front rows, which hide the boards and the patch slates standing behind and among them, the pallet's long face."""
    out = []
    for p in pallet_parts(scale):
        if p["x"][1] >= 0.8 - 1e-9:
            if p["kind"] == "runner":
                out.append(shape(p["id"], "pallet", "body", 1, True, PALLET_TONE["runner"], poly([(w, v + DECK) for v, w in runner_ring()]), **PALLET_REG))
            else:
                out.append(shape(p["id"], "pallet", "body", 1 + (0.1 if p["kind"] == "deck" else 0), True, PALLET_TONE[p["kind"]], rect(p["z"][0], p["z"][1], p["y"][0], p["y"][1]), **PALLET_REG))
    if scale != "500":
        for tier, row in ROWS:
            bone = row_id(tier, row)
            base = DECK + TIER_V[tier]
            out.append(shape(f"{bone}-pack", bone, "body", 3.2 if row == "b" else 2, True, 0.4 if row == "b" else 0.3, rect(ROW_Z[0], ROW_Z[1], base + row_base(scale, tier), base + W), **STACK_REG))
            step = {"50": 4, "100": 8}.get(scale)
            if step and row == "b":
                for k in range(step, N_ROW, step):
                    zk = z_of(k) - T - (P - T) / 2
                    out.append(shape(f"{bone}-joint-{k:03d}", bone, "texture", 3.3, False, 0.15, poly([(zk, base + 0.004), (zk, base + W - 0.004)], closed=False), region="stack-slate"))
    if scale in ("50", "100"):
        for p in LATHS:
            out.append(shape(p["id"], "laths", "body", 3.1, True, 0.72, rect(p["z"][0], p["z"][1], DECK + p["y"][0], DECK + p["y"][1]), **LATH_REG, penMm=0.13))
        for p in CRATE:
            if p["wall"] == "front":
                out.append(shape(p["id"], "crate", "body", 4 if p["kind"] == "slat" else 5, True, 0.64 if p["kind"] == "slat" else 0.7, rect(p["z"][0], p["z"][1], DECK + p["y"][0], DECK + p["y"][1]), **CRATE_REG))
        if scale == "50":
            for n, (y0, y1) in enumerate(SLAT_Y):
                for k, (z0, z1) in enumerate(LONG_CLEAT_Z):
                    for m, dy in enumerate((0.025, 0.07)):
                        out.append(shape(f"nail-front-{n}-{k}-{m}", "crate", "detail", 5.5, False, 0.2, circle((z0 + z1) / 2 + (0.012 if m else -0.012), DECK + y0 + dy, 0.003, 6), region="crate-timber"))
                out.append(shape(f"slat-front-grain-{n}", "crate", "texture", 4.2, False, 0.4, poly([(-0.46, DECK + y0 + 0.04), (-0.3, DECK + y0 + 0.05), (-0.12, DECK + y0 + 0.035)], closed=False), region="crate-timber"))
                out.append(shape(f"slat-front-grain-b-{n}", "crate", "texture", 4.2, False, 0.4, poly([(0.1, DECK + y0 + 0.055), (0.27, DECK + y0 + 0.04), (0.45, DECK + y0 + 0.052)], closed=False), region="crate-timber"))
    elif scale == "200":
        for k, (z0, z1) in enumerate(LONG_CLEAT_Z):
            out.append(shape(f"wall-front-post-{k}", "crate", "body", 5, True, 0.68, rect(z0, z1, DECK, DECK + CRATE_H), **CRATE_REG))
        for n, (y0, y1) in enumerate(SLAT_Y):
            for b, (z0, z1) in enumerate(LONG_BAYS):
                out.append(shape(f"wall-front-rail-{n + 1}-{b}", "crate", "body", 4, True, 0.64, rect(z0, z1, DECK + y0, DECK + y1), **CRATE_REG))
    else:
        out.append(shape("wall-front", "crate", "body", 4, True, 0.66, rect(-CZ, CZ, DECK, DECK + CRATE_H), **CRATE_REG))
    out += moving_shapes(scale, "front")
    return out


def plan(scale):
    """👁️ Plan of one scale (asset rest metres, y lateral): the open crate from above with the top edges of the upper rows, the spine of sarking boards between them and the pallet margin."""
    out = []
    for p in pallet_parts(scale):
        if p["kind"] in ("bottom", "cross", "deck", "plate", "slab"):
            out.append(shape(p["id"], "pallet", "body", {"bottom": 0.4, "cross": 0.6}.get(p["kind"], 1.0), True, PALLET_TONE[p["kind"]], rect(p["x"][0], p["x"][1], p["z"][0], p["z"][1]), **PALLET_REG))
    for tier, row in ROWS:
        bone = row_id(tier, row)
        x0 = ROW_X[row]
        out.append(shape(f"{bone}-pack", bone, "body", 2 if tier == "1" else 3, True, 0.3 if tier == "1" else 0.36, rect(x0, x0 + L, ROW_Z[0], ROW_Z[1]), **STACK_REG, **({"penMm": 0.18} if scale == "500" else {})))
        step = {"50": 4, "100": 8}.get(scale)
        if step and tier == "2":
            for k in range(step, N_ROW, step):
                zk = z_of(k) - T - (P - T) / 2
                out.append(shape(f"{bone}-joint-{k:03d}", bone, "texture", 3.2, False, 0.15, poly([(x0 + 0.004, zk), (x0 + L - 0.004, zk)], closed=False), region="stack-slate"))
            if scale == "50":
                out.append(shape(f"{bone}-lap-line", bone, "texture", 3.3, False, 0.55, poly([(x0 + SPLIT, ROW_Z[0] + 0.006), (x0 + SPLIT, ROW_Z[1] - 0.006)], closed=False), region="stack-slate"))
    if scale in ("50", "100"):
        for p in LATHS:
            out.append(shape(p["id"], "laths", "body", 2.5, True, 0.72, rect(p["x"][0], p["x"][1], p["z"][0], p["z"][1]), **LATH_REG, penMm=0.13))
        for p in CRATE:
            out.append(shape(p["id"], "crate", "body", 4 if p["kind"] == "slat" else 5, True, 0.64 if p["kind"] == "slat" else 0.7, rect(p["x"][0], p["x"][1], p["z"][0], p["z"][1]), **CRATE_REG))
    elif scale == "200":
        for side, z in (("right", (-CZ, -IZ)), ("left", (IZ, CZ))):
            out.append(shape(f"wall-{side}", "crate", "body", 4, True, 0.66, rect(CX[0], CX[1], z[0], z[1]), **CRATE_REG))
        for side, x in (("rear", (CX[0], IX[0])), ("front", (IX[1], CX[1]))):
            out.append(shape(f"wall-{side}", "crate", "body", 4, True, 0.66, rect(x[0], x[1], -IZ, IZ), **CRATE_REG))
    else:
        for p in WALL_500:
            out.append(shape(p["id"], "crate", "body", 4, True, 0.66, rect(p["x"][0], p["x"][1], p["z"][0], p["z"][1]), **CRATE_REG))
    out += moving_shapes(scale, "plan")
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
        "silhouette": t(
            "Side elevation of the crate on its EUR pallet (800 mm side, 16 x 11.8 mm on paper): the pallet end part by part, the end wall of the crate with its three slats on two cleats between the corner cleats of the long walls, and through the two gaps the broadside of the outermost slate of each row, 300 x 200 mm, standing on its long edge in two tiers. Front view: the 1.14 m long wall with three slats on three cleats and behind it the tail ends of the front rows. Plan: the open crate from above, the top edges of the two upper rows, between them the spine of sarking boards standing on edge with the tilting fillet, and the 30 mm pallet margin.",
            "Seitenansicht der Kiste auf ihrer EUR-Palette (Seite 800 mm, 16 x 11,8 mm auf Papier): das Palettenende Teil für Teil, die Stirnwand der Kiste mit drei Latten auf zwei Leisten zwischen den Eckleisten der Längswände, und durch die zwei Spalte die Breitseite des äußersten Schiefers jeder Reihe, 300 x 200 mm, hochkant auf der Langkante in zwei Lagen. Vorderansicht: die 1,14 m lange Wand mit drei Latten auf drei Leisten und dahinter die Fußenden der vorderen Reihen. Draufsicht: die offene Kiste von oben, die Oberkanten der zwei oberen Reihen, dazwischen der Rücken aus hochkant stehenden Schalbrettern mit der Aufschieblingslatte und der Palettenrand von 30 mm."),
        "retained": t(
            "The nail hole of each outermost slate that shows through the lower gap with its spalled rim, the old lap line 200 mm from the head that divides the dark lapped head from the paler weathered tail with its lichen crusts, the worn tail edge, a cleavage line, the nails of the slats in the cleats, a split slat end and, on the reinstalled patch, the nail holes of the uncovered top course.",
            "Das Nagelloch jedes äußersten Schiefers, das durch den unteren Spalt sichtbar ist, mit seinem ausgebrochenen Rand, die alte Überdeckungslinie 200 mm vom Kopf, die den dunklen überdeckten Kopf vom helleren bewitterten Fuß mit seinen Flechtenkrusten trennt, die abgewitterte Fußkante, eine Spaltlinie, die Nägel der Latten in den Leisten, ein gerissenes Lattenende und auf der wieder gedeckten Fläche die Nagellöcher der unbedeckten obersten Reihe."),
        "merged": t(
            "A slate is 5 mm thick (0.1 mm on paper) and stands 0.5 mm from its neighbour: in front view and plan a row is one filled block and every fourth joint is a texture stroke (22 mm, 0.44 mm on paper).",
            "Ein Schiefer ist 5 mm dick (0,1 mm auf Papier) und steht 0,5 mm vor seinem Nachbarn: in Vorderansicht und Draufsicht ist eine Reihe ein gefüllter Block, und jede vierte Fuge ist ein Texturstrich (22 mm, 0,44 mm auf Papier)."),
        "omitted": t("The dressed bevel of the slate edges, the second nail hole of each outermost slate where a slat covers it, the chips of the inner slates and the far walls of the crate.", "Die behauene Fase der Schieferkanten, das zweite Nagelloch jedes äußersten Schiefers, wo eine Latte es verdeckt, die Abplatzungen der inneren Schiefer und die abgewandten Wände der Kiste."),
        "thinElements": t("The patch slates seen on edge are filled strips of 0.1 mm with a 0.18 mm pen, so they print as one line of 0.28 mm; the tilting fillet likewise; lichen, lap line and joints are 0.1 mm texture strokes.", "Die Schiefer der Deckfläche sind von der Kante gesehen gefüllte Streifen von 0,1 mm mit einer Feder von 0,18 mm und drucken als eine Linie von 0,28 mm; die Aufschieblingslatte ebenso; Flechten, Überdeckungslinie und Fugen sind Texturstriche von 0,1 mm."),
        "hatching": t("No hatch: the views are not cuts; tone and strokes stand for slate and timber.", "Keine Schraffur: die Ansichten sind keine Schnitte; Ton und Striche stehen für Schiefer und Holz."),
        "styles": t("Outline 0.35 mm, details 0.18 mm, texture 0.1 mm; the lapped slate is the darkest tone, the weathered tail a paler grey, the crate the palest.", "Kontur 0,35 mm, Details 0,18 mm, Textur 0,1 mm; der überdeckte Schiefer ist der dunkelste Ton, der bewitterte Fuß ein helleres Grau, die Kiste am hellsten."),
        "overlays": t("Every row, lath, board, patch slate, crate part and pallet part is its own cell.", "Jede Reihe, Latte, jedes Brett, jeder Schiefer der Deckfläche, jedes Kisten- und Palettenteil ist eine eigene Zelle."),
    },
    "100": {
        "silhouette": t("The crate on its pallet (8 x 5.9 mm in the side elevation, 12 x 5.9 mm in the front view): the slats and cleats of the near wall, behind them the rows as blocks with the paler weathered tail band on the outermost slate, the pallet as three runners under a plate.", "Die Kiste auf ihrer Palette (8 x 5,9 mm in der Seitenansicht, 12 x 5,9 mm in der Vorderansicht): Latten und Leisten der nahen Wand, dahinter die Reihen als Blöcke mit dem helleren bewitterten Fußband auf dem äußersten Schiefer, die Palette als drei Kufen unter einer Platte."),
        "retained": t("Slats, cleats, tier laths, the spine of five sarking boards, the tilting fillet and the fifteen patch slates with head and tail at their true places; the old lap line.", "Latten, Leisten, Lagenlatten, der Rücken aus fünf Schalbrettern, die Aufschieblingslatte und die fünfzehn Schiefer der Deckfläche mit Kopf und Fuß an ihrer wahren Stelle; die alte Überdeckungslinie."),
        "merged": t("Deck and cross boards are one plate, bottom board and blocks one runner; a row is one block with every eighth joint as a texture stroke (44 mm, 0.44 mm on paper).", "Deck- und Querbretter sind eine Platte, Bodenbrett und Klötze eine Kufe; eine Reihe ist ein Block mit jeder achten Fuge als Texturstrich (44 mm, 0,44 mm auf Papier)."),
        "omitted": t("Nail holes, chips, lichen, slat nails and wood grain.", "Nagellöcher, Abplatzungen, Flechten, Lattennägel und Holzmaserung."),
        "thinElements": t("Patch slates and the fillet seen on edge are filled strips with a 0.18 mm pen (0.23 mm printed).", "Schiefer der Deckfläche und die Aufschieblingslatte sind von der Kante gesehen gefüllte Streifen mit einer Feder von 0,18 mm (0,23 mm gedruckt)."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.25 mm, details 0.13 mm, texture 0.1 mm.", "Kontur 0,25 mm, Details 0,13 mm, Textur 0,1 mm."),
        "overlays": t("Rows, laths, boards, patch slates, crate parts and pallet parts are their own cells.", "Reihen, Latten, Bretter, Schiefer der Deckfläche, Kisten- und Palettenteile sind eigene Zellen."),
    },
    "200": {
        "silhouette": t("The crate on its pallet (4 x 2.9 mm, 6 x 2.9 mm): each wall is one ladder frame of posts and three rails, the rows are blocks behind it, the pallet a plate on feet.", "Die Kiste auf ihrer Palette (4 x 2,9 mm, 6 x 2,9 mm): jede Wand ist ein Leiterrahmen aus Pfosten und drei Riegeln, die Reihen sind Blöcke dahinter, die Palette eine Platte auf Füßen."),
        "retained": t("The three rails and both gaps of every wall, the two tiers, the weathered tail band, the five sarking boards and the fifteen patch slates.", "Die drei Riegel und beide Spalte jeder Wand, die zwei Lagen, das bewitterte Fußband, die fünf Schalbretter und die fünfzehn Schiefer der Deckfläche."),
        "merged": t("Cleat and slat are one wall 45 mm deep; the 15 mm lath layer belongs to the upper rows; the pallet boards are one plate.", "Leiste und Latte sind eine Wand von 45 mm Tiefe; die 15 mm Lattenlage gehört zu den oberen Reihen; die Palettenbretter sind eine Platte."),
        "omitted": t("Joints, lap line, tier laths, the tilting fillet and every trace below 30 mm.", "Fugen, Überdeckungslinie, Lagenlatten, die Aufschieblingslatte und jede Spur unter 30 mm."),
        "thinElements": t("The sarking boards (22 mm) are drawn at their true thickness with a 0.2 mm pen, the patch slates as filled strips with a 0.2 mm pen.", "Die Schalbretter (22 mm) sind in wahrer Dicke mit einer Feder von 0,2 mm gezeichnet, die Schiefer der Deckfläche als gefüllte Streifen mit einer Feder von 0,2 mm."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.18 mm; three tones: slate dark, weathered tail grey, timber pale.", "Kontur 0,18 mm; drei Töne: Schiefer dunkel, bewitterter Fuß grau, Holz hell."),
        "overlays": t("Rows, boards, patch slates, walls and pallet parts are their own cells.", "Reihen, Bretter, Schiefer der Deckfläche, Wände und Palettenteile sind eigene Zellen."),
    },
    "500": {
        "silhouette": t("The crate on its pallet is 1.6 x 1.2 mm in the side elevation and 2.4 x 1.2 mm in the front view: a pale crate block on the pallet slab, 30 mm narrower all round; in plan the four walls around the dark slate rows.", "Die Kiste auf ihrer Palette ist 1,6 x 1,2 mm in der Seitenansicht und 2,4 x 1,2 mm in der Vorderansicht: ein heller Kistenblock auf der Palettenplatte, ringsum 30 mm schmaler; in der Draufsicht die vier Wände um die dunklen Schieferreihen."),
        "retained": t("The step between pallet and crate, the open top with the slate rows, and the five sarking boards with the slate covering on them, which reads as one dark field between bare board ends when it is reinstalled.", "Der Absatz zwischen Palette und Kiste, die offene Oberseite mit den Schieferreihen und die fünf Schalbretter mit der Schieferdeckung darauf, die wieder gedeckt als eine dunkle Fläche zwischen blanken Brettenden erscheint."),
        "merged": t("Widened for print: the walls are closed and 75 mm deep instead of 45 mm of slats on cleats (the gaps of 98 and 62 mm would print at 0.1 and 0.06 mm at 1:1000); each sarking board is 30 mm thick instead of 22 mm and carries its share of the patch as one slate strip 60 mm thick instead of about 15 mm, 706 mm wide like the patch.", "Für den Druck verbreitert: die Wände sind geschlossen und 75 mm tief statt 45 mm aus Latten auf Leisten (die Spalte von 98 und 62 mm würden bei 1:1000 mit 0,1 und 0,06 mm drucken); jedes Schalbrett ist 30 mm statt 22 mm dick und trägt seinen Teil der Deckfläche als einen Schieferstreifen von 60 mm statt etwa 15 mm Dicke, 706 mm breit wie die Deckfläche."),
        "omitted": t("Slat gaps, pallet openings, tier laths, the fillet and the joints and steps between the single patch slates.", "Lattenspalte, Palettenöffnungen, Lagenlatten, die Aufschieblingslatte sowie die Fugen und Stufen zwischen den einzelnen Schiefern der Deckfläche."),
        "thinElements": t("The board under the slate covering is 30 mm (0.06 mm) thick and prints as a line of its 0.18 mm pen, the slate strip on it 60 mm; every other filled shape is at least 75 mm (0.15 mm) wide. The rows in plan carry a 0.18 mm pen too, everything else 0.13 mm.", "Das Brett unter der Schieferdeckung ist 30 mm (0,06 mm) dick und druckt als Linie seiner Feder von 0,18 mm, der Schieferstreifen darauf 60 mm; jede andere gefüllte Form ist mindestens 75 mm (0,15 mm) breit. Auch die Reihen in der Draufsicht tragen eine Feder von 0,18 mm, alles andere 0,13 mm."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.13 mm; slate dark, timber pale.", "Kontur 0,13 mm; Schiefer dunkel, Holz hell."),
        "overlays": t("Pallet, walls, rows, sarking boards and slate strips are their own cells.", "Palette, Wände, Reihen, Schalbretter und Schieferstreifen sind eigene Zellen."),
    },
}

VOL_DECISIONS = {
    "50": [
        t("Body: every slate of the 760 as a true plate 300 x 200 x 5 mm (declared sheet) standing 0.5 mm from its neighbour; three hand-drawn outlines alternate along a row (whole, upper tail corner lost, both lower corners chipped), equal outlines are repeats. The crate part by part: ten cleats 25 x 70 mm outside, twelve slats 20 x 95 mm inside them. The EUR pallet part by part. Four tier laths, five sarking boards on edge between the rows, the tilting fillet on top of them, and the fifteen patch slates on their own bones in their places in the rows.",
          "Körper: jeder der 760 Schiefer als wahre Platte 300 x 200 x 5 mm (als Blech deklariert), 0,5 mm vor seinem Nachbarn; drei handgezeichnete Umrisse wechseln entlang einer Reihe (ganz, obere Fußecke verloren, beide unteren Ecken abgeplatzt), gleiche Umrisse sind Wiederholungen. Die Kiste Teil für Teil: zehn Leisten 25 x 70 mm außen, zwölf Latten 20 x 95 mm innen davor. Die EUR-Palette Teil für Teil. Vier Lagenlatten, fünf Schalbretter hochkant zwischen den Reihen, die Aufschieblingslatte darauf und die fünfzehn Schiefer der Deckfläche auf eigenen Knochen an ihren Plätzen in den Reihen."),
        t("Thermal: timber by reference; the 0.5 mm joints of a row are closed to the air, so a row exchanges heat through its envelope and is one block 300 x 200 x 1045 mm in this list. Each patch slate is split into three: the head 100 mm that two courses cover, the middle 100 mm that one course covers and the weathered tail 100 mm; the split faces are section faces. Structure: deck and cross boards as members on nine block joints, one member per row, the sarking boards and the patch slates as members.",
          "Thermisch: Holz als Verweis; die Fugen von 0,5 mm einer Reihe sind für die Luft geschlossen, eine Reihe tauscht Wärme über ihre Hülle und ist in dieser Liste ein Block 300 x 200 x 1045 mm. Jeder Schiefer der Deckfläche ist dreigeteilt: der Kopf von 100 mm, den zwei Gebinde überdecken, die Mitte von 100 mm, die ein Gebinde überdeckt, und der bewitterte Fuß von 100 mm; die Teilflächen sind Schnittflächen. Tragwerk: Deck- und Querbretter als Glieder auf neun Klotzgelenken, ein Glied je Reihe, die Schalbretter und die Schiefer der Deckfläche als Glieder."),
    ],
    "100": [
        t("Body: a row of 190 slates is one packed block 300 x 200 x 1045 mm, because slates of 5 mm and joints of 0.5 mm are below the 15 mm feature; the patch slates keep their own plates (declared sheets, plain rectangles: the chips are below the feature); the runners of the pallet are one extrusion of bottom board and blocks under one plate; the 12 mm fillet is a slender lath.",
          "Körper: eine Reihe aus 190 Schiefern ist ein gepackter Block 300 x 200 x 1045 mm, weil Schiefer von 5 mm und Fugen von 0,5 mm unter der Einzelheit von 15 mm liegen; die Schiefer der Deckfläche behalten eigene Platten (als Blech deklariert, glatte Rechtecke: die Abplatzungen liegen unter der Einzelheit); die Kufen der Palette sind je eine Extrusion aus Bodenbrett und Klötzen unter einer Platte; die Aufschieblingslatte von 12 mm ist eine schlanke Latte."),
        t("Thermal: blocks, timber and boards by reference, patch slates split in three as at 1:50, with plain outlines. Structure: one deck member with three cross boards on nine joints, the row blocks, boards and patch slates.",
          "Thermisch: Blöcke, Holz und Bretter als Verweis, die Schiefer der Deckfläche dreigeteilt wie bei 1:50, mit glatten Umrissen. Tragwerk: ein Deckglied mit drei Querbrettern auf neun Gelenken, die Reihenblöcke, Bretter und Schiefer der Deckfläche."),
    ],
    "200": [
        t("Body: each crate wall is one ladder frame 45 mm deep (cleat and slat merged) with its true gaps as holes; the pallet is a plate on nine feet; the upper row blocks take the 15 mm lath layer in, the laths and the fillet are left out; sarking boards at their true 22 mm as drawn; patch slates as declared sheets.",
          "Körper: jede Kistenwand ist ein Leiterrahmen von 45 mm Tiefe (Leiste und Latte verschmolzen) mit ihren wahren Spalten als Öffnungen; die Palette ist eine Platte auf neun Füßen; die oberen Reihenblöcke nehmen die Lattenlage von 15 mm auf, Latten und Aufschieblingslatte entfallen; Schalbretter mit ihren wahren 22 mm wie gezeichnet; die Schiefer der Deckfläche als deklarierte Bleche."),
        t("Thermal and structure by reference to these masses; the patch slates are split in two, the lapped 200 mm and the weathered tail.", "Thermisch und Tragwerk als Verweis auf diese Massen; die Schiefer der Deckfläche sind zweigeteilt, die überdeckten 200 mm und der bewitterte Fuß."),
    ],
    "500": [
        t("Body, widened for print: the pallet is one slab, the crate four closed walls 75 mm deep (true: 45 mm of slats on cleats with gaps), the rows four blocks; each sarking board is 30 mm thick (true: 22 mm) and carries a slate strip 60 mm thick and 706 mm wide that stands for the layers of slate nailed on it (true: about 15 mm); reinstalled, the five strips close to one slate covering on the sarking, with bare board ends on both sides. The fifteen slates are merged into these strips. Stored, the strips stand inside the dark row blocks.",
          "Körper, für den Druck verbreitert: die Palette ist eine Platte, die Kiste vier geschlossene Wände von 75 mm Tiefe (wahr: 45 mm aus Latten auf Leisten mit Spalten), die Reihen vier Blöcke; jedes Schalbrett ist 30 mm dick (wahr: 22 mm) und trägt einen Schieferstreifen von 60 mm Dicke und 706 mm Breite, der für die darauf genagelten Schieferlagen steht (wahr: etwa 15 mm); wieder gedeckt schließen sich die fünf Streifen zu einer Schieferdeckung auf der Schalung, mit blanken Brettenden auf beiden Seiten. Die fünfzehn Schiefer sind in diesen Streifen verschmolzen. Gelagert stehen die Streifen in den dunklen Reihenblöcken."),
        t("Thermal: the patch is no longer slate by slate but one covering in two layers, on every board a lapped bed of 30 mm under a weathered skin of 30 mm; walls, slab, rows and boards by reference. Structure: the patch slates as true 5 mm plates, members of this list only; everything else by reference.", "Thermisch: die Deckfläche ist nicht mehr Schiefer für Schiefer, sondern eine Deckung aus zwei Schichten, auf jedem Brett ein überdecktes Bett von 30 mm unter einer bewitterten Haut von 30 mm; Wände, Platte, Reihen und Bretter als Verweis. Tragwerk: die Schiefer der Deckfläche als wahre Platten von 5 mm, Glieder nur dieser Liste; alles andere als Verweis."),
    ],
}


def representation(scale):
    """🖼️ The authored representation of one preset scale."""
    lo, hi = RANGES[scale]
    return {"status": "authored", "denominator": int(scale), "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": [], "geometry": {"elevation": elevation(scale), "front": front(scale), "plan": plan(scale)}, "decisions": REP_DECISIONS[scale]}


def slate_mass(k):
    """⚖️ Mass of slate k from its outline."""
    return abs(area(FACES[variant(k)])) * T * RHO_SLATE


def vol(parts):
    """🧮 Volume of boxes given by x, y, z ranges."""
    return sum((p["x"][1] - p["x"][0]) * (p["y"][1] - p["y"][0]) * (p["z"][1] - p["z"][0]) for p in parts)


M_SLATE = L * W * T * RHO_SLATE
M_PALLET = vol(pallet_parts("50")) * RHO_PALLET
M_CRATE = vol(CRATE) * RHO_CRATE
M_LATHS = vol(LATHS) * RHO_LATH
M_BOARD = BOARD_W * BOARD_T * BOARD_LEN * RHO_SARKING
M_FILLET = FILLET_W * FILLET_T * BOARD_LEN * RHO_SARKING
M_ROW = {(tier, row): sum(slate_mass(k) for k in row_slates(tier, row)) for tier, row in ROWS}
M_PATCH = sum(slate_mass(p["k"]) for p in PATCH_SLATES)
M_TOTAL = M_PALLET + M_CRATE + M_LATHS + 5 * M_BOARD + M_FILLET + sum(M_ROW.values()) + M_PATCH
N_STACK = sum(len(row_slates(tier, row)) for tier, row in ROWS)


def roof(s, n):
    """🏠 World (x, y) of a point given along the sarking (s downslope from the upper edge of the top board) and normal to it (n outward)."""
    a = math.radians(ALPHA)
    return (ROOF_X0 + s * math.cos(a) + n * math.sin(a), ROOF_Y0 - s * math.sin(a) + n * math.cos(a))


def board_rest(i):
    """📍 World rest origin of a sarking board standing on edge in the spine."""
    x, j = BOARD_REST[i]
    return (x, DECK + j * BOARD_W)


def slate_rest(p):
    """📍 World rest origin of a patch slate: head, lower edge, back face."""
    return (ROW_X[p["row"]], DECK + TIER_V[p["tier"]], z_of(p["k"]))


def prismatic(dx, dy):
    """🛤️ A prismatic joint along the travel (dx, dy)."""
    return {"type": "prismatic", "axisDeg": round(math.degrees(math.atan2(dy, dx)), 6), "minM": 0, "maxM": round(math.hypot(dx, dy) + 0.001, 6)}


def travel(dx, dy):
    """🛤️ The travel (dx, dy) laid exactly on the declared axis of its prismatic joint."""
    a = math.radians(prismatic(dx, dy)["axisDeg"])
    d = math.hypot(dx, dy)
    return {"dx": d * math.cos(a), "dy": d * math.sin(a)}


def reinstall_bones():
    """🧩 The offsets that take the boards to the rafters, the fillet to the eaves board and the fifteen slates into their courses."""
    out = {}
    for i in range(5):
        x, y = roof(i * BOARD_PITCH, 0.0)
        rx, ry = board_rest(i)
        out[f"board-{i}-carrier"] = travel(r(x - rx), r(y - ry))
        out[f"board-{i}"] = {"angleDeg": -90 - ALPHA}
    out["fillet"] = travel(r(FILLET_S - 4 * BOARD_PITCH - BOARD_W), r(FILLET_T))
    for p in PATCH_SLATES:
        u, v = slate_local(p)
        out[f"{p['id']}-carrier"] = travel(r(HEAD0 - GAUGE * p["course"] - p["board"] * BOARD_PITCH - u), r(-v))
        out[p["id"]] = {"angleDeg": round(90 + DELTA, 6), "twistDeg": -90}
    return out


def slate_local(p):
    """📍 Rest origin of a patch slate in the rest frame of its board (u up, v towards the rear)."""
    sx, sy, _ = slate_rest(p)
    bx, by = board_rest(p["board"])
    return (sy - by, -(sx - bx))


REINSTALL = reinstall_bones()


def section(a, i, e, material, en, de):
    """📏 A member section."""
    return {"areaM2": r(a), "secondMomentM4": float(f"{i:.6e}"), "extremeFibreM": r(e), "material": material, "title": t(en, de)}


def rig():
    """🦴 Yard datum, the pallet on its lifting joint, crate, laths and four rows fixed on it, five sarking boards on carriers that take them to the rafters, the fillet on the eaves board, fifteen patch slates on carriers under the board they are nailed to, and the carrier of the maintenance load."""
    deck_w = sum(x1 - x0 for x0, x1 in DECK_X)
    bones = [
        {"id": "yard", "parent": None, "title": t("Yard datum (ground of the component exchange)", "Hofbezug (Boden der Bauteilbörse)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
        {"id": "pallet", "parent": "yard", "title": t("EUR pallet (lifted by the fork tines)", "EUR-Palette (von den Gabelzinken gehoben)"), "x": 0, "y": DECK, "angleDeg": 0, "lengthM": 0.8, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.6},
         "mass": {"kg": r(M_PALLET), "comX": 0.4, "comY": -0.07, "distribution": "uniform", "source": "authored-estimate", "reference": "en-13698-1"},
         "section": section(deck_w * 0.022, deck_w * 0.022 ** 3 / 12, 0.011, "pallet-timber", "Five deck boards 22 mm across the cross boards", "Fünf Deckbretter 22 mm über den Querbrettern")},
        {"id": "crate", "parent": "pallet", "title": t("Slatted crate (cleats outside, slats inside)", "Lattenkiste (Leisten außen, Latten innen)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"},
         "mass": {"kg": r(M_CRATE), "comX": 0.4, "comY": r(CRATE_H / 2), "distribution": "point", "source": "authored-estimate", "reference": "en-338"}},
        {"id": "laths", "parent": "pallet", "title": t("Tier laths between the lower and the upper rows", "Lagenlatten zwischen den unteren und den oberen Reihen"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"},
         "mass": {"kg": r(M_LATHS), "comX": 0.4, "comY": r(W + LATH_H / 2), "distribution": "point", "source": "authored-estimate", "reference": "en-338"}},
    ]
    for tier, row in ROWS:
        n = len(row_slates(tier, row))
        bones.append({"id": row_id(tier, row), "parent": "pallet", "title": t(f"{'Lower' if tier == '1' else 'Upper'} row {'rear' if row == 'a' else 'front'} ({n} slates on edge)", f"{'Untere' if tier == '1' else 'Obere'} Reihe {'hinten' if row == 'a' else 'vorn'} ({n} Schiefer hochkant)"), "x": r(ROW_X[row]), "y": r(TIER_V[tier]), "angleDeg": 0, "lengthM": L, "joint": {"type": "fixed"},
                      "mass": {"kg": r(M_ROW[(tier, row)]), "comX": L / 2, "comY": W / 2, "distribution": "uniform", "source": "literature", "reference": "en-iso-10456"},
                      "section": section(W * ROW_LEN, ROW_LEN * W ** 3 / 12, W / 2, "slate-clean", "Packed row 1045 x 200 mm (slates on edge)", "Gepackte Reihe 1045 x 200 mm (Schiefer hochkant)")})
    for i in range(5):
        rx, ry = board_rest(i)
        off = REINSTALL[f"board-{i}-carrier"]
        bones.append({"id": f"board-{i}-carrier", "parent": "pallet", "title": t(f"Carrier of sarking board {i + 1} to the rafters", f"Träger des Schalbretts {i + 1} zu den Sparren"), "x": r(rx), "y": r(ry - DECK), "angleDeg": 0, "lengthM": 0, "joint": prismatic(off["dx"], off["dy"])})
        bones.append({"id": f"board-{i}", "parent": f"board-{i}-carrier", "title": t(f"Sarking board {i + 1}, 22 x 140 mm (on edge in the crate, on the rafters when reinstalled)", f"Schalbrett {i + 1}, 22 x 140 mm (hochkant in der Kiste, wieder verlegt auf den Sparren)"), "x": 0, "y": 0, "angleDeg": 90, "lengthM": BOARD_W, "joint": {"type": "revolute", "minDeg": -125, "maxDeg": 5},
                      "mass": {"kg": r(M_BOARD), "comX": BOARD_W / 2, "comY": -BOARD_T / 2, "distribution": "point", "source": "literature", "reference": "en-338"},
                      "section": section(BOARD_W * BOARD_T, BOARD_W * BOARD_T ** 3 / 12, BOARD_T / 2, "sarking-timber", "Sarking board 140 x 22 mm, flat, C16", "Schalbrett 140 x 22 mm, flach, C16")})
    off = REINSTALL["fillet"]
    bones.append({"id": "fillet", "parent": "board-4", "title": t("Tilting fillet, lath 12 x 45 mm (on the boards in the crate, at the eaves when reinstalled)", "Aufschiebling, Latte 12 x 45 mm (in der Kiste auf den Brettern, wieder verlegt an der Traufe)"), "x": BOARD_W, "y": -FILLET_T, "angleDeg": 0, "lengthM": 0, "joint": prismatic(off["dx"], off["dy"]),
                  "mass": {"kg": r(M_FILLET), "comX": FILLET_W / 2, "comY": FILLET_T / 2, "distribution": "point", "source": "authored-estimate", "reference": "en-338"}})
    for p in PATCH_SLATES:
        u, v = slate_local(p)
        off = REINSTALL[f"{p['id']}-carrier"]
        bones.append({"id": f"{p['id']}-carrier", "parent": f"board-{p['board']}", "title": t(f"Carrier of patch slate {p['column'] + 1} of course {p['course'] + 1}", f"Träger des Schiefers {p['column'] + 1} der Gebindereihe {p['course'] + 1}"), "x": r(u), "y": r(v), "z": r(z_of(p["k"])), "angleDeg": 0, "lengthM": 0, "joint": prismatic(off["dx"], off["dy"])})
        bones.append({"id": p["id"], "parent": f"{p['id']}-carrier", "title": t(f"Patch slate {p['column'] + 1} of course {p['course'] + 1} (slate {p['k'] + 1} of its row in the crate)", f"Schiefer {p['column'] + 1} der Gebindereihe {p['course'] + 1} (Schiefer {p['k'] + 1} seiner Reihe in der Kiste)"), "x": 0, "y": 0, "angleDeg": -90, "lengthM": L, "joint": {"type": "revolute", "minDeg": -5, "maxDeg": 100, "twistMinDeg": -90, "twistMaxDeg": 0},
                      "mass": {"kg": r(slate_mass(p["k"])), "comX": L / 2, "comY": W / 2, "distribution": "uniform", "source": "literature", "reference": "en-iso-10456"},
                      "section": section(W * T, W * T ** 3 / 12, T / 2, "slate-weathered", "Roof slate 200 x 5 mm", "Dachschiefer 200 x 5 mm")})
    bones.append({"id": "load-carrier", "parent": "board-0", "title": t("Load carrier (massless, moves the maintenance load down the patch)", "Lastträger (masselos, bewegt die Wartungslast die Deckfläche hinab)"), "x": 0.02, "y": 0.03, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 0.7}})
    return {"kind": "mechanical", "root": "yard", "bones": bones}


FEET = [f"foot-{X_NAME[i]}-{SIDE[k]}" for i in range(3) for k in range(3)]
FORKS = [f"fork-{side}-{SIDE[k]}" for side in ("rear", "front") for k in range(3)]
PINS = [f"rafter-board-{i}-{side}" for i in range(5) for side in ("right", "left")]


def anchors():
    """🪝 Pallet feet, fork tine contacts, rafter pins of the boards, the covering points for snow and wind and the maintenance load point."""
    out = []
    for i, (x0, x1) in enumerate(X_ROWS):
        for k, (z0, z1) in enumerate(Z_ROWS):
            out.append({"id": f"foot-{X_NAME[i]}-{SIDE[k]}", "bone": "pallet", "x": r((x0 + x1) / 2), "y": -DECK, "z": r((z0 + z1) / 2), "kind": "contact", "title": t(f"Pallet foot {X_NAME[i]} {SIDE[k]} on the yard", f"Palettenfuß {X_DE[i]} {SIDE_DE[k]} auf dem Hof"), "support": "contact", "normalDeg": 90, "footprintLengthM": r(x1 - x0), "footprintWidthM": r(z1 - z0), "frictionCoefficient": 0.5})
    for name, de, x in (("rear", "hinten", 0.21375), ("front", "vorn", 0.58625)):
        for k, (z0, z1) in enumerate(Z_ROWS):
            out.append({"id": f"fork-{name}-{SIDE[k]}", "bone": "pallet", "x": x, "y": r(0.1 - DECK), "z": r((z0 + z1) / 2), "kind": "contact", "title": t(f"Fork tine {name} under the {SIDE[k]} cross board", f"Gabelzinke {de} unter dem Querbrett {SIDE_DE[k]}"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.1, "footprintWidthM": 0.145, "frictionCoefficient": 0.3})
    for i in range(5):
        for side, de, z in (("right", "rechts", RAFTER_Z[0]), ("left", "links", RAFTER_Z[1])):
            out.append({"id": f"rafter-board-{i}-{side}", "bone": f"board-{i}", "x": BOARD_W / 2, "y": -BOARD_T, "z": z, "kind": "support", "title": t(f"Rafter {side} under sarking board {i + 1}", f"Sparren {de} unter Schalbrett {i + 1}"), "support": "pin", "footprintLengthM": 0.08, "footprintWidthM": BOARD_W})
    for i in range(5):
        out.append({"id": f"cover-{i}", "bone": f"board-{i}", "x": BOARD_W / 2, "y": 0.02, "z": 0.0, "kind": "load", "title": t(f"Covering over sarking board {i + 1}", f"Deckung über Schalbrett {i + 1}")})
    out.append({"id": "load-point", "bone": "load-carrier", "x": 0, "y": 0, "kind": "load", "title": t("Maintenance load", "Wartungslast")})
    return out


REGIONS = ("stack-slate", "patch-exposed", "patch-lapped", "pallet-timber", "crate-timber", "sarking")


def rb(exposed, sun, contact=None):
    """🌤️ One region binding."""
    out = {"exposedFraction": exposed, "sunlitFraction": sun}
    if contact:
        out["contact"] = {"fraction": contact[0], "tempC": contact[1]}
    return out


def binding(*values):
    """🌤️ The thermal binding of the six regions in the order of `REGIONS`."""
    return {"regions": dict(zip(REGIONS, values)), "emitters": {}}


YARD = binding(rb(0.7, 0.15, (0.2, 18)), rb(0.05, 0.02, (0.9, 19)), rb(0.05, 0.02, (0.9, 19)), rb(1, 0.15, (0.08, 18)), rb(1, 0.3), rb(0.3, 0.05, (0.6, 19)))
LIFTED = binding(rb(0.7, 0.15, (0.2, 18)), rb(0.05, 0.02, (0.9, 19)), rb(0.05, 0.02, (0.9, 19)), rb(1, 0.15), rb(1, 0.3), rb(0.3, 0.05, (0.6, 19)))
ROOF = binding(rb(0.7, 0.15, (0.2, 18)), rb(0.55, 0.5, (0.4, 22)), rb(0.15, 0.03, (0.6, 20)), rb(1, 0.15, (0.08, 18)), rb(1, 0.3), rb(0.5, 0, (0.45, 20)))
STRIP_M2 = PATCH_WIDTH * BOARD_PITCH


def snow_loads():
    """❄️ Snow on the plan projection of the patch, lumped over its five boards."""
    fy = -SNOW_KNM2 * 1000 * STRIP_M2 * math.cos(math.radians(ALPHA))
    return [{"id": f"snow-{i}", "kind": "snow", "title": t(f"Snow {abs(fy):.0f} N over board {i + 1} (0.68 kN/m² on plan)", f"Schnee {abs(fy):.0f} N über Brett {i + 1} (0,68 kN/m² im Grundriss)"), "anchor": f"cover-{i}", "fxN": 0, "fyN": round(fy, 2), "source": "literature", "reference": "en-1991-1-3"} for i in range(5)]


def wind_loads():
    """🌬️ Wind suction normal to the roof at its edge zone, lumped over the five boards."""
    f = WIND_KNM2 * 1000 * STRIP_M2
    a = math.radians(ALPHA)
    return [{"id": f"wind-{i}", "kind": "wind", "title": t(f"Wind suction {f:.0f} N over board {i + 1} (0.98 kN/m² normal to the roof)", f"Windsog {f:.0f} N über Brett {i + 1} (0,98 kN/m² senkrecht zum Dach)"), "anchor": f"cover-{i}", "fxN": round(f * math.sin(a), 2), "fyN": round(f * math.cos(a), 2), "source": "literature", "reference": "en-1991-1-4"} for i in range(5)]


QLOAD = {"id": "maintenance-load", "kind": "live", "title": t("Maintenance load 1.0 kN (roof category H)", "Wartungslast 1,0 kN (Dachkategorie H)"), "anchor": "load-point", "fxN": 0, "fyN": -QK, "source": "literature", "reference": "en-1991-1-1"}

ROOF_EN = "Fifteen slates are nailed again as a rectangular double-lap patch at 30 degrees: five courses of three in broken bond at 100 mm gauge with 100 mm head lap on five sarking boards 22 x 140 mm, the eaves course on a tilting fillet, the boards on two rafters 0.60 m apart"
ROOF_DE = "Fünfzehn Schiefer sind wieder als Rechteck-Doppeldeckung unter 30 Grad genagelt: fünf Gebinde zu drei im Verband mit 100 mm Gebindehöhe und 100 mm Höhenüberdeckung auf fünf Schalbrettern 22 x 140 mm, das Traufgebinde auf einem Aufschiebling, die Bretter auf zwei Sparren mit 0,60 m Abstand"
POSES = [
    {"id": "stored", "title": t("Stored in the crate", "In der Kiste gelagert"), "description": t("760 reclaimed roof slates stand on their long edge in a slatted crate on a EUR pallet in the yard of the component exchange: two rows of 190 in each of two tiers with laths between the tiers, five old sarking boards on edge between the rows and the tilting fillet on top of them; the pallet stands on its nine feet.", "760 gebrauchte Dachschiefer stehen auf ihrer Langkante in einer Lattenkiste auf einer EUR-Palette im Hof der Bauteilbörse: zwei Reihen zu 190 in jeder der zwei Lagen mit Latten zwischen den Lagen, fünf alte Schalbretter hochkant zwischen den Reihen und darauf die Aufschieblingslatte; die Palette steht auf ihren neun Füßen."), "bones": {}, "ground": "authored", "contacts": FEET, "thermal": YARD, "loads": []},
    {"id": "lifted", "title": t("Lifted on the fork tines", "Auf den Gabelzinken gehoben"), "description": t("A forklift has run its tines from the short side under the three cross boards and lifts pallet, crate and slates 300 mm off the yard; the six tine contacts carry the whole lot.", "Ein Gabelstapler hat seine Zinken von der Schmalseite unter die drei Querbretter gefahren und hebt Palette, Kiste und Schiefer 300 mm vom Hof; die sechs Zinkenkontakte tragen die ganze Partie."), "bones": {"pallet": {"dy": 0.30}}, "ground": "authored", "contacts": FORKS, "thermal": LIFTED, "loads": []},
    {"id": "reinstalled", "title": t("Reinstalled as a double-lap patch under snow", "Als Doppeldeckung wieder gedeckt, unter Schnee"), "description": t(ROOF_EN + "; snow of 0.68 kN/m² lies on the patch; the rest of the lot stays in the crate.", ROOF_DE + "; Schnee von 0,68 kN/m² liegt auf der Fläche; der Rest der Partie bleibt in der Kiste."), "bones": REINSTALL, "ground": "authored", "contacts": FEET + PINS, "thermal": ROOF, "loads": snow_loads()},
    {"id": "reinstalled-wind", "title": t("Reinstalled, wind suction", "Wieder gedeckt, Windsog"), "description": t("The reinstalled patch under the peak wind suction of a roof edge zone, 0.98 kN/m² normal to the roof, which the two nails of every slate hold down.", "Die wieder gedeckte Fläche unter dem Spitzensog eines Dachrandbereichs, 0,98 kN/m² senkrecht zum Dach, den die zwei Nägel jedes Schiefers halten."), "bones": REINSTALL, "ground": "authored", "contacts": FEET + PINS, "thermal": ROOF, "loads": wind_loads()},
    {"id": "reinstalled-maintenance", "title": t("Reinstalled, maintenance load", "Wieder gedeckt, Wartungslast"), "description": t("The reinstalled patch under the 1.0 kN maintenance load of roof category H on its middle course.", "Die wieder gedeckte Fläche unter der Wartungslast von 1,0 kN der Dachkategorie H auf ihrem mittleren Gebinde."), "bones": {**REINSTALL, "load-carrier": {"dx": 0.33}}, "ground": "authored", "contacts": FEET + PINS, "thermal": ROOF, "loads": [QLOAD]},
]

CLIPS = [
    {"id": "lift", "title": t("Lift on the fork tines", "Anheben auf den Gabelzinken"), "description": t("The tines take the load under the cross boards and lift the pallet with crate and slates 300 mm off the yard.", "Die Zinken übernehmen die Last unter den Querbrettern und heben die Palette mit Kiste und Schiefern 300 mm vom Hof."),
     "durationS": 4, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "step"}, {"t": 0.5, "pose": "lifted", "ease": "smooth", "bones": {"pallet": {"dy": 0}}}, {"t": 4, "pose": "lifted", "ease": "smooth"}],
     "contacts": [*[{"anchor": a, "fromS": 0, "toS": 0.5} for a in FEET], *[{"anchor": a, "fromS": 0.5, "toS": 4} for a in FORKS]],
     "phases": [{"id": "engage", "fromS": 0, "toS": 0.5, "title": t("Tines take the load", "Zinken übernehmen die Last")}, {"id": "raise", "fromS": 0.5, "toS": 4, "title": t("Raise", "Heben")}],
     "events": [{"t": 0.5, "kind": "contact-off", "title": t("Pallet leaves the yard", "Palette verlässt den Hof")}, {"t": 0.5, "kind": "contact-on", "title": t("Tines carry the pallet", "Zinken tragen die Palette")}], "tracks": []},
    {"id": "maintenance-walk", "title": t("Maintenance load down the patch", "Wartungslast die Fläche hinab"), "description": t("A 1.0 kN maintenance load moves from the top course to the eaves of the reinstalled patch.", "Eine Wartungslast von 1,0 kN wandert vom obersten Gebinde zur Traufe der wieder gedeckten Fläche."),
     "durationS": 6, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "reinstalled-maintenance", "ease": "linear", "bones": {"load-carrier": {"dx": 0.05}}}, {"t": 6, "pose": "reinstalled-maintenance", "ease": "linear", "bones": {"load-carrier": {"dx": 0.65}}}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 6} for a in FEET + PINS],
     "phases": [{"id": "walk", "fromS": 0, "toS": 6, "title": t("Walk down", "Hinabgehen")}],
     "events": [{"t": 0, "kind": "load-on", "title": t("Load on the top course", "Last auf dem obersten Gebinde")}, {"t": 6, "kind": "load-off", "title": t("Load at the eaves", "Last an der Traufe")}], "tracks": []},
]

REFERENCES = [
    {"id": "en-12326-1", "citation": "EN 12326-1:2014 Slate and stone for discontinuous roofing and external cladding, part 1: specifications for slate and carbonate slate (nominal thickness, tolerances on length, width and flatness, bending strength classes)."},
    {"id": "zvdh-schiefer", "citation": "ZVDH Fachregel für Dachdeckungen mit Schiefer (Deutsches Dachdeckerhandwerk, Regelwerk): Rechteck-Doppeldeckung, rectangular slates such as 30 x 20 cm in broken bond, Gebindehöhe = (slate length − head lap) / 2, head lap by roof pitch, fixing with two nails or hooks on boarding of at least 24 mm nominal thickness."},
    {"id": "bs-5534", "citation": "BS 5534:2014+A2:2018 Slating and tiling for pitched roofs and vertical cladding, code of practice: double-lap slating, centre nailing with two holes 20 to 25 mm from the long edges at gauge + head lap + 8 to 15 mm from the tail, holing from the bed so that the spalling forms a countersink on the face, tilting fillet at the eaves, slating direct to sarking boards."},
    {"id": "en-1991-1-1", "citation": "EN 1991-1-1:2002 Eurocode 1, part 1-1, Table 6.10 with DIN EN 1991-1-1/NA: roofs of category H (not accessible except for maintenance), concentrated load Qk 1.0 kN."},
    {"id": "en-1991-1-3", "citation": "EN 1991-1-3:2003 Eurocode 1, part 1-3, snow loads, Table 5.2: shape coefficient mu1 = 0.8 up to 30 degrees; DIN EN 1991-1-3/NA snow zone 2 at low altitude sk 0.85 kN/m²."},
    {"id": "en-1991-1-4", "citation": "EN 1991-1-4:2005 Eurocode 1, part 1-4, wind actions, Table 7.4a: duopitch roof of 30 degrees, local external pressure coefficient cpe,1 = −1.5 in the edge zones F and G; DIN EN 1991-1-4/NA simplified peak velocity pressure 0.65 kN/m² (wind zone 2 inland, building height up to 10 m)."},
    {"id": "en-13698-1", "citation": "EN 13698-1:2003 Pallet production specification, part 1: flat wooden pallets 800 x 1200 mm: five deck boards 22 mm (145, 100, 145, 100, 145 mm), three cross boards 145 x 22 mm, nine blocks 78 mm, three bottom boards 22 mm; height 144 mm."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes: C16 E0,mean 8.0 GPa, fm,k 16 MPa, mean density 370 kg/m³ (450 to 520 at outdoor moisture for old spruce and pallet softwood); C24 E0,mean 11.0 GPa."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, Table 3: natural stone, slate 2000 to 2800 kg/m³, lambda 2.2 W/mK, cp 1000 J/kgK; softwood 450 to 500 kg/m³, 0.13 W/mK, 1600 J/kgK."},
    {"id": "en-iso-13786", "citation": "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics: periodic penetration depth delta = sqrt(lambda T / (pi rho c)); a 5 mm slate is far thinner than it and stores heat through its whole thickness."},
    {"id": "emissivity-literature", "citation": "ASHRAE Handbook Fundamentals (2021), chapter 4 and chapter 26 tables of surface radiation properties: dark grey to blue-black slate solar absorptance about 0.87 to 0.9, emissivity about 0.9; weathered slate with lichen and dust crust is slightly paler (authored estimate 0.82 guided by these tables); weathered softwood 0.9 and 0.6 to 0.7."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (scales, line groups)."},
]

MATERIALS = [
    {"id": "slate-clean", "title": t("Old roofing slate, lapped part (clean blue-grey cleavage face)", "Alter Dachschiefer, überdeckter Teil (saubere blaugraue Spaltfläche)"), "emissivity": 0.9, "solarAbsorptivity": 0.89, "densityKgM3": RHO_SLATE, "conductivityWmK": 2.2, "specificHeatJKgK": 1000, "elasticModulusPa": 70.0e9, "strengthPa": 40.0e6, "source": "literature", "reference": "en-iso-10456"},
    {"id": "slate-weathered", "title": t("Old roofing slate, weathered exposed tail (lichen and dust crust)", "Alter Dachschiefer, bewitterter sichtbarer Fuß (Flechten- und Staubkruste)"), "emissivity": 0.93, "solarAbsorptivity": 0.82, "densityKgM3": RHO_SLATE, "conductivityWmK": 2.2, "specificHeatJKgK": 1000, "elasticModulusPa": 70.0e9, "strengthPa": 40.0e6, "source": "authored-estimate", "reference": "emissivity-literature"},
    {"id": "pallet-timber", "title": t("Pallet softwood, weathered grey", "Palettennadelholz, grau bewittert"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_PALLET, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 8.0e9, "strengthPa": 16.0e6, "source": "authored-estimate", "reference": "en-338"},
    {"id": "crate-timber", "title": t("Crate softwood, sawn, weathered", "Kistennadelholz, sägerau, bewittert"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_CRATE, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 8.0e9, "strengthPa": 16.0e6, "source": "authored-estimate", "reference": "en-338"},
    {"id": "lath-timber", "title": t("Softwood lath, sawn", "Nadelholzlatte, sägerau"), "emissivity": 0.9, "solarAbsorptivity": 0.55, "densityKgM3": RHO_LATH, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 8.0e9, "strengthPa": 16.0e6, "source": "authored-estimate", "reference": "en-338"},
    {"id": "sarking-timber", "title": t("Old sarking board, spruce darkened with age, old nail holes", "Altes Schalbrett, nachgedunkelte Fichte, alte Nagellöcher"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": RHO_SARKING, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 8.0e9, "strengthPa": 16.0e6, "source": "authored-estimate", "reference": "en-338"},
]


def overlap(a, b):
    """▭ Area of the overlap of two axis rectangles given as pairs of ranges."""
    return max(0.0, min(a[0][1], b[0][1]) - max(a[0][0], b[0][0])) * max(0.0, min(a[1][1], b[1][1]) - max(a[1][0], b[1][0]))


def boxes_area(parts):
    """📐 Outer area of touching axis-aligned boxes of one region: every face minus the patches where another box of the region lies against it."""
    total = 0.0
    for i, p in enumerate(parts):
        for ax in range(3):
            o = [a for a in range(3) if a != ax]
            for side in (0, 1):
                f = (p[o[0]], p[o[1]])
                a = (f[0][1] - f[0][0]) * (f[1][1] - f[1][0])
                for j, q in enumerate(parts):
                    if i != j and abs(q[ax][1 - side] - p[ax][side]) < 1e-9:
                        a -= overlap(f, (q[o[0]], q[o[1]]))
                total += a
    return total


def xyz(parts):
    """🧮 Parts as plain range triples."""
    return [(p["x"], p["y"], p["z"]) for p in parts]


def spine_boxes():
    """🪵 The five boards and the fillet as they stand in the spine (world ranges)."""
    out = []
    for i in range(5):
        x, y = board_rest(i)
        out.append(((x, x + BOARD_T), (y, y + BOARD_W), (-BOARD_LEN / 2, BOARD_LEN / 2)))
    out.append(((SPINE_X[1], SPINE_X[1] + FILLET_T), (DECK + 2 * BOARD_W, DECK + 2 * BOARD_W + FILLET_W), (-BOARD_LEN / 2, BOARD_LEN / 2)))
    return out


def slate_areas(k):
    """📐 Hand areas of one patch slate: lapped head and weathered tail, both faces and the edges, the split face left out."""
    head, tail = face("50", k, "head"), face("50", k, "tail")
    return 2 * abs(area(head)) + (perimeter(head) - W) * T, 2 * abs(area(tail)) + (perimeter(tail) - W) * T


def areas():
    """📐 Hand areas of the six regions (m²): the total outer surface of each region as it is stored."""
    row = 2 * (L * W + L * ROW_LEN + W * ROW_LEN)
    heads = sum(slate_areas(p["k"])[0] for p in PATCH_SLATES)
    tails = sum(slate_areas(p["k"])[1] for p in PATCH_SLATES)
    return {
        "stack-slate": 4 * row + STACK_SLOT_M2,
        "patch-exposed": tails,
        "patch-lapped": heads,
        "pallet-timber": boxes_area(xyz(pallet_parts("50"))),
        "crate-timber": boxes_area(xyz(CRATE)) + boxes_area(xyz(LATHS)),
        "sarking": boxes_area(spine_boxes()),
    }


STACK_SLOT_M2 = 0.0
AREAS = areas()


def regions():
    """🌡️ The six passive thermal regions."""
    slate_c = round(T * RHO_SLATE * 1000)

    def reg(id_, en, de, material, length, geometry, sky, cap, source, ref):
        return {"id": id_, "title": t(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(AREAS[id_], 4), "areaBasis": "total", "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky, "layers": [], "heatCapacityJM2K": cap, "source": source, "reference": ref}

    return [
        reg("stack-slate", "Envelope of the packed slate rows (edges and end faces)", "Hülle der gepackten Schieferreihen (Kanten und Endflächen)", "slate-clean", W, "vertical-plate", 0.15, round(0.05 * RHO_SLATE * 1000), "authored-estimate", "en-iso-13786"),
        reg("patch-exposed", "Weathered exposed tails of the fifteen patch slates", "Bewitterte sichtbare Füße der fünfzehn Schiefer der Deckfläche", "slate-weathered", GAUGE, "vertical-plate", 0.6, slate_c, "authored-estimate", "en-iso-13786"),
        reg("patch-lapped", "Lapped heads of the fifteen patch slates", "Überdeckte Köpfe der fünfzehn Schiefer der Deckfläche", "slate-clean", SPLIT, "vertical-plate", 0.1, slate_c, "authored-estimate", "en-iso-13786"),
        reg("pallet-timber", "EUR pallet timber", "Holz der EUR-Palette", "pallet-timber", 0.145, "horizontal-plate-up", 0.2, round(0.011 * RHO_PALLET * 1600), "authored-estimate", "en-iso-10456"),
        reg("crate-timber", "Crate slats and cleats with the tier laths", "Latten und Leisten der Kiste mit den Lagenlatten", "crate-timber", 0.095, "vertical-plate", 0.4, round(0.01 * RHO_CRATE * 1600), "authored-estimate", "en-iso-10456"),
        reg("sarking", "Sarking boards and tilting fillet", "Schalbretter und Aufschiebling", "sarking-timber", BOARD_W, "vertical-plate", 0.1, round(0.011 * RHO_SARKING * 1600), "authored-estimate", "en-iso-10456"),
    ]


TAGS = [
    ("component", "component", "Bauteil"), ("reclaimed", "reclaimed", "wiederverwendet"), ("slate", "slate", "Schiefer"), ("natural-stone", "natural stone", "Naturstein"),
    ("roof-slate", "roof slate", "Dachschiefer"), ("double-lap", "double lap", "Doppeldeckung"), ("roofing", "roofing", "Dacheindeckung"), ("sarking", "sarking", "Dachschalung"),
    ("crate", "crate", "Kiste"), ("pallet", "pallet", "Palette"), ("stacked-goods", "stacked goods", "Stapelgut"),
]


def de_num(text):
    """🔢 German decimal commas in a number string."""
    return text.replace(".", ",")


def document():
    """📄 The whole asset document."""
    asset = {
        "id": SLUG,
        "category": "components",
        "title": t("Reclaimed Roof Slates in a Crate", "Gebrauchter Dachschiefer in der Kiste"),
        "summary": t(
            "760 reclaimed roof slates 30 x 20 cm, 5 mm thick, each with two nail holes and weathered edges, standing on their long edge in two tiers of two rows in a slatted crate on a EUR pallet, with five old sarking boards on edge between the rows; lifted on fork tines, and fifteen of them nailed again as a rectangular double-lap patch of five courses at 100 mm gauge on the sarking boards under snow, wind suction and a moving maintenance load.",
            "760 gebrauchte Dachschiefer 30 x 20 cm, 5 mm dick, jeder mit zwei Nagellöchern und abgewitterten Kanten, hochkant auf der Langkante in zwei Lagen zu zwei Reihen in einer Lattenkiste auf einer EUR-Palette, mit fünf alten Schalbrettern hochkant zwischen den Reihen; auf Gabelzinken gehoben, und fünfzehn davon wieder als Rechteck-Doppeldeckung aus fünf Gebinden mit 100 mm Gebindehöhe auf die Schalbretter genagelt, unter Schnee, Windsog und einer wandernden Wartungslast."),
        "tags": [{"id": i, "title": t(en, de)} for i, en, de in TAGS],
        "provenance": {"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": t(
            f"Slate 300 x 200 x 5 mm, {M_SLATE:.2f} kg at 2800 kg/m³; 760 slates; EUR pallet {M_PALLET:.1f} kg; crate {M_CRATE:.1f} kg; five sarking boards {M_BOARD:.2f} kg each; total {M_TOTAL:.1f} kg. Patch: gauge 100 mm, head lap 100 mm, pitch 30 degrees, rafters 0.60 m apart. Crate, packing, traces of use and the choice of the patch slates are authored estimates. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
            de_num(f"Schiefer 300 x 200 x 5 mm, {M_SLATE:.2f} kg bei 2800 kg/m³; 760 Schiefer; EUR-Palette {M_PALLET:.1f} kg; Kiste {M_CRATE:.1f} kg; fünf Schalbretter je {M_BOARD:.2f} kg; gesamt {M_TOTAL:.1f} kg") + ". Deckfläche: Gebindehöhe 100 mm, Höhenüberdeckung 100 mm, Dachneigung 30 Grad, Sparrenabstand 0,60 m. Kiste, Packung, Gebrauchsspuren und die Auswahl der Schiefer der Deckfläche sind Schätzungen. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")},
        "dimensions": {"heightM": r(DECK + CRATE_H), "widthM": 0.8, "depthM": 1.2, "massKg": round(M_TOTAL, 3)},
        "materials": MATERIALS,
        "rig": rig(),
        "anchors": anchors(),
        "representations": {s: representation(s) for s in SCALES},
        "symbols": [],
        "poses": POSES,
        "clips": CLIPS,
        "thermal": {"minimumAirPassageM": LATH_H, "environment": {"airTempC": 20, "meanRadiantTempC": 20, "skyTempC": 8, "groundTempC": 18, "relativeHumidity": 0.6, "windMS": 2, "windDirectionDeg": 0, "solarWM2": 600, "diffuseFraction": 0.25, "pressurePa": 101325}, "operating": [], "regions": regions(), "emitters": [], "passengers": [], "assumptions": [
            t("A 5 mm slate (lambda 2.2 W/mK, 2800 kg/m³, 1000 J/kgK) is far thinner than its 24 h penetration depth (about 150 mm) and stores heat through its whole thickness: 14 kJ/m²K per face area; a packed row acts to a depth of about 50 mm from its envelope (EN ISO 13786).", "Ein Schiefer von 5 mm (Lambda 2,2 W/mK, 2800 kg/m³, 1000 J/kgK) ist viel dünner als seine 24-h-Eindringtiefe (etwa 150 mm) und speichert Wärme über die ganze Dicke: 14 kJ/m²K je Fläche; eine gepackte Reihe wirkt bis etwa 50 mm Tiefe von ihrer Hülle (EN ISO 13786)."),
            t("The lapped part of an old slate stayed clean blue-grey under the courses above (solar absorptance 0.89); its exposed tail, the last 100 mm, carries a paler crust of lichen and dust (0.82) and a rougher surface (emissivity 0.93 against 0.90). Authored estimates guided by ASHRAE.", "Der überdeckte Teil eines alten Schiefers blieb unter den Gebinden darüber sauber blaugrau (Absorptionsgrad 0,89); sein sichtbarer Fuß, die letzten 100 mm, trägt eine hellere Kruste aus Flechten und Staub (0,82) und eine rauere Oberfläche (Emissionsgrad 0,93 gegen 0,90). Schätzungen nach ASHRAE."),
            t("Areas are the total outer surfaces as stored: the slates of a row stand 0.5 mm apart, which is closed to the air, so a row counts with its envelope; the patch slates count with both faces, which they show once they are taken out, and the pose states how little of them is exposed while they stand in their rows.", "Flächen sind die gesamten Außenflächen im gelagerten Zustand: die Schiefer einer Reihe stehen 0,5 mm auseinander, was für die Luft geschlossen ist, daher zählt eine Reihe mit ihrer Hülle; die Schiefer der Deckfläche zählen mit beiden Flächen, die sie herausgenommen zeigen, und die Pose gibt an, wie wenig davon frei liegt, solange sie in ihren Reihen stehen."),
            t("Stored and lifted, the lot stands in the open yard on a mild sunny day; reinstalled, the lapped heads lie under two courses and on the sarking while the weathered tails take the sun at 30 degrees.", "Gelagert und angehoben steht die Partie an einem milden sonnigen Tag im offenen Hof; wieder gedeckt liegen die überdeckten Köpfe unter zwei Gebinden und auf der Schalung, während die bewitterten Füße die Sonne unter 30 Grad aufnehmen."),
        ]},
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
            t("Stored, the lot bears through the nine pallet feet on the yard; lifted, on six fork tine contacts under the cross boards; reinstalled, each sarking board is pinned to two rafters 0.60 m apart (span 0.60 m, 0.22 m overhang) and the pallet keeps standing on its feet.", "Gelagert trägt die Partie über die neun Palettenfüße auf den Hof ab; angehoben über sechs Zinkenkontakte unter den Querbrettern; wieder gedeckt liegt jedes Schalbrett auf zwei Sparren mit 0,60 m Abstand (Stützweite 0,60 m, 0,22 m Überstand), und die Palette steht weiter auf ihren Füßen."),
            t("The slates stand on their long edge and carry their weight in their plane into the deck boards and tier laths; the crate only keeps the rows from spreading and carries nothing. Each patch slate hangs on two copper nails 90 mm below its head in the board under them and lies on the course below; the rig carries each slate under that board, so the boards collect the weight of the patch, snow, suction and the maintenance load.", "Die Schiefer stehen auf ihrer Langkante und tragen ihr Gewicht in ihrer Ebene in Deckbretter und Lagenlatten ab; die Kiste hält die Reihen nur zusammen und trägt nichts. Jeder Schiefer der Deckfläche hängt an zwei Kupfernägeln 90 mm unter seinem Kopf im Brett darunter und liegt auf dem Gebinde darunter; das Rig führt jeden Schiefer unter diesem Brett, so dass die Bretter Gewicht der Fläche, Schnee, Sog und Wartungslast sammeln."),
            t("The product solves the reactions of the whole asset as one rigid body: reinstalled, the pallet with the remaining 745 slates and the patch share one equilibrium, so the reactions split between pallet feet and rafter pins by the equal-stiffness solution, not by the two separate load paths of reality.", "Das Produkt löst die Reaktionen des ganzen Assets als einen starren Körper: wieder gedeckt teilen die Palette mit den verbliebenen 745 Schiefern und die Deckfläche ein Gleichgewicht, daher verteilen sich die Reaktionen nach der Lösung gleicher Steifigkeit auf Palettenfüße und Sparrenauflager, nicht nach den zwei getrennten Lastpfaden der Wirklichkeit."),
            t("Old roofing slate taken as E 70 GPa and bending strength 40 MPa (the lower bound of good roofing slate); sarking boards and pallet softwood C16 with fm,k 16 MPa; a board 140 x 22 mm has I 1.24e-7 m⁴ about its weak axis.", "Alter Dachschiefer angenommen mit E 70 GPa und Biegefestigkeit 40 MPa (untere Grenze guten Dachschiefers); Schalbretter und Palettennadelholz C16 mit fm,k 16 MPa; ein Brett 140 x 22 mm hat I 1,24e-7 m⁴ um seine schwache Achse."),
        ]},
        "volumes": {},
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    for s in SCALES:
        b = body(s)
        asset["volumes"][s] = {"status": "authored", "denominator": int(s), "body": b, "thermal": thermal(s, b), "structure": structure(s, b), "decisions": VOL_DECISIONS[s]}
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


def checks():
    """🔍 Prints the masses, areas and the fit of the reinstalled patch."""
    print(f"[DEBUG] slate {M_SLATE:.4f} kg, in rows {N_STACK}, patch {len(PATCH_SLATES)}; pallet {M_PALLET:.2f} kg; crate {M_CRATE:.2f} kg; laths {M_LATHS:.2f} kg; board {M_BOARD:.3f} kg; fillet {M_FILLET:.3f} kg; total {M_TOTAL:.3f} kg")
    print(f"[DEBUG] delta {DELTA:.3f} deg, slope {SLOPE:.3f} m, head of course 0 at {HEAD0:.3f} m, fillet at {FILLET_S:.4f} m, patch width {PATCH_WIDTH:.4f} m")
    print("[DEBUG] nail boards " + ", ".join(f"c{p['course']}:{p['board']}" for p in PATCH_SLATES if p["column"] == 0))
    print("[DEBUG] areas " + ", ".join(f"{k} {v:.4f}" for k, v in AREAS.items()))


if __name__ == "__main__":
    doc = document()
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    checks()
