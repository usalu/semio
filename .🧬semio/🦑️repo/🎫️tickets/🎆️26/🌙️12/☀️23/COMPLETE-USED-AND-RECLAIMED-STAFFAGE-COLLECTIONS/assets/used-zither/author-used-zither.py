"""🎼️ The authoritative chisel of the asset `used-zither`: states every hand-chosen number of the used concert zither, its ring plectrum, its case and the zither table, and writes `🔣️.json` next to this file.

Run: `python3 author-used-zither.py [areas.json]` (the optional file maps thermal region ids to the 1:50 outer areas measured by the validator).

The frame and part helpers of the first half are taken from the geometry kit of the sibling `used-violin`; every number of the second half is this asset's own.

@see ../../brief.md (the binding brief of this ticket)
@see ../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts (`VolumeSolid`, `Shape`, `Solid`)
"""
import json
import pathlib
import sys
import math

DEG = math.pi / 180


def mat_mul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def mat_vec(a, v):
    return [sum(a[i][k] * v[k] for k in range(3)) for i in range(3)]


def transpose(a):
    return [[a[j][i] for j in range(3)] for i in range(3)]


def rot_w(deg):
    c, s = math.cos(deg * DEG), math.sin(deg * DEG)
    return [[c, -s, 0], [s, c, 0], [0, 0, 1]]


def rot_v(deg):
    c, s = math.cos(deg * DEG), math.sin(deg * DEG)
    return [[c, 0, -s], [0, 1, 0], [s, 0, c]]


def rot_u(deg):
    c, s = math.cos(deg * DEG), math.sin(deg * DEG)
    return [[1, 0, 0], [0, c, s], [0, -s, c]]


def placement(angle=0.0, abduction=0.0, twist=0.0):
    return mat_mul(mat_mul(rot_w(angle), rot_v(abduction)), rot_u(twist))


def decompose(m):
    b = math.asin(max(-1.0, min(1.0, m[2][0])))
    c = math.atan2(-m[2][1], m[2][2])
    a = math.atan2(m[1][0], m[0][0])
    return a / DEG, b / DEG, c / DEG


def add(a, b):
    return [a[i] + b[i] for i in range(3)]


def sub(a, b):
    return [a[i] - b[i] for i in range(3)]


def scale(a, k):
    return [x * k for x in a]


def dot(a, b):
    return sum(a[i] * b[i] for i in range(3))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    n = math.sqrt(dot(a, a))
    return [x / n for x in a]


def columns(u, v, w):
    return [[u[0], v[0], w[0]], [u[1], v[1], w[1]], [u[2], v[2], w[2]]]


class Frame:
    """📐️ A world frame of a bone: origin and the rotation whose columns are u, v, w."""

    def __init__(self, origin, rotation):
        self.o = list(origin)
        self.r = rotation

    def world(self, p):
        return add(self.o, mat_vec(self.r, p))

    def local(self, p):
        return mat_vec(transpose(self.r), sub(p, self.o))

    def axis(self, i):
        return [self.r[0][i], self.r[1][i], self.r[2][i]]


