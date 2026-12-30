"""🎒️ Authoritative generator of the staffage asset `used-bagpipes`: every hand-chosen number of the used Great Highland bagpipe (bag in its tartan cover, chanter, blowpipe, two tenor drones, bass drone, cord and tassels) lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-bagpipes.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

Every physical part is defined once per scale in the rest frame of its bone (u along the bone, v its normal, w lateral) and written twice: as a 3D solid of the `volumes` lists and as a 2D shape of the same geometry (a loft, or a profile with a `solid` placement), so the three views and the model agree in every pose and clip instant. Each scale has its own hand-drawn part list, each view its own choice of inner lines.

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


def aim(u, hint):
    """🎯️ The rotation whose u is the given direction and whose v is the hint made normal to it (columns u, v, w)."""
    u = norm(u)
    d = sum(a * b for a, b in zip(hint, u))
    v = norm([h - d * a for h, a in zip(hint, u)])
    w = cross(u, v)
    return [[u[i], v[i], w[i]] for i in range(3)]


def rev_vol(profile):
    """🏺️ Volume of a revolve profile (axial, radial): closed through the axis when open, the ring when it is a closed loop."""
    return abs(sum(math.pi / 3 * (r0 * r0 + r0 * r1 + r1 * r1) * (a1 - a0) for (a0, r0), (a1, r1) in zip(profile, profile[1:])))


def rev_com(profile):
    """⚖️ Axial centre of a revolve profile, weighted by its discs."""
    m = sum(abs((r0 * r0 + r0 * r1 + r1 * r1) * (a1 - a0)) for (a0, r0), (a1, r1) in zip(profile, profile[1:]))
    return sum(abs((r0 * r0 + r0 * r1 + r1 * r1) * (a1 - a0)) * (a0 + a1) / 2 for (a0, r0), (a1, r1) in zip(profile, profile[1:])) / m if m else profile[0][0]


LIMB = [0.5, 0.5, 0.5, 0.5]
VIEWS = ("elevation", "front", "plan")


class Part:
    """🧩️ One physical part of one scale on one bone: its 3D solid and its 2D shape of the same geometry.

    Kinds (bone-local metres): `box` lo/hi (u, v, w); `pv` an extrusion of a (u, w) profile along v from v0 to v1; `ru` a revolve about the bone axis u of an open (closed through the axis) or closed-loop profile (axial, radial), drawn with `outline` (default the profile closed to the axis); `tube` a loft of round sections along a path of (u, w, r) in the plane v = `v`; `loft` a loft along u of superelliptic sections (u, w centre, half width along w, half depth along v, optionally their own v) about v = `v` with one `exponent`.
    `weights` carries a solid of the bag between its middle and the cheek the air pushes out, `of` draws a part in 2D as the one outline of the named solids.
    `views` names the views a part is drawn in, `solid3d` whether it is a solid of the volume, `region` one region id or the list of regions a merged mass stands for.
    """

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, pen=None, mass=0.0, com=None, extra=None, solid3d=True, views=VIEWS, filled=None, group=0, weights=None, of=None):
        self.id, self.bone, self.material, self.kind, self.geo = pid, bone, material, kind, geo
        self.regions = [region] if isinstance(region, str) else list(region or [])
        self.region = self.regions[0] if self.regions else None
        self.role, self.tone, self.flags, self.pen = role, tone, flags or {}, pen
        self.mass, self.com, self.extra, self.solid3d, self.views, self.group = mass, com, extra or {}, solid3d, views, group
        self.weights, self.of = weights, of
        self.filled = (role != "texture") if filled is None else filled

    def sections(self):
        """🍥️ The loft sections of a `tube` or a `loft`."""
        g = self.geo
        if self.kind == "tube":
            return [{"at": [r6(a), r6(g["v"]), r6(b)], "rx": r6(r), "ry": r6(r)} for a, b, r in g["path"]]
        return [{"at": [r6(q[0]), r6(q[4] if len(q) > 4 else g["v"]), r6(q[1])], "rx": r6(q[3]), "ry": r6(q[2]), "exponent": g["exponent"], "rotation": LIMB} for q in g["sections"]]

    def solid(self):
        """🧊️ The 3D solid of the part."""
        g = self.geo
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            s = {"kind": "box", "size": [r6(h - l) for l, h in zip(lo, hi)], "transform": {"translation": [r6((l + h) / 2) for l, h in zip(lo, hi)]}}
        elif self.kind == "pv":
            s = {"kind": "extrude", "profile": pts([(w, u) for u, w in ccw(g["profile"])]), "plane": "zx", "from": r6(g["v0"]), "to": r6(g["v1"])}
        elif self.kind == "ru":
            s = {"kind": "revolve", "profile": pts(g["profile"]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        else:
            s = {"kind": "loft", "sections": self.sections(), "capStart": True, "capEnd": True}
        out = {"id": self.id, **s, "bone": "bag" if self.weights else self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        if self.weights:
            out["weights"] = self.weights
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        out.update(self.extra)
        return out

    def shape(self, z):
        """✏️ The 2D shape of the part: a loft, or a profile with its `solid` placement (the same definition in elevation, front and plan)."""
        g = self.geo
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": self.filled, "tone": self.tone}
        if len(self.regions) == 1:
            shape["region"] = self.region
        elif self.regions:
            shape["regions"] = self.regions
        shape["material"] = self.material
        if self.pen is not None:
            shape["penMm"] = self.pen
        if self.of:
            shape.update({"kind": "body", "of": self.of})
            return shape
        if self.kind in ("tube", "loft"):
            shape.update({"kind": "loft", "sections": self.sections()})
            return shape
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            points, solid = ccw(rect(lo[0], hi[0], lo[2], hi[2])), {"kind": "extruded", "sweep": "v", "z0": r6(lo[1]), "z1": r6(hi[1])}
        elif self.kind == "pv":
            points, solid = ccw(g["profile"]), {"kind": "extruded", "sweep": "v", "z0": r6(g["v0"]), "z1": r6(g["v1"])}
        else:
            points = g.get("outline") or [(g["profile"][0][0], 0.0)] + list(g["profile"]) + [(g["profile"][-1][0], 0.0)]
            solid = {"kind": "revolved", "axisBone": self.bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}
        shape.update({"kind": "poly", "points": pts(points), "closed": True, "solid": solid})
        return shape

    def points(self):
        """🔬️ Sample points of the part in its bone frame for bounds and paint order."""
        g = self.geo
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            return [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
        if self.kind == "pv":
            return [(a, v, b) for a, b in g["profile"] for v in (g["v0"], g["v1"])]
        ring = [TAU * k / 12 for k in range(12)]
        if self.kind == "ru":
            return [(a, r * math.cos(t), r * math.sin(t)) for a, r in g["profile"] for t in ring]
        if self.kind == "tube":
            return [(a, g["v"] + r * math.cos(t), b + r * math.sin(t)) for a, b, r in g["path"] for t in ring]
        return [(q[0], (q[4] if len(q) > 4 else g["v"]) + q[3] * math.cos(t), q[1] + q[2] * math.sin(t)) for q in g["sections"] for t in ring]


# ---------------------------------------------------------------- reference numbers (report table)
RHO_BW, RHO_NS, RHO_IV, RHO_PL, RHO_CORD, RHO_LEATHER = 1270.0, 8700.0, 1350.0, 1420.0, 400.0, 900.0
BAG_Y, BAG_Z = 0.040, 0.213
PLANE_V = -0.010
TRAVEL = 0.055
CORE = [(-0.310, 0.0, 0.034, 0.014), (-0.298, 0.0, 0.062, 0.024), (-0.275, 0.0, 0.087, 0.032), (-0.235, 0.0, 0.108, 0.038), (-0.180, 0.0, 0.121, 0.040), (-0.110, 0.0, 0.125, 0.040), (-0.020, 0.0, 0.123, 0.040), (0.050, 0.006, 0.110, 0.040), (0.105, 0.020, 0.090, 0.039), (0.150, 0.034, 0.071, 0.037), (0.185, 0.052, 0.054, 0.036), (0.212, 0.074, 0.040, 0.033)]
AIR = [0.016, 0.034, 0.052, 0.072, 0.088, 0.092, 0.092, 0.086, 0.072, 0.053, 0.037, 0.033]
LAYERS = (0.25, 0.50, 0.75, 1.0)
NECK = [(0.165, 0.050, 0.036), (0.210, 0.085, 0.036), (0.240, 0.120, 0.034), (0.255, 0.155, 0.031)]
COLLAR = [(0.244, 0.130, 0.0335), (0.2590, 0.1643, 0.0300), (0.2629, 0.1734, 0.0270)]
CH_AT = (0.255, PLANE_V, 0.155)
CH_DIR = norm([0.015, 0.0, 0.035])
BP_AT = (0.0835, 0.0033, -0.0471)
BP_DIR = norm([0.329, -0.094, -0.940])
BP_TIP = 0.390
DR_AT = (-0.060, PLANE_V, -0.090)
DR_PITCH = 0.065
BASS_LEAN, OUTER_LEAN = -9.0, 8.0
T_TOP, B_MID, B_TOP = 0.295, 0.325, 0.270
T_END, B_END = 0.232, 0.300
CORD_R = 0.004
CORD_T, CORD_B = 0.340, 0.372
TASSEL_AT = (CORD_B - B_MID, -0.0175, 0.0)
TASSELS = (("a", 23.0, 0.200, 0.085), ("b", 33.0, 0.180, 0.075))
SOLE = 0.420
HOLES = (0.150, 0.178, 0.206, 0.234, 0.268, 0.296, 0.324)
THUMB = 0.135
ARM_N, LIP_N, HAND_N = 60.0, 5.0, 2.0
TASSEL_KG = 0.034
BLOW_PA = 7500.0

BW = {"material": "blackwood", "region": "blackwood", "tone": 0.22}
NI = {"material": "nickel-silver", "region": "nickel", "tone": 0.84}
IV = {"material": "imitation-ivory", "region": "ivory", "tone": 0.94}
COV = {"material": "tartan-cover", "region": "cover", "tone": 0.5}
WORN = {"material": "tartan-worn", "region": "cover-worn", "tone": 0.68}
LEA = {"material": "leather", "region": "leather", "tone": 0.36}
CORD = {"material": "cord-wool", "region": "cords", "tone": 0.6}
PL = {"material": "plastic-black", "region": "plastics", "tone": 0.1}
TEX = {"role": "texture", "flags": {"texture": True}}


def rv(pid, bone, profile, kw, rho=0.0, bore=0.0, role="body", outline=None, **more):
    """🪵️ A turned part: a revolve about its bone with the mass of its volume less its bore."""
    geo = {"profile": profile}
    if outline:
        geo["outline"] = outline
    length = max(a for a, _ in profile) - min(a for a, _ in profile)
    mass = max(rev_vol(profile) - math.pi * bore * bore * length, 0.0) * rho
    return Part(pid, bone, kw["material"], "ru", geo, region=more.pop("region", kw["region"]), role=role, tone=more.pop("tone", kw["tone"]), mass=mass, com=(rev_com(profile), 0.0, 0.0), **more)


def shell(outer, inner):
    """🔔️ The closed loop of a bell: its outer flare forward and its bore back."""
    loop = list(outer) + list(inner)
    return loop + [loop[0]]


def closed_to_axis(outer):
    """✏️ A side outline of a hollow turned part, closed to the axis."""
    return [(outer[0][0], 0.0)] + list(outer) + [(outer[-1][0], 0.0)]


def loft(pid, bone, sections, kw, exponent=3, v=0.0, mass=0.0, **more):
    """🎈️ A lofted body along its bone."""
    us = [s[0] for s in sections]
    return Part(pid, bone, kw["material"], "loft", {"sections": sections, "v": v, "exponent": exponent}, region=more.pop("region", kw["region"]), tone=more.pop("tone", kw["tone"]), mass=mass, com=(sum(us) / len(us), v, 0.0), **more)


def tube(pid, bone, path, kw, v=0.0, rho=0.0, **more):
    """🧵️ A round tube or cord along a path of (u, w, r) with the mass of its volume."""
    m, cu, cw = 0.0, 0.0, 0.0
    for p, q in zip(path, path[1:]):
        dm = math.pi * ((p[2] + q[2]) / 2) ** 2 * math.hypot(q[0] - p[0], q[1] - p[1]) * rho
        m, cu, cw = m + dm, cu + dm * (p[0] + q[0]) / 2, cw + dm * (p[1] + q[1]) / 2
    com = (cu / m, v, cw / m) if m else (path[0][0], v, path[0][1])
    return Part(pid, bone, kw["material"], "tube", {"path": path, "v": v}, region=more.pop("region", kw["region"]), tone=more.pop("tone", kw["tone"]), mass=m, com=com, **more)


def core_at(u, table=CORE):
    """📈️ Centre, half width and half depth of the bag at u."""
    for (u0, c0, w0, d0), (u1, c1, w1, d1) in zip(table, table[1:]):
        if u0 <= u <= u1:
            t = (u - u0) / (u1 - u0)
            return c0 + (c1 - c0) * t, w0 + (w1 - w0) * t, d0 + (d1 - d0) * t
    raise ValueError(u)


def hoop(pid, u, half, views=("elevation", "plan"), bone="bag"):
    """🧶️ One sett line of the tartan across the bag: a 2 mm band round its widest section, drawn only; on a cheek it is the part the air carries out."""
    c, w, _ = core_at(u)
    return Part(pid, bone, "tartan-cover", "loft", {"sections": [(u - 0.001, c, w + 0.0006, half), (u + 0.001, c, w + 0.0006, half)], "v": 0.0, "exponent": 3}, region="cover", tone=0.3, solid3d=False, views=views, **TEX)


def blade(pid, off, table, u0=-0.25, u1=0.11):
    """🪡️ One sett line of the tartan along the bag: a 2 mm band over its face, drawn only."""
    sections = [(u, c + off, 0.001, d * (1 - (abs(off) / w) ** 3) ** (1 / 3) + 0.0006) for u, c, w, d in table if u0 <= u <= u1 and abs(off) < w]
    return Part(pid, "bag", "tartan-cover", "loft", {"sections": sections, "v": 0.0, "exponent": 2}, region="cover", tone=0.3, solid3d=False, views=("plan",), **TEX)


def face(pid, bone, off, half, u0, u1):
    """🧵️ The same sett line as the side elevation sees it on the arm side of the bag: on the core while the bag is empty, on the cheek when it is full."""
    return Part(pid, bone, "tartan-cover", "box", {"lo": (u0, -half, off - 0.001), "hi": (u1, half, off + 0.001)}, region="cover", tone=0.3, solid3d=False, views=("elevation",), **TEX)


def upright(pid, bone, off, half):
    """📐️ One sett line along the bag as the front elevation sees it, end-on from the round tail."""
    return Part(pid, bone, "tartan-cover", "box", {"lo": (-0.330, -half, off - 0.001), "hi": (-0.328, half, off + 0.001)}, region="cover", tone=0.3, solid3d=False, views=("front",), **TEX)


def swelling(core, air, share, least, above=None, n=2.4):
    """🎈️ One layer of the blown bag that the air carries out by `share` of the travel: at every section the largest superellipse of exponent n that stays inside the blown outline (half width of the core, half depth `air`) and, at rest, inside the core. It ends where the blown outline is only `least` above its middle; where the layer of the share `above` covers it, it stays 3 mm below the outline, so that the two never lie in one surface."""
    at, rows = TRAVEL * share, []
    full = [(*c, h) for c, h in zip(core, air)]
    for p, q in zip(full, full[1:]):
        rows.append(p)
        need = at + least
        if (p[4] - need) * (q[4] - need) < 0:
            t = (need - p[4]) / (q[4] - p[4])
            rows.append(tuple(a + (b - a) * t for a, b in zip(p, q)))
    rows.append(full[-1])
    out = []
    for u, c, w, d, h in rows:
        b = min(d - 0.002, h - at - (0.003 if above and h >= TRAVEL * above + least - 1e-9 and h - at - 0.003 > least else 0.0))
        if b < least - 1e-9:
            continue
        steps = [k / 40 for k in range(-39, 40)]
        fit = min((1 - (abs(at + b * k) / h) ** n) / (1 - abs(k) ** n) for k in steps + [0.99])
        out.append((u, c, 0.985 * w * max(fit, 0.0) ** (1 / n), b))
    return out


FRINGE = [(-0.240, 0.072), (0.060, 0.072), (0.060, 0.150), (0.045, 0.162), (0.030, 0.150), (0.015, 0.162), (0.000, 0.150), (-0.015, 0.162), (-0.030, 0.150), (-0.045, 0.162), (-0.060, 0.150), (-0.068, 0.118), (-0.104, 0.112), (-0.112, 0.150), (-0.125, 0.162), (-0.140, 0.150), (-0.155, 0.162), (-0.170, 0.150), (-0.185, 0.162), (-0.200, 0.150), (-0.215, 0.162), (-0.230, 0.150), (-0.240, 0.158)]
WORN_PATCH = [(-0.185, -0.012), (-0.150, -0.040), (-0.090, -0.046), (-0.040, -0.030), (-0.022, 0.004), (-0.050, 0.034), (-0.110, 0.042), (-0.165, 0.026)]


def mount(a, r, body):
    """💍️ Profile of a projecting mount from a to a + 0.020 swelling to radius r over a body of radius `body`."""
    return [(a, body), (a + 0.003, r - 0.001), (a + 0.011, r), (a + 0.018, r - 0.0015), (a + 0.020, body)]


def combing(pid, bone, a0, a1, r, n=3):
    """〰️ The combed rings of a drone section: fine lines round it, drawn only."""
    return [Part(f"{pid}-{k + 1}", bone, "blackwood", "ru", {"profile": [(a0 + (a1 - a0) * (k + 1) / (n + 1), r + 0.0003), (a0 + (a1 - a0) * (k + 1) / (n + 1) + 0.001, r + 0.0003)]}, region="blackwood", tone=0.5, solid3d=False, views=("front", "plan"), **TEX) for k in range(n)]


# ---------------------------------------------------------------- the pipes, one hand-drawn list per scale
def ring(a0, a1, r0, r1):
    """⭕️ Closed loop of a flat ring between two axial positions and two radii."""
    return [(a0, r0), (a0, r1), (a1, r1), (a1, r0), (a0, r0)]


def wrap(pid, bone, a, body):
    """🪢️ The drone cord wound twice round a drone."""
    return rv(pid, bone, ring(a - CORD_R, a + CORD_R, body - 0.0005, body + 2 * CORD_R), CORD, RHO_CORD, role="detail", outline=[(a - CORD_R, 0.0), (a - CORD_R, body + 2 * CORD_R), (a + CORD_R, body + 2 * CORD_R), (a + CORD_R, 0.0)])


def tenor_50(b, cap):
    """🎋️ A tenor drone at 1:50: stock, bottom joint with its tuning pin and top joint with the hollow bell."""
    t = f"{b}-top"
    outer = [(0.160, 0.0140), (0.185, 0.0200), (0.205, 0.0255), (0.222, 0.0265)]
    P = [rv(f"{b}-stock", b, [(-0.030, 0.0165), (0.090, 0.0165)], BW, RHO_BW, 0.0105),
         rv(f"{b}-stock-ferrule", b, [(0.090, 0.0190), (0.107, 0.0190)], NI, RHO_NS, 0.0165, role="detail"),
         rv(f"{b}-bottom", b, [(0.088, 0.0120), (0.270, 0.0120)], BW, RHO_BW, 0.004),
         rv(f"{b}-bottom-mount", b, mount(0.110, 0.0215, 0.0120), IV, RHO_IV, 0.0120, role="detail"),
         rv(f"{b}-bottom-ferrule", b, [(0.262, 0.0140), (0.275, 0.0140)], NI, RHO_NS, 0.0120, role="detail"),
         rv(f"{b}-pin", b, [(0.268, 0.0095), (0.345, 0.0095)], BW, RHO_BW, 0.004, tone=0.42),
         rv(f"{b}-top-ferrule", t, [(0.0, 0.0160), (0.016, 0.0160)], NI, RHO_NS, 0.0130, role="detail"),
         rv(f"{b}-top-mount", t, mount(0.016, 0.0215, 0.0130), IV, RHO_IV, 0.0130, role="detail"),
         rv(f"{b}-top-joint", t, [(0.016, 0.0130), (0.160, 0.0140)], BW, RHO_BW, 0.0095),
         rv(f"{b}-bell", t, shell(outer, [(0.222, 0.0110), (0.200, 0.0160), (0.175, 0.0090), (0.160, 0.0080)]), BW, RHO_BW, outline=closed_to_axis(outer)),
         wrap(f"{b}-cord-wrap", t, CORD_T - T_TOP, 0.0132)]
    if cap:
        P.append(rv(f"{b}-ring-cap", t, ring(0.222, T_END, 0.0110, 0.0280), IV, RHO_IV, role="detail", outline=[(0.222, 0.0), (0.222, 0.0280), (T_END, 0.0280), (T_END, 0.0)]))
    return P + combing(f"{b}-bottom-comb", b, 0.135, 0.258, 0.0120) + combing(f"{b}-top-comb", t, 0.045, 0.155, 0.0136)


def bass_50():
    """🎍️ The bass drone at 1:50: stock, bottom and middle joints with their tuning pins and the top joint with the hollow bell."""
    outer = [(0.215, 0.0150), (0.245, 0.0215), (0.270, 0.0275), (0.290, 0.0285)]
    P = [rv("bass-stock", "bass", [(-0.030, 0.0165), (0.100, 0.0165)], BW, RHO_BW, 0.0105),
         rv("bass-stock-ferrule", "bass", [(0.100, 0.0190), (0.117, 0.0190)], NI, RHO_NS, 0.0165, role="detail"),
         rv("bass-bottom", "bass", [(0.098, 0.0125), (0.300, 0.0125)], BW, RHO_BW, 0.004),
         rv("bass-bottom-mount", "bass", mount(0.120, 0.0225, 0.0125), IV, RHO_IV, 0.0125, role="detail"),
         rv("bass-bottom-ferrule", "bass", [(0.292, 0.0145), (0.305, 0.0145)], NI, RHO_NS, 0.0125, role="detail"),
         rv("bass-bottom-pin", "bass", [(0.298, 0.0095), (0.385, 0.0095)], BW, RHO_BW, 0.004, tone=0.42),
         rv("bass-mid-ferrule", "bass-mid", [(0.0, 0.0165), (0.016, 0.0165)], NI, RHO_NS, 0.0135, role="detail"),
         rv("bass-mid-mount", "bass-mid", mount(0.016, 0.0225, 0.0135), IV, RHO_IV, 0.0135, role="detail"),
         rv("bass-mid-joint", "bass-mid", [(0.016, 0.0135), (0.240, 0.0135)], BW, RHO_BW, 0.0080),
         rv("bass-mid-top-ferrule", "bass-mid", [(0.232, 0.0145), (0.245, 0.0145)], NI, RHO_NS, 0.0135, role="detail"),
         rv("bass-mid-pin", "bass-mid", [(0.238, 0.0095), (0.330, 0.0095)], BW, RHO_BW, 0.0050, tone=0.42),
         wrap("bass-cord-wrap", "bass-mid", CORD_B - B_MID, 0.0135),
         rv("bass-top-ferrule", "bass-top", [(0.0, 0.0165), (0.016, 0.0165)], NI, RHO_NS, 0.0135, role="detail"),
         rv("bass-top-mount", "bass-top", mount(0.016, 0.0225, 0.0135), IV, RHO_IV, 0.0135, role="detail"),
         rv("bass-top-joint", "bass-top", [(0.016, 0.0135), (0.215, 0.0150)], BW, RHO_BW, 0.0100),
         rv("bass-bell", "bass-top", shell(outer, [(0.290, 0.0120), (0.265, 0.0175), (0.235, 0.0095), (0.215, 0.0085)]), BW, RHO_BW, outline=closed_to_axis(outer)),
         rv("bass-ring-cap", "bass-top", ring(0.290, B_END, 0.0120, 0.0300), IV, RHO_IV, role="detail", outline=[(0.290, 0.0), (0.290, 0.0300), (B_END, 0.0300), (B_END, 0.0)])]
    return P + combing("bass-bottom-comb", "bass", 0.145, 0.288, 0.0125) + combing("bass-mid-comb", "bass-mid", 0.045, 0.225, 0.0135) + combing("bass-top-comb", "bass-top", 0.045, 0.205, 0.0145)


def cord_path():
    """🪢️ The drone cord from the outer tenor through the middle tenor to the bass, in the frame of the middle tenor."""
    o, b = math.radians(OUTER_LEAN), math.radians(BASS_LEAN)
    return [(CORD_T * math.cos(o), DR_PITCH + CORD_T * math.sin(o), CORD_R), (CORD_T, 0.0, CORD_R), (CORD_B * math.cos(b), -DR_PITCH + CORD_B * math.sin(b), CORD_R)]


def chanter_r(u):
    """📏️ Outer radius of the chanter body at u."""
    return 0.0105 + (0.0140 - 0.0105) * (u - 0.090) / 0.280


def bag_parts(core, air, layers, least, neck, exponent=3):
    """🎒️ The bag in its cover: the flat core, on either side the layers that lie in it while it is empty and that the air spreads to one round outline (the last one is the cheek), and the neck to the chanter stock; in 2D core and layers are one outline."""
    P = []
    for side in ("outer", "inner"):
        for k, share in enumerate(layers):
            cheek = share == 1.0
            weights = [{"bone": f"cheek-{side}", "weight": share}] + ([] if cheek else [{"bone": "bag", "weight": r6(1 - share)}])
            P.append(loft(f"cheek-{side}" if cheek else f"bag-{side}-{k + 1}", f"cheek-{side}" if cheek else "bag", swelling(core, air, share, least, None if cheek else layers[k + 1]), COV, 2.4, mass=0.05 if cheek else 0.0, views=(), weights=weights))
    return [loft("bag", "bag", core, COV, exponent, mass=0.30, of=["bag"] + [p.id for p in P])] + P + [tube("neck", "bag", neck, COV)]


def pipes_50():
    """🎶️ The whole instrument at 1:50 (smallest feature 7.5 mm)."""
    P = bag_parts(CORE, AIR, LAYERS, 0.008, NECK)
    P[-1].mass, P[-1].com = 0.06, (0.215, 0.0, 0.10)
    P.append(tube("neck-collar", "bag", COLLAR, LEA, role="detail"))
    P[-1].mass, P[-1].com = 0.03, (0.255, 0.0, 0.155)
    P.append(Part("fringe", "bag", "tartan-cover", "pv", {"profile": FRINGE, "v0": -BAG_Y, "v1": -BAG_Y + 0.004}, region="cover", tone=0.58, flags={"sheet": True}, mass=0.03, com=(-0.09, -0.038, 0.115)))
    P.append(Part("worn-patch", "bag", "tartan-worn", "pv", {"profile": WORN_PATCH, "v0": 0.0397, "v1": 0.0403}, region="cover-worn", tone=0.7, views=("elevation", "plan"), **TEX))
    P.append(Part("cheek-worn-patch", "cheek-outer", "tartan-worn", "pv", {"profile": WORN_PATCH, "v0": 0.0367, "v1": 0.0373}, region="cover-worn", tone=0.7, views=("elevation", "front"), **TEX))
    P += [hoop(f"sett-across-{k + 1}", u, d) for k, (u, d) in enumerate(((-0.240, 0.0385), (-0.170, 0.0406), (-0.100, 0.0406), (-0.030, 0.0406), (0.040, 0.0406), (0.110, 0.0392)))]
    P += [hoop(f"cheek-sett-across-{side}-{k + 1}", u, d, ("plan",), f"cheek-{side}") for side in ("outer", "inner") for k, (u, d) in enumerate(((-0.240, 0.0150), (-0.170, 0.0340), (-0.100, 0.0365), (-0.030, 0.0365), (0.040, 0.0315), (0.110, 0.0148)))]
    P += [hoop(f"face-sett-across-{k + 1}", u, 0.0376, ("elevation",), "cheek-outer") for k, u in enumerate((-0.240, -0.170, -0.100, -0.030, 0.040, 0.110))]
    P += [blade(f"sett-along-{k + 1}", off, CORE) for k, off in enumerate((-0.070, 0.0, 0.070))]
    P += [face(f"{part}-sett-along-{k + 1}", bone, off, half, u0, u1) for part, bone, half in (("core", "bag", 0.0404), ("face", "cheek-outer", 0.0398)) for k, (off, u0, u1) in enumerate(((-0.070, -0.182, 0.052), (0.0, -0.182, 0.058), (0.070, -0.182, 0.058)))]
    P += [upright(f"sett-end-{k + 1}", "bag", off, half) for k, (off, half) in enumerate(((-0.070, 0.031), (0.0, 0.019), (0.070, 0.031)))]
    P += [upright(f"cheek-sett-end-{side}-{k + 1}", f"cheek-{side}", off, half) for side in ("outer", "inner") for k, (off, half) in enumerate(((-0.070, 0.0255), (0.0, 0.0365), (0.070, 0.0255)))]
    sole_outer = [(0.370, 0.0140), (0.395, 0.0165), (0.412, 0.0210)]
    P += [rv("chanter-stock", "chanter", [(-0.060, 0.0170), (0.030, 0.0170)], BW, RHO_BW, 0.0110),
          rv("chanter-stock-ferrule", "chanter", [(0.030, 0.0195), (0.047, 0.0195)], NI, RHO_NS, 0.0170, role="detail"),
          rv("chanter-top", "chanter", [(0.028, 0.0120), (0.047, 0.0120), (0.052, 0.0160), (0.068, 0.0170), (0.082, 0.0135), (0.090, 0.0110)], BW, RHO_BW, 0.0030),
          rv("chanter-body", "chanter", [(0.090, 0.0105), (0.370, 0.0140)], BW, RHO_BW, 0.0065),
          rv("chanter-bell", "chanter", shell(sole_outer, [(0.412, 0.0100), (0.370, 0.0085)]), BW, RHO_BW, outline=closed_to_axis(sole_outer)),
          rv("chanter-sole", "chanter", ring(0.412, SOLE, 0.0100, 0.0300), IV, RHO_IV, role="detail", outline=[(0.412, 0.0), (0.412, 0.0300), (SOLE, 0.0300), (SOLE, 0.0)])]
    for k, u in enumerate(HOLES + (THUMB,)):
        r, side = chanter_r(u), (-1 if u == THUMB else 1)
        lo, hi = (r, r + 0.0008) if side > 0 else (-r - 0.0008, -r)
        P.append(Part("thumb-hole" if side < 0 else f"finger-hole-{k + 1}", "chanter", "blackwood", "box", {"lo": (u - 0.003, lo, -0.003), "hi": (u + 0.003, hi, 0.003)}, region="blackwood", tone=0.02, solid3d=False, views=("plan",) if side > 0 else ("elevation",), **TEX))
    P += [Part(f"chanter-wear-{k + 1}", "chanter", "blackwood", "ru", {"profile": [(u, chanter_r(u) + 0.0003), (u + 0.001, chanter_r(u) + 0.0003)]}, region="blackwood", tone=0.6, solid3d=False, views=("elevation", "front"), **TEX) for k, u in enumerate((0.164, 0.220, 0.282, 0.338))]
    P += [rv("blowpipe-stock", "blowpipe", [(0.0, 0.0165), (0.090, 0.0165)], BW, RHO_BW, 0.0105),
          rv("blowpipe-stock-ferrule", "blowpipe", [(0.090, 0.0190), (0.107, 0.0190)], NI, RHO_NS, 0.0165, role="detail"),
          rv("blowpipe-mount", "blowpipe", mount(0.107, 0.0205, 0.0110), IV, RHO_IV, 0.0110, role="detail"),
          rv("blowpipe-tube", "blowpipe", [(0.088, 0.0110), (0.330, 0.0100)], BW, RHO_BW, 0.0050),
          rv("blowpipe-tape", "blowpipe", [(0.165, 0.0124), (0.205, 0.0122)], PL, 1300.0, 0.0108, role="detail", tone=0.04),
          rv("blowpipe-ferrule", "blowpipe", [(0.322, 0.0125), (0.335, 0.0125)], NI, RHO_NS, 0.0100, role="detail"),
          rv("mouthpiece", "blowpipe", [(0.335, 0.0095), (0.375, 0.0080), (BP_TIP, 0.0065)], PL, RHO_PL, 0.0035)]
    P += tenor_50("drones", True) + tenor_50("tenor-outer", False) + bass_50()
    P.append(tube("cord", "drones", cord_path(), CORD, rho=RHO_CORD, role="detail", flags={"slender": True}))
    for n, _, length, skirt in TASSELS:
        b = f"tassel-{n}"
        P += [tube(f"{b}-cord", b, [(0.0, 0.0, CORD_R), (length, 0.0, CORD_R)], CORD, role="detail", flags={"slender": True}),
              rv(f"{b}-knot", b, [(length - 0.005, 0.0040), (length, 0.0090), (length + 0.012, 0.0090), (length + 0.017, 0.0060)], CORD, role="detail"),
              rv(f"{b}-skirt", b, [(length + 0.015, 0.0060), (length + 0.025, 0.0100), (length + 0.015 + skirt, 0.0120)], CORD, tone=0.66)]
    next(p for p in P if p.id == "bass-cord-wrap").mass += TASSEL_KG
    return P


CORE_100 = [(-0.310, 0.0, 0.036, 0.016), (-0.290, 0.0, 0.075, 0.028), (-0.240, 0.0, 0.107, 0.038), (-0.160, 0.0, 0.124, 0.040), (-0.030, 0.0, 0.124, 0.040), (0.070, 0.010, 0.104, 0.040), (0.140, 0.030, 0.076, 0.038), (0.210, 0.072, 0.042, 0.034)]
AIR_100 = [0.020, 0.042, 0.070, 0.091, 0.092, 0.082, 0.058, 0.034]
NECK_100 = [(0.165, 0.050, 0.036), (0.215, 0.090, 0.036), (0.2629, 0.1734, 0.030)]


def tenor_100(b, cap):
    """🎋️ A tenor drone at 1:100: the mounts keep their beads, each joint is one turned profile, the bell is filled."""
    t = f"{b}-top"
    P = [rv(f"{b}-stock", b, [(-0.030, 0.0165), (0.090, 0.0165), (0.090, 0.0190), (0.107, 0.0190)], BW, region=["blackwood", "nickel"]),
         rv(f"{b}-bottom", b, [(0.107, 0.0120), (0.262, 0.0120), (0.262, 0.0140), (0.275, 0.0140), (0.275, 0.0095), (0.345, 0.0095)], BW),
         rv(f"{b}-bottom-mount", b, [(0.108, 0.0120), (0.112, 0.0215), (0.126, 0.0215), (0.131, 0.0120)], IV, role="detail"),
         rv(f"{b}-top-mount", t, [(0.0, 0.0160), (0.016, 0.0160), (0.019, 0.0215), (0.032, 0.0215), (0.037, 0.0130)], IV, role="detail", region=["ivory", "nickel"]),
         rv(f"{b}-top-joint", t, [(0.030, 0.0130), (0.160, 0.0140), (0.190, 0.0215), (0.215, 0.0265)] + ([] if cap else [(0.222, 0.0265)]), BW)]
    if cap:
        P.append(rv(f"{b}-ring-cap", t, [(0.215, 0.0290), (T_END, 0.0290)], IV, role="detail"))
    return P


def pipes_100():
    """🎵️ The whole instrument at 1:100 (smallest feature 15 mm)."""
    P = bag_parts(CORE_100, AIR_100, (0.34, 0.68, 1.0), 0.010, NECK_100[:2] + [(0.240, 0.120, 0.034), (0.254, 0.152, 0.029)])
    P.append(tube("neck-collar", "bag", [(0.244, 0.130, 0.0335), (0.2629, 0.1734, 0.0285)], LEA, role="detail"))
    edge = [(-0.240, 0.072), (0.060, 0.072), (0.060, 0.156), (-0.060, 0.156), (-0.068, 0.118), (-0.104, 0.112), (-0.112, 0.156), (-0.240, 0.156)]
    P.append(Part("fringe", "bag", "tartan-cover", "pv", {"profile": edge, "v0": -BAG_Y, "v1": -BAG_Y + 0.004}, region="cover", tone=0.58, flags={"sheet": True}))
    patch = [(-0.185, -0.012), (-0.120, -0.045), (-0.040, -0.030), (-0.030, 0.020), (-0.110, 0.042), (-0.165, 0.026)]
    P.append(Part("worn-patch", "bag", "tartan-worn", "pv", {"profile": patch, "v0": 0.0397, "v1": 0.0403}, region="cover-worn", tone=0.7, views=("elevation", "plan"), **TEX))
    P.append(Part("cheek-worn-patch", "cheek-outer", "tartan-worn", "pv", {"profile": patch, "v0": 0.0367, "v1": 0.0373}, region="cover-worn", tone=0.7, views=("elevation", "front"), **TEX))
    P += [hoop(f"sett-across-{k + 1}", u, 0.0406) for k, u in enumerate((-0.170, -0.070, 0.030))]
    P += [hoop(f"cheek-sett-across-{side}-{k + 1}", u, d, ("plan",), f"cheek-{side}") for side in ("outer", "inner") for k, (u, d) in enumerate(((-0.170, 0.0330), (-0.070, 0.0365), (0.030, 0.0310)))]
    P += [hoop(f"face-sett-across-{k + 1}", u, 0.0376, ("elevation",), "cheek-outer") for k, u in enumerate((-0.170, -0.070, 0.030))]
    P += [blade("sett-along-1", 0.0, CORE_100), face("core-sett-along-1", "bag", 0.0, 0.0404, -0.160, 0.070), face("face-sett-along-1", "cheek-outer", 0.0, 0.0398, -0.160, 0.070)]
    P += [upright("sett-end-1", "bag", 0.0, 0.018), upright("cheek-sett-end-outer", "cheek-outer", 0.0, 0.0365), upright("cheek-sett-end-inner", "cheek-inner", 0.0, 0.0365)]
    P += [rv("chanter-stock", "chanter", [(-0.060, 0.0170), (0.030, 0.0170), (0.030, 0.0195), (0.047, 0.0195)], BW, region=["blackwood", "nickel"]),
          rv("chanter-body", "chanter", [(0.047, 0.0160), (0.070, 0.0170), (0.090, 0.0110), (0.370, 0.0140), (0.405, 0.0200)], BW),
          rv("chanter-sole", "chanter", [(0.405, 0.0300), (SOLE, 0.0300)], IV, role="detail"),
          rv("blowpipe-stock", "blowpipe", [(0.0, 0.0165), (0.090, 0.0165), (0.090, 0.0190), (0.107, 0.0190)], BW, region=["blackwood", "nickel"]),
          rv("blowpipe-mount", "blowpipe", [(0.107, 0.0110), (0.111, 0.0205), (0.123, 0.0205), (0.127, 0.0110)], IV, role="detail"),
          rv("blowpipe-tube", "blowpipe", [(0.107, 0.0110), (0.335, 0.0105)], BW),
          rv("mouthpiece", "blowpipe", [(0.335, 0.0095), (BP_TIP, 0.0075)], PL),
          rv("blowpipe-tape", "blowpipe", [(0.165, 0.0125), (0.205, 0.0125)], PL, role="detail", tone=0.04)]
    P += tenor_100("drones", True) + tenor_100("tenor-outer", False)
    P += [rv("bass-stock", "bass", [(-0.030, 0.0165), (0.100, 0.0165), (0.100, 0.0190), (0.117, 0.0190)], BW, region=["blackwood", "nickel"]),
          rv("bass-bottom", "bass", [(0.117, 0.0125), (0.292, 0.0125), (0.292, 0.0145), (0.305, 0.0145), (0.305, 0.0095), (0.385, 0.0095)], BW),
          rv("bass-bottom-mount", "bass", [(0.118, 0.0125), (0.122, 0.0225), (0.136, 0.0225), (0.141, 0.0125)], IV, role="detail"),
          rv("bass-mid-mount", "bass-mid", [(0.0, 0.0165), (0.016, 0.0165), (0.019, 0.0225), (0.032, 0.0225), (0.037, 0.0135)], IV, role="detail", region=["ivory", "nickel"]),
          rv("bass-mid-joint", "bass-mid", [(0.030, 0.0135), (0.232, 0.0135), (0.232, 0.0145), (0.245, 0.0145), (0.245, 0.0095), (0.330, 0.0095)], BW),
          rv("bass-top-mount", "bass-top", [(0.0, 0.0165), (0.016, 0.0165), (0.019, 0.0225), (0.032, 0.0225), (0.037, 0.0135)], IV, role="detail", region=["ivory", "nickel"]),
          rv("bass-top-joint", "bass-top", [(0.030, 0.0135), (0.215, 0.0150), (0.250, 0.0230), (0.285, 0.0285)], BW),
          rv("bass-ring-cap", "bass-top", [(0.285, 0.0300), (B_END, 0.0300)], IV, role="detail")]
    P.append(tube("cord", "drones", cord_path(), CORD, role="detail", flags={"slender": True}))
    for n, _, length, skirt in TASSELS:
        P += [tube(f"tassel-{n}-cord", f"tassel-{n}", [(0.0, 0.0, CORD_R), (length + 0.010, 0.0, CORD_R)], CORD, role="detail", flags={"slender": True}),
              rv(f"tassel-{n}-skirt", f"tassel-{n}", [(length, 0.0090), (length + 0.015 + skirt, 0.0120)], CORD, tone=0.66)]
    return P


CORE_200 = [(-0.310, 0.0, 0.044, 0.020), (-0.270, 0.0, 0.094, 0.034), (-0.160, 0.0, 0.124, 0.040), (0.000, 0.0, 0.121, 0.040), (0.110, 0.021, 0.088, 0.039), (0.185, 0.050, 0.055, 0.036)]
AIR_200 = [0.024, 0.056, 0.091, 0.092, 0.070, 0.036]


def pipes_200():
    """🎼️ The whole instrument at 1:200 (smallest feature 30 mm): every pipe one turned profile with its wood widened to 30 mm."""
    P = bag_parts(CORE_200, AIR_200, (0.34, 0.68, 1.0), 0.015, [(0.165, 0.050, 0.036), (0.220, 0.095, 0.036), (0.2629, 0.1734, 0.031)])
    P[0].regions, P[-1].regions = ["cover", "cover-worn"], ["cover", "leather"]
    P.append(Part("fringe", "bag", "tartan-cover", "pv", {"profile": rect(-0.240, 0.060, 0.072, 0.156), "v0": -BAG_Y, "v1": -BAG_Y + 0.004}, region="cover", tone=0.58, flags={"sheet": True}))
    P += [rv("chanter", "chanter", [(-0.060, 0.0180), (0.047, 0.0195), (0.060, 0.0170), (0.090, 0.0150), (0.370, 0.0160), (0.400, 0.0300), (SOLE, 0.0300)], BW, region=["blackwood", "nickel", "ivory"]),
          rod("blowpipe", "blowpipe", [(0.0, 0.0165, 0.0), (0.090, 0.0190, 0.0), (0.107, 0.0205, 0.0), (0.127, 0.0205, 0.0), (0.131, 0.0150, 0.0), (BP_TIP, 0.0150, 0.009)], ["blackwood", "nickel", "ivory", "plastics"])]
    for b in ("drones", "tenor-outer"):
        P.append(rv(f"{b}-drone", b, [(-0.030, 0.0165), (0.090, 0.0190), (0.108, 0.0215), (0.132, 0.0215), (0.136, 0.0150), (0.292, 0.0150), (0.296, 0.0215), (0.328, 0.0215), (0.332, 0.0150), (0.455, 0.0150), (0.500, 0.0255), (T_TOP + (T_END if b == "drones" else 0.222), 0.0280 if b == "drones" else 0.0265)], BW, region=["blackwood", "nickel", "ivory", "cords"]))
    P.append(rv("bass-drone", "bass", [(-0.030, 0.0165), (0.100, 0.0190), (0.118, 0.0225), (0.142, 0.0225), (0.146, 0.0150), (0.322, 0.0150), (0.326, 0.0225), (0.358, 0.0225), (0.362, 0.0150), (0.592, 0.0150), (0.596, 0.0225), (0.628, 0.0225), (0.632, 0.0150), (0.810, 0.0155), (0.865, 0.0275), (B_MID + B_TOP + B_END, 0.0300)], BW, region=["blackwood", "nickel", "ivory"]))
    return P


LIFT = 0.0075


def rod(pid, bone, stations, regions):
    """🥢️ A pipe of a coarse scale as a round loft through (u, radius, v) stations: widened to the smallest feature, it lies on the shelf with its axis raised by v instead of sinking into the board."""
    return Part(pid, bone, "blackwood", "loft", {"sections": [(u, 0.0, r, r, v) for u, r, v in stations], "v": 0.0, "exponent": 2}, region=regions, tone=BW["tone"])


CORE_500 = [(-0.310, 0.0, 0.056, 0.038), (-0.230, 0.0, 0.112, 0.040), (-0.060, 0.0, 0.125, 0.040), (0.090, 0.015, 0.098, 0.040), (0.185, 0.050, 0.055, 0.038)]
AIR_500 = [0.038, 0.076, 0.093, 0.083, 0.038]


def pipes_500():
    """🎹️ The whole instrument at 1:500 (smallest feature 75 mm): the bag and five pipes widened to 75 mm."""
    P = bag_parts(CORE_500, AIR_500, (0.34, 0.68, 1.0), 0.020, [(0.165, 0.050, 0.038), (0.220, 0.095, 0.038), (0.2629, 0.1734, 0.038)], 2.5)
    P[0].regions, P[-1].regions = ["cover", "cover-worn"], ["cover", "leather"]
    P += [rod("chanter", "chanter", [(-0.015, 0.0375, LIFT), (0.370, 0.0375, LIFT), (SOLE, 0.0400, 0.010)], ["blackwood", "nickel", "ivory"]),
          rod("blowpipe", "blowpipe", [(0.0, 0.0375, 0.0), (BP_TIP, 0.0375, 0.0315)], ["blackwood", "nickel", "ivory", "plastics"]),
          rod("drones-drone", "drones", [(-0.015, 0.0375, LIFT), (0.460, 0.0375, LIFT), (T_TOP + T_END, 0.0400, 0.010)], ["blackwood", "nickel", "ivory", "cords"]),
          rod("tenor-outer-drone", "tenor-outer", [(-0.015, 0.0375, LIFT), (0.460, 0.0375, LIFT), (T_TOP + 0.222, 0.0400, 0.010)], ["blackwood", "nickel", "ivory"]),
          rod("bass-drone", "bass", [(-0.015, 0.0375, LIFT), (0.820, 0.0375, LIFT), (B_MID + B_TOP + B_END, 0.0400, 0.010)], ["blackwood", "nickel", "ivory"])]
    return P


PARTS = {50: pipes_50, 100: pipes_100, 200: pipes_200, 500: pipes_500}


def parts(s):
    """🗂️ Every part of scale 1:s."""
    return PARTS[s]()


# ---------------------------------------------------------------- rig
FIXED = {"type": "fixed"}
FREE = {"type": "revolute", "minDeg": -180, "maxDeg": 180, "twistMinDeg": -180, "twistMaxDeg": 180}
IDENT = rot(0, 0, 0)


def placed(bid, parent, en, de, at, r, length, joint):
    """🧷️ A bone whose rest frame in its parent is the given rotation."""
    a, b, t = angles(r)
    return bone(bid, parent, en, de, at[0], at[1], at[2], a, length, joint, abduction=b, twist=t)


def slide(travel):
    """🎚️ The joint of a tuning slide."""
    return {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": travel}


R_CH, R_BP, R_DR = aim(CH_DIR, (0, 1, 0)), aim(BP_DIR, (0, 1, 0)), aim((0, 0, -1), (0, 1, 0))
R_TASSEL = {n: aim((-math.cos(math.radians(a)), 0.0, -math.sin(math.radians(a))), (0, 1, 0)) for n, a, _, _ in TASSELS}
RIG_BONES = [
    bone("floor", None, "Shelf board of the dealer under the pipes", "Regalboden des Händlers unter dem Dudelsack", 0, 0, 0, 0, 0, FIXED),
    bone("bag", "floor", "Bag from its middle towards the neck, lying flat with the arm side up; turned under the left arm when carried and played", "Sack von seiner Mitte zum Hals, flach liegend mit der Armseite oben; beim Tragen und Spielen unter den linken Arm gedreht", 0, BAG_Y, BAG_Z, 0, 0.31, FREE),
    bone("cheek-outer", "bag", "Arm side of the bag, pushed out by the air", "Armseite des Sacks, von der Luft herausgedrückt", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.06}),
    bone("cheek-inner", "bag", "Body side of the bag, pushed out by the air", "Körperseite des Sacks, von der Luft herausgedrückt", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": -0.06, "maxM": 0}),
    placed("chanter", "bag", "Chanter in its stock, from the end of the neck to the sole; turns in the stock", "Spielpfeife in ihrem Stock, vom Halsende zur Sohle; dreht im Stock", CH_AT, R_CH, SOLE, FREE),
    placed("blowpipe", "bag", "Blowpipe in its stock, from inside the bag to the mouthpiece", "Anblasrohr in seinem Stock, vom Sackinneren zum Mundstück", BP_AT, R_BP, BP_TIP, FREE),
    placed("drones", "bag", "Middle tenor drone in its stock; carries the fan of the three drones tied by their cord, which swings on the soft bag", "Mittlere Tenorbordune in ihrem Stock; trägt den Fächer der drei von der Kordel gehaltenen Bordune, der auf dem weichen Sack schwenkt", DR_AT, R_DR, T_TOP + T_END, FREE),
    bone("drones-top", "drones", "Top joint of the middle tenor drone on its tuning pin", "Oberteil der mittleren Tenorbordune auf ihrem Stimmzapfen", T_TOP, 0, 0, 0, T_END, slide(0.03)),
    bone("tenor-outer", "drones", "Outer tenor drone in its stock, leaning 8 degrees away", "Äußere Tenorbordune in ihrem Stock, 8 Grad abgespreizt", 0, 0, DR_PITCH, 0, T_TOP + 0.222, FIXED, abduction=OUTER_LEAN),
    bone("tenor-outer-top", "tenor-outer", "Top joint of the outer tenor drone on its tuning pin", "Oberteil der äußeren Tenorbordune auf ihrem Stimmzapfen", T_TOP, 0, 0, 0, 0.222, slide(0.03)),
    bone("bass", "drones", "Bass drone in its stock, leaning 9 degrees away", "Bassbordune in ihrem Stock, 9 Grad abgespreizt", 0, 0, -DR_PITCH, 0, B_MID, FIXED, abduction=BASS_LEAN),
    bone("bass-mid", "bass", "Middle joint of the bass drone on its tuning pin", "Mittelteil der Bassbordune auf seinem Stimmzapfen", B_MID, 0, 0, 0, B_TOP, slide(0.04)),
    bone("bass-top", "bass-mid", "Top joint of the bass drone on its tuning pin", "Oberteil der Bassbordune auf seinem Stimmzapfen", B_TOP, 0, 0, 0, B_END, slide(0.04)),
]
for _n, _a, _l, _s in TASSELS:
    RIG_BONES.append(placed(f"tassel-{_n}", "bass-mid", f"Cord end {_n.upper()} with its tassel, hanging from the bass drone", f"Kordelende {_n.upper()} mit seiner Quaste, an der Bassbordune hängend", TASSEL_AT, R_TASSEL[_n], _l + 0.015 + _s, FREE))
    RIG_BONES[-1]["surfaceOnly"] = True


def frames(pose):
    """🧱️ World frames (origin, rotation columns u, v, w) of every bone for a pose given as {bone: offset}."""
    out = {}
    root = pose.get("__root", {})
    for b in RIG_BONES:
        off = pose.get(b["id"], {})
        if b["parent"] is None:
            out[b["id"]] = ([root.get("x", 0.0), root.get("y", 0.0), 0.0], IDENT)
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


def bounds(plist, pose):
    """🧰️ World bounding box of the solids in a pose."""
    fr = frames(pose)
    q = [world(fr, p.bone, x) for p in plist if p.solid3d and not p.flags.get("texture") for x in p.points()]
    return tuple((min(c[i] for c in q), max(c[i] for c in q)) for i in range(3))


def bone_masses(plist):
    """🧲️ Mass and centre (bone-local u, v, w) per bone from the parts' volume-times-density masses."""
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


