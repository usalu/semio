"""🎷️ Authoritative generator of the staffage asset `used-saxophone`: every hand-chosen number of the used alto saxophone, its neck strap, its folding stand and its contoured case lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-saxophone.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

Every physical part is defined once per scale in the rest frame of its bone (u along the bone, v its normal, w lateral) and written twice: as a 3D solid of the `volumes` lists and as a 2D shape of the same geometry, so the three views and the model agree in every pose and clip instant. Each scale has its own hand-drawn part list.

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
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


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


def circle(cx, cy, r, n=12):
    """⭕️ A polygon of n points on a circle."""
    return [(cx + r * math.cos(TAU * k / n), cy + r * math.sin(TAU * k / n)) for k in range(n)]


def arc(cx, cy, r, a0, a1, n):
    """🌙️ Points on an arc from a0 to a1 degrees, both ends included."""
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * k / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * k / n))) for k in range(n + 1)]


def path_length(path):
    """📏️ Length of a polyline of (a, b, r) points."""
    return sum(math.hypot(q[0] - p[0], q[1] - p[1]) for p, q in zip(path, path[1:]))


def half_outline(profile):
    """✏️ A revolve profile (axial, radial) closed to the axis for a mirrored 2D revolved shape."""
    return [(profile[0][0], 0.0)] + list(profile) + [(profile[-1][0], 0.0)]


def torus(a, r, ring, n=12):
    """🍩️ A closed loop profile of a ring of wire radius `ring` at axial a and radius r (first point repeated)."""
    loop = circle(a, r, ring, n)
    return loop + [loop[0]]


def shell_loop(profile, wall):
    """🔔️ Closed loop of a spun shell: outer flare forward, inner flare back one wall thickness in (first point repeated)."""
    loop = list(profile) + [(a, max(r - wall, 0.0005)) for a, r in reversed(profile)]
    return loop + [loop[0]]


class Part:
    """🧩️ One physical part of one scale on one bone: its 3D solid and its 2D `solid` shape with the same geometry.

    Kinds (bone-local metres): `box` lo/hi (u, v, w); `pv` an extrusion of a (u, w) profile along v from v0 to v1 (optional `holes`); `ru` a revolve about the bone axis u of an open (closed through the axis) or closed-loop profile (axial, radial), drawn with `outline` (default the profile closed to the axis); `tube` a loft of round sections along a path of (u, w, r) in the plane v = `v`, drawn as its band swept across v; `cap_v` a round bar along v at (u, w) with flat ends at v0 and v1, the same twelve-sided section in 3D and 2D; `cap_u` a capsule along u at (v, w) from u0 to u1.
    With `zrest` (the rest lateral position of an unrotated bone's origin) a box or a `cap_u` is drawn as its (u, v) side swept laterally. `region` is one region id or a list of the regions a merged mass stands for.
    """

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, pen=None, draw=True, mass=0.0, com=None, extra=None, solid3d=True, zrest=None):
        self.id, self.bone, self.material, self.kind, self.geo = pid, bone, material, kind, geo
        self.regions = [region] if isinstance(region, str) else list(region or [])
        self.region = self.regions[0] if self.regions else None
        self.role, self.tone, self.flags, self.pen, self.draw = role, tone, flags or {}, pen, draw
        self.mass, self.com, self.extra, self.solid3d, self.zrest = mass, com, extra or {}, solid3d, zrest

    def solid(self):
        """🧊️ The 3D solid of the part."""
        g = self.geo
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            s = {"kind": "box", "size": [r6(h - l) for l, h in zip(lo, hi)], "transform": {"translation": [r6((l + h) / 2) for l, h in zip(lo, hi)]}}
        elif self.kind == "pv":
            s = {"kind": "extrude", "profile": pts([(w, u) for u, w in ccw(g["profile"])]), "plane": "zx", "from": r6(g["v0"]), "to": r6(g["v1"])}
            if g.get("holes"):
                s["holes"] = [pts([(w, u) for u, w in ccw(h)][::-1]) for h in g["holes"]]
        elif self.kind == "ru":
            s = {"kind": "revolve", "profile": pts(g["profile"]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind == "tube":
            s = {"kind": "loft", "sections": [{"at": [r6(a), r6(g["v"]), r6(b)], "rx": r6(r), "ry": r6(r)} for a, b, r in g["path"]], "capStart": True, "capEnd": True}
        elif self.kind == "cap_v":
            s = {"kind": "extrude", "profile": pts([(w, u) for u, w in ccw(circle(g["u"], g["w"], g["r"], 12))]), "plane": "zx", "from": r6(min(g["v0"], g["v1"])), "to": r6(max(g["v0"], g["v1"]))}
        elif self.kind == "cap_u":
            s = {"kind": "capsule", "p0": [r6(g["u0"] + g["r"]), r6(g["v"]), r6(g["w"])], "p1": [r6(g["u1"] - g["r"]), r6(g["v"]), r6(g["w"])], "r0": r6(g["r"]), "r1": r6(g["r"])}
        else:
            raise ValueError(self.kind)
        out = {"id": self.id, **s, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        out.update(self.extra)
        return out

    def shape(self, z):
        """✏️ The 2D shape of the part with its `solid` placement (the same in elevation, front and plan)."""
        g = self.geo
        if self.zrest is not None and self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            points, solid = rect(lo[0], hi[0], lo[1], hi[1]), {"kind": "extruded", "sweep": "w", "z0": r6(self.zrest + lo[2]), "z1": r6(self.zrest + hi[2])}
        elif self.zrest is not None and self.kind == "cap_u":
            points, solid = rect(g["u0"], g["u1"], g["v"] - g["r"], g["v"] + g["r"]), {"kind": "extruded", "sweep": "w", "z0": r6(self.zrest + g["w"] - g["r"]), "z1": r6(self.zrest + g["w"] + g["r"])}
        elif self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            points, solid = rect(lo[0], hi[0], lo[2], hi[2]), {"kind": "extruded", "sweep": "v", "z0": r6(lo[1]), "z1": r6(hi[1])}
        elif self.kind == "pv":
            points, solid = g["profile"], {"kind": "extruded", "sweep": "v", "z0": r6(g["v0"]), "z1": r6(g["v1"])}
        elif self.kind == "ru":
            points = g.get("outline") or (g["profile"][:-1] if g["profile"][0] == g["profile"][-1] else half_outline(g["profile"]))
            solid = {"kind": "revolved", "axisBone": self.bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}
        elif self.kind == "tube":
            rmax = max(r for _, _, r in g["path"])
            points, solid = band(g["path"]), {"kind": "extruded", "sweep": "v", "z0": r6(g["v"] - rmax), "z1": r6(g["v"] + rmax)}
        elif self.kind == "cap_v":
            points, solid = circle(g["u"], g["w"], g["r"], 12), {"kind": "extruded", "sweep": "v", "z0": r6(min(g["v0"], g["v1"])), "z1": r6(max(g["v0"], g["v1"]))}
        elif self.kind == "cap_u":
            points, solid = circle(g["v"], g["w"], g["r"], 12), {"kind": "extruded", "sweep": "u", "z0": r6(g["u0"]), "z1": r6(g["u1"])}
        else:
            raise ValueError(self.kind)
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": True, "tone": self.tone}
        if len(self.regions) == 1:
            shape["region"] = self.region
        elif self.regions:
            shape["regions"] = self.regions
        shape["material"] = self.material
        if self.pen is not None:
            shape["penMm"] = self.pen
        ring = pts(ccw(points) if self.kind != "ru" else points)
        if self.kind == "pv" and g.get("holes"):
            d = "M " + " L ".join(f"{a} {b}" for a, b in ring) + " Z " + " ".join("M " + " L ".join(f"{a} {b}" for a, b in pts(ccw(h)[::-1])) + " Z" for h in g["holes"])
            shape.update({"kind": "path", "d": d, "solid": solid})
        else:
            shape.update({"kind": "poly", "points": ring, "closed": True, "solid": solid})
        return shape


def mul(a, b):
    """✖️ Product of two 3 x 3 matrices."""
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def transpose(a):
    """🔃️ Transpose of a 3 x 3 matrix."""
    return [[a[j][i] for j in range(3)] for i in range(3)]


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


def norm(v):
    """📐️ A unit vector."""
    n = math.sqrt(sum(c * c for c in v))
    return [c / n for c in v]


def cross(a, b):
    """➕️ Component cross product."""
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def bone(bid, parent, en, de, x, y, z, angle, length, joint, abduction=None, twist=None):
    """🦴️ One bone."""
    b = {"id": bid, "parent": parent, "title": T(en, de), "x": r6(x), "y": r6(y)}
    if z:
        b["z"] = r6(z)
    b["angleDeg"] = r6(angle)
    if abduction:
        b["abductionDeg"] = r6(abduction)
    if twist:
        b["twistDeg"] = r6(twist)
    b.update({"lengthM": r6(length), "joint": joint})
    return b



def mat(mid, en, de, eps, alpha, rho, k, cp, e=None, f=None, src="literature", ref="incropera-2018"):
    """🧪️ One material."""
    m = {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        m["elasticModulusPa"] = e
    if f:
        m["strengthPa"] = f
    m.update({"source": src, "reference": ref})
    return m



def loft_sections(path):
    """🌀️ The round sections of a path in the plane of the instrument, each with its stated frame (x in the plane, y along w, normal along the path), so that straight and bent stretches join without a twist."""
    out = []
    for k, (u, v, w, r) in enumerate(path):
        way = [norm((q[0] - p[0], q[1] - p[1], 0.0)) for p, q in zip(path[max(k - 1, 0):k + 1], path[max(k - 1, 0) + 1:k + 2])]
        half = math.atan2(sum(d[1] for d in way), sum(d[0] for d in way)) / 2
        lo, hi = (math.cos(half) - math.sin(half)) / 2, (math.cos(half) + math.sin(half)) / 2
        out.append({"at": [r6(u), r6(v), r6(w)], "rx": r6(r), "ry": r6(r), "rotation": [r6(lo), r6(hi), r6(hi), r6(lo)]})
    return out


class P2(Part):
    """🎷️ A part with the further kinds this asset needs: `loft` round sections along a 3D path of (u, v, w, r), drawn as the same loft; `pw` an extrusion of a (u, v) profile along w from w0 to w1 (optional `holes`), drawn as that profile swept laterally from the rest position `zrest` of the bone; `raw` any solid given as it is, drawn as the body it is.

    `views` limits the drawing to the named views (a stroke that belongs to one view only).
    """

    def __init__(self, *a, views=None, **kw):
        super().__init__(*a, **kw)
        self.views = views

    def solid(self):
        """🗿️ The 3D solid of the part."""
        g = self.geo
        if self.kind == "loft":
            s = {"kind": "loft", "sections": loft_sections(g["path"]), "capStart": True, "capEnd": True}
        elif self.kind == "pw":
            s = {"kind": "extrude", "profile": pts(ccw(g["profile"])), "plane": "xy", "from": r6(g["w0"]), "to": r6(g["w1"])}
            if g.get("holes"):
                s["holes"] = [pts(ccw(h)[::-1]) for h in g["holes"]]
        elif self.kind == "raw":
            s = dict(g["solid"])
        else:
            return super().solid()
        out = {"id": self.id, **s, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        out.update(self.extra)
        return out

    def shape(self, z):
        """🖊️ The 2D shape of the part."""
        g = self.geo
        if self.kind not in ("loft", "pw", "raw"):
            return super().shape(z)
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": True, "tone": self.tone}
        if len(self.regions) == 1:
            shape["region"] = self.region
        elif self.regions:
            shape["regions"] = self.regions
        shape["material"] = self.material
        if self.pen is not None:
            shape["penMm"] = self.pen
        if self.kind == "loft":
            shape.update({"kind": "loft", "sections": loft_sections(g["path"])})
        elif self.kind == "raw":
            shape.update({"kind": "body", "of": [self.id]})
        else:
            solid = {"kind": "extruded", "sweep": "w", "z0": r6((self.zrest or 0.0) + g["w0"]), "z1": r6((self.zrest or 0.0) + g["w1"])}
            ring = pts(ccw(g["profile"]))
            if g.get("holes"):
                d = "M " + " L ".join(f"{a} {b}" for a, b in ring) + " Z " + " ".join("M " + " L ".join(f"{a} {b}" for a, b in pts(ccw(h)[::-1])) + " Z" for h in g["holes"])
                shape.update({"kind": "path", "d": d, "solid": solid})
            else:
                shape.update({"kind": "poly", "points": ring, "closed": True, "solid": solid})
        return shape


def capsule(p0, p1, r, r1=None):
    """💊️ A raw capsule solid between two bone-local points."""
    return {"solid": {"kind": "capsule", "p0": [r6(c) for c in p0], "p1": [r6(c) for c in p1], "r0": r6(r), "r1": r6(r if r1 is None else r1)}, "pts": [p0, p1], "r": r}


def blob(at, radii):
    """🫧️ A raw ellipsoid solid at a bone-local point."""
    return {"solid": {"kind": "ellipsoid", "radii": [r6(c) for c in radii], "transform": {"translation": [r6(c) for c in at]}}, "pts": [at], "r": max(radii)}


def rounded(x0, x1, z0, z1, radii, n=5):
    """🔲️ A rectangle with one radius per corner (x0 z0, x1 z0, x1 z1, x0 z1), counter-clockwise."""
    out = []
    for (cx, cz, a0), r in zip(((x0, z0, 180), (x1, z0, 270), (x1, z1, 0), (x0, z1, 90)), radii):
        sx, sz = (1 if cx == x0 else -1), (1 if cz == z0 else -1)
        out += arc(cx + sx * r, cz + sz * r, r, a0, a0 + 90, n)
    return out


def lerp(table, a):
    """📈️ Linear interpolation in a table of (a, r)."""
    for (a0, r0), (a1, r1) in zip(table, table[1:]):
        if a <= a1:
            return r0 + (r1 - r0) * (a - a0) / (a1 - a0)
    return table[-1][1]


def revolve_area(profile):
    """🥁️ Lateral surface of a revolve profile polyline (Pappus)."""
    return sum(TAU * (r0 + r1) / 2 * math.hypot(a1 - a0, r1 - r0) for (a0, r0), (a1, r1) in zip(profile, profile[1:]))


def revolve_com(profile):
    """🎯️ Axial centre of the lateral surface of a revolve profile."""
    w = [(TAU * (r0 + r1) / 2 * math.hypot(a1 - a0, r1 - r0), (a0 + a1) / 2) for (a0, r0), (a1, r1) in zip(profile, profile[1:])]
    return sum(a * m for a, m in w) / sum(a for a, _ in w)


def loft_shell(path, wall, rho):
    """🏋️ Mass and centre of a thin-walled round tube along a (u, v, w, r) path."""
    m, c = 0.0, [0.0, 0.0, 0.0]
    for p, q in zip(path, path[1:]):
        dm = TAU * (p[3] + q[3]) / 2 * wall * math.dist(p[:3], q[:3]) * rho
        m += dm
        c = [c[k] + dm * (p[k] + q[k]) / 2 for k in range(3)]
    return m, tuple(x / m for x in c)


# ---------------------------------------------------------------- reference numbers (report table)
RHO_BRASS, RHO_STEEL, RHO_CASE, RHO_FOAM, RHO_EBONITE, RHO_NYLON, RHO_RUBBER = 8530.0, 7850.0, 600.0, 45.0, 1150.0, 1140.0, 1100.0
WALL = 0.00065
BODY_TOP, BODY_R0, BODY_R1 = 0.500, 0.0300, 0.0125
BOW_R, BOW_R1 = 0.052, 0.0340
BELL_AT, BELL_TILT = (0.0, -2 * BOW_R), -8.0
BELL = [(0.0, 0.0340), (0.060, 0.0362), (0.120, 0.0388), (0.180, 0.0420), (0.235, 0.0463), (0.270, 0.0505), (0.295, 0.0550), (0.312, 0.0590), (0.322, 0.0612), (0.325, 0.0615)]
BELL_LEN = 0.325
NECK_AT = 0.520
NECK_S0, NECK_R, NECK_BEND, NECK_S1 = 0.014, 0.062, 80.0, 0.070
NECK_LEN = NECK_S0 + NECK_R * math.radians(NECK_BEND) + NECK_S1
NECK_RA, NECK_RB = 0.0122, 0.0066
MP_ON, MP_LEN = 0.024, 0.094
MOUTHPIECE = [(0.0, 0.0122), (0.004, 0.0130), (0.040, 0.0128), (0.052, 0.0118), (0.075, 0.0085), (0.090, 0.0050), (0.094, 0.0035)]
RING_U = 0.265
STRAP_LEN, STRAP_HALF, PAD_HALF = 0.460, 0.062, 0.017
STRAP_REST = 175.0
ROD_DEG = 50.0
KEY_DEG = 12.0
KEYS = [("b", 0.435, 0.0100), ("a", 0.400, 0.0115), ("g", 0.355, 0.0130), ("f", 0.235, 0.0155), ("e", 0.190, 0.0165), ("d", 0.140, 0.0175)]
KEY_NAMES = {"b": ("B key (left index finger)", "H-Klappe (linker Zeigefinger)"), "a": ("A key (left middle finger)", "A-Klappe (linker Mittelfinger)"), "g": ("G key (left ring finger)", "G-Klappe (linker Ringfinger)"), "f": ("F key (right index finger)", "F-Klappe (rechter Zeigefinger)"), "e": ("E key (right middle finger)", "E-Klappe (rechter Mittelfinger)"), "d": ("D key (right ring finger)", "D-Klappe (rechter Ringfinger)")}
SAX_KG, MP_KG, STRAP_KG = 2.45, 0.050, 0.070
LEAN_STAND, LEAN_PLAY = 78.0, 100.0
CRADLE_TOP = 0.130
YOKE_A = 0.235
FEET = [(-0.270, 0.150), (-0.270, -0.150), (0.150, 0.0)]
HUB_Y, FOOT_R = 0.100, 0.0125
LIPS = (-0.700, 1.500)
NAPE = (-0.870, 1.440)
CARRY_Y = 0.760
SHELL, LINING = 0.006, 0.0065
U_MIN, U_MAX, V_MIN, V_MAX = -0.090, 0.571, -0.219, 0.049
ZS = -0.217
CZ0, CASE_MID_X = ZS + 0.300, -0.080
H_BASE, H_TOP, BED_Y = 0.095, 0.158, 0.080
LID_OPEN = 100.0
NECK_STOW = (0.352, -0.050, -90.0)
STRAP_STOW = (0.010, -0.016, -0.044)
LIP_N, FINGER_N, THUMB_N = 5.0, 1.5, 6.0
BREATH_R = 0.045


def rb(u):
    """📏️ Outer radius of the conical body tube at height u above the bow."""
    return BODY_R0 + (BODY_R1 - BODY_R0) * u / BODY_TOP


def rbell(a):
    """🔔️ Outer radius of the bell at axial distance a from the bow."""
    return lerp(BELL, a)


def bow_point(deg):
    """🌙️ Centre line of the bow in the plane of the instrument: 0 degrees under the body tube, 180 under the bell."""
    t = math.radians(deg)
    return (-BOW_R * math.sin(t), -BOW_R + BOW_R * math.cos(t))


def bow_path(d0=0.0, d1=180.0, n=12, grow=0.0):
    """🪝️ The bow as a loft path from d0 to d1 degrees."""
    return [(*bow_point(d0 + (d1 - d0) * k / n), 0.0, BODY_R0 + (BOW_R1 - BODY_R0) * (d0 + (d1 - d0) * k / n) / 180.0 + grow) for k in range(n + 1)]


def bow_joined(path, lead=0.010):
    """🔗️ A coarse bow with a short straight lead into the body tube and into the tilted bell, so that its few sections close flush on both."""
    t = math.radians(BELL_TILT)
    u, v, w, r = path[-1]
    return [(path[0][0] + lead, *path[0][1:])] + path + [(u + lead * math.cos(t), v + lead * math.sin(t), w, r)]


def neck_point(s):
    """🦢️ Point and direction (degrees) of the neck centre line at arc length s from the tenon, in the neck frame."""
    arc_len = NECK_R * math.radians(NECK_BEND)
    if s <= NECK_S0:
        return (s, 0.0), 0.0
    if s <= NECK_S0 + arc_len:
        t = (s - NECK_S0) / NECK_R
        return (NECK_S0 + NECK_R * math.sin(t), NECK_R * (1 - math.cos(t))), math.degrees(t)
    t = math.radians(NECK_BEND)
    d = s - NECK_S0 - arc_len
    return (NECK_S0 + NECK_R * math.sin(t) + d * math.cos(t), NECK_R * (1 - math.cos(t)) + d * math.sin(t)), NECK_BEND


def neck_r(s):
    """📐️ Outer radius of the neck tube at arc length s."""
    return NECK_RA + (NECK_RB - NECK_RA) * s / NECK_LEN


def neck_path(s0, s1, n, grow=0.0, r=None):
    """🧵️ The neck as a loft path between two arc lengths."""
    return [(*neck_point(s0 + (s1 - s0) * k / n)[0], 0.0, (neck_r(s0 + (s1 - s0) * k / n) if r is None else r) + grow) for k in range(n + 1)]


MP_S = NECK_LEN - MP_ON
MP_AT = neck_point(MP_S)[0]
RING_V = rb(RING_U) + 0.007
CASE_LEN = U_MAX - U_MIN + 2 * (SHELL + LINING)
CASE_W = V_MAX - V_MIN + 2 * (SHELL + LINING)
CX0, CX1 = CASE_MID_X - CASE_LEN / 2, CASE_MID_X + CASE_LEN / 2
CZ1 = CZ0 + CASE_W
BED = (CX1 - SHELL - LINING + U_MIN, BED_Y, CZ0 + SHELL + LINING + V_MAX)
GRIP = (CX0, 0.072, CZ0 - 0.028)
HINGE = (CX0, H_BASE, CZ1)
CORNERS = (0.040, 0.055, 0.090, 0.045)


def cframe(x, y, z):
    """📦️ World point of the rest pose to the frame of the case bone (origin on the handle axis at the neck end)."""
    return (x - GRIP[0], y - GRIP[1], z - GRIP[2])


def lframe(x, y, z):
    """🗃️ World point of the closed lid to the frame of the lid bone (origin on the hinge axis)."""
    return (x - HINGE[0], y - HINGE[1], z - HINGE[2])


def outline(inset, frame):
    """🗺️ The contoured plan outline of the case, inset by a distance, in the (u, w) plane of a bone frame."""
    return [frame(x, 0, z)[0::2] for x, z in rounded(CX0 + inset, CX1 - inset, CZ0 + inset, CZ1 - inset, [max(r - inset, 0.004) for r in CORNERS])]


def cbox(pid, lo, hi, **kw):
    """🧳️ A box part of the case bone from world corners of the rest pose."""
    return P2(pid, "case", kw.pop("material", "case-ply-tolex"), "box", {"lo": cframe(*lo), "hi": cframe(*hi)}, zrest=GRIP[2], **kw)


def lbox(pid, lo, hi, **kw):
    """🗄️ A box part of the lid bone from world corners of the closed lid."""
    return P2(pid, "lid", kw.pop("material", "case-ply-tolex"), "box", {"lo": lframe(*lo), "hi": lframe(*hi)}, **kw)


def box_mass(lo, hi, rho):
    """⚖️ Mass and centre of a solid box."""
    return abs((hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2])) * rho, tuple((a + b) / 2 for a, b in zip(lo, hi))


# ---------------------------------------------------------------- placement of the saxophone on its stand
UDIR = (math.cos(math.radians(LEAN_STAND)), math.sin(math.radians(LEAN_STAND)))
VDIR = (-UDIR[1], UDIR[0])
BDIR = (math.cos(math.radians(LEAN_STAND + BELL_TILT)), math.sin(math.radians(LEAN_STAND + BELL_TILT)))
_bow_c = (-BOW_R * VDIR[0], -BOW_R * VDIR[1])
SAX_Y = CRADLE_TOP + BOW_R + (BODY_R0 + BOW_R1) / 2 - _bow_c[1]
_b0 = (BELL_AT[1] * VDIR[0], BELL_AT[1] * VDIR[1])
_yoke = (_b0[0] + YOKE_A * BDIR[0] + rbell(YOKE_A) * BDIR[1], _b0[1] + YOKE_A * BDIR[1] - rbell(YOKE_A) * BDIR[0])
YOKE_PAD = 0.014
YOKE_BAR_R = 0.007
SAX_X = -(_yoke[0] + YOKE_PAD + YOKE_BAR_R)
SAX_AT = (SAX_X, SAX_Y, ZS)
YOKE_X, YOKE_Y = SAX_X + _yoke[0], SAX_Y + _yoke[1]
CRADLE_X = SAX_X + _bow_c[0]
YOKE_HALF = rbell(YOKE_A) + 0.016

# ---------------------------------------------------------------- the saxophone, one hand-drawn list per scale
BR = {"material": "brass-lacquer", "region": "sax-brass", "tone": 0.74}
KY = {"material": "nickel-plate", "region": "keys", "role": "detail", "tone": 0.86}
WORN = {"material": "brass-worn", "region": "worn-brass", "role": "texture", "tone": 0.5, "flags": {"texture": True}}


def rod_at(u, off=0.007):
    """🪡️ Place (v, w) of a hinge rod beside the body tube at height u: on the right of the stacks, 50 degrees round from the front."""
    d = rb(u) + off
    return (-d * math.cos(math.radians(ROD_DEG)), -d * math.sin(math.radians(ROD_DEG)))


def disc_v(pid, bone, u, w, r, v0, v1, n=14, **kw):
    """🔘️ A round plate with its axis along v."""
    return P2(pid, bone, kw.pop("material"), "pv", {"profile": circle(u, w, r, n), "v0": min(v0, v1), "v1": max(v0, v1)}, **kw)


def disc_w(pid, bone, u, v, r, w0, w1, n=14, hole=None, **kw):
    """🪙️ A round plate with its axis along w."""
    geo = {"profile": circle(u, v, r, n), "w0": min(w0, w1), "w1": max(w0, w1)}
    if hole:
        geo["holes"] = [circle(u, v, hole, n)]
    return P2(pid, bone, kw.pop("material"), "pw", geo, zrest=ZS, **kw)


def plate_w(pid, bone, profile, w0, w1, holes=None, **kw):
    """🧇️ A plate in the plane of the instrument."""
    geo = {"profile": profile, "w0": min(w0, w1), "w1": max(w0, w1)}
    if holes:
        geo["holes"] = holes
    return P2(pid, bone, kw.pop("material"), "pw", geo, zrest=kw.pop("zrest", ZS), **kw)


def sleeve(a0, a1, radius, lift=0.0003, thick=0.0006, n=4):
    """🧤️ Closed loop of a thin sleeve over a revolved surface from a0 to a1."""
    outer = [(a0 + (a1 - a0) * k / n, radius(a0 + (a1 - a0) * k / n) + lift + thick) for k in range(n + 1)]
    inner = [(a, r - thick) for a, r in reversed(outer)]
    return outer + inner + [outer[0]]


def bell_mouth(at, r):
    """🕳️ The drawn opening of the bell just before its rim: the shaded inside of the flare, seen end-on in front and plan. The 3D bell shows its hollow itself."""
    return P2("bell-mouth", "bell", BR["material"], "ru", {"profile": [(at - 0.0004, r), (at, r)]}, region="sax-brass", role="detail", tone=0.3, solid3d=False, views=("front", "plan"))


def bell_rim(at, r):
    """💿️ The drawn rim of the coarse bell round its opening, above the yoke that carries it: at 1:50 the bead does this."""
    return P2("bell-rim", "bell", BR["material"], "ru", {"profile": [(at - 0.0004, r), (at, r)]}, region="sax-brass", tone=0.78, solid3d=False, views=("front", "plan"))


def sax_50():
    """🎷️ The saxophone at 1:50 (smallest feature 7.5 mm): tube by tube, key by key."""
    P = []
    slant = math.hypot(BODY_TOP, BODY_R0 - BODY_R1)
    P.append(P2("body-tube", "sax", BR["material"], "ru", {"profile": [(0.0, BODY_R0), (BODY_TOP, BODY_R1)]}, region="sax-brass", tone=0.74, mass=math.pi * (BODY_R0 + BODY_R1) * slant * WALL * RHO_BRASS, com=(BODY_TOP / 3 * (BODY_R0 + 2 * BODY_R1) / (BODY_R0 + BODY_R1), 0.0, 0.0)))
    P.append(P2("receiver", "sax", BR["material"], "ru", {"profile": [(BODY_TOP - 0.006, 0.0150), (NECK_AT, 0.0150)]}, region="sax-brass", tone=0.78, mass=0.03, com=(BODY_TOP + 0.007, 0.0, 0.0)))
    bow = bow_path()
    m, c = loft_shell(bow, WALL, RHO_BRASS)
    P.append(P2("bow", "sax", BR["material"], "loft", {"path": bow}, region="sax-brass", tone=0.72, mass=m, com=c))
    P.append(P2("bow-ferrule", "sax", BR["material"], "ru", {"profile": [(-0.004, BODY_R0 + 0.0016), (0.006, BODY_R0 + 0.0014)]}, region="sax-brass", role="detail", tone=0.8, mass=0.02, com=(0.0, 0.0, 0.0)))
    P.append(P2("bell", "bell", BR["material"], "ru", {"profile": shell_loop(BELL, WALL), "outline": half_outline(BELL)}, region="sax-brass", tone=0.78, mass=revolve_area(BELL) * WALL * RHO_BRASS, com=(revolve_com(BELL), 0.0, 0.0)))
    P.append(P2("bell-bead", "bell", BR["material"], "ru", {"profile": torus(BELL_LEN, BELL[-1][1], 0.0018, 8)}, region="sax-brass", role="detail", tone=0.82, flags={"slender": True}))
    P.append(bell_mouth(BELL_LEN + 0.0024, 0.0545))
    P.append(P2("bell-ferrule", "bell", BR["material"], "ru", {"profile": [(-0.004, BOW_R1 + 0.0016), (0.006, BOW_R1 + 0.0016)]}, region="sax-brass", role="detail", tone=0.8, mass=0.02, com=(0.0, 0.0, 0.0)))
    va = BELL_AT[1] + 0.200 * math.sin(math.radians(BELL_TILT)) + rbell(0.2) - 0.001
    P.append(plate_w("bell-brace", "sax", rect(0.195, 0.205, va, -rb(0.2) + 0.001), -0.003, 0.003, **{**BR, "role": "detail"}, mass=0.012, com=(0.2, -0.05, 0.0)))
    neck = neck_path(0.0, MP_S + 0.004, 14)
    m, c = loft_shell(neck, WALL, RHO_BRASS)
    P.append(P2("neck-tube", "neck", BR["material"], "loft", {"path": neck}, region="sax-brass", tone=0.76, mass=m + 0.035, com=c))
    P.append(P2("neck-tenon", "neck", BR["material"], "ru", {"profile": [(-0.001, 0.0138), (0.012, 0.0138)]}, region="sax-brass", role="detail", tone=0.8, mass=0.02, com=(0.005, 0.0, 0.0)))
    P.append(P2("neck-cork", "mouthpiece", "cork", "ru", {"profile": [(-0.013, 0.0078), (0.001, 0.0078)]}, region="mouthpiece", role="detail", tone=0.55))
    P.append(P2("mouthpiece", "mouthpiece", "ebonite", "ru", {"profile": MOUTHPIECE}, region="mouthpiece", tone=0.1, mass=MP_KG - 0.018, com=(0.04, 0.0, 0.0)))
    P.append(P2("ligature", "mouthpiece", "nickel-plate", "ru", {"profile": [(0.036, 0.0148), (0.060, 0.0142)]}, region="mouthpiece", role="detail", tone=0.84, mass=0.018, com=(0.048, 0.0, 0.0)))
    pv_ = neck_point(NECK_S0 + NECK_R * math.radians(30))
    n30 = (-math.sin(math.radians(30)), math.cos(math.radians(30)))
    pivot = (pv_[0][0] - n30[0] * (neck_r(0.05) + 0.004), pv_[0][1] - n30[1] * (neck_r(0.05) + 0.004))
    outer, inner = [], []
    for k in range(9):
        t = math.radians(6 + 52 * k / 8)
        s = NECK_S0 + NECK_R * t
        (a, b), _ = neck_point(s)
        nx, ny = math.sin(t), -math.cos(t)
        outer.append((a + nx * (neck_r(s) + 0.0055) - pivot[0], b + ny * (neck_r(s) + 0.0055) - pivot[1]))
        inner.append((a + nx * (neck_r(s) + 0.0025) - pivot[0], b + ny * (neck_r(s) + 0.0025) - pivot[1]))
    P.append(plate_w("octave-lever", "octave-key", outer + inner[::-1], -0.004, 0.004, **KY, mass=0.012, com=(0.0, 0.0, 0.0)))
    P.append(plate_w("octave-post", "neck", rect(pivot[0] - 0.0025, pivot[0] + 0.0025, pivot[1] - 0.002, pivot[1] + 0.008), -0.003, 0.003, **KY))
    P.append(P2("rod-upper", "sax", KY["material"], "raw", capsule((0.335, *rod_at(0.335)), (0.457, *rod_at(0.457)), 0.0025), region="keys", role="detail", tone=0.86, flags={"slender": True}, mass=0.02, com=(0.4, *rod_at(0.4))))
    P.append(P2("rod-lower", "sax", KY["material"], "raw", capsule((0.110, *rod_at(0.110)), (0.262, *rod_at(0.262)), 0.0025), region="keys", role="detail", tone=0.86, flags={"slender": True}, mass=0.02, com=(0.2, -0.012, 0.0)))
    for i, u in enumerate((0.337, 0.455, 0.112, 0.260)):
        v, w = rod_at(u)
        k = (rb(u) - 0.001) / (rb(u) + 0.007)
        P.append(P2(f"post-{i + 1}", "sax", KY["material"], "raw", capsule((u, v * k, w * k), (u, v, w), 0.002), region="keys", role="detail", tone=0.84))
    for kid, u, rc in KEYS:
        v, w = rod_at(u)
        vc = -(rb(u) + 0.0095) - v
        P.append(P2(f"key-{kid}-tube", f"key-{kid}", KY["material"], "ru", {"profile": [(-0.012, 0.0036), (0.012, 0.0036)]}, region="keys", role="detail", tone=0.86))
        P.append(disc_v(f"key-{kid}-cup", f"key-{kid}", 0.0, -w, rc, vc - 0.0025, vc + 0.0025, **KY, mass=0.012, com=(0.0, vc, -w)))
        P.append(P2(f"key-{kid}-arm", f"key-{kid}", KY["material"], "pv", {"profile": rect(-0.0035, 0.0035, -0.001, -w - rc + 0.003), "v0": vc - 0.0015, "v1": 0.0025}, region="keys", role="detail", tone=0.84))
        P.append(disc_v(f"key-{kid}-pearl", f"key-{kid}", 0.0, -w, 0.0065, vc - 0.0055, vc - 0.0025, n=10, material="pearl", region="keys", role="detail", tone=0.95))
        P.append(disc_v(f"hole-{kid}", "sax", u, 0.0, rc - 0.002, -(rb(u) + 0.0045), -(rb(u) - 0.003), n=12, **{**BR, "role": "detail", "tone": 0.66}))
    for pid, u, rc in (("key-c", 0.468, 0.0085), ("key-g-sharp", 0.305, 0.0120), ("key-low-e-flat", 0.085, 0.0160)):
        P.append(disc_v(pid, "sax", u, 0.0, rc, -(rb(u) + 0.0060), -(rb(u) - 0.002), **KY, mass=0.012, com=(u, -rb(u), 0.0)))
    P.append(plate_w("palm-keys", "sax", [(0.402, -0.006), (0.478, -0.002), (0.478, 0.012), (0.452, 0.016), (0.428, 0.012), (0.402, 0.014)], 0.027, 0.030, **KY, mass=0.04, com=(0.44, 0.004, 0.028)))
    P.append(P2("palm-rib", "sax", KY["material"], "box", {"lo": (0.430, 0.000, 0.010), "hi": (0.450, 0.008, 0.028)}, region="keys", role="detail", tone=0.84, zrest=ZS))
    P.append(plate_w("side-keys", "sax", [(0.243, 0.000), (0.318, 0.002), (0.318, 0.012), (0.292, 0.018), (0.268, 0.012), (0.243, 0.016)], -0.036, -0.033, **KY, mass=0.04, com=(0.28, 0.008, -0.034)))
    P.append(P2("side-rib", "sax", KY["material"], "box", {"lo": (0.270, 0.003, -0.034), "hi": (0.290, 0.011, -0.016)}, region="keys", role="detail", tone=0.84, zrest=ZS))
    P.append(P2("table-keys", "sax", KY["material"], "pv", {"profile": [(0.285, 0.012), (0.330, 0.012), (0.330, 0.040), (0.318, 0.046), (0.285, 0.046)], "v0": -0.027, "v1": -0.024}, region="keys", role="detail", tone=0.86, mass=0.04, com=(0.307, -0.025, 0.028)))
    P.append(P2("table-rib", "sax", KY["material"], "box", {"lo": (0.300, -0.026, 0.008), "hi": (0.315, -0.012, 0.020)}, region="keys", role="detail", tone=0.84, zrest=ZS))
    P.append(P2("pinky-keys", "sax", KY["material"], "pv", {"profile": [(0.065, -0.050), (0.105, -0.050), (0.105, -0.016), (0.065, -0.016)], "v0": -0.040, "v1": -0.037}, region="keys", role="detail", tone=0.86, mass=0.03, com=(0.085, -0.038, -0.033)))
    P.append(P2("pinky-rib", "sax", KY["material"], "box", {"lo": (0.078, -0.039, -0.026), "hi": (0.092, -0.018, -0.016)}, region="keys", role="detail", tone=0.84, zrest=ZS))
    r_ = rb(0.205)
    P.append(plate_w("thumb-hook", "sax", [(0.195, r_ - 0.001), (0.215, r_ - 0.001), (0.215, r_ + 0.004), (0.2035, r_ + 0.004), (0.2035, r_ + 0.020), (0.1995, r_ + 0.020), (0.1995, r_ + 0.004), (0.195, r_ + 0.004)], -0.004, 0.004, **KY, mass=0.01, com=(0.205, r_ + 0.005, 0.0)))
    P.append(disc_v("thumb-rest", "sax", 0.405, 0.0, 0.009, rb(0.405) - 0.001, rb(0.405) + 0.004, n=12, material="ebonite", region="keys", role="detail", tone=0.15))
    P.append(P2("octave-touch", "sax", KY["material"], "pv", {"profile": rect(0.418, 0.456, -0.006, 0.006), "v0": rb(0.437) - 0.001, "v1": rb(0.437) + 0.0035}, region="keys", role="detail", tone=0.86))
    P.append(disc_w("strap-ring", "sax", RING_U, RING_V, 0.008, -0.0015, 0.0015, hole=0.0048, **KY))
    lc = bow_point(130)
    P.append(disc_w("hole-low-c", "sax", lc[0], lc[1], 0.019, -0.0395, -0.030, **{**BR, "role": "detail", "tone": 0.66}))
    P.append(disc_w("key-low-c", "sax", lc[0], lc[1], 0.0215, -0.0445, -0.0395, **KY, mass=0.02, com=(lc[0], lc[1], -0.042)))
    P.append(disc_w("guard-low-c", "sax", lc[0], lc[1], 0.027, -0.054, -0.0525, hole=0.020, **KY))
    for i, d in enumerate((104, 156)):
        f = bow_point(d)
        P.append(plate_w(f"guard-low-c-foot-{i + 1}", "sax", rect(f[0] - 0.002, f[0] + 0.002, f[1] - 0.002, f[1] + 0.002), -0.0525, -0.031, **KY))
    cups = ((0.120, 0.024, "b"), (0.182, 0.025, "b-flat"))
    for a, rc, name in cups:
        P.append(disc_w(f"hole-low-{name}", "bell", a, 0.0, rc - 0.003, -(rbell(a) + 0.0035), -(rbell(a) - 0.003), **{**BR, "role": "detail", "tone": 0.66}))
        P.append(disc_w(f"key-low-{name}", "bell", a, 0.0, rc, -(rbell(a) + 0.0105), -(rbell(a) + 0.0055), **KY, mass=0.022, com=(a, 0.0, -(rbell(a) + 0.008))))
        P.append(plate_w(f"arm-low-{name}", "bell", rect(a - 0.004, a + 0.004, 0.0, 0.032), -(rbell(a) + 0.0105), -(rbell(a) + 0.0075), **KY))
    P.append(P2("bell-key-rod", "bell", KY["material"], "cap_u", {"u0": 0.088, "u1": 0.214, "v": 0.030, "w": -0.0495, "r": 0.0025}, region="keys", role="detail", tone=0.86, zrest=ZS, flags={"slender": True}))
    for i, a in enumerate((0.092, 0.208)):
        P.append(plate_w(f"bell-key-post-{i + 1}", "bell", rect(a - 0.002, a + 0.002, 0.028, 0.032), -0.050, -(math.sqrt(rbell(a) ** 2 - 0.03 ** 2) - 0.001), **KY))
    P.append(plate_w("guard-bell", "bell", rounded(0.088, 0.214, -0.030, 0.030, (0.012,) * 4, 3), -0.0600, -0.0585, holes=[circle(0.120, 0.0, 0.017, 12), circle(0.182, 0.0, 0.018, 12)], **KY, mass=0.03, com=(0.15, 0.0, -0.059)))
    for i, (a, v) in enumerate(((0.093, -0.024), (0.209, -0.024), (0.151, 0.026))):
        P.append(plate_w(f"guard-bell-foot-{i + 1}", "bell", rect(a - 0.002, a + 0.002, v - 0.002, v + 0.002), -0.0585, -math.sqrt(max(rbell(a) ** 2 - v * v, 0.0)) + 0.001, **KY))
    P.append(P2("wear-thumb", "sax", WORN["material"], "ru", {"profile": sleeve(0.170, 0.245, rb)}, **{k: v for k, v in WORN.items() if k != "material"}))
    P.append(P2("wear-bell", "bell", WORN["material"], "ru", {"profile": sleeve(0.255, 0.312, rbell)}, **{k: v for k, v in WORN.items() if k != "material"}))
    P.append(P2("wear-bow", "sax", WORN["material"], "loft", {"path": bow_path(58, 122, 6, grow=0.0005)}, **{k: v for k, v in WORN.items() if k != "material"}))
    return P


def sax_100():
    """🎼️ The saxophone at 1:100 (smallest feature 15 mm): tubes, bell and neck, the stacks as two rows of cups, the bell keys under one guard."""
    P = []
    P.append(P2("body-tube", "sax", BR["material"], "ru", {"profile": [(0.0, BODY_R0), (BODY_TOP + 0.02, BODY_R1 + 0.0015)]}, region="sax-brass", tone=0.74))
    P.append(P2("bow", "sax", BR["material"], "loft", {"path": bow_joined(bow_path(0, 180, 8))}, region="sax-brass", tone=0.72))
    bell = [(0.0, 0.0340), (0.120, 0.0388), (0.235, 0.0463), (0.295, 0.0550), (0.325, 0.0630)]
    P.append(P2("bell", "bell", BR["material"], "ru", {"profile": shell_loop(bell, 0.001), "outline": half_outline(bell)}, region=["sax-brass", "worn-brass"], tone=0.78))
    P += [bell_rim(BELL_LEN + 0.0004, 0.0630), bell_mouth(BELL_LEN + 0.0010, 0.0480)]
    P.append(P2("neck-tube", "neck", BR["material"], "loft", {"path": neck_path(0.0, MP_S + 0.004, 8, r=None)}, region="sax-brass", tone=0.76))
    P.append(P2("mouthpiece", "mouthpiece", "ebonite", "ru", {"profile": [(-0.012, 0.0080), (0.0, 0.0135), (0.055, 0.0140), (0.094, 0.0045)]}, region="mouthpiece", tone=0.1))
    for pid, u0, u1 in (("keys-upper", 0.340, 0.478), ("keys-lower", 0.070, 0.255)):
        P.append(P2(pid, "sax", KY["material"], "pv", {"profile": rounded(u0, u1, -0.017, 0.017, (0.012,) * 4, 3), "v0": -(rb(u0) + 0.013), "v1": -(rb(u1) - 0.004)}, region="keys", role="detail", tone=0.86))
    P.append(plate_w("side-keys", "sax", rect(0.245, 0.318, -0.004, 0.018), -0.038, -0.016, **KY))
    P.append(plate_w("palm-keys", "sax", rect(0.402, 0.478, -0.006, 0.016), 0.010, 0.032, **KY))
    P.append(plate_w("thumb-hook", "sax", rect(0.195, 0.215, rb(0.205) - 0.002, rb(0.205) + 0.020), -0.0075, 0.0075, **KY))
    P.append(plate_w("bell-keys", "bell", rounded(0.090, 0.212, -0.030, 0.030, (0.014,) * 4, 3), -0.060, -0.034, **KY))
    lc = bow_point(130)
    P.append(disc_w("key-low-c", "sax", lc[0], lc[1], 0.026, -0.054, -0.028, n=12, **KY))
    return P


def sax_200():
    """🎵️ The saxophone at 1:200 (smallest feature 30 mm): body, bow, bell, neck with mouthpiece, one key band and the bell keys as one block."""
    P = []
    P.append(P2("body-tube", "sax", BR["material"], "ru", {"profile": [(0.0, 0.031), (0.25, 0.023), (NECK_AT, 0.015)]}, region=["sax-brass", "worn-brass"], tone=0.74))
    P.append(P2("bow", "sax", BR["material"], "loft", {"path": bow_joined([(*bow_point(d), 0.0, 0.0325) for d in (0, 30, 60, 90, 120, 150, 180)])}, region="sax-brass", tone=0.72))
    bell = [(0.0, 0.0340), (0.180, 0.0420), (0.280, 0.0520), (0.325, 0.0640)]
    P.append(P2("bell", "bell", BR["material"], "ru", {"profile": shell_loop(bell, 0.002), "outline": half_outline(bell)}, region="sax-brass", tone=0.78))
    P += [bell_rim(BELL_LEN + 0.0004, 0.0640), bell_mouth(BELL_LEN + 0.0010, 0.0440)]
    path = neck_path(0.0, NECK_LEN - 0.004, 6, r=0.0125)
    tip, deg = neck_point(NECK_LEN)[0], math.radians(NECK_BEND)
    path += [(tip[0] + d * math.cos(deg), tip[1] + d * math.sin(deg), 0.0, r) for d, r in ((0.030, 0.0140), (0.070, 0.0075))]
    P.append(P2("neck-tube", "neck", BR["material"], "loft", {"path": path}, region=["sax-brass", "mouthpiece"], tone=0.6))
    P.append(P2("keywork", "sax", KY["material"], "pv", {"profile": rounded(0.070, 0.478, -0.018, 0.018, (0.015,) * 4, 2), "v0": -0.046, "v1": -0.010}, region="keys", role="detail", tone=0.86))
    P.append(plate_w("bell-keys", "bell", rounded(0.085, 0.215, -0.032, 0.032, (0.015,) * 4, 2), -0.066, -0.034, **KY))
    return P


def sax_500():
    """🎶️ The saxophone at 1:500 (smallest feature 75 mm): one J of body, bow and bell, and the neck with the mouthpiece as one widened stroke."""
    P = []
    b0 = BELL_AT
    bd = (math.cos(math.radians(BELL_TILT)), math.sin(math.radians(BELL_TILT)))
    path = [(NECK_AT, 0.0, 0.0, 0.0190), (0.26, 0.0, 0.0, 0.0240), (0.0, 0.0, 0.0, 0.0315)] + [(*bow_point(d), 0.0, 0.0330) for d in (30, 60, 90, 120, 150)]
    path += [(b0[0] + a * bd[0], b0[1] + a * bd[1], 0.0, r) for a, r in ((0.0, 0.0345), (0.18, 0.0430), (0.27, 0.0530), (0.325, 0.0640))]
    P.append(P2("body-tube", "sax", BR["material"], "loft", {"path": path}, region=["sax-brass", "worn-brass", "keys"], tone=0.74))
    path = neck_path(0.0, NECK_LEN, 6, r=0.0150)
    tip, deg = neck_point(NECK_LEN)[0], math.radians(NECK_BEND)
    path.append((tip[0] + 0.070 * math.cos(deg), tip[1] + 0.070 * math.sin(deg), 0.0, 0.0125))
    P.append(P2("neck-tube", "neck", BR["material"], "loft", {"path": path}, region=["sax-brass", "mouthpiece"], tone=0.6))
    return P


# ---------------------------------------------------------------- the neck strap
ST = {"material": "nylon-strap", "region": "strap", "tone": 0.2}


def pad_band(r_in, r_out, n=10):
    """🎗️ Plan outline of the neck pad: half a ring about the far end of the strap."""
    c = STRAP_LEN - STRAP_HALF + 0.002
    return arc(c, 0.0, r_out, -90, 90, n) + arc(c, 0.0, r_in, 90, -90, n)


def strap_50():
    """🪢️ The neck strap at 1:50: snap hook, slider, two cords and the padded neck band."""
    c = STRAP_LEN - STRAP_HALF + 0.002
    P = [P2("strap-hook", "strap", "nickel-plate", "raw", capsule((-0.003, 0.0, 0.0), (0.040, 0.0, 0.0), 0.003), region="strap", role="detail", tone=0.8, mass=0.012, com=(0.02, 0.0, 0.0)),
         P2("strap-slider", "strap", "ebonite", "pv", {"profile": rect(0.036, 0.062, -0.013, 0.013), "v0": -0.003, "v1": 0.003}, region="strap", role="detail", tone=0.15, mass=0.006, com=(0.05, 0.0, 0.0))]
    for side, sg in (("left", 1), ("right", -1)):
        P.append(P2(f"strap-cord-{side}", "strap", ST["material"], "raw", capsule((0.050, 0.0, sg * 0.008), (c, 0.0, sg * (STRAP_HALF - 0.003)), 0.003), region="strap", tone=0.2, flags={"slender": True}, mass=0.008, com=(0.22, 0.0, sg * 0.035)))
    P.append(P2("strap-pad", "strap", "neoprene-pad", "pv", {"profile": pad_band(STRAP_HALF - 0.006, STRAP_HALF), "v0": -PAD_HALF, "v1": PAD_HALF}, region="strap", tone=0.25, mass=STRAP_KG - 0.034, com=(STRAP_LEN - 0.02, 0.0, 0.0)))
    return P


def strap_100():
    """🧶️ The neck strap at 1:100: hook, two cords and the pad."""
    c = STRAP_LEN - STRAP_HALF + 0.002
    P = [P2("strap-hook", "strap", "nickel-plate", "raw", capsule((-0.003, 0.0, 0.0), (0.055, 0.0, 0.0), 0.0045), region="strap", role="detail", tone=0.8)]
    for side, sg in (("left", 1), ("right", -1)):
        P.append(P2(f"strap-cord-{side}", "strap", ST["material"], "raw", capsule((0.050, 0.0, sg * 0.006), (c, 0.0, sg * (STRAP_HALF - 0.004)), 0.004), region="strap", tone=0.2, flags={"slender": True}))
    P.append(P2("strap-pad", "strap", "neoprene-pad", "pv", {"profile": pad_band(STRAP_HALF - 0.008, STRAP_HALF, 8), "v0": -PAD_HALF, "v1": PAD_HALF}, region="strap", tone=0.25))
    return P


def strap_200():
    """🧷️ The neck strap at 1:200: one loop of two cords closed by the pad."""
    c = STRAP_LEN - STRAP_HALF + 0.002
    P = []
    for side, sg in (("left", 1), ("right", -1)):
        P.append(P2(f"strap-cord-{side}", "strap", ST["material"], "raw", capsule((0.0, 0.0, sg * 0.003), (c, 0.0, sg * (STRAP_HALF - 0.006)), 0.006), region="strap", tone=0.2, flags={"slender": True}))
    P.append(P2("strap-pad", "strap", "neoprene-pad", "pv", {"profile": pad_band(STRAP_HALF - 0.012, STRAP_HALF, 6), "v0": -PAD_HALF, "v1": PAD_HALF}, region="strap", tone=0.25))
    return P


def strap_500():
    """➰️ The neck strap at 1:500: one widened band from the ring to the nape."""
    return [P2("strap-cord-left", "strap", ST["material"], "raw", capsule((0.0, 0.0, 0.0), (STRAP_LEN, 0.0, 0.0), 0.011), region="strap", tone=0.2, flags={"slender": True})]


# ---------------------------------------------------------------- the stand
SS = {"material": "steel-black", "region": "stand-steel", "tone": 0.16}
SP = {"material": "foam-rubber", "region": "stand-pads", "role": "detail", "tone": 0.3}
TUBE_T = 0.0012


def tube_kg(length, r):
    """🔩️ Mass of a steel tube of 1.2 mm wall."""
    return TAU * r * TUBE_T * length * RHO_STEEL


def stand_legs(r, feet=True, foot_r=FOOT_R):
    """🦵️ The three legs from the hub to their rubber feet."""
    P = []
    for name, (x, z) in zip(("back-left", "back-right", "front"), FEET):
        hub, foot = (0.0, HUB_Y, 0.0), (x, foot_r, z)
        length = math.dist(hub, foot)
        P.append(P2(f"leg-{name}", "stand", SS["material"], "raw", capsule(hub, foot, r), region="stand-steel", tone=0.16, flags={"slender": True} if length / (2 * r) >= 20 else None, mass=tube_kg(length, r), com=tuple((a + b) / 2 for a, b in zip(hub, foot))))
        if feet:
            P.append(P2(f"foot-{name}", "stand", SP["material"], "raw", blob(foot, (foot_r, foot_r, foot_r)), region="stand-pads", role="detail", tone=0.3, mass=0.012, com=foot))
    return P


def stand_50():
    """🧍️ The stand at 1:50: hub, column, three legs with feet, the bow cradle on its arm and the padded bell yoke."""
    P = [P2("hub", "stand", SS["material"], "cap_v", {"u": 0.0, "w": 0.0, "v0": 0.084, "v1": 0.122, "r": 0.016}, region="stand-steel", tone=0.14, mass=0.14, com=(0.0, 0.103, 0.0)),
         P2("column", "stand", SS["material"], "cap_v", {"u": 0.0, "w": 0.0, "v0": 0.110, "v1": YOKE_Y + 0.004, "r": 0.0095}, region="stand-steel", tone=0.18, mass=tube_kg(YOKE_Y - 0.11, 0.0095), com=(0.0, (YOKE_Y + 0.11) / 2, 0.0))]
    P += stand_legs(0.008)
    arm_y = CRADLE_TOP - 0.027
    P.append(P2("cradle-arm", "stand", SS["material"], "cap_u", {"u0": CRADLE_X - 0.030, "u1": 0.004, "v": arm_y, "w": 0.0, "r": 0.007}, region="stand-steel", tone=0.18, zrest=ZS, mass=tube_kg(-CRADLE_X + 0.03, 0.007), com=(CRADLE_X / 2, arm_y, 0.0)))
    P.append(P2("cradle-pad", "stand", SP["material"], "box", {"lo": (CRADLE_X - 0.028, CRADLE_TOP - 0.022, -0.024), "hi": (CRADLE_X + 0.028, CRADLE_TOP, 0.024)}, region="stand-pads", role="detail", tone=0.3, zrest=ZS, mass=0.02, com=(CRADLE_X, CRADLE_TOP - 0.011, 0.0)))
    P.append(P2("yoke-bar", "stand", SS["material"], "raw", capsule((0.0, YOKE_Y, -YOKE_HALF), (0.0, YOKE_Y, YOKE_HALF), YOKE_BAR_R), region="stand-steel", tone=0.18, mass=tube_kg(2 * YOKE_HALF, 0.007), com=(0.0, YOKE_Y, 0.0)))
    P.append(P2("yoke-pad", "stand", SP["material"], "box", {"lo": (YOKE_X - 0.0005, YOKE_Y - 0.011, -0.030), "hi": (YOKE_X + YOKE_PAD + 0.002, YOKE_Y + 0.011, 0.030)}, region="stand-pads", role="detail", tone=0.3, zrest=ZS, mass=0.01, com=(YOKE_X + 0.007, YOKE_Y, 0.0)))
    for side, sg in (("left", 1), ("right", -1)):
        P.append(P2(f"yoke-prong-{side}", "stand", SS["material"], "cap_u", {"u0": YOKE_X - 0.095, "u1": 0.006, "v": YOKE_Y, "w": sg * YOKE_HALF, "r": 0.006}, region="stand-steel", tone=0.18, zrest=ZS, mass=tube_kg(0.1 - YOKE_X, 0.006), com=((YOKE_X - 0.095) / 2, YOKE_Y, sg * YOKE_HALF)))
        P.append(P2(f"yoke-sleeve-{side}", "stand", SP["material"], "cap_u", {"u0": YOKE_X - 0.099, "u1": YOKE_X - 0.030, "v": YOKE_Y, "w": sg * YOKE_HALF, "r": 0.009}, region="stand-pads", role="detail", tone=0.3, zrest=ZS, mass=0.006, com=(YOKE_X - 0.065, YOKE_Y, sg * YOKE_HALF)))
    return P


def stand_100():
    """🪜️ The stand at 1:100: column with hub, legs with feet, cradle and yoke."""
    P = [P2("column", "stand", SS["material"], "cap_v", {"u": 0.0, "w": 0.0, "v0": 0.090, "v1": YOKE_Y + 0.004, "r": 0.011}, region="stand-steel", tone=0.18)]
    P += stand_legs(0.009, foot_r=0.014)
    P.append(P2("cradle-arm", "stand", SS["material"], "box", {"lo": (CRADLE_X - 0.030, CRADLE_TOP - 0.034, -0.024), "hi": (0.006, CRADLE_TOP - 0.018, 0.024)}, region="stand-steel", tone=0.18, zrest=ZS))
    P.append(P2("cradle-pad", "stand", SP["material"], "box", {"lo": (CRADLE_X - 0.030, CRADLE_TOP - 0.018, -0.024), "hi": (CRADLE_X + 0.030, CRADLE_TOP, 0.024)}, region="stand-pads", role="detail", tone=0.3, zrest=ZS))
    P.append(P2("yoke-bar", "stand", SS["material"], "box", {"lo": (YOKE_X, YOKE_Y - 0.008, -YOKE_HALF - 0.008), "hi": (0.008, YOKE_Y + 0.008, YOKE_HALF + 0.008)}, region=["stand-steel", "stand-pads"], tone=0.18, zrest=ZS))
    for side, sg in (("left", 1), ("right", -1)):
        P.append(P2(f"yoke-prong-{side}", "stand", SP["material"], "cap_u", {"u0": YOKE_X - 0.099, "u1": YOKE_X + 0.004, "v": YOKE_Y, "w": sg * YOKE_HALF, "r": 0.008}, region="stand-pads", tone=0.3, zrest=ZS))
    return P


def stand_200():
    """🏗️ The stand at 1:200: column, three legs, the cradle as one block and the yoke as one fork."""
    P = [P2("column", "stand", SS["material"], "cap_v", {"u": 0.0, "w": 0.0, "v0": 0.090, "v1": YOKE_Y + 0.004, "r": 0.012}, region="stand-steel", tone=0.18)]
    P += stand_legs(0.012, feet=False, foot_r=0.012)
    P.append(P2("cradle-arm", "stand", SS["material"], "box", {"lo": (CRADLE_X - 0.030, CRADLE_TOP - 0.030, -0.024), "hi": (0.006, CRADLE_TOP, 0.024)}, region=["stand-steel", "stand-pads"], tone=0.2, zrest=ZS))
    fork = [(YOKE_X - 0.099, -YOKE_HALF - 0.010), (0.010, -YOKE_HALF - 0.010), (0.010, YOKE_HALF + 0.010), (YOKE_X - 0.099, YOKE_HALF + 0.010), (YOKE_X - 0.099, YOKE_HALF - 0.008), (YOKE_X, YOKE_HALF - 0.008), (YOKE_X, -YOKE_HALF + 0.008), (YOKE_X - 0.099, -YOKE_HALF + 0.008)]
    P.append(P2("yoke-bar", "stand", SS["material"], "pv", {"profile": fork, "v0": YOKE_Y - 0.010, "v1": YOKE_Y + 0.010}, region=["stand-steel", "stand-pads"], tone=0.2))
    return P


def stand_500():
    """📍️ The stand at 1:500: a widened column on three widened legs with one arm under the bow and one fork at the bell."""
    P = [P2("column", "stand", SS["material"], "cap_v", {"u": 0.0, "w": 0.0, "v0": 0.090, "v1": YOKE_Y + 0.004, "r": 0.014}, region="stand-steel", tone=0.18)]
    P += stand_legs(0.014, feet=False, foot_r=0.014)
    P.append(P2("cradle-arm", "stand", SS["material"], "box", {"lo": (CRADLE_X - 0.030, CRADLE_TOP - 0.036, -0.026), "hi": (0.006, CRADLE_TOP, 0.026)}, region=["stand-steel", "stand-pads"], tone=0.2, zrest=ZS))
    fork = [(YOKE_X - 0.099, -YOKE_HALF - 0.014), (0.012, -YOKE_HALF - 0.014), (0.012, YOKE_HALF + 0.014), (YOKE_X - 0.099, YOKE_HALF + 0.014), (YOKE_X - 0.099, YOKE_HALF - 0.012), (YOKE_X - 0.004, YOKE_HALF - 0.012), (YOKE_X - 0.004, -YOKE_HALF + 0.012), (YOKE_X - 0.099, -YOKE_HALF + 0.012)]
    P.append(P2("yoke-bar", "stand", SS["material"], "pv", {"profile": fork, "v0": YOKE_Y - 0.014, "v1": YOKE_Y + 0.014}, region=["stand-steel", "stand-pads"], tone=0.2))
    return P

# ---------------------------------------------------------------- the case, one hand-drawn list per scale
SH = {"material": "case-ply-tolex", "region": "case-shell", "tone": 0.12}
FO = {"material": "foam-plush", "region": "case-lining", "tone": 0.34}
HW = {"material": "nickel-steel", "region": "case-hardware", "role": "detail", "tone": 0.7}
MID_Z = (CZ0 + CZ1) / 2
OUT_AREA = abs(area2(outline(0, cframe)))
OUT_LEN = sum(math.dist(p, q) for p, q in zip(outline(0, cframe), outline(0, cframe)[1:] + outline(0, cframe)[:1]))
LID_H = H_TOP - H_BASE


def cpv(pid, bone, frame, inset, y0, y1, hole=None, base=0.0, **kw):
    """🍱️ A plate or ring of the contoured outline between two heights."""
    geo = {"profile": outline(inset, frame), "v0": y0 - base, "v1": y1 - base}
    if hole is not None:
        geo["holes"] = [outline(hole, frame)]
    return P2(pid, bone, kw.pop("material"), "pv", geo, **kw)


def ring(pid, bone, frame, inset, y0, y1, hole, base=0.0, **kw):
    """⭕️ A wall ring: the hollow solid, and its drawing as the filled outline that every view sees from outside."""
    mass, com = kw.pop("mass", 0.0), kw.pop("com", None)
    return [cpv(pid, bone, frame, inset, y0, y1, hole=hole, base=base, draw=False, mass=mass, com=com, **kw), cpv(pid, bone, frame, inset, y0, y1, base=base, solid3d=False, **kw)]


def lid_lining():
    """🪟️ The drawn face of the plush lining across the opening of the lid: seen when the lid stands open, behind the shell when it is shut. The 3D lid shows its hollow itself."""
    return cpv("lid-lining", "lid", lframe, SHELL + 0.0005, -0.0010, 0.0, solid3d=False, **FO)


def handle(grip_r, post, reach):
    """🧲️ The handle: grip on the bone axis and its two posts."""
    xm, gy = CASE_MID_X, GRIP[1]
    P = [P2("handle-grip", "case", "handle-pvc", "cap_u", {"u0": CASE_LEN / 2 - 0.062, "u1": CASE_LEN / 2 + 0.062, "v": 0.0, "w": 0.0, "r": grip_r}, region="case-hardware", role="detail", tone=0.2, zrest=GRIP[2], mass=0.06, com=(CASE_LEN / 2, 0.0, 0.0))]
    for i, sg in enumerate((-1, 1)):
        P.append(cbox(f"handle-post-{i + 1}", (xm + sg * 0.062 - post, gy - post, CZ0 - reach), (xm + sg * 0.062 + post, gy + post, CZ0), **{**HW, "mass": 0.02, "com": cframe(xm + sg * 0.062, gy, CZ0 - 0.015)}))
    return P


def case_50():
    """🧳️ The case at 1:50: bottom, wall, lid wall and lid top of 6 mm tolex-covered plywood on the contoured outline, the plush pads and bed blocks, latches, hinges, handle and the marks of use."""
    gy, mid = GRIP[1], cframe(CASE_MID_X, 0, MID_Z)
    P = [cpv("base-bottom", "case", cframe, 0.0, 0.0, SHELL, base=gy, **SH, mass=OUT_AREA * SHELL * RHO_CASE, com=(mid[0], SHELL / 2 - gy, mid[2])),
         *ring("base-wall", "case", cframe, 0.0, SHELL, H_BASE, hole=SHELL, base=gy, **SH, mass=OUT_LEN * SHELL * (H_BASE - SHELL) * RHO_CASE, com=(mid[0], H_BASE / 2 - gy, mid[2])),
         cpv("bed-pad", "case", cframe, SHELL + 0.0005, SHELL, SHELL + 0.012, base=gy, **FO, mass=OUT_AREA * 0.012 * RHO_FOAM, com=(mid[0], SHELL + 0.006 - gy, mid[2]))]
    lo, hi = (BED[0] - 0.045, SHELL + 0.012, BED[2] - 0.036), (BED[0] + 0.088, BED_Y - 0.033, BED[2] + 0.140)
    m, c = box_mass(lo, hi, RHO_FOAM)
    P.append(cbox("bed-block", lo, hi, **FO, mass=m, com=cframe(*c)))
    lo, hi = (BED[0] - 0.522, SHELL + 0.012, BED[2] - 0.030), (BED[0] - 0.484, BED_Y - 0.014, BED[2] + 0.030)
    m, c = box_mass(lo, hi, RHO_FOAM)
    P.append(cbox("bed-saddle", lo, hi, **FO, mass=m, com=cframe(*c)))
    for i, sg in enumerate((-1, 1)):
        x = CASE_MID_X + sg * 0.19
        P.append(cbox(f"latch-{i + 1}", (x - 0.018, H_BASE - 0.022, CZ0 - 0.005), (x + 0.018, H_BASE + 0.016, CZ0), **{**HW, "mass": 0.035, "com": cframe(x, H_BASE, CZ0)}))
        P.append(cbox(f"hinge-{i + 1}", (x - 0.025, H_BASE - 0.012, CZ1), (x + 0.025, H_BASE + 0.012, CZ1 + 0.003), **{**HW, "mass": 0.02, "com": cframe(x, H_BASE, CZ1)}))
    P += handle(0.009, 0.006, 0.034)
    P.append(cbox("scuff-edge", (CX1 - 0.230, 0.0, CZ0 - 0.0004), (CX1 - 0.090, 0.024, CZ0), material="tolex-worn", role="texture", tone=0.4, flags={"texture": True}))
    lm = lframe(CASE_MID_X, 0, MID_Z)
    P += [lid_lining(), *ring("lid-wall", "lid", lframe, 0.0, 0.0, LID_H - SHELL, hole=SHELL, **SH, mass=OUT_LEN * SHELL * (LID_H - SHELL) * RHO_CASE, com=(lm[0], LID_H / 2, lm[2])),
          cpv("lid-top", "lid", lframe, 0.0, LID_H - SHELL, LID_H, **SH, mass=OUT_AREA * SHELL * RHO_CASE, com=(lm[0], LID_H - SHELL / 2, lm[2])),
          cpv("lid-pad", "lid", lframe, SHELL + 0.0005, LID_H - SHELL - 0.010, LID_H - SHELL, **FO, mass=OUT_AREA * 0.010 * RHO_FOAM, com=(lm[0], LID_H - SHELL - 0.005, lm[2])),
          lbox("sticker-ghost", (CASE_MID_X - 0.070, H_TOP, MID_Z - 0.045), (CASE_MID_X + 0.040, H_TOP + 0.0004, MID_Z + 0.030), material="tolex-worn", role="texture", tone=0.4, flags={"texture": True})]
    return P


def case_100():
    """💼️ The case at 1:100: wall ring over a floor that takes the pad in, the bow block, lid ring and lid top with its pad, one latch pair, the handle as one block."""
    gy = GRIP[1]
    P = [*ring("base-wall", "case", cframe, 0.0, 0.0, H_BASE, hole=SHELL, base=gy, **SH),
         cpv("base-bottom", "case", cframe, SHELL, 0.0, 0.018, base=gy, material=SH["material"], region=["case-shell", "case-lining"], tone=0.2),
         cbox("bed-block", (BED[0] - 0.045, 0.018, BED[2] - 0.036), (BED[0] + 0.088, BED_Y - 0.033, BED[2] + 0.140), **FO)]
    for i, sg in enumerate((-1, 1)):
        x = CASE_MID_X + sg * 0.19
        P.append(cbox(f"latch-{i + 1}", (x - 0.020, H_BASE - 0.022, CZ0 - 0.006), (x + 0.020, H_BASE + 0.016, CZ0), **HW))
    P.append(cbox("handle-grip", (CASE_MID_X - 0.070, gy - 0.011, CZ0 - 0.038), (CASE_MID_X + 0.070, gy + 0.011, CZ0), material="handle-pvc", region="case-hardware", role="detail", tone=0.2))
    P += [lid_lining(), *ring("lid-wall", "lid", lframe, 0.0, 0.0, LID_H - 0.016, hole=SHELL, **SH),
          cpv("lid-top", "lid", lframe, 0.0, LID_H - 0.016, LID_H, material=SH["material"], region=["case-shell", "case-lining"], tone=0.12)]
    return P


def case_200():
    """🧰️ The case at 1:200: wall ring, a 30 mm floor, lid ring and lid slab, the handle as one block."""
    gy = GRIP[1]
    return [*ring("base-wall", "case", cframe, 0.0, 0.0, H_BASE, hole=SHELL, base=gy, **SH),
            cpv("base-bottom", "case", cframe, SHELL, 0.0, 0.030, base=gy, material=SH["material"], region=["case-shell", "case-lining"], tone=0.2),
            cbox("handle-grip", (CASE_MID_X - 0.070, gy - 0.015, CZ0 - 0.040), (CASE_MID_X + 0.070, gy + 0.015, CZ0), material="handle-pvc", region="case-hardware", role="detail", tone=0.2),
            lid_lining(), *ring("lid-wall", "lid", lframe, 0.0, 0.0, LID_H - 0.030, hole=SHELL, **SH),
            cpv("lid-top", "lid", lframe, 0.0, LID_H - 0.030, LID_H, material=SH["material"], region=["case-shell", "case-lining"], tone=0.12)]


def case_500():
    """📦️ The case at 1:500: one filled base, one filled lid and the handle as a block."""
    gy = GRIP[1]
    return [cpv("base-wall", "case", cframe, 0.0, 0.0, H_BASE, base=gy, material=SH["material"], region=["case-shell", "case-lining"], tone=0.12),
            cbox("handle-grip", (CASE_MID_X - 0.075, gy - 0.020, CZ0 - 0.040), (CASE_MID_X + 0.075, gy + 0.020, CZ0 + 0.035), material="handle-pvc", region="case-hardware", tone=0.2),
            cpv("lid-top", "lid", lframe, 0.0, 0.0, LID_H, material=SH["material"], region="case-shell", tone=0.14)]


PARTS = {50: lambda: case_50() + stand_50() + sax_50() + strap_50(), 100: lambda: case_100() + stand_100() + sax_100() + strap_100(), 200: lambda: case_200() + stand_200() + sax_200() + strap_200(), 500: lambda: case_500() + stand_500() + sax_500() + strap_500()}


def parts(s):
    """🗂️ Every part of scale 1:s."""
    return PARTS[s]()


# ---------------------------------------------------------------- rig
FIXED = {"type": "fixed"}
FREE = {"type": "revolute", "minDeg": -180, "maxDeg": 180, "twistMinDeg": -180, "twistMaxDeg": 180}
RIG_BONES = [
    bone("floor", None, "Floor of the dealer's shop", "Boden des Händlerladens", 0, 0, 0, 0, 0, FIXED),
    bone("stand", "floor", "Folding saxophone stand from the foot of its column upwards; stays behind when the instrument is taken", "Klappbarer Saxophonständer vom Fuß seiner Säule aufwärts; bleibt stehen, wenn das Instrument genommen wird", 0, 0, ZS, 0, YOKE_Y, FIXED),
    bone("case-lift", "floor", "Lift of the case from the floor to the carrying hand", "Anheben des Koffers vom Boden an die tragende Hand", GRIP[0], GRIP[1], GRIP[2], 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.0}),
    bone("case", "case-lift", "Case base along its length on the axis of the handle grip; rolls under the hand when carried", "Kofferunterteil in Längsrichtung auf der Achse des Tragegriffs; rollt beim Tragen unter der Hand", 0, 0, 0, 0, CASE_LEN, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -120, "twistMaxDeg": 120}),
    bone("lid", "case", "Lid on the hinge axis along the far edge; opens 100 degrees", "Deckel auf der Scharnierachse an der hinteren Kante; öffnet 100 Grad", 0, HINGE[1] - GRIP[1], HINGE[2] - GRIP[2], 0, CASE_LEN, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -LID_OPEN, "twistMaxDeg": 0}),
    bone("sax-shift", "stand", "Way of the saxophone from the stand to the bed of the case or to the player, ahead and sideways", "Weg des Saxophons vom Ständer ins Kofferbett oder zum Spieler, nach vorn und zur Seite", SAX_X, SAX_Y, 0, 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -1.5, "maxM": 1.5, "swayMinM": -1.0, "swayMaxM": 1.0}),
    bone("sax-lift", "sax-shift", "Lift of the saxophone out of the stand, into the case or up to the player", "Heben des Saxophons aus dem Ständer, in den Koffer oder hinauf zum Spieler", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": -0.5, "maxM": 1.5}),
    bone("sax", "sax-lift", "Body tube from the bow upwards to the neck socket, leaning 12 degrees into the yoke of the stand", "Korpusrohr vom Knie aufwärts zur Halsaufnahme, 12 Grad in die Gabel des Ständers gelehnt", 0, 0, 0, LEAN_STAND, NECK_AT, {**FREE, "twistMaxDeg": 200}),
    bone("bell", "sax", "Bell from the bow to its rim, tilted 8 degrees away from the body tube", "Schallbecher vom Knie zum Rand, 8 Grad vom Korpusrohr weggeneigt", BELL_AT[0], BELL_AT[1], 0, BELL_TILT, BELL_LEN, FIXED),
    bone("neck-shift", "sax", "Way of the neck along the body from its socket to its place in the case", "Weg des S-Bogens längs des Korpus von seiner Aufnahme an seinen Platz im Koffer", NECK_AT, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -0.3, "maxM": 0.05}),
    bone("neck-lift", "neck-shift", "Way of the neck across the body to its place above the bell", "Weg des S-Bogens quer zum Korpus an seinen Platz über dem Schallbecher", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 0.05}),
    bone("neck", "neck-lift", "Neck from its tenon; swivels in the socket and is pulled out for the case", "S-Bogen ab seinem Zapfen; dreht in der Aufnahme und wird für den Koffer abgezogen", 0, 0, 0, 0, NECK_S0, FREE),
    bone("mouthpiece", "neck", "Mouthpiece from the end of its shank to the tip, pushed 24 mm on to the neck cork; slides for tuning", "Mundstück vom Schaftende zur Spitze, 24 mm auf den Bogenkork geschoben; verschiebbar zum Stimmen", MP_AT[0], MP_AT[1], 0, NECK_BEND, MP_LEN, {"type": "prismatic", "axisDeg": 0, "minM": -0.008, "maxM": 0.008}),
    bone("octave-key", "neck", "Octave key on its pivot on the neck", "Oktavklappe auf ihrem Lager am S-Bogen", 0, 0, 0, 0, 0, {"type": "revolute", "minDeg": -5, "maxDeg": 0}),
    bone("strap-shift", "sax", "Way of the unhooked strap along and across the body to where it lies in the case", "Weg des ausgehängten Gurts längs und quer zum Korpus dorthin, wo er im Koffer liegt", RING_U, RING_V, 0, 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -0.3, "maxM": 0.05, "swayMinM": -0.06, "swayMaxM": 0.06}),
    bone("strap-lift", "strap-shift", "Way of the unhooked strap off the back of the body", "Weg des ausgehängten Gurts vom Rücken des Korpus", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": -0.06, "maxM": 0.02}),
    bone("strap", "strap-lift", "Neck strap from its snap hook in the strap ring to the nape; hangs down the back of the body on the stand", "Tragegurt vom Karabiner im Gurtring zum Nacken; hängt auf dem Ständer am Rücken des Korpus herab", 0, 0, 0, STRAP_REST, STRAP_LEN, FREE),
]
KEY_AT = {}
for kid, u, rc in KEYS:
    v, w = rod_at(u)
    KEY_AT[kid] = (u, v, w, -(rb(u) + 0.0095) - v, rc)
    RIG_BONES.append(bone(f"key-{kid}", "sax", f"{KEY_NAMES[kid][0]} on its hinge rod, standing open; pressed {KEY_DEG:.0f} degrees shut", f"{KEY_NAMES[kid][1]} auf ihrer Achse, offen stehend; {KEY_DEG:.0f} Grad zugedrückt", u, v, w, 0, 0.012, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": 0, "twistMaxDeg": KEY_DEG}))
_pivot_s = NECK_S0 + NECK_R * math.radians(30)
_pv = neck_point(_pivot_s)[0]
OCT_AT = (_pv[0] + 0.5 * (neck_r(0.05) + 0.004), _pv[1] - math.cos(math.radians(30)) * (neck_r(0.05) + 0.004))
for b in RIG_BONES:
    if b["id"] == "octave-key":
        b["x"], b["y"] = r6(OCT_AT[0]), r6(OCT_AT[1])


def frames(pose):
    """🧱️ World frames (origin, rotation columns u, v, w) of every bone for a pose given as {bone: offset}."""
    out = {}
    for b in RIG_BONES:
        off = pose.get(b["id"], {})
        if b["parent"] is None:
            out[b["id"]] = ([0.0, 0.0, 0.0], rot(0, 0, 0))
            continue
        po, pr = out[b["parent"]]
        local = [b["x"] + off.get("dx", 0.0), b["y"] + off.get("dy", 0.0), b.get("z", 0.0) + off.get("dz", 0.0)]
        o = [po[i] + sum(pr[i][k] * local[k] for k in range(3)) for i in range(3)]
        r = mul(mul(pr, rot(b["angleDeg"], b.get("abductionDeg", 0), b.get("twistDeg", 0))), rot(off.get("angleDeg", 0), off.get("abductionDeg", 0), off.get("twistDeg", 0)))
        out[b["id"]] = (o, r)
    return out


def world(fr, bid, p):
    """🌍️ A bone-local point in world coordinates."""
    o, r = fr[bid]
    return [o[i] + sum(r[i][k] * p[k] for k in range(3)) for i in range(3)]


def part_points(p):
    """🔬️ Sample points of a part in its bone frame for bounds and paint order."""
    g = p.geo
    ring = [TAU * k / 8 for k in range(8)]
    if p.kind == "box":
        lo, hi = g["lo"], g["hi"]
        return [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
    if p.kind == "pv":
        return [(a, v, b) for a, b in g["profile"] for v in (g["v0"], g["v1"])]
    if p.kind == "pw":
        return [(a, b, w) for a, b in g["profile"] for w in (g["w0"], g["w1"])]
    if p.kind == "ru":
        return [(a, r * math.cos(t), r * math.sin(t)) for a, r in g["profile"] for t in ring]
    if p.kind == "loft":
        return [(u + dx, v + dy, w + dz) for u, v, w, r in g["path"] for dx, dy, dz in ((r, 0, 0), (-r, 0, 0), (0, r, 0), (0, -r, 0), (0, 0, r), (0, 0, -r))]
    if p.kind == "raw":
        return [(q[0] + dx, q[1] + dy, q[2] + dz) for q in g["pts"] for dx, dy, dz in ((g["r"], 0, 0), (-g["r"], 0, 0), (0, g["r"], 0), (0, -g["r"], 0), (0, 0, g["r"]), (0, 0, -g["r"]))]
    if p.kind == "cap_v":
        return [(g["u"] + g["r"] * math.cos(t), v, g["w"] + g["r"] * math.sin(t)) for v in (g["v0"], g["v1"]) for t in ring]
    return [(u, g["v"] + g["r"] * math.cos(t), g["w"] + g["r"] * math.sin(t)) for u in (g["u0"], g["u1"]) for t in ring]


def bounds(plist, pose):
    """🧰️ World bounding box of the non-texture parts in a pose."""
    fr = frames(pose)
    q = [world(fr, p.bone, x) for p in plist if not p.flags.get("texture") for x in part_points(p)]
    return tuple((min(c[i] for c in q), max(c[i] for c in q)) for i in range(3))


def bone_masses(plist):
    """🧲️ Mass and centre (bone-local u, v, w) per bone from the masses of the parts."""
    acc = {}
    for p in plist:
        if p.mass <= 0:
            continue
        m, s = acc.get(p.bone, (0.0, (0.0, 0.0, 0.0)))
        acc[p.bone] = (m + p.mass, tuple(s[k] + p.mass * p.com[k] for k in range(3)))
    return {b: (m, tuple(c / m for c in s)) for b, (m, s) in acc.items()}


P50 = parts(50)
SAX_BONES = ("sax", "bell", "neck", "octave-key") + tuple(f"key-{k}" for k, _, _ in KEYS)
_drawn = sum(p.mass for p in P50 if p.bone in SAX_BONES)
KEYWORK_KG = SAX_KG - _drawn
P50[[p.id for p in P50].index("rod-lower")].mass += KEYWORK_KG
MASS = bone_masses(P50)
M_TOTAL = sum(m for m, _ in MASS.values())
M_CASE = MASS["case"][0] + MASS["lid"][0]
M_STAND = MASS["stand"][0]
M_SAX = sum(MASS[b][0] for b in SAX_BONES if b in MASS)


def com_of(bones, frame_bone, pose):
    """🎯️ Centre of mass of a set of bones in the frame of one bone, in a pose."""
    fr = frames(pose)
    o, r = fr[frame_bone]
    m, acc = 0.0, [0.0, 0.0, 0.0]
    for b in bones:
        if b not in MASS:
            continue
        mb, c = MASS[b]
        p = world(fr, b, c)
        loc = [sum(r[k][i] * (p[k] - o[k]) for k in range(3)) for i in range(3)]
        m += mb
        acc = [acc[i] + mb * loc[i] for i in range(3)]
    return [a / m for a in acc]


# ---------------------------------------------------------------- poses
def offset_to(rest, target):
    """🧭️ The offset angles that turn a rest rotation into a target rotation."""
    a, b, t = angles(mul(transpose(rest), target))
    return {"angleDeg": a, "abductionDeg": b, "twistDeg": t}


IN_CASE = [[-1, 0, 0], [0, 0, -1], [0, -1, 0]]
FLAT_ON_SAX = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]
PACK_NO_LID = {
    "sax-shift": {"dx": r6(BED[0] - SAX_AT[0]), "dz": r6(BED[2] - SAX_AT[2])}, "sax-lift": {"dy": r6(BED[1] - SAX_AT[1])}, "sax": offset_to(rot(LEAN_STAND, 0, 0), IN_CASE),
    "neck-shift": {"dx": r6(NECK_STOW[0] - NECK_AT)}, "neck-lift": {"dy": r6(NECK_STOW[1])}, "neck": {"angleDeg": NECK_STOW[2]},
    "strap-shift": {"dx": r6(STRAP_STOW[0] - RING_U), "dz": r6(STRAP_STOW[2])}, "strap-lift": {"dy": r6(STRAP_STOW[1] - RING_V)}, "strap": offset_to(rot(STRAP_REST, 0, 0), FLAT_ON_SAX),
}
PACKED = {**PACK_NO_LID, "lid": {"twistDeg": -LID_OPEN}}
HOVER = {**PACKED, "sax-lift": {"dy": r6(BED[1] - SAX_AT[1] + 0.30)}}
CASE_TREE = ("case", "lid") + SAX_BONES + ("mouthpiece", "strap")
CCOM = com_of(CASE_TREE, "case", PACK_NO_LID)
CARRY_TWIST = round(math.degrees(math.atan2(-CCOM[2], -CCOM[1])), 2)


def carried_state(lift, twist, near=None):
    """🧳️ Offsets of the case lifted and rolled under the hand and of the saxophone lying in it, which hangs on the stand in the rig and follows the case by its own offsets."""
    turn = rot(0, 0, twist)
    rel = [BED[k] - GRIP[k] for k in range(3)]
    at = [GRIP[i] + (lift if i == 1 else 0.0) + sum(turn[i][k] * rel[k] for k in range(3)) for i in range(3)]
    off = offset_to(rot(LEAN_STAND, 0, 0), mul(turn, IN_CASE))
    if near:
        off = {k: round(v + 360 * round((near[k] - v) / 360), 4) for k, v in off.items()}
    return {"case-lift": {"dy": r6(lift)}, "case": {"twistDeg": round(twist, 3)}, "sax-shift": {"dx": r6(at[0] - SAX_AT[0]), "dz": r6(at[2] - SAX_AT[2])}, "sax-lift": {"dy": r6(at[1] - SAX_AT[1])}, "sax": off}


CARRIED = {**PACK_NO_LID, **carried_state(CARRY_Y - GRIP[1], CARRY_TWIST, PACK_NO_LID["sax"])}
CARRY_KEYS = []
_near = PACK_NO_LID["sax"]
for _i in range(9):
    _s = (_i / 8) ** 2 * (3 - 2 * _i / 8)
    _state = carried_state((CARRY_Y - GRIP[1]) * _s, CARRY_TWIST * _s, _near)
    _near = _state["sax"]
    CARRY_KEYS.append({"t": r6(4.8 + 0.2 * _i), "pose": "carried", "ease": "linear", "bones": _state})
_turn = {"sax": {"angleDeg": LEAN_PLAY - LEAN_STAND}}
_tip = world(frames(_turn), "mouthpiece", (MP_LEN - 0.012, 0, 0))
PLAY_D = (LIPS[0] - _tip[0], LIPS[1] - _tip[1])
_ring = world(frames({**_turn, "sax-shift": {"dx": PLAY_D[0]}, "sax-lift": {"dy": PLAY_D[1]}}), "strap", (0, 0, 0))
STRAP_PLAY = (math.degrees(math.atan2(NAPE[1] - _ring[1], NAPE[0] - _ring[0])) - LEAN_PLAY - STRAP_REST + 180) % 360 - 180
PLAYED = {"sax-shift": {"dx": r6(PLAY_D[0])}, "sax-lift": {"dy": r6(PLAY_D[1])}, "sax": {"angleDeg": LEAN_PLAY - LEAN_STAND}, "strap": {"angleDeg": round(STRAP_PLAY, 3)}}

# ---------------------------------------------------------------- anchors
ANCHORS = [
    {"id": "stand-floor", "bone": "stand", "x": -0.06, "y": 0, "kind": "contact", "title": T("Three rubber feet of the stand on the shop floor", "Drei Gummifüße des Ständers auf dem Ladenboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.42, "footprintWidthM": 0.30, "frictionCoefficient": 0.6},
    {"id": "case-floor", "bone": "case", "x": r6(CASE_LEN / 2), "y": r6(-GRIP[1]), "z": r6(MID_Z - GRIP[2]), "kind": "contact", "title": T("Bottom of the case on the shop floor", "Kofferboden auf dem Ladenboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": r6(CASE_LEN), "footprintWidthM": r6(CASE_W), "frictionCoefficient": 0.5},
    {"id": "grip", "bone": "case", "x": r6(CASE_LEN / 2), "y": 0, "kind": "support", "title": T("Hand round the handle grip", "Hand um den Tragegriff"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.03},
    {"id": "nape", "bone": "strap", "x": STRAP_LEN, "y": 0, "kind": "support", "title": T("Neck pad of the strap on the player's nape", "Nackenpolster des Gurts im Nacken des Spielers"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.12, "footprintWidthM": 0.034},
    {"id": "right-thumb", "bone": "sax", "x": 0.2015, "y": r6(rb(0.205) + 0.006), "kind": "support", "title": T("Right thumb under the thumb hook", "Rechter Daumen unter dem Daumenhaken"), "support": "roller", "normalDeg": 0, "footprintLengthM": 0.02, "footprintWidthM": 0.008},
    {"id": "left-thumb", "bone": "sax", "x": 0.405, "y": r6(rb(0.405) + 0.004), "kind": "load", "title": T("Left thumb on the thumb rest", "Linker Daumen auf der Daumenauflage")},
    {"id": "lips", "bone": "mouthpiece", "x": r6(MP_LEN - 0.012), "y": 0.0, "kind": "load", "title": T("Lips round the mouthpiece beak", "Lippen um den Mundstückschnabel")},
    {"id": "bell-mouth", "bone": "bell", "x": BELL_LEN, "y": 0.0, "kind": "emitter", "title": T("Mouth of the bell, where the breath leaves on the low notes", "Mündung des Schallbechers, wo der Atem bei den tiefen Tönen austritt")},
]
for kid, _, _ in KEYS:
    ANCHORS.append({"id": f"touch-{kid}", "bone": f"key-{kid}", "x": 0.0, "y": r6(KEY_AT[kid][3] - 0.0055), "z": r6(-KEY_AT[kid][2]), "kind": "load", "title": T(f"Finger on the pearl of the {KEY_NAMES[kid][0]}", f"Finger auf der Perle: {KEY_NAMES[kid][1]}")})

REGIONS = ["sax-brass", "worn-brass", "keys", "mouthpiece", "strap", "stand-steel", "stand-pads", "case-shell", "case-lining", "case-hardware"]


def binding(exposed, contacts, breath):
    """🌬️ The thermal binding of every region and the breath emitter."""
    regions = {}
    for r in REGIONS:
        e = exposed.get(r, 1)
        c = contacts.get(r)
        regions[r] = {"exposedFraction": r6(e if not c else min(e, 1 - c[0])), "sunlitFraction": 0}
        if c:
            regions[r]["contact"] = {"fraction": c[0], "tempC": c[1]}
    return {"regions": regions, "emitters": {"breath-bell": breath}}


LINED = {"case-lining": 0.1}
INSIDE = {r: 0.1 for r in ("case-lining", "sax-brass", "worn-brass", "keys", "mouthpiece", "strap")}
_fp = frames(PLAYED)
PRESS = {kid: [-c for c in [_fp[f"key-{kid}"][1][i][1] for i in range(3)]] for kid, _, _ in KEYS}
MP_DIR = [_fp["mouthpiece"][1][i][0] for i in range(3)]
THUMB_DIR = [_fp["sax"][1][i][1] for i in range(3)]


def key_loads():
    """👆️ The finger forces on the six stack keys (driven by the clip tracks), pressing the cups shut."""
    return [{"id": f"press-{kid}", "kind": "live", "title": T(f"Finger force on the {KEY_NAMES[kid][0]}", f"Fingerkraft: {KEY_NAMES[kid][1]}"), "anchor": f"touch-{kid}", "fxN": round(-FINGER_N * PRESS[kid][0], 2), "fyN": round(-FINGER_N * PRESS[kid][1], 2), "fzN": round(-FINGER_N * PRESS[kid][2], 2), "source": "authored-estimate", "reference": "sax-catalogues"} for kid, _, _ in KEYS]


POSES = [
    {"id": "stored", "title": T("On its stand at the dealer", "Beim Händler auf dem Ständer"), "description": T("The saxophone stands on its folding stand with the bow in the padded cradle and the bell leaning 12 degrees into the yoke, the neck with the mouthpiece in its socket and the neck strap hanging from the strap ring down the back of the body; the contoured case lies closed on the floor beside it.", "Das Saxophon steht auf seinem Klappständer, das Knie in der gepolsterten Auflage, der Schallbecher 12 Grad in die Gabel gelehnt, der S-Bogen mit dem Mundstück in seiner Aufnahme, der Tragegurt hängt vom Gurtring am Rücken des Korpus herab; der Formkoffer liegt geschlossen daneben auf dem Boden."),
     "bones": {}, "ground": "authored", "contacts": ["stand-floor", "case-floor"], "thermal": binding(LINED, {"case-shell": (0.22, 19)}, 0), "loads": []},
    {"id": "packed", "title": T("Laid in the open case", "Im offenen Koffer liegend"), "description": T("The lid stands open at 100 degrees; the saxophone lies on its left side in the case with the bow on the bed block at the wide end, the neck with the mouthpiece pulled out and laid above the bell, the strap unhooked and laid flat along the body; the stand stays where it stood.", "Der Deckel steht 100 Grad offen; das Saxophon liegt auf seiner linken Seite im Koffer, das Knie auf dem Bettblock am breiten Ende, der S-Bogen mit dem Mundstück abgezogen und über dem Schallbecher abgelegt, der Gurt ausgehängt und flach längs des Korpus gelegt; der Ständer bleibt, wo er stand."),
     "bones": PACKED, "ground": "authored", "contacts": ["stand-floor", "case-floor"], "thermal": binding({}, {"case-shell": (0.22, 19)}, 0), "loads": []},
    {"id": "carried", "title": T("Carried in its case", "Im Koffer getragen"), "description": T(f"The closed case with the saxophone, neck and strap in it hangs from the hand round its handle at 0.76 m, rolled {abs(CARRY_TWIST):.0f} degrees on to its long side so that its centre of mass lies under the grip; the stand stays behind.", f"Der geschlossene Koffer mit Saxophon, S-Bogen und Gurt hängt an der Hand um seinen Griff auf 0,76 m, um {abs(CARRY_TWIST):.0f} Grad auf die Längsseite gerollt, so dass sein Schwerpunkt unter dem Griff liegt; der Ständer bleibt zurück."),
     "bones": CARRIED, "ground": "authored", "contacts": ["stand-floor", "grip"], "thermal": binding(INSIDE, {"case-hardware": (0.06, 32)}, 0), "loads": []},
    {"id": "played", "title": T("Played standing", "Im Stehen gespielt"), "description": T("The saxophone hangs from the strap round the nape of a player standing behind the stand: the mouthpiece at the lips at 1.50 m, the body tube 10 degrees off the vertical with the bell forward, the right thumb under the thumb hook pushing it out, the left thumb on its rest and the fingers on the pearls; the warm moist breath leaves through the open tone holes and the bell. Stand and case stay on the floor.", "Das Saxophon hängt am Gurt um den Nacken eines hinter dem Ständer stehenden Spielers: das Mundstück an den Lippen auf 1,50 m, das Korpusrohr 10 Grad aus der Senkrechten mit dem Schallbecher nach vorn, der rechte Daumen unter dem Daumenhaken drückt es nach vorn, der linke Daumen auf seiner Auflage, die Finger auf den Perlen; der warme, feuchte Atem tritt durch die offenen Tonlöcher und den Schallbecher aus. Ständer und Koffer bleiben am Boden."),
     "bones": PLAYED, "ground": "authored", "contacts": ["stand-floor", "case-floor", "nape", "right-thumb"],
     "thermal": binding(LINED, {"case-shell": (0.22, 19), "worn-brass": (0.4, 33), "sax-brass": (0.04, 33), "keys": (0.1, 33), "mouthpiece": (0.2, 35), "strap": (0.3, 33)}, 1),
     "loads": [{"id": "embouchure", "kind": "live", "title": T("Hold of lips and teeth on the mouthpiece, 5 N along its axis", "Halt von Lippen und Zähnen am Mundstück, 5 N in seiner Achse"), "anchor": "lips", "fxN": round(-LIP_N * MP_DIR[0], 2), "fyN": round(-LIP_N * MP_DIR[1], 2), "source": "authored-estimate", "reference": "sax-catalogues"},
               {"id": "left-thumb-push", "kind": "live", "title": T("Left thumb steadying the body, 3 N", "Linker Daumen stützt den Korpus, 3 N"), "anchor": "left-thumb", "fxN": round(-3 * THUMB_DIR[0], 2), "fyN": round(-3 * THUMB_DIR[1], 2), "source": "authored-estimate", "reference": "sax-catalogues"}] + key_loads()},
]

NOTES = [("b", "b"), ("a", "ba"), ("g", "bag"), ("f", "bagf"), ("e", "bagfe"), ("d", "bagfed"), ("e2", "bagfe"), ("g2", "bag")]
NOTE_S = 0.5
NOTE_NAMES = {"b": ("B", "H"), "a": ("A", "A"), "g": ("G", "G"), "f": ("F", "F"), "e": ("E", "E"), "d": ("D", "D"), "e2": ("E again", "wieder E"), "g2": ("G again", "wieder G")}


def key_state(pressed):
    """🎼️ Key offsets of one fingering."""
    return {f"key-{kid}": {"twistDeg": KEY_DEG if kid in pressed else 0.0} for kid, _, _ in KEYS}


def key_clip():
    """🎵️ Six notes down from the written B to D and back up to G in 4 s: each fingering is reached in 60 ms and held."""
    keys, tracks = [], {kid: [] for kid, _, _ in KEYS}
    prev = ""
    for n, (_, pressed) in enumerate(NOTES):
        t = n * NOTE_S
        keys.append({"t": r6(t), "pose": "played", "ease": "linear", "bones": key_state(prev)})
        keys.append({"t": r6(t + 0.06), "pose": "played", "ease": "step", "bones": key_state(pressed)})
        for kid in tracks:
            tracks[kid] += [{"t": r6(t), "v": 1.0 if kid in prev else 0.0}, {"t": r6(t + 0.06), "v": 1.0 if kid in pressed else 0.0}]
        prev = pressed
    keys.append({"t": 4.0, "pose": "played", "ease": "linear", "bones": key_state("")})
    for kid in tracks:
        tracks[kid].append({"t": 4.0, "v": 0.0})
    return {"id": "keys", "title": T("Key cycle: B down to D and back", "Klappenspiel: H hinab zum D und zurück"), "description": T(f"Eight notes in 4 s played standing, each fingering pressed in 60 ms and held: the left index, middle and ring finger close the B, A and G cups, the right hand adds F, E and D, then lifts again to E and G; a pressed key turns {KEY_DEG:.0f} degrees about its hinge rod until its pad sits on the tone hole, and the finger forces of 1.5 N follow the keys.", f"Acht Töne in 4 s im Stehen, jeder Griff in 60 ms gedrückt und gehalten: linker Zeige-, Mittel- und Ringfinger schließen die H-, A- und G-Klappe, die rechte Hand fügt F, E und D hinzu und hebt dann wieder zu E und G; eine gedrückte Klappe dreht {KEY_DEG:.0f} Grad um ihre Achse, bis ihr Polster auf dem Tonloch sitzt, und die Fingerkräfte von 1,5 N folgen den Klappen."),
            "durationS": 4.0, "fps": 30, "loop": True, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": a, "fromS": 0, "toS": 4.0} for a in ("stand-floor", "case-floor", "nape", "right-thumb")],
            "phases": [{"id": f"note-{nid}", "fromS": r6(n * NOTE_S), "toS": r6((n + 1) * NOTE_S), "title": T(f"Note {NOTE_NAMES[nid][0]}", f"Ton {NOTE_NAMES[nid][1]}")} for n, (nid, _) in enumerate(NOTES)],
            "events": [{"t": r6(n * NOTE_S), "kind": "load-on", "title": T(f"Fingering for {NOTE_NAMES[nid][0]}", f"Griff für {NOTE_NAMES[nid][1]}"), "target": f"press-{pressed[-1]}"} for n, (nid, pressed) in enumerate(NOTES)],
            "tracks": [{"target": f"load:press-{kid}", "ease": "step", "keys": tracks[kid]} for kid in tracks]}


CLIPS = [
    {"id": "carry", "title": T("Pack and carry away", "Einpacken und wegtragen"), "description": T(f"The lid is opened in 1 s, the saxophone is lifted out of the stand and held over the case while the neck is pulled and the strap unhooked, and laid in its bed at 3.4 s; the lid is shut at 4.4 s, the hand takes the handle, lifts the case and lets it roll {abs(CARRY_TWIST):.0f} degrees until it hangs under the grip at 0.76 m.", f"Der Deckel wird in 1 s geöffnet, das Saxophon aus dem Ständer gehoben und über den Koffer gehalten, während der S-Bogen abgezogen und der Gurt ausgehängt wird, und bei 3,4 s in sein Bett gelegt; bei 4,4 s ist der Deckel zu, die Hand fasst den Griff, hebt den Koffer und lässt ihn um {abs(CARRY_TWIST):.0f} Grad rollen, bis er auf 0,76 m unter dem Griff hängt."),
     "durationS": 7.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.0, "pose": "stored", "ease": "smooth", "bones": {"lid": {"twistDeg": -LID_OPEN}}}, {"t": 2.6, "pose": "packed", "ease": "out", "bones": {"sax-lift": HOVER["sax-lift"]}}, {"t": 3.4, "pose": "packed", "ease": "in"}, {"t": 4.4, "pose": "packed", "ease": "smooth", "bones": {"lid": {"twistDeg": 0}}}, *CARRY_KEYS, {"t": 7.0, "pose": "carried", "ease": "smooth"}],
     "contacts": [{"anchor": "stand-floor", "fromS": 0, "toS": 7.0}, {"anchor": "case-floor", "fromS": 0, "toS": 4.9}, {"anchor": "grip", "fromS": 4.7, "toS": 7.0}],
     "phases": [{"id": "open", "fromS": 0, "toS": 1.0, "title": T("Opening the lid", "Deckel öffnen")}, {"id": "lay", "fromS": 1.0, "toS": 3.4, "title": T("Laying the saxophone in", "Saxophon einlegen")}, {"id": "close", "fromS": 3.4, "toS": 4.4, "title": T("Closing the lid", "Deckel schließen")}, {"id": "grip", "fromS": 4.4, "toS": 4.8, "title": T("Taking the handle", "Griff fassen")}, {"id": "lift", "fromS": 4.8, "toS": 6.4, "title": T("Lifting", "Anheben")}, {"id": "carry", "fromS": 6.4, "toS": 7.0, "title": T("Carrying", "Tragen")}],
     "events": [{"t": 4.7, "kind": "contact-on", "title": T("Hand takes the handle", "Hand fasst den Griff"), "target": "grip"}, {"t": 4.9, "kind": "contact-off", "title": T("Case leaves the floor", "Koffer verlässt den Boden"), "target": "case-floor"}],
     "tracks": []},
    key_clip(),
]

# ---------------------------------------------------------------- references, materials, tags
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46, 553-590; English: Baines, A., Wachsmann, K. P. (1961). Classification of Musical Instruments. Galpin Society Journal 14, 3-29 (saxophone 422.212: single-reed aerophone with a conical bore and finger holes closed by keys)."},
    {"id": "baines-1967", "citation": "Baines, A. (1967). Woodwind Instruments and Their History, 3rd ed. Faber and Faber, London, chapter on the saxophone (the alto in E flat: conical brass tube with a detachable neck, upturned bell, pad cups on hinge rods, single-reed mouthpiece)."},
    {"id": "fletcher-rossing-1998", "citation": "Fletcher, N. H., Rossing, T. D. (1998). The Physics of Musical Instruments, 2nd ed. Springer, New York, chapters 13 and 15 (reed instruments with a conical bore; blowing pressure and air flow of single-reed instruments)."},
    {"id": "sax-catalogues", "citation": "Catalogue-typical data of student and band alto saxophones in E flat, of their shaped cases, folding stands and neck straps as music shops, band depots and used-instrument dealers list them, as types, never as brands (body with bow about 0.60 m, about 0.70 m high with neck and mouthpiece, bell 120 to 125 mm, neck tenon about 24.5 mm, 2.3 to 2.6 kg; ebonite mouthpiece about 95 mm; shaped case about 0.62 to 0.69 m by 0.26 to 0.30 m by 0.15 to 0.16 m, 2 to 3 kg; folding stand with bell yoke and bow rest about 0.4 m high, 0.8 to 1.2 kg; finger and thumb forces while playing a few newtons) (authored-estimate)."},
    {"id": "cda-c26000", "citation": "Copper Development Association (2019). C26000 Cartridge Brass 70 %: physical and mechanical properties (density 8.53 g/cm3, thermal conductivity 120 W/(m K), specific heat 375 J/(kg K), modulus of elasticity 110 GPa)."},
    {"id": "wood-handbook-2010", "citation": "Forest Products Laboratory (2010). Wood Handbook - Wood as an Engineering Material, General Technical Report FPL-GTR-190. USDA Forest Service, Madison WI (density, stiffness and thermal properties of plywood)."},
    {"id": "iso-10456-2007", "citation": "EN ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (thermal conductivity and specific heat of plywood, PVC, rubber, polyamide, polyurethane foam and textiles)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed. Wiley, table A.11 (emissivities: polished and oxidised brass, lacquered and painted metal, nickel, rubber, textiles)."},
    {"id": "din-33402-2", "citation": "DIN 33402-2:2020 Ergonomics - Human body dimensions - Part 2: Values (standing: mouth height about 1.50 m, nape about 1.44 m, knuckle height of the hanging arm about 0.76 m)."},
    {"id": "ashrae-2021", "citation": "ASHRAE (2021). Handbook - Fundamentals, chapter 9 Thermal Comfort (exhaled air near 34 degC and close to saturation; skin temperature of the hands about 33 degC)."},
]

MATERIALS = [
    mat("brass-lacquer", "Yellow brass CuZn30 under gold clear lacquer, hazed and scratched with age", "Messing CuZn30 unter Goldlack, mit dem Alter eingetrübt und verkratzt", 0.6, 0.4, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "cda-c26000"),
    mat("brass-worn", "Bare brass where hands, clothes and the stand have worn the lacquer off, tarnished brown", "Blankes Messing, wo Hände, Kleidung und Ständer den Lack abgerieben haben, braun angelaufen", 0.3, 0.55, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
    mat("nickel-plate", "Nickel-plated brass of keys, rods, guards and ligature, dulled", "Vernickeltes Messing von Klappen, Achsen, Schutzkörben und Blattschraube, stumpf geworden", 0.15, 0.45, RHO_BRASS, 110, 380, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
    mat("pearl", "Plastic pearl touches, yellowed", "Kunststoff-Perlmuttauflagen, vergilbt", 0.9, 0.4, 1300, 0.2, 1400, None, None, "authored-estimate", "iso-10456-2007"),
    mat("ebonite", "Black ebonite (hard rubber) of the mouthpiece, faded greenish", "Schwarzes Ebonit (Hartgummi) des Mundstücks, grünlich verblasst", 0.92, 0.9, RHO_EBONITE, 0.16, 1400, 3.0e9, 5.0e7, "literature", "iso-10456-2007"),
    mat("cork", "Compressed neck cork", "Zusammengedrückter Bogenkork", 0.9, 0.6, 200, 0.05, 1800, None, None, "literature", "iso-10456-2007"),
    mat("nylon-strap", "Woven polyamide cord of the neck strap", "Gewebte Polyamidkordel des Tragegurts", 0.9, 0.85, RHO_NYLON, 0.25, 1600, 2.5e9, 7.0e7, "literature", "iso-10456-2007"),
    mat("neoprene-pad", "Neoprene neck pad, pressed flat", "Neopren-Nackenpolster, plattgedrückt", 0.92, 0.9, 200, 0.05, 1500, None, None, "authored-estimate", "iso-10456-2007"),
    mat("steel-black", "Steel tube 1.2 mm with black powder coating, chipped at the joints", "Stahlrohr 1,2 mm mit schwarzer Pulverbeschichtung, an den Gelenken abgeplatzt", 0.9, 0.9, RHO_STEEL, 50, 460, 2.1e11, 2.35e8, "authored-estimate", "incropera-2018"),
    mat("foam-rubber", "Foam rubber pads and rubber feet of the stand, compressed", "Moosgummipolster und Gummifüße des Ständers, eingedrückt", 0.93, 0.9, RHO_RUBBER, 0.17, 1400, None, None, "literature", "iso-10456-2007"),
    mat("case-ply-tolex", "Poplar plywood 5 mm under black PVC tolex 1 mm, scuffed matt", "Pappelsperrholz 5 mm unter schwarzem PVC-Tolex 1 mm, matt verschrammt", 0.92, 0.9, RHO_CASE, 0.15, 1500, 6.0e9, 3.0e7, "authored-estimate", "wood-handbook-2010"),
    mat("tolex-worn", "Scuffed tolex with the weave showing and the ghost of a peeled sticker", "Verschrammtes Tolex mit sichtbarem Gewebe und dem Schatten eines abgezogenen Aufklebers", 0.9, 0.7, RHO_CASE, 0.15, 1500, None, None, "authored-estimate", "wood-handbook-2010"),
    mat("foam-plush", "Polyurethane foam under dark red plush, the pile flattened where the instrument lay", "Polyurethanschaum unter dunkelrotem Plüsch, der Flor plattgedrückt, wo das Instrument lag", 0.9, 0.7, RHO_FOAM, 0.04, 1400, None, None, "literature", "iso-10456-2007"),
    mat("nickel-steel", "Nickel-plated steel latches and hinges, dulled and rust-spotted", "Vernickelte Stahlschlösser und -scharniere, stumpf und rostfleckig", 0.2, 0.45, RHO_STEEL, 50, 460, 2.0e11, 3.5e8, "authored-estimate", "incropera-2018"),
    mat("handle-pvc", "PVC-sheathed steel handle, worn shiny on the grip", "PVC-ummantelter Stahlgriff, am Griff blankgegriffen", 0.9, 0.85, 1400, 0.2, 1200, 3.0e9, 4.0e7, "authored-estimate", "iso-10456-2007"),
]

TAG_TITLES = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"woodwind": ("woodwind", "Holzblasinstrument"), "saxophone": ("saxophone", "Saxophon"), "alto-saxophone": ("alto saxophone", "Altsaxophon"), "single-reed": ("single reed", "einfaches Rohrblatt"), "neck-strap": ("neck strap", "Tragegurt"), "worn-lacquer": ("worn lacquer", "abgegriffener Lack"), "keywork": ("keywork", "Klappenmechanik"), "ebonite": ("ebonite", "Ebonit"), "shaped-case": ("shaped case", "Formkoffer")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "woodwind", "saxophone", "alto-saxophone", "single-reed", "reed", "aerophone", "mouthpiece", "keywork", "neck-strap", "instrument-stand", "tripod", "folding", "instrument-case", "hard-case", "shaped-case", "tolex", "plywood", "foam", "lacquered-brass", "worn-lacquer", "ebonite", "steel", "band", "standing", "student-instrument", "passive"]
TAGS = [{"id": t, "title": TAG_TITLES[t] if t in TAG_TITLES else T(*NEW_TAGS[t])} for t in TAG_IDS]

# ---------------------------------------------------------------- thermal
REGION_TITLES = {
    "sax-brass": ("Lacquered brass of body tube, bow, bell inside and out, and neck", "Lackiertes Messing von Korpusrohr, Knie, Schallbecher innen und außen und S-Bogen", "brass-lacquer", "cylinder", 0.045),
    "worn-brass": ("Bare worn brass round the thumb hook, on the bell where the hand rests and under the bow", "Blankgegriffenes Messing um den Daumenhaken, am Schallbecher, wo die Hand liegt, und unter dem Knie", "brass-worn", "cylinder", 0.05),
    "keys": ("Nickel-plated keywork: cups, hinge rods, touch plates, guards, thumb hook and strap ring", "Vernickelte Mechanik: Klappendeckel, Achsen, Drücker, Schutzkörbe, Daumenhaken und Gurtring", "nickel-plate", "cylinder", 0.02),
    "mouthpiece": ("Ebonite mouthpiece with ligature and the neck cork", "Ebonitmundstück mit Blattschraube und Bogenkork", "ebonite", "cylinder", 0.026),
    "strap": ("Neck strap: cords, slider, snap hook and neck pad", "Tragegurt: Kordeln, Schieber, Karabiner und Nackenpolster", "nylon-strap", "cylinder", 0.006),
    "stand-steel": ("Black powder-coated steel tubes of the stand", "Schwarz pulverbeschichtete Stahlrohre des Ständers", "steel-black", "cylinder", 0.016),
    "stand-pads": ("Foam rubber pads of cradle and yoke and the rubber feet", "Moosgummipolster von Auflage und Gabel und die Gummifüße", "foam-rubber", "cylinder", 0.02),
    "case-shell": ("Case shell: tolex-covered plywood base and lid", "Kofferschale: tolexbezogenes Sperrholz von Unterteil und Deckel", "case-ply-tolex", "horizontal-plate-up", 0.29),
    "case-lining": ("Plush lining: pads of base and lid and the bed blocks, shut inside the closed case", "Plüschfutter: Polster von Unterteil und Deckel und die Bettblöcke, im geschlossenen Koffer eingeschlossen", "foam-plush", "horizontal-plate-up", 0.27),
    "case-hardware": ("Latches, hinges and handle", "Schlösser, Scharniere und Griff", "nickel-steel", "vertical-plate", 0.04),
}
LAYER = {"sax-brass": (WALL, RHO_BRASS, 375, "cda-c26000"), "worn-brass": (WALL, RHO_BRASS, 375, "cda-c26000"), "keys": (0.001, RHO_BRASS, 380, "cda-c26000"), "mouthpiece": (0.003, RHO_EBONITE, 1400, "iso-10456-2007"), "strap": (0.003, RHO_NYLON, 1600, "iso-10456-2007"),
         "stand-steel": (TUBE_T, RHO_STEEL, 460, "incropera-2018"), "stand-pads": (0.008, RHO_RUBBER, 1400, "iso-10456-2007"), "case-shell": (SHELL, RHO_CASE, 1500, "wood-handbook-2010"), "case-lining": (0.012, RHO_FOAM, 1400, "iso-10456-2007"), "case-hardware": (0.001, RHO_STEEL, 460, "incropera-2018")}
AREA_GUESS = {"sax-brass": 0.36, "worn-brass": 0.03, "keys": 0.08, "mouthpiece": 0.01, "strap": 0.03, "stand-steel": 0.08, "stand-pads": 0.02, "case-shell": 0.75, "case-lining": 0.6, "case-hardware": 0.02}


def thermal_model(areas):
    """🌡️ The passive thermal model with the breath stream of the player."""
    regions = []
    for rid in REGIONS:
        en, de, material, geometry, lc = REGION_TITLES[rid]
        t, rho, cp, ref = LAYER[rid]
        reg = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, AREA_GUESS[rid]), 4), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.5,
               "layers": [], "heatCapacityJM2K": round(t * rho * cp), "source": "authored-estimate", "reference": ref}
        if rid in ("sax-brass", "case-shell", "stand-steel"):
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    return {
        "environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions,
        "emitters": [{"id": "breath-bell", "kind": "vent", "title": T("Warm moist breath of the player leaving at the bell", "Warmer, feuchter Atem des Spielers, der am Schallbecher austritt"), "anchor": "bell-mouth", "directionDeg": 0, "diameterM": 2 * BREATH_R, "volumeFlowM3S": 0.0002, "temperatureRiseK": 6, "vapourKgPerKg": 0.022, "region": "sax-brass", "source": "authored-estimate", "reference": "fletcher-rossing-1998"}],
        "assumptions": [
            T("Saxophone, strap, stand and case are passive: the lacquered brass, the stand steel and the case shell each state their nameplate as 0 W passive. All regions are inert surfaces in a shop at 21 degC without sun; the bell counts its inside, which the room air and the breath reach, the closed tubes only their outside, and the lining is shut inside the closed case in every pose but the packed one.", "Saxophon, Gurt, Ständer und Koffer sind passiv: lackiertes Messing, Ständerstahl und Kofferschale nennen ihr Typenschild als 0 W passiv. Alle Regionen sind träge Flächen in einem Laden bei 21 °C ohne Sonne; der Schallbecher zählt seine Innenseite, die Raumluft und Atem erreichen, die geschlossenen Rohre nur ihre Außenseite, und das Futter ist in jeder Pose außer der eingepackten im geschlossenen Koffer eingeschlossen."),
            T("Played: the breath of the player (about 0.2 l/s, exhaled near 34 degC and saturated, cooled to about 27 degC along 1.0 m of brass, where part of its vapour condenses as the water that gathers in the bow) is modelled as one stream 6 K above the room at the bell, although with few fingers down most of it leaves through the upper tone holes; the hands cover 40 % of the worn brass, 4 % of the lacquered brass and 10 % of the keys at 33 degC, the lips 20 % of the mouthpiece at 35 degC, the neck 30 % of the strap. Aged surfaces: hazed gold lacquer on brass emits about 0.6, the bare tarnished brass 0.3 instead of 0.05 to 0.1 when polished, dulled nickel plating 0.15, scuffed PVC tolex 0.92, chipped powder coating 0.9.", "Gespielt: der Atem des Spielers (etwa 0,2 l/s, nahe 34 °C und gesättigt ausgeatmet, auf 1,0 m Messing auf etwa 27 °C abgekühlt, wobei ein Teil des Dampfs als das Wasser kondensiert, das sich im Knie sammelt) ist als ein Strom 6 K über der Raumluft am Schallbecher modelliert, obwohl bei wenigen gedrückten Fingern das meiste durch die oberen Tonlöcher austritt; die Hände bedecken 40 % des blanken Messings, 4 % des lackierten Messings und 10 % der Klappen bei 33 °C, die Lippen 20 % des Mundstücks bei 35 °C, der Nacken 30 % des Gurts. Gealterte Oberflächen: eingetrübter Goldlack auf Messing strahlt etwa 0,6, das blanke angelaufene Messing 0,3 statt 0,05 bis 0,1 poliert, stumpfe Vernickelung 0,15, verschrammtes PVC-Tolex 0,92, abgeplatzte Pulverbeschichtung 0,9."),
        ],
    }


# ---------------------------------------------------------------- volumes
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
BODY_R_AT = {100: rb(0.2075) + 0.0006, 200: 0.0252, 500: 0.0262}


def tex_box(sid, bone_id, material, region, size, at):
    """🩹️ A thermal-only texture patch for a region a coarse scale cannot show as a body of its own."""
    return {"id": sid, "kind": "box", "bone": bone_id, "material": material, "role": "texture", "tone": 0.5, "size": [r6(c) for c in size], "transform": {"translation": [r6(c) for c in at]}, "texture": True, "region": region}


def breath_outlet(depth):
    """💨️ The breath outlet: a disc across the bell where the stream leaves, tagged for the emitter."""
    return {"id": "th-breath-bell", "kind": "revolve", "bone": "bell", "material": "brass-lacquer", "role": "detail", "tone": 0.2, "region": "sax-brass", "tags": ["emitter", "breath-bell"], "profile": [[r6(0.285 - depth), BREATH_R], [0.285, BREATH_R]], "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}


def thermal_list(plist, s):
    """♨️ The thermal list: references to the body solids of every region, patches for the regions a coarse scale merges into another, and the breath outlet in the bell."""
    out = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in plist if p.solid3d and p.region and not (p.flags.get("texture") and p.region != "worn-brass")]
    have = {o["region"] for o in out}
    tip, deg = neck_point(NECK_LEN)[0], math.radians(NECK_BEND)
    patches = {
        "worn-brass": ("sax", "brass-worn", (0.070, 0.0008, 0.020), (0.2075, BODY_R_AT.get(s, 0.0), 0.0)),
        "keys": ("sax", "nickel-plate", (0.200, 0.0008, 0.020), (0.270, -0.0262, 0.0)),
        "mouthpiece": ("neck", "ebonite", (0.030, 0.012, 0.0008), (tip[0] + 0.045 * math.cos(deg), tip[1] + 0.045 * math.sin(deg), 0.0145 if s == 500 else 0.0135)),
        "stand-pads": ("stand", "foam-rubber", (0.050, 0.0008, 0.040), (CRADLE_X + 0.060, CRADLE_TOP + 0.0006, 0.0)),
        "case-lining": ("case", "foam-plush", (0.400, 0.0008, 0.180), (CASE_LEN / 2, 0.0312 - GRIP[1], MID_Z - GRIP[2])),
    }
    for region, (bone_id, material, size, at) in patches.items():
        if region not in have and not (s == 100 and region == "worn-brass"):
            out.append(tex_box(f"th-{region}", bone_id, material, region, size, at))
    if s == 100:
        out += [{**p.solid(), "id": f"th-{p.id}", "region": "worn-brass"} for p in P50 if p.id in ("wear-thumb", "wear-bell")]
        out.append(tex_box("th-base-pad", "case", "foam-plush", "case-lining", (0.600, 0.0008, 0.250), (CASE_LEN / 2, 0.060 - GRIP[1], MID_Z - GRIP[2])))
    out.append(breath_outlet(FEATURE[s]))
    return out


MEMBERS = {"base-wall": "case", "base-bottom": "case", "lid-wall": "lid", "lid-top": "lid", "column": "stand", "leg-back-left": "stand", "leg-back-right": "stand", "leg-front": "stand", "cradle-arm": "stand", "yoke-bar": "stand",
           "body-tube": "sax", "bow": "sax", "receiver": "sax", "bell": "bell", "neck-tube": "neck", "mouthpiece": "mouthpiece", "strap-hook": "strap", "strap-slider": "strap", "strap-cord-left": "strap", "strap-cord-right": "strap"}
HINGE_C = cframe(0, HINGE[1], HINGE[2])


def marker(sid, bone_id, at, r, member, part, material="brass-lacquer"):
    """📌️ A joint or mass marker of the structure list."""
    return {"id": sid, "kind": "ellipsoid", "bone": bone_id, "material": material, "role": "detail", "tone": 0.25, "radii": [r6(r)] * 3, "transform": {"translation": [r6(c) for c in at]}, "member": member, "part": part}


def structure_list(plist, s):
    """🏗️ The structure list: case walls and lid, the tubes of the stand, body tube, bow, bell and neck of the saxophone and the cords of the strap as members; joints at hinge, grip, hub, cradle, yoke, bow, neck socket and strap ring; mass marks at the centres of mass."""
    f = FEATURE[s]
    out = [{"id": f"st-{p.id}", "of": p.id, "member": MEMBERS[p.id], "part": "member"} for p in plist if p.id in MEMBERS and p.solid3d]
    if s == 500:
        out.append({"id": "st-bell-axis", "kind": "capsule", "bone": "bell", "material": "brass-lacquer", "role": "body", "tone": 0.3, "p0": [0.03, 0.0, 0.0], "p1": [0.28, 0.0, 0.0], "r0": 0.030, "r1": 0.040, "member": "bell", "part": "member"})
    if s >= 200:
        next(o for o in out if o["id"] == "st-neck-tube")["members"] = ["mouthpiece"]
    jr = max(f, 0.008)
    out.append({"id": "joint-hinge", "kind": "capsule", "bone": "case", "material": "nickel-steel", "role": "detail", "tone": 0.25, "p0": [0.10, r6(HINGE_C[1]), r6(HINGE_C[2])], "p1": [r6(CASE_LEN - 0.10), r6(HINGE_C[1]), r6(HINGE_C[2])], "r0": r6(jr), "r1": r6(jr), "member": "case", "part": "joint"})
    out.append({"id": "joint-grip", "kind": "capsule", "bone": "case", "material": "handle-pvc", "role": "detail", "tone": 0.25, "p0": [r6(CASE_LEN / 2), 0.0, 0.0], "p1": [r6(CASE_LEN / 2), 0.0, 0.030], "r0": r6(max(jr, 0.012)), "r1": r6(max(jr, 0.012)), "member": "case", "part": "joint"})
    out.append(marker("joint-hub", "stand", (0.0, HUB_Y, 0.0), max(jr, 0.018), "stand", "joint", "steel-black"))
    out.append(marker("joint-cradle", "stand", (CRADLE_X, CRADLE_TOP - 0.012, 0.0), max(jr, 0.016), "stand", "joint", "foam-rubber"))
    out.append(marker("joint-yoke", "stand", (YOKE_X + 0.004, YOKE_Y, 0.0), max(jr, 0.012), "stand", "joint", "foam-rubber"))
    out.append(marker("joint-bow", "sax", (*bow_point(180), 0.0), max(jr, 0.012), "sax", "joint"))
    out.append(marker("joint-socket", "sax", (NECK_AT, 0.0, 0.0), max(jr, 0.012), "sax", "joint"))
    out.append(marker("joint-ring", "strap", (0.0, 0.0, 0.0), max(jr, 0.010), "strap", "joint", "nickel-plate"))
    rr = f * 0.6
    for b, bones, material in (("case", ("case",), "case-ply-tolex"), ("lid", ("lid",), "case-ply-tolex"), ("stand", ("stand",), "steel-black"), ("sax", tuple(x for x in SAX_BONES if x not in ("bell", "neck")), "brass-lacquer"), ("bell", ("bell",), "brass-lacquer"), ("neck", ("neck", "mouthpiece"), "brass-lacquer"), ("strap", ("strap",), "nylon-strap")):
        out.append(marker(f"mass-{b}", b, (*neck_point(0.095)[0], 0.0) if b == "neck" else com_of(bones, b, {}), rr, b, "mass", material))
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature. Saxophone: the conical body tube as a revolve from 60 to 25 mm, the bow as a round loft of 52 mm centre radius, the bell as a hollow shell of 0.65 mm brass flaring to 123 mm with its rim bead, ferrules at both ends of the bow, the neck socket, the brace between body and bell, the neck as a tapering loft bent 80 degrees with its tenon, the octave key on its post, cork, ebonite mouthpiece and ligature; six stack keys on their own hinge bones (hinge tube, arm, cup and pearl) standing open over their tone-hole chimneys on two hinge rods with posts, the closed C, G sharp and low E flat cups, palm, side, table and little-finger touch plates on ribs, thumb hook, thumb rest, octave touch, strap ring, the low C cup with its guard on the bow and the low B and B flat cups under one sheet guard on the right of the bell with rod, arms and posts. Strap: snap hook, slider, two 6 mm cords and the neck pad. Stand: hub, 19 mm column, three 16 mm legs with rubber feet, the cradle arm and pad under the bow, the yoke bar with pad and two sleeved prongs. Case: bottom, wall ring, lid ring and lid top of 6 mm tolex-covered plywood on the contoured outline, the base pad, the bow block and the neck saddle, the lid pad, two latches, two hinges, the handle on two posts. The worn bands round the thumb hook, on the bell and under the bow, the scuffed bottom edge and the sticker ghost on the lid are texture sheets under 1 mm proud.", "Körper für das Merkmal von 7,5 mm. Saxophon: das konische Korpusrohr als Rotationskörper von 60 auf 25 mm, das Knie als runder Loft mit 52 mm Mittenradius, der Schallbecher als hohle Schale aus 0,65 mm Messing, auf 123 mm ausladend, mit Randwulst, Zwingen an beiden Enden des Knies, die Halsaufnahme, die Stütze zwischen Korpus und Becher, der S-Bogen als konischer, um 80 Grad gebogener Loft mit Zapfen, die Oktavklappe auf ihrem Böckchen, Kork, Ebonitmundstück und Blattschraube; sechs Klappen der Hauptreihen auf eigenen Achsknochen (Achsrohr, Arm, Deckel und Perle), offen über ihren Tonlochkaminen auf zwei Achsen mit Böckchen, die geschlossenen C-, Gis- und tiefen Es-Deckel, Drückerplatten für Handballen, Seite, Tisch und kleinen Finger auf Rippen, Daumenhaken, Daumenauflage, Oktavdrücker, Gurtring, der tiefe C-Deckel mit Schutzkorb am Knie und die tiefen H- und B-Deckel unter einem Blechkorb rechts am Becher mit Achse, Armen und Böckchen. Gurt: Karabiner, Schieber, zwei 6-mm-Kordeln und das Nackenpolster. Ständer: Nabe, 19-mm-Säule, drei 16-mm-Beine mit Gummifüßen, Arm und Polster der Knieauflage, der Gabelsteg mit Polster und zwei ummantelten Zinken. Koffer: Boden, Wandring, Deckelring und Deckelplatte aus 6-mm-Sperrholz mit Tolex auf dem Formumriss, das Bodenpolster, der Knieblock und der Halssattel, das Deckelpolster, zwei Schlösser, zwei Scharniere, der Griff auf zwei Böckchen. Die abgegriffenen Bänder um den Daumenhaken, am Becher und unter dem Knie, die verschrammte Bodenkante und der Aufkleberschatten auf dem Deckel sind Texturblätter unter 1 mm Überstand."),
        T("Thermal: references to the body solids of ten regions and the breath outlet as a disc across the bell tagged for the emitter. Structure: case wall, bottom, lid ring and lid top, column, legs, cradle arm and yoke bar, body tube, bow, bell, neck and the strap from hook to cords as members; joints along the hinge, at the grip, the hub, the cradle, the yoke, the bow, the neck socket and the strap ring; mass marks at the centres of mass of case, lid, stand, body, bell, neck and strap.", "Thermik: Verweise auf die Körper von zehn Regionen und der Atemauslass als Scheibe quer im Schallbecher, für den Emitter markiert. Tragwerk: Kofferwand, Boden, Deckelring und Deckelplatte, Säule, Beine, Auflagearm und Gabelsteg, Korpusrohr, Knie, Becher, S-Bogen und der Gurt vom Karabiner bis zu den Kordeln als Stäbe; Gelenke entlang des Scharniers, am Griff, an der Nabe, an der Auflage, an der Gabel, am Knie, an der Halsaufnahme und am Gurtring; Massemarken in den Schwerpunkten von Koffer, Deckel, Ständer, Korpus, Becher, S-Bogen und Gurt."),
    ],
    100: [
        T("Body for the 15 mm feature, drawn anew: body tube with the socket in one cone, the bow of eight sections, the bell as a shell of 1 mm with the bead in its rim, the neck of eight sections, the mouthpiece with cork and ligature in one profile of four points; the upper and the lower stack each one row plate of cups over the tube, side and palm touches one block each, the thumb hook one block, the low B and B flat keys with their guard one block of 26 mm on the right of the bell, the low C key with its guard one disc. Strap: hook, two 8 mm cords, pad. Stand: column with the hub, three 18 mm legs with feet, cradle arm and pad as two blocks, the yoke bar with its pad as one block and two padded prongs. Case: wall ring over an 18 mm floor that takes the pad in, the bow block, lid ring and a 16 mm lid top with its pad, one latch pair, the handle one block.", "Körper für das Merkmal von 15 mm, neu gezeichnet: Korpusrohr mit Aufnahme in einem Kegel, das Knie aus acht Schnitten, der Becher als Schale von 1 mm mit dem Wulst im Rand, der S-Bogen aus acht Schnitten, das Mundstück mit Kork und Blattschraube in einem Profil aus vier Punkten; obere und untere Klappenreihe je eine Deckelreihe über dem Rohr, Seiten- und Handballendrücker je ein Block, der Daumenhaken ein Block, die tiefen H- und B-Klappen mit ihrem Korb ein Block von 26 mm rechts am Becher, die tiefe C-Klappe mit Korb eine Scheibe. Gurt: Karabiner, zwei 8-mm-Kordeln, Polster. Ständer: Säule mit Nabe, drei 18-mm-Beine mit Füßen, Auflagearm und Polster als zwei Blöcke, Gabelsteg mit Polster als ein Block und zwei gepolsterte Zinken. Koffer: Wandring über einem 18-mm-Boden, der das Polster aufnimmt, der Knieblock, Deckelring und eine 16-mm-Deckelplatte mit ihrem Polster, ein Schlosspaar, der Griff ein Block."),
        T("Thermal: the body solids by reference; the worn brass is a thermal patch at the thumb hook. Structure follows the body; joints and mass marks are 15 mm.", "Thermik: die Körper per Verweis; das abgegriffene Messing ist ein thermischer Fleck am Daumenhaken. Das Tragwerk folgt dem Körper; Gelenke und Massemarken messen 15 mm."),
    ],
    200: [
        T("Body for the 30 mm feature: the body tube with the socket as one cone of three points, the bow at a constant 65 mm, the bell as a shell of 2 mm, neck and mouthpiece as one loft of 25 mm ending in the beak, all keys of the body as one band of 36 mm along the front, the bell keys as one block of 32 mm. Strap: two 12 mm cords closed by the pad. Stand: column and three legs of 24 mm, the cradle with its pad one block, the yoke one fork plate. Case: wall ring over a 30 mm floor, lid ring under a 30 mm lid slab, the handle one block.", "Körper für das Merkmal von 30 mm: Korpusrohr mit Aufnahme als ein Kegel aus drei Punkten, das Knie mit gleichbleibend 65 mm, der Becher als Schale von 2 mm, S-Bogen und Mundstück als ein Loft von 25 mm, der im Schnabel endet, alle Klappen des Korpus als ein Band von 36 mm an der Vorderseite, die Becherklappen als ein Block von 32 mm. Gurt: zwei 12-mm-Kordeln, vom Polster geschlossen. Ständer: Säule und drei Beine mit 24 mm, die Auflage mit Polster ein Block, die Gabel eine Gabelplatte. Koffer: Wandring über einem 30-mm-Boden, Deckelring unter einer 30-mm-Deckelplatte, der Griff ein Block."),
        T("Thermal: the body solids by reference; worn brass, mouthpiece, stand pads and lining as thermal patches in place. Structure follows the body; joints and mass marks are 30 mm.", "Thermik: die Körper per Verweis; abgegriffenes Messing, Mundstück, Ständerpolster und Futter als thermische Flecken am Ort. Das Tragwerk folgt dem Körper; Gelenke und Massemarken messen 30 mm."),
    ],
    500: [
        T("Body for the 75 mm feature, the model minimal: the saxophone is one J-shaped loft from the neck socket down the body tube, round the bow and up to the flared rim of the bell, the body widened from 25 to 38 mm at its top, and one stroke for neck and mouthpiece widened from 13 to 30 mm; keys, guards and braces are below the feature and left out. The strap is one band widened from 6 to 22 mm. The stand is a column and three legs widened from 16 and 19 to 28 mm, one cradle block and one fork plate of 28 mm. The case is one filled base of 95 mm and one filled lid of 63 mm on the contoured outline with the handle as a block.", "Körper für das Merkmal von 75 mm, das Modell minimal: das Saxophon ist ein J-förmiger Loft von der Halsaufnahme das Korpusrohr hinab, um das Knie und hinauf zum ausladenden Rand des Bechers, der Korpus oben von 25 auf 38 mm verbreitert, und ein Strich für S-Bogen und Mundstück, von 13 auf 30 mm verbreitert; Klappen, Schutzkörbe und Stützen liegen unter dem Merkmal und entfallen. Der Gurt ist ein von 6 auf 22 mm verbreitertes Band. Der Ständer ist eine Säule mit drei Beinen, von 16 und 19 auf 28 mm verbreitert, ein Auflageblock und eine Gabelplatte von 28 mm. Der Koffer ist ein gefülltes Unterteil von 95 mm und ein gefüllter Deckel von 63 mm auf dem Formumriss mit dem Griff als Block."),
        T("Thermal: the body solids by reference; worn brass, keys, mouthpiece, stand pads and lining as thermal patches in place. Structure: base and lid, column, legs, cradle and fork, the J of the saxophone with the bell as a rod on its axis, neck and strap as members; joints and mass marks are 75 mm.", "Thermik: die Körper per Verweis; abgegriffenes Messing, Klappen, Mundstück, Ständerpolster und Futter als thermische Flecken am Ort. Tragwerk: Unterteil und Deckel, Säule, Beine, Auflage und Gabel, das J des Saxophons mit dem Becher als Stab auf seiner Achse, S-Bogen und Gurt als Stäbe; Gelenke und Massemarken messen 75 mm."),
    ],
}


def volume(s):
    """🧊️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist if p.solid3d], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.2, "texture": None, "glazing": None, "ground": 0.25}, 200: {"body": 0.2, "detail": 0.2, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REP_DECISIONS = {
    50: {
        "silhouette": T("An alto saxophone on its folding stand, as the dealer shows it: the J of body tube, bow and bell leaning 12 degrees into the yoke, the neck curving back to the mouthpiece at 0.87 m, the keys down the front and on the right of the bell, the strap hanging down the back; beside it the closed contoured case of 0.69 x 0.29 x 0.16 m with its handle towards the stand. Every part is drawn as the solid it is (revolves, lofts and extrusions placed with the bones), so the saxophone laid in the case, hung from the strap or carried reads right in all three views.", "Ein Altsaxophon auf seinem Klappständer, wie es der Händler zeigt: das J aus Korpusrohr, Knie und Becher 12 Grad in die Gabel gelehnt, der S-Bogen nach hinten zum Mundstück auf 0,87 m gebogen, die Klappen an der Vorderseite und rechts am Becher, der Gurt am Rücken herabhängend; daneben der geschlossene Formkoffer von 0,69 x 0,29 x 0,16 m mit dem Griff zum Ständer. Jedes Teil ist als der Körper gezeichnet, der es ist (Rotationskörper, Lofts und Extrusionen mit den Knochen platziert), so dass das in den Koffer gelegte, am Gurt hängende oder getragene Saxophon in allen drei Ansichten stimmt."),
        "retained": T("Body tube, socket, bow, ferrules, bell with bead, brace, neck with tenon, octave key and post, cork, mouthpiece, ligature; six stack keys with hinge tube, arm, cup and pearl, chimneys, two rods with posts, C, G sharp and low E flat cups, palm, side, table and little-finger plates with ribs, thumb hook, thumb rest, octave touch, strap ring, low C key with guard and feet, low B and B flat keys with rod, arms, posts, guard and feet; strap hook, slider, cords and pad; hub, column, legs, feet, cradle arm and pad, yoke bar, pad, prongs and sleeves; case bottom, wall, pads, blocks, latches, hinges, handle, lid wall, top and pad; the worn bands, the scuffed edge and the sticker ghost.", "Korpusrohr, Aufnahme, Knie, Zwingen, Becher mit Wulst, Stütze, S-Bogen mit Zapfen, Oktavklappe und Böckchen, Kork, Mundstück, Blattschraube; sechs Klappen mit Achsrohr, Arm, Deckel und Perle, Kamine, zwei Achsen mit Böckchen, C-, Gis- und tiefer Es-Deckel, Handballen-, Seiten-, Tisch- und Kleinfingerplatten mit Rippen, Daumenhaken, Daumenauflage, Oktavdrücker, Gurtring, tiefe C-Klappe mit Korb und Füßen, tiefe H- und B-Klappe mit Achse, Armen, Böckchen, Korb und Füßen; Karabiner, Schieber, Kordeln und Polster des Gurts; Nabe, Säule, Beine, Füße, Auflagearm und Polster, Gabelsteg, Polster, Zinken und Hüllen; Kofferboden, Wand, Polster, Blöcke, Schlösser, Scharniere, Griff, Deckelwand, Deckelplatte und Deckelpolster; die abgegriffenen Bänder, die verschrammte Kante und der Aufkleberschatten."),
        "merged": T("The reed lies under the ligature in the revolved mouthpiece; each group of touch plates (palm, side, table, little finger) is one plate; the linkage between the stacks, the springs and the needle posts are the two hinge rods; the round bow carries the low C tone hole on its side.", "Das Blatt liegt unter der Blattschraube im rotierten Mundstück; jede Gruppe von Drückern (Handballen, Seite, Tisch, kleiner Finger) ist eine Platte; die Koppelung zwischen den Reihen, die Federn und die Nadelböckchen sind die zwei Achsen; das runde Knie trägt das tiefe C-Tonloch an seiner Seite."),
        "omitted": T("Pads, springs, corks and felts, screws, the lyre holder, the neck screw, the bore and the tone holes under the closed cups, the inside of the closed tubes, and the case feet, which no view sees or which are under 7.5 mm.", "Polster, Federn, Korken und Filze, Schrauben, der Marschgabelhalter, die Bogenschraube, die Bohrung und die Tonlöcher unter den geschlossenen Deckeln, das Innere der geschlossenen Rohre und die Kofferfüße, die keine Ansicht sieht oder die unter 7,5 mm liegen."),
        "thinElements": T("The 6 mm case panels, the 0.65 mm bell wall, key cups of 5 mm, guards of 1.5 mm, rods of 5 mm and the 6 mm strap cords are drawn at their true size; wear, scuffs, coating chips, rust spots and the sticker ghost are 0.1 mm texture outlines.", "Die 6-mm-Kofferplatten, die 0,65-mm-Becherwand, Klappendeckel von 5 mm, Schutzkörbe von 1,5 mm, Achsen von 5 mm und die 6-mm-Gurtkordeln sind in wahrer Größe gezeichnet; Abrieb, Schrammen, Lackabplatzer, Rostflecken und der Aufkleberschatten sind Texturumrisse von 0,1 mm."),
        "hatching": T("None; the three views differ in their inner line work: the side elevation carries the lid seam, the tone-hole rings and the wear bands, the front elevation the lid seam and the rim of the bell, the plan the lid pattern and the sticker ghost.", "Keine; die drei Ansichten unterscheiden sich in ihrer Binnenzeichnung: die Seitenansicht trägt die Deckelfuge, die Tonlochringe und die Abriebbänder, die Vorderansicht die Deckelfuge und den Becherrand, der Grundriss das Deckelbild und den Aufkleberschatten."),
        "styles": T("Body pen 0.25 mm, detail 0.18 mm, texture 0.1 mm, ground 0.35 mm; black tolex, stand steel and ebonite dark, the strap dark grey, lacquered brass light, the nickel keys and pearls lightest.", "Körperstift 0,25 mm, Detail 0,18 mm, Textur 0,1 mm, Boden 0,35 mm; schwarzes Tolex, Ständerstahl und Ebonit dunkel, der Gurt dunkelgrau, lackiertes Messing hell, die Nickelklappen und Perlen am hellsten."),
        "overlays": T("Ten regions: lacquered brass, worn brass, keys, mouthpiece, strap, stand steel, stand pads, case shell, lining and hardware; each drawn shape names its region.", "Zehn Regionen: lackiertes Messing, abgegriffenes Messing, Klappen, Mundstück, Gurt, Ständerstahl, Ständerpolster, Kofferschale, Futter und Beschläge; jede gezeichnete Form nennt ihre Region."),
    },
    100: {
        "silhouette": T("The saxophone on its stand beside the closed case, drawn anew for 1:100: cone, bow and bell, the neck to the mouthpiece, two rows of keys down the front, one guard block on the bell, the strap as two cords and a pad.", "Das Saxophon auf seinem Ständer neben dem geschlossenen Koffer, für 1:100 neu gezeichnet: Kegel, Knie und Becher, der S-Bogen zum Mundstück, zwei Klappenreihen an der Vorderseite, ein Korbblock am Becher, der Gurt als zwei Kordeln und ein Polster."),
        "retained": T("Body tube, bow, bell, neck, mouthpiece, two key rows, side and palm touches, thumb hook, bell keys, low C key; strap hook, cords and pad; column, legs, feet, cradle arm and pad, yoke bar and prongs; case wall, floor, bow block, latches, handle, lid ring and top.", "Korpusrohr, Knie, Becher, S-Bogen, Mundstück, zwei Klappenreihen, Seiten- und Handballendrücker, Daumenhaken, Becherklappen, tiefe C-Klappe; Karabiner, Kordeln und Polster des Gurts; Säule, Beine, Füße, Auflagearm und Polster, Gabelsteg und Zinken; Kofferwand, Boden, Knieblock, Schlösser, Griff, Deckelring und Deckelplatte."),
        "merged": T("Socket into the body cone, bead into the bell rim, cork and ligature into the mouthpiece, cups, rods and pearls into two rows, guard and cups into one block, hub into the column, pads into floor and lid top, hinges into the wall.", "Aufnahme in den Korpuskegel, Wulst in den Becherrand, Kork und Blattschraube ins Mundstück, Deckel, Achsen und Perlen zu zwei Reihen, Korb und Deckel zu einem Block, Nabe in die Säule, Polster in Boden und Deckelplatte, Scharniere in die Wand."),
        "omitted": T("Octave key, ferrules, brace, table and little-finger plates, thumb rest, strap ring, slider, neck saddle and all texture.", "Oktavklappe, Zwingen, Stütze, Tisch- und Kleinfingerplatten, Daumenauflage, Gurtring, Schieber, Halssattel und alle Texturen."),
        "thinElements": T("Case shell 6 mm, bell wall 1 mm, cords 8 mm and legs 18 mm at true size through the 0.2 mm pen.", "Kofferschale 6 mm, Becherwand 1 mm, Kordeln 8 mm und Beine 18 mm in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body and detail pen 0.2 mm, so that the thin keys and latches print over the whole band; ground 0.25 mm; the hierarchy reads through the tones.", "Körper- und Detailstift 0,2 mm, damit die dünnen Klappen und Schlösser über das ganze Band drucken; Boden 0,25 mm; die Hierarchie liest sich über die Tonwerte."),
        "overlays": T("The same ten regions; the bell carries the worn brass with the lacquered brass, floor and lid top the lining with the shell.", "Dieselben zehn Regionen; der Becher trägt das abgegriffene Messing mit dem lackierten, Boden und Deckelplatte das Futter mit der Schale."),
    },
    200: {
        "silhouette": T("A J of cone, bow and bell with a bent neck on a tripod beside a flat case with rounded ends: one key band down the front, one block on the bell, the strap as a loop.", "Ein J aus Kegel, Knie und Becher mit gebogenem Hals auf einem Dreibein neben einem flachen Koffer mit runden Enden: ein Klappenband an der Vorderseite, ein Block am Becher, der Gurt als Schlaufe."),
        "retained": T("Body tube, bow, bell, neck with mouthpiece, key band, bell-key block; strap cords and pad; column, legs, cradle, fork; case wall, floor, handle, lid ring and slab.", "Korpusrohr, Knie, Becher, S-Bogen mit Mundstück, Klappenband, Becherklappenblock; Gurtkordeln und Polster; Säule, Beine, Auflage, Gabel; Kofferwand, Boden, Griff, Deckelring und Deckelplatte."),
        "merged": T("All body keys into one band, mouthpiece into the neck, feet into the legs, cradle arm and pad into one block, yoke bar and prongs into one fork, pads and blocks into floor and lid slab.", "Alle Korpusklappen zu einem Band, das Mundstück in den S-Bogen, Füße in die Beine, Auflagearm und Polster zu einem Block, Gabelsteg und Zinken zu einer Gabel, Polster und Blöcke in Boden und Deckelplatte."),
        "omitted": T("Latches, thumb hook, side and palm touches, the low C key, the strap hook and all detail and texture.", "Schlösser, Daumenhaken, Seiten- und Handballendrücker, die tiefe C-Klappe, der Karabiner und alle Details und Texturen."),
        "thinElements": T("Case shell 6 mm and bell wall 2 mm at true size, cords 12 mm, legs and column 24 mm through the 0.2 mm pen.", "Kofferschale 6 mm und Becherwand 2 mm in wahrer Größe, Kordeln 12 mm, Beine und Säule 24 mm über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body and detail pen 0.2 mm, so that the thin keys and latches print over the whole band; ground 0.25 mm; the hierarchy reads through the tones.", "Körper- und Detailstift 0,2 mm, damit die dünnen Klappen und Schlösser über das ganze Band drucken; Boden 0,25 mm; die Hierarchie liest sich über die Tonwerte."),
        "overlays": T("The body tube carries the worn brass with the lacquered brass, the neck the mouthpiece, cradle and fork the pads with the steel, floor and lid slab the lining.", "Das Korpusrohr trägt das abgegriffene Messing mit dem lackierten, der S-Bogen das Mundstück, Auflage und Gabel die Polster mit dem Stahl, Boden und Deckelplatte das Futter."),
    },
    500: {
        "silhouette": T("The sign of a saxophone, 1.7 mm high on paper: a J with a flared end and a hooked neck on a small tripod, a strap stroke down its back, and beside it the case as one rounded bar of 1.4 mm.", "Das Zeichen eines Saxophons, 1,7 mm hoch auf dem Papier: ein J mit ausladendem Ende und gebogenem Hals auf einem kleinen Dreibein, ein Gurtstrich am Rücken und daneben der Koffer als ein gerundeter Balken von 1,4 mm."),
        "retained": T("The J of body, bow and bell, neck with mouthpiece, strap, column, legs, cradle, fork, case base, lid and handle.", "Das J aus Korpus, Knie und Becher, S-Bogen mit Mundstück, Gurt, Säule, Beine, Auflage, Gabel, Kofferunterteil, Deckel und Griff."),
        "merged": T("Body tube, bow and bell are one loft; neck and mouthpiece one stroke; the strap one band; wall, floor and pads one filled base; lid ring, top and pad one filled lid.", "Korpusrohr, Knie und Becher sind ein Loft; S-Bogen und Mundstück ein Strich; der Gurt ein Band; Wand, Boden und Polster ein gefülltes Unterteil; Deckelring, Deckelplatte und Polster ein gefüllter Deckel."),
        "omitted": T("All keys and guards, the hollow of bell and case, latches, hinges and feet.", "Alle Klappen und Schutzkörbe, die Höhlung von Becher und Koffer, Schlösser, Scharniere und Füße."),
        "thinElements": T("Widened for the print: the top of the body from 25 to 38 mm, neck and mouthpiece from 13 to 30 mm, the strap from 6 to 22 mm, column and legs from 19 and 16 to 28 mm, the fork to 28 mm; the body pen of 0.2 mm carries them to the 0.2 mm print feature.", "Für den Druck verbreitert: das obere Korpusende von 25 auf 38 mm, S-Bogen und Mundstück von 13 auf 30 mm, der Gurt von 6 auf 22 mm, Säule und Beine von 19 und 16 auf 28 mm, die Gabel auf 28 mm; der Körperstift von 0,2 mm trägt sie auf das Druckmerkmal von 0,2 mm."),
        "hatching": T("None.", "Keine."),
        "styles": T("Case 0.12 to 0.14, stand 0.18 to 0.2, strap 0.2, brass 0.74, neck 0.6; one body pen of 0.2 mm.", "Koffer 0,12 bis 0,14, Ständer 0,18 bis 0,2, Gurt 0,2, Messing 0,74, S-Bogen 0,6; ein Körperstift von 0,2 mm."),
        "overlays": T("The J carries lacquered brass, worn brass and keys, the neck the mouthpiece, cradle and fork the pads, the base the shell with the lining, the handle the hardware.", "Das J trägt lackiertes Messing, abgegriffenes Messing und Klappen, der S-Bogen das Mundstück, Auflage und Gabel die Polster, das Unterteil die Schale mit dem Futter, der Griff die Beschläge."),
    },
}
INTERIOR = {"bed-pad", "bed-block", "bed-saddle", "lid-pad", "lid-lining"}
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}