def compose(parent, x, y, z, rest, offset=None, d=(0.0, 0.0)):
    r_off = offset if offset is not None else [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
    origin = parent.world([x + d[0], y + d[1], z])
    return Frame(origin, mat_mul(mat_mul(parent.r, rest), r_off))


def r6(x):
    return round(x + 0.0, 6)


def pts(points):
    return [[r6(a), r6(b)] for a, b in points]


def rect(a0, a1, b0, b1):
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def polygon_circle(cx, cy, r, n=12):
    return [(cx + r * math.cos(2 * math.pi * k / n), cy + r * math.sin(2 * math.pi * k / n)) for k in range(n)]


def stadium(p0, p1, r, n=6):
    du, dv = p1[0] - p0[0], p1[1] - p0[1]
    ang = math.atan2(dv, du)
    out = []
    for k in range(n + 1):
        t = ang - math.pi / 2 + math.pi * k / n
        out.append((p1[0] + r * math.cos(t), p1[1] + r * math.sin(t)))
    for k in range(n + 1):
        t = ang + math.pi / 2 + math.pi * k / n
        out.append((p0[0] + r * math.cos(t), p0[1] + r * math.sin(t)))
    return out


def band(p0, p1, r):
    du, dv = p1[0] - p0[0], p1[1] - p0[1]
    n = math.hypot(du, dv)
    nx, ny = -dv / n * r, du / n * r
    return [(p0[0] + nx, p0[1] + ny), (p1[0] + nx, p1[1] + ny), (p1[0] - nx, p1[1] - ny), (p0[0] - nx, p0[1] - ny)]


def offset_polyline(points, half):
    left, right = [], []
    for i, p in enumerate(points):
        if i == 0:
            d = unit([points[1][0] - p[0], points[1][1] - p[1], 0])
            n = [-d[1], d[0]]
            k = 1.0
        elif i == len(points) - 1:
            d = unit([p[0] - points[i - 1][0], p[1] - points[i - 1][1], 0])
            n = [-d[1], d[0]]
            k = 1.0
        else:
            d0 = unit([p[0] - points[i - 1][0], p[1] - points[i - 1][1], 0])
            d1 = unit([points[i + 1][0] - p[0], points[i + 1][1] - p[1], 0])
            n0, n1 = [-d0[1], d0[0]], [-d1[1], d1[0]]
            n = unit([n0[0] + n1[0], n0[1] + n1[1], 0])[:2]
            k = 1.0 / max(0.2, n[0] * n0[0] + n[1] * n0[1])
        left.append((p[0] + n[0] * half * k, p[1] + n[1] * half * k))
        right.append((p[0] - n[0] * half * k, p[1] - n[1] * half * k))
    return left + right[::-1]


def area2(poly):
    s = 0.0
    for i in range(len(poly)):
        x0, y0 = poly[i]
        x1, y1 = poly[(i + 1) % len(poly)]
        s += x0 * y1 - x1 * y0
    return s / 2


def ccw(poly):
    return list(poly) if area2(poly) > 0 else list(poly)[::-1]


class Part:
    """🧩️ One physical part of one scale: its 3D solid and its 2D shape, bound to a bone, a material and optionally a thermal region."""

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, two_d=None, filled=True, pen=None):
        self.id = pid
        self.bone = bone
        self.material = material
        self.kind = kind
        self.geo = geo
        self.region = region
        self.role = role
        self.tone = tone
        self.flags = flags or {}
        self.two_d = two_d
        self.filled = filled
        self.pen = pen

    def solid(self):
        base = {"id": self.id, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        g = self.geo
        if self.kind == "pv":
            s = {"kind": "extrude", "profile": pts([(w, u) for u, w in ccw(g["profile"])]), "plane": "zx", "from": r6(g["v0"]), "to": r6(g["v1"])}
            if g.get("taper"):
                s["taperTo"] = list(g["taper"])
        elif self.kind == "pw":
            s = {"kind": "extrude", "profile": pts(ccw(g["profile"])), "plane": "xy", "from": r6(g["w0"]), "to": r6(g["w1"])}
        elif self.kind == "pu":
            s = {"kind": "extrude", "profile": pts(ccw(g["profile"])), "plane": "yz", "from": r6(g["u0"]), "to": r6(g["u1"])}
        elif self.kind == "ring_zx":
            s = {"kind": "extrude", "profile": pts([(w, u) for u, w in ccw(g["outer"])]), "holes": [pts([(w, u) for u, w in ccw(h)][::-1]) for h in g["holes"]], "plane": "zx", "from": r6(g["v0"]), "to": r6(g["v1"])}
        elif self.kind == "ring_xy":
            s = {"kind": "extrude", "profile": pts(ccw(g["outer"])), "holes": [pts(ccw(h)[::-1]) for h in g["holes"]], "plane": "xy", "from": r6(g["w0"]), "to": r6(g["w1"])}
        elif self.kind == "capsule":
            s = {"kind": "capsule", "p0": [r6(x) for x in g["p0"]], "p1": [r6(x) for x in g["p1"]], "r0": r6(g["r"]), "r1": r6(g["r"])}
        elif self.kind == "loft":
            s = {"kind": "loft", "sections": [{"at": [r6(x) for x in sec["at"]], "rx": r6(sec["rx"]), "ry": r6(sec["ry"]), "exponent": sec.get("exponent", 2), "rotation": [0.5, 0.5, 0.5, 0.5]} for sec in g["sections"]], "capStart": True, "capEnd": True}
        elif self.kind == "ellipsoid":
            s = {"kind": "ellipsoid", "radii": [r6(x) for x in g["radii"]], "transform": {"translation": [r6(x) for x in g["at"]]}}
        else:
            raise ValueError(self.kind)
        out = {**{k: base[k] for k in ("id",)}, **s, **{k: base[k] for k in ("bone", "material", "role", "tone")}}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out

    def shapes(self, origin_z):
        specs = self.two_d if self.two_d is not None else [(self.kind, self.geo, self.id)]
        out = []
        for kind, g, sid in specs:
            if kind == "pv":
                solid = {"kind": "extruded", "sweep": "v", "z0": r6(g["v0"]), "z1": r6(g["v1"])}
                points = g["profile"]
            elif kind == "pw":
                solid = {"kind": "extruded", "sweep": "w", "z0": r6(origin_z + g["w0"]), "z1": r6(origin_z + g["w1"])}
                if g.get("wtip"):
                    solid["zTip"] = [r6(origin_z + g["wtip"][0]), r6(origin_z + g["wtip"][1])]
                points = g["profile"]
            elif kind == "pu":
                solid = {"kind": "extruded", "sweep": "u", "z0": r6(g["u0"]), "z1": r6(g["u1"])}
                points = g["profile"]
            elif kind == "capsule":
                p0, p1, r = g["p0"], g["p1"], g["r"]
                solid = {"kind": "extruded", "sweep": "w", "z0": r6(origin_z + p0[2] - r), "z1": r6(origin_z + p0[2] + r)}
                if abs(p1[2] - p0[2]) > 1e-9:
                    raise ValueError("capsule 2D needs constant w")
                points = stadium((p0[0], p0[1]), (p1[0], p1[1]), r)
            else:
                raise ValueError(kind)
            shape = {"id": sid, "bone": self.bone, "role": self.role, "z": 0, "filled": self.filled, "tone": self.tone}
            if self.region:
                shape["region"] = self.region
            shape["material"] = self.material
            if self.pen is not None:
                shape["penMm"] = self.pen
            shape.update({"kind": "poly", "points": pts(ccw(points)), "closed": True, "solid": solid})
            out.append(shape)
        return out


class P(Part):
    """💍️ A part that may also be a pierced plate across the bone (`ring_yz`: outer loop and holes in v and w, extruded along u)."""

    def solid(self):
        if self.kind != "ring_yz":
            return super().solid()
        g = self.geo
        out = {"id": self.id, "kind": "extrude", "profile": pts(ccw(g["outer"])), "holes": [pts(ccw(h)[::-1]) for h in g["holes"]], "plane": "yz", "from": r6(g["u0"]), "to": r6(g["u1"]),
               "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out


HERE = pathlib.Path(__file__).parent
AREAS = json.loads(pathlib.Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {}
AREA_BETWEEN_SCALES = {"zither-body": 0.315, "case-hardware": 0.0125}
T = lambda en, de: {"en": en, "de": de}
TX = {"role": "texture", "flags": {"texture": True}, "filled": False}

TL, TD, TH, TOP_T = 0.80, 0.50, 0.68, 0.022
LEG, APRON_H, APRON_T = 0.040, 0.080, 0.020
CL, CW, SHELL_H, LID_H, WALL, BED = 0.66, 0.36, 0.070, 0.040, 0.005, 0.008
WH = CW / 2
LID_LEAN = -8.0
LID_CLOSED = 90.0 - LID_LEAN
CASE_AT = (0.07, SHELL_H, -0.038)
ZL, BODY_H, PLATE, FOOT = 0.56, 0.043, 0.004, 0.012
Z_AT = (0.03, -SHELL_H + WALL + BED + FOOT, -0.04)
FB_T = 0.008
TOPV = BODY_H
FBV = BODY_H + FB_T
STRV = 0.0535
PIN_V = BODY_H + 0.015
MELODY_W = [-0.118, -0.109, -0.100, -0.091, -0.082]
FREE_W = [round(-0.062 + 0.0064 * k, 4) for k in range(29)]
HITCH_U = 0.045
PIN_U = lambda w: 0.535 - (w + 0.062) * (0.060 / 0.1792)
STRING_N = 80.0
STRING_T = STRING_N * 34
RING_PIVOT = 0.040
RING_TIP = 0.062
RING_AT = (0.63, -SHELL_H + WALL + BED + RING_TIP, -0.14)
SIDE_X = 0.85
HAND_Y = 0.75
HANDLE_W = WH + 0.026
PLUCK_U = 0.40

IDENTITY = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
REST = {
    "floor": (None, 0, 0, 0, placement()),
    "table": ("floor", -TL / 2, TH, 0, placement()),
    "case-slide": ("table", *CASE_AT, placement()),
    "case-drop": ("case-slide", 0, 0, 0, placement()),
    "case": ("case-drop", 0, 0, 0, placement()),
    "lid": ("case", 0, 0, WH, placement(twist=LID_LEAN)),
    "zither-slide": ("case", *Z_AT, placement()),
    "zither-lift": ("zither-slide", 0, 0, 0, placement()),
    "zither": ("zither-lift", 0, 0, 0, placement()),
    "ring-slide": ("case", *RING_AT, placement()),
    "ring-lift": ("ring-slide", 0, 0, 0, placement()),
    "ring": ("ring-lift", 0, 0, 0, placement()),
}
PRISMATIC = {"case-slide": 0, "case-drop": 90, "zither-slide": 0, "zither-lift": 90, "ring-slide": 0, "ring-lift": 90}
ORDER = list(REST)


def frames(offsets=None, root=(0.0, 0.0)):
    offsets = offsets or {}
    out = {}
    for bone in ORDER:
        parent, x, y, z, rest = REST[bone]
        off = offsets.get(bone, {})
        r_off = placement(off.get("angleDeg", 0), off.get("abductionDeg", 0), off.get("twistDeg", 0))
        d = (0.0, 0.0)
        if bone in PRISMATIC:
            a = math.radians(PRISMATIC[bone])
            s = off.get("dx", 0) * math.cos(a) + off.get("dy", 0) * math.sin(a)
            d = (s * math.cos(a), s * math.sin(a))
            r_off = IDENTITY
        if parent is None:
            out[bone] = Frame([root[0] + x, root[1] + y, z], mat_mul(rest, r_off))
        else:
            out[bone] = compose(out[parent], x, y, z, rest, r_off, d)
    return out


F0 = frames()
MASS = {"table": (9.4, "authored-estimate"), "case": (2.0, "authored-estimate"), "lid": (0.9, "authored-estimate"), "zither": (3.0, "authored-estimate")}
COM = {"table": (0.40, -0.20), "case": (0.33, -0.040), "lid": (0.33, 0.18), "zither": (0.28, 0.022)}
MASS_MATERIAL = {"table": "beech-frame", "case": "covered-plywood", "lid": "covered-plywood", "zither": "maple-lacquered"}

CLOSED = {"lid": {"twistDeg": LID_CLOSED}}
CARRY = {"lid": {"twistDeg": LID_CLOSED}, "case-slide": {"dx": SIDE_X}, "case-drop": {"dy": round(HAND_Y - HANDLE_W - (TH + SHELL_H), 4)}, "case": {"twistDeg": -90}}
Z_PLAY_DX = round(-SIDE_X + 0.02, 4)
Z_PLAY_DY = round(TH - (SHELL_H - Z_AT[1] - SHELL_H) - (Z_AT[1] + SHELL_H) + FOOT - FOOT, 4)
Z_PLAY_DY = round(TH + FOOT - (SHELL_H + Z_AT[1]), 4)
RING_PLAY_DX = round(Z_PLAY_DX + Z_AT[0] + PLUCK_U - RING_AT[0], 4)
RING_PLAY_DY = round(TH + FOOT + STRV + RING_TIP - (SHELL_H + RING_AT[1]), 4)
STROKE = 8.0
PLAYED = {"lid": {"twistDeg": LID_CLOSED}, "case-slide": {"dx": SIDE_X}, "case-drop": {"dy": -TH}, "zither-slide": {"dx": Z_PLAY_DX}, "zither-lift": {"dy": Z_PLAY_DY},
          "ring-slide": {"dx": RING_PLAY_DX}, "ring-lift": {"dy": RING_PLAY_DY}, "ring": {"twistDeg": -STROKE}}

OUTLINE_50 = [(0.0, -0.118), (0.012, -0.13), (0.548, -0.13), (0.56, -0.118), (0.56, -0.05), (0.505, 0.118), (0.49, 0.13), (0.40, 0.13), (0.37, 0.134), (0.34, 0.15), (0.30, 0.165), (0.25, 0.17),
              (0.20, 0.165), (0.16, 0.15), (0.13, 0.134), (0.10, 0.13), (0.012, 0.13), (0.0, 0.118)]
OUTLINE_100 = [(0.0, -0.13), (0.56, -0.13), (0.56, -0.05), (0.495, 0.13), (0.38, 0.13), (0.33, 0.155), (0.25, 0.17), (0.17, 0.155), (0.12, 0.13), (0.0, 0.13)]
OUTLINE_200 = [(0.0, -0.13), (0.56, -0.13), (0.56, -0.04), (0.50, 0.13), (0.36, 0.13), (0.30, 0.17), (0.20, 0.17), (0.14, 0.13), (0.0, 0.13)]
OUTLINE_500 = [(0.0, -0.13), (0.56, -0.13), (0.50, 0.13), (0.35, 0.13), (0.30, 0.17), (0.20, 0.17), (0.15, 0.13), (0.0, 0.13)]


def ring_rects(kind, outer, hole, lo, hi, sid):
    (a0, b0), (a1, b1) = outer[0], outer[2]
    (c0, d0), (c1, d1) = hole[0], hole[2]
    key = ("v0", "v1") if kind == "pv" else ("w0", "w1")
    cells = [rect(a0, a1, b0, d0), rect(a0, a1, d1, b1), rect(a0, c0, d0, d1), rect(c1, a1, d0, d1)]
    return [(kind, {"profile": c, key[0]: lo, key[1]: hi}, f"{sid}-{n}") for c, n in zip(cells, ("near", "far", "start", "end"))]


def table_parts(s):
    parts = []
    hd = TD / 2
    if s == 500:
        parts.append(P("table-top", "table", "spruce-table", "pv", {"profile": rect(0, TL, -hd, hd), "v0": -0.075, "v1": 0.0}, "table-top", tone=0.7))
        for i, (u, w) in enumerate(((0.02, -0.23), (0.705, -0.23), (0.02, 0.155), (0.705, 0.155))):
            parts.append(P(f"leg-{i + 1}", "table", "beech-frame", "pv", {"profile": rect(u, u + 0.075, w, w + 0.075), "v0": -TH, "v1": -0.075}, "table-frame", tone=0.5))
        return parts
    flags = {"sheet": True} if s == 200 else None
    parts.append(P("table-top", "table", "spruce-table", "pv", {"profile": rect(0, TL, -hd, hd), "v0": -TOP_T, "v1": 0.0}, "table-top", tone=0.72, flags=flags))
    for i, (u, w) in enumerate(((0.03, -0.22), (0.73, -0.22), (0.03, 0.18), (0.73, 0.18))):
        parts.append(P(f"leg-{i + 1}", "table", "beech-frame", "pv", {"profile": rect(u, u + LEG, w, w + LEG), "v0": -TH, "v1": -TOP_T}, "table-frame", tone=0.5))
    a0, a1 = -TOP_T - APRON_H, -TOP_T
    if s == 50:
        parts.append(P("apron-front", "table", "beech-frame", "pv", {"profile": rect(0.07, 0.73, -0.21, -0.19), "v0": a0, "v1": a1}, "table-frame", tone=0.46))
        parts.append(P("apron-back", "table", "beech-frame", "pv", {"profile": rect(0.07, 0.73, 0.19, 0.21), "v0": a0, "v1": a1}, "table-frame", tone=0.46))
        parts.append(P("apron-left", "table", "beech-frame", "pv", {"profile": rect(0.04, 0.06, -0.18, 0.18), "v0": a0, "v1": a1}, "table-frame", tone=0.46))
        parts.append(P("apron-right", "table", "beech-frame", "pv", {"profile": rect(0.74, 0.76, -0.18, 0.18), "v0": a0, "v1": a1}, "table-frame", tone=0.46))
        parts.append(P("table-wear", "table", "spruce-bare-worn", "pv", {"profile": rect(0.10, 0.70, -0.245, -0.18), "v0": 0.0, "v1": 0.0006}, None, tone=0.85, **TX))
    else:
        outer, hole = rect(0.04, 0.76, -0.21, 0.21), rect(0.06, 0.74, -0.19, 0.19)
        parts.append(P("apron", "table", "beech-frame", "ring_zx", {"outer": outer, "holes": [hole], "v0": a0, "v1": a1}, "table-frame", tone=0.46, two_d=ring_rects("pv", outer, hole, a0, a1, "apron")))
    return parts


def case_parts(s):
    parts = []
    vb = -SHELL_H
    outer, hole = rect(0, CL, -WH, WH), rect(WALL, CL - WALL, -WH + WALL, WH - WALL)
    if s == 500:
        parts.append(P("shell", "case", "covered-plywood", "ring_zx", {"outer": outer, "holes": [rect(0.02, CL - 0.02, -WH + 0.02, WH - 0.02)], "v0": vb, "v1": vb + 0.075}, "case-cover", tone=0.18,
                       two_d=ring_rects("pv", outer, rect(0.02, CL - 0.02, -WH + 0.02, WH - 0.02), vb, vb + 0.075, "shell")))
        parts.append(P("lining-face", "case", "velvet-lining", "pv", {"profile": rect(0.60, 0.64, -0.16, 0.16), "v0": vb, "v1": vb + 0.001}, "case-lining", tone=0.36, **TX))
        parts.append(P("hardware-front", "case", "nickel-steel", "pv", {"profile": rect(0.14, 0.52, -WH - 0.001, -WH), "v0": -0.03, "v1": 0.0}, "case-hardware", tone=0.7, **TX))
        return parts
    parts.append(P("shell-walls", "case", "covered-plywood", "ring_zx", {"outer": outer, "holes": [hole], "v0": vb + WALL, "v1": 0.0}, "case-cover", tone=0.18, two_d=ring_rects("pv", outer, hole, vb + WALL, 0.0, "shell-wall")))
    parts.append(P("shell-bottom", "case", "covered-plywood", "pv", {"profile": outer, "v0": vb, "v1": vb + WALL}, "case-cover", tone=0.16, flags={"sheet": True}))
    parts.append(P("lining-bed", "case", "velvet-lining", "pv", {"profile": hole, "v0": vb + WALL, "v1": vb + WALL + BED}, "case-lining", tone=0.32, flags={"sheet": True}))
    if s == 50:
        parts.append(P("divider", "case", "velvet-lining", "pv", {"profile": rect(0.598, 0.610, -WH + WALL, WH - WALL), "v0": vb + WALL + BED, "v1": -0.010}, "case-lining", tone=0.36))
        handle = [(0.27, -WH), (0.285, -WH), (0.285, -WH - 0.020), (0.375, -WH - 0.020), (0.375, -WH), (0.39, -WH), (0.39, -WH - 0.032), (0.27, -WH - 0.032)]
        parts.append(P("handle", "case", "covered-plywood", "pv", {"profile": handle, "v0": -0.045, "v1": -0.025}, "case-cover", tone=0.2))
        for i, u in enumerate((0.14, 0.52)):
            parts.append(P(f"latch-{i + 1}", "case", "nickel-steel", "pv", {"profile": rect(u - 0.015, u + 0.015, -WH - 0.008, -WH), "v0": -0.028, "v1": 0.0}, "case-hardware", tone=0.7))
        for i, u in enumerate((0.12, 0.54)):
            parts.append(P(f"hinge-{i + 1}", "case", "nickel-steel", "pv", {"profile": rect(u - 0.02, u + 0.02, WH, WH + 0.008), "v0": -0.016, "v1": 0.0}, "case-hardware", tone=0.7))
        for i, (u0, u1, w0, w1) in enumerate(((-0.0006, 0.0, -WH + 0.004, -WH + 0.06), (CL, CL + 0.0006, -WH + 0.004, -WH + 0.06), (-0.0006, 0.0, WH - 0.06, WH - 0.004), (CL, CL + 0.0006, WH - 0.06, WH - 0.004))):
            parts.append(P(f"scuff-{i + 1}", "case", "leathercloth-scuffed", "pv", {"profile": rect(u0, u1, w0, w1), "v0": vb + 0.004, "v1": -0.02}, None, tone=0.55, **TX))
    elif s == 100:
        handle = [(0.265, -WH), (0.28, -WH), (0.28, -WH - 0.017), (0.38, -WH - 0.017), (0.38, -WH), (0.395, -WH), (0.395, -WH - 0.032), (0.265, -WH - 0.032)]
        parts.append(P("handle", "case", "covered-plywood", "pv", {"profile": handle, "v0": -0.045, "v1": -0.025}, "case-cover", tone=0.2))
        for i, u in enumerate((0.14, 0.52)):
            parts.append(P(f"latch-{i + 1}-tx", "case", "nickel-steel", "pv", {"profile": rect(u - 0.02, u + 0.02, -WH - 0.001, -WH), "v0": -0.035, "v1": 0.0}, "case-hardware", tone=0.7, **TX))
        for i, u in enumerate((0.12, 0.54)):
            parts.append(P(f"hinge-{i + 1}-tx", "case", "nickel-steel", "pv", {"profile": rect(u - 0.03, u + 0.03, WH, WH + 0.001), "v0": -0.016, "v1": 0.0}, "case-hardware", tone=0.7, **TX))
    else:
        parts.append(P("hardware-front", "case", "nickel-steel", "pv", {"profile": rect(0.125, 0.535, -WH - 0.001, -WH), "v0": -0.028, "v1": 0.0}, "case-hardware", tone=0.7, **TX))
    return parts


def lid_parts(s):
    parts = []
    outer, hole = rect(0, CL, 0, CW), rect(WALL, CL - WALL, WALL, CW - WALL)
    if s == 500:
        parts.append(P("lid-slab", "lid", "covered-plywood", "pw", {"profile": outer, "w0": -0.010, "w1": 0.065}, "case-cover", tone=0.2))
        return parts
    parts.append(P("lid-walls", "lid", "covered-plywood", "ring_xy", {"outer": outer, "holes": [hole], "w0": 0.0, "w1": LID_H - WALL}, "case-cover", tone=0.2, two_d=ring_rects("pw", outer, hole, 0.0, LID_H - WALL, "lid-wall")))
    parts.append(P("lid-top", "lid", "covered-plywood", "pw", {"profile": outer, "w0": LID_H - WALL, "w1": LID_H}, "case-cover", tone=0.16, flags={"sheet": True}))
    if s in (50, 100):
        parts.append(P("lid-lining", "lid", "velvet-lining", "pw", {"profile": hole, "w0": LID_H - WALL - BED, "w1": LID_H - WALL}, "case-lining", tone=0.34, flags={"sheet": True}))
    if s == 50:
        parts.append(P("price-label", "lid", "sticker-paper", "pw", {"profile": rect(0.50, 0.58, 0.24, 0.29), "w0": LID_H - WALL - BED - 0.0006, "w1": LID_H - WALL - BED}, None, tone=0.92, **TX))
        for i, u in enumerate((0.14, 0.52)):
            parts.append(P(f"catch-{i + 1}", "lid", "nickel-steel", "pw", {"profile": rect(u - 0.015, u + 0.015, CW, CW + 0.008), "w0": 0.0, "w1": 0.02}, "case-hardware", tone=0.7))
    return parts


def zither_parts(s):
    parts = []
    reg = {"top": "zither-top", "body": "zither-body", "worn": "worn-lacquer", "fb": "fretboard", "str": "strings", "hw": "zither-hardware"}
    if s == 50:
        parts.append(P("zither-body", "zither", "maple-lacquered", "pv", {"profile": OUTLINE_50, "v0": 0.0, "v1": BODY_H - PLATE}, reg["body"], tone=0.34))
        parts.append(P("zither-top", "zither", "spruce-top-aged", "pv", {"profile": OUTLINE_50, "v0": BODY_H - PLATE, "v1": BODY_H}, reg["top"], tone=0.66, flags={"sheet": True}))
        for i, (u, w) in enumerate(((0.045, -0.10), (0.045, 0.10), (0.515, -0.085))):
            parts.append(P(f"foot-{i + 1}", "zither", "nickel-steel", "pv", {"profile": polygon_circle(u, w, 0.008, 10), "v0": -FOOT, "v1": 0.0}, reg["hw"], tone=0.6))
        parts.append(P("fretboard", "zither", "rosewood-fretted", "pv", {"profile": rect(0.030, 0.445, -0.125, -0.075), "v0": TOPV, "v1": FBV}, reg["fb"], tone=0.14))
        parts.append(P("frets", "zither", "nickel-steel", "pv", {"profile": rect(0.054, 0.40, -0.125, -0.075), "v0": FBV, "v1": FBV + 0.0006}, None, tone=0.75, **TX))
        parts.append(P("fret-wear", "zither", "rosewood-fretted", "pv", {"profile": rect(0.06, 0.20, -0.122, -0.096), "v0": FBV + 0.0006, "v1": FBV + 0.0012}, None, tone=0.4, **TX))
        parts.append(P("tuner-plate", "zither", "nickel-steel", "pv", {"profile": rect(0.0, 0.028, -0.126, -0.074), "v0": TOPV, "v1": FBV}, reg["hw"], tone=0.68))
        for i, w in enumerate(MELODY_W):
            parts.append(P(f"tuner-button-{i + 1}", "zither", "nickel-steel", "pv", {"profile": rect(-0.016, 0.0, w - 0.0038, w + 0.0038), "v0": 0.028, "v1": 0.038}, reg["hw"], tone=0.8))
        parts.append(P("melody-bridge", "zither", "rosewood-fretted", "pv", {"profile": rect(0.455, 0.465, -0.125, -0.075), "v0": TOPV, "v1": STRV - 0.0004}, reg["fb"], tone=0.2))
        parts.append(P("hitch-bridge", "zither", "rosewood-fretted", "pv", {"profile": rect(HITCH_U, HITCH_U + 0.010, -0.068, 0.123), "v0": TOPV, "v1": STRV - 0.0004}, reg["fb"], tone=0.2))
        ob = [(PIN_U(-0.066) - 0.045, -0.066), (PIN_U(-0.066) - 0.035, -0.066), (PIN_U(0.121) - 0.035, 0.121), (PIN_U(0.121) - 0.045, 0.121)]
        parts.append(P("pin-bridge", "zither", "rosewood-fretted", "pv", {"profile": ob, "v0": TOPV, "v1": STRV - 0.0004}, reg["fb"], tone=0.2))
        pb = [(0.490, -0.128), (0.556, -0.128), (0.556, -0.052), (PIN_U(0.121) + 0.010, 0.121), (PIN_U(0.121) - 0.012, 0.121), (PIN_U(-0.066) - 0.012, -0.066), (0.490, -0.072)]
        parts.append(P("pin-block", "zither", "nickel-steel", "pv", {"profile": pb, "v0": TOPV, "v1": PIN_V}, reg["hw"], tone=0.62))
        parts += string_capsules()
        parts.append(P("sound-hole", "zither", "spruce-top-aged", "pv", {"profile": polygon_circle(0.27, 0.035, 0.035, 16), "v0": TOPV, "v1": TOPV + 0.0006}, None, tone=0.08, **TX))
        parts.append(P("worn-top", "zither", "spruce-bare-worn", "pv", {"profile": [(0.40, -0.070), (0.47, -0.070), (0.455, -0.010), (0.39, -0.020)], "v0": TOPV, "v1": TOPV + 0.0008}, reg["worn"], tone=0.85, **TX))
        parts.append(P("worn-edge", "zither", "spruce-bare-worn", "pv", {"profile": rect(0.30, 0.54, -0.1306, -0.13), "v0": 0.012, "v1": TOPV}, reg["worn"], tone=0.8, **TX))
    elif s == 100:
        parts.append(P("zither-body", "zither", "maple-lacquered", "pv", {"profile": OUTLINE_100, "v0": -FOOT, "v1": BODY_H - PLATE}, reg["body"], tone=0.34))
        parts.append(P("zither-top", "zither", "spruce-top-aged", "pv", {"profile": OUTLINE_100, "v0": BODY_H - PLATE, "v1": BODY_H}, reg["top"], tone=0.66, flags={"sheet": True}))
        parts.append(P("fretboard-face", "zither", "rosewood-fretted", "pv", {"profile": rect(0.0, 0.465, -0.125, -0.075), "v0": TOPV, "v1": TOPV + 0.001}, reg["fb"], tone=0.14, **TX))
        parts.append(P("tuner-head", "zither", "nickel-steel", "pv", {"profile": rect(-0.016, 0.0, -0.124, -0.076), "v0": 0.026, "v1": 0.041}, reg["hw"], tone=0.75))
        pb = [(0.485, -0.13), (0.56, -0.13), (0.56, -0.05), (0.495, 0.13), (0.465, 0.13), (0.523, -0.066), (0.485, -0.072)]
        parts.append(P("pin-block", "zither", "nickel-steel", "pv", {"profile": pb, "v0": TOPV, "v1": PIN_V}, reg["hw"], tone=0.62))
        band_ = [(0.037, -0.122), (0.485, -0.122), (0.485, -0.072), (0.523, -0.066), (0.466, 0.121), (0.037, 0.121)]
        parts.append(P("strings", "zither", "string-steel", "pv", {"profile": band_, "v0": TOPV + 0.009, "v1": TOPV + 0.0098}, reg["str"], role="detail", tone=0.8, flags={"sheet": True}))
        parts.append(P("hitch-rail", "zither", "rosewood-fretted", "pv", {"profile": rect(0.037, 0.052, -0.125, 0.123), "v0": TOPV, "v1": TOPV + 0.009}, reg["fb"], tone=0.2, flags={"slender": True}))
        parts.append(P("sound-hole", "zither", "spruce-top-aged", "pv", {"profile": polygon_circle(0.27, 0.035, 0.035, 10), "v0": TOPV, "v1": TOPV + 0.0006}, None, tone=0.08, **TX))
        parts.append(P("worn-top", "zither", "spruce-bare-worn", "pv", {"profile": rect(0.39, 0.47, -0.07, -0.01), "v0": TOPV, "v1": TOPV + 0.0008}, reg["worn"], tone=0.85, **TX))
        parts.append(P("worn-edge", "zither", "spruce-bare-worn", "pv", {"profile": rect(0.28, 0.56, -0.1306, -0.13), "v0": 0.010, "v1": TOPV}, reg["worn"], tone=0.8, **TX))
    elif s == 200:
        parts.append(P("zither-body", "zither", "maple-lacquered", "pv", {"profile": OUTLINE_200, "v0": -FOOT, "v1": BODY_H - PLATE}, reg["body"], tone=0.34))
        parts.append(P("zither-top", "zither", "spruce-top-aged", "pv", {"profile": OUTLINE_200, "v0": BODY_H - PLATE, "v1": BODY_H}, reg["top"], tone=0.66, flags={"sheet": True}))
        parts.append(P("fretboard-face", "zither", "rosewood-fretted", "pv", {"profile": rect(0.0, 0.47, -0.13, -0.07), "v0": TOPV + 0.001, "v1": TOPV + 0.002}, reg["fb"], tone=0.14, **TX))
        parts.append(P("strings", "zither", "string-steel", "pv", {"profile": [(0.03, -0.065), (0.53, -0.065), (0.47, 0.12), (0.03, 0.12)], "v0": TOPV, "v1": TOPV + 0.001}, reg["str"], role="detail", tone=0.8, flags={"sheet": True}))
        parts.append(P("pins-face", "zither", "nickel-steel", "pv", {"profile": [(0.50, -0.13), (0.56, -0.13), (0.56, -0.04), (0.50, 0.13), (0.47, 0.12), (0.53, -0.065), (0.50, -0.07)], "v0": TOPV + 0.001, "v1": TOPV + 0.002}, reg["hw"], tone=0.62, **TX))
        parts.append(P("worn-top", "zither", "spruce-bare-worn", "pv", {"profile": rect(0.38, 0.48, -0.065, 0.0), "v0": TOPV + 0.001, "v1": TOPV + 0.002}, reg["worn"], tone=0.85, **TX))
    else:
        parts.append(P("zither-body", "zither", "maple-lacquered", "pv", {"profile": OUTLINE_500, "v0": -0.025, "v1": 0.050}, reg["body"], tone=0.4))
        parts.append(P("top-face", "zither", "spruce-top-aged", "pv", {"profile": [(0.0, -0.06), (0.52, -0.06), (0.48, 0.13), (0.35, 0.13), (0.30, 0.17), (0.20, 0.17), (0.15, 0.13), (0.0, 0.13)], "v0": 0.050, "v1": 0.051}, reg["top"], tone=0.66, **TX))
        parts.append(P("fretboard-face", "zither", "rosewood-fretted", "pv", {"profile": rect(0.0, 0.48, -0.13, -0.06), "v0": 0.050, "v1": 0.051}, reg["fb"], tone=0.14, **TX))
        parts.append(P("strings-face", "zither", "string-steel", "pv", {"profile": [(0.05, -0.05), (0.50, -0.05), (0.46, 0.12), (0.05, 0.12)], "v0": 0.051, "v1": 0.052}, reg["str"], tone=0.8, **TX))
        parts.append(P("pins-face", "zither", "nickel-steel", "pv", {"profile": [(0.48, -0.13), (0.56, -0.13), (0.50, 0.13), (0.48, 0.13), (0.52, -0.06), (0.48, -0.06)], "v0": 0.050, "v1": 0.051}, reg["hw"], tone=0.62, **TX))
        parts.append(P("worn-top", "zither", "spruce-bare-worn", "pv", {"profile": rect(0.36, 0.48, -0.05, 0.03), "v0": 0.052, "v1": 0.053}, reg["worn"], tone=0.85, **TX))
    return parts


def ring_outer(n=12):
    out = []
    for k in range(n):
        a = 2 * math.pi * k / n
        v, w = -RING_PIVOT + 0.012 * math.cos(a), 0.012 * math.sin(a)
        out.append((-RING_TIP, 0.0) if k == n // 2 else (v, w))
    return out


def ring_parts(s):
    if s == 50:
        outer, hole = ring_outer(), polygon_circle(-RING_PIVOT, 0.0, 0.0095, 12)
        return [P("ring-plectrum", "ring", "nickel-steel", "ring_yz", {"outer": outer, "holes": [hole], "u0": -0.004, "u1": 0.004}, "zither-hardware", role="detail", tone=0.78,
                  two_d=[("pu", {"profile": outer, "u0": -0.004, "u1": 0.004}, "ring-plectrum")])]
    if s == 100:
        return [P("ring-plectrum", "ring", "nickel-steel", "pu", {"profile": [(-RING_TIP, 0.0), (-RING_PIVOT, -0.012), (-RING_PIVOT + 0.012, 0.0), (-RING_PIVOT, 0.012)], "u0": -0.0005, "u1": 0.0005}, None, tone=0.78, **TX)]
    return []


def all_parts(s):
    return table_parts(s) + case_parts(s) + lid_parts(s) + zither_parts(s) + ring_parts(s)


def structure_list(s, parts):
    ids = {p.id for p in parts}
    out = []
    member = lambda of, bone, part="member": out.append({"id": f"st-{of}", "of": of, "member": bone, "part": part}) if of in ids else None
    for of in ("table-top", "leg-1", "leg-2", "leg-3", "leg-4", "apron-front", "apron-back", "apron-left", "apron-right", "apron"):
        member(of, "table")
    for of in ("shell-walls", "shell-bottom", "shell"):
        member(of, "case")
    for of in ("lid-walls", "lid-top", "lid-slab"):
        member(of, "lid")
    member("zither-body", "zither")
    member("zither-top", "zither")
    member("lining-bed", "zither", "joint")
    for of in ("foot-1", "foot-2", "foot-3"):
        member(of, "zither", "joint")
    for of in ("hinge-1", "hinge-2"):
        member(of, "lid", "joint")
    r = {50: 0.008, 100: 0.008, 200: 0.015, 500: 0.0375}[s]
    if s != 50:
        out.append({"id": "st-hinge-line", "kind": "box", "bone": "lid", "material": "nickel-steel", "role": "detail", "tone": 0.6, "size": [0.42 + 2 * r, 2 * r, 2 * r], "transform": {"translation": [0.33, 0.0, 0.0]}, "member": "lid", "part": "joint"})
    for bone in MASS:
        cx, cy = COM[bone]
        cy = -min(r, TOP_T / 2) if bone == "table" else cy
        out.append({"id": f"mass-{bone}", "kind": "ellipsoid", "bone": bone, "material": MASS_MATERIAL[bone], "role": "detail", "tone": 0.5, "radii": [r, r, r], "transform": {"translation": [cx, cy, 0.0]}, "member": bone, "part": "mass"})
    return out


def string_capsules():
    out = [P(f"melody-string-{i + 1}", "zither", "string-steel", "capsule", {"p0": [0.012, STRV, w], "p1": [0.490, STRV, w], "r": 0.0003}, "strings", role="detail", tone=0.8, flags={"slender": True}, two_d=None if i % 2 == 0 else []) for i, w in enumerate(MELODY_W)]
    return out + [P(f"free-string-{i + 1}", "zither", "string-steel", "capsule", {"p0": [HITCH_U - 0.008, STRV, w], "p1": [round(PIN_U(w) - 0.012, 5), STRV, w], "r": 0.0004}, "strings", role="detail", tone=0.8, flags={"slender": True}, two_d=None if i % 4 == 0 else [])
                  for i, w in enumerate(FREE_W)]


def thermal_list(s, parts):
    own = []
    skip = set()
    if s == 100:
        own += [P("th-" + c.id, c.bone, c.material, c.kind, c.geo, c.region, role=c.role, tone=c.tone, flags=c.flags) for c in string_capsules()]
        skip.add("strings")
    return [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in parts if p.region and p.id not in skip] + [{**o.solid(), "region": o.region} for o in own]


def shapes_of(parts):
    out = []
    z = 1.0
    for p in parts:
        oz = F0[p.bone].o[2]
        for sh in p.shapes(oz):
            sh["z"] = round(z, 2)
            z += 0.05
            out.append(sh)
    return out


def bbox(parts):
    lo, hi = [9.0] * 3, [-9.0] * 3
    for p in parts:
        if p.flags.get("texture"):
            continue
        f = F0[p.bone]
        g = p.geo
        cloud = []
        if p.kind == "pv":
            cloud = [[u, v, w] for u, w in g["profile"] for v in (g["v0"], g["v1"])]
        elif p.kind == "pw":
            cloud = [[u, v, w] for u, v in g["profile"] for w in (g["w0"], g["w1"])]
        elif p.kind == "ring_zx":
            cloud = [[u, v, w] for u, w in g["outer"] for v in (g["v0"], g["v1"])]
        elif p.kind == "ring_xy":
            cloud = [[u, v, w] for u, v in g["outer"] for w in (g["w0"], g["w1"])]
        elif p.kind == "ring_yz":
            cloud = [[u, v, w] for v, w in g["outer"] for u in (g["u0"], g["u1"])]
        elif p.kind == "capsule":
            cloud = [add(q, [a, b, c]) for q in (g["p0"], g["p1"]) for a in (-g["r"], g["r"]) for b in (-g["r"], g["r"]) for c in (-g["r"], g["r"])]
        for q in cloud:
            wq = f.world(q)
            for i in range(3):
                lo[i], hi[i] = min(lo[i], wq[i]), max(hi[i], wq[i])
    return lo, hi


REFERENCES = [
    {"id": "hornbostel-sachs-1914", "citation": "von Hornbostel, E. M., Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46, 553-590 (class 314.122-5-6: true board zither with resonator box, plucked with the fingers and a plectrum)."},
    {"id": "brandlmeier-1963", "citation": "Brandlmeier, J. (1963). Handbuch der Zither, Band 1: Die Geschichte des Instruments und der Kunst des Zitherspiels. Suddeutscher Verlag, Muenchen (general reference; figures recalled, not checked against the book; concert zither of the Salzburg form: body about 53 to 57 cm long, 27 to 30 cm wide, ribs about 35 mm, fretboard scale 43 cm with 29 frets, 5 fretboard strings and 27 to 37 free strings; standard and Viennese tuning)."},
    {"id": "sachs-1913", "citation": "Sachs, C. (1913). Real-Lexikon der Musikinstrumente. Julius Bard, Berlin (entries Zither, Schlagzither, Zitherring: construction, stringing and the thumb ring plectrum)."},
    {"id": "wegst-2006", "citation": "Wegst, U. G. K. (2006). Wood for sound. American Journal of Botany 93(10), 1439-1448 (density and stiffness of spruce, maple and rosewood for instruments)."},
    {"id": "zither-listing-2026", "citation": "Thomann GmbH (2026). Horst Wuensche concert zither, 32 strings: listed scale length 415 mm; the modelled 430 mm is a little longer. https://www.thomann.de/horst_wuensche_konzertzither_32_strings.htm"},
    {"id": "zither-string-tension", "citation": "Authored estimate of the string tension of a concert zither at the 43 cm scale, recalled as typical and not taken from a published table: fretboard strings of steel and wound steel 60 to 95 N, free strings of wound nylon and steel 55 to 100 N; with a mean of 80 N a 34-string set pulls about 2.7 kN."},
    {"id": "zither-catalogue", "citation": "Authored estimate of the typical size and mass of second-hand concert zithers, form cases and zither tables, recalled and not taken from a particular listing: zither 2.6 to 3.4 kg; rectangular plywood case about 66 x 36 x 11 cm, 2.5 to 3.2 kg; zither table with a spruce resonance top about 80 x 50 cm, 66 to 70 cm high, 8 to 11 kg."},
    {"id": "din-33402-2", "citation": "DIN 33402-2:2020 Ergonomics - Human body dimensions - Part 2: Values (knuckle height of the standing adult about 0.75 m for the carried case; elbow height seated about 0.23 m above a 0.45 m seat for the 0.68 m table)."},
    {"id": "iso-10456-2007", "citation": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values and procedures for determining declared and design thermal values (timber, plywood, polymer foams)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivities and thermal properties of wood, steel, polymers and textiles)."},
]


def material(mid, en, de, eps, alpha, rho, k, cp, source, ref, e=None, strength=None):
    m = {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        m["elasticModulusPa"] = e
    if strength:
        m["strengthPa"] = strength
    m.update({"source": source, "reference": ref})
    return m


MATERIALS = [
    material("spruce-top-aged", "Spruce soundboard under yellowed, crazed nitro lacquer", "Fichtendecke unter vergilbtem, rissigem Nitrolack", 0.9, 0.6, 420, 0.11, 1700, "authored-estimate", "wegst-2006", 10e9, 40e6),
    material("maple-lacquered", "Maple ribs and back under dark polished lacquer, dulled by handling", "Ahornzargen und -boden unter dunkel poliertem, vom Greifen matt gewordenem Lack", 0.9, 0.75, 640, 0.16, 1600, "literature", "wegst-2006", 10.5e9, 60e6),
    material("spruce-bare-worn", "Softwood worn bare of its lacquer by wrist, sleeve and instrument feet", "Von Handgelenk, Ärmel und Instrumentenfüßen blank gescheuertes Nadelholz", 0.92, 0.45, 430, 0.11, 1700, "authored-estimate", "incropera-2018", 10e9, 40e6),
    material("rosewood-fretted", "Rosewood fretboard and bridges with nickel-silver frets, grooved under the first strings", "Griffbrett und Stege aus Palisander mit Neusilberbünden, unter den ersten Saiten eingespielt", 0.9, 0.85, 850, 0.17, 1600, "literature", "wegst-2006", 13e9, 90e6),
    material("string-steel", "Steel and wound strings, tarnished", "Stahl- und umsponnene Saiten, angelaufen", 0.3, 0.5, 7850, 50, 470, "authored-estimate", "incropera-2018", 200e9, 2000e6),
    material("nickel-steel", "Nickel-plated steel: tuning pins, machine heads, feet, ring plectrum and case hardware, tarnished", "Vernickelter Stahl: Stimmwirbel, Mechanik, Füße, Zitherring und Kofferbeschläge, angelaufen", 0.25, 0.5, 7850, 45, 470, "authored-estimate", "incropera-2018", 200e9, 400e6),
    material("covered-plywood", "Poplar plywood 5 mm under black leathercloth", "Pappelsperrholz 5 mm unter schwarzem Kunstleder", 0.92, 0.9, 520, 0.13, 1600, "literature", "iso-10456-2007", 6e9, 25e6),
    material("leathercloth-scuffed", "Leathercloth scuffed through to the plywood at the corners", "An den Ecken bis aufs Sperrholz durchgescheuertes Kunstleder", 0.9, 0.7, 520, 0.13, 1600, "authored-estimate", "iso-10456-2007"),
    material("velvet-lining", "Cotton plush over felt, pressed flat under the feet", "Baumwollplüsch über Filz, unter den Füßen plattgedrückt", 0.95, 0.8, 120, 0.045, 1400, "literature", "iso-10456-2007"),
    material("spruce-table", "Spruce resonance table top, oiled, with spike marks", "Resonanztischplatte aus Fichte, geölt, mit Spuren der Fußspitzen", 0.9, 0.55, 450, 0.12, 1600, "literature", "iso-10456-2007", 10e9, 40e6),
    material("beech-frame", "Beech legs and aprons, stained, rubbed at the edges", "Beine und Zargen aus Buche, gebeizt, an den Kanten abgerieben", 0.9, 0.7, 700, 0.16, 1600, "literature", "iso-10456-2007", 13e9, 60e6),
    material("sticker-paper", "Paper label, yellowed", "Papieretikett, vergilbt", 0.9, 0.4, 800, 0.1, 1300, "authored-estimate", "iso-10456-2007"),
]

REGIONS = [
    ("zither-top", "Spruce soundboard with aged lacquer", "Fichtendecke mit gealtertem Lack", "spruce-top-aged", 0.3, "horizontal-plate-up", 2860, 0.13, "wegst-2006"),
    ("zither-body", "Maple ribs and back", "Zargen und Boden aus Ahorn", "maple-lacquered", 0.3, "horizontal-plate-down", 4100, 0.2, "wegst-2006"),
    ("worn-lacquer", "Lacquer worn through under the right wrist and along the front edge", "Unter dem rechten Handgelenk und an der Vorderkante durchgescheuerter Lack", "spruce-bare-worn", 0.07, "horizontal-plate-up", 2860, 0.01, "incropera-2018"),
    ("fretboard", "Fretboard and bridges", "Griffbrett und Stege", "rosewood-fretted", 0.05, "horizontal-plate-up", 10880, 0.04, "wegst-2006"),
    ("strings", "Thirty-four strings", "Vierunddreißig Saiten", "string-steel", 0.0008, "cylinder", 740, 0.03, "incropera-2018"),
    ("zither-hardware", "Tuning pins, machine heads, feet and ring plectrum", "Stimmwirbel, Mechanik, Füße und Zitherring", "nickel-steel", 0.02, "vertical-plate", 18400, 0.02, "incropera-2018"),
    ("case-cover", "Leathercloth-covered plywood shell, lid and handle", "Kunstlederbezogene Sperrholzschale, Deckel und Griff", "covered-plywood", 0.36, "horizontal-plate-up", 4160, 1.0, "iso-10456-2007"),
    ("case-lining", "Plush lining of bed, divider and lid", "Plüschfutter von Bett, Trennsteg und Deckel", "velvet-lining", 0.3, "horizontal-plate-up", 1340, 0.5, "iso-10456-2007"),
    ("case-hardware", "Latches, catches and hinges", "Verschlüsse, Schließbleche und Scharniere", "nickel-steel", 0.03, "vertical-plate", 3690, 0.01, "incropera-2018"),
    ("table-top", "Spruce resonance top", "Resonanzplatte aus Fichte", "spruce-table", 0.5, "horizontal-plate-up", 15840, 0.8, "iso-10456-2007"),
    ("table-frame", "Beech legs and aprons", "Beine und Zargen aus Buche", "beech-frame", 0.66, "vertical-plate", 22400, 0.8, "iso-10456-2007"),
]
PASSIVE = {"zither-top", "case-cover", "table-top"}
ALL_REGIONS = [r[0] for r in REGIONS]


def regions():
    out = []
    for rid, en, de, mat, length, geom, cap, area, ref in REGIONS:
        r = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": mat, "areaM2": round(AREA_BETWEEN_SCALES.get(rid) if rid in AREA_BETWEEN_SCALES and AREAS else AREAS.get(rid, area), 4), "characteristicLengthM": length, "geometry": geom, "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": cap}
        if rid in PASSIVE:
            r["ratedPowerW"] = 0
            r["ratedPowerBasis"] = "passive"
        r["source"] = "authored-estimate"
        r["reference"] = ref
        out.append(r)
    return out


def bone(bid, parent, en, de, x, y, z, length, joint, twist=0.0, mass=None, section=None):
    b = {"id": bid, "parent": parent, "title": T(en, de), "x": r6(x), "y": r6(y)}
    if z:
        b["z"] = r6(z)
    b["angleDeg"] = 0.0
    if twist:
        b["twistDeg"] = twist
    b["lengthM"] = length
    b["joint"] = joint
    if mass:
        b["mass"] = mass
    if section:
        b["section"] = section
    return b


def seg(bid, ref):
    kg, src = MASS[bid]
    return {"kg": kg, "comX": COM[bid][0], "comY": COM[bid][1], "distribution": "point", "source": src, "reference": ref}


def lim(values, margin=0.02):
    return round(min(values + [0.0]) - margin, 3), round(max(values + [0.0]) + margin, 3)


def prismatic(axis, values):
    lo, hi = lim(values)
    return {"type": "prismatic", "axisDeg": axis, "minM": lo, "maxM": hi}


def rig():
    return {"kind": "mechanical", "root": "floor", "bones": [
        bone("floor", None, "Shop floor (massless reference)", "Ladenboden (masselose Bezugslinie)", 0, 0, 0, 0, {"type": "fixed"}),
        bone("table", "floor", "Zither table: spruce resonance top on four beech legs with aprons", "Zithertisch: Resonanzplatte aus Fichte auf vier Buchenbeinen mit Zargen", -TL / 2, TH, 0, TL, {"type": "fixed"}, mass=seg("table", "zither-catalogue"),
             section={"areaM2": 4 * LEG * LEG, "secondMomentM4": 4 * LEG ** 4 / 12, "extremeFibreM": LEG / 2, "material": "beech-frame", "title": T("Four legs 40 x 40 mm", "Vier Beine 40 x 40 mm")}),
        bone("case-slide", "table", "Case carrier along the table and past its end (massless)", "Kofferträger längs des Tisches und über sein Ende hinaus (masselos)", *CASE_AT, 0, prismatic(0, [SIDE_X])),
        bone("case-drop", "case-slide", "Case carrier in height, from the table top to the floor or the hand (massless)", "Kofferträger in der Höhe, von der Tischplatte zum Boden oder in die Hand (masselos)", 0, 0, 0, 0, prismatic(90, [-TH, 0.2])),
        bone("case", "case-drop", "Lower shell of the case with bed, divider, handle and latches, rolled upright about its rim line when carried by the handle", "Unterschale des Koffers mit Bett, Trennsteg, Griff und Verschlüssen, am Griff getragen um die Randlinie hochkant gerollt",
             0, 0, 0, CL, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -100, "twistMaxDeg": 0}, mass=seg("case", "zither-catalogue")),
        bone("lid", "case", "Lid on its rear hinge line, resting 8 degrees past vertical on its stay", "Deckel an seiner hinteren Scharnierlinie, 8 Grad über die Senkrechte an seinem Halteband ruhend", 0, 0, WH, CL,
             {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": 0, "twistMaxDeg": LID_CLOSED}, twist=LID_LEAN, mass=seg("lid", "zither-catalogue")),
        bone("zither-slide", "case", "Zither carrier along the case (massless)", "Zitherträger längs des Koffers (masselos)", *Z_AT, 0, prismatic(0, [Z_PLAY_DX])),
        bone("zither-lift", "zither-slide", "Zither carrier in height, out of the bed onto the table (massless)", "Zitherträger in der Höhe, aus dem Bett auf den Tisch (masselos)", 0, 0, 0, 0, prismatic(90, [Z_PLAY_DY])),
        bone("zither", "zither-lift", "Concert zither from the machine heads to the tuning pins", "Konzertzither von der Mechanik bis zu den Stimmwirbeln", 0, 0, 0, ZL, {"type": "fixed"}, mass=seg("zither", "brandlmeier-1963"),
             section={"areaM2": 2.29e-3, "secondMomentM4": 7.9e-7, "extremeFibreM": 0.0215, "material": "maple-lacquered", "title": T("Box of 4 mm plates 260 mm wide and 35 mm ribs", "Kasten aus 4-mm-Platten von 260 mm Breite und 35-mm-Zargen")}),
        bone("ring-slide", "case", "Ring carrier along the case, from the accessory compartment to the fretboard (massless)", "Ringträger längs des Koffers, vom Zubehörfach zum Griffbrett (masselos)", *RING_AT, 0, prismatic(0, [RING_PLAY_DX])),
        bone("ring-lift", "ring-slide", "Ring carrier in height (massless)", "Ringträger in der Höhe (masselos)", 0, 0, 0, 0, prismatic(90, [RING_PLAY_DY])),
        bone("ring", "ring-lift", "Ring plectrum hanging 40 mm below the thumb joint it swings about (its 4 g are counted with the zither)", "Zitherring, 40 mm unter dem Daumengelenk hängend, um das er schwingt (seine 4 g zählen zur Zither)", 0, 0, 0, 0,
             {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -12, "twistMaxDeg": 12}),
    ]}


def anchors():
    return [
        {"id": "table-feet", "bone": "table", "x": TL / 2, "y": -TH, "kind": "contact", "title": T("Four table legs on the floor", "Vier Tischbeine auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.74, "footprintWidthM": 0.44, "frictionCoefficient": 0.5},
        {"id": "case-floor", "bone": "case", "x": CL / 2, "y": -SHELL_H, "kind": "contact", "title": T("Bottom of the case on the floor", "Kofferboden auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.64, "footprintWidthM": 0.34, "frictionCoefficient": 0.5},
        {"id": "handle", "bone": "case", "x": CL / 2, "y": -0.035, "z": -HANDLE_W, "kind": "support", "title": T("Hand in the case handle", "Hand im Koffergriff"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.025},
        {"id": "left-hand", "bone": "zither", "x": 0.15, "y": FBV, "z": -0.10, "kind": "load", "title": T("Left hand fretting on the fretboard", "Linke Hand greift auf dem Griffbrett")},
        {"id": "right-thumb", "bone": "zither", "x": PLUCK_U, "y": STRV, "z": -0.10, "kind": "load", "title": T("Right thumb with the ring plectrum on the fretboard strings", "Rechter Daumen mit dem Zitherring auf den Griffbrettsaiten")},
        {"id": "right-fingers", "bone": "zither", "x": 0.42, "y": STRV, "z": 0.02, "kind": "load", "title": T("Right fingers on the accompaniment and bass strings", "Rechte Finger auf den Begleit- und Basssaiten")},
    ]


def string_loads():
    def load(lid, en, de, x, fx):
        return {"id": lid, "kind": "imposed", "title": T(en, de), "bone": "zither", "x": x, "y": STRV, "fxN": fx, "fyN": 0, "source": "authored-estimate", "reference": "zither-string-tension"}
    return [load("strings-at-hitch", "Pull of the 34 strings on the hitch pins and machine heads, 2.72 kN", "Zug der 34 Saiten an Anhängestiften und Mechanik, 2,72 kN", HITCH_U, STRING_T),
            load("strings-at-pins", "Pull of the 34 strings on the tuning pins, 2.72 kN", "Zug der 34 Saiten an den Stimmwirbeln, 2,72 kN", 0.50, -STRING_T)]


def played_loads():
    occ = lambda lid, en, de, anchor, fy, fz=0: {"id": lid, "kind": "occupant", "title": T(en, de), "anchor": anchor, "fxN": 0, "fyN": fy, "fzN": fz, "source": "authored-estimate", "reference": "brandlmeier-1963"}
    return string_loads() + [
        occ("left-hand-press", "Left hand pressing two strings onto the frets, 8 N", "Linke Hand drückt zwei Saiten auf die Bünde, 8 N", "left-hand", -8),
        occ("thumb-pluck", "Ring plectrum striking a fretboard string away from the player, 2 N", "Zitherring schlägt eine Griffbrettsaite vom Spieler weg an, 2 N", "right-thumb", -1.2, 1.6),
        occ("fingers-pluck", "Fingers plucking the free strings towards the player, 3 N", "Finger zupfen die Freisaiten zum Spieler hin, 3 N", "right-fingers", -1.5, -2.6),
    ]


def binding(kind):
    rb = {r: {"exposedFraction": 1, "sunlitFraction": 0} for r in ALL_REGIONS}
    inside = ["zither-top", "zither-body", "worn-lacquer", "fretboard", "strings", "zither-hardware", "case-lining"]
    rb["table-frame"] = {"exposedFraction": 0.99, "sunlitFraction": 0, "contact": {"fraction": 0.01, "tempC": 19}}
    if kind == "stored":
        rb["zither-body"] = {"exposedFraction": 0.55, "sunlitFraction": 0}
        rb["case-lining"] = {"exposedFraction": 0.6, "sunlitFraction": 0}
        rb["case-cover"] = {"exposedFraction": 0.8, "sunlitFraction": 0, "contact": {"fraction": 0.2, "tempC": 20}}
        rb["table-top"] = {"exposedFraction": 0.7, "sunlitFraction": 0, "contact": {"fraction": 0.3, "tempC": 20}}
    if kind in ("closed", "carried", "played"):
        for r in inside if kind != "played" else ["case-lining"]:
            rb[r] = {"exposedFraction": 0.2, "sunlitFraction": 0}
    if kind == "closed":
        rb["case-cover"] = {"exposedFraction": 0.8, "sunlitFraction": 0, "contact": {"fraction": 0.2, "tempC": 20}}
        rb["table-top"] = {"exposedFraction": 0.7, "sunlitFraction": 0, "contact": {"fraction": 0.3, "tempC": 20}}
    if kind == "carried":
        rb["case-cover"] = {"exposedFraction": 0.98, "sunlitFraction": 0, "contact": {"fraction": 0.02, "tempC": 32}}
    if kind == "played":
        rb["case-cover"] = {"exposedFraction": 0.8, "sunlitFraction": 0, "contact": {"fraction": 0.2, "tempC": 19}}
        rb["worn-lacquer"] = {"exposedFraction": 0.4, "sunlitFraction": 0, "contact": {"fraction": 0.6, "tempC": 33}}
        rb["fretboard"] = {"exposedFraction": 0.85, "sunlitFraction": 0, "contact": {"fraction": 0.15, "tempC": 33}}
        rb["strings"] = {"exposedFraction": 0.95, "sunlitFraction": 0, "contact": {"fraction": 0.05, "tempC": 33}}
        rb["zither-hardware"] = {"exposedFraction": 0.95, "sunlitFraction": 0, "contact": {"fraction": 0.05, "tempC": 33}}
        rb["zither-body"] = {"exposedFraction": 0.6, "sunlitFraction": 0}
        rb["table-top"] = {"exposedFraction": 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.1, "tempC": 32}}
    return {"regions": rb, "emitters": {}}


def poses():
    return [
        {"id": "stored", "title": T("Shown open on the zither table", "Offen auf dem Zithertisch gezeigt"),
         "description": T("The case lies open on the zither table, its handle flush with the front edge: the zither stands on its three feet in the plush bed, the ring plectrum in the accessory compartment at the pin end, the lid rests 8 degrees past vertical on its stay.",
                          "Der Koffer liegt offen auf dem Zithertisch, der Griff bündig mit dessen Vorderkante: die Zither steht auf ihren drei Füßen im Plüschbett, der Zitherring im Zubehörfach am Wirbelende, der Deckel ruht 8 Grad über der Senkrechten an seinem Halteband."),
         "bones": {}, "ground": "authored", "contacts": ["table-feet"], "thermal": binding("stored"), "loads": string_loads()},
        {"id": "case-closed", "title": T("Case closed on the table", "Koffer geschlossen auf dem Tisch"),
         "description": T("The lid is closed and latched over the zither; the case still lies on the table.", "Der Deckel ist über der Zither geschlossen und verriegelt; der Koffer liegt noch auf dem Tisch."),
         "bones": CLOSED, "ground": "authored", "contacts": ["table-feet"], "thermal": binding("closed"), "loads": string_loads()},
        {"id": "carried", "title": T("Carried by the case handle", "Am Koffergriff getragen"),
         "description": T("The closed case hangs upright from the hand at knuckle height 0.75 m beside the table, handle up, its lower edge 0.36 m above the floor; the table stays behind.",
                          "Der geschlossene Koffer hängt hochkant an der Hand in Knöchelhöhe 0,75 m neben dem Tisch, Griff oben, seine Unterkante 0,36 m über dem Boden; der Tisch bleibt stehen."),
         "bones": CARRY, "ground": "authored", "contacts": ["table-feet", "handle"], "thermal": binding("carried"), "loads": string_loads()},
        {"id": "played", "title": T("Played seated at the table", "Im Sitzen am Tisch gespielt"),
         "description": T("The zither stands on its three feet on the resonance top, its front edge 42 mm behind the table edge and the fretboard towards the seated player; the ring plectrum on the right thumb hovers over the fretboard strings 60 mm before the bridge; the closed case lies on the floor beside the table.",
                          "Die Zither steht auf ihren drei Füßen auf der Resonanzplatte, ihre Vorderkante 42 mm hinter der Tischkante und das Griffbrett zum sitzenden Spieler; der Zitherring am rechten Daumen schwebt 60 mm vor dem Steg über den Griffbrettsaiten; der geschlossene Koffer liegt neben dem Tisch am Boden."),
         "bones": PLAYED, "ground": "authored", "contacts": ["table-feet", "case-floor"], "thermal": binding("played"), "loads": played_loads()},
    ]


def clips():
    lift = {"case-drop": {"dy": 0.18}, "case-slide": {"dx": 0.25}, "case": {"twistDeg": -30}}
    return [
        {"id": "carry", "title": T("Close the case and carry it off", "Koffer schließen und forttragen"),
         "description": T("The lid closes in 1.5 seconds and is latched; the hand takes the handle, lifts the case clear of the table, lets it swing upright and carries it beside the table at knuckle height.",
                          "Der Deckel schließt sich in 1,5 Sekunden und wird verriegelt; die Hand fasst den Griff, hebt den Koffer vom Tisch, lässt ihn hochkant schwingen und trägt ihn in Knöchelhöhe neben den Tisch."),
         "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.5, "pose": "case-closed", "ease": "smooth"}, {"t": 2.5, "pose": "case-closed", "ease": "smooth"}, {"t": 3.5, "pose": "case-closed", "ease": "smooth", "bones": lift},
                  {"t": 5.0, "pose": "carried", "ease": "smooth"}, {"t": 6.0, "pose": "carried", "ease": "smooth"}],
         "contacts": [{"anchor": "table-feet", "fromS": 0, "toS": 6}, {"anchor": "handle", "fromS": 2.5, "toS": 6}],
         "phases": [{"id": "close-lid", "fromS": 0, "toS": 1.5, "title": T("Lid closes", "Deckel schließt")}, {"id": "latch", "fromS": 1.5, "toS": 2.5, "title": T("Latching", "Verriegeln")},
                    {"id": "lift", "fromS": 2.5, "toS": 5.0, "title": T("Lifted off the table", "Vom Tisch gehoben")}, {"id": "carry", "fromS": 5.0, "toS": 6.0, "title": T("Carried", "Getragen")}],
         "events": [{"t": 1.5, "kind": "motion", "title": T("Lid closed", "Deckel geschlossen"), "target": "lid"}, {"t": 2.5, "kind": "contact-on", "title": T("Hand takes the handle", "Hand fasst den Griff"), "target": "handle"}],
         "tracks": []},
        {"id": "pluck", "title": T("Thumb strokes with the ring plectrum", "Daumenanschläge mit dem Zitherring"),
         "description": T("The ring plectrum swings 16 degrees about the thumb joint: it strikes through a fretboard string away from the player in 0.15 seconds, comes to rest and returns in half a second; the pluck force peaks at the release.",
                          "Der Zitherring schwingt 16 Grad um das Daumengelenk: er schlägt in 0,15 Sekunden vom Spieler weg durch eine Griffbrettsaite, kommt zur Ruhe und kehrt in einer halben Sekunde zurück; die Anschlagkraft gipfelt beim Loslassen."),
         "durationS": 1.2, "fps": 25, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "played", "ease": "smooth", "bones": {"ring": {"twistDeg": -STROKE}}}, {"t": 0.15, "pose": "played", "ease": "smooth", "bones": {"ring": {"twistDeg": STROKE}}},
                  {"t": 0.6, "pose": "played", "ease": "smooth", "bones": {"ring": {"twistDeg": STROKE}}}, {"t": 1.2, "pose": "played", "ease": "smooth", "bones": {"ring": {"twistDeg": -STROKE}}}],
         "contacts": [{"anchor": "table-feet", "fromS": 0, "toS": 1.2}, {"anchor": "case-floor", "fromS": 0, "toS": 1.2}],
         "phases": [{"id": "stroke", "fromS": 0, "toS": 0.15, "title": T("Stroke", "Anschlag")}, {"id": "rest", "fromS": 0.15, "toS": 0.6, "title": T("Rest on the next string", "Ruhe an der nächsten Saite")}, {"id": "return", "fromS": 0.6, "toS": 1.2, "title": T("Return", "Rückweg")}],
         "events": [{"t": 0.08, "kind": "motion", "title": T("String released", "Saite losgelassen"), "target": "ring"}],
         "tracks": [{"target": "load:thumb-pluck", "ease": "smooth", "keys": [{"t": 0, "v": 0.2}, {"t": 0.08, "v": 1.5}, {"t": 0.15, "v": 0.3}, {"t": 1.2, "v": 0.2}]}]},
    ]


PENS = {50: {"body": 0.25, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.35},
        100: {"body": 0.25, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.35},
        200: {"body": 0.25, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.25},
        500: {"body": 0.18, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
NO_HATCH = T("No hatch: the tones separate the dark leathercloth and rosewood from the amber spruce, the maple and the plush.", "Keine Schraffur: die Töne trennen dunkles Kunstleder und Palisander von bernsteinfarbener Fichte, Ahorn und Plüsch.")

REP_DECISIONS = {
    50: {
        "silhouette": T("At 1:50 the table is 16 x 13.6 mm on paper and the open case on it rises to 1.11 m (22 mm): in side elevation the legs, the apron, the 22 mm top, the case front with handle and latches and the standing lid; in plan the whole zither in its bed with the bulge of the Salzburg form, the oblique pin block, the fretboard and all 34 strings; in front elevation the table end, the case end and the leaning lid.",
                        "Bei 1:50 ist der Tisch 16 x 13,6 mm groß, der offene Koffer darauf reicht bis 1,11 m (22 mm): in der Seitenansicht Beine, Zarge, die 22-mm-Platte, die Koffervorderseite mit Griff und Verschlüssen und der stehende Deckel; im Grundriss die ganze Zither in ihrem Bett mit der Ausbuchtung der Salzburger Form, dem schrägen Stimmstock, dem Griffbrett und allen 34 Saiten; in der Vorderansicht Tischstirn, Kofferstirn und der geneigte Deckel."),
        "retained": T("Zither: body outline with rounded corners, bulge and oblique end, the 4 mm soundboard, three feet, fretboard, machine-head plate with five buttons, melody bridge, hitch bridge, oblique pin bridge, pin block, five fretboard strings and 29 free strings, the ring plectrum. Case: shell, bottom, bed, divider, handle, two latches, two hinges, lid walls, top, lining, two catches. Table: top, four legs, four aprons.",
                      "Zither: Korpusumriss mit runden Ecken, Ausbuchtung und schrägem Ende, die 4-mm-Decke, drei Füße, Griffbrett, Mechanikplatte mit fünf Knöpfen, Griffbrettsteg, Anhängesteg, schräger Wirbelsteg, Stimmstock, fünf Griffbrettsaiten und 29 Freisaiten, der Zitherring. Koffer: Schale, Boden, Bett, Trennsteg, Griff, zwei Verschlüsse, zwei Scharniere, Deckelwände, Deckelplatte, Futter, zwei Schließbleche. Tisch: Platte, vier Beine, vier Zargen."),
        "merged": T("Ribs and back are one prism under the soundboard; the 29 tuning pins of 5 mm are one pin block 15 mm high; the nut belongs to the machine-head plate; worm gears and buttons are one button each.",
                    "Zargen und Boden sind ein Prisma unter der Decke; die 29 Stimmwirbel von 5 mm sind ein 15 mm hoher Stimmstock; der Sattel gehört zur Mechanikplatte; Schnecke und Knopf sind je ein Knopf."),
        "omitted": T("The 29 single frets (one texture field), the rosette of the sound hole, bar bracing, hitch pins, screws, the stay of the lid and the stitching of the handle.",
                     "Die 29 einzelnen Bünde (ein Texturfeld), die Rosette des Schalllochs, Beleistung, Anhängestifte, Schrauben, das Halteband des Deckels und die Nähte des Griffs."),
        "thinElements": T("Strings (0.6 and 0.8 mm) keep their true gauge; at a pitch of 0.13 mm on paper only every second fretboard string and every fourth free string is drawn, with the 0.2 mm detail pen, while the model keeps all 34; the 4 mm soundboard and the 5 mm plywood are true sheets; worn lacquer, fret wear, frets, sound hole, table wear, scuffs and the price label are texture outlines of 0.6 mm.",
                          "Saiten (0,6 und 0,8 mm) behalten ihre wahre Stärke; bei einem Abstand von 0,13 mm auf Papier wird nur jede zweite Griffbrettsaite und jede vierte Freisaite gezeichnet, mit dem Detailstift 0,2 mm, während das Modell alle 34 behält; die 4-mm-Decke und das 5-mm-Sperrholz sind wahre Platten; blanker Lack, Bundabrieb, Bünde, Schallloch, Tischspuren, Scheuerstellen und das Preisetikett sind Texturumrisse von 0,6 mm."),
        "hatching": NO_HATCH,
        "styles": T("Body pen 0.25 mm for the outlines, detail pen 0.2 mm for the strings and the ring, texture pen 0.1 mm for traces of use.", "Körperstift 0,25 mm für die Umrisse, Detailstift 0,2 mm für Saiten und Ring, Texturstift 0,1 mm für Gebrauchsspuren."),
        "overlays": T("Thermal regions per part; the structural view draws table, case, lid and zither members with feet, bed and hinges as joints and one mass mark per bone.", "Thermische Regionen je Teil; die Tragwerksansicht zeigt Stäbe von Tisch, Koffer, Deckel und Zither mit Füßen, Bett und Scharnieren als Gelenken und einer Massenmarke je Knochen."),
    },
    100: {
        "silhouette": T("At 1:100 the table is 8 x 6.8 mm on paper: the same three views with the zither as body, soundboard, pin block and one string field, the case as shell, bed, handle and lid, the table with its apron as one frame.",
                        "Bei 1:100 ist der Tisch 8 x 6,8 mm groß: dieselben drei Ansichten mit der Zither als Korpus, Decke, Stimmstock und einem Saitenfeld, dem Koffer als Schale, Bett, Griff und Deckel, dem Tisch mit seiner Zarge als einem Rahmen."),
        "retained": T("Zither outline with bulge and oblique end drawn anew with ten corners, soundboard, machine-head block, pin block, hitch rail, the string field; case shell, bottom, bed, handle, lid walls, top and lining; table top, four legs and the apron frame.",
                      "Zitherumriss mit Ausbuchtung und schrägem Ende, neu mit zehn Ecken gezeichnet, Decke, Mechanikblock, Stimmstock, Anhängeleiste, das Saitenfeld; Kofferschale, Boden, Bett, Griff, Deckelwände, Deckelplatte und Futter; Tischplatte, vier Beine und der Zargenrahmen."),
        "merged": T("The three 12 mm feet join the body, which reaches down to the bed; the 34 strings are one sheet 9 mm above the soundboard; the five buttons are one block; the four aprons are one frame; fretboard, latches and ring are texture outlines.",
                    "Die drei 12-mm-Füße gehen im Korpus auf, der bis zum Bett reicht; die 34 Saiten sind eine Fläche 9 mm über der Decke; die fünf Knöpfe sind ein Block; die vier Zargen sind ein Rahmen; Griffbrett, Verschlüsse und Ring sind Texturumrisse."),
        "omitted": T("Divider, hinges, catches, bridges, frets, fret wear, table wear, scuffs and the label.", "Trennsteg, Scharniere, Schließbleche, Stege, Bünde, Bundabrieb, Tischspuren, Scheuerstellen und das Etikett."),
        "thinElements": T("The string sheet (0.8 mm), the 4 mm soundboard and the 5 mm plywood keep their true thickness and print with the body and detail pens.", "Die Saitenfläche (0,8 mm), die 4-mm-Decke und das 5-mm-Sperrholz behalten ihre wahre Dicke und drucken mit Körper- und Detailstift."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body pen 0.25 mm, detail pen 0.2 mm, texture pen 0.1 mm.", "Körperstift 0,25 mm, Detailstift 0,2 mm, Texturstift 0,1 mm."),
        "overlays": T("Thermal regions per part, merged fittings as texture; structural members as at 1:50 with one hinge line as joint.", "Thermische Regionen je Teil, zusammengefasste Beschläge als Textur; Tragwerksstäbe wie bei 1:50 mit einer Scharnierlinie als Gelenk."),
    },
    200: {
        "silhouette": T("At 1:200 the table is 4 x 3.4 mm on paper: four legs under a thin top, on it the dark case tray with its standing lid and inside it the light zither with its bulge.",
                        "Bei 1:200 ist der Tisch 4 x 3,4 mm groß: vier Beine unter einer dünnen Platte, darauf die dunkle Kofferwanne mit stehendem Deckel und darin die helle Zither mit ihrer Ausbuchtung."),
        "retained": T("Overall 0.80 x 1.11 x 0.50 m; table top, legs and apron frame; case shell, bottom and bed, lid walls and top; the zither as body and soundboard with nine corners and the string field.",
                      "Gesamt 0,80 x 1,11 x 0,50 m; Tischplatte, Beine und Zargenrahmen; Kofferschale, Boden und Bett, Deckelwände und Deckelplatte; die Zither als Korpus und Decke mit neun Ecken und dem Saitenfeld."),
        "merged": T("Feet and body are one prism; the strings lie as one sheet on the soundboard; fretboard, pin block, worn lacquer and the case hardware are texture outlines.", "Füße und Korpus sind ein Prisma; die Saiten liegen als eine Fläche auf der Decke; Griffbrett, Stimmstock, blanker Lack und die Kofferbeschläge sind Texturumrisse."),
        "omitted": T("Handle, lid lining, machine heads, ring plectrum, bridges, sound hole and every small trace of use.", "Griff, Deckelfutter, Mechanik, Zitherring, Stege, Schallloch und jede kleine Gebrauchsspur."),
        "thinElements": T("The 22 mm table top, the 4 mm soundboard and the 5 mm plywood are true sheets and print with the 0.25 mm body pen.", "Die 22-mm-Tischplatte, die 4-mm-Decke und das 5-mm-Sperrholz sind wahre Platten und drucken mit dem Körperstift 0,25 mm."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body pen 0.25 mm, detail pen 0.2 mm, texture pen 0.1 mm.", "Körperstift 0,25 mm, Detailstift 0,2 mm, Texturstift 0,1 mm."),
        "overlays": T("Every region keeps one shape; merged parts are texture outlines on their region.", "Jede Region behält eine Form; zusammengefasste Teile sind Texturumrisse auf ihrer Region."),
    },
    500: {
        "silhouette": T("At 1:500 the table is 1.6 x 1.4 mm on paper: a table of four stout legs and a deep top, on it a flat dark tray with a standing slab and a light zither-shaped plate.",
                        "Bei 1:500 ist der Tisch 1,6 x 1,4 mm groß: ein Tisch aus vier kräftigen Beinen und einer tiefen Platte, darauf eine flache dunkle Wanne mit stehender Platte und eine helle zitherförmige Scheibe."),
        "retained": T("Overall 0.80 x 1.11 x 0.50 m; the table, the case tray, the lid and the zither with its bulge and oblique end drawn with eight corners.", "Gesamt 0,80 x 1,11 x 0,50 m; der Tisch, die Kofferwanne, der Deckel und die Zither mit Ausbuchtung und schrägem Ende, mit acht Ecken gezeichnet."),
        "merged": T("Widened to the 75 mm feature: the legs from 40 to 75 mm, top and apron to one 75 mm slab, the 70 mm shell to a 75 mm tray with 20 mm walls, the 40 mm lid to a 75 mm slab, the 55 mm zither with its strings to a 75 mm plate.",
                    "Auf das Merkmal von 75 mm verbreitert: die Beine von 40 auf 75 mm, Platte und Zarge zu einer 75-mm-Scheibe, die 70-mm-Schale zu einer 75-mm-Wanne mit 20-mm-Wänden, der 40-mm-Deckel zu einer 75-mm-Platte, die 55 mm hohe Zither samt Saiten zu einer 75-mm-Scheibe."),
        "omitted": T("Handle, hardware as parts, bed, ring plectrum, machine heads and bridges; soundboard, fretboard, strings, pins and worn lacquer remain as texture faces.", "Griff, Beschläge als Teile, Bett, Zitherring, Mechanik und Stege; Decke, Griffbrett, Saiten, Wirbel und blanker Lack bleiben als Texturflächen."),
        "thinElements": T("Nothing thinner than 75 mm (0.15 mm on paper at 1:500) is drawn as a body; the body pen of 0.18 mm carries every outline to 1:1000.", "Nichts unter 75 mm (0,15 mm auf Papier bei 1:500) wird als Körper gezeichnet; der Körperstift von 0,18 mm trägt jeden Umriss bis 1:1000."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body pen 0.18 mm, texture pen 0.1 mm.", "Körperstift 0,18 mm, Texturstift 0,1 mm."),
        "overlays": T("Every region keeps one shape or texture face; members are the widened bodies.", "Jede Region behält eine Form oder Texturfläche; Stäbe sind die verbreiterten Körper."),
    },
}

VOL_DECISIONS = {
    50: [T("Body for the 7.5 mm feature, every part the same extruded profile as its 2D shape: the zither as maple prism and 4 mm spruce sheet of the 18-corner outline (560 x 300 mm, bulge 40 mm, oblique pin end), three feet of 16 x 12 mm, the 8 mm fretboard, machine-head plate and five buttons, three bridges 9.5 mm high, the pin block 15 mm high and 34 strings as slender capsules of their gauges; the ring plectrum as a pierced plate of 24 mm with its spike.",
           "Körper für das Merkmal von 7,5 mm, jedes Teil dasselbe extrudierte Profil wie seine 2D-Form: die Zither als Ahornprisma und 4-mm-Fichtenplatte des 18-eckigen Umrisses (560 x 300 mm, Ausbuchtung 40 mm, schräges Wirbelende), drei Füße von 16 x 12 mm, das 8-mm-Griffbrett, Mechanikplatte und fünf Knöpfe, drei 9,5 mm hohe Stege, der 15 mm hohe Stimmstock und 34 Saiten als schlanke Kapseln ihrer Stärken; der Zitherring als gelochte Scheibe von 24 mm mit Dorn."),
         T("Case: shell as one ring of 5 mm walls on a 5 mm bottom sheet, 8 mm plush bed, divider of the accessory compartment, handle, latches and hinges; the lid as ring, top sheet, lining and catches. Table: 22 mm top, four legs 40 x 40 mm, four aprons 80 x 20 mm. Traces of use as texture sheets: lacquer worn through under the right wrist and along the front edge, grooves in the first frets, spike marks on the table, four scuffed case corners and a yellowed price label in the lid.",
           "Koffer: Schale als ein Ring aus 5-mm-Wänden auf 5-mm-Bodenplatte, 8-mm-Plüschbett, Trennsteg des Zubehörfachs, Griff, Verschlüsse und Scharniere; der Deckel als Ring, Deckelplatte, Futter und Schließbleche. Tisch: 22-mm-Platte, vier Beine 40 x 40 mm, vier Zargen 80 x 20 mm. Gebrauchsspuren als Texturflächen: unter dem rechten Handgelenk und an der Vorderkante durchgescheuerter Lack, Rillen in den ersten Bünden, Spuren der Fußspitzen auf dem Tisch, vier abgestoßene Kofferecken und ein vergilbtes Preisetikett im Deckel."),
         T("Thermal: every region by reference to its body solids. Structure: table top, legs and aprons, case shell and bottom, lid ring and top, zither body and soundboard as members; the bed, the three feet and the hinges as joints; one mass mark per bone at its centre of mass.",
           "Thermik: jede Region über Verweise auf ihre Körper. Tragwerk: Tischplatte, Beine und Zargen, Kofferschale und Boden, Deckelring und Platte, Zitherkorpus und Decke als Stäbe; Bett, die drei Füße und die Scharniere als Gelenke; eine Massenmarke je Knochen im Schwerpunkt.")],
    100: [T("Body for the 15 mm feature, drawn anew: the zither with a ten-corner outline whose prism takes the feet in and reaches the bed, the soundboard sheet, a 15 mm machine-head block, the pin block as one seven-corner plate, a hitch rail and the 34 strings as one sheet; the case without divider, hinges and catches, the handle with a 15 mm grip bar; the table with its apron as one frame ring; fretboard, sound hole, worn lacquer, latches and ring as textures.",
            "Körper für das Merkmal von 15 mm, neu gezeichnet: die Zither mit zehneckigem Umriss, deren Prisma die Füße aufnimmt und bis zum Bett reicht, die Deckenplatte, ein 15-mm-Mechanikblock, der Stimmstock als eine siebeneckige Platte, eine Anhängeleiste und die 34 Saiten als eine Fläche; der Koffer ohne Trennsteg, Scharniere und Schließbleche, der Griff mit 15-mm-Griffstange; der Tisch mit seiner Zarge als einem Rahmenring; Griffbrett, Schallloch, blanker Lack, Verschlüsse und Ring als Texturen."),
          T("Thermal by reference; structure as at 1:50 with the hinges replaced by one hinge-line joint.", "Thermik über Verweise; Tragwerk wie bei 1:50, die Scharniere durch ein Gelenk an der Scharnierlinie ersetzt.")],
    200: [T("Body for the 30 mm feature: the zither as a nine-corner prism of 55 mm with its soundboard sheet and the strings as one sheet lying on it; the case as shell ring, bottom, bed, lid ring and top; the table as 22 mm top sheet, four legs and the apron ring; fretboard, pins, worn lacquer and case hardware as texture faces.",
            "Körper für das Merkmal von 30 mm: die Zither als neuneckiges Prisma von 55 mm mit ihrer Deckenplatte und den Saiten als einer darauf liegenden Fläche; der Koffer als Schalenring, Boden, Bett, Deckelring und Deckelplatte; der Tisch als 22-mm-Platte, vier Beine und Zargenring; Griffbrett, Wirbel, blanker Lack und Kofferbeschläge als Texturflächen."),
          T("Thermal by reference, every region keeps a solid; structure: table, shell, lid and zither members with a hinge-line joint and one mass mark per bone.", "Thermik über Verweise, jede Region behält einen Körper; Tragwerk: Stäbe von Tisch, Schale, Deckel und Zither mit einem Gelenk an der Scharnierlinie und einer Massenmarke je Knochen.")],
    500: [T("Body for the 75 mm feature, widened and stated: four legs 75 x 75 mm (true 40), top and apron as one 75 mm slab (true 22 + 80 recessed), the case as a 75 mm tray ring with 20 mm walls (true 70 and 5), the lid as a 75 mm slab (true 40), the zither as an eight-corner plate of 75 mm (true 55 with feet) reaching down to the table inside the tray; soundboard, fretboard, strings, pins, worn lacquer, lining and hardware as texture faces.",
            "Körper für das Merkmal von 75 mm, verbreitert und benannt: vier Beine 75 x 75 mm (wahr 40), Platte und Zarge als eine 75-mm-Scheibe (wahr 22 + 80 zurückgesetzt), der Koffer als 75-mm-Wannenring mit 20-mm-Wänden (wahr 70 und 5), der Deckel als 75-mm-Platte (wahr 40), die Zither als achteckige Scheibe von 75 mm (wahr 55 mit Füßen), die in der Wanne bis zum Tisch reicht; Decke, Griffbrett, Saiten, Wirbel, blanker Lack, Futter und Beschläge als Texturflächen."),
          T("Thermal by reference; structure: the widened bodies as members, a hinge-line joint and one mass mark per bone.", "Thermik über Verweise; Tragwerk: die verbreiterten Körper als Stäbe, ein Gelenk an der Scharnierlinie und eine Massenmarke je Knochen.")],
}

TAG_TITLES = json.loads((HERE.parent.parent / "tags.json").read_text())
NEW_TAGS = {"zither": T("zither", "Zither"), "plucked": T("plucked", "gezupft"), "ring-plectrum": T("ring plectrum", "Zitherring"), "zither-table": T("zither table", "Zithertisch")}
TAGS = ["used", "instrument", "music", "second-hand", "strings", "folk", "zither", "plucked", "ring-plectrum", "zither-table", "instrument-case", "table", "spruce", "maple", "rosewood", "plywood", "object"]


def representation(s, parts):
    sh = shapes_of(parts)
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": [], "geometry": {"elevation": sh, "front": sh, "plan": sh}, "decisions": REP_DECISIONS[s]}


def volume(s, parts):
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in parts], "thermal": thermal_list(s, parts), "structure": structure_list(s, parts), "decisions": VOL_DECISIONS[s]}


def document():
    parts = {s: all_parts(s) for s in (50, 100, 200, 500)}
    lo, hi = bbox(parts[50])
    dims = {"heightM": round(hi[1] - lo[1], 3), "widthM": round(hi[0] - lo[0], 3), "depthM": round(hi[2] - lo[2], 3), "massKg": round(sum(kg for kg, _ in MASS.values()), 3)}
    asset = {
        "id": "used-zither", "category": "objects",
        "title": T("Used Concert Zither", "Gebrauchte Konzertzither"),
        "summary": T("A second-hand 34-string concert zither of the Salzburg form, 560 x 300 mm, with its ring plectrum in a leathercloth-covered plywood case 0.66 x 0.36 x 0.11 m, shown open on a zither table with a spruce resonance top 0.80 x 0.50 m and 0.68 m high: the lacquer of the soundboard is worn through under the right wrist and along the front edge, the first frets are grooved, the table carries the marks of the feet and the case corners are scuffed. The case closes and is carried by its handle; the zither is played seated on the table with thumb strokes of the ring plectrum.",
                     "Eine gebrauchte 34-saitige Konzertzither der Salzburger Form, 560 x 300 mm, mit ihrem Zitherring in einem kunstlederbezogenen Sperrholzkoffer von 0,66 x 0,36 x 0,11 m, offen gezeigt auf einem Zithertisch mit Resonanzplatte aus Fichte von 0,80 x 0,50 m und 0,68 m Höhe: der Lack der Decke ist unter dem rechten Handgelenk und an der Vorderkante durchgescheuert, die ersten Bünde sind eingespielt, der Tisch trägt die Spuren der Füße, die Kofferecken sind abgestoßen. Der Koffer wird geschlossen und am Griff getragen; die Zither wird im Sitzen auf dem Tisch mit Daumenanschlägen des Zitherrings gespielt."),
        "tags": [{"id": t, "title": NEW_TAGS.get(t) or TAG_TITLES[t]} for t in TAGS],
        "provenance": {"author": "Semio staffage content (used and reclaimed completion, row 47)", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES,
                       "notes": T("Type reference: a concert zither of the Salzburg form in standard tuning as the workshops of Bavaria, Austria and the Vogtland built it through the twentieth century (no maker, no label text): 5 fretboard strings on a 43 cm scale and 29 free strings, with its thumb ring, a rectangular case and a zither table. Dimensions, masses and loads are literature values and authored estimates from the cited sources; nothing is measured. The zither is modelled as its outer envelope, so its mass is the catalogue value, not envelope volume times density.",
                                  "Typreferenz: eine Konzertzither der Salzburger Form in Normalstimmung, wie sie die Werkstätten Bayerns, Österreichs und des Vogtlands im zwanzigsten Jahrhundert bauten (ohne Hersteller, ohne Zetteltext): 5 Griffbrettsaiten mit 43 cm Mensur und 29 Freisaiten, mit Daumenring, Rechteckkoffer und Zithertisch. Maße, Massen und Lasten sind Literaturwerte und Schätzungen aus den genannten Quellen; nichts ist gemessen. Die Zither ist als ihre äußere Hülle modelliert, ihre Masse ist daher der Katalogwert, nicht Hüllvolumen mal Dichte.")},
        "dimensions": dims,
        "materials": MATERIALS,
        "rig": rig(),
        "anchors": anchors(),
        "representations": {str(s): representation(s, parts[s]) for s in (50, 100, 200, 500)},
        "symbols": [],
        "poses": poses(),
        "clips": clips(),
        "thermal": {
            "environment": {"airTempC": 20, "meanRadiantTempC": 20, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
            "passengers": [], "operating": [], "regions": regions(), "emitters": [],
            "assumptions": [T("An acoustic instrument in a heated shop: every surface is passive, zither, case and table draw no power (passive, 0 W). In the closed case the zither exchanges heat only with the trapped air (20 percent of its surface counted as exposed).",
                              "Ein akustisches Instrument in einem beheizten Laden: jede Fläche ist passiv, Zither, Koffer und Tisch nehmen keine Leistung auf (passiv, 0 W). Im geschlossenen Koffer tauscht die Zither nur mit der eingeschlossenen Luft Wärme (20 Prozent ihrer Fläche als ausgesetzt gerechnet)."),
                            T("Played, the right wrist (33 degrees C) lies on 60 percent of the worn patch, the left hand on 15 percent of the fretboard, and the forearms on a tenth of the table top; there is no breath stream through a string instrument.",
                              "Beim Spiel liegt das rechte Handgelenk (33 Grad C) auf 60 Prozent der blanken Stelle, die linke Hand auf 15 Prozent des Griffbretts und die Unterarme auf einem Zehntel der Tischplatte; durch ein Saiteninstrument geht kein Atemstrom."),
                            T("Aged surfaces: softwood worn bare absorbs less (0.45) and emits slightly more (0.92) than the lacquered soundboard (0.6, 0.9); tarnished strings and nickel plating emit 0.25 to 0.3 instead of about 0.1 when new (authored estimates after Incropera).",
                              "Gealterte Flächen: blank gescheuertes Nadelholz absorbiert weniger (0,45) und strahlt etwas mehr ab (0,92) als die lackierte Decke (0,6; 0,9); angelaufene Saiten und Vernickelung strahlen 0,25 bis 0,3 statt etwa 0,1 im Neuzustand ab (Schätzungen nach Incropera).")],
        },
        "structure": {"gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
                      "assumptions": [T("Stored, the 15.3 kg stand on the four table legs (one contact of 0.74 x 0.44 m); the case lies on the top and the 3.0 kg zither on three feet in its bed. Carried, the hand in the handle (pin) takes the 5.9 kg of case, lid and zither while the table stays on its legs.",
                                        "Gelagert stehen die 15,3 kg auf den vier Tischbeinen (ein Kontakt von 0,74 x 0,44 m); der Koffer liegt auf der Platte und die 3,0 kg schwere Zither auf drei Füßen in ihrem Bett. Getragen nimmt die Hand im Griff (Gelenk) die 5,9 kg von Koffer, Deckel und Zither auf, während der Tisch auf seinen Beinen bleibt."),
                                      T("The 34 strings pull together about 2.72 kN (34 x 80 N) between the hitch pins and machine heads at one end and the tuning pins at the other; this self-equilibrated pair compresses the soundboard and the back in every pose. The strings lie nearly flat over their bridges, so their down-bearing is neglected.",
                                        "Die 34 Saiten ziehen zusammen etwa 2,72 kN (34 x 80 N) zwischen Anhängestiften und Mechanik am einen und den Stimmwirbeln am anderen Ende; dieses in sich ausgeglichene Paar drückt Decke und Boden in jeder Haltung. Die Saiten laufen fast flach über ihre Stege, ihr Stegdruck wird vernachlässigt."),
                                      T("Played, the left hand presses 8 N on the fretboard, the ring plectrum strikes with 2 N and the fingers pluck with 3 N; the solver takes the asset as one rigid body, so the split between the table legs and the case on the floor follows its equal-stiffness assumption.",
                                        "Beim Spiel drückt die linke Hand mit 8 N auf das Griffbrett, der Zitherring schlägt mit 2 N an und die Finger zupfen mit 3 N; der Löser behandelt das Objekt als einen starren Körper, die Aufteilung zwischen Tischbeinen und dem Koffer am Boden folgt daher seiner Annahme gleicher Steifigkeit.")],
                      "clinical": False},
        "volumes": {str(s): volume(s, parts[s]) for s in (50, 100, 200, 500)},
        "presentation": {"defaultPose": "stored", "defaultClip": "pluck", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


if __name__ == "__main__":
    doc = document()
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n")
    print(f"[DEBUG] wrote {HERE / '🔣️.json'} dims {doc['asset']['dimensions']}")
