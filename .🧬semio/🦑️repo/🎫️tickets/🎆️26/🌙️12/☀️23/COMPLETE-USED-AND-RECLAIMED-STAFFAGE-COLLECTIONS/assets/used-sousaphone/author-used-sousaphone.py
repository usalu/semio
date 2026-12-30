"""🎺️ Authoritative generator of the staffage asset `used-sousaphone`: every hand-chosen number of the used BB flat brass sousaphone with its detachable bell, three piston valves, leadpipe with tuning bits and mouthpiece lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-sousaphone.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

The instrument is designed in the playing frame P of a standing player (x ahead, y up, z to the player's left, feet at the origin) and every part is carried into the rest frame of its bone; the rest pose of the rig is the instrument lying on the floor, found by letting the rigid body settle on its three lowest points under its centre of mass. Every physical part is defined once per scale and written twice: as a 3D solid of the `volumes` lists and as a 2D shape of the same body (a loft, a revolved or an extruded solid placement), so the three views and the model agree in every pose and clip instant. Each scale has its own hand-drawn part list.

@see ../../brief.md
@see ../../../../../🌙️11/☀️22/USED-MUSICAL-INSTRUMENTS-STAFFAGE-COLLECTION/brief.md
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md
"""
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TAU = 2 * math.pi


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🌐️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(x):
    """✂️ Rounds a number to a micrometre for the document."""
    return round(x + 0.0, 6)


def pts(points):
    """📍️ Rounds a 2D point list."""
    return [[r6(a), r6(b)] for a, b in points]


def area2(poly):
    """📐️ Signed area of a closed polygon."""
    return sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly))) / 2


def ccw(poly):
    """🔄️ The polygon in counter-clockwise order."""
    return list(poly) if area2(poly) > 0 else list(poly)[::-1]


