"""🎺️ Authoritative generator of the staffage asset `used-trombone`: every hand-chosen number of the used B flat tenor trombone with its dented bell, of its tripod stand and of its worn coffin case lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-trombone.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

Every physical part is defined once per scale in the rest frame of its bone (u along the bone, v its normal, w lateral) and written twice: as a 3D solid of the `volumes` lists and as a 2D shape with a `solid` placement of the same profile, so the three views and the model agree in every pose and clip instant. Each scale has its own hand-drawn part list. The helper functions (frames, shape and solid constructors) are taken from the generator of the sibling `used-french-horn`; the geometry is this asset's own.

@see ../../brief.md
@see ../../../../../🌙️11/☀️22/USED-MUSICAL-INSTRUMENTS-STAFFAGE-COLLECTION/brief.md
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md
"""
import json
import math
import sys
from pathlib import Path

RHO_BRASS = 8530.0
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


def band(path):
    """🎗️ The closed outline of a tube of varying radius along a polyline of (a, b, r) points: left offsets forward, right offsets back."""
    left, right = [], []
    n = len(path)
    for i in range(n):
        a, b, r = path[i]
        if i == 0:
            da, db = path[1][0] - a, path[1][1] - b
        elif i == n - 1:
            da, db = a - path[i - 1][0], b - path[i - 1][1]
        else:
            ta = (a - path[i - 1][0], b - path[i - 1][1])
            tb = (path[i + 1][0] - a, path[i + 1][1] - b)
            la, lb = math.hypot(*ta), math.hypot(*tb)
            da, db = ta[0] / la + tb[0] / lb, ta[1] / la + tb[1] / lb
        ln = math.hypot(da, db)
        nx, ny = -db / ln, da / ln
        left.append((a + nx * r, b + ny * r))
        right.append((a - nx * r, b - ny * r))
    return left + right[::-1]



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


def section_turns(path):
    """🧭️ The rotation of every section of a round tube along a planar (u, w, r) path: x stays on the bone axis v and y lies across the path, so that a tube that turns back on itself never twists between two sections."""
    out = []
    for i in range(len(path)):
        around = path[max(i - 1, 0):i + 2]
        steps = [(q[0] - p[0], q[1] - p[1]) for p, q in zip(around, around[1:])]
        du, dw = (sum(step[axis] / math.hypot(*step) for step in steps) for axis in (0, 1))
        half = math.atan2(dw, du) / 2
        c, k = math.cos(half) / 2, math.sin(half) / 2
        out.append([round(q, 9) for q in (c - k, c - k, c + k, c + k)])
    return out


class Part:
    """🧩️ One physical part of one scale on one bone: its 3D solid and its 2D `solid` shape with the same geometry.

    Kinds (bone-local metres): `box` lo/hi (u, v, w); `pv` an extrusion of a (u, w) profile along v from v0 to v1 (optional `holes`); `poly` a closed triangle mesh (see `Mesh`); `ru` a revolve about the bone axis u of an open (closed through the axis) or closed-loop profile (axial, radial), drawn with `outline` (default the profile closed to the axis); `tube` a loft of round sections along a path of (u, w, r) in the plane v = `v`, drawn as its band swept across v; `cap_v` a capsule along v at (u, w) from v0 to v1; `cap_u` a capsule along u at (v, w) from u0 to u1.
    With `zrest` (the rest lateral position of an unrotated bone's origin) a box or a `cap_u` is drawn as its (u, v) side swept laterally. `region` is one region id or a list of the regions a merged mass stands for.
    """

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, pen=None, draw=True, mass=0.0, com=None, extra=None, solid3d=True, zrest=None, order=0.0):
        self.id, self.bone, self.material, self.kind, self.geo = pid, bone, material, kind, geo
        self.regions = [region] if isinstance(region, str) else list(region or [])
        self.region = self.regions[0] if self.regions else None
        self.role, self.tone, self.flags, self.pen, self.draw = role, tone, flags or {}, pen, draw
        self.mass, self.com, self.extra, self.solid3d, self.zrest, self.order = mass, com, extra or {}, solid3d, zrest, order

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
            s = {"kind": "loft", "sections": [{"at": [r6(a), r6(g["v"]), r6(b)], "rx": r6(r), "ry": r6(r), **({"rotation": q} if len(g["path"]) > 2 else {})} for (a, b, r), q in zip(g["path"], section_turns(g["path"]))], "capStart": True, "capEnd": True}
        elif self.kind == "cap_v":
            s = {"kind": "capsule", "p0": [r6(g["u"]), r6(g["v0"]), r6(g["w"])], "p1": [r6(g["u"]), r6(g["v1"]), r6(g["w"])], "r0": r6(g["r"]), "r1": r6(g["r"])}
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
        """🖊️ The 2D shape of the part with its `solid` placement (the same in elevation, front and plan)."""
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




def box_mass(lo, hi, rho):
    """⚖️ Mass and centre of a solid box."""
    return abs((hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2])) * rho, tuple((a + b) / 2 for a, b in zip(lo, hi))


def tube_mass(path, wall, rho=RHO_BRASS, v=0.0):
    """🏋️ Mass and centre (u, v, w) of a thin-walled tube along a (u, w, r) path: section 2 pi r t times length times density."""
    m, ca, cb = 0.0, 0.0, 0.0
    for p, q in zip(path, path[1:]):
        dm = TAU * (p[2] + q[2]) / 2 * max(wall, 1e-9) * math.hypot(q[0] - p[0], q[1] - p[1]) * rho
        m += dm
        ca += dm * (p[0] + q[0]) / 2
        cb += dm * (p[1] + q[1]) / 2
    return m, (ca / m, v, cb / m)


def revolve_area(profile):
    """🥁️ Lateral surface of a revolve profile polyline (Pappus)."""
    return sum(TAU * (r0 + r1) / 2 * math.hypot(a1 - a0, r1 - r0) for (a0, r0), (a1, r1) in zip(profile, profile[1:]))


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
    """🪡️ A unit vector."""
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