def offset(parent_world, rest, target):
    """🧭️ The pose offset that turns a bone from its rest frame to a world frame."""
    a, b, t = angles(mul(transpose(mul(parent_world, rest)), target))
    out = {}
    if abs(a) > 1e-6:
        out["angleDeg"] = a
    if abs(b) > 1e-6:
        out["abductionDeg"] = b
    if abs(t) > 1e-6:
        out["twistDeg"] = t
    return out


def fan(u, toward_outer):
    """🪭️ World frame of the drone fan: the middle tenor along u, the outer tenor's side towards the given direction."""
    u = norm(u)
    return aim(u, cross(toward_outer, u))


R_BAG_UP = [[-1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0]]
BAG_UP = offset(IDENT, IDENT, R_BAG_UP)
ROOT_PLAY, ROOT_CARRY = 1.16, 1.12
MOUTH = (-0.070, 1.560, BAG_Z + 0.220)


def lifted(root_y, drones_u, chanter_u, blow_u, puff, outer=(-0.5, 0.0, -0.866)):
    """🧍️ A pose with the bag under the left arm of a piper who faces -x: bone offsets from the world directions of the pipes."""
    fan_r = fan(drones_u, outer)
    bones = {"bag": BAG_UP,
             "drones": offset(R_BAG_UP, R_DR, fan_r),
             "chanter": offset(R_BAG_UP, R_CH, aim(chanter_u, (-1, 0, 0))),
             "blowpipe": offset(R_BAG_UP, R_BP, aim(blow_u, (-1, 0, 0)))}
    bass_r = mul(fan_r, rot(0, BASS_LEAN, 0))
    for n in R_TASSEL:
        bones[f"tassel-{n}"] = offset(bass_r, R_TASSEL[n], aim((0.03 if n == "a" else -0.05, -1.0, 0.04), (-1, 0, 0)))
    if puff:
        bones["cheek-outer"] = {"dy": r6(TRAVEL * puff)}
        bones["cheek-inner"] = {"dy": r6(-TRAVEL * puff)}
    return bones