def rect(a0, a1, b0, b1):
    """⬛️ A rectangle as a polygon."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def half_outline(profile):
    """✏️ A revolve profile (axial, radial) closed to the axis for a mirrored 2D revolved shape."""
    return [(profile[0][0], 0.0)] + list(profile) + [(profile[-1][0], 0.0)]


def shell_loop(profile, wall):
    """🔔️ Closed loop of a spun shell: outer flare forward, inner flare back one wall thickness in (first point repeated)."""
    loop = list(profile) + [(a, max(r - wall, 0.0005)) for a, r in reversed(profile)]
    return loop + [loop[0]]


def torus(a, r, ring, n=10):
    """🍩️ A closed loop profile of a ring of wire radius `ring` at axial a and radius r (first point repeated)."""
    loop = [(a + ring * math.cos(TAU * k / n), r + ring * math.sin(TAU * k / n)) for k in range(n)]
    return loop + [loop[0]]


def revolve_area(profile):
    """🥁️ Lateral surface of a revolve profile polyline (Pappus)."""
    return sum(TAU * (r0 + r1) / 2 * math.hypot(a1 - a0, r1 - r0) for (a0, r0), (a1, r1) in zip(profile, profile[1:]))


# ---------------------------------------------------------------- vectors and rotations
def add(a, b):
    """➕️ Sum of two vectors."""
    return [a[i] + b[i] for i in range(3)]


def sub(a, b):
    """➖️ Difference of two vectors."""
    return [a[i] - b[i] for i in range(3)]


def mulv(a, k):
    """🔢️ A vector times a number."""
    return [c * k for c in a]


def dot(a, b):
    """⚫️ Scalar product."""
    return sum(a[i] * b[i] for i in range(3))


def cross(a, b):
    """❎️ Component cross product."""
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def norm(v):
    """🧭️ A unit vector."""
    n = math.sqrt(dot(v, v))
    return [c / n for c in v]


def dist(a, b):
    """📏️ Distance of two points."""
    return math.sqrt(sum((a[i] - b[i]) ** 2 for i in range(3)))


def perp(v, axis):
    """📐️ The unit part of v perpendicular to a unit axis."""
    return norm(sub(v, mulv(axis, dot(v, axis))))


def along(p, *steps):
    """🚶️ A point moved by `(direction, distance)` steps."""
    for d, k in steps:
        p = add(p, mulv(d, k))
    return p


def mul(a, b):
    """✖️ Product of two 3 x 3 matrices."""
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def transpose(a):
    """🔃️ Transpose of a 3 x 3 matrix."""
    return [[a[j][i] for j in range(3)] for i in range(3)]


def apply(m, v):
    """🎯️ A matrix times a vector."""
    return [sum(m[i][k] * v[k] for k in range(3)) for i in range(3)]


def columns(u, v, w):
    """🏛️ The rotation whose columns are the images of u, v and w."""
    return [[u[i], v[i], w[i]] for i in range(3)]


def rot(a, b, t):
    """🧮️ The rest or offset rotation of a bone: about w by the angle, then about v by the abduction, then about u by the twist (columns are the images of u, v, w)."""
    ca, sa, cb, sb, ct, st = math.cos(math.radians(a)), math.sin(math.radians(a)), math.cos(math.radians(b)), math.sin(math.radians(b)), math.cos(math.radians(t)), math.sin(math.radians(t))
    return mul(mul([[ca, -sa, 0], [sa, ca, 0], [0, 0, 1]], [[cb, 0, -sb], [0, 1, 0], [sb, 0, cb]]), [[1, 0, 0], [0, ct, st], [0, -st, ct]])


def angles(m):
    """🧷️ Angle, abduction and twist in degrees of a rotation matrix (the inverse of `rot`)."""
    b = math.degrees(math.asin(max(-1.0, min(1.0, m[2][0]))))
    a = math.degrees(math.atan2(m[1][0], m[0][0]))
    rest = mul(transpose(rot(a, b, 0)), m)
    return round(a, 4), round(b, 4), round(math.degrees(math.atan2(rest[1][2], rest[1][1])), 4)


def quaternion(m):
    """🌀️ The unit quaternion [x, y, z, w] of a rotation matrix."""
    tr = m[0][0] + m[1][1] + m[2][2]
    if tr > 0:
        s = math.sqrt(tr + 1.0) * 2
        q = [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, 0.25 * s]
    elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
        s = math.sqrt(1.0 + m[0][0] - m[1][1] - m[2][2]) * 2
        q = [0.25 * s, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    elif m[1][1] > m[2][2]:
        s = math.sqrt(1.0 + m[1][1] - m[0][0] - m[2][2]) * 2
        q = [(m[0][1] + m[1][0]) / s, 0.25 * s, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    else:
        s = math.sqrt(1.0 + m[2][2] - m[0][0] - m[1][1]) * 2
        q = [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, 0.25 * s, (m[1][0] - m[0][1]) / s]
    n = math.sqrt(sum(c * c for c in q))
    return [round(c / n, 7) for c in q]


def fillet(points, radii, r0, r1, step_deg=15.0):
    """🪈️ A tube centre line through control points with rounded corners (one fillet radius per inner point), sampled into (point, tube radius) with the radius running linearly along the length from r0 to r1."""
    out = [list(points[0])]
    for i in range(1, len(points) - 1):
        p, a, b = points[i], norm(sub(points[i], points[i - 1])), norm(sub(points[i + 1], points[i]))
        c = max(-1.0, min(1.0, dot(a, b)))
        phi = math.acos(c)
        if phi < 1e-6:
            continue
        tl = radii[i - 1] * math.tan(phi / 2)
        start = sub(p, mulv(a, tl))
        n = perp(b, a)
        centre = add(start, mulv(n, radii[i - 1]))
        steps = max(2, int(math.ceil(math.degrees(phi) / step_deg)))
        for k in range(steps + 1):
            t = phi * k / steps
            out.append(along(centre, (n, -radii[i - 1] * math.cos(t)), (a, radii[i - 1] * math.sin(t))))
    out.append(list(points[-1]))
    clean = [out[0]]
    for q in out[1:]:
        if dist(q, clean[-1]) > 1e-5:
            clean.append(q)
    total = sum(dist(p, q) for p, q in zip(clean, clean[1:]))
    res, s = [], 0.0
    for i, p in enumerate(clean):
        if i:
            s += dist(p, clean[i - 1])
        res.append((p, r0 + (r1 - r0) * s / total))
    return res


# ---------------------------------------------------------------- reference numbers (report table)
RHO_BRASS, RHO_NS = 8530.0, 8700.0
WALL_BODY, WALL_SMALL, WALL_BELL = 0.00055, 0.0005, 0.0005
BORE = 0.01864
BELL_D = 0.660
TARGET_KG = 12.7

SHOULDER = [0.0, 1.44, 0.19]
LIPS = [0.09, 1.50, 0.0]
TILT_SIDE, TURN, DROP = 38.0, 15.0, 12.0
D1 = [0.0, math.cos(math.radians(TILT_SIDE)), math.sin(math.radians(TILT_SIDE))]
_F = [math.cos(math.radians(TURN)) * math.cos(math.radians(DROP)), -math.sin(math.radians(DROP)), -math.sin(math.radians(TURN)) * math.cos(math.radians(DROP))]
D2 = perp(_F, D1)
VN = cross(D1, D2)
UP, AHEAD, LEFT = [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]

RING = 0.36
TURNS = 1.5
R_END, R_TAPER = 0.074, 0.040
DENT_AT, DENT_HALF, DENT_DEPTH = 318.0, 12.0, 0.011
PATCH = (232.0, 246.0)
WEAR_SHOULDER = (432.0, 468.0)
WEAR_HAND = (336.0, 356.0)


def tube_r(s):
    """📯️ Outside radius of the conical body tube s turns before its large end at the back of the ring."""
    return R_END - R_TAPER * s


def tube_v(s):
    """🌀️ Height of the tube centre above the plane of the last turn: each turn lies beside the one a turn later, 4 mm clear."""
    return 0.152 * s - 0.040 * s * s


S_TOP = 0.75
CENTRE = along(SHOULDER, (D1, -(RING - tube_r(S_TOP))), (VN, -tube_v(S_TOP)))
BODY_R = columns(D2, VN, D1)


def ring_local(theta, v=0.0, radius=RING):
    """⭕️ A point of the ring in the body frame (u towards the front of the ring, v its normal, w towards the shoulder) at the angle theta from the front."""
    return [radius * math.cos(math.radians(theta)), v, radius * math.sin(math.radians(theta))]


def helix_sections(th0, th1, step, grow=0.0, rmin=0.0, dent=False, flat=None):
    """🐚️ Loft sections (u, v, w, rx, ry) of the body tube from the angle th0 down to th1, in the body frame; `dent` presses the outer side of the bow in at DENT_AT."""
    n = max(1, int(round(abs(th0 - th1) / step)))
    thetas = [th0 + (th1 - th0) * k / n for k in range(n + 1)]
    if dent:
        thetas = sorted({th for th in thetas if abs(th - DENT_AT) > DENT_HALF + 3.0} | {DENT_AT + 3.0 * k for k in range(-4, 5)}, reverse=True)
    out = []
    for th in thetas:
        s = (th - 180.0) / 360.0
        r = max(tube_r(s), rmin) + grow
        d = DENT_DEPTH * math.cos(math.pi / 2 * (th - DENT_AT) / DENT_HALF) ** 2 if dent and abs(th - DENT_AT) < DENT_HALF else 0.0
        p = ring_local(th, tube_v(s) if flat is None else flat, RING - d / 2)
        out.append((p[0], p[1], p[2], r - d / 2, r))
    return out


def body_to_p(q):
    """🌍️ A body-frame point in the playing frame."""
    return add(CENTRE, apply(BODY_R, q))


HELIX_START = body_to_p(ring_local(720.0, tube_v(TURNS)))
BACK = body_to_p(ring_local(180.0))
COLLAR_Y, STEM, ELBOW_R, NECK_R = 1.70, 0.13, 0.19, 0.30
R_COLLAR, R_THROAT = 0.080, 0.105
_c1 = along(BACK, (D1, 0.125))
COLLAR = [_c1[0], COLLAR_Y, _c1[2]]
NECK_CTRL = [BACK, _c1, COLLAR]
ELBOW_CORNER = along(COLLAR, (UP, STEM + ELBOW_R))
THROAT = along(ELBOW_CORNER, (AHEAD, ELBOW_R))
FLARE = [(0.0, 0.1050), (0.060, 0.1140), (0.120, 0.1300), (0.175, 0.1560), (0.225, 0.1900), (0.265, 0.2300), (0.297, 0.2690), (0.322, 0.3020), (0.340, 0.3240), (0.350, 0.3300)]
FLARE_L = FLARE[-1][0]
BEAD = (FLARE_L + 0.0006, 0.3300, 0.0035)

V_AXIS = norm([-0.22, 0.975, 0.0])
V_OUT = perp([0.94, 0.0, 0.35], V_AXIS)
V_ROW = cross(V_AXIS, V_OUT)
V_PITCH = 0.046
V2 = [0.175, 1.190, -0.040]
VALVES = [along(V2, (V_ROW, (i - 1) * V_PITCH)) for i in range(3)]
CASING_R, CASING_LO, CASING_HI, CAP_HI = 0.0185, -0.068, 0.058, 0.066
STROKE = 0.022
STEM_L, STEM_R, BUTTON_R, BUTTON_H = 0.026, 0.0045, 0.012, 0.007
SLIDE_R = 0.0095
SLIDE_LEN = (0.070, 0.040, 0.085)
SLIDE_HALF = 0.013
MP_DIR = norm([0.94, -0.34, -0.03])
MP_LEN = 0.085
MP_TIP = along(LIPS, (MP_DIR, MP_LEN))
MOUTHPIECE = [(0.0, 0.0062), (0.034, 0.0074), (0.050, 0.0110), (0.066, 0.0200), (0.078, 0.0225), (0.085, 0.0215)]
MP_KG = 0.150
LIP_N, FINGER_N = 25.0, 4.0
PLAYER_X = -1.25
CARRY_TURN = 16.0
BELL_OFF = 0.20

BONE_P = {
    "body": (CENTRE, BODY_R),
    "neck": (COLLAR, columns([0.0, -1.0, 0.0], AHEAD, LEFT)),
    "bell": (THROAT, columns(AHEAD, UP, LEFT)),
    "mouthpiece": (MP_TIP, columns(mulv(MP_DIR, -1), perp(UP, MP_DIR), cross(mulv(MP_DIR, -1), perp(UP, MP_DIR)))),
}
for _i, _v in enumerate(VALVES):
    BONE_P[f"valve-{_i + 1}"] = (_v, columns(V_AXIS, V_OUT, V_ROW))
    BONE_P[f"piston-{_i + 1}"] = (along(_v, (V_AXIS, CAP_HI)), columns(V_AXIS, V_OUT, V_ROW))


def loc(bone_id, p):
    """📦️ A point of the playing frame in the rest frame of a bone."""
    o, r = BONE_P[bone_id]
    return apply(transpose(r), sub(p, o))


class Part:
    """🧩️ One physical part of one scale on one bone: its 3D solid and its 2D shape of the same body.

    Kinds (bone-local metres): `loft` sections (u, v, w, rx, ry) of a tube, drawn as a loft shape; `ru` a revolve about the bone axis u of an open (closed through the axis) or closed-loop profile (axial, radial), drawn as a revolved solid placement with `outline` (default the profile closed to the axis); `box` lo/hi (u, v, w) and `pv` an extrusion of a (u, w) profile along v, both drawn as extruded solid placements.
    `region` is one region id or a list of the regions a merged mass stands for; `after` names the part this one is painted directly over; `thermal_only` keeps a part out of body and drawing (a patch of a region a coarse scale cannot show as a body of its own).
    """

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, pen=None, mass=0.0, com=None, after=None, thermal_only=False, hatch=None):
        self.id, self.bone, self.material, self.kind, self.geo = pid, bone, material, kind, geo
        self.regions = [region] if isinstance(region, str) else list(region or [])
        self.region = self.regions[0] if self.regions else None
        self.role, self.tone, self.flags, self.pen = role, tone, flags or {}, pen
        self.mass, self.com, self.after, self.thermal_only, self.hatch = mass, com, after, thermal_only, hatch

    def frames(self):
        """🧭️ The section frames (x, y, tangent) along the loft: x is the hinted direction (the radius of the coil) or carried on from the section before, so that no section turns against its neighbour."""
        sec, hints, out, x = self.geo["sections"], self.geo.get("xdir"), [], None
        for i, c in enumerate(sec):
            a, b = sec[max(i - 1, 0)], sec[min(i + 1, len(sec) - 1)]
            t = norm([b[0] - a[0], b[1] - a[1], b[2] - a[2]])
            if i == len(sec) - 1 and self.geo.get("end"):
                t = norm(self.geo["end"])
            if hints:
                x = perp(hints[i], t)
            elif x is None:
                x = perp([0.0, 1.0, 0.0] if abs(t[1]) < 0.9 else [1.0, 0.0, 0.0], t)
            else:
                x = perp(x, t)
            out.append((x, cross(t, x), t))
        return out

    def sections(self):
        """🧵️ The loft sections of the document, each with the rotation that states its frame."""
        return [{"at": [r6(u), r6(v), r6(w)], "rx": r6(rx), "ry": r6(ry), "rotation": quaternion(columns(*f))} for (u, v, w, rx, ry), f in zip(self.geo["sections"], self.frames())]

    def solid(self):
        """🧊️ The 3D solid of the part."""
        g = self.geo
        if self.kind == "loft":
            s = {"kind": "loft", "sections": self.sections(), "capStart": True, "capEnd": True}
        elif self.kind == "ru":
            s = {"kind": "revolve", "profile": pts(g["profile"]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            s = {"kind": "box", "size": [r6(h - l) for l, h in zip(lo, hi)], "transform": {"translation": [r6((l + h) / 2) for l, h in zip(lo, hi)]}}
        elif self.kind == "pv":
            s = {"kind": "extrude", "profile": pts([(w, u) for u, w in ccw(g["profile"])]), "plane": "zx", "from": r6(g["v0"]), "to": r6(g["v1"])}
        else:
            raise ValueError(self.kind)
        out = {"id": self.id, **s, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out

    def shape(self, z):
        """✏️ The 2D shape of the part (the same body in elevation, front and plan)."""
        g = self.geo
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": bool(self.hatch) or self.role != "texture" and not self.flags.get("slender") or self.kind == "loft" and self.role != "texture", "tone": self.tone}
        if self.regions:
            shape["regions"] = self.regions
        if self.hatch:
            shape["hatch"] = self.hatch
        shape["material"] = self.material
        if self.pen is not None:
            shape["penMm"] = self.pen
        if self.kind == "loft":
            shape.update({"kind": "loft", "sections": self.sections()})
        elif self.kind == "ru":
            points = g.get("outline") or (g["profile"][:-1] if g["profile"][0] == g["profile"][-1] else half_outline(g["profile"]))
            shape.update({"kind": "poly", "points": pts(points), "closed": True, "solid": {"kind": "revolved", "axisBone": self.bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}})
        elif self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            shape.update({"kind": "poly", "points": pts(rect(lo[0], hi[0], lo[2], hi[2])), "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": r6(lo[1]), "z1": r6(hi[1])}})
        else:
            shape.update({"kind": "poly", "points": pts(ccw(g["profile"])), "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": r6(g["v0"]), "z1": r6(g["v1"])}})
        return shape

    def points(self):
        """🔬️ Sample points of the surface in the bone frame, for bounds, settling and paint order."""
        g = self.geo
        if self.kind == "loft":
            out = []
            for (u, v, w, rx, ry), (x, y, _) in zip(g["sections"], self.frames()):
                out += [along([u, v, w], (x, rx * math.cos(TAU * k / 12)), (y, ry * math.sin(TAU * k / 12))) for k in range(12)]
            return out
        if self.kind == "ru":
            return [(a, r * math.cos(TAU * k / 24), r * math.sin(TAU * k / 24)) for a, r in g["profile"] for k in range(24)]
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            return [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
        return [(a, v, b) for a, b in g["profile"] for v in (g["v0"], g["v1"])]


class Pipe(Part):
    """🪈️ A hollow tube: the loft of its sections with a bore one `wall` inside, open at both ends, as one closed triangle mesh of outer skin, bore and two end rings; drawn in 2D as the loft of its outer skin."""

    def solid(self):
        """🕳️ The polyhedron solid of the tube wall."""
        g = self.geo
        n, wall, sec, fr = g["sides"], g["wall"], g["sections"], self.frames()
        vertices = []
        for inset in (0.0, wall):
            for (u, v, w, rx, ry), (x, y, _) in zip(sec, fr):
                vertices += [along([u, v, w], (x, (rx - inset) * math.cos(TAU * k / n)), (y, (ry - inset) * math.sin(TAU * k / n))) for k in range(n)]
        m = len(sec)
        outer, inner = (lambda i, k: i * n + k % n), (lambda i, k: (m + i) * n + k % n)
        triangles = []
        for i in range(m - 1):
            for k in range(n):
                triangles += [(outer(i, k), outer(i, k + 1), outer(i + 1, k + 1)), (outer(i, k), outer(i + 1, k + 1), outer(i + 1, k))]
                triangles += [(inner(i, k), inner(i + 1, k + 1), inner(i, k + 1)), (inner(i, k), inner(i + 1, k), inner(i + 1, k + 1))]
        for k in range(n):
            triangles += [(outer(0, k), inner(0, k), inner(0, k + 1)), (outer(0, k), inner(0, k + 1), outer(0, k + 1))]
            triangles += [(outer(m - 1, k), inner(m - 1, k + 1), inner(m - 1, k)), (outer(m - 1, k), outer(m - 1, k + 1), inner(m - 1, k + 1))]
        out = {"id": self.id, "kind": "polyhedron", "vertices": [[r6(c) for c in p] for p in vertices], "triangles": [list(t) for t in triangles], "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out


def tube_mass(sections, wall, rho=RHO_BRASS):
    """🏋️ Mass and centre of a thin-walled tube along loft sections: 2 pi r t times length times density."""
    m, c = 0.0, [0.0, 0.0, 0.0]
    for p, q in zip(sections, sections[1:]):
        dm = TAU * (p[3] + p[4] + q[3] + q[4]) / 4 * wall * dist(p[:3], q[:3]) * rho
        m += dm
        c = [c[k] + dm * (p[k] + q[k]) / 2 for k in range(3)]
    if m <= 0:
        return 0.0, tuple((sections[0][k] + sections[-1][k]) / 2 for k in range(3))
    return m, tuple(ck / m for ck in c)


def tube_length(sections):
    """🧶️ Length of the centre line of loft sections."""
    return sum(dist(p[:3], q[:3]) for p, q in zip(sections, sections[1:]))


BRASS = {"material": "brass-lacquer", "region": "body-brass", "tone": 0.72}
NICKEL = {"material": "nickel-plate", "region": "valve-nickel", "tone": 0.84}
WORN = {"material": "brass-worn", "region": "worn-brass", "role": "texture", "tone": 0.5, "flags": {"texture": True}}


def radial(sections):
    """☀️ The loft geometry of sections of the coil with the radius of the coil as the x direction of every section."""
    return {"sections": sections, "xdir": [[q[0], 0.0, q[2]] for q in sections]}


def tube(pid, bone, sections, wall=WALL_BODY, rho=RHO_BRASS, extra_kg=0.0, coil=False, **kw):
    """🎷️ A tube part with its thin-wall mass."""
    style = {**BRASS, **kw}
    m, c = tube_mass(sections, wall, rho)
    return Part(pid, bone, style.pop("material"), "loft", radial(sections) if coil else {"sections": sections}, mass=m + extra_kg, com=c, **style)


def ptube(pid, bone, ctrl, radii, r0, r1, step=15.0, **kw):
    """🧪️ A tube of the playing frame through control points with fillets, carried into its bone."""
    sections = [(*loc(bone, p), r, r) for p, r in fillet(ctrl, radii, r0, r1, step)]
    return tube(pid, bone, sections, **kw)


def elbow(step, skin, sides):
    """📯️ The spigot and elbow of the detachable bell as a hollow tube with a wall of `skin`, from 30 mm inside the collar round the bend to the throat, where it ends square on the axis of the flare."""
    sections = [(*loc("bell", p), r, r) for p, r in fillet([along(COLLAR, (UP, -0.030)), ELBOW_CORNER, THROAT], [ELBOW_R], R_COLLAR - 0.0012 if step < 15.0 else R_COLLAR, R_THROAT, step)]
    m, c = tube_mass(sections, WALL_BELL)
    return Pipe("bell-elbow", "bell", "brass-lacquer", "loft", {"sections": sections, "end": [1.0, 0.0, 0.0], "wall": skin, "sides": sides}, region="bell-brass", tone=0.75, mass=m, com=c)


def sleeve(pid, th0, th1, grow, step=6.0, **kw):
    """🩹️ A sleeve round the body tube between two angles: bare worn brass, a soldered patch or a ferrule."""
    style = {**WORN, **kw}
    return Part(pid, "body", style.pop("material"), "loft", radial(helix_sections(th0, th1, step, grow)), **style)


def slide_ctrl(i, long_scale=1.0):
    """🪝️ Control points of the hairpin of valve slide i: out of the casing above, down in front of it, round the bow and back in below."""
    v = VALVES[i]
    a0 = along(v, (V_AXIS, 0.022), (V_ROW, SLIDE_HALF), (V_OUT, 0.010))
    a1 = along(a0, (V_OUT, 0.032))
    a2 = along(a1, (V_AXIS, -(0.022 + 0.030 + SLIDE_LEN[i] * long_scale)))
    b2 = along(a2, (V_ROW, -2 * SLIDE_HALF))
    b1 = along(v, (V_AXIS, -0.030), (V_ROW, -SLIDE_HALF), (V_OUT, 0.042))
    b0 = along(b1, (V_OUT, -0.032))
    return [a0, a1, a2, b2, b1, b0]


LEAD_CTRL = [along(LIPS, (MP_DIR, 0.062)), along(LIPS, (MP_DIR, 0.215)), along(VALVES[0], (V_ROW, -0.060), (V_OUT, 0.030), (V_AXIS, 0.170)), along(VALVES[0], (V_ROW, -0.060), (V_OUT, 0.030), (V_AXIS, 0.012)), along(VALVES[0], (V_ROW, -0.010), (V_AXIS, 0.012))]
LEAD_FILLET = [0.040, 0.060, 0.028]
_q1 = along(VALVES[2], (V_ROW, 0.070), (V_AXIS, -0.012))
MAIN_SIDE = perp(sub(_q1, HELIX_START), D1)
MAIN_CTRL = [along(VALVES[2], (V_ROW, 0.012), (V_AXIS, -0.012)), _q1, along(HELIX_START, (MAIN_SIDE, 0.050), (D1, -0.060)), along(HELIX_START, (MAIN_SIDE, 0.050), (D1, 0.130)), along(HELIX_START, (D1, 0.130)), HELIX_START]
MAIN_FILLET = [0.028, 0.028, 0.025, 0.025]


def nearest_on_front(p):
    """🧲️ The point of the centre line of the large front bow nearest to a point of the playing frame, with the tube radius there."""
    best = None
    for k in range(0, 121):
        th = 300.0 + k
        s = (th - 180.0) / 360.0
        q = body_to_p(ring_local(th, tube_v(s)))
        d = dist(p, q)
        if best is None or d < best[0]:
            best = (d, q, tube_r(s))
    return best[1], best[2]


def brace(pid, start, r=0.004):
    """🦯️ A brace rod from a point of the valve section to the large front bow."""
    q, rt = nearest_on_front(start)
    d = norm(sub(q, start))
    end = along(q, (d, -(rt - 0.003)))
    return Part(pid, "body", "nickel-plate", "loft", {"sections": [(*loc("body", start), r, r), (*loc("body", end), r, r)]}, region="valve-nickel", role="detail", tone=0.84, mass=math.pi * r * r * dist(start, end) * RHO_BRASS, com=tuple(loc("body", mulv(add(start, end), 0.5))))


def casing(i, profile, kg):
    """🥫️ A piston valve casing with its caps."""
    return Part(f"casing-{i + 1}", f"valve-{i + 1}", "nickel-plate", "ru", {"profile": profile}, region="valve-nickel", tone=0.82, mass=kg, com=(0.0, 0.0, 0.0))


# ---------------------------------------------------------------- one hand-drawn list per scale
def parts_50():
    """🔍️ 1:50 (smallest feature 7.5 mm): every branch, ferrule, casing, piston, slide, brace and the spun bell as its own part, with the dent, the patch and the worn bands."""
    P = []
    P.append(tube("branch-small", "body", helix_sections(720.0, 540.0, 7.5), wall=WALL_SMALL, coil=True))
    P.append(tube("branch-middle", "body", helix_sections(540.0, 360.0, 7.5), coil=True))
    P.append(tube("branch-large", "body", helix_sections(360.0, 180.0, 7.5, dent=True), coil=True))
    for name, th in (("ferrule-small", 540.0), ("ferrule-middle", 360.0), ("ferrule-neck", 181.5)):
        P.append(sleeve(name, th + 2.0, th - 2.0, 0.0018, step=2.0, after={"ferrule-small": "branch-small", "ferrule-middle": "branch-large", "ferrule-neck": "neck"}[name], material="nickel-plate", region="valve-nickel", role="detail", tone=0.86, flags={}))
    P.append(sleeve("patch", PATCH[1], PATCH[0], 0.0013, step=3.5, after="branch-large", material="brass-patch", region="worn-brass", role="detail", tone=0.6, flags={}))
    P.append(sleeve("wear-shoulder", WEAR_SHOULDER[1], WEAR_SHOULDER[0], 0.0006))
    P.append(sleeve("wear-hand", WEAR_HAND[1], WEAR_HAND[0], 0.0006))
    P.append(ptube("neck", "body", [BACK, _c1, along(COLLAR, (UP, -0.024))], [NECK_R], R_END, R_COLLAR, step=6.0))
    P.append(Part("collar", "neck", "nickel-plate", "ru", {"profile": [(0.0, 0.0796), (0.0, 0.0838), (0.036, 0.0838), (0.036, 0.0796), (0.0, 0.0796)], "outline": [(0.0, 0.0), (0.0, 0.0838), (0.036, 0.0838), (0.036, 0.0)]}, region="valve-nickel", role="detail", tone=0.86, mass=TAU * 0.0838 * 0.036 * 0.0012 * RHO_BRASS, com=(0.018, 0.0, 0.0)))
    for j, side in enumerate((1.0, -1.0)):
        w = [0.0, 0.0, side]
        screw = [(0.018, 0.0, side * 0.082, 0.004, 0.004), (0.018, 0.0, side * 0.096, 0.004, 0.004), (0.018, 0.0, side * 0.0965, 0.0085, 0.0085), (0.018, 0.0, side * 0.103, 0.0085, 0.0085)]
        P.append(Part(f"collar-screw-{j + 1}", "neck", "nickel-plate", "loft", {"sections": screw}, region="valve-nickel", role="detail", tone=0.88, mass=0.012, com=(0.018, 0.0, side * 0.095)))
    P.append(elbow(7.5, WALL_BELL, 48))
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(FLARE, WALL_BELL), "outline": half_outline(FLARE)}, region="bell-brass", tone=0.78, mass=revolve_area(FLARE) * WALL_BELL * RHO_BRASS, com=(0.24, 0.0, 0.0)))
    P.append(Part("bell-bead", "bell", "brass-lacquer", "ru", {"profile": torus(*BEAD)}, after="bell", region="bell-brass", role="detail", tone=0.8, flags={"slender": True}, mass=TAU * BEAD[1] * math.pi * BEAD[2] ** 2 * RHO_BRASS * 0.5, com=(BEAD[0], 0.0, 0.0)))
    band = [(0.300, 0.2730), (0.322, 0.3020), (0.340, 0.3240)]
    loop = [(a, r + 0.0009) for a, r in band] + [(a, r + 0.0004) for a, r in reversed(band)]
    P.append(Part("wear-bell-rim", "bell", "brass-worn", "ru", {"profile": loop + [loop[0]], "outline": [(band[0][0], 0.0)] + [(a, r + 0.0009) for a, r in band] + [(band[-1][0], 0.0)]}, after="bell", hatch="bare-brass", **{k: v for k, v in WORN.items() if k != "material"}))
    throat = [(0.060, 0.1128), (0.120, 0.1288)]
    loop = [(a, r - 0.0002) for a, r in throat] + [(a, r - 0.0008) for a, r in reversed(throat)]
    P.append(Part("tarnish-throat", "bell", "brass-worn", "ru", {"profile": loop + [loop[0]], "outline": [(throat[0][0], 0.0)] + throat + [(throat[-1][0], 0.0)]}, after="bell", **{k: v for k, v in WORN.items() if k != "material"}))
    for i in range(3):
        P.append(casing(i, [(-0.076, 0.0080), (-0.071, 0.0150), (CASING_LO, CASING_R), (CASING_HI, CASING_R), (CASING_HI, 0.0205), (CAP_HI, 0.0205), (CAP_HI, 0.0070)], 0.33))
        P.append(Part(f"stem-{i + 1}", f"piston-{i + 1}", "nickel-plate", "ru", {"profile": [(-0.004, STEM_R), (STEM_L, STEM_R)]}, region="valve-nickel", role="detail", tone=0.88, mass=0.012, com=(0.012, 0.0, 0.0)))
        P.append(Part(f"button-{i + 1}", f"piston-{i + 1}", "nickel-plate", "ru", {"profile": [(STEM_L, BUTTON_R), (STEM_L + BUTTON_H, BUTTON_R), (STEM_L + BUTTON_H + 0.0015, 0.0080)]}, region="valve-nickel", role="detail", tone=0.92, mass=0.010, com=(STEM_L + 0.004, 0.0, 0.0)))
        P.append(ptube(f"slide-{i + 1}", "body", slide_ctrl(i), [0.016, SLIDE_HALF, SLIDE_HALF, 0.016], SLIDE_R, SLIDE_R, step=22.5, wall=WALL_SMALL * 1.5, **NICKEL))
    for i in range(2):
        a, b = along(VALVES[i], (V_ROW, 0.014), (V_AXIS, -0.004)), along(VALVES[i + 1], (V_ROW, -0.014), (V_AXIS, -0.004))
        P.append(ptube(f"knuckle-{i + 1}", "body", [a, b], [], SLIDE_R, SLIDE_R, wall=WALL_SMALL, **NICKEL))
    P.append(ptube("leadpipe", "body", LEAD_CTRL, LEAD_FILLET, 0.0078, SLIDE_R, wall=WALL_SMALL))
    for j, s0 in enumerate((0.086, 0.111)):
        a, b = along(LIPS, (MP_DIR, s0)), along(LIPS, (MP_DIR, s0 + 0.020))
        P.append(ptube(f"tuning-bit-{j + 1}", "body", [a, b], [], 0.0102, 0.0102, wall=0.0012, role="detail", **NICKEL))
    P.append(ptube("main-slide", "body", MAIN_CTRL, MAIN_FILLET, SLIDE_R, tube_r(TURNS), wall=WALL_SMALL * 1.4))
    P.append(brace("brace-upper", along(VALVES[1], (V_AXIS, 0.040), (V_OUT, 0.016))))
    P.append(brace("brace-lower", along(VALVES[1], (V_AXIS, -0.050), (V_OUT, 0.016))))
    P.append(Part("mouthpiece", "mouthpiece", "silver-plate", "ru", {"profile": MOUTHPIECE}, region="mouthpiece", tone=0.92, mass=MP_KG, com=(0.055, 0.0, 0.0)))
    return P


def patches(step):
    """🌡️ The worn brass and the nickel ferrules of a coarse scale as thermal patches in place."""
    nickel = [sleeve(name, th + 6.0, th - 6.0, 0.0018, step=6.0, material="nickel-plate", region="valve-nickel", role="texture", tone=0.86, thermal_only=True) for name, th in (("ferrule-small", 540.0), ("ferrule-middle", 360.0), ("ferrule-neck", 187.0))]
    return nickel + [sleeve("wear-shoulder", WEAR_SHOULDER[1], WEAR_SHOULDER[0], 0.0006, step=step, thermal_only=True), sleeve("wear-hand", WEAR_HAND[1], WEAR_HAND[0], 0.0006, step=step, thermal_only=True)]


def parts_100():
    """🔎️ 1:100 (15 mm): two branches, the neck with its collar in one, casings with their caps in one profile, pistons as one stud each, slides, leadpipe with its bits, the bell with the bead in its rim."""
    P = []
    P.append(tube("branch-small", "body", helix_sections(720.0, 540.0, 12.0), wall=WALL_SMALL, coil=True))
    P.append(tube("branch-large", "body", helix_sections(540.0, 180.0, 12.0), extra_kg=0.25, coil=True))
    P += patches(12.0)
    neck = [(*loc("body", p), r, r) for p, r in fillet(NECK_CTRL, [NECK_R], R_END, R_COLLAR, 9.5)]
    neck = neck[:-1] + [(*loc("body", along(COLLAR, (UP, -0.036))), R_COLLAR, R_COLLAR), (*loc("body", along(COLLAR, (UP, -0.0355))), 0.0845, 0.0845), (*loc("body", COLLAR), 0.0845, 0.0845)]
    P.append(tube("neck", "body", neck, extra_kg=0.07))
    P.append(elbow(11.25, 0.0012, 48))
    flare = [FLARE[0], FLARE[2], FLARE[4], FLARE[6], FLARE[8], (FLARE_L + 0.004, 0.3335)]
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(flare, 0.0012), "outline": half_outline(flare)}, region=["bell-brass", "worn-brass"], tone=0.78, mass=revolve_area(FLARE) * WALL_BELL * RHO_BRASS + 0.31, com=(0.24, 0.0, 0.0)))
    for i in range(3):
        P.append(casing(i, [(-0.076, 0.0120), (CASING_LO, CASING_R), (CASING_HI, CASING_R), (CASING_HI, 0.0205), (CAP_HI, 0.0205)], 0.33))
        P.append(Part(f"piston-{i + 1}", f"piston-{i + 1}", "nickel-plate", "ru", {"profile": [(-0.004, 0.0085), (STEM_L, 0.0085), (STEM_L, BUTTON_R), (STEM_L + BUTTON_H, BUTTON_R)]}, region="valve-nickel", role="detail", tone=0.9, mass=0.022, com=(0.015, 0.0, 0.0)))
        P.append(ptube(f"slide-{i + 1}", "body", slide_ctrl(i), [0.016, SLIDE_HALF, SLIDE_HALF, 0.016], SLIDE_R, SLIDE_R, step=45.0, wall=WALL_SMALL * 1.5, **NICKEL))
    P.append(ptube("knuckles", "body", [along(VALVES[0], (V_ROW, 0.014), (V_AXIS, -0.004)), along(VALVES[2], (V_ROW, -0.014), (V_AXIS, -0.004))], [], SLIDE_R, SLIDE_R, wall=WALL_SMALL, **NICKEL))
    P.append(ptube("leadpipe", "body", LEAD_CTRL, LEAD_FILLET, 0.0080, SLIDE_R, step=22.5, wall=WALL_SMALL, extra_kg=0.05))
    P.append(ptube("main-slide", "body", MAIN_CTRL, MAIN_FILLET, SLIDE_R, tube_r(TURNS), step=22.5, wall=WALL_SMALL * 1.4, extra_kg=0.03))
    P.append(Part("mouthpiece", "mouthpiece", "silver-plate", "ru", {"profile": [(0.0, 0.0075), (0.045, 0.0090), (0.068, 0.0215), (0.085, 0.0215)]}, region="mouthpiece", tone=0.92, mass=MP_KG, com=(0.055, 0.0, 0.0)))
    return P


def valve_frame_box(lo, hi):
    """🗜️ A box in the frame of the middle valve from (axis, outward, row) corners."""
    return {"lo": lo, "hi": hi}


def parts_200():
    """🔭️ 1:200 (30 mm): two branches, neck, elbow and bell, one valve block under one button bar, one stepped slide deck, leadpipe at its true section, mouthpiece."""
    P = []
    P.append(tube("branch-small", "body", helix_sections(720.0, 540.0, 18.0, rmin=0.0150), wall=WALL_SMALL, region=["body-brass", "valve-nickel"], coil=True))
    P.append(tube("branch-large", "body", helix_sections(540.0, 180.0, 18.0), extra_kg=0.25, coil=True))
    P += patches(18.0)
    neck = [(*loc("body", p), r, r) for p, r in fillet(NECK_CTRL, [NECK_R], R_END, 0.0830, 19.0)]
    P.append(tube("neck", "body", neck, extra_kg=0.07))
    P.append(elbow(18.0, 0.0020, 48))
    flare = [FLARE[0], FLARE[3], FLARE[6], (FLARE_L + 0.004, 0.3335)]
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(flare, 0.0020), "outline": half_outline(flare)}, region=["bell-brass", "worn-brass"], tone=0.78, mass=revolve_area(FLARE) * WALL_BELL * RHO_BRASS + 0.31, com=(0.24, 0.0, 0.0)))
    P.append(Part("valve-block", "valve-2", "nickel-plate", "box", valve_frame_box((-0.076, -0.0200, -0.0660), (CAP_HI, 0.0200, 0.0660)), region="valve-nickel", tone=0.82, mass=3 * 0.33, com=(0.0, 0.0, 0.0)))
    P.append(Part("button-bar", "piston-2", "nickel-plate", "box", valve_frame_box((-0.004, -0.0150, -0.0610), (STEM_L + BUTTON_H, 0.0150, 0.0610)), region="valve-nickel", role="detail", tone=0.9, mass=3 * 0.022, com=(0.015, 0.0, 0.0)))
    deck = [(0.034, 0.0700), (0.034, -0.0680), (-0.099, -0.0680), (-0.099, -0.0230), (-0.074, -0.0230), (-0.074, 0.0230), (-0.122, 0.0230), (-0.122, 0.0700)]
    P.append(Part("slide-deck", "valve-2", "nickel-plate", "pv", {"profile": deck, "v0": 0.0210, "v1": 0.0520}, region="valve-nickel", tone=0.84, mass=0.52, com=(-0.09, 0.035, 0.0)))
    P.append(ptube("leadpipe", "body", LEAD_CTRL, LEAD_FILLET, 0.0085, SLIDE_R, step=30.0, wall=WALL_SMALL, extra_kg=0.05, flags={"slender": True}))
    P.append(ptube("main-slide", "body", MAIN_CTRL, MAIN_FILLET, 0.0150, 0.0150, step=30.0, wall=WALL_SMALL, extra_kg=0.03))
    P.append(Part("mouthpiece", "mouthpiece", "silver-plate", "ru", {"profile": [(0.0, 0.0150), (0.060, 0.0150), (0.068, 0.0220), (0.085, 0.0220)]}, region="mouthpiece", tone=0.92, mass=MP_KG, com=(0.055, 0.0, 0.0)))
    return P


def parts_500():
    """🛰️ 1:500 (75 mm): the coil as one closed ring, the neck, the hollow elbow and the bell as one open flare of four points, one valve mass, the leadpipe as a stroke."""
    P = []
    ring = []
    for k in range(25):
        s = 1.0 - k / 24
        if s > 0.5:
            c, rv, rr = tube_v(s), max(tube_r(s), 0.0375), max(tube_r(s), 0.0375)
        else:
            lo, hi = tube_v(s) - tube_r(s), tube_v(s + 1) + tube_r(s + 1)
            c, rv, rr = (lo + hi) / 2, (hi - lo) / 2, tube_r(s)
        ring.append((*ring_local(180.0 + 360.0 * s, c), rr, rv))
    P.append(tube("coil", "body", ring, wall=0.0, extra_kg=5.9, region=["body-brass", "worn-brass"], coil=True))
    P[-1].com = (0.0, 0.05, 0.0)
    neck = [(*loc("body", p), r, r) for p, r in fillet(NECK_CTRL, [NECK_R], 0.0760, 0.0830, 19.0)]
    P.append(tube("neck", "body", neck, extra_kg=0.07))
    P.append(elbow(22.5, 0.0040, 48))
    flare = [(0.0, 0.1050), (0.175, 0.1560), (0.297, 0.2690), (FLARE_L + 0.004, 0.3335)]
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(flare, 0.0040), "outline": half_outline(flare)}, region="bell-brass", tone=0.78, mass=revolve_area(FLARE) * WALL_BELL * RHO_BRASS + 0.31, com=(0.24, 0.0, 0.0)))
    P.append(Part("valve-mass", "valve-2", "nickel-plate", "pv", {"profile": [(0.0990, -0.0750), (0.0990, 0.0750), (-0.1180, 0.0750), (-0.0850, -0.0750)], "v0": -0.0185, "v1": 0.0565}, region=["valve-nickel", "mouthpiece"], tone=0.82, mass=1.75, com=(-0.03, 0.01, 0.0)))
    P.append(ptube("leadpipe", "body", [LIPS] + LEAD_CTRL[1:], LEAD_FILLET, 0.0095, 0.0095, step=45.0, wall=WALL_SMALL, extra_kg=0.2, flags={"slender": True}))
    return P


PARTS = {50: parts_50, 100: parts_100, 200: parts_200, 500: parts_500}
P50 = parts_50()
_drawn = sum(p.mass for p in P50)
FITTINGS_KG = round(TARGET_KG - _drawn, 3)
P50[[p.id for p in P50].index("branch-middle")].mass += FITTINGS_KG


def bone_masses(plist):
    """🧲️ Mass and centre (bone-local u, v, w) per bone from the parts' section-times-density masses."""
    acc = {}
    for p in plist:
        if p.mass <= 0:
            continue
        m, s = acc.get(p.bone, (0.0, (0.0, 0.0, 0.0)))
        acc[p.bone] = (m + p.mass, tuple(s[k] + p.mass * p.com[k] for k in range(3)))
    return {b: (m, tuple(c / m for c in s)) for b, (m, s) in acc.items()}