class Mesh(Part):
    """🕸️ A part whose 3D solid is a closed triangle mesh in the bone frame and whose 2D shape is the revolved outline (axial, radial) it was bent from."""

    def solid(self):
        """🔺️ The polyhedron solid of the mesh."""
        g = self.geo
        out = {"id": self.id, "kind": "polyhedron", "vertices": [[r6(c) for c in p] for p in g["vertices"]], "triangles": [list(t) for t in g["triangles"]], "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out

    def shape(self, z):
        """🖍️ The revolved outline of the mesh as its 2D shape."""
        twin = Part(self.id, self.bone, self.material, "ru", {"profile": self.geo["outline"], "outline": self.geo["outline"]}, region=self.regions, role=self.role, tone=self.tone, pen=self.pen)
        return twin.shape(z)


class Patch(Mesh):
    """🩹️ A thin sheet bent over a mesh skin: a closed triangle mesh in 3D, drawn as the flat outline it covers."""

    def shape(self, z):
        """🖌️ The flat outline of the sheet as its 2D shape."""
        twin = Part(self.id, self.bone, self.material, "pv", {"profile": self.geo["profile"], "v0": self.geo["v0"], "v1": self.geo["v1"]}, region=self.regions, role=self.role, tone=self.tone, pen=self.pen)
        return twin.shape(z)


def route(segments, r0, r1=None):
    """🪈️ A tube centre line in the (u, w) plane of a bone from `("line", (u, w))` points and `("arc", (cu, cw), R, a0, a1, n)` arcs, tapering linearly along its length from radius r0 to r1, as (u, w, r) points."""
    out = []
    for seg in segments:
        new = [seg[1]] if seg[0] == "line" else arc(seg[1][0], seg[1][1], seg[2], seg[3], seg[4], seg[5])
        for p in new:
            if not out or math.hypot(out[-1][0] - p[0], out[-1][1] - p[1]) > 1e-7:
                out.append(p)
    total = sum(math.hypot(q[0] - p[0], q[1] - p[1]) for p, q in zip(out, out[1:]))
    r1 = r0 if r1 is None else r1
    res, s = [], 0.0
    for i, p in enumerate(out):
        if i:
            s += math.hypot(p[0] - out[i - 1][0], p[1] - out[i - 1][1])
        res.append((p[0], p[1], r0 + (r1 - r0) * s / total))
    return res


def straight(a, b, r0, r1=None):
    """➖️ A straight tube centre line between two (u, w) points."""
    return route([("line", a), ("line", b)], r0, r1)


def moved(path, du, dw):
    """↔️ A path shifted into the frame of a bone whose origin lies at (du, dw) of the frame the path was drawn in."""
    return [(u - du, w - dw, r) for u, w, r in path]


def inset(poly, d):
    """🪟️ A convex polygon moved inwards by d (outwards for negative d): every edge is shifted along its normal and neighbours are intersected."""
    p = ccw(poly)
    n = len(p)
    lines = []
    for i in range(n):
        a, b = p[i], p[(i + 1) % n]
        ex, ey = b[0] - a[0], b[1] - a[1]
        ln = math.hypot(ex, ey)
        nx, ny = -ey / ln, ex / ln
        lines.append(((a[0] + nx * d, a[1] + ny * d), (ex, ey)))
    out = []
    for i in range(n):
        (p0, e0), (p1, e1) = lines[i - 1], lines[i]
        den = e0[0] * e1[1] - e0[1] * e1[0]
        t = ((p1[0] - p0[0]) * e1[1] - (p1[1] - p0[1]) * e1[0]) / den
        out.append((p0[0] + e0[0] * t, p0[1] + e0[1] * t))
    return out


def perimeter(poly):
    """🧵️ Length of a closed polygon."""
    return sum(math.hypot(poly[(i + 1) % len(poly)][0] - poly[i][0], poly[(i + 1) % len(poly)][1] - poly[i][1]) for i in range(len(poly)))


def tube_section(ro, t, material, en, de):
    """🛢️ Section properties of a round tube of outer radius ro and wall t."""
    ri = ro - t
    return {"areaM2": float(f"{math.pi * (ro ** 2 - ri ** 2):.4e}"), "secondMomentM4": float(f"{math.pi / 4 * (ro ** 4 - ri ** 4):.4e}"), "extremeFibreM": r6(ro), "material": material, "title": T(en, de)}


# ---------------------------------------------------------------- reference numbers (report table)
RHO_NS, RHO_PLY, RHO_FOAM, RHO_STEEL, RHO_RUBBER, RHO_ALU = 8700.0, 480.0, 45.0, 7850.0, 1150.0, 2700.0
WALL_SLIDE, WALL_NECK, WALL_BELL, WALL_STEEL = 0.0003, 0.0005, 0.0005, 0.0012
BORE = 0.0127
D, E = 0.098, 0.125
R_IN, R_OUT, R_BRACE = 0.00665, 0.00725, 0.0055
U_OUTER0, L_OUTER, U_INNER_END = 0.078, 0.672, 0.738
U_RIM, U_NECK, U_SLEEVE, U_FLARE = 0.275, -0.255, -0.185, 0.205
MP_LEN, MP_AT, MP_KG = 0.080, 0.020, 0.115
BELL_D = [(0.0, 0.1016), (0.004, 0.0960), (0.010, 0.0870), (0.018, 0.0770), (0.028, 0.0670), (0.040, 0.0575), (0.055, 0.0485), (0.070, 0.0420), (0.095, 0.0345), (0.130, 0.0278), (0.180, 0.0220), (0.250, 0.0172), (0.340, 0.0135), (0.460, 0.0105)]
MOUTHPIECE = [(0.0, 0.0055), (0.030, 0.0062), (0.045, 0.0075), (0.060, 0.0150), (0.074, 0.0195), (0.080, 0.0190)]
CUP = [(0.080, 0.0132), (0.077, 0.0126), (0.068, 0.0112), (0.060, 0.0076), (0.056, 0.0030)]
DENT_AZ, DENT_HALF, DENT_D0, DENT_D1, DENT_DEPTH, DENT_AT = 125.0, 28.0, 0.006, 0.058, 0.009, 0.032
TUBE_M = 2.70
POSITIONS = [TUBE_M * (2 ** (n / 12) - 1) / 2 for n in range(7)]
SLIDE_MAX = 0.60
FITTINGS_KG = 0.12

H_RIM = 0.582
STAND_Z = -0.220
ORIGIN = (E, H_RIM + U_RIM, STAND_Z)
HUB_Y, HUB_R, FOOT_R, FOOT_RADIUS, FOOT_Y = 0.170, 0.018, 0.0105, 0.270, 0.0089
LEG_DROP = HUB_Y - FOOT_Y
LEG_LEN = math.hypot(FOOT_RADIUS - HUB_R, LEG_DROP)
LEG_ALPHA = math.atan2(LEG_DROP, FOOT_RADIUS - HUB_R)
LEG_AZ = (-90.0, 30.0, 150.0)
MAST_TOP = 0.500
CONE = [(0.140, 0.0180), (0.150, 0.0420), (0.182, 0.0326), (0.200, 0.0170), (0.318, 0.0140), (0.322, 0.0090)]

CASE_AT = (-0.360, 0.0, 0.310)
CASE_L, CASE_HW, SHELL = 0.900, 0.140, 0.006
CASE_Y0, CASE_SPLIT, CASE_TOP = 0.010, 0.150, 0.250
OUT = [(0.025, -0.140), (0.0, -0.115), (0.0, 0.115), (0.025, 0.140), (0.600, 0.140), (0.900, 0.100), (0.900, -0.100), (0.600, -0.140)]
INN = inset(OUT, SHELL)
HINGE = (0.025, CASE_SPLIT, CASE_HW)
LID_OPEN = 100.0
LIPS = (-0.620, 1.500)
PLAY_TILT = 12.0
CARRY_GRIP = (0.550, 0.950)
CARRY_TILT = 20.0
LIFT_CLEAR = 0.270
LIP_N, HAND_N, GRIP_N = 15.0, 3.0, 2.0


def bell_r(u):
    """📈️ Outer radius of the bell at the station u of the bell axis, read from the hand-drawn flare table by its distance from the rim."""
    d = U_RIM - u
    for (d0, r0), (d1, r1) in zip(BELL_D, BELL_D[1:]):
        if d0 <= d <= d1:
            return r0 + (r1 - r0) * (d - d0) / (d1 - d0)
    return BELL_D[-1][1] if d > BELL_D[-1][0] else BELL_D[0][1]


def bell_profile(d_from, d_to):
    """📯️ The flare table between two distances from the rim as an (axial, radial) profile running towards the rim."""
    pts_ = [(d, r) for d, r in BELL_D if d_to - 1e-9 <= d <= d_from + 1e-9]
    return [(U_RIM - d, r) for d, r in reversed(pts_)]


def dent(d, theta_deg):
    """🔨️ Depth of the dent in the flare at the distance d from the rim and the azimuth theta: a shallow dish 52 mm long and 56 degrees wide, 9 mm deep at its centre."""
    dth = abs((theta_deg - DENT_AZ + 180.0) % 360.0 - 180.0)
    if dth >= DENT_HALF or not DENT_D0 < d < DENT_D1:
        return 0.0
    return DENT_DEPTH * math.sin(math.pi * (d - DENT_D0) / (DENT_D1 - DENT_D0)) ** 2 * math.cos(math.pi * dth / (2 * DENT_HALF)) ** 2


def flare_mesh(stations, m=48, wall=WALL_BELL):
    """🥣️ The last 70 mm of the bell as a closed thin shell with the dent pressed into it: outer and inner skin over the stations, closed by a ring at each end."""
    n = len(stations)
    verts = []
    for layer in (0.0, wall):
        for d in stations:
            for k in range(m):
                th = 360.0 * k / m
                r = bell_r(U_RIM - d) - dent(d, th) - layer
                verts.append((U_RIM - d, r * math.cos(math.radians(th)), r * math.sin(math.radians(th))))
    idx = lambda layer, i, k: layer * n * m + i * m + (k % m)
    tris = []
    for i in range(n - 1):
        for k in range(m):
            a, b, c, e = idx(0, i, k), idx(0, i, k + 1), idx(0, i + 1, k + 1), idx(0, i + 1, k)
            tris += [(a, b, c), (a, c, e)]
            a, b, c, e = idx(1, i, k), idx(1, i + 1, k), idx(1, i + 1, k + 1), idx(1, i, k + 1)
            tris += [(a, b, c), (a, c, e)]
    for k in range(m):
        o0, o1, i0, i1 = idx(0, 0, k), idx(0, 0, k + 1), idx(1, 0, k), idx(1, 0, k + 1)
        tris += [(o0, i0, i1), (o0, i1, o1)]
        o0, o1, i0, i1 = idx(0, n - 1, k), idx(0, n - 1, k + 1), idx(1, n - 1, k), idx(1, n - 1, k + 1)
        tris += [(o0, o1, i1), (o0, i1, i0)]
    edges = {}
    for t in tris:
        for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
            edges[(a, b)] = edges.get((a, b), 0) + 1
    assert all(v == 1 and (b, a) in edges for (a, b), v in edges.items()), "flare mesh is not a closed oriented surface"
    return verts, tris


def bruise_mesh(rows, low=0.0001, high=0.0006):
    """🟤️ The bare spot in the dent as a closed sheet on the outer skin of the flare, in the frame of the dent bone: `rows` are (distance from the rim, azimuths) on vertices of the flare mesh of the same scale, so that the sheet follows its facets."""
    top, index = [], []
    for d, azimuths in rows:
        index.append([len(top) + k for k in range(len(azimuths))])
        r = bell_r(U_RIM - d)
        top += [(U_RIM - d, (r - dent(d, th)) * math.cos(math.radians(th)), (r - dent(d, th)) * math.sin(math.radians(th))) for th in azimuths]
    local = [[sum(DENT_R[i][j] * (p[i] - DENT_O[i]) for i in range(3)) for j in range(3)] for p in top]
    n = len(local)
    verts = [(p[0], p[1] + lift, p[2]) for lift in (high, low) for p in local]
    skin = []
    for i, (row, following) in enumerate(zip(index, index[1:])):
        a, b, here, there = 0, 0, rows[i][1], rows[i + 1][1]
        while a < len(row) - 1 or b < len(following) - 1:
            if b < len(following) - 1 and (a == len(row) - 1 or there[b + 1] <= here[a + 1]):
                skin.append((row[a], following[b + 1], following[b]))
                b += 1
            else:
                skin.append((row[a], row[a + 1], following[b]))
                a += 1
    edges = {(t[k], t[(k + 1) % 3]) for t in skin for k in range(3)}
    tris = skin + [(a + n, c + n, b + n) for a, b, c in skin]
    for a, b in sorted(e for e in edges if (e[1], e[0]) not in edges):
        tris += [(b, a, a + n), (b, a + n, b + n)]
    return verts, tris


def box(pid, bone_id, material, lo, hi, zrest=None, rho=0.0, **kw):
    """📦️ A box part with its mass from its volume."""
    m, c = box_mass(lo, hi, rho)
    m = kw.pop("mass", m)
    return Part(pid, bone_id, material, "box", {"lo": lo, "hi": hi}, zrest=zrest, mass=m, com=c, **kw)


def tube(pid, bone_id, path, material="brass-lacquer", region="trombone-brass", tone=0.72, wall=WALL_NECK, rho=RHO_BRASS, extra_kg=0.0, v=0.0, **kw):
    """🎷️ A round tube part along a path of its bone's (u, w) plane with its thin-wall mass."""
    m, c = tube_mass(path, wall, rho, v)
    return Part(pid, bone_id, material, "tube", {"path": path, "v": v}, region=region, tone=tone, mass=m + extra_kg, com=c, **kw)


def turned(pid, bone_id, material, profile, region, tone, mass=0.0, outline=None, **kw):
    """🏺️ A turned part: a revolve about the axis of its bone."""
    geo = {"profile": profile}
    if outline:
        geo["outline"] = outline
    us = [a for a, _ in profile]
    return Part(pid, bone_id, material, "ru", geo, region=region, tone=tone, mass=mass, com=((min(us) + max(us)) / 2, 0, 0), **kw)


NS = {"material": "nickel-silver", "region": "slide-nickel", "tone": 0.84, "rho": RHO_NS}
HW_KW_REST = {"region": "case-hardware", "role": "detail", "tone": 0.7}
CZ = CASE_AT[2]
LATCH_U = (0.110, 0.540)
HINGE_U = (0.130, 0.500)
HANDLE_U = (0.330, 0.450)
FEET = [(0.060, -0.095), (0.060, 0.095), (0.840, -0.075), (0.840, 0.075)]


def lid_poly(points):
    """🗃️ A plan polygon of the case in the (u, w) plane of the lid bone on the hinge axis."""
    return [(u - HINGE[0], w - HINGE[2]) for u, w in points]


def ring(pid, bone_id, material, outer, hole, v0, v1, mass=0.0, com=None, **kw):
    """💍️ A hollow extrusion between an outer and an inner plan outline: the ring as one solid, and one drawn prism per straight wall, so that every view sees closed walls and the plan the hollow."""
    out = [Part(pid, bone_id, material, "pv", {"profile": outer, "holes": [hole], "v0": v0, "v1": v1}, draw=False, mass=mass, com=com, **kw)]
    a, b = ccw(outer), ccw(hole)
    for i in range(len(a)):
        j = (i + 1) % len(a)
        out.append(Part(f"{pid}-{i + 1}", bone_id, material, "pv", {"profile": [a[i], a[j], b[j], b[i]], "v0": v0, "v1": v1}, solid3d=False, **kw))
    return out


def tube_steel_kg(length, r):
    """🔩️ Mass of a steel tube of 1.2 mm wall."""
    return TAU * r * WALL_STEEL * length * RHO_STEEL


# ---------------------------------------------------------------- the stand, one hand-drawn list per scale
def stand_50():
    """🗼️ The trombone stand at 1:50: hub, mast, clamp with its wing screw, telescopic peg tube, the rubber bell cone and three tubular legs with rubber feet."""
    P = []
    P.append(turned("peg-tube", "stand-peg", "steel-black", [(-0.180, 0.0095), (0.145, 0.0095)], "stand-steel", 0.2, mass=tube_steel_kg(0.325, 0.0095), order=-2.0))
    P.append(turned("bell-cone", "stand-peg", "rubber-felt", CONE, "stand-padding", 0.3, mass=0.14, order=-2.0))
    P.append(turned("hub", "stand", "steel-black", [(0.150, 0.0210), (0.195, 0.0210)], "stand-steel", 0.14, mass=0.12))
    P.append(turned("mast", "stand", "steel-black", [(0.195, 0.0125), (MAST_TOP - 0.015, 0.0125)], "stand-steel", 0.16, mass=tube_steel_kg(0.35, 0.0125)))
    P.append(turned("clamp", "stand", "steel-black", [(MAST_TOP - 0.015, 0.0170), (MAST_TOP + 0.015, 0.0170)], "stand-steel", 0.12, mass=0.05, role="detail"))
    P.append(Part("clamp-screw", "stand", "steel-black", "cap_v", {"u": MAST_TOP, "w": 0.0, "v0": 0.016, "v1": 0.042, "r": 0.0055}, region="stand-steel", role="detail", tone=0.1, mass=0.02, com=(MAST_TOP, 0.03, 0)))
    for i in range(3):
        P.append(turned(f"leg-{i + 1}", f"leg-{i + 1}", "steel-black", [(0.0, 0.0080), (LEG_LEN - 0.020, 0.0080)], "stand-steel", 0.16, mass=tube_steel_kg(LEG_LEN, 0.008)))
        P.append(turned(f"foot-{i + 1}", f"leg-{i + 1}", "rubber-felt", [(LEG_LEN - 0.030, FOOT_R), (LEG_LEN, FOOT_R)], "stand-padding", 0.3, mass=0.012, role="detail"))
    return P


def stand_100():
    """🗽️ The stand at 1:100 (15 mm): hub and mast one turned post, the peg tube with its cone, three legs with their feet in one tube each."""
    P = []
    P.append(turned("peg-tube", "stand-peg", "steel-black", [(-0.150, 0.0100), (0.150, 0.0100)], "stand-steel", 0.2, mass=0.18, order=-2.0))
    P.append(turned("bell-cone", "stand-peg", "rubber-felt", [(0.138, 0.0190), (0.150, 0.0415), (0.182, 0.0322), (0.200, 0.0160), (0.320, 0.0140)], "stand-padding", 0.28, mass=0.14, order=-2.0))
    P.append(turned("mast", "stand", "steel-black", [(0.150, 0.0210), (0.195, 0.0210), (0.195, 0.0130), (MAST_TOP - 0.015, 0.0130), (MAST_TOP - 0.015, 0.0180), (MAST_TOP + 0.015, 0.0180)], "stand-steel", 0.16, mass=0.44))
    for i in range(3):
        P.append(turned(f"leg-{i + 1}", f"leg-{i + 1}", "steel-black", [(0.0, 0.0085), (LEG_LEN - 0.030, 0.0085), (LEG_LEN - 0.030, FOOT_R), (LEG_LEN, FOOT_R)], ["stand-steel", "stand-padding"], 0.16, mass=0.153))
    return P


def stand_200():
    """🗿️ The stand at 1:200 (30 mm): one post from hub to cone and three legs of 20 mm."""
    P = []
    P.append(turned("post", "stand", "steel-black", [(0.150, 0.0220), (0.195, 0.0220), (0.195, 0.0150), (0.640, 0.0150)], "stand-steel", 0.16, mass=0.62, order=-2.0))
    P.append(turned("cone", "stand-peg", "rubber-felt", [(0.138, 0.0180), (0.150, 0.0406), (0.184, 0.0318), (0.210, 0.0150), (0.318, 0.0150)], "stand-padding", 0.28, mass=0.14, order=-2.0))
    for i in range(3):
        P.append(turned(f"leg-{i + 1}", f"leg-{i + 1}", "steel-black", [(0.0, 0.0100), (LEG_LEN, 0.0100)], ["stand-steel", "stand-padding"], 0.16, mass=0.153))
    return P


def stand_500():
    """🪧️ The stand at 1:500 (75 mm): a post widened to 40 mm with the cone as its head and three legs widened to 30 mm."""
    P = []
    P.append(turned("post", "stand", "steel-black", [(0.150, 0.0200), (0.640, 0.0200), (0.650, 0.0400), (0.690, 0.0320), (0.800, 0.0200)], ["stand-steel", "stand-padding"], 0.16, mass=0.76, order=-2.0))
    for i in range(3):
        P.append(turned(f"leg-{i + 1}", f"leg-{i + 1}", "steel-black", [(0.0, 0.0150), (LEG_LEN, 0.0150)], "stand-steel", 0.16, mass=0.153))
    return P


# ---------------------------------------------------------------- the case, one hand-drawn list per scale
def case_50():
    """🧳️ The coffin-shaped case at 1:50: bottom, wall ring, pad, two rests, closure band, latches, hinges, handle and feet on the case bone; rim ring, top, foam and the marks of use on the lid bone."""
    P = []
    a_out, a_in = abs(area2(OUT)), abs(area2(INN))
    pad = inset(OUT, SHELL + 0.0005)
    P.append(Part("case-bottom", "case", "case-ply-tolex", "pv", {"profile": OUT, "v0": CASE_Y0, "v1": CASE_Y0 + SHELL}, region="case-shell", tone=0.12, mass=a_out * SHELL * RHO_PLY, com=(0.44, CASE_Y0 + 0.003, 0), order=-3.0))
    P.append(Part("case-pad", "case", "foam-plush", "pv", {"profile": pad, "v0": CASE_Y0 + SHELL, "v1": CASE_Y0 + SHELL + 0.014}, region="case-lining", tone=0.36, mass=a_in * 0.014 * RHO_FOAM, com=(0.44, 0.023, 0), order=-3.0))
    P.append(box("rest-bell", "case", "foam-plush", (0.240, 0.030, -0.100), (0.270, 0.085, 0.100), zrest=CZ, rho=RHO_FOAM, region="case-lining", tone=0.4, order=-3.0))
    P.append(box("rest-slide", "case", "foam-plush", (0.660, 0.030, -0.085), (0.690, 0.075, 0.085), zrest=CZ, rho=RHO_FOAM, region="case-lining", tone=0.4, order=-3.0))
    P += ring("case-walls", "case", "case-ply-tolex", OUT, INN, CASE_Y0 + SHELL, CASE_SPLIT, region="case-shell", tone=0.12, mass=(a_out - a_in) * (CASE_SPLIT - CASE_Y0 - SHELL) * RHO_PLY, com=(0.44, 0.083, 0))
    P += ring("closure-band", "case", "aluminium-dull", inset(OUT, -0.002), INN, CASE_SPLIT - 0.005, CASE_SPLIT + 0.005, region="case-hardware", role="detail", tone=0.66, mass=(perimeter(OUT) * 0.010 * 0.002) * RHO_ALU, com=(0.44, CASE_SPLIT, 0))
    for i, u in enumerate(LATCH_U):
        P.append(box(f"latch-{i + 1}", "case", "nickel-steel", (u - 0.020, CASE_SPLIT - 0.024, -CASE_HW - 0.006), (u + 0.020, CASE_SPLIT + 0.016, -CASE_HW + 0.001), zrest=CZ, mass=0.045, **HW_KW_REST))
    for i, u in enumerate(HINGE_U):
        P.append(box(f"hinge-{i + 1}", "case", "nickel-steel", (u - 0.025, CASE_SPLIT - 0.012, CASE_HW - 0.001), (u + 0.025, CASE_SPLIT + 0.012, CASE_HW + 0.005), zrest=CZ, mass=0.03, **HW_KW_REST))
    hw = -CASE_HW - 0.024
    P.append(Part("handle", "case", "handle-pvc", "cap_u", {"v": 0.100, "w": hw, "u0": HANDLE_U[0], "u1": HANDLE_U[1], "r": 0.009}, region="case-hardware", role="detail", tone=0.2, mass=0.06, com=(0.39, 0.100, hw), zrest=CZ))
    for i, u in enumerate(HANDLE_U):
        lo = (u - 0.002, 0.091, hw) if i == 0 else (u - 0.016, 0.091, hw)
        P.append(box(f"handle-post-{i + 1}", "case", "nickel-steel", lo, (lo[0] + 0.018, 0.109, -CASE_HW + 0.001), zrest=CZ, mass=0.02, **HW_KW_REST))
    for i, (u, w) in enumerate(FEET):
        P.append(box(f"case-foot-{i + 1}", "case", "rubber-felt", (u - 0.012, 0.0, w - 0.012), (u + 0.012, CASE_Y0, w + 0.012), zrest=CZ, mass=0.008, region="case-hardware", role="detail", tone=0.25))
    P.append(box("wall-tear", "case", "tolex-torn", (0.470, 0.040, -CASE_HW - 0.0004), (0.530, 0.085, -CASE_HW), zrest=CZ, region="case-shell", role="texture", tone=0.5, flags={"texture": True}, mass=0.0))
    P.append(box("end-scuff", "case", "tolex-torn", (0.050, CASE_Y0, -CASE_HW - 0.0004), (0.230, 0.040, -CASE_HW), zrest=CZ, region="case-shell", role="texture", tone=0.5, flags={"texture": True}, mass=0.0))
    lo_, li_ = lid_poly(OUT), lid_poly(INN)
    lh = CASE_TOP - CASE_SPLIT
    P.append(Part("lid-foam", "case-lid", "foam-plush", "pv", {"profile": lid_poly(pad), "v0": lh - SHELL - 0.022, "v1": lh - SHELL}, region="case-lining", tone=0.36, mass=a_in * 0.022 * RHO_FOAM, com=(0.415, lh - 0.017, -CASE_HW), order=-3.0))
    P += ring("lid-rim", "case-lid", "case-ply-tolex", lo_, li_, 0.0, lh - SHELL, region="case-shell", tone=0.13, mass=(a_out - a_in) * (lh - SHELL) * RHO_PLY, com=(0.415, lh / 2, -CASE_HW))
    P.append(Part("lid-top", "case-lid", "case-ply-tolex", "pv", {"profile": lo_, "v0": lh - SHELL, "v1": lh}, region="case-shell", tone=0.14, mass=a_out * SHELL * RHO_PLY, com=(0.415, lh - 0.003, -CASE_HW)))
    P.append(Part("sticker-ghost", "case-lid", "tolex-torn", "pv", {"profile": rect(0.300, 0.420, -0.190, -0.110), "v0": lh, "v1": lh + 0.0004}, region="case-shell", role="texture", tone=0.5, flags={"texture": True}))
    P.append(Part("lid-scuff", "case-lid", "tolex-torn", "pv", {"profile": [(0.600, -0.250), (0.800, -0.226), (0.840, -0.150), (0.700, -0.130), (0.610, -0.170)], "v0": lh, "v1": lh + 0.0004}, region="case-shell", role="texture", tone=0.5, flags={"texture": True}))
    return P


def case_100():
    """💼️ The case at 1:100 (15 mm): wall ring on a bottom with its pad, closure band, handle; lid ring, top and foam."""
    P = []
    a_out, a_in = abs(area2(OUT)), abs(area2(INN))
    lh = CASE_TOP - CASE_SPLIT
    P.append(Part("case-bottom", "case", "case-ply-tolex", "pv", {"profile": OUT, "v0": 0.0, "v1": 0.016}, region="case-shell", tone=0.12, mass=a_out * SHELL * RHO_PLY + 0.05, com=(0.44, 0.008, 0), order=-3.0))
    P.append(Part("case-pad", "case", "foam-plush", "pv", {"profile": inset(OUT, SHELL + 0.0005), "v0": 0.016, "v1": 0.031}, region="case-lining", tone=0.36, mass=a_in * 0.014 * RHO_FOAM, com=(0.44, 0.023, 0), order=-3.0))
    P += ring("case-walls", "case", "case-ply-tolex", OUT, INN, 0.016, CASE_SPLIT, region="case-shell", tone=0.12, mass=(a_out - a_in) * 0.134 * RHO_PLY + 0.10, com=(0.44, 0.09, 0))
    P += ring("closure-band", "case", "aluminium-dull", inset(OUT, -0.002), INN, CASE_SPLIT - 0.010, CASE_SPLIT + 0.010, region="case-hardware", tone=0.66, mass=0.16, com=(0.44, CASE_SPLIT, 0))
    P.append(Part("handle", "case", "handle-pvc", "cap_u", {"v": 0.100, "w": -CASE_HW - 0.020, "u0": HANDLE_U[0], "u1": HANDLE_U[1], "r": 0.010}, region="case-hardware", tone=0.2, mass=0.10, com=(0.39, 0.100, -CASE_HW - 0.02), zrest=CZ))
    P.append(box("handle-mount", "case", "nickel-steel", (HANDLE_U[0], 0.090, -CASE_HW - 0.022), (HANDLE_U[1], 0.110, -CASE_HW + 0.001), zrest=CZ, mass=0.13, region="case-hardware", tone=0.6))
    P.append(Part("lid-foam", "case-lid", "foam-plush", "pv", {"profile": lid_poly(inset(OUT, SHELL + 0.0005)), "v0": lh - SHELL - 0.022, "v1": lh - SHELL}, region="case-lining", tone=0.36, mass=a_in * 0.022 * RHO_FOAM, com=(0.415, lh - 0.017, -CASE_HW), order=-3.0))
    P += ring("lid-rim", "case-lid", "case-ply-tolex", lid_poly(OUT), lid_poly(INN), 0.0, lh - SHELL, region="case-shell", tone=0.13, mass=(a_out - a_in) * (lh - SHELL) * RHO_PLY, com=(0.415, lh / 2, -CASE_HW))
    P.append(Part("lid-top", "case-lid", "case-ply-tolex", "pv", {"profile": lid_poly(OUT), "v0": lh - SHELL, "v1": lh}, region="case-shell", tone=0.14, mass=a_out * SHELL * RHO_PLY, com=(0.415, lh - 0.003, -CASE_HW)))
    return P


def case_200():
    """👜️ The case at 1:200 (30 mm): a tray with a thick floor, a block handle and the lid as ring and slab."""
    P = []
    a_out, a_in = abs(area2(OUT)), abs(area2(INN))
    lh = CASE_TOP - CASE_SPLIT
    P.append(Part("case-floor", "case", "case-ply-tolex", "pv", {"profile": OUT, "v0": 0.0, "v1": 0.032}, region=["case-shell", "case-lining"], tone=0.12, mass=0.75, com=(0.44, 0.016, 0), order=-3.0))
    P += ring("case-walls", "case", "case-ply-tolex", OUT, INN, 0.032, CASE_SPLIT, region="case-shell", tone=0.12, mass=1.05, com=(0.44, 0.09, 0))
    P.append(box("handle", "case", "handle-pvc", (HANDLE_U[0], 0.085, -CASE_HW - 0.030), (HANDLE_U[1], 0.115, -CASE_HW + 0.001), zrest=CZ, mass=0.23, region="case-hardware", tone=0.2))
    P += ring("lid-rim", "case-lid", "case-ply-tolex", lid_poly(OUT), lid_poly(INN), 0.0, lh - 0.030, region="case-shell", tone=0.13, mass=0.55, com=(0.415, 0.035, -CASE_HW))
    P.append(Part("lid-top", "case-lid", "case-ply-tolex", "pv", {"profile": lid_poly(OUT), "v0": lh - 0.030, "v1": lh}, region=["case-shell", "case-lining"], tone=0.14, mass=0.85, com=(0.415, lh - 0.015, -CASE_HW)))
    return P


def case_500():
    """🧱️ The case at 1:500 (75 mm): the base as one filled block with a flat handle bar, the lid as one filled slab."""
    P = []
    lh = CASE_TOP - CASE_SPLIT
    P.append(Part("case-base", "case", "case-ply-tolex", "pv", {"profile": OUT, "v0": 0.0, "v1": CASE_SPLIT}, region=["case-shell", "case-lining"], tone=0.12, mass=1.80, com=(0.44, 0.075, 0)))
    P.append(box("handle", "case", "handle-pvc", (0.315, 0.084, -CASE_HW - 0.030), (0.465, 0.116, -CASE_HW + 0.001), zrest=CZ, mass=0.23, region="case-hardware", tone=0.15))
    P.append(Part("lid", "case-lid", "case-ply-tolex", "pv", {"profile": lid_poly(OUT), "v0": 0.0, "v1": lh}, region="case-shell", tone=0.14, mass=1.40, com=(0.415, lh / 2, -CASE_HW)))
    return P


# ---------------------------------------------------------------- the trombone, one hand-drawn list per scale
BOW_C = (L_OUTER, D / 2)
KEY_PHI = -60.0
KEY_AT = (BOW_C[0] + (D / 2 + 0.011) * math.cos(math.radians(KEY_PHI)), BOW_C[1] + (D / 2 + 0.011) * math.sin(math.radians(KEY_PHI)))
TUNE_C = (U_NECK, E / 2)
STEM_STATIONS = [0.070, 0.060, 0.050, 0.044, 0.038, 0.032, 0.026, 0.020, 0.013, 0.007, 0.003, 0.0]


def trombone_50():
    """🎶️ The trombone at 1:50 (7.5 mm): every tube, sleeve, brace and ferrule of the inner slide, the outer slide with bow, knob and water key, the gooseneck, the tuning slide and the spun bell with its dent, bead and wear, and the mouthpiece."""
    P = []
    for name, w in (("a", D), ("b", 0.0)):
        P.append(tube(f"inner-{name}", "slide", straight((U_OUTER0 - 0.004, w), (U_INNER_END, w), R_IN), material="chrome-nickel", region="slide-nickel", tone=0.9, wall=WALL_SLIDE, rho=RHO_NS, order=-1.0))
    P.append(tube("lock-nut", "slide", straight((-0.004, 0.0), (0.022, 0.0), 0.0115), wall=0.0015, extra_kg=0.0, **NS))
    P.append(tube("receiver", "slide", straight((-0.006, D), (0.022, D), 0.0085), wall=0.0010, **NS))
    for name, w in (("a", D), ("b", 0.0)):
        P.append(tube(f"barrel-{name}", "slide", straight((0.022, w), (U_OUTER0, w), 0.0095), wall=0.0008, **NS))
    P.append(tube("inner-brace", "slide", straight((0.050, 0.0090), (0.050, D - 0.0090), R_BRACE), wall=0.0008, **NS))
    P.append(turned("mouthpiece", "mouthpiece", "silver-plate", MOUTHPIECE + CUP, "mouthpiece", 0.92, mass=MP_KG, outline=half_outline(MOUTHPIECE)))
    for name, w in (("a", D), ("b", 0.0)):
        P.append(tube(f"outer-{name}", "outer-slide", straight((0.0, w), (L_OUTER, w), R_OUT), wall=WALL_SLIDE, **NS))
        P.append(tube(f"ferrule-{name}", "outer-slide", straight((L_OUTER - 0.017, w), (L_OUTER + 0.008, w), 0.0085), wall=0.0006, role="detail", **NS))
    P.append(tube("slide-bow", "outer-slide", route([("line", (L_OUTER, 0.0)), ("arc", BOW_C, D / 2, -90, 90, 14), ("line", (L_OUTER, D))], 0.0074), wall=0.0006))
    P.append(tube("grip-brace", "outer-slide", straight((0.022, R_OUT - 0.001), (0.022, D - R_OUT + 0.001), R_BRACE), wall=0.0008, **NS))
    tip = L_OUTER + D / 2 + 0.0074
    P.append(Part("slide-knob", "outer-slide", "brass-lacquer", "cap_u", {"v": 0.0, "w": D / 2, "u0": tip - 0.004, "u1": tip + 0.016, "r": 0.0065}, region="trombone-brass", role="detail", tone=0.66, mass=0.012, com=(tip + 0.006, 0, D / 2)))
    P.append(Part("key-lever", "water-key", "nickel-silver", "cap_u", {"v": 0.0, "w": 0.0, "u0": -0.018, "u1": 0.020, "r": 0.0022}, region="slide-nickel", role="detail", tone=0.88, mass=0.004, com=(0, 0, 0)))
    P.append(Part("key-cup", "water-key", "nickel-silver", "cap_v", {"u": 0.016, "w": 0.0, "v0": 0.0, "v1": 0.0062, "r": 0.0042}, region="slide-nickel", role="detail", tone=0.86, mass=0.003, com=(0.016, 0.003, 0)))
    P.append(Part("key-saddle", "water-key", "nickel-silver", "cap_v", {"u": 0.0, "w": 0.0, "v0": 0.0, "v1": 0.0050, "r": 0.0028}, region="slide-nickel", role="detail", tone=0.86, mass=0.002, com=(0, 0.002, 0)))
    P.append(tube("gooseneck", "bell-section", straight((0.0, 0.0), (U_NECK, 0.0), 0.0068, 0.0072), extra_kg=FITTINGS_KG))
    P.append(tube("bell-receiver", "bell-section", straight((-0.034, 0.0), (-0.002, 0.0), 0.0090), wall=0.0010, **NS))
    P.append(tube("tuning-sleeve-neck", "bell-section", straight((U_SLEEVE, 0.0), (U_NECK, 0.0), 0.0082), wall=0.0006, **NS))
    P.append(tube("tuning-sleeve-bell", "bell-section", straight((U_SLEEVE + 0.004, E), (U_NECK, E), 0.0112), wall=0.0006, **NS))
    for name, u in (("front", -0.030), ("rear", -0.165)):
        P.append(tube(f"brace-{name}", "bell-section", straight((u, 0.0060), (u, E - bell_r(u) + 0.001), R_BRACE), wall=0.0008, **NS))
    P.append(Part("neck-wear", "bell-section", "brass-worn", "tube", {"path": straight((-0.150, 0.0), (-0.060, 0.0), 0.0076), "v": 0.0}, region="worn-brass", role="texture", tone=0.5, flags={"texture": True}))
    crook = route([("line", (U_SLEEVE + 0.030, 0.0)), ("line", (U_NECK, 0.0)), ("arc", TUNE_C, E / 2, -90, -270, 16), ("line", (U_SLEEVE + 0.030, E))], 0.0070, 0.0098)
    P.append(tube("tuning-crook", "tuning-slide", moved(crook, *TUNE_C), wall=WALL_NECK * 1.6))
    half = math.sqrt((E / 2) ** 2 - 0.012 ** 2)
    P.append(tube("tuning-brace", "tuning-slide", straight((-0.012, -half + 0.005), (-0.012, half - 0.006), 0.0040), wall=0.0010, role="detail", **NS))
    stem = bell_profile(BELL_D[-1][0], 0.070)
    P.append(Part("bell-stem", "bell", "brass-lacquer", "ru", {"profile": shell_loop(stem, WALL_BELL), "outline": [(stem[0][0], 0.0)] + stem + [(stem[-1][0], 0.0)]}, region="trombone-brass", tone=0.78, mass=revolve_area(stem) * WALL_BELL * RHO_BRASS, com=(0.05, 0, 0)))
    verts, tris = flare_mesh(STEM_STATIONS)
    flare = bell_profile(0.070, 0.0)
    P.append(Mesh("bell-flare", "bell", "brass-lacquer", "poly", {"vertices": verts, "triangles": tris, "outline": [(flare[0][0], 0.0)] + flare + [(flare[-1][0], 0.0)]}, region="trombone-brass", tone=0.8, mass=revolve_area(flare) * WALL_BELL * RHO_BRASS, com=(0.25, 0, 0)))
    P.append(Part("bell-bead", "bell", "brass-lacquer", "ru", {"profile": torus(U_RIM + 0.0005, BELL_D[0][1], 0.0020, 10)}, region="trombone-brass", role="detail", tone=0.82, flags={"slender": True}, mass=TAU * BELL_D[0][1] * math.pi * 0.002 ** 2 * RHO_BRASS, com=(U_RIM, 0, 0)))
    band_pts = [(u, bell_r(u)) for u in (-0.075, -0.045, -0.015)]
    loop = [(a, r + 0.0009) for a, r in band_pts] + [(a, r + 0.0004) for a, r in reversed(band_pts)]
    P.append(Part("stem-wear", "bell", "brass-worn", "ru", {"profile": loop + [loop[0]], "outline": [(band_pts[0][0], 0.0)] + [(a, r + 0.0009) for a, r in band_pts] + [(band_pts[-1][0], 0.0)]}, region="worn-brass", role="texture", tone=0.5, flags={"texture": True}))
    P.append(Part("dent-mark", "bell-dent", "brass-lacquer", "pv", {"profile": [(0.026 * math.cos(TAU * k / 12), 0.030 * math.sin(TAU * k / 12)) for k in range(12)], "v0": -0.0060, "v1": -0.0050}, region="trombone-brass", role="texture", tone=0.6, flags={"texture": True}, solid3d=False))
    skin, facets = bruise_mesh([(0.044, (120.0, 127.5)), (0.038, (112.5, 120.0, 127.5, 135.0)), (0.032, (112.5, 120.0, 127.5, 135.0)), (0.026, (112.5, 120.0, 127.5, 135.0)), (0.020, (120.0, 127.5))])
    P.append(Patch("dent-bruise", "bell-dent", "brass-worn", "poly", {"vertices": skin, "triangles": facets, "profile": [(0.012 * math.cos(TAU * k / 10), 0.014 * math.sin(TAU * k / 10)) for k in range(10)], "v0": -DENT_DEPTH, "v1": -DENT_DEPTH + 0.0005}, region="trombone-brass", role="texture", tone=0.45, flags={"texture": True}))
    return P


def trombone_100():
    """🎵️ The trombone at 1:100 (15 mm): tubes drawn at 15 to 16 mm, sleeves and ferrules in their tubes, one brace each, the bell as one spun shell with the dent as a drawn mark."""
    P = []
    for name, w in (("a", D), ("b", 0.0)):
        P.append(tube(f"inner-{name}", "slide", straight((0.060, w), (U_INNER_END, w), 0.0075), material="chrome-nickel", region="slide-nickel", tone=0.9, wall=WALL_SLIDE, rho=RHO_NS, order=-1.0))
    for name, w, r in (("a", D, 0.0100), ("b", 0.0, 0.0115)):
        P.append(tube(f"sleeve-{name}", "slide", straight((-0.006, w), (U_OUTER0, w), r), wall=0.0009, extra_kg=0.02, **NS))
    P.append(tube("inner-brace", "slide", straight((0.046, 0.0080), (0.046, D - 0.0070), 0.0075), wall=0.0008, **NS))
    P.append(turned("mouthpiece", "mouthpiece", "silver-plate", [(0.016, 0.0075), (0.045, 0.0080), (0.062, 0.0160), (0.080, 0.0195), (0.080, 0.0130), (0.066, 0.0090)], "mouthpiece", 0.92, mass=MP_KG, outline=half_outline([(0.016, 0.0075), (0.045, 0.0080), (0.062, 0.0160), (0.080, 0.0195)])))
    loop = route([("line", (0.0, 0.0)), ("line", (L_OUTER, 0.0)), ("arc", BOW_C, D / 2, -90, 90, 8), ("line", (L_OUTER, D)), ("line", (0.0, D))], 0.0080)
    P.append(tube("outer-slide", "outer-slide", loop, wall=WALL_SLIDE * 1.2, extra_kg=0.03, **NS))
    P.append(tube("grip-brace", "outer-slide", straight((0.024, 0.006), (0.024, D - 0.006), 0.0075), wall=0.0008, **NS))
    P.append(tube("gooseneck", "bell-section", straight((0.0, 0.0), (U_NECK, 0.0), 0.0080), extra_kg=FITTINGS_KG + 0.05))
    P.append(Part("neck-wear", "bell-section", "brass-worn", "tube", {"path": straight((-0.150, 0.0), (-0.060, 0.0), 0.0086), "v": 0.0}, region="worn-brass", role="texture", tone=0.5, flags={"texture": True}))
    band_pts = [(-0.075, 0.0137), (-0.015, 0.0158)]
    loop = [(a, r + 0.0010) for a, r in band_pts] + [(a, r + 0.0004) for a, r in reversed(band_pts)]
    P.append(Part("stem-wear", "bell", "brass-worn", "ru", {"profile": loop + [loop[0]], "outline": [(-0.075, 0.0)] + [(a, r + 0.0010) for a, r in band_pts] + [(-0.015, 0.0)]}, region="worn-brass", role="texture", tone=0.5, flags={"texture": True}))
    P.append(tube("brace-front", "bell-section", straight((-0.030, 0.006), (-0.030, E - bell_r(-0.030) + 0.001), 0.0075), wall=0.0008, **NS))
    P.append(tube("brace-rear", "bell-section", straight((-0.165, 0.006), (-0.165, E - bell_r(-0.165) + 0.001), 0.0075), wall=0.0008, **NS))
    crook = route([("line", (U_SLEEVE, 0.0)), ("line", (U_NECK, 0.0)), ("arc", TUNE_C, E / 2, -90, -270, 10), ("line", (U_SLEEVE, E))], 0.0082, 0.0112)
    P.append(tube("tuning-crook", "tuning-slide", moved(crook, *TUNE_C), wall=WALL_NECK * 2))
    stem = [(U_SLEEVE, 0.0112), (-0.065, 0.0140), (0.025, 0.0172), (0.095, 0.0220), (0.145, 0.0278), (0.180, 0.0345), (U_FLARE, 0.0420)]
    P.append(Part("bell-stem", "bell", "brass-lacquer", "ru", {"profile": shell_loop(stem, 0.0010), "outline": [(U_SLEEVE, 0.0)] + stem + [(U_FLARE, 0.0)]}, region="trombone-brass", tone=0.78, mass=0.20, com=(0.05, 0, 0)))
    verts, tris = flare_mesh([0.070, 0.055, 0.044, 0.038, 0.026, 0.020, 0.010, 0.004, 0.0], 32, 0.0010)
    flare = [(U_FLARE, 0.0420), (0.225, 0.0515), (0.243, 0.0638), (0.259, 0.0795), (0.269, 0.0930), (U_RIM, 0.1016)]
    P.append(Mesh("bell-flare", "bell", "brass-lacquer", "poly", {"vertices": verts, "triangles": tris, "outline": [(U_FLARE, 0.0)] + flare + [(U_RIM, 0.0)]}, region="trombone-brass", tone=0.8, mass=0.20, com=(0.25, 0, 0)))
    skin, facets = bruise_mesh([(0.044, (123.75,)), (0.038, (112.5, 123.75, 135.0)), (0.026, (112.5, 123.75, 135.0)), (0.020, (123.75,))])
    P.append(Patch("dent-bruise", "bell-dent", "brass-worn", "poly", {"vertices": skin, "triangles": facets, "profile": [(0.015 * math.cos(TAU * k / 8), 0.016 * math.sin(TAU * k / 8)) for k in range(8)], "v0": -DENT_DEPTH, "v1": -DENT_DEPTH + 0.0005}, region="trombone-brass", role="texture", tone=0.45, flags={"texture": True}))
    P.append(Part("dent-mark", "bell-dent", "brass-lacquer", "pv", {"profile": [(0.026 * math.cos(TAU * k / 8), 0.030 * math.sin(TAU * k / 8)) for k in range(8)], "v0": -0.0060, "v1": -0.0050}, region="trombone-brass", role="texture", tone=0.6, solid3d=False, flags={"texture": True}))
    return P


def trombone_200():
    """🎼️ The trombone at 1:200 (30 mm): the slide as one closed loop of 18 mm tube over two inner tubes, one sleeve on each with a brace between them, the gooseneck with the tuning bow as one tube and the bell as one shell."""
    P = []
    for name, w in (("a", D), ("b", 0.0)):
        P.append(tube(f"inner-{name}", "slide", straight((0.040, w), (U_INNER_END, w), 0.0080), material="chrome-nickel", region="slide-nickel", tone=0.9, wall=WALL_SLIDE, rho=RHO_NS, order=-1.0))
    for name, w in (("a", D), ("b", 0.0)):
        P.append(tube(f"sleeve-{name}", "slide", straight((-0.006, w), (U_OUTER0, w), 0.0135), wall=0.0009, extra_kg=0.02, **NS))
    P.append(tube("inner-brace", "slide", straight((0.036, 0.0080), (0.036, D - 0.0080), 0.0110), wall=0.0009, **NS))
    P.append(turned("mouthpiece", "mouthpiece", "silver-plate", [(0.016, 0.0150), (0.050, 0.0150), (0.066, 0.0195), (0.080, 0.0195)], "mouthpiece", 0.92, mass=MP_KG))
    loop = route([("line", (0.0, 0.0)), ("line", (L_OUTER, 0.0)), ("arc", BOW_C, D / 2, -90, 90, 6), ("line", (L_OUTER, D)), ("line", (0.0, D))], 0.0090)
    P.append(tube("outer-slide", "outer-slide", loop, wall=WALL_SLIDE * 1.2, extra_kg=0.07, **NS))
    neck = route([("line", (0.0, 0.0)), ("line", (U_NECK, 0.0)), ("arc", TUNE_C, E / 2, -90, -270, 8), ("line", (U_SLEEVE, E))], 0.0090, 0.0115)
    P.append(tube("neck-and-bow", "bell-section", neck, region=["trombone-brass", "worn-brass"], extra_kg=FITTINGS_KG + 0.12))
    flare = [(U_SLEEVE, 0.0115), (0.025, 0.0172), (0.145, 0.0278), (0.205, 0.0420), (0.245, 0.0650), (0.268, 0.0920), (0.277, 0.1036)]
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(flare, 0.0020), "outline": [(U_SLEEVE, 0.0)] + flare + [(0.277, 0.0)]}, region="trombone-brass", tone=0.78, mass=0.40, com=(0.12, 0, 0)))
    return P