BP_BASE_PLAY = (-BP_AT[0], ROOT_PLAY + BAG_Y - BP_AT[2], BAG_Z - BP_AT[1])
BLOW_U = norm([m - b for m, b in zip(MOUTH, BP_BASE_PLAY)])
CHANTER_PLAY = (-0.38, -0.92, 0.10)
PLAYED = lifted(ROOT_PLAY, (0.17, 1.0, 0.10), CHANTER_PLAY, BLOW_U, 1.0)
CARRIED = lifted(ROOT_CARRY, (0.36, 1.0, 0.10), (-0.50, -0.86, 0.05), (-0.20, 0.90, 0.30), 0.0, (-0.97, 0.0, -0.24))

# ---------------------------------------------------------------- anchors
ANCHORS = [
    {"id": "shelf", "bone": "bag", "x": -0.060, "y": -BAG_Y, "kind": "contact", "title": T("Underside of the flat bag on the shelf", "Unterseite des flachen Sacks auf dem Regalboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.55, "footprintWidthM": 0.22, "frictionCoefficient": 0.5},
    {"id": "flank", "bone": "cheek-inner", "x": -0.080, "y": -0.037, "kind": "support", "title": T("Left flank of the piper against the body side of the bag", "Linke Flanke des Pfeifers an der Körperseite des Sacks"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.25, "footprintWidthM": 0.15},
    {"id": "arm", "bone": "cheek-outer", "x": -0.080, "y": 0.037, "kind": "load", "title": T("Left upper arm and elbow on the arm side of the bag", "Linker Oberarm und Ellbogen auf der Armseite des Sacks")},
    {"id": "shoulder", "bone": "bass", "x": 0.220, "y": 0.0, "kind": "support", "title": T("Bass drone on the left shoulder", "Bassbordune auf der linken Schulter"), "support": "roller", "normalDeg": 90, "footprintLengthM": 0.04, "footprintWidthM": 0.025},
    {"id": "hands", "bone": "chanter", "x": 0.240, "y": 0.0, "kind": "support", "title": T("Both hands on the chanter, thumbs behind", "Beide Hände an der Spielpfeife, Daumen dahinter"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.20, "footprintWidthM": 0.025},
    {"id": "lips", "bone": "blowpipe", "x": BP_TIP, "y": 0.0, "kind": "load", "title": T("Lips round the mouthpiece", "Lippen um das Mundstück")},
    {"id": "chanter-sole", "bone": "chanter", "x": SOLE, "y": 0.0, "kind": "emitter", "title": T("Sole of the chanter, where its share of the air leaves", "Sohle der Spielpfeife, wo ihr Teil der Luft austritt")},
    {"id": "bass-bell", "bone": "bass-top", "x": B_END, "y": 0.0, "kind": "emitter", "title": T("Bell of the bass drone", "Becher der Bassbordune")},
    {"id": "tenor-mid-bell", "bone": "drones-top", "x": T_END, "y": 0.0, "kind": "emitter", "title": T("Bell of the middle tenor drone", "Becher der mittleren Tenorbordune")},
    {"id": "tenor-outer-bell", "bone": "tenor-outer-top", "x": 0.222, "y": 0.0, "kind": "emitter", "title": T("Bell of the outer tenor drone", "Becher der äußeren Tenorbordune")},
]
EMITTERS = {"breath-chanter": ("chanter-sole", "chanter", SOLE, 0.0100, 0.00010, "the chanter", "der Spielpfeife"), "breath-bass": ("bass-bell", "bass-top", B_END, 0.0120, 0.00008, "the bass drone", "der Bassbordune"),
            "breath-tenor-mid": ("tenor-mid-bell", "drones-top", T_END, 0.0110, 0.00006, "the middle tenor drone", "der mittleren Tenorbordune"), "breath-tenor-outer": ("tenor-outer-bell", "tenor-outer-top", 0.222, 0.0110, 0.00006, "the outer tenor drone", "der äußeren Tenorbordune")}
REGIONS = ["cover", "cover-worn", "leather", "blackwood", "nickel", "ivory", "cords", "plastics"]


def binding(contacts, breath):
    """🌬️ The thermal binding of every region and the four breath emitters."""
    regions = {}
    for r in REGIONS:
        c = contacts.get(r)
        regions[r] = {"exposedFraction": r6(1 - c[0]) if c else 1, "sunlitFraction": 0}
        if c:
            regions[r]["contact"] = {"fraction": c[0], "tempC": c[1]}
    return {"regions": regions, "emitters": {e: breath for e in EMITTERS}}


SHELF_LIFT = 0.60
FR_PLAY = frames({**PLAYED, "__root": {"y": ROOT_PLAY}})
BLOW_W = FR_PLAY["blowpipe"][1]
POSES = [
    {"id": "stored", "title": T("Laid out on the dealer's shelf", "Beim Händler im Regal ausgelegt"), "description": T("The pipes lie flat on the shelf with the arm side of the empty bag up: the three drones fanned out to one side on their cord with the two tassels beside the bass, the blowpipe beside them, the chanter in its stock to the other side with the finger holes up, the fringe of the cover spread on the board.", "Der Dudelsack liegt flach im Regal, die Armseite des leeren Sacks oben: die drei Bordune an ihrer Kordel zur einen Seite aufgefächert, die zwei Quasten neben dem Bass, das Anblasrohr daneben, die Spielpfeife in ihrem Stock zur anderen Seite mit den Grifflöchern oben, die Fransen des Überzugs auf dem Brett ausgebreitet."),
     "bones": {}, "ground": "authored", "contacts": ["shelf"], "thermal": binding({"cover": (0.25, 20)}, 0), "loads": []},
    {"id": "lifted", "key": True, "title": T("Lifted flat off the shelf", "Flach aus dem Regal gehoben"), "description": T("Both hands hold the pipes level 0.60 m above the shelf, as they lay, before they are turned: high enough for the bass drone to swing through under the bag.", "Beide Hände halten den Dudelsack waagrecht 0,60 m über dem Regal, wie er lag, bevor er gedreht wird: hoch genug, dass die Bassbordune unter dem Sack durchschwingen kann."),
     "bones": {}, "root": {"y": SHELF_LIFT}, "ground": "authored", "contacts": ["hands"], "thermal": binding({"blackwood": (0.05, 32)}, 0), "loads": []},
    {"id": "carried", "title": T("Carried under the arm", "Unter dem Arm getragen"), "description": T("The empty bag is clamped between the left upper arm and the flank at 1.16 m, the drones lean back over the left shoulder with the bass on it, the chanter hangs in front in the hands, the blowpipe stands free; the tassels hang down from the bass.", "Der leere Sack ist auf 1,16 m zwischen linkem Oberarm und Flanke geklemmt, die Bordune lehnen über die linke Schulter zurück, der Bass liegt auf ihr, die Spielpfeife hängt vorn in den Händen, das Anblasrohr steht frei; die Quasten hängen vom Bass herab."),
     "bones": CARRIED, "root": {"y": ROOT_CARRY}, "ground": "authored", "contacts": ["flank", "shoulder", "hands"], "thermal": binding({"cover": (0.45, 30), "cover-worn": (0.6, 30), "blackwood": (0.05, 32)}, 0), "loads": []},
    {"id": "played", "title": T("Played marching", "Im Marschieren gespielt"), "description": T("The bag is blown full, 0.19 m thick, under the left arm of a piper who walks towards -x: the arm presses it with about 60 N against the flank, the bass drone rests on the left shoulder and the three drones stand in their fan above it, the blowpipe reaches the lips at 1.56 m, the chanter hangs in front in both hands with the finger holes forward; the warm moist air leaves at the chanter sole and the three drone bells.", "Der Sack ist prall geblasen, 0,19 m dick, unter dem linken Arm eines Pfeifers, der nach -x geht: der Arm drückt ihn mit etwa 60 N gegen die Flanke, die Bassbordune liegt auf der linken Schulter und die drei Bordune stehen in ihrem Fächer darüber, das Anblasrohr reicht auf 1,56 m an die Lippen, die Spielpfeife hängt vorn in beiden Händen mit den Grifflöchern nach vorn; die warme, feuchte Luft tritt an der Sohle der Spielpfeife und an den drei Bordunbechern aus."),
     "bones": PLAYED, "root": {"y": ROOT_PLAY}, "ground": "authored", "contacts": ["flank", "shoulder", "hands"], "thermal": binding({"cover": (0.45, 31), "cover-worn": (0.6, 31), "blackwood": (0.08, 33), "plastics": (0.3, 35)}, 1),
     "loads": [{"id": "arm-squeeze", "kind": "live", "title": T("Arm pressure that keeps the bag at blowing pressure, 60 N", "Armdruck, der den Sack auf Blasdruck hält, 60 N"), "anchor": "arm", "fxN": 0, "fyN": 0, "fzN": ARM_N, "source": "authored-estimate", "reference": "fletcher-rossing-1998"},
               {"id": "lip-pressure", "kind": "live", "title": T("Lips and teeth on the mouthpiece, 5 N along the blowpipe", "Lippen und Zähne am Mundstück, 5 N entlang des Anblasrohrs"), "anchor": "lips", "fxN": round(-LIP_N * BLOW_W[0][0], 2), "fyN": round(-LIP_N * BLOW_W[1][0], 2), "fzN": round(-LIP_N * BLOW_W[2][0], 2), "source": "authored-estimate", "reference": "cannon-1988"}]},
]


def puffed(f):
    """🎈️ The offsets of a bag filled to the fraction f: the cheeks, and the fan of the drones, which opens sideways only as far as the swelling bag holds its stocks."""
    a = math.radians(14 + 46 * f)
    pose = lifted(ROOT_PLAY, (0.17, 1.0, 0.10), CHANTER_PLAY, BLOW_U, f, (-math.cos(a), 0.0, -math.sin(a)))
    return {"cheek-outer": {"dy": r6(TRAVEL * f)}, "cheek-inner": {"dy": r6(-TRAVEL * f)}, **{b: pose[b] for b in ("drones", "tassel-a", "tassel-b")}}


BREATHS = [(1.2, 0.0), (2.0, 0.40), (2.4, 0.36), (3.2, 0.74), (3.6, 0.70), (4.4, 1.0), (6.0, 1.0)]
CLIPS = [
    {"id": "carry", "title": T("Take from the shelf under the arm", "Aus dem Regal unter den Arm nehmen"), "description": T("The hands take the chanter and the bag, the pipes are lifted from the shelf, turned with the drones up and tucked under the left arm in 2.4 s; the bass drone settles on the shoulder.", "Die Hände fassen Spielpfeife und Sack, der Dudelsack wird aus dem Regal gehoben, mit den Bordunen nach oben gedreht und in 2,4 s unter den linken Arm geklemmt; die Bassbordune legt sich auf die Schulter."),
     "durationS": 3.2, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 0.5, "pose": "stored", "ease": "in"}, {"t": 1.2, "pose": "lifted", "ease": "smooth"}, {"t": 2.4, "pose": "carried", "ease": "linear"}, {"t": 3.2, "pose": "carried", "ease": "linear"}],
     "contacts": [{"anchor": "shelf", "fromS": 0, "toS": 0.5}, {"anchor": "hands", "fromS": 0.3, "toS": 3.2}, {"anchor": "flank", "fromS": 2.0, "toS": 3.2}, {"anchor": "shoulder", "fromS": 2.3, "toS": 3.2}],
     "phases": [{"id": "grip", "fromS": 0, "toS": 0.5, "title": T("Taking hold", "Fassen")}, {"id": "lift", "fromS": 0.5, "toS": 2.4, "title": T("Lifting and turning", "Heben und Drehen")}, {"id": "carry", "fromS": 2.4, "toS": 3.2, "title": T("Carrying", "Tragen")}],
     "events": [{"t": 0.3, "kind": "contact-on", "title": T("Hands take the chanter", "Hände fassen die Spielpfeife"), "target": "hands"}, {"t": 0.5, "kind": "contact-off", "title": T("Bag leaves the shelf", "Sack verlässt das Regal"), "target": "shelf"}, {"t": 2.3, "kind": "contact-on", "title": T("Bass drone on the shoulder", "Bassbordune auf der Schulter"), "target": "shoulder"}],
     "tracks": []},
    {"id": "inflate", "title": T("Blowing up the bag and striking in", "Sack aufblasen und anspielen"), "description": T("From the carry the blowpipe goes to the lips and the drones straighten in 1.2 s; three breaths fill the bag, which sags a little between them while the piper breathes in, until it is 0.19 m thick at 4.4 s; then the arm strikes in with 60 N and holds the blowing pressure.", "Aus dem Tragen geht das Anblasrohr an die Lippen und die Bordune richten sich in 1,2 s auf; drei Atemstöße füllen den Sack, der dazwischen beim Einatmen etwas nachgibt, bis er bei 4,4 s 0,19 m dick ist; dann drückt der Arm mit 60 N an und hält den Blasdruck."),
     "durationS": 6.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "carried", "ease": "smooth"}] + [{"t": t, "pose": "played", "ease": "smooth", "bones": puffed(f)} for t, f in BREATHS],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 6.0} for a in ("flank", "shoulder", "hands")],
     "phases": [{"id": "ready", "fromS": 0, "toS": 1.2, "title": T("Blowpipe to the lips", "Anblasrohr an die Lippen")}, {"id": "breath-1", "fromS": 1.2, "toS": 2.4, "title": T("First breath", "Erster Atemstoß")}, {"id": "breath-2", "fromS": 2.4, "toS": 3.6, "title": T("Second breath", "Zweiter Atemstoß")}, {"id": "breath-3", "fromS": 3.6, "toS": 4.4, "title": T("Third breath", "Dritter Atemstoß")}, {"id": "strike-in", "fromS": 4.4, "toS": 6.0, "title": T("Striking in", "Anspielen")}],
     "events": [{"t": 4.5, "kind": "load-on", "title": T("Arm strikes in", "Arm drückt an"), "target": "arm-squeeze"}],
     "tracks": [{"target": "load:arm-squeeze", "ease": "linear", "keys": [{"t": 0, "v": 0.0}, {"t": 4.4, "v": 0.15}, {"t": 4.8, "v": 1.0}, {"t": 6.0, "v": 1.0}]}, {"target": "load:lip-pressure", "ease": "linear", "keys": [{"t": 0, "v": 0.0}, {"t": 1.2, "v": 1.0}, {"t": 6.0, "v": 1.0}]}]},
]