def paint_group(p, view):
    """🎨️ Paint group of a part in a view: what lies inside the case is painted before its shell in the elevations."""
    if view == "plan":
        return 0 if (not p.solid3d and p.id in ("base-wall", "lid-wall", "lid-lining")) else 1
    return 0 if p.id in INTERIOR else 1


def representation(s):
    """🗺️ One authored representation: the solid-placed shapes in elevation, front and plan, each view painted farthest first by the rest-pose nearness of the part, with the strokes that belong to one view only."""
    plist = [p for p in parts(s) + strokes(s) if p.draw]
    fr = frames({})
    geometry = {}
    for view, near in NEARNESS.items():
        shown = [p for p in plist if p.views is None or view in p.views]

        def key(k):
            q = [near(world(fr, shown[k].bone, x)) for x in part_points(shown[k])]
            return (paint_group(shown[k], view), sum(q) / len(q) + (0.0005 if shown[k].role == "texture" else 0.0), k)
        shapes = []
        for rank, k in enumerate(sorted(range(len(shown)), key=key)):
            sh = shown[k].shape(2.0 + rank * 0.01)
            if shown[k].role == "texture":
                sh["filled"] = False
            shapes.append(sh)
        geometry[view] = shapes
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": [], "geometry": geometry, "decisions": REP_DECISIONS[s]}


