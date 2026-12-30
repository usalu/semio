"""🕰️ The authoritative chisel of the asset `used-metronome-and-tuner-kit`: states every hand-chosen number of the used pyramid metronome, its tuning fork, the folding music stand and the upright piano they are used at, and writes `🔣️.json` next to this file.

Run: `python3 author-used-metronome-and-tuner-kit.py [areas.json]` (the optional file maps thermal region ids to the outer areas measured by the validator).

The frame and part helpers of the first half are taken from the geometry kit of the sibling `used-zither`; every number of the second half is this asset's own.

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



class Q(P):
    """🎚️ A part of this asset: adds convex polyhedra, parts drawn as the projection of their solid, drawings that stand in some views only and the structure role of the part."""

    def __init__(self, *args, views=None, only2d=False, body2d=False, st=None, on=None, **kwargs):
        super().__init__(*args, **kwargs)
        self.views = views
        self.on = on
        self.only2d = only2d
        self.body2d = body2d or self.kind == "poly"
        self.st = st

    def solid(self):
        if self.kind != "poly":
            return super().solid()
        out = {"id": self.id, "kind": "polyhedron", "vertices": [[r6(c) for c in p] for p in self.geo["vertices"]], "triangles": [list(t) for t in self.geo["triangles"]],
               "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out

    def shapes(self, origin_z):
        if not self.body2d:
            return super().shapes(origin_z)
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": 0, "filled": self.filled, "tone": self.tone}
        if self.region:
            shape["region"] = self.region
        shape["material"] = self.material
        if self.pen is not None:
            shape["penMm"] = self.pen
        shape.update({"kind": "body", "of": [self.id]})
        return [shape]

    def cloud(self):
        g = self.geo
        if self.kind == "pv":
            return [[u, v, w] for u, w in g["profile"] for v in (g["v0"], g["v1"])]
        if self.kind == "pw":
            return [[u, v, w] for u, v in g["profile"] for w in (g["w0"], g["w1"])]
        if self.kind == "pu":
            return [[u, v, w] for v, w in g["profile"] for u in (g["u0"], g["u1"])]
        if self.kind == "capsule":
            return [add(q, [a, b, c]) for q in (g["p0"], g["p1"]) for a in (-g["r"], g["r"]) for b in (-g["r"], g["r"]) for c in (-g["r"], g["r"])]
        if self.kind == "poly":
            return [list(p) for p in g["vertices"]]
        raise ValueError(self.kind)


def hull_mesh(rings):
    vertices = [list(p) for ring in rings for p in ring]
    n = len(rings[0])
    triangles = []
    for i in range(len(rings) - 1):
        for j in range(n):
            a, b, c, d = i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j
            triangles += [(a, b, c), (a, c, d)]
    last = (len(rings) - 1) * n
    for j in range(1, n - 1):
        triangles += [(0, j, j + 1), (last, last + j, last + j + 1)]
    centre = [sum(p[k] for p in vertices) / len(vertices) for k in range(3)]
    out = []
    for a, b, c in triangles:
        normal = cross(sub(vertices[b], vertices[a]), sub(vertices[c], vertices[a]))
        mid = [(vertices[a][k] + vertices[b][k] + vertices[c][k]) / 3 for k in range(3)]
        out.append((a, b, c) if dot(normal, sub(mid, centre)) > 0 else (a, c, b))
    return {"vertices": vertices, "triangles": out}


HERE = pathlib.Path(__file__).parent
AREAS = json.loads(pathlib.Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {}
T = lambda en, de: {"en": en, "de": de}
TX = {"role": "texture", "flags": {"texture": True}, "filled": False}
SHEET = {"flags": {"sheet": True}}
SLENDER = {"flags": {"slender": True}}
IDENTITY = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]

PW, PH, PT_ = 1.45, 1.21, 0.025
HW, SIDE_T = PW / 2, 0.030
PT = PH
Z_BACK, Z_CASE, Z_KEY = 0.29, -0.07, -0.28
KEY_Y0, KEY_Y1, FALL_Y = 0.60, 0.635, 0.76
PANEL_T = 0.020

MX, MZ = -0.30, 0.105
M_BASE, M_PLINTH, M_H = 0.115, 0.015, 0.215
M_A0, M_TOP0, M_TOP1 = 0.052, 0.180, 0.195
M_WALL, M_COVER = 0.005, 0.004
A = lambda y: M_A0 - (y - M_PLINTH) / 6
LEAN = math.degrees(math.atan(1 / 6))
COVER_L = (M_TOP0 - M_PLINTH) / math.cos(LEAN * DEG)
PIVOT_Y, ROD_Z, ROD_L, ROD_R = 0.048, -0.020, 0.112, 0.0012
WEIGHT_U, WEIGHT_PLAY = 0.060, 0.012
SWING = 11.0
COVER_DX, COVER_DY, COVER_FLAT = 0.15, -(M_PLINTH - M_COVER), -(90 - LEAN)

FORK_AT = (-0.14, PT + 0.003, -0.02)
FORK_L, FORK_R = 0.120, 0.003

SX, SZ = 1.10, 0.0
TUBE_R, TUBE_Y0, TUBE_Y1 = 0.0095, 0.085, 0.62
UP_R, UP_ABOVE, UP_BELOW = 0.0065, 0.18, 0.38
HUB_R, HINGE_Y, FOOT_R, LEG_R = 0.021, 0.105, 0.27, 0.005
LEG_E = math.degrees(math.atan((HINGE_Y - LEG_R) / (FOOT_R - HUB_R)))
LEG_L = math.hypot(HINGE_Y - LEG_R, FOOT_R - HUB_R)
LEG_AZ = {"leg-1": 0.0, "leg-2": 120.0, "leg-3": 240.0}
LEG_FOLD = round(90 + LEG_E, 3)
DESK_LEAN, DESK_W, DESK_H, SPINE, LIP = -15.0, -0.020, 0.25, 0.014, 0.035
LEAF = 0.235
RAISE, PUSH_IN = 0.30, -0.14
GRIP_Y, KNUCKLE, ELBOW = 0.35, 0.75, 1.00
CARRY_SX, CARRY_MX = 0.45, 1.45


def leg_rest(az):
    c, s, e = math.cos(az * DEG), math.sin(az * DEG), LEG_E * DEG
    u = [c * math.cos(e), -math.sin(e), s * math.cos(e)]
    w = [-s, 0.0, c]
    v = cross(w, u)
    a, b, t = decompose(columns(u, v, w))
    m = placement(a, b, t)
    assert all(abs(m[i][j] - columns(u, v, w)[i][j]) < 1e-9 for i in range(3) for j in range(3))
    return round(a, 4), round(b, 4), round(t, 4)


REST = {
    "floor": (None, 0, 0, 0, (0, 0, 0)),
    "piano": ("floor", 0, 0, 0, (0, 0, 0)),
    "metro-slide": ("piano", MX, PT, MZ, (0, 0, 0)),
    "metro-lift": ("metro-slide", 0, 0, 0, (0, 0, 0)),
    "metronome": ("metro-lift", 0, 0, 0, (0, 0, 0)),
    "cover-slide": ("metronome", 0, M_PLINTH, -M_A0, (0, 0, 0)),
    "cover-lift": ("cover-slide", 0, 0, 0, (0, 0, 0)),
    "cover": ("cover-lift", 0, 0, 0, (0, 0, -round(LEAN, 4))),
    "pendulum": ("metronome", 0, PIVOT_Y, ROD_Z, (90, 0, 0)),
    "weight": ("pendulum", WEIGHT_U, 0, 0, (0, 0, 0)),
    "fork-slide": ("piano", *FORK_AT, (0, 0, 0)),
    "fork-lift": ("fork-slide", 0, 0, 0, (0, 0, 0)),
    "fork": ("fork-lift", 0, 0, 0, (0, 0, 0)),
    "stand-slide": ("floor", SX, 0, SZ, (0, 0, 0)),
    "stand-lift": ("stand-slide", 0, 0, 0, (0, 0, 0)),
    "stand": ("stand-lift", 0, 0, 0, (0, 0, 0)),
    "leg-1": ("stand", HUB_R * math.cos(0), HINGE_Y, 0.0, leg_rest(0.0)),
    "leg-2": ("stand", HUB_R * math.cos(120 * DEG), HINGE_Y, HUB_R * math.sin(120 * DEG), leg_rest(120.0)),
    "leg-3": ("stand", HUB_R * math.cos(240 * DEG), HINGE_Y, HUB_R * math.sin(240 * DEG), leg_rest(240.0)),
    "upper": ("stand", 0, TUBE_Y1, 0, (0, 0, 0)),
    "desk": ("upper", 0, UP_ABOVE, 0, (0, 0, DESK_LEAN)),
    "leaf-r": ("desk", SPINE, 0, DESK_W, (90, 0, 0)),
    "leaf-l": ("desk", -SPINE, 0, DESK_W, (90, 0, 0)),
}
PRISMATIC = {"metro-slide": 0, "metro-lift": 90, "cover-slide": 0, "cover-lift": 90, "weight": 0, "fork-slide": 0, "fork-lift": 90, "stand-slide": 0, "stand-lift": 90, "upper": 90}
ORDER = list(REST)


def frames(offsets=None):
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
            out[bone] = Frame([x, y, z], mat_mul(placement(*rest), r_off))
        else:
            out[bone] = compose(out[parent], x, y, z, placement(*rest), r_off, d)
    return out


F0 = frames()
MASS = {"piano": 210.0, "metronome": 0.5, "stand": 0.75, "upper": 0.20, "desk": 0.35}
COM = {"piano": (0.0, 0.55, 0.10), "metronome": (0.0, 0.07, 0.02), "stand": (0.0, 0.30, 0.0), "upper": (0.0, -0.10, 0.0), "desk": (0.0, 0.12, -0.020)}
MASS_MATERIAL = {"piano": "piano-lacquer", "metronome": "walnut-case", "stand": "plated-steel", "upper": "plated-steel", "desk": "plated-steel"}

FOLD = {"leg-1": {"angleDeg": LEG_FOLD}, "leg-2": {"angleDeg": LEG_FOLD}, "leg-3": {"angleDeg": LEG_FOLD}, "upper": {"dy": PUSH_IN}, "desk": {"twistDeg": 180 - DESK_LEAN}, "leaf-r": {"twistDeg": -90}, "leaf-l": {"twistDeg": 90}}
FOLDED = {**FOLD, "stand-lift": {"dy": 0.03}}
FORK_CARRY_DX = round(SX + CARRY_SX - FORK_AT[0], 4)
FORK_CARRY_Y = 0.80
FORK_CARRY_DY = round(FORK_CARRY_Y - FORK_AT[1], 4)
CARRIED = {**FOLD, "stand-slide": {"dx": CARRY_SX}, "stand-lift": {"dy": KNUCKLE - GRIP_Y}, "metro-slide": {"dx": CARRY_MX}, "metro-lift": {"dy": round(ELBOW - PT, 4)},
           "fork-slide": {"dx": FORK_CARRY_DX}, "fork-lift": {"dy": FORK_CARRY_DY}, "fork": {"angleDeg": 90}}
PLAYED = {"cover-slide": {"dx": COVER_DX}, "cover-lift": {"dy": COVER_DY}, "cover": {"twistDeg": round(COVER_FLAT, 3)}, "pendulum": {"angleDeg": SWING}, "weight": {"dx": WEIGHT_PLAY}, "fork": {"angleDeg": 90}, "upper": {"dy": RAISE}}


def bx(pid, bone, mat, u0, u1, v0, v1, w0, w1, region, tone, **kw):
    return Q(pid, bone, mat, "pv", {"profile": rect(u0, u1, w0, w1), "v0": v0, "v1": v1}, region, tone=tone, **kw)


def pl(pid, bone, mat, profile, w0, w1, region, tone, **kw):
    return Q(pid, bone, mat, "pw", {"profile": profile, "w0": w0, "w1": w1}, region, tone=tone, **kw)


def pr(pid, bone, mat, profile, u0, u1, region, tone, **kw):
    return Q(pid, bone, mat, "pu", {"profile": profile, "u0": u0, "u1": u1}, region, tone=tone, **kw)


def cyl(pid, bone, mat, r, v0, v1, region, tone, n=12, **kw):
    return Q(pid, bone, mat, "pv", {"profile": polygon_circle(0, 0, r, n), "v0": v0, "v1": v1}, region, tone=tone, **kw)


def poly(pid, bone, mat, rings, region, tone, **kw):
    return Q(pid, bone, mat, "poly", hull_mesh(rings), region, tone=tone, **kw)


def cap(pid, bone, mat, p0, p1, r, region, tone, **kw):
    return Q(pid, bone, mat, "capsule", {"p0": list(p0), "p1": list(p1), "r": r}, region, tone=tone, **kw)


def square(h, y):
    return [(-h, y, -h), (h, y, -h), (h, y, h), (-h, y, h)]


def mark(pid, bone, mat, kind, geo, views, tone=0.2, on=None):
    return Q(pid, bone, mat, kind, geo, None, tone=tone, views=views, only2d=True, on=on, **TX)


PM, WM, BM, SM = "piano-lacquer", "walnut-case", "brass-works", "plated-steel"
PR_, MR, BR, SR = "piano-case", "metronome-case", "brass-works", "plated-steel"
MEM = lambda bone: {"st": ("member", bone)}
JNT = lambda bone: {"st": ("joint", bone)}
SIDE_50 = [(0, Z_BACK), (1.185, Z_BACK), (1.185, Z_CASE), (FALL_Y, Z_CASE), (FALL_Y, Z_KEY + 0.02), (0.74, Z_KEY), (KEY_Y0, Z_KEY), (KEY_Y0, Z_CASE), (0, Z_CASE)]
SIDE_100 = [(0, Z_BACK), (1.185, Z_BACK), (1.185, Z_CASE), (FALL_Y, Z_CASE), (FALL_Y, Z_KEY), (KEY_Y0, Z_KEY), (KEY_Y0, Z_CASE), (0, Z_CASE)]
SIDE_200 = [(0, Z_BACK), (1.18, Z_BACK), (1.18, Z_CASE), (0.77, Z_CASE), (0.75, Z_KEY), (KEY_Y0, Z_KEY), (KEY_Y0, Z_CASE), (0, Z_CASE)]
SIDE_500 = [(0, Z_BACK), (PH, Z_BACK), (PH, Z_CASE), (0.78, Z_CASE), (0.78, Z_KEY), (KEY_Y0, Z_KEY), (KEY_Y0, Z_CASE), (0, Z_CASE)]
FALL_50 = [(KEY_Y1, Z_CASE), (KEY_Y1, -0.265), (0.655, -0.275), (FALL_Y, -0.10), (FALL_Y, Z_CASE)]
FALL_100 = [(KEY_Y0, Z_CASE), (KEY_Y0, Z_KEY), (0.655, Z_KEY), (FALL_Y, -0.10), (FALL_Y, Z_CASE)]
FALL_200 = [(KEY_Y0, -0.04), (KEY_Y0, Z_KEY), (0.66, Z_KEY), (0.77, -0.10), (0.77, -0.04)]
FALL_500 = [(KEY_Y0, 0.005), (KEY_Y0, Z_KEY), (0.675, Z_KEY), (0.78, Z_CASE), (0.78, 0.005)]


def piano_parts(s):
    p = []
    m = MEM("piano")
    inner = HW - SIDE_T
    if s == 50:
        p.append(pr("side-left", "piano", PM, SIDE_50, -HW, -inner, PR_, 0.2, **m))
        p.append(pr("side-right", "piano", PM, SIDE_50, inner, HW, PR_, 0.2, **m))
        p.append(bx("top-lid", "piano", PM, -HW - 0.01, HW + 0.01, PH - PT_, PH, Z_CASE - 0.015, Z_BACK + 0.01, PR_, 0.26, **m))
        p.append(pl("upper-panel", "piano", PM, rect(-inner, inner, FALL_Y, PH - PT_), Z_CASE, Z_CASE + PANEL_T, PR_, 0.22, **m))
        p.append(pr("fallboard", "piano", PM, FALL_50, -inner, inner, PR_, 0.24, **m))
        p.append(bx("keybed", "piano", PM, -inner, inner, KEY_Y0, KEY_Y1, Z_KEY, Z_CASE, PR_, 0.18, **m))
        p.append(pl("lower-panel", "piano", PM, rect(-inner, inner, 0.12, KEY_Y0), Z_CASE, Z_CASE + PANEL_T, PR_, 0.2, **m))
        p.append(pl("toe-rail", "piano", PM, rect(-inner, inner, 0.0, 0.12), Z_CASE - 0.015, Z_CASE + PANEL_T, PR_, 0.16, **m))
        p.append(pl("back", "piano", PM, rect(-inner, inner, 0.0, PH - PT_), Z_BACK - PANEL_T, Z_BACK, PR_, 0.2, **m))
        p.append(bx("bottom-board", "piano", PM, -inner, inner, 0.03, 0.06, Z_CASE + PANEL_T, Z_BACK - PANEL_T, PR_, 0.18, **m))
        for i, x in enumerate((-HW, HW - 0.05)):
            p.append(bx(f"leg-front-{i + 1}", "piano", PM, x, x + 0.05, 0.0, KEY_Y0, Z_KEY, Z_KEY + 0.05, PR_, 0.18, **m))
        for i, x in enumerate((-0.07, 0.07)):
            p.append(bx(f"pedal-{i + 1}", "piano", BM, x - 0.02, x + 0.02, 0.05, 0.062, -0.17, Z_CASE - 0.015, BR, 0.75))
        p.append(Q("top-wear", "piano", "lacquer-worn", "pv", {"profile": [(MX - 0.075, MZ - 0.070), (MX + 0.075, MZ - 0.080), (MX + 0.085, MZ + 0.080), (MX - 0.070, MZ + 0.090)], "v0": PH, "v1": PH + 0.0006}, None, tone=0.5, views=("plan",), **TX))
        p.append(Q("keybed-wear", "piano", "lacquer-worn", "pw", {"profile": rect(-0.42, 0.40, KEY_Y0 + 0.004, KEY_Y1 - 0.004), "w0": Z_KEY - 0.0006, "w1": Z_KEY}, None, tone=0.5, views=("elevation",), **TX))
        p.append(mark("upper-panel-frame", "piano", PM, "pw", {"profile": rect(-0.62, 0.62, 0.82, 1.13), "w0": Z_CASE - 0.0006, "w1": Z_CASE}, ("elevation",)))
        p.append(mark("lower-panel-frame", "piano", PM, "pw", {"profile": rect(-0.62, 0.62, 0.18, 0.54), "w0": Z_CASE - 0.0006, "w1": Z_CASE}, ("elevation",)))
        p.append(mark("fallboard-edge", "piano", PM, "pw", {"profile": rect(-inner, inner, 0.654, 0.656), "w0": -0.2756, "w1": -0.275}, ("elevation",)))
        p.append(mark("lid-hinge-line", "piano", PM, "pv", {"profile": rect(-HW, HW, 0.098, 0.100), "v0": PH, "v1": PH + 0.0006}, ("plan",)))
        p.append(mark("fallboard-fold", "piano", PM, "pv", {"profile": rect(-inner, inner, -0.101, -0.099), "v0": FALL_Y, "v1": FALL_Y + 0.0006}, ("plan",)))
        p.append(mark("cheek-line", "piano", PM, "pu", {"profile": rect(KEY_Y0, FALL_Y, Z_KEY + 0.03, Z_CASE), "u0": HW, "u1": HW + 0.0006}, ("front",)))
        p.append(mark("side-moulding", "piano", PM, "pu", {"profile": rect(0.12, 1.12, Z_CASE + 0.05, Z_BACK - 0.05), "u0": HW, "u1": HW + 0.0006}, ("front",)))
    elif s == 100:
        p.append(pr("side-left", "piano", PM, SIDE_100, -HW, -inner, PR_, 0.2, **m))
        p.append(pr("side-right", "piano", PM, SIDE_100, inner, HW, PR_, 0.2, **m))
        p.append(bx("top-lid", "piano", PM, -HW - 0.01, HW + 0.01, PH - PT_, PH, Z_CASE - 0.015, Z_BACK + 0.01, PR_, 0.26, **m))
        p.append(pl("upper-panel", "piano", PM, rect(-inner, inner, FALL_Y, PH - PT_), Z_CASE, Z_CASE + PANEL_T, PR_, 0.22, **m))
        p.append(pr("keyboard-block", "piano", PM, FALL_100, -inner, inner, PR_, 0.22, **m))
        p.append(pl("lower-panel", "piano", PM, rect(-inner, inner, 0.0, KEY_Y0), Z_CASE - 0.005, Z_CASE + PANEL_T, PR_, 0.2, **m))
        p.append(pl("back", "piano", PM, rect(-inner, inner, 0.0, PH - PT_), Z_BACK - PANEL_T, Z_BACK, PR_, 0.2, **m))
        p.append(bx("bottom-board", "piano", PM, -inner, inner, 0.03, 0.06, Z_CASE + PANEL_T, Z_BACK - PANEL_T, PR_, 0.18, **m))
        for i, x in enumerate((-HW, HW - 0.05)):
            p.append(bx(f"leg-front-{i + 1}", "piano", PM, x, x + 0.05, 0.0, KEY_Y0, Z_KEY, Z_KEY + 0.05, PR_, 0.18, **m))
        for i, x in enumerate((-0.07, 0.07)):
            p.append(bx(f"pedal-{i + 1}", "piano", BM, x - 0.022, x + 0.022, 0.045, 0.062, -0.17, Z_CASE - 0.005, BR, 0.75))
        p.append(mark("panel-frame", "piano", PM, "pw", {"profile": rect(-0.62, 0.62, 0.82, 1.13), "w0": Z_CASE - 0.0006, "w1": Z_CASE}, ("elevation",)))
        p.append(mark("lid-hinge-line", "piano", PM, "pv", {"profile": rect(-HW, HW, 0.097, 0.100), "v0": PH, "v1": PH + 0.0006}, ("plan",)))
        p.append(mark("cheek-line", "piano", PM, "pu", {"profile": rect(KEY_Y0, FALL_Y, Z_KEY + 0.03, Z_CASE), "u0": HW, "u1": HW + 0.0006}, ("front",)))
    elif s == 200:
        p.append(pr("side-left", "piano", PM, SIDE_200, -HW, -inner, PR_, 0.2, **m))
        p.append(pr("side-right", "piano", PM, SIDE_200, inner, HW, PR_, 0.2, **m))
        p.append(bx("top-lid", "piano", PM, -HW, HW, 1.18, PH, Z_CASE - 0.01, Z_BACK, PR_, 0.26, **m))
        p.append(pl("front-panel", "piano", PM, rect(-inner, inner, 0.0, 1.18), Z_CASE, Z_CASE + 0.03, PR_, 0.22, **m))
        p.append(pr("keyboard-block", "piano", PM, FALL_200, -inner, inner, PR_, 0.22, **m))
        p.append(pl("back", "piano", PM, rect(-inner, inner, 0.0, 1.18), Z_BACK - 0.03, Z_BACK, PR_, 0.2, **m))
        p.append(bx("bottom-board", "piano", PM, -inner, inner, 0.03, 0.06, Z_CASE + 0.03, Z_BACK - 0.03, PR_, 0.18, **m))
        for i, x in enumerate((-HW, HW - 0.05)):
            p.append(bx(f"leg-front-{i + 1}", "piano", PM, x, x + 0.05, 0.0, KEY_Y0, Z_KEY, Z_KEY + 0.05, PR_, 0.18, **m))
        p.append(Q("pedal-face", "piano", BM, "pw", {"profile": rect(-0.10, 0.10, 0.03, 0.075), "w0": Z_CASE - 0.001, "w1": Z_CASE}, BR, tone=0.75, views=("elevation",), **TX))
        p.append(mark("lid-hinge-line", "piano", PM, "pv", {"profile": rect(-HW, HW, 0.095, 0.100), "v0": PH, "v1": PH + 0.0006}, ("plan",)))
    else:
        t = 0.075
        p.append(pr("side-left", "piano", PM, SIDE_500, -HW, -HW + t, PR_, 0.2, **m))
        p.append(pr("side-right", "piano", PM, SIDE_500, HW - t, HW, PR_, 0.2, **m))
        p.append(bx("top-lid", "piano", PM, -HW + t, HW - t, PH - t, PH, Z_CASE, Z_BACK, PR_, 0.26, **m))
        p.append(pl("front-panel", "piano", PM, rect(-HW + t, HW - t, 0.0, PH - t), Z_CASE, Z_CASE + t, PR_, 0.22, **m))
        p.append(pr("keyboard-block", "piano", PM, FALL_500, -HW + t, HW - t, PR_, 0.22, **m))
        p.append(pl("back", "piano", PM, rect(-HW + t, HW - t, 0.0, PH - t), Z_BACK - t, Z_BACK, PR_, 0.2, **m))
        p.append(bx("bottom-board", "piano", PM, -HW + t, HW - t, 0.0, t, Z_CASE + t, Z_BACK - t, PR_, 0.18, **m))
        for i, x in enumerate((-HW, HW - t)):
            p.append(bx(f"leg-front-{i + 1}", "piano", PM, x, x + t, 0.0, KEY_Y0, Z_KEY, Z_KEY + t, PR_, 0.18, **m))
        p.append(Q("pedal-face", "piano", BM, "pw", {"profile": rect(-0.12, 0.12, 0.0, 0.09), "w0": Z_CASE - 0.001, "w1": Z_CASE}, BR, tone=0.75, views=("elevation",), **TX))
    return p


def metronome_parts(s):
    p = []
    m = MEM("metronome")
    hb = M_BASE / 2
    if s == 50:
        chip = [(-hb, -hb), (hb - 0.014, -hb), (hb, -hb + 0.014), (hb, hb), (-hb, hb)]
        p.append(Q("plinth", "metronome", WM, "pv", {"profile": chip, "v0": 0.0, "v1": M_PLINTH}, MR, tone=0.36, **JNT("metronome")))
        for name, sx in (("shell-left", -1), ("shell-right", 1)):
            ring = lambda y: [(sx * A(y), y, -(A(y) - M_COVER)), (sx * A(y), y, A(y)), (sx * (A(y) - M_WALL), y, A(y)), (sx * (A(y) - M_WALL), y, -(A(y) - M_COVER))]
            p.append(poly(name, "metronome", WM, [ring(M_PLINTH), ring(M_TOP0)], MR, 0.42, **m))
        back = lambda y: [(-(A(y) - M_WALL), y, A(y) - M_WALL), (A(y) - M_WALL, y, A(y) - M_WALL), (A(y) - M_WALL, y, A(y)), (-(A(y) - M_WALL), y, A(y))]
        p.append(poly("shell-back", "metronome", WM, [back(M_PLINTH), back(M_TOP0)], MR, 0.4, **m))
        p.append(poly("shell-top", "metronome", WM, [square(A(M_TOP0), M_TOP0), square(A(M_TOP1), M_TOP1)], MR, 0.44, **m))
        p.append(poly("cap", "metronome", WM, [square(0.025, M_TOP1), square(0.011, M_H)], MR, 0.38, **m))
        board = [(-(A(M_PLINTH) - M_WALL), M_PLINTH), (A(M_PLINTH) - M_WALL, M_PLINTH), (A(M_TOP0) - M_WALL, M_TOP0), (-(A(M_TOP0) - M_WALL), M_TOP0)]
        p.append(pl("scale-board", "metronome", BM, board, -0.012, -0.004, BR, 0.8))
        p.append(Q("pivot-boss", "metronome", BM, "pw", {"profile": polygon_circle(0.0, PIVOT_Y, 0.004, 10), "w0": ROD_Z - ROD_R, "w1": -0.012}, BR, tone=0.7))
        key_x = A(0.06)
        p.append(cap("key-shaft", "metronome", BM, (key_x - 0.002, 0.06, 0.012), (0.064, 0.06, 0.012), 0.004, BR, 0.7, body2d=True))
        p.append(pr("key-wing", "metronome", BM, rect(0.048, 0.072, 0.001, 0.023), 0.062, 0.070, BR, 0.72))
        for k, y in enumerate((0.070, 0.088, 0.106, 0.124, 0.142, 0.160)):
            h = 0.6 * (A(y) - M_WALL)
            p.append(mark(f"scale-mark-{k + 1}", "metronome", BM, "pw", {"profile": rect(-h, h, y, y + 0.0008), "w0": -0.0126, "w1": -0.012}, ("elevation",), tone=0.15))
        p.append(mark("chip-face", "metronome", WM, "pv", {"profile": [(hb - 0.014, -hb), (hb, -hb + 0.014), (hb - 0.004, -hb + 0.014), (hb - 0.014, -hb + 0.004)], "v0": M_PLINTH, "v1": M_PLINTH + 0.0006}, ("plan",), tone=0.8))
        cover = [(-M_A0, 0.0), (M_A0, 0.0), (A(M_TOP0), COVER_L), (-A(M_TOP0), COVER_L)]
        p.append(pl("cover-board", "cover", WM, cover, 0.0, M_COVER, MR, 0.46))
        p.append(mark("cover-notch", "cover", WM, "pw", {"profile": polygon_circle(0.0, COVER_L - 0.016, 0.006, 10), "w0": -0.0006, "w1": 0.0}, ("elevation",), tone=0.15, on="cover-board"))
        p.append(cap("pendulum-rod", "pendulum", SM, (0.0, 0.0, 0.0), (ROD_L, 0.0, 0.0), ROD_R, SR, 0.8, role="detail", **SLENDER))
        p.append(mark("rod-wear", "pendulum", "steel-rubbed", "pw", {"profile": rect(0.035, 0.100, -0.0022, 0.0022), "w0": -0.0019, "w1": -0.0013}, ("elevation",), tone=0.95))
        p.append(pl("pendulum-weight", "weight", BM, [(-0.007, -0.009), (0.007, -0.006), (0.007, 0.006), (-0.007, 0.009)], -0.006, 0.003, BR, 0.7))
    elif s == 100:
        p.append(bx("plinth", "metronome", WM, -hb, hb, 0.0, M_PLINTH, -hb, hb, MR, 0.36, **JNT("metronome")))
        p.append(poly("body", "metronome", WM, [square(M_A0, M_PLINTH), square(A(M_TOP1), M_TOP1)], MR, 0.42, **m))
        p.append(poly("cap", "metronome", WM, [square(A(M_TOP1), M_TOP1), square(0.011, M_H)], MR, 0.38, **m))
        cover = [(-M_A0 + 0.006, 0.004), (M_A0 - 0.006, 0.004), (A(M_TOP0) - 0.005, COVER_L), (-A(M_TOP0) + 0.005, COVER_L)]
        p.append(Q("cover-board", "cover", WM, "pw", {"profile": cover, "w0": -0.0008, "w1": 0.0}, None, tone=0.5, **TX))
    elif s == 200:
        p.append(poly("body", "metronome", WM, [square(hb, 0.0), square(0.058, 0.03), square(0.016, M_H)], MR, 0.42, **m))
    else:
        p.append(poly("body", "metronome", WM, [square(hb, 0.0), square(0.02, M_H)], MR, 0.42, **m))
    return p


def fork_parts(s):
    if s == 50:
        tines = [(0.040, -0.009), (FORK_L, -0.009), (FORK_L, -0.004), (0.050, -0.004), (0.050, 0.004), (FORK_L, 0.004), (FORK_L, 0.009), (0.040, 0.009)]
        return [cap("fork-stem", "fork", SM, (FORK_R, 0.0, 0.0), (0.043, 0.0, 0.0), FORK_R, SR, 0.78),
                Q("fork-tines", "fork", SM, "pv", {"profile": tines, "v0": -FORK_R, "v1": FORK_R}, SR, tone=0.8)]
    if s == 100:
        return [Q("fork-face", "fork", SM, "pv", {"profile": [(0.0, -0.003), (0.04, -0.003), (0.045, -0.009), (FORK_L, -0.009), (FORK_L, 0.009), (0.045, 0.009), (0.04, 0.003), (0.0, 0.003)], "v0": -FORK_R, "v1": -FORK_R + 0.0006}, None, tone=0.8, **TX)]
    return []


def stand_parts(s):
    p = []
    ms, mu, md = MEM("stand"), MEM("upper"), MEM("desk")
    n = {50: 12, 100: 10, 200: 8, 500: 6}[s]
    thin = SLENDER if s >= 200 else {}
    p.append(cyl("lower-tube", "stand", SM, TUBE_R, TUBE_Y0, TUBE_Y1, SR, 0.7, n=n, **ms, **thin))
    if s == 50:
        p.append(cyl("leg-hub", "stand", SM, HUB_R, 0.088, 0.122, SR, 0.6, **JNT("stand")))
        p.append(cyl("clamp-collar", "stand", SM, 0.014, 0.600, 0.635, SR, 0.6, **JNT("upper")))
        p.append(cap("clamp-screw", "stand", SM, (0.012, 0.617, 0.0), (0.034, 0.617, 0.0), 0.004, SR, 0.55))
    elif s == 100:
        p.append(cyl("leg-hub", "stand", SM, 0.022, TUBE_Y0, 0.125, SR, 0.6, n=10, **JNT("stand")))
        p.append(cyl("clamp-collar", "stand", SM, 0.014, 0.600, 0.635, SR, 0.6, n=10, **JNT("upper")))
    elif s == 200:
        p.append(cyl("leg-hub", "stand", SM, 0.022, TUBE_Y0, 0.125, SR, 0.6, n=8, **JNT("stand")))
    for bone in LEG_AZ:
        p.append(cap(f"{bone}-tube", bone, SM, (0.0, 0.0, 0.0), (LEG_L, 0.0, 0.0), LEG_R, SR, 0.68, st=("member", bone), **SLENDER))
    p.append(cyl("upper-tube", "upper", SM, UP_R, -UP_BELOW, UP_ABOVE, SR, 0.74, n=n, **mu, **(SLENDER if s >= 100 else {})))
    plate = lambda bone, v0, v1: pl(f"{bone}-plate", bone, SM, rect(0.0, DESK_H, v0, v1), -0.0006, 0.0006, SR, 0.62, flags={"sheet": True}, st=("member", bone))
    lip = lambda bone, v0, v1: pr(f"{bone}-lip", bone, SM, rect(v0, v1, -LIP, 0.0), 0.0, 0.0012, SR, 0.56, flags={"sheet": True})
    if s == 50:
        p.append(pl("desk-head", "desk", SM, rect(-SPINE, SPINE, -0.022, 0.012), DESK_W - 0.004, 0.012, SR, 0.58, **JNT("desk")))
        p.append(pl("desk-spine", "desk", SM, rect(-SPINE, SPINE, 0.012, DESK_H), DESK_W - 0.004, DESK_W + 0.004, SR, 0.6, **md))
        p += [plate("leaf-r", -LEAF, 0.0), lip("leaf-r", -LEAF, 0.0), plate("leaf-l", 0.0, LEAF), lip("leaf-l", 0.0, LEAF)]
        for bone, sg in (("leaf-r", -1), ("leaf-l", 1)):
            for k, v in enumerate((0.07, 0.15)):
                p.append(mark(f"{bone}-slot-{k + 1}", bone, SM, "pw", {"profile": rect(0.06, 0.20, sg * v - 0.004, sg * v + 0.004), "w0": -0.0012, "w1": -0.0006}, ("elevation",), tone=0.25, on=f"{bone}-plate"))
            p.append(mark(f"{bone}-lip-wear", bone, "steel-rubbed", "pu", {"profile": rect(min(sg * 0.03, sg * 0.20), max(sg * 0.03, sg * 0.20), -LIP + 0.004, -0.006), "u0": 0.0012, "u1": 0.0018}, ("plan",), tone=0.95, on=f"{bone}-lip"))
    elif s == 100:
        p.append(pl("desk-spine", "desk", SM, rect(-SPINE, SPINE, -0.02, DESK_H), DESK_W - 0.004, DESK_W + 0.012, SR, 0.6, **md))
        p += [plate("leaf-r", -LEAF, 0.0), lip("leaf-r", -LEAF, 0.0), plate("leaf-l", 0.0, LEAF), lip("leaf-l", 0.0, LEAF)]
    elif s == 200:
        p.append(pl("desk-head", "desk", SM, rect(-0.015, 0.015, -0.022, 0.008), DESK_W - 0.006, DESK_W + 0.024, SR, 0.58, **md))
        p += [plate("leaf-r", -LEAF, SPINE), lip("leaf-r", -LEAF, SPINE), plate("leaf-l", -SPINE, LEAF), lip("leaf-l", -SPINE, LEAF)]
    else:
        p.append(pl("desk-ledge", "desk", SM, rect(-SPINE - LEAF, SPINE + LEAF, 0.0, 0.012), DESK_W - 0.018, DESK_W - 0.006, SR, 0.56, **md, **SLENDER))
        p += [plate("leaf-r", -LEAF, SPINE), plate("leaf-l", -SPINE, LEAF)]
    return p


def all_parts(s):
    return piano_parts(s) + metronome_parts(s) + fork_parts(s) + stand_parts(s)


def structure_list(s, parts):
    out = [{"id": f"st-{p.id}", "of": p.id, "member": p.st[1], "part": p.st[0]} for p in parts if p.st and not p.only2d]
    r = {50: 0.006, 100: 0.008, 200: 0.015, 500: 0.0375}[s]
    for bone in MASS:
        out.append({"id": f"mass-{bone}", "kind": "ellipsoid", "bone": bone, "material": MASS_MATERIAL[bone], "role": "detail", "tone": 0.5, "radii": [r, r, r], "transform": {"translation": [r6(c) for c in COM[bone]]}, "member": bone, "part": "mass"})
    return out


def thermal_list(parts):
    return [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in parts if p.region and not p.only2d]


def world_cloud(p):
    return [F0[p.bone].world(q) for q in p.cloud()]


DEPTH = {"elevation": lambda c: -min(q[2] for q in c), "front": lambda c: max(q[0] for q in c), "plan": lambda c: max(q[1] for q in c)}


def shapes_of(parts, view):
    depth = {p.id: DEPTH[view](world_cloud(p)) for p in parts}
    drawn = [(depth[p.on or p.id], n, p) for n, p in enumerate(parts) if p.views is None or view in p.views]
    out = []
    for n, (_, _, p) in enumerate(sorted(drawn, key=lambda e: (round(e[0], 4), e[1]))):
        for sh in p.shapes(F0[p.bone].o[2]):
            sh["z"] = round(1.0 + n * 0.01, 2)
            out.append(sh)
    return out


def bbox(parts):
    lo, hi = [9.0] * 3, [-9.0] * 3
    for p in parts:
        if p.flags.get("texture") or p.only2d:
            continue
        for q in world_cloud(p):
            for i in range(3):
                lo[i], hi[i] = min(lo[i], q[i]), max(hi[i], q[i])
    return lo, hi


GENERAL = "Standards and literature are cited from general knowledge; the documents were not opened for this model."
REFERENCES = [
    {"id": "hornbostel-sachs-1914", "citation": "von Hornbostel, E. M., Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46, 553-590 (the tuning fork is a percussion idiophone of class 111.231, the upright piano a struck box zither 314.122-4-8; the metronome is no instrument but a clockwork time-keeper). Cited from general knowledge."},
    {"id": "maelzel-1815", "citation": "Maelzel, J. N. (1815). Patent for the metronome, Paris and London: double pendulum with a sliding weight above the pivot, clockwork escapement in a pyramid case, scale from 40 to 208 beats per minute. Cited from general knowledge."},
    {"id": "metronome-listings-2026", "citation": "Web search of 2026-12-24 for retailer listings of mechanical pyramid metronomes; only the search summary was read, not the pages: case about 115 x 115 x 210 to 216 mm, range 40 to 208 beats per minute. https://www.musicstore.de/en_US/USD/Wittner-M-816-M-Metronom-with-Bell-Wood-Body-Black-polished/art-PIA0000104-011"},
    {"id": "stand-listings-2026", "citation": "Web search of 2026-12-24 for retailer listings of folding music stands; only the search summary was read, not the pages: desk about 485 x 240 mm, desk lip about 0.55 to 1.47 m above the floor, mass 0.9 to 2.5 kg. https://thomannmusic.com/km_10810_schwarz.htm"},
    {"id": "kit-estimates", "citation": "Authored estimates, recalled as typical and not taken from a source: metronome mass 0.5 kg with cover; a-440 tuning fork of nickel-plated steel 120 mm long, 30 g; folding stand 1.3 kg; upright piano 1.45 x 1.21 x 0.58 m, 210 kg; pendulum swing of 11 degrees each way as the modelled niche allows."},
    {"id": "iso-16-1975", "citation": "ISO 16:1975 Acoustics - Standard tuning frequency (Standard musical pitch): a' = 440 Hz. Cited from general knowledge."},
    {"id": "din-33402-2", "citation": "DIN 33402-2:2020 Ergonomics - Human body dimensions - Part 2: Values (knuckle height of the standing adult about 0.75 m, elbow height about 1.0 to 1.1 m, eye height about 1.5 to 1.6 m). Cited from general knowledge."},
    {"id": "iso-10456-2007", "citation": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (timber and wood-based panels). Cited from general knowledge."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivities and thermal properties of wood, lacquer, brass and steel). Cited from general knowledge."},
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
    material("piano-lacquer", "Beech and spruce panels under black polished lacquer, dulled and finely scratched", "Buchen- und Fichtenplatten unter schwarz poliertem Lack, stumpf und fein verkratzt", 0.9, 0.9, 650, 0.15, 1600, "literature", "iso-10456-2007", 11e9, 50e6),
    material("lacquer-worn", "Polished lacquer rubbed matt by the metronome base and by the wrists", "Vom Metronomsockel und von den Handgelenken matt geriebener Polierlack", 0.92, 0.85, 650, 0.15, 1600, "authored-estimate", "incropera-2018"),
    material("walnut-case", "Beech stained walnut under shellac, worn pale at the edges", "Nussbaumfarben gebeizte Buche unter Schellack, an den Kanten hell abgegriffen", 0.9, 0.75, 700, 0.16, 1600, "literature", "iso-10456-2007", 12e9, 60e6),
    material("brass-works", "Brass of scale plate, sliding weight, winding key and pedals, tarnished", "Messing von Skala, Schiebegewicht, Aufzugsschlüssel und Pedalen, angelaufen", 0.22, 0.55, 8500, 110, 380, "authored-estimate", "incropera-2018", 100e9, 200e6),
    material("plated-steel", "Nickel-plated steel of stand, tuning fork and pendulum rod, plating dulled", "Vernickelter Stahl von Pult, Stimmgabel und Pendelstab, Vernickelung stumpf", 0.25, 0.5, 7850, 45, 470, "authored-estimate", "incropera-2018", 200e9, 400e6),
    material("steel-rubbed", "Steel rubbed bright where the weight slides and where the sheets rest", "Blank geriebener Stahl, wo das Gewicht gleitet und wo die Noten aufliegen", 0.15, 0.4, 7850, 45, 470, "authored-estimate", "incropera-2018"),
]

REGIONS = [
    ("piano-case", "Lacquered case of the upright piano", "Lackiertes Gehäuse des Klaviers", PM, 1.2, "vertical-plate", 20800, 6.476, "iso-10456-2007"),
    ("metronome-case", "Wooden pyramid case and cover of the metronome", "Hölzernes Pyramidengehäuse und Deckel des Metronoms", WM, 0.2, "vertical-plate", 5600, 0.067, "iso-10456-2007"),
    ("brass-works", "Brass scale plate, weight, winding key and pedals", "Messingskala, Gewicht, Aufzugsschlüssel und Pedale", BM, 0.08, "vertical-plate", 9700, 0.025, "incropera-2018"),
    ("plated-steel", "Nickel-plated steel of stand, tuning fork and pendulum rod", "Vernickelter Stahl von Pult, Stimmgabel und Pendelstab", SM, 0.02, "cylinder", 3700, 0.368, "incropera-2018"),
]
ALL_REGIONS = [r[0] for r in REGIONS]


def regions():
    out = []
    for rid, en, de, mat, length, geom, capacity, area, ref in REGIONS:
        r = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": mat, "areaM2": round(AREAS.get(rid, area), 4), "characteristicLengthM": length, "geometry": geom, "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": capacity,
             "ratedPowerW": 0, "ratedPowerBasis": "passive", "source": "authored-estimate", "reference": ref}
        out.append(r)
    return out


def lim(values, margin=0.02):
    return round(min(values + [0.0]) - margin, 3), round(max(values + [0.0]) + margin, 3)


def prismatic(axis, values):
    lo, hi = lim(values)
    return {"type": "prismatic", "axisDeg": axis, "minM": lo, "maxM": hi}


def revolute(lo=0, hi=0, tlo=None, thi=None):
    j = {"type": "revolute", "minDeg": lo, "maxDeg": hi}
    if tlo is not None:
        j.update({"twistMinDeg": tlo, "twistMaxDeg": thi})
    return j


FIXED = {"type": "fixed"}
BONE_TEXT = {
    "floor": (0, FIXED, "Floor of the music room (massless reference)", "Boden des Musikzimmers (masselose Bezugslinie)"),
    "piano": (PW, FIXED, "Upright piano the kit stands on: case, keybed under the closed fallboard, legs and pedals", "Klavier, auf dem die Ausstattung steht: Gehäuse, Spieltisch unter der geschlossenen Klappe, Beine und Pedale"),
    "metro-slide": (0, prismatic(0, [CARRY_MX]), "Metronome carrier along the piano top and past its end (massless)", "Metronomträger längs des Klavierdeckels und über sein Ende hinaus (masselos)"),
    "metro-lift": (0, prismatic(90, [ELBOW - PT, 0.03]), "Metronome carrier in height, from the piano top into the hand (massless)", "Metronomträger in der Höhe, vom Klavierdeckel in die Hand (masselos)"),
    "metronome": (M_H, FIXED, "Pyramid metronome: plinth, wooden shell, clockwork behind the scale plate, winding key; cover, pendulum, weight and the 30 g tuning fork are counted in its mass", "Pyramidenmetronom: Sockel, Holzgehäuse, Uhrwerk hinter der Skala, Aufzugsschlüssel; Deckel, Pendel, Gewicht und die 30 g schwere Stimmgabel zählen zu seiner Masse"),
    "cover-slide": (0, prismatic(0, [COVER_DX]), "Cover carrier along the piano top (massless)", "Deckelträger längs des Klavierdeckels (masselos)"),
    "cover-lift": (0, prismatic(90, [COVER_DY]), "Cover carrier in height, down onto the piano top (massless)", "Deckelträger in der Höhe, hinunter auf den Klavierdeckel (masselos)"),
    "cover": (0, revolute(0, 0, round(COVER_FLAT - 4, 1), 0), "Front cover of the metronome, turning about its lower edge from the leaning front face to flat on the piano top", "Frontdeckel des Metronoms, dreht um seine Unterkante von der geneigten Front flach auf den Klavierdeckel"),
    "pendulum": (0, revolute(-15, 15), "Pendulum rod on its pivot, swinging in the niche before the scale", "Pendelstab an seiner Achse, schwingt in der Nische vor der Skala"),
    "weight": (0, prismatic(0, [-0.03, 0.04]), "Sliding weight on the pendulum rod, set to the tempo", "Schiebegewicht auf dem Pendelstab, auf das Tempo gestellt"),
    "fork-slide": (0, prismatic(0, [FORK_CARRY_DX]), "Tuning fork carrier along the piano top and past its end (massless)", "Stimmgabelträger längs des Klavierdeckels und über sein Ende hinaus (masselos)"),
    "fork-lift": (0, prismatic(90, [FORK_CARRY_DY, 0.03]), "Tuning fork carrier in height (massless)", "Stimmgabelträger in der Höhe (masselos)"),
    "fork": (0, revolute(0, 90), "Tuning fork a' 440 Hz from the stem end to the tines, lying or stood on its stem (its 30 g are counted with the metronome)", "Stimmgabel a' 440 Hz vom Stielende bis zu den Zinken, liegend oder auf den Stiel gestellt (ihre 30 g zählen zum Metronom)"),
    "stand-slide": (0, prismatic(0, [CARRY_SX]), "Stand carrier along the floor (massless)", "Pultträger längs des Bodens (masselos)"),
    "stand-lift": (0, prismatic(90, [KNUCKLE - GRIP_Y]), "Stand carrier in height, from the floor into the hand (massless)", "Pultträger in der Höhe, vom Boden in die Hand (masselos)"),
    "stand": (TUBE_Y1, FIXED, "Lower tube of the folding music stand with leg hub and clamp collar; the three legs are counted in its mass", "Unteres Rohr des Klappnotenpults mit Beinnabe und Klemmring; die drei Beine zählen zu seiner Masse"),
    "leg-1": (round(LEG_L, 4), revolute(0, 115), "Leg 1 of the tripod, hinged at the hub and folding up along the tube", "Bein 1 des Dreibeins, an der Nabe gelenkig und am Rohr hochklappend"),
    "leg-2": (round(LEG_L, 4), revolute(0, 115), "Leg 2 of the tripod, hinged at the hub and folding up along the tube", "Bein 2 des Dreibeins, an der Nabe gelenkig und am Rohr hochklappend"),
    "leg-3": (round(LEG_L, 4), revolute(0, 115), "Leg 3 of the tripod, hinged at the hub and folding up along the tube", "Bein 3 des Dreibeins, an der Nabe gelenkig und am Rohr hochklappend"),
    "upper": (UP_ABOVE, prismatic(90, [PUSH_IN, RAISE]), "Upper tube telescoping in the lower tube", "Oberes Rohr, im unteren Rohr teleskopierend"),
    "desk": (DESK_H, revolute(0, 0, -20, 200), "Desk head and spine on the tilt joint, leaning back 15 degrees or folded down along the tube; the two leaves are counted in its mass", "Pultkopf und Mittelsteg am Neigegelenk, 15 Grad zurückgelehnt oder am Rohr heruntergeklappt; die beiden Flügel zählen zu seiner Masse"),
    "leaf-r": (DESK_H, revolute(0, 0, -95, 0), "Leaf of the desk towards the far end of the room, folding forward about the spine", "Pultflügel zum Raumende hin, klappt um den Mittelsteg nach vorn"),
    "leaf-l": (DESK_H, revolute(0, 0, 0, 95), "Leaf of the desk towards the piano, folding forward about the spine", "Pultflügel zum Klavier hin, klappt um den Mittelsteg nach vorn"),
}
SECTIONS = {
    "stand": {"areaM2": round(math.pi * (TUBE_R ** 2 - (TUBE_R - 0.001) ** 2), 8), "secondMomentM4": round(math.pi / 4 * (TUBE_R ** 4 - (TUBE_R - 0.001) ** 4), 12), "extremeFibreM": TUBE_R, "material": SM, "title": T("Steel tube 19 x 1 mm", "Stahlrohr 19 x 1 mm")},
    "upper": {"areaM2": round(math.pi * (UP_R ** 2 - (UP_R - 0.001) ** 2), 8), "secondMomentM4": round(math.pi / 4 * (UP_R ** 4 - (UP_R - 0.001) ** 4), 12), "extremeFibreM": UP_R, "material": SM, "title": T("Steel tube 13 x 1 mm", "Stahlrohr 13 x 1 mm")},
}
MASS_REF = {"piano": "kit-estimates", "metronome": "kit-estimates", "stand": "stand-listings-2026", "upper": "stand-listings-2026", "desk": "stand-listings-2026"}


def rig():
    bones = []
    for bid in ORDER:
        parent, x, y, z, (a, b, t) = REST[bid]
        length, joint, en, de = BONE_TEXT[bid]
        bone = {"id": bid, "parent": parent, "title": T(en, de), "x": r6(x), "y": r6(y)}
        if z:
            bone["z"] = r6(z)
        bone["angleDeg"] = float(a)
        if b:
            bone["abductionDeg"] = b
        if t:
            bone["twistDeg"] = t
        bone["lengthM"] = length
        bone["joint"] = joint
        if bid in MASS:
            bone["mass"] = {"kg": MASS[bid], "comX": COM[bid][0], "comY": COM[bid][1], "distribution": "point", "source": "authored-estimate", "reference": MASS_REF[bid]}
        if bid in SECTIONS:
            bone["section"] = SECTIONS[bid]
        bones.append(bone)
    return {"kind": "mechanical", "root": "floor", "bones": bones}


def anchors():
    return [
        {"id": "piano-feet", "bone": "piano", "x": 0.0, "y": 0.0, "kind": "contact", "title": T("Piano case and front legs on the floor", "Klaviergehäuse und Vorderbeine auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": PW, "footprintWidthM": 0.57, "frictionCoefficient": 0.5},
        {"id": "stand-feet", "bone": "stand", "x": 0.0, "y": 0.0, "kind": "contact", "title": T("Three feet of the music stand on the floor", "Drei Füße des Notenpults auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.40, "footprintWidthM": 0.46, "frictionCoefficient": 0.5},
        {"id": "metronome-grip", "bone": "metronome", "x": 0.0, "y": 0.09, "kind": "support", "title": T("Hand around the metronome case", "Hand um das Metronomgehäuse"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.08, "footprintWidthM": 0.08},
        {"id": "stand-grip", "bone": "stand", "x": 0.0, "y": GRIP_Y, "kind": "support", "title": T("Hand around the folded stand and the tuning fork", "Hand um das gefaltete Pult und die Stimmgabel"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.03},
        {"id": "fork-hand", "bone": "fork", "x": 0.03, "y": 0.0, "kind": "load", "title": T("Fingers holding the stem of the sounding fork on the piano top", "Finger halten den Stiel der klingenden Gabel auf dem Klavierdeckel")},
        {"id": "desk-ledge", "bone": "desk", "x": 0.0, "y": 0.0, "z": -0.035, "kind": "load", "title": T("Music book on the ledge of the desk", "Notenheft auf der Leiste des Pults")},
        {"id": "winding-key", "bone": "metronome", "x": 0.066, "y": 0.06, "z": 0.012, "kind": "load", "title": T("Fingers on the winding key", "Finger am Aufzugsschlüssel")},
    ]


def played_loads():
    occ = lambda lid, en, de, anchor, fy: {"id": lid, "kind": "occupant", "title": T(en, de), "anchor": anchor, "fxN": 0, "fyN": fy, "fzN": 0, "source": "authored-estimate", "reference": "kit-estimates"}
    return [occ("fork-press", "Sounding fork pressed on the piano top with 2 N", "Klingende Gabel mit 2 N auf den Klavierdeckel gedrückt", "fork-hand", -2),
            occ("music-book", "Music book of 0.4 kg on the ledge, 4 N", "Notenheft von 0,4 kg auf der Leiste, 4 N", "desk-ledge", -4)]


def binding(kind):
    rb = {r: {"exposedFraction": 1, "sunlitFraction": 0} for r in ALL_REGIONS}
    rb["piano-case"] = {"exposedFraction": 0.96, "sunlitFraction": 0, "contact": {"fraction": 0.04, "tempC": 19}}
    if kind in ("stored", "folded"):
        rb["brass-works"] = {"exposedFraction": 0.5, "sunlitFraction": 0}
    if kind == "carried":
        rb["brass-works"] = {"exposedFraction": 0.5, "sunlitFraction": 0}
        rb["metronome-case"] = {"exposedFraction": 0.7, "sunlitFraction": 0, "contact": {"fraction": 0.3, "tempC": 32}}
        rb["plated-steel"] = {"exposedFraction": 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.1, "tempC": 32}}
    if kind == "folded":
        rb["plated-steel"] = {"exposedFraction": 0.95, "sunlitFraction": 0, "contact": {"fraction": 0.05, "tempC": 32}}
    if kind == "played":
        rb["plated-steel"] = {"exposedFraction": 0.97, "sunlitFraction": 0, "contact": {"fraction": 0.03, "tempC": 33}}
    return {"regions": rb, "emitters": {}}


def poses():
    return [
        {"id": "stored", "title": T("Shown on and beside the piano", "Auf und neben dem Klavier gezeigt"),
         "description": T("The metronome stands on the left third of the piano top with its cover on and the pendulum caught behind it; the tuning fork lies beside it; the folding music stand stands set up at its lowest height, desk lip 0.80 m, to the right of the piano.",
                          "Das Metronom steht mit aufgesetztem Deckel und dahinter eingehängtem Pendel auf dem linken Drittel des Klavierdeckels; die Stimmgabel liegt daneben; das Klappnotenpult steht aufgebaut in niedrigster Stellung, Pultleiste 0,80 m, rechts neben dem Klavier."),
         "bones": {}, "ground": "authored", "contacts": ["piano-feet", "stand-feet"], "thermal": binding("stored"), "loads": []},
        {"id": "folded", "title": T("Stand folded in the hand", "Pult gefaltet in der Hand"),
         "description": T("The stand is folded and held upright just clear of the floor: the two leaves closed forward like a book, the desk turned down along the tube, the upper tube pushed in and the three legs folded up; metronome and fork are still on the piano.",
                          "Das Pult ist gefaltet und wird aufrecht knapp über dem Boden gehalten: die beiden Flügel wie ein Buch nach vorn geschlossen, das Pult am Rohr heruntergeklappt, das obere Rohr eingeschoben und die drei Beine hochgeklappt; Metronom und Gabel stehen noch auf dem Klavier."),
         "bones": FOLDED, "ground": "authored", "contacts": ["piano-feet", "stand-grip"], "thermal": binding("folded"), "loads": []},
        {"id": "carried", "title": T("Carried in two hands", "In zwei Händen getragen"),
         "description": T("To the right of the piano one hand carries the closed metronome at elbow height 1.0 m, the other the folded stand upright at knuckle height 0.75 m with the tuning fork held against its tube; the piano stays.",
                          "Rechts neben dem Klavier trägt eine Hand das geschlossene Metronom in Ellbogenhöhe 1,0 m, die andere das gefaltete Pult aufrecht in Knöchelhöhe 0,75 m, die Stimmgabel an sein Rohr gedrückt; das Klavier bleibt stehen."),
         "bones": CARRIED, "ground": "authored", "contacts": ["piano-feet", "metronome-grip", "stand-grip"], "thermal": binding("carried"), "loads": []},
        {"id": "played", "title": T("Ticking while practising", "Tickt beim Üben"),
         "description": T("The cover lies flat on the piano top beside the metronome, the pendulum is released and stands 11 degrees out with the weight pushed up 12 mm to a slower tempo; the struck fork stands on its stem on the piano top, which sounds with it; the stand is raised by 0.30 m to a desk lip at 1.10 m for a standing player.",
                          "Der Deckel liegt flach neben dem Metronom auf dem Klavierdeckel, das Pendel ist gelöst und steht 11 Grad ausgelenkt, das Gewicht 12 mm nach oben auf ein langsameres Tempo geschoben; die angeschlagene Gabel steht auf ihrem Stiel auf dem Klavierdeckel, der mitklingt; das Pult ist um 0,30 m auf eine Pultleiste in 1,10 m Höhe für stehendes Spiel ausgezogen."),
         "bones": PLAYED, "ground": "authored", "contacts": ["piano-feet", "stand-feet"], "thermal": binding("played"), "loads": played_loads()},
    ]


def clips():
    swing = lambda a: {"pendulum": {"angleDeg": a}}
    return [
        {"id": "carry", "title": T("Fold the stand and carry the kit off", "Pult falten und alles forttragen"),
         "description": T("In two seconds the stand is folded in the hand; then the other hand lifts the metronome 30 mm off the piano top and moves it level past the end of the piano before lowering it to elbow height, the fork is taken along the same way and set against the tube.",
                          "In zwei Sekunden wird das Pult in der Hand gefaltet; dann hebt die andere Hand das Metronom 30 mm vom Klavierdeckel und führt es waagrecht über das Klavierende hinaus, bevor sie es auf Ellbogenhöhe senkt; die Gabel wird ebenso mitgenommen und ans Rohr gelegt."),
         "durationS": 7, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2.0, "pose": "folded", "ease": "smooth"}, {"t": 3.0, "pose": "folded", "ease": "smooth"}, {"t": 4.6, "pose": "carried", "ease": "smooth", "bones": {"metro-lift": {"dy": 0.03}, "fork-lift": {"dy": 0.03}, "fork": {"angleDeg": 0}}}, {"t": 5.5, "pose": "carried", "ease": "smooth"}, {"t": 7.0, "pose": "carried", "ease": "smooth"}],
         "contacts": [{"anchor": "piano-feet", "fromS": 0, "toS": 7}, {"anchor": "stand-grip", "fromS": 0, "toS": 7}, {"anchor": "metronome-grip", "fromS": 3.0, "toS": 7}],
         "phases": [{"id": "fold", "fromS": 0, "toS": 2.0, "title": T("Stand folds", "Pult wird gefaltet")}, {"id": "reach", "fromS": 2.0, "toS": 3.0, "title": T("Reaching for the metronome", "Griff zum Metronom")},
                    {"id": "lift", "fromS": 3.0, "toS": 4.6, "title": T("Lifted and moved clear of the piano", "Angehoben und über das Klavierende geführt")}, {"id": "lower", "fromS": 4.6, "toS": 5.5, "title": T("Lowered to carrying height", "Auf Tragehöhe gesenkt")}, {"id": "carry", "fromS": 5.5, "toS": 7.0, "title": T("Carried", "Getragen")}],
         "events": [{"t": 2.0, "kind": "motion", "title": T("Stand folded", "Pult gefaltet"), "target": "desk"}, {"t": 3.0, "kind": "contact-on", "title": T("Hand takes the metronome", "Hand fasst das Metronom"), "target": "metronome-grip"}],
         "tracks": []},
        {"id": "tick", "title": T("Pendulum ticking at 80 beats per minute", "Pendel tickt mit 80 Schlägen pro Minute"),
         "description": T("The pendulum swings 11 degrees to each side and back in 1.5 seconds, one beat every 0.75 seconds; the escapement ticks as the rod passes the middle.",
                          "Das Pendel schwingt in 1,5 Sekunden 11 Grad nach jeder Seite und zurück, ein Schlag alle 0,75 Sekunden; die Hemmung tickt, wenn der Stab die Mitte durchläuft."),
         "durationS": 1.5, "fps": 25, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "played", "ease": "smooth", "bones": swing(SWING)}, {"t": 0.75, "pose": "played", "ease": "smooth", "bones": swing(-SWING)}, {"t": 1.5, "pose": "played", "ease": "smooth", "bones": swing(SWING)}],
         "contacts": [{"anchor": "piano-feet", "fromS": 0, "toS": 1.5}, {"anchor": "stand-feet", "fromS": 0, "toS": 1.5}],
         "phases": [{"id": "swing-out", "fromS": 0, "toS": 0.75, "title": T("Swing to the left", "Schwung nach links")}, {"id": "swing-back", "fromS": 0.75, "toS": 1.5, "title": T("Swing to the right", "Schwung nach rechts")}],
         "events": [{"t": 0.375, "kind": "motion", "title": T("Tick", "Tick"), "target": "pendulum"}, {"t": 1.125, "kind": "motion", "title": T("Tock", "Tack"), "target": "pendulum"}],
         "tracks": []},
    ]


PENS = {50: {"body": 0.25, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.35},
        100: {"body": 0.25, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.35},
        200: {"body": 0.25, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.25},
        500: {"body": 0.22, "detail": 0.22, "texture": 0.1, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
NO_HATCH = T("No hatch: the tones separate the black piano, the walnut metronome, the brass and the bright steel.", "Keine Schraffur: die Töne trennen das schwarze Klavier, das nussbaumfarbene Metronom, das Messing und den hellen Stahl.")

REP_DECISIONS = {
    50: {
        "silhouette": T("At 1:50 the piano is 29 x 24 mm on paper, the metronome on it 2.3 x 4.3 mm and the stand 21 mm high: the side elevation looks at the keyboard side with the pyramid on the top, the fork beside it and the desk of the stand seen from the player; the front elevation shows the piano end with its cheek, the leaning pyramid face and the desk leaning back 15 degrees; the plan shows the top with the square plinth and its chipped corner, the fork as a U and the tripod.",
                        "Bei 1:50 ist das Klavier 29 x 24 mm groß, das Metronom darauf 2,3 x 4,3 mm und das Pult 21 mm hoch: die Seitenansicht blickt auf die Tastenseite mit der Pyramide auf dem Deckel, der Gabel daneben und dem Pult aus Spielersicht; die Vorderansicht zeigt die Klavierwange, die geneigte Pyramidenfront und das 15 Grad zurückgelehnte Pult; der Grundriss zeigt den Deckel mit dem quadratischen Sockel und seiner abgestoßenen Ecke, die Gabel als U und das Dreibein."),
        "retained": T("Metronome: plinth with the chipped corner, two side walls, back wall, top block and cap of the pyramid, scale plate, pivot boss, pendulum rod, sliding weight, winding key with shaft and wing, the removable cover. Fork: stem and two tines. Stand: lower tube, leg hub, three legs, clamp collar with screw, upper tube, desk head, spine, two leaves with their ledges. Piano: sides with cheeks, top, upper and lower panel, fallboard, keybed, toe rail, back, bottom board, two front legs, two pedals.",
                      "Metronom: Sockel mit abgestoßener Ecke, zwei Seitenwände, Rückwand, Kopfstück und Spitze der Pyramide, Skala, Achslager, Pendelstab, Schiebegewicht, Aufzugsschlüssel mit Welle und Flügel, der abnehmbare Deckel. Gabel: Stiel und zwei Zinken. Pult: unteres Rohr, Beinnabe, drei Beine, Klemmring mit Schraube, oberes Rohr, Pultkopf, Mittelsteg, zwei Flügel mit ihren Leisten. Klavier: Seiten mit Wangen, Deckel, Ober- und Unterrahmen, Klappe, Spieltisch, Sockelleiste, Rückwand, Bodenbrett, zwei Vorderbeine, zwei Pedale."),
        "merged": T("The clockwork is not drawn apart from the scale plate that covers it; keys and action of the piano lie under the closed fallboard; frame, soundboard and strings are inside the closed case and only counted in its mass.",
                    "Das Uhrwerk ist nicht getrennt von der Skala gezeichnet, die es verdeckt; Tasten und Mechanik des Klaviers liegen unter der geschlossenen Klappe; Rahmen, Resonanzboden und Saiten liegen im geschlossenen Gehäuse und zählen nur zu seiner Masse."),
        "omitted": T("The lower pendulum bob inside the case, the bell, plastic end caps of the stand legs, rivets and wing nuts of the desk, castors and music desk of the piano.",
                     "Das untere Pendelgewicht im Gehäuse, die Glocke, Kunststoffkappen der Pultbeine, Nieten und Flügelmuttern des Pults, Rollen und Notenpult des Klaviers."),
        "thinElements": T("The pendulum rod of 2.4 mm keeps its gauge and is drawn with the 0.2 mm detail pen; the 1.2 mm sheet steel of the leaves, the 4 mm cover and the 5 mm walls keep their thickness; the winding key wing is drawn 8 mm thick instead of 3 mm; scale marks, panel frames, hinge line, desk slots and every trace of use are texture outlines.",
                          "Der Pendelstab von 2,4 mm behält seine Stärke und wird mit dem Detailstift 0,2 mm gezeichnet; das 1,2-mm-Stahlblech der Flügel, der 4-mm-Deckel und die 5-mm-Wände behalten ihre Dicke; der Flügel des Aufzugsschlüssels ist 8 statt 3 mm dick gezeichnet; Skalenstriche, Rahmenfüllungen, Scharnierlinie, Pultschlitze und alle Gebrauchsspuren sind Texturumrisse."),
        "hatching": NO_HATCH,
        "styles": T("Body pen 0.25 mm for outlines, detail pen 0.2 mm for the pendulum rod, texture pen 0.1 mm for inner lines and traces of use; each view has its own inner lines: panel frames, fallboard edge, scale marks, desk slots and rod wear in the side elevation, cheek and side moulding in the front elevation, hinge line, fallboard fold, worn top, chipped corner and worn ledges in the plan.",
                    "Körperstift 0,25 mm für Umrisse, Detailstift 0,2 mm für den Pendelstab, Texturstift 0,1 mm für Binnenlinien und Gebrauchsspuren; jede Ansicht hat eigene Binnenlinien: Rahmenfüllungen, Klappenkante, Skalenstriche, Pultschlitze und blanker Pendelstab in der Seitenansicht, Wange und Seitenprofil in der Vorderansicht, Scharnierlinie, Klappenfalz, matter Deckel, abgestoßene Ecke und blanke Leisten im Grundriss."),
        "overlays": T("Four thermal regions by material; the structural view draws the piano panels, the pyramid walls, the tubes, legs and the desk spine as members, plinth, hub, collar and desk head as joints and one mass mark per massive bone.",
                      "Vier thermische Regionen nach Material; die Tragwerksansicht zeigt Klavierplatten, Pyramidenwände, Rohre, Beine und Mittelsteg als Stäbe, Sockel, Nabe, Klemmring und Pultkopf als Gelenke und eine Massenmarke je massebehaftetem Knochen."),
    },
    100: {
        "silhouette": T("At 1:100 the piano is 14.5 x 12 mm on paper and the metronome 1.2 x 2.2 mm: the same three views with the pyramid as one solid body on its plinth under a pointed cap, the piano with one keyboard block and the stand with spine, leaves and ledges.",
                        "Bei 1:100 ist das Klavier 14,5 x 12 mm groß und das Metronom 1,2 x 2,2 mm: dieselben drei Ansichten mit der Pyramide als einem Körper auf ihrem Sockel unter spitzer Kappe, dem Klavier mit einem Tastenblock und dem Pult mit Mittelsteg, Flügeln und Leisten."),
        "retained": T("Plinth, pyramid, cap and the cover as a face; the fork as a flat outline; lower tube, hub, collar, three legs, upper tube, spine, two leaves with ledges; piano sides, top, upper panel, keyboard block, lower panel, back, bottom, legs and pedals.",
                      "Sockel, Pyramide, Kappe und der Deckel als Fläche; die Gabel als flacher Umriss; unteres Rohr, Nabe, Klemmring, drei Beine, oberes Rohr, Mittelsteg, zwei Flügel mit Leisten; Klavierseiten, Deckel, Oberrahmen, Tastenblock, Unterrahmen, Rückwand, Boden, Beine und Pedale."),
        "merged": T("Walls, top block and scale of the metronome are one solid pyramid; fallboard and keybed are one keyboard block; lower panel and toe rail one panel; desk head and spine one bar.",
                    "Wände, Kopfstück und Skala des Metronoms sind eine volle Pyramide; Klappe und Spieltisch sind ein Tastenblock; Unterrahmen und Sockelleiste eine Platte; Pultkopf und Mittelsteg ein Stab."),
        "omitted": T("Pendulum rod and weight (0.02 mm on paper), winding key, chipped corner, clamp screw and all traces of use.", "Pendelstab und Gewicht (0,02 mm auf Papier), Aufzugsschlüssel, abgestoßene Ecke, Klemmschraube und alle Gebrauchsspuren."),
        "thinElements": T("The upper tube of 13 mm and the legs of 10 mm keep their section as slender rods; the leaves stay 1.2 mm sheets; cover and fork are texture faces.", "Das obere Rohr von 13 mm und die Beine von 10 mm behalten als schlanke Stäbe ihren Querschnitt; die Flügel bleiben 1,2-mm-Bleche; Deckel und Gabel sind Texturflächen."),
        "hatching": NO_HATCH,
        "styles": T("Body pen 0.25 mm, texture pen 0.1 mm; one panel frame in the side elevation, the cheek line in the front elevation, the hinge line in the plan.", "Körperstift 0,25 mm, Texturstift 0,1 mm; eine Rahmenfüllung in der Seitenansicht, die Wangenlinie in der Vorderansicht, die Scharnierlinie im Grundriss."),
        "overlays": T("Every region keeps solids; members and joints as at 1:50 without the pyramid walls.", "Jede Region behält Körper; Stäbe und Gelenke wie bei 1:50 ohne die Pyramidenwände."),
    },
    200: {
        "silhouette": T("At 1:200 the piano is 7.3 x 6 mm on paper and the metronome a pyramid of 0.6 x 1.1 mm on its top; the stand is a mast on three legs with a leaning desk of two sheets.",
                        "Bei 1:200 ist das Klavier 7,3 x 6 mm groß und das Metronom eine Pyramide von 0,6 x 1,1 mm auf seinem Deckel; das Pult ist ein Mast auf drei Beinen mit einem geneigten Pult aus zwei Blechen."),
        "retained": T("The pyramid with its plinth step; the piano as sides, top, front, keyboard block, back and legs; the stand as lower tube, hub, three legs, upper tube, desk head and two leaves with ledges.",
                      "Die Pyramide mit Sockelstufe; das Klavier als Seiten, Deckel, Front, Tastenblock, Rückwand und Beine; das Pult als unteres Rohr, Nabe, drei Beine, oberes Rohr, Pultkopf und zwei Flügel mit Leisten."),
        "merged": T("Plinth, pyramid and cap are one body of three rings; upper and lower panel are one front of 30 mm; the leaves reach to the middle and take the spine in.", "Sockel, Pyramide und Kappe sind ein Körper aus drei Ringen; Ober- und Unterrahmen sind eine Front von 30 mm; die Flügel reichen bis zur Mitte und nehmen den Mittelsteg auf."),
        "omitted": T("Cover, pendulum, weight, key, tuning fork (0.6 mm long on paper), clamp collar; the pedals remain as one brass face.", "Deckel, Pendel, Gewicht, Schlüssel, Stimmgabel (0,6 mm lang auf Papier), Klemmring; die Pedale bleiben als eine Messingfläche."),
        "thinElements": T("Tubes and legs keep their true section as slender rods and are carried by the 0.25 mm body pen; the leaves stay sheets.", "Rohre und Beine behalten als schlanke Stäbe ihren wahren Querschnitt und werden vom Körperstift 0,25 mm getragen; die Flügel bleiben Bleche."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body pen 0.25 mm, texture pen 0.1 mm for the hinge line in the plan and the pedal face in the side elevation.", "Körperstift 0,25 mm, Texturstift 0,1 mm für die Scharnierlinie im Grundriss und die Pedalfläche in der Seitenansicht."),
        "overlays": T("Every region keeps a solid or a face; members are the bodies of this scale.", "Jede Region behält einen Körper oder eine Fläche; Stäbe sind die Körper dieses Maßstabs."),
    },
    500: {
        "silhouette": T("At 1:500 the piano is 2.9 x 2.4 mm on paper: a dark case with its keyboard step, a small pyramid on the top and beside it a mast with three legs and a leaning desk.",
                        "Bei 1:500 ist das Klavier 2,9 x 2,4 mm groß: ein dunkles Gehäuse mit Tastenstufe, eine kleine Pyramide auf dem Deckel und daneben ein Mast mit drei Beinen und einem geneigten Pult."),
        "retained": T("Overall 2.11 x 1.43 x 0.58 m; piano case with keyboard block and legs, the pyramid, the stand as two tubes, three legs, a ledge bar and two leaf sheets.", "Gesamt 2,11 x 1,43 x 0,58 m; Klaviergehäuse mit Tastenblock und Beinen, die Pyramide, das Pult als zwei Rohre, drei Beine, eine Leiste und zwei Flügelbleche."),
        "merged": T("Widened to the 75 mm feature and stated: piano sides, top, front and back from 20 to 30 mm to 75 mm, the front legs from 50 to 75 mm; the metronome keeps its true 115 mm base and is drawn as one pyramid with a top of 40 mm instead of 22 mm; the two leaves reach the middle and the ledges are one bar of 12 mm.",
                    "Auf das Merkmal von 75 mm verbreitert und benannt: Klavierseiten, Deckel, Front und Rückwand von 20 bis 30 mm auf 75 mm, die Vorderbeine von 50 auf 75 mm; das Metronom behält seine wahre Grundfläche von 115 mm und ist als eine Pyramide mit 40 statt 22 mm Kopfbreite gezeichnet; die beiden Flügel reichen bis zur Mitte und die Leisten sind ein Stab von 12 mm."),
        "omitted": T("Cover, pendulum, key, fork, hub, collar and the ledges of the leaves; the pedals remain as one brass face.", "Deckel, Pendel, Schlüssel, Gabel, Nabe, Klemmring und die Leisten der Flügel; die Pedale bleiben als eine Messingfläche."),
        "thinElements": T("Tubes and legs are slender rods at their true section, carried by the body pen of 0.22 mm to 1:1000; the leaves are sheets.", "Rohre und Beine sind schlanke Stäbe mit wahrem Querschnitt, vom Körperstift 0,22 mm bis 1:1000 getragen; die Flügel sind Bleche."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body pen 0.22 mm, texture pen 0.1 mm.", "Körperstift 0,22 mm, Texturstift 0,1 mm."),
        "overlays": T("Every region keeps one solid or face; members are the widened bodies.", "Jede Region behält einen Körper oder eine Fläche; Stäbe sind die verbreiterten Körper."),
    },
}

VOL_DECISIONS = {
    50: [T("Body for the 7.5 mm feature. Metronome 115 x 115 x 215 mm: a plinth of 15 mm with one corner chipped off by 14 mm, the pyramid as two side walls and a back wall of 5 mm leaning 9.5 degrees, a top block and a pointed cap as polyhedra, so the niche behind the 4 mm cover is hollow; in it the brass scale plate, the pendulum rod of 2.4 mm as a slender capsule 112 mm long on its pivot 48 mm above the base and the sliding weight; the winding key on the right wall. The tuning fork 120 mm long with a stem of 6 mm and two tines 5 x 6 mm.",
           "Körper für das Merkmal von 7,5 mm. Metronom 115 x 115 x 215 mm: ein 15-mm-Sockel mit einer um 14 mm abgestoßenen Ecke, die Pyramide als zwei Seitenwände und eine Rückwand von 5 mm mit 9,5 Grad Neigung, ein Kopfstück und eine spitze Kappe als Polyeder, die Nische hinter dem 4-mm-Deckel ist also hohl; darin die Messingskala, der Pendelstab von 2,4 mm als schlanke Kapsel von 112 mm Länge an seiner Achse 48 mm über dem Boden und das Schiebegewicht; der Aufzugsschlüssel an der rechten Wand. Die Stimmgabel 120 mm lang mit 6-mm-Stiel und zwei Zinken 5 x 6 mm."),
         T("Stand: lower tube 19 mm from 0.085 to 0.62 m, hub of 42 mm, three legs of 10 mm tube 268 mm long at 0, 120 and 240 degrees reaching a foot circle of 0.27 m, clamp collar with screw, upper tube 13 mm, desk head, spine 28 x 8 mm and two leaves of 1.2 mm sheet 235 x 250 mm with ledges of 35 mm. Piano 1.45 x 1.21 x 0.58 m as closed panels: sides of 30 mm with cheeks, top of 25 mm, panels and back of 20 mm, the fallboard as a wedge over the keybed, toe rail, bottom board, two front legs 50 x 50 mm and two brass pedals. Traces of use as texture sheets: the matt patch on the piano top and the worn key slip.",
           "Pult: unteres Rohr 19 mm von 0,085 bis 0,62 m, Nabe von 42 mm, drei Beine aus 10-mm-Rohr von 268 mm Länge bei 0, 120 und 240 Grad auf einem Fußkreis von 0,27 m, Klemmring mit Schraube, oberes Rohr 13 mm, Pultkopf, Mittelsteg 28 x 8 mm und zwei Flügel aus 1,2-mm-Blech 235 x 250 mm mit Leisten von 35 mm. Klavier 1,45 x 1,21 x 0,58 m als geschlossene Platten: Seiten von 30 mm mit Wangen, Deckel von 25 mm, Rahmen und Rückwand von 20 mm, die Klappe als Keil über dem Spieltisch, Sockelleiste, Bodenbrett, zwei Vorderbeine 50 x 50 mm und zwei Messingpedale. Gebrauchsspuren als Texturflächen: die matte Stelle auf dem Klavierdeckel und die abgegriffene Schlossleiste."),
         T("Thermal: every region by reference to its body solids. Structure: piano panels, pyramid walls, tubes, legs and spine as members; plinth, hub, collar and desk head as joints; one mass mark per massive bone.",
           "Thermik: jede Region über Verweise auf ihre Körper. Tragwerk: Klavierplatten, Pyramidenwände, Rohre, Beine und Mittelsteg als Stäbe; Sockel, Nabe, Klemmring und Pultkopf als Gelenke; eine Massenmarke je massebehaftetem Knochen.")],
    100: [T("Body for the 15 mm feature, drawn anew: the metronome as plinth, one solid pyramid and a cap, the cover as a texture face on its own bone; the fork as a texture face; the stand with a hub of 44 mm, collar, spine of 16 mm that takes the head in, leaves and ledges as sheets, the upper tube and the legs as slender rods; the piano with one keyboard block for fallboard and keybed, one lower panel down to the floor and pedals of 17 mm.",
            "Körper für das Merkmal von 15 mm, neu gezeichnet: das Metronom als Sockel, eine volle Pyramide und eine Kappe, der Deckel als Texturfläche an seinem eigenen Knochen; die Gabel als Texturfläche; das Pult mit einer Nabe von 44 mm, Klemmring, einem Mittelsteg von 16 mm, der den Kopf aufnimmt, Flügeln und Leisten als Blechen, oberem Rohr und Beinen als schlanken Stäben; das Klavier mit einem Tastenblock für Klappe und Spieltisch, einem Unterrahmen bis zum Boden und Pedalen von 17 mm."),
          T("Thermal by reference; structure as at 1:50 with the solid pyramid as the member of the metronome.", "Thermik über Verweise; Tragwerk wie bei 1:50 mit der vollen Pyramide als Stab des Metronoms.")],
    200: [T("Body for the 30 mm feature: the metronome as one polyhedron of three rings (plinth step and pyramid); the piano as sides, a top and a front and back of 30 mm, the keyboard block and legs; the stand as slender tubes and legs at their true section, a hub, a desk head of 30 mm and two leaves that reach the middle; the pedals as one brass texture face.",
            "Körper für das Merkmal von 30 mm: das Metronom als ein Polyeder aus drei Ringen (Sockelstufe und Pyramide); das Klavier als Seiten, Deckel, Front und Rückwand von 30 mm, Tastenblock und Beine; das Pult als schlanke Rohre und Beine mit wahrem Querschnitt, einer Nabe, einem Pultkopf von 30 mm und zwei Flügeln bis zur Mitte; die Pedale als eine Messingtexturfläche."),
          T("Thermal by reference, every region keeps a solid or face; structure: the bodies as members with the hub as joint.", "Thermik über Verweise, jede Region behält einen Körper oder eine Fläche; Tragwerk: die Körper als Stäbe mit der Nabe als Gelenk.")],
    500: [T("Body for the 75 mm feature, widened and stated: piano sides, top, front and back 75 mm (true 20 to 30), front legs 75 x 75 mm (true 50); the metronome as one pyramid 115 mm at the base and 40 mm at the top (true 22); the stand as two slender tubes, three slender legs, a slender ledge bar and two leaf sheets; a bottom board of 75 mm closes the case; the pedals as one brass texture face.",
            "Körper für das Merkmal von 75 mm, verbreitert und benannt: Klavierseiten, Deckel, Front und Rückwand 75 mm (wahr 20 bis 30), Vorderbeine 75 x 75 mm (wahr 50); das Metronom als eine Pyramide von 115 mm am Fuß und 40 mm am Kopf (wahr 22); das Pult als zwei schlanke Rohre, drei schlanke Beine, eine schlanke Leiste und zwei Flügelbleche; ein Bodenbrett von 75 mm schließt das Gehäuse; die Pedale als eine Messingtexturfläche."),
          T("Thermal by reference; structure: the widened bodies as members and one mass mark per massive bone.", "Thermik über Verweise; Tragwerk: die verbreiterten Körper als Stäbe und eine Massenmarke je massebehaftetem Knochen.")],
}

TAG_TITLES = json.loads((HERE.parent.parent / "tags.json").read_text())
NEW_TAGS = {"metronome": T("metronome", "Metronom"), "tuning-fork": T("tuning fork", "Stimmgabel"), "music-stand": T("music stand", "Notenpult"), "clockwork": T("clockwork", "Uhrwerk"), "practice": T("practice", "Üben"), "walnut": T("walnut", "Nussbaum")}
TAGS = ["used", "instrument", "music", "second-hand", "keyboard", "metronome", "tuning-fork", "music-stand", "pendulum", "clockwork", "mechanical", "folding", "practice", "upright-piano", "piano", "beech", "walnut", "brass", "steel", "sheet-steel", "object"]


def representation(s, parts):
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": [], "geometry": {view: shapes_of(parts, view) for view in ("elevation", "front", "plan")}, "decisions": REP_DECISIONS[s]}


def volume(s, parts):
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in parts if not p.only2d], "thermal": thermal_list(parts), "structure": structure_list(s, parts), "decisions": VOL_DECISIONS[s]}


def document():
    parts = {s: all_parts(s) for s in (50, 100, 200, 500)}
    lo, hi = bbox(parts[50])
    dims = {"heightM": round(PT + M_H, 3), "widthM": round(SX + FOOT_R + LEG_R + HW + 0.01, 3), "depthM": round(hi[2] - lo[2], 3), "massKg": round(sum(MASS.values()), 3)}
    asset = {
        "id": "used-metronome-and-tuner-kit", "category": "objects",
        "title": T("Used Pyramid Metronome", "Gebrauchtes Pyramidenmetronom"),
        "summary": T("A second-hand mechanical pyramid metronome, 115 x 115 x 215 mm, on the top of an upright piano 1.45 m wide and 1.21 m high, with an a' 440 Hz tuning fork beside it and a folding music stand of steel tube and sheet next to the piano: the plating of the pendulum rod is rubbed bright where the weight slides, one corner of the plinth is chipped, the piano top is rubbed matt where the metronome stands and the ledges of the stand are worn. The cover comes off and the pendulum ticks at 80 beats per minute; the stand is raised for playing or folded and carried with the metronome.",
                     "Ein gebrauchtes mechanisches Pyramidenmetronom, 115 x 115 x 215 mm, auf dem Deckel eines 1,45 m breiten und 1,21 m hohen Klaviers, daneben eine Stimmgabel a' 440 Hz und neben dem Klavier ein Klappnotenpult aus Stahlrohr und Blech: die Vernickelung des Pendelstabs ist blank gerieben, wo das Gewicht gleitet, eine Ecke des Sockels ist abgestoßen, der Klavierdeckel ist matt gerieben, wo das Metronom steht, und die Leisten des Pults sind abgegriffen. Der Deckel wird abgenommen und das Pendel tickt mit 80 Schlägen pro Minute; das Pult wird zum Spielen ausgezogen oder gefaltet und mit dem Metronom getragen."),
        "tags": [{"id": t, "title": NEW_TAGS.get(t) or TAG_TITLES[t]} for t in TAGS],
        "provenance": {"author": "Semio staffage content (used and reclaimed completion, row 52)", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES,
                       "notes": T("Type reference: a clockwork pyramid metronome after Maelzel in a wooden case without bell, a steel tuning fork, a light folding music stand with a two-leaf sheet desk and a tripod that folds up along the tube, and a plain upright piano as the furniture they are used at (no maker, no label text). The metronome and stand dimensions follow the summaries of a web search for retailer listings; masses, the fork, the piano and all loads are authored estimates; nothing is measured. The piano is a closed case whose frame, soundboard and strings are only counted in its mass. " + GENERAL,
                                  "Typreferenz: ein Uhrwerk-Pyramidenmetronom nach Mälzel im Holzgehäuse ohne Glocke, eine Stimmgabel aus Stahl, ein leichtes Klappnotenpult mit zweiflügeligem Blechpult und einem am Rohr hochklappenden Dreibein sowie ein schlichtes Klavier als das Möbel, an dem sie benutzt werden (ohne Hersteller, ohne Zetteltext). Die Maße von Metronom und Pult folgen den Zusammenfassungen einer Websuche nach Händlerangeboten; Massen, Gabel, Klavier und alle Lasten sind Schätzungen; nichts ist gemessen. Das Klavier ist ein geschlossenes Gehäuse, dessen Rahmen, Resonanzboden und Saiten nur in seiner Masse zählen. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")},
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
            "assumptions": [T("A clockwork metronome, a tuning fork, a music stand and an acoustic piano in a heated room: every surface is passive and nothing draws power (passive, 0 W); the spring of the metronome stores about 1 J, which is neglected.",
                              "Ein Uhrwerkmetronom, eine Stimmgabel, ein Notenpult und ein akustisches Klavier in einem beheizten Raum: jede Fläche ist passiv, nichts nimmt Leistung auf (passiv, 0 W); die Feder des Metronoms speichert etwa 1 J, das vernachlässigt wird."),
                            T("With the cover on, half of the brass (scale plate and weight) lies in the closed niche and is counted as not exposed. Carried, the hand (32 degrees C) covers 30 percent of the metronome case and a tenth of the steel of the folded stand; played, the fingers hold the fork stem.",
                              "Mit aufgesetztem Deckel liegt die Hälfte des Messings (Skala und Gewicht) in der geschlossenen Nische und zählt als nicht ausgesetzt. Getragen bedeckt die Hand (32 Grad C) 30 Prozent des Metronomgehäuses und ein Zehntel des Stahls des gefalteten Pults; beim Spiel halten die Finger den Gabelstiel."),
                            T("Aged surfaces: tarnished brass emits about 0.22 instead of 0.05 when polished, dulled nickel plating 0.25 instead of about 0.1, lacquer rubbed matt slightly more than polished lacquer (authored estimates after Incropera).",
                              "Gealterte Flächen: angelaufenes Messing strahlt etwa 0,22 statt 0,05 poliert ab, stumpfe Vernickelung 0,25 statt etwa 0,1, matt geriebener Lack etwas mehr als polierter (Schätzungen nach Incropera).")],
        },
        "structure": {"gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
                      "assumptions": [T("Stored, the piano (210 kg with the 0.5 kg metronome and fork on its top) stands on its case and front legs, the stand (1.3 kg) on its three feet. Folded, the hand holds the stand by its lower tube (pin). Carried, one hand takes the 0.5 kg metronome and the other the 1.3 kg stand.",
                                        "Gelagert steht das Klavier (210 kg mit dem 0,5 kg schweren Metronom samt Gabel auf dem Deckel) auf Gehäuse und Vorderbeinen, das Pult (1,3 kg) auf seinen drei Füßen. Gefaltet hält die Hand das Pult am unteren Rohr (Gelenk). Getragen nimmt eine Hand das 0,5 kg schwere Metronom und die andere das 1,3 kg schwere Pult."),
                                      T("Played, a music book of 0.4 kg loads the ledge with 4 N and the fingers press the sounding fork on the piano top with 2 N; the escapement forces of the metronome are internal and below 0.1 N.",
                                        "Beim Spiel belastet ein Notenheft von 0,4 kg die Leiste mit 4 N, die Finger drücken die klingende Gabel mit 2 N auf den Klavierdeckel; die Hemmungskräfte des Metronoms sind innere Kräfte unter 0,1 N."),
                                      T("The string tension of the piano (about 180 kN on its iron frame) is self-equilibrated inside the closed case and not modelled; the solver takes the asset as one rigid body, so the split between the piano and the stand follows its equal-stiffness assumption.",
                                        "Der Saitenzug des Klaviers (etwa 180 kN auf dem Gussrahmen) ist im geschlossenen Gehäuse in sich ausgeglichen und nicht modelliert; der Löser behandelt das Objekt als einen starren Körper, die Aufteilung zwischen Klavier und Pult folgt daher seiner Annahme gleicher Steifigkeit.")],
                      "clinical": False},
        "volumes": {str(s): volume(s, parts[s]) for s in (50, 100, 200, 500)},
        "presentation": {"defaultPose": "stored", "defaultClip": "tick", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


if __name__ == "__main__":
    doc = document()
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n")
    counts = {s: tuple(len(doc["asset"]["volumes"][s][k]) for k in ("body", "thermal", "structure")) for s in ("50", "100", "200", "500")}
    print(f"[DEBUG] wrote {HERE / '🔣️.json'} dims {doc['asset']['dimensions']} counts {counts}")