# ---------------------------------------------------------------- references, materials, tags
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46, 553-590; English: Baines, A., Wachsmann, K. P. (1961). Classification of Musical Instruments. Galpin Society Journal 14, 3-29 (bagpipe: a set of reedpipes with a flexible air reservoir, the chanter a conical double-reed pipe with finger holes, 422.112, the drones cylindrical single-reed pipes, 422.22, suffix -62)."},
    {"id": "baines-1960", "citation": "Baines, A. (1960). Bagpipes. Occasional Papers on Technology 9, Pitt Rivers Museum, University of Oxford (the Great Highland bagpipe: bag, five stocks, blowpipe, conical chanter, two tenor drones in two joints and a bass drone in three)."},
    {"id": "cannon-1988", "citation": "Cannon, R. D. (1988). The Highland Bagpipe and its Music. John Donald, Edinburgh (construction, materials and mounts of the instrument, the way it is held and blown, the pipe band)."},
    {"id": "fletcher-rossing-1998", "citation": "Fletcher, N. H., Rossing, T. D. (1998). The Physics of Musical Instruments, 2nd ed. Springer, New York, chapters 13 and 15 (reed-driven conical and cylindrical pipes, blowing pressures of reed instruments of several kilopascals)."},
    {"id": "wood-handbook-2010", "citation": "Forest Products Laboratory (2010). Wood Handbook - Wood as an Engineering Material, General Technical Report FPL-GTR-190. USDA Forest Service, Madison WI (thermal conductivity and specific heat of wood as functions of density; stiffness of dense hardwoods)."},
    {"id": "iso-10456-2007", "citation": "EN ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (thermal conductivity and specific heat of leather, wool textiles, PVC and other plastics)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed. Wiley, table A.11 (emissivities: wood, textiles, leather, plastics, tarnished nickel alloys)."},
    {"id": "din-33402-2", "citation": "DIN 33402-2:2020 Ergonomics - Human body dimensions - Part 2: Values (standing adult: shoulder height about 1.45 m, elbow height about 1.10 m, mouth at about 1.60 m)."},
    {"id": "ashrae-2021", "citation": "ASHRAE (2021). Handbook - Fundamentals, chapter 9 Thermal Comfort (exhaled air near 34 degC and close to saturation; skin and clothing surface temperatures)."},
    {"id": "pipe-catalogues", "citation": "Catalogue-typical data of Great Highland bagpipes of the later twentieth century as pipe makers and second-hand dealers list them (chanter about 0.37 m, tenor drones about 0.42 m and bass drone about 0.80 m above their stocks, medium bag about 0.66 x 0.27 m flat, African blackwood with imitation-ivory mounts and nickel ferrules, 2.3 to 2.9 kg); recalled as typical values, no single catalogue."},
]


