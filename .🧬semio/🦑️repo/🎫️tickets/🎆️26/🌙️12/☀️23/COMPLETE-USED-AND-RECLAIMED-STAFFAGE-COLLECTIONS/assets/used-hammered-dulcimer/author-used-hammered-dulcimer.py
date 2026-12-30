"""🔨️ The authoritative chisel of the asset `used-hammered-dulcimer`: states every hand-chosen number of the used trapezoid hammered dulcimer, its two hammers and its folding scissor stand, and writes `🔣️.json` next to this file.

Run: `python3 author-used-hammered-dulcimer.py [areas.json]` (the optional file maps thermal region ids to the 1:50 outer areas measured by the validator).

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
            if kind == "body":
                shape = {"id": sid, "bone": self.bone, "role": self.role, "z": 0, "filled": self.filled, "tone": self.tone}
                if self.region:
                    shape["region"] = self.region
                shape["material"] = self.material
                shape.update({"kind": "body", "of": list(g["of"])})
                out.append(shape)
                continue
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
    """🎚️ A part with its painting rank and the views that draw it (None: every view)."""

    def __init__(self, pid, bone, material, kind, geo, region=None, rank=5.0, views=None, front=None, plan=None, **kw):
        super().__init__(pid, bone, material, kind, geo, region, **kw)
        self.rank = rank
        self.views = views
        self.front = front
        self.plan = plan

    def rank_in(self, view):
        own = {"front": self.front, "plan": self.plan}.get(view)
        return self.rank if own is None else own


HERE = pathlib.Path(__file__).parent
AREAS = json.loads(pathlib.Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {}
T = lambda en, de: {"en": en, "de": de}
TX = {"role": "texture", "flags": {"texture": True}, "filled": False}
SL = {"flags": {"slender": True}}
SH = {"flags": {"sheet": True}}
C = lambda deg: math.cos(deg * DEG)
S = lambda deg: math.sin(deg * DEG)

L, LS, D, BH = 1.05, 0.49, 0.45, 0.080
HD = D / 2
INSET = (L - LS) / 2
RAIL, BLOCK, PLY = 0.022, 0.070, 0.006
SB0, SB1 = 0.072, 0.078
SIDE_V, BRIDGE_V = 0.092, 0.104
STR_R = 0.0004
TILT = 15.0
NEAR_Y = 0.86
YC = NEAR_Y + HD * S(TILT)
DOWEL_R, STRETCH_R, STRAP_T, STRAP_W = 0.016, 0.012, 0.002, 0.045
WA, WB = -0.155, 0.155
HALF = (WB - WA) / 2
LEG_T, LEG_W = 0.022, 0.040
UA, UB = 0.270, 0.248
FOOT_Z = 0.30
STRETCH_V = -0.42
STRING_N = 120.0
STRINGS = 62
STRING_T = STRING_N * STRINGS
WH0 = -HD - 0.010
HAMMER_U = {"l": 0.452, "r": 0.495}
HAMMER_V = {"l": 0.1049, "r": 0.1036}
HEAD_W = 0.266
LIFT = 0.055
STRIKE = round(math.degrees(math.asin(-LIFT / HEAD_W)), 2)
RAISED = 6.0
HAND_Y = 0.75
SIDE_X = 1.15
PACK_Y = 0.040
HANG_V, HANG_SWAY = 0.116, 0.290
RACK_U, RACK_V, RACK_W = (0.4355, 0.5115), (SB1, 0.1275), -HD + 0.028
SLOT_V, SLOT_HALF = (0.1045, 0.1175), 0.0065


def edge_l(w):
    return INSET * (w + HD) / D


def edge_r(w):
    return L - edge_l(w)


def span_l(w):
    return edge_l(w) + BLOCK


def span_r(w):
    return L - span_l(w)


def at(frac, w):
    return span_l(w) + frac * (span_r(w) - span_l(w))


def strip(f0, f1, w0, w1, fn0=None, fn1=None):
    a = fn0 or (lambda w: f0)
    b = fn1 or (lambda w: f1)
    return [(a(w0), w0), (b(w0), w0), (b(w1), w1), (a(w1), w1)]


def dul_world(v, w):
    return [0.0, YC + v * C(TILT) + w * S(TILT), -v * S(TILT) + w * C(TILT)]


CA = dul_world(-(DOWEL_R + STRAP_T), WA)
CB = dul_world(-(DOWEL_R + STRAP_T), WB)
FA, FB = [0.0, 0.0, FOOT_Z], [0.0, 0.0, -FOOT_Z]


def cross_point():
    ay, az = CA[1] - FA[1], CA[2] - FA[2]
    by, bz = CB[1] - FB[1], CB[2] - FB[2]
    det = ay * (-bz) - (-by) * az
    ry, rz = FB[1] - FA[1], FB[2] - FA[2]
    t = (ry * (-bz) - (-by) * rz) / det
    return [0.0, FA[1] + t * ay, FA[2] + t * az]


PIVOT = cross_point()
TA = math.degrees(math.atan2(-(CA[2] - FA[2]), CA[1] - FA[1]))
TB = math.degrees(math.atan2(-(CB[2] - FB[2]), CB[1] - FB[1]))
DA = math.dist(CA, PIVOT)
DB = math.dist(CB, PIVOT)

IDENTITY = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
REST = {
    "floor": (None, 0, 0, 0, placement()),
    "stand": ("floor", 0, PIVOT[1], PIVOT[2], placement()),
    "frame-a": ("stand", 0, 0, 0, placement(twist=TA)),
    "frame-b": ("stand", 0, 0, 0, placement(twist=TB)),
    "strap-a": ("frame-a", 0, DA, 0, placement(twist=TILT - TA)),
    "strap-b": ("frame-b", 0, DB, 0, placement(twist=TILT - TB)),
    "dulcimer-slide": ("floor", -L / 2, YC, 0, placement()),
    "dulcimer-lift": ("dulcimer-slide", 0, 0, 0, placement()),
    "dulcimer": ("dulcimer-lift", 0, 0, 0, placement(twist=TILT)),
    "hammer-l-lift": ("dulcimer", HAMMER_U["l"], HAMMER_V["l"], WH0, placement()),
    "hammer-l": ("hammer-l-lift", 0, 0, 0, placement()),
    "hammer-r-lift": ("dulcimer", HAMMER_U["r"], HAMMER_V["r"], WH0, placement()),
    "hammer-r": ("hammer-r-lift", 0, 0, 0, placement()),
}
PRISMATIC = {"stand": 90, "dulcimer-slide": 0, "dulcimer-lift": 90, "hammer-l-lift": 90, "hammer-r-lift": 90}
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
            out[bone] = Frame([x, y, z], mat_mul(rest, r_off))
        else:
            out[bone] = compose(out[parent], x, y, z + off.get("dz", 0), rest, r_off, d)
    return out


F0 = frames()
MASS = {"frame-a": (1.75, "authored-estimate"), "frame-b": (1.80, "authored-estimate"), "dulcimer": (6.8, "literature")}
COM = {"frame-a": (0.0, -0.12), "frame-b": (0.0, -0.10), "dulcimer": (L / 2, 0.045)}
MARK = {"frame-a": (UA, 0.0, 0.0), "frame-b": (-UB, 0.0, 0.0), "dulcimer": (L / 2, 0.040, -HD + RAIL / 2)}
MASS_MATERIAL = {"frame-a": "beech-oiled", "frame-b": "beech-oiled", "dulcimer": "maple-lacquered"}

Y_CARRY = HAND_Y - (HD + 0.027)
PLAYED = {"hammer-l-lift": {"dy": LIFT}, "hammer-l": {"twistDeg": STRIKE}, "hammer-r-lift": {"dy": LIFT}, "hammer-r": {"twistDeg": RAISED}}
HUNG = {bone: off for side in ("l", "r") for bone, off in ((f"hammer-{side}-lift", {"dy": round(HANG_V - HAMMER_V[side], 4), "dz": HANG_SWAY}), (f"hammer-{side}", {"twistDeg": 180}))}
CARRY = {"dulcimer-slide": {"dx": SIDE_X}, "dulcimer-lift": {"dy": round(Y_CARRY - YC, 4)}, "dulcimer": {"twistDeg": -90 - TILT}, **HUNG}
FOLD_A, FOLD_B = round(-90 - TA, 3), round(-90 - TB, 3)
STRAP_A_FOLD = round(((180 - (-90 + TILT - TA)) + 180) % 360 - 180, 3)
STRAP_B_FOLD = round(0 - (-90 + TILT - TB), 3)
PACKED = {"stand": {"dy": round(LEG_W / 2 - PIVOT[1], 4)}, "frame-a": {"twistDeg": FOLD_A}, "frame-b": {"twistDeg": FOLD_B}, "strap-a": {"twistDeg": STRAP_A_FOLD}, "strap-b": {"twistDeg": STRAP_B_FOLD},
          "dulcimer-lift": {"dy": round(PACK_Y - YC, 4)}, "dulcimer": {"twistDeg": -TILT}}

O0, O1, O2, O3 = (0.0, -HD), (L, -HD), (L - INSET, HD), (INSET, HD)
CH = 0.020
O1A, O1B = (L - 0.030, -HD), (edge_r(-HD + CH), -HD + CH)
WI0, WI1 = -HD + RAIL, HD - RAIL
I0, I1, I2, I3 = (span_l(WI0), WI0), (span_r(WI0), WI0), (span_r(WI1), WI1), (span_l(WI1), WI1)
INNER = [I0, I1, I2, I3]
HOLES = [(0.335, -0.02), (0.60, -0.02)]
HOLE_R = 0.035
TREBLE_W = [round(-0.18 + 0.024 * k, 4) for k in range(16)]
BASS_W = [round(-0.168 + 0.024 * k, 4) for k in range(15)]
F_TREBLE, F_BASS = 0.40, 0.80


def frame_cells(outer):
    if len(outer) == 5:
        o0, o1a, o1b, o2, o3 = outer
        cells = [("near", [o0, o1a, I1, I0]), ("right", [o1a, o1b, o2, I2, I1])]
    else:
        o0, o1, o2, o3 = outer
        cells = [("near", [o0, o1, I1, I0]), ("right", [o1, o2, I2, I1])]
    return cells + [("far", [o2, o3, I3, I2]), ("left", [o3, o0, I0, I3])]


def leg_profile(twist, top, w0=-LEG_W / 2, w1=LEG_W / 2):
    vb = lambda w: (-PIVOT[1] - w * S(twist)) / C(twist)
    return [(vb(w0), w0), (top, w0), (top, w1), (vb(w1), w1)]


def strings_50():
    out = []
    sv, bv = SIDE_V + STR_R, BRIDGE_V + STR_R

    def pair(name, k, w, frac):
        for j, dw in enumerate((-0.0015, 0.0015)):
            ww = round(w + dw, 4)
            pts3 = [[span_l(ww), sv, ww], [at(frac, ww), bv, ww], [span_r(ww), sv, ww]]
            for n, (p0, p1) in enumerate(zip(pts3, pts3[1:])):
                drawn = j == 0 and (name == "treble" or k % 2 == 0)
                out.append(Q(f"{name}-{k + 1}-{'ab'[j]}-{'lr'[n]}", "dulcimer", "string-steel", "capsule", {"p0": p0, "p1": p1, "r": STR_R}, "strings", rank=6.0, views=None if name == "treble" and k % 4 == 0 else ("plan",), role="detail", tone=0.8, two_d=None if drawn else [], **SL))
    for k, w in enumerate(TREBLE_W):
        pair("treble", k, w, F_TREBLE)
    for k, w in enumerate(BASS_W):
        pair("bass", k, w, F_BASS)
    return out


def strings_typified(s):
    views = ("elevation", "plan")
    r, treble, bass = {100: (0.0015, [-0.18 + 0.048 * k for k in range(8)], [-0.156 + 0.048 * k for k in range(7)]), 200: (0.002, [-0.165, -0.065, 0.035, 0.135], [-0.115, -0.015, 0.085])}[s]
    out = []
    for name, ws, frac in (("treble", treble, F_TREBLE), ("bass", bass, F_BASS)):
        for k, w in enumerate(ws):
            w = round(w, 4)
            pts3 = [[span_l(w), BH + r, w], [at(frac, w), BRIDGE_V + 0.001 - r, w], [span_r(w), BH + r, w]]
            for n, (p0, p1) in enumerate(zip(pts3, pts3[1:])):
                out.append(Q(f"{name}-{k + 1}-{'lr'[n]}", "dulcimer", "string-steel", "capsule", {"p0": p0, "p1": p1, "r": r}, "strings", rank=6.0, views=("plan",) if k % 4 else views, role="detail", tone=0.8, two_d=None if name == "treble" else [], **SL))
    return out


def rack(s):
    u0, u1 = RACK_U
    v0, v1 = RACK_V
    w0, w1 = {50: (RACK_W, RACK_W + 0.012), 100: (RACK_W, RACK_W + 0.015), 200: (RACK_W - 0.008, RACK_W + 0.022)}[s]
    slots = [rect(HAMMER_U[k] - SLOT_HALF, HAMMER_U[k] + SLOT_HALF, *SLOT_V) for k in ("l", "r")]
    if s == 50:
        l, r = HAMMER_U["l"], HAMMER_U["r"]
        cells = [("sill", u0, u1, v0, SLOT_V[0]), ("post-l", u0, l - SLOT_HALF, *SLOT_V), ("post-m", l + SLOT_HALF, r - SLOT_HALF, *SLOT_V), ("post-r", r + SLOT_HALF, u1, *SLOT_V), ("cap", u0, u1, SLOT_V[1], v1)]
    else:
        cells = [("block", u0, u1, v0, v1)]
    two_d = [("pv", {"profile": rect(a, b, w0, w1), "v0": c, "v1": d}, f"hammer-rack-{n}") for n, a, b, c, d in cells]
    return Q("hammer-rack", "dulcimer", "maple-lacquered", "ring_xy", {"outer": rect(u0, u1, v0, v1), "holes": slots, "w0": w0, "w1": w1}, "frame", rank=6.8, tone=0.3, two_d=two_d)


def bridge(frac, w0, w1, half):
    return [(at(frac, w0) - half, w0), (at(frac, w0) + half, w0), (at(frac, w1) + half, w1), (at(frac, w1) - half, w1)]


def dulcimer_parts(s):
    b = "dulcimer"
    parts = []
    add = parts.append
    if s == 500:
        add(Q("dulcimer-plate", b, "maple-lacquered", "pv", {"profile": [O0, O1, O2, O3], "v0": 0.0, "v1": 0.105}, "frame", rank=2.0, tone=0.36))
        add(Q("soundboard-face", b, "birch-top-aged", "pv", {"profile": [(0.11, -0.16), (0.91, -0.16), (0.66, 0.16), (0.31, 0.16)], "v0": 0.105, "v1": 0.106}, "soundboard", rank=3.0, tone=0.72, **TX))
        add(Q("treble-bridge-face", b, "maple-bridge", "pv", {"profile": bridge(F_TREBLE, -0.14, 0.10, 0.0375), "v0": 0.106, "v1": 0.107}, "bridges", rank=6.5, tone=0.24, **TX))
        add(Q("bass-bridge-face", b, "maple-bridge", "pv", {"profile": bridge(0.76, -0.14, 0.10, 0.0375), "v0": 0.106, "v1": 0.107}, "bridges", rank=6.5, tone=0.24, **TX))
        add(Q("worn-face", b, "bare-worn", "pv", {"profile": bridge(F_TREBLE - 0.115, -0.10, 0.06, 0.015), "v0": 0.106, "v1": 0.107}, "worn-soundboard", rank=6.4, views=("elevation",), tone=0.88, **TX))
        for i, w in enumerate((-0.10, -0.02, 0.06)):
            add(Q(f"string-face-{i + 1}", b, "string-steel", "pv", {"profile": rect(edge_l(w) + 0.09, edge_r(w) - 0.12, w - 0.002, w + 0.002), "v0": 0.107, "v1": 0.108}, "strings", rank=6.6, views=("elevation", "plan"), tone=0.8, two_d=None if i == 1 else [], **TX))
        for side, u in (("l", 0.535), ("r", 0.595)):
            stick = [(u - 0.006, -0.12), (u + 0.006, -0.12), (u + 0.006, 0.065), (u + 0.013, 0.065), (u + 0.013, 0.10), (u - 0.013, 0.10), (u - 0.013, 0.065), (u - 0.006, 0.065)]
            add(Q(f"hammer-face-{side}", b, "maple-hammer", "pv", {"profile": stick, "v0": 0.108, "v1": 0.109}, "hammers", rank=6.7, views=("elevation",), tone=0.74, two_d=None if side == "l" else [], **TX))
        add(Q("pins-face", b, "nickel-steel", "pv", {"profile": strip(0, 0, -0.19, 0.19, lambda w: edge_r(w) - 0.085, lambda w: edge_r(w) - 0.01), "v0": 0.105, "v1": 0.106}, "pins", rank=4.0, tone=0.66, **TX))
        add(Q("back-face", b, "birch-plywood", "pv", {"profile": rect(0.47, 0.75, -0.10, 0.10), "v0": -0.001, "v1": 0.0}, "back", rank=1.0, tone=0.5, **TX))
        add(Q("straps-face", b, "cotton-webbing", "pv", {"profile": rect(0.37, 0.445, WA, WB), "v0": -0.002, "v1": -0.001}, "stand-straps", rank=0.9, tone=0.3, **TX))
        add(Q("handle-face", b, "leather-worn", "pv", {"profile": rect(0.44, 0.61, -HD - 0.001, -HD), "v0": 0.015, "v1": 0.09}, "handle", rank=9.0, tone=0.2, **TX))
        return parts
    outer = {50: [O0, O1A, O1B, O2, O3], 100: [O0, (L - 0.035, -HD), (edge_r(-HD + 0.025), -HD + 0.025), O2, O3], 200: [O0, O1, O2, O3]}[s]
    cells = [("pv", {"profile": c, "v0": PLY, "v1": BH}, f"frame-{n}") for n, c in frame_cells(outer)]
    add(Q("back", b, "birch-plywood", "pv", {"profile": outer, "v0": 0.0, "v1": PLY}, "back", rank=1.0, tone=0.5, **SH))
    add(Q("frame", b, "maple-lacquered", "ring_zx", {"outer": outer, "holes": [INNER], "v0": PLY, "v1": BH}, "frame", rank=2.0, tone=0.36, two_d=cells))
    if s == 50:
        holes = [polygon_circle(u, w, HOLE_R, 16) for u, w in HOLES]
        add(Q("soundboard", b, "birch-top-aged", "ring_zx", {"outer": INNER, "holes": holes, "v0": SB0, "v1": SB1}, "soundboard", rank=3.0, front=1.5, tone=0.7, flags={"sheet": True},
              two_d=[("pv", {"profile": INNER, "v0": SB0, "v1": SB1}, "soundboard")]))
        for i, (u, w) in enumerate(HOLES):
            add(Q(f"sound-hole-{i + 1}", b, "birch-top-aged", "pv", {"profile": polygon_circle(u, w, HOLE_R, 16), "v0": SB1, "v1": SB1 + 0.0004}, None, rank=3.2, views=("elevation", "plan"), tone=0.06, role="detail", flags={"drawn": True}, filled=True))
            add(Q(f"rosette-{i + 1}", b, "birch-top-aged", "ring_zx", {"outer": polygon_circle(u, w, HOLE_R + 0.012, 16), "holes": [holes[i]], "v0": SB1, "v1": SB1 + 0.0004}, None, rank=3.1, views=("plan",), tone=0.3,
                  two_d=[("pv", {"profile": polygon_circle(u, w, HOLE_R + 0.012, 16), "v0": SB1, "v1": SB1 + 0.0004}, f"rosette-{i + 1}")], **TX))
        add(Q("worn-treble", b, "bare-worn", "pv", {"profile": bridge(F_TREBLE - 0.045, -0.17, 0.15, 0.014), "v0": SB1, "v1": SB1 + 0.0006}, "worn-soundboard", rank=3.3, views=("plan",), tone=0.88, **TX))
        add(Q("worn-bass", b, "bare-worn", "pv", {"profile": bridge(F_BASS - 0.045, -0.18, 0.05, 0.012), "v0": SB1, "v1": SB1 + 0.0006}, "worn-soundboard", rank=3.3, views=("plan",), tone=0.88, **TX))
        add(Q("rail-scuffs", b, "bare-worn", "pv", {"profile": rect(0.30, 0.78, -HD - 0.0006, -HD), "v0": 0.010, "v1": 0.070}, "worn-soundboard", rank=8.0, views=("elevation",), tone=0.82, **TX))
        add(Q("corner-chip", b, "bare-worn", "pv", {"profile": [O1A, O1B, (O1B[0] + 0.0006, O1B[1]), (O1A[0] + 0.0006, O1A[1])], "v0": PLY, "v1": BH}, "worn-soundboard", rank=8.0, views=("front", "elevation"), tone=0.85, **TX))
        add(Q("side-bridge-l", b, "maple-lacquered", "pv", {"profile": strip(0, 0, WI0, WI1, lambda w: span_l(w) - 0.012, span_l), "v0": BH, "v1": SIDE_V}, "frame", rank=4.0, tone=0.3))
        add(Q("side-bridge-r", b, "maple-lacquered", "pv", {"profile": strip(0, 0, WI0, WI1, span_r, lambda w: span_r(w) + 0.012), "v0": BH, "v1": SIDE_V}, "frame", rank=4.0, tone=0.3))
        add(Q("tuning-pins", b, "nickel-steel", "pv", {"profile": strip(0, 0, WI0, WI1, lambda w: edge_r(w) - 0.050, lambda w: edge_r(w) - 0.018), "v0": BH, "v1": BH + 0.014}, "pins", rank=4.0, tone=0.66))
        add(Q("hitch-pins", b, "nickel-steel", "pv", {"profile": strip(0, 0, WI0, WI1, lambda w: edge_l(w) + 0.020, lambda w: edge_l(w) + 0.045), "v0": BH, "v1": BH + 0.0006}, "pins", rank=4.0, views=("plan",), tone=0.66, **TX))
        add(Q("treble-bridge", b, "maple-bridge", "pv", {"profile": bridge(F_TREBLE, -0.184, 0.192, 0.007), "v0": SB1, "v1": BRIDGE_V}, "bridges", rank=5.0, tone=0.24))
        add(Q("bass-bridge", b, "maple-bridge", "pv", {"profile": bridge(F_BASS, -0.192, 0.180, 0.007), "v0": SB1, "v1": BRIDGE_V}, "bridges", rank=5.0, tone=0.24))
        parts += strings_50()
        add(rack(50))
        handle = [(0.455, -HD), (0.470, -HD), (0.470, -HD - 0.022), (0.580, -HD - 0.022), (0.580, -HD), (0.595, -HD), (0.595, -HD - 0.032), (0.455, -HD - 0.032)]
        add(Q("handle", b, "leather-worn", "pv", {"profile": handle, "v0": 0.030, "v1": 0.055}, "handle", rank=9.0, tone=0.2))
        for i, u in enumerate((0.295, 0.695)):
            add(Q(f"cleat-{i + 1}", b, "maple-lacquered", "pv", {"profile": rect(u, u + 0.060, WA + DOWEL_R + 0.003, WA + DOWEL_R + 0.025), "v0": -0.018, "v1": 0.0}, "frame", rank=0.9, tone=0.4))
    elif s == 100:
        add(Q("soundboard", b, "birch-top-aged", "ring_zx", {"outer": INNER, "holes": [polygon_circle(u, w, HOLE_R, 10) for u, w in HOLES], "v0": SB0, "v1": SB1}, "soundboard", rank=3.0, front=1.5, tone=0.7, flags={"sheet": True},
              two_d=[("pv", {"profile": INNER, "v0": SB0, "v1": SB1}, "soundboard")]))
        for i, (u, w) in enumerate(HOLES):
            add(Q(f"sound-hole-{i + 1}", b, "birch-top-aged", "pv", {"profile": polygon_circle(u, w, HOLE_R, 10), "v0": SB1, "v1": SB1 + 0.0004}, None, rank=3.2, views=("plan",), tone=0.06, role="detail", flags={"drawn": True}, filled=True))
        add(Q("worn-treble", b, "bare-worn", "pv", {"profile": bridge(F_TREBLE - 0.05, -0.16, 0.14, 0.016), "v0": SB1, "v1": SB1 + 0.0006}, "worn-soundboard", rank=3.3, views=("plan",), tone=0.88, **TX))
        add(Q("pin-field", b, "nickel-steel", "pv", {"profile": strip(0, 0, WI0, WI1, lambda w: edge_r(w) - 0.068, lambda w: edge_r(w) - 0.008), "v0": BH, "v1": BH + 0.0008}, "pins", rank=4.0, tone=0.66, **TX))
        add(Q("treble-bridge", b, "maple-bridge", "pv", {"profile": bridge(F_TREBLE, -0.182, 0.19, 0.0075), "v0": SB1, "v1": BRIDGE_V}, "bridges", rank=5.0, tone=0.24))
        add(Q("bass-bridge", b, "maple-bridge", "pv", {"profile": bridge(F_BASS, -0.19, 0.18, 0.0075), "v0": SB1, "v1": BRIDGE_V}, "bridges", rank=5.0, tone=0.24))
        parts += strings_typified(100)
        add(rack(100))
        handle = [(0.45, -HD), (0.465, -HD), (0.465, -HD - 0.017), (0.585, -HD - 0.017), (0.585, -HD), (0.60, -HD), (0.60, -HD - 0.032), (0.45, -HD - 0.032)]
        add(Q("handle", b, "leather-worn", "pv", {"profile": handle, "v0": 0.030, "v1": 0.055}, "handle", rank=9.0, tone=0.2))
        add(Q("rail-scuffs", b, "bare-worn", "pv", {"profile": rect(0.28, 0.80, -HD - 0.0006, -HD), "v0": 0.010, "v1": 0.070}, "worn-soundboard", rank=8.0, views=("elevation",), tone=0.82, **TX))
    else:
        add(Q("soundboard", b, "birch-top-aged", "ring_zx", {"outer": INNER, "holes": [polygon_circle(u, w, HOLE_R, 8) for u, w in HOLES], "v0": SB0, "v1": SB1}, "soundboard", rank=3.0, front=1.5, tone=0.7, flags={"sheet": True},
              two_d=[("pv", {"profile": INNER, "v0": SB0, "v1": SB1}, "soundboard")]))
        for i, (u, w) in enumerate(HOLES):
            add(Q(f"sound-hole-{i + 1}", b, "birch-top-aged", "pv", {"profile": polygon_circle(u, w, HOLE_R, 8), "v0": SB1, "v1": SB1 + 0.0004}, None, rank=3.2, views=("plan",), tone=0.06, role="detail", flags={"drawn": True}, filled=True))
        add(Q("worn-treble", b, "bare-worn", "pv", {"profile": bridge(F_TREBLE - 0.075, 0.03, 0.17, 0.02), "v0": SB1, "v1": SB1 + 0.0008}, "worn-soundboard", rank=3.3, views=("elevation", "plan"), tone=0.88, **TX))
        add(Q("pin-field", b, "nickel-steel", "pv", {"profile": strip(0, 0, -0.19, 0.19, lambda w: edge_r(w) - 0.06, lambda w: edge_r(w) - 0.01), "v0": BH, "v1": BH + 0.0008}, "pins", rank=4.0, tone=0.66, **TX))
        add(Q("treble-bridge", b, "maple-bridge", "pv", {"profile": bridge(F_TREBLE, -0.175, 0.19, 0.015), "v0": SB0, "v1": BRIDGE_V}, "bridges", rank=5.0, front=1.4, tone=0.24))
        add(Q("bass-bridge", b, "maple-bridge", "pv", {"profile": bridge(F_BASS, -0.19, 0.18, 0.015), "v0": SB0, "v1": BRIDGE_V}, "bridges", rank=5.0, front=1.4, tone=0.24))
        parts += strings_typified(200)
        add(rack(200))
        add(Q("handle-face", b, "leather-worn", "pv", {"profile": rect(0.45, 0.60, -HD - 0.001, -HD), "v0": 0.02, "v1": 0.06}, "handle", rank=9.0, tone=0.2, **TX))
    return parts


HAMMER_50 = [(0, 0.06), (0.010, 0.06), (0.010, 0.125), (0.008, 0.14), (0.008, 0.25), (0.016, 0.256), (0.016, 0.276), (0.010, 0.28), (0, 0.28), (0, 0.252), (0.003, 0.248), (0.003, 0.14), (0, 0.125)]
HAMMER_100 = [(0, 0.06), (0.010, 0.06), (0.010, 0.25), (0.016, 0.252), (0.016, 0.28), (0, 0.28)]
HAMMER_200 = [(0, 0.06), (0.0105, 0.06), (0.0105, 0.28), (0, 0.28)]


def hammer_parts(s):
    if s == 500:
        return []
    profile = {50: HAMMER_50, 100: HAMMER_100, 200: HAMMER_200}[s]
    half = {50: 0.005, 100: 0.005, 200: 0.00525}[s]
    parts = []
    for side in ("l", "r"):
        parts.append(Q(f"hammer-{side}", f"hammer-{side}", "maple-hammer", "pu", {"profile": profile, "u0": -half, "u1": half}, "hammers", rank=7.0, role="detail", tone=0.74, two_d=[("body", {"of": [f"hammer-{side}"]}, f"hammer-{side}")], **SL))
        if s == 50:
            parts.append(Q(f"hammer-pad-{side}", f"hammer-{side}", "leather-worn", "pu", {"profile": rect(-0.0006, 0.0, 0.252, 0.28), "u0": -half, "u1": half}, "hammers", rank=7.1, views=("front",), tone=0.2, **TX))
    return parts


def rest_under_plate(bone, w):
    a, b = F0[bone].local(dul_world(-0.0375, 0.0))[2], F0[bone].local(dul_world(-0.0375, 1.0))[2]
    return round((w - a) / (b - a), 4)


def toe_cut(bone, twist, prof):
    toe = leg_profile(twist, 0.0, -LEG_W / 2, LEG_W / 2)[0]
    z = lambda v: F0[bone].world([0.0, v, prof[0][1]])[2]
    v = prof[0][0] + (F0[bone].world([0.0, toe[0], toe[1]])[2] - z(prof[0][0])) / (z(prof[0][0] + 1.0) - z(prof[0][0]))
    return [toe, (round(v, 4), prof[0][1])] + prof[1:]


REST_500 = {"a": rest_under_plate("frame-a", -0.0175), "b": rest_under_plate("frame-b", -0.0175)}


def stand_parts(s):
    parts = []
    add = parts.append
    wide = s == 500
    spec = (("a", TA, DA, UA), ("b", TB, DB, UB))
    for name, twist, d, uc in spec:
        bone = f"frame-{name}"
        prof = leg_profile(twist, d + 0.035, *((-0.065, 0.020) if wide else ()))
        if wide and name == "b":
            prof = toe_cut(bone, twist, prof)
        if wide:
            cells = (("r", 0.225, 0.300), ("l", -0.300, -0.225)) if name == "a" else (("r", 0.150, 0.225), ("l", -0.225, -0.150))
        else:
            cells = (("r", uc - LEG_T / 2, uc + LEG_T / 2), ("l", -uc - LEG_T / 2, -uc + LEG_T / 2))
        for side, u0, u1 in cells:
            add(Q(f"leg-{name}-{side}", bone, "beech-oiled", "pu", {"profile": prof, "u0": u0, "u1": u1}, "stand-frame", rank=0.1 if name == "a" else 0.0, tone=0.56, **(SL if s == 200 else {})))
        reach = uc if not wide else (0.2625 if name == "a" else 0.1875)
        if wide:
            c = F0[bone].local(dul_world(-0.0375, REST_500[name]))
            add(Q(f"rest-{name}", bone, "beech-oiled", "capsule", {"p0": [-reach, c[1], c[2]], "p1": [reach, c[1], c[2]], "r": 0.0375}, "stand-frame", rank=0.3, tone=0.6))
            continue
        add(Q(f"rest-{name}", bone, "beech-oiled", "capsule", {"p0": [-reach, d, 0.0], "p1": [reach, d, 0.0], "r": DOWEL_R}, "stand-frame", rank=0.3, tone=0.6))
        add(Q(f"stretcher-{name}", bone, "beech-oiled", "capsule", {"p0": [-reach, STRETCH_V, 0.0], "p1": [reach, STRETCH_V, 0.0], "r": STRETCH_R}, "stand-frame", rank=0.3, tone=0.6, **(SL if s == 200 else {})))
        sb = f"strap-{name}"
        w0, w1 = (0.0, HALF) if name == "a" else (-HALF, 0.0)
        sw = STRAP_W
        for side, uu in (("r", 0.12), ("l", -0.12)):
            add(Q(f"strap-{name}-{side}", sb, "cotton-webbing", "pv", {"profile": rect(uu - sw / 2, uu + sw / 2, w0, w1), "v0": DOWEL_R, "v1": DOWEL_R + STRAP_T}, "stand-straps", rank=0.5, tone=0.3, **SH))
        if s == 50:
            for side, sg in (("r", 1), ("l", -1)):
                foot = [(prof[0][0], prof[0][1]), (prof[0][0] + 0.05, prof[0][1]), (prof[3][0] + 0.05, prof[3][1]), (prof[3][0], prof[3][1])]
                u0, u1 = sorted((sg * (uc + LEG_T / 2), sg * (uc + LEG_T / 2 + 0.0006)))
                add(Q(f"foot-wear-{name}-{side}", bone, "bare-worn", "pu", {"profile": foot, "u0": u0, "u1": u1}, None, rank=0.6, views=("front",), tone=0.85, **TX))
    if s == 50:
        for side, sg in (("r", 1), ("l", -1)):
            u0, u1 = sorted((sg * 0.232, sg * 0.286))
            add(Q(f"pivot-bolt-{side}", "frame-a", "nickel-steel", "pu", {"profile": polygon_circle(0.0, 0.0, 0.007, 10), "u0": u0, "u1": u1}, "pins", rank=0.4, tone=0.7))
    return parts


def all_parts(s):
    return stand_parts(s) + dulcimer_parts(s) + hammer_parts(s)


def structure_list(s, parts):
    ids = {p.id: p for p in parts}
    out = []

    def member(of, bone, part="member"):
        if of in ids:
            out.append({"id": f"st-{of}", "of": of, "member": bone, "part": part})
    for name in ("a", "b"):
        for side in ("r", "l"):
            member(f"leg-{name}-{side}", f"frame-{name}")
        member(f"rest-{name}", f"frame-{name}")
        member(f"stretcher-{name}", f"frame-{name}")
        for side in ("r", "l"):
            member(f"strap-{name}-{side}", f"strap-{name}")
    for side in ("r", "l"):
        member(f"pivot-bolt-{side}", "frame-b", "joint")
    for of in ("back", "frame", "soundboard", "dulcimer-plate"):
        member(of, "dulcimer")
    member("cleat-1", "dulcimer", "joint")
    member("cleat-2", "dulcimer", "joint")
    r = {50: 0.008, 100: 0.010, 200: 0.015, 500: 0.0375}[s]
    bones = {p.bone for p in parts}
    for bone in MASS:
        if bone not in bones:
            continue
        rr = r if s == 500 or bone == "dulcimer" else min(r, 0.011)
        if bone == "dulcimer" and s == 500:
            at_ = (L / 2, 0.05, 0.0)
        elif bone.startswith("frame") and s == 500:
            at_ = (0.2625 if bone == "frame-a" else -0.1875, 0.0, 0.0)
        else:
            at_ = MARK[bone]
        out.append({"id": f"mass-{bone}", "kind": "ellipsoid", "bone": bone, "material": MASS_MATERIAL[bone], "role": "detail", "tone": 0.5, "radii": [rr, rr, rr], "transform": {"translation": [r6(x) for x in at_]}, "member": bone, "part": "mass"})
    return out


def thermal_list(s, parts):
    return [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in parts if p.region]


VIEWS = ("elevation", "front", "plan")


def shapes_of(parts, view):
    out = []
    drawn = [p for p in parts if p.views is None or view in p.views]
    z = 1.0
    for _, _, p in sorted(((p.rank_in(view), n, p) for n, p in enumerate(drawn)), key=lambda e: (e[0], e[1])):
        oz = F0[p.bone].o[2]
        for sh in p.shapes(oz):
            sh["z"] = round(z, 3)
            z += 0.01
            out.append(sh)
    return out


def cloud(p):
    g = p.geo
    if p.kind == "pv":
        return [[u, v, w] for u, w in g["profile"] for v in (g["v0"], g["v1"])]
    if p.kind == "pw":
        return [[u, v, w] for u, v in g["profile"] for w in (g["w0"], g["w1"])]
    if p.kind == "pu":
        return [[u, v, w] for v, w in g["profile"] for u in (g["u0"], g["u1"])]
    if p.kind == "ring_xy":
        return [[u, v, w] for u, v in g["outer"] for w in (g["w0"], g["w1"])]
    if p.kind == "ring_zx":
        return [[u, v, w] for u, w in g["outer"] for v in (g["v0"], g["v1"])]
    if p.kind == "capsule":
        return [add(q, [a, b, c]) for q in (g["p0"], g["p1"]) for a in (-g["r"], g["r"]) for b in (-g["r"], g["r"]) for c in (-g["r"], g["r"])]
    raise ValueError(p.kind)


def bbox(parts, fr=None):
    fr = fr or F0
    lo, hi = [9.0] * 3, [-9.0] * 3
    for p in parts:
        if p.flags.get("texture") or p.flags.get("drawn"):
            continue
        for q in cloud(p):
            wq = fr[p.bone].world(q)
            for i in range(3):
                lo[i], hi[i] = min(lo[i], wq[i]), max(hi[i], wq[i])
    return lo, hi


REFERENCES = [
    {"id": "hornbostel-sachs-1914", "citation": "von Hornbostel, E. M., Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46, 553-590 (class 314.122-4: true board zither with resonator box, sounded by hammers or beaters)."},
    {"id": "dulcimer-listing-2026", "citation": "Maker's specification page of a 16/15 hammered dulcimer, seen on 2026-12-24 only through its search summary, page not opened: https://manufacturing.dustystrings.com/dulcimer-models/d45 (bottom rail 42 in, top rail 19 1/2 in, height 17 3/4 in, thickness 4 in, about 15 lb). Used as orientation for the trapezoid 1.05 x 0.49 x 0.45 m, the 0.105 m thickness over the bridges and the 6.8 kg; the type is modelled without maker, name or logo."},
    {"id": "gifford-2001", "citation": "Gifford, P. M. (2001). The Hammered Dulcimer: A History. Scarecrow Press, Lanham (general reference, recalled and not opened: trapezoid box with pin blocks at the slanted sides, treble bridge dividing the courses in the ratio 2 : 3, bass bridge near the right side, courses of two strings, light wooden hammers)."},
    {"id": "dulcimer-string-tension", "citation": "Authored estimate of the string load of a 16/15 hammered dulcimer, recalled as typical and not taken from a published table: 62 plain and wound steel strings at 100 to 140 N each, about 7.4 kN in total with a mean of 120 N."},
    {"id": "dulcimer-stand-estimate", "citation": "Authored estimate of a folding wooden scissor stand for playing standing, recalled as typical and not taken from a particular listing: two beech frames of 22 x 40 mm legs about 1.0 m long on one pivot bolt each side, 32 mm rest bars and 24 mm stretchers, two webbing straps that limit the spread, near rail at about 0.86 m, playing tilt 15 degrees, about 3.5 kg; hammers of maple about 220 mm long and 20 g each."},
    {"id": "wegst-2006", "citation": "Wegst, U. G. K. (2006). Wood for sound. American Journal of Botany 93(10), 1439-1448 (density and stiffness of maple, birch and beech for instruments)."},
    {"id": "din-33402-2", "citation": "DIN 33402-2:2020 Ergonomics - Human body dimensions - Part 2: Values (elbow height of the standing adult about 1.05 m for the playing height, knuckle height about 0.75 m for the carried instrument)."},
    {"id": "iso-10456-2007", "citation": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values and procedures for determining declared and design thermal values (timber, plywood, textiles)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivities and thermal properties of wood, steel, leather and textiles)."},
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
    material("birch-top-aged", "Birch plywood soundboard 6 mm under ambered, crazed lacquer", "Decke aus 6 mm Birkensperrholz unter nachgedunkeltem, rissigem Lack", 0.9, 0.6, 680, 0.14, 1600, "authored-estimate", "wegst-2006", 12e9, 50e6),
    material("birch-plywood", "Birch plywood back 6 mm, lacquered", "Boden aus 6 mm Birkensperrholz, lackiert", 0.9, 0.6, 680, 0.14, 1600, "literature", "iso-10456-2007", 12e9, 50e6),
    material("maple-lacquered", "Maple rails and pin blocks under clear lacquer, dulled by handling", "Zargen und Stimmstöcke aus Ahorn unter Klarlack, vom Greifen matt", 0.9, 0.55, 640, 0.16, 1600, "literature", "wegst-2006", 10.5e9, 60e6),
    material("maple-bridge", "Maple bridges, stained dark, with acetal string rests", "Dunkel gebeizte Ahornstege mit Saitenauflagen aus Acetal", 0.9, 0.8, 660, 0.16, 1600, "authored-estimate", "wegst-2006", 10.5e9, 60e6),
    material("bare-worn", "Wood worn bare of its lacquer by hammers, sleeves, belt buckles and floors", "Von Schlägeln, Ärmeln, Gürtelschnallen und Böden blank gescheuertes Holz", 0.92, 0.45, 650, 0.15, 1600, "authored-estimate", "incropera-2018", 10e9, 50e6),
    material("string-steel", "Plain and wound steel strings, tarnished", "Blanke und umsponnene Stahlsaiten, angelaufen", 0.3, 0.5, 7850, 50, 470, "authored-estimate", "incropera-2018", 200e9, 2000e6),
    material("nickel-steel", "Nickel-plated steel: tuning pins, hitch pins and pivot bolts, tarnished", "Vernickelter Stahl: Stimmwirbel, Anhängestifte und Gelenkschrauben, angelaufen", 0.25, 0.5, 7850, 45, 470, "authored-estimate", "incropera-2018", 200e9, 400e6),
    material("leather-worn", "Vegetable-tanned leather, darkened and polished by the hand", "Pflanzlich gegerbtes Leder, von der Hand gedunkelt und blank", 0.92, 0.8, 860, 0.16, 1500, "authored-estimate", "incropera-2018"),
    material("maple-hammer", "Maple hammers, oiled, the grips darkened", "Ahornschlägel, geölt, die Griffe nachgedunkelt", 0.9, 0.5, 640, 0.16, 1600, "literature", "wegst-2006", 10.5e9, 60e6),
    material("beech-oiled", "Beech stand, oiled, with scuffed feet", "Ständer aus Buche, geölt, mit abgestoßenen Füßen", 0.9, 0.6, 720, 0.16, 1600, "literature", "iso-10456-2007", 13e9, 60e6),
    material("cotton-webbing", "Cotton webbing 45 x 2 mm, greyed", "Baumwollgurt 45 x 2 mm, vergraut", 0.9, 0.7, 600, 0.06, 1300, "authored-estimate", "iso-10456-2007"),
]

REGIONS = [
    ("soundboard", "Soundboard with aged lacquer", "Decke mit gealtertem Lack", "birch-top-aged", 0.45, "horizontal-plate-up", 6530, 0.3, "wegst-2006"),
    ("worn-soundboard", "Lacquer worn through beside the bridges, on the long rail and at the chipped corner", "Neben den Stegen, an der langen Zarge und an der abgestoßenen Ecke durchgescheuerter Lack", "bare-worn", 0.05, "horizontal-plate-up", 6530, 0.05, "incropera-2018"),
    ("frame", "Maple rails, pin blocks, side bridges, cleats and hammer rack", "Zargen, Stimmstöcke, Seitenstege, Leisten und Schlägelhalter aus Ahorn", "maple-lacquered", 0.08, "vertical-plate", 22500, 0.5, "wegst-2006"),
    ("back", "Plywood back", "Sperrholzboden", "birch-plywood", 0.45, "horizontal-plate-down", 6530, 0.35, "iso-10456-2007"),
    ("bridges", "Treble and bass bridge", "Diskant- und Basssteg", "maple-bridge", 0.026, "vertical-plate", 14300, 0.05, "wegst-2006"),
    ("strings", "Sixty-two strings", "Zweiundsechzig Saiten", "string-steel", 0.0008, "cylinder", 740, 0.1, "incropera-2018"),
    ("pins", "Tuning pins, hitch pins and pivot bolts", "Stimmwirbel, Anhängestifte und Gelenkschrauben", "nickel-steel", 0.014, "vertical-plate", 18400, 0.03, "incropera-2018"),
    ("handle", "Leather carrying handle", "Tragegriff aus Leder", "leather-worn", 0.025, "vertical-plate", 12900, 0.01, "incropera-2018"),
    ("hammers", "Two maple hammers", "Zwei Ahornschlägel", "maple-hammer", 0.01, "cylinder", 5100, 0.02, "wegst-2006"),
    ("stand-frame", "Beech legs, rest bars and stretchers of the stand", "Beine, Auflagestäbe und Streben des Ständers aus Buche", "beech-oiled", 0.04, "vertical-plate", 25300, 0.7, "iso-10456-2007"),
    ("stand-straps", "Webbing straps of the stand", "Gurte des Ständers", "cotton-webbing", 0.045, "horizontal-plate-up", 1560, 0.03, "iso-10456-2007"),
]
PASSIVE = {"soundboard", "frame", "stand-frame"}
ALL_REGIONS = [r[0] for r in REGIONS]


def regions():
    out = []
    for rid, en, de, mat, length, geom, cap, area, ref in REGIONS:
        r = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": mat, "areaM2": round(AREAS.get(rid, area), 4), "characteristicLengthM": length, "geometry": geom, "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": cap}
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
        b["twistDeg"] = round(twist, 4)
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


def prismatic(axis, lo, hi, sway=None):
    j = {"type": "prismatic", "axisDeg": axis, "minM": lo, "maxM": hi}
    if sway:
        j.update({"swayMinM": sway[0], "swayMaxM": sway[1]})
    return j


def revolute(lo, hi):
    return {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": lo, "twistMaxDeg": hi}


LEG_SECTION = {"areaM2": 2 * LEG_T * LEG_W, "secondMomentM4": 2 * LEG_T * LEG_W ** 3 / 12, "extremeFibreM": LEG_W / 2, "material": "beech-oiled", "title": T("Two legs 22 x 40 mm", "Zwei Beine 22 x 40 mm")}


def rig():
    hammer = lambda side, en, de: [
        bone(f"hammer-{side}-lift", "dulcimer", f"{en} hand carrier: lifts the hammer off the strings and slides it into the rack behind the long rail (massless)", f"Träger der {de} Hand: hebt den Schlägel von den Saiten und schiebt ihn in den Halter hinter der langen Zarge (masselos)",
             HAMMER_U[side], HAMMER_V[side], WH0, 0, prismatic(90, -0.02, 0.10, (-0.10, 0.30))),
        bone(f"hammer-{side}", f"hammer-{side}-lift", f"{en} hammer, swinging about the wrist 60 mm before its grip end (its 20 g are counted with the dulcimer)", f"{de[0].upper() + de[1:-2]}er Schlägel, schwingt um das Handgelenk 60 mm vor seinem Griffende (seine 20 g zählen zum Hackbrett)",
             0, 0, 0, 0, revolute(-20, 180)),
    ]
    return {"kind": "mechanical", "root": "floor", "bones": [
        bone("floor", None, "Shop floor (massless reference)", "Ladenboden (masselose Bezugslinie)", 0, 0, 0, 0, {"type": "fixed"}),
        bone("stand", "floor", "Pivot line of the scissor stand, 0.60 m above the floor when open, sinking to the floor when the stand is folded flat (massless)", "Gelenklinie des Scherenständers, offen 0,60 m über dem Boden, beim flach Zusammenlegen auf den Boden sinkend (masselos)",
             0, PIVOT[1], PIVOT[2], 0, prismatic(90, round(-PIVOT[1], 3), 0.02)),
        bone("frame-a", "stand", "Outer frame: two legs from the far feet to the near rest bar, its stretcher", "Äußerer Rahmen: zwei Beine von den hinteren Füßen zum vorderen Auflagestab, mit Strebe", 0, 0, 0, round(DA, 4), revolute(round(FOLD_A - 2, 1), 0), twist=TA, mass=seg("frame-a", "dulcimer-stand-estimate"), section=LEG_SECTION),
        bone("frame-b", "stand", "Inner frame: two legs from the near feet to the far rest bar, its stretcher", "Innerer Rahmen: zwei Beine von den vorderen Füßen zum hinteren Auflagestab, mit Strebe", 0, 0, 0, round(DB, 4), revolute(round(FOLD_B - 2, 1), 0), twist=TB, mass=seg("frame-b", "dulcimer-stand-estimate"), section=LEG_SECTION),
        bone("strap-a", "frame-a", "Near halves of the two webbing straps, turning on the near rest bar (massless)", "Vordere Hälften der zwei Gurte, um den vorderen Auflagestab drehend (masselos)", 0, DA, 0, 0, revolute(-90, 0), twist=TILT - TA),
        bone("strap-b", "frame-b", "Far halves of the two webbing straps, turning on the far rest bar (massless)", "Hintere Hälften der zwei Gurte, um den hinteren Auflagestab drehend (masselos)", 0, DB, 0, 0, revolute(0, 60), twist=TILT - TB),
        bone("dulcimer-slide", "floor", "Dulcimer carrier along the long rail, off the stand to the side (massless)", "Hackbrettträger längs der langen Zarge, vom Ständer zur Seite (masselos)", -L / 2, YC, 0, 0, prismatic(0, -0.02, SIDE_X + 0.05)),
        bone("dulcimer-lift", "dulcimer-slide", "Dulcimer carrier in height (massless)", "Hackbrettträger in der Höhe (masselos)", 0, 0, 0, 0, prismatic(90, round(PACK_Y - YC - 0.02, 3), 0.25)),
        bone("dulcimer", "dulcimer-lift", "Hammered dulcimer along its long rail, tilted 15 degrees towards the player on the stand", "Hackbrett längs seiner langen Zarge, auf dem Ständer 15 Grad zum Spieler geneigt", 0, 0, 0, L, revolute(-110, 0), twist=TILT, mass=seg("dulcimer", "dulcimer-listing-2026"),
             section={"areaM2": 2 * RAIL * (BH - PLY) + 2 * 0.4 * PLY, "secondMomentM4": 5.6e-6, "extremeFibreM": BH / 2, "material": "maple-lacquered", "title": T("Box of two 22 mm rails and two 6 mm plywood plates", "Kasten aus zwei 22-mm-Zargen und zwei 6-mm-Sperrholzplatten")}),
    ] + hammer("l", "Left", "linken") + hammer("r", "Right", "rechten")}


def anchors():
    return [
        {"id": "stand-feet", "bone": "stand", "x": 0, "y": r6(-PIVOT[1]), "kind": "contact", "title": T("Four feet of the stand on the floor", "Vier Füße des Ständers auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.56, "footprintWidthM": 0.64, "frictionCoefficient": 0.5},
        {"id": "stand-flat", "bone": "stand", "x": 0, "y": -LEG_W / 2, "kind": "contact", "title": T("Folded stand lying flat on the floor", "Zusammengelegter Ständer flach auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.56, "footprintWidthM": 1.05, "frictionCoefficient": 0.5},
        {"id": "handle", "bone": "dulcimer", "x": L / 2, "y": 0.042, "z": r6(-HD - 0.027), "kind": "support", "title": T("Hand in the leather handle of the long rail", "Hand im Ledergriff der langen Zarge"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.11, "footprintWidthM": 0.025},
        {"id": "left-strike", "bone": "dulcimer", "x": HAMMER_U["l"], "y": BRIDGE_V, "z": r6(WH0 + HEAD_W), "kind": "load", "title": T("Left hammer striking a course left of the treble bridge", "Linker Schlägel trifft einen Chor links vom Diskantsteg")},
        {"id": "right-strike", "bone": "dulcimer", "x": HAMMER_U["r"], "y": BRIDGE_V, "z": r6(WH0 + HEAD_W), "kind": "load", "title": T("Right hammer striking a course right of the treble bridge", "Rechter Schlägel trifft einen Chor rechts vom Diskantsteg")},
    ]


def string_loads():
    def load(lid, en, de, x, fx):
        return {"id": lid, "kind": "imposed", "title": T(en, de), "bone": "dulcimer", "x": x, "y": SIDE_V, "fxN": fx, "fyN": 0, "source": "authored-estimate", "reference": "dulcimer-string-tension"}
    return [load("strings-at-hitch", "Pull of the 62 strings on the hitch pins of the left pin block, 7.44 kN", "Zug der 62 Saiten an den Anhängestiften des linken Stimmstocks, 7,44 kN", r6(span_l(0)), STRING_T),
            load("strings-at-pins", "Pull of the 62 strings on the tuning pins of the right pin block, 7.44 kN", "Zug der 62 Saiten an den Stimmwirbeln des rechten Stimmstocks, 7,44 kN", r6(span_r(0)), -STRING_T)]


def played_loads():
    occ = lambda lid, en, de, anchor, fy: {"id": lid, "kind": "occupant", "title": T(en, de), "anchor": anchor, "fxN": 0, "fyN": fy, "fzN": 0, "source": "authored-estimate", "reference": "gifford-2001"}
    return string_loads() + [occ("left-strike", "Left hammer stroke, 3 N at the peak", "Schlag des linken Schlägels, 3 N in der Spitze", "left-strike", -3),
                             occ("right-strike", "Right hammer stroke, 3 N at the peak", "Schlag des rechten Schlägels, 3 N in der Spitze", "right-strike", -3)]


def binding(kind):
    rb = {r: {"exposedFraction": 1, "sunlitFraction": 0} for r in ALL_REGIONS}
    rb["stand-frame"] = {"exposedFraction": 0.99, "sunlitFraction": 0, "contact": {"fraction": 0.01, "tempC": 19}}
    rb["back"] = {"exposedFraction": 0.97, "sunlitFraction": 0}
    if kind == "played":
        rb["hammers"] = {"exposedFraction": 0.7, "sunlitFraction": 0, "contact": {"fraction": 0.3, "tempC": 33}}
        rb["worn-soundboard"] = {"exposedFraction": 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.1, "tempC": 33}}
    if kind == "carried":
        rb["handle"] = {"exposedFraction": 0.4, "sunlitFraction": 0, "contact": {"fraction": 0.6, "tempC": 33}}
        rb["back"] = {"exposedFraction": 1, "sunlitFraction": 0}
    if kind == "packed":
        rb["back"] = {"exposedFraction": 0.6, "sunlitFraction": 0}
        rb["stand-frame"] = {"exposedFraction": 0.7, "sunlitFraction": 0, "contact": {"fraction": 0.3, "tempC": 19}}
        rb["stand-straps"] = {"exposedFraction": 0.5, "sunlitFraction": 0}
    return {"regions": rb, "emitters": {}}


def poses():
    return [
        {"id": "stored", "title": T("Shown on its stand", "Auf dem Ständer gezeigt"),
         "description": T("The dulcimer lies on the two webbing straps of the open scissor stand, tilted 15 degrees towards the player with its long rail 0.86 m above the floor and two cleats under its back hooked behind the near rest bar; the two hammers lie across the strings beside the treble bridge.",
                          "Das Hackbrett liegt auf den zwei Gurten des offenen Scherenständers, 15 Grad zum Spieler geneigt, die lange Zarge 0,86 m über dem Boden, zwei Leisten unter dem Boden hinter den vorderen Auflagestab gehakt; die zwei Schlägel liegen neben dem Diskantsteg quer auf den Saiten."),
         "bones": {}, "ground": "authored", "contacts": ["stand-feet"], "thermal": binding("stored"), "loads": string_loads()},
        {"id": "played", "title": T("Played standing", "Im Stehen gespielt"),
         "description": T("The hammers are lifted 55 mm in the hands of the standing player: the left one has just struck a course left of the treble bridge, the right one is raised for the next stroke on the right of the bridge.",
                          "Die Schlägel sind in den Händen des stehenden Spielers 55 mm angehoben: der linke hat eben einen Chor links vom Diskantsteg getroffen, der rechte ist zum nächsten Schlag rechts vom Steg erhoben."),
         "bones": PLAYED, "ground": "authored", "contacts": ["stand-feet"], "thermal": binding("played"), "loads": played_loads()},
        {"id": "carried", "title": T("Carried by the handle", "Am Griff getragen"),
         "description": T("The dulcimer hangs upright from the hand in the leather handle at knuckle height 0.75 m beside the stand, long rail up, back towards the viewer, its short rail 0.27 m above the floor; the two hammers are pushed grip first through the two holes of the maple rack behind the long rail and hang by their heads, which stay within the outline of the rail, the shafts in front of the strings. The stand stays behind.",
                          "Das Hackbrett hängt hochkant an der Hand im Ledergriff in Knöchelhöhe 0,75 m neben dem Ständer, lange Zarge oben, Boden zum Betrachter, die kurze Zarge 0,27 m über dem Boden; die zwei Schlägel stecken mit dem Griff voran in den zwei Löchern des Ahornhalters hinter der langen Zarge und hängen an ihren Köpfen, die im Umriss der Zarge bleiben, die Schäfte vor den Saiten. Der Ständer bleibt stehen."),
         "bones": CARRY, "ground": "authored", "contacts": ["stand-feet", "handle"], "thermal": binding("carried"), "loads": string_loads()},
        {"id": "packed", "title": T("Stand folded, dulcimer laid on it", "Ständer zusammengelegt, Hackbrett daraufgelegt"),
         "description": T("The two frames are swung together about the pivot bolts and lie flat on the floor, the slack straps folded against the legs; the dulcimer lies level on the folded stand with the hammers on its strings, as it waits for the van.",
                          "Die zwei Rahmen sind um die Gelenkschrauben zusammengeschwenkt und liegen flach am Boden, die schlaffen Gurte an die Beine gelegt; das Hackbrett liegt waagrecht auf dem zusammengelegten Ständer, die Schlägel auf den Saiten, so wartet es auf den Transporter."),
         "bones": PACKED, "ground": "authored", "contacts": ["stand-flat"], "thermal": binding("packed"), "loads": string_loads()},
    ]


def clips():
    turn = lambda dy, dz, twist: {bone: off for side in ("l", "r") for bone, off in ((f"hammer-{side}-lift", {"dy": dy, "dz": dz}), (f"hammer-{side}", {"twistDeg": twist}))}
    raised = turn(0.08, 0.02, 90)
    turned = {**HUNG, **{f"hammer-{side}-lift": {**HUNG[f"hammer-{side}-lift"], "dz": 0.065} for side in ("l", "r")}}
    level = {**HUNG, "dulcimer-lift": {"dy": 0.14}, "dulcimer": {"twistDeg": -TILT}}
    aside = {**HUNG, "dulcimer-slide": {"dx": 0.9}, "dulcimer-lift": {"dy": 0.10}, "dulcimer": {"twistDeg": -45}}
    both = lambda l, r: {"hammer-l": {"twistDeg": l}, "hammer-r": {"twistDeg": r}}
    return [
        {"id": "carry", "title": T("Lift the dulcimer off the stand and carry it", "Hackbrett vom Ständer heben und tragen"),
         "description": T("The two hammers are turned over and pushed grip first through the rack behind the long rail until they hang by their heads; then the hand takes the leather handle, lifts the dulcimer 14 cm off the straps and levels it, swings it clear of the stand and lets it hang upright at knuckle height beside the stand.",
                          "Die zwei Schlägel werden gewendet und mit dem Griff voran in den Halter hinter der langen Zarge geschoben, bis sie an ihren Köpfen hängen; dann fasst die Hand den Ledergriff, hebt das Hackbrett 14 cm von den Gurten und richtet es waagrecht, schwenkt es vom Ständer weg und lässt es in Knöchelhöhe hochkant neben dem Ständer hängen."),
         "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.5, "pose": "stored", "ease": "smooth", "bones": raised}, {"t": 1.0, "pose": "stored", "ease": "smooth", "bones": turned}, {"t": 1.5, "pose": "stored", "ease": "smooth", "bones": HUNG},
                  {"t": 2.0, "pose": "stored", "ease": "smooth", "bones": HUNG}, {"t": 3.0, "pose": "stored", "ease": "smooth", "bones": level},
                  {"t": 4.0, "pose": "stored", "ease": "smooth", "bones": aside}, {"t": 5.2, "pose": "carried", "ease": "smooth"}, {"t": 6.0, "pose": "carried", "ease": "smooth"}],
         "contacts": [{"anchor": "stand-feet", "fromS": 0, "toS": 6}, {"anchor": "handle", "fromS": 2.0, "toS": 6}],
         "phases": [{"id": "stow", "fromS": 0, "toS": 1.5, "title": T("Hammers hung in the rack", "Schlägel in den Halter gehängt")}, {"id": "grip", "fromS": 1.5, "toS": 2.0, "title": T("Hand takes the handle", "Hand fasst den Griff")}, {"id": "lift", "fromS": 2.0, "toS": 3.0, "title": T("Lifted off the straps", "Von den Gurten gehoben")},
                    {"id": "swing", "fromS": 3.0, "toS": 5.2, "title": T("Swung aside and upright", "Zur Seite und hochkant geschwenkt")}, {"id": "carry", "fromS": 5.2, "toS": 6.0, "title": T("Carried", "Getragen")}],
         "events": [{"t": 1.5, "kind": "contact-on", "title": T("Hammers hang in the rack", "Schlägel hängen im Halter"), "target": "hammer-l"}, {"t": 2.0, "kind": "contact-on", "title": T("Hand takes the handle", "Hand fasst den Griff"), "target": "handle"}, {"t": 3.0, "kind": "motion", "title": T("Clear of the stand", "Frei vom Ständer"), "target": "dulcimer"}],
         "tracks": []},
        {"id": "strike", "title": T("Alternating hammer strokes", "Wechselschläge der Schlägel"),
         "description": T("The hammers swing about the wrists by 18 degrees: the left one strikes and rebounds within 0.12 seconds, half a second later the right one, one stroke each per second; the stroke force peaks at the impact.",
                          "Die Schlägel schwingen um die Handgelenke um 18 Grad: der linke schlägt und prallt binnen 0,12 Sekunden zurück, eine halbe Sekunde später der rechte, je ein Schlag pro Sekunde; die Schlagkraft gipfelt im Auftreffen."),
         "durationS": 1.0, "fps": 25, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "played", "ease": "smooth", "bones": both(STRIKE, RAISED)}, {"t": 0.12, "pose": "played", "ease": "smooth", "bones": both(RAISED, RAISED)},
                  {"t": 0.38, "pose": "played", "ease": "smooth", "bones": both(RAISED, RAISED)}, {"t": 0.5, "pose": "played", "ease": "smooth", "bones": both(RAISED, STRIKE)},
                  {"t": 0.62, "pose": "played", "ease": "smooth", "bones": both(RAISED, RAISED)}, {"t": 0.88, "pose": "played", "ease": "smooth", "bones": both(RAISED, RAISED)}, {"t": 1.0, "pose": "played", "ease": "smooth", "bones": both(STRIKE, RAISED)}],
         "contacts": [{"anchor": "stand-feet", "fromS": 0, "toS": 1.0}],
         "phases": [{"id": "left", "fromS": 0, "toS": 0.5, "title": T("Left stroke and rebound", "Linker Schlag und Rückprall")}, {"id": "right", "fromS": 0.5, "toS": 1.0, "title": T("Right stroke and rebound", "Rechter Schlag und Rückprall")}],
         "events": [{"t": 0.5, "kind": "motion", "title": T("Right hammer strikes", "Rechter Schlägel trifft"), "target": "hammer-r"}],
         "tracks": [{"target": "load:left-strike", "ease": "smooth", "keys": [{"t": 0, "v": 1.0}, {"t": 0.12, "v": 0.0}, {"t": 0.88, "v": 0.0}, {"t": 1.0, "v": 1.0}]},
                    {"target": "load:right-strike", "ease": "smooth", "keys": [{"t": 0, "v": 0.0}, {"t": 0.38, "v": 0.0}, {"t": 0.5, "v": 1.0}, {"t": 0.62, "v": 0.0}, {"t": 1.0, "v": 0.0}]}]},
    ]


PENS = {50: {"body": 0.25, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.35},
        100: {"body": 0.25, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.35},
        200: {"body": 0.25, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.25},
        500: {"body": 0.18, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
NO_HATCH = T("No hatch: the tones separate the dark maple frame and bridges from the light soundboard, the bright strings and the mid-grey beech of the stand.", "Keine Schraffur: die Töne trennen den dunklen Ahornrahmen und die Stege von der hellen Decke, den blanken Saiten und dem mittelgrauen Buchenholz des Ständers.")
STYLE = T("Body pen 0.25 mm for the outlines, detail pen 0.2 mm for strings and hammers, texture pen 0.1 mm for traces of use.", "Körperstift 0,25 mm für die Umrisse, Detailstift 0,2 mm für Saiten und Schlägel, Texturstift 0,1 mm für Gebrauchsspuren.")

REP_DECISIONS = {
    50: {
        "silhouette": T("At 1:50 the dulcimer is 21 x 9 mm on paper and stands 1.07 m high (21 mm): the side elevation shows the long rail with its handle and the tilted top with bridges and strings above it, carried by the four legs; the front elevation the crossed legs of the scissor stand, the rest bars, the straps and the tilted box seen from its slanted pin block with the hammers above; the plan the trapezoid with both pin blocks, the two bridges, the sound holes and the strings.",
                        "Bei 1:50 ist das Hackbrett 21 x 9 mm groß und steht 1,07 m hoch (21 mm): die Seitenansicht zeigt die lange Zarge mit Griff und darüber die geneigte Oberseite mit Stegen und Saiten, getragen von den vier Beinen; die Vorderansicht die gekreuzten Beine des Scherenständers, Auflagestäbe, Gurte und den geneigten Kasten von seinem schrägen Stimmstock her mit den Schlägeln darüber; der Grundriss das Trapez mit beiden Stimmstöcken, den zwei Stegen, den Schalllöchern und den Saiten."),
        "retained": T("Dulcimer: back, frame of two rails and two pin blocks with the chipped near corner, soundboard with two sound holes, two side bridges, the strip of tuning pins, treble and bass bridge, 62 strings in 31 courses breaking over their bridge, leather handle, the maple rack with two holes for the hammers behind the long rail, two cleats. Two hammers with grip, shaft and head. Stand: four legs with level-cut feet, two rest bars, two stretchers, two pivot bolts, two straps in two halves each.",
                      "Hackbrett: Boden, Rahmen aus zwei Zargen und zwei Stimmstöcken mit der abgestoßenen vorderen Ecke, Decke mit zwei Schalllöchern, zwei Seitenstege, der Streifen der Stimmwirbel, Diskant- und Basssteg, 62 Saiten in 31 Chören mit dem Knick über ihrem Steg, Ledergriff, der Ahornhalter mit zwei Löchern für die Schlägel hinter der langen Zarge, zwei Leisten. Zwei Schlägel mit Griff, Schaft und Kopf. Ständer: vier Beine mit waagrecht geschnittenen Füßen, zwei Auflagestäbe, zwei Streben, zwei Gelenkschrauben, zwei Gurte in je zwei Hälften."),
        "merged": T("The 62 tuning pins of 5 mm are one strip 14 mm high; each bridge with its string rests is one rail; the inner bracing is hidden in the hollow box and not drawn.", "Die 62 Stimmwirbel von 5 mm sind ein 14 mm hoher Streifen; jeder Steg samt Saitenauflagen ist eine Leiste; die innere Beleistung liegt verborgen im hohlen Kasten und wird nicht gezeichnet."),
        "omitted": T("Single hitch pins (one texture strip in plan), the course markers of the bridges, screws, the wing nuts of the bolts and the wrap of the straps round the rest bars.", "Einzelne Anhängestifte (ein Texturstreifen im Grundriss), die Chormarken der Stege, Schrauben, die Flügelmuttern der Schrauben und die Umschlingung der Auflagestäbe durch die Gurte."),
        "thinElements": T("Strings keep their true 0.8 mm; at a pitch of 0.24 mm on paper one string of every treble course and of every second bass course is drawn with the 0.2 mm detail pen, while the model keeps all 62. Soundboard, back and straps are true sheets; the hammers keep their 5 mm shafts. Worn lacquer beside the bridges and rosettes are drawn in plan only, the scuffed long rail in the side elevation only, the scuffed feet and the hammer pads in the front elevation only.",
                          "Saiten behalten ihre wahren 0,8 mm; bei einem Abstand von 0,24 mm auf Papier wird eine Saite jedes Diskantchors und jedes zweiten Basschors mit dem Detailstift 0,2 mm gezeichnet, das Modell behält alle 62. Decke, Boden und Gurte sind wahre Platten; die Schlägel behalten ihre 5-mm-Schäfte. Blanker Lack neben den Stegen und Rosetten stehen nur im Grundriss, die gescheuerte lange Zarge nur in der Seitenansicht, die abgestoßenen Füße und die Schlägelleder nur in der Vorderansicht."),
        "hatching": NO_HATCH,
        "styles": STYLE,
        "overlays": T("Thermal regions per part; the structural view draws legs, rest bars, stretchers, straps and box as members, bolts and cleats as joints and one mass mark per massive bone.", "Thermische Regionen je Teil; die Tragwerksansicht zeigt Beine, Auflagestäbe, Streben, Gurte und Kasten als Stäbe, Schrauben und Leisten als Gelenke und eine Massenmarke je massebehaftetem Knochen."),
    },
    100: {
        "silhouette": T("At 1:100 the dulcimer is 10.5 x 4.5 mm on paper: the same three views with the box as back, frame and soundboard, two bridges and fifteen strings, the stand as four legs, rest bars, stretchers and straps.", "Bei 1:100 ist das Hackbrett 10,5 x 4,5 mm groß: dieselben drei Ansichten mit dem Kasten als Boden, Rahmen und Decke, zwei Stegen und fünfzehn Saiten, der Ständer als vier Beine, Auflagestäbe, Streben und Gurte."),
        "retained": T("Trapezoid with the chipped corner drawn as a 25 mm cut, back, frame, soundboard, two bridges 15 mm wide, eight treble and seven bass strings breaking over their bridge above the open sound holes, handle with a 15 mm grip bar, the hammer rack, two hammers as tapered sticks with a head; the stand complete without bolts.", "Trapez mit der abgestoßenen Ecke als 25-mm-Schnitt, Boden, Rahmen, Decke, zwei 15 mm breite Stege, acht Diskant- und sieben Basssaiten mit dem Knick über ihrem Steg über den offenen Schalllöchern, Griff mit 15-mm-Griffstange, der Schlägelhalter, zwei Schlägel als verjüngte Stäbe mit Kopf; der Ständer vollständig ohne Schrauben."),
        "merged": T("The 62 strings are typified as 15 rods of 3 mm, 48 mm apart in each half; side bridges and pins are one texture field on the right pin block; the cleats join the back.", "Die 62 Saiten sind als 15 Stäbe von 3 mm im Abstand von 48 mm je Hälfte typisiert; Seitenstege und Wirbel sind ein Texturfeld auf dem rechten Stimmstock; die Leisten gehen im Boden auf."),
        "omitted": T("Pivot bolts, cleats, rosettes, hitch pins, the worn patch at the bass bridge, scuffed feet and hammer pads.", "Gelenkschrauben, Leisten, Rosetten, Anhängestifte, die blanke Stelle am Basssteg, abgestoßene Füße und Schlägelleder."),
        "thinElements": T("Legs (22 x 40 mm), hammers and straps keep their true section and print with the body and detail pens; the typified strings are 3 mm thick (0.03 mm on paper) and print as detail lines; the drawings show the treble strings only, 0.48 mm apart in plan and two of them in the side elevation.", "Beine (22 x 40 mm), Schlägel und Gurte behalten ihren wahren Querschnitt und drucken mit Körper- und Detailstift; die typisierten Saiten sind 3 mm dick (0,03 mm auf Papier) und drucken als Detaillinien; die Zeichnungen zeigen nur die Diskantsaiten, im Grundriss 0,48 mm auseinander und zwei davon in der Seitenansicht."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body pen 0.25 mm, detail pen 0.2 mm, texture pen 0.1 mm.", "Körperstift 0,25 mm, Detailstift 0,2 mm, Texturstift 0,1 mm."),
        "overlays": T("Thermal regions per part, merged fittings as texture; structural members as at 1:50 without bolts and cleats.", "Thermische Regionen je Teil, zusammengefasste Beschläge als Textur; Tragwerksstäbe wie bei 1:50 ohne Schrauben und Leisten."),
    },
    200: {
        "silhouette": T("At 1:200 the dulcimer is 5.3 x 2.3 mm on paper: a tilted trapezoid box on a crossed stand, the light soundboard with two sound holes, two dark bridges and a few strings.", "Bei 1:200 ist das Hackbrett 5,3 x 2,3 mm groß: ein geneigter Trapezkasten auf einem gekreuzten Ständer, die helle Decke mit zwei Schalllöchern, zwei dunklen Stegen und wenigen Saiten."),
        "retained": T("Overall 1.05 x 1.05 x 0.65 m; the box as back, frame and soundboard with a plain four-corner trapezoid, the two sound holes, two bridges 30 mm wide, four treble and three bass strings, the hammer rack as a 30 mm block, two hammers as plain sticks; four legs, two rest bars, two stretchers and the straps.", "Gesamt 1,05 x 1,05 x 0,65 m; der Kasten als Boden, Rahmen und Decke mit schlichtem viereckigem Trapez, die zwei Schalllöcher, zwei 30 mm breite Stege, vier Diskant- und drei Basssaiten, der Schlägelhalter als 30-mm-Block, zwei Schlägel als schlichte Stäbe; vier Beine, zwei Auflagestäbe, zwei Streben und die Gurte."),
        "merged": T("Pins and the worn patch are texture outlines in plan; the 62 strings are typified as seven rods of 4 mm, 50 mm apart, of which the plan draws the four of the treble bridge.", "Wirbel und die blanke Stelle sind Texturumrisse im Grundriss; die 62 Saiten sind als sieben Stäbe von 4 mm im Abstand von 50 mm typisiert, von denen der Grundriss die vier des Diskantstegs zeichnet."),
        "omitted": T("Handle, cleats, the chipped corner, pivot bolts and every small trace of use.", "Griff, Leisten, die abgestoßene Ecke, Gelenkschrauben und jede kleine Gebrauchsspur."),
        "thinElements": T("Legs, stretchers and hammers are true slender rods, the strings typified ones; soundboard, back and straps are true sheets; all print with the 0.25 and 0.2 mm pens.", "Beine, Streben und Schlägel sind wahre schlanke Stäbe, die Saiten typisierte; Decke, Boden und Gurte sind wahre Platten; alle drucken mit den Stiften 0,25 und 0,2 mm."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body pen 0.25 mm, detail pen 0.2 mm, texture pen 0.1 mm.", "Körperstift 0,25 mm, Detailstift 0,2 mm, Texturstift 0,1 mm."),
        "overlays": T("Every region keeps one shape; merged parts are texture outlines on their region.", "Jede Region behält eine Form; zusammengefasste Teile sind Texturumrisse auf ihrer Region."),
    },
    500: {
        "silhouette": T("At 1:500 the dulcimer is 2.1 x 0.9 mm on paper: a tilted trapezoid plate on two crossed pairs of stout legs.", "Bei 1:500 ist das Hackbrett 2,1 x 0,9 mm groß: eine geneigte Trapezplatte auf zwei gekreuzten Paaren kräftiger Beine."),
        "retained": T("Overall 1.05 x 1.08 x 0.68 m; the trapezoid, its tilt of 15 degrees, the crossed legs and the two rest bars; on the plate the light soundboard with both dark bridges.", "Gesamt 1,05 x 1,08 x 0,68 m; das Trapez, seine Neigung von 15 Grad, die gekreuzten Beine und die zwei Auflagestäbe; auf der Platte die helle Decke mit beiden dunklen Stegen."),
        "merged": T("Widened to the 75 mm feature: the box with bridges and strings to one plate of 105 mm, the legs from 22 x 40 to 75 x 85 mm standing side by side, the rest bars from 32 to 75 mm.", "Auf das Merkmal von 75 mm verbreitert: der Kasten samt Stegen und Saiten zu einer Platte von 105 mm, die Beine von 22 x 40 auf 75 x 85 mm nebeneinander, die Auflagestäbe von 32 auf 75 mm."),
        "omitted": T("Hammer rack, sound holes, stretchers, cleats and bolts; soundboard, both bridges (75 mm wide, the bass bridge moved 4 percent of the span inwards to stay clear of the pins), the worn strip, three strings, two hammers as separate sticks with a head (moved between the bridges), pins, handle and straps remain as texture faces.", "Schlägelhalter, Schalllöcher, Streben, Leisten und Schrauben; Decke, beide Stege (75 mm breit, der Basssteg um 4 Prozent der Saitenlänge nach innen gerückt, frei von den Wirbeln), der blanke Streifen, drei Saiten, zwei Schlägel als getrennte Stäbe mit Kopf (zwischen die Stege gerückt), Wirbel, Griff und Gurte bleiben als Texturflächen."),
        "thinElements": T("Nothing thinner than 75 mm (0.15 mm on paper at 1:500) is drawn as a body; the body pen of 0.18 mm carries every outline to 1:1000. The plan keeps clean: soundboard, both bridges, pins and one string; the worn strip and one hammer are lines of the side elevation only.", "Nichts unter 75 mm (0,15 mm auf Papier bei 1:500) wird als Körper gezeichnet; der Körperstift von 0,18 mm trägt jeden Umriss bis 1:1000. Der Grundriss bleibt klar: Decke, beide Stege, Wirbel und eine Saite; der blanke Streifen und ein Schlägel sind Linien nur der Seitenansicht."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body pen 0.18 mm, texture pen 0.1 mm.", "Körperstift 0,18 mm, Texturstift 0,1 mm."),
        "overlays": T("Every region that is left keeps one shape or texture face; members are the widened bodies.", "Jede verbliebene Region behält eine Form oder Texturfläche; Stäbe sind die verbreiterten Körper."),
    },
}

VOL_DECISIONS = {
    50: [T("Body for the 7.5 mm feature. The dulcimer is hollow: a 6 mm plywood back, a frame ring of two 22 mm rails and two 70 mm pin blocks (1.05 m long rail, 0.49 m short rail, 0.45 m deep, 80 mm high), a 6 mm soundboard set 2 mm below the rail tops with two open sound holes of 70 mm; side bridges 12 mm high, the tuning pins as one strip, treble bridge at two fifths and bass bridge at four fifths of the string span, 26 mm high; 62 strings as slender capsules of 0.8 mm in two segments each, rising from the side bridges to their own bridge. The near right corner is knocked off by 20 mm.",
           "Körper für das Merkmal von 7,5 mm. Das Hackbrett ist hohl: ein 6-mm-Sperrholzboden, ein Rahmenring aus zwei 22-mm-Zargen und zwei 70-mm-Stimmstöcken (lange Zarge 1,05 m, kurze 0,49 m, 0,45 m tief, 80 mm hoch), eine 6-mm-Decke 2 mm unter den Zargenoberkanten mit zwei offenen Schalllöchern von 70 mm; Seitenstege 12 mm hoch, die Stimmwirbel als ein Streifen, Diskantsteg bei zwei Fünfteln und Basssteg bei vier Fünfteln der Saitenlänge, 26 mm hoch; 62 Saiten als schlanke Kapseln von 0,8 mm in je zwei Abschnitten, von den Seitenstegen zu ihrem Steg ansteigend. Die vordere rechte Ecke ist um 20 mm abgestoßen."),
         T("Hammer rack: one maple strip of 76 x 50 x 12 mm on the edge of the soundboard behind the long rail with two through holes of 13 x 13 mm; the 10 mm grips pass, the 16 mm heads do not, so the hammers hang by their heads when the dulcimer is carried. Hammers: one extruded side profile each, 220 mm long, 10 mm wide, grip 10 mm, shaft 5 mm, head 16 mm. Stand: four legs of 22 x 40 mm as true sections with level-cut feet, crossing at the pivot bolts 0.60 m above the floor, rest bars of 32 mm and stretchers of 24 mm as capsules through the legs, each webbing strap of 45 x 2 mm as two halves that turn on their rest bar and meet under the back. Traces of use as texture sheets: lacquer worn through beside both bridges, the scuffed long rail, the raw wood of the chipped corner, the scuffed feet and the leather pads of the hammers.",
           "Schlägelhalter: eine Ahornleiste von 76 x 50 x 12 mm auf dem Rand der Decke hinter der langen Zarge mit zwei Durchgangslöchern von 13 x 13 mm; die 10-mm-Griffe gehen hindurch, die 16-mm-Köpfe nicht, so hängen die Schlägel beim Tragen an ihren Köpfen. Schlägel: je ein extrudiertes Seitenprofil, 220 mm lang, 10 mm breit, Griff 10 mm, Schaft 5 mm, Kopf 16 mm. Ständer: vier Beine von 22 x 40 mm als wahre Querschnitte mit waagrecht geschnittenen Füßen, gekreuzt an den Gelenkschrauben 0,60 m über dem Boden, Auflagestäbe von 32 mm und Streben von 24 mm als Kapseln durch die Beine, jeder Gurt von 45 x 2 mm als zwei Hälften, die um ihren Auflagestab drehen und sich unter dem Boden treffen. Gebrauchsspuren als Texturflächen: neben beiden Stegen durchgescheuerter Lack, die gescheuerte lange Zarge, das rohe Holz der abgestoßenen Ecke, die abgestoßenen Füße und die Lederauflagen der Schlägel."),
         T("Thermal: every region by reference to its body solids. Structure: legs, rest bars, stretchers, back, frame, soundboard and hammers as members; straps, pivot bolts and cleats as joints; one mass mark per massive bone.",
           "Thermik: jede Region über Verweise auf ihre Körper. Tragwerk: Beine, Auflagestäbe, Streben, Boden, Rahmen, Decke und Schlägel als Stäbe; Gurte, Gelenkschrauben und Leisten als Gelenke; eine Massenmarke je massebehaftetem Knochen.")],
    100: [T("Body for the 15 mm feature, drawn anew: the hollow box with back, frame ring and the soundboard sheet with its two sound holes, the chipped corner as a 25 mm cut, two bridges widened to 15 mm, the 62 strings typified as 15 slender rods of 3 mm that break over their bridge, so that sound holes, bridges and the worn patch stay visible between them, the handle with a 15 mm grip bar, the hammer rack as a strip 15 mm deep with two holes; the hammers as tapered sticks with a head; the stand with legs, rest bars, stretchers and straps at their true sections; pin field and worn lacquer as textures.",
            "Körper für das Merkmal von 15 mm, neu gezeichnet: der hohle Kasten mit Boden, Rahmenring und der Deckenplatte mit ihren zwei Schalllöchern, die abgestoßene Ecke als 25-mm-Schnitt, zwei auf 15 mm verbreiterte Stege, die 62 Saiten typisiert als 15 schlanke Stäbe von 3 mm mit dem Knick über ihrem Steg, sodass Schalllöcher, Stege und die blanke Stelle dazwischen sichtbar bleiben, der Griff mit 15-mm-Griffstange, der Schlägelhalter als 15 mm tiefe Leiste mit zwei Löchern; die Schlägel als verjüngte Stäbe mit Kopf; der Ständer mit Beinen, Auflagestäben, Streben und Gurten in wahren Querschnitten; Wirbelfeld und blanker Lack als Texturen."),
          T("Thermal by reference: the 15 rods of 3 mm have nearly the surface of the 62 true strings of 0.8 mm; structure as at 1:50 without bolts and cleats.", "Thermik über Verweise: die 15 Stäbe von 3 mm haben fast die Oberfläche der 62 wahren Saiten von 0,8 mm; Tragwerk wie bei 1:50 ohne Schrauben und Leisten.")],
    200: [T("Body for the 30 mm feature: the hollow box as back sheet, frame ring of a plain four-corner trapezoid and soundboard sheet with two eight-sided sound holes, two bridges of 30 mm standing on it at their true height, the strings typified as seven slender rods of 4 mm that leave the sound holes open to view, the hammer rack as a block 30 mm deep; two hammers as plain sticks of 10 mm; the stand with legs and stretchers as true slender rods, rest bars of 32 mm and the straps as sheets; pin field and worn lacquer as texture faces.",
            "Körper für das Merkmal von 30 mm: der hohle Kasten als Bodenplatte, Rahmenring eines schlichten viereckigen Trapezes und Deckenplatte mit zwei achteckigen Schalllöchern, zwei Stege von 30 mm in wahrer Höhe darauf, die Saiten typisiert als sieben schlanke Stäbe von 4 mm, die den Blick auf die Schalllöcher frei lassen, der Schlägelhalter als 30 mm tiefer Block; zwei Schlägel als schlichte Stäbe von 10 mm; der Ständer mit Beinen und Streben als wahre schlanke Stäbe, Auflagestäbe von 32 mm und die Gurte als Platten; Wirbelfeld und blanker Lack als Texturflächen."),
          T("Thermal by reference, every region but the handle keeps a solid; structure: legs, rest bars, stretchers, box and hammers as members, straps as joints, one mass mark per massive bone.", "Thermik über Verweise, jede Region außer dem Griff behält einen Körper; Tragwerk: Beine, Auflagestäbe, Streben, Kasten und Schlägel als Stäbe, Gurte als Gelenke, eine Massenmarke je massebehaftetem Knochen.")],
    500: [T("Body for the 75 mm feature, widened and stated: the dulcimer as one trapezoid plate of 105 mm (box 80 mm with bridges and strings), four legs of 75 x 85 mm standing side by side (true 22 x 40 mm, one beside the other), two rest bars of 75 mm (true 32 mm) set lower so that they still touch the back; soundboard, treble and bass bridge, worn strip, three strings, two hammer sticks, pins, handle, back and straps as texture faces. The hammer rack and the stretchers are below the feature and left out.",
            "Körper für das Merkmal von 75 mm, verbreitert und benannt: das Hackbrett als eine Trapezplatte von 105 mm (Kasten 80 mm mit Stegen und Saiten), vier Beine von 75 x 85 mm nebeneinander (wahr 22 x 40 mm, eines neben dem anderen), zwei Auflagestäbe von 75 mm (wahr 32 mm), tiefer gesetzt, damit sie den Boden weiter berühren; Decke, Diskant- und Basssteg, blanker Streifen, drei Saiten, zwei Schlägelstäbe, Wirbel, Griff, Boden und Gurte als Texturflächen. Der Schlägelhalter und die Streben liegen unter dem Merkmal und entfallen."),
          T("Thermal by reference; structure: the widened bodies as members and one mass mark for each frame and the dulcimer.", "Thermik über Verweise; Tragwerk: die verbreiterten Körper als Stäbe und je eine Massenmarke für jeden Rahmen und das Hackbrett.")],
}

TAG_TITLES = json.loads((HERE.parent.parent / "tags.json").read_text())
NEW_TAGS = {"hammered-dulcimer": T("hammered dulcimer", "Hackbrett"), "hammers": T("hammers", "Schlägel")}
TAGS = ["used", "instrument", "music", "second-hand", "strings", "folk", "percussion", "chordophone", "hammered-dulcimer", "hammers", "x-stand", "instrument-stand", "folding", "birch-plywood", "maple", "beech", "leather", "object"]


def representation(s, parts):
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": [], "geometry": {v: shapes_of(parts, v) for v in VIEWS}, "decisions": REP_DECISIONS[s]}


def volume(s, parts):
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in parts if not p.flags.get("drawn")], "thermal": thermal_list(s, parts), "structure": structure_list(s, parts), "decisions": VOL_DECISIONS[s]}


def document():
    parts = {s: all_parts(s) for s in (50, 100, 200, 500)}
    lo, hi = bbox(parts[50])
    dims = {"heightM": round(hi[1] - lo[1], 3), "widthM": round(hi[0] - lo[0], 3), "depthM": round(hi[2] - lo[2], 3), "massKg": round(sum(kg for kg, _ in MASS.values()), 3)}
    asset = {
        "id": "used-hammered-dulcimer", "category": "objects",
        "title": T("Used Hammered Dulcimer", "Gebrauchtes Hackbrett"),
        "summary": T("A second-hand trapezoid hammered dulcimer with 62 strings in 31 courses over a treble and a bass bridge, 1.05 m along the long rail, 0.49 m along the short one and 0.45 m deep, shown with its two maple hammers on a folding beech scissor stand for playing standing, the long rail 0.86 m above the floor and the top tilted 15 degrees towards the player: the lacquer of the soundboard is worn through beside both bridges, the long rail is scuffed, the near right corner is knocked off and the feet of the stand are scuffed. The dulcimer is carried by the leather handle of its long rail, the hammers hanging in a maple rack behind that rail; the stand folds flat.",
                     "Ein gebrauchtes trapezförmiges Hackbrett mit 62 Saiten in 31 Chören über Diskant- und Basssteg, 1,05 m an der langen Zarge, 0,49 m an der kurzen und 0,45 m tief, gezeigt mit seinen zwei Ahornschlägeln auf einem klappbaren Scherenständer aus Buche zum Spiel im Stehen, die lange Zarge 0,86 m über dem Boden und die Oberseite 15 Grad zum Spieler geneigt: der Lack der Decke ist neben beiden Stegen durchgescheuert, die lange Zarge ist gescheuert, die vordere rechte Ecke ist abgestoßen und die Füße des Ständers sind abgestoßen. Das Hackbrett wird am Ledergriff seiner langen Zarge getragen, die Schlägel hängen hinter dieser Zarge in einem Ahornhalter; der Ständer lässt sich flach zusammenlegen."),
        "tags": [{"id": t, "title": NEW_TAGS.get(t) or TAG_TITLES[t]} for t in TAGS],
        "provenance": {"author": "Semio staffage content (used and reclaimed completion, row 46)", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES,
                       "notes": T("Type reference: a 16/15 hammered dulcimer of the kind folk workshops have built since the 1970s (no maker, no label text): trapezoid box of maple rails and pin blocks with plywood plates, 16 treble and 15 bass courses of two strings, with two hammers and a wooden scissor stand. The overall dimensions and the mass follow the search summary of one maker's specification page, which was not opened; stand, hammers, string load and every section are authored estimates; nothing is measured. Standards and literature are cited from general knowledge; the documents were not opened for this model. The mass of the dulcimer is the listed value, not envelope volume times density.",
                                  "Typreferenz: ein Hackbrett 16/15, wie es Werkstätten der Folkszene seit den 1970er-Jahren bauen (ohne Hersteller, ohne Zetteltext): Trapezkasten aus Ahornzargen und Stimmstöcken mit Sperrholzplatten, 16 Diskant- und 15 Basschöre zu je zwei Saiten, mit zwei Schlägeln und einem hölzernen Scherenständer. Gesamtmaße und Masse folgen der Suchzusammenfassung der Datenseite eines Herstellers, die nicht geöffnet wurde; Ständer, Schlägel, Saitenzug und alle Querschnitte sind Schätzungen; nichts ist gemessen. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet. Die Masse des Hackbretts ist der gelistete Wert, nicht Hüllvolumen mal Dichte.")},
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
            "assumptions": [T("An acoustic instrument in a heated shop: every surface is passive, dulcimer, hammers and stand draw no power (passive, 0 W). There is no breath stream through a struck string instrument, hence no emitter.",
                              "Ein akustisches Instrument in einem beheizten Laden: jede Fläche ist passiv, Hackbrett, Schlägel und Ständer nehmen keine Leistung auf (passiv, 0 W). Durch ein geschlagenes Saiteninstrument geht kein Atemstrom, daher kein Emitter."),
                            T("Played, the hands (33 degrees C) hold 30 percent of the hammers and the forearms brush a tenth of the worn surfaces; carried, the hand covers 60 percent of the leather handle; packed, 40 percent of the back lie on the folded stand.",
                              "Beim Spiel halten die Hände (33 Grad C) 30 Prozent der Schlägel und die Unterarme streifen ein Zehntel der blanken Flächen; getragen bedeckt die Hand 60 Prozent des Ledergriffs; gepackt liegen 40 Prozent des Bodens auf dem zusammengelegten Ständer."),
                            T("Aged surfaces: wood worn bare absorbs less (0.45) and emits slightly more (0.92) than the lacquered soundboard (0.6, 0.9); tarnished strings and nickel plating emit 0.25 to 0.3 instead of about 0.1 when new (authored estimates after Incropera).",
                              "Gealterte Flächen: blank gescheuertes Holz absorbiert weniger (0,45) und strahlt etwas mehr ab (0,92) als die lackierte Decke (0,6; 0,9); angelaufene Saiten und Vernickelung strahlen 0,25 bis 0,3 statt etwa 0,1 im Neuzustand ab (Schätzungen nach Incropera).")],
        },
        "structure": {"gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
                      "assumptions": [T("Stored and played, the 10.4 kg stand on the four feet of the scissor stand (one contact of 0.56 x 0.64 m, friction 0.5): the 6.8 kg dulcimer bears through the two straps on the rest bars, its cleats hold it against sliding down the 15 degree tilt, the straps limit the spread of the frames. Carried, the hand in the handle (pin) takes the dulcimer and the hammers while the stand stays on its feet; packed, the folded stand lies flat and carries the dulcimer.",
                                        "Gelagert und gespielt stehen die 10,4 kg auf den vier Füßen des Scherenständers (ein Kontakt von 0,56 x 0,64 m, Reibung 0,5): das 6,8 kg schwere Hackbrett lagert über die zwei Gurte auf den Auflagestäben, seine Leisten halten es gegen das Abrutschen auf der 15-Grad-Neigung, die Gurte begrenzen die Spreizung der Rahmen. Getragen nimmt die Hand im Griff (Gelenk) Hackbrett und Schlägel auf, während der Ständer stehen bleibt; gepackt liegt der zusammengelegte Ständer flach und trägt das Hackbrett."),
                                      T("The 62 strings pull together about 7.44 kN (62 x 120 N) between the hitch pins of the left and the tuning pins of the right pin block; this self-equilibrated pair compresses the rails, the soundboard and the back in every pose. The down-bearing on the bridges is taken by the inner bracing, which is not modelled.",
                                        "Die 62 Saiten ziehen zusammen etwa 7,44 kN (62 x 120 N) zwischen den Anhängestiften des linken und den Stimmwirbeln des rechten Stimmstocks; dieses in sich ausgeglichene Paar drückt Zargen, Decke und Boden in jeder Haltung. Den Stegdruck nimmt die innere Beleistung auf, die nicht modelliert ist."),
                                      T("Played, each hammer stroke peaks at 3 N on the strings; the solver takes the asset as one rigid body on the contact of the feet.", "Beim Spiel gipfelt jeder Schlag bei 3 N auf den Saiten; der Löser behandelt das Objekt als einen starren Körper auf dem Kontakt der Füße.")],
                      "clinical": False},
        "volumes": {str(s): volume(s, parts[s]) for s in (50, 100, 200, 500)},
        "presentation": {"defaultPose": "stored", "defaultClip": "strike", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


if __name__ == "__main__":
    doc = document()
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n")
    print(f"[DEBUG] wrote {HERE / '🔣️.json'} dims {doc['asset']['dimensions']}")