MASS = bone_masses(P50)
M_TOTAL = sum(m for m, _ in MASS.values())
M_BELL = MASS["bell"][0]


def to_p(bone_id, q):
    """🗺️ A bone-local point in the playing frame."""
    o, r = BONE_P[bone_id]
    return add(o, apply(r, q))


COM_P = mulv([sum(m * to_p(b, c)[k] for b, (m, c) in MASS.items()) for k in range(3)], 1 / M_TOTAL)


# ---------------------------------------------------------------- the instrument laid on the floor
def settle():
    """🛏️ Lets the rigid instrument settle on a floor from the side of its large turn: the first point to touch, then the tipping towards the centre of mass until a second and a third point touch. Returns the floor normal and a floor point in the playing frame."""
    cloud = [to_p(p.bone, q) for p in P50 if not p.flags.get("texture") for q in p.points()]
    n = list(VN)
    p1 = min(cloud, key=lambda q: dot(q, n))
    h = perp(sub(COM_P, p1), n)
    best = None
    for q in cloud:
        d, hgt = dot(sub(q, p1), h), dot(sub(q, p1), n)
        if d > 0.02:
            a = math.atan2(hgt, d)
            if best is None or a < best[0]:
                best = (a, q)
    a, p2 = best
    n = norm(add(mulv(list(VN), math.cos(a)), mulv(h, -math.sin(a))))
    for _ in range(6):
        e = norm(sub(p2, p1))
        k = cross(n, e)
        if dot(sub(COM_P, p1), k) < 0:
            k = mulv(k, -1)
        best = None
        for q in cloud:
            d, hgt = dot(sub(q, p1), k), dot(sub(q, p1), n)
            if d > 0.02:
                a = math.atan2(hgt, d)
                if best is None or a < best[0]:
                    best = (a, q)
        a, p3 = best
        n2 = norm(add(mulv(n, math.cos(a)), mulv(k, -math.sin(a))))
        c = sub(COM_P, mulv(n2, dot(sub(COM_P, p1), n2)))
        tri = [p1, p2, p3]
        outside = None
        for i in range(3):
            pa, pb, pc = tri[i], tri[(i + 1) % 3], tri[(i + 2) % 3]
            side = cross(n2, sub(pb, pa))
            if dot(sub(c, pa), side) * dot(sub(pc, pa), side) < 0:
                outside = (pa, pb)
        n = n2
        if outside is None:
            return n, p1, tri
        p1, p2 = outside
    return n, p1, [p1, p2, p3]