def trombone_500():
    """📣️ The trombone at 1:500 (75 mm): the slide as one open loop over two inner tubes with a brace and the mouthpiece, the neck with its bow as one widened tube and the bell as one filled flare."""
    P = []
    for name, w in (("a", D), ("b", 0.0)):
        P.append(tube(f"inner-{name}", "slide", straight((-0.006, w), (U_INNER_END, w), 0.0095), material="chrome-nickel", region="slide-nickel", tone=0.9, wall=WALL_SLIDE, rho=RHO_NS, extra_kg=0.04, order=-1.0))
    P.append(tube("inner-brace", "slide", straight((0.030, 0.0050), (0.030, D - 0.0050), 0.0120), wall=0.0009, **NS))
    P.append(turned("mouthpiece", "mouthpiece", "silver-plate", [(0.010, 0.0130), (0.040, 0.0130), (0.062, 0.0210), (0.080, 0.0210)], "mouthpiece", 0.92, mass=MP_KG))
    loop = route([("line", (0.0, 0.0)), ("line", (L_OUTER, 0.0)), ("arc", BOW_C, D / 2, -90, 90, 6), ("line", (L_OUTER, D)), ("line", (0.0, D))], 0.0120)
    P.append(tube("outer-slide", "outer-slide", loop, wall=WALL_SLIDE * 1.2, extra_kg=0.07, **NS))
    neck = route([("line", (0.0, 0.0)), ("line", (U_NECK, 0.0)), ("arc", TUNE_C, E / 2, -90, -270, 6), ("line", (U_SLEEVE, E))], 0.0130)
    P.append(tube("neck-and-bow", "bell-section", neck, region=["trombone-brass", "worn-brass"], extra_kg=FITTINGS_KG + 0.12))
    P.append(turned("bell", "bell", "brass-lacquer", [(U_SLEEVE - 0.010, 0.0130), (0.025, 0.0190), (0.145, 0.0300), (0.215, 0.0500), (0.255, 0.0800), (0.277, 0.1036)], "trombone-brass", 0.78, mass=0.40))
    P[-1].com = (0.12, 0, 0)
    return P


