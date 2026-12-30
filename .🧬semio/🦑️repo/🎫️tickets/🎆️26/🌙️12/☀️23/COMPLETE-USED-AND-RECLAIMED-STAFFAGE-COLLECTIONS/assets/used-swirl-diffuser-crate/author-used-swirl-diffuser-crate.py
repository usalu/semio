"""🌀 Authoritative generator of the used swirl diffusers in a mesh box pallet: every hand-chosen number of the ten 600 x 600 mm ceiling swirl diffusers with their low plenum boxes and DN 200 spigots, stacked in a 1240 x 835 x 970 mm mesh box pallet, drawn in 2D and modelled in 3D scale by scale, written to 🔣️.json next to this file."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
TICKET = os.path.dirname(os.path.dirname(HERE))
SLUG = "used-swirl-diffuser-crate"


def T(en, de):
    """🗣 A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """✂ A number rounded to the micrometre."""
    return round(v + 0.0, 6)


XO, ZO, HO = 0.62, 0.4175, 0.97
XI, ZI = 0.60, 0.40
FOOT_H, FOOT_TOP, FOOT_BOT, FOOT_Z = 0.10, 0.16, 0.12, 0.10
BASE_TOP, BASE_W = 0.15, 0.04
FLOOR = 0.17
BOARD_W, BOARD_GAP = 0.156, 0.005
RIM_Y, RIM_W = 0.93, 0.025
POST, POST_T = 0.04, 0.003
WIRE = 0.005
LONG_VZ, LONG_HZ = 0.4075, 0.4025
END_VX, END_HX = 0.6075, 0.6025
RAIL_Y0, RAIL_Y1, RAIL_T = 0.55, 0.58, 0.008
FLAP_X, FLAP_Y0, FLAP_Y1, FLAP_BAR, FLAP_T = 0.57, 0.58, 0.93, 0.025, 0.008
PLATE_X, PLATE_Y0, PLATE_Y1, PLATE_T = 0.13, 0.19, 0.34, 0.0015

F, FT = 0.595, 0.008
B, BH, BT = 0.567, 0.13, 0.0007
HF, HB = F / 2, B / 2
SP_R, SP_L = 0.099, 0.045
N_BOX, N_TOP = FT + BH, FT + BH + SP_L
LUG_W, LUG_H, LUG_T, LUG_A = 0.04, 0.03, 0.0015, 0.22
BLADES, BLADE_R0, BLADE_R1, BLADE_W = 24, 0.075, 0.205, 0.016
SKIN = 0.0005
YC = FLOOR + HF
ROW_Z = (-(N_TOP * 2 + SKIN), -SKIN, SKIN, N_TOP * 2 + SKIN)
TEE_W, TEE_H, TEE_T, TEE_WEB = 0.024, 0.038, 0.001, 0.0015
GRID_X, GRID_Z = 0.5995, 0.30
TOP_Y0 = FLOOR + F + TEE_T
TOP_Y1 = TOP_Y0 + N_TOP
XL, XR = -0.30, 0.30
FLEX_R, FLEX_N0, FLEX_N1 = 0.103, 0.153, 0.201
TAIL = [("a", -0.12, -0.045, 0.836, -0.093), ("b", -0.045, 0.04, 0.816, -0.1015), ("c", 0.04, 0.12, 0.845, -0.094)]
DUCT_N0, DUCT_N1, DUCT_DY = FT, FT + 0.11, 0.145
ROD_L, HOLE_N, BLANK = 0.46, N_BOX + 0.018, 15
CEILING = 2.70
HUNG_DY = CEILING - TOP_Y0
TAKEN_DY = 0.45
FORK_DY = 0.30

ORIGIN = {"floor": (0.0, 0.0), "crate": (-XI, 0.16), "mesh": (-XI, 0.20), "stack": (-XI, FLOOR), "ceiling-grid": (0.0, TOP_Y0), "diffuser-1": (0.0, TOP_Y0), "duct-collar": (0.0, TOP_Y0)}
STAND = [("u1", XL, ROW_Z[0], 1), ("u2", XR, ROW_Z[0], 1), ("u3", XL, ROW_Z[1], -1), ("u4", XR, ROW_Z[1], -1),
         ("u5", XL, ROW_Z[2], 1), ("u6", XR, ROW_Z[2], 1), ("u7", XL, ROW_Z[3], -1), ("u8", XR, ROW_Z[3], -1)]
UNITS = [(uid, "stack", {"kind": "stand", "cx": cx, "zf": zf, "s": s}) for uid, cx, zf, s in STAND]
UNITS.append(("u9", "stack", {"kind": "flat", "cx": XL, "y0": TOP_Y0}))
UNITS.append(("d1", "diffuser-1", {"kind": "flat", "cx": XR, "y0": TOP_Y0}))

STEEL = 7850.0
WIRE_A = math.pi / 4 * WIRE ** 2
LONG_VX = [r6(-0.55 + 0.05 * k) for k in range(23)]
FLAP_VX = [r6(-0.50 + 0.05 * k) for k in range(21)]
WALL_HY = [r6(0.20 + 0.05 * k) for k in range(15)]
FRONT_LOW_HY = [r6(0.20 + 0.05 * k) for k in range(7)]
FRONT_UP_HY = [r6(0.65 + 0.05 * k) for k in range(5)]
END_VZ = [r6(-0.35 + 0.05 * k) for k in range(15)]
M_MESH = WIRE_A * STEEL * (23 * 0.78 + 15 * 1.16 + 23 * 0.40 + 21 * 0.30 + 12 * 1.16 + 2 * (15 * 0.78 + 15 * 0.755))
M_BOARDS = 5 * BOARD_W * 0.02 * 2 * XI * 450.0
M_CRATE_TARE = 85.0
M_CRATE = M_CRATE_TARE - M_MESH
M_FACE = (F * F * 0.001 + 4 * F * FT * 0.001) * STEEL + BLADES * 0.012 + 0.05
M_PLENUM = ((B * B - math.pi * SP_R ** 2) + 4 * B * BH + 2 * math.pi * SP_R * SP_L) * BT * STEEL + 0.35 + 4 * LUG_W * LUG_H * LUG_T * STEEL
M_UNIT = M_FACE + M_PLENUM
M_FLEX = 0.18
M_DUCT = 0.10
M_RODS = 2 * ROD_L * 0.39
M_GRID = (2 * 2 * GRID_X + 3 * 2 * GRID_Z) * 0.35
M_HAND = M_UNIT + M_DUCT + 2 * M_RODS
M_HUNG = M_HAND + M_GRID
M_STACK = 9 * M_UNIT + M_FLEX
M_TOTAL = M_CRATE_TARE + M_STACK + M_HUNG

FLOW_M3S = 0.1
ROOM_C, SUPPLY_DT = 24.0, -8.0
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
AREA = {"crate-frame": 2.6, "mesh": 1.87, "floor-boards": 2.1, "stored-faces": 2.5, "stored-plenums": 6.28, "outlet-face": 0.72, "outlet-plenum": 1.24, "ceiling-grid": 0.55, "flexible-duct": 0.36}


def box(sid, bone, lo, hi, material, tone, role="body", **extra):
    """🧊 A box solid from world bounds (x0, y0, z0) and (x1, y1, z1) in the rest frame of its bone."""
    ox, oy = ORIGIN[bone]
    s = {"id": sid, "kind": "box", "bone": bone, "material": material, "role": role, "tone": tone,
         "size": [r6(hi[0] - lo[0]), r6(hi[1] - lo[1]), r6(hi[2] - lo[2])],
         "transform": {"translation": [r6((lo[0] + hi[0]) / 2 - ox), r6((lo[1] + hi[1]) / 2 - oy), r6((lo[2] + hi[2]) / 2)]}}
    s.update(extra)
    return s


def ext(sid, bone, plane, pts, a0, a1, material, tone, holes=None, role="body", **extra):
    """🧱 An extrusion from world coordinates: plane xy holds (x, y) pushed along z, yz holds (y, z) pushed along x, zx holds (z, x) pushed along y."""
    ox, oy = ORIGIN[bone]

    def m(p):
        if plane == "xy":
            return [r6(p[0] - ox), r6(p[1] - oy)]
        if plane == "yz":
            return [r6(p[0] - oy), r6(p[1])]
        return [r6(p[0]), r6(p[1] - ox)]
    off = {"xy": 0.0, "yz": ox, "zx": oy}[plane]
    a0, a1 = sorted((a0, a1))
    s = {"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": role, "tone": tone, "plane": plane,
         "profile": [m(p) for p in pts], "from": r6(a0 - off), "to": r6(a1 - off)}
    if holes:
        s["holes"] = [[m(p) for p in h] for h in holes]
    s.update(extra)
    return s


def sq(c1, c2, h1, h2, hole=False):
    """🔲 A rectangle about (c1, c2) with half sizes h1 and h2, counter-clockwise, or clockwise as a hole."""
    pts = [(c1 - h1, c2 - h2), (c1 + h1, c2 - h2), (c1 + h1, c2 + h2), (c1 - h1, c2 + h2)]
    return [pts[0], pts[3], pts[2], pts[1]] if hole else pts


def circ(c1, c2, r, n=24, hole=False):
    """⭕ A regular polygon standing for a circle, counter-clockwise, or clockwise as a hole."""
    pts = [(c1 + r * math.cos(2 * math.pi * k / n), c2 + r * math.sin(2 * math.pi * k / n)) for k in range(n)]
    return pts[::-1] if hole else pts


def wire(sid, bone, axis, c1, c2, a0, a1, d, count, step, tone=0.45, **extra):
    """🧵 A round wire as an octagonal extrusion along x, y or z, repeated count times by step."""
    plane = {"x": "yz", "y": "zx", "z": "xy"}[axis]
    s = ext(sid, bone, plane, circ(c1, c2, d / 2, 8), a0, a1, "galvanised-steel", tone, slender=True, **extra)
    if count > 1:
        s["repeat"] = {"count": count, "translation": [r6(v) for v in step]}
    return s


def P(o, a, b, n):
    """🧭 A point of a diffuser unit in world coordinates: a and b in the face plane, n from the face outwards to the spigot."""
    if o["kind"] == "stand":
        return (o["cx"] + a, YC + b, o["zf"] + o["s"] * n)
    return (o["cx"] + a, o["y0"] + n, b)


def ubox(sid, bone, o, a, b, n, material, tone, **extra):
    """📦 A box of a diffuser unit from its ranges in the unit frame."""
    p, q = P(o, a[0], b[0], n[0]), P(o, a[1], b[1], n[1])
    return box(sid, bone, tuple(min(u, v) for u, v in zip(p, q)), tuple(max(u, v) for u, v in zip(p, q)), material, tone, **extra)


def uplate(sid, bone, o, half, n0, n1, material, tone, hole_half=None, hole_r=None, **extra):
    """🪟 A square plate or ring of a diffuser unit normal to its axis, with a square or round hole."""
    if o["kind"] == "stand":
        plane, c1, c2 = "xy", o["cx"], YC
        a0, a1 = o["zf"] + o["s"] * n0, o["zf"] + o["s"] * n1
    else:
        plane, c1, c2 = "zx", 0.0, o["cx"]
        a0, a1 = o["y0"] + n0, o["y0"] + n1
    holes = None
    if hole_half:
        holes = [sq(c1, c2, hole_half, hole_half, hole=True)]
    if hole_r:
        holes = [circ(c1, c2, hole_r, hole=True)]
    return ext(sid, bone, plane, sq(c1, c2, half, half), a0, a1, material, tone, holes=holes, **extra)


def uaxis(o, bone):
    """🧲 Axis and origin of a diffuser unit in the frame of its bone."""
    ox, oy = ORIGIN[bone]
    p = P(o, 0, 0, 0)
    axis = [0, 0, o["s"]] if o["kind"] == "stand" else [0, 1, 0]
    return axis, [r6(p[0] - ox), r6(p[1] - oy), r6(p[2])]


def utube(sid, bone, o, r_in, r_out, n0, n1, material, tone, **extra):
    """🥫 A round tube of a diffuser unit about its axis, or a filled cylinder when r_in is 0."""
    axis, origin = uaxis(o, bone)
    if r_in > 0:
        profile = [[n0, r_in], [n1, r_in], [n1, r_out], [n0, r_out], [n0, r_in]]
    else:
        profile = [[n0, 0], [n0, r_out], [n1, r_out], [n1, 0]]
    s = {"id": sid, "kind": "revolve", "bone": bone, "material": material, "role": "body", "tone": tone, "profile": [[r6(u), r6(v)] for u, v in profile], "axis": axis, "origin": origin}
    s.update(extra)
    return s


def ublades(sid, bone, o, start, count):
    """🌪 A run of radial black blades as texture sheets on the face of a unit, starting at blade index start."""
    axis, origin = uaxis(o, bone)
    th = 2 * math.pi * start / BLADES
    rm, ln = (BLADE_R0 + BLADE_R1) / 2, BLADE_R1 - BLADE_R0
    p = P(o, 0, 0, -SKIN / 2)
    ox, oy = ORIGIN[bone]
    if o["kind"] == "stand":
        size, rot = [ln, BLADE_W, SKIN], [0, 0, math.sin(th / 2), math.cos(th / 2)]
        tr = [p[0] - ox + rm * math.cos(th), p[1] - oy + rm * math.sin(th), p[2]]
        ax = [0, 0, 1]
    else:
        size, rot = [ln, SKIN, BLADE_W], [0, math.sin(th / 2), 0, math.cos(th / 2)]
        tr = [p[0] - ox + rm * math.cos(th), p[1] - oy, p[2] - rm * math.sin(th)]
        ax = [0, 1, 0]
    return {"id": sid, "kind": "box", "bone": bone, "material": "black-polystyrene", "role": "detail", "tone": 0.15, "size": size, "texture": True, "sheet": True,
            "transform": {"translation": [r6(v) for v in tr], "rotation": [r6(v) for v in rot]},
            "repeat": {"count": count, "rotationAxis": ax, "rotationRad": r6(2 * math.pi / BLADES), "origin": [origin[0], origin[1], r6(p[2])] if o["kind"] == "stand" else [origin[0], r6(p[1] - oy), origin[2]]}}


class Lists:
    """🗃 The three solid lists of one scale: every body solid may name its thermal region and the bone it is a structure member of."""

    def __init__(self):
        self.body, self.thermal, self.structure = [], [], []

    def add(self, solid, region=None, member=None, layer=None):
        self.body.append(solid)
        if region:
            t = {"id": f"th-{solid['id']}", "of": solid["id"], "region": region}
            if layer:
                t["layer"] = layer
            self.thermal.append(t)
        if member:
            self.structure.append({"id": f"member-{solid['id']}", "of": solid["id"], "member": member, "part": "member"})
        return solid


def face_region(uid):
    """🎯 The thermal regions of a unit: the reinstalled one has its own."""
    return ("outlet-face", "outlet-plenum") if uid == "d1" else ("stored-faces", "stored-plenums")


def feet(v, top=FOOT_TOP, bot=FOOT_BOT):
    """🦶 The four pressed corner feet as trapezoid prisms under the base frame."""
    for sx, nx in ((-1, "rear"), (1, "front")):
        for sz, nz in ((-1, "right"), (1, "left")):
            x0, x1 = sorted((sx * XO, sx * (XO - top)))
            inset = (top - bot) / 2
            pts = [(x0 + inset, 0.0), (x1 - inset, 0.0), (x1, FOOT_H), (x0, FOOT_H)]
            z0, z1 = sorted((sz * ZO, sz * (ZO - FOOT_Z)))
            v.add(ext(f"foot-{nx}-{nz}", "crate", "xy", pts, z0, z1, "galvanised-steel", 0.55), region="crate-frame", member="crate")


def posts(v, hollow=True):
    """🏛 The four corner posts of square hollow section 40 x 40 x 3 mm."""
    for sx, nx in ((-1, "rear"), (1, "front")):
        for sz, nz in ((-1, "right"), (1, "left")):
            cz, cx = sz * (ZO - POST / 2), sx * (XO - POST / 2)
            holes = [sq(cz, cx, POST / 2 - POST_T, POST / 2 - POST_T, hole=True)] if hollow else None
            v.add(ext(f"post-{nx}-{nz}", "crate", "zx", sq(cz, cx, POST / 2, POST / 2), FOOT_H, HO, "galvanised-steel", 0.6, holes=holes), region="crate-frame", member="crate")


def rings(v, rim_w=RIM_W):
    """🖼 The base frame under the floor and the top rim as rectangular rings."""
    v.add(ext("base-frame", "crate", "zx", sq(0, 0, ZO, XO), FOOT_H, BASE_TOP, "galvanised-steel", 0.6, holes=[sq(0, 0, ZO - BASE_W, XO - BASE_W, hole=True)]), region="crate-frame", member="crate")
    v.add(ext("top-rim", "crate", "zx", sq(0, 0, ZO, XO), RIM_Y, HO, "galvanised-steel", 0.6, holes=[sq(0, 0, ZO - rim_w, XO - rim_w, hole=True)]), region="crate-frame", member="crate")