FLOOR_N, FLOOR_P, FLOOR_TRI = settle()
_xh = perp(D2, FLOOR_N)
STORE = [_xh, FLOOR_N, cross(_xh, FLOOR_N)]
_c = apply(STORE, sub(CENTRE, FLOOR_P))
STORE_AT = [0.0, _c[1], 0.0]
STORE_SHIFT = [STORE_AT[k] - _c[k] for k in range(3)]


def store_point(p):
    """🧺️ A point of the playing frame in the world of the stored instrument."""
    return add(apply(STORE, sub(p, FLOOR_P)), STORE_SHIFT)


BODY_REST = mul(STORE, BODY_R)
BODY_ANGLES = angles(BODY_REST)

# ---------------------------------------------------------------- rig
FIXED = {"type": "fixed"}


def bone(bid, parent, en, de, at, rest, length, joint):
    """🦴️ One bone from its place and rest rotation in the frame of its parent."""
    a, b, t = angles(rest)
    out = {"id": bid, "parent": parent, "title": T(en, de), "x": r6(at[0]), "y": r6(at[1])}
    if abs(at[2]) > 1e-9:
        out["z"] = r6(at[2])
    out["angleDeg"] = r6(a)
    if abs(b) > 1e-9:
        out["abductionDeg"] = r6(b)
    if abs(t) > 1e-9:
        out["twistDeg"] = r6(t)
    out.update({"lengthM": r6(length), "joint": joint})
    return out


def child(bid, parent, en, de, length, joint):
    """🧬️ A bone placed by the frames of the playing position."""
    po, pr = BONE_P[parent]
    o, r = BONE_P[bid]
    return bone(bid, parent, en, de, apply(transpose(pr), sub(o, po)), mul(transpose(pr), r), length, joint)