PARTS = {50: lambda: stand_50() + case_50() + trombone_50(), 100: lambda: stand_100() + case_100() + trombone_100(), 200: lambda: stand_200() + case_200() + trombone_200(), 500: lambda: stand_500() + case_500() + trombone_500()}


def parts(s):
    """🗂️ Every part of scale 1:s."""
    return PARTS[s]()


# ---------------------------------------------------------------- rig
FIXED = {"type": "fixed"}
FREE = {"type": "revolute", "minDeg": -180, "maxDeg": 180, "twistMinDeg": -180, "twistMaxDeg": 180}
R_STAND = rot(90, 0, 0)
R_REST = rot(-90, 0, 0)
REST_ANGLES = angles(R_REST)


def relative(parent, target):
    """🧲️ Angle, abduction and twist of a bone whose world rotation is `target` under a parent whose world rotation is `parent`."""
    return angles(mul(transpose(parent), target))


def leg_frame(az):
    """🦵️ Hub point (in the frame of the stand bone) and world rotation of a leg at the azimuth az: u down the leg, w the horizontal hinge axis."""
    ca, sa = math.cos(math.radians(az)), math.sin(math.radians(az))
    u = (ca * math.cos(LEG_ALPHA), -math.sin(LEG_ALPHA), sa * math.cos(LEG_ALPHA))
    w = (-sa, 0.0, ca)
    v = cross(w, u)
    return (HUB_Y, -HUB_R * ca, HUB_R * sa), [[u[i], v[i], w[i]] for i in range(3)]


_gen = norm([1.0, (BELL_D[4][1] - BELL_D[5][1]) / (BELL_D[5][0] - BELL_D[4][0])])
_er = (0.0, math.cos(math.radians(DENT_AZ)), math.sin(math.radians(DENT_AZ)))
_et = (0.0, -math.sin(math.radians(DENT_AZ)), math.cos(math.radians(DENT_AZ)))
_ud = [_gen[0] * (1.0, 0.0, 0.0)[i] + _gen[1] * _er[i] for i in range(3)]
_vd = [-_gen[1] * (1.0, 0.0, 0.0)[i] + _gen[0] * _er[i] for i in range(3)]
DENT_R = [[_ud[i], _vd[i], _et[i]] for i in range(3)]
DENT_ANGLES = angles(DENT_R)
_dr = bell_r(U_RIM - DENT_AT)
DENT_O = (U_RIM - DENT_AT, _dr * _er[1], _dr * _er[2])
_kt = math.radians(KEY_PHI + 90.0)
KEY_R = [[math.cos(_kt), -math.sin(_kt), 0.0], [0.0, 0.0, -1.0], [math.sin(_kt), math.cos(_kt), 0.0]]
KEY_ANGLES = angles(KEY_R)

RIG_BONES = [
    bone("floor", None, "Floor of the dealer's shop under stand and case", "Boden des Händlerladens unter Ständer und Koffer", 0, 0, 0, 0, 0, FIXED),
    bone("stand", "floor", "Mast of the trombone stand from the floor up to its clamp", "Mast des Posaunenständers vom Boden bis zu seiner Klemme", 0, 0, STAND_Z, 90, MAST_TOP, FIXED),
    bone("stand-peg", "stand", "Telescopic peg of the stand with the rubber cone that carries the bell; slides in the mast", "Teleskopzapfen des Ständers mit dem Gummikegel, der das Schallstück trägt; gleitet im Mast", MAST_TOP, 0, 0, 0, 0.322, {"type": "prismatic", "axisDeg": 0, "minM": -0.05, "maxM": 0.30}),
]
for i, az in enumerate(LEG_AZ):
    at, R = leg_frame(az)
    a, b, t = relative(R_STAND, R)
    RIG_BONES.append(bone(f"leg-{i + 1}", "stand", f"Leg {i + 1} of the stand from its hinge on the hub down to the rubber foot; folds up against the mast", f"Bein {i + 1} des Ständers vom Gelenk an der Nabe hinab zum Gummifuß; klappt an den Mast hoch", at[0], at[1], at[2], a, LEG_LEN, {"type": "revolute", "minDeg": 0, "maxDeg": 122}, abduction=b, twist=t))
RIG_BONES += [
    bone("case", "floor", "Case body along its length from the bell end, lying on the floor behind the stand", "Kofferunterteil in Längsrichtung vom Schallstückende, auf dem Boden hinter dem Ständer liegend", CASE_AT[0], CASE_AT[1], CASE_AT[2], 0, CASE_L, FIXED),
    bone("case-lid", "case", "Lid on the hinge axis along the far long edge; opens to 100 degrees", "Deckel auf der Scharnierachse an der hinteren Längskante; öffnet bis 100 Grad", HINGE[0], HINGE[1], HINGE[2], 0, 0.575, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -LID_OPEN, "twistMaxDeg": 0}),
    bone("trombone-shift", "floor", "Way of the trombone along the room from the stand to the carrying hand or the player", "Weg der Posaune durch den Raum vom Ständer zur tragenden Hand oder zum Spieler", ORIGIN[0], ORIGIN[1], ORIGIN[2], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -2.0, "maxM": 2.0}),
    bone("trombone-lift", "trombone-shift", "Lift of the trombone off the peg of the stand", "Abheben der Posaune vom Zapfen des Ständers", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 1.2}),
    bone("trombone", "trombone-lift", "Trombone on the axis of the lower slide tube from the bell lock towards the slide bow; hangs bell down on the stand", "Posaune auf der Achse des unteren Zugrohrs vom Schallstückverschluss zum Zugbogen; hängt mit dem Schallstück nach unten auf dem Ständer", 0, 0, 0, REST_ANGLES[0], U_OUTER0 + L_OUTER + D / 2, FREE, abduction=REST_ANGLES[1], twist=REST_ANGLES[2]),
    bone("slide", "trombone", "Inner slide: two chromed tubes, cork barrels, brace, mouthpiece receiver and bell lock nut", "Innenzug: zwei verchromte Rohre, Korkhülsen, Steg, Mundstückaufnahme und Überwurfmutter", 0, 0, 0, 0, U_INNER_END, FIXED),
    bone("mouthpiece", "slide", "Mouthpiece from the tip of its shank in the receiver back to the rim", "Mundstück von der Schaftspitze in der Aufnahme zurück zum Rand", MP_AT, 0, D, 180, MP_LEN, FIXED),
    bone("outer-slide", "slide", "Outer slide with grip brace, bow, knob and water key; moves from the first to the seventh position", "Außenzug mit Griffsteg, Bogen, Knopf und Wasserklappe; fährt von der ersten bis zur siebten Lage", U_OUTER0, 0, 0, 0, L_OUTER + D / 2, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": SLIDE_MAX}),
    bone("water-key", "outer-slide", "Water key lever on its saddle on the slide bow", "Hebel der Wasserklappe auf seinem Bock am Zugbogen", KEY_AT[0], 0, KEY_AT[1], KEY_ANGLES[0], 0.038, {"type": "revolute", "minDeg": -12, "maxDeg": 0}, abduction=KEY_ANGLES[1], twist=KEY_ANGLES[2]),
    bone("bell-section", "trombone", "Bell section in its own plane at a right angle to the slide: gooseneck, braces and tuning-slide sleeves", "Schallstückteil in eigener Ebene im rechten Winkel zum Zug: Halsrohr, Stege und Hülsen des Stimmzugs", 0, 0, 0, 0, abs(U_NECK), FIXED, twist=-90),
    bone("tuning-slide", "bell-section", "Tuning slide crook behind the player's shoulder; pulls out to tune", "Stimmzugbogen hinter der Schulter des Spielers; wird zum Stimmen ausgezogen", TUNE_C[0], 0, TUNE_C[1], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -0.035, "maxM": 0}),
    bone("bell", "bell-section", "Bell on its own axis from the tuning slide to the rim", "Schallstück auf eigener Achse vom Stimmzug zum Rand", 0, 0, E, 0, U_RIM, FIXED),
    bone("bell-dent", "bell", "Dent in the flare of the bell, on the tangent plane of the flare", "Delle in der Stürze des Schallstücks, auf der Tangentialebene der Stürze", DENT_O[0], DENT_O[1], DENT_O[2], DENT_ANGLES[0], 0.052, FIXED, abduction=DENT_ANGLES[1], twist=DENT_ANGLES[2]),
]


def frames(pose):
    """🧭️ World frames (origin, rotation columns u, v, w) of every bone for a pose given as {bone: offset}."""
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
    """🌍️ A bone-local point in world coordinates."""
    o, r = fr[bid]
    return [o[i] + sum(r[i][k] * p[k] for k in range(3)) for i in range(3)]


