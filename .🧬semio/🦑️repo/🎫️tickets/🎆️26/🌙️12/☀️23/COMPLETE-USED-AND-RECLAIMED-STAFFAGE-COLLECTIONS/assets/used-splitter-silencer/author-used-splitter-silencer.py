"""🔇 Authoritative generator of the used splitter silencer: every hand-chosen number of the 1.0 x 0.8 x 1.25 m rectangular duct silencer with four 200 mm mineral-wool splitters on its two bearers, drawn in 2D and modelled in 3D scale by scale, written to 🔣️.json next to this file."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
TICKET = os.path.dirname(os.path.dirname(HERE))
SLUG = "used-splitter-silencer"


def T(en, de):
    """🗣 A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """✂ A number rounded to the micrometre."""
    return round(v + 0.0, 6)


L = 1.25
Y0 = 0.10
HALF = 0.50
HC = 0.80
SHEET = 0.001
FL = 0.03
FL_T = {50: 0.012, 100: 0.0225, 200: 0.03}
YS = Y0 + SHEET
HS = HC - 2 * SHEET
SPL_Z = (-0.375, -0.125, 0.125, 0.375)
SPL_HALF = 0.10
FRAME = 0.02
CHAMFER = 0.015
PERF = 0.00075
FLEECE = 0.0004
WOOL_HALF = SPL_HALF - PERF - FLEECE
BEARER_XS = (0.30, 0.95)
BEARER_S, BEARER_HALF = 0.10, 0.60
LUG_XS = (0.20, 1.05)
LUG_Z = 0.40
LUG_T, LUG_R, LUG_HOLE, LUG_BASE = 0.008, 0.03, 0.011, 0.02
TOP = Y0 + HC + LUG_BASE + LUG_R
ORIGIN = {"floor": (0.0, 0.0), "bearers": (0.0, 0.0), "casing": (0.0, Y0), "splitter-1": (0.0, YS), "splitter-2": (0.0, YS), "splitter-3": (0.0, YS), "splitter-4": (0.0, YS)}
SPLITTERS = [(k + 1, f"splitter-{k + 1}", z) for k, z in enumerate(SPL_Z)]
TYPIFIED_Z = (-0.404, -0.135, 0.135, 0.404)
TYPIFIED_HALF = 0.095

STEEL = 7850.0
WOOL_RHO = 60.0
PERF_OPEN = 0.326
M_CASING_PARTS = {
    "shell": 2 * (2 * HALF + HC) * L * SHEET * STEEL,
    "flanges": 2 * 2 * (2 * HALF + FL + HC + FL) * 0.95 + 8 * 0.11,
    "lugs": 4 * (2 * LUG_R * (LUG_BASE + LUG_R) * LUG_T * STEEL * 0.85),
    "type-plate": 0.02,
}
M_CASING = sum(M_CASING_PARTS.values())
M_SPL_PARTS = {
    "frame": 2 * (L + HS) * (2 * SPL_HALF + 2 * FRAME) * SHEET * STEEL,
    "wool": (L - 2 * FRAME) * (HS - 2 * FRAME) * 2 * WOOL_HALF * WOOL_RHO,
    "perforated": 2 * (L - 2 * FRAME) * (HS - 2 * FRAME) * PERF * STEEL * (1 - PERF_OPEN),
    "fleece": 2 * (L - 2 * FRAME) * (HS - 2 * FRAME) * 0.05,
}
M_SPL = sum(M_SPL_PARTS.values())
M_BEARER = len(BEARER_XS) * BEARER_S * BEARER_S * 2 * BEARER_HALF * 450.0
M_SILENCER = M_CASING + 4 * M_SPL
M_TOTAL = M_SILENCER + M_BEARER

SEC_CASING_A = 2 * (2 * HALF + HC) * SHEET
SEC_CASING_I = 2 * (2 * HALF * SHEET * (HC / 2) ** 2) + 2 * (SHEET * HC ** 3 / 12)
SEC_SPL_A = 2 * PERF * (HS - 2 * FRAME) * (1 - PERF_OPEN) + 2 * (2 * SPL_HALF + 2 * FRAME) * SHEET
SEC_SPL_I = 2 * PERF * (HS - 2 * FRAME) ** 3 / 12 * (1 - PERF_OPEN) + 2 * (2 * SPL_HALF + 2 * FRAME) * SHEET * (HS / 2 - FRAME / 2) ** 2

FLOW_M3S = 1.2
SUPPLY_C, ROOM_C = 32.0, 15.0
GAP_AREA = (2 * HALF - 4 * 2 * SPL_HALF) * HS
DRAG_N = 45.0
HANDS_N = 60.0
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
AREA = {"casing": 9.6, "splitter-frames": 3.8, "perforated-faces": 7.34, "wool": 10.4, "bearers": 1.0}


def loc(bone, x, y):
    """📍 World side-elevation coordinates as local coordinates of a bone."""
    ox, oy = ORIGIN[bone]
    return r6(x - ox), r6(y - oy)


def box(sid, bone, lo, hi, material, tone, role="body", **extra):
    """🧊 A box solid from world bounds (x0, y0, z0) and (x1, y1, z1) in the rest frame of its bone."""
    ox, oy = ORIGIN[bone]
    s = {"id": sid, "kind": "box", "bone": bone, "material": material, "role": role, "tone": tone,
         "size": [r6(hi[0] - lo[0]), r6(hi[1] - lo[1]), r6(hi[2] - lo[2])],
         "transform": {"translation": [r6((lo[0] + hi[0]) / 2 - ox), r6((lo[1] + hi[1]) / 2 - oy), r6((lo[2] + hi[2]) / 2)]}}
    s.update(extra)
    return s


def tube(sid, bone, x0, x1, ylo, yhi, zhalf, wall, material, tone, **extra):
    """📦 A rectangular tube along the bone: outer section ylo..yhi by plus and minus zhalf with a wall, pushed from x0 to x1."""
    oy = ORIGIN[bone][1]
    a, b = r6(ylo - oy), r6(yhi - oy)
    s = {"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": "body", "tone": tone, "plane": "yz",
         "profile": [[a, -zhalf], [b, -zhalf], [b, zhalf], [a, zhalf]],
         "holes": [[[r6(a + wall), r6(-zhalf + wall)], [r6(a + wall), r6(zhalf - wall)], [r6(b - wall), r6(zhalf - wall)], [r6(b - wall), r6(-zhalf + wall)]]],
         "from": r6(x0), "to": r6(x1)}
    s.update(extra)
    return s


def lug_outline(xc, n=12):
    """🪝 The outline of a lifting lug in the casing frame: a 60 mm base with a half-round head."""
    yb = HC
    pts = [[r6(xc - LUG_R), yb], [r6(xc + LUG_R), yb]]
    for k in range(n + 1):
        a = math.pi * k / n
        pts.append([r6(xc + LUG_R * math.cos(a)), r6(yb + LUG_BASE + LUG_R * math.sin(a))])
    return pts


def circle_points(cx, cy, r, n=16):
    """⭕ A regular polygon standing for a circle."""
    return [[r6(cx + r * math.cos(2 * math.pi * k / n)), r6(cy + r * math.sin(2 * math.pi * k / n))] for k in range(n)]


def post_profile(zc, x0, x1, nose):
    """🔺 The plan profile (w, u) of a splitter end post with its two chamfered inflow or outflow edges."""
    a, b = zc - SPL_HALF, zc + SPL_HALF
    if nose == "rear":
        return [[r6(a + CHAMFER), x0], [a, r6(x0 + CHAMFER)], [a, x1], [b, x1], [b, r6(x0 + CHAMFER)], [r6(b - CHAMFER), x0]]
    return [[a, x0], [a, r6(x1 - CHAMFER)], [r6(a + CHAMFER), x1], [r6(b - CHAMFER), x1], [b, r6(x1 - CHAMFER)], [b, x0]]


TAPE = ((-0.42, -0.10, Y0 + HC + 0.016), (0.18, 0.47, Y0 + HC + 0.013), (-0.30, 0.05, Y0 - 0.016))
TEAR = [(0.87, 0.30), (0.96, 0.26), (1.07, 0.31), (1.13, 0.40), (1.09, 0.50), (1.11, 0.58), (1.00, 0.61), (0.92, 0.55), (0.86, 0.46)]
TEAR_100 = [(0.87, 0.30), (1.07, 0.28), (1.13, 0.42), (1.08, 0.59), (0.90, 0.57)]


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


def rect(x, y, w, h):
    """▭ Rectangle geometry."""
    return {"kind": "rect", "x": r6(x), "y": r6(y), "w": r6(w), "h": r6(h)}


def poly(points, closed=True):
    """🔷 Polygon or polyline geometry."""
    return {"kind": "poly", "closed": closed, "points": [[r6(a), r6(b)] for a, b in points]}


def ring(x0, y0, x1, y1, a0, b0, a1, b1):
    """🖼 A rectangular frame as a path: outer rectangle and the opening as a hole."""
    return {"kind": "path", "d": f"M {r6(x0)} {r6(y0)} L {r6(x1)} {r6(y0)} L {r6(x1)} {r6(y1)} L {r6(x0)} {r6(y1)} Z M {r6(a0)} {r6(b0)} L {r6(a0)} {r6(b1)} L {r6(a1)} {r6(b1)} L {r6(a1)} {r6(b0)} Z"}


def lug_path(xc):
    """🪝 A lifting lug in the side elevation as a path with its shackle hole."""
    pts = lug_outline(xc)
    d = "M " + " L ".join(f"{a} {b}" for a, b in pts) + " Z"
    cx, cy, r = xc, HC + LUG_BASE + 0.004, LUG_HOLE
    d += f" M {r6(cx - r)} {r6(cy)} A {r} {r} 0 1 1 {r6(cx + r)} {r6(cy)} A {r} {r} 0 1 1 {r6(cx - r)} {r6(cy)} Z"
    return {"kind": "path", "d": d}


def line(sid, bone, pts, region, material, role="detail", tone=0.25, z=9.0, closed=False, **extra):
    """🖋 An open or closed unfilled stroke."""
    return shape(sid, bone, role, z, tone, material, region, poly(pts, closed), filled=False, **extra)


def bearers_2d(views, hatch=False, half_x=BEARER_S / 2):
    """🪵 The two bearers in the three views: sawn ends in the elevation, the long side in the front, both from above."""
    e, f, p = views
    for k, xc in enumerate(BEARER_XS):
        extra = {"hatch": "end-grain"} if hatch else {}
        e.append(shape(f"bearer-{k}", "bearers", "body", 5 + BEARER_HALF, 0.62, "softwood", "bearers", rect(xc - half_x, 0, 2 * half_x, BEARER_S), **extra))
        p.append(shape(f"bearer-{k}", "bearers", "body", 5 + BEARER_S, 0.62, "softwood", "bearers", rect(xc - half_x, -BEARER_HALF, 2 * half_x, 2 * BEARER_HALF)))
    f.append(shape("bearer-1", "bearers", "body", 5 + BEARER_XS[1] + half_x, 0.62, "softwood", "bearers", rect(-BEARER_HALF, 0, 2 * BEARER_HALF, BEARER_S)))