def strokes(s):
    """✍️ The inner line work that belongs to one view only, drawn by hand at 1:50: the lid seam and the rib of the key posts in the side elevation, the seam of the case end and the inner lip of the bell in the front elevation, the two pressed ribs of the lid and the inner lip of the bell in the plan; chips of the stand's powder coating at column, hub and yoke and a rust spot on each latch."""
    if s != 50:
        return []
    tex = {"role": "texture", "tone": 0.4, "flags": {"texture": True}, "solid3d": False}
    rib = [(0.110, -rb(0.110) + 0.003), (0.460, -rb(0.460) + 0.003), (0.460, -rb(0.460) + 0.0055), (0.110, -rb(0.110) + 0.0055)]
    oval = [(0.262 + 0.030 * math.cos(TAU * k / 16), 0.016 * math.sin(TAU * k / 16)) for k in range(16)]
    P = [cbox("seam-front", (CX0 + 0.045, H_BASE - 0.0006, CZ0 - 0.0003), (CX1 - 0.060, H_BASE + 0.0006, CZ0), material="tolex-worn", views=("elevation",), **tex),
         plate_w("post-rib", "sax", rib, -0.012, -0.0115, material="brass-lacquer", views=("elevation",), **tex),
         plate_w("bell-engraving", "bell", oval, -0.050, -0.0495, material="brass-lacquer", views=("elevation",), **tex),
         cbox("seam-end", (CX1 - 0.0003, H_BASE - 0.0006, CZ0 + 0.060), (CX1, H_BASE + 0.0006, CZ1 - 0.095), material="tolex-worn", views=("front",), **tex),
         P2("bell-lip", "bell", "brass-lacquer", "ru", {"profile": [(BELL_LEN + 0.0024, 0.0545), (BELL_LEN + 0.0028, 0.0545)]}, views=("front", "plan"), **tex)]
    chip = {"material": "steel-black", "region": "stand-steel", **tex}
    spot = {"material": "nickel-steel", "region": "case-hardware", **tex}
    P += [plate_w("chip-column", "stand", [(-0.004, YOKE_Y - 0.030), (0.003, YOKE_Y - 0.027), (0.006, YOKE_Y - 0.036), (0.001, YOKE_Y - 0.043), (-0.005, YOKE_Y - 0.039)], -0.0100, -0.0096, views=("elevation",), **chip),
          plate_w("chip-hub", "stand", [(-0.009, 0.112), (0.001, 0.115), (0.007, 0.108), (0.000, 0.103), (-0.007, 0.105)], -0.0166, -0.0161, views=("elevation",), **chip),
          P2("chip-yoke", "stand", chip["material"], "pv", {"profile": [(-0.004, -0.050), (0.003, -0.052), (0.005, -0.043), (0.000, -0.038), (-0.005, -0.042)], "v0": YOKE_Y + 0.0071, "v1": YOKE_Y + 0.0075}, views=("plan",), **{k: v for k, v in chip.items() if k != "material"}),
          cbox("rust-latch-1", (CASE_MID_X - 0.200, H_BASE - 0.018, CZ0 - 0.0054), (CASE_MID_X - 0.190, H_BASE - 0.010, CZ0 - 0.005), views=("elevation",), **spot),
          cbox("rust-latch-2", (CASE_MID_X + 0.194, H_BASE + 0.004, CZ0 - 0.0054), (CASE_MID_X + 0.204, H_BASE + 0.012, CZ0 - 0.005), views=("elevation",), **spot)]
    for i, sg in enumerate((-1, 1)):
        P.append(lbox(f"lid-rib-{i + 1}", (CX0 + 0.110, H_TOP, MID_Z + sg * 0.075 - 0.003), (CX1 - 0.150, H_TOP + 0.0003, MID_Z + sg * 0.075 + 0.003), material="tolex-worn", views=("plan",), **tex))
    return P