def part_points(p):
    """🔬️ Sample points of a part in its bone frame for bounds and paint order."""
    g = p.geo
    if p.kind == "poly":
        return g["vertices"][::5]
    if p.kind == "box":
        lo, hi = g["lo"], g["hi"]
        return [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
    if p.kind == "pv":
        return [(a, v, b) for a, b in g["profile"] for v in (g["v0"], g["v1"])]
    if p.kind == "ru":
        return [(a, r * math.cos(t), r * math.sin(t)) for a, r in g["profile"] for t in [TAU * k / 16 for k in range(16)]]
    if p.kind == "tube":
        return [(a, g["v"] + r * math.cos(t), b + r * math.sin(t)) for a, b, r in g["path"] for t in [TAU * k / 8 for k in range(8)]]
    if p.kind == "cap_v":
        return [(g["u"] + g["r"] * math.cos(t), v, g["w"] + g["r"] * math.sin(t)) for v in (g["v0"], g["v1"]) for t in [TAU * k / 8 for k in range(8)]]
    return [(u, g["v"] + g["r"] * math.cos(t), g["w"] + g["r"] * math.sin(t)) for u in (g["u0"], g["u1"]) for t in [TAU * k / 8 for k in range(8)]]


def bounds(plist, pose):
    """🧰️ World bounding box of the non-texture parts in a pose."""
    fr = frames(pose)
    q = [world(fr, p.bone, x) for p in plist if not p.flags.get("texture") for x in part_points(p)]
    return tuple((min(c[i] for c in q), max(c[i] for c in q)) for i in range(3))


def bone_masses(plist):
    """🪨️ Mass and centre (bone-local u, v, w) per bone from the parts' section-times-density masses."""
    acc = {}
    for p in plist:
        if p.mass <= 0:
            continue
        m, s = acc.get(p.bone, (0.0, (0.0, 0.0, 0.0)))
        acc[p.bone] = (m + p.mass, tuple(s[k] + p.mass * p.com[k] for k in range(3)))
    return {b: (m, tuple(c / m for c in s)) for b, (m, s) in acc.items()}


P50 = parts(50)
MASS = bone_masses(P50)
M_TOTAL = sum(m for m, _ in MASS.values())
STAND_BONES = ("stand", "stand-peg", "leg-1", "leg-2", "leg-3")
CASE_BONES = ("case", "case-lid")
TROMBONE_BONES = tuple(b for b in MASS if b not in STAND_BONES and b not in CASE_BONES)
M_STAND = sum(MASS[b][0] for b in STAND_BONES)
M_CASE = sum(MASS[b][0] for b in CASE_BONES)
M_TROMBONE = sum(MASS[b][0] for b in TROMBONE_BONES)


def com_in(bones, frame_bone):
    """🎯️ Centre of mass of a set of bones in the frame of one bone, at rest."""
    fr = frames({})
    o, r = fr[frame_bone]
    m, acc = 0.0, [0.0, 0.0, 0.0]
    for b in bones:
        mb, c = MASS[b]
        p = world(fr, b, c)
        loc = [sum(r[k][i] * (p[k] - o[k]) for k in range(3)) for i in range(3)]
        m += mb
        acc = [acc[i] + mb * loc[i] for i in range(3)]
    return [a / m for a in acc]


# ---------------------------------------------------------------- poses
def rz(deg):
    """🌀️ Rotation about the world z axis."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return [[c, -s, 0], [s, c, 0], [0, 0, 1]]


def placed(target, local, at):
    """🧿️ Pose offsets of the trombone chain that turn the trombone to the world rotation `target` and bring its local point to the world point (x, y) `at`."""
    a, b, t = angles(mul(transpose(R_REST), target))
    p = [sum(target[i][k] * local[k] for k in range(3)) for i in range(3)]
    return {"trombone-shift": {"dx": r6(at[0] - p[0] - ORIGIN[0])}, "trombone-lift": {"dy": r6(at[1] - p[1] - ORIGIN[1])}, "trombone": {"angleDeg": a, "abductionDeg": b, "twistDeg": t}}, p[2]


_c, _s = math.cos(math.radians(PLAY_TILT)), math.sin(math.radians(PLAY_TILT))
PLAY_U = [_c, -_s, 0.0]
PLAY_W = norm([_s, _c, -1.0])
PLAY_V = cross(PLAY_W, PLAY_U)
PLAY_R = [[PLAY_U[i], PLAY_V[i], PLAY_W[i]] for i in range(3)]
RIM_LOCAL = (MP_AT - MP_LEN, 0.0, D)
PLAYED, LIPS_Z = placed(PLAY_R, RIM_LOCAL, LIPS)
CARRY_R = mul(rz(CARRY_TILT), R_REST)
GRIP_LOCAL = (0.050, 0.0, D / 2)
CARRIED, GRIP_Z = placed(CARRY_R, GRIP_LOCAL, CARRY_GRIP)
LIFTED = {"trombone-lift": {"dy": LIFT_CLEAR}}
CASE_OPEN = {"case-lid": {"twistDeg": -LID_OPEN}}

ANCHORS = [
    {"id": "stand-floor", "bone": "stand", "x": 0, "y": 0, "kind": "contact", "title": T("Three rubber feet of the stand on the shop floor", "Drei Gummifüße des Ständers auf dem Ladenboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.49, "footprintWidthM": 0.42, "frictionCoefficient": 0.6},
    {"id": "case-floor", "bone": "case", "x": 0.45, "y": 0, "kind": "contact", "title": T("Four feet of the case on the shop floor", "Vier Füße des Koffers auf dem Ladenboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.80, "footprintWidthM": 0.20, "frictionCoefficient": 0.5},
    {"id": "grip", "bone": "slide", "x": GRIP_LOCAL[0], "y": 0, "z": GRIP_LOCAL[2], "kind": "support", "title": T("Left hand round the inner slide brace, thumb round the front bell brace", "Linke Hand um den Innenzugsteg, Daumen um den vorderen Schallstücksteg"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.03},
    {"id": "slide-hand", "bone": "outer-slide", "x": 0.022, "y": 0, "z": r6(D / 2), "kind": "load", "title": T("Right hand: thumb and two fingers on the grip brace of the outer slide", "Rechte Hand: Daumen und zwei Finger am Griffsteg des Außenzugs")},
    {"id": "lips", "bone": "mouthpiece", "x": MP_LEN, "y": 0, "kind": "load", "title": T("Lips on the mouthpiece rim", "Lippen am Mundstückrand")},
    {"id": "bell-mouth", "bone": "bell", "x": U_RIM, "y": 0, "kind": "emitter", "title": T("Mouth of the bell, where the breath leaves", "Mündung des Schallstücks, wo der Atem austritt")},
]

REGIONS = ["stand-steel", "stand-padding", "case-shell", "case-lining", "case-hardware", "trombone-brass", "slide-nickel", "worn-brass", "mouthpiece"]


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


SHUT = {"case-lining": 0.02}
ON_PEG = {"stand-padding": 0.45}
LIP_DIR = PLAY_U
POSES = [
    {"id": "stored", "title": T("Stored on the stand at the dealer", "Beim Händler auf dem Ständer gelagert"), "description": T("The assembled trombone hangs bell down on the rubber cone of its tripod stand, the slide locked and its knob 35 mm above the floor, the tuning slide at 1.18 m; the closed coffin case lies on the floor behind the stand.", "Die zusammengesetzte Posaune hängt mit dem Schallstück nach unten auf dem Gummikegel ihres Dreibeinständers, der Zug verriegelt und sein Knopf 35 mm über dem Boden, der Stimmzug auf 1,18 m; der geschlossene Sargkoffer liegt hinter dem Ständer auf dem Boden."),
     "bones": {}, "ground": "authored", "contacts": ["stand-floor", "case-floor"], "thermal": binding({**SHUT, **ON_PEG}, {"case-shell": (0.02, 19)}, 0), "loads": []},
    {"id": "case-open", "title": T("Case open", "Koffer offen"), "description": T("The lid of the empty case stands open at 100 degrees and shows the flattened velour of the pad, the two foam rests and the lid foam; the trombone stays on its stand.", "Der Deckel des leeren Koffers steht 100 Grad offen und zeigt den plattgedrückten Velours der Einlage, die zwei Schaumauflagen und den Deckelschaum; die Posaune bleibt auf ihrem Ständer."),
     "bones": CASE_OPEN, "ground": "authored", "contacts": ["stand-floor", "case-floor"], "thermal": binding(ON_PEG, {"case-shell": (0.02, 19)}, 0), "loads": []},
    {"id": "carried", "title": T("Carried in the left hand", "In der linken Hand getragen"), "description": T(f"The trombone is lifted {LIFT_CLEAR * 100:.0f} cm off the peg and carried away in the left hand round the braces at {CARRY_GRIP[1]:.2f} m, the elbow bent, the locked slide pointing down and {CARRY_TILT:.0f} degrees forward; stand and case stay behind.", f"Die Posaune ist {LIFT_CLEAR * 100:.0f} cm vom Zapfen gehoben und wird in der linken Hand um die Stege auf {CARRY_GRIP[1]:.2f} m weggetragen, der Ellbogen gebeugt, der verriegelte Zug zeigt nach unten und {CARRY_TILT:.0f} Grad nach vorn; Ständer und Koffer bleiben zurück."),
     "bones": CARRIED, "ground": "authored", "contacts": ["stand-floor", "case-floor", "grip"], "thermal": binding(SHUT, {"case-shell": (0.02, 19), "worn-brass": (0.4, 33), "slide-nickel": (0.02, 33)}, 0), "loads": []},
    {"id": "played", "title": T("Played standing", "Im Stehen gespielt"), "description": T(f"A player standing behind the stand holds the trombone in the left hand with the mouthpiece at the lips at {LIPS[1]:.2f} m, the slide pointing forward and {PLAY_TILT:.0f} degrees down in the first position, the bell to the left of the head; the right hand moves the outer slide by its grip brace and the warm moist breath leaves at the bell. Stand and case stay where they are.", f"Ein hinter dem Ständer stehender Spieler hält die Posaune in der linken Hand, das Mundstück an den Lippen auf {LIPS[1]:.2f} m, der Zug zeigt nach vorn und {PLAY_TILT:.0f} Grad nach unten in der ersten Lage, das Schallstück links neben dem Kopf; die rechte Hand führt den Außenzug an seinem Griffsteg, und der warme, feuchte Atem tritt am Schallstück aus. Ständer und Koffer bleiben, wo sie sind."),
     "bones": PLAYED, "ground": "authored", "contacts": ["stand-floor", "case-floor", "grip"],
     "thermal": binding(SHUT, {"case-shell": (0.02, 19), "worn-brass": (0.4, 33), "trombone-brass": (0.02, 33), "slide-nickel": (0.03, 33), "mouthpiece": (0.15, 35)}, 1),
     "loads": [{"id": "lip-pressure", "kind": "live", "title": T(f"Mouthpiece pressure of the lips, {LIP_N:.0f} N along the slide", f"Mundstückdruck der Lippen, {LIP_N:.0f} N entlang des Zugs"), "anchor": "lips", "fxN": round(LIP_N * LIP_DIR[0], 2), "fyN": round(LIP_N * LIP_DIR[1], 2), "fzN": 0, "source": "authored-estimate", "reference": "barbenel-1988"},
               {"id": "slide-grip", "kind": "live", "title": T(f"Right hand resting on the grip brace, {HAND_N:.0f} N", f"Rechte Hand am Griffsteg aufliegend, {HAND_N:.0f} N"), "anchor": "slide-hand", "fxN": 0, "fyN": -HAND_N, "source": "authored-estimate", "reference": "din-33402-2"}]},
]


def slide_clip():
    """🎚️ The seven slide positions in 4 s: a semitone lower with every position, then back to the first."""
    names = ("first", "second", "third", "fourth", "fifth", "sixth", "seventh")
    namen = ("erste", "zweite", "dritte", "vierte", "fünfte", "sechste", "siebte")
    keys = []
    for n, ext in enumerate(POSITIONS):
        keys.append({"t": r6(n * 0.5), "pose": "played", "ease": "smooth", "bones": {"outer-slide": {"dx": r6(ext)}}})
        keys.append({"t": r6(n * 0.5 + 0.22), "pose": "played", "ease": "smooth", "bones": {"outer-slide": {"dx": r6(ext)}}})
    keys.append({"t": 4.0, "pose": "played", "ease": "smooth", "bones": {"outer-slide": {"dx": 0.0}}})
    return {"id": "slide", "title": T("Slide through the seven positions", "Zug durch die sieben Lagen"), "description": T(f"The right hand moves the outer slide from the first to the seventh position in half-second steps, each a semitone lower and a little farther than the last ({', '.join(f'{e * 100:.0f}' for e in POSITIONS[1:])} cm from the closed slide), holds each for 0.2 s and returns to the first position within 0.8 s.", f"Die rechte Hand führt den Außenzug in Halbsekundenschritten von der ersten bis zur siebten Lage, jede einen Halbton tiefer und etwas weiter als die vorige ({', '.join(f'{e * 100:.0f}' for e in POSITIONS[1:])} cm vom geschlossenen Zug), hält jede 0,2 s und kehrt in 0,8 s in die erste Lage zurück."),
            "durationS": 4.0, "fps": 30, "loop": True, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": a, "fromS": 0, "toS": 4.0} for a in ("stand-floor", "case-floor", "grip")],
            "phases": [{"id": f"position-{n + 1}", "fromS": r6(n * 0.5), "toS": r6((n + 1) * 0.5) if n < 6 else 3.22, "title": T(f"{names[n].capitalize()} position", f"{namen[n].capitalize()} Lage")} for n in range(7)] + [{"id": "return", "fromS": 3.22, "toS": 4.0, "title": T("Back to the first position", "Zurück in die erste Lage")}],
            "events": [], "tracks": []}


CLIPS = [
    {"id": "carry", "title": T("Lift off the stand and carry away", "Vom Ständer heben und wegtragen"), "description": T(f"The left hand takes the braces, lifts the trombone {LIFT_CLEAR * 100:.0f} cm straight up until the bell clears the peg, and carries it away with the slide swinging {CARRY_TILT:.0f} degrees forward.", f"Die linke Hand fasst die Stege, hebt die Posaune {LIFT_CLEAR * 100:.0f} cm gerade hoch, bis das Schallstück vom Zapfen frei ist, und trägt sie weg, wobei der Zug {CARRY_TILT:.0f} Grad nach vorn schwingt."),
     "durationS": 4.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.5, "pose": "stored", "ease": "smooth"}, {"t": 1.6, "pose": "stored", "ease": "smooth", "bones": LIFTED}, {"t": 3.4, "pose": "carried", "ease": "smooth"}, {"t": 4.0, "pose": "carried", "ease": "smooth"}],
     "contacts": [{"anchor": "stand-floor", "fromS": 0, "toS": 4.0}, {"anchor": "case-floor", "fromS": 0, "toS": 4.0}, {"anchor": "grip", "fromS": 0.4, "toS": 4.0}],
     "phases": [{"id": "grip", "fromS": 0, "toS": 0.5, "title": T("Taking the braces", "Stege fassen")}, {"id": "lift", "fromS": 0.5, "toS": 1.6, "title": T("Lifting off the peg", "Vom Zapfen heben")}, {"id": "carry", "fromS": 1.6, "toS": 4.0, "title": T("Carrying away", "Wegtragen")}],
     "events": [{"t": 0.4, "kind": "contact-on", "title": T("Hand takes the braces", "Hand fasst die Stege"), "target": "grip"}],
     "tracks": []},
    slide_clip(),
]

# ---------------------------------------------------------------- references, materials, tags
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46, 553-590; English: Baines, A., Wachsmann, K. P. (1961). Classification of Musical Instruments. Galpin Society Journal 14, 3-29 (slide trombone 423.22: lip-vibrated aerophone, chromatic by a slide, predominantly cylindrical bore)."},
    {"id": "baines-1976", "citation": "Baines, A. (1976). Brass Instruments: Their History and Development. Faber and Faber, London (the trombone: the B flat tenor with its seven slide positions, bell section, tuning slide in the bell bow, mouthpiece)."},
    {"id": "campbell-gilbert-myers-2021", "citation": "Campbell, M., Gilbert, J., Myers, A. (2021). The Science of Brass Instruments. ASA Press / Springer, Cham (tenor trombone in B flat with about 2.7 m of tubing, two thirds of it cylindrical; each slide position lowers the pitch a semitone, so the slide moves half of the added tube length; blowing pressures and air flows of the player)."},
    {"id": "fletcher-rossing-1998", "citation": "Fletcher, N. H., Rossing, T. D. (1998). The Physics of Musical Instruments, 2nd ed. Springer, New York, chapter 14 (lip-driven brass instruments, bell flares, the cup mouthpiece)."},
    {"id": "barbenel-1988", "citation": "Barbenel, J. C., Kenny, P., Davies, J. B. (1988). Mouthpiece forces produced while playing the trumpet. Journal of Biomechanics 21(5), 417-424 (force of a brass mouthpiece on the lips from a few newtons to several tens of newtons; taken at its lower range for the larger trombone mouthpiece)."},
    {"id": "retailer-listings-2026", "citation": "Product listings of music retailers for student tenor trombones and trombone stands, read on 2026-12-24 only as the summaries a web search returned, not on the pages themselves and never as brands: bore 0.500 inch (12.7 mm), bell 8 inch (203 mm), one instrument listed at about 1.5 kg; tripod stands adjustable between about 0.56 and 1.05 m, 1.1 to 1.5 kg, one bell stop of 76 mm."},
    {"id": "trombone-typical", "citation": "Dimensions typical of small-bore B flat tenor trombones and their plywood cases as music shops, school depots and used-instrument dealers offer them, recalled from general knowledge and not looked up: overall length about 1.15 m, slide tubes about 0.1 m apart, bell section about 0.6 m, mouthpiece about 80 mm and 110 to 130 g, case about 0.9 x 0.28 x 0.25 m and 3 to 4 kg."},
    {"id": "cda-c26000", "citation": "Copper Development Association (2019). C26000 Cartridge Brass 70 %: physical and mechanical properties (density 8.53 g/cm3, thermal conductivity 120 W/(m K), specific heat 375 J/(kg K), modulus of elasticity 110 GPa); C75200 nickel silver 65-18 (density 8.73 g/cm3, thermal conductivity 33 W/(m K))."},
    {"id": "wood-handbook-2010", "citation": "Forest Products Laboratory (2010). Wood Handbook - Wood as an Engineering Material, General Technical Report FPL-GTR-190. USDA Forest Service, Madison WI (density, stiffness and thermal properties of plywood)."},
    {"id": "iso-10456-2007", "citation": "EN ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (thermal conductivity and specific heat of plywood, PVC, rubber, polyurethane foam, steel and aluminium)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed. Wiley, table A.11 (emissivities: polished and oxidised brass, lacquered and painted metal, chromium, tarnished silver, nickel, rubber, PVC, textiles)."},
    {"id": "din-33402-2", "citation": "DIN 33402-2:2020 Ergonomics - Human body dimensions - Part 2: Values (standing: eye height about 1.50 to 1.63 m, hence lips at about 1.50 m; elbow height about 1.0 to 1.1 m; forward grip reach about 0.69 to 0.79 m; mass of a hand about 0.6 % of the body)."},
    {"id": "ashrae-2021", "citation": "ASHRAE (2021). Handbook - Fundamentals, chapter 9 Thermal Comfort (exhaled air near 34 degC and close to saturation; skin temperature of the hands about 33 degC)."},
]

MATERIALS = [
    mat("steel-black", "Steel tube of the stand under black powder coat, chipped at the hub and the clamp", "Stahlrohr des Ständers unter schwarzer Pulverbeschichtung, an Nabe und Klemme abgeplatzt", 0.88, 0.9, RHO_STEEL, 50, 460, 2.1e11, 2.35e8, "authored-estimate", "incropera-2018"),
    mat("rubber-felt", "Black rubber of the bell cone and the feet, the cone polished by the bells it carried", "Schwarzer Gummi von Schallstückkegel und Füßen, der Kegel von den getragenen Schallstücken blank gerieben", 0.93, 0.9, RHO_RUBBER, 0.17, 1400, None, None, "literature", "iso-10456-2007"),
    mat("case-ply-tolex", "Poplar plywood 5 mm under black PVC tolex 1 mm, scuffed matt", "Pappelsperrholz 5 mm unter schwarzem PVC-Tolex 1 mm, matt verschrammt", 0.92, 0.9, RHO_PLY, 0.15, 1500, 6.0e9, 3.0e7, "authored-estimate", "wood-handbook-2010"),
    mat("tolex-torn", "Torn or scuffed tolex with the plywood showing, and the ghost of a peeled sticker", "Eingerissenes oder verschrammtes Tolex mit sichtbarem Sperrholz und der Schatten eines abgezogenen Aufklebers", 0.9, 0.6, RHO_PLY, 0.15, 1500, None, None, "authored-estimate", "wood-handbook-2010"),
    mat("foam-plush", "Polyurethane foam under red velour, the pile flattened where bell and slide lay", "Polyurethanschaum unter rotem Velours, der Flor plattgedrückt, wo Schallstück und Zug lagen", 0.9, 0.7, RHO_FOAM, 0.04, 1400, None, None, "literature", "iso-10456-2007"),
    mat("nickel-steel", "Nickel-plated steel latches, hinges and handle mounts, dulled and rust-spotted", "Vernickelte Stahlschlösser, Scharniere und Griffhalter, stumpf und rostfleckig", 0.2, 0.45, RHO_STEEL, 50, 460, 2.0e11, 3.5e8, "authored-estimate", "incropera-2018"),
    mat("aluminium-dull", "Extruded aluminium closure band, dull and dented at the corners", "Stranggepresstes Aluminium-Schließprofil, stumpf und an den Ecken verbeult", 0.2, 0.4, RHO_ALU, 160, 900, 7.0e10, 1.6e8, "authored-estimate", "incropera-2018"),
    mat("handle-pvc", "PVC-sheathed steel handle, worn shiny on the grip", "PVC-ummantelter Stahlgriff, am Griff blankgegriffen", 0.9, 0.85, 1400, 0.2, 1200, 3.0e9, 4.0e7, "authored-estimate", "iso-10456-2007"),
    mat("brass-lacquer", "Yellow brass CuZn30 under clear lacquer, yellowed, hazed and scratched", "Messing CuZn30 unter Klarlack, vergilbt, eingetrübt und zerkratzt", 0.6, 0.4, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "cda-c26000"),
    mat("brass-worn", "Bare brass where the lacquer is worn off by the left hand and the neck, tarnished brown", "Blankes Messing, wo linke Hand und Hals den Lack abgerieben haben, braun angelaufen", 0.3, 0.55, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
    mat("nickel-silver", "Nickel silver CuNi18Zn20 of outer slide tubes, braces, sleeves and ferrules, tarnished", "Neusilber CuNi18Zn20 von Außenzugrohren, Stegen, Hülsen und Zwingen, angelaufen", 0.15, 0.45, RHO_NS, 33, 380, 1.25e11, 4.0e8, "literature", "cda-c26000"),
    mat("chrome-nickel", "Hard-chromed nickel silver of the inner slide tubes, the plating worn at the stockings", "Hartverchromtes Neusilber der Innenzugrohre, die Schicht an den Schuhen abgerieben", 0.08, 0.4, RHO_NS, 33, 380, 1.25e11, 4.0e8, "authored-estimate", "incropera-2018"),
    mat("silver-plate", "Silver-plated brass mouthpiece, the plating worn through at the rim", "Versilbertes Messing-Mundstück, die Versilberung am Rand durchgerieben", 0.06, 0.25, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
]

TAG_TITLES = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"trombone": ("trombone", "Posaune"), "tenor-trombone": ("tenor trombone", "Tenorposaune"), "slide-trombone": ("slide trombone", "Zugposaune"), "hand-slide": ("hand slide", "Posaunenzug"), "dented-bell": ("dented bell", "verbeultes Schallstück"), "worn-lacquer": ("worn lacquer", "abgegriffener Lack"), "trombone-stand": ("trombone stand", "Posaunenständer")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "brass", "trombone", "tenor-trombone", "slide-trombone", "hand-slide", "dented-bell", "aerophone", "lip-reed", "mouthpiece", "instrument-stand", "trombone-stand", "tripod", "steel-tube", "rubber", "instrument-case", "hard-case", "tolex", "plywood", "foam", "lacquered-brass", "worn-lacquer", "nickel-silver", "silver-plated", "band", "orchestra", "standing", "student-instrument", "passive"]
TAGS = [{"id": t, "title": TAG_TITLES[t] if t in TAG_TITLES else T(*NEW_TAGS[t])} for t in TAG_IDS]

# ---------------------------------------------------------------- thermal
REGION_TITLES = {
    "stand-steel": ("Powder-coated steel tube of the stand: mast, peg tube, hub, clamp and legs", "Pulverbeschichtetes Stahlrohr des Ständers: Mast, Zapfenrohr, Nabe, Klemme und Beine", "steel-black", "cylinder", 0.025),
    "stand-padding": ("Rubber bell cone and rubber feet of the stand", "Gummikegel für das Schallstück und Gummifüße des Ständers", "rubber-felt", "cylinder", 0.08),
    "case-shell": ("Case shell: tolex-covered plywood base and lid", "Kofferschale: tolexbezogenes Sperrholz von Unterteil und Deckel", "case-ply-tolex", "vertical-plate", 0.25),
    "case-lining": ("Velour-covered pad, rests and lid foam inside the case", "Veloursbezogene Einlage, Auflagen und Deckelschaum im Koffer", "foam-plush", "horizontal-plate-up", 0.28),
    "case-hardware": ("Closure band, latches, hinges, handle and feet of the case", "Schließprofil, Schlösser, Scharniere, Griff und Füße des Koffers", "nickel-steel", "vertical-plate", 0.04),
    "trombone-brass": ("Lacquered brass of the trombone: gooseneck, tuning slide, slide bow and the bell inside and out", "Lackiertes Messing der Posaune: Halsrohr, Stimmzug, Zugbogen und Schallstück innen und außen", "brass-lacquer", "cylinder", 0.014),
    "slide-nickel": ("Nickel silver of the outer slide, the chromed inner slide, braces, sleeves and ferrules", "Neusilber des Außenzugs, der verchromte Innenzug, Stege, Hülsen und Zwingen", "nickel-silver", "cylinder", 0.0145),
    "worn-brass": ("Bare worn brass of the bell stem under the left thumb and of the gooseneck against the neck", "Blankgegriffenes Messing des Schallstückrohrs unter dem linken Daumen und des Halsrohrs am Hals", "brass-worn", "cylinder", 0.02),
    "mouthpiece": ("Silver-plated cup mouthpiece", "Versilbertes Kesselmundstück", "silver-plate", "cylinder", 0.03),
}
LAYER = {"stand-steel": (WALL_STEEL, RHO_STEEL, 460, "incropera-2018"), "stand-padding": (0.004, RHO_RUBBER, 1400, "iso-10456-2007"), "case-shell": (SHELL, RHO_PLY, 1500, "wood-handbook-2010"), "case-lining": (0.014, RHO_FOAM, 1400, "iso-10456-2007"), "case-hardware": (0.001, RHO_STEEL, 460, "incropera-2018"),
         "trombone-brass": (WALL_BELL, RHO_BRASS, 375, "cda-c26000"), "slide-nickel": (WALL_SLIDE, RHO_NS, 380, "cda-c26000"), "worn-brass": (WALL_NECK, RHO_BRASS, 375, "cda-c26000"), "mouthpiece": (0.004, RHO_BRASS, 375, "cda-c26000")}
BREATH_R = 0.060
BREATH_U = 0.250


def thermal_model(areas):
    """🌡️ The passive thermal model with the breath stream of the player."""
    regions = []
    for rid in REGIONS:
        en, de, material, geometry, lc = REGION_TITLES[rid]
        t, rho, cp, ref = LAYER[rid]
        reg = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, 1.0), 4), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.5,
               "layers": [], "heatCapacityJM2K": round(t * rho * cp), "source": "authored-estimate", "reference": ref}
        if rid in ("stand-steel", "case-shell", "trombone-brass"):
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    return {
        "environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions,
        "emitters": [{"id": "breath-bell", "kind": "vent", "title": T("Warm moist breath of the player leaving at the bell", "Warmer, feuchter Atem des Spielers, der am Schallstück austritt"), "anchor": "bell-mouth", "directionDeg": 0, "diameterM": 2 * BREATH_R, "volumeFlowM3S": 0.0004, "temperatureRiseK": 5, "vapourKgPerKg": 0.019, "region": "trombone-brass", "source": "authored-estimate", "reference": "campbell-gilbert-myers-2021"}],
        "assumptions": [
            T("Trombone, stand and case are acoustic and passive: the trombone brass, the stand steel and the case shell each state their nameplate as 0 W passive. All regions are inert surfaces in a shop at 21 degC without sun; the bell counts its inside, which the room air and the breath reach, the tubes only their outside; the lining of the closed case is exposed by 2 %, the rubber cone under the bell by 45 %.", "Posaune, Ständer und Koffer sind akustisch und passiv: Posaunenmessing, Ständerstahl und Kofferschale nennen ihr Typenschild als 0 W passiv. Alle Regionen sind träge Flächen in einem Laden bei 21 °C ohne Sonne; das Schallstück zählt seine Innenseite, die Raumluft und Atem erreichen, die Rohre nur ihre Außenseite; die Auskleidung des geschlossenen Koffers liegt zu 2 % frei, der Gummikegel unter dem Schallstück zu 45 %."),
            T("Played: the breath of the player (about 0.4 l/s at a mezzo-forte, exhaled near 34 degC and saturated, cooled to about 26 degC after 2.7 m of brass, where part of its vapour condenses as the water the player lets out at the water key) leaves at the bell as a stream 5 K above the room; the left hand covers 40 % of the worn brass at 33 degC, hands and neck 2 to 3 % of the lacquered brass and of the nickel silver, the lips 15 % of the mouthpiece at 35 degC. Aged surfaces: yellowed clear lacquer on brass emits about 0.6, the bare tarnished brass under the hand 0.3 instead of 0.05 to 0.1 when polished, tarnished nickel silver 0.15, worn silver plating 0.06, scuffed PVC tolex 0.92, chipped black powder coat 0.88; all are authored estimates from the cited emissivity tables.", "Gespielt: der Atem des Spielers (etwa 0,4 l/s im Mezzoforte, nahe 34 °C und gesättigt ausgeatmet, nach 2,7 m Messing auf etwa 26 °C abgekühlt, wobei ein Teil des Dampfs als das Wasser kondensiert, das der Spieler an der Wasserklappe ablässt) tritt am Schallstück als Strom 5 K über der Raumluft aus; die linke Hand bedeckt 40 % des abgegriffenen Messings bei 33 °C, Hände und Hals 2 bis 3 % des lackierten Messings und des Neusilbers, die Lippen 15 % des Mundstücks bei 35 °C. Gealterte Oberflächen: vergilbter Klarlack auf Messing emittiert etwa 0,6, das blanke, angelaufene Messing unter der Hand 0,3 statt 0,05 bis 0,1 poliert, angelaufenes Neusilber 0,15, abgeriebene Versilberung 0,06, verschrammtes PVC-Tolex 0,92, abgeplatzte schwarze Pulverbeschichtung 0,88; alle sind Schätzungen des Autors nach den zitierten Emissionsgradtabellen."),
        ],
    }


# ---------------------------------------------------------------- volumes
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def tex_box(sid, bone_id, material, region, size, at):
    """🩹️ A thermal-only texture patch for a region a coarse scale cannot show as a body of its own."""
    return {"id": sid, "kind": "box", "bone": bone_id, "material": material, "role": "texture", "tone": 0.5, "size": [r6(c) for c in size], "transform": {"translation": [r6(c) for c in at]}, "texture": True, "region": region}


def breath_outlet(depth):
    """💨️ The breath outlet: a disc across the bell throat where the stream leaves, tagged for the emitter."""
    return {"id": "th-breath-bell", "kind": "revolve", "bone": "bell", "material": "brass-lacquer", "role": "detail", "tone": 0.2, "region": "trombone-brass", "tags": ["emitter", "breath-bell"], "profile": [[r6(BREATH_U - depth), BREATH_R], [BREATH_U, BREATH_R]], "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}


def thermal_list(plist, s):
    """♨️ The thermal list: references to the body solids of every region, patches for the regions a coarse scale merges, and the breath outlet in the bell."""
    out = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in plist if p.solid3d and p.region and not (p.flags.get("texture") and p.region != "worn-brass")]
    have = {p.region for p in plist if p.solid3d and p.region}
    lh = CASE_TOP - CASE_SPLIT
    neck_r = {50: 0.0072, 100: 0.0080, 200: 0.0090, 500: 0.0130}[s]
    head_v = {50: 0.0, 100: 0.0100, 200: 0.0150, 500: 0.0100}[s]
    patches = {
        "worn-brass": ("bell-section", "brass-worn", (0.090, 0.0008, 0.014), (-0.105, neck_r + 0.0004, 0.0)),
        "mouthpiece": ("slide", "silver-plate", (0.050, 0.0008, 0.030), (-0.030, head_v + 0.0004, D - 0.008)),
        "stand-padding": ("stand", "rubber-felt", (0.050, 0.0008, 0.050), (0.670, 0.0364, 0.0)),
        "case-lining": ("case-lid", "foam-plush", (0.700, 0.0008, 0.200), (0.400, lh - 0.0304 if s == 200 else -0.0004, -CASE_HW)),
    }
    for rid, (b, material, size, at) in patches.items():
        if rid not in have:
            out.append(tex_box(f"th-{rid}", b, material, rid, size, at))
    out.append(breath_outlet(FEATURE[s]))
    return out


STRUCT_MEMBERS = {
    50: {"mast": "stand", "peg-tube": "stand-peg", "bell-cone": "stand-peg", "lock-nut": "slide", "receiver": "slide", "barrel-a": "slide", "barrel-b": "slide", "leg-1": "leg-1", "leg-2": "leg-2", "leg-3": "leg-3", "case-bottom": "case", "case-walls": "case", "lid-rim": "case-lid", "lid-top": "case-lid",
         "inner-a": "slide", "inner-b": "trombone", "inner-brace": "slide", "mouthpiece": "mouthpiece", "outer-a": "outer-slide", "outer-b": "outer-slide", "slide-bow": "outer-slide", "grip-brace": "outer-slide", "gooseneck": "bell-section", "brace-front": "bell-section", "brace-rear": "bell-section", "tuning-crook": "bell-section", "bell-stem": "bell", "bell-flare": "bell"},
    100: {"mast": "stand", "peg-tube": "stand-peg", "bell-cone": "stand-peg", "leg-1": "leg-1", "leg-2": "leg-2", "leg-3": "leg-3", "case-bottom-and-pad": "case", "case-walls": "case", "lid-rim": "case-lid", "lid-top": "case-lid",
          "inner-a": "slide", "inner-b": "trombone", "sleeve-a": "slide", "sleeve-b": "slide", "inner-brace": "slide", "mouthpiece": "mouthpiece", "outer-slide": "outer-slide", "grip-brace": "outer-slide", "gooseneck": "bell-section", "brace-front": "bell-section", "brace-rear": "bell-section", "tuning-crook": "bell-section", "bell-stem": "bell", "bell-flare": "bell"},
    200: {"post": "stand", "cone": "stand-peg", "leg-1": "leg-1", "leg-2": "leg-2", "leg-3": "leg-3", "case-floor": "case", "case-walls": "case", "lid-rim": "case-lid", "lid-top": "case-lid",
          "inner-a": "slide", "inner-b": "trombone", "sleeve-a": "slide", "sleeve-b": "slide", "inner-brace": "slide", "mouthpiece": "mouthpiece", "outer-slide": "outer-slide", "neck-and-bow": "bell-section", "bell": "bell"},
    500: {"post": ["stand", "stand-peg"], "leg-1": "leg-1", "leg-2": "leg-2", "leg-3": "leg-3", "case-base": "case", "lid": "case-lid", "inner-a": "slide", "inner-b": "trombone", "inner-brace": "slide", "mouthpiece": "mouthpiece", "outer-slide": "outer-slide", "neck-and-bow": "bell-section", "bell": "bell"},
}


def marker(sid, bone_id, at, r, member, part, material="brass-lacquer"):
    """📌️ A joint or mass marker of the structure list."""
    return {"id": sid, "kind": "ellipsoid", "bone": bone_id, "material": material, "role": "detail", "tone": 0.25, "radii": [r6(r)] * 3, "transform": {"translation": [r6(c) for c in at]}, "member": member, "part": part}


def structure_list(plist, s):
    """🏗️ The structure list: mast, peg and legs of the stand, the case shell and lid, the two slide frames and the bell section with its bell as members; joints at the hub, on the bell seat, at the bell lock and along the hinge; mass marks at the centres of mass."""
    f = FEATURE[s]
    out = []
    for p in plist:
        m = STRUCT_MEMBERS[s].get(p.id)
        if m:
            out.append({"id": f"st-{p.id}", "of": p.id, "member": m, "part": "member"} if isinstance(m, str) else {"id": f"st-{p.id}", "of": p.id, "member": m[0], "members": m[1:], "part": "member"})
    jr = max(f * 0.8, 0.010)
    out.append(marker("joint-hub", "stand", (HUB_Y, 0.0, 0.0), max(jr, 0.024), "stand", "joint", "steel-black"))
    seat = "stand-peg" if s < 500 else "stand"
    out.append(marker("joint-bell-seat", seat, (0.166 if seat == "stand-peg" else MAST_TOP + 0.166, 0.0, 0.0), max(jr, 0.040), seat, "joint", "rubber-felt"))
    out.append(marker("joint-bell-lock", "slide", (0.0, 0.0, 0.0), max(jr, 0.013), "slide", "joint", "nickel-silver"))
    out.append({"id": "joint-hinge", "kind": "capsule", "bone": "case", "material": "nickel-steel", "role": "detail", "tone": 0.25, "p0": [0.10, CASE_SPLIT, CASE_HW], "p1": [0.52, CASE_SPLIT, CASE_HW], "r0": r6(jr), "r1": r6(jr), "member": "case", "part": "joint"})
    rr = f * 0.6
    for b, bones, material in (("stand", STAND_BONES, "steel-black"), ("case", ("case",), "case-ply-tolex"), ("case-lid", ("case-lid",), "case-ply-tolex"), ("slide", ("slide", "mouthpiece"), "nickel-silver"), ("outer-slide", ("outer-slide", "water-key"), "nickel-silver"), ("bell-section", ("bell-section", "tuning-slide"), "brass-lacquer"), ("bell", ("bell",), "brass-lacquer")):
        c = com_in(bones, b)
        out.append(marker(f"mass-{b}", b, (c[0], 0.0, 0.0) if b in ("slide", "outer-slide", "bell-section") else c, rr, b, "mass", material))
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature. Stand: hub, 25 mm mast, clamp with wing screw, 19 mm peg tube in the mast, the rubber bell cone turned to its real profile with a 84 mm seat that stays inside the bell wall, three 16 mm legs on their own bones with rubber feet. Case: 6 mm plywood bottom and wall ring of the coffin outline, pad, two foam rests, aluminium closure band, two latches, two hinges, handle on two posts, four feet; lid ring, top and lid foam on the lid bone; torn tolex, end scuff, sticker ghost and lid scuff as texture sheets 0.4 mm proud. Trombone: two chromed inner tubes, cork barrels, inner brace, mouthpiece receiver and bell lock nut on the slide bone; the outer slide with two tubes, ferrules, bow, grip brace, knob and the water key on its own bone; gooseneck, bell receiver, two braces and the tuning-slide sleeves; the tuning crook with its brace on its bone; the bell as a spun shell of 0.5 mm from the tuning slide to 70 mm before the rim, the last 70 mm as a closed 0.5 mm mesh shell with the dent pressed 9 mm into the flare over 52 mm by 56 degrees, the wired bead as a declared slender ring; bare-brass wear sleeves on the gooseneck and the bell stem as textures; the turned mouthpiece with its open cup.", "Körper für das 7,5-mm-Merkmal. Ständer: Nabe, 25-mm-Mast, Klemme mit Flügelschraube, 19-mm-Zapfenrohr im Mast, der Gummikegel für das Schallstück nach seinem wirklichen Profil gedreht mit 84-mm-Sitz, der innerhalb der Schallstückwand bleibt, drei 16-mm-Beine auf eigenen Knochen mit Gummifüßen. Koffer: 6-mm-Sperrholzboden und Wandring im Sargumriss, Einlage, zwei Schaumauflagen, Aluminium-Schließprofil, zwei Schlösser, zwei Scharniere, Griff auf zwei Haltern, vier Füße; Deckelring, Deckelplatte und Deckelschaum auf dem Deckelknochen; eingerissenes Tolex, Schramme am Ende, Aufkleberschatten und Deckelschramme als Texturflächen 0,4 mm erhaben. Posaune: zwei verchromte Innenrohre, Korkhülsen, Innensteg, Mundstückaufnahme und Überwurfmutter auf dem Zugknochen; der Außenzug mit zwei Rohren, Zwingen, Bogen, Griffsteg, Knopf und der Wasserklappe auf eigenem Knochen; Halsrohr, Schallstückaufnahme, zwei Stege und die Hülsen des Stimmzugs; der Stimmzugbogen mit seinem Steg auf seinem Knochen; das Schallstück als gedrückte Schale von 0,5 mm vom Stimmzug bis 70 mm vor dem Rand, die letzten 70 mm als geschlossene 0,5-mm-Netzschale mit der 9 mm in die Stürze gedrückten Delle über 52 mm mal 56 Grad, der Drahtwulst als deklarierter schlanker Ring; blanke Abriebhülsen an Halsrohr und Schallstückrohr als Texturen; das gedrehte Mundstück mit seinem offenen Kessel."),
        T("Thermal: references to the body solids of nine regions and the breath outlet as a disc across the bell throat tagged for the emitter. Structure: mast, peg tube and legs of the stand, the case panels, the inner and outer slide frames, gooseneck, braces, tuning crook and bell as members on their bones; joints at the hub, on the bell seat of the cone, at the bell lock and along the hinge; mass marks at the centres of mass, those of the two slide frames and of the bell section set on their nearest tube.", "Thermik: Verweise auf die Körper von neun Regionen und der Atemauslass als Scheibe quer in der Schallstückkehle, für den Emitter markiert. Tragwerk: Mast, Zapfenrohr und Beine des Ständers, die Kofferplatten, Innen- und Außenzugrahmen, Halsrohr, Stege, Stimmzugbogen und Schallstück als Stäbe auf ihren Knochen; Gelenke an der Nabe, am Schallstücksitz des Kegels, am Schallstückverschluss und entlang des Scharniers; Massenmarken in den Schwerpunkten, die der zwei Zugrahmen und des Schallstückteils auf ihr nächstes Rohr gesetzt."),
    ],
    100: [
        T("Body drawn anew for the 15 mm feature: the stand as a turned post with hub and clamp, the peg with its cone and three legs with their feet as one tube each; the case as a 30 mm bottom with its pad, wall ring, handle on one mount, lid ring, top and foam; the trombone with tubes at 15 to 16 mm, the outer slide one closed loop, barrels, receiver and lock nut one sleeve on each tube with the inner brace between them, the grip brace, the mouthpiece with its open cup, gooseneck, tuning crook and the bell as a spun shell of 1 mm whose last 70 mm are a closed mesh shell with the dent (9 mm deep, 52 mm long, 63 mm wide) and its drawn mark; the bare brass on gooseneck and bell stem stays as two texture sleeves; latches, hinges, feet, ferrules, knob, water key and the case marks are omitted.", "Körper für das 15-mm-Merkmal neu gezeichnet: der Ständer als gedrehter Pfosten mit Nabe und Klemme, der Zapfen mit seinem Kegel und drei Beine samt Füßen als je ein Rohr; der Koffer als 30-mm-Boden mit Einlage, Wandring, Griff auf einem Halter, Deckelring, Deckelplatte und Schaum; die Posaune mit Rohren von 15 bis 16 mm, der Außenzug eine geschlossene Schleife, Hülsen, Aufnahme und Überwurfmutter je eine Hülse auf jedem Rohr mit dem Innensteg dazwischen, der Griffsteg, das Mundstück mit seinem offenen Kessel, Halsrohr, Stimmzugbogen und das Schallstück als gedrückte Schale von 1 mm, deren letzte 70 mm eine geschlossene Netzschale mit der Delle (9 mm tief, 52 mm lang, 63 mm breit) und ihrer gezeichneten Marke sind; das blanke Messing an Halsrohr und Schallstückrohr bleibt als zwei Texturhülsen; Schlösser, Scharniere, Füße, Zwingen, Knopf, Wasserklappe und die Kofferspuren entfallen."),
        T("Thermal: the body solids by region; the worn brass is the two texture sleeves, the breath outlet is a 15 mm disc. Structure as at 1:50 with the merged members.", "Thermik: die Körper nach Region; das abgegriffene Messing sind die zwei Texturhülsen, der Atemauslass ist eine 15-mm-Scheibe. Tragwerk wie bei 1:50 mit den zusammengefassten Stäben."),
    ],
    200: [
        T("Body for the 30 mm feature: the stand as one post from hub to cone, the cone and three 20 mm legs; the case as a tray with a 32 mm floor, a block handle and the lid as ring and 30 mm slab; the trombone as a closed loop of 18 mm tube over two inner tubes with one sleeve on each and one brace of 22 mm between them, the mouthpiece as a stepped plug, the gooseneck with the tuning bow as one tube and the bell as one shell of 2 mm.", "Körper für das 30-mm-Merkmal: der Ständer als ein Pfosten von der Nabe bis zum Kegel, der Kegel und drei 20-mm-Beine; der Koffer als Schale mit 32-mm-Boden, Blockgriff und dem Deckel als Ring und 30-mm-Platte; die Posaune als geschlossene Schleife aus 18-mm-Rohr über zwei Innenrohren mit je einer Hülse und einem Steg von 22 mm dazwischen, das Mundstück als abgesetzter Zapfen, das Halsrohr mit dem Stimmzugbogen als ein Rohr und das Schallstück als eine Schale von 2 mm."),
        T("Thermal: body solids by region with patches for the worn brass and the lining; breath outlet 30 mm. Structure: post, legs, tray, lid, slide loop, neck and bell.", "Thermik: Körper nach Region mit Flächen für abgegriffenes Messing und Auskleidung; Atemauslass 30 mm. Tragwerk: Pfosten, Beine, Schale, Deckel, Zugschleife, Hals und Schallstück."),
    ],
    500: [
        T("Body for the 75 mm feature, a few clean filled masses: the stand as a post widened from 25 to 40 mm with the cone as its head and three legs widened from 16 to 30 mm; the case base and lid as two filled blocks with a flat bar of 150 x 32 x 30 mm for the handle; the outer slide as one open loop of 24 mm tube over two inner tubes of 19 mm, one brace of 24 mm between them and the mouthpiece as a stepped plug; the neck with its bow as one tube widened from 14 to 26 mm; the bell as one filled flare.", "Körper für das 75-mm-Merkmal, wenige saubere gefüllte Massen: der Ständer als von 25 auf 40 mm verbreiterter Pfosten mit dem Kegel als Kopf und drei von 16 auf 30 mm verbreiterten Beinen; Kofferunterteil und Deckel als zwei gefüllte Blöcke mit einer flachen Leiste von 150 x 32 x 30 mm als Griff; der Außenzug als eine offene Schleife aus 24-mm-Rohr über zwei Innenrohren von 19 mm, ein Steg von 24 mm dazwischen und das Mundstück als abgesetzter Zapfen; der Hals mit seinem Bogen als ein von 14 auf 26 mm verbreitertes Rohr; das Schallstück als ein gefüllter Trichter."),
        T("Thermal: the masses by region with patches for padding, lining and worn brass; breath outlet 30 mm. Structure: post, legs, the two case blocks, the inner tubes with their brace, the slide loop, neck and bell.", "Thermik: die Massen nach Region mit Flächen für Polster, Auskleidung und abgegriffenes Messing; Atemauslass 30 mm. Tragwerk: Pfosten, Beine, die zwei Kofferblöcke, die Innenrohre mit ihrem Steg, die Zugschleife, Hals und Schallstück."),
    ],
}


def volume(s):
    """📚️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist if p.solid3d], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.15, "texture": 0.1, "glazing": None, "ground": 0.25}, 200: {"body": 0.2, "detail": 0.15, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REP_DECISIONS = {
    50: {
        "silhouette": T("A tenor trombone hanging bell down on its tripod stand, 1.18 m high: the 203 mm bell over the rubber cone, the two slide tubes beside the mast down to the knob 35 mm above the floor, the gooseneck and the tuning bow on top; behind it the closed coffin case of 0.90 x 0.28 x 0.25 m on the floor. Every part is drawn as the solid it is (extrusions, tubes and revolves placed with the bones), so the trombone lifted off the stand, carried or played and the slide in any position are right in elevation, front and plan.", "Eine Tenorposaune, die mit dem Schallstück nach unten auf ihrem Dreibeinständer hängt, 1,18 m hoch: das 203-mm-Schallstück über dem Gummikegel, die zwei Zugrohre neben dem Mast hinab bis zum Knopf 35 mm über dem Boden, Halsrohr und Stimmzugbogen oben; dahinter der geschlossene Sargkoffer von 0,90 x 0,28 x 0,25 m auf dem Boden. Jedes Teil ist als der Körper gezeichnet, der es ist (Extrusionen, Rohre und Drehkörper, mit den Knochen platziert), so dass die vom Ständer gehobene, getragene oder gespielte Posaune und der Zug in jeder Lage in Ansicht, Vorderansicht und Grundriss stimmen."),
        "retained": T("Stand: hub, mast, clamp, wing screw, peg tube, bell cone, three legs and feet. Case: bottom, walls, pad, rests, closure band, latches, hinges, handle, posts, feet, lid rim, top and foam. Trombone: inner tubes, barrels, inner brace, receiver, lock nut, mouthpiece, outer tubes, ferrules, bow, grip brace, knob, water key with cup and saddle, gooseneck, bell receiver, braces, tuning sleeves, tuning crook and brace, bell stem, flare and bead. Traces of use: the dent in the flare with its crease, bare brass on gooseneck and bell stem, torn tolex, end scuff, sticker ghost and lid scuff.", "Ständer: Nabe, Mast, Klemme, Flügelschraube, Zapfenrohr, Schallstückkegel, drei Beine und Füße. Koffer: Boden, Wände, Einlage, Auflagen, Schließprofil, Schlösser, Scharniere, Griff, Halter, Füße, Deckelrand, Deckelplatte und Schaum. Posaune: Innenrohre, Hülsen, Innensteg, Aufnahme, Überwurfmutter, Mundstück, Außenrohre, Zwingen, Bogen, Griffsteg, Knopf, Wasserklappe mit Teller und Bock, Halsrohr, Schallstückaufnahme, Stege, Stimmzughülsen, Stimmzugbogen und Steg, Schallstückrohr, Stürze und Wulst. Gebrauchsspuren: die Delle in der Stürze mit ihrem Knick, blankes Messing an Halsrohr und Schallstückrohr, eingerissenes Tolex, Schramme am Ende, Aufkleberschatten und Deckelschramme."),
        "merged": T("The slide lock is part of the cork barrel; the leg hinges are the hub; the stockings of the inner tubes are the tubes.", "Die Zugsicherung ist Teil der Korkhülse; die Beingelenke sind die Nabe; die Schuhe der Innenrohre sind die Rohre."),
        "omitted": T("The bore of tubes and mouthpiece, the cork and spring of the water key, brace flanges and the lining seams, which no view sees or which are under 7.5 mm.", "Die Bohrung von Rohren und Mundstück, Kork und Feder der Wasserklappe, Stegflansche und die Nähte der Auskleidung, die keine Ansicht sieht oder die unter 7,5 mm liegen."),
        "thinElements": T("Slide tubes of 13 to 14.5 mm, braces 11 mm, the 4.4 mm water key lever, the 4 mm bead and the 6 mm plywood at true size; wear, tear and the dent crease are 0.1 mm texture outlines.", "Zugrohre von 13 bis 14,5 mm, Stege 11 mm, der 4,4-mm-Hebel der Wasserklappe, der 4-mm-Wulst und das 6-mm-Sperrholz in wahrer Größe; Abrieb, Riss und der Knick der Delle sind Texturumrisse von 0,1 mm."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.25 mm, detail 0.18 mm, texture 0.1 mm, ground 0.35 mm; black tolex, steel and rubber dark, the red velour middle, lacquered brass light, nickel silver, chrome and the silver mouthpiece lightest.", "Körperstift 0,25 mm, Detail 0,18 mm, Textur 0,1 mm, Boden 0,35 mm; schwarzes Tolex, Stahl und Gummi dunkel, der rote Velours mittel, lackiertes Messing hell, Neusilber, Chrom und das Silbermundstück am hellsten."),
        "overlays": T("Nine regions: stand steel, stand padding, case shell, lining, hardware, lacquered brass, slide nickel silver, worn brass and mouthpiece; each drawn shape names its region.", "Neun Regionen: Ständerstahl, Ständerpolster, Kofferschale, Auskleidung, Beschläge, lackiertes Messing, Neusilber des Zugs, abgegriffenes Messing und Mundstück; jede gezeichnete Form nennt ihre Region."),
    },
    100: {
        "silhouette": T("The trombone on its stand and the case behind it, drawn anew for 1:100: post, cone and three legs; the slide as one closed loop with its grip brace, the two sleeves with the inner brace, the gooseneck, the tuning bow and the bell with the dent as a small mark.", "Die Posaune auf ihrem Ständer und der Koffer dahinter, für 1:100 neu gezeichnet: Pfosten, Kegel und drei Beine; der Zug als eine geschlossene Schleife mit Griffsteg, die zwei Hülsen mit dem Innensteg, Halsrohr, Stimmzugbogen und das Schallstück mit der Delle als kleiner Marke."),
        "retained": T("Post, peg with cone, legs; case bottom, walls, handle, lid rim, top, foam; inner tubes, two sleeves, inner brace, mouthpiece, outer slide loop, grip brace, gooseneck, two braces, tuning crook, bell with the dent in its flare, the dent mark and the two bare-brass sleeves; closure band.", "Pfosten, Zapfen mit Kegel, Beine; Kofferboden, Wände, Griff, Deckelrand, Deckelplatte, Schaum; Innenrohre, zwei Hülsen, Innensteg, Mundstück, Außenzugschleife, Griffsteg, Halsrohr, zwei Stege, Stimmzugbogen, Schallstück mit der Delle in der Stürze, die Dellenmarke und die zwei blanken Messinghülsen; Schließprofil."),
        "merged": T("Hub, mast and clamp into one post; peg tube and cone; legs and feet; barrels, receiver and lock nut into one sleeve on each tube; outer tubes, ferrules and bow into one loop; sleeves into gooseneck and crook; stem, flare and bead into one bell.", "Nabe, Mast und Klemme zu einem Pfosten; Zapfenrohr und Kegel; Beine und Füße; Hülsen, Aufnahme und Überwurfmutter zu je einer Hülse auf jedem Rohr; Außenrohre, Zwingen und Bogen zu einer Schleife; Hülsen in Halsrohr und Bogen; Rohr, Stürze und Wulst zu einem Schallstück."),
        "omitted": T("Latches, hinges, feet, rests, knob, water key, tuning brace and the marks on the case.", "Schlösser, Scharniere, Füße, Auflagen, Knopf, Wasserklappe, Stimmzugsteg und die Spuren am Koffer."),
        "thinElements": T("Slide tubes widened from 14.5 to 16 mm, braces from 11 to 15 mm; the 6 mm shell at true size through the 0.2 mm pen.", "Zugrohre von 14,5 auf 16 mm verbreitert, Stege von 11 auf 15 mm; die 6-mm-Schale in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.2 mm, detail 0.15 mm, texture 0.1 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Detail 0,15 mm, Textur 0,1 mm, Boden 0,25 mm."),
        "overlays": T("The same nine regions; the legs carry the padding of their feet with the steel.", "Dieselben neun Regionen; die Beine tragen das Polster ihrer Füße mit dem Stahl."),
    },
    200: {
        "silhouette": T("A trombone on a tripod and a long box behind it: post, cone, three legs; a slim loop for the slide with one brace under the mouthpiece, the neck curving over the top into the bell.", "Eine Posaune auf einem Dreibein und ein langer Kasten dahinter: Pfosten, Kegel, drei Beine; eine schlanke Schleife für den Zug mit einem Steg unter dem Mundstück, der Hals, der oben in das Schallstück umbiegt."),
        "retained": T("Post, cone, legs; case floor, walls, handle, lid rim and top; inner tubes, sleeves, inner brace, mouthpiece, slide loop, neck with bow, bell.", "Pfosten, Kegel, Beine; Kofferboden, Wände, Griff, Deckelrand und Deckelplatte; Innenrohre, Hülsen, Innensteg, Mundstück, Zugschleife, Hals mit Bogen, Schallstück."),
        "merged": T("Mast and peg tube into one post; barrels, receiver and lock nut into one sleeve on each tube, inner brace and grip brace into one brace; gooseneck, sleeves and tuning crook into one tube; pad and bottom into the floor, foam and top into the lid slab.", "Mast und Zapfenrohr zu einem Pfosten; Hülsen, Aufnahme und Überwurfmutter zu je einer Hülse auf jedem Rohr, Innensteg und Griffsteg zu einem Steg; Halsrohr, Hülsen und Stimmzugbogen zu einem Rohr; Einlage und Boden zum Kofferboden, Schaum und Deckelplatte zur Deckelplatte."),
        "omitted": T("The braces of the bell section, the dent, all hardware but the handle, and all texture.", "Die Stege des Schallstückteils, die Delle, alle Beschläge außer dem Griff und alle Texturen."),
        "thinElements": T("Slide tubes widened from 14.5 to 18 mm, legs from 16 to 20 mm; drawn through the 0.2 mm pen.", "Zugrohre von 14,5 auf 18 mm, Beine von 16 auf 20 mm verbreitert; über den 0,2-mm-Stift gezeichnet."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.2 mm, detail 0.15 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Detail 0,15 mm, Boden 0,25 mm."),
        "overlays": T("The neck carries the worn brass with the lacquered brass, the lid slab the lining with the shell.", "Der Hals trägt das abgegriffene Messing mit dem lackierten, die Deckelplatte die Auskleidung mit der Schale."),
    },
    500: {
        "silhouette": T("The sign of a trombone on its stand, 2.4 mm high on paper: a filled flare over a short post on three strokes, a narrow loop for the slide beside it with the mouthpiece on its free end and the hook of the neck on top; behind it a filled coffin block of 1.8 x 0.6 mm.", "Das Zeichen einer Posaune auf ihrem Ständer, 2,4 mm hoch auf dem Papier: ein gefüllter Trichter über einem kurzen Pfosten auf drei Strichen, eine schmale Schleife für den Zug daneben mit dem Mundstück am freien Ende und der Haken des Halses oben; dahinter ein gefüllter Sargblock von 1,8 x 0,6 mm."),
        "retained": T("Post, three legs, case base, handle, lid, inner tubes, inner brace, mouthpiece, slide loop, neck with bow, bell.", "Pfosten, drei Beine, Kofferunterteil, Griff, Deckel, Innenrohre, Innensteg, Mundstück, Zugschleife, Hals mit Bogen, Schallstück."),
        "merged": T("Hub, mast, peg and cone into the post; walls, floor and lining into the base block; lid rim, top and foam into the lid block; both outer tubes, ferrules and bow into one loop; barrels, receiver and lock nut into the inner tubes; the two slide braces into one; stem and flare into one filled bell.", "Nabe, Mast, Zapfen und Kegel zum Pfosten; Wände, Boden und Auskleidung zum Unterteilblock; Deckelrand, Deckelplatte und Schaum zum Deckelblock; beide Außenrohre, Zwingen und Bogen zu einer Schleife; Hülsen, Aufnahme und Überwurfmutter zu den Innenrohren; die zwei Zugstege zu einem; Rohr und Stürze zu einem gefüllten Schallstück."),
        "omitted": T("The hollow of bell and case, the braces of the bell section, the dent and all hardware but the handle.", "Die Höhlung von Schallstück und Koffer, die Stege des Schallstückteils, die Delle und alle Beschläge außer dem Griff."),
        "thinElements": T("Widened for the print: the slide tubes from 14.5 to 24 mm at their true spacing of 98 mm, the neck from 14 to 26 mm, the post from 25 to 40 mm, the legs from 16 to 30 mm, the handle from 120 x 18 mm to a bar of 150 x 32 mm; the body pen of 0.2 mm carries them to the print feature.", "Für den Druck verbreitert: die Zugrohre von 14,5 auf 24 mm in ihrem wahren Abstand von 98 mm, der Hals von 14 auf 26 mm, der Pfosten von 25 auf 40 mm, die Beine von 16 auf 30 mm, der Griff von 120 x 18 mm zu einer Leiste von 150 x 32 mm; der Körperstift von 0,2 mm trägt sie auf das Druckmerkmal."),
        "hatching": T("None.", "Keine."),
        "styles": T("Stand 0.16, case 0.12 to 0.14, nickel silver 0.84 to 0.9, brass 0.72 to 0.78; one body pen of 0.2 mm.", "Ständer 0,16, Koffer 0,12 bis 0,14, Neusilber 0,84 bis 0,9, Messing 0,72 bis 0,78; ein Körperstift von 0,2 mm."),
        "overlays": T("The post carries steel and padding, the base block shell and lining, the neck brass and worn brass.", "Der Pfosten trägt Stahl und Polster, der Unterteilblock Schale und Auskleidung, der Hals Messing und abgegriffenes Messing."),
    },
}
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}


def representation(s):
    """🗺️ One authored representation: the solid-placed shapes in elevation, front and plan, each view painted farthest first by the rest-pose nearness of the part; what lies inside another part is painted before it."""
    plist = [p for p in parts(s) if p.draw]
    fr = frames({})
    geometry = {}
    for view, near in NEARNESS.items():
        def key(k):
            q = [near(world(fr, plist[k].bone, x)) for x in part_points(plist[k])]
            return (sum(q) / len(q) + plist[k].order + (0.0005 if plist[k].role == "texture" else 0.0), k)
        shapes = []
        for rank, k in enumerate(sorted(range(len(plist)), key=key)):
            sh = plist[k].shape(2.0 + rank * 0.01)
            if plist[k].role == "texture":
                sh["filled"] = False
            shapes.append(sh)
        geometry[view] = shapes
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": [], "geometry": geometry, "decisions": REP_DECISIONS[s]}


# ---------------------------------------------------------------- rig masses and sections
def finish_rig():
    """🩻️ Masses, sections and lengths into the rig."""
    by = {b["id"]: b for b in RIG_BONES}
    for bid, (m, c) in MASS.items():
        ref = "retailer-listings-2026" if bid in STAND_BONES else "wood-handbook-2010" if bid in CASE_BONES else "trombone-typical"
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": ref}
    by["stand"]["section"] = tube_section(0.0125, WALL_STEEL, "steel-black", "Mast, 25 mm steel tube of 1.2 mm wall", "Mast, 25-mm-Stahlrohr mit 1,2 mm Wand")
    by["stand-peg"]["section"] = tube_section(0.0095, WALL_STEEL, "steel-black", "Peg, 19 mm steel tube of 1.2 mm wall", "Zapfen, 19-mm-Stahlrohr mit 1,2 mm Wand")
    for i in range(3):
        by[f"leg-{i + 1}"]["section"] = tube_section(0.008, WALL_STEEL, "steel-black", "Leg, 16 mm steel tube of 1.2 mm wall", "Bein, 16-mm-Stahlrohr mit 1,2 mm Wand")
    w = 2 * CASE_HW
    for bid, h, en, de in (("case", CASE_SPLIT - CASE_Y0, "Open box section 280 x 140 mm of 6 mm plywood", "Offener Kastenquerschnitt 280 x 140 mm aus 6-mm-Sperrholz"), ("case-lid", CASE_TOP - CASE_SPLIT, "Tray section 280 x 100 mm of 6 mm plywood", "Schalenquerschnitt 280 x 100 mm aus 6-mm-Sperrholz")):
        by[bid]["section"] = {"areaM2": r6(w * h - (w - 2 * SHELL) * (h - SHELL)), "secondMomentM4": float(f"{(w * h ** 3 - (w - 2 * SHELL) * (h - SHELL) ** 3) / 12:.4e}"), "extremeFibreM": r6(h / 2), "material": "case-ply-tolex", "title": T(en, de)}
    for bid, ro, t, material, en, de in (("slide", R_IN, WALL_SLIDE, "chrome-nickel", "Two inner slide tubes 13.3 mm of 0.3 mm wall, 98 mm apart", "Zwei Innenzugrohre 13,3 mm mit 0,3 mm Wand im Abstand von 98 mm"), ("outer-slide", R_OUT, WALL_SLIDE, "nickel-silver", "Two outer slide tubes 14.5 mm of 0.3 mm wall, 98 mm apart", "Zwei Außenzugrohre 14,5 mm mit 0,3 mm Wand im Abstand von 98 mm")):
        a1 = math.pi * (ro ** 2 - (ro - t) ** 2)
        by[bid]["section"] = {"areaM2": float(f"{2 * a1:.4e}"), "secondMomentM4": float(f"{2 * math.pi / 4 * (ro ** 4 - (ro - t) ** 4) + 2 * a1 * (D / 2) ** 2:.4e}"), "extremeFibreM": r6(D / 2 + ro), "material": material, "title": T(en, de)}
    by["bell-section"]["section"] = tube_section(0.0070, WALL_NECK, "brass-lacquer", "Gooseneck, 14 mm brass tube of 0.5 mm wall", "Halsrohr, 14-mm-Messingrohr mit 0,5 mm Wand")
    by["bell"]["section"] = tube_section(0.0140, WALL_BELL, "brass-lacquer", "Bell stem at the front brace, 28 mm brass tube of 0.5 mm wall", "Schallstückrohr am vorderen Steg, 28-mm-Messingrohr mit 0,5 mm Wand")


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T(f"Stored, the trombone ({M_TROMBONE:.2f} kg) hangs with its bell on the rubber cone of the stand, which stands on three rubber feet on a circle of 0.27 m radius; the centre of mass of the trombone lies about 60 mm beside the mast, inside the triangle of the feet, and the case lies on four feet. Carried and played, the left hand round the inner slide brace and the front bell brace is the support of the trombone (pin); played, the lips press {LIP_N:.0f} N against the mouthpiece rim along the slide and the right hand rests with {HAND_N:.0f} N on the grip brace of the outer slide, whose centre of mass moves up to 0.56 m forward in the seventh position.", f"Gelagert hängt die Posaune ({M_TROMBONE:.2f} kg) mit dem Schallstück auf dem Gummikegel des Ständers, der auf drei Gummifüßen auf einem Kreis von 0,27 m Radius steht; der Schwerpunkt der Posaune liegt etwa 60 mm neben dem Mast, innerhalb des Dreiecks der Füße, und der Koffer liegt auf vier Füßen. Getragen und gespielt ist die linke Hand um Innenzugsteg und vorderen Schallstücksteg das Auflager der Posaune (Gelenk); gespielt drücken die Lippen mit {LIP_N:.0f} N entlang des Zugs gegen den Mundstückrand, und die rechte Hand liegt mit {HAND_N:.0f} N auf dem Griffsteg des Außenzugs, dessen Schwerpunkt in der siebten Lage bis zu 0,56 m nach vorn wandert."),
        T("The solver treats the asset as one rigid body, so in the carried and played poses the split between the floor under stand and case and the hand follows its equal-stiffness assumption, not separate bodies. Masses are thin-walled sections times length times density: slide tubes 0.3 mm of nickel silver (8700 kg/m3), gooseneck, tuning crook and bell 0.5 mm of brass (8530 kg/m3), 0.12 kg of solder, flanges, stockings, lock and tuning-slide legs placed on the gooseneck, a mouthpiece of 115 g; steel tubes of the stand 1.2 mm; 6 mm plywood of 480 kg/m3 for the case. All are authored estimates.", "Der Löser behandelt das Objekt als einen starren Körper, daher folgt in der getragenen und der gespielten Pose die Aufteilung zwischen dem Boden unter Ständer und Koffer und der Hand seiner Annahme gleicher Steifigkeit, nicht getrennten Körpern. Massen sind dünnwandige Querschnitte mal Länge mal Dichte: Zugrohre 0,3 mm Neusilber (8700 kg/m3), Halsrohr, Stimmzugbogen und Schallstück 0,5 mm Messing (8530 kg/m3), 0,12 kg Lot, Flansche, Schuhe, Verschluss und Stimmzugschenkel am Halsrohr, ein Mundstück von 115 g; Stahlrohre des Ständers 1,2 mm; 6-mm-Sperrholz mit 480 kg/m3 für den Koffer. Alle sind Schätzungen des Autors."),
    ],
    "clinical": False,
}