def geometry_50():
    """🖨 The 1:50 drawing: every part of the silencer at its true size."""
    e, f, p = [], [], []
    t = FL_T[50]
    bearers_2d((e, f, p), hatch=True)
    e.append(shape("casing-shell", "casing", "body", 5.5, 0.8, "galvanised-steel", "casing", rect(0, 0, L, HC)))
    for name, x in (("rear", 0.0), ("front", L - t)):
        e.append(shape(f"flange-{name}", "casing", "body", 5.53, 0.72, "galvanised-steel", "casing", rect(x, -FL, t, HC + 2 * FL)))
        p.append(shape(f"flange-{name}", "casing", "body", 5 + Y0 + HC + FL, 0.72, "galvanised-steel", "casing", rect(x, -HALF - FL, t, 2 * (HALF + FL))))
    for k, xc in enumerate(LUG_XS):
        e.append(shape(f"lug-{k}-right", "casing", "body", 5 + LUG_Z + LUG_T / 2, 0.45, "galvanised-steel", "casing", lug_path(xc)))
        for side, name in ((-1, "right"), (1, "left")):
            p.append(shape(f"lug-{k}-{name}", "casing", "body", 5 + TOP, 0.45, "galvanised-steel", "casing", rect(xc - LUG_R, side * LUG_Z - LUG_T / 2, 2 * LUG_R, LUG_T)))
    for side, name in ((-1, "right"), (1, "left")):
        f.append(shape(f"lug-1-{name}", "casing", "body", 5 + LUG_XS[1] + LUG_R, 0.45, "galvanised-steel", "casing", rect(side * LUG_Z - LUG_T / 2, Y0 + HC, LUG_T, LUG_BASE + LUG_R)))
    e.append(shape("type-plate", "casing", "detail", 5.6, 0.9, "aluminium", "casing", rect(0.20, 0.60, 0.10, 0.06)))
    e.append(line("type-plate-edge", "casing", [(0.20, 0.60), (0.30, 0.60), (0.30, 0.66), (0.20, 0.66)], "casing", "aluminium", z=5.65, closed=True))
    e.append(line("type-plate-lines", "casing", [(0.215, 0.645), (0.285, 0.645)], "casing", "aluminium", role="texture", z=5.7))
    e.append(line("type-plate-lines-2", "casing", [(0.215, 0.625), (0.265, 0.625)], "casing", "aluminium", role="texture", z=5.7))
    e.append(line("flow-arrow", "casing", [(0.45, 0.40), (0.85, 0.40)], "casing", "galvanised-steel", z=5.7))
    e.append(line("flow-arrow-head", "casing", [(0.78, 0.44), (0.85, 0.40), (0.78, 0.36)], "casing", "galvanised-steel", z=5.7))
    e.append(line("lock-seam", "casing", [(t, 0.785), (L - t, 0.785)], "casing", "galvanised-steel", z=5.7))
    for k, (x, y, w) in enumerate(((0.05, 0.03, 0.30), (0.52, 0.02, 0.38), (0.95, 0.035, 0.22))):
        e.append(line(f"dust-streak-{k}", "casing", [(x, y), (x + w, y + 0.006)], "casing", "galvanised-steel", role="texture", tone=0.45, z=5.7))
    for k, xc in enumerate(BEARER_XS):
        e.append(line(f"bearer-grain-{k}", "bearers", [(xc - 0.03, 0.02), (xc + 0.02, 0.05), (xc - 0.01, 0.085)], "bearers", "softwood", role="texture", z=5.8))
    p.append(shape("casing-shell", "casing", "body", 5 + Y0 + HC, 0.8, "galvanised-steel", "casing", rect(0, -HALF, L, 2 * HALF)))
    for k, xc in enumerate(LUG_XS):
        for side, name in ((-1, "right"), (1, "left")):
            p.append(line(f"lug-{k}-{name}-edge", "casing", [(xc - LUG_R, side * LUG_Z), (xc + LUG_R, side * LUG_Z)], "casing", "galvanised-steel", z=6.2))
    for k, x in enumerate((0.42, 0.83)):
        p.append(line(f"top-dust-{k}", "casing", [(x, -0.30 + 0.2 * k), (x + 0.03, 0.05 + 0.2 * k)], "casing", "galvanised-steel", role="texture", z=6.2))
    p.append(line("lock-seam-right", "casing", [(t, -HALF + 0.015), (L - t, -HALF + 0.015)], "casing", "galvanised-steel", z=6.2))
    p.append(line("lock-seam-left", "casing", [(t, HALF - 0.015), (L - t, HALF - 0.015)], "casing", "galvanised-steel", z=6.2))
    f.append(shape("flange-front", "casing", "body", 5 + L, 0.72, "galvanised-steel", "casing", ring(-HALF - FL, Y0 - FL, HALF + FL, Y0 + HC + FL, -HALF + SHEET, YS, HALF - SHEET, YS + HS)))
    for k, (sz, sy) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1))):
        cz, cy = sz * (HALF + FL), Y0 + HC / 2 + sy * (HC / 2 + FL)
        f.append(line(f"corner-piece-{k}", "casing", [(cz - sz * 0.09, cy), (cz - sz * 0.09, cy - sy * FL), (cz - sz * FL, cy - sy * 0.09), (cz, cy - sy * 0.09)], "casing", "galvanised-steel", z=6.3))
        f.append(shape(f"corner-hole-{k}", "casing", "detail", 6.3, 0.25, "galvanised-steel", "casing", {"kind": "ellipse", "cx": r6(cz - sz * 0.015), "cy": r6(cy - sy * 0.015), "rx": 0.005, "ry": 0.005}, filled=False))
    for k, (za, zb, y) in enumerate(TAPE):
        f.append(shape(f"sealing-tape-{k}", "casing", "detail", 6.3, 0.3, "sealing-tape", "casing", rect(za, y - 0.0045, zb - za, 0.009)))
    for n, bone, zc in SPLITTERS:
        z_e = 5 - (zc - SPL_HALF)
        if n == 1:
            e.append(shape("s1-post-rear", bone, "body", z_e, 0.7, "galvanised-steel", "splitter-frames", rect(0, 0, FRAME, HS)))
            e.append(shape("s1-post-front", bone, "body", z_e, 0.7, "galvanised-steel", "splitter-frames", rect(L - FRAME, 0, FRAME, HS)))
            e.append(shape("s1-rail-bottom", bone, "body", z_e, 0.7, "galvanised-steel", "splitter-frames", rect(FRAME, 0, L - 2 * FRAME, FRAME)))
            e.append(shape("s1-rail-top", bone, "body", z_e, 0.7, "galvanised-steel", "splitter-frames", rect(FRAME, HS - FRAME, L - 2 * FRAME, FRAME)))
            e.append(shape("s1-perf-right", bone, "body", z_e - 0.001, 0.58, "perforated-steel", "perforated-faces", rect(FRAME, FRAME, L - 2 * FRAME, HS - 2 * FRAME), hatch="perforation"))
            e.append(shape("s1-fleece-tear", bone, "detail", z_e + 0.001, 0.88, "mineral-wool", "perforated-faces", poly(TEAR)))
            e.append(line("s1-tear-fibres", bone, [(0.91, 0.36), (0.99, 0.44), (0.95, 0.52), (1.05, 0.50)], "perforated-faces", "mineral-wool", role="texture", tone=0.4, z=z_e + 0.002))
            e.append(line("s1-rivets-top", bone, [(0.06, HS - 0.01), (L - 0.06, HS - 0.01)], "splitter-frames", "galvanised-steel", role="texture", z=z_e + 0.002))
        else:
            e.append(shape(f"s{n}-perf-right", bone, "body", z_e, 0.58, "perforated-steel", "perforated-faces", rect(0, 0, L, HS)))
        f.append(shape(f"s{n}-post-front", bone, "body", 5 + L - 0.001, 0.66, "galvanised-steel", "splitter-frames", rect(zc - SPL_HALF, YS, 2 * SPL_HALF, HS)))
        f.append(line(f"s{n}-chamfer-right", bone, [(zc - SPL_HALF + CHAMFER, YS), (zc - SPL_HALF + CHAMFER, YS + HS)], "splitter-frames", "galvanised-steel", z=6.3))
        f.append(line(f"s{n}-chamfer-left", bone, [(zc + SPL_HALF - CHAMFER, YS), (zc + SPL_HALF - CHAMFER, YS + HS)], "splitter-frames", "galvanised-steel", z=6.3))
        pts = [(u, w) for w, u in post_profile(zc, 0.0, FRAME, "rear")[:2]] + [(u, w) for w, u in post_profile(zc, L - FRAME, L, "front")[1:5]] + [(u, w) for w, u in post_profile(zc, 0.0, FRAME, "rear")[4:]]
        p.append(shape(f"s{n}-frame", bone, "body", 5 + YS + HS, 0.7, "galvanised-steel", "splitter-frames", poly(pts)))
    f.append(line("dust-noses", "splitter-2", [(-0.20, YS + 0.012), (-0.05, YS + 0.012)], "splitter-frames", "galvanised-steel", role="texture", tone=0.45, z=6.3))
    return {"elevation": e, "front": f, "plan": p}


def geometry_100():
    """🖨 The 1:100 drawing: flanges at 22.5 mm, plain lug plates, splitter frames as rings."""
    e, f, p = [], [], []
    t = FL_T[100]
    bearers_2d((e, f, p))
    e.append(shape("casing-shell", "casing", "body", 5.5, 0.8, "galvanised-steel", "casing", rect(0, 0, L, HC)))
    p.append(shape("casing-shell", "casing", "body", 5 + Y0 + HC, 0.8, "galvanised-steel", "casing", rect(0, -HALF, L, 2 * HALF)))
    for name, x in (("rear", 0.0), ("front", L - t)):
        e.append(shape(f"flange-{name}", "casing", "body", 5.53, 0.72, "galvanised-steel", "casing", rect(x, -FL, t, HC + 2 * FL)))
        p.append(shape(f"flange-{name}", "casing", "body", 5 + Y0 + HC + FL, 0.72, "galvanised-steel", "casing", rect(x, -HALF - FL, t, 2 * (HALF + FL))))
    for k, xc in enumerate(LUG_XS):
        e.append(shape(f"lug-{k}-right", "casing", "body", 5 + LUG_Z, 0.45, "galvanised-steel", "casing", rect(xc - 0.03, HC, 0.06, 0.05)))
        for side, name in ((-1, "right"), (1, "left")):
            p.append(shape(f"lug-{k}-{name}", "casing", "body", 5 + TOP, 0.45, "galvanised-steel", "casing", rect(xc - 0.03, side * LUG_Z - 0.012, 0.06, 0.024)))
    for side, name in ((-1, "right"), (1, "left")):
        f.append(shape(f"lug-1-{name}", "casing", "body", 5 + LUG_XS[1] + 0.03, 0.45, "galvanised-steel", "casing", rect(side * LUG_Z - 0.012, Y0 + HC, 0.024, 0.05)))
    e.append(line("flow-arrow", "casing", [(0.45, 0.40), (0.85, 0.40)], "casing", "galvanised-steel", z=5.7))
    e.append(line("flow-arrow-head", "casing", [(0.76, 0.45), (0.85, 0.40), (0.76, 0.35)], "casing", "galvanised-steel", z=5.7))
    for k, xc in enumerate(LUG_XS):
        for side, name in ((-1, "right"), (1, "left")):
            p.append(line(f"lug-{k}-{name}-edge", "casing", [(xc - 0.03, side * LUG_Z), (xc + 0.03, side * LUG_Z)], "casing", "galvanised-steel", z=6.2))
    f.append(shape("flange-front", "casing", "body", 5 + L, 0.72, "galvanised-steel", "casing", ring(-HALF - FL, Y0 - FL, HALF + FL, Y0 + HC + FL, -HALF + SHEET, YS, HALF - SHEET, YS + HS)))
    for n, bone, zc in SPLITTERS:
        z_e = 5 - (zc - SPL_HALF)
        if n == 1:
            e.append(shape("s1-frame", bone, "body", z_e, 0.7, "galvanised-steel", "splitter-frames", ring(0, 0, L, HS, FRAME, FRAME, L - FRAME, HS - FRAME)))
            e.append(shape("s1-pack", bone, "body", z_e - 0.001, 0.58, "perforated-steel", "perforated-faces", rect(FRAME, FRAME, L - 2 * FRAME, HS - 2 * FRAME)))
            e.append(shape("s1-fleece-tear", bone, "detail", z_e + 0.001, 0.88, "mineral-wool", "perforated-faces", poly(TEAR_100)))
        else:
            e.append(shape(f"s{n}-pack", bone, "body", z_e, 0.58, "perforated-steel", "perforated-faces", rect(0, 0, L, HS)))
        f.append(shape(f"s{n}-frame", bone, "body", 5 + L - 0.001, 0.66, "galvanised-steel", "splitter-frames", rect(zc - SPL_HALF, YS, 2 * SPL_HALF, HS)))
        p.append(shape(f"s{n}-frame", bone, "body", 5 + YS + HS, 0.7, "galvanised-steel", "splitter-frames", rect(0, zc - SPL_HALF, L, 2 * SPL_HALF)))
    return {"elevation": e, "front": f, "plan": p}


def geometry_200():
    """🖨 The 1:200 drawing: casing, 30 mm flange frames and four typified splitter slabs of 190 mm with three 80 mm gaps."""
    e, f, p = [], [], []
    t = FL_T[200]
    bearers_2d((e, f, p))
    e.append(shape("casing-shell", "casing", "body", 5.5, 0.8, "galvanised-steel", "casing", rect(0, 0, L, HC)))
    p.append(shape("casing-shell", "casing", "body", 5 + Y0 + HC, 0.8, "galvanised-steel", "casing", rect(0, -HALF, L, 2 * HALF)))
    for name, x in (("rear", 0.0), ("front", L - t)):
        e.append(shape(f"flange-{name}", "casing", "body", 5.53, 0.72, "galvanised-steel", "casing", rect(x, -FL, t, HC + 2 * FL)))
        p.append(shape(f"flange-{name}", "casing", "body", 5 + Y0 + HC + FL, 0.72, "galvanised-steel", "casing", rect(x, -HALF - FL, t, 2 * (HALF + FL))))
    f.append(shape("flange-front", "casing", "body", 5 + L, 0.72, "galvanised-steel", "casing", ring(-HALF - FL, Y0 - FL, HALF + FL, Y0 + HC + FL, -HALF, YS, HALF, YS + HS)))
    for k, xc in enumerate(LUG_XS):
        e.append(shape(f"lug-{k}-right", "casing", "body", 5 + LUG_Z, 0.45, "galvanised-steel", "casing", rect(xc - 0.03, HC, 0.06, 0.05)))
        for side, name in ((-1, "right"), (1, "left")):
            p.append(shape(f"lug-{k}-{name}", "casing", "body", 5 + TOP, 0.45, "galvanised-steel", "casing", rect(xc - 0.03, side * LUG_Z - 0.03, 0.06, 0.06)))
    for side, name in ((-1, "right"), (1, "left")):
        f.append(shape(f"lug-1-{name}", "casing", "body", 5 + LUG_XS[1] + 0.03, 0.45, "galvanised-steel", "casing", rect(side * LUG_Z - 0.03, Y0 + HC, 0.06, 0.05)))
    for (n, bone, _), zc in zip(SPLITTERS, TYPIFIED_Z):
        e.append(shape(f"s{n}-slab", bone, "body", 5 - (zc - TYPIFIED_HALF), 0.6, "perforated-steel", ["perforated-faces", "splitter-frames", "wool"], rect(0, 0, L, HS)))
        f.append(shape(f"s{n}-slab", bone, "body", 5 + L - 0.001, 0.6, "perforated-steel", ["perforated-faces", "splitter-frames", "wool"], rect(zc - TYPIFIED_HALF, YS, 2 * TYPIFIED_HALF, HS)))
        p.append(shape(f"s{n}-slab", bone, "body", 5 + YS + HS, 0.6, "perforated-steel", ["perforated-faces", "splitter-frames", "wool"], rect(0, zc - TYPIFIED_HALF, L, 2 * TYPIFIED_HALF)))
    return {"elevation": e, "front": f, "plan": p}


