"""🧯 Authoritative generator of the used fire dampers: every hand-chosen number of three rectangular fire dampers 400 x 300 x 500 mm with calcium-silicate blade, spring-return actuator, thermal release and mortar remnants, stacked on a pallet with two spacer battens beside the wall section one of them goes into, drawn in 2D and modelled in 3D scale by scale, written to 🔣️.json next to this file."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
TICKET = os.path.dirname(os.path.dirname(HERE))
SLUG = "used-fire-dampers"


def T(en, de):
    """🗣 A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """✂ A number rounded to the micrometre."""
    return round(v + 0.0, 6)


PL, PWH, PH = 1.2, 0.4, 0.144
BOARD, BLOCK_H = 0.022, 0.078
SKIDS = ((-0.35, 0.10), (0.0, 0.145), (0.35, 0.10))
BLOCK_XS = (0.0, 0.5275, 1.055)
BLOCK_L = 0.145
DECK = ((-0.4, -0.255), (-0.2275, -0.1275), (-0.0725, 0.0725), (0.1275, 0.2275), (0.255, 0.4))
DECK_100 = ((-0.4, -0.275), (-0.225, 0.225), (0.275, 0.4))
CHIP = [(0.5275, 0.022), (0.65, 0.022), (0.6725, 0.045), (0.6725, 0.1), (0.5275, 0.1)]

L, H, HB = 0.5, 0.3, 0.2
SH = 0.00125
FL = 0.03
FT = {50: 0.012, 100: 0.0225, 200: 0.03}
XA = 0.17
BT, BHH, BWH = 0.04, 0.145, 0.195
STOP = 0.012
ZI = HB - SH
ACT = (0.375, 0.465, 0.025, 0.275, -0.288, -0.208)
BRACKET = (0.36, 0.48, 0.02, 0.28, -0.208, -0.2)
HUB = (0.42, 0.075, 0.02)
REL = (0.295, 0.355, 0.19, 0.27, -0.24, -0.2)
PROBE = (0.325, 0.23, -0.2, -0.105, 0.005)
LINK = (0.319, 0.331, 0.215, 0.245, -0.105, -0.097)
PLATE = (0.295, 0.355, 0.06, 0.10)
BEARING_R = 0.016
CABLE = {1: ((0.42, 0.27), (0.392, 0.318)), 2: ((0.42, 0.27), (0.44, 0.322)), 3: ((0.42, 0.27), (0.386, 0.316))}
CABLE_R = 0.004
CABLE_Z = -0.248
D_ORIGIN = {1: (0.08, 0.174), 2: (0.62, 0.174), 3: (0.35, 0.574)}
SP_Y, SP_H, SP_X0, SP_X1, SP_Z, SP_W = 0.504, 0.04, 0.07, 1.13, 0.14, 0.06
TOP = D_ORIGIN[3][1] + H + FL
DAMPERS = (1, 2, 3)

WALL_X, WALL_Z = 0.92, 1.0
WALL_T, WALL_H, WALL_HW = 0.2, 1.15, 0.5
OPENING = (0.5, 0.9, 0.25)
COURSES = (0.25, 0.5, 0.75, 0.9)
CASING_Y = 0.55
ASIDE, TRAVEL, RISE = WALL_Z, 0.5, CASING_Y - D_ORIGIN[3][1]

MORTAR_TOP = {
    1: [(0.012, [(0.07, -0.17), (0.15, -0.19), (0.24, -0.15), (0.27, -0.05), (0.2, 0.02), (0.11, -0.03), (0.065, -0.09)]), (0.009, [(0.10, 0.09), (0.19, 0.07), (0.26, 0.12), (0.24, 0.18), (0.13, 0.19)])],
    2: [(0.014, [(0.08, -0.08), (0.17, -0.12), (0.27, -0.06), (0.275, 0.08), (0.19, 0.15), (0.09, 0.11)])],
    3: [(0.011, [(0.065, -0.19), (0.14, -0.18), (0.16, -0.10), (0.09, -0.07)]), (0.013, [(0.15, 0.0), (0.26, -0.04), (0.28, 0.10), (0.21, 0.18), (0.12, 0.14)])],
}
MORTAR_RIGHT = {
    1: [(0.010, [(0.07, 0.03), (0.14, 0.02), (0.22, 0.05), (0.25, 0.10), (0.21, 0.115), (0.12, 0.10), (0.075, 0.075)])],
    2: [(0.012, [(0.10, 0.19), (0.18, 0.185), (0.26, 0.21), (0.27, 0.27), (0.19, 0.285), (0.09, 0.26)])],
    3: [(0.010, [(0.065, 0.04), (0.12, 0.03), (0.15, 0.09), (0.13, 0.12), (0.07, 0.11)]), (0.009, [(0.2, 0.2), (0.27, 0.19), (0.28, 0.26), (0.22, 0.285)])],
}
MORTAR_LEFT = {
    1: [(0.011, [(0.08, 0.05), (0.2, 0.04), (0.27, 0.12), (0.2, 0.2), (0.1, 0.17)])],
    2: [(0.010, [(0.07, 0.18), (0.16, 0.16), (0.25, 0.2), (0.24, 0.28), (0.1, 0.27)])],
    3: [(0.012, [(0.09, 0.03), (0.24, 0.05), (0.26, 0.13), (0.15, 0.15), (0.08, 0.1)])],
}
MORTAR_TOP_100 = {
    1: [(0.08, -0.17), (0.22, -0.16), (0.25, -0.03), (0.12, 0.0)],
    2: [(0.1, -0.08), (0.25, -0.06), (0.26, 0.09), (0.12, 0.11)],
    3: [(0.14, 0.0), (0.26, -0.03), (0.27, 0.12), (0.15, 0.15)],
}
MORTAR_RIGHT_100 = {
    1: [(0.07, 0.02), (0.23, 0.03), (0.25, 0.11), (0.08, 0.1)],
    2: [(0.09, 0.19), (0.26, 0.2), (0.27, 0.28), (0.1, 0.275)],
    3: [(0.065, 0.03), (0.15, 0.03), (0.15, 0.12), (0.07, 0.115)],
}
MORTAR_LEFT_100 = {
    1: [(0.08, 0.04), (0.26, 0.06), (0.24, 0.19), (0.1, 0.18)],
    2: [(0.07, 0.17), (0.25, 0.18), (0.24, 0.28), (0.09, 0.275)],
    3: [(0.09, 0.03), (0.25, 0.04), (0.26, 0.14), (0.09, 0.13)],
}
TAPE = {2: ((-0.19, -0.02, 0.315), (0.06, 0.2, 0.313), (-0.1, 0.12, -0.016)), 3: ((-0.2, 0.03, 0.316), (-0.05, 0.17, -0.014))}

STEEL, CASI, WOOD, MORTAR_RHO = 7850.0, 900.0, 480.0, 1900.0


def area_of(pts):
    """📐 The signed area of a polygon."""
    return sum(pts[k][0] * pts[(k + 1) % len(pts)][1] - pts[(k + 1) % len(pts)][0] * pts[k][1] for k in range(len(pts))) / 2


def ccw(pts):
    """🔄 The polygon in counter-clockwise order."""
    pts = [list(p) for p in pts]
    return pts if area_of(pts) > 0 else pts[::-1]


M_PALLET = (PL * sum(b - a for a, b in DECK) * BOARD + 3 * 2 * PWH * BLOCK_L * BOARD + 6 * BLOCK_L * 0.1 * BLOCK_H + 3 * BLOCK_L * 0.145 * BLOCK_H + PL * sum(w for _, w in SKIDS) * BOARD) * WOOD
M_SPACERS = 2 * (SP_X1 - SP_X0) * SP_W * SP_H * 450.0
M_MORTAR = {n: sum(abs(area_of(p)) * t for t, p in MORTAR_TOP[n] + MORTAR_RIGHT[n] + MORTAR_LEFT[n]) * MORTAR_RHO for n in DAMPERS}
M_CASE_PARTS = {
    "shell": 2 * (2 * HB + H) * L * SH * STEEL,
    "flanges": 2 * 2 * (2 * HB + FL + H + FL) * 0.95 + 8 * 0.05,
    "stops": 2 * (2 * ZI + H / 2 * 2) * 0.35,
    "bearings-and-linkage": 0.6,
    "bracket": 0.12 * 0.26 * 0.002 * STEEL,
    "actuator": 2.6,
    "release": 0.4,
}
M_CASE = sum(M_CASE_PARTS.values())
M_BLADE = 2 * BHH * BT * 2 * BWH * CASI + 0.15 + 2 * 0.2 * math.pi * 0.006 ** 2 * STEEL
M_DAMPER = {n: M_CASE + M_MORTAR[n] for n in DAMPERS}
M_BLOCKWORK = (2 * WALL_HW * WALL_H - 2 * OPENING[2] * (OPENING[1] - OPENING[0])) * WALL_T * 550.0
M_INFILL = (2 * OPENING[2] * (OPENING[1] - OPENING[0]) - 2 * HB * H) * WALL_T * MORTAR_RHO
M_WALL = M_BLOCKWORK + M_INFILL
M_TOTAL = M_WALL + M_PALLET + M_SPACERS + sum(M_DAMPER.values()) + 3 * M_BLADE

SEC_CASE_A = 2 * (2 * HB + H) * SH
SEC_CASE_I = 2 * (2 * HB * SH * (H / 2) ** 2) + 2 * (SH * H ** 3 / 12)
SEC_BLADE_A = 2 * BWH * BT
SEC_BLADE_I = 2 * BWH * BT ** 3 / 12
SEC_DECK_A = sum(b - a for a, b in DECK) * BOARD
SEC_DECK_I = sum(b - a for a, b in DECK) * BOARD ** 3 / 12

FLOW_M3S = 0.45
SUPPLY_C, ROOM_C = 30.0, 18.0
FAN_PA = 300.0
PRESSURE_N = FAN_PA * 2 * HB * H
DUCT_N = 15.0
HOLD_W, RATED_W = 3.0, 7.0
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
AREA = {"casing-installed": 1.63, "blade-installed": 0.28, "casings-stored": 3.26, "blades-stored": 0.56, "actuator-installed": 0.12, "actuators-stored": 0.24, "mortar": 0.48, "pallet": 3.5, "wall": 3.2}

ORIGIN = {"yard": (0.0, 0.0), "pallet": (0.0, 0.0), "spacers": (0.0, SP_Y), "wall": (WALL_X, 0.0)}
for _n in DAMPERS:
    ORIGIN[f"damper-{_n}"] = D_ORIGIN[_n]


def installed(n):
    """🧱 Whether a damper is the one that goes back into the wall."""
    return n == 3


def reg(kind, n):
    """🏷 The thermal region of a part of damper n."""
    return {"casing": "casing-installed" if installed(n) else "casings-stored", "blade": "blade-installed" if installed(n) else "blades-stored", "actuator": "actuator-installed" if installed(n) else "actuators-stored", "mortar": "mortar"}[kind]


def box(sid, bone, lo, hi, material, tone, role="body", **extra):
    """🧊 A box solid from world bounds (x0, y0, z0) and (x1, y1, z1) in the rest frame of its bone."""
    ox, oy = ORIGIN[bone]
    s = {"id": sid, "kind": "box", "bone": bone, "material": material, "role": role, "tone": tone,
         "size": [r6(hi[0] - lo[0]), r6(hi[1] - lo[1]), r6(hi[2] - lo[2])],
         "transform": {"translation": [r6((lo[0] + hi[0]) / 2 - ox), r6((lo[1] + hi[1]) / 2 - oy), r6((lo[2] + hi[2]) / 2)]}}
    s.update(extra)
    return s


def lbox(sid, bone, b, material, tone, role="body", **extra):
    """📦 A box solid from bone-local bounds (u0, u1, v0, v1, w0, w1)."""
    s = {"id": sid, "kind": "box", "bone": bone, "material": material, "role": role, "tone": tone,
         "size": [r6(b[1] - b[0]), r6(b[3] - b[2]), r6(b[5] - b[4])],
         "transform": {"translation": [r6((b[0] + b[1]) / 2), r6((b[2] + b[3]) / 2), r6((b[4] + b[5]) / 2)]}}
    s.update(extra)
    return s