def mat(mid, en, de, eps, alpha, rho, k, cp, e=None, f=None, src="authored-estimate", ref="iso-10456-2007"):
    """🧪️ One material."""
    m = {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        m["elasticModulusPa"] = e
    if f:
        m["strengthPa"] = f
    m.update({"source": src, "reference": ref})
    return m


MATERIALS = [
    mat("tartan-cover", "Wool tartan cover over the hide bag, the nap rubbed smooth and faded", "Tartan-Wollüberzug über dem Ledersack, der Flor glattgerieben und verblichen", 0.9, 0.75, 350, 0.05, 1360),
    mat("tartan-worn", "Threadbare tartan where the arm lies, the weave open to the hide", "Fadenscheiniger Tartan, wo der Arm aufliegt, das Gewebe bis auf das Leder offen", 0.88, 0.65, 500, 0.08, 1400),
    mat("leather", "Cowhide of the bag at the neck tie-in, darkened by seasoning", "Rindleder des Sacks an der Halsbindung, von der Sackdichtung nachgedunkelt", 0.9, 0.8, RHO_LEATHER, 0.16, 1500, 1.0e8, 2.0e7),
    mat("blackwood", "African blackwood, the polish worn matt under the fingers", "Grenadillholz, die Politur unter den Fingern matt gegriffen", 0.88, 0.9, RHO_BW, 0.25, 1300, 1.8e10, 1.2e8, "authored-estimate", "wood-handbook-2010"),
    mat("nickel-silver", "Nickel ferrules, tarnished dull", "Nickelzwingen, stumpf angelaufen", 0.15, 0.45, RHO_NS, 33, 380, 1.25e11, 4.0e8, "authored-estimate", "incropera-2018"),
    mat("imitation-ivory", "Imitation ivory of the projecting mounts, ring caps and sole, yellowed", "Elfenbeinimitat der Wulstringe, Becherringe und Sohle, vergilbt", 0.9, 0.35, RHO_IV, 0.2, 1300, 3.0e9, 5.0e7),
    mat("cord-wool", "Braided wool drone cord and tassels, fluffed and faded", "Geflochtene Wollkordel der Bordune mit Quasten, aufgeraut und verblichen", 0.9, 0.6, RHO_CORD, 0.05, 1360),
    mat("plastic-black", "Black plastic: the acetal mouthpiece with tooth marks and the PVC tape wound round the blowpipe", "Schwarzer Kunststoff: das Acetal-Mundstück mit Bissspuren und das um das Anblasrohr gewickelte PVC-Band", 0.92, 0.9, RHO_PL, 0.3, 1470, 3.0e9, 6.0e7),
]

TAG_TITLES = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"woodwind": ("woodwind", "Holzblasinstrument"), "bagpipe": ("bagpipe", "Dudelsack"), "highland-bagpipe": ("Great Highland bagpipe", "Große Hochland-Sackpfeife"), "drone-pipe": ("drone pipe", "Bordunpfeife"), "chanter": ("chanter", "Spielpfeife"), "tartan": ("tartan", "Tartan"), "wool": ("wool", "Wolle"), "african-blackwood": ("African blackwood", "Grenadill"), "imitation-ivory": ("imitation ivory", "Elfenbeinimitat"), "pipe-band": ("pipe band", "Pipe Band"), "worn-fabric": ("worn fabric", "abgewetzter Stoff")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "folk", "woodwind", "bagpipe", "highland-bagpipe", "aerophone", "drone-pipe", "chanter", "mouthpiece", "leather", "tartan", "wool", "worn-fabric", "african-blackwood", "hardwood", "imitation-ivory", "nickel-silver", "pipe-band", "marching", "standing", "passive"]
TAGS = [{"id": t, "title": TAG_TITLES[t] if t in TAG_TITLES else T(*NEW_TAGS[t])} for t in TAG_IDS]