def build(areas):
    """🏁️ Assembles and writes the document."""
    finish_rig()
    (bx, by_, bz) = bounds(P50, {})
    tubing = sum(path_length(p.geo["path"]) for p in P50 if p.kind == "tube" and p.id in ("inner-a", "inner-b", "slide-bow", "gooseneck", "tuning-crook")) + (U_RIM - U_SLEEVE) + 0.06
    asset = {
        "id": "used-trombone",
        "category": "objects",
        "title": T("Used Tenor Trombone", "Gebrauchte Zugposaune"),
        "summary": T(
            f"A second-hand small-bore B flat tenor trombone as a used-instrument dealer or the depot of a music school or brass band offers it, cleaned, the slide oiled and ready to play again: 1.15 m long with a 203 mm bell of yellow brass, a 12.7 mm bore, a nickel-silver hand slide on chromed inner tubes and a tuning slide in the bell bow. It hangs bell down on a black tripod trombone stand, 1.18 m high, with its closed coffin-shaped plywood case of 0.90 m on the floor behind. Use has left a dent of 9 mm in the flare of the bell, bare tarnished brass where the left hand and the neck wore the lacquer off, a yellowed lacquer, dull nickel silver, and a case with torn tolex, scuffed ends and the ghost of a sticker. Poses: stored, case open, carried in the left hand, played standing; clips: lifting off the stand, and the slide through its seven positions.",
            f"Eine gebrauchte, eng mensurierte Tenorposaune in B, wie sie ein Gebrauchtinstrumentenhandel oder das Lager einer Musikschule oder Blaskapelle anbietet, gereinigt, der Zug geölt und wieder spielbereit: 1,15 m lang mit einem 203-mm-Schallstück aus Gelbmessing, 12,7 mm Bohrung, einem Neusilberzug auf verchromten Innenrohren und einem Stimmzug im Schallstückbogen. Sie hängt mit dem Schallstück nach unten auf einem schwarzen Dreibein-Posaunenständer, 1,18 m hoch, dahinter liegt ihr geschlossener, sargförmiger Sperrholzkoffer von 0,90 m auf dem Boden. Der Gebrauch hat eine 9 mm tiefe Delle in der Stürze hinterlassen, blankes, angelaufenes Messing, wo linke Hand und Hals den Lack abgerieben haben, vergilbten Lack, stumpfes Neusilber und einen Koffer mit eingerissenem Tolex, verschrammten Enden und dem Schatten eines Aufklebers. Posen: gelagert, Koffer offen, in der linken Hand getragen, im Stehen gespielt; Clips: vom Ständer heben und der Zug durch seine sieben Lagen."),
        "tags": TAGS,
        "provenance": with_source_statement({"author": "Semio staffage instrument authors (used and reclaimed completion, row 35)", "method": "handcrafted", "created": "2026-12-24", "references": REFS,
                       "notes": T(
                           f"Slide trombone (Hornbostel-Sachs 423.22), B flat tenor, small bore; modelled sounding length about {tubing:.2f} m of the real 2.7 m; {U_OUTER0 + L_OUTER + D / 2 + 0.0234 - U_NECK + E / 2 + 0.0098:.3f} m over tuning bow and slide knob, slide tubes {D * 1000:.0f} mm apart, bell axis {E * 1000:.0f} mm from the gooseneck in a plane at a right angle to the slide, bell 203 mm, seven slide positions at {', '.join(f'{e * 100:.1f}' for e in POSITIONS[1:])} cm from half the added length of an equal-tempered semitone on 2.70 m; {M_TROMBONE:.3f} kg with mouthpiece from thin-walled sections and 0.12 kg of fittings. Stand {M_STAND:.2f} kg, case {M_CASE:.2f} kg. Bore and bell diameter (0.500 inch, 8 inch), the instrument mass of about 1.5 kg and the height range, mass and bell stop of stands come from retailer listings read only as web search summaries on 2026-12-24; every other dimension (overall length, tube spacing, bell plane, flare profile, mouthpiece, case, stand geometry), every mass split, the forces and the thermal data are authored estimates or literature values recalled from memory; nothing was measured on an instrument. Traces of use: the dent in the bell flare, lacquer worn through on gooseneck and bell stem, yellowed lacquer, dull nickel silver, worn chrome and silver, a rubbed cone, chipped powder coat, torn tolex, scuffs and a sticker ghost. Nothing that stops it from being played.",
                           f"Zugposaune (Hornbostel-Sachs 423.22), Tenor in B, enge Mensur; modellierte klingende Länge etwa {tubing:.2f} m der wirklichen 2,7 m; {U_OUTER0 + L_OUTER + D / 2 + 0.0234 - U_NECK + E / 2 + 0.0098:.3f} m über Stimmzugbogen und Zugknopf, Zugrohre im Abstand von {D * 1000:.0f} mm, Schallstückachse {E * 1000:.0f} mm vom Halsrohr in einer Ebene im rechten Winkel zum Zug, Schallstück 203 mm, sieben Zuglagen bei {', '.join(f'{e * 100:.1f}' for e in POSITIONS[1:])} cm aus der halben Mehrlänge eines gleichstufigen Halbtons auf 2,70 m; {M_TROMBONE:.3f} kg mit Mundstück aus dünnwandigen Querschnitten und 0,12 kg Beschlägen. Ständer {M_STAND:.2f} kg, Koffer {M_CASE:.2f} kg. Bohrung und Schallstückdurchmesser (0,500 Zoll, 8 Zoll), die Instrumentenmasse von etwa 1,5 kg sowie Höhenbereich, Masse und Schallstückauflage von Ständern stammen aus Händlerangeboten, die am 24.12.2026 nur als Zusammenfassungen einer Websuche gelesen wurden; jedes andere Maß (Gesamtlänge, Rohrabstand, Schallstückebene, Stürzenprofil, Mundstück, Koffer, Ständergeometrie), jede Massenaufteilung, die Kräfte und die thermischen Daten sind Schätzungen des Autors oder aus dem Gedächtnis zitierte Literaturwerte; nichts wurde an einem Instrument gemessen. Gebrauchsspuren: die Delle in der Stürze, durchgeriebener Lack an Halsrohr und Schallstückrohr, vergilbter Lack, stumpfes Neusilber, abgeriebenes Chrom und Silber, ein blankgeriebener Kegel, abgeplatzte Pulverbeschichtung, eingerissenes Tolex, Schrammen und ein Aufkleberschatten. Nichts, was das Spielen verhindert.")}),
        "dimensions": {"heightM": round(by_[1] + 0.0098, 3), "widthM": round(bx[1] - bx[0], 3), "depthM": round(bz[1] - bz[0], 3), "massKg": round(M_TOTAL, 3)},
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
        "presentation": {"defaultPose": "stored", "defaultClip": "slide", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] masses { {b: round(m, 4) for b, (m, _) in MASS.items()} }")
    print(f"[DEBUG] total {M_TOTAL:.3f} trombone {M_TROMBONE:.3f} stand {M_STAND:.3f} case {M_CASE:.3f}; tubing {tubing:.2f} m; positions {[round(e, 3) for e in POSITIONS]}")
    print(f"[DEBUG] bounds stored {[[round(c, 3) for c in b] for b in (bx, by_, bz)]}")
    for name, pose in (("carried", CARRIED), ("played", PLAYED)):
        fr = frames(pose)
        print(f"[DEBUG] bounds {name} {[[round(c, 3) for c in b] for b in bounds(P50, pose)]} rim {[round(c, 3) for c in world(fr, 'mouthpiece', (MP_LEN, 0, 0))]} grip {[round(c, 3) for c in world(fr, 'slide', GRIP_LOCAL)]} bell {[round(c, 3) for c in world(fr, 'bell', (U_RIM, 0, 0))]}")
    fr = frames({})
    print(f"[DEBUG] rest bell rim {[round(c, 3) for c in world(fr, 'bell', (U_RIM, 0, 0))]} knob {[round(c, 3) for c in world(fr, 'outer-slide', (L_OUTER + D / 2 + 0.0234, 0, D / 2))]} mouthpiece rim {[round(c, 3) for c in world(fr, 'mouthpiece', (MP_LEN, 0, 0))]} dent {[round(c, 3) for c in world(fr, 'bell-dent', (0, 0, 0))]} foot {[round(c, 3) for c in world(fr, 'leg-2', (LEG_LEN, 0, 0))]} key {[round(c, 3) for c in world(fr, 'water-key', (0, 0.011, 0))]}")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} parts {len(pl)} mass {sum(p.mass for p in pl):.3f}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