def joints_and_masses(scale, d1=True):
    """⚖ The seats of the stack on the floor boards and of the top diffuser on the stack, and the centres of mass."""
    pad = max(FEATURE[scale], 0.008)
    mr = max(0.02, FEATURE[scale] / 2)
    out = [dict(box("joint-stack-seat", "stack", (-0.5975, FLOOR - pad / 2, ROW_Z[0]), (0.5975, FLOOR + pad / 2, ROW_Z[3]), "softwood", 0.5, role="detail"), member="stack", part="joint"),
           dict(box("joint-d1-seat", "diffuser-1", (XR - HF, TOP_Y0 - pad / 2, -HF), (XR + HF, TOP_Y0 + pad / 2, HF), "powder-coated-steel", 0.5, role="detail"), member="diffuser-1", part="joint")]
    for sid, bone, material, (x, y, z) in (("mass-crate", "crate", "galvanised-steel", (0.035, 0.40, 0.0)), ("mass-mesh", "mesh", "galvanised-steel", (-0.035, 0.56, 0.0)),
                                           ("mass-stack", "stack", "galvanised-steel", (-0.035, 0.51, 0.0)), ("mass-d1", "diffuser-1", "galvanised-steel", (XR, TOP_Y0 + 0.07, 0.0))):
        ox, oy = ORIGIN[bone]
        out.append({"id": sid, "kind": "ellipsoid", "bone": bone, "material": material, "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [r6(x - ox), r6(y - oy), z]}, "member": bone, "part": "mass"})
    return out


def ceiling_grid(v, width, region="ceiling-grid"):
    """🔳 The piece of ceiling grid with two fields of 600 x 600 mm in which the two top diffusers lie: the flanges as one sheet frame, five webs standing on it."""
    x, z, y = GRID_X, GRID_Z + width / 2, TOP_Y0
    cells = [sq(0, sx * (GRID_X / 2 - width / 4), GRID_Z - width / 2, (GRID_X - 1.5 * width) / 2, hole=True) for sx in (-1, 1)]
    v.add(ext("grid-flanges", "ceiling-grid", "zx", sq(0, 0, z, x), y - TEE_T, y, "powder-coated-steel", 0.88, holes=cells, sheet=True), region=region, member="ceiling-grid")
    for sz, name in ((-1, "right"), (1, "left")):
        v.add(box(f"grid-runner-{name}", "ceiling-grid", (-x, y, sz * GRID_Z - TEE_WEB / 2), (x, y + TEE_H, sz * GRID_Z + TEE_WEB / 2), "powder-coated-steel", 0.85, sheet=True), region=region, member="ceiling-grid")
    for name, x0 in (("rear", -x), ("middle", -TEE_WEB / 2), ("front", x - TEE_WEB)):
        v.add(box(f"grid-cross-{name}", "ceiling-grid", (x0, y, -GRID_Z + TEE_WEB / 2), (x0 + TEE_WEB, y + TEE_H, GRID_Z - TEE_WEB / 2), "powder-coated-steel", 0.85, sheet=True), region=region, member="ceiling-grid")


def hangers(v, r, n, z_rear, z_front, slender=True):
    """🪝 The four hanger rods in the frames of their bones, folded down along the lugs: r is the radius, n the height of the folded rods above the face, z the lateral place of each pair."""
    for name, side, z in (("rear", 1, z_rear), ("front", -1, z_front)):
        for sz, nz in ((-1, "right"), (1, "left")):
            pts = [[r6(a + side * (n - HOLE_N)), r6(b + sz * z)] for a, b in circ(0, 0, r, 8)]
            v.add({"id": f"hanger-{name}-{nz}", "kind": "extrude", "bone": f"hangers-{name}", "material": "galvanised-steel", "role": "body", "tone": 0.45, "plane": "yz", "profile": pts, "from": -0.01, "to": r6(ROD_L - 0.01), **({"slender": True} if slender else {})},
                  region="ceiling-grid", member=f"hangers-{name}")


def duct_collar(v, filled=False):
    """🌬 The loose piece of flexible duct: stored inside the plenum box of the top diffuser, pulled over its spigot when reinstalled."""
    d1 = UNITS[9][2]
    v.add(utube("duct-collar", "duct-collar", d1, 0 if filled else FLEX_R - 0.0025, FLEX_R, DUCT_N0, DUCT_N1, "aluminium-flex", 0.5), region="flexible-duct", member="duct-collar")


def tail_section(y_end, z_in):
    """🪢 The section (y, z) of the flattened end of the flexible duct: from the spigot over the lid, over its near edge and down in front of the plenum box."""
    lid = TOP_Y0 + N_BOX
    return [(lid, z_in), (lid + 0.022, z_in), (lid + 0.024, -0.262), (lid + 0.016, -0.298), (lid - 0.006, -0.318), (lid - 0.035, -0.332), (y_end, -0.342),
            (y_end, -0.318), (lid - 0.035, -0.307), (lid - 0.012, -0.297), (lid, -0.284)]


def outlet_patches(scale):
    """💨 The two outlet patches of the swirl jets under the face of the reinstalled diffuser."""
    pt = max(FEATURE[scale], 0.004)
    return [dict(box(f"th-outlet-{name}", "diffuser-1", (XR + side * 0.2 - 0.04, TOP_Y0 - pt, -0.04), (XR + side * 0.2 + 0.04, TOP_Y0, 0.04), "powder-coated-steel", 0.5, role="detail"), region="outlet-face", tags=[f"swirl-{name}"])
            for side, name in ((-1, "left"), (1, "right"))]


def volume_50():
    """🧊 The 1:50 model: every part of the mesh box and of the ten diffusers."""
    v = Lists()
    feet(v)
    rings(v)
    posts(v)
    for k in range(5):
        z0 = -ZI + k * (BOARD_W + BOARD_GAP)
        v.add(box(f"board-{k}", "crate", (-XI, BASE_TOP, z0), (XI, FLOOR, z0 + BOARD_W), "softwood", 0.62), region="floor-boards", member="crate")
    v.add(box("mid-rail", "crate", (-XO + POST, RAIL_Y0, -ZO + 0.004), (XO - POST, RAIL_Y1, -ZO + 0.004 + RAIL_T), "galvanised-steel", 0.55), region="crate-frame", member="crate")
    v.add(ext("flap-frame", "crate", "xy", sq(0, (FLAP_Y0 + FLAP_Y1) / 2, FLAP_X, (FLAP_Y1 - FLAP_Y0) / 2), -ZO, -ZO + FLAP_T, "galvanised-steel", 0.55,
              holes=[sq(0, (FLAP_Y0 + FLAP_Y1) / 2, FLAP_X - FLAP_BAR, (FLAP_Y1 - FLAP_Y0) / 2 - FLAP_BAR, hole=True)]), region="crate-frame", member="crate")
    v.add(box("sign-plate", "crate", (-PLATE_X, PLATE_Y0, -LONG_VZ - WIRE / 2 - PLATE_T), (PLATE_X, PLATE_Y1, -LONG_VZ - WIRE / 2), "galvanised-steel", 0.7, sheet=True), region="crate-frame")
    m = lambda s: v.add(s, region="mesh", member="mesh")
    m(wire("mesh-back-v", "mesh", "y", LONG_VZ, LONG_VX[0], BASE_TOP, RIM_Y, WIRE, 23, (0.05, 0, 0)))
    m(wire("mesh-back-h", "mesh", "x", WALL_HY[0], LONG_HZ, -XO + POST, XO - POST, WIRE, 15, (0, 0.05, 0)))
    m(wire("mesh-front-low-v", "mesh", "y", -LONG_VZ, LONG_VX[0], BASE_TOP, RAIL_Y0, WIRE, 23, (0.05, 0, 0)))
    m(wire("mesh-front-low-h", "mesh", "x", FRONT_LOW_HY[0], -LONG_HZ, -XO + POST, XO - POST, WIRE, 7, (0, 0.05, 0)))
    m(wire("mesh-flap-v", "mesh", "y", -LONG_VZ, FLAP_VX[0], FLAP_Y0 + FLAP_BAR, FLAP_Y1 - FLAP_BAR, WIRE, 21, (0.05, 0, 0)))
    m(wire("mesh-flap-h", "mesh", "x", FRONT_UP_HY[0], -LONG_HZ, -FLAP_X + FLAP_BAR, FLAP_X - FLAP_BAR, WIRE, 5, (0, 0.05, 0)))
    for sx, name in ((-1, "rear"), (1, "front")):
        m(wire(f"mesh-end-{name}-v", "mesh", "y", END_VZ[0], sx * END_VX, BASE_TOP, RIM_Y, WIRE, 15, (0, 0, 0.05)))
        m(wire(f"mesh-end-{name}-h", "mesh", "z", sx * END_HX, WALL_HY[0], -ZO + POST, ZO - POST, WIRE, 15, (0, 0.05, 0)))
    for uid, bone, o in UNITS:
        rf, rp = face_region(uid)
        v.add(ubox(f"{uid}-face", bone, o, (-HF, HF), (-HF, HF), (0, FT), "powder-coated-steel", 0.92), region=rf, member=bone)
        v.add(uplate(f"{uid}-walls", bone, o, HB, FT, N_BOX - BT, "galvanised-steel", 0.76, hole_half=HB - BT), region=rp, member=bone)
        v.add(uplate(f"{uid}-top", bone, o, HB, N_BOX - BT, N_BOX, "galvanised-steel", 0.8, hole_r=SP_R - BT, sheet=True), region=rp)
        v.add(utube(f"{uid}-spigot", bone, o, SP_R - BT, SP_R, N_BOX - BT, N_TOP, "galvanised-steel", 0.7), region=rp)
        for sa, na in ((-1, "a"), (1, "b")):
            for sb, nb in ((-1, "c"), (1, "d")):
                b0, b1 = sorted((sb * HB, sb * (HB - LUG_T)))
                v.add(ubox(f"{uid}-lug-{na}{nb}", bone, o, (sa * LUG_A - LUG_W / 2, sa * LUG_A + LUG_W / 2), (b0, b1), (N_BOX, N_BOX + LUG_H), "galvanised-steel", 0.6, sheet=True), region=rp)
        if uid == "u1":
            v.add(ublades(f"{uid}-blades-a", bone, o, 0, BLANK))
            v.add(ublades(f"{uid}-blades-b", bone, o, BLANK + 1, BLADES - BLANK - 1))
        else:
            v.add(ublades(f"{uid}-blades", bone, o, 0, BLADES))
        cap = uplate(f"{uid}-cap", bone, o, 0.02, -SKIN, 0, "powder-coated-steel", 0.7, role="detail", texture=True, sheet=True)
        v.body.append(cap)
    o9 = UNITS[8][2]
    v.add(utube("u9-flex-remnant", "stack", o9, FLEX_R - 0.0025, FLEX_R, FLEX_N0, FLEX_N1, "aluminium-flex", 0.5), region="flexible-duct")
    for name, a0, a1, y_end, z_in in TAIL:
        v.add(ext(f"u9-flex-tail-{name}", "stack", "yz", tail_section(y_end, z_in), XL + a0, XL + a1, "aluminium-flex", 0.5), region="flexible-duct")
    ceiling_grid(v, TEE_W)
    hangers(v, 0.004, HOLE_N, 0.278, 0.2865)
    duct_collar(v)
    v.thermal += outlet_patches(50)
    v.structure += joints_and_masses(50)
    return {"status": "authored", "denominator": 50, "body": v.body, "thermal": v.thermal, "structure": v.structure, "decisions": DECISIONS_3D[50]}


def blade_ring(uid, bone, o, r0, r1):
    """💿 The blade zone of a face as one dark texture annulus on its outside."""
    ring = uplate(f"{uid}-blade-ring", bone, o, 0.0, -SKIN, 0, "black-polystyrene", 0.2, role="detail", texture=True, sheet=True)
    c1, c2 = (o["cx"], YC) if o["kind"] == "stand" else (0.0, o["cx"])
    ox, oy = ORIGIN[bone]
    loc = (lambda p: [r6(p[0] - ox), r6(p[1] - oy)]) if o["kind"] == "stand" else (lambda p: [r6(p[0]), r6(p[1] - ox)])
    ring["profile"] = [loc(p) for p in circ(c1, c2, r1)]
    ring["holes"] = [[loc(p) for p in circ(c1, c2, r0, hole=True)]]
    return ring


def volume_100():
    """🧊 The 1:100 model: the frame in its true sections, a typified mesh of 13 mm wires at 100 mm, the diffusers as face sheet, hollow box and spigot."""
    v = Lists()
    feet(v)
    rings(v)
    posts(v)
    v.add(box("floor-deck", "crate", (-XI, BASE_TOP, -ZI), (XI, FLOOR, ZI), "softwood", 0.62), region="floor-boards", member="crate")
    v.add(box("mid-rail", "crate", (-XO + POST, RAIL_Y0, -ZO + 0.004), (XO - POST, RAIL_Y1, -ZO + 0.004 + RAIL_T), "galvanised-steel", 0.55, slender=True), region="crate-frame", member="crate")
    v.add(ext("flap-frame", "crate", "xy", sq(0, (FLAP_Y0 + FLAP_Y1) / 2, FLAP_X, (FLAP_Y1 - FLAP_Y0) / 2), -ZO, -ZO + FLAP_T, "galvanised-steel", 0.55,
              holes=[sq(0, (FLAP_Y0 + FLAP_Y1) / 2, FLAP_X - FLAP_BAR, (FLAP_Y1 - FLAP_Y0) / 2 - FLAP_BAR, hole=True)], sheet=True), region="crate-frame", member="crate")
    v.add(box("sign-plate", "crate", (-PLATE_X, PLATE_Y0, -LONG_VZ - 0.0065 - PLATE_T), (PLATE_X, PLATE_Y1, -LONG_VZ - 0.0065), "galvanised-steel", 0.7, sheet=True), region="crate-frame")
    m = lambda s: v.add(s, region="mesh", member="mesh")
    d = 0.013
    m(wire("mesh-back-v", "mesh", "y", LONG_VZ, -0.5, BASE_TOP, RIM_Y, d, 11, (0.1, 0, 0), envelope=True))
    m(wire("mesh-back-h", "mesh", "x", 0.25, LONG_VZ, -XO + POST, XO - POST, d, 7, (0, 0.1, 0), envelope=True))
    m(wire("mesh-front-v", "mesh", "y", -LONG_VZ, -0.5, BASE_TOP, RIM_Y, d, 11, (0.1, 0, 0), envelope=True))
    m(wire("mesh-front-low-h", "mesh", "x", 0.25, -LONG_VZ, -XO + POST, XO - POST, d, 3, (0, 0.1, 0), envelope=True))
    m(wire("mesh-flap-h", "mesh", "x", 0.65, -LONG_VZ, -XO + POST, XO - POST, d, 3, (0, 0.1, 0), envelope=True))
    for sx, name in ((-1, "rear"), (1, "front")):
        m(wire(f"mesh-end-{name}-v", "mesh", "y", -0.3, sx * END_VX, BASE_TOP, RIM_Y, d, 7, (0, 0, 0.1), envelope=True))
        m(wire(f"mesh-end-{name}-h", "mesh", "z", sx * END_VX, 0.25, -ZO + POST, ZO - POST, d, 7, (0, 0.1, 0), envelope=True))
    for uid, bone, o in UNITS:
        rf, rp = face_region(uid)
        v.add(ubox(f"{uid}-face", bone, o, (-HF, HF), (-HF, HF), (0, FT), "powder-coated-steel", 0.92, sheet=True), region=rf, member=bone)
        v.add(uplate(f"{uid}-walls", bone, o, HB, FT, N_BOX - BT, "galvanised-steel", 0.76, hole_half=HB - BT), region=rp, member=bone)
        v.add(uplate(f"{uid}-top", bone, o, HB, N_BOX - BT, N_BOX, "galvanised-steel", 0.8, hole_r=SP_R - BT, sheet=True), region=rp, member="diffuser-1" if uid == "d1" else None)
        v.add(utube(f"{uid}-spigot", bone, o, SP_R - BT, SP_R, N_BOX - BT, N_TOP, "galvanised-steel", 0.7), region=rp)
        v.body.append(blade_ring(uid, bone, o, BLADE_R0, BLADE_R1))
    o9 = UNITS[8][2]
    v.add(utube("u9-flex-remnant", "stack", o9, FLEX_R - 0.0025, FLEX_R, FLEX_N0, FLEX_N1, "aluminium-flex", 0.5), region="flexible-duct")
    v.add(ext("u9-flex-tail", "stack", "yz", tail_section(0.83, -0.1015), XL - 0.12, XL + 0.12, "aluminium-flex", 0.5), region="flexible-duct")
    ceiling_grid(v, TEE_W)
    hangers(v, 0.0065, N_BOX + 0.0065, 0.272, 0.259)
    duct_collar(v)
    v.thermal += outlet_patches(100)
    v.structure += joints_and_masses(100)
    return {"status": "authored", "denominator": 100, "body": v.body, "thermal": v.thermal, "structure": v.structure, "decisions": DECISIONS_3D[100]}


RIM_W_200 = 0.03
RAIL_200 = 0.03


def volume_200():
    """🧊 The 1:200 model: frame, a typified mesh of 26 mm wires at 200 mm, each diffuser one block with its spigot."""
    v = Lists()
    feet(v)
    rings(v, rim_w=RIM_W_200)
    posts(v, hollow=False)
    v.add(box("floor-deck", "crate", (-XI, BASE_TOP, -ZI), (XI, FLOOR, ZI), "softwood", 0.62, sheet=True), region="floor-boards", member="crate")
    v.add(box("mid-rail", "crate", (-XO + POST, RAIL_Y0, -ZO), (XO - POST, RAIL_Y1, -ZO + RAIL_200), "galvanised-steel", 0.55), region="crate-frame", member="crate")
    m = lambda s: v.add(s, region="mesh", member="mesh")
    d = 0.026
    zc, xc = ZO - d / 2, XO - d / 2
    m(wire("mesh-back-v", "mesh", "y", zc, -0.4, BASE_TOP, RIM_Y, d, 5, (0.2, 0, 0), envelope=True))
    m(wire("mesh-back-h", "mesh", "x", 0.35, zc, -XO + POST, XO - POST, d, 3, (0, 0.2, 0), envelope=True))
    m(wire("mesh-front-v", "mesh", "y", -zc, -0.4, BASE_TOP, RIM_Y, d, 5, (0.2, 0, 0), envelope=True))
    m(wire("mesh-front-h", "mesh", "x", 0.35, -zc, -XO + POST, XO - POST, d, 2, (0, 0.4, 0), envelope=True))
    for sx, name in ((-1, "rear"), (1, "front")):
        m(wire(f"mesh-end-{name}-v", "mesh", "y", -0.2, sx * xc, BASE_TOP, RIM_Y, d, 3, (0, 0, 0.2), envelope=True))
        m(wire(f"mesh-end-{name}-h", "mesh", "z", sx * xc, 0.35, -ZO + POST, ZO - POST, d, 3, (0, 0.2, 0), envelope=True))
    for uid, bone, o in UNITS:
        rf, rp = face_region(uid)
        v.add(ubox(f"{uid}-face", bone, o, (-HF, HF), (-HF, HF), (0, FT), "powder-coated-steel", 0.92, sheet=True), region=rf, member=bone)
        top = N_TOP if o["kind"] == "stand" else N_BOX
        v.add(uplate(f"{uid}-shell", bone, o, HF, FT, top - BT, "galvanised-steel", 0.78, hole_half=HF - BT), region=rp, member=bone)
        v.add(uplate(f"{uid}-lid", bone, o, HF, top - BT, top, "galvanised-steel", 0.8, sheet=True), region=rp, member="diffuser-1" if uid == "d1" else None)
        if o["kind"] == "flat":
            v.add(utube(f"{uid}-spigot", bone, o, 0, SP_R, N_BOX, N_TOP, "galvanised-steel", 0.7), region=rp)
        v.body.append(blade_ring(uid, bone, o, 0.08, 0.2))
    ceiling_grid(v, 0.03)
    hangers(v, 0.0165, N_BOX + 0.0165, 0.265, 0.232, slender=False)
    duct_collar(v, filled=True)
    v.thermal += outlet_patches(200)
    v.structure += joints_and_masses(200)
    return {"status": "authored", "denominator": 200, "body": v.body, "thermal": v.thermal, "structure": v.structure, "decisions": DECISIONS_3D[200]}


SKID_W = 0.15


def volume_500():
    """🧊 The 1:500 model: the mesh box as one closed block on two skids, the stack and the top diffuser as blocks inside it; the thermal list keeps the box open at the top."""
    v = Lists()
    for sx, name in ((-1, "rear"), (1, "front")):
        x0, x1 = sorted((sx * XO, sx * (XO - SKID_W)))
        v.add(box(f"skid-{name}", "crate", (x0, 0.0, -ZO), (x1, FOOT_H, ZO), "galvanised-steel", 0.55), region="crate-frame", member="crate")
    v.add(box("box-block", "mesh", (-XO, FOOT_H, -ZO), (XO, HO, ZO), "galvanised-steel", 0.7, envelope=True), member="mesh")
    v.add(box("stack-block", "stack", (-0.5975, FLOOR, ROW_Z[0]), (0.5975, TOP_Y0, ROW_Z[3]), "galvanised-steel", 0.8), member="stack")
    v.add(box("stack-top", "stack", (XL - HF, TOP_Y0, -HF), (XL + HF, TOP_Y1, HF), "galvanised-steel", 0.8), region="stored-plenums", member="stack")
    v.add(box("d1-block", "diffuser-1", (XR - HF, TOP_Y0, -HF), (XR + HF, TOP_Y1, HF), "galvanised-steel", 0.8), member="diffuser-1")
    x, w = GRID_X, 0.075
    ring = [sq(0, sx * (x / 2 - w / 4), HF - w, (x - 1.5 * w) / 2, hole=True) for sx in (-1, 1)]
    v.add(ext("grid-frame", "ceiling-grid", "zx", sq(0, 0, HF, x), TOP_Y0, TOP_Y0 + w, "powder-coated-steel", 0.85, holes=ring), member="ceiling-grid")
    duct_collar(v, filled=True)
    hangers(v, 0.004, HOLE_N, 0.278, 0.2865)
    th = lambda s, region: v.thermal.append(dict(s, region=region))
    th(ext("th-grid", "ceiling-grid", "zx", sq(0, 0, HF, x), TOP_Y0, TOP_Y0 + TEE_T, "powder-coated-steel", 0.85, holes=ring, sheet=True), "ceiling-grid")
    th(ext("th-base-frame", "crate", "zx", sq(0, 0, ZO, XO), FOOT_H - 0.025, BASE_TOP, "galvanised-steel", 0.6, holes=[sq(0, 0, ZO - 0.075, XO - 0.075, hole=True)]), "crate-frame")
    th(box("th-floor-deck", "crate", (-XI, BASE_TOP, -ZI), (XI, FLOOR, ZI), "softwood", 0.62, sheet=True), "floor-boards")
    for name, lo, hi in (("back", (-XO, BASE_TOP, ZO - WIRE), (XO, HO, ZO)), ("front", (-XO, BASE_TOP, -ZO), (XO, HO, -ZO + WIRE)),
                         ("rear", (-XO, BASE_TOP, -ZO + WIRE), (-XO + WIRE, HO, ZO - WIRE)), ("end", (XO - WIRE, BASE_TOP, -ZO + WIRE), (XO, HO, ZO - WIRE))):
        th(box(f"th-mesh-{name}", "mesh", lo, hi, "galvanised-steel", 0.6, sheet=True), "mesh")
    th(box("th-stack-plenums", "stack", (-0.5975, FLOOR + 0.02, ROW_Z[0]), (0.5975, TOP_Y0, ROW_Z[3]), "galvanised-steel", 0.8), "stored-plenums")
    th(box("th-stack-faces", "stack", (-0.5975, FLOOR, ROW_Z[0]), (0.5975, FLOOR + 0.02, ROW_Z[3]), "powder-coated-steel", 0.92, sheet=True), "stored-faces")
    th(box("th-d1-face", "diffuser-1", (XR - HF, TOP_Y0, -HF), (XR + HF, TOP_Y0 + FT, HF), "powder-coated-steel", 0.92, sheet=True), "outlet-face")
    th(box("th-d1-box", "diffuser-1", (XR - HF, TOP_Y0 + FT, -HF), (XR + HF, TOP_Y1, HF), "galvanised-steel", 0.76), "outlet-plenum")
    v.thermal += outlet_patches(500)
    v.structure += joints_and_masses(500)
    return {"status": "authored", "denominator": 500, "body": v.body, "thermal": v.thermal, "structure": v.structure, "decisions": DECISIONS_3D[500]}


G, PC, BP, SW, AF = "galvanised-steel", "powder-coated-steel", "black-polystyrene", "softwood", "aluminium-flex"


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


def off(bone):
    """📍 The offset a side-elevation shape subtracts: the rest origin of its bone; front and plan shapes pass None and stay in rest coordinates."""
    return ORIGIN[bone] if bone else (0.0, 0.0)


def rc(bone, a0, b0, a1, b1):
    """▭ Rectangle geometry between two corners."""
    ox, oy = off(bone)
    a0, a1 = sorted((a0, a1))
    b0, b1 = sorted((b0, b1))
    return {"kind": "rect", "x": r6(a0 - ox), "y": r6(b0 - oy), "w": r6(a1 - a0), "h": r6(b1 - b0)}


def pl(bone, pts, closed=True):
    """🔷 Polygon or polyline geometry."""
    ox, oy = off(bone)
    return {"kind": "poly", "closed": closed, "points": [[r6(a - ox), r6(b - oy)] for a, b in pts]}


def el(bone, c1, c2, r1, r2=None):
    """🥚 Ellipse geometry."""
    ox, oy = off(bone)
    return {"kind": "ellipse", "cx": r6(c1 - ox), "cy": r6(c2 - oy), "rx": r6(r1), "ry": r6(r2 if r2 else r1)}


def pa(bone, polys=(), lines=()):
    """🧶 Path geometry from closed polygons and open strokes."""
    ox, oy = off(bone)
    d = []
    for pts in polys:
        d.append("M " + " L ".join(f"{r6(a - ox)} {r6(b - oy)}" for a, b in pts) + " Z")
    for pts in lines:
        d.append("M " + " L ".join(f"{r6(a - ox)} {r6(b - oy)}" for a, b in pts))
    return {"kind": "path", "d": " ".join(d)}


def stroke(sid, bone, geo, region, material, role="detail", tone=0.25, z=9.0):
    """🖋 An unfilled stroke shape."""
    return shape(sid, bone, role, z, tone, material, region, geo, filled=False)


def ze(z):
    """👁 Depth order of the side elevation seen from the right: nearer is larger."""
    return 5 - z


def blade_quads(cx, cy, skip=(), r0=BLADE_R0, r1=BLADE_R1, w=BLADE_W):
    """🍃 The radial blades of one face as quadrilaterals about its centre."""
    out = []
    for k in range(BLADES):
        if k in skip:
            continue
        a = 2 * math.pi * k / BLADES
        c, s = math.cos(a), math.sin(a)
        out.append([(cx + r0 * c + w / 2 * s, cy + r0 * s - w / 2 * c), (cx + r1 * c + w / 2 * s, cy + r1 * s - w / 2 * c), (cx + r1 * c - w / 2 * s, cy + r1 * s + w / 2 * c), (cx + r0 * c - w / 2 * s, cy + r0 * s + w / 2 * c)])
    return out


def grid(xs, y0, y1, ys, x0, x1):
    """🕸 Mesh strokes: verticals at xs from y0 to y1 and horizontals at ys from x0 to x1."""
    return [[(x, y0), (x, y1)] for x in xs] + [[(x0, y), (x1, y)] for y in ys]


def crate_elevation(e, scale):
    """🏗 The steel frame of the mesh box in the side elevation: feet, base frame, posts, rim and floor edge."""
    inset = (FOOT_TOP - FOOT_BOT) / 2
    for sx, name in ((-1, "rear"), (1, "front")):
        x0, x1 = sorted((sx * XO, sx * (XO - FOOT_TOP)))
        e.append(shape(f"foot-{name}", "crate", "body", ze(-ZO), 0.55, G, "crate-frame", pl("crate", [(x0 + inset, 0), (x1 - inset, 0), (x1, FOOT_H), (x0, FOOT_H)])))
        e.append(shape(f"post-{name}", "crate", "body", ze(-ZO) + 0.001, 0.6, G, "crate-frame", rc("crate", sx * XO, FOOT_H, sx * (XO - POST), HO)))
    if scale < 200:
        e.append(shape("floor-edge", "crate", "body", ze(-ZI), 0.62, SW, "floor-boards", rc("crate", -XI, BASE_TOP, XI, FLOOR)))
    e.append(shape("base-frame", "crate", "body", ze(-ZO), 0.6, G, "crate-frame" if scale < 200 else ["crate-frame", "floor-boards"], rc("crate", -XO, FOOT_H, XO, BASE_TOP if scale < 200 else FLOOR)))
    e.append(shape("top-rim", "crate", "body", ze(-ZO), 0.6, G, "crate-frame", rc("crate", -XO, RIM_Y, XO, HO)))


def crate_front(f, scale):
    """🚪 The steel frame of the mesh box seen from its front end: feet, base frame, posts and rim."""
    for sz, name in ((-1, "right"), (1, "left")):
        f.append(shape(f"foot-{name}", "crate", "body", 5 + XO, 0.55, G, "crate-frame", rc(None, sz * ZO, 0, sz * (ZO - FOOT_Z), FOOT_H)))
        f.append(shape(f"post-{name}", "crate", "body", 5 + XO + 0.001, 0.6, G, "crate-frame", rc(None, sz * ZO, FOOT_H, sz * (ZO - POST), HO)))
    f.append(shape("base-frame", "crate", "body", 5 + XO, 0.6, G, "crate-frame" if scale < 200 else ["crate-frame", "floor-boards"], rc(None, -ZO, FOOT_H, ZO, BASE_TOP if scale < 200 else FLOOR)))
    f.append(shape("top-rim", "crate", "body", 5 + XO, 0.6, G, "crate-frame", rc(None, -ZO, RIM_Y, ZO, HO)))


def rim_plan(p, rim_w):
    """🔳 The top rim of the mesh box from above as a ring."""
    p.append(shape("top-rim", "crate", "body", 5 + HO, 0.6, G, "crate-frame", pa(None, polys=[sq(0, 0, XO, ZO), sq(0, 0, XO - rim_w, ZO - rim_w, hole=True)])))


def flat_side(lst, uid, bone, cx, view, lugs=False):
    """🛏 A diffuser lying face down in a side view (elevation: along x, front: along z): face edge, plenum box and spigot."""
    b = bone if view == "e" else None
    c = cx if view == "e" else 0.0
    near = 5 + HF if view == "e" else 5 + cx + HF
    rf, rp = face_region(uid)
    lst.append(shape(f"{uid}-face", bone, "body", near, 0.92, PC, rf, rc(b, c - HF, TOP_Y0, c + HF, TOP_Y0 + FT)))
    lst.append(shape(f"{uid}-box", bone, "body", near - 0.014, 0.76, G, rp, rc(b, c - HB, TOP_Y0 + FT, c + HB, TOP_Y0 + N_BOX)))
    lst.append(shape(f"{uid}-spigot", bone, "body", near - 0.2, 0.7, G, rp, rc(b, c - SP_R, TOP_Y0 + N_BOX, c + SP_R, TOP_Y1)))
    return b, c, near, rp


def stand_front(lst, uid, zf, s, order):
    """🧍 A diffuser standing on edge seen from the front end: face plate, plenum box and spigot in profile."""
    lst.append(shape(f"{uid}-face", "stack", "body", order, 0.92, PC, "stored-faces", rc(None, zf - s * SKIN, FLOOR, zf + s * FT, FLOOR + F)))
    lst.append(shape(f"{uid}-box", "stack", "body", order - 0.014, 0.76, G, "stored-plenums", rc(None, zf + s * FT, YC - HB, zf + s * N_BOX, YC + HB)))
    lst.append(shape(f"{uid}-spigot", "stack", "body", order - 0.2, 0.7, G, "stored-plenums", rc(None, zf + s * N_BOX, YC - SP_R, zf + s * N_TOP, YC + SP_R)))


def stand_plan(lst, uid, cx, zf, s):
    """🪜 A diffuser standing on edge seen from above: the upper edges of face plate and plenum box, the spigot from the side."""
    lst.append(shape(f"{uid}-face", "stack", "body", 5 + FLOOR + F, 0.92, PC, "stored-faces", rc(None, cx - HF, zf - s * SKIN, cx + HF, zf + s * FT)))
    lst.append(shape(f"{uid}-box", "stack", "body", 5 + YC + HB, 0.76, G, "stored-plenums", rc(None, cx - HB, zf + s * FT, cx + HB, zf + s * N_BOX)))
    lst.append(shape(f"{uid}-spigot", "stack", "body", 5 + YC + SP_R, 0.7, G, "stored-plenums", rc(None, cx - SP_R, zf + s * N_BOX, cx + SP_R, zf + s * N_TOP)))


def grid_2d(e, f, p, width, webs=True, height=TEE_H, half=None, near=5 + GRID_Z + 0.001, pen=None):
    """🔳 The piece of ceiling grid in the three views: its long web before the diffusers, its end web, and its flanges with the thin webs on them from above."""
    y0, y1 = TOP_Y0 - (TEE_T if half is None else 0), TOP_Y0 + height
    outer = half or GRID_Z + width / 2
    side = GRID_Z if webs else outer
    grid = lambda sid, z, geo, **extra: shape(sid, "ceiling-grid", "body", z, 0.86, PC, "ceiling-grid", geo, **extra)
    e.append(grid("grid-frame", near, rc("ceiling-grid", -GRID_X, y0, GRID_X, y1)))
    f.append(grid("grid-frame", near - GRID_Z + GRID_X, rc(None, -side, y0, side, y1)))
    p.append(grid("grid-frame", 5 + TOP_Y0 - 0.0002, pa(None, polys=[sq(0, 0, GRID_X, outer)] + [sq(sx * (GRID_X / 2 - width / 4), 0, (GRID_X - 1.5 * width) / 2, outer - width, hole=True) for sx in (-1, 1)]), **({"penMm": pen} if pen else {})))
    if webs:
        p.append(stroke("grid-webs", "ceiling-grid", pa(None, lines=[[(-GRID_X, sz * GRID_Z), (GRID_X, sz * GRID_Z)] for sz in (-1, 1)] + [[(x, -GRID_Z), (x, GRID_Z)] for x in (-GRID_X + 0.001, 0.0, GRID_X - 0.001)]), "ceiling-grid", PC, z=5 + TOP_Y0 + TEE_H))


def hangers_2d(e, f, p):
    """🪝 The four hanger rods in the three views, drawn from their solids so that they stay rods when they are folded up."""
    for name, xr in (("rear", XR + 0.21), ("front", XR + 0.23)):
        for sz, nz in ((-1, "right"), (1, "left")):
            for view, depth in ((e, 5 - sz * 0.29), (f, 5 + xr + 0.08), (p, 5 + TOP_Y0 + HOLE_N + 0.004)):
                view.append(shape(f"hanger-{name}-{nz}", f"hangers-{name}", "detail", depth, 0.45, G, "ceiling-grid", {"kind": "body", "of": [f"hanger-{name}-{nz}"]}))


def hanger_strokes(e, f, p, r, n, z_rear, z_front, before, role="detail"):
    """🪡 The four hanger rods of the coarse scales as one stroke each along the rod, swept over its thickness in the front and in the plan so that it stays a rod when it is folded up."""
    for name, side, z, xr in (("rear", 1, z_rear, XR + 0.21), ("front", -1, z_front, XR + 0.23)):
        for sz, nz in ((-1, "right"), (1, "left")):
            line = {"kind": "poly", "closed": False, "points": [[-0.01, r6(side * (n - HOLE_N))], [r6(ROD_L - 0.01), r6(side * (n - HOLE_N))]]}
            for view, depth in ((e, 5 - sz * before), (f, 5 + xr + 0.08), (p, 5 + TOP_Y0 + n + r)):
                view.append(stroke(f"hanger-{name}-{nz}", f"hangers-{name}", line if view is e else dict(line, solid={"kind": "extruded", "sweep": "w", "z0": r6(sz * z - r), "z1": r6(sz * z + r)}), "ceiling-grid", G, role=role, tone=0.45 if role == "body" else 0.25, z=depth))


def duct_2d(e, f, p, ribs=False):
    """🌬 The loose piece of flexible duct in the three views: hidden in the plenum box when stored, over the spigot when reinstalled."""
    y0, y1 = TOP_Y0 + DUCT_N0, TOP_Y0 + DUCT_N1
    duct = lambda z, geo: shape("duct-collar", "duct-collar", "body", z, 0.5, AF, "flexible-duct", geo)
    e.append(duct(5 + FLEX_R, rc("duct-collar", XR - FLEX_R, y0, XR + FLEX_R, y1)))
    f.append(duct(5 + XR + FLEX_R, rc(None, -FLEX_R, y0, FLEX_R, y1)))
    p.append(duct(5 + y1, el(None, XR, 0, FLEX_R)))
    if ribs:
        p.append(shape("duct-collar-bore", "duct-collar", "detail", 5 + y1 + 0.0002, 0.3, AF, "flexible-duct", el(None, XR, 0, FLEX_R - 0.006)))
        rows = [y0 + 0.012 + k * 0.0125 for k in range(9)]
        e.append(stroke("duct-collar-ribs", "duct-collar", pa("duct-collar", lines=[[(XR - FLEX_R, y), (XR + FLEX_R, y + 0.004)] for y in rows]), "flexible-duct", AF, role="texture", z=5 + FLEX_R + 0.001))
        f.append(stroke("duct-collar-ribs", "duct-collar", pa(None, lines=[[(-FLEX_R, y + 0.004), (FLEX_R, y)] for y in rows]), "flexible-duct", AF, role="texture", z=5 + XR + FLEX_R + 0.001))


def tail_2d(e, f, p, bottom, ribs=False):
    """🪢 The flattened end of the flexible duct on the left spigot in the three views: hanging in front of the box, in profile beside it, and as a dark band across the lid from above."""
    lid = TOP_Y0 + N_BOX
    tail = lambda z, geo: shape("u9-flex-tail", "stack", "body", z, 0.5, AF, "flexible-duct", geo)
    e.append(tail(5.342, pl("stack", [(XL - 0.12, lid + 0.024)] + bottom + [(XL + 0.12, lid + 0.024)])))
    f.append(tail(5 + XL + 0.12, pl(None, [(z, y) for y, z in tail_section(min(y for _, y in bottom), -0.1015)])))
    p.append(tail(5 + lid + 0.024, rc(None, XL - 0.12, -0.342, XL + 0.12, -0.093)))
    if ribs:
        e.append(stroke("u9-flex-tail-ribs", "stack", pa("stack", lines=[[(XL - 0.12, lid - k * 0.014), (XL - 0.03, lid - k * 0.014 - 0.004), (XL + 0.12, lid - k * 0.014 + 0.002)] for k in range(-1, 5)]), "flexible-duct", AF, tone=0.2, z=5.343))
        f.append(stroke("u9-flex-tail-ribs", "stack", pa(None, lines=[[(-0.31 - k * 0.003, lid - k * 0.014), (-0.332 - k * 0.001, lid - k * 0.014 - 0.004)] for k in range(1, 5)]), "flexible-duct", AF, tone=0.2, z=5 + XL + 0.121))
        p.append(stroke("u9-flex-tail-ribs", "stack", pa(None, lines=[[(XL - 0.12, z), (XL - 0.02, z + 0.005), (XL + 0.12, z - 0.003)] for z in (-0.325, -0.307, -0.289, -0.271, -0.253, -0.235, -0.217, -0.199, -0.181, -0.163, -0.145, -0.127)]), "flexible-duct", AF, tone=0.2, z=5 + lid + 0.025))


def geometry_50():
    """🖨 The 1:50 drawing: every wire of the mesh, every blade of the two faces behind it, lugs, seams and dust."""
    e, f, p = [], [], []
    crate_elevation(e, 50)
    for sx, name in ((-1, "rear"), (1, "front")):
        xf = sx * (XO - FOOT_TOP / 2)
        e.append(stroke(f"foot-rust-{name}", "crate", pa("crate", lines=[[(xf - 0.05, 0.03), (xf - 0.01, 0.045), (xf + 0.04, 0.035)], [(xf - 0.03, 0.07), (xf + 0.03, 0.08)]]), "crate-frame", G, role="texture", tone=0.4, z=ze(-ZO) + 0.002))
        e.append(stroke(f"post-cap-{name}", "crate", pl("crate", [(sx * XO, HO - 0.012), (sx * (XO - POST), HO - 0.012)], closed=False), "crate-frame", G, z=ze(-ZO) + 0.002))
    e.append(shape("mid-rail", "crate", "body", ze(-ZO + 0.004), 0.55, G, "crate-frame", rc("crate", -XO + POST, RAIL_Y0, XO - POST, RAIL_Y1)))
    e.append(shape("flap-frame", "crate", "body", ze(-ZO), 0.55, G, "crate-frame", pa("crate", polys=[sq(0, (FLAP_Y0 + FLAP_Y1) / 2, FLAP_X, (FLAP_Y1 - FLAP_Y0) / 2), sq(0, (FLAP_Y0 + FLAP_Y1) / 2, FLAP_X - FLAP_BAR, (FLAP_Y1 - FLAP_Y0) / 2 - FLAP_BAR, hole=True)])))
    for sx, name in ((-1, "rear"), (1, "front")):
        xl = sx * (FLAP_X - 0.01)
        e.append(stroke(f"flap-latch-{name}", "crate", pa("crate", lines=[[(xl, FLAP_Y1 - 0.045), (xl, FLAP_Y1 + 0.012)], [(xl - 0.012, FLAP_Y1 - 0.045), (xl + 0.012, FLAP_Y1 - 0.045)]]), "crate-frame", G, z=ze(-ZO) + 0.003))
    e.append(shape("sign-plate", "crate", "body", ze(-LONG_VZ) + 0.004, 0.7, G, "crate-frame", rc("crate", -PLATE_X, PLATE_Y0, PLATE_X, PLATE_Y1)))
    e.append(stroke("sign-label-ghost", "crate", pl("crate", [(-0.10, 0.215), (0.045, 0.215), (0.045, 0.30), (-0.10, 0.30)]), "crate-frame", G, role="texture", tone=0.5, z=ze(-LONG_VZ) + 0.005))
    e.append(stroke("sign-rivets", "crate", pa("crate", lines=[[(-0.118, 0.327), (-0.112, 0.327)], [(0.112, 0.327), (0.118, 0.327)], [(-0.118, 0.203), (-0.112, 0.203)], [(0.112, 0.203), (0.118, 0.203)]]), "crate-frame", G, role="texture", z=ze(-LONG_VZ) + 0.005))
    e.append(stroke("mesh-back", "mesh", pa("mesh", lines=grid(LONG_VX, BASE_TOP, RIM_Y, WALL_HY, -XO + POST, XO - POST)), "mesh", G, tone=0.5, z=ze(LONG_VZ)))
    e.append(stroke("mesh-front-low", "mesh", pa("mesh", lines=grid(LONG_VX, BASE_TOP, RAIL_Y0, FRONT_LOW_HY, -XO + POST, XO - POST)), "mesh", G, tone=0.35, z=ze(-LONG_VZ)))
    e.append(stroke("mesh-flap", "mesh", pa("mesh", lines=grid(FLAP_VX, FLAP_Y0 + FLAP_BAR, FLAP_Y1 - FLAP_BAR, FRONT_UP_HY, -FLAP_X + FLAP_BAR, FLAP_X - FLAP_BAR)), "mesh", G, tone=0.35, z=ze(-LONG_VZ)))
    for uid, cx in (("u1", XL), ("u2", XR)):
        zo = ze(ROW_Z[0])
        skip = (BLANK,) if uid == "u1" else ()
        e.append(shape(f"{uid}-face", "stack", "body", zo, 0.92, PC, "stored-faces", rc("stack", cx - HF, FLOOR, cx + HF, FLOOR + F)))
        e.append(stroke(f"{uid}-face-fold", "stack", pl("stack", sq(cx, YC, HF - 0.012, HF - 0.012)), "stored-faces", PC, role="texture", tone=0.45, z=zo + 0.0002))
        e.append(shape(f"{uid}-blades", "stack", "detail", zo + 0.0005, 0.15, BP, "stored-faces", pa("stack", polys=blade_quads(cx, YC, skip))))
        e.append(stroke(f"{uid}-blade-edges", "stack", pa("stack", polys=blade_quads(cx, YC, skip)), "stored-faces", BP, tone=0.1, z=zo + 0.0006))
        e.append(shape(f"{uid}-cap", "stack", "detail", zo + 0.0005, 0.7, PC, "stored-faces", el("stack", cx, YC, 0.02)))
        e.append(shape(f"{uid}-cap-edge", "stack", "detail", zo + 0.0006, 0.25, PC, "stored-faces", el("stack", cx, YC, 0.02), filled=False))
        e.append(stroke(f"{uid}-cap-slot", "stack", pl("stack", [(cx - 0.012, YC - 0.006), (cx + 0.012, YC + 0.006)], closed=False), "stored-faces", PC, role="texture", z=zo + 0.0006))
        smudges = [[(cx + r * math.cos(a), YC + r * math.sin(a)), (cx + (r + ln) * math.cos(a + 0.12), YC + (r + ln) * math.sin(a + 0.12))] for a, r, ln in ((0.3, 0.212, 0.05), (1.2, 0.21, 0.035), (2.5, 0.214, 0.06), (3.4, 0.21, 0.04), (4.3, 0.212, 0.055), (5.5, 0.21, 0.045))]
        e.append(stroke(f"{uid}-dust-smudges", "stack", pa("stack", lines=smudges), "stored-faces", PC, role="texture", tone=0.5, z=zo + 0.0006))
        e.append(stroke(f"{uid}-dust-ring", "stack", pa("stack", lines=[[(cx + 0.062 * math.cos(a / 8), YC + 0.062 * math.sin(a / 8)) for a in range(k, k + 9)] for k in (2, 20, 36)]), "stored-faces", PC, role="texture", tone=0.5, z=zo + 0.0006))
    for uid, bone, cx in (("u9", "stack", XL), ("d1", "diffuser-1", XR)):
        b, c, near, rp = flat_side(e, uid, bone, cx, "e")
        for sa, na in ((-1, "a"), (1, "b")):
            xa = c + sa * LUG_A
            e.append(shape(f"{uid}-lug-{na}", bone, "body", near - 0.0139, 0.6, G, rp, rc(b, xa - LUG_W / 2, TOP_Y0 + N_BOX, xa + LUG_W / 2, TOP_Y0 + N_BOX + LUG_H)))
            e.append(shape(f"{uid}-lug-hole-{na}", bone, "detail", near - 0.0138, 0.25, G, rp, el(b, xa, TOP_Y0 + N_BOX + 0.018, 0.005), filled=False))
        e.append(stroke(f"{uid}-box-seam", bone, pl(b, [(c - HB, TOP_Y0 + N_BOX - 0.012), (c + HB, TOP_Y0 + N_BOX - 0.012)], closed=False), rp, G, z=near - 0.0135))
        e.append(stroke(f"{uid}-spigot-bead", bone, pl(b, [(c - SP_R, TOP_Y1 - 0.012), (c + SP_R, TOP_Y1 - 0.012)], closed=False), rp, G, z=near - 0.19))
        e.append(stroke(f"{uid}-dust-streaks", bone, pa(b, lines=[[(c - 0.23, TOP_Y0 + 0.05), (c - 0.08, TOP_Y0 + 0.056)], [(c + 0.02, TOP_Y0 + 0.085), (c + 0.21, TOP_Y0 + 0.08)]]), rp, G, role="texture", tone=0.5, z=near - 0.0135))
    y0, y1 = TOP_Y0 + FLEX_N0, TOP_Y0 + FLEX_N1
    flex = [(XL - FLEX_R, y0), (XL + FLEX_R, y0), (XL + FLEX_R, y1 - 0.004), (XL + 0.06, y1), (XL + 0.02, y1 - 0.007), (XL - 0.03, y1 - 0.001), (XL - 0.07, y1 - 0.008), (XL - FLEX_R, y1 - 0.002)]
    e.append(shape("u9-flex-remnant", "stack", "body", 5 + FLEX_R, 0.5, AF, "flexible-duct", pl("stack", flex)))
    e.append(stroke("u9-flex-ribs", "stack", pa("stack", lines=[[(XL - FLEX_R, y0 + k * 0.011 + 0.008), (XL + FLEX_R, y0 + k * 0.011 + 0.012)] for k in range(3)]), "flexible-duct", AF, role="texture", z=5 + FLEX_R + 0.001))

    crate_front(f, 50)
    for k in range(5):
        z0 = -ZI + k * (BOARD_W + BOARD_GAP)
        f.append(shape(f"board-{k}", "crate", "body", 5 + XI, 0.62, SW, "floor-boards", rc(None, z0, BASE_TOP, z0 + BOARD_W, FLOOR), hatch="end-grain"))
    for sz, name in ((-1, "right"), (1, "left")):
        f.append(stroke(f"post-cap-{name}", "crate", pl(None, [(sz * ZO, HO - 0.012), (sz * (ZO - POST), HO - 0.012)], closed=False), "crate-frame", G, z=5 + XO + 0.002))
        f.append(stroke(f"foot-fold-{name}", "crate", pl(None, [(sz * (ZO - 0.015), 0.0), (sz * (ZO - 0.015), FOOT_H)], closed=False), "crate-frame", G, z=5 + XO + 0.002))
    f.append(stroke("mesh-front-end", "mesh", pa(None, lines=grid(END_VZ, BASE_TOP, RIM_Y, WALL_HY, -ZO + POST, ZO - POST)), "mesh", G, tone=0.35, z=5 + END_VX))
    for uid, cx, zf, s in STAND:
        if cx != XR:
            continue
        order = 5 + XR + HF
        stand_front(f, uid, zf, s, order)
        for sb in (-1, 1):
            f.append(stroke(f"{uid}-lug-{'top' if sb > 0 else 'bottom'}", "stack", pl(None, [(zf + s * N_BOX, YC + sb * HB), (zf + s * (N_BOX + LUG_H), YC + sb * HB)], closed=False), "stored-plenums", G, z=order - 0.013))
        f.append(stroke(f"{uid}-box-seam", "stack", pl(None, [(zf + s * (N_BOX - 0.012), YC - HB), (zf + s * (N_BOX - 0.012), YC + HB)], closed=False), "stored-plenums", G, z=order - 0.013))
        f.append(stroke(f"{uid}-spigot-bead", "stack", pl(None, [(zf + s * (N_TOP - 0.012), YC - SP_R), (zf + s * (N_TOP - 0.012), YC + SP_R)], closed=False), "stored-plenums", G, z=order - 0.19))
        f.append(stroke(f"{uid}-dust", "stack", pl(None, [(zf + s * 0.04, YC + 0.12), (zf + s * 0.045, YC - 0.05), (zf + s * 0.04, YC - 0.19)], closed=False), "stored-plenums", G, role="texture", tone=0.5, z=order - 0.013))
    for uid, bone, cx in (("u9", "stack", XL), ("d1", "diffuser-1", XR)):
        b, c, near, rp = flat_side(f, uid, bone, cx, "f")
        for sb, nb in ((-1, "right"), (1, "left")):
            f.append(stroke(f"{uid}-lug-{nb}", bone, pl(None, [(sb * HB, TOP_Y0 + N_BOX), (sb * HB, TOP_Y0 + N_BOX + LUG_H)], closed=False), rp, G, z=near - 0.013))
        f.append(stroke(f"{uid}-box-seam", bone, pl(None, [(-HB, TOP_Y0 + N_BOX - 0.012), (HB, TOP_Y0 + N_BOX - 0.012)], closed=False), rp, G, z=near - 0.013))
        f.append(stroke(f"{uid}-spigot-bead", bone, pl(None, [(-SP_R, TOP_Y1 - 0.012), (SP_R, TOP_Y1 - 0.012)], closed=False), rp, G, z=near - 0.19))
    flexf = [(-FLEX_R, y0), (FLEX_R, y0), (FLEX_R, y1 - 0.006), (0.05, y1 - 0.001), (0.0, y1 - 0.008), (-0.045, y1), (-FLEX_R, y1 - 0.005)]
    f.append(shape("u9-flex-remnant", "stack", "body", 5 + XL + FLEX_R, 0.5, AF, "flexible-duct", pl(None, flexf)))

    rim_plan(p, RIM_W)
    for sx in (-1, 1):
        for sz in (-1, 1):
            p.append(stroke(f"post-top-{'front' if sx > 0 else 'rear'}-{'left' if sz > 0 else 'right'}", "crate", pl(None, sq(sx * (XO - POST / 2), sz * (ZO - POST / 2), POST / 2 - 0.004, POST / 2 - 0.004)), "crate-frame", G, z=5 + HO + 0.001))
    for k in range(5):
        z0 = -ZI + k * (BOARD_W + BOARD_GAP)
        p.append(shape(f"board-{k}", "crate", "body", 5 + FLOOR, 0.62, SW, "floor-boards", rc(None, -XI, z0, XI, z0 + BOARD_W), hatch="board-grain"))
    for uid, cx, zf, s in STAND:
        stand_plan(p, uid, cx, zf, s)
        for sa, na in ((-1, "a"), (1, "b")):
            xa = cx + sa * LUG_A
            p.append(shape(f"{uid}-lug-{na}", "stack", "body", 5 + YC + HB + 0.0001, 0.6, G, "stored-plenums", rc(None, xa - LUG_W / 2, zf + s * N_BOX, xa + LUG_W / 2, zf + s * (N_BOX + LUG_H))))
        p.append(stroke(f"{uid}-box-seam", "stack", pl(None, [(cx - HB, zf + s * (N_BOX - 0.012)), (cx + HB, zf + s * (N_BOX - 0.012))], closed=False), "stored-plenums", G, z=5 + YC + HB + 0.0002))
    for uid, bone, cx in (("u9", "stack", XL), ("d1", "diffuser-1", XR)):
        rf, rp = face_region(uid)
        p.append(shape(f"{uid}-face", bone, "body", 5 + TOP_Y0 + FT, 0.92, PC, rf, rc(None, cx - HF, -HF, cx + HF, HF)))
        p.append(shape(f"{uid}-box-top", bone, "body", 5 + TOP_Y0 + N_BOX, 0.8, G, rp, rc(None, cx - HB, -HB, cx + HB, HB), hatch="dust"))
        for sa in (-1, 1):
            for sb in (-1, 1):
                xa = cx + sa * LUG_A
                p.append(stroke(f"{uid}-lug-{'b' if sa > 0 else 'a'}{'d' if sb > 0 else 'c'}", bone, pl(None, [(xa - LUG_W / 2, sb * (HB - 0.001)), (xa + LUG_W / 2, sb * (HB - 0.001))], closed=False), rp, G, z=5 + TOP_Y0 + N_BOX + LUG_H))
        ztop = 5 + TOP_Y1
        if uid == "u9":
            p.append(shape("u9-flex-remnant", bone, "body", 5 + TOP_Y0 + FLEX_N1, 0.5, AF, "flexible-duct", el(None, cx, 0, FLEX_R)))
            ztop = 5 + TOP_Y0 + FLEX_N1 + 0.0002
        else:
            p.append(shape(f"{uid}-spigot", bone, "body", ztop, 0.7, G, rp, el(None, cx, 0, SP_R)))
        p.append(shape(f"{uid}-spigot-bore", bone, "detail", ztop + 0.0002, 0.3, G, rp, el(None, cx, 0, SP_R - 0.005)))
        p.append(stroke(f"{uid}-spigot-rim", bone, el(None, cx, 0, SP_R - 0.005), rp, G, z=ztop + 0.0003))
        p.append(stroke(f"{uid}-crossbar", bone, pa(None, lines=[[(cx - 0.092, -0.008), (cx + 0.092, -0.008)], [(cx - 0.092, 0.008), (cx + 0.092, 0.008)], [(cx - 0.006, 0.0), (cx + 0.006, 0.0)]]), rp, G, role="texture", tone=0.75, z=ztop + 0.0004))
        p.append(stroke(f"{uid}-dust-wipe", bone, pa(None, lines=[[(cx - 0.24, -0.21), (cx - 0.15, -0.16), (cx - 0.13, -0.22)], [(cx + 0.13, 0.17), (cx + 0.23, 0.2)]]), rp, G, role="texture", tone=0.5, z=5 + TOP_Y0 + N_BOX + 0.0002))
    grid_2d(e, f, p, TEE_W, pen=0.13)
    hangers_2d(e, f, p)
    duct_2d(e, f, p, ribs=True)
    tail_2d(e, f, p, [(XL + a, y) for a, y in ((-0.12, 0.834), (-0.09, 0.841), (-0.047, 0.833), (-0.043, 0.818), (0.0, 0.814), (0.038, 0.818), (0.042, 0.847), (0.085, 0.841), (0.12, 0.847))], ribs=True)
    return {"elevation": e, "front": f, "plan": p}


def ring_path(bone, cx, cy, r0=BLADE_R0, r1=BLADE_R1):
    """🍩 The blade zone of a face as one dark annulus."""
    return pa(bone, polys=[circ(cx, cy, r1), circ(cx, cy, r0, hole=True)])


V100 = [r6(-0.5 + 0.1 * k) for k in range(11)]
H100 = [r6(0.25 + 0.1 * k) for k in range(7)]
H100_FRONT = [0.25, 0.35, 0.45, 0.65, 0.75, 0.85]
E100 = [r6(-0.3 + 0.1 * k) for k in range(7)]


def geometry_100():
    """🖨 The 1:100 drawing: the frame, a mesh typified to 100 mm, the two faces with their blade zone as a dark ring, the diffusers as face, box and spigot."""
    e, f, p = [], [], []
    crate_elevation(e, 100)
    e.append(shape("mid-rail", "crate", "body", ze(-ZO + 0.004), 0.55, G, "crate-frame", rc("crate", -XO + POST, RAIL_Y0, XO - POST, RAIL_Y1)))
    e.append(shape("flap-frame", "crate", "body", ze(-ZO), 0.55, G, "crate-frame", pa("crate", polys=[sq(0, (FLAP_Y0 + FLAP_Y1) / 2, FLAP_X, (FLAP_Y1 - FLAP_Y0) / 2), sq(0, (FLAP_Y0 + FLAP_Y1) / 2, FLAP_X - FLAP_BAR, (FLAP_Y1 - FLAP_Y0) / 2 - FLAP_BAR, hole=True)])))
    e.append(shape("sign-plate", "crate", "body", ze(-ZO) + 0.004, 0.7, G, "crate-frame", rc("crate", -PLATE_X, PLATE_Y0, PLATE_X, PLATE_Y1)))
    e.append(stroke("mesh-back", "mesh", pa("mesh", lines=grid(V100, BASE_TOP, RIM_Y, H100, -XO + POST, XO - POST)), "mesh", G, tone=0.5, z=ze(LONG_VZ)))
    e.append(stroke("mesh-front", "mesh", pa("mesh", lines=grid(V100, BASE_TOP, RIM_Y, H100_FRONT, -XO + POST, XO - POST)), "mesh", G, tone=0.35, z=ze(-LONG_VZ)))
    for uid, cx in (("u1", XL), ("u2", XR)):
        zo = ze(ROW_Z[0])
        e.append(shape(f"{uid}-face", "stack", "body", zo, 0.92, PC, "stored-faces", rc("stack", cx - HF, FLOOR, cx + HF, FLOOR + F)))
        e.append(shape(f"{uid}-blade-ring", "stack", "detail", zo + 0.0005, 0.2, BP, "stored-faces", ring_path("stack", cx, YC)))
        e.append(stroke(f"{uid}-blade-ring-edge", "stack", ring_path("stack", cx, YC), "stored-faces", BP, tone=0.1, z=zo + 0.0006))
    for uid, bone, cx in (("u9", "stack", XL), ("d1", "diffuser-1", XR)):
        flat_side(e, uid, bone, cx, "e")
    e.append(shape("u9-flex-remnant", "stack", "body", 5 + FLEX_R, 0.5, AF, "flexible-duct", rc("stack", XL - FLEX_R, TOP_Y0 + FLEX_N0, XL + FLEX_R, TOP_Y0 + FLEX_N1)))

    crate_front(f, 100)
    f.append(shape("floor-deck", "crate", "body", 5 + XI, 0.62, SW, "floor-boards", rc(None, -ZI, BASE_TOP, ZI, FLOOR)))
    f.append(stroke("mesh-front-end", "mesh", pa(None, lines=grid(E100, BASE_TOP, RIM_Y, H100, -ZO + POST, ZO - POST)), "mesh", G, tone=0.35, z=5 + END_VX))
    for uid, cx, zf, s in STAND:
        if cx == XR:
            stand_front(f, uid, zf, s, 5 + XR + HF)
    for uid, bone, cx in (("u9", "stack", XL), ("d1", "diffuser-1", XR)):
        flat_side(f, uid, bone, cx, "f")
    f.append(shape("u9-flex-remnant", "stack", "body", 5 + XL + FLEX_R, 0.5, AF, "flexible-duct", rc(None, -FLEX_R, TOP_Y0 + FLEX_N0, FLEX_R, TOP_Y0 + FLEX_N1)))

    rim_plan(p, RIM_W)
    p.append(shape("floor-deck", "crate", "body", 5 + FLOOR, 0.62, SW, "floor-boards", rc(None, -XI, -ZI, XI, ZI)))
    for uid, cx, zf, s in STAND:
        stand_plan(p, uid, cx, zf, s)
    for uid, bone, cx in (("u9", "stack", XL), ("d1", "diffuser-1", XR)):
        rf, rp = face_region(uid)
        p.append(shape(f"{uid}-face", bone, "body", 5 + TOP_Y0 + FT, 0.92, PC, rf, rc(None, cx - HF, -HF, cx + HF, HF)))
        p.append(shape(f"{uid}-box-top", bone, "body", 5 + TOP_Y0 + N_BOX, 0.8, G, rp, rc(None, cx - HB, -HB, cx + HB, HB)))
        ztop = 5 + TOP_Y1
        if uid == "u9":
            p.append(shape("u9-flex-remnant", bone, "body", 5 + TOP_Y0 + FLEX_N1, 0.5, AF, "flexible-duct", el(None, cx, 0, FLEX_R)))
            ztop = 5 + TOP_Y0 + FLEX_N1 + 0.0002
        else:
            p.append(shape(f"{uid}-spigot", bone, "body", ztop, 0.7, G, rp, el(None, cx, 0, SP_R)))
        p.append(shape(f"{uid}-spigot-bore", bone, "detail", ztop + 0.0002, 0.3, G, rp, el(None, cx, 0, SP_R - 0.012)))
    grid_2d(e, f, p, TEE_W)
    hanger_strokes(e, f, p, 0.0065, N_BOX + 0.0065, 0.272, 0.259, 0.29)
    duct_2d(e, f, p)
    tail_2d(e, f, p, [(XL - 0.12, 0.83), (XL + 0.12, 0.83)])
    return {"elevation": e, "front": f, "plan": p}


V200 = [-0.4, -0.2, 0.0, 0.2, 0.4]
H200 = [0.35, 0.55, 0.75]
E200 = [-0.2, 0.0, 0.2]
W200 = 0.026


def geometry_200():
    """🖨 The 1:200 drawing: the frame with base and floor as one band, a mesh typified to 200 mm, each diffuser one block with its spigot."""
    e, f, p = [], [], []
    zc, xc = ZO - W200 / 2, XO - W200 / 2
    crate_elevation(e, 200)
    e.append(shape("mid-rail", "crate", "body", ze(-ZO), 0.55, G, "crate-frame", rc("crate", -XO + POST, RAIL_Y0, XO - POST, RAIL_Y1)))
    e.append(stroke("mesh-back", "mesh", pa("mesh", lines=grid(V200, BASE_TOP, RIM_Y, H200, -XO + POST, XO - POST)), "mesh", G, tone=0.5, z=ze(zc)))
    e.append(stroke("mesh-front", "mesh", pa("mesh", lines=grid(V200, BASE_TOP, RIM_Y, [0.35, 0.75], -XO + POST, XO - POST)), "mesh", G, tone=0.35, z=ze(-zc)))
    for uid, cx in (("u1", XL), ("u2", XR)):
        e.append(shape(f"{uid}-block", "stack", "body", ze(ROW_Z[0]), 0.9, PC, ["stored-faces", "stored-plenums"], rc("stack", cx - HF, FLOOR, cx + HF, FLOOR + F)))
        e.append(shape(f"{uid}-blade-ring", "stack", "detail", ze(ROW_Z[0]) + 0.0005, 0.25, BP, "stored-faces", ring_path("stack", cx, YC, 0.08, 0.2)))
        e.append(stroke(f"{uid}-blade-ring-edge", "stack", ring_path("stack", cx, YC, 0.08, 0.2), "stored-faces", BP, tone=0.1, z=ze(ROW_Z[0]) + 0.0006))
    for uid, bone, cx in (("u9", "stack", XL), ("d1", "diffuser-1", XR)):
        rf, rp = face_region(uid)
        e.append(shape(f"{uid}-block", bone, "body", 5 + HF, 0.8, G, [rf, rp], rc(bone, cx - HF, TOP_Y0, cx + HF, TOP_Y0 + N_BOX)))
        e.append(shape(f"{uid}-spigot", bone, "body", 5 + SP_R, 0.7, G, rp, rc(bone, cx - SP_R, TOP_Y0 + N_BOX, cx + SP_R, TOP_Y1)))

    crate_front(f, 200)
    f.append(stroke("mesh-front-end", "mesh", pa(None, lines=grid(E200, BASE_TOP, RIM_Y, H200, -ZO + POST, ZO - POST)), "mesh", G, tone=0.35, z=5 + xc))
    for uid, cx, zf, s in STAND:
        if cx == XR:
            f.append(shape(f"{uid}-block", "stack", "body", 5 + XR + HF, 0.8, G, ["stored-faces", "stored-plenums"], rc(None, zf - s * SKIN, FLOOR, zf + s * N_TOP, FLOOR + F)))
    for uid, bone, cx in (("u9", "stack", XL), ("d1", "diffuser-1", XR)):
        rf, rp = face_region(uid)
        f.append(shape(f"{uid}-block", bone, "body", 5 + cx + HF, 0.8, G, [rf, rp], rc(None, -HF, TOP_Y0, HF, TOP_Y0 + N_BOX)))
        f.append(shape(f"{uid}-spigot", bone, "body", 5 + cx + SP_R, 0.7, G, rp, rc(None, -SP_R, TOP_Y0 + N_BOX, SP_R, TOP_Y1)))

    rim_plan(p, RIM_W_200)
    p.append(shape("floor-deck", "crate", "body", 5 + FLOOR, 0.62, SW, "floor-boards", rc(None, -XI, -ZI, XI, ZI)))
    for uid, cx, zf, s in STAND:
        p.append(shape(f"{uid}-block", "stack", "body", 5 + FLOOR + F, 0.8, G, ["stored-faces", "stored-plenums"], rc(None, cx - HF, zf - s * SKIN, cx + HF, zf + s * N_TOP)))
    for uid, bone, cx in (("u9", "stack", XL), ("d1", "diffuser-1", XR)):
        rf, rp = face_region(uid)
        p.append(shape(f"{uid}-block", bone, "body", 5 + TOP_Y0 + N_BOX, 0.8, G, [rf, rp], rc(None, cx - HF, -HF, cx + HF, HF)))
        p.append(shape(f"{uid}-spigot", bone, "body", 5 + TOP_Y1, 0.7, G, rp, el(None, cx, 0, SP_R)))
    grid_2d(e, f, p, 0.03, webs=False)
    hanger_strokes(e, f, p, 0.0165, N_BOX + 0.0165, 0.265, 0.232, 0.05)
    duct_2d(e, f, p)
    return {"elevation": e, "front": f, "plan": p}


def geometry_500():
    """🖨 The 1:500 drawing: one filled block for the mesh box on two skids; the stack and the top diffuser lie hidden in it until the diffuser is taken out."""
    e, f, p = [], [], []
    for sx, name in ((-1, "rear"), (1, "front")):
        e.append(shape(f"skid-{name}", "crate", "body", ze(-ZO), 0.55, G, "crate-frame", rc("crate", sx * XO, 0, sx * (XO - SKID_W), FOOT_H)))
    reg = ["mesh", "crate-frame", "floor-boards"]
    e.append(shape("box-block", "mesh", "body", ze(-ZO), 0.7, G, reg, rc("mesh", -XO, FOOT_H, XO, HO)))
    f.append(shape("box-block", "mesh", "body", 5 + XO, 0.7, G, reg, rc(None, -ZO, 0, ZO, HO)))
    p.append(shape("box-block", "mesh", "body", 5 + HO, 0.7, G, reg, rc(None, -XO, -ZO, XO, ZO)))
    sr = ["stored-faces", "stored-plenums"]
    e.append(shape("stack-block", "stack", "body", ze(ROW_Z[0]), 0.8, G, sr, rc("stack", -0.5975, FLOOR, 0.5975, TOP_Y0)))
    e.append(shape("stack-top", "stack", "body", ze(-HF), 0.8, G, sr, rc("stack", XL - HF, TOP_Y0, XL + HF, TOP_Y1)))
    f.append(shape("stack-block", "stack", "body", 5 + 0.5975, 0.8, G, sr, rc(None, ROW_Z[0], FLOOR, ROW_Z[3], TOP_Y0)))
    f.append(shape("stack-top", "stack", "body", 5 + XL + HF, 0.8, G, sr, rc(None, -HF, TOP_Y0, HF, TOP_Y1)))
    p.append(shape("stack-block", "stack", "body", 5 + TOP_Y0, 0.8, G, sr, rc(None, -0.5975, ROW_Z[0], 0.5975, ROW_Z[3])))
    p.append(shape("stack-top", "stack", "body", 5 + TOP_Y1, 0.8, G, sr, rc(None, XL - HF, -HF, XL + HF, HF)))
    dr = ["outlet-face", "outlet-plenum"]
    e.append(shape("d1-block", "diffuser-1", "body", ze(-HF), 0.85, G, dr, rc("diffuser-1", XR - HF, TOP_Y0, XR + HF, TOP_Y1)))
    f.append(shape("d1-block", "diffuser-1", "body", 5 + XR + HF, 0.85, G, dr, rc(None, -HF, TOP_Y0, HF, TOP_Y1)))
    p.append(shape("d1-block", "diffuser-1", "body", 5 + TOP_Y1, 0.85, G, dr, rc(None, XR - HF, -HF, XR + HF, HF)))
    grid_2d(e, f, p, 0.075, webs=False, height=0.075, half=HF, near=5 + GRID_Z - 0.02)
    duct_2d(e, f, p)
    hanger_strokes(e, f, p, 0.004, HOLE_N, 0.278, 0.2865, 0.29, role="body")
    return {"elevation": e, "front": f, "plan": p}


def D(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """📝 The eight decisions of one representation, each a pair of English and German sentences."""
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    return {k: T(*v) for k, v in zip(keys, [silhouette, retained, merged, omitted, thin, hatching, styles, overlays])}


STYLES = ("Monochrome: the white powder-coated faces are the lightest tone, galvanised sheet a middle grey, the black blades the darkest; no colour.",
          "Einfarbig: die weiß pulverbeschichteten Frontplatten sind der hellste Ton, verzinktes Blech ein mittleres Grau, die schwarzen Lamellen der dunkelste; keine Farbe.")
OVERLAYS = ("Thermal and force views use the same outlines; the two swirl jets leave the face of the reinstalled diffuser to the left and to the right along the ceiling.",
            "Wärme- und Kraftansichten nutzen dieselben Umrisse; die zwei Drallstrahlen verlassen die Frontplatte des wieder eingebauten Auslasses nach links und rechts an der Decke entlang.")

DECISIONS_2D = {
    50: D(
        ("Side elevation from the right, 25 x 19 mm on paper: the long flap side of the mesh box on its four pressed feet, and behind the wires the faces of the two nearest diffusers standing on edge, each with its ring of 24 radial black blades; above them the two diffusers lying face down with plenum box, lugs and spigot. Front, 17 x 19 mm: the end wall and behind it the four standing diffusers in profile, face plates turned outwards in the outer rows and towards each other in the middle, spigot against spigot. Plan, 25 x 17 mm: the rim, the floor boards and the upper edges of the eight standing diffusers, covered in the middle by the two plenum tops with their open spigots.",
         "Seitenansicht von rechts, auf Papier 25 x 19 mm: die lange Klappenseite der Gitterbox auf ihren vier gepressten Füßen, hinter den Drähten die Frontplatten der zwei vordersten hochkant stehenden Auslässe, jede mit ihrem Kranz aus 24 radialen schwarzen Lamellen; darüber die zwei mit der Frontplatte nach unten liegenden Auslässe mit Anschlusskasten, Laschen und Stutzen. Vorderansicht, 17 x 19 mm: die Stirnwand und dahinter die vier stehenden Auslässe im Profil, die Frontplatten in den äußeren Reihen nach außen und in der Mitte gegeneinander, Stutzen gegen Stutzen. Grundriss, 25 x 17 mm: der Rand, die Bodenbretter und die Oberkanten der acht stehenden Auslässe, in der Mitte von den zwei Kastendeckeln mit ihren offenen Stutzen überdeckt."),
        ("Every part at its true size: frame 1240 x 835 x 970 mm, posts 40 mm, mesh 50 x 50 mm of 5 mm wire, half-height flap frame, blank sign plate; face plates 595 x 595 mm, blades 130 x 16 mm, plenum boxes 567 x 567 x 130 mm, spigots 198 mm, suspension lugs 40 x 30 mm; the gap of the missing blade in the left face, pointing down to the left where neither rail nor flap covers it; the cut remnant of flexible duct on the left spigot, whose flattened end hangs over the box edge in front of the plenum box; the piece of ceiling grid of 24 x 38 mm tees under the two lying diffusers, the four 8 mm hanger rods and the loose piece of flexible duct, which lies hidden in the plenum box until it is pulled over the spigot; dust smudges round the blade tips.",
         "Jedes Teil in wahrer Größe: Rahmen 1240 x 835 x 970 mm, Pfosten 40 mm, Gitter 50 x 50 mm aus 5 mm Draht, halbhoher Klappenrahmen, leeres Anschriftenblech; Frontplatten 595 x 595 mm, Lamellen 130 x 16 mm, Anschlusskästen 567 x 567 x 130 mm, Stutzen 198 mm, Aufhängelaschen 40 x 30 mm; die Lücke der fehlenden Lamelle in der linken Frontplatte, nach links unten gerichtet, wo weder Riegel noch Klappe sie verdeckt; der abgeschnittene Rest des Flexrohrs am linken Stutzen, dessen plattgedrücktes Ende über die Kastenkante vor dem Anschlusskasten hängt; das Stück Deckenraster aus T-Profilen 24 x 38 mm unter den zwei liegenden Auslässen, die vier 8 mm Abhängestäbe und das lose Stück Flexrohr, das im Anschlusskasten verborgen liegt, bis es über den Stutzen gezogen wird; Staubfahnen um die Lamellenenden."),
        ("The back wall of the mesh is one stroke set behind everything; the far rows of standing diffusers are covered by the near row in the elevation and are not drawn there.",
         "Die Rückwand des Gitters ist ein Strichsatz hinter allem; die hinteren Reihen stehender Auslässe sind in der Seitenansicht von der vorderen Reihe verdeckt und dort nicht gezeichnet."),
        ("Weld points of the mesh, the perforated equalising plate and the crossbar inside the plenum boxes (only the crossbar shows through the spigot in the plan), the lip seals of the spigots.",
         "Schweißpunkte des Gitters, das Lochblech und die Traverse in den Anschlusskästen (nur die Traverse zeigt sich im Grundriss durch den Stutzen), die Lippendichtungen der Stutzen."),
        ("Mesh wires are 0.13 mm strokes for their 5 mm; lugs seen edge-on, seams and beads are 0.13 mm strokes.",
         "Gitterdrähte sind Striche von 0,13 mm für ihre 5 mm; Laschen in Kantenansicht, Falze und Sicken sind Striche von 0,13 mm."),
        ("End grain hatch on the sawn board ends in the front, grain lines on the boards and a dot hatch of dust on the plenum tops in the plan.",
         "Hirnholzschraffur an den gesägten Brettenden in der Vorderansicht, Faserlinien auf den Brettern und eine Punktschraffur für Staub auf den Kastendeckeln im Grundriss."),
        STYLES, OVERLAYS),
    100: D(
        ("Side elevation 12 x 10 mm: frame, flap frame and sign plate over the two faces, whose blade zone is one dark ring; front 8 x 10 mm: four profiles of face, box and spigot behind the end wall; plan 12 x 8 mm: rim, deck, eight upper edges and the two plenum tops with open spigots.",
         "Seitenansicht 12 x 10 mm: Rahmen, Klappenrahmen und Anschriftenblech vor den zwei Frontplatten, deren Lamellenzone ein dunkler Ring ist; Vorderansicht 8 x 10 mm: vier Profile aus Frontplatte, Kasten und Stutzen hinter der Stirnwand; Grundriss 12 x 8 mm: Rand, Boden, acht Oberkanten und die zwei Kastendeckel mit offenen Stutzen."),
        ("Feet, base frame, posts, rim, mid rail, flap frame and sign plate at true size; each diffuser as face plate, box and spigot; the flexible duct remnant as a plain sleeve with its flattened end; grid piece, hanger rods and loose duct piece.",
         "Füße, Grundrahmen, Pfosten, Rand, Mittelriegel, Klappenrahmen und Anschriftenblech in wahrer Größe; jeder Auslass als Frontplatte, Kasten und Stutzen; der Flexrohrrest als glatte Manschette mit plattgedrücktem Ende; Rasterstück, Abhängestäbe und loses Rohrstück."),
        ("The mesh is typified to 13 mm wires at 100 mm; the 24 blades of a face are one ring from 75 to 205 mm radius; the five floor boards are one deck.",
         "Das Gitter ist auf 13 mm Drähte im Abstand von 100 mm typisiert; die 24 Lamellen einer Frontplatte sind ein Ring von 75 bis 205 mm Radius; die fünf Bodenbretter sind ein Boden."),
        ("Lugs, seams, beads, latches, the missing blade and all dust marks.", "Laschen, Falze, Sicken, Riegel, die fehlende Lamelle und alle Staubspuren."),
        ("Mesh strokes of 0.13 mm stand for the typified 13 mm wires.", "Gitterstriche von 0,13 mm stehen für die typisierten 13 mm Drähte."),
        ("No hatching.", "Keine Schraffur."),
        STYLES, OVERLAYS),
    200: D(
        ("Side elevation 6 x 5 mm: the frame with a mesh of five uprights, the two faces as light squares with a dark blade ring, the two lying diffusers as blocks with spigots; front 4 x 5 mm: four blocks side by side; plan 6 x 4 mm: rim, deck and the ten blocks.",
         "Seitenansicht 6 x 5 mm: der Rahmen mit einem Gitter aus fünf Stäben, die zwei Frontplatten als helle Quadrate mit dunklem Lamellenring, die zwei liegenden Auslässe als Blöcke mit Stutzen; Vorderansicht 4 x 5 mm: vier Blöcke nebeneinander; Grundriss 6 x 4 mm: Rand, Boden und die zehn Blöcke."),
        ("Feet, posts, rim, mid rail, every one of the ten diffusers with its spigot, the grid piece as a frame of 30 mm bars, the four hanger rods as 33 mm rods and the loose duct piece.", "Füße, Pfosten, Rand, Mittelriegel, jeder der zehn Auslässe mit seinem Stutzen, das Rasterstück als Rahmen aus 30 mm Stäben, die vier Abhängestäbe als 33 mm Stäbe und das lose Rohrstück."),
        ("Base frame and floor are one band of 70 mm; face plate and plenum box are one block of 595 x 595 x 138 mm, and a standing block takes its spigot in and is 183 mm thick, so that the rows touch and no gap of 90 mm is left that would close in print; the mesh is typified to 26 mm wires at 200 mm; the rim is 30 mm wide.",
         "Grundrahmen und Boden sind ein Band von 70 mm; Frontplatte und Anschlusskasten sind ein Block von 595 x 595 x 138 mm, und ein stehender Block nimmt seinen Stutzen auf und ist 183 mm dick, damit die Reihen sich berühren und kein Spalt von 90 mm bleibt, der im Druck zuläuft; das Gitter ist auf 26 mm Drähte im Abstand von 200 mm typisiert; der Rand ist 30 mm breit."),
        ("Flap frame, sign plate, flexible duct remnant, lugs and every surface mark.", "Klappenrahmen, Anschriftenblech, Flexrohrrest, Laschen und alle Oberflächenspuren."),
        ("Mesh strokes of 0.13 mm stand for the typified 26 mm wires.", "Gitterstriche von 0,13 mm stehen für die typisierten 26 mm Drähte."),
        ("No hatching.", "Keine Schraffur."),
        STYLES, OVERLAYS),
    500: D(
        ("One filled block of 2.5 x 1.7 mm: the outline of the mesh box, on two skids in the side elevation and down to the floor in the front, where the skid runs across the whole box; a diffuser taken out or reinstalled appears as its own slab of 1.2 x 0.4 mm.",
         "Ein gefüllter Block von 2,5 x 1,7 mm: der Umriss der Gitterbox, in der Seitenansicht auf zwei Kufen und in der Vorderansicht bis zum Boden, wo die Kufe quer unter der ganzen Box läuft; ein herausgenommener oder wieder eingebauter Auslass erscheint als eigene Platte von 1,2 x 0,4 mm."),
        ("The outline of the box, the ground clearance of 100 mm and the top diffuser as a separate part, with its grid piece as a frame of 75 mm bars and its duct piece as a stub; the four hanger rods as one stroke each, hidden in the block until they stand upright over the reinstalled diffuser.", "Der Umriss der Box, die Bodenfreiheit von 100 mm und der oberste Auslass als eigenes Teil, mit seinem Rasterstück als Rahmen aus 75 mm Stäben und seinem Rohrstück als Stummel; die vier Abhängestäbe als je ein Strich, im Block verborgen, bis sie über dem wieder eingebauten Auslass aufrecht stehen."),
        ("Mesh walls, frame and contents are one closed block; the four feet are widened to two skids of 150 mm across the box, so that they stay 0.2 mm wide at 1:750.",
         "Gitterwände, Rahmen und Inhalt sind ein geschlossener Block; die vier Füße sind zu zwei Kufen von 150 mm quer unter der Box verbreitert, damit sie bei 1:750 noch 0,2 mm breit sind."),
        ("Mesh, flap, sign plate, blades, spigots.", "Gitter, Klappe, Anschriftenblech, Lamellen, Stutzen."),
        ("The hanger rods of 8 mm are single strokes along their solids.", "Die Abhängestäbe von 8 mm sind einzelne Striche entlang ihrer Körper."),
        ("No hatching.", "Keine Schraffur."),
        STYLES, OVERLAYS),
}

DECISIONS_3D = {
    50: [
        T("Body: the mesh box from four trapezoid feet, a base frame and a top rim as rings, four hollow corner posts 40 x 40 x 3 mm, five floor boards, the mid rail, the flap frame and a sign plate; every 5 mm wire of the 50 mm mesh as an octagonal rod (repeats, declared slender). Each of the ten diffusers from an 8 mm face plate, a hollow plenum box of 0.7 mm sheet with a round hole in its top, a hollow spigot of 198 mm and four suspension lugs; the 24 blades and the screw cap are texture sheets on the face, one blade of the left near face is missing; the left lying diffuser keeps a cut sleeve of flexible duct on its spigot with a flattened end in three torn strips over the box edge. Both lie in a piece of ceiling grid of tees 24 x 38 mm (flanges and webs as declared sheets); the right one has four hanger rods of 8 mm on their own turning bones and a loose piece of flexible duct in its plenum box.",
          "Körper: die Gitterbox aus vier trapezförmigen Füßen, Grundrahmen und oberem Rand als Ringe, vier hohlen Eckpfosten 40 x 40 x 3 mm, fünf Bodenbrettern, Mittelriegel, Klappenrahmen und Anschriftenblech; jeder 5 mm Draht des 50 mm Gitters als achteckiger Stab (Wiederholungen, als schlank erklärt). Jeder der zehn Auslässe aus einer 8 mm Frontplatte, einem hohlen Anschlusskasten aus 0,7 mm Blech mit rundem Loch im Deckel, einem hohlen Stutzen von 198 mm und vier Aufhängelaschen; die 24 Lamellen und die Schraubenkappe sind Texturbleche auf der Frontplatte, eine Lamelle der linken vorderen Frontplatte fehlt; der linke liegende Auslass trägt am Stutzen eine abgeschnittene Manschette aus Flexrohr mit plattgedrücktem Ende in drei gerissenen Streifen über der Kastenkante. Beide liegen in einem Stück Deckenraster aus T-Profilen 24 x 38 mm (Flansche und Stege als erklärte Bleche); der rechte hat vier Abhängestäbe von 8 mm auf eigenen drehbaren Knochen und ein loses Stück Flexrohr in seinem Anschlusskasten."),
        T("Thermal: every body solid except the texture sheets is the surface of its region; the reinstalled diffuser has its own two regions, and two patches under its face mark the swirl outlets. Structure: frame parts, wires, face plates and box walls are the members; two seat joints carry the stack on the floor and the top diffuser on the stack; four mass markers.",
          "Thermisch: jeder Körper außer den Texturblechen ist Oberfläche seiner Region; der wieder eingebaute Auslass hat seine eigenen zwei Regionen, und zwei Flecken unter seiner Frontplatte markieren die Drallauslässe. Statisch: Rahmenteile, Drähte, Frontplatten und Kastenwände sind die Stäbe; zwei Auflagerfugen tragen den Stapel auf dem Boden und den obersten Auslass auf dem Stapel; vier Massenmarken."),
    ],
    100: [
        T("Body: the frame as at 1:50 with one floor deck; the mesh typified to 13 mm wires at 100 mm (envelope of the true mesh, declared); each diffuser a face plate (declared sheet), a hollow box and a hollow spigot, the blade zone one dark texture ring; no lugs; the grid piece in its true section, the hanger rods 13 mm thick and laid on the lid, the duct remnant as one sleeve with one flattened end.",
          "Körper: der Rahmen wie bei 1:50 mit einem Boden; das Gitter auf 13 mm Drähte im Abstand von 100 mm typisiert (Hülle des wahren Gitters, erklärt); jeder Auslass eine Frontplatte (erklärtes Blech), ein hohler Kasten und ein hohler Stutzen, die Lamellenzone ein dunkler Texturring; keine Laschen; das Rasterstück im wahren Querschnitt, die Abhängestäbe 13 mm dick und auf den Deckel gelegt, der Rohrrest als eine Manschette mit einem plattgedrückten Ende."),
        T("Thermal and structure follow the body solids as at 1:50.", "Thermik und Statik folgen den Körpern wie bei 1:50."),
    ],
    200: [
        T("Body: feet, solid posts, base frame, a rim of 30 mm, the floor as a declared sheet, a mid rail of 30 x 30 mm, the mesh typified to 26 mm wires at 200 mm (envelope); each diffuser one closed hollow box of 595 x 595 x 138 mm (face sheet, shell, lid), the two lying ones with a solid spigot, the eight standing ones 183 mm thick with the spigot taken in; the blade zone is a dark texture ring of 80 to 200 mm radius; the grid piece has flanges of 30 mm, the hanger rods are 33 mm thick and laid on the lid, the loose duct piece is a solid cylinder.",
          "Körper: Füße, volle Pfosten, Grundrahmen, ein Rand von 30 mm, der Boden als erklärtes Blech, ein Mittelriegel 30 x 30 mm, das Gitter auf 26 mm Drähte im Abstand von 200 mm typisiert (Hülle); jeder Auslass ein geschlossener hohler Kasten von 595 x 595 x 138 mm (Frontblech, Mantel, Deckel), die zwei liegenden mit vollem Stutzen, die acht stehenden 183 mm dick mit aufgenommenem Stutzen; die Lamellenzone ist ein dunkler Texturring von 80 bis 200 mm Radius; das Rasterstück hat Flansche von 30 mm, die Abhängestäbe sind 33 mm dick und auf den Deckel gelegt, das lose Rohrstück ist ein voller Zylinder."),
        T("Thermal: face sheet, shell, lid and spigot of every box are the surfaces of their regions. Structure: face sheets and shells are the members.",
          "Thermisch: Frontblech, Mantel, Deckel und Stutzen jedes Kastens sind die Oberflächen ihrer Regionen. Statisch: Frontbleche und Mäntel sind die Stäbe."),
    ],
    500: [
        T("Body: one closed block of 1.24 x 0.87 x 0.835 m for mesh, frame and contents (envelope) on two skids widened to 150 mm; inside it the stack as a block with the left lying diffuser as a slab, and the top right diffuser as its own slab of 595 x 183 x 595 mm, which leaves the block when it is taken out or reinstalled; the grid piece is a frame of 75 mm bars, the loose duct piece a solid cylinder, the hanger rods keep their true 8 mm.",
          "Körper: ein geschlossener Block von 1,24 x 0,87 x 0,835 m für Gitter, Rahmen und Inhalt (Hülle) auf zwei auf 150 mm verbreiterten Kufen; darin der Stapel als Block mit dem linken liegenden Auslass als Platte, und der oberste rechte Auslass als eigene Platte von 595 x 183 x 595 mm, die den Block verlässt, wenn er herausgenommen oder wieder eingebaut wird; das Rasterstück ist ein Rahmen aus 75 mm Stäben, das lose Rohrstück ein voller Zylinder, die Abhängestäbe behalten ihre wahren 8 mm."),
        T("Thermal: the list keeps the box open at the top (base frame, floor, four mesh walls as sheets) so that the air reaches the contents. Structure: skids, block and slabs are the members.",
          "Thermisch: die Liste hält die Box oben offen (Grundrahmen, Boden, vier Gitterwände als Bleche), damit die Luft den Inhalt erreicht. Statisch: Kufen, Block und Platten sind die Stäbe."),
    ],
}

PENS = {50: {"body": 0.35, "detail": 0.13, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
        100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25},
        500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES_50 = [
    {"id": "end-grain", "title": T("Sawn end grain of the softwood floor boards", "Gesägtes Hirnholz der Nadelholz-Bodenbretter"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1},
    {"id": "board-grain", "title": T("Grain of the floor boards along the box", "Faser der Bodenbretter in Längsrichtung der Box"), "pattern": "lines", "angleDeg": 0, "spacingMm": 0.8, "penMm": 0.1},
    {"id": "dust", "title": T("Dust settled on the plenum tops", "Auf den Kastendeckeln abgesetzter Staub"), "pattern": "dots", "angleDeg": 60, "spacingMm": 0.6, "penMm": 0.1},
]


def representation(scale, geometry):
    """🗺 The authored representation of one scale."""
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale],
            "hatches": HATCHES_50 if scale == 50 else [], "geometry": geometry, "decisions": DECISIONS_2D[scale]}


SUMMARY = T(
    f"Ten dismantled square ceiling swirl diffusers as a component exchange offers them, stacked in a steel mesh box pallet of 1240 x 835 x 970 mm (inside 1200 x 800 x 800 mm): white powder-coated face plates of 595 x 595 mm for a 600 mm ceiling grid with 24 radial slots and adjustable black plastic blades, each screwed to a low galvanised plenum box of 567 x 567 x 130 mm with a DN 200 spigot on top and four suspension lugs. Eight stand on edge in four rows, two lie face down on top; dust smudges ring the blade tips and lie on the plenum tops, one blade is missing, and on the left spigot sits a cut remnant of flexible duct whose flattened end hangs over the box edge. The two lying ones rest in a dismantled piece of the ceiling grid with two fields; the right one still has its four hanger rods, folded down along the lugs, and a loose piece of flexible duct in its plenum box. Each diffuser weighs {M_UNIT:.1f} kg, the box {M_CRATE_TARE:.0f} kg, together {M_TOTAL:.0f} kg. Poses: stored, one diffuser taken out by hand, the box lifted on forklift forks, and the top diffuser reinstalled flush in its piece of ceiling grid at {CEILING:.1f} m on the raised hanger rods, blowing {FLOW_M3S * 3600:.0f} m3/h of supply air 8 K cooler than the room as a swirl jet along the ceiling.",
    f"Zehn ausgebaute quadratische Decken-Drallauslässe, wie eine Bauteilbörse sie anbietet, gestapelt in einer Gitterboxpalette aus Stahl von 1240 x 835 x 970 mm (innen 1200 x 800 x 800 mm): weiß pulverbeschichtete Frontplatten von 595 x 595 mm für ein 600 mm Deckenraster mit 24 radialen Schlitzen und verstellbaren schwarzen Kunststofflamellen, jede an einen niedrigen verzinkten Anschlusskasten von 567 x 567 x 130 mm mit Stutzen DN 200 oben und vier Aufhängelaschen geschraubt. Acht stehen hochkant in vier Reihen, zwei liegen mit der Frontplatte nach unten obenauf; Staubfahnen umgeben die Lamellenenden und liegen auf den Kastendeckeln, eine Lamelle fehlt, und am linken Stutzen sitzt ein abgeschnittener Rest Flexrohr, dessen plattgedrücktes Ende über die Kastenkante hängt. Die zwei liegenden ruhen in einem ausgebauten Stück Deckenraster mit zwei Feldern; der rechte hat noch seine vier Abhängestäbe, an den Laschen umgelegt, und ein loses Stück Flexrohr in seinem Anschlusskasten. Jeder Auslass wiegt {M_UNIT:.1f} kg, die Box {M_CRATE_TARE:.0f} kg, zusammen {M_TOTAL:.0f} kg. Posen: gelagert, ein Auslass von Hand herausgenommen, die Box auf Staplergabeln angehoben und der oberste Auslass in {CEILING:.1f} m Höhe an den aufgerichteten Abhängestäben bündig in sein Stück Deckenraster wieder eingebaut, wo er {FLOW_M3S * 3600:.0f} m3/h Zuluft, 8 K kühler als der Raum, als Drallstrahl an der Decke entlang ausbläst.")

PROVENANCE = {
    "author": "Semio staffage component authors (used and reclaimed completion, row 59)", "method": "handcrafted", "created": "2026-12-24",
    "references": [
        {"id": "din-15155", "citation": "DIN 15155:1986 Pallets, box pallets with mesh panels, 800 mm x 1200 mm (outer dimensions 1240 x 835 x 970 mm, inner 1200 x 800 x 800 mm, welded mesh 50 x 50 mm, one long side with a half-height flap, four feet for stacking, tare about 85 kg, load capacity 1500 kg); UIC leaflet 435-3 for the exchangeable box pallet."},
        {"id": "swirl-diffuser-catalogues", "citation": "Catalogue data of square ceiling swirl diffusers of European air-terminal manufacturers of the 1990s to 2010s: face plates of 593 to 598 mm for a 600 mm grid in powder-coated sheet steel with 16 to 48 radial slots and individually adjustable black polystyrene blades, fixed by a central screw to the crossbar of a galvanised plenum box with a side or top spigot DN 160 to DN 250, four suspension lugs; 250 to 500 m3/h at DN 200; face 3 to 5 kg, plenum box 3 to 7 kg. The diffuser of this asset is a typical member of the family with the low top-entry box, not one model (authored-estimate)."},
        {"id": "en-12238", "citation": "EN 12238:2001 Ventilation for buildings, air terminal devices, aerodynamic testing and rating for mixed flow application (throw, induction and temperature difference of ceiling diffusers)."},
        {"id": "en-13180", "citation": "EN 13180:2001 Ventilation for buildings, ductwork, dimensions and mechanical requirements for flexible ducts (nominal diameter 200 mm)."},
        {"id": "en-1506", "citation": "EN 1506:2007 Ventilation for buildings, sheet metal air ducts and duct fittings with circular cross-section, dimensions (spigot DN 200: outer diameter 198 mm)."},
        {"id": "en-13964", "citation": "EN 13964:2014 Suspended ceilings, requirements and test methods (exposed grid of 600 x 600 mm modules, hangers)."},
        {"id": "en-10346", "citation": "EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming (DX51D+Z275, density 7850 kg/m3)."},
        {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes: C24 softwood (450 kg/m3 used for the air-dry floor boards), E0,mean 11 GPa, fm,k 24 MPa."},
        {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (steel 50 W/mK, softwood 0.13 W/mK, polystyrene 0.16 W/mK)."},
        {"id": "incropera-2018", "citation": "Bergman, Lavine, Incropera, DeWitt: Fundamentals of Heat and Mass Transfer, 8th ed., Wiley 2018 (emissivities: white paint 0.9, weathered galvanised steel 0.25 to 0.3, wood 0.9, black plastics 0.95, dull aluminium foil 0.1 to 0.2)."},
        {"id": "recknagel-2019", "citation": "Recknagel, Sprenger, Albers: Taschenbuch für Heizung und Klimatechnik, 79th ed., ITM 2019 (swirl diffusers: supply air up to 10 K below room temperature, discharge along the ceiling with high induction)."},
        {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, types of drawings and basic principles of presentation."},
    ],
    "notes": T(
        "Dimensions, sheet gauges, air flow and masses are typical values of the product families (authored estimates from the cited catalogue data and standards, nothing is measured). The plenum box is the low type with the spigot on top, chosen so that ten complete diffusers fit below the rim of one mesh box: eight on edge in four rows of 183 mm and two lying on top. No make is meant; the sign plate of the box carries no text. The piece of ceiling grid, the four hanger rods and the piece of flexible duct belong to the asset and are drawn; the slab above the cut rod ends, the rest of the ceiling and of the duct belong to the building: they are the four pinned lugs and a load at the spigot. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
        "Maße, Blechdicken, Luftstrom und Massen sind typische Werte der Produktfamilien (Schätzwerte nach den zitierten Katalogdaten und Normen, nichts ist gemessen). Der Anschlusskasten ist die niedrige Bauart mit Stutzen oben, so gewählt, dass zehn vollständige Auslässe unter den Rand einer Gitterbox passen: acht hochkant in vier Reihen von 183 mm und zwei liegend obenauf. Kein Fabrikat ist gemeint; das Anschriftenblech der Box trägt keinen Text. Das Stück Deckenraster, die vier Abhängestäbe und das Stück Flexrohr gehören zum Asset und sind gezeichnet; die Rohdecke über den abgeschnittenen Stabenden, der Rest der Decke und des Flexrohrs gehören zum Gebäude: sie sind die vier gelenkig gehaltenen Laschen und eine Last am Stutzen. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."),
}

MATERIALS = [
    {"id": "galvanised-steel", "title": T("Hot-dip galvanised steel, dull and dusty: plenum boxes of 0.7 mm sheet, frame and wires of the mesh box", "Feuerverzinkter Stahl, matt und staubig: Anschlusskästen aus 0,7 mm Blech, Rahmen und Drähte der Gitterbox"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 140000000, "source": "literature", "reference": "incropera-2018"},
    {"id": "powder-coated-steel", "title": T("Sheet steel 1 mm, white powder coat, greyed by dust round the slots", "Stahlblech 1 mm, weiß pulverbeschichtet, um die Schlitze vom Staub vergraut"), "emissivity": 0.9, "solarAbsorptivity": 0.35, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 140000000, "source": "literature", "reference": "incropera-2018"},
    {"id": "black-polystyrene", "title": T("Black polystyrene blades, adjustable in their slots", "Schwarze Polystyrol-Lamellen, in ihren Schlitzen verstellbar"), "emissivity": 0.95, "solarAbsorptivity": 0.95, "densityKgM3": 1050, "conductivityWmK": 0.16, "specificHeatJKgK": 1300, "source": "literature", "reference": "en-iso-10456"},
    {"id": "softwood", "title": T("Softwood floor boards 20 mm, grey and scuffed", "Nadelholz-Bodenbretter 20 mm, grau und abgewetzt"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 450, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "literature", "reference": "en-338"},
    {"id": "aluminium-flex", "title": T("Aluminium flexible duct DN 200, cut and crumpled", "Aluminium-Flexrohr DN 200, abgeschnitten und zerknittert"), "emissivity": 0.2, "solarAbsorptivity": 0.3, "densityKgM3": 2700, "conductivityWmK": 200, "specificHeatJKgK": 900, "source": "literature", "reference": "incropera-2018"},
]


def layer(lid, en, de, kind, material, t, k, rho, c, src="literature", ref="en-iso-10456"):
    """🧅 One thermal layer from thickness, conductivity, density and specific heat."""
    return {"id": lid, "title": T(en, de), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": r6(t / k), "heatCapacityJM2K": round(t * rho * c, 1), "source": src, "reference": ref}


def region(rid, en, de, model, material, length, geometry, layers, extra, src="authored-estimate", ref="swirl-diffuser-catalogues"):
    """🔥 One thermal region with its area from AREA and its heat capacity from its layers."""
    out = {"id": rid, "title": T(en, de), "kind": "surface", "model": model, "material": material, "areaM2": AREA[rid], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.2,
           "layers": layers, "heatCapacityJM2K": round(sum(l["heatCapacityJM2K"] for l in layers), 1), "source": src, "reference": ref}
    out.update(extra)
    return out


FACE_LAYER = [layer("sheet", "Powder-coated sheet steel 1 mm", "Pulverbeschichtetes Stahlblech 1 mm", "metal", "powder-coated-steel", 0.001, 50, 7850, 460)]
BOX_LAYER = [layer("sheet", "Galvanised sheet steel 0.7 mm", "Verzinktes Stahlblech 0,7 mm", "metal", "galvanised-steel", BT, 50, 7850, 460, ref="en-10346")]
THERMAL = {
    "environment": {"airTempC": ROOM_C, "meanRadiantTempC": ROOM_C, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "supply", "title": T("Supply air through the reinstalled diffuser", "Zuluft durch den wieder eingebauten Auslass"), "levels": [
            {"v": 0, "title": T("Off: stored, carried or plant off", "Aus: gelagert, getragen oder Anlage aus")},
            {"v": 0.5, "title": T("Half flow, 180 m3/h", "Halber Strom, 180 m3/h")},
            {"v": 1, "title": T("Design flow, 360 m3/h at 16 degC into a room of 24 degC", "Auslegungsstrom, 360 m3/h mit 16 °C in einen Raum von 24 °C")}]},
    ],
    "regions": [
        region("crate-frame", "Frame of the mesh box: feet, base frame, posts, rim, rail, flap frame, sign plate", "Rahmen der Gitterbox: Füße, Grundrahmen, Pfosten, Rand, Riegel, Klappenrahmen, Anschriftenblech", "passive", "galvanised-steel", 0.87, "vertical-plate",
               [layer("profile", "Steel profile wall 3 mm", "Stahlprofilwand 3 mm", "metal", "galvanised-steel", POST_T, 50, 7850, 460, ref="en-10346")], {}, ref="din-15155"),
        region("mesh", "Welded mesh walls, 5 mm wire at 50 mm", "Geschweißte Gitterwände, 5 mm Draht im Abstand von 50 mm", "passive", "galvanised-steel", 0.005, "vertical-plate",
               [layer("wire", "Steel wire 5 mm", "Stahldraht 5 mm", "metal", "galvanised-steel", WIRE, 50, 7850, 460, ref="en-10346")], {}, ref="din-15155"),
        region("floor-boards", "Softwood floor boards of the box", "Nadelholz-Bodenbretter der Box", "passive", "softwood", 0.8, "horizontal-plate-up",
               [layer("timber", "Softwood 20 mm", "Nadelholz 20 mm", "timber", "softwood", 0.02, 0.13, 450, 1600, ref="en-338")], {}, src="literature", ref="en-338"),
        region("stored-faces", "Face plates of the nine stored diffusers", "Frontplatten der neun gelagerten Auslässe", "passive", "powder-coated-steel", F, "vertical-plate", FACE_LAYER, {}),
        region("stored-plenums", "Plenum boxes and spigots of the nine stored diffusers", "Anschlusskästen und Stutzen der neun gelagerten Auslässe", "passive", "galvanised-steel", B, "vertical-plate", BOX_LAYER, {}),
        region("ceiling-grid", "Piece of ceiling grid and the four hanger rods", "Stück Deckenraster und die vier Abhängestäbe", "passive", "powder-coated-steel", TEE_H, "vertical-plate",
               [layer("sheet", "Coated sheet steel 1 mm", "Beschichtetes Stahlblech 1 mm", "metal", "powder-coated-steel", TEE_T, 50, 7850, 460)], {}, ref="en-13964"),
        region("flexible-duct", "Flexible duct: the cut remnant on the left spigot and the loose piece of the top diffuser", "Flexrohr: der abgeschnittene Rest am linken Stutzen und das lose Stück des obersten Auslasses", "passive", "aluminium-flex", 2 * FLEX_R, "vertical-plate",
               [layer("foil", "Aluminium foil on a wire helix, 0.15 mm", "Aluminiumfolie auf Drahtwendel, 0,15 mm", "metal", "aluminium-flex", 0.00015, 200, 2700, 900)], {}, ref="en-13180"),
        region("outlet-face", "Face plate of the top diffuser, cooled by the supply air when reinstalled", "Frontplatte des obersten Auslasses, nach dem Wiedereinbau von der Zuluft gekühlt", "operating", "powder-coated-steel", F, "horizontal-plate-down", FACE_LAYER,
               {"operating": {"key": "supply", "heatW": -30}, "ratedPowerW": 0, "ratedPowerBasis": "passive"}),
        region("outlet-plenum", "Plenum box and spigot of the top diffuser, filled with supply air when reinstalled", "Anschlusskasten und Stutzen des obersten Auslasses, nach dem Wiedereinbau mit Zuluft gefüllt", "operating", "galvanised-steel", B, "horizontal-plate-up", BOX_LAYER,
               {"operating": {"key": "supply", "heatW": -35}}),
    ],
    "emitters": [
        {"id": f"swirl-{name}", "kind": "vent", "title": T(f"Swirl jet leaving the face to the {name} along the ceiling", f"Drallstrahl, der die Frontplatte nach {de} an der Decke entlang verlässt"), "anchor": f"outlet-{name}", "directionDeg": deg, "diameterM": 0.13,
         "operatingKey": "supply", "volumeFlowM3S": FLOW_M3S / 2, "temperatureRiseK": SUPPLY_DT, "source": "authored-estimate", "reference": "en-12238"}
        for name, de, deg in (("left", "links", 180), ("right", "rechts", 0))
    ],
    "assumptions": [
        T(f"Stored, carried and lifted, everything is at the {ROOM_C:.0f} degC of the room. Reinstalled, the top diffuser passes {FLOW_M3S * 3600:.0f} m3/h of supply air at {ROOM_C + SUPPLY_DT:.0f} degC: the 24 slots give the air a swirl, it leaves radially along the ceiling and mixes with room air within about a metre. The two emitters are the left and the right half of that radial jet in the plane of the elevation.",
          f"Gelagert, getragen und gehoben hat alles die {ROOM_C:.0f} °C des Raums. Wieder eingebaut strömen durch den obersten Auslass {FLOW_M3S * 3600:.0f} m3/h Zuluft mit {ROOM_C + SUPPLY_DT:.0f} °C: die 24 Schlitze geben der Luft einen Drall, sie tritt radial an der Decke entlang aus und mischt sich innerhalb etwa eines Meters mit Raumluft. Die zwei Emitter sind die linke und die rechte Hälfte dieses radialen Strahls in der Ebene der Seitenansicht."),
        T("A diffuser is a passive air terminal and draws no power (passive, 0 W). The cool air takes about 30 W from the room through the face plate and 35 W through the uninsulated plenum box in the ceiling void (8 K, about 6 W/m2K on both sides).",
          "Ein Auslass ist ein passives Luftdurchlasselement und nimmt keine Leistung auf (passiv, 0 W). Die kühle Luft nimmt dem Raum über die Frontplatte etwa 30 W und über den ungedämmten Anschlusskasten im Deckenhohlraum 35 W ab (8 K, etwa 6 W/m2K beidseitig)."),
        T("Worn surfaces carry the emissivities of their state (Incropera): dusty white powder coat 0.9, dull galvanising 0.28 (about 0.1 when new), black polystyrene 0.95, grey softwood 0.9. The plenum boxes are open through their spigots, so their inner faces count as air-washed surface.",
          "Gealterte Oberflächen haben die Emissionsgrade ihres Zustands (Incropera): staubige weiße Pulverbeschichtung 0,9, matte Verzinkung 0,28 (neu etwa 0,1), schwarzes Polystyrol 0,95, graues Nadelholz 0,9. Die Anschlusskästen sind über ihre Stutzen offen, ihre Innenflächen zählen daher als luftberührte Oberfläche."),
    ],
}

STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "assumptions": [
    T(f"No support is permanent: each pose names its contacts. Stored, the mesh box of {M_CRATE_TARE:.0f} kg stands on its four pressed feet with {M_STACK + M_UNIT:.0f} kg of diffusers on its floor boards (contacts, friction 0.5); lifted, two forklift forks carry the long members of the base frame at four points (pins); reinstalled, the top diffuser hangs on four hangers at its lugs (pins) while the box stays on its feet.",
      f"Kein Auflager ist dauerhaft: jede Pose nennt ihre Kontakte. Gelagert steht die Gitterbox von {M_CRATE_TARE:.0f} kg auf ihren vier gepressten Füßen mit {M_STACK + M_UNIT:.0f} kg Auslässen auf ihren Bodenbrettern (Kontakte, Reibung 0,5); gehoben tragen zwei Staplergabeln die Längsträger des Grundrahmens an vier Punkten (Gelenke); eingebaut hängt der oberste Auslass an vier Abhängern an seinen Laschen (Gelenke), während die Box auf ihren Füßen bleibt."),
    T(f"The solver treats the whole asset as one rigid body: in the reinstalled poses feet and hangers share the {M_TOTAL:.0f} kg, although the hangers really carry only the {M_HUNG:.1f} kg of one diffuser with its rods, duct piece and the grid clipped to its face, and the 15 N of the flexible duct. Taken out by hand, the diffuser is carried by two hands with {M_HAND * 9.81 / 2:.0f} N each.",
      f"Der Löser behandelt das ganze Asset als einen starren Körper: in den Einbauposen teilen sich Füße und Abhänger die {M_TOTAL:.0f} kg, obwohl die Abhänger in Wirklichkeit nur die {M_HUNG:.1f} kg eines Auslasses mit Stäben, Rohrstück und dem an seine Frontplatte geklemmten Raster sowie die 15 N des Flexrohrs tragen. Von Hand herausgenommen wird der Auslass von zwei Händen mit je {M_HAND * 9.81 / 2:.0f} N getragen."),
    T(f"Members: four posts of square hollow section 40 x 40 x 3 mm (A 4.4 cm2, I 10.1 cm4 each), base frame and rim, mesh of 5 mm wire ({M_MESH:.1f} kg); each diffuser is a face plate of 1 mm sheet ({M_FACE:.1f} kg) on a plenum box of 0.7 mm sheet ({M_PLENUM:.1f} kg). The grid piece of 24 x 38 mm tees weighs {M_GRID:.1f} kg, the four hanger rods {2 * M_RODS:.1f} kg, the flexible duct {M_FLEX + M_DUCT:.2f} kg. Masses are section times density and sum to {M_TOTAL:.1f} kg.",
      f"Stäbe: vier Pfosten aus Quadrathohlprofil 40 x 40 x 3 mm (je A 4,4 cm2, I 10,1 cm4), Grundrahmen und Rand, Gitter aus 5 mm Draht ({M_MESH:.1f} kg); jeder Auslass ist eine Frontplatte aus 1 mm Blech ({M_FACE:.1f} kg) auf einem Anschlusskasten aus 0,7 mm Blech ({M_PLENUM:.1f} kg). Das Rasterstück aus T-Profilen 24 x 38 mm wiegt {M_GRID:.1f} kg, die vier Abhängestäbe {2 * M_RODS:.1f} kg, das Flexrohr {M_FLEX + M_DUCT:.2f} kg. Die Massen sind Querschnitt mal Dichte und summieren sich zu {M_TOTAL:.1f} kg."),
], "clinical": False}

NEW_TAGS = {
    "swirl-diffuser": T("swirl diffuser", "Drallauslass"),
    "plenum-box": T("plenum box", "Anschlusskasten"),
    "mesh-box-pallet": T("mesh box pallet", "Gitterboxpalette"),
}
TAG_IDS = ["component", "reclaimed", "used", "hvac", "ventilation", "cooling", "air-handling", "supply-air", "air-outlet", "air-jet", "diffuser", "swirl-diffuser", "plenum-box", "ceiling", "mesh-box-pallet", "cage-pallet", "welded-mesh",
           "stacked-goods", "galvanised-steel", "powder-coated-steel", "sheet-steel", "plastic", "timber", "operating", "thermal"]


def tags():
    """🏷 The tag objects: titles of existing ids from the ticket's tags.json, handwritten titles for the new ids."""
    known = json.load(open(os.path.join(TICKET, "tags.json"), encoding="utf8"))
    return [{"id": t, "title": known[t] if t in known else NEW_TAGS[t]} for t in TAG_IDS]


def binding(regions, hung):
    """🌬 The region binding of a pose: everything indoors and unlit; faces lying against each other and boards under the stack are partly covered."""
    out = {}
    for r in regions:
        b = {"exposedFraction": 1, "sunlitFraction": 0}
        if r == "floor-boards":
            b = {"exposedFraction": 0.7, "sunlitFraction": 0, "contact": {"fraction": 0.3, "tempC": ROOM_C}}
        if r == "stored-faces":
            b = {"exposedFraction": 0.8, "sunlitFraction": 0, "contact": {"fraction": 0.2, "tempC": ROOM_C}}
        if r == "outlet-face" and not hung:
            b = {"exposedFraction": 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.1, "tempC": ROOM_C}}
        out[r] = b
    return out


def document():
    """📄 The whole asset document."""
    regions = [r["id"] for r in THERMAL["regions"]]
    box_a = 2 * (B + BH) * BT
    box_i = 2 * (B * BT * (BH / 2) ** 2) + 2 * (BT * BH ** 3 / 12)
    unit_section = {"areaM2": r6(box_a), "secondMomentM4": float(f"{box_i:.4e}"), "extremeFibreM": BH / 2, "material": "galvanised-steel", "title": T("Plenum box wall 567 x 130 x 0.7 mm", "Kastenwand 567 x 130 x 0,7 mm")}
    cx, cy = ORIGIN["crate"]
    bones = [
        {"id": "floor", "parent": None, "title": T("Hall floor frame (massless, fixed root)", "Hallenboden-Bezug (masselos, feste Wurzel)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "fixed"}},
        {"id": "crate", "parent": "floor", "title": T("Mesh box pallet: feet, base frame, posts, rim, flap frame and floor boards (lifted on forklift forks)", "Gitterboxpalette: Füße, Grundrahmen, Pfosten, Rand, Klappenrahmen und Bodenbretter (auf Staplergabeln gehoben)"),
         "x": cx, "y": cy, "angleDeg": 0, "lengthM": 2 * XI, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 3.0},
         "mass": {"kg": r6(M_CRATE), "comX": XI + 0.035, "comY": r6(0.40 - cy), "distribution": "uniform", "source": "literature", "reference": "din-15155"},
         "section": {"areaM2": 0.001776, "secondMomentM4": 4.04e-7, "extremeFibreM": 0.02, "material": "galvanised-steel", "title": T("Four posts of square hollow section 40 x 40 x 3 mm", "Vier Pfosten aus Quadrathohlprofil 40 x 40 x 3 mm")}},
        {"id": "mesh", "parent": "crate", "title": T("Welded mesh of the four walls and the flap, 5 mm wire at 50 mm", "Geschweißtes Gitter der vier Wände und der Klappe, 5 mm Draht im Abstand von 50 mm"),
         "x": 0, "y": r6(ORIGIN["mesh"][1] - cy), "angleDeg": 0, "lengthM": 2 * XI, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_MESH), "comX": XI - 0.035, "comY": r6(0.56 - ORIGIN["mesh"][1]), "distribution": "uniform", "source": "authored-estimate", "reference": "din-15155"},
         "section": {"areaM2": float(f"{WIRE_A:.4e}"), "secondMomentM4": float(f"{math.pi * WIRE ** 4 / 64:.4e}"), "extremeFibreM": WIRE / 2, "material": "galvanised-steel", "title": T("Round wire 5 mm", "Runddraht 5 mm")}},
        {"id": "stack", "parent": "crate", "title": T("Nine diffusers that stay in the box: eight on edge in four rows and the left one lying on top", "Neun Auslässe, die in der Box bleiben: acht hochkant in vier Reihen und der linke obenauf liegende"),
         "x": 0, "y": r6(FLOOR - cy), "angleDeg": 0, "lengthM": 2 * XI, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_STACK), "comX": XI - 0.035, "comY": r6(0.51 - FLOOR), "distribution": "uniform", "source": "authored-estimate", "reference": "swirl-diffuser-catalogues"}, "section": unit_section},
        {"id": "diffuser-1", "parent": "crate", "title": T("Top right diffuser, lying face down: taken out by hand and reinstalled in the ceiling grid", "Oberster rechter Auslass, mit der Frontplatte nach unten liegend: von Hand herausgenommen und im Deckenraster wieder eingebaut"),
         "x": r6(-cx), "y": r6(TOP_Y0 - cy), "angleDeg": 0, "lengthM": 0.6, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 4.0},
         "mass": {"kg": r6(M_UNIT), "comX": XR, "comY": 0.07, "distribution": "uniform", "source": "authored-estimate", "reference": "swirl-diffuser-catalogues"}, "section": unit_section},
        {"id": "duct-collar", "parent": "diffuser-1", "title": T("Loose piece of flexible duct DN 200: inside the plenum box when stored, over the spigot when reinstalled", "Loses Stück Flexrohr DN 200: gelagert im Anschlusskasten, eingebaut über dem Stutzen"),
         "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.6, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.3},
         "mass": {"kg": M_DUCT, "comX": XR, "comY": r6((DUCT_N0 + DUCT_N1) / 2), "distribution": "uniform", "source": "authored-estimate", "reference": "en-13180"}, "section": unit_section},
    ] + [
        {"id": f"hangers-{name}", "parent": "diffuser-1", "title": T(f"{name.capitalize()} pair of hanger rods, folded down along the suspension lugs, upright when reinstalled", f"{de} Paar Abhängestäbe, an den Aufhängelaschen umgelegt, eingebaut aufgerichtet"),
         "x": r6(XR + side * LUG_A), "y": r6(HOLE_N), "angleDeg": rest, "lengthM": ROD_L, "joint": {"type": "revolute", "minDeg": min(0, turn), "maxDeg": max(0, turn)},
         "mass": {"kg": r6(M_RODS), "comX": r6(ROD_L / 2 - 0.01), "comY": 0, "distribution": "uniform", "source": "authored-estimate", "reference": "en-13964"},
         "section": {"areaM2": 5.027e-05, "secondMomentM4": 2.011e-10, "extremeFibreM": 0.004, "material": "galvanised-steel", "title": T("Hanger rod 8 mm", "Abhängestab 8 mm")}}
        for name, de, side, rest, turn in (("rear", "Hinteres", -1, 0, 90), ("front", "Vorderes", 1, 180, -90))
    ] + [
        {"id": "ceiling-grid", "parent": "crate", "title": T("Piece of ceiling grid with two fields of 600 x 600 mm: the two top diffusers lie in it, raised to the ceiling when reinstalled", "Stück Deckenraster mit zwei Feldern 600 x 600 mm: die zwei obersten Auslässe liegen darin, eingebaut auf Deckenhöhe"),
         "x": r6(-cx), "y": r6(TOP_Y0 - cy), "angleDeg": 0, "lengthM": GRID_X, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 4.0},
         "mass": {"kg": r6(M_GRID), "comX": 0, "comY": 0.013, "distribution": "uniform", "source": "authored-estimate", "reference": "en-13964"},
         "section": {"areaM2": 8.1e-05, "secondMomentM4": 1.21e-08, "extremeFibreM": 0.0255, "material": "powder-coated-steel", "title": T("Tee 24 x 38 mm of 1 and 1.5 mm sheet", "T-Profil 24 x 38 mm aus 1 und 1,5 mm Blech")}},
    ]
    anchors, feet_ids, fork_ids, lug_ids = [], [], [], []
    for sx, nx, dx in ((-1, "rear", "hinterer"), (1, "front", "vorderer")):
        for sz, nz, dz in ((-1, "right", "rechter"), (1, "left", "linker")):
            aid = f"foot-{nx}-{nz}"
            feet_ids.append(aid)
            anchors.append({"id": aid, "bone": "crate", "x": r6(sx * (XO - FOOT_TOP / 2) - cx), "y": r6(-cy), "z": r6(sz * (ZO - FOOT_Z / 2)), "kind": "contact", "support": "contact", "footprintLengthM": FOOT_BOT, "footprintWidthM": FOOT_Z, "frictionCoefficient": 0.5,
                            "title": T(f"{nx.capitalize()} {nz} foot on the hall floor", f"{dx.capitalize()} {dz} Fuß auf dem Hallenboden")})
    for sx, nx, dx in ((-1, "rear", "hintere"), (1, "front", "vordere")):
        for sz, nz, dz in ((-1, "right", "rechts"), (1, "left", "links")):
            aid = f"fork-{nx}-{nz}"
            fork_ids.append(aid)
            anchors.append({"id": aid, "bone": "crate", "x": r6(sx * 0.28 - cx), "y": r6(FOOT_H - cy), "z": r6(sz * (ZO - BASE_W / 2)), "kind": "support", "support": "pin",
                            "title": T(f"{nx.capitalize()} fork under the {nz} long member of the base frame", f"{dx.capitalize()} Gabel unter dem Längsträger {dz} des Grundrahmens")})
    for sa, na, da in ((-1, "rear", "hintere"), (1, "front", "vordere")):
        for sb, nb, db in ((-1, "right", "rechte"), (1, "left", "linke")):
            aid = f"hanger-{na}-{nb}"
            lug_ids.append(aid)
            anchors.append({"id": aid, "bone": "diffuser-1", "x": r6(XR + sa * LUG_A), "y": r6(N_BOX + 0.018), "z": r6(sb * HB), "kind": "support", "support": "pin",
                            "title": T(f"Hole of the {na} {nb} suspension lug: hanger from the slab", f"Loch der {da}n {db}n Aufhängelasche: Abhänger von der Rohdecke".replace("hinteren rechten", "hinteren rechten"))})
    for side, name, de in ((-1, "left", "linken"), (1, "right", "rechten")):
        anchors.append({"id": f"outlet-{name}", "bone": "diffuser-1", "x": r6(XR + side * 0.2), "y": -0.004, "z": 0, "kind": "emitter", "title": T(f"Slots on the {name} half of the face", f"Schlitze der {de} Hälfte der Frontplatte")})
        anchors.append({"id": f"grip-{name}", "bone": "diffuser-1", "x": r6(XR + side * HF), "y": 0.07, "z": 0, "kind": "load", "title": T(f"{name.capitalize()} edge of the diffuser, where a hand grips it", f"Kante des Auslasses an der {de} Seite, an der eine Hand greift")})
    anchors.append({"id": "spigot", "bone": "diffuser-1", "x": XR, "y": r6(N_TOP), "z": 0, "kind": "load", "title": T("Spigot DN 200, where the flexible duct is clamped on", "Stutzen DN 200, auf den das Flexrohr geklemmt wird")})
    off = {"supply": 0}
    quiet = {"swirl-left": 0, "swirl-right": 0}
    hung = {"diffuser-1": {"dy": r6(HUNG_DY)}, "ceiling-grid": {"dy": r6(HUNG_DY)}, "duct-collar": {"dy": DUCT_DY}, "hangers-rear": {"angleDeg": 90}, "hangers-front": {"angleDeg": -90}}
    duct = {"id": "flexible-duct", "kind": "imposed", "title": T("Flexible duct DN 200 hanging on the spigot, 15 N", "Flexrohr DN 200 am Stutzen, 15 N"), "anchor": "spigot", "fxN": 0, "fyN": -15, "source": "authored-estimate", "reference": "en-13180"}
    hand = M_HAND * 9.81 / 2
    poses = [
        {"id": "stored", "title": T("Stored in the mesh box", "In der Gitterbox gelagert"), "description": T(
            "Dismantled and dusty, eight diffusers stand on edge in four rows on the floor boards of the mesh box, face plates outwards in the outer rows, and two lie face down on top in a piece of the ceiling grid; the hanger rods of the right one are folded down, and the flattened end of a cut flexible duct hangs from the left spigot over the box edge; the flap is closed.",
            "Ausgebaut und staubig stehen acht Auslässe hochkant in vier Reihen auf den Bodenbrettern der Gitterbox, die Frontplatten in den äußeren Reihen nach außen, und zwei liegen mit der Frontplatte nach unten obenauf in einem Stück Deckenraster; die Abhängestäbe des rechten sind umgelegt, und vom linken Stutzen hängt das plattgedrückte Ende eines abgeschnittenen Flexrohrs über die Kastenkante; die Klappe ist geschlossen."),
         "bones": {}, "ground": "authored", "contacts": feet_ids, "thermal": {"operating": off, "regions": binding(regions, False), "emitters": quiet}, "loads": []},
        {"id": "taken-out", "title": T("One diffuser taken out", "Ein Auslass herausgenommen"), "description": T(
            f"The top right diffuser is lifted {TAKEN_DY:.2f} m out of the box by two hands at its edges, {hand:.0f} N each; the empty field of the grid and the upper edges of the four standing diffusers below it show.",
            f"Der oberste rechte Auslass wird von zwei Händen an seinen Kanten {TAKEN_DY:.2f} m aus der Box gehoben, je {hand:.0f} N; das leere Rasterfeld und die Oberkanten der vier darunter stehenden Auslässe werden sichtbar."),
         "bones": {"diffuser-1": {"dy": TAKEN_DY}}, "ground": "authored", "contacts": feet_ids, "thermal": {"operating": off, "regions": binding(regions, True), "emitters": quiet},
         "loads": [{"id": f"hand-{name}", "kind": "imposed", "title": T(f"{name.capitalize()} hand carries half the diffuser, {hand:.0f} N upwards", f"Die {de} Hand trägt den halben Auslass, {hand:.0f} N nach oben"), "anchor": f"grip-{name}", "fxN": 0, "fyN": r6(hand), "source": "authored-estimate"}
                   for name, de in (("left", "linke"), ("right", "rechte"))]},
        {"id": "lifted", "title": T("Lifted on forklift forks", "Auf Staplergabeln angehoben"), "description": T(
            f"Two forks entered from the flap side carry the base frame {FORK_DY:.2f} m above the floor; the {M_TOTAL:.0f} kg of box and diffusers travel together.",
            f"Zwei von der Klappenseite eingefahrene Gabeln tragen den Grundrahmen {FORK_DY:.2f} m über dem Boden; die {M_TOTAL:.0f} kg aus Box und Auslässen fahren zusammen."),
         "bones": {"crate": {"dy": FORK_DY}}, "ground": "authored", "contacts": fork_ids, "thermal": {"operating": off, "regions": binding(regions, False), "emitters": quiet}, "loads": []},
        {"id": "reinstalled", "title": T("Reinstalled in the ceiling grid, supply air on", "Im Deckenraster wieder eingebaut, Zuluft an"), "description": T(
            f"The top diffuser lies flush in the right field of its piece of 600 mm ceiling grid with the underside of its face {CEILING:.1f} m above the floor; the four hanger rods at its lugs stand upright up to their cut ends, and the piece of flexible duct is pulled over its spigot (slab, further ceiling and duct run belong to the building and are not drawn): {FLOW_M3S * 3600:.0f} m3/h of air at {ROOM_C + SUPPLY_DT:.0f} degC leave the 24 slots as a swirl along the ceiling; the box with the other nine stands below.",
            f"Der oberste Auslass liegt bündig im rechten Feld seines Stücks 600 mm Deckenraster, die Unterseite seiner Frontplatte {CEILING:.1f} m über dem Boden; die vier Abhängestäbe an seinen Laschen stehen aufrecht bis zu ihren abgeschnittenen Enden, und das Stück Flexrohr ist über den Stutzen gezogen (Rohdecke, übrige Decke und weiterer Rohrverlauf gehören zum Gebäude und sind nicht gezeichnet): {FLOW_M3S * 3600:.0f} m3/h Luft mit {ROOM_C + SUPPLY_DT:.0f} °C verlassen die 24 Schlitze als Drall an der Decke entlang; die Box mit den anderen neun steht darunter."),
         "bones": hung, "ground": "authored", "contacts": feet_ids + lug_ids, "thermal": {"operating": {"supply": 1}, "regions": binding(regions, True), "emitters": {"swirl-left": 1, "swirl-right": 1}}, "loads": [duct]},
        {"id": "reinstalled-off", "title": T("Reinstalled in the ceiling grid, supply air off", "Im Deckenraster wieder eingebaut, Zuluft aus"), "description": T(
            "The same place in the ceiling with the plant off: the diffuser hangs at room temperature and only its weight and the flexible duct load the four hangers.",
            "Derselbe Platz in der Decke bei abgeschalteter Anlage: der Auslass hängt bei Raumtemperatur, nur sein Gewicht und das Flexrohr belasten die vier Abhänger."),
         "bones": hung, "ground": "authored", "contacts": feet_ids + lug_ids, "thermal": {"operating": off, "regions": binding(regions, True), "emitters": quiet}, "loads": [duct]},
    ]
    clips = [
        {"id": "lift", "title": T("Lift the box on the forks", "Box auf den Gabeln anheben"), "description": T(
            f"The forks touch the base frame after two seconds and raise the box {FORK_DY:.2f} m in six seconds.",
            f"Die Gabeln berühren nach zwei Sekunden den Grundrahmen und heben die Box in sechs Sekunden {FORK_DY:.2f} m an."),
         "durationS": 10, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 8, "pose": "lifted", "ease": "smooth"}, {"t": 10, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 2.2} for a in feet_ids] + [{"anchor": a, "fromS": 2, "toS": 10} for a in fork_ids],
         "phases": [{"id": "forks-in", "fromS": 0, "toS": 2, "title": T("Forks in", "Gabeln einfahren")}, {"id": "hoist", "fromS": 2, "toS": 8, "title": T("Hoisting", "Heben")}, {"id": "hold", "fromS": 8, "toS": 10, "title": T("Holding", "Halten")}],
         "events": [{"t": 2.2, "kind": "contact-off", "title": T("Feet leave the floor", "Füße verlassen den Boden"), "target": "crate"}],
         "tracks": []},
        {"id": "take-out", "title": T("Take the top diffuser out", "Obersten Auslass herausnehmen"), "description": T(
            f"Two hands grip the edges of the top right diffuser after one second and lift it {TAKEN_DY:.2f} m clear of the rim in four seconds.",
            f"Zwei Hände greifen nach einer Sekunde die Kanten des obersten rechten Auslasses und heben ihn in vier Sekunden {TAKEN_DY:.2f} m über den Rand."),
         "durationS": 7, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 5, "pose": "taken-out", "ease": "smooth"}, {"t": 7, "pose": "taken-out", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 7} for a in feet_ids],
         "phases": [{"id": "grip", "fromS": 0, "toS": 1, "title": T("Gripping", "Greifen")}, {"id": "raise", "fromS": 1, "toS": 5, "title": T("Lifting out", "Herausheben")}, {"id": "hold", "fromS": 5, "toS": 7, "title": T("Holding", "Halten")}],
         "events": [{"t": 1, "kind": "contact-on", "title": T("Hands on the edges", "Hände an den Kanten"), "target": "diffuser-1"}],
         "tracks": []},
        {"id": "supply-start", "title": T("Supply air start after reinstallation", "Zuluftstart nach dem Wiedereinbau"), "description": T(
            f"The reinstalled diffuser hangs at room temperature; the plant starts after thirty seconds, reaches the design flow in one minute, and the {ROOM_C + SUPPLY_DT:.0f} degC air cools plenum box and face plate over the next minutes.",
            f"Der wieder eingebaute Auslass hängt bei Raumtemperatur; die Anlage startet nach dreißig Sekunden, erreicht in einer Minute den Auslegungsstrom, und die Luft mit {ROOM_C + SUPPLY_DT:.0f} °C kühlt Anschlusskasten und Frontplatte in den folgenden Minuten."),
         "durationS": 600, "fps": 1, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-off", "ease": "step"}, {"t": 30, "pose": "reinstalled", "ease": "step"}, {"t": 600, "pose": "reinstalled", "ease": "step"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 600} for a in feet_ids + lug_ids],
         "phases": [{"id": "still", "fromS": 0, "toS": 30, "title": T("Still", "Stillstand")}, {"id": "run-up", "fromS": 30, "toS": 90, "title": T("Run-up", "Hochlauf")}, {"id": "design", "fromS": 90, "toS": 600, "title": T("Design flow", "Auslegungsstrom")}],
         "events": [{"t": 30, "kind": "operating", "title": T("Plant starts", "Anlage startet"), "target": "supply"}, {"t": 90, "kind": "operating", "title": T("Design flow reached", "Auslegungsstrom erreicht"), "target": "supply"}],
         "tracks": [{"target": "operating:supply", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]}] +
                   [{"target": f"emitter:swirl-{name}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]} for name in ("left", "right")]},
    ]
    asset = {
        "id": SLUG, "category": "components", "title": T("Used Swirl Diffusers in a Mesh Crate", "Gebrauchte Drallauslässe in der Gitterbox"), "summary": SUMMARY,
        "tags": tags(), "provenance": PROVENANCE,
        "dimensions": {"heightM": HO, "widthM": 2 * XO, "depthM": 2 * ZO, "massKg": r6(M_TOTAL)},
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
    v = doc["asset"]["volumes"]
    print("[DEBUG] solids " + "; ".join(f"1:{s} {len(v[s]['body'])}/{len(v[s]['thermal'])}/{len(v[s]['structure'])}" for s in ("50", "100", "200", "500")))
    print(f"[DEBUG] mesh {M_MESH:.2f} kg, crate {M_CRATE:.2f} kg, boards {M_BOARDS:.2f} kg, face {M_FACE:.2f} kg, plenum {M_PLENUM:.2f} kg, unit {M_UNIT:.2f} kg, total {M_TOTAL:.2f} kg")