# ---------------------------------------------------------------- thermal
REGION_TITLES = {
    "cover": ("Tartan cover over the bag, with its fringe", "Tartan-Überzug über dem Sack mit seinen Fransen", "tartan-cover", "cylinder", 0.20),
    "cover-worn": ("Threadbare patch of the cover under the arm", "Fadenscheinige Stelle des Überzugs unter dem Arm", "tartan-worn", "cylinder", 0.20),
    "leather": ("Bare hide of the bag at the neck tie-in", "Blankes Leder des Sacks an der Halsbindung", "leather", "cylinder", 0.06),
    "blackwood": ("Blackwood of stocks, drones, chanter and blowpipe", "Grenadillholz von Stöcken, Bordunen, Spielpfeife und Anblasrohr", "blackwood", "cylinder", 0.027),
    "nickel": ("Nickel ferrules", "Nickelzwingen", "nickel-silver", "cylinder", 0.035),
    "ivory": ("Imitation-ivory mounts, ring caps and sole", "Wulstringe, Becherringe und Sohle aus Elfenbeinimitat", "imitation-ivory", "cylinder", 0.045),
    "cords": ("Drone cord and tassels", "Bordunkordel und Quasten", "cord-wool", "cylinder", 0.010),
    "plastics": ("Mouthpiece and the tape round the blowpipe", "Mundstück und das Band um das Anblasrohr", "plastic-black", "cylinder", 0.020),
}
LAYER = {"cover": (0.0045, 600, 1400, "iso-10456-2007"), "cover-worn": (0.003, 800, 1450, "iso-10456-2007"), "leather": (0.0025, RHO_LEATHER, 1500, "iso-10456-2007"), "blackwood": (0.007, RHO_BW, 1300, "wood-handbook-2010"),
         "nickel": (0.001, RHO_NS, 380, "incropera-2018"), "ivory": (0.006, RHO_IV, 1300, "iso-10456-2007"), "cords": (0.004, RHO_CORD, 1360, "iso-10456-2007"), "plastics": (0.003, RHO_PL, 1470, "iso-10456-2007")}
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def thermal_model(areas):
    """🌡️ The passive thermal model with the four air streams of the played instrument."""
    regions = []
    for rid in REGIONS:
        en, de, material, geometry, lc = REGION_TITLES[rid]
        t, rho, cp, ref = LAYER[rid]
        reg = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, 1.0), 4), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.5,
               "layers": [], "heatCapacityJM2K": round(t * rho * cp), "source": "authored-estimate", "reference": ref}
        if rid in ("cover", "blackwood"):
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    emitters = [{"id": eid, "kind": "vent", "title": T(f"Warm moist air of the bag leaving at {en}", f"Warme, feuchte Sackluft, die an {de} austritt"), "anchor": anchor, "directionDeg": 0, "diameterM": 2 * r, "volumeFlowM3S": flow, "temperatureRiseK": 6, "vapourKgPerKg": 0.020, "region": "blackwood", "source": "authored-estimate", "reference": "ashrae-2021"}
                for eid, (anchor, _, _, r, flow, en, de) in EMITTERS.items()]
    return {
        "environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions, "emitters": emitters,
        "assumptions": [
            T("The bagpipe is acoustic and passive: the cover and the blackwood state their nameplate as 0 W passive. All regions are inert surfaces in a shop at 21 degC without sun; the empty bag lies flat and a quarter of its cover rests on the shelf.", "Der Dudelsack ist akustisch und passiv: Überzug und Grenadillholz nennen ihr Typenschild als 0 W passiv. Alle Regionen sind träge Flächen in einem Laden bei 21 °C ohne Sonne; der leere Sack liegt flach, ein Viertel seines Überzugs liegt auf dem Regalboden."),
            T("Played: the piper's breath (exhaled near 34 degC and saturated) mixes in the bag and leaves about 6 K above the room, 0.30 l/s in all: 0.10 l/s at the chanter sole, 0.08 l/s at the bass bell and 0.06 l/s at each tenor bell; arm and flank cover about 45 % of the cover at 31 degC and most of the threadbare patch, the hands 8 % of the blackwood at 33 degC, the lips 30 % of the plastic at 35 degC. Flows, temperatures and covered fractions are authored estimates. Aged surfaces: faded wool 0.90, the threadbare patch 0.88, matt blackwood 0.88, tarnished nickel 0.15 instead of 0.05 to 0.1 polished, yellowed imitation ivory 0.90.", "Gespielt: der Atem des Pfeifers (nahe 34 °C und gesättigt ausgeatmet) mischt sich im Sack und tritt etwa 6 K über der Raumluft aus, zusammen 0,30 l/s: 0,10 l/s an der Sohle der Spielpfeife, 0,08 l/s am Bassbecher und je 0,06 l/s an den Tenorbechern; Arm und Flanke bedecken etwa 45 % des Überzugs bei 31 °C und den größten Teil der fadenscheinigen Stelle, die Hände 8 % des Grenadillholzes bei 33 °C, die Lippen 30 % des Kunststoffs bei 35 °C. Ströme, Temperaturen und bedeckte Anteile sind Schätzungen des Autors. Gealterte Oberflächen: verblichene Wolle 0,90, die fadenscheinige Stelle 0,88, mattes Grenadill 0,88, angelaufenes Nickel 0,15 statt 0,05 bis 0,1 poliert, vergilbtes Elfenbeinimitat 0,90."),
        ],
    }


# ---------------------------------------------------------------- volumes
def tex_box(sid, bone_id, material, region, size, at):
    """🩹️ A thermal-only texture patch for a region a coarse scale cannot show as a body of its own."""
    return {"id": sid, "kind": "box", "bone": bone_id, "material": material, "role": "texture", "tone": 0.5, "size": [r6(c) for c in size], "transform": {"translation": [r6(c) for c in at]}, "texture": True, "region": region}


PATCH_R = {200: 0.0194, 500: 0.0375}
FERRULES = [("chanter-stock-ferrule", "chanter", 0.030, 0.047, 0.0195), ("blowpipe-stock-ferrule", "blowpipe", 0.090, 0.107, 0.0190), ("blowpipe-ferrule", "blowpipe", 0.322, 0.335, 0.0125), ("bass-stock-ferrule", "bass", 0.100, 0.117, 0.0190), ("bass-bottom-ferrule", "bass", 0.292, 0.305, 0.0145), ("bass-mid-ferrule", "bass-mid", 0.0, 0.016, 0.0165), ("bass-mid-top-ferrule", "bass-mid", 0.232, 0.245, 0.0145), ("bass-top-ferrule", "bass-top", 0.0, 0.016, 0.0165)]
for _b in ("drones", "tenor-outer"):
    FERRULES += [(f"{_b}-stock-ferrule", _b, 0.090, 0.107, 0.0190), (f"{_b}-bottom-ferrule", _b, 0.262, 0.275, 0.0140), (f"{_b}-top-ferrule", f"{_b}-top", 0.0, 0.016, 0.0160)]


def thermal_list(plist, s):
    """♨️ The thermal list: references to the body solids of every region, patches for the regions a coarse scale merges, and the four air outlets."""
    out = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in plist if p.solid3d and p.region]
    if s == 100:
        for sid, bone_id, a0, a1, r in FERRULES:
            out.append({"id": f"th-{sid}", "kind": "revolve", "bone": bone_id, "material": "nickel-silver", "role": "texture", "tone": 0.84, "profile": pts(ring(a0, a1, r, r + 0.0006)), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0], "texture": True, "region": "nickel"})
    if s >= 200:
        out.append(tex_box("th-nickel", "chanter", "nickel-silver", "nickel", (0.017, 0.0006, 0.020), (0.0385, PATCH_R[s] + 0.0003, 0.0)))
    if s >= 200:
        wide = 0.0375 if s == 500 else 0.0150
        out.append(tex_box("th-worn", "bag", "tartan-worn", "cover-worn", (0.140, 0.0006, 0.070), (-0.100, 0.0403, 0.0)))
        out.append(tex_box("th-leather", "bag", "leather", "leather", (0.030, 0.0006, 0.030), (0.255, (0.038 if s == 500 else 0.031) + 0.0006, 0.155)))
        out.append(tex_box("th-ivory", "chanter", "imitation-ivory", "ivory", (0.008, 0.0006, 0.030), (0.412, (0.0397 if s == 500 else 0.0300) + 0.0004, 0.0)))
        out.append(tex_box("th-cords", "drones", "cord-wool", "cords", (0.008, 0.0006, 0.020), (CORD_T + 0.02, wide + 0.0004, 0.0)))
        out.append(tex_box("th-plastics", "blowpipe", "plastic-black", "plastics", (0.050, 0.0006, 0.012), (0.360, wide + 0.0004, 0.0)))
    depth = FEATURE[s]
    for eid, (_, bone_id, a, r, _, _, _) in EMITTERS.items():
        wide = max(r, depth / 2)
        outlet = {"id": f"th-{eid}", "kind": "revolve", "bone": bone_id, "material": "blackwood", "role": "detail", "tone": 0.2, "region": "blackwood", "tags": ["emitter", eid], "profile": [[r6(a - depth), wide], [r6(a), wide]], "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        if s == 500:
            outlet["transform"] = {"translation": [0.0, 0.010, 0.0]}
        out.append(outlet)
    return out


_T50 = {f"{b}-{k}": (f"{b}-top" if k in ("top-joint", "bell") else b) for b in ("drones", "tenor-outer") for k in ("stock", "bottom", "top-joint", "bell")}
_T100 = {f"{b}-{k}": (f"{b}-top" if k == "top-joint" else b) for b in ("drones", "tenor-outer") for k in ("stock", "bottom", "top-joint")}
SPANS = {"drones-drone": ["drones-top"], "tenor-outer-drone": ["tenor-outer-top"], "bass-drone": ["bass-mid", "bass-top"]}
STRUCT_MEMBERS = {50: {"bag": "bag", "neck": "bag", "chanter-stock": "chanter", "chanter-top": "chanter", "chanter-body": "chanter", "chanter-bell": "chanter", "blowpipe-stock": "blowpipe", "blowpipe-tube": "blowpipe", **_T50,
                       "bass-stock": "bass", "bass-bottom": "bass", "bass-mid-joint": "bass-mid", "bass-top-joint": "bass-top", "bass-bell": "bass-top", "drones-pin": "drones", "tenor-outer-pin": "tenor-outer", "bass-bottom-pin": "bass", "bass-mid-pin": "bass-mid", "neck-collar": "bag"},
                  100: {"bag": "bag", "neck": "bag", "chanter-stock": "chanter", "chanter-body": "chanter", "blowpipe-stock": "blowpipe", "blowpipe-tube": "blowpipe", **_T100, "bass-stock": "bass", "bass-bottom": "bass", "bass-mid-joint": "bass-mid", "bass-top-joint": "bass-top"},
                  200: {"bag": "bag", "neck": "bag", "chanter": "chanter", "blowpipe": "blowpipe", "drones-drone": "drones", "tenor-outer-drone": "tenor-outer", "bass-drone": "bass"}}
STRUCT_MEMBERS[500] = STRUCT_MEMBERS[200]
GROUPS = {"bag": ("bag", "cheek-outer", "cheek-inner"), "chanter": ("chanter",), "blowpipe": ("blowpipe",), "drones": ("drones", "drones-top"), "tenor-outer": ("tenor-outer", "tenor-outer-top"), "bass": ("bass", "bass-mid", "bass-top")}


def com_in(bones, frame_bone):
    """🎯️ Centre of mass of a set of bones in the frame of one bone, at rest."""
    fr = frames({})
    o, r = fr[frame_bone]
    m, acc = 0.0, [0.0, 0.0, 0.0]
    for b in bones:
        mb, c = MASS[b]
        p = world(fr, b, c)
        m += mb
        acc = [acc[i] + mb * sum(r[k][i] * (p[k] - o[k]) for k in range(3)) for i in range(3)]
    return [a / m for a in acc]


def marker(sid, bone_id, at, r, member, part, material="blackwood"):
    """📌️ A joint or mass marker of the structure list."""
    return {"id": sid, "kind": "ellipsoid", "bone": bone_id, "material": material, "role": "detail", "tone": 0.25, "radii": [r6(r)] * 3, "transform": {"translation": [r6(c) for c in at]}, "member": member, "part": part}


def structure_list(plist, s):
    """🏗️ The structure list: the bag and the five pipes as members, the tie-ins of the stocks as joints, mass marks at the centres of mass."""
    f = FEATURE[s]
    out = [{"id": f"st-{p.id}", "of": p.id, "member": STRUCT_MEMBERS[s][p.id], "part": "member", **({"members": SPANS[p.id]} if p.id in SPANS else {})} for p in plist if p.id in STRUCT_MEMBERS[s]]
    jr = max(f * 0.6, 0.012)
    out.append(marker("joint-chanter", "bag", (CH_AT[0], 0.0, CH_AT[2]), jr, "bag", "joint", "leather"))
    out.append(marker("joint-blowpipe", "blowpipe", (0.030, 0.0, 0.0), jr, "blowpipe", "joint", "leather"))
    out.append(marker("joint-drones", "drones", (0.030, 0.0, 0.0), jr, "drones", "joint", "leather"))
    out.append(marker("joint-tenor-outer", "tenor-outer", (0.030, 0.0, 0.0), jr, "tenor-outer", "joint", "leather"))
    out.append(marker("joint-bass", "bass", (0.030, 0.0, 0.0), jr, "bass", "joint", "leather"))
    for b, bones in GROUPS.items():
        out.append(marker(f"mass-{b}", b, com_in(bones, b), f * 0.6, b, "mass", "tartan-cover" if b == "bag" else "blackwood"))
    return out

VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature. The bag in its cover is a flat pillow of 0.62 x 0.25 x 0.08 m (a loft of twelve superelliptic sections) with a round neck that curves to the chanter stock and ends in a collar of bare hide; on either side four layers lie inside the pillow while the bag is empty; the air carries the outermost, the cheek on its own bone, 55 mm out and the three under it by a quarter, a half and three quarters of that way (solids weighted between the bag and the cheek), each cut to stay inside one round outline, so that the full bag is one swollen body 0.19 m thick without grooves. Every turned part is a revolve about its pipe: five stocks with nickel ferrules, the bottom joints with their projecting mounts, ferrules and tuning pins, the top joints with ferrule, mount and a hollow bell with its bush, the imitation-ivory ring caps of the middle tenor and the bass (the ring cap of the outer tenor is missing and its bell ends in bare wood), the chanter with its bulb, the conical body, the hollow bell and the sole ring, the blowpipe with mount, ferrule and mouthpiece and a 40 mm wrap of tape as a thicker sleeve. The drone cord is one 8 mm tube through the three drones with a double wrap on each, its two ends hang from the bass as cords with knot and tassel; the fringe of the cover is a 4 mm sheet with a zigzag edge and a torn gap of 45 mm; the threadbare patch is a 0.6 mm texture sheet on the core and on the arm-side cheek.", "Körper für das Merkmal von 7,5 mm. Der Sack in seinem Überzug ist ein flaches Kissen von 0,62 x 0,25 x 0,08 m (ein Loft aus zwölf superelliptischen Schnitten) mit einem runden Hals, der sich zum Stock der Spielpfeife krümmt und in einem Kragen aus blankem Leder endet; auf jeder Seite liegen vier Schichten im Kissen, solange der Sack leer ist; die Luft trägt die äußerste, die Wange auf eigenem Knochen, 55 mm hinaus und die drei darunter um ein Viertel, die Hälfte und drei Viertel dieses Weges (zwischen Sack und Wange gewichtete Körper), jede so geschnitten, dass sie in einem runden Umriss bleibt, so dass der volle Sack ein praller Körper von 0,19 m Dicke ohne Rillen ist. Jedes gedrechselte Teil ist ein Rotationskörper um seine Pfeife: fünf Stöcke mit Nickelzwingen, die Unterteile mit Wulstringen, Zwingen und Stimmzapfen, die Oberteile mit Zwinge, Wulstring und hohlem Becher samt Buchse, die Becherringe aus Elfenbeinimitat an mittlerem Tenor und Bass (der Becherring des äußeren Tenors fehlt, sein Becher endet in blankem Holz), die Spielpfeife mit Kopf, konischem Rohr, hohlem Becher und Sohlenring, das Anblasrohr mit Wulstring, Zwinge und Mundstück und einer 40 mm breiten Bandwicklung als dickerer Hülse. Die Bordunkordel ist ein 8-mm-Strang durch die drei Bordune mit doppelter Wicklung an jeder, ihre zwei Enden hängen als Kordeln mit Knoten und Quaste vom Bass; die Fransen des Überzugs sind eine 4-mm-Bahn mit Zackenrand und einer ausgerissenen Lücke von 45 mm; die fadenscheinige Stelle ist eine 0,6 mm dicke Texturlage auf Kern und armseitiger Wange."),
        T("Thermal: references to the body solids of eight regions and four air outlets as discs in the chanter sole and the three bells, tagged for their emitters. Structure: the bag core and neck, the stocks, joints and bells of the five pipes as members of their pipe; joints at the five tie-ins, mass marks at the centres of mass of bag, chanter, blowpipe and the three drones.", "Thermik: Verweise auf die Körper von acht Regionen und vier Luftauslässe als Scheiben in der Sohle der Spielpfeife und in den drei Bechern, für ihre Emitter markiert. Tragwerk: Sackkern und Hals, die Stöcke, Teile und Becher der fünf Pfeifen als Stäbe ihrer Pfeife; Gelenke an den fünf Einbindungen, Massemarken in den Schwerpunkten von Sack, Spielpfeife, Anblasrohr und den drei Bordunen."),
    ],
    100: [
        T("Body for the 15 mm feature, drawn anew: the bag core from eight sections with three layers on either side that the air spreads to one round outline, the neck four points with its hide collar; each stock with its ferrule one stepped profile, each bottom joint with ferrule and tuning pin one profile, the mounts as beads of 23 mm, each top joint with its filled bell one profile, the ring caps and the sole as 15 mm discs, the chanter body with its bulb one profile, the blowpipe one profile under the 40 mm tape sleeve with the mouthpiece as its own cone; the cord at its true 8 mm as a declared slender strand, both cord ends with a tassel each; the fringe a sheet with a straight edge and the torn gap; the worn patch six points.", "Körper für das Merkmal von 15 mm, neu gezeichnet: der Sackkern aus acht Schnitten mit drei Schichten auf jeder Seite, die die Luft zu einem runden Umriss spreizt, der Hals vier Punkte mit seinem Lederkragen; jeder Stock mit seiner Zwinge ein gestuftes Profil, jedes Unterteil mit Zwinge und Stimmzapfen ein Profil, die Wulstringe als Wülste von 23 mm, jedes Oberteil mit gefülltem Becher ein Profil, Becherringe und Sohle als 15-mm-Scheiben, das Rohr der Spielpfeife mit Kopf ein Profil, das Anblasrohr ein Profil unter der 40-mm-Bandhülse mit dem Mundstück als eigenem Kegel; die Kordel in ihren wahren 8 mm als deklarierter schlanker Strang, beide Kordelenden mit je einer Quaste; die Fransen eine Bahn mit geradem Rand und der Lücke; die abgewetzte Stelle sechs Punkte."),
        T("Thermal: the body solids by reference, the nickel as fourteen thermal sleeves on the ferrules. Structure follows the body; joints and mass marks from 9 mm.", "Thermik: die Körper per Verweis, das Nickel als vierzehn thermische Hülsen auf den Zwingen. Das Tragwerk folgt dem Körper; Gelenke und Massemarken ab 9 mm."),
    ],
    200: [
        T("Body for the 30 mm feature: the bag core from six sections with three layers on either side for the blown bag, neck and hide collar one tube; every pipe is one turned profile from the stock to the bell with its wood widened from 24 to 27 mm to 30 mm and its mounts kept as 32 mm swellings; the outer tenor still ends 10 mm short without its ring cap; the fringe one plain sheet. Cord, tassels, tape and worn patch are below the feature and left out.", "Körper für das Merkmal von 30 mm: der Sackkern aus sechs Schnitten mit drei Schichten auf jeder Seite für den geblasenen Sack, Hals und Lederkragen ein Rohr; jede Pfeife ist ein gedrechseltes Profil vom Stock bis zum Becher, ihr Holz von 24 bis 27 mm auf 30 mm verbreitert, die Wulstringe als 32-mm-Verdickungen erhalten; der äußere Tenor endet weiter 10 mm kürzer ohne Becherring; die Fransen eine glatte Bahn. Kordel, Quasten, Band und abgewetzte Stelle liegen unter dem Merkmal und entfallen."),
        T("Thermal: the body solids by reference; worn cover, hide, nickel, imitation ivory, cord and plastic as thermal patches in place. Structure: bag, neck and the five pipes as members; joints and mass marks 18 mm.", "Thermik: die Körper per Verweis; abgewetzter Überzug, Leder, Nickel, Elfenbeinimitat, Kordel und Kunststoff als thermische Flecken am Ort. Tragwerk: Sack, Hals und die fünf Pfeifen als Stäbe; Gelenke und Massemarken 18 mm."),
    ],
    500: [
        T("Body for the 75 mm feature, the model already minimal: the bag one pillow of five sections, 80 mm thick, with three 76 mm layers on either side for the blown bag and a neck of 76 mm; each of the five pipes one rod widened from 21 to 33 mm to 75 mm (the bells to 80 mm) on its true axis and at its true length, so the fan of the three drones, the chanter and the blowpipe keep the outline of the instrument. Fringe, cord, tassels, mounts and ferrules are below the feature and left out.", "Körper für das Merkmal von 75 mm, das Modell bereits minimal: der Sack ein Kissen aus fünf Schnitten, 80 mm dick, mit drei 76-mm-Schichten auf jeder Seite für den geblasenen Sack und einem Hals von 76 mm; jede der fünf Pfeifen ein von 21 bis 33 mm auf 75 mm verbreiterter Stab (die Becher auf 80 mm) auf ihrer wahren Achse und in wahrer Länge, so dass der Fächer der drei Bordune, die Spielpfeife und das Anblasrohr den Umriss des Instruments behalten. Fransen, Kordel, Quasten, Wulstringe und Zwingen liegen unter dem Merkmal und entfallen."),
        T("Thermal: the body solids by reference; worn cover, hide, nickel, imitation ivory, cord and plastic as thermal patches in place. Structure: bag, neck and the five pipes as members; joints and mass marks 45 mm.", "Thermik: die Körper per Verweis; abgewetzter Überzug, Leder, Nickel, Elfenbeinimitat, Kordel und Kunststoff als thermische Flecken am Ort. Tragwerk: Sack, Hals und die fünf Pfeifen als Stäbe; Gelenke und Massemarken 45 mm."),
    ],
}