def tube(sid, bone, x0, x1, ylo, yhi, zhalf, wall, material, tone, **extra):
    """🕳 A rectangular tube along the bone: outer section ylo..yhi by plus and minus zhalf with a wall, pushed from x0 to x1."""
    s = {"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": "body", "tone": tone, "plane": "yz",
         "profile": [[r6(ylo), -zhalf], [r6(yhi), -zhalf], [r6(yhi), zhalf], [r6(ylo), zhalf]],
         "holes": [[[r6(ylo + wall), r6(-zhalf + wall)], [r6(ylo + wall), r6(zhalf - wall)], [r6(yhi - wall), r6(zhalf - wall)], [r6(yhi - wall), r6(-zhalf + wall)]]],
         "from": r6(x0), "to": r6(x1)}
    s.update(extra)
    return s


def prism(sid, bone, plane, pts, a, b, material, tone, role="body", **extra):
    """🔷 An extruded polygon on a plane of the bone frame from a to b."""
    s = {"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": role, "tone": tone, "plane": plane, "profile": [[r6(p), r6(q)] for p, q in ccw(pts)], "from": r6(min(a, b)), "to": r6(max(a, b))}
    s.update(extra)
    return s


def disc(cx, cy, r, n=16):
    """⭕ A regular polygon standing for a circle."""
    return [[r6(cx + r * math.cos(2 * math.pi * k / n)), r6(cy + r * math.sin(2 * math.pi * k / n))] for k in range(n)]


def stop_profile(upper):
    """🧱 The U-shaped section (v, w) of one blade stop: the upper one lies on the top and the upper halves of the side walls, the lower one on the floor and the lower halves."""
    s, m = STOP, H / 2
    if upper:
        t = H - SH
        return [(m, -ZI), (t, -ZI), (t, ZI), (m, ZI), (m, ZI - s), (t - s, ZI - s), (t - s, -ZI + s), (m, -ZI + s)]
    return [(SH, -ZI), (m, -ZI), (m, -ZI + s), (SH + s, -ZI + s), (SH + s, ZI - s), (m, ZI - s), (m, ZI), (SH, ZI)]


def shape(sid, bone, role, z, tone, material, region, geo, filled=True, **extra):
    """✏ One 2D shape with the common fields."""
    s = {"id": sid, "bone": bone, "role": role, "z": round(z, 4), "filled": filled, "tone": tone, "material": material}
    if isinstance(region, list):
        s["regions"] = region
    else:
        s["region"] = region
    s.update(geo)
    s.update(extra)
    return s


def rect(x, y, w, h, r=None):
    """▭ Rectangle geometry."""
    g = {"kind": "rect", "x": r6(x), "y": r6(y), "w": r6(w), "h": r6(h)}
    if r:
        g["r"] = r
    return g


def poly(points, closed=True):
    """🔶 Polygon or polyline geometry."""
    return {"kind": "poly", "closed": closed, "points": [[r6(a), r6(b)] for a, b in points]}


def ring(x0, y0, x1, y1, a0, b0, a1, b1):
    """🖼 A rectangular frame as a path: outer rectangle and the opening as a hole."""
    return {"kind": "path", "d": f"M {r6(x0)} {r6(y0)} L {r6(x1)} {r6(y0)} L {r6(x1)} {r6(y1)} L {r6(x0)} {r6(y1)} Z M {r6(a0)} {r6(b0)} L {r6(a0)} {r6(b1)} L {r6(a1)} {r6(b1)} L {r6(a1)} {r6(b0)} Z"}