B500_HALF = 0.075
BLOCK_HALF = HALF + FL
BLOCK_TOP = HC + 0.04


def geometry_500():
    """🖨 The 1:500 drawing: one filled block for the silencer, widened to its flange outline, on two bearers widened to 150 mm."""
    e, f, p = [], [], []
    bearers_2d((e, f, p), half_x=B500_HALF)
    reg = ["casing", "splitter-frames", "perforated-faces", "wool"]
    e.append(shape("silencer-block", "casing", "body", 5 + BLOCK_HALF, 0.76, "galvanised-steel", reg, rect(0, 0, L, BLOCK_TOP)))
    f.append(shape("silencer-block", "casing", "body", 5 + L, 0.76, "galvanised-steel", reg, rect(-BLOCK_HALF, Y0, 2 * BLOCK_HALF, BLOCK_TOP)))
    p.append(shape("silencer-block", "casing", "body", 5 + Y0 + BLOCK_TOP, 0.76, "galvanised-steel", reg, rect(0, -BLOCK_HALF, L, 2 * BLOCK_HALF)))
    for n, bone, zc in SPLITTERS:
        e.append(shape(f"s{n}-slab", bone, "body", 5 - (zc - SPL_HALF), 0.6, "perforated-steel", ["perforated-faces", "splitter-frames", "wool"], rect(0.01, 0, L - 0.02, HS)))
        p.append(shape(f"s{n}-slab", bone, "body", 5 + YS + HS, 0.6, "perforated-steel", ["perforated-faces", "splitter-frames", "wool"], rect(0.01, zc - SPL_HALF, L - 0.02, 2 * SPL_HALF)))
    return {"elevation": e, "front": f, "plan": p}


def bearer_solids(half_x=BEARER_S / 2, radius=None):
    """🪵 The two squared timbers as boxes."""
    extra = {"cornerRadius": radius} if radius else {}
    return [box(f"bearer-{k}", "bearers", (xc - half_x, 0.0, -BEARER_HALF), (xc + half_x, BEARER_S, BEARER_HALF), "softwood", 0.62, **extra) for k, xc in enumerate(BEARER_XS)]


def flange_solids(t):
    """🖼 The two flange frames as rings of the 30 mm profile, t deep along the duct."""
    return [tube(f"flange-{name}", "casing", x, x + t, Y0 - FL, Y0 + HC + FL, HALF + FL, FL, "galvanised-steel", 0.72) for name, x in (("rear", 0.0), ("front", L - t))]


def outlet_patch(scale, x1=L):
    """💨 The outlet patch of the supply-air emitter in the middle gap at the outflow end."""
    pt = max(FEATURE[scale], 0.004)
    return dict(box("th-outlet-patch", "casing", (x1 - pt, Y0 + 0.2, -max(0.02, pt / 2)), (x1, Y0 + 0.6, max(0.02, pt / 2)), "galvanised-steel", 0.5, role="detail"), region="casing", tags=["supply-air"])