def volume(s):
    """🧊️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist if p.solid3d], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.15, "texture": 0.1, "glazing": None, "ground": 0.25}, 200: {"body": 0.2, "detail": 0.15, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REP_DECISIONS = {
    50: {
        "silhouette": T("1:50, pens 0.25 / 0.18 / 0.10 mm. Every part is drawn from the numbers of its solid (the bag as the one outline of its core and air layers, lofts for neck and cords, revolved profiles for every turned part, swept sheets for fringe and patches), so the three views follow every pose: the flat pillow of the bag with its curved neck, the fan of three drones, the chanter and the blowpipe.", "1:50, Stifte 0,25 / 0,18 / 0,10 mm. Jedes Teil ist aus den Zahlen seines Körpers gezeichnet (der Sack als der eine Umriss seines Kerns und seiner Luftschichten, Lofts für Hals und Kordeln, Rotationsprofile für jedes Drechselteil, gezogene Bahnen für Fransen und Flecken), so folgen die drei Ansichten jeder Pose: das flache Kissen des Sacks mit gekrümmtem Hals, der Fächer der drei Bordune, die Spielpfeife und das Anblasrohr."),
        "retained": T("Bag as one outline, neck, hide collar, fringe with its torn gap; five stocks with ferrules; every joint, mount, ferrule, tuning pin, bell and ring cap of the drones (none on the outer tenor); chanter with bulb, body, bell and sole; blowpipe with mount, tape sleeve, ferrule and mouthpiece; cord, wraps, two cord ends with knots and tassels.", "Sack als ein Umriss, Hals, Lederkragen, Fransen mit ihrer Lücke; fünf Stöcke mit Zwingen; jedes Teil, jeder Wulstring, jede Zwinge, jeder Stimmzapfen, Becher und Becherring der Bordune (keiner am äußeren Tenor); Spielpfeife mit Kopf, Rohr, Becher und Sohle; Anblasrohr mit Wulstring, Bandhülse, Zwinge und Mundstück; Kordel, Wicklungen, zwei Kordelenden mit Knoten und Quasten."),
        "merged": T("The hemp of the tuning pins is the lighter tone of the pin; the many threads of the fringe are one sheet with a zigzag edge; the two turns of each cord wrap are one ring.", "Der Hanf der Stimmzapfen ist der hellere Tonwert des Zapfens; die vielen Fäden der Fransen sind eine Bahn mit Zackenrand; die zwei Windungen jeder Kordelwicklung sind ein Ring."),
        "omitted": T("Reeds, the bores inside the joints, the stitching of the bag and the cover's zip.", "Rohrblätter, die Bohrungen in den Teilen, die Naht des Sacks und der Reißverschluss des Überzugs."),
        "thinElements": T("The 8 mm cord and cord ends are drawn at true size as detail; the sett of the tartan, the combing of the drones, the worn rings between the finger holes and the finger holes themselves are texture strokes of 0.10 mm.", "Die 8-mm-Kordel und die Kordelenden sind in wahrer Größe als Detail gezeichnet; das Karo des Tartans, die Rillen der Bordune, die abgegriffenen Ringe zwischen den Grifflöchern und die Grifflöcher selbst sind Texturstriche von 0,10 mm."),
        "hatching": T("No hatch. Each view has its own inner lines: the plan shows the sett across and along the flat bag, the seven finger holes as small squares, the worn patch as an outlined field and the combing of the drones; the side elevation the sett bands across the bag and, when it is full, across and along its arm side with the worn patch, the thumb hole and the worn rings of the chanter; the front elevation the lines of the sett along the bag end-on, the combing and the worn rings.", "Keine Schraffur. Jede Ansicht hat ihre eigenen Binnenlinien: der Grundriss zeigt das Karo quer und längs über den flachen Sack, die sieben Grifflöcher als kleine Quadrate, die abgewetzte Stelle als umrandetes Feld und die Rillen der Bordune; die Seitenansicht die Karobänder quer über den Sack und, wenn er voll ist, quer und längs über seine Armseite mit der abgewetzten Stelle, das Daumenloch und die abgegriffenen Ringe der Spielpfeife; die Vorderansicht die Längslinien des Karos von der Stirn, die Rillen und die abgegriffenen Ringe."),
        "styles": T("Tones: blackwood 0.22, tuning pins 0.42, cover 0.50, fringe 0.58, cord 0.60, threadbare patch 0.70, nickel 0.84, imitation ivory 0.94, plastic and tape 0.04 to 0.10, hide 0.36.", "Tonwerte: Grenadill 0,22, Stimmzapfen 0,42, Überzug 0,50, Fransen 0,58, Kordel 0,60, fadenscheinige Stelle 0,70, Nickel 0,84, Elfenbeinimitat 0,94, Kunststoff und Band 0,04 bis 0,10, Leder 0,36."),
        "overlays": T("Every shape carries its thermal region: cover, worn cover, hide, blackwood, nickel, imitation ivory, cords, plastics.", "Jede Form trägt ihre thermische Region: Überzug, abgewetzter Überzug, Leder, Grenadill, Nickel, Elfenbeinimitat, Kordeln, Kunststoff."),
    },
    100: {
        "silhouette": T("1:100, pens 0.20 / 0.15 / 0.10 mm, drawn anew from the 1:100 solids: the pillow with neck and hide collar, stepped stocks, joints with beads for the mounts and filled bells.", "1:100, Stifte 0,20 / 0,15 / 0,10 mm, neu aus den 1:100-Körpern gezeichnet: das Kissen mit Hals und Lederkragen, gestufte Stöcke, Teile mit Wülsten für die Wulstringe und gefüllten Bechern."),
        "retained": T("Bag as one outline, neck, collar, fringe with the gap, worn patch; stocks, joints, mounts, ring caps (none on the outer tenor), sole, tape sleeve, cord and both cord ends with their tassels.", "Sack als ein Umriss, Hals, Kragen, Fransen mit der Lücke, abgewetzte Stelle; Stöcke, Teile, Wulstringe, Becherringe (keiner am äußeren Tenor), Sohle, Bandhülse, Kordel und beide Kordelenden mit ihren Quasten."),
        "merged": T("Each stock with its ferrule, each bottom joint with ferrule and tuning pin, each top joint with its bell, the chanter with its bulb; top ferrules join their mounts.", "Jeder Stock mit seiner Zwinge, jedes Unterteil mit Zwinge und Stimmzapfen, jedes Oberteil mit seinem Becher, die Spielpfeife mit ihrem Kopf; die oberen Zwingen gehen in ihren Wulstringen auf."),
        "omitted": T("Bell bushes, finger holes, combing, cord wraps, knots, the zigzag of the fringe.", "Becherbuchsen, Grifflöcher, Rillen, Kordelwicklungen, Knoten, die Zacken der Fransen."),
        "thinElements": T("The cord stays at its true 8 mm as a detail stroke; three sett lines across and one along the bag are texture strokes of 0.10 mm.", "Die Kordel bleibt in ihren wahren 8 mm als Detailstrich; drei Karolinien quer und eine längs über den Sack sind Texturstriche von 0,10 mm."),
        "hatching": T("No hatch. The plan keeps three sett lines across and one along the bag and the worn patch, the front elevation the one line along the bag, the side elevation the same lines and the worn patch on the arm side of the full bag.", "Keine Schraffur. Der Grundriss behält drei Karolinien quer und eine längs über den Sack und die abgewetzte Stelle, die Vorderansicht die eine Längslinie, die Seitenansicht dieselben Linien und die abgewetzte Stelle auf der Armseite des vollen Sacks."),
        "styles": T("Tones as at 1:50: blackwood 0.22, cover 0.50, fringe 0.58, cord 0.60, worn patch 0.70, imitation ivory 0.94, tape 0.04, hide 0.36.", "Tonwerte wie bei 1:50: Grenadill 0,22, Überzug 0,50, Fransen 0,58, Kordel 0,60, abgewetzte Stelle 0,70, Elfenbeinimitat 0,94, Band 0,04, Leder 0,36."),
        "overlays": T("The stocks carry blackwood and nickel, the top mounts imitation ivory and nickel, the mouthpiece and the tape the plastics.", "Die Stöcke tragen Grenadill und Nickel, die oberen Wulstringe Elfenbeinimitat und Nickel, Mundstück und Band den Kunststoff."),
    },
    200: {
        "silhouette": T("1:200, pen 0.20 mm: the pillow of the bag with its neck, the fringe and five turned pipes with their swellings, filled in two tones.", "1:200, Stift 0,20 mm: das Kissen des Sacks mit seinem Hals, die Fransen und fünf gedrechselte Pfeifen mit ihren Verdickungen, in zwei Tonwerten gefüllt."),
        "retained": T("Bag as one outline, neck, fringe, chanter, blowpipe, three drones.", "Sack als ein Umriss, Hals, Fransen, Spielpfeife, Anblasrohr, drei Bordune."),
        "merged": T("Every pipe is one profile from stock to bell; neck and hide collar are one tube.", "Jede Pfeife ist ein Profil vom Stock bis zum Becher; Hals und Lederkragen sind ein Rohr."),
        "omitted": T("Cord, tassels, tape, worn patch, the gap of the fringe, all inner lines.", "Kordel, Quasten, Band, abgewetzte Stelle, die Lücke der Fransen, alle Binnenlinien."),
        "thinElements": T("Widened for the scale: the wood of the pipes from 24 to 27 mm to 30 mm, the blowpipe from 20 to 30 mm with its tip lying on the shelf.", "Für den Maßstab verbreitert: das Holz der Pfeifen von 24 bis 27 mm auf 30 mm, das Anblasrohr von 20 auf 30 mm, seine Spitze auf dem Regalboden liegend."),
        "hatching": T("None.", "Keine."),
        "styles": T("Blackwood 0.22, cover 0.50, fringe 0.58; one body pen of 0.2 mm.", "Grenadill 0,22, Überzug 0,50, Fransen 0,58; ein Körperstift von 0,2 mm."),
        "overlays": T("The pipes carry blackwood, nickel and imitation ivory, the blowpipe also the plastics, the neck cover and hide.", "Die Pfeifen tragen Grenadill, Nickel und Elfenbeinimitat, das Anblasrohr auch den Kunststoff, der Hals Überzug und Leder."),
    },
    500: {
        "silhouette": T("1:500, pen 0.20 mm: clean filled shapes, the pillow of the bag with its neck and five rods, which keep the fan of the drones, the chanter and the blowpipe readable as the outline of a bagpipe on 3 mm of paper.", "1:500, Stift 0,20 mm: saubere gefüllte Formen, das Kissen des Sacks mit seinem Hals und fünf Stäbe, die den Fächer der Bordune, die Spielpfeife und das Anblasrohr auf 3 mm Papier als Umriss eines Dudelsacks lesbar halten."),
        "retained": T("Bag as one outline, neck, chanter, blowpipe, three drones.", "Sack als ein Umriss, Hals, Spielpfeife, Anblasrohr, drei Bordune."),
        "merged": T("Every pipe with its stock, mounts and bell is one rod.", "Jede Pfeife mit Stock, Wulstringen und Becher ist ein Stab."),
        "omitted": T("Fringe, cord, tassels, mounts, ferrules, tape, worn patch.", "Fransen, Kordel, Quasten, Wulstringe, Zwingen, Band, abgewetzte Stelle."),
        "thinElements": T("Widened for the print: the five pipes from 21 to 33 mm to 75 mm (bells 80 mm), their axes raised 7.5 to 31 mm so that they lie on the shelf, the neck from 62 to 76 mm; the body pen of 0.2 mm carries them to the print feature.", "Für den Druck verbreitert: die fünf Pfeifen von 21 bis 33 mm auf 75 mm (Becher 80 mm), ihre Achsen 7,5 bis 31 mm angehoben, damit sie auf dem Regalboden liegen, der Hals von 62 auf 76 mm; der Körperstift von 0,2 mm trägt sie auf das Druckmerkmal."),
        "hatching": T("None.", "Keine."),
        "styles": T("Blackwood 0.22, cover 0.50; one body pen of 0.2 mm.", "Grenadill 0,22, Überzug 0,50; ein Körperstift von 0,2 mm."),
        "overlays": T("The pipes carry blackwood, nickel and imitation ivory, the blowpipe also the plastics, the neck cover and hide.", "Die Pfeifen tragen Grenadill, Nickel und Elfenbeinimitat, das Anblasrohr auch den Kunststoff, der Hals Überzug und Leder."),
    },
}
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}


def representation(s):
    """🗺️ One authored representation: each view lists the parts it shows, painted farthest first by their rest-pose nearness; the marks on the empty bag lie on its top in the plan."""
    fr = frames({})
    geometry = {}
    for view, near in NEARNESS.items():
        plist = [p for p in parts(s) if view in p.views]

        def key(k):
            q = [near(world(fr, plist[k].bone, x)) for x in plist[k].points()]
            if view == "plan" and plist[k].bone == "bag" and plist[k].role == "texture":
                q.append(BAG_Y + 0.0405)
            return (plist[k].group, max(q) + (0.0005 if plist[k].role == "texture" else 0.0), k)
        geometry[view] = [plist[k].shape(2.0 + rank * 0.01) for rank, k in enumerate(sorted(range(len(plist)), key=key))]
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": [], "geometry": geometry, "decisions": REP_DECISIONS[s]}


# ---------------------------------------------------------------- rig masses and sections
def annulus(ro, ri, material, en, de):
    """⭕️ The section of a bored pipe."""
    return {"areaM2": float(f"{math.pi * (ro ** 2 - ri ** 2):.4e}"), "secondMomentM4": float(f"{math.pi / 4 * (ro ** 4 - ri ** 4):.4e}"), "extremeFibreM": ro, "material": material, "title": T(en, de)}


def finish_rig():
    """🩻️ Masses and sections into the rig."""
    by = {b["id"]: b for b in RIG_BONES}
    for bid, (m, c) in MASS.items():
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": "pipe-catalogues"}
    r, t = 0.095, 0.0025
    by["bag"]["section"] = {"areaM2": float(f"{TAU * r * t:.4e}"), "secondMomentM4": float(f"{math.pi * r ** 3 * t:.4e}"), "extremeFibreM": r, "material": "leather", "title": T("Blown bag cut across: a hide tube of 0.19 m with a 2.5 mm wall", "Geblasener Sack im Querschnitt: ein Lederschlauch von 0,19 m mit 2,5 mm Wand")}
    by["chanter"]["section"] = annulus(0.0125, 0.0065, "blackwood", "Chanter at mid length: 25 mm blackwood with a 13 mm conical bore", "Spielpfeife in halber Länge: 25 mm Grenadill mit 13 mm konischer Bohrung")
    by["blowpipe"]["section"] = annulus(0.0105, 0.0050, "blackwood", "Blowpipe: 21 mm blackwood with a 10 mm bore", "Anblasrohr: 21 mm Grenadill mit 10 mm Bohrung")
    for bid in ("drones", "tenor-outer"):
        by[bid]["section"] = annulus(0.0120, 0.0040, "blackwood", "Tenor drone bottom joint: 24 mm blackwood with an 8 mm bore", "Unterteil der Tenorbordune: 24 mm Grenadill mit 8 mm Bohrung")
    by["bass"]["section"] = annulus(0.0125, 0.0040, "blackwood", "Bass drone bottom joint: 25 mm blackwood with an 8 mm bore", "Unterteil der Bassbordune: 25 mm Grenadill mit 8 mm Bohrung")


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T("Stored, the instrument lies on the shelf with the flat bag as its one contact of 0.55 x 0.22 m; the pipes lie beside it and their weight is taken to the bag through the stocks. Carried and played, the bag is clamped against the left flank (pin), the bass drone lies on the left shoulder (roller) and both hands hold the chanter (pin); played, the left arm presses about 60 N on the arm side of the full bag, which keeps the air at about 7.5 kPa on the roughly 80 cm2 it bears on, and the lips hold the mouthpiece with 5 N.", "Gelagert liegt das Instrument mit dem flachen Sack als einzigem Kontakt von 0,55 x 0,22 m im Regal; die Pfeifen liegen daneben, ihr Gewicht geht über die Stöcke in den Sack. Getragen und gespielt ist der Sack gegen die linke Flanke geklemmt (Gelenk), die Bassbordune liegt auf der linken Schulter (Rollenlager) und beide Hände halten die Spielpfeife (Gelenk); gespielt drückt der linke Arm mit etwa 60 N auf die Armseite des vollen Sacks, was die Luft auf den etwa 80 cm2, auf denen er aufliegt, bei etwa 7,5 kPa hält, und die Lippen halten das Mundstück mit 5 N."),
        T("The solver treats the asset as one rigid body; the soft bag, which in truth lets every stock swing, is rigid in each pose. Masses are volumes of revolution less the bores times density: African blackwood 1270 kg/m3, imitation ivory 1350 kg/m3, nickel ferrules 8700 kg/m3 as sleeves over the wood, acetal 1420 kg/m3, wool cord 400 kg/m3; the hide bag with its cover, seasoning and the five tie-ins is set at 0.49 kg (0.30 kg core, 0.05 kg each cheek, 0.09 kg neck and collar) and the fringe at 0.03 kg as authored estimates; the two cord ends with their tassels, 0.034 kg, ride on massless bones and are counted at the cord wrap of the bass drone from which they hang.", "Der Löser behandelt das Asset als einen starren Körper; der weiche Sack, der in Wahrheit jeden Stock schwenken lässt, ist in jeder Pose starr. Massen sind Rotationsvolumen abzüglich der Bohrungen mal Dichte: Grenadill 1270 kg/m3, Elfenbeinimitat 1350 kg/m3, Nickelzwingen 8700 kg/m3 als Hülsen über dem Holz, Acetal 1420 kg/m3, Wollkordel 400 kg/m3; der Ledersack mit Überzug, Dichtmittel und den fünf Einbindungen ist mit 0,49 kg angesetzt (0,30 kg Kern, je 0,05 kg Wange, 0,09 kg Hals und Kragen), die Fransen mit 0,03 kg, als Schätzungen des Autors; die zwei Kordelenden mit ihren Quasten, 0,034 kg, sitzen auf masselosen Knochen und zählen an der Kordelwicklung der Bassbordune, von der sie hängen."),
    ],
    "clinical": False,
}


def build(areas):
    """🏁️ Assembles and writes the document."""
    finish_rig()
    (bx, by_, bz) = bounds(P50, {})
    fr = frames({})
    chanter_len = SOLE - 0.047
    asset = {
        "id": "used-bagpipes",
        "category": "objects",
        "title": T("Used Highland Bagpipes", "Gebrauchter Dudelsack"),
        "summary": T(
            f"A second-hand Great Highland bagpipe as a used-instrument dealer or the store of a pipe band offers it, re-hemped, seasoned and ready to play again: a hide bag of 0.62 x 0.25 m in a faded wool tartan cover with a fringe, five blackwood stocks, a conical chanter of {chanter_len:.2f} m with an imitation-ivory sole, a blowpipe with a plastic mouthpiece, two tenor drones in two joints and a bass drone in three, {T_TOP + T_END - 0.107:.2f} m and {B_MID + B_TOP + B_END - 0.117:.2f} m long above their stocks, with imitation-ivory mounts and nickel ferrules, tied in their fan by a wool cord with two tassels; {M_TOTAL:.2f} kg. Its use shows: the tartan is threadbare where the arm lies, the fringe has a torn gap, the ring cap of the outer tenor drone is missing, black tape is wound round the blowpipe, the polish of the chanter is worn matt between the finger holes and the nickel is dull. Poses: laid out flat on the shelf with the bag empty, carried under the arm, played marching with the bag blown 0.19 m thick and the bass drone on the left shoulder.",
            f"Eine gebrauchte Große Hochland-Sackpfeife, wie sie ein Gebrauchtinstrumentenhandel oder das Lager einer Pipe Band anbietet, neu gewickelt, abgedichtet und wieder spielbereit: ein Ledersack von 0,62 x 0,25 m in einem verblichenen Tartan-Wollüberzug mit Fransen, fünf Stöcke aus Grenadill, eine konische Spielpfeife von {chanter_len:.2f} m mit Sohle aus Elfenbeinimitat, ein Anblasrohr mit Kunststoffmundstück, zwei zweiteilige Tenorbordune und eine dreiteilige Bassbordune, {T_TOP + T_END - 0.107:.2f} m und {B_MID + B_TOP + B_END - 0.117:.2f} m lang über ihren Stöcken, mit Wulstringen aus Elfenbeinimitat und Nickelzwingen, von einer Wollkordel mit zwei Quasten in ihrem Fächer gehalten; {M_TOTAL:.2f} kg. Der Gebrauch zeigt sich: der Tartan ist fadenscheinig, wo der Arm aufliegt, in den Fransen ist eine Lücke ausgerissen, der Becherring der äußeren Tenorbordune fehlt, um das Anblasrohr ist schwarzes Band gewickelt, die Politur der Spielpfeife ist zwischen den Grifflöchern matt gegriffen und das Nickel stumpf. Posen: flach im Regal ausgelegt mit leerem Sack, unter dem Arm getragen, im Marschieren gespielt mit 0,19 m dick geblasenem Sack und der Bassbordune auf der linken Schulter."),
        "tags": TAGS,
        "provenance": with_source_statement({"author": "Semio staffage instrument authors (used and reclaimed completion, row 45)", "method": "handcrafted", "created": "2026-12-24", "references": REFS,
                       "notes": T(
                           f"Great Highland bagpipe (Hornbostel-Sachs 422.112-62 for the chanter with 422.22-62 for the drones). Chanter {chanter_len:.3f} m from its top to the sole of 60 mm, seven finger holes and a thumb hole; tenor drones {T_TOP + T_END - 0.107:.3f} m and bass drone {B_MID + B_TOP + B_END - 0.117:.3f} m above stocks of 33 mm, drone joints 24 to 27 mm, bells 53 to 57 mm, ring caps 56 and 60 mm; blowpipe with mouthpiece {BP_TIP - 0.107:.3f} m; drone stocks 65 mm apart, the bass leaning 9 and the outer tenor 8 degrees from the middle tenor; bag 0.62 x 0.25 m, 0.08 m thick empty and 0.19 m blown; {M_TOTAL:.3f} kg from volumes less bores and set masses for the bag. All dimensions are catalogue-typical values recalled by the author and authored estimates; nothing was measured. Traces of use: threadbare tartan under the arm, a torn gap in the fringe, the missing ring cap of the outer tenor, tape round the blowpipe, the matt-worn chanter, dull nickel, yellowed imitation ivory, a fluffed cord. Nothing that stops it from being played.",
                           f"Große Hochland-Sackpfeife (Hornbostel-Sachs 422.112-62 für die Spielpfeife mit 422.22-62 für die Bordune). Spielpfeife {chanter_len:.3f} m vom Kopf bis zur Sohle von 60 mm, sieben Grifflöcher und ein Daumenloch; Tenorbordune {T_TOP + T_END - 0.107:.3f} m und Bassbordune {B_MID + B_TOP + B_END - 0.117:.3f} m über Stöcken von 33 mm, Bordunteile 24 bis 27 mm, Becher 53 bis 57 mm, Becherringe 56 und 60 mm; Anblasrohr mit Mundstück {BP_TIP - 0.107:.3f} m; Bordunstöcke im Abstand von 65 mm, der Bass 9 und der äußere Tenor 8 Grad vom mittleren Tenor abgespreizt; Sack 0,62 x 0,25 m, leer 0,08 m und geblasen 0,19 m dick; {M_TOTAL:.3f} kg aus Volumen abzüglich Bohrungen und angesetzten Massen für den Sack. Alle Maße sind katalogtypische Werte aus der Erinnerung des Autors und Schätzungen des Autors; nichts wurde gemessen. Gebrauchsspuren: fadenscheiniger Tartan unter dem Arm, eine ausgerissene Lücke in den Fransen, der fehlende Becherring des äußeren Tenors, Band um das Anblasrohr, die matt gegriffene Spielpfeife, stumpfes Nickel, vergilbtes Elfenbeinimitat, eine aufgeraute Kordel. Nichts, was das Spielen verhindert.")}),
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
        "presentation": {"defaultPose": "stored", "defaultClip": "inflate", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] masses { {b: round(m, 3) for b, (m, _) in MASS.items()} } total {M_TOTAL:.3f}")
    print(f"[DEBUG] bounds stored {[[round(c, 3) for c in b] for b in (bx, by_, bz)]}")
    for name, pose, y in (("carried", CARRIED, ROOT_CARRY), ("played", PLAYED, ROOT_PLAY)):
        f2 = frames({**pose, "__root": {"y": y}})
        print(f"[DEBUG] {name} bounds {[[round(c, 3) for c in b] for b in bounds(P50, {**pose, '__root': {'y': y}})]} lips {[round(c, 3) for c in world(f2, 'blowpipe', (BP_TIP, 0, 0))]} sole {[round(c, 3) for c in world(f2, 'chanter', (SOLE, 0, 0))]} bass top {[round(c, 3) for c in world(f2, 'bass-top', (B_END, 0, 0))]} shoulder {[round(c, 3) for c in world(f2, 'bass', (0.22, 0, 0))]} outer top {[round(c, 3) for c in world(f2, 'tenor-outer-top', (0.222, 0, 0))]} tassel {[round(c, 3) for c in world(f2, 'tassel-a', (0.3, 0, 0))]} holes {[round(c, 2) for c in f2['chanter'][1][0][1:2] + f2['chanter'][1][1][1:2] + f2['chanter'][1][2][1:2]]}")
    print(f"[DEBUG] rest bass top {[round(c, 3) for c in world(fr, 'bass-top', (B_END, 0, 0))]} sole {[round(c, 3) for c in world(fr, 'chanter', (SOLE, 0, 0))]} lips {[round(c, 3) for c in world(fr, 'blowpipe', (BP_TIP, 0, 0))]} tassel {[round(c, 3) for c in world(fr, 'tassel-a', (0.3, 0, 0))]}")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} parts {len(pl)} solids {sum(1 for p in pl if p.solid3d)}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