def circle(cx, cy, r):
    """🔘 Circle geometry."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r, "ry": r}


def line(sid, bone, pts, region, material, role="detail", tone=0.25, z=9.0, closed=False, **extra):
    """🖋 An open or closed unfilled stroke."""
    return shape(sid, bone, role, z, tone, material, region, poly(pts, closed), filled=False, **extra)


BLADE_PROFILE = [(-BHH, -BT / 2), (BHH, -BT / 2), (BHH, BT / 2), (-BHH, BT / 2)]
BLADE_500 = (0.105, 0.0375, 0.155)
BLADE_PROFILE_500 = [(-0.105, -0.0375), (0.105, -0.0375), (0.105, 0.0375), (-0.105, 0.0375)]


def blade_shape(n, view, z, profile=BLADE_PROFILE, tone=0.9, half=BWH):
    """🚪 The blade as its side profile in the frame of its bone, swept across the duct in front and plan so that it turns rightly."""
    s = shape(f"d{n}-blade", f"blade-{n}", "body", z, tone, "calcium-silicate", reg("blade", n), poly(profile))
    if view != "elevation":
        s["solid"] = {"kind": "extruded", "sweep": "w", "z0": -half, "z1": half}
    return s


def pallet_views_fine(e, f, p):
    """🪵 The pallet board by board in the three views: skids, blocks, cross boards and deck boards."""
    g = {"hatch": "end-grain"}
    e.append(shape("skid-right", "pallet", "body", 5.4, 0.62, "softwood", "pallet", rect(0, 0, PL, BOARD)))
    for k, x in enumerate(BLOCK_XS):
        geo = poly(CHIP[:3] + [(0.6725, 0.122), (0.5275, 0.122)]) if k == 1 else rect(x, BOARD, BLOCK_L, BLOCK_H + BOARD)
        e.append(shape(f"block-{k}-right", "pallet", "body", 5.4, 0.55, "softwood", "pallet", geo))
        e.append(shape(f"cross-board-{k}", "pallet", "detail", 5.401, 0.66, "softwood", "pallet", rect(x, 0.1, BLOCK_L, BOARD), **g))
        p.append(shape(f"cross-board-{k}", "pallet", "body", 5.122, 0.5, "softwood", "pallet", rect(x, -PWH, BLOCK_L, 2 * PWH)))
    e.append(shape("block-1-centre", "pallet", "body", 5 + SKIDS[1][1] / 2, 0.42, "softwood", "pallet", rect(BLOCK_XS[1], BOARD, BLOCK_L, BLOCK_H)))
    e.append(shape("deck-right", "pallet", "body", 5.4, 0.62, "softwood", "pallet", rect(0, 0.122, PL, BOARD)))
    for k, (zc, w) in enumerate(SKIDS):
        f.append(shape(f"skid-{k}", "pallet", "body", 5 + PL, 0.62, "softwood", "pallet", rect(zc - w / 2, 0, w, BOARD), **g))
        f.append(shape(f"block-2-{k}", "pallet", "body", 5 + PL, 0.55, "softwood", "pallet", rect(zc - w / 2, BOARD, w, BLOCK_H + BOARD)))
    f.append(shape("cross-board-2", "pallet", "detail", 5 + PL + 0.001, 0.66, "softwood", "pallet", rect(-PWH, 0.1, 2 * PWH, BOARD)))
    for k, (a, b) in enumerate(DECK):
        f.append(shape(f"deck-{k}", "pallet", "body", 5 + PL, 0.62, "softwood", "pallet", rect(a, 0.122, b - a, BOARD), penMm=0.18, **g))
        p.append(shape(f"deck-{k}", "pallet", "body", 5.144, 0.66, "softwood", "pallet", rect(0, a, PL, b - a), penMm=0.18))


def spacers_views(e, f, p, hatch=False, y0=SP_Y, h=SP_H, half=SP_W / 2):
    """📏 The two spacer battens in the three views."""
    g = {"hatch": "end-grain"} if hatch else {}
    e.append(shape("spacer-right", "spacers", "body", 5 + SP_Z + half, 0.58, "softwood", "pallet", rect(SP_X0, y0 - SP_Y, SP_X1 - SP_X0, h)))
    for name, zc in (("right", -SP_Z), ("left", SP_Z)):
        f.append(shape(f"spacer-{name}", "spacers", "body", 5 + SP_X1, 0.58, "softwood", "pallet", rect(zc - half, y0, 2 * half, h), **g))
        p.append(shape(f"spacer-{name}", "spacers", "body", 5 + y0 + h, 0.58, "softwood", "pallet", rect(SP_X0, zc - half, SP_X1 - SP_X0, 2 * half)))


def wall_ring(y0, y1, half):
    """🕳 The wall section seen from ahead as one path with the opening from y0 to y1, half wide to each side."""
    return ring(WALL_Z - WALL_HW, 0, WALL_Z + WALL_HW, WALL_H, WALL_Z - half, y0, WALL_Z + half, y1)


def in_place(n, e, f):
    """🪜 Paints the upper damper at the depth of its place in the wall section, where alone something overlaps it: behind the near wall end in the side elevation, with its blade before the wall face in the front view (the engine then has no pair to reorder)."""
    if installed(n):
        for s in e:
            s["z"] = round(s["z"] - ASIDE, 4)
        for s in f:
            s["z"] = round(s["z"] + TRAVEL + 0.1, 4)


def geometry_50():
    """🖨 The 1:50 drawing: every part of the three dampers, the spacers and the pallet at its true size."""
    e, f, p = [], [], []
    t = FT[50]
    pallet_views_fine(e, f, p)
    for k, (x, y, w) in enumerate(((0.2, 0.011, 0.3), (0.72, 0.012, 0.36), (0.08, 0.133, 0.42), (0.66, 0.134, 0.4))):
        e.append(line(f"pallet-grain-{k}", "pallet", [(x, y), (x + w, y + 0.002)], "pallet", "softwood", role="texture", tone=0.4, z=5.41))
    for k, x in enumerate(BLOCK_XS):
        e.append(shape(f"pallet-nail-{k}", "pallet", "texture", 5.41, 0.3, "softwood", "pallet", circle(x + 0.07, 0.133, 0.003), filled=False))
    for k, (x, z) in enumerate(((0.25, -0.33), (0.9, -0.3), (0.55, 0.33), (0.2, 0.0), (0.95, 0.02))):
        p.append(line(f"deck-grain-{k}", "pallet", [(x, z), (x + 0.22, z + 0.006)], "pallet", "softwood", role="texture", tone=0.4, z=5.145))
    spacers_views(e, f, p, hatch=True)
    e.append(line("spacer-grain", "spacers", [(0.6, 0.012), (1.0, 0.018)], "pallet", "softwood", role="texture", tone=0.4, z=5.18))
    zw = 5 + WALL_X + WALL_T
    e.append(shape("wall-edge", "wall", "body", 4.5, 0.86, "aerated-concrete", "wall", rect(0, 0, WALL_T, WALL_H)))
    p.append(shape("wall-top", "wall", "body", 5 + WALL_H, 0.86, "aerated-concrete", "wall", rect(WALL_X, WALL_Z - WALL_HW, WALL_T, 2 * WALL_HW)))
    f.append(shape("wall-face", "wall", "body", zw, 0.86, "aerated-concrete", "wall", wall_ring(*OPENING)))
    f.append(shape("wall-infill", "wall", "detail", zw + 0.001, 0.74, "mortar", "wall", ring(WALL_Z - OPENING[2], OPENING[0], WALL_Z + OPENING[2], OPENING[1], WALL_Z - HB, CASING_Y, WALL_Z + HB, CASING_Y + H), hatch="mortar"))
    for k, y in enumerate(COURSES):
        e.append(line(f"wall-edge-joint-{k}", "wall", [(0, y), (WALL_T, y)], "wall", "aerated-concrete", z=4.501))
    for name, a, b, y in (("bed-0", 0.5, 1.5, 0.25), ("bed-1-right", 0.5, 0.75, 0.5), ("bed-1-left", 1.25, 1.5, 0.5), ("bed-2-right", 0.5, 0.75, 0.75), ("bed-2-left", 1.25, 1.5, 0.75), ("bearing-right", 0.5, 0.75, 0.9), ("bearing-left", 1.25, 1.5, 0.9)):
        f.append(line(f"wall-{name}", "wall", [(a, y), (b, y)], "wall", "aerated-concrete", z=zw + 0.002))
    for k, (zj, a, b) in enumerate(((1.1, 0.0, 0.25), (0.85, 0.25, 0.5))):
        f.append(line(f"wall-butt-{k}", "wall", [(zj, a), (zj, b)], "wall", "aerated-concrete", z=zw + 0.002))
    for k, (zs, y) in enumerate(((0.58, 0.1), (0.82, 0.16), (1.32, 0.12), (0.64, 0.36), (1.2, 0.4), (0.6, 1.04), (1.0, 1.0), (1.38, 1.06))):
        f.append(line(f"wall-rasp-{k}", "wall", [(zs, y), (zs + 0.05, y + 0.035)], "wall", "aerated-concrete", role="texture", tone=0.5, z=zw + 0.002))
    for n in DAMPERS:
        se, sf = len(e), len(f)
        d, b = f"damper-{n}", f"blade-{n}"
        x0, yb = D_ORIGIN[n]
        rc, ra, rm = reg("casing", n), reg("actuator", n), "mortar"
        e.append(blade_shape(n, "elevation", 5.195))
        e.append(shape(f"d{n}-casing", d, "body", 5.2, 0.8, "galvanised-steel", rc, rect(0, 0, L, H)))
        for name, x in (("rear", 0.0), ("front", L - t)):
            e.append(shape(f"d{n}-flange-{name}", d, "body", 5.23, 0.72, "galvanised-steel", rc, rect(x, -FL, t, H + 2 * FL)))
            p.append(shape(f"d{n}-flange-{name}", d, "body", 5 + yb + H + FL, 0.72, "galvanised-steel", rc, rect(x0 + x, -HB - FL, t, 2 * (HB + FL))))
        e.append(shape(f"d{n}-bearing-right", d, "detail", 5.21, 0.5, "galvanised-steel", rc, circle(XA, H / 2, BEARING_R)))
        e.append(line(f"d{n}-bearing-slot", d, [(XA - 0.009, H / 2 - 0.009), (XA + 0.009, H / 2 + 0.009)], rc, "galvanised-steel", role="texture", z=5.211))
        e.append(shape(f"d{n}-bracket", d, "detail", 5.208, 0.7, "galvanised-steel", rc, rect(BRACKET[0], BRACKET[2], BRACKET[1] - BRACKET[0], BRACKET[3] - BRACKET[2])))
        e.append(shape(f"d{n}-actuator", d, "body", 5.288, 0.4, "actuator-housing", ra, rect(ACT[0], ACT[2], ACT[1] - ACT[0], ACT[3] - ACT[2], 0.008)))
        e.append(shape(f"d{n}-hub", d, "detail", 5.298, 0.6, "actuator-housing", ra, circle(HUB[0], HUB[1], HUB[2])))
        e.append(line(f"d{n}-hub-slot", d, [(HUB[0] - 0.012, HUB[1]), (HUB[0] + 0.012, HUB[1])], ra, "actuator-housing", role="texture", z=5.299))
        e.append(line(f"d{n}-actuator-seam", d, [(ACT[0], 0.115), (ACT[1], 0.115)], ra, "actuator-housing", role="texture", tone=0.2, z=5.289))
        e.append(line(f"d{n}-label-ghost", d, [(0.388, 0.14), (0.452, 0.14), (0.452, 0.235), (0.388, 0.235)], ra, "actuator-housing", role="texture", tone=0.55, z=5.289, closed=True))
        e.append(shape(f"d{n}-release", d, "body", 5.24, 0.52, "actuator-housing", ra, rect(REL[0], REL[2], REL[1] - REL[0], REL[3] - REL[2])))
        e.append(shape(f"d{n}-release-button", d, "texture", 5.241, 0.2, "actuator-housing", ra, circle(0.325, 0.23, 0.009), filled=False))
        (ca, cb) = CABLE[n]
        e.append(shape(f"d{n}-cable", d, "detail", 5.25, 0.2, "cable-sheath", ra, {"kind": "capsule", "x0": ca[0], "y0": ca[1], "x1": cb[0], "y1": cb[1], "r0": CABLE_R, "r1": CABLE_R}))
        e.append(shape(f"d{n}-type-plate", d, "detail", 5.201, 0.92, "aluminium", rc, rect(PLATE[0], PLATE[2], PLATE[1] - PLATE[0], PLATE[3] - PLATE[2])))
        e.append(line(f"d{n}-type-plate-line", d, [(PLATE[0] + 0.008, 0.087), (PLATE[1] - 0.008, 0.087)], rc, "aluminium", role="texture", z=5.202))
        e.append(line(f"d{n}-type-plate-line-2", d, [(PLATE[0] + 0.008, 0.073), (PLATE[1] - 0.02, 0.073)], rc, "aluminium", role="texture", z=5.202))
        for k, y in enumerate((0.03, 0.09, 0.21, 0.27)):
            e.append(line(f"d{n}-break-slot-{k}", d, [(XA + 0.045, y - 0.015), (XA + 0.045, y + 0.015)], rc, "galvanised-steel", role="texture", tone=0.3, z=5.201))
        for k, (tk, pts) in enumerate(MORTAR_RIGHT[n]):
            e.append(shape(f"d{n}-mortar-right-{k}", d, "body", 5.2 + tk, 0.88, "mortar", rm, poly(pts), hatch="mortar"))
            p.append(shape(f"d{n}-mortar-right-{k}", d, "body", 5 + yb + max(q[1] for q in pts), 0.88, "mortar", rm, rect(x0 + min(q[0] for q in pts), -HB - tk, max(q[0] for q in pts) - min(q[0] for q in pts), tk)))
        for k, (tk, pts) in enumerate(MORTAR_LEFT[n]):
            p.append(shape(f"d{n}-mortar-left-{k}", d, "body", 5 + yb + max(q[1] for q in pts), 0.88, "mortar", rm, rect(x0 + min(q[0] for q in pts), HB, max(q[0] for q in pts) - min(q[0] for q in pts), tk)))
        for k, (tk, pts) in enumerate(MORTAR_TOP[n]):
            xa, xb = min(q[0] for q in pts), max(q[0] for q in pts)
            e.append(shape(f"d{n}-mortar-top-{k}", d, "body", 5 - min(q[1] for q in pts), 0.88, "mortar", rm, rect(xa, H, xb - xa, tk)))
            p.append(shape(f"d{n}-mortar-top-{k}", d, "body", 5 + yb + H + tk, 0.88, "mortar", rm, poly([(x0 + a, w) for a, w in pts]), hatch="mortar"))
        e.append(line(f"d{n}-mortar-smear", d, [(0.075, 0.16 + 0.02 * n), (0.13, 0.17 + 0.02 * n), (0.15, 0.2 + 0.01 * n)] if n != 2 else [(0.08, 0.06), (0.14, 0.05), (0.24, 0.09)], rc, "mortar", role="texture", tone=0.5, z=5.201))
        e.append(line(f"d{n}-dust", d, [(0.02, 0.012), (0.3, 0.016)], rc, "galvanised-steel", role="texture", tone=0.5, z=5.201))
        p.append(shape(f"d{n}-casing", d, "body", 5 + yb + H, 0.8, "galvanised-steel", rc, rect(x0, -HB, L, 2 * HB)))
        p.append(blade_shape(n, "plan", 5 + yb + H - 0.01))
        p.append(shape(f"d{n}-bracket", d, "detail", 5 + yb + BRACKET[3], 0.7, "galvanised-steel", rc, rect(x0 + BRACKET[0], BRACKET[4], BRACKET[1] - BRACKET[0], BRACKET[5] - BRACKET[4])))
        p.append(shape(f"d{n}-actuator", d, "body", 5 + yb + ACT[3], 0.4, "actuator-housing", ra, rect(x0 + ACT[0], ACT[4], ACT[1] - ACT[0], ACT[5] - ACT[4], 0.008)))
        p.append(shape(f"d{n}-hub", d, "detail", 5 + yb + HUB[1] + HUB[2], 0.6, "actuator-housing", ra, rect(x0 + HUB[0] - HUB[2], ACT[4] - 0.01, 2 * HUB[2], 0.01)))
        p.append(shape(f"d{n}-release", d, "body", 5 + yb + REL[3], 0.52, "actuator-housing", ra, rect(x0 + REL[0], REL[4], REL[1] - REL[0], REL[5] - REL[4])))
        p.append(shape(f"d{n}-cable", d, "detail", 5 + yb + cb[1], 0.2, "cable-sheath", ra, rect(x0 + min(ca[0], cb[0]) - CABLE_R, CABLE_Z - CABLE_R, abs(cb[0] - ca[0]) + 2 * CABLE_R, 2 * CABLE_R)))
        for name, za in (("right", -HB - 0.01), ("left", HB)):
            p.append(shape(f"d{n}-bearing-{name}", d, "detail", 5 + yb + H / 2 + BEARING_R, 0.5, "galvanised-steel", rc, rect(x0 + XA - BEARING_R, za, 2 * BEARING_R, 0.01)))
        p.append(line(f"d{n}-lock-seam", d, [(x0 + t, HB - 0.012), (x0 + L - t, HB - 0.012)], rc, "galvanised-steel", role="texture", z=5 + yb + H + 0.001))
        for k, w in enumerate((-0.15, -0.05, 0.05, 0.15)):
            p.append(line(f"d{n}-break-slot-{k}", d, [(x0 + XA + 0.045, w - 0.03), (x0 + XA + 0.045, w + 0.03)], rc, "galvanised-steel", role="texture", tone=0.3, z=5 + yb + H + 0.001))
        p.append(line(f"d{n}-top-dust", d, [(x0 + 0.33, -0.12 + 0.05 * n), (x0 + 0.45, -0.1 + 0.05 * n)], rc, "galvanised-steel", role="texture", tone=0.5, z=5 + yb + H + 0.001))
        zf = 5 + x0 + L
        f.append(shape(f"d{n}-release", d, "body", 5 + x0 + REL[1], 0.52, "actuator-housing", ra, rect(REL[4], yb + REL[2], REL[5] - REL[4], REL[3] - REL[2])))
        f.append(shape(f"d{n}-bracket", d, "detail", 5 + x0 + BRACKET[1], 0.7, "galvanised-steel", rc, rect(BRACKET[4], yb + BRACKET[2], BRACKET[5] - BRACKET[4], BRACKET[3] - BRACKET[2])))
        f.append(shape(f"d{n}-actuator", d, "body", 5 + x0 + ACT[1], 0.4, "actuator-housing", ra, rect(ACT[4], yb + ACT[2], ACT[5] - ACT[4], ACT[3] - ACT[2], 0.008)))
        f.append(shape(f"d{n}-hub", d, "detail", 5 + x0 + HUB[0] + HUB[2], 0.6, "actuator-housing", ra, rect(ACT[4] - 0.01, yb + HUB[1] - HUB[2], 0.01, 2 * HUB[2])))
        f.append(shape(f"d{n}-cable", d, "detail", 5 + x0 + 0.44, 0.2, "cable-sheath", ra, rect(CABLE_Z - CABLE_R, yb + ca[1], 2 * CABLE_R, cb[1] - ca[1] + CABLE_R, CABLE_R)))
        f.append(blade_shape(n, "front", 5 + x0 + XA + BT / 2))
        f.append(line(f"d{n}-blade-seal", b, [(-BWH + 0.012, yb + H / 2 - BHH + 0.012), (BWH - 0.012, yb + H / 2 - BHH + 0.012), (BWH - 0.012, yb + H / 2 + BHH - 0.012), (-BWH + 0.012, yb + H / 2 + BHH - 0.012)], reg("blade", n), "calcium-silicate", role="texture", tone=0.45, z=5 + x0 + XA + BT / 2 + 0.001, closed=True))
        f.append(line(f"d{n}-blade-soot", b, [(-0.12 + 0.03 * n, yb + 0.22), (-0.05 + 0.03 * n, yb + 0.16), (-0.07 + 0.03 * n, yb + 0.09)], reg("blade", n), "calcium-silicate", role="texture", tone=0.5, z=5 + x0 + XA + BT / 2 + 0.001))
        f.append(line(f"d{n}-blade-soot-2", b, [(0.06, yb + 0.25 - 0.02 * n), (0.13, yb + 0.2 - 0.02 * n)], reg("blade", n), "calcium-silicate", role="texture", tone=0.5, z=5 + x0 + XA + BT / 2 + 0.001))
        f.append(shape(f"d{n}-stop-upper", d, "detail", 5 + x0 + XA - BT / 2, 0.5, "galvanised-steel", rc, poly([(w, yb + v) for v, w in stop_profile(True)])))
        lo = stop_profile(False)
        f.append(shape(f"d{n}-stop-lower", d, "detail", 5 + x0 + XA + BT / 2 + STOP, 0.6, "galvanised-steel", rc, poly([(w, yb + v) for v, w in lo])))
        f.append(shape(f"d{n}-probe", d, "detail", 5 + x0 + PROBE[0], 0.45, "galvanised-steel", rc, rect(PROBE[2], yb + PROBE[1] - PROBE[4], PROBE[3] - PROBE[2], 2 * PROBE[4])))
        f.append(shape(f"d{n}-fusible-link", d, "detail", 5 + x0 + PROBE[0] + 0.001, 0.3, "brass", rc, rect(LINK[4], yb + LINK[2], LINK[5] - LINK[4], LINK[3] - LINK[2])))
        f.append(shape(f"d{n}-flange-front", d, "body", zf, 0.72, "galvanised-steel", rc, ring(-HB - FL, yb - FL, HB + FL, yb + H + FL, -ZI, yb + SH, ZI, yb + H - SH)))
        f.append(line(f"d{n}-casing-edge", d, [(-HB, yb), (HB, yb), (HB, yb + H), (-HB, yb + H)], rc, "galvanised-steel", z=zf + 0.001, closed=True))
        for k, (sz, sy) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1))):
            f.append(shape(f"d{n}-corner-hole-{k}", d, "texture", zf + 0.001, 0.25, "galvanised-steel", rc, circle(sz * (HB + FL / 2), yb + H / 2 + sy * (H / 2 + FL / 2), 0.005), filled=False))
        for k, (za, zb, y) in enumerate(TAPE.get(n, ())):
            f.append(shape(f"d{n}-sealing-tape-{k}", d, "detail", zf + 0.002, 0.3, "sealing-tape", rc, rect(za, yb + y - 0.0045, zb - za, 0.009)))
        in_place(n, e[se:], f[sf:])
    return {"elevation": e, "front": f, "plan": p}


def geometry_100():
    """🖨 The 1:100 drawing: casings with 22.5 mm flanges, actuator and release as plain boxes, one mortar remnant per face, the pallet with a closed deck."""
    e, f, p = [], [], []
    t = FT[100]
    e.append(shape("skid-right", "pallet", "body", 5.4, 0.62, "softwood", "pallet", rect(0, 0, PL, BOARD)))
    for k, x in enumerate(BLOCK_XS):
        e.append(shape(f"block-{k}-right", "pallet", "body", 5.4, 0.55, "softwood", "pallet", rect(x, BOARD, BLOCK_L, BLOCK_H)))
    e.append(shape("deck", "pallet", "body", 5.4, 0.62, "softwood", "pallet", rect(0, 0.1, PL, 2 * BOARD)))
    for k, (zc, w) in enumerate(SKIDS):
        f.append(shape(f"skid-{k}", "pallet", "body", 5 + PL, 0.62, "softwood", "pallet", rect(zc - w / 2, 0, w, BOARD)))
        f.append(shape(f"block-2-{k}", "pallet", "body", 5 + PL, 0.55, "softwood", "pallet", rect(zc - w / 2, BOARD, w, BLOCK_H)))
    f.append(shape("deck", "pallet", "body", 5 + PL, 0.62, "softwood", "pallet", rect(-PWH, 0.1, 2 * PWH, 2 * BOARD)))
    for k, x in enumerate(BLOCK_XS):
        p.append(shape(f"cross-board-{k}", "pallet", "body", 5.122, 0.5, "softwood", "pallet", rect(x, -PWH, BLOCK_L, 2 * PWH), penMm=0.13))
    for k, (a, b) in enumerate(DECK_100):
        p.append(shape(f"deck-{k}", "pallet", "body", 5.144, 0.66, "softwood", "pallet", rect(0, a, PL, b - a), penMm=0.13))
    spacers_views(e, f, p)
    e.append(shape("wall-edge", "wall", "body", 4.5, 0.86, "aerated-concrete", "wall", rect(0, 0, WALL_T, WALL_H)))
    p.append(shape("wall-top", "wall", "body", 5 + WALL_H, 0.86, "aerated-concrete", "wall", rect(WALL_X, WALL_Z - WALL_HW, WALL_T, 2 * WALL_HW)))
    f.append(shape("wall-face", "wall", "body", 5 + WALL_X + WALL_T, 0.86, "aerated-concrete", "wall", wall_ring(*OPENING)))
    f.append(shape("wall-infill", "wall", "detail", 5 + WALL_X + WALL_T + 0.001, 0.7, "mortar", "wall", ring(WALL_Z - OPENING[2], OPENING[0], WALL_Z + OPENING[2], OPENING[1], WALL_Z - HB, CASING_Y, WALL_Z + HB, CASING_Y + H)))
    for k, y in enumerate((0.25, 1.0)):
        f.append(line(f"wall-bed-{k}", "wall", [(0.5, y), (1.5, y)], "wall", "aerated-concrete", z=5 + WALL_X + WALL_T + 0.002))
    for n in DAMPERS:
        se, sf = len(e), len(f)
        d = f"damper-{n}"
        x0, yb = D_ORIGIN[n]
        rc, ra, rm = reg("casing", n), reg("actuator", n), "mortar"
        e.append(blade_shape(n, "elevation", 5.195))
        e.append(shape(f"d{n}-casing", d, "body", 5.2, 0.8, "galvanised-steel", rc, rect(0, 0, L, H)))
        p.append(shape(f"d{n}-casing", d, "body", 5 + yb + H, 0.8, "galvanised-steel", rc, rect(x0, -HB, L, 2 * HB)))
        p.append(blade_shape(n, "plan", 5 + yb + H - 0.01))
        for name, x in (("rear", 0.0), ("front", L - t)):
            e.append(shape(f"d{n}-flange-{name}", d, "body", 5.23, 0.72, "galvanised-steel", rc, rect(x, -FL, t, H + 2 * FL)))
            p.append(shape(f"d{n}-flange-{name}", d, "body", 5 + yb + H + FL, 0.72, "galvanised-steel", rc, rect(x0 + x, -HB - FL, t, 2 * (HB + FL))))
        e.append(shape(f"d{n}-actuator", d, "body", 5.288, 0.4, "actuator-housing", ra, rect(0.375, 0.025, 0.09, 0.25)))
        p.append(shape(f"d{n}-actuator", d, "body", 5 + yb + 0.275, 0.4, "actuator-housing", ra, rect(x0 + 0.375, -0.288, 0.09, 0.088)))
        f.append(shape(f"d{n}-actuator", d, "body", 5 + x0 + 0.465, 0.4, "actuator-housing", ra, rect(-0.288, yb + 0.025, 0.088, 0.25)))
        e.append(shape(f"d{n}-release", d, "body", 5.24, 0.52, "actuator-housing", ra, rect(0.295, 0.19, 0.06, 0.08)))
        p.append(shape(f"d{n}-release", d, "body", 5 + yb + 0.27, 0.52, "actuator-housing", ra, rect(x0 + 0.295, -0.24, 0.06, 0.04)))
        f.append(shape(f"d{n}-release", d, "body", 5 + x0 + 0.355, 0.52, "actuator-housing", ra, rect(-0.24, yb + 0.19, 0.04, 0.08)))
        e.append(shape(f"d{n}-bearing-right", d, "detail", 5.21, 0.5, "galvanised-steel", rc, circle(XA, H / 2, 0.016), filled=False))
        e.append(line(f"d{n}-actuator-seam", d, [(0.375, 0.115), (0.465, 0.115)], ra, "actuator-housing", z=5.289))
        mr, ml, mt = MORTAR_RIGHT_100[n], MORTAR_LEFT_100[n], MORTAR_TOP_100[n]
        e.append(shape(f"d{n}-mortar-right", d, "body", 5.215, 0.88, "mortar", rm, poly(mr)))
        e.append(shape(f"d{n}-mortar-top", d, "body", 5 - min(q[1] for q in mt), 0.88, "mortar", rm, rect(min(q[0] for q in mt), H, max(q[0] for q in mt) - min(q[0] for q in mt), 0.015)))
        p.append(shape(f"d{n}-mortar-top", d, "body", 5 + yb + H + 0.015, 0.88, "mortar", rm, poly([(x0 + a, w) for a, w in mt])))
        p.append(shape(f"d{n}-mortar-right", d, "body", 5 + yb + max(q[1] for q in mr), 0.88, "mortar", rm, rect(x0 + min(q[0] for q in mr), -HB - 0.015, max(q[0] for q in mr) - min(q[0] for q in mr), 0.015)))
        p.append(shape(f"d{n}-mortar-left", d, "body", 5 + yb + max(q[1] for q in ml), 0.88, "mortar", rm, rect(x0 + min(q[0] for q in ml), HB, max(q[0] for q in ml) - min(q[0] for q in ml), 0.015)))
        f.append(blade_shape(n, "front", 5 + x0 + XA + BT / 2))
        f.append(shape(f"d{n}-flange-front", d, "body", 5 + x0 + L, 0.72, "galvanised-steel", rc, ring(-HB - FL, yb - FL, HB + FL, yb + H + FL, -ZI, yb + SH, ZI, yb + H - SH)))
        f.append(line(f"d{n}-casing-edge", d, [(-HB, yb), (HB, yb), (HB, yb + H), (-HB, yb + H)], rc, "galvanised-steel", z=5 + x0 + L + 0.001, closed=True))
        in_place(n, e[se:], f[sf:])
    return {"elevation": e, "front": f, "plan": p}


def geometry_200():
    """🖨 The 1:200 drawing: casings with 30 mm flanges, the actuator as one drive block, the mortar as a crust on the top, the pallet as deck and nine blocks, the wall as one plate with its opening."""
    e, f, p = [], [], []
    for k, x in enumerate(BLOCK_XS):
        e.append(shape(f"block-{k}-right", "pallet", "body", 5.4, 0.55, "softwood", "pallet", rect(x, 0, BLOCK_L, 0.1)))
    e.append(shape("deck", "pallet", "body", 5.4, 0.62, "softwood", "pallet", rect(0, 0.1, PL, 0.044)))
    for k, (zc, w) in enumerate(SKIDS):
        f.append(shape(f"leg-{k}", "pallet", "body", 5 + PL, 0.58, "softwood", "pallet", rect(zc - w / 2, 0, w, 0.1)))
    f.append(shape("deck", "pallet", "body", 5 + PL, 0.62, "softwood", "pallet", rect(-PWH, 0.1, 2 * PWH, 0.044)))
    p.append(shape("deck", "pallet", "body", 5.144, 0.66, "softwood", "pallet", rect(0, -PWH, PL, 2 * PWH)))
    spacers_views(e, f, p)
    e.append(shape("wall-edge", "wall", "body", 4.5, 0.86, "aerated-concrete", "wall", rect(0, 0, WALL_T, WALL_H)))
    p.append(shape("wall-top", "wall", "body", 5 + WALL_H, 0.86, "aerated-concrete", "wall", rect(WALL_X, WALL_Z - WALL_HW, WALL_T, 2 * WALL_HW)))
    f.append(shape("wall-face", "wall", "body", 5 + WALL_X + WALL_T, 0.86, "aerated-concrete", "wall", wall_ring(CASING_Y, CASING_Y + H, HB)))
    for n in DAMPERS:
        se, sf = len(e), len(f)
        d = f"damper-{n}"
        x0, yb = D_ORIGIN[n]
        rc, ra = reg("casing", n), reg("actuator", n)
        e.append(blade_shape(n, "elevation", 5.195))
        e.append(shape(f"d{n}-casing", d, "body", 5.2, 0.8, "galvanised-steel", [rc, "mortar"], rect(0, 0, L, H)))
        p.append(shape(f"d{n}-casing", d, "body", 5 + yb + H, 0.8, "galvanised-steel", rc, rect(x0, -HB, L, 2 * HB)))
        p.append(blade_shape(n, "plan", 5 + yb + H - 0.01))
        p.append(shape(f"d{n}-mortar-crust", d, "body", 5 + yb + H + 0.01, 0.9, "mortar", "mortar", rect(x0 + 0.07, -0.14, 0.2, 0.22)))
        for name, x in (("rear", 0.0), ("front", L - 0.03)):
            e.append(shape(f"d{n}-flange-{name}", d, "body", 5.23, 0.72, "galvanised-steel", rc, rect(x, -FL, 0.03, H + 2 * FL)))
            p.append(shape(f"d{n}-flange-{name}", d, "body", 5 + yb + H + FL, 0.72, "galvanised-steel", rc, rect(x0 + x, -HB - FL, 0.03, 2 * (HB + FL))))
        e.append(shape(f"d{n}-drive", d, "body", 5.29, 0.4, "actuator-housing", ra, rect(0.33, 0.025, 0.135, 0.25)))
        p.append(shape(f"d{n}-drive", d, "body", 5 + yb + 0.275, 0.4, "actuator-housing", ra, rect(x0 + 0.33, -0.29, 0.135, 0.09)))
        f.append(shape(f"d{n}-drive", d, "body", 5 + x0 + 0.465, 0.4, "actuator-housing", ra, rect(-0.29, yb + 0.025, 0.09, 0.25)))
        f.append(blade_shape(n, "front", 5 + x0 + XA + BT / 2))
        f.append(shape(f"d{n}-flange-front", d, "body", 5 + x0 + L, 0.72, "galvanised-steel", rc, ring(-HB - FL, yb - FL, HB + FL, yb + H + FL, -ZI, yb + SH, ZI, yb + H - SH)))
        in_place(n, e[se:], f[sf:])
    return {"elevation": e, "front": f, "plan": p}


BLK = {1: (0.0, 0.52, -0.03, 0.33, -0.23, 0.23), 2: (-0.02, 0.5, -0.03, 0.33, -0.23, 0.23), 3: (0.0, 0.5, -0.07, 0.33, -0.23, 0.23)}
BULGE = (0.27, 0.47, 0.0, 0.3, -0.305, -0.23)
SP500 = (0.425, 0.075, 0.18)
S5 = (0.1, 1.1)
MOUTH = (0.045, 0.255, 0.155)
WALL_500 = (WALL_T, CASING_Y - 0.07, CASING_Y + 0.33, 0.23)


def geometry_500():
    """🖨 The 1:500 drawing: three casings widened to their flange outline, each open in front on its recessed blade, with the drive bulge on the right, on the pallet as one slab, the wall as one plate with its opening."""
    e, f, p = [], [], []
    e.append(shape("pallet-slab", "pallet", "body", 5.4, 0.6, "softwood", "pallet", rect(0, 0, PL, PH)))
    f.append(shape("pallet-slab", "pallet", "body", 5 + PL, 0.6, "softwood", "pallet", rect(-PWH, 0, 2 * PWH, PH)))
    p.append(shape("pallet-slab", "pallet", "body", 5.144, 0.64, "softwood", "pallet", rect(0, -PWH, PL, 2 * PWH)))
    e.append(shape("wall-edge", "wall", "body", 4.5, 0.86, "aerated-concrete", "wall", rect(0, 0, WALL_500[0], WALL_H)))
    f.append(shape("wall-face", "wall", "body", 5 + WALL_X + WALL_500[0], 0.86, "aerated-concrete", "wall", wall_ring(*WALL_500[1:])))
    p.append(shape("wall-top", "wall", "body", 5 + WALL_H, 0.86, "aerated-concrete", "wall", rect(WALL_X, WALL_Z - WALL_HW, WALL_500[0], 2 * WALL_HW)))
    e.append(shape("spacer-slab", "spacers", "body", 5.18, 0.58, "softwood", "pallet", rect(S5[0], SP500[0] - SP_Y, S5[1] - S5[0], SP500[1])))
    f.append(shape("spacer-slab", "spacers", "body", 5 + S5[1], 0.58, "softwood", "pallet", rect(-SP500[2], SP500[0], 2 * SP500[2], SP500[1])))
    p.append(shape("spacer-slab", "spacers", "body", 5 + SP500[0] + SP500[1], 0.58, "softwood", "pallet", rect(S5[0], -SP500[2], S5[1] - S5[0], 2 * SP500[2])))
    for n in DAMPERS:
        se, sf = len(e), len(f)
        d = f"damper-{n}"
        x0, yb = D_ORIGIN[n]
        rc, ra = reg("casing", n), reg("actuator", n)
        e.append(blade_shape(n, "elevation", 5.195, BLADE_PROFILE_500, half=BLADE_500[2]))
        f.append(blade_shape(n, "front", 5 + x0 + XA, BLADE_PROFILE_500, half=BLADE_500[2]))
        p.append(blade_shape(n, "plan", 5 + yb + H - 0.01, BLADE_PROFILE_500, half=BLADE_500[2]))
        e.append(shape(f"d{n}-block", d, "body", 5.23, 0.78, "galvanised-steel", [rc, "mortar"], rect(BLK[n][0], BLK[n][2], BLK[n][1] - BLK[n][0], BLK[n][3] - BLK[n][2])))
        f.append(shape(f"d{n}-block", d, "body", 5 + x0 + L, 0.78, "galvanised-steel", [rc, "mortar"], ring(BLK[n][4], yb + BLK[n][2], BLK[n][5], yb + BLK[n][3], -MOUTH[2], yb + MOUTH[0], MOUTH[2], yb + MOUTH[1])))
        p.append(shape(f"d{n}-block", d, "body", 5 + yb + BLK[n][3], 0.78, "galvanised-steel", [rc, "mortar"], rect(x0 + BLK[n][0], BLK[n][4], BLK[n][1] - BLK[n][0], BLK[n][5] - BLK[n][4])))
        e.append(shape(f"d{n}-drive", d, "body", 5.305, 0.4, "actuator-housing", ra, rect(BULGE[0], BULGE[2], BULGE[1] - BULGE[0], BULGE[3] - BULGE[2])))
        f.append(shape(f"d{n}-drive", d, "body", 5 + x0 + BULGE[1], 0.4, "actuator-housing", ra, rect(BULGE[4], yb + BULGE[2], BULGE[5] - BULGE[4], BULGE[3] - BULGE[2])))
        p.append(shape(f"d{n}-drive", d, "body", 5 + yb + BULGE[3], 0.4, "actuator-housing", ra, rect(x0 + BULGE[0], BULGE[4], BULGE[1] - BULGE[0], BULGE[5] - BULGE[4])))
        in_place(n, e[se:], f[sf:])
    return {"elevation": e, "front": f, "plan": p}


def th(sid, region, **extra):
    """🌡 A thermal reference to a body solid."""
    return dict({"id": f"th-{sid}", "of": sid, "region": region}, **extra)


def mem(sid, bone):
    """🦴 A structure member reference to a body solid."""
    return {"id": f"member-{sid}", "of": sid, "member": bone, "part": "member"}


def marker(sid, bone, at, scale, material):
    """⚖ A centre-of-mass marker in the frame of its bone."""
    mr = max(0.02, FEATURE[scale] / 2)
    return {"id": sid, "kind": "ellipsoid", "bone": bone, "material": material, "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [r6(at[0]), r6(at[1]), r6(at[2])]}, "member": bone, "part": "mass"}


def skeleton(scale, flange_t, seat_half=HB + FL):
    """🦴 The joints and centres of mass every scale shares in kind: the seat of each damper on what carries it, the two axle bearings of each blade and one marker per bone with mass, each sized for its scale."""
    pad = max(FEATURE[scale], 0.008)
    j = max(FEATURE[scale], 0.02)
    out = []
    for n in DAMPERS:
        d, b = f"damper-{n}", f"blade-{n}"
        out.append(dict(lbox(f"joint-d{n}-seat", d, (0, L, -FL - pad / 2, -FL + pad / 2, -seat_half, seat_half), "softwood", 0.5, role="detail"), member=d, part="joint"))
        for name, w in (("right", -HB), ("left", HB)):
            out.append(dict(lbox(f"joint-d{n}-axle-{name}", d, (XA - j / 2, XA + j / 2, H / 2 - j / 2, H / 2 + j / 2, w - j / 2, w + j / 2), "galvanised-steel", 0.5, role="detail"), member=b, part="joint"))
        out.append(marker(f"mass-d{n}", d, (0.29, H / 2, -0.04), scale, "galvanised-steel"))
        out.append(marker(f"mass-blade-{n}", b, (0, 0, 0), scale, "calcium-silicate"))
    out.append(marker("mass-wall", "wall", (WALL_T / 2, 0.2, 0), scale, "aerated-concrete"))
    out.append(marker("mass-pallet", "pallet", (PL / 2, 0.08, 0), scale, "softwood"))
    out.append(marker("mass-spacers", "spacers", (PL / 2, SP_H / 2, -SP_Z), scale, "softwood"))
    return out


def outlet_patch(scale):
    """💨 The outlet patch of the supply-air emitter in the outflow opening of the damper that goes back into the wall."""
    pt = max(FEATURE[scale], 0.004)
    return dict(lbox("th-outlet-patch", "damper-3", (L - pt, L, H / 2 - 0.05, H / 2 + 0.05, -max(0.02, pt / 2), max(0.02, pt / 2)), "galvanised-steel", 0.5, role="detail"), region="casing-installed", tags=["supply-air"])


def flanges(n, t):
    """🖼 The two flange frames of a damper as rings of the 30 mm profile, t deep along the duct."""
    return [tube(f"d{n}-flange-{name}", f"damper-{n}", x, x + t, -FL, H + FL, HB + FL, FL, "galvanised-steel", 0.72) for name, x in (("rear", 0.0), ("front", L - t))]


def blade_solids(n, slender_axle=True):
    """🚪 The blade board and its axle in the frame of the blade bone (u up the closed blade, v across it, w along the axle)."""
    b = f"blade-{n}"
    return [lbox(f"d{n}-blade", b, (-BHH, BHH, -BT / 2, BT / 2, -BWH, BWH), "calcium-silicate", 0.9),
            {"id": f"d{n}-axle", "kind": "extrude", "bone": b, "material": "galvanised-steel", "role": "detail", "tone": 0.45, "plane": "xy", "profile": disc(0, 0, 0.006, 12), "from": -HB, "to": HB, "slender": True}]


def wall_plate(y0, y1, half, thick=WALL_T):
    """🧱 The wall section as one upright plate with its opening."""
    return {"id": "wall-plate", "kind": "extrude", "bone": "wall", "material": "aerated-concrete", "role": "body", "tone": 0.86, "plane": "yz",
            "profile": [[0, -WALL_HW], [WALL_H, -WALL_HW], [WALL_H, WALL_HW], [0, WALL_HW]],
            "holes": [[[r6(y0), -half], [r6(y0), half], [r6(y1), half], [r6(y1), -half]]], "from": 0, "to": thick}


def wall_infill():
    """🧱 The mortar infill between the opening of the blockwork and the casing, as a ring 50 mm wide."""
    return tube("wall-infill", "wall", 0, WALL_T, OPENING[0], OPENING[1], OPENING[2], OPENING[2] - HB, "mortar", 0.74)


def volume_50():
    """🧊 The 1:50 model: every part of the real stack."""
    body, thermal, structure = [], [], []
    for k, (zc, w) in enumerate(SKIDS):
        body.append(box(f"skid-{k}", "pallet", (0, 0, zc - w / 2), (PL, BOARD, zc + w / 2), "softwood", 0.62, cornerRadius=0.003))
        for i, x in enumerate(BLOCK_XS):
            if k == 0 and i == 1:
                body.append(prism("block-1-0", "pallet", "xy", CHIP, zc - w / 2, zc + w / 2, "softwood", 0.55))
            else:
                body.append(box(f"block-{i}-{k}", "pallet", (x, BOARD, zc - w / 2), (x + BLOCK_L, 0.1, zc + w / 2), "softwood", 0.55))
    for i, x in enumerate(BLOCK_XS):
        body.append(box(f"cross-board-{i}", "pallet", (x, 0.1, -PWH), (x + BLOCK_L, 0.122, PWH), "softwood", 0.66, cornerRadius=0.003))
    for k, (a, b) in enumerate(DECK):
        body.append(box(f"deck-{k}", "pallet", (0, 0.122, a), (PL, PH, b), "softwood", 0.62, cornerRadius=0.003))
    for name, zc in (("right", -SP_Z), ("left", SP_Z)):
        body.append(box(f"spacer-{name}", "spacers", (SP_X0, SP_Y, zc - SP_W / 2), (SP_X1, SP_Y + SP_H, zc + SP_W / 2), "softwood", 0.58, cornerRadius=0.003))
    for s in body:
        thermal.append(th(s["id"], "pallet"))
        structure.append(mem(s["id"], s["bone"]))
    course = [("0-right", 0, 0.25, -0.5, 0.1), ("0-left", 0, 0.25, 0.1, 0.5), ("1-right", 0.25, 0.5, -0.5, -0.15), ("1-left", 0.25, 0.5, -0.15, 0.5),
              ("2-right", 0.5, 0.75, -0.5, -0.25), ("2-left", 0.5, 0.75, 0.25, 0.5), ("3-right", 0.75, 0.9, -0.5, -0.25), ("3-left", 0.75, 0.9, 0.25, 0.5), ("lintel", 0.9, WALL_H, -0.5, 0.5)]
    wall = [lbox(f"wall-block-{name}", "wall", (0, WALL_T, y0, y1, z0, z1), "aerated-concrete", 0.86) for name, y0, y1, z0, z1 in course] + [wall_infill()]
    body += wall
    thermal += [th(s["id"], "wall") for s in wall]
    structure += [mem(s["id"], "wall") for s in wall]
    for n in DAMPERS:
        d = f"damper-{n}"
        rc, ra = reg("casing", n), reg("actuator", n)
        part = [tube(f"d{n}-casing", d, 0, L, 0, H, HB, SH, "galvanised-steel", 0.8)] + flanges(n, FT[50])
        structure += [mem(s["id"], d) for s in part]
        part.append(dict(prism(f"d{n}-stop-upper", d, "yz", stop_profile(True), XA - BT / 2 - STOP, XA - BT / 2, "galvanised-steel", 0.6, role="detail")))
        part.append(dict(prism(f"d{n}-stop-lower", d, "yz", stop_profile(False), XA + BT / 2, XA + BT / 2 + STOP, "galvanised-steel", 0.6, role="detail")))
        part.append(prism(f"d{n}-bearing-right", d, "xy", disc(XA, H / 2, BEARING_R), -HB - 0.01, -HB, "galvanised-steel", 0.5, role="detail"))
        part.append(prism(f"d{n}-bearing-left", d, "xy", disc(XA, H / 2, BEARING_R), HB, HB + 0.01, "galvanised-steel", 0.5, role="detail"))
        part.append(lbox(f"d{n}-bracket", d, BRACKET, "galvanised-steel", 0.7, role="detail"))
        part.append(lbox(f"d{n}-probe", d, (PROBE[0] - PROBE[4], PROBE[0] + PROBE[4], PROBE[1] - PROBE[4], PROBE[1] + PROBE[4], PROBE[2], PROBE[3]), "galvanised-steel", 0.45, role="detail", cornerRadius=0.004))
        part.append(lbox(f"d{n}-fusible-link", d, LINK, "brass", 0.3, role="detail"))
        thermal += [th(s["id"], rc) for s in part]
        drive = [lbox(f"d{n}-actuator", d, ACT, "actuator-housing", 0.4, cornerRadius=0.008),
                 prism(f"d{n}-hub", d, "xy", disc(HUB[0], HUB[1], HUB[2]), ACT[4] - 0.01, ACT[4], "actuator-housing", 0.6, role="detail"),
                 lbox(f"d{n}-release", d, REL, "actuator-housing", 0.52),
                 {"id": f"d{n}-cable", "kind": "capsule", "bone": d, "material": "cable-sheath", "role": "detail", "tone": 0.2, "p0": [CABLE[n][0][0], CABLE[n][0][1] - 0.006, CABLE_Z], "p1": [CABLE[n][1][0], CABLE[n][1][1], CABLE_Z], "r0": CABLE_R, "r1": CABLE_R}]
        thermal += [th(s["id"], ra) for s in drive]
        lumps = []
        for k, (tk, pts) in enumerate(MORTAR_TOP[n]):
            lumps.append(prism(f"d{n}-mortar-top-{k}", d, "zx", [(w, u) for u, w in pts], H, H + tk, "mortar", 0.88))
        for k, (tk, pts) in enumerate(MORTAR_RIGHT[n]):
            lumps.append(prism(f"d{n}-mortar-right-{k}", d, "xy", pts, -HB - tk, -HB, "mortar", 0.88))
        for k, (tk, pts) in enumerate(MORTAR_LEFT[n]):
            lumps.append(prism(f"d{n}-mortar-left-{k}", d, "xy", pts, HB, HB + tk, "mortar", 0.88))
        thermal += [th(s["id"], "mortar") for s in lumps]
        body += part + drive + lumps
        body.append(lbox(f"d{n}-type-plate", d, (PLATE[0], PLATE[1], PLATE[2], PLATE[3], -HB - 0.0005, -HB), "aluminium", 0.92, role="detail", texture=True, sheet=True))
        for k, (za, zb, y) in enumerate(TAPE.get(n, ())):
            body.append(lbox(f"d{n}-sealing-tape-{k}", d, (L, L + 0.002, y - 0.0045, y + 0.0045, za, zb), "sealing-tape", 0.3, role="detail", texture=True))
        blade = blade_solids(n)
        body += blade
        thermal += [th(s["id"], reg("blade", n)) for s in blade]
        structure.append(mem(f"d{n}-blade", f"blade-{n}"))
    thermal.append(outlet_patch(50))
    structure += skeleton(50, FT[50])
    return {"status": "authored", "denominator": 50, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[50]}


def volume_100():
    """🧊 The 1:100 model: closed deck, 22.5 mm flanges, actuator with its bracket as one box, one mortar remnant of 15 mm per face."""
    body, thermal, structure = [], [], []
    for k, (zc, w) in enumerate(SKIDS):
        body.append(box(f"skid-{k}", "pallet", (0, 0, zc - w / 2), (PL, BOARD, zc + w / 2), "softwood", 0.62))
        for i, x in enumerate(BLOCK_XS):
            body.append(box(f"block-{i}-{k}", "pallet", (x, BOARD, zc - w / 2), (x + BLOCK_L, 0.1, zc + w / 2), "softwood", 0.55))
    for i, x in enumerate(BLOCK_XS):
        body.append(box(f"cross-board-{i}", "pallet", (x, 0.1, -PWH), (x + BLOCK_L, 0.122, PWH), "softwood", 0.66))
    for k, (a, b) in enumerate(DECK_100):
        body.append(box(f"deck-{k}", "pallet", (0, 0.122, a), (PL, PH, b), "softwood", 0.62))
    for name, zc in (("right", -SP_Z), ("left", SP_Z)):
        body.append(box(f"spacer-{name}", "spacers", (SP_X0, SP_Y, zc - SP_W / 2), (SP_X1, SP_Y + SP_H, zc + SP_W / 2), "softwood", 0.58))
    for s in body:
        thermal.append(th(s["id"], "pallet"))
        structure.append(mem(s["id"], s["bone"]))
    wall = [wall_plate(*OPENING), wall_infill()]
    body += wall
    thermal += [th(s["id"], "wall") for s in wall]
    structure += [mem(s["id"], "wall") for s in wall]
    for n in DAMPERS:
        d = f"damper-{n}"
        rc, ra = reg("casing", n), reg("actuator", n)
        part = [tube(f"d{n}-casing", d, 0, L, 0, H, HB, SH, "galvanised-steel", 0.8)] + flanges(n, FT[100])
        structure += [mem(s["id"], d) for s in part]
        thermal += [th(s["id"], rc) for s in part]
        drive = [lbox(f"d{n}-actuator", d, (0.375, 0.465, 0.025, 0.275, -0.288, -0.2), "actuator-housing", 0.4), lbox(f"d{n}-release", d, (0.295, 0.355, 0.19, 0.27, -0.24, -0.2), "actuator-housing", 0.52)]
        thermal += [th(s["id"], ra) for s in drive]
        lumps = [prism(f"d{n}-mortar-top", d, "zx", [(w, u) for u, w in MORTAR_TOP_100[n]], H, H + 0.015, "mortar", 0.88),
                 prism(f"d{n}-mortar-right", d, "xy", MORTAR_RIGHT_100[n], -HB - 0.015, -HB, "mortar", 0.88),
                 prism(f"d{n}-mortar-left", d, "xy", MORTAR_LEFT_100[n], HB, HB + 0.015, "mortar", 0.88)]
        thermal += [th(s["id"], "mortar") for s in lumps]
        blade = blade_solids(n)
        thermal += [th(s["id"], reg("blade", n)) for s in blade]
        structure.append(mem(f"d{n}-blade", f"blade-{n}"))
        body += part + drive + lumps + blade
    thermal.append(outlet_patch(100))
    structure += skeleton(100, FT[100])
    return {"status": "authored", "denominator": 100, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[100]}


def volume_200():
    """🧊 The 1:200 model: deck slab on nine blocks, 30 mm flanges, one drive block per damper, the mortar as a declared crust sheet on the top."""
    body, thermal, structure = [], [], []
    for k, (zc, w) in enumerate(SKIDS):
        for i, x in enumerate(BLOCK_XS):
            body.append(box(f"block-{i}-{k}", "pallet", (x, 0, zc - w / 2), (x + BLOCK_L, 0.1, zc + w / 2), "softwood", 0.55))
    body.append(box("deck", "pallet", (0, 0.1, -PWH), (PL, PH, PWH), "softwood", 0.62))
    for name, zc in (("right", -SP_Z), ("left", SP_Z)):
        body.append(box(f"spacer-{name}", "spacers", (SP_X0, SP_Y, zc - SP_W / 2), (SP_X1, SP_Y + SP_H, zc + SP_W / 2), "softwood", 0.58))
    for s in body:
        thermal.append(th(s["id"], "pallet"))
        structure.append(mem(s["id"], s["bone"]))
    wall = [wall_plate(CASING_Y, CASING_Y + H, HB)]
    body += wall
    thermal += [th(s["id"], "wall") for s in wall]
    structure += [mem(s["id"], "wall") for s in wall]
    for n in DAMPERS:
        d = f"damper-{n}"
        rc, ra = reg("casing", n), reg("actuator", n)
        part = [tube(f"d{n}-casing", d, 0, L, 0, H, HB, SH, "galvanised-steel", 0.8)] + flanges(n, 0.03)
        structure += [mem(s["id"], d) for s in part]
        thermal += [th(s["id"], rc) for s in part]
        body += part
        body.append(lbox(f"d{n}-drive", d, (0.33, 0.465, 0.025, 0.275, -0.29, -0.2), "actuator-housing", 0.4))
        thermal.append(th(f"d{n}-drive", ra))
        body.append(lbox(f"d{n}-mortar-crust", d, (0.07, 0.27, H, H + 0.01, -0.14, 0.08), "mortar", 0.9, sheet=True))
        thermal.append(th(f"d{n}-mortar-crust", "mortar"))
        blade = blade_solids(n)
        body += blade
        thermal += [th(s["id"], reg("blade", n)) for s in blade]
        structure.append(mem(f"d{n}-blade", f"blade-{n}"))
    thermal.append(outlet_patch(200))
    structure += skeleton(200, 0.03)
    return {"status": "authored", "denominator": 200, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[200]}


def volume_500():
    """🧊 The 1:500 model: pallet slab, three open casings of 75 mm wall with their recessed blades and drive bulges, the spacers as one slab between the layers; the thermal and structure lists keep the casings at their true sheet."""
    body, thermal, structure = [], [], []
    body.append(box("pallet-slab", "pallet", (0, 0, -PWH), (PL, PH, PWH), "softwood", 0.6))
    body.append(box("spacer-slab", "spacers", (S5[0], SP500[0], -SP500[2]), (S5[1], SP500[0] + SP500[1], SP500[2]), "softwood", 0.58))
    for s in body:
        thermal.append(th(s["id"], "pallet"))
        structure.append(mem(s["id"], s["bone"]))
    wall = [wall_plate(*WALL_500[1:], thick=WALL_500[0])]
    body += wall
    thermal += [th(s["id"], "wall") for s in wall]
    structure += [mem(s["id"], "wall") for s in wall]
    for n in DAMPERS:
        d, b = f"damper-{n}", f"blade-{n}"
        rc, ra = reg("casing", n), reg("actuator", n)
        body.append({"id": f"d{n}-block", "kind": "extrude", "bone": d, "material": "galvanised-steel", "role": "body", "tone": 0.78, "plane": "yz",
                     "profile": [[BLK[n][2], BLK[n][4]], [BLK[n][3], BLK[n][4]], [BLK[n][3], BLK[n][5]], [BLK[n][2], BLK[n][5]]],
                     "holes": [[[MOUTH[0], -MOUTH[2]], [MOUTH[0], MOUTH[2]], [MOUTH[1], MOUTH[2]], [MOUTH[1], -MOUTH[2]]]], "from": BLK[n][0], "to": BLK[n][1]})
        body.append(lbox(f"d{n}-drive", d, BULGE, "actuator-housing", 0.4))
        body.append(lbox(f"d{n}-blade", b, (-BLADE_500[0], BLADE_500[0], -BLADE_500[1], BLADE_500[1], -BLADE_500[2], BLADE_500[2]), "calcium-silicate", 0.9))
        thermal.append(dict(tube(f"th-d{n}-casing", d, 0, L, -FL, H + FL, HB + FL, SH, "galvanised-steel", 0.8), region=rc))
        thermal.append(th(f"d{n}-drive", ra))
        thermal.append(dict(lbox(f"th-d{n}-blade", b, (-BHH, BHH, -BLADE_500[1], BLADE_500[1], -BWH, BWH), "calcium-silicate", 0.9), region=reg("blade", n)))
        thermal.append(dict(lbox(f"th-d{n}-mortar-crust", d, (0.06, 0.28, H + FL, H + FL + 0.01, -0.18, 0.18), "mortar", 0.9, sheet=True), region="mortar"))
        structure.append(dict(tube(f"member-d{n}-casing", d, 0, L, -FL, H + FL, HB + FL, SH, "galvanised-steel", 0.4), member=d, part="member"))
        structure.append(mem(f"d{n}-blade", b))
    thermal.append(outlet_patch(500))
    structure += skeleton(500, 0.075)
    return {"status": "authored", "denominator": 500, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[500]}


exec(open(os.path.join(HERE, "author-texts.py"), encoding="utf8").read())

PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
        100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25},
        500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES_50 = [
    {"id": "end-grain", "title": T("Sawn end grain of the softwood boards and battens", "Gesägtes Hirnholz der Nadelholzbretter und Latten"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1},
    {"id": "mortar", "title": T("Mortar remnants of the old wall opening", "Mörtelreste der alten Wandöffnung"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.4, "penMm": 0.1},
]


def representation(scale, geometry):
    """🖨 The authored representation of one scale."""
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale],
            "hatches": HATCHES_50 if scale == 50 else [], "geometry": geometry, "decisions": DECISIONS_2D[scale]}


def layer(lid, en, de, kind, material, t, k, rho, c, src="literature", ref="en-iso-10456"):
    """🧶 One thermal layer from thickness, conductivity, density and specific heat."""
    return {"id": lid, "title": T(en, de), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": r6(t / k), "heatCapacityJM2K": round(t * rho * c, 1), "source": src, "reference": ref}


def region(rid, en, de, model, material, length, geometry, layers, extra, src="authored-estimate", ref="fire-damper-catalogues"):
    """🔥 One thermal region with its area from AREA and its heat capacity from its layers."""
    out = {"id": rid, "title": T(en, de), "kind": "surface", "model": model, "material": material, "areaM2": AREA[rid], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.2,
           "layers": layers, "heatCapacityJM2K": round(sum(l["heatCapacityJM2K"] for l in layers), 1), "source": src, "reference": ref}
    out.update(extra)
    return out


CIRCUIT = {"key": "airflow", "rows": [{"v": 0.5, "supplyTempC": SUPPLY_C, "returnTempC": 29.9}, {"v": 1, "supplyTempC": SUPPLY_C, "returnTempC": 29.9}]}
SHEET_LAYER = lambda: layer("sheet", "Galvanised sheet steel 1.25 mm", "Verzinktes Stahlblech 1,25 mm", "metal", "galvanised-steel", SH, 50, 7850, 460, ref="en-10346")
BOARD_LAYER = lambda: layer("board", "Calcium-silicate board, half thickness 20 mm", "Kalziumsilikatplatte, halbe Dicke 20 mm", "masonry", "calcium-silicate", BT / 2, 0.18, 900, 920, ref="en-iso-10456")
HOUSING_LAYER = lambda: layer("housing", "Die-cast aluminium housing 3 mm", "Aluminium-Druckgussgehäuse 3 mm", "metal", "actuator-housing", 0.003, 120, 2700, 900, ref="incropera-2018")

THERMAL = {
    "minimumAirPassageM": 0.00375,
    "environment": {"airTempC": ROOM_C, "meanRadiantTempC": ROOM_C, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "airflow", "title": T("Supply air through the reinstalled damper", "Zuluft durch die wieder eingebaute Klappe"), "levels": [
            {"v": 0, "title": T("No flow: stored, or blade closed", "Kein Luftstrom: gelagert oder Klappenblatt geschlossen")},
            {"v": 0.5, "title": T("Half flow, 810 m3/h at 30 degC", "Halber Strom, 810 m3/h bei 30 °C")},
            {"v": 1, "title": T("Design flow, 1620 m3/h at 30 degC (3.75 m/s in the duct)", "Auslegungsstrom, 1620 m3/h bei 30 °C (3,75 m/s im Kanal)")}]},
        {"id": "hold", "title": T("Supply voltage of the spring-return actuator", "Versorgungsspannung des Federrücklaufantriebs"), "levels": [
            {"v": 0, "title": T("De-energised: the spring holds the blade closed", "Spannungslos: die Feder hält das Klappenblatt geschlossen")},
            {"v": 1, "title": T("Energised: the motor holds the blade open against the spring, about 3 W", "Unter Spannung: der Motor hält das Klappenblatt gegen die Feder offen, etwa 3 W")}]},
    ],
    "regions": [
        region("casing-installed", "Casing, flanges, stops and release probe of the reinstalled damper", "Gehäuse, Flansche, Anschläge und Auslösefühler der wieder eingebauten Klappe", "hydronic", "galvanised-steel", 0.3, "vertical-plate", [SHEET_LAYER()],
               {"hydronic": dict(CIRCUIT, flowPosition=0.5, filmM2KW=0.06), "ratedPowerW": 0, "ratedPowerBasis": "passive"}),
        region("blade-installed", "Calcium-silicate blade of the reinstalled damper", "Kalziumsilikat-Klappenblatt der wieder eingebauten Klappe", "hydronic", "calcium-silicate", 0.29, "vertical-plate", [BOARD_LAYER()],
               {"hydronic": dict(CIRCUIT, flowPosition=0.4, filmM2KW=0.05)}, src="literature", ref="en-iso-10456"),
        region("casings-stored", "Casings, flanges and stops of the two dampers that stay on the pallet", "Gehäuse, Flansche und Anschläge der zwei Klappen, die auf der Palette bleiben", "passive", "galvanised-steel", 0.3, "vertical-plate", [SHEET_LAYER()], {}),
        region("blades-stored", "Calcium-silicate blades of the two dampers that stay on the pallet", "Kalziumsilikat-Klappenblätter der zwei Klappen, die auf der Palette bleiben", "passive", "calcium-silicate", 0.29, "vertical-plate", [BOARD_LAYER()], {}, src="literature", ref="en-iso-10456"),
        region("actuator-installed", "Spring-return actuator, thermal release and cable stub of the reinstalled damper", "Federrücklaufantrieb, thermische Auslöseeinrichtung und Kabelrest der wieder eingebauten Klappe", "operating", "actuator-housing", 0.25, "vertical-plate", [HOUSING_LAYER()],
               {"operating": {"key": "hold", "heatW": HOLD_W}, "ratedPowerW": RATED_W, "ratedPowerBasis": "electrical-input"}),
        region("actuators-stored", "Actuators, releases and cable stubs of the two dampers that stay on the pallet", "Antriebe, Auslöseeinrichtungen und Kabelreste der zwei Klappen, die auf der Palette bleiben", "passive", "actuator-housing", 0.25, "vertical-plate", [HOUSING_LAYER()],
               {"ratedPowerW": 2 * RATED_W, "ratedPowerBasis": "electrical-input"}),
        region("mortar", "Mortar remnants on the casings", "Mörtelreste auf den Gehäusen", "passive", "mortar", 0.15, "vertical-plate",
               [layer("crust", "Cement-lime mortar crust 11 mm", "Kalkzementmörtelkruste 11 mm", "masonry", "mortar", 0.011, 0.87, 1900, 1000)], {}, src="literature", ref="en-iso-10456"),
        region("pallet", "Softwood pallet and the two spacer battens", "Nadelholzpalette und die zwei Abstandslatten", "passive", "softwood", 0.1, "horizontal-plate-up",
               [layer("timber", "Softwood, thermally active 20 mm", "Nadelholz, thermisch wirksam 20 mm", "timber", "softwood", 0.02, 0.13, 480, 1600, ref="en-338")], {}, src="literature", ref="en-13698-1"),
        region("wall", "Wall section of aerated-concrete blocks with its mortared opening", "Wandstück aus Porenbetonsteinen mit seiner vermörtelten Öffnung", "passive", "aerated-concrete", 1.0, "vertical-plate",
               [layer("blockwork", "Aerated concrete, half wall 100 mm", "Porenbeton, halbe Wand 100 mm", "masonry", "aerated-concrete", WALL_T / 2, 0.14, 550, 1000)], {}, src="literature", ref="en-iso-10456"),
    ],
    "emitters": [
        {"id": "supply-air", "kind": "vent", "title": T("Supply air leaving the reinstalled damper", "Zuluft am Austritt der wieder eingebauten Klappe"), "anchor": "outlet", "directionDeg": 0, "diameterM": 0.39, "operatingKey": "airflow", "volumeFlowM3S": FLOW_M3S, "temperatureRiseK": SUPPLY_C - ROOM_C, "source": "authored-estimate", "reference": "recknagel-2019"},
    ],
    "assumptions": THERMAL_ASSUMPTIONS,
}

STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "assumptions": STRUCTURE_ASSUMPTIONS, "clinical": False}


def tags():
    """🏷 The tag objects: titles of existing ids from the ticket's tags.json, handwritten titles for the new ids."""
    known = json.load(open(os.path.join(TICKET, "tags.json"), encoding="utf8"))
    return [{"id": t, "title": known[t] if t in known else NEW_TAGS[t]} for t in TAG_IDS]