IDENT = rot(0, 0, 0)
RIG_BONES = [
    {"id": "floor", "parent": None, "title": T("Floor of the band room under the instrument", "Boden des Probenraums unter dem Instrument"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": FIXED},
    bone("body-shift", "floor", "Way of the instrument across the floor to the standing player", "Weg des Instruments über den Boden zum stehenden Spieler", [0.0, 0.0, 0.0], IDENT, 0, {"type": "prismatic", "axisDeg": 0, "minM": -2.0, "maxM": 2.0}),
    bone("body-lift", "body-shift", "Lift of the instrument from the floor on to the shoulder", "Anheben des Instruments vom Boden auf die Schulter", [0.0, 0.0, 0.0], IDENT, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 2.0}),
    bone("body", "body-lift", "Body from the centre of its coil towards the front bow: one and a half turns of conical tube with the valve section, the leadpipe and the main tuning slide; lying on the floor at rest, turned up on to the left shoulder to carry and play", "Korpus von der Mitte seiner Windung zum vorderen Bogen: anderthalb Windungen konisches Rohr mit Maschine, Mundrohr und Hauptstimmzug; in Ruhe auf dem Boden liegend, zum Tragen und Spielen auf die linke Schulter gedreht", STORE_AT, BODY_REST, RING, {"type": "revolute", "minDeg": -180, "maxDeg": 180, "twistMinDeg": -180, "twistMaxDeg": 180}),
    child("neck", "body", "Bell collar on the axis of the neck, from its rim down the neck: the nickel band with its two thumb screws that the bell is drawn out of", "Becherzwinge auf der Achse des Halses, von ihrem Rand den Hals hinab: das Nickelband mit seinen zwei Flügelschrauben, aus dem der Schallbecher gezogen wird", STEM, FIXED),
    child("bell", "neck", "Detachable bell along its axis from the throat to the rim, with its elbow and spigot; drawn off the collar along the neck", "Abnehmbarer Schallbecher auf seiner Achse von der Kehle zum Rand, mit Bogen und Zapfen; entlang des Halses von der Zwinge abgezogen", FLARE_L, {"type": "prismatic", "axisDeg": 0, "minM": -0.3, "maxM": 0}),
]
for _i in range(3):
    RIG_BONES.append(child(f"valve-{_i + 1}", "body", f"Casing of piston valve {_i + 1} along its axis towards the button", f"Gehäuse des {_i + 1}. Pumpventils auf seiner Achse zum Drücker", CAP_HI, FIXED))
    RIG_BONES.append(child(f"piston-{_i + 1}", f"valve-{_i + 1}", f"Piston {_i + 1} with stem and finger button, pressed {STROKE * 1000:.0f} mm", f"Pumpe {_i + 1} mit Stange und Fingerknopf, {STROKE * 1000:.0f} mm gedrückt", STEM_L, {"type": "prismatic", "axisDeg": 0, "minM": -STROKE, "maxM": 0}))
RIG_BONES.append(child("mouthpiece", "body", "Mouthpiece from the tip of its shank to the rim, in the upper tuning bit", "Mundstück von der Schaftspitze zum Rand, im oberen Stimmbogen", MP_LEN, FIXED))


def frames(pose):
    """🧱️ World frames (origin, rotation columns u, v, w) of every bone for a pose given as {bone: offset}."""
    out = {}
    for b in RIG_BONES:
        off = pose.get(b["id"], {})
        if b["parent"] is None:
            out[b["id"]] = ([0.0, 0.0, 0.0], rot(0, 0, 0))
            continue
        po, pr = out[b["parent"]]
        local = [b["x"] + off.get("dx", 0.0), b["y"] + off.get("dy", 0.0), b.get("z", 0.0)]
        o = [po[i] + sum(pr[i][k] * local[k] for k in range(3)) for i in range(3)]
        r = mul(mul(pr, rot(b["angleDeg"], b.get("abductionDeg", 0), b.get("twistDeg", 0))), rot(off.get("angleDeg", 0), off.get("abductionDeg", 0), off.get("twistDeg", 0)))
        out[b["id"]] = (o, r)
    return out


def world(fr, bid, p):
    """🌐️ A bone-local point in world coordinates."""
    o, r = fr[bid]
    return [o[i] + sum(r[i][k] * p[k] for k in range(3)) for i in range(3)]


def bounds(plist, pose):
    """🧰️ World bounding box of the non-texture parts in a pose."""
    fr = frames(pose)
    q = [world(fr, p.bone, x) for p in plist if not p.flags.get("texture") and not p.thermal_only for x in p.points()]
    return tuple((min(c[i] for c in q), max(c[i] for c in q)) for i in range(3))


def placed(turn_deg):
    """🧍️ The pose offsets that put the instrument on the left shoulder of the player standing at PLAYER_X, turned about the vertical through the shoulder."""
    c, s = math.cos(math.radians(turn_deg)), math.sin(math.radians(turn_deg))
    spin = [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]
    r = mul(spin, BODY_R)
    o = add(SHOULDER, apply(spin, sub(CENTRE, SHOULDER)))
    a, b, t = angles(mul(transpose(BODY_REST), r))
    return {"body-shift": {"dx": r6(PLAYER_X + o[0] - STORE_AT[0])}, "body-lift": {"dy": r6(o[1] - STORE_AT[1])}, "body": {"angleDeg": a, "abductionDeg": b, "twistDeg": t}}, o[2]


PLAYED, _zp = placed(0.0)
CARRIED, _zc = placed(CARRY_TURN)
BELL_DRAWN = {"bell": {"dx": -BELL_OFF}}

# ---------------------------------------------------------------- anchors
S_SH = (450.0 - 180.0) / 360.0
SHOULDER_LOCAL = ring_local(450.0, tube_v(S_SH), RING - tube_r(S_SH))
S_HAND = (348.0 - 180.0) / 360.0
HAND_LOCAL = ring_local(348.0, tube_v(S_HAND), RING - tube_r(S_HAND))
FLOOR_LOCAL = loc("body", mulv([sum(q[k] for q in FLOOR_TRI) for k in range(3)], 1 / 3))
ANCHORS = [
    {"id": "floor-contact", "bone": "body", "x": r6(FLOOR_LOCAL[0]), "y": r6(FLOOR_LOCAL[1]), "z": r6(FLOOR_LOCAL[2]), "kind": "contact", "title": T("Large turn of the coil lying on the floor", "Große Windung auf dem Boden liegend"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.6, "footprintWidthM": 0.6, "frictionCoefficient": 0.4},
    {"id": "shoulder", "bone": "body", "x": r6(SHOULDER_LOCAL[0]), "y": r6(SHOULDER_LOCAL[1]), "z": r6(SHOULDER_LOCAL[2]), "kind": "support", "title": T("Inside of the top bow on the left shoulder", "Innenseite des oberen Bogens auf der linken Schulter"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.12, "footprintWidthM": 0.05},
    {"id": "left-hand", "bone": "body", "x": r6(HAND_LOCAL[0]), "y": r6(HAND_LOCAL[1]), "z": r6(HAND_LOCAL[2]), "kind": "support", "title": T("Left hand round the front bow", "Linke Hand um den vorderen Bogen"), "support": "roller", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.04},
    {"id": "bell-grip", "bone": "bell", "x": r6(FLARE_L), "y": 0.33, "kind": "support", "title": T("Hand at the bell rim", "Hand am Becherrand"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.03},
    {"id": "lips", "bone": "mouthpiece", "x": MP_LEN, "y": 0.0, "kind": "load", "title": T("Lips on the mouthpiece rim", "Lippen am Mundstückrand")},
    {"id": "bell-mouth", "bone": "bell", "x": r6(FLARE_L), "y": 0.0, "kind": "emitter", "title": T("Mouth of the bell, where the breath leaves", "Mündung des Schallbechers, wo der Atem austritt")},
]
for _i in range(3):
    ANCHORS.append({"id": f"button-{_i + 1}", "bone": f"piston-{_i + 1}", "x": r6(STEM_L + BUTTON_H), "y": 0.0, "kind": "load", "title": T(f"Finger on the button of valve {_i + 1}", f"Finger auf dem Knopf des {_i + 1}. Ventils")})

REGIONS = ["body-brass", "bell-brass", "valve-nickel", "worn-brass", "mouthpiece"]


def binding(contacts, breath):
    """🌬️ The thermal binding of every region and the breath emitter."""
    regions = {}
    for r in REGIONS:
        c = contacts.get(r)
        regions[r] = {"exposedFraction": r6(1 if not c else 1 - c[0]), "sunlitFraction": 0}
        if c:
            regions[r]["contact"] = {"fraction": c[0], "tempC": c[1]}
    return {"regions": regions, "emitters": {"breath-bell": breath}}


def press_dir(pose):
    """👇️ The direction of the piston axis into the casing, in the world of a pose."""
    r = frames(pose)["valve-2"][1]
    return [-r[i][0] for i in range(3)]


def finger_loads(pose):
    """👆️ The finger forces on the three valve buttons (driven by the clip tracks)."""
    d = press_dir(pose)
    return [{"id": f"press-{i + 1}", "kind": "live", "title": T(f"Finger force on valve {i + 1}", f"Fingerkraft auf dem {i + 1}. Ventil"), "anchor": f"button-{i + 1}", "fxN": round(FINGER_N * d[0], 2), "fyN": round(FINGER_N * d[1], 2), "fzN": round(FINGER_N * d[2], 2), "source": "authored-estimate", "reference": "sousaphone-catalogues"} for i in range(3)]


_mr = frames(PLAYED)["mouthpiece"][1]
LIP_DIR = [-_mr[i][0] for i in range(3)]
FLOOR_CONTACT = {"body-brass": (0.02, 19)}
POSES = [
    {"id": "stored", "title": T("Laid on the floor of the band room", "Auf dem Boden des Probenraums abgelegt"), "description": T("The assembled sousaphone lies on the floor on its large turn, as a band lays it down between rehearsals and a dealer shows it: the coil rests on three points, the neck rises at the side and the bell hangs over the floor beside the coil, the leadpipe with its bits and the mouthpiece point up out of the coil.", "Das zusammengesetzte Sousaphon liegt auf seiner großen Windung auf dem Boden, wie eine Kapelle es zwischen den Proben ablegt und ein Händler es zeigt: die Windung ruht auf drei Punkten, der Hals steigt seitlich auf und der Schallbecher hängt neben der Windung über dem Boden, Mundrohr mit Stimmbögen und Mundstück ragen aus der Windung nach oben."),
     "bones": {}, "ground": "authored", "contacts": ["floor-contact"], "thermal": binding(FLOOR_CONTACT, 0), "loads": []},
    {"id": "bell-off", "title": T("Bell drawn off the collar", "Schallbecher von der Zwinge abgezogen"), "description": T(f"The two thumb screws of the collar are loosened and a hand at the rim has drawn the bell {BELL_OFF * 100:.0f} cm off the neck along its axis, as it is taken apart for transport; the body stays on the floor.", f"Die zwei Flügelschrauben der Zwinge sind gelöst, und eine Hand am Rand hat den Schallbecher {BELL_OFF * 100:.0f} cm entlang der Achse vom Hals abgezogen, wie er für den Transport zerlegt wird; der Korpus bleibt am Boden."),
     "bones": BELL_DRAWN, "ground": "authored", "contacts": ["floor-contact", "bell-grip"], "thermal": binding({**FLOOR_CONTACT, "bell-brass": (0.02, 32)}, 0), "loads": []},
    {"id": "carried", "title": T("Carried on the shoulder", "Auf der Schulter getragen"), "description": T(f"The sousaphone hangs round the body of a standing bearer: the top bow on the left shoulder at 1.44 m, the coil across the back and the chest down to the right hip, the bell above the head; the left hand holds the front bow and the instrument is turned {CARRY_TURN:.0f} degrees so that the mouthpiece stands clear of the face.", f"Das Sousaphon hängt um den Körper eines stehenden Trägers: der obere Bogen auf der linken Schulter auf 1,44 m, die Windung über Rücken und Brust hinab zur rechten Hüfte, der Schallbecher über dem Kopf; die linke Hand hält den vorderen Bogen, und das Instrument ist um {CARRY_TURN:.0f} Grad gedreht, so dass das Mundstück frei vor dem Gesicht steht."),
     "bones": CARRIED, "ground": "authored", "contacts": ["shoulder", "left-hand"], "thermal": binding({"worn-brass": (0.45, 33), "body-brass": (0.04, 31)}, 0), "loads": []},
    {"id": "played", "title": T("Played on the march", "Im Marsch gespielt"), "description": T("The sousaphone rests on the left shoulder of the standing player with the mouthpiece at the lips at 1.50 m and the bell facing ahead above the head; the right hand lies on the three piston valves in front of the chest, the left hand steadies the front bow, and the warm moist breath leaves at the bell.", "Das Sousaphon ruht auf der linken Schulter des stehenden Spielers, das Mundstück an den Lippen auf 1,50 m, der Schallbecher über dem Kopf nach vorn gerichtet; die rechte Hand liegt auf den drei Pumpventilen vor der Brust, die linke Hand stützt den vorderen Bogen, und der warme, feuchte Atem tritt am Schallbecher aus."),
     "bones": PLAYED, "ground": "authored", "contacts": ["shoulder", "left-hand"], "thermal": binding({"worn-brass": (0.45, 33), "body-brass": (0.04, 31), "valve-nickel": (0.06, 33), "mouthpiece": (0.15, 35)}, 1),
     "loads": [{"id": "lip-pressure", "kind": "live", "title": T(f"Mouthpiece pressure of the lips, {LIP_N:.0f} N along the mouthpiece", f"Mundstückdruck der Lippen, {LIP_N:.0f} N entlang des Mundstücks"), "anchor": "lips", "fxN": round(LIP_N * LIP_DIR[0], 2), "fyN": round(LIP_N * LIP_DIR[1], 2), "fzN": round(LIP_N * LIP_DIR[2], 2), "source": "authored-estimate", "reference": "barbenel-1988"}] + finger_loads(PLAYED)},
]

# ---------------------------------------------------------------- clips
BEAT_S = 0.5
BOB = 0.012
NOTES = [("b-flat", ("B flat", "B"), ()), ("d", ("D", "D"), (0, 1)), ("e-flat", ("E flat", "Es"), (0,)), ("f", ("F", "F"), ())]


def march_bones(t, pressed):
    """🥁️ Bone offsets of the playing position at time t of the march: the bob of the step and the pressed pistons."""
    b = {"body-lift": {"dy": r6(PLAYED["body-lift"]["dy"] - BOB * math.cos(TAU * t / BEAT_S))}}
    for i in range(3):
        b[f"piston-{i + 1}"] = {"dx": -STROKE if i in pressed else 0.0}
    return b


def march_clip():
    """🎼️ Four steps at 120 to the minute with a walking bass of four notes: the instrument bobs with each step and the fingering changes on the beat."""
    keys, tracks = [], {i: [] for i in range(3)}
    prev = NOTES[-1][2]
    for n, (_, _, pressed) in enumerate(NOTES):
        t = n * BEAT_S
        keys.append({"t": r6(t), "pose": "played", "ease": "linear", "bones": march_bones(t, prev)})
        keys.append({"t": r6(t + 0.06), "pose": "played", "ease": "linear", "bones": march_bones(t + 0.06, pressed)})
        keys.append({"t": r6(t + 0.25), "pose": "played", "ease": "linear", "bones": march_bones(t + 0.25, pressed)})
        for i in range(3):
            tracks[i] += [{"t": r6(t), "v": 1.0 if i in prev else 0.0}, {"t": r6(t + 0.06), "v": 1.0 if i in pressed else 0.0}]
        prev = pressed
    total = len(NOTES) * BEAT_S
    keys.append({"t": total, "pose": "played", "ease": "linear", "bones": march_bones(total, prev)})
    for i in range(3):
        tracks[i].append({"t": total, "v": 1.0 if i in prev else 0.0})
    return {"id": "march", "title": T("Marching: four steps, four bass notes", "Marsch: vier Schritte, vier Basstöne"), "description": T(f"Two seconds at 120 steps to the minute: the instrument rises and falls {BOB * 2000:.0f} mm on the shoulder with each step while the right hand plays a walking bass, one note to the step: B flat open, D with valves 1 and 2, E flat with valve 1, F open; each piston travels its {STROKE * 1000:.0f} mm in 60 ms and the finger forces of {FINGER_N:.0f} N follow.", f"Zwei Sekunden bei 120 Schritten in der Minute: das Instrument hebt und senkt sich mit jedem Schritt um {BOB * 2000:.0f} mm auf der Schulter, während die rechte Hand einen Laufbass spielt, ein Ton pro Schritt: B leer, D mit Ventil 1 und 2, Es mit Ventil 1, F leer; jede Pumpe läuft ihre {STROKE * 1000:.0f} mm in 60 ms, und die Fingerkräfte von {FINGER_N:.0f} N folgen."),
            "durationS": total, "fps": 30, "loop": True, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": a, "fromS": 0, "toS": total} for a in ("shoulder", "left-hand")],
            "phases": [{"id": f"step-{nid}", "fromS": r6(n * BEAT_S), "toS": r6((n + 1) * BEAT_S), "title": T(f"Step on {en}", f"Schritt auf {de}")} for n, (nid, (en, de), _) in enumerate(NOTES)],
            "events": [{"t": r6(n * BEAT_S), "kind": "load-on", "title": T(f"Fingering for {en}", f"Griff für {de}"), "target": f"press-{pressed[0] + 1}"} for n, (_, (en, de), pressed) in enumerate(NOTES) if pressed],
            "tracks": [{"target": f"load:press-{i + 1}", "ease": "step", "keys": tracks[i]} for i in range(3)]}


CLIPS = [
    {"id": "carry", "title": T("Take up on the shoulder", "Auf die Schulter nehmen"), "description": T("The bearer takes the sousaphone by the front bow, lifts it off the floor, turns it upright and lets it down over the head on to the left shoulder in three seconds, then stands with it.", "Der Träger fasst das Sousaphon am vorderen Bogen, hebt es vom Boden, richtet es auf und lässt es in drei Sekunden über den Kopf auf die linke Schulter herab, dann steht er damit."),
     "durationS": 4.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 0.5, "pose": "stored", "ease": "smooth"}, {"t": 3.4, "pose": "carried", "ease": "linear"}, {"t": 4.0, "pose": "carried", "ease": "linear"}],
     "contacts": [{"anchor": "floor-contact", "fromS": 0, "toS": 0.6}, {"anchor": "left-hand", "fromS": 0.4, "toS": 4.0}, {"anchor": "shoulder", "fromS": 3.3, "toS": 4.0}],
     "phases": [{"id": "grip", "fromS": 0, "toS": 0.5, "title": T("Taking the front bow", "Vorderen Bogen fassen")}, {"id": "lift", "fromS": 0.5, "toS": 3.4, "title": T("Lifting and turning up", "Anheben und Aufrichten")}, {"id": "carry", "fromS": 3.4, "toS": 4.0, "title": T("Standing with it", "Damit stehen")}],
     "events": [{"t": 0.4, "kind": "contact-on", "title": T("Hand takes the front bow", "Hand fasst den vorderen Bogen"), "target": "left-hand"}, {"t": 0.6, "kind": "contact-off", "title": T("Coil leaves the floor", "Windung verlässt den Boden"), "target": "floor-contact"}, {"t": 3.3, "kind": "contact-on", "title": T("Top bow lands on the shoulder", "Oberer Bogen landet auf der Schulter"), "target": "shoulder"}],
     "tracks": []},
    march_clip(),
]

# ---------------------------------------------------------------- references, materials, tags
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46, 553-590; English: Baines, A., Wachsmann, K. P. (1961). Classification of Musical Instruments. Galpin Society Journal 14, 3-29 (valved lip-vibrated aerophones 423.23; with a wide, predominantly conical bore 423.232)."},
    {"id": "baines-1976", "citation": "Baines, A. (1976). Brass Instruments: Their History and Development. Faber and Faber, London (the tubas; the helicon and the sousaphone as circular basses carried on the shoulder, the bell first upright, later turned forward and made detachable)."},
    {"id": "bevan-2000", "citation": "Bevan, C. (2000). The Tuba Family, 2nd ed. Piccolo Press, Winchester (contrabass tubas in BB flat with about 5.5 m of tubing; helicon and sousaphone forms, piston valve sections, bells of 24 to 26 inches)."},
    {"id": "campbell-gilbert-myers-2021", "citation": "Campbell, M., Gilbert, J., Myers, A. (2021). The Science of Brass Instruments. ASA Press / Springer, Cham (bore profiles of the tubas, piston valves and valve tubing lengths, blowing pressures and air flows of the player)."},
    {"id": "sousaphone-catalogues", "citation": "Catalogue data of standard three-valve BB flat brass sousaphones for marching bands as makers, music shops and used-instrument dealers list them, as types, never as brands: retailer listings found by a web search on 2026-12-24 give a bore of 0.734 inch (18.6 mm), a detachable brass bell of 26 inches (660 mm) and about 28 pounds (12.7 kg). Everything else is authored: coil of about 0.87 m, bell collar about 0.16 m, piston casings 37 mm at 46 mm pitch with 22 mm stroke, leadpipe with two tuning bits, tuba mouthpiece about 85 mm long with a 45 mm rim and about 150 g (authored-estimate)."},
    {"id": "barbenel-1988", "citation": "Barbenel, J. C., Kenny, P., Davies, J. B. (1988). Mouthpiece forces produced while playing the trumpet. Journal of Biomechanics 21(5), 417-424 (force of a brass mouthpiece on the lips from a few newtons to several tens of newtons; taken at its lower range for the large tuba mouthpiece)."},
    {"id": "cda-c26000", "citation": "Copper Development Association (2019). C26000 Cartridge Brass 70 %: physical and mechanical properties (density 8.53 g/cm3, thermal conductivity 120 W/(m K), specific heat 375 J/(kg K), modulus of elasticity 110 GPa)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed. Wiley, table A.11 (emissivities: polished and oxidised brass, lacquered metal, nickel plating, polished and tarnished silver)."},
    {"id": "din-33402-2", "citation": "DIN 33402-2:2020 Ergonomics - Human body dimensions - Part 2: Values (standing: shoulder height about 1.44 m, mouth height about 1.50 m, shoulder breadth about 0.38 to 0.40 m, hip breadth about 0.35 m)."},
    {"id": "ashrae-2021", "citation": "ASHRAE (2021). Handbook - Fundamentals, chapter 9 Thermal Comfort (exhaled air near 34 degC and close to saturation; skin temperature of the hands about 33 degC, of the clothed shoulder about 31 degC)."},
]


def mat(mid, en, de, eps, alpha, rho, k, cp, e, f, src, ref):
    """🧪️ One material."""
    return {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp, "elasticModulusPa": e, "strengthPa": f, "source": src, "reference": ref}


MATERIALS = [
    mat("brass-lacquer", "Yellow brass CuZn30 under clear lacquer, yellowed, scratched and hazed with age", "Messing CuZn30 unter Klarlack, vergilbt, verkratzt und mit dem Alter eingetrübt", 0.6, 0.4, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "cda-c26000"),
    mat("brass-worn", "Bare brass where shoulder, hands and the floor have worn the lacquer off, tarnished brown", "Blankes Messing, wo Schulter, Hände und Boden den Lack abgerieben haben, braun angelaufen", 0.3, 0.55, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
    mat("brass-patch", "Unlacquered brass patch soft-soldered over an old crack, dull with a grey solder seam", "Unlackierter Messingflicken, über einen alten Riss weichgelötet, stumpf mit grauer Lotnaht", 0.35, 0.55, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
    mat("nickel-plate", "Nickel-plated brass of valve casings, pistons, slides, ferrules and collar, dulled and worn through at the buttons", "Vernickeltes Messing von Ventilgehäusen, Pumpen, Zügen, Zwingen und Becherzwinge, stumpf und an den Knöpfen durchgegriffen", 0.15, 0.45, RHO_NS, 90, 380, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
    mat("silver-plate", "Silver-plated brass mouthpiece, the plating worn through at the rim", "Versilbertes Messing-Mundstück, die Versilberung am Rand durchgerieben", 0.06, 0.25, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
]

TAG_TITLES = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"sousaphone": ("sousaphone", "Sousaphon"), "tuba": ("tuba", "Tuba"), "detachable-bell": ("detachable bell", "abnehmbarer Schallbecher"), "worn-lacquer": ("worn lacquer", "abgegriffener Lack"), "dented": ("dented", "verbeult"), "marching-band": ("marching band", "Marschkapelle")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "brass", "sousaphone", "tuba", "aerophone", "lip-reed", "mouthpiece", "piston-valves", "detachable-bell", "lacquered-brass", "worn-lacquer", "dented", "silver-plated", "marching", "marching-band", "parade", "band", "shoulder", "carrying", "standing", "music-school", "passive"]
TAGS = [{"id": t, "title": TAG_TITLES[t] if t in TAG_TITLES else T(*NEW_TAGS[t])} for t in TAG_IDS]

# ---------------------------------------------------------------- thermal
REGION_TITLES = {
    "body-brass": ("Lacquered brass of the body: the coil of one and a half turns, the neck, the leadpipe and the main tuning slide", "Lackiertes Messing des Korpus: die Windung von anderthalb Umgängen, der Hals, das Mundrohr und der Hauptstimmzug", "brass-lacquer", "cylinder", 0.09, WALL_BODY),
    "bell-brass": ("Lacquered brass of the detachable bell, inside and out, with its elbow", "Lackiertes Messing des abnehmbaren Schallbechers, innen und außen, mit seinem Bogen", "brass-lacquer", "vertical-plate", 0.66, WALL_BELL),
    "valve-nickel": ("Nickel plating of the valve casings, pistons, valve slides, ferrules, braces and the bell collar", "Vernickelung der Ventilgehäuse, Pumpen, Ventilzüge, Zwingen, Stützen und der Becherzwinge", "nickel-plate", "cylinder", 0.037, 0.0012),
    "worn-brass": ("Bare worn brass on the top bow under the shoulder, on the front bow under the left hand, at the bell rim and the soldered patch", "Blankgegriffenes Messing am oberen Bogen unter der Schulter, am vorderen Bogen unter der linken Hand, am Becherrand und der gelötete Flicken", "brass-worn", "cylinder", 0.09, WALL_BODY),
    "mouthpiece": ("Silver-plated tuba mouthpiece", "Versilbertes Tubamundstück", "silver-plate", "cylinder", 0.03, 0.004),
}
BREATH_R = 0.150
BREATH_AT = 0.200


def thermal_model(areas):
    """🌡️ The passive thermal model with the breath stream of the player."""
    regions = []
    for rid in REGIONS:
        en, de, material, geometry, lc, t = REGION_TITLES[rid]
        reg = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, 1.0), 4), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.5,
               "layers": [], "heatCapacityJM2K": round(t * RHO_BRASS * 375), "source": "authored-estimate", "reference": "cda-c26000"}
        if rid in ("body-brass", "bell-brass"):
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    return {
        "environment": {"airTempC": 20, "meanRadiantTempC": 20, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions,
        "emitters": [{"id": "breath-bell", "kind": "vent", "title": T("Warm moist breath of the player leaving at the bell", "Warmer, feuchter Atem des Spielers, der am Schallbecher austritt"), "anchor": "bell-mouth", "directionDeg": 0, "diameterM": 2 * BREATH_R, "volumeFlowM3S": 0.0008, "temperatureRiseK": 2, "vapourKgPerKg": 0.016, "region": "bell-brass", "source": "authored-estimate", "reference": "campbell-gilbert-myers-2021"}],
        "assumptions": [
            T("The sousaphone is acoustic and passive: the body brass and the bell brass each state their nameplate as 0 W passive. All regions are inert thin brass surfaces in a band room at 20 degC without sun; the closed tubes count their outside, the bell its inside and outside. Aged surfaces: yellowed clear lacquer on brass emits about 0.6, bare tarnished brass 0.3 instead of 0.05 to 0.1 when polished, the dull soldered patch 0.35, dulled nickel plating 0.15, worn silver plating 0.06.", "Das Sousaphon ist akustisch und passiv: Korpusmessing und Bechermessing nennen ihr Typenschild als 0 W passiv. Alle Regionen sind träge dünne Messingflächen in einem Probenraum bei 20 °C ohne Sonne; die geschlossenen Rohre zählen ihre Außenseite, der Schallbecher Innen- und Außenseite. Gealterte Oberflächen: vergilbter Klarlack auf Messing strahlt etwa 0,6, blankes angelaufenes Messing 0,3 statt 0,05 bis 0,1 poliert, der stumpfe gelötete Flicken 0,35, stumpfe Vernickelung 0,15, abgeriebene Versilberung 0,06."),
            T("Played: the breath of the player (about 0.8 l/s on a sustained bass note, exhaled near 34 degC and saturated, cooled to about 22 degC after 5.5 m of brass, where most of its vapour has condensed as the water the player empties at the main slide) leaves at the bell as a broad slow stream 2 K above the room; shoulder and left hand cover about 45 % of the worn brass at 33 degC and 4 % of the lacquered body at 31 degC, the right hand 6 % of the nickel at 33 degC, the lips 15 % of the mouthpiece at 35 degC. Laid on the floor, 2 % of the body touches the floor at 19 degC.", "Gespielt: der Atem des Spielers (etwa 0,8 l/s auf einem gehaltenen Basston, nahe 34 °C und gesättigt ausgeatmet, nach 5,5 m Messing auf etwa 22 °C abgekühlt, wobei der meiste Dampf als das Wasser kondensiert ist, das der Spieler am Hauptzug leert) tritt am Schallbecher als breiter, langsamer Strom 2 K über der Raumluft aus; Schulter und linke Hand bedecken etwa 45 % des abgegriffenen Messings bei 33 °C und 4 % des lackierten Korpus bei 31 °C, die rechte Hand 6 % des Nickels bei 33 °C, die Lippen 15 % des Mundstücks bei 35 °C. Am Boden liegend berühren 2 % des Korpus den Boden bei 19 °C."),
        ],
    }


# ---------------------------------------------------------------- volumes
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def parts(s):
    """🗂️ Every part of scale 1:s."""
    return P50 if s == 50 else PARTS[s]()


def thermal_list(plist, s):
    """♨️ The thermal list: references to the body solids of every region, the patches of the regions a coarse scale merges, and the breath outlet in the bell."""
    out = []
    for p in plist:
        if not p.region:
            continue
        if p.thermal_only:
            out.append({**p.solid(), "id": f"th-{p.id}", "region": p.region})
        else:
            out.append({"id": f"th-{p.id}", "of": p.id, "region": p.region})
    if s >= 100:
        band = [(0.300, 0.2730 + 0.004), (0.340, 0.3240 + 0.004), (0.340, 0.3240 + 0.0032), (0.300, 0.2730 + 0.0032), (0.300, 0.2730 + 0.004)]
        out.append({"id": "th-wear-bell-rim", "kind": "revolve", "bone": "bell", "material": "brass-worn", "role": "texture", "tone": 0.5, "profile": pts(band), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0], "texture": True, "region": "worn-brass"})
    if s == 500:
        out.append({"id": "th-mouthpiece", "kind": "box", "bone": "mouthpiece", "material": "silver-plate", "role": "texture", "tone": 0.5, "size": [0.085, 0.001, 0.045], "transform": {"translation": [0.0425, 0.012, 0.0]}, "texture": True, "region": "mouthpiece"})
    depth = FEATURE[s]
    out.append({"id": "th-breath-bell", "kind": "revolve", "bone": "bell", "material": "brass-lacquer", "role": "detail", "tone": 0.2, "region": "bell-brass", "tags": ["emitter", "breath-bell"], "profile": [[r6(BREATH_AT - depth), BREATH_R], [BREATH_AT, BREATH_R]], "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]})
    return out


STRUCT_MEMBERS = {
    50: {"branch-small": "body", "branch-middle": "body", "branch-large": "body", "neck": "body", "bell-elbow": "bell", "bell": "bell", "casing-1": "valve-1", "casing-2": "valve-2", "casing-3": "valve-3", "leadpipe": "body", "main-slide": "body", "brace-upper": "body", "brace-lower": "body", "knuckle-1": "body", "knuckle-2": "body"},
    100: {"branch-small": "body", "branch-large": "body", "neck": "body", "bell-elbow": "bell", "bell": "bell", "casing-1": "valve-1", "casing-2": "valve-2", "casing-3": "valve-3", "leadpipe": "body", "main-slide": "body", "knuckles": "body"},
    200: {"branch-small": "body", "branch-large": "body", "neck": "body", "bell-elbow": "bell", "bell": "bell", "valve-block": "body", "leadpipe": "body", "main-slide": "body"},
    500: {"coil": "body", "neck": "body", "bell-elbow": "bell", "bell": "bell", "valve-mass": "body", "leadpipe": "body"},
}
for _s in (50, 100):
    STRUCT_MEMBERS[_s]["mouthpiece"] = "mouthpiece"
    for _i in range(3):
        STRUCT_MEMBERS[_s][f"stem-{_i + 1}" if _s == 50 else f"piston-{_i + 1}"] = f"piston-{_i + 1}"
STRUCT_MEMBERS[200]["mouthpiece"] = "mouthpiece"
_VALVE_BONES = [f"valve-{i + 1}" for i in range(3)] + [f"piston-{i + 1}" for i in range(3)]
STRUCT_SPANS = {50: {}, 100: {"neck": ["neck"]}, 200: {"neck": ["neck"], "valve-block": _VALVE_BONES}, 500: {"neck": ["neck"], "valve-mass": _VALVE_BONES, "leadpipe": ["mouthpiece"]}}
STRUCT_MEMBERS[50]["collar"] = "neck"


MASS_ON_COIL = min((ring_local(180.0 + k, tube_v(k / 360.0)) for k in range(0, 361, 3)), key=lambda q: dist(q, MASS["body"][1]))


def marker(sid, bone_id, at, r, member, part, material="brass-lacquer"):
    """📌️ A joint or mass marker of the structure list."""
    return {"id": sid, "kind": "ellipsoid", "bone": bone_id, "material": material, "role": "detail", "tone": 0.25, "radii": [r6(r)] * 3, "transform": {"translation": [r6(c) for c in at]}, "member": member, "part": part}


def structure_list(plist, s):
    """🏗️ The structure list: the coil, the neck and the bell as a tube frame, the valve section braced to the front bow; joints at the collar, on the shoulder and at the valves, mass marks at the centres of mass."""
    f = FEATURE[s]
    out = []
    for p in plist:
        if p.id in STRUCT_MEMBERS[s]:
            item = {"id": f"st-{p.id}", "of": p.id, "member": STRUCT_MEMBERS[s][p.id], "part": "member"}
            if p.id in STRUCT_SPANS[s]:
                item["members"] = STRUCT_SPANS[s][p.id]
            out.append(item)
    jr = max(f * 0.8, 0.012)
    out.append(marker("joint-collar", "neck", (0.018, 0.0, 0.0), max(jr, 0.02), "neck", "joint", "nickel-plate"))
    out.append(marker("joint-shoulder", "body", ring_local(450.0, tube_v(S_SH)), jr, "body", "joint"))
    out.append(marker("joint-valves", "valve-2", (0.0, 0.0, 0.0), jr, "valve-2", "joint", "nickel-plate"))
    rr = f * 0.6
    out.append(marker("mass-body", "body", MASS_ON_COIL, rr, "body", "mass"))
    out.append(marker("mass-bell", "bell", MASS["bell"][1], rr, "bell", "mass"))
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature, every tube a round loft on its true centre line: the conical body tube of one and a half turns in three branches (28 to 68, 68 to 108 and 108 to 148 mm across) lying beside each other as a flat helix on a 0.72 m circle, joined by three nickel ferrules; the neck bending out of the plane of the coil up to the collar of 160 mm, an open socket 24 mm deep with its two thumb screws; the detachable bell as spigot and elbow of 160 to 210 mm, a hollow tube with its 0.5 mm wall open at the spigot and into the throat, and a spun flare of 660 mm as a 0.5 mm closed-loop shell with its rim bead; three piston casings of 37 mm with caps, each piston with stem and button on its own bone; three valve slides as hairpins hanging in front of the casings, two knuckles, the leadpipe with two tuning bits rising to the mouthpiece, the main tuning slide into the small end of the coil, two braces to the front bow. Traces of use in the form: a dent of 11 mm pressed into the outer side of the lower front bow, a soldered brass patch as a sleeve 1.3 mm proud on the lower back bow; as texture sleeves 0.6 mm proud the bare brass on the top bow under the shoulder, on the front bow under the left hand and at the bell rim, and the tarnish in the bell throat.", "Körper für das Merkmal von 7,5 mm, jedes Rohr ein runder Loft auf seiner wahren Achse: das konische Korpusrohr von anderthalb Windungen in drei Abschnitten (28 bis 68, 68 bis 108 und 108 bis 148 mm stark), nebeneinander als flache Wendel auf einem 0,72-m-Kreis liegend, durch drei Nickelzwingen verbunden; der Hals, der aus der Windungsebene hinauf zur 160-mm-Zwinge biegt, einer offenen, 24 mm tiefen Muffe mit ihren zwei Flügelschrauben; der abnehmbare Schallbecher als Zapfen und Bogen von 160 bis 210 mm, ein hohles Rohr mit seiner 0,5-mm-Wand, am Zapfen und in die Kehle offen, und ein gedrückter Trichter von 660 mm als geschlossene 0,5-mm-Schale mit Randwulst; drei Pumpengehäuse von 37 mm mit Deckeln, jede Pumpe mit Stange und Knopf auf eigenem Knochen; drei Ventilzüge als Haarnadeln vor den Gehäusen hängend, zwei Verbindungsstutzen, das Mundrohr mit zwei Stimmbögen hinauf zum Mundstück, der Hauptstimmzug in das kleine Ende der Windung, zwei Stützen zum vorderen Bogen. Gebrauchsspuren in der Form: eine 11 mm tiefe Delle außen im unteren vorderen Bogen, ein gelöteter Messingflicken als 1,3 mm aufliegende Manschette am unteren hinteren Bogen; als 0,6 mm aufliegende Texturmanschetten das blanke Messing am oberen Bogen unter der Schulter, am vorderen Bogen unter der linken Hand und am Becherrand sowie der Anlauf in der Becherkehle."),
        T("Thermal: references to the body solids of five regions (body brass, bell brass, nickel, worn brass, mouthpiece) and the breath outlet as a disc across the bell tagged for the emitter. Structure: the three branches, the neck, the elbow and the bell as a tube frame, casings, knuckles, leadpipe, main slide and braces as the valve section hung in it; joints at the collar, on the shoulder and at the valves, the mass mark of the body on the coil at the point nearest to its centre of mass, which lies in the open middle of the coil, that of the bell at its centre of mass.", "Thermik: Verweise auf die Körper von fünf Regionen (Korpusmessing, Bechermessing, Nickel, abgegriffenes Messing, Mundstück) und der Atemauslass als Scheibe quer im Schallbecher, für den Emitter markiert. Tragwerk: die drei Abschnitte, Hals, Bogen und Schallbecher als Rohrtragwerk, Gehäuse, Stutzen, Mundrohr, Hauptzug und Stützen als darin hängende Maschine; Gelenke an der Zwinge, auf der Schulter und an den Ventilen, die Massemarke des Korpus auf der Windung am Punkt, der seinem in der offenen Mitte der Windung liegenden Schwerpunkt am nächsten ist, die des Schallbechers in seinem Schwerpunkt."),
    ],
    100: [
        T("Body for the 15 mm feature, drawn anew: the coil in two branches without dent and ferrules, the neck with the collar as a step of its last 36 mm, the elbow, the bell with a 1.2 mm wall and the bead in its rim, casings with both caps in one profile, each piston one stud of 17 mm under its button, the three hairpins of 19 mm tube, one knuckle tube through the three casings, leadpipe with the bits in its taper, main slide, mouthpiece of four points. Braces, thumb screws and all texture are below the feature and left out.", "Körper für das Merkmal von 15 mm, neu gezeichnet: die Windung in zwei Abschnitten ohne Delle und Zwingen, der Hals mit der Zwinge als Stufe seiner letzten 36 mm, der Bogen, der Schallbecher mit 1,2 mm Wand und dem Wulst in seinem Rand, Gehäuse mit beiden Deckeln in einem Profil, jede Pumpe ein Bolzen von 17 mm unter ihrem Knopf, die drei Haarnadeln aus 19-mm-Rohr, ein Stutzenrohr durch die drei Gehäuse, Mundrohr mit den Stimmbögen in seinem Konus, Hauptzug, Mundstück aus vier Punkten. Stützen, Flügelschrauben und alle Texturen liegen unter dem Merkmal und entfallen."),
        T("Thermal: the body solids by reference; the worn brass is three thermal patches on the top bow, the front bow and the bell rim. Structure follows the body; joints and mass marks are 12 and 9 mm.", "Thermik: die Körper per Verweis; das abgegriffene Messing ist drei thermische Flecken am oberen Bogen, am vorderen Bogen und am Becherrand. Das Tragwerk folgt dem Körper; Gelenke und Massemarken messen 12 und 9 mm."),
    ],
    200: [
        T("Body for the 30 mm feature: the coil in two branches, the small one never under 30 mm, neck, elbow, the bell with a 2 mm wall; the three valves one block of 132 by 40 by 142 mm under one button bar, the three slides one stepped deck of 34 mm in front of it that keeps their three lengths, the main slide a 30 mm tube, the leadpipe at its true 17 to 19 mm as a declared slender tube, the mouthpiece a stepped cylinder of 30 and 44 mm.", "Körper für das Merkmal von 30 mm: die Windung in zwei Abschnitten, der kleine nie unter 30 mm, Hals, Bogen, der Schallbecher mit 2 mm Wand; die drei Ventile ein Block von 132 mal 40 mal 142 mm unter einer Knopfleiste, die drei Züge ein gestuftes Deck von 34 mm davor, das ihre drei Längen behält, der Hauptzug ein 30-mm-Rohr, das Mundrohr in seinen wahren 17 bis 19 mm als deklariert schlankes Rohr, das Mundstück ein gestufter Zylinder von 30 und 44 mm."),
        T("Thermal: the body solids by reference, the worn brass as thermal patches. Structure follows the body; joints and mass marks are 24 and 18 mm.", "Thermik: die Körper per Verweis, das abgegriffene Messing als thermische Flecken. Das Tragwerk folgt dem Körper; Gelenke und Massemarken messen 24 und 18 mm."),
    ],
    500: [
        T("Body for the 75 mm feature, the model already minimal: the one and a half turns are one tube of a single turn on the 0.72 m circle whose oval section of up to 148 by 226 mm takes the small branch in where it lies beside the large one, the neck one tube of 150 to 166 mm, the bell its hollow elbow with a 4 mm wall and one open flare of 660 mm as a 4 mm shell, so that the horn is looked into; valves, pistons and slides are one mass of 217 by 75 by 150 mm in front of the chest, the leadpipe a declared slender stroke widened from 17 to 19 mm that reaches the lips in place of the mouthpiece. Main slide, mouthpiece and collar are below the feature and left out.", "Körper für das Merkmal von 75 mm, das Modell bereits minimal: die anderthalb Windungen sind ein Rohr von einem Umgang auf dem 0,72-m-Kreis, dessen ovaler Querschnitt von bis zu 148 mal 226 mm den kleinen Abschnitt aufnimmt, wo er neben dem großen liegt, der Hals ein Rohr von 150 bis 166 mm, der Schallbecher sein hohler Bogen mit 4 mm Wand und ein offener Trichter von 660 mm als 4-mm-Schale, so dass man in das Horn hineinsieht; Ventile, Pumpen und Züge sind eine Masse von 217 mal 75 mal 150 mm vor der Brust, das Mundrohr ein deklariert schlanker, von 17 auf 19 mm verbreiterter Strich, der anstelle des Mundstücks bis zu den Lippen reicht. Hauptzug, Mundstück und Zwinge liegen unter dem Merkmal und entfallen."),
        T("Thermal: the body solids by reference; worn brass and mouthpiece as thermal patches in place. Structure: ring, neck, elbow, flare, valve mass and leadpipe as members; joints and mass marks are 60 and 45 mm.", "Thermik: die Körper per Verweis; abgegriffenes Messing und Mundstück als thermische Flecken am Ort. Tragwerk: Ring, Hals, Bogen, Trichter, Ventilmasse und Mundrohr als Stäbe; Gelenke und Massemarken messen 60 und 45 mm."),
    ],
}


def volume(s):
    """🧊️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist if not p.thermal_only], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.15, "texture": None, "glazing": None, "ground": 0.25}, 200: {"body": 0.2, "detail": 0.15, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REP_DECISIONS = {
    50: {
        "silhouette": T("The sousaphone as it lies on the floor of the band room: the coil of three conical branches flat on its large turn, 0.87 m across, the neck rising beside it and the 660 mm bell hanging over the floor at its side, the valve section with its three pistons and hanging slides inside the coil and the leadpipe with the mouthpiece pointing up out of it. Every tube is drawn as the round loft it is and every turned part as a revolved solid, placed with the bones, so the instrument turned up on to the shoulder, the bell drawn off its collar and the pressed pistons read right in all three views.", "Das Sousaphon, wie es auf dem Boden des Probenraums liegt: die Windung aus drei konischen Abschnitten flach auf ihrer großen Windung, 0,87 m breit, daneben der aufsteigende Hals und der 660-mm-Schallbecher seitlich über dem Boden hängend, die Maschine mit ihren drei Pumpen und hängenden Zügen in der Windung und das Mundrohr mit dem Mundstück daraus nach oben ragend. Jedes Rohr ist als der runde Loft gezeichnet, der es ist, und jedes Drehteil als Rotationskörper, mit den Knochen platziert, so dass das auf die Schulter gedrehte Instrument, der von der Zwinge gezogene Schallbecher und die gedrückten Pumpen in allen drei Ansichten stimmen."),
        "retained": T("Three branches with the dent, three ferrules, the patch, neck, collar with two thumb screws, bell elbow, bell with bead, three casings with caps, three stems and buttons, three valve slides, two knuckles, leadpipe, two tuning bits, main slide, two braces, mouthpiece; the worn bands on top bow, front bow and bell rim and the tarnish in the throat.", "Drei Abschnitte mit der Delle, drei Zwingen, der Flicken, Hals, Zwinge mit zwei Flügelschrauben, Becherbogen, Schallbecher mit Wulst, drei Gehäuse mit Deckeln, drei Stangen und Knöpfe, drei Ventilzüge, zwei Stutzen, Mundrohr, zwei Stimmbögen, Hauptzug, zwei Stützen, Mundstück; die abgegriffenen Bänder an oberem Bogen, vorderem Bogen und Becherrand und der Anlauf in der Kehle."),
        "merged": T("Each valve slide is one hairpin in place of its doubled wrap; the gooseneck and the leadpipe are one tube; the guard wires and the inner branches of the valve section are taken into the main slide.", "Jeder Ventilzug ist eine Haarnadel anstelle seiner doppelten Wicklung; Schwanenhals und Mundrohr sind ein Rohr; die Schutzdrähte und die inneren Bögen der Maschine sind in den Hauptzug genommen."),
        "omitted": T("Piston springs and ports, water key, lyre holder, guard plates and the bore of the mouthpiece, which no view sees or which are under 7.5 mm.", "Pumpenfedern und Durchgänge, Wasserklappe, Marschgabelhalter, Schutzbleche und die Bohrung des Mundstücks, die keine Ansicht sieht oder die unter 7,5 mm liegen."),
        "thinElements": T("Tubes of 16 to 19 mm, stems of 9 mm and thumb screws of 8 mm at true size; braces of 8 mm; the bell bead 7 mm; wear, patch edge and tarnish are 0.1 mm texture outlines.", "Rohre von 16 bis 19 mm, Stangen von 9 mm und Flügelschrauben von 8 mm in wahrer Größe; Stützen von 8 mm; der Becherwulst 7 mm; Abrieb, Flickenrand und Anlauf sind Texturumrisse von 0,1 mm."),
        "hatching": T("Each view has its own: from the right slanted lines on the bow worn by the left hand and on the band worn round the outside of the bell rim, from ahead the hand field, the rim band lying behind the flare, and a cross hatch for the tarnish and shade in the throat of the bell, from above slanted lines on the bow worn by the shoulder and on what the small branch leaves free of the front bow and on the worn band of the bell rim.", "Jede Ansicht hat ihre eigene: von rechts schräge Linien auf dem von der linken Hand abgegriffenen Bogen und auf dem außen um den Becherrand abgegriffenen Band, von vorn das Handfeld, das Randband liegt hinter dem Trichter, und eine Kreuzschraffur für Anlauf und Schatten in der Kehle des Schallbechers, von oben schräge Linien auf dem von der Schulter abgegriffenen Bogen und auf dem, was der kleine Abschnitt vom vorderen Bogen frei lässt, und auf dem abgegriffenen Band des Becherrands."),
        "styles": T("Body pen 0.25 mm, the small branch 0.2 mm, leadpipe, casings and main slide 0.18 mm, valve slides and ferrules 0.13 mm, texture 0.1 mm, ground 0.35 mm; the edge and crease of the dent and the gleam lines on the tubes and the flare are strokes chosen per view, and the front view draws the far and the near half of each turn on either side of the valve section; lacquered brass light, the bell a step lighter, nickel and the silver mouthpiece lightest, bare worn brass and the patch as middle-grey outlines.", "Körperstift 0,25 mm, der kleine Abschnitt 0,2 mm, Mundrohr, Gehäuse und Hauptzug 0,18 mm, Ventilzüge und Zwingen 0,13 mm, Textur 0,1 mm, Boden 0,35 mm; Rand und Falte der Delle und die Glanzlinien auf Rohren und Trichter sind je Ansicht gewählte Striche, und die Vorderansicht zeichnet die ferne und die nahe Hälfte jedes Umgangs beiderseits der Maschine; lackiertes Messing hell, der Schallbecher eine Stufe heller, Nickel und das Silbermundstück am hellsten, blankes Messing und der Flicken als mittelgraue Umrisse."),
        "overlays": T("Five regions: body brass, bell brass, nickel, worn brass and mouthpiece; each drawn shape names its region.", "Fünf Regionen: Korpusmessing, Bechermessing, Nickel, abgegriffenes Messing und Mundstück; jede gezeichnete Form nennt ihre Region."),
    },
    100: {
        "silhouette": T("The lying sousaphone drawn anew for 1:100: the coil as two branches, the neck with its collar step, the bell, three valve drums with their studs, three hairpin slides, the leadpipe to the mouthpiece.", "Das liegende Sousaphon, für 1:100 neu gezeichnet: die Windung als zwei Abschnitte, der Hals mit seiner Zwingenstufe, der Schallbecher, drei Ventiltrommeln mit ihren Bolzen, drei Haarnadelzüge, das Mundrohr zum Mundstück."),
        "retained": T("Two branches, neck with collar, elbow, bell, casings, pistons, slides, knuckle tube, leadpipe, main slide, mouthpiece.", "Zwei Abschnitte, Hals mit Zwinge, Bogen, Schallbecher, Gehäuse, Pumpen, Züge, Stutzenrohr, Mundrohr, Hauptzug, Mundstück."),
        "merged": T("Middle and large branch into one, ferrules into the tubes, collar into the neck, caps into the casings, stem and button into one stud, bead into the bell rim, bits into the leadpipe.", "Mittlerer und großer Abschnitt zu einem, Zwingen in die Rohre, Zwinge in den Hals, Deckel in die Gehäuse, Stange und Knopf zu einem Bolzen, Wulst in den Becherrand, Stimmbögen in das Mundrohr."),
        "omitted": T("Dent, patch, braces, thumb screws and all texture.", "Delle, Flicken, Stützen, Flügelschrauben und alle Texturen."),
        "thinElements": T("Tubes of 16 to 19 mm and studs of 17 mm at true size through the 0.2 mm pen.", "Rohre von 16 bis 19 mm und Bolzen von 17 mm in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("Only from ahead: slanted lines in the throat of the bell, which this view looks into.", "Nur von vorn: schräge Linien in der Kehle des Schallbechers, in die diese Ansicht blickt."),
        "styles": T("Body pen 0.2 mm, detail 0.15 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Detail 0,15 mm, Boden 0,25 mm."),
        "overlays": T("The same five regions; the bell carries the worn brass of its rim with the bell brass.", "Dieselben fünf Regionen; der Schallbecher trägt das abgegriffene Messing seines Rands mit dem Bechermessing."),
    },
    200: {
        "silhouette": T("A ring with a horn at its side: the coil as two branches, the neck, the bell, a valve block with a slide deck in the ring and the leadpipe rising to the mouthpiece.", "Ein Ring mit einem Trichter an seiner Seite: die Windung als zwei Abschnitte, der Hals, der Schallbecher, ein Ventilblock mit Zugdeck im Ring und das zum Mundstück aufsteigende Mundrohr."),
        "retained": T("Two branches, neck, elbow, bell, valve block, button bar, slide deck, leadpipe, main slide, mouthpiece.", "Zwei Abschnitte, Hals, Bogen, Schallbecher, Ventilblock, Knopfleiste, Zugdeck, Mundrohr, Hauptzug, Mundstück."),
        "merged": T("The three valves into one block, the three pistons into one bar, the three slides into one stepped deck, the collar into the neck.", "Die drei Ventile zu einem Block, die drei Pumpen zu einer Leiste, die drei Züge zu einem gestuften Deck, die Zwinge in den Hals."),
        "omitted": T("Knuckles, bits and all detail and texture.", "Stutzen, Stimmbögen und alle Details und Texturen."),
        "thinElements": T("The leadpipe at its true 17 to 19 mm through the 0.2 mm pen; the small branch and the main slide widened to 30 mm.", "Das Mundrohr in seinen wahren 17 bis 19 mm über den 0,2-mm-Stift; der kleine Abschnitt und der Hauptzug auf 30 mm verbreitert."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.2 mm, detail 0.15 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Detail 0,15 mm, Boden 0,25 mm."),
        "overlays": T("The small branch carries the nickel of its ferrule with the body brass, the bell the worn brass of its rim.", "Der kleine Abschnitt trägt das Nickel seiner Zwinge mit dem Korpusmessing, der Schallbecher das abgegriffene Messing seines Rands."),
    },
    500: {
        "silhouette": T("A ring of 1.7 mm with a filled funnel of 1.3 mm at its side: the sign of a sousaphone laid down, with the valve mass in the ring and one stroke for the leadpipe.", "Ein Ring von 1,7 mm mit einem gefüllten Trichter von 1,3 mm an seiner Seite: das Zeichen eines abgelegten Sousaphons, mit der Ventilmasse im Ring und einem Strich für das Mundrohr."),
        "retained": T("Ring, neck, elbow, bell, valve mass and leadpipe.", "Ring, Hals, Bogen, Schallbecher, Ventilmasse und Mundrohr."),
        "merged": T("The one and a half turns are one tube of a single turn; valves, pistons and slides one mass; the bell one filled flare.", "Die anderthalb Windungen sind ein Rohr von einem Umgang; Ventile, Pumpen und Züge eine Masse; der Schallbecher ein gefüllter Trichter."),
        "omitted": T("The hollow of the bell, main slide, mouthpiece, collar and all detail.", "Die Höhlung des Schallbechers, Hauptzug, Mundstück, Zwinge und alle Details."),
        "thinElements": T("Widened for the print: the section of the coil to the envelope of its turns and never under 75 mm, the leadpipe from 17 to 19 mm; the body pen of 0.2 mm carries the leadpipe to the 0.2 mm print feature.", "Für den Druck verbreitert: der Querschnitt der Windung auf die Hülle ihrer Umgänge und nie unter 75 mm, das Mundrohr von 17 auf 19 mm; der Körperstift von 0,2 mm trägt das Mundrohr auf das Druckmerkmal von 0,2 mm."),
        "hatching": T("None.", "Keine."),
        "styles": T("Brass 0.72 to 0.78, nickel 0.82; one body pen of 0.2 mm.", "Messing 0,72 bis 0,78, Nickel 0,82; ein Körperstift von 0,2 mm."),
        "overlays": T("The ring carries the body brass with the worn brass, the valve mass the nickel with the mouthpiece.", "Der Ring trägt das Korpusmessing mit dem abgegriffenen Messing, die Ventilmasse das Nickel mit dem Mundstück."),
    },
}
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}


HATCHES = {
    50: [{"id": "bare-brass", "title": T("Lacquer worn to the bare brass", "Lack bis aufs blanke Messing abgegriffen"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.45, "penMm": 0.1},
         {"id": "throat-shade", "title": T("Tarnish and shade in the throat of the bell", "Anlauf und Schatten in der Kehle des Schallbechers"), "pattern": "cross", "angleDeg": 45, "spacingMm": 0.4, "penMm": 0.1}],
    100: [{"id": "throat-shade", "title": T("Shade in the throat of the bell", "Schatten in der Kehle des Schallbechers"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.4, "penMm": 0.1}],
    200: [], 500: [],
}
STROKE_STYLE = {"region": "body-brass", "role": "texture", "tone": 0.5, "flags": {"texture": True}}


def trace(pid, th0, th1, phi, bow=0.0, after="branch-large", dented=False):
    """🪶️ A drawing-only hairline on the skin of the body tube between two angles, `phi` degrees above its outer side; `bow` arches it by so many degrees at its middle."""
    out = []
    for k in range(9):
        th, x = th0 + (th1 - th0) * k / 8, k / 8
        t = (th - 180.0) / 360.0
        a = math.radians(phi + bow * math.sin(math.pi * x))
        d = DENT_DEPTH * math.cos(math.pi / 2 * (th - DENT_AT) / DENT_HALF) ** 2 if dented and abs(th - DENT_AT) < DENT_HALF else 0.0
        q = ring_local(th, tube_v(t) + tube_r(t) * math.sin(a), RING - d / 2 + (tube_r(t) - d / 2) * math.cos(a))
        out.append((*q, 0.0004, 0.0004))
    return Part(pid, "body", "brass-lacquer", "loft", {"sections": out}, after=after, **STROKE_STYLE)


def rubbed(pid, band, after):
    """🧽️ The rubbed field of a worn band as the drawing shows it: inside the contour of the tube, hatched."""
    sections = [(u, v, w, rx * 0.80, ry * 0.80) for u, v, w, rx, ry in helix_sections(band[1], band[0], 6.0)]
    return Part(pid, "body", "brass-worn", "loft", radial(sections), region="worn-brass", role="texture", tone=0.5, after=after, hatch="bare-brass")


def bell_disc(pid, u, r, hatch, tone, role="texture"):
    """🕳️ A drawing-only disc across the bell, seen from ahead."""
    return Part(pid, "bell", "brass-worn", "ru", {"profile": [(u, r), (u + 0.001, r)]}, after="bell", region="bell-brass", role=role, tone=tone, hatch=hatch)


def flare_line(pid, side, axis):
    """✨️ A drawing-only hairline along the outside of the flare, `side` of its radius off the axis."""
    out = [(a, r * side, r * math.sqrt(1 - side * side), 0.0004, 0.0004) if axis == "w" else (a, r * math.sqrt(1 - side * side), r * side, 0.0004, 0.0004) for a, r in FLARE[1:8]]
    return Part(pid, "bell", "brass-lacquer", "loft", {"sections": out}, after="bell", **{**STROKE_STYLE, "region": "bell-brass"})


def view_strokes(s, view):
    """🖊️ The line work of one view of one scale that no solid carries: rubbed fields, dent, gleam and throat, chosen for what this view sees."""
    if s == 50:
        dent = [trace("dent-edge-upper", 306.0, 330.0, 4.0, 34.0, dented=True), trace("dent-edge-lower", 306.0, 330.0, -4.0, -34.0, dented=True), trace("dent-crease", 312.0, 324.0, 0.0, 0.0, dented=True)]
        if view == "elevation":
            return dent + [rubbed("rubbed-hand", WEAR_HAND, "branch-large"), trace("gleam-large", 262.0, 300.0, 38.0), trace("gleam-small", 580.0, 660.0, 30.0, after="branch-small"), flare_line("gleam-bell", 0.45, "v")]
        if view == "front":
            return dent + [rubbed("rubbed-hand", WEAR_HAND, "branch-large"), bell_disc("throat-tarnish", 0.120, 0.1300, "throat-shade", 0.62), bell_disc("throat-mouth", 0.001, 0.1050, "throat-shade", 0.4), trace("gleam-small", 650.0, 700.0, 25.0, after="branch-small")]
        return [dent[0], dent[2], rubbed("rubbed-hand", WEAR_HAND, "branch-large"), rubbed("rubbed-shoulder", WEAR_SHOULDER, "branch-middle"), trace("gleam-large", 205.0, 228.0, 62.0), trace("gleam-middle", 480.0, 520.0, 70.0, after="branch-middle"), trace("gleam-small", 575.0, 655.0, 78.0, after="branch-small"), flare_line("gleam-bell", 0.45, "w")]
    if s == 100 and view == "front":
        return [bell_disc("throat-mouth", 0.001, 0.1050, "throat-shade", 0.45, role="detail")]
    if s == 200 and view == "front":
        return [bell_disc("throat-mouth", 0.001, 0.1050, None, 0.45, role="detail")]
    return []


UNSEEN = {"elevation": ("tarnish-throat", "wear-shoulder", "wear-hand"), "front": ("tarnish-throat", "wear-bell-rim", "wear-shoulder", "wear-hand"), "plan": ("tarnish-throat", "wear-shoulder", "wear-hand")}
VIEW_PENS = {
    50: {"slide": 0.13, "knuckle": 0.13, "leadpipe": 0.18, "main-slide": 0.18, "casing": 0.18, "button": 0.15, "mouthpiece": 0.18, "ferrule": 0.13, "patch": 0.13, "bell-bead": 0.18, "branch-small": 0.2},
    100: {"slide": 0.13, "knuckles": 0.13, "leadpipe": 0.15, "main-slide": 0.15, "casing": 0.15, "piston": 0.13, "mouthpiece": 0.15, "branch-small": 0.18},
    200: {"branch-small": 0.13, "leadpipe": 0.15, "main-slide": 0.15, "slide-deck": 0.15, "button-bar": 0.13, "mouthpiece": 0.15},
    500: {},
}
COIL = ("branch-small", "branch-middle", "branch-large", "coil")
VALVE_PARTS = ("casing", "stem", "button", "piston", "slide", "knuckle", "leadpipe", "tuning-bit", "brace", "mouthpiece", "main-slide", "valve")


def halves(p):
    """🪚️ The far and near pieces of a turn of the coil as the front view needs them: the valve section stands between the two bows."""
    sec = p.geo["sections"]
    out, start = [], 0
    for k in range(1, len(sec)):
        last = k == len(sec) - 1
        if last or (sec[k][0] > 1e-6) != (sec[(start + k) // 2][0] > 0):
            mid = sec[(start + k) // 2][0] > 0
            q = Part(f"{p.id}-{'near' if mid else 'far'}{'' if not any(o.id.startswith(p.id + ('-near' if mid else '-far')) for o in out) else '-2'}", p.bone, p.material, "loft", radial(sec[start:k + 1]), region=p.regions, role=p.role, tone=p.tone, flags=p.flags)
            out.append(q)
            start = k
    return out


def painted_group(p, view):
    """🥞️ The hand-set layer of a part in a view, farthest first: from the right the top bow lies behind the valve section and both lower bows before it, from ahead the back bows behind and the front bows before it, from above the depth alone decides."""
    if view == "elevation":
        return -1 if p.bone == "bell" else 0 if p.id == "branch-middle" else 1 if p.id.startswith(VALVE_PARTS) else 2 if p.id.startswith(COIL) else 0
    if view == "front":
        return 0 if p.id.endswith(("-far", "-far-2")) else 3 if p.id == "main-slide" else 1 if p.id.startswith(VALVE_PARTS) else 2 if p.id.startswith(COIL) else 0
    return 0


def representation(s):
    """🗺️ One authored representation: each view has its own layers, pens, hatches and strokes; within a layer the parts are painted farthest first, a mark directly over the part it lies on."""
    fr = frames({})
    geometry = {}
    for view, near in NEARNESS.items():
        shown = [p for p in parts(s) if not p.thermal_only and p.id not in UNSEEN[view]]
        if view == "front":
            shown = [q for p in shown for q in (halves(p) if p.id.startswith(COIL) else [p])]
        shown += view_strokes(s, view)
        depth = {}
        for p in shown:
            q = [near(world(fr, p.bone, x)) for x in p.points()]
            depth[p.id] = (painted_group(p, view), sum(q) / len(q))
        host = {"branch-large": "branch-large-near", "branch-middle": "branch-middle-near", "branch-small": "branch-small-near"} if view == "front" else {}

        def key(k):
            p = shown[k]
            if p.after:
                return (*depth[({"patch": "branch-large-far", "ferrule-small": "branch-small-far"}.get(p.id) if view == "front" else None) or host.get(p.after, p.after)], 1, k)
            return (*depth[p.id], 0, k)
        shapes = []
        for rank, k in enumerate(sorted(range(len(shown)), key=key)):
            p = shown[k]
            if p.pen is None:
                p.pen = next((pen for name, pen in VIEW_PENS[s].items() if p.id.startswith(name) and p.role != "texture"), None)
            shapes.append(p.shape(2.0 + rank * 0.01))
        geometry[view] = shapes
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": HATCHES[s], "geometry": geometry, "decisions": REP_DECISIONS[s]}


# ---------------------------------------------------------------- rig masses and sections
def ring_section(r, wall):
    """⭕️ Area and second moment of a thin round tube."""
    return math.pi * (r ** 2 - (r - wall) ** 2), math.pi / 4 * (r ** 4 - (r - wall) ** 4)


def finish_rig():
    """🩻️ Masses and sections into the rig."""
    by = {b["id"]: b for b in RIG_BONES}
    for bid, (m, c) in MASS.items():
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": "sousaphone-catalogues"}
    for bid, r, wall, en, de in (("body", 0.054, WALL_BODY, "Body tube at the middle of the large turn, 108 mm brass tube of 0.55 mm wall", "Korpusrohr in der Mitte der großen Windung, 108-mm-Messingrohr mit 0,55 mm Wand"), ("neck", 0.077, WALL_BODY, "Neck, 154 mm brass tube of 0.55 mm wall", "Hals, 154-mm-Messingrohr mit 0,55 mm Wand"), ("bell", 0.09, WALL_BELL, "Bell elbow, 180 mm brass tube of 0.5 mm wall", "Becherbogen, 180-mm-Messingrohr mit 0,5 mm Wand")):
        a, i = ring_section(r, wall)
        by[bid]["section"] = {"areaM2": float(f"{a:.4e}"), "secondMomentM4": float(f"{i:.4e}"), "extremeFibreM": r, "material": "brass-lacquer", "title": T(en, de)}
    for k in range(3):
        a, i = ring_section(CASING_R, 0.0015)
        by[f"valve-{k + 1}"]["section"] = {"areaM2": float(f"{a:.4e}"), "secondMomentM4": float(f"{i:.4e}"), "extremeFibreM": CASING_R, "material": "nickel-plate", "title": T("Piston casing, 37 mm tube of 1.5 mm wall", "Pumpengehäuse, 37-mm-Rohr mit 1,5 mm Wand")}


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T("Stored, the instrument lies on the three lowest points of its large turn, found by letting the rigid body settle under its centre of mass, stated as one contact; with the bell drawn off, a hand at the rim (pin) carries the bell while the body stays on the floor; carried and played, the inside of the top bow rests on the left shoulder (pin) and the left hand steadies the front bow (roller); played, the lips press 25 N along the mouthpiece and up to two fingers press 4 N on the valve buttons.", "Gelagert liegt das Instrument auf den drei tiefsten Punkten seiner großen Windung, gefunden durch das Absetzen des starren Körpers unter seinem Schwerpunkt, als ein Kontakt angegeben; mit abgezogenem Schallbecher trägt eine Hand am Rand (Gelenk) den Becher, während der Korpus am Boden bleibt; getragen und gespielt ruht die Innenseite des oberen Bogens auf der linken Schulter (Gelenk), und die linke Hand stützt den vorderen Bogen (Rollenlager); gespielt drücken die Lippen 25 N entlang des Mundstücks und bis zu zwei Finger 4 N auf die Ventilknöpfe."),
        T(f"The solver treats the asset as one rigid body. Masses are thin-walled sections times length times density: body tube and neck 0.55 mm, small tubes and bell 0.5 mm of brass (8530 kg/m3), casings with pistons 0.33 kg each, the mouthpiece 0.15 kg, and {FITTINGS_KG:.2f} kg of ferrules, guard wires, guard plates, braces, the doubled walls of the slides and solder that the model does not draw, placed on the middle branch, so that the total is the catalogue-typical 12.7 kg.", f"Der Löser behandelt das Asset als einen starren Körper. Massen sind dünnwandige Querschnitte mal Länge mal Dichte: Korpusrohr und Hals 0,55 mm, kleine Rohre und Schallbecher 0,5 mm Messing (8530 kg/m3), Gehäuse mit Pumpen je 0,33 kg, das Mundstück 0,15 kg und {FITTINGS_KG:.2f} kg Zwingen, Schutzdrähte, Schutzbleche, Stützen, doppelte Wände der Züge und Lot, die das Modell nicht zeichnet, auf dem mittleren Abschnitt angesetzt, so dass die Summe die katalogtypischen 12,7 kg ergibt."),
    ],
    "clinical": False,
}


def build(areas):
    """🏁️ Assembles and writes the document."""
    finish_rig()
    bx, by_, bz = bounds(P50, {})
    tubing = sum(tube_length(p.geo["sections"]) for p in P50 if p.kind == "loft" and p.role == "body" and p.id not in ("slide-1", "slide-2", "slide-3"))
    slides = sum(tube_length(p.geo["sections"]) for p in P50 if p.id.startswith("slide-"))
    asset = {
        "id": "used-sousaphone",
        "category": "objects",
        "title": T("Used Sousaphone", "Gebrauchtes Sousaphon"),
        "summary": T(
            f"A second-hand BB flat brass sousaphone as the depot of a marching band, a music school or a used-instrument dealer offers it, cleaned, oiled and ready to play again: one and a half turns of conical tube on a coil of 0.87 m that goes round the body of the player, three piston valves with their slides in front of the chest, a leadpipe with two tuning bits and a silver-plated mouthpiece, and a detachable bell of 660 mm on a collar with two thumb screws, {M_TOTAL:.1f} kg together. The clear lacquer is yellowed and worn through to bare brass on the top bow where it rides on the shoulder, on the front bow under the left hand and at the bell rim; the lower front bow carries a dent, the lower back bow a soldered patch, the nickel of the valves is dull. Poses: laid on the floor, bell drawn off the collar, carried on the shoulder, played on the march.",
            f"Ein gebrauchtes Messing-Sousaphon in B, wie es das Lager einer Marschkapelle, eine Musikschule oder ein Gebrauchtinstrumentenhandel anbietet, gereinigt, geölt und wieder spielbereit: anderthalb Windungen konisches Rohr auf einer Windung von 0,87 m, die um den Körper des Spielers läuft, drei Pumpventile mit ihren Zügen vor der Brust, ein Mundrohr mit zwei Stimmbögen und versilbertem Mundstück und ein abnehmbarer Schallbecher von 660 mm auf einer Zwinge mit zwei Flügelschrauben, zusammen {M_TOTAL:.1f} kg. Der Klarlack ist vergilbt und am oberen Bogen, wo er auf der Schulter reitet, am vorderen Bogen unter der linken Hand und am Becherrand bis aufs blanke Messing durchgegriffen; der untere vordere Bogen trägt eine Delle, der untere hintere Bogen einen gelöteten Flicken, das Nickel der Ventile ist stumpf. Posen: auf dem Boden abgelegt, Schallbecher von der Zwinge gezogen, auf der Schulter getragen, im Marsch gespielt."),
        "tags": TAGS,
        "provenance": with_source_statement({"author": "Semio staffage instrument authors (used and reclaimed completion, row 38)", "method": "handcrafted", "created": "2026-12-24", "references": REFS,
                       "notes": T(
                           f"Sousaphone in BB flat (Hornbostel-Sachs 423.232) with three piston valves and a detachable forward bell. Literature and catalogue values: bore 18.6 mm, bell 660 mm, {TARGET_KG:.1f} kg. Authored estimates: the conical tube of {TURNS:.1f} turns growing from 28 to 148 mm on a 0.72 m circle, neck and collar of 160 mm, bell elbow and a flare of 0.35 m, casings of 37 mm at 46 mm pitch, stroke 22 mm, mouthpiece 85 mm with a 45 mm rim; modelled main tubing {tubing:.2f} m of the real 5.5 m, valve slides {slides:.2f} m as single hairpins, the rest inside the valves and in the wraps the model merges. The playing position is built on a standing player with the shoulder at 1.44 m and the lips at 1.50 m (illustrative). The resting position on the floor is computed, not observed. Traces of use: lacquer worn through on the top bow, the front bow and the bell rim, a dent in the lower front bow, a soldered brass patch on the lower back bow, tarnish in the bell throat, yellowed lacquer, dull nickel, worn silver at the mouthpiece rim. Nothing that stops it from being played.",
                           f"Sousaphon in B (Hornbostel-Sachs 423.232) mit drei Pumpventilen und abnehmbarem, nach vorn gerichtetem Schallbecher. Literatur- und Katalogwerte: Bohrung 18,6 mm, Schallbecher 660 mm, {TARGET_KG:.1f} kg. Geschätzt: das konische Rohr von {TURNS:.1f} Windungen, von 28 auf 148 mm wachsend, auf einem 0,72-m-Kreis, Hals und Zwinge von 160 mm, Becherbogen und ein Trichter von 0,35 m, Gehäuse von 37 mm bei 46 mm Teilung, Hub 22 mm, Mundstück 85 mm mit 45-mm-Rand; modellierte Hauptrohrlänge {tubing:.2f} m der wirklichen 5,5 m, Ventilzüge {slides:.2f} m als einfache Haarnadeln, der Rest in den Ventilen und in den Wicklungen, die das Modell zusammenfasst. Die Spielhaltung ist an einem stehenden Spieler mit der Schulter auf 1,44 m und den Lippen auf 1,50 m aufgebaut (illustrativ). Die Ruhelage am Boden ist berechnet, nicht beobachtet. Gebrauchsspuren: durchgegriffener Lack an oberem Bogen, vorderem Bogen und Becherrand, eine Delle im unteren vorderen Bogen, ein gelöteter Messingflicken am unteren hinteren Bogen, Anlauf in der Becherkehle, vergilbter Lack, stumpfes Nickel, abgeriebenes Silber am Mundstückrand. Nichts, was das Spielen verhindert.")}),
        "dimensions": {"heightM": round(by_[1], 3), "widthM": round(bx[1] - bx[0], 3), "depthM": round(bz[1] - bz[0], 3), "massKg": round(M_TOTAL, 3)},
        "materials": MATERIALS,
        "rig": {"kind": "mechanical", "root": "floor", "bones": RIG_BONES},
        "anchors": ANCHORS,
        "representations": {str(s): representation(s) for s in (50, 100, 200, 500)},
        "symbols": [],
        "poses": POSES,
        "clips": CLIPS,
        "thermal": thermal_model(areas),
        "structure": STRUCTURE,
        "volumes": {str(s): volume(s) for s in (50, 100, 200, 500)},
        "presentation": {"defaultPose": "stored", "defaultClip": "march", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] masses { {b: round(m, 3) for b, (m, _) in MASS.items()} } total {M_TOTAL:.3f} fittings {FITTINGS_KG} tubing {tubing:.2f} slides {slides:.2f}")
    print(f"[DEBUG] centre {[round(c, 3) for c in CENTRE]} back {[round(c, 3) for c in BACK]} collar {[round(c, 3) for c in COLLAR]} throat {[round(c, 3) for c in THROAT]} helix start {[round(c, 3) for c in HELIX_START]}")
    print(f"[DEBUG] bottom points {[[round(c, 3) for c in body_to_p(ring_local(th, tube_v((th - 180) / 360)))] for th in (270.0, 630.0)]} front {[[round(c, 3) for c in body_to_p(ring_local(th, tube_v((th - 180) / 360)))] for th in (360.0, 720.0)]}")
    print(f"[DEBUG] valves {[[round(c, 3) for c in v] for v in VALVES]} row {[round(c, 2) for c in V_ROW]} out {[round(c, 2) for c in V_OUT]}")
    print(f"[DEBUG] floor normal in body frame {[round(c, 3) for c in apply(transpose(BODY_R), FLOOR_N)]} body rest angles {BODY_ANGLES} store at {[round(c, 3) for c in STORE_AT]}")
    print(f"[DEBUG] bounds stored {[[round(c, 3) for c in b] for b in (bx, by_, bz)]}")
    for name, pose in (("bell-off", BELL_DRAWN), ("carried", CARRIED), ("played", PLAYED)):
        print(f"[DEBUG] bounds {name} {[[round(c, 3) for c in b] for b in bounds(P50, pose)]}")
    fr = frames(PLAYED)
    print(f"[DEBUG] played lips {[round(c, 3) for c in world(fr, 'mouthpiece', (MP_LEN, 0, 0))]} shoulder {[round(c, 3) for c in world(fr, 'body', SHOULDER_LOCAL)]} bell centre {[round(c, 3) for c in world(fr, 'bell', (FLARE_L, 0, 0))]} z {round(_zp, 3)} {round(_zc, 3)}")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} parts {len(pl)} mass {sum(p.mass for p in pl):.3f}")




def tops():
    """🔝️ Debug: the highest parts of every scale in the stored pose."""
    fr = frames({})
    for sc in (50, 100, 200, 500):
        rows = []
        for p in parts(sc):
            if p.flags.get("texture") or p.thermal_only:
                continue
            q = [world(fr, p.bone, x) for x in p.points()]
            rows.append((max(c[1] for c in q), min(c[0] for c in q), max(c[0] for c in q), p.id))
        rows.sort(reverse=True)
        fl = sorted((min(c[1] for c in [world(fr, p.bone, x) for x in p.points()]), p.id) for p in parts(sc) if not p.thermal_only and not p.flags.get("texture"))[:3]
        print(f"[DEBUG] 1:{sc} low {[(round(a, 3), b) for a, b in fl]} top {[(round(r[0], 3), r[3]) for r in rows[:2]]} xmin {min(rows, key=lambda r: r[1])[1:4:2]} xmax {max(rows, key=lambda r: r[2])[2:4]}")


if __name__ == "__main__":
    _files = [a for a in sys.argv[1:] if not a.startswith("--")]
    build(json.loads(Path(_files[0]).read_text()) if _files else {})
    if "--tops" in sys.argv:
        tops()