def joints_and_masses(scale, seats, mass_z=0.045, splitter_masses=True):
    """⚖ The bearing pads of the casing on its bearers, the seats of the splitters on the casing floor and the centres of mass."""
    pad = max(FEATURE[scale], 0.008)
    mr = max(0.02, FEATURE[scale] / 2)
    out = [dict(box(f"joint-bearing-{k}", "casing", (xc - BEARER_S / 2, Y0 - pad / 2, -HALF), (xc + BEARER_S / 2, Y0 + pad / 2, HALF), "softwood", 0.5, role="detail"), member="casing", part="joint") for k, xc in enumerate(BEARER_XS)]
    for (n, bone, _), (zc, half) in zip(SPLITTERS, seats):
        out.append(dict(box(f"joint-s{n}-seat", bone, (0.0, YS - pad / 2, zc - half), (L, YS + pad / 2, zc + half), "galvanised-steel", 0.5, role="detail"), member=bone, part="joint"))
    out.append({"id": "mass-casing", "kind": "ellipsoid", "bone": "casing", "material": "galvanised-steel", "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [L / 2, HC / 2, mass_z]}, "member": "casing", "part": "mass"})
    for (n, bone, _), (zc, _) in zip(SPLITTERS, seats if splitter_masses else []):
        out.append({"id": f"mass-s{n}", "kind": "ellipsoid", "bone": bone, "material": "mineral-wool", "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [L / 2, HS / 2, zc]}, "member": bone, "part": "mass"})
    for k, xc in enumerate(BEARER_XS):
        out.append({"id": f"mass-bearer-{k}", "kind": "ellipsoid", "bone": "bearers", "material": "softwood", "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [xc, BEARER_S / 2, 0]}, "member": "bearers", "part": "mass"})
    return out


def volume_50():
    """🧊 The 1:50 model: every part of the real silencer."""
    body, thermal, structure = [], [], []
    body += bearer_solids(radius=0.004)
    body.append(tube("casing-shell", "casing", 0.0, L, Y0, Y0 + HC, HALF, SHEET, "galvanised-steel", 0.8))
    body += flange_solids(FL_T[50])
    for k, xc in enumerate(LUG_XS):
        for side, name in ((-1, "right"), (1, "left")):
            body.append({"id": f"lug-{k}-{name}", "kind": "extrude", "bone": "casing", "material": "galvanised-steel", "role": "body", "tone": 0.45, "plane": "xy", "profile": lug_outline(xc),
                         "holes": [circle_points(xc, HC + LUG_BASE + 0.004, LUG_HOLE)[::-1]], "from": r6(side * LUG_Z - LUG_T / 2), "to": r6(side * LUG_Z + LUG_T / 2)})
    body.append(box("type-plate", "casing", (0.20, Y0 + 0.60, -HALF - 0.0005), (0.30, Y0 + 0.66, -HALF), "aluminium", 0.9, role="detail", texture=True, sheet=True))
    for k, (za, zb, y) in enumerate(TAPE):
        body.append(box(f"sealing-tape-{k}", "casing", (L, y - 0.0045, za), (L + 0.002, y + 0.0045, zb), "sealing-tape", 0.3, role="detail", texture=True))
    for sid in ("casing-shell", "flange-rear", "flange-front", "lug-0-right", "lug-0-left", "lug-1-right", "lug-1-left"):
        thermal.append({"id": f"th-{sid}", "of": sid, "region": "casing"})
    structure += [{"id": f"member-bearer-{k}", "of": f"bearer-{k}", "member": "bearers", "part": "member"} for k in range(2)]
    structure.append({"id": "member-casing", "of": "casing-shell", "member": "casing", "part": "member"})
    for n, bone, zc in SPLITTERS:
        a, b = zc - SPL_HALF, zc + SPL_HALF
        for name, x0, x1 in (("rear", 0.0, FRAME), ("front", L - FRAME, L)):
            body.append({"id": f"s{n}-post-{name}", "kind": "extrude", "bone": bone, "material": "galvanised-steel", "role": "body", "tone": 0.66, "plane": "zx", "profile": post_profile(zc, x0, x1, name), "from": 0, "to": HS})
        body.append(box(f"s{n}-rail-bottom", bone, (FRAME, YS, a), (L - FRAME, YS + FRAME, b), "galvanised-steel", 0.7))
        body.append(box(f"s{n}-rail-top", bone, (FRAME, YS + HS - FRAME, a), (L - FRAME, YS + HS, b), "galvanised-steel", 0.7))
        body.append(box(f"s{n}-wool", bone, (FRAME, YS + FRAME, zc - WOOL_HALF), (L - FRAME, YS + HS - FRAME, zc + WOOL_HALF), "mineral-wool", 0.88))
        for side, name in ((-1, "right"), (1, "left")):
            w0, w1 = sorted((zc + side * WOOL_HALF, zc + side * (WOOL_HALF + FLEECE)))
            body.append(box(f"s{n}-fleece-{name}", bone, (FRAME, YS + FRAME, w0), (L - FRAME, YS + HS - FRAME, w1), "glass-fleece", 0.5, sheet=True))
            w0, w1 = sorted((zc + side * (WOOL_HALF + FLEECE), zc + side * SPL_HALF))
            body.append(box(f"s{n}-perf-{name}", bone, (FRAME, YS + FRAME, w0), (L - FRAME, YS + HS - FRAME, w1), "perforated-steel", 0.58, sheet=True))
            thermal.append({"id": f"th-s{n}-fleece-{name}", "of": f"s{n}-fleece-{name}", "region": "perforated-faces", "layer": "fleece"})
            thermal.append({"id": f"th-s{n}-perf-{name}", "of": f"s{n}-perf-{name}", "region": "perforated-faces", "layer": "sheet"})
        for part in ("post-rear", "post-front", "rail-bottom", "rail-top"):
            thermal.append({"id": f"th-s{n}-{part}", "of": f"s{n}-{part}", "region": "splitter-frames"})
            structure.append({"id": f"member-s{n}-{part}", "of": f"s{n}-{part}", "member": bone, "part": "member"})
        thermal.append(dict(box(f"th-s{n}-wool", bone, (FRAME, YS + FRAME, zc - WOOL_HALF), (L - FRAME, YS + HS - FRAME, zc + WOOL_HALF), "mineral-wool", 0.88), region="wool"))
    body.append({"id": "s1-fleece-tear", "kind": "extrude", "bone": "splitter-1", "material": "mineral-wool", "role": "detail", "tone": 0.88, "plane": "xy", "profile": [[x, y] for x, y in TEAR],
                 "from": r6(SPL_Z[0] - SPL_HALF - 0.0002), "to": r6(SPL_Z[0] - SPL_HALF), "texture": True, "sheet": True})
    thermal += [{"id": f"th-bearer-{k}", "of": f"bearer-{k}", "region": "bearers"} for k in range(2)]
    thermal.append(outlet_patch(50))
    structure += joints_and_masses(50, [(zc, SPL_HALF) for zc in SPL_Z])
    return {"status": "authored", "denominator": 50, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[50]}


def volume_100():
    """🧊 The 1:100 model: flanges 22.5 mm deep, plain lug plates, each splitter a frame ring and one pack."""
    body, thermal, structure = [], [], []
    body += bearer_solids()
    body.append(tube("casing-shell", "casing", 0.0, L, Y0, Y0 + HC, HALF, SHEET, "galvanised-steel", 0.8))
    body += flange_solids(FL_T[100])
    for k, xc in enumerate(LUG_XS):
        for side, name in ((-1, "right"), (1, "left")):
            body.append(box(f"lug-{k}-{name}", "casing", (xc - 0.03, Y0 + HC, side * LUG_Z - 0.012), (xc + 0.03, Y0 + HC + 0.05, side * LUG_Z + 0.012), "galvanised-steel", 0.45))
    for sid in ("casing-shell", "flange-rear", "flange-front", "lug-0-right", "lug-0-left", "lug-1-right", "lug-1-left"):
        thermal.append({"id": f"th-{sid}", "of": sid, "region": "casing"})
    structure += [{"id": f"member-bearer-{k}", "of": f"bearer-{k}", "member": "bearers", "part": "member"} for k in range(2)]
    structure.append({"id": "member-casing", "of": "casing-shell", "member": "casing", "part": "member"})
    for n, bone, zc in SPLITTERS:
        a, b = zc - SPL_HALF, zc + SPL_HALF
        body.append({"id": f"s{n}-frame", "kind": "extrude", "bone": bone, "material": "galvanised-steel", "role": "body", "tone": 0.68, "plane": "xy", "profile": [[0, 0], [L, 0], [L, HS], [0, HS]],
                     "holes": [[[FRAME, FRAME], [FRAME, r6(HS - FRAME)], [r6(L - FRAME), r6(HS - FRAME)], [r6(L - FRAME), FRAME]]], "from": r6(a), "to": r6(b)})
        body.append(box(f"s{n}-pack", bone, (FRAME, YS + FRAME, a), (L - FRAME, YS + HS - FRAME, b), "perforated-steel", 0.58))
        thermal.append({"id": f"th-s{n}-frame", "of": f"s{n}-frame", "region": "splitter-frames"})
        thermal.append(dict(box(f"th-s{n}-wool", bone, (FRAME, YS + FRAME, zc - 0.099), (L - FRAME, YS + HS - FRAME, zc + 0.099), "mineral-wool", 0.88), region="wool"))
        for side, name in ((-1, "right"), (1, "left")):
            w0, w1 = sorted((zc + side * (SPL_HALF - PERF), zc + side * SPL_HALF))
            thermal.append(dict(box(f"th-s{n}-face-{name}", bone, (FRAME, YS + FRAME, w0), (L - FRAME, YS + HS - FRAME, w1), "perforated-steel", 0.58), region="perforated-faces", layer="sheet"))
        structure.append({"id": f"member-s{n}-frame", "of": f"s{n}-frame", "member": bone, "part": "member"})
    thermal += [{"id": f"th-bearer-{k}", "of": f"bearer-{k}", "region": "bearers"} for k in range(2)]
    thermal.append(outlet_patch(100))
    structure += joints_and_masses(100, [(zc, SPL_HALF) for zc in SPL_Z])
    return {"status": "authored", "denominator": 100, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[100]}


def slab_thermal(n, bone, zc, half, nose):
    """🌡 The thermal solids of one generalised splitter slab: two nose posts, the wool pack and the two perforated faces."""
    out = []
    for name, x0, x1 in (("rear", 0.0, nose), ("front", L - nose, L)):
        out.append(dict(box(f"th-s{n}-nose-{name}", bone, (x0, YS, zc - half), (x1, YS + HS, zc + half), "galvanised-steel", 0.68), region="splitter-frames"))
    out.append(dict(box(f"th-s{n}-wool", bone, (nose, YS, zc - half + 0.001), (L - nose, YS + HS, zc + half - 0.001), "mineral-wool", 0.88), region="wool"))
    for side, name in ((-1, "right"), (1, "left")):
        w0, w1 = sorted((zc + side * (half - PERF), zc + side * half))
        out.append(dict(box(f"th-s{n}-face-{name}", bone, (nose, YS, w0), (L - nose, YS + HS, w1), "perforated-steel", 0.58), region="perforated-faces", layer="sheet"))
    return out


def volume_200():
    """🧊 The 1:200 model: hollow casing, 30 mm flange frames and four typified slabs."""
    body, thermal, structure = [], [], []
    body += bearer_solids()
    body.append(tube("casing-shell", "casing", 0.0, L, Y0, Y0 + HC, HALF, SHEET, "galvanised-steel", 0.8))
    body += flange_solids(FL_T[200])
    for k, xc in enumerate(LUG_XS):
        for side, name in ((-1, "right"), (1, "left")):
            body.append(box(f"lug-{k}-{name}", "casing", (xc - 0.03, Y0 + HC, side * LUG_Z - 0.03), (xc + 0.03, Y0 + HC + 0.05, side * LUG_Z + 0.03), "galvanised-steel", 0.45))
    for sid in ("casing-shell", "flange-rear", "flange-front"):
        thermal.append({"id": f"th-{sid}", "of": sid, "region": "casing"})
    structure += [{"id": f"member-bearer-{k}", "of": f"bearer-{k}", "member": "bearers", "part": "member"} for k in range(2)]
    structure.append({"id": "member-casing", "of": "casing-shell", "member": "casing", "part": "member"})
    for (n, bone, _), zc in zip(SPLITTERS, TYPIFIED_Z):
        body.append(box(f"s{n}-slab", bone, (0.0, YS, zc - TYPIFIED_HALF), (L, YS + HS, zc + TYPIFIED_HALF), "perforated-steel", 0.6))
        thermal += slab_thermal(n, bone, zc, TYPIFIED_HALF, 0.03)
        structure.append({"id": f"member-s{n}", "of": f"s{n}-slab", "member": bone, "part": "member"})
    thermal += [{"id": f"th-bearer-{k}", "of": f"bearer-{k}", "region": "bearers"} for k in range(2)]
    thermal.append(outlet_patch(200))
    structure += joints_and_masses(200, [(zc, TYPIFIED_HALF) for zc in TYPIFIED_Z], mass_z=0.075)
    return {"status": "authored", "denominator": 200, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[200]}


def volume_500():
    """🧊 The 1:500 model: one block for the silencer with the four slabs inside, on two widened bearers; the thermal and structure lists keep the hollow casing."""
    body, thermal, structure = [], [], []
    body += bearer_solids(half_x=B500_HALF)
    body.append(box("silencer-block", "casing", (0.0, Y0, -BLOCK_HALF), (L, Y0 + BLOCK_TOP, BLOCK_HALF), "galvanised-steel", 0.76))
    thermal.append(dict(tube("th-casing-shell", "casing", 0.0, L, Y0, Y0 + HC, HALF, SHEET, "galvanised-steel", 0.8), region="casing"))
    structure += [{"id": f"member-bearer-{k}", "of": f"bearer-{k}", "member": "bearers", "part": "member"} for k in range(2)]
    structure.append(dict(tube("member-casing", "casing", 0.0, L, Y0, Y0 + HC, HALF, SHEET, "galvanised-steel", 0.4), member="casing", part="member"))
    for n, bone, zc in SPLITTERS:
        body.append(box(f"s{n}-slab", bone, (0.01, YS, zc - SPL_HALF), (L - 0.01, YS + HS, zc + SPL_HALF), "perforated-steel", 0.6))
        thermal += slab_thermal(n, bone, zc, SPL_HALF, 0.075)
        structure.append({"id": f"member-s{n}", "of": f"s{n}-slab", "member": bone, "part": "member"})
    thermal += [{"id": f"th-bearer-{k}", "of": f"bearer-{k}", "region": "bearers"} for k in range(2)]
    thermal.append(outlet_patch(500, x1=L + 0.075))
    structure += joints_and_masses(500, [(zc, SPL_HALF) for zc in SPL_Z], mass_z=0.0, splitter_masses=False)
    return {"status": "authored", "denominator": 500, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[500]}


def D(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """📝 The eight decisions of one representation, each a pair of English and German sentences."""
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    return {k: T(*v) for k, v in zip(keys, [silhouette, retained, merged, omitted, thin, hatching, styles, overlays])}


DECISIONS_2D = {
    50: D(
        ("Side elevation from the right, 25 x 19 mm on paper: the plain galvanised side panel of the casing between its two flange frames, the two near lifting lugs with their shackle holes on top, the sawn ends of the two bearers below; the right splitter stands hidden behind the panel and shows its perforated face when it is pulled out. Front, 24 x 19 mm, looking against the air flow into the outlet: the 30 mm flange frame with its four corner pieces round the duct opening, the four 200 mm splitter noses with their chamfers and the five open gaps (three of 50 mm, two of 25 mm at the walls), over the long side of the front bearer. Plan, 25 x 24 mm: the casing top with its two lock seams, the flange frames, the four lug plates and the bearer ends; the splitters lie hidden under the top.",
         "Seitenansicht von rechts, auf Papier 25 x 19 mm: das glatte verzinkte Seitenblech des Gehäuses zwischen seinen zwei Flanschrahmen, oben die zwei vorderen Hebeösen mit ihren Schäkellöchern, unten die gesägten Enden der zwei Kanthölzer; die rechte Kulisse steht verdeckt hinter dem Blech und zeigt ihre Lochblechfläche, wenn sie herausgezogen wird. Vorderansicht, 24 x 19 mm, gegen die Luftrichtung in den Austritt gesehen: der 30 mm Flanschrahmen mit seinen vier Ecken um die Kanalöffnung, die vier 200 mm breiten Kulissennasen mit ihren Fasen und die fünf offenen Spalte (drei von 50 mm, zwei von 25 mm an den Wänden), über der Längsseite des vorderen Kantholzes. Grundriss, 25 x 24 mm: das Gehäuseoberblech mit seinen zwei Falzen, die Flanschrahmen, die vier Hebeösen und die Kantholzenden; die Kulissen liegen verdeckt unter dem Oberblech."),
        ("Every part at its true size: casing 1000 x 800 x 1250 mm, flange profile 30 mm high, splitter frames 20 mm with 15 mm chamfers, lugs 60 x 50 mm with a 22 mm hole, bearers 100 x 100 x 1200 mm, the type plate, the painted flow arrow, the lock seam, the sealant remnants on the flange, the fleece tear of 0.26 x 0.35 m near the outflow nose of the right splitter.",
         "Jedes Teil in wahrer Größe: Gehäuse 1000 x 800 x 1250 mm, Flanschprofil 30 mm hoch, Kulissenrahmen 20 mm mit Fasen von 15 mm, Hebeösen 60 x 50 mm mit Loch 22 mm, Kanthölzer 100 x 100 x 1200 mm, das Typenschild, der aufgemalte Luftrichtungspfeil, der Falz, die Dichtbandreste am Flansch, der Vliesriss von 0,26 x 0,35 m nahe der Austrittsnase der rechten Kulisse."),
        ("The far lugs, the far flange legs and the three inner splitters lie behind the near parts in the side elevation; the rear flange frame and the rear noses lie behind the front ones in the front view.",
         "Die hinteren Hebeösen, die hinteren Flanschschenkel und die drei inneren Kulissen liegen in der Seitenansicht hinter den vorderen Teilen; der hintere Flanschrahmen und die hinteren Nasen liegen in der Vorderansicht hinter den vorderen."),
        ("The wool packs and the fleece under the perforated sheet, the rivets of the facing and the corner bolts are not drawn.", "Die Wollpackungen und das Vlies unter dem Lochblech, die Niete der Abdeckung und die Eckschrauben sind nicht gezeichnet."),
        ("The 1 mm casing sheet is 0.02 mm on paper and drawn as the edge of the duct opening; the flange profile is drawn 12 mm deep (0.24 mm), 2 mm more than the real profile, so that it prints up to 1:75; the 8 mm lug plate is 0.16 mm.",
         "Das 1 mm Gehäuseblech misst auf Papier 0,02 mm und ist als Kante der Kanalöffnung gezeichnet; das Flanschprofil ist 12 mm tief gezeichnet (0,24 mm), 2 mm mehr als das wirkliche Profil, damit es bis 1:75 druckt; die 8 mm Hebeöse misst 0,16 mm."),
        ("The sawn bearer ends carry a 45 degree end-grain hatch; the perforated face of the right splitter carries a dot hatch for its 3 mm holes at 5 mm pitch.", "Die gesägten Kantholzenden tragen eine Hirnholzschraffur unter 45 Grad; die Lochblechfläche der rechten Kulisse trägt eine Punktschraffur für ihre 3 mm Löcher in 5 mm Teilung."),
        ("Body pen 0.35 mm, detail 0.18 mm, texture 0.1 mm; tones: casing 0.8, flanges 0.72, splitter frames 0.66 to 0.7, perforated faces 0.58, bearers 0.62, lugs 0.45, exposed wool 0.88.",
         "Körperstift 0,35 mm, Details 0,18 mm, Textur 0,1 mm; Töne: Gehäuse 0,8, Flansche 0,72, Kulissenrahmen 0,66 bis 0,7, Lochblechflächen 0,58, Kanthölzer 0,62, Hebeösen 0,45, freiliegende Wolle 0,88."),
        ("Every shape names its thermal region; the hidden wool packs have none.", "Jede Form nennt ihre Wärmeregion; die verborgenen Wollpackungen haben keine."),
    ),
    100: D(
        ("Side elevation 12.5 x 9.5 mm, front 12 x 9.5 mm, plan 12.5 x 12 mm: casing panel between its flange frames with two lug plates on the two bearers; in the front the flange frame, the four splitter noses and the five gaps.",
         "Seitenansicht 12,5 x 9,5 mm, Vorderansicht 12 x 9,5 mm, Grundriss 12,5 x 12 mm: Gehäuseblech zwischen seinen Flanschrahmen mit zwei Hebeösen auf den zwei Kanthölzern; in der Vorderansicht der Flanschrahmen, die vier Kulissennasen und die fünf Spalte."),
        ("Casing, flange frames, lugs as plain plates, the four splitters with their true 200 mm thickness and their true gaps of 50 and 25 mm, the bearers, the flow arrow and the fleece tear as a five-cornered patch.",
         "Gehäuse, Flanschrahmen, Hebeösen als glatte Platten, die vier Kulissen mit ihrer wahren Dicke von 200 mm und ihren wahren Spalten von 50 und 25 mm, die Kanthölzer, der Luftrichtungspfeil und der Vliesriss als fünfeckiger Fleck."),
        ("Posts and rails of a splitter frame are one ring; wool, fleece and perforated sheets are one pack; the chamfers of the noses are dropped.", "Pfosten und Riegel eines Kulissenrahmens sind ein Ring; Wolle, Vlies und Lochbleche sind eine Packung; die Fasen der Nasen entfallen."),
        ("Type plate, lock seams, corner pieces, sealant remnants, dust, bearer grain and the shackle holes of the lugs.", "Typenschild, Falze, Flanschecken, Dichtbandreste, Staub, Holzmaserung und die Schäkellöcher der Hebeösen."),
        ("The flange profile is drawn 22.5 mm deep (0.225 mm on paper) and the lug plates 24 mm thick, so that both print up to 1:150; the 1 mm casing sheet is the edge of the opening.", "Das Flanschprofil ist 22,5 mm tief gezeichnet (0,225 mm auf Papier) und die Hebeösen 24 mm dick, damit beide bis 1:150 drucken; das 1 mm Gehäuseblech ist die Kante der Öffnung."),
        ("None.", "Keine."),
        ("Body pen 0.25 mm, detail 0.13 mm; the tones of 1:50.", "Körperstift 0,25 mm, Details 0,13 mm; die Töne von 1:50."),
        ("Every shape names its thermal region.", "Jede Form nennt ihre Wärmeregion."),
    ),
    200: D(
        ("Side elevation 6.3 x 4.7 mm, front 6 x 4.7 mm, plan 6.3 x 6 mm: the casing between its two flange frames on the two bearers; in the front the flange frame round four splitter bars and three gaps.",
         "Seitenansicht 6,3 x 4,7 mm, Vorderansicht 6 x 4,7 mm, Grundriss 6,3 x 6 mm: das Gehäuse zwischen seinen zwei Flanschrahmen auf den zwei Kanthölzern; in der Vorderansicht der Flanschrahmen um vier Kulissenbalken und drei Spalte."),
        ("Casing, flange frames 30 x 30 mm, four splitter slabs, two bearers.", "Gehäuse, Flanschrahmen 30 x 30 mm, vier Kulissenplatten, zwei Kanthölzer."),
        ("The four splitters are typified: four slabs of 190 mm with three gaps of 79 mm instead of 200 mm slabs with gaps of 50 mm and 25 mm at the walls, so that the gaps print up to 1:350; the outer slabs stand against the casing walls. Frame and pack of a splitter are one slab.",
         "Die vier Kulissen sind typisiert: vier Platten von 190 mm mit drei Spalten von 79 mm statt Platten von 200 mm mit Spalten von 50 mm und 25 mm an den Wänden, damit die Spalte bis 1:350 drucken; die äußeren Platten stehen an den Gehäusewänden. Rahmen und Packung einer Kulisse sind eine Platte."),
        ("Lifting lugs, type plate, flow arrow, fleece tear and every seam.", "Hebeösen, Typenschild, Luftrichtungspfeil, Vliesriss und alle Falze."),
        ("The flange profile is 30 mm deep instead of 10 mm (0.15 mm on paper); without the lugs the drawing is 20 mm lower than the 0.95 m of the asset.", "Das Flanschprofil ist 30 mm tief statt 10 mm (0,15 mm auf Papier); ohne die Hebeösen ist die Zeichnung 20 mm niedriger als die 0,95 m des Assets."),
        ("None.", "Keine."),
        ("One body pen of 0.18 mm; the tones of 1:50.", "Ein Körperstift von 0,18 mm; die Töne von 1:50."),
        ("The slabs list perforated faces, frames and wool as merged regions.", "Die Platten führen Lochblechflächen, Rahmen und Wolle als zusammengeführte Regionen."),
    ),
    500: D(
        ("Side elevation 2.5 x 1.9 mm, front 2.1 x 1.9 mm, plan 2.5 x 2.4 mm: the silencer as one filled block on its two bearers; the block keeps the proportions 1.25 : 1.06 : 0.83 of the flanged casing.",
         "Seitenansicht 2,5 x 1,9 mm, Vorderansicht 2,1 x 1,9 mm, Grundriss 2,5 x 2,4 mm: der Schalldämpfer als ein gefüllter Block auf seinen zwei Kanthölzern; der Block behält die Proportionen 1,25 : 1,06 : 0,83 des Gehäuses mit Flanschen."),
        ("The block and the two bearers; the four splitters as slabs hidden in the block, so that the pulled-out splitter still leaves it.", "Der Block und die zwei Kanthölzer; die vier Kulissen als im Block verborgene Platten, damit die herausgezogene Kulisse ihn weiterhin verlässt."),
        ("Casing, flange frames, splitters and gaps are one block. Widening: the 1.0 x 0.8 m casing is widened to the outline of its flanges, 1.06 m wide and 0.83 m high from the bearers (30 mm on each side and on top, 0.06 mm on paper); the bearers are drawn 150 mm wide instead of 100 mm so that they print up to 1:1000.",
         "Gehäuse, Flanschrahmen, Kulissen und Spalte sind ein Block. Verbreiterung: das Gehäuse 1,0 x 0,8 m ist auf den Umriss seiner Flansche verbreitert, 1,06 m breit und ab den Kanthölzern 0,83 m hoch (30 mm je Seite und oben, 0,06 mm auf Papier); die Kanthölzer sind 150 mm statt 100 mm breit gezeichnet, damit sie bis 1:1000 drucken."),
        ("The gaps between the splitters (0.1 mm on paper), the lugs and every detail.", "Die Spalte zwischen den Kulissen (0,1 mm auf Papier), die Hebeösen und alle Details."),
        ("No part below 75 mm (0.15 mm on paper) remains.", "Kein Teil unter 75 mm (0,15 mm auf Papier) bleibt."),
        ("None.", "Keine."),
        ("One body pen of 0.13 mm; block 0.76, bearers 0.62.", "Ein Körperstift von 0,13 mm; Block 0,76, Kanthölzer 0,62."),
        ("The block lists casing, frames, perforated faces and wool as merged regions.", "Der Block führt Gehäuse, Rahmen, Lochblechflächen und Wolle als zusammengeführte Regionen."),
    ),
}

DECISIONS_3D = {
    50: [
        T("Body: the casing as one hollow rectangular tube with its true 1 mm wall, the two flange frames as rings of the 30 mm profile (12 mm deep as drawn), the four lifting lugs as 8 mm plates with a half-round head and a 22 mm shackle hole, the type plate as a texture sheet; each splitter from two chamfered end posts, two rails, the wool pack, two glass fleeces of 0.4 mm and two perforated sheets of 0.75 mm as declared sheets; the fleece tear of the right splitter as a texture sheet in the wool tone; the bearers with 4 mm arrises.",
          "Körper: das Gehäuse als ein hohles Rechteckrohr mit seiner wahren Wand von 1 mm, die zwei Flanschrahmen als Ringe des 30 mm Profils (12 mm tief wie gezeichnet), die vier Hebeösen als 8 mm Platten mit halbrundem Kopf und Schäkelloch 22 mm, das Typenschild als Texturblech; jede Kulisse aus zwei gefasten Endpfosten, zwei Riegeln, der Wollpackung, zwei Glasvliesen von 0,4 mm und zwei Lochblechen von 0,75 mm als erklärte Bleche; der Vliesriss der rechten Kulisse als Texturblech im Wollton; die Kanthölzer mit 4 mm Fasen."),
        T("Thermal: every exposed surface refers to its body solid: casing, flanges and lugs are the casing region, posts and rails the splitter frames, fleece and perforated sheet the two nested layers of the perforated faces, the wool packs the hidden wool region; the outlet patch of the supply-air emitter stands in the middle gap at the outflow end.",
          "Thermisch: jede freie Oberfläche verweist auf ihren Körper: Gehäuse, Flansche und Hebeösen sind die Region Gehäuse, Pfosten und Riegel die Kulissenrahmen, Vlies und Lochblech die zwei geschachtelten Schichten der Lochblechflächen, die Wollpackungen die verborgene Region Wolle; der Austrittsfleck des Zuluft-Emitters steht im mittleren Spalt am Austrittsende."),
        T("Structure: the casing tube is the box girder, posts and rails of each splitter its frame member, the bearers two timbers; joint pads where the casing bears on the bearers and where each splitter stands on the casing floor; one centre of mass per bone.",
          "Tragwerk: das Gehäuserohr ist der Kastenträger, Pfosten und Riegel jeder Kulisse ihr Rahmenstab, die Kanthölzer zwei Hölzer; Gelenkplatten, wo das Gehäuse auf den Kanthölzern liegt und wo jede Kulisse auf dem Gehäuseboden steht; ein Massenmittelpunkt je Knochen."),
    ],
    100: [
        T("Body: hollow casing tube, flange rings 22.5 mm deep and lugs as plain 24 mm plates as drawn; each splitter is one frame ring 20 mm wide and one pack for wool, fleece and both perforated sheets; chamfers, shackle holes, type plate and tear are left out.",
          "Körper: hohles Gehäuserohr, Flanschringe 22,5 mm tief und Hebeösen als glatte 24 mm Platten wie gezeichnet; jede Kulisse ist ein Rahmenring von 20 mm und eine Packung für Wolle, Vlies und beide Lochbleche; Fasen, Schäkellöcher, Typenschild und Riss entfallen."),
        T("Thermal: casing, flanges, lugs and frame rings refer to the body; each pack is modelled as its wool box and its two perforated sheets at their gauge, the fleece is merged into the sheet.",
          "Thermisch: Gehäuse, Flansche, Hebeösen und Rahmenringe verweisen auf den Körper; jede Packung ist als ihr Wollquader und ihre zwei Lochbleche in Blechdicke modelliert, das Vlies ist im Blech aufgegangen."),
        T("Structure: casing tube, the frame ring of each splitter, the bearers; pads and masses of 15 mm.", "Tragwerk: Gehäuserohr, der Rahmenring jeder Kulisse, die Kanthölzer; Gelenkplatten und Massen von 15 mm."),
    ],
    200: [
        T("Body: hollow casing tube, flange rings 30 x 30 mm, four typified splitter slabs of 190 mm with three gaps of 79 mm as drawn (envelope of the row); lugs are left out.",
          "Körper: hohles Gehäuserohr, Flanschringe 30 x 30 mm, vier typisierte Kulissenplatten von 190 mm mit drei Spalten von 79 mm wie gezeichnet (Hüllform der Reihe); die Hebeösen entfallen."),
        T("Thermal: casing and flanges refer to the body; each slab is modelled as two 30 mm nose posts for the frames, the wool box and two perforated sheets at their gauge; rails and fleece are merged.",
          "Thermisch: Gehäuse und Flansche verweisen auf den Körper; jede Platte ist als zwei Nasenpfosten von 30 mm für die Rahmen, Wollquader und zwei Lochbleche in Blechdicke modelliert; Riegel und Vlies sind aufgegangen."),
        T("Structure: casing tube, one slab per splitter, the bearers; pads and masses of 30 mm.", "Tragwerk: Gehäuserohr, eine Platte je Kulisse, die Kanthölzer; Gelenkplatten und Massen von 30 mm."),
    ],
    500: [
        T("Body: one block 1.25 x 0.83 x 1.06 m for casing, flanges, splitters and gaps as drawn (the casing widened by 30 mm on each side and on top to the outline of its flanges), the four splitters as 200 mm slabs inside it, 10 mm short of each end face, so that a pulled splitter leaves the block, and the two bearers widened to 150 mm. The model is minimal: block, slabs and bearers.",
          "Körper: ein Block 1,25 x 0,83 x 1,06 m für Gehäuse, Flansche, Kulissen und Spalte wie gezeichnet (das Gehäuse um 30 mm je Seite und oben auf den Umriss seiner Flansche verbreitert), die vier Kulissen als 200 mm Platten darin, je 10 mm hinter den Stirnflächen, damit eine gezogene Kulisse den Block verlässt, und die zwei auf 150 mm verbreiterten Kanthölzer. Das Modell ist minimal: Block, Platten und Kanthölzer."),
        T("Thermal: the thermal list keeps the silencer hollow, because its heat-exchange surface is the inside: the casing as a tube with its 1 mm wall, each splitter as two 75 mm nose posts, the wool box and two perforated sheets at their gauge, so that the summed surface stays that of the real silencer.",
          "Thermisch: die thermische Liste hält den Schalldämpfer hohl, weil seine Wärmetauschfläche innen liegt: das Gehäuse als Rohr mit seiner Wand von 1 mm, jede Kulisse als zwei Nasenpfosten von 75 mm, Wollquader und zwei Lochbleche in Blechdicke, sodass die Summe der Flächen die des wirklichen Schalldämpfers bleibt."),
        T("Structure: the casing as its own hollow box girder inside the block, one slab per splitter, the bearers; pads of 75 mm, one mass marker for the casing with its splitters and one per bearer.", "Tragwerk: das Gehäuse als eigener hohler Kastenträger im Block, eine Platte je Kulisse, die Kanthölzer; Gelenkplatten von 75 mm, ein Massenpunkt für das Gehäuse mit seinen Kulissen und einer je Kantholz."),
    ],
}

PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
        100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25},
        500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES_50 = [
    {"id": "end-grain", "title": T("Sawn end grain of the softwood bearers", "Gesägtes Hirnholz der Nadelholz-Kanthölzer"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1},
    {"id": "perforation", "title": T("Perforated sheet, 3 mm holes at 5 mm pitch", "Lochblech, Löcher 3 mm in 5 mm Teilung"), "pattern": "dots", "angleDeg": 60, "spacingMm": 0.45, "penMm": 0.1},
]


def representation(scale, geometry):
    """🖨 The authored representation of one scale."""
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale],
            "hatches": HATCHES_50 if scale == 50 else [], "geometry": geometry, "decisions": DECISIONS_2D[scale]}


SUMMARY = T(
    f"A dismantled rectangular splitter silencer of a ventilation plant as a component exchange offers it: a galvanised sheet-steel casing for a 1000 x 800 mm duct, 1250 mm long, with a 30 mm corner-flange frame at each end, and in it four removable 200 mm splitters of mineral wool behind glass fleece and perforated sheet with chamfered noses, leaving three air gaps of 50 mm and two of 25 mm at the walls. Four lifting lugs stand on the top; the flanges keep remnants of the sealing tape, the side carries the painted flow arrow and a type plate, and behind the perforated sheet of the right splitter the fleece is torn near the outflow nose and the wool shows. Dusty, {M_SILENCER:.0f} kg, {M_TOTAL:.0f} kg with its two 100 x 100 mm softwood bearers. Poses: stored on the bearers, the right splitter pulled out by 0.75 m for inspection, lifted on a four-leg chain sling by its lugs, and reinstalled hanging at 2.7 m in a supply-air duct run, passing 4300 m3/h of 32 degC air.",
    f"Ein ausgebauter rechteckiger Kulissenschalldämpfer einer Lüftungsanlage, wie eine Bauteilbörse ihn anbietet: ein Gehäuse aus verzinktem Stahlblech für einen Kanal 1000 x 800 mm, 1250 mm lang, mit einem 30 mm Eckenrahmen-Flansch an jedem Ende, und darin vier herausnehmbare 200 mm dicke Kulissen aus Mineralwolle hinter Glasvlies und Lochblech mit gefasten Nasen, zwischen denen drei Luftspalte von 50 mm und an den Wänden zwei von 25 mm bleiben. Auf dem Oberblech stehen vier Hebeösen; an den Flanschen kleben Dichtbandreste, die Seite trägt den aufgemalten Luftrichtungspfeil und ein Typenschild, und hinter dem Lochblech der rechten Kulisse ist das Vlies nahe der Austrittsnase gerissen, die Wolle liegt frei. Staubig, {M_SILENCER:.0f} kg, mit seinen zwei Nadelholz-Kanthölzern 100 x 100 mm {M_TOTAL:.0f} kg. Posen: auf den Kanthölzern gelagert, die rechte Kulisse zur Kontrolle 0,75 m herausgezogen, an einem vierstrangigen Kettengehänge an den Ösen gehoben und in 2,7 m Höhe in einem Zuluftkanal wieder aufgehängt, von 4300 m3/h Luft mit 32 °C durchströmt.")

PROVENANCE = {
    "author": "Semio staffage component authors (used and reclaimed completion, row 61)", "method": "handcrafted", "created": "2026-12-23",
    "references": [
        {"id": "en-iso-7235", "citation": "EN ISO 7235:2009 Acoustics, laboratory measurement procedures for ducted silencers and air-terminal units: insertion loss, flow noise and total pressure loss (definition of splitter silencers, splitter thickness, gap width and free area)."},
        {"id": "vdi-2081-1", "citation": "VDI 2081 Blatt 1:2019 Air-conditioning, noise generation and noise reduction (splitter silencers: absorber splitters of 100 to 300 mm, gap widths of 50 to 200 mm, gap velocities up to 10 m/s, pressure loss coefficients)."},
        {"id": "splitter-silencer-catalogues", "citation": "Catalogue data of rectangular splitter silencers of European ventilation manufacturers of the 1990s to 2010s: galvanised sheet-steel casing 1.0 to 1.25 mm with 30 mm corner-flange frames, casing lengths 500 to 2500 mm in steps of 250 mm, splitters of 100, 200 and 300 mm in a profiled galvanised frame, mineral wool of 50 to 70 kg/m3 faced with glass-fibre fleece and optionally perforated sheet, gap widths from 40 mm; a casing of 1000 x 800 x 1250 mm with four 200 mm splitters weighs 140 to 160 kg; the silencer of this asset is a typical member of the family, not one model (authored-estimate)."},
        {"id": "en-1505", "citation": "EN 1505:1998 Ventilation for buildings, sheet metal air ducts and duct fittings with rectangular cross-section, dimensions (nominal sizes 1000 x 800 mm)."},
        {"id": "en-1507", "citation": "EN 1507:2006 Ventilation for buildings, sheet metal air ducts with rectangular section, requirements for strength and leakage (flanged joints, sheet gauges)."},
        {"id": "en-10346", "citation": "EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming (DX51D+Z275, density 7850 kg/m3)."},
        {"id": "din-24041", "citation": "DIN 24041:2002 Perforated plates, dimensions (round holes in staggered rows Rv 3-5: hole 3 mm, pitch 5 mm, open area 32.6 percent)."},
        {"id": "en-13162", "citation": "EN 13162:2012+A1:2015 Thermal insulation products for buildings, factory made mineral wool products (boards of 60 kg/m3, lambda 0.035 to 0.040 W/mK)."},
        {"id": "en-12236", "citation": "EN 12236:2002 Ventilation for buildings, ductwork hangers and supports, requirements for strength (threaded rods M10 and suspension lugs)."},
        {"id": "en-818-4", "citation": "EN 818-4:1996+A1:2008 Short link chain for lifting purposes, chain slings grade 8 (four-leg sling, working load limits)."},
        {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes: C24 softwood, mean density 420 kg/m3 (450 kg/m3 used for the weathered, air-dry bearers), E0,mean 11 GPa, fm,k 24 MPa."},
        {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (mineral wool lambda 0.035 to 0.040 W/mK, softwood 0.13 W/mK, steel 50 W/mK)."},
        {"id": "incropera-2018", "citation": "Bergman, Lavine, Incropera, DeWitt: Fundamentals of Heat and Mass Transfer, 8th ed., Wiley 2018 (emissivities: weathered galvanised steel 0.25 to 0.3, dusty fabrics and fibre mats 0.85 to 0.9, wood 0.9, aluminium foil and plate 0.1 to 0.2; forced convection in ducts)."},
        {"id": "recknagel-2019", "citation": "Recknagel, Sprenger, Albers: Taschenbuch für Heizung und Klimatechnik, 79th ed., ITM 2019 (duct silencers, air velocities in ducts and silencer gaps, heat loss of uninsulated sheet-metal ducts, warm-air heating supply temperatures of 30 to 45 degC)."},
        {"id": "din-iso-128-50", "citation": "DIN ISO 128-50:2002 Technical drawings, basic conventions for representing areas on cuts and sections (hatching)."},
        {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, types of drawings and basic principles of presentation."},
    ],
    "notes": T(
        "Dimensions, splitter thickness, gap widths, sheet gauges, air flow and masses are typical values of rectangular splitter silencers for a 1000 x 800 mm duct (authored estimates from the cited catalogue data, EN ISO 7235 and VDI 2081, nothing is measured). No make is meant and the type plate carries no text. The duct run, its hangers and the four threaded rods of the reinstalled poses are not part of the asset: they are represented by the four pinned lugs and by the loads at the two flanges. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
        "Maße, Kulissendicke, Spaltweiten, Blechdicken, Luftstrom und Massen sind typische Werte rechteckiger Kulissenschalldämpfer für einen Kanal 1000 x 800 mm (Schätzwerte nach den zitierten Katalogdaten, EN ISO 7235 und VDI 2081, nichts ist gemessen). Kein Fabrikat ist gemeint, das Typenschild trägt keinen Text. Der Kanalzug, seine Aufhängungen und die vier Gewindestangen der Einbauposen gehören nicht zum Asset: sie sind durch die vier gelenkig gehaltenen Ösen und die Lasten an den zwei Flanschen dargestellt. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."),
}

MATERIALS = [
    {"id": "galvanised-steel", "title": T("Hot-dip galvanised sheet steel DX51D+Z275, dull and dusty after decades in a plant room", "Feuerverzinktes Stahlblech DX51D+Z275, nach Jahrzehnten in der Zentrale matt und staubig"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 140000000, "source": "literature", "reference": "incropera-2018"},
    {"id": "perforated-steel", "title": T("Perforated galvanised sheet Rv 3-5, 0.75 mm, dust-grey over the fleece", "Verzinktes Lochblech Rv 3-5, 0,75 mm, staubgrau über dem Vlies"), "emissivity": 0.6, "solarAbsorptivity": 0.7, "densityKgM3": 5290, "conductivityWmK": 34, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 140000000, "source": "authored-estimate", "reference": "din-24041"},
    {"id": "glass-fleece", "title": T("Glass-fibre fleece 0.4 mm, grey with dust", "Glasvlies 0,4 mm, grau verstaubt"), "emissivity": 0.88, "solarAbsorptivity": 0.7, "densityKgM3": 125, "conductivityWmK": 0.045, "specificHeatJKgK": 800, "source": "literature", "reference": "incropera-2018"},
    {"id": "mineral-wool", "title": T("Mineral-wool board 60 kg/m3, yellow, aged", "Mineralwollplatte 60 kg/m3, gelb, gealtert"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 60, "conductivityWmK": 0.037, "specificHeatJKgK": 840, "source": "literature", "reference": "en-13162"},
    {"id": "softwood", "title": T("Weathered softwood bearers C24", "Verwitterte Nadelholz-Kanthölzer C24"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 450, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "literature", "reference": "en-338"},
    {"id": "sealing-tape", "title": T("Remnants of the black foam sealing tape 9 x 2 mm on the flange face", "Reste des schwarzen Schaumstoff-Dichtbands 9 x 2 mm auf der Flanschfläche"), "emissivity": 0.92, "solarAbsorptivity": 0.9, "densityKgM3": 120, "conductivityWmK": 0.05, "specificHeatJKgK": 1500, "source": "literature", "reference": "incropera-2018"},
    {"id": "aluminium", "title": T("Riveted aluminium type plate, blank", "Aufgenietetes Aluminium-Typenschild, ohne Text"), "emissivity": 0.2, "solarAbsorptivity": 0.3, "densityKgM3": 2700, "conductivityWmK": 200, "specificHeatJKgK": 900, "source": "literature", "reference": "incropera-2018"},
]

CIRCUIT = {"key": "airflow", "rows": [{"v": 0.5, "supplyTempC": SUPPLY_C, "returnTempC": 31.6}, {"v": 1, "supplyTempC": SUPPLY_C, "returnTempC": 31.8}]}


def layer(lid, en, de, kind, material, t, k, rho, c, src="literature", ref="en-iso-10456"):
    """🧶 One thermal layer from thickness, conductivity, density and specific heat."""
    return {"id": lid, "title": T(en, de), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": r6(t / k), "heatCapacityJM2K": round(t * rho * c, 1), "source": src, "reference": ref}


def region(rid, en, de, kind, model, material, length, geometry, layers, extra, src="authored-estimate", ref="splitter-silencer-catalogues"):
    """🔥 One thermal region with its area from AREA and its heat capacity from its layers."""
    out = {"id": rid, "title": T(en, de), "kind": kind, "model": model, "material": material, "areaM2": AREA[rid], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.2,
           "layers": layers, "heatCapacityJM2K": round(sum(l["heatCapacityJM2K"] for l in layers), 1), "source": src, "reference": ref}
    out.update(extra)
    return out


THERMAL = {
    "minimumAirPassageM": 0.025,
    "environment": {"airTempC": ROOM_C, "meanRadiantTempC": 15, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "airflow", "title": T("Supply air through the silencer", "Zuluft durch den Schalldämpfer"), "levels": [
            {"v": 0, "title": T("Fan off, stored or still", "Ventilator aus, gelagert oder stehend")},
            {"v": 0.5, "title": T("Half flow, 2160 m3/h at 32 degC", "Halber Strom, 2160 m3/h bei 32 °C")},
            {"v": 1, "title": T("Design flow, 4320 m3/h at 32 degC (7.5 m/s in the gaps)", "Auslegungsstrom, 4320 m3/h bei 32 °C (7,5 m/s in den Spalten)")}]},
    ],
    "regions": [
        region("casing", "Galvanised casing with its flange frames and lifting lugs", "Verzinktes Gehäuse mit Flanschrahmen und Hebeösen", "surface", "hydronic", "galvanised-steel", 0.8, "vertical-plate",
               [layer("sheet", "Galvanised sheet steel 1 mm", "Verzinktes Stahlblech 1 mm", "metal", "galvanised-steel", SHEET, 50, 7850, 460, ref="en-10346")],
               {"hydronic": dict(CIRCUIT, flowPosition=0.5, filmM2KW=0.06), "ratedPowerW": 0, "ratedPowerBasis": "passive"}),
        region("splitter-frames", "Galvanised frames of the four splitters with their chamfered noses", "Verzinkte Rahmen der vier Kulissen mit ihren gefasten Nasen", "surface", "hydronic", "galvanised-steel", 0.2, "vertical-plate",
               [layer("profile", "Galvanised frame profile 1 mm", "Verzinktes Rahmenprofil 1 mm", "metal", "galvanised-steel", SHEET, 50, 7850, 460, ref="en-10346")],
               {"hydronic": dict(CIRCUIT, flowPosition=0.5, filmM2KW=0.04)}),
        region("perforated-faces", "Eight absorber faces: perforated sheet over glass fleece", "Acht Absorberflächen: Lochblech über Glasvlies", "surface", "hydronic", "perforated-steel", 0.76, "vertical-plate",
               [layer("fleece", "Glass-fibre fleece 0.4 mm", "Glasvlies 0,4 mm", "insulation", "glass-fleece", FLEECE, 0.045, 125, 800, ref="incropera-2018"),
                layer("sheet", "Perforated galvanised sheet 0.75 mm", "Verzinktes Lochblech 0,75 mm", "metal", "perforated-steel", PERF, 34, 5290, 460, src="authored-estimate", ref="din-24041")],
               {"hydronic": dict(CIRCUIT, flowPosition=0.5, filmM2KW=0.04)}),
        region("wool", "Mineral-wool packs inside the four splitters", "Mineralwollpackungen in den vier Kulissen", "surface", "passive", "mineral-wool", 0.76, "vertical-plate",
               [layer("pack", "Mineral wool 197.7 mm between the two facings", "Mineralwolle 197,7 mm zwischen den zwei Abdeckungen", "insulation", "mineral-wool", r6(2 * WOOL_HALF), 0.037, 60, 840, ref="en-13162")],
               {"hidden": T("The four wool packs lie in their frames behind fleece and perforated sheet; no drawing shows them apart from the torn patch of the right splitter. Their area is the whole surface of the four packs of 1.21 x 0.758 x 0.198 m as modelled.",
                            "Die vier Wollpackungen liegen in ihren Rahmen hinter Vlies und Lochblech; keine Zeichnung zeigt sie, außer am Riss der rechten Kulisse. Ihre Fläche ist die ganze Oberfläche der vier Packungen von 1,21 x 0,758 x 0,198 m wie modelliert.")}, src="literature", ref="en-13162"),
        region("bearers", "Two squared softwood bearers", "Zwei Nadelholz-Kanthölzer", "surface", "passive", "softwood", 0.1, "horizontal-plate-up",
               [layer("timber", "Softwood, thermally active 20 mm", "Nadelholz, thermisch wirksam 20 mm", "timber", "softwood", 0.02, 0.13, 450, 1600, ref="en-338")], {}, src="literature", ref="en-338"),
    ],
    "emitters": [
        {"id": "supply-air", "kind": "vent", "title": T("Supply air leaving the outflow end of the silencer", "Zuluft am Austrittsende des Schalldämpfers"), "anchor": "outlet", "directionDeg": 0, "diameterM": 0.89, "operatingKey": "airflow", "volumeFlowM3S": FLOW_M3S, "temperatureRiseK": SUPPLY_C - ROOM_C, "source": "authored-estimate", "reference": "vdi-2081-1"},
    ],
    "assumptions": [
        T(f"Stored, inspected and lifted, the silencer is cold and at the {ROOM_C:.0f} degC of the hall. Reinstalled in the supply duct of a warm-air heating plant it passes {FLOW_M3S * 3600:.0f} m3/h of {SUPPLY_C:.0f} degC air: {FLOW_M3S / 0.8:.1f} m/s in the duct and {FLOW_M3S / GAP_AREA:.1f} m/s in the {GAP_AREA:.2f} m2 of the five gaps. The air stream is the circuit of the model: casing, frames and perforated faces take its temperature through their layers and an air-side film (0.04 m2K/W in the gaps, 0.06 at the walls), and the uninsulated casing loses about 0.3 kW to the plant room, which cools the air by 0.2 K.",
          f"Gelagert, geprüft und gehoben ist der Schalldämpfer kalt und hat die {ROOM_C:.0f} °C der Halle. Im Zuluftkanal einer Luftheizung wieder eingebaut, strömen {FLOW_M3S * 3600:.0f} m3/h Luft mit {SUPPLY_C:.0f} °C hindurch: {FLOW_M3S / 0.8:.1f} m/s im Kanal und {FLOW_M3S / GAP_AREA:.1f} m/s in den {GAP_AREA:.2f} m2 der fünf Spalte. Der Luftstrom ist der Kreis des Modells: Gehäuse, Rahmen und Lochblechflächen übernehmen seine Temperatur durch ihre Schichten und einen luftseitigen Film (0,04 m2K/W in den Spalten, 0,06 an den Wänden), und das ungedämmte Gehäuse verliert etwa 0,3 kW an die Zentrale, was die Luft um 0,2 K abkühlt."),
        T("The silencer is a passive duct component and draws no power (passive, 0 W); the fan that moves the air belongs to the plant. Shown alone, the supply air leaves the outflow end as a free jet; in a duct run it stays in the duct.",
          "Der Schalldämpfer ist ein passives Kanalbauteil und nimmt keine Leistung auf (passiv, 0 W); der Ventilator, der die Luft fördert, gehört zur Anlage. Allein dargestellt verlässt die Zuluft das Austrittsende als Freistrahl; im Kanalzug bleibt sie im Kanal."),
        T("Worn surfaces carry the emissivities of their state (Incropera): dull, dusty galvanising 0.28 (about 0.1 when new), the dust-loaded perforated sheet over grey fleece 0.6 as a mixture of zinc and fibre mat, exposed aged mineral wool 0.9.",
          "Gealterte Oberflächen haben die Emissionsgrade ihres Zustands (Incropera): matte, staubige Verzinkung 0,28 (neu etwa 0,1), das staubbeladene Lochblech über grauem Vlies 0,6 als Mischung aus Zink und Fasermatte, freiliegende gealterte Mineralwolle 0,9."),
    ],
}

STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "assumptions": [
    T(f"No support is permanent: each pose names its contacts. Stored, the {M_SILENCER:.0f} kg silencer stands with its casing floor on two 100 x 100 mm softwood bearers 0.65 m apart that rest with their four ends on the floor (contacts, friction 0.5); lifted, the four lugs hang it on a four-leg chain sling (pins); reinstalled, the same four lugs hang it on four M10 threaded rods from the ceiling (pins, EN 12236).",
      f"Kein Auflager ist dauerhaft: jede Pose nennt ihre Kontakte. Gelagert steht der {M_SILENCER:.0f} kg schwere Schalldämpfer mit seinem Gehäuseboden auf zwei Nadelholz-Kanthölzern 100 x 100 mm im Abstand von 0,65 m, die mit ihren vier Enden auf dem Boden liegen (Kontakte, Reibung 0,5); gehoben hängen ihn die vier Ösen in ein vierstrangiges Kettengehänge (Gelenke); eingebaut hängen ihn dieselben vier Ösen an vier Gewindestangen M10 von der Decke (Gelenke, EN 12236)."),
    T(f"The solver treats the whole asset as one rigid body: in the lifted and reinstalled poses the {M_BEARER:.1f} kg of bearers left on the floor are counted in the sling or rod reactions ({100 * M_BEARER / M_TOTAL:.1f} % of the asset weight).",
      f"Der Löser behandelt das ganze Asset als einen starren Körper: in der gehobenen und den Einbauposen gehen die {M_BEARER:.1f} kg der am Boden liegenden Kanthölzer in die Reaktionen von Gehänge oder Stangen ein ({100 * M_BEARER / M_TOTAL:.1f} % des Assetgewichts)."),
    T(f"The casing is a thin-walled box girder 1000 x 800 x 1 mm (A {SEC_CASING_A * 1e4:.0f} cm2, I {SEC_CASING_I * 1e8:.0f} cm4) of {M_CASING:.1f} kg; each splitter of {M_SPL:.1f} kg stands on the casing floor and spans as a frame of two rails with two perforated skins (A {SEC_SPL_A * 1e4:.1f} cm2, I {SEC_SPL_I * 1e8:.0f} cm4). Pulled out by 0.75 m, the right splitter stays 0.5 m in its guides and a worker carries its free end with {HANDS_N:.0f} N. Reinstalled, the air flow pushes with {DRAG_N:.0f} N (pressure loss of about 56 Pa on 0.8 m2) and each flexible duct connection hangs with 20 N on its flange.",
      f"Das Gehäuse ist ein dünnwandiger Kastenträger 1000 x 800 x 1 mm (A {SEC_CASING_A * 1e4:.0f} cm2, I {SEC_CASING_I * 1e8:.0f} cm4) von {M_CASING:.1f} kg; jede Kulisse von {M_SPL:.1f} kg steht auf dem Gehäuseboden und spannt als Rahmen aus zwei Riegeln mit zwei Lochblechhäuten (A {SEC_SPL_A * 1e4:.1f} cm2, I {SEC_SPL_I * 1e8:.0f} cm4). Um 0,75 m herausgezogen bleibt die rechte Kulisse 0,5 m in ihren Führungen, ein Arbeiter trägt ihr freies Ende mit {HANDS_N:.0f} N. Eingebaut schiebt der Luftstrom mit {DRAG_N:.0f} N (Druckverlust von etwa 56 Pa auf 0,8 m2), und jeder elastische Kanalanschluss hängt mit 20 N an seinem Flansch."),
], "clinical": False}

NEW_TAGS = {
    "silencer": T("silencer", "Schalldämpfer"),
    "splitter-silencer": T("splitter silencer", "Kulissenschalldämpfer"),
    "air-duct": T("air duct", "Luftkanal"),
    "noise-control": T("noise control", "Schallschutz"),
    "glass-fleece": T("glass fleece", "Glasvlies"),
    "lifting-lug": T("lifting lug", "Hebeöse"),
}
TAG_IDS = ["component", "reclaimed", "used", "hvac", "ventilation", "air-handling", "supply-air", "silencer", "splitter-silencer", "air-duct", "noise-control", "galvanised-steel", "sheet-steel", "perforated-sheet", "mineral-wool", "glass-fleece", "flange", "lifting-lug", "timber", "operating", "thermal"]


def tags():
    """🏷 The tag objects: titles of existing ids from the ticket's tags.json, handwritten titles for the new ids."""
    known = json.load(open(os.path.join(TICKET, "tags.json"), encoding="utf8"))
    return [{"id": t, "title": known[t] if t in known else NEW_TAGS[t]} for t in TAG_IDS]


def binding(regions, stored):
    """🌬 The region binding of a pose: everything indoors and unlit; the bearers on the floor, the casing floor on the bearers when stored."""
    out = {}
    for r in regions:
        b = {"exposedFraction": 1, "sunlitFraction": 0}
        if r == "bearers":
            b = {"exposedFraction": 0.76, "sunlitFraction": 0, "contact": {"fraction": 0.24, "tempC": ROOM_C}}
        if r == "casing" and stored:
            b = {"exposedFraction": 0.98, "sunlitFraction": 0, "contact": {"fraction": 0.02, "tempC": ROOM_C}}
        out[r] = b
    return out


def document():
    """📄 The whole asset document."""
    regions = [r["id"] for r in THERMAL["regions"]]
    bones = [
        {"id": "floor", "parent": None, "title": T("Hall floor frame (massless, fixed root)", "Hallenboden-Bezug (masselos, feste Wurzel)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "fixed"}},
        {"id": "bearers", "parent": "floor", "title": T("Two squared softwood bearers 100 x 100 x 1200 mm (stay on the floor when the silencer is lifted)", "Zwei Nadelholz-Kanthölzer 100 x 100 x 1200 mm (bleiben beim Anheben am Boden liegen)"),
         "x": 0, "y": 0, "angleDeg": 0, "lengthM": L, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_BEARER), "comX": (BEARER_XS[0] + BEARER_XS[1]) / 2, "comY": BEARER_S / 2, "distribution": "uniform", "source": "literature", "reference": "en-338"},
         "section": {"areaM2": 0.01, "secondMomentM4": r6(BEARER_S ** 4 / 12), "extremeFibreM": 0.05, "material": "softwood", "title": T("Squared timber 100 x 100 mm", "Kantholz 100 x 100 mm")}},
        {"id": "casing", "parent": "floor", "title": T("Casing: galvanised sheet-steel duct section 1000 x 800 x 1250 mm with two flange frames and four lifting lugs (lifted and hung by the lugs)", "Gehäuse: Kanalstück aus verzinktem Stahlblech 1000 x 800 x 1250 mm mit zwei Flanschrahmen und vier Hebeösen (an den Ösen gehoben und aufgehängt)"),
         "x": 0, "y": Y0, "angleDeg": 0, "lengthM": L, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 4.0},
         "mass": {"kg": r6(M_CASING), "comX": L / 2, "comY": r6(HC / 2 + 0.005), "distribution": "uniform", "source": "authored-estimate", "reference": "splitter-silencer-catalogues"},
         "section": {"areaM2": r6(SEC_CASING_A), "secondMomentM4": float(f"{SEC_CASING_I:.4e}"), "extremeFibreM": HC / 2, "material": "galvanised-steel", "title": T("Thin-walled box 1000 x 800 x 1 mm", "Dünnwandiger Kasten 1000 x 800 x 1 mm")}},
    ]
    names = (("right outer", "rechte äußere"), ("right inner", "rechte innere"), ("left inner", "linke innere"), ("left outer", "linke äußere"))
    for (n, bone, zc), (en, de) in zip(SPLITTERS, names):
        bones.append({"id": bone, "parent": "casing", "title": T(f"Splitter {n} ({en}, centre {zc:+.3f} m): mineral wool in a galvanised frame behind fleece and perforated sheet, slides out of the casing along the duct axis", f"Kulisse {n} ({de}, Mitte {zc:+.3f} m): Mineralwolle im verzinkten Rahmen hinter Vlies und Lochblech, in Kanalachse aus dem Gehäuse ziehbar"),
                      "x": 0, "y": SHEET, "angleDeg": 0, "lengthM": L, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": L},
                      "mass": {"kg": r6(M_SPL), "comX": L / 2, "comY": HS / 2, "distribution": "uniform", "source": "authored-estimate", "reference": "splitter-silencer-catalogues"},
                      "section": {"areaM2": r6(SEC_SPL_A), "secondMomentM4": float(f"{SEC_SPL_I:.4e}"), "extremeFibreM": HS / 2, "material": "galvanised-steel", "title": T("Two frame rails 240 x 1 mm and two perforated skins 758 x 0.75 mm", "Zwei Rahmenriegel 240 x 1 mm und zwei Lochblechhäute 758 x 0,75 mm")}})
    anchors = []
    ground, lugs = [], []
    k = 0
    for xc in BEARER_XS:
        for z in (-0.55, 0.55):
            aid = f"bearer-ground-{k}"
            ground.append(aid)
            anchors.append({"id": aid, "bone": "bearers", "x": xc, "y": 0, "z": z, "kind": "contact", "support": "contact", "footprintLengthM": 0.10, "footprintWidthM": 0.10, "frictionCoefficient": 0.5,
                            "title": T(f"Bearer at {xc:.2f} m, {'right' if z < 0 else 'left'} end on the hall floor", f"Kantholz bei {xc:.2f} m, {'rechtes' if z < 0 else 'linkes'} Ende auf dem Hallenboden")})
            k += 1
    for i, xc in enumerate(LUG_XS):
        for side, name, de in ((-1, "right", "rechte"), (1, "left", "linke")):
            aid = f"lug-{i}-{name}"
            lugs.append(aid)
            anchors.append({"id": aid, "bone": "casing", "x": xc, "y": r6(HC + LUG_BASE + 0.004), "z": side * LUG_Z, "kind": "support", "support": "pin",
                            "title": T(f"Shackle hole of the {name} {'rear' if i == 0 else 'front'} lifting lug: sling hook or threaded rod", f"Schäkelloch der {'hinteren' if i == 0 else 'vorderen'} {de}n Hebeöse: Anschlaghaken oder Gewindestange".replace("rechten", "rechten").replace("linken", "linken"))})
    anchors.append({"id": "outlet", "bone": "casing", "x": L, "y": HC / 2, "z": 0, "kind": "emitter", "title": T("Centre of the outflow opening", "Mitte der Austrittsöffnung")})
    anchors.append({"id": "inlet-flange", "bone": "casing", "x": 0, "y": HC / 2, "z": 0, "kind": "load", "title": T("Inflow flange, where the duct from the fan is connected", "Eintrittsflansch, an dem der Kanal vom Ventilator anschließt")})
    anchors.append({"id": "outlet-flange", "bone": "casing", "x": L, "y": HC / 2, "z": 0, "kind": "load", "title": T("Outflow flange, where the duct to the rooms is connected", "Austrittsflansch, an dem der Kanal zu den Räumen anschließt")})
    anchors.append({"id": "splitter-grip", "bone": "splitter-1", "x": L, "y": HS / 2, "z": SPL_Z[0], "kind": "load", "title": T("Outflow nose of the right splitter, where a worker grips it", "Austrittsnase der rechten Kulisse, an der ein Arbeiter sie greift")})
    off = {"airflow": 0}
    hung = {"casing": {"dy": 2.6}}
    service = [
        {"id": "flow-drag", "kind": "imposed", "title": T(f"Air drag on the splitters, {DRAG_N:.0f} N along the flow", f"Strömungswiderstand an den Kulissen, {DRAG_N:.0f} N in Luftrichtung"), "bone": "casing", "x": L / 2, "y": HC / 2, "z": 0, "fxN": DRAG_N, "fyN": 0, "source": "authored-estimate", "reference": "vdi-2081-1"},
        {"id": "inlet-connection", "kind": "imposed", "title": T("Flexible duct connection on the inflow flange, 20 N", "Elastischer Kanalanschluss am Eintrittsflansch, 20 N"), "anchor": "inlet-flange", "fxN": 0, "fyN": -20, "source": "authored-estimate"},
        {"id": "outlet-connection", "kind": "imposed", "title": T("Flexible duct connection on the outflow flange, 20 N", "Elastischer Kanalanschluss am Austrittsflansch, 20 N"), "anchor": "outlet-flange", "fxN": 0, "fyN": -20, "source": "authored-estimate"},
    ]
    poses = [
        {"id": "stored", "title": T("Stored on bearers", "Auf Kanthölzern gelagert"), "description": T(
            "Dismantled and dusty, the silencer stands with its casing floor on two squared timbers in the hall of the component exchange, all four splitters in their guides, both flanges open.",
            "Ausgebaut und staubig steht der Schalldämpfer mit seinem Gehäuseboden auf zwei Kanthölzern in der Halle der Bauteilbörse, alle vier Kulissen in ihren Führungen, beide Flansche offen."),
         "bones": {}, "ground": "authored", "contacts": ground, "thermal": {"operating": off, "regions": binding(regions, True), "emitters": {"supply-air": 0}}, "loads": []},
        {"id": "splitter-pulled", "title": T("Right splitter pulled out", "Rechte Kulisse herausgezogen"), "description": T(
            f"For inspection the right splitter is drawn 0.75 m out of the outflow end along the duct axis; 0.5 m of it stay in the guides and a worker carries its nose with {HANDS_N:.0f} N. Its perforated face shows, and near its nose the torn fleece with the yellow wool behind it.",
            f"Zur Kontrolle ist die rechte Kulisse in Kanalachse 0,75 m aus dem Austrittsende gezogen; 0,5 m bleiben in den Führungen, ein Arbeiter trägt ihre Nase mit {HANDS_N:.0f} N. Ihre Lochblechfläche wird sichtbar und nahe ihrer Nase das gerissene Vlies mit der gelben Wolle dahinter."),
         "bones": {"splitter-1": {"dx": 0.75}}, "ground": "authored", "contacts": ground, "thermal": {"operating": off, "regions": binding(regions, True), "emitters": {"supply-air": 0}},
         "loads": [{"id": "hands", "kind": "imposed", "title": T(f"A worker carries the nose of the splitter, {HANDS_N:.0f} N upwards", f"Ein Arbeiter trägt die Nase der Kulisse, {HANDS_N:.0f} N nach oben"), "anchor": "splitter-grip", "fxN": 0, "fyN": HANDS_N, "source": "authored-estimate"}]},
        {"id": "lifted", "title": T("Lifted on the chain sling", "Am Kettengehänge angehoben"), "description": T(
            f"A four-leg chain sling hooked into the four lugs hangs the {M_SILENCER:.0f} kg silencer 0.50 m above its bearers; the bearers stay on the floor.",
            f"Ein vierstrangiges Kettengehänge in den vier Ösen hält den {M_SILENCER:.0f} kg schweren Schalldämpfer 0,50 m über seinen Kanthölzern; die Kanthölzer bleiben am Boden."),
         "bones": {"casing": {"dy": 0.5}}, "ground": "authored", "contacts": lugs, "thermal": {"operating": off, "regions": binding(regions, False), "emitters": {"supply-air": 0}}, "loads": []},
        {"id": "reinstalled", "title": T("Reinstalled in the duct run, air flowing", "Im Kanalzug wieder eingebaut, durchströmt"), "description": T(
            f"Hung again by four threaded rods at its lugs with the casing floor 2.7 m above the plant-room floor, flanged into a supply-air duct: {FLOW_M3S * 3600:.0f} m3/h of {SUPPLY_C:.0f} degC air pass the five gaps at {FLOW_M3S / GAP_AREA:.1f} m/s, casing and splitters warm up and the air leaves the outflow end; the bearers lie below on the floor.",
            f"An vier Gewindestangen an seinen Ösen wieder aufgehängt, der Gehäuseboden 2,7 m über dem Boden der Zentrale, in einen Zuluftkanal eingeflanscht: {FLOW_M3S * 3600:.0f} m3/h Luft mit {SUPPLY_C:.0f} °C strömen mit {FLOW_M3S / GAP_AREA:.1f} m/s durch die fünf Spalte, Gehäuse und Kulissen erwärmen sich, und die Luft verlässt das Austrittsende; die Kanthölzer liegen darunter am Boden."),
         "bones": hung, "ground": "authored", "contacts": lugs, "thermal": {"operating": {"airflow": 1}, "regions": binding(regions, False), "emitters": {"supply-air": 1}}, "loads": service},
        {"id": "reinstalled-off", "title": T("Reinstalled in the duct run, fan off", "Im Kanalzug wieder eingebaut, Ventilator aus"), "description": T(
            "The same place in the duct run with the fan off: the silencer hangs cold at plant-room temperature, only its weight and the two duct connections load the four rods.",
            "Derselbe Platz im Kanalzug bei abgeschaltetem Ventilator: der Schalldämpfer hängt kalt bei der Temperatur der Zentrale, nur sein Gewicht und die zwei Kanalanschlüsse belasten die vier Stangen."),
         "bones": hung, "ground": "authored", "contacts": lugs, "thermal": {"operating": off, "regions": binding(regions, False), "emitters": {"supply-air": 0}}, "loads": service[1:]},
    ]
    clips = [
        {"id": "lift", "title": T("Lift off the bearers", "Von den Kanthölzern abheben"), "description": T(
            "The chain sling takes the weight after two seconds and the crane lifts the silencer 0.50 m clear of its bearers in six seconds.",
            "Das Kettengehänge übernimmt nach zwei Sekunden das Gewicht, und der Kran hebt den Schalldämpfer in sechs Sekunden 0,50 m über seine Kanthölzer."),
         "durationS": 10, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 8, "pose": "lifted", "ease": "smooth"}, {"t": 10, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 2.2} for a in ground] + [{"anchor": a, "fromS": 2, "toS": 10} for a in lugs],
         "phases": [{"id": "sling-on", "fromS": 0, "toS": 2, "title": T("Slinging", "Anschlagen")}, {"id": "hoist", "fromS": 2, "toS": 8, "title": T("Hoisting", "Heben")}, {"id": "hold", "fromS": 8, "toS": 10, "title": T("Holding", "Halten")}],
         "events": [{"t": 2.2, "kind": "contact-off", "title": T("Casing leaves the bearers", "Gehäuse verlässt die Kanthölzer"), "target": "casing"}],
         "tracks": []},
        {"id": "pull-splitter", "title": T("Pull the right splitter", "Rechte Kulisse ziehen"), "description": T(
            "A worker grips the outflow nose of the right splitter after one second and draws it 0.75 m out of its guides in five seconds, then holds it for inspection.",
            "Ein Arbeiter greift nach einer Sekunde die Austrittsnase der rechten Kulisse und zieht sie in fünf Sekunden 0,75 m aus ihren Führungen, dann hält er sie zur Kontrolle."),
         "durationS": 8, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 6, "pose": "splitter-pulled", "ease": "smooth"}, {"t": 8, "pose": "splitter-pulled", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 8} for a in ground],
         "phases": [{"id": "grip", "fromS": 0, "toS": 1, "title": T("Gripping", "Greifen")}, {"id": "draw", "fromS": 1, "toS": 6, "title": T("Drawing out", "Herausziehen")}, {"id": "inspect", "fromS": 6, "toS": 8, "title": T("Inspecting", "Prüfen")}],
         "events": [{"t": 1, "kind": "contact-on", "title": T("Hands on the nose", "Hände an der Nase"), "target": "splitter-1"}],
         "tracks": []},
        {"id": "fan-start", "title": T("Fan start after reinstallation", "Ventilatorstart nach dem Wiedereinbau"), "description": T(
            f"The reinstalled silencer hangs cold; the fan starts after thirty seconds and runs up to the design flow in one minute, and the {SUPPLY_C:.0f} degC air warms casing and splitters over the next minutes.",
            f"Der wieder eingebaute Schalldämpfer hängt kalt; der Ventilator startet nach dreißig Sekunden und läuft in einer Minute auf den Auslegungsstrom hoch, und die Luft mit {SUPPLY_C:.0f} °C erwärmt Gehäuse und Kulissen in den folgenden Minuten."),
         "durationS": 600, "fps": 1, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-off", "ease": "step"}, {"t": 30, "pose": "reinstalled", "ease": "step"}, {"t": 600, "pose": "reinstalled", "ease": "step"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 600} for a in lugs],
         "phases": [{"id": "still", "fromS": 0, "toS": 30, "title": T("Still", "Stillstand")}, {"id": "run-up", "fromS": 30, "toS": 90, "title": T("Run-up", "Hochlauf")}, {"id": "design", "fromS": 90, "toS": 600, "title": T("Design flow", "Auslegungsstrom")}],
         "events": [{"t": 30, "kind": "operating", "title": T("Fan starts", "Ventilator startet"), "target": "airflow"}, {"t": 90, "kind": "operating", "title": T("Design flow reached", "Auslegungsstrom erreicht"), "target": "airflow"}],
         "tracks": [{"target": "operating:airflow", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]},
                    {"target": "emitter:supply-air", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]}]},
    ]
    asset = {
        "id": SLUG, "category": "components", "title": T("Used Splitter Silencer", "Gebrauchter Kulissenschalldämpfer"), "summary": SUMMARY,
        "tags": tags(), "provenance": PROVENANCE,
        "dimensions": {"heightM": r6(TOP), "widthM": L, "depthM": 2 * BEARER_HALF, "massKg": r6(M_TOTAL)},
        "materials": MATERIALS, "rig": {"kind": "mechanical", "root": "floor", "bones": bones},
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
    print(f"[DEBUG] casing {M_CASING:.2f} kg " + ", ".join(f"{k} {m:.2f}" for k, m in M_CASING_PARTS.items()))
    print(f"[DEBUG] splitter {M_SPL:.2f} kg " + ", ".join(f"{k} {m:.2f}" for k, m in M_SPL_PARTS.items()))
    print(f"[DEBUG] silencer {M_SILENCER:.2f} kg; bearers {M_BEARER:.2f} kg; total {M_TOTAL:.2f} kg; gap area {GAP_AREA:.3f} m2")
    print(f"[DEBUG] casing A {SEC_CASING_A:.5f} I {SEC_CASING_I:.4e}; splitter A {SEC_SPL_A:.6f} I {SEC_SPL_I:.4e}")