def binding(regions):
    """🌬 The region binding of a pose: everything indoors and unlit; the pallet stands on the floor."""
    out = {}
    for r in regions:
        out[r] = {"exposedFraction": 0.93, "sunlitFraction": 0, "contact": {"fraction": 0.07, "tempC": ROOM_C}} if r in ("pallet", "wall") else {"exposedFraction": 1, "sunlitFraction": 0}
    return out


def document():
    """📄 The whole asset document."""
    regions = [r["id"] for r in THERMAL["regions"]]
    bones = [
        {"id": "yard", "parent": None, "title": T("Hall floor frame (massless, fixed root)", "Hallenboden-Bezug (masselos, feste Wurzel)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "fixed"}},
        {"id": "pallet", "parent": "yard", "title": T("Used wooden flat pallet 1200 x 800 x 144 mm with one fork-damaged block", "Gebrauchte Holz-Flachpalette 1200 x 800 x 144 mm mit einem vom Stapler beschädigten Klotz"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": PL, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_PALLET), "comX": PL / 2, "comY": 0.08, "distribution": "uniform", "source": "literature", "reference": "en-13698-1"},
         "section": {"areaM2": r6(SEC_DECK_A), "secondMomentM4": float(f"{SEC_DECK_I:.4e}"), "extremeFibreM": BOARD / 2, "material": "softwood", "title": T("Five deck boards 22 mm, 635 mm wide together", "Fünf Deckbretter 22 mm, zusammen 635 mm breit")}},
        {"id": "spacers", "parent": "pallet", "title": T("Two spacer battens 60 x 40 x 1060 mm between the layers (stay on the lower dampers)", "Zwei Abstandslatten 60 x 40 x 1060 mm zwischen den Lagen (bleiben auf den unteren Klappen liegen)"), "x": 0, "y": SP_Y, "angleDeg": 0, "lengthM": SP_X1, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_SPACERS), "comX": PL / 2, "comY": SP_H / 2, "distribution": "uniform", "source": "literature", "reference": "en-338"},
         "section": {"areaM2": r6(2 * SP_W * SP_H), "secondMomentM4": float(f"{2 * SP_W * SP_H ** 3 / 12:.4e}"), "extremeFibreM": SP_H / 2, "material": "softwood", "title": T("Two battens 60 x 40 mm", "Zwei Latten 60 x 40 mm")}},
        {"id": "wall", "parent": "yard", "title": T("Section of a solid wall, aerated-concrete blocks 200 mm thick, 1.00 x 1.15 m, with a mortared opening 400 x 300 mm", "Stück einer Massivwand, Porenbetonsteine 200 mm dick, 1,00 x 1,15 m, mit einer vermörtelten Öffnung 400 x 300 mm"), "x": WALL_X, "y": 0, "z": WALL_Z, "angleDeg": 0, "lengthM": WALL_T, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_WALL), "comX": WALL_T / 2, "comY": 0.56, "distribution": "uniform", "source": "authored-estimate", "reference": "en-771-4"},
         "section": {"areaM2": 2 * WALL_HW * WALL_T, "secondMomentM4": float(f"{2 * WALL_HW * WALL_T ** 3 / 12:.4e}"), "extremeFibreM": WALL_T / 2, "material": "aerated-concrete", "title": T("Wall 1000 x 200 mm", "Wand 1000 x 200 mm")}},
        {"id": "lateral", "parent": "yard", "title": T("Sideways direction of the hall (massless)", "Querrichtung der Halle (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "abductionDeg": 90, "lengthM": 0.01, "joint": {"type": "fixed"}},
        {"id": "aside", "parent": "lateral", "title": T("Way of the upper damper sideways to the wall section (massless)", "Weg der oberen Klappe seitwärts zum Wandstück (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "abductionDeg": -90, "lengthM": 0.01, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 3.0}},
        {"id": "travel", "parent": "aside", "title": T("Way of the upper damper along the duct axis into the wall section (massless)", "Weg der oberen Klappe entlang der Kanalachse in das Wandstück (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 3.0}},
        {"id": "carrier", "parent": "travel", "title": T("Lifting height of the upper damper (massless)", "Hubhöhe der oberen Klappe (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.5, "maxM": 3.0}},
    ]
    place = {1: ("pallet", T("Lower rear damper", "Untere hintere Klappe")), 2: ("pallet", T("Lower front damper", "Untere vordere Klappe")), 3: ("carrier", T("Upper damper, the one that is lifted off and reinstalled", "Obere Klappe, die abgehoben und wieder eingebaut wird"))}
    for n in DAMPERS:
        parent, name = place[n]
        x0, yb = D_ORIGIN[n]
        bones.append({"id": f"damper-{n}", "parent": parent, "title": T(f"{name['en']}: casing 400 x 300 x 500 mm with two flange frames, blade stops, actuator, thermal release and mortar remnants", f"{name['de']}: Gehäuse 400 x 300 x 500 mm mit zwei Flanschrahmen, Blattanschlägen, Antrieb, thermischer Auslösung und Mörtelresten"),
                      "x": x0, "y": yb, "angleDeg": 0, "lengthM": L, "joint": {"type": "fixed"},
                      "mass": {"kg": r6(M_DAMPER[n]), "comX": 0.29, "comY": H / 2, "distribution": "uniform", "source": "authored-estimate", "reference": "fire-damper-catalogues"},
                      "section": {"areaM2": r6(SEC_CASE_A), "secondMomentM4": float(f"{SEC_CASE_I:.4e}"), "extremeFibreM": H / 2, "material": "galvanised-steel", "title": T("Thin-walled box 400 x 300 x 1.25 mm", "Dünnwandiger Kasten 400 x 300 x 1,25 mm")}})
        bones.append({"id": f"blade-{n}", "parent": f"damper-{n}", "title": T(f"Blade of the {name['en'].lower()}: calcium-silicate board 390 x 290 x 40 mm on its axle, closed at rest, opens by a quarter turn", f"Klappenblatt ({name['de']}): Kalziumsilikatplatte 390 x 290 x 40 mm auf ihrer Achse, in Ruhe geschlossen, öffnet um eine Vierteldrehung"),
                      "x": XA, "y": H / 2, "angleDeg": 90, "lengthM": BHH, "joint": {"type": "revolute", "minDeg": -90, "maxDeg": 0},
                      "mass": {"kg": r6(M_BLADE), "comX": 0, "comY": 0, "distribution": "point", "source": "authored-estimate", "reference": "fire-damper-catalogues"},
                      "section": {"areaM2": r6(SEC_BLADE_A), "secondMomentM4": float(f"{SEC_BLADE_I:.4e}"), "extremeFibreM": BT / 2, "material": "calcium-silicate", "title": T("Board 390 x 40 mm", "Platte 390 x 40 mm")}})
    anchors, feet = [], []
    for i, x in enumerate(BLOCK_XS):
        for k, (zc, w) in enumerate(SKIDS):
            aid = f"foot-{i}-{k}"
            feet.append(aid)
            anchors.append({"id": aid, "bone": "pallet", "x": r6(x + BLOCK_L / 2), "y": 0, "z": zc, "kind": "contact", "support": "contact", "footprintLengthM": BLOCK_L, "footprintWidthM": w, "frictionCoefficient": 0.5,
                            "title": T(f"Skid under block {i + 1} of row {k + 1} on the hall floor", f"Kufe unter Klotz {i + 1} der Reihe {k + 1} auf dem Hallenboden")})
    for name, zc, en, de in (("right", -0.4, "right", "rechten"), ("left", 0.4, "left", "linken")):
        feet.append(f"wall-foot-{name}")
        anchors.append({"id": f"wall-foot-{name}", "bone": "wall", "x": WALL_T / 2, "y": 0, "z": zc, "kind": "contact", "support": "contact", "footprintLengthM": WALL_T, "footprintWidthM": 0.2, "frictionCoefficient": 0.6,
                        "title": T(f"Foot of the wall section on the hall floor, {en} end", f"Fuß des Wandstücks auf dem Hallenboden, am {de} Ende")})
    hands = ["hand-rear", "hand-front"]
    anchors.append({"id": "hand-rear", "bone": "damper-3", "x": 0.006, "y": H + FL, "z": 0, "kind": "support", "support": "pin", "title": T("Top of the rear flange, where the first fitter grips", "Oberkante des hinteren Flanschs, an der der erste Monteur greift")})
    anchors.append({"id": "hand-front", "bone": "damper-3", "x": L - 0.006, "y": H + FL, "z": 0, "kind": "support", "support": "pin", "title": T("Top of the front flange, where the second fitter grips", "Oberkante des vorderen Flanschs, an der der zweite Monteur greift")})
    bed = ["wall-bed-rear", "wall-bed-front"]
    anchors.append({"id": "wall-bed-rear", "bone": "damper-3", "x": 0.07, "y": 0, "z": 0, "kind": "support", "support": "pin", "title": T("Mortar bed under the casing at the rear wall face", "Mörtelbett unter dem Gehäuse an der hinteren Wandfläche")})
    anchors.append({"id": "wall-bed-front", "bone": "damper-3", "x": 0.27, "y": 0, "z": 0, "kind": "support", "support": "pin", "title": T("Mortar bed under the casing at the front wall face", "Mörtelbett unter dem Gehäuse an der vorderen Wandfläche")})
    anchors.append({"id": "outlet", "bone": "damper-3", "x": L, "y": H / 2, "z": 0, "kind": "emitter", "title": T("Centre of the outflow opening", "Mitte der Austrittsöffnung")})
    anchors.append({"id": "duct-rear", "bone": "damper-3", "x": 0, "y": H / 2, "z": 0, "kind": "load", "title": T("Rear flange, where the duct from the fan is connected", "Hinterer Flansch, an dem der Kanal vom Ventilator anschließt")})
    anchors.append({"id": "duct-front", "bone": "damper-3", "x": L, "y": H / 2, "z": 0, "kind": "load", "title": T("Front flange, where the duct to the rooms is connected", "Vorderer Flansch, an dem der Kanal zu den Räumen anschließt")})
    anchors.append({"id": "blade-centre", "bone": "blade-3", "x": 0, "y": 0, "z": 0, "kind": "load", "title": T("Centre of the blade on its axle", "Mitte des Klappenblatts auf seiner Achse")})
    wall = {"aside": {"dx": ASIDE}, "travel": {"dx": TRAVEL}, "carrier": {"dy": r6(RISE)}}
    ducts = [
        {"id": "duct-rear", "kind": "imposed", "title": T(f"Flexible duct connection on the rear flange, {DUCT_N:.0f} N", f"Elastischer Kanalanschluss am hinteren Flansch, {DUCT_N:.0f} N"), "anchor": "duct-rear", "fxN": 0, "fyN": -DUCT_N, "source": "authored-estimate"},
        {"id": "duct-front", "kind": "imposed", "title": T(f"Flexible duct connection on the front flange, {DUCT_N:.0f} N", f"Elastischer Kanalanschluss am vorderen Flansch, {DUCT_N:.0f} N"), "anchor": "duct-front", "fxN": 0, "fyN": -DUCT_N, "source": "authored-estimate"},
    ]
    pressure = {"id": "fan-pressure", "kind": "imposed", "title": T(f"Fan pressure of {FAN_PA:.0f} Pa on the closed blade, {PRESSURE_N:.0f} N along the duct", f"Ventilatordruck von {FAN_PA:.0f} Pa auf das geschlossene Klappenblatt, {PRESSURE_N:.0f} N in Kanalrichtung"), "anchor": "blade-centre", "fxN": PRESSURE_N, "fyN": 0, "source": "authored-estimate", "reference": "recknagel-2019"}
    bind = lambda flow, hold: {"operating": {"airflow": flow, "hold": hold}, "regions": binding(regions), "emitters": {"supply-air": flow}}
    poses = POSES(feet, hands, bed, wall, ducts, pressure, bind)
    clips = CLIPS(feet, hands, bed)
    asset = {
        "id": SLUG, "category": "components", "title": T("Used Fire Dampers", "Gebrauchte Brandschutzklappen"), "summary": SUMMARY,
        "tags": tags(), "provenance": PROVENANCE,
        "dimensions": {"heightM": WALL_H, "widthM": PL, "depthM": r6(PWH + WALL_Z + WALL_HW), "massKg": r6(M_TOTAL)},
        "materials": MATERIALS, "rig": {"kind": "mechanical", "root": "yard", "bones": bones},
        "volumes": {"50": volume_50(), "100": volume_100(), "200": volume_200(), "500": volume_500()},
        "anchors": anchors,
        "representations": {"50": representation(50, geometry_50()), "100": representation(100, geometry_100()), "200": representation(200, geometry_200()), "500": representation(500, geometry_500())},
        "symbols": [], "poses": poses, "clips": clips, "thermal": THERMAL, "structure": STRUCTURE,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


if __name__ == "__main__":
    doc = document()
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf8") as fh:
        json.dump(doc, fh, ensure_ascii=False, indent=1)
        fh.write("\n")
    print(f"[DEBUG] case {M_CASE:.2f} kg " + ", ".join(f"{k} {m:.2f}" for k, m in M_CASE_PARTS.items()))
    print(f"[DEBUG] mortar {M_MORTAR}; blade {M_BLADE:.2f} kg; dampers {[round(M_DAMPER[n] + M_BLADE, 2) for n in DAMPERS]}")
    print(f"[DEBUG] pallet {M_PALLET:.2f} kg; spacers {M_SPACERS:.2f} kg; total {M_TOTAL:.2f} kg")
    print(f"[DEBUG] case A {SEC_CASE_A:.5f} I {SEC_CASE_I:.4e}; blade A {SEC_BLADE_A:.5f} I {SEC_BLADE_I:.4e}")