# ---------------------------------------------------------------- rig masses and sections
def tube_section(r, t, material, en, de):
    """⭕️ Section properties of a thin round tube."""
    return {"areaM2": float(f"{TAU * r * t:.4e}"), "secondMomentM4": float(f"{math.pi * r ** 3 * t:.4e}"), "extremeFibreM": r6(r), "material": material, "title": T(en, de)}


def finish_rig():
    """🩻️ Masses, sections and lengths into the rig."""
    by = {b["id"]: b for b in RIG_BONES}
    for bid, (m, c) in MASS.items():
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": "wood-handbook-2010" if bid in ("case", "lid") else "sax-catalogues"}
    for bid, h, en, de in (("case", H_BASE, "Open box section 293 x 95 mm of 6 mm plywood", "Offener Kastenquerschnitt 293 x 95 mm aus 6-mm-Sperrholz"), ("lid", LID_H, "Tray section 293 x 63 mm of 6 mm plywood", "Schalenquerschnitt 293 x 63 mm aus 6-mm-Sperrholz")):
        w = CASE_W
        by[bid]["section"] = {"areaM2": r6(w * h - (w - 2 * SHELL) * (h - SHELL)), "secondMomentM4": float(f"{(w * h ** 3 - (w - 2 * SHELL) * (h - SHELL) ** 3) / 12:.4e}"), "extremeFibreM": r6(h / 2), "material": "case-ply-tolex", "title": T(en, de)}
    by["sax"]["section"] = tube_section(rb(0.25), WALL, "brass-lacquer", "Body tube at mid height, 43 mm brass tube of 0.65 mm wall", "Korpusrohr auf halber Höhe, 43-mm-Messingrohr mit 0,65 mm Wand")
    by["bell"]["section"] = tube_section(rbell(0.12), WALL, "brass-lacquer", "Bell below the flare, 78 mm brass tube of 0.65 mm wall", "Becher unter der Ausladung, 78-mm-Messingrohr mit 0,65 mm Wand")
    by["neck"]["section"] = tube_section(neck_r(0.08), WALL, "brass-lacquer", "Neck at mid length, 19 mm brass tube of 0.65 mm wall", "S-Bogen auf halber Länge, 19-mm-Messingrohr mit 0,65 mm Wand")
    by["stand"]["section"] = tube_section(0.0095, TUBE_T, "steel-black", "Column, 19 mm steel tube of 1.2 mm wall", "Säule, 19-mm-Stahlrohr mit 1,2 mm Wand")
    by["strap"]["section"] = {"areaM2": float(f"{2 * math.pi * 0.003 ** 2:.4e}"), "secondMomentM4": float(f"{2 * math.pi / 4 * 0.003 ** 4:.4e}"), "extremeFibreM": 0.003, "material": "nylon-strap", "title": T("Two polyamide cords of 6 mm", "Zwei Polyamidkordeln von 6 mm")}


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T("Stored and packed, the asset rests on the three rubber feet of the stand and on the case bottom; on the stand the bow sits in the cradle, which carries the weight of the saxophone, and the bell leans into the yoke, which keeps it from tipping. Carried, the hand round the case handle is a pin and the case hangs rolled so that its centre of mass lies under it, while the stand stays on the floor. Played, the strap round the nape carries the saxophone (pin) and the right thumb under the hook pushes it forward (roller); the embouchure holds the mouthpiece with 5 N, the left thumb steadies with 3 N and up to six fingers press 1.5 N on the pearls.", "Gelagert und eingepackt ruht das Asset auf den drei Gummifüßen des Ständers und auf dem Kofferboden; auf dem Ständer sitzt das Knie in der Auflage, die das Gewicht des Saxophons trägt, und der Becher lehnt in der Gabel, die es am Kippen hindert. Getragen ist die Hand um den Koffergriff ein Gelenk, und der Koffer hängt so gerollt, dass sein Schwerpunkt darunter liegt, während der Ständer am Boden bleibt. Gespielt trägt der Gurt um den Nacken das Saxophon (Gelenk), und der rechte Daumen unter dem Haken drückt es nach vorn (Rollenlager); der Ansatz hält das Mundstück mit 5 N, der linke Daumen stützt mit 3 N, und bis zu sechs Finger drücken mit 1,5 N auf die Perlen."),
        T("The solver treats the asset as one rigid body, so the split between the supports follows its equal-stiffness assumption, not the separate bodies of stand, case and instrument. Masses are sections times length times density: brass tubes of 0.65 mm (8530 kg/m3) for body, bow, bell and neck, the drawn key cups and plates as lumps, and the rest of the keywork (rods, posts, pads, springs, ribs and solder) as one mass on the lower hinge rod so that the saxophone weighs 2.45 kg; steel tubes of 1.2 mm for the stand; 6 mm tolex-covered plywood (600 kg/m3), foam of 45 kg/m3 and sheet-metal hardware for the case.", "Der Löser behandelt das Asset als einen starren Körper, daher folgt die Aufteilung zwischen den Auflagern seiner Annahme gleicher Steifigkeit, nicht den getrennten Körpern von Ständer, Koffer und Instrument. Massen sind Querschnitt mal Länge mal Dichte: Messingrohre von 0,65 mm (8530 kg/m3) für Korpus, Knie, Becher und S-Bogen, die gezeichneten Klappendeckel und Platten als Punktmassen und der Rest der Mechanik (Achsen, Böckchen, Polster, Federn, Rippen und Lot) als eine Masse auf der unteren Achse, so dass das Saxophon 2,45 kg wiegt; Stahlrohre von 1,2 mm für den Ständer; 6-mm-Sperrholz mit Tolex (600 kg/m3), Schaum von 45 kg/m3 und Blechbeschläge für den Koffer."),
    ],
    "clinical": False,
}


def build(areas):
    """🏁️ Assembles and writes the document."""
    finish_rig()
    (bx, by_, bz) = bounds(P50, {})
    fr = frames({})
    top = world(fr, "mouthpiece", (MP_LEN, 0, 0))
    asset = {
        "id": "used-saxophone",
        "category": "objects",
        "title": T("Used Alto Saxophone", "Gebrauchtes Altsaxophon"),
        "summary": T(
            f"A second-hand alto saxophone in E flat as a used-instrument dealer or the depot of a band offers it, overhauled and ready to play again: a conical body tube, bow and 123 mm bell of yellow brass, 0.60 m high without the neck and 0.70 m with neck and ebonite mouthpiece, nickel-plated keys with pearl touches; the gold lacquer hazed and worn through to tarnished brass round the thumb hook, on the bell where the hand rests and under the bow. It stands on a black folding steel stand with a padded bow cradle and bell yoke, its neck strap hanging from the strap ring; beside it lies the contoured plywood case of {CASE_LEN:.2f} x {CASE_W:.2f} x {H_TOP:.2f} m with black tolex, scuffed along the bottom edge and with the ghost of a peeled sticker on the lid. {M_TOTAL:.2f} kg together, the saxophone {M_SAX:.2f} kg. Poses: on the stand, laid in the open case, carried in the case, played standing on the strap.",
            f"Ein gebrauchtes Altsaxophon in Es, wie es ein Gebrauchtinstrumentenhandel oder das Lager einer Blaskapelle anbietet, überholt und wieder spielbereit: konisches Korpusrohr, Knie und 123-mm-Schallbecher aus Gelbmessing, 0,60 m hoch ohne S-Bogen und 0,70 m mit S-Bogen und Ebonitmundstück, vernickelte Klappen mit Perlmuttauflagen; der Goldlack eingetrübt und um den Daumenhaken, am Becher, wo die Hand liegt, und unter dem Knie bis aufs angelaufene Messing durchgegriffen. Es steht auf einem schwarzen Klappständer aus Stahl mit gepolsterter Knieauflage und Bechergabel, der Tragegurt hängt am Gurtring; daneben liegt der Formkoffer aus Sperrholz von {format(CASE_LEN, '.2f').replace('.', ',')} x {format(CASE_W, '.2f').replace('.', ',')} x {format(H_TOP, '.2f').replace('.', ',')} m mit schwarzem Tolex, an der Bodenkante verschrammt und mit dem Schatten eines abgezogenen Aufklebers auf dem Deckel. Zusammen {format(M_TOTAL, '.2f').replace('.', ',')} kg, das Saxophon {format(M_SAX, '.2f').replace('.', ',')} kg. Posen: auf dem Ständer, im offenen Koffer liegend, im Koffer getragen, im Stehen am Gurt gespielt."),
        "tags": TAGS,
        "provenance": with_source_statement({"author": "Semio staffage instrument authors (used and reclaimed completion, row 39)", "method": "handcrafted", "created": "2026-12-24", "references": REFS,
                       "notes": T(
                           f"Alto saxophone (Hornbostel-Sachs 422.212) in E flat; body tube 0.50 m from 60 to 25 mm, bow of 52 mm centre radius, bell 0.325 m long to a 123 mm rim and tilted 8 degrees, neck 0.17 m bent 80 degrees, mouthpiece 94 mm; brass wall 0.65 mm; {M_SAX:.2f} kg with {KEYWORK_KG:.2f} kg of keywork that is not drawn. Stand {M_STAND:.2f} kg of 1.2 mm steel tube, case {M_CASE:.2f} kg of 6 mm tolex-covered plywood. All dimensions and masses are catalogue-typical estimates (authored-estimate), no instrument was measured. Traces of use: lacquer worn to bare brass round the thumb hook, on the bell and under the bow, hazed lacquer, dulled nickel plating, yellowed pearls, a faded mouthpiece, compressed stand pads, chipped powder coating, a scuffed case edge, a sticker ghost and dulled latches.",
                           f"Altsaxophon (Hornbostel-Sachs 422.212) in Es; Korpusrohr 0,50 m von 60 auf 25 mm, Knie mit 52 mm Mittenradius, Becher 0,325 m lang bis zum 123-mm-Rand und 8 Grad geneigt, S-Bogen 0,17 m, um 80 Grad gebogen, Mundstück 94 mm; Messingwand 0,65 mm; {format(M_SAX, '.2f').replace('.', ',')} kg mit {format(KEYWORK_KG, '.2f').replace('.', ',')} kg nicht gezeichneter Mechanik. Ständer {format(M_STAND, '.2f').replace('.', ',')} kg aus 1,2-mm-Stahlrohr, Koffer {format(M_CASE, '.2f').replace('.', ',')} kg aus 6-mm-Sperrholz mit Tolex. Alle Maße und Massen sind katalogtypische Schätzungen (authored-estimate), kein Instrument wurde vermessen. Gebrauchsspuren: Lack um den Daumenhaken, am Becher und unter dem Knie bis aufs blanke Messing abgegriffen, eingetrübter Lack, stumpfe Vernickelung, vergilbte Perlen, ein verblasstes Mundstück, eingedrückte Ständerpolster, abgeplatzte Pulverbeschichtung, eine verschrammte Kofferkante, ein Aufkleberschatten und stumpfe Schlösser.")}),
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
        "presentation": {"defaultPose": "stored", "defaultClip": "keys", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] masses { {b: round(m, 4) for b, (m, _) in MASS.items()} }")
    print(f"[DEBUG] total {M_TOTAL:.3f} sax {M_SAX:.3f} keywork lump {KEYWORK_KG:.3f} case {M_CASE:.3f} stand {M_STAND:.3f}; carry twist {CARRY_TWIST} com {[round(c, 3) for c in CCOM]}")
    print(f"[DEBUG] sax at {[round(c, 4) for c in SAX_AT]} yoke {YOKE_X:.4f} {YOKE_Y:.4f} cradle {CRADLE_X:.4f} case x {CX0:.3f}..{CX1:.3f} z {CZ0:.3f}..{CZ1:.3f} bed {[round(c, 3) for c in BED]}")
    for name, pose in (("stored", {}), ("packed", PACKED), ("carried", CARRIED), ("played", PLAYED)):
        f2 = frames(pose)
        print(f"[DEBUG] bounds {name} {[[round(c, 3) for c in b] for b in bounds(P50, pose)]} tip {[round(c, 3) for c in world(f2, 'mouthpiece', (MP_LEN, 0, 0))]} nape {[round(c, 3) for c in world(f2, 'strap', (STRAP_LEN, 0, 0))]} sax {[round(c, 3) for c in f2['sax'][0]]}")
    print(f"[DEBUG] carry keys {[(k['bones']['sax']['angleDeg'], k['bones']['sax']['abductionDeg'], k['bones']['sax']['twistDeg']) for k in CARRY_KEYS]}")
    print(f"[DEBUG] packed offsets sax {PACKED['sax']} strap {PACKED['strap']} played strap {STRAP_PLAY:.2f}")
    for s in (50, 100, 200, 500):
        print(f"[DEBUG] 1:{s} parts {len(parts(s))}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
