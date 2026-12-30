"""🎺️ Authoritative generator of the staffage asset `used-tuba`: every hand-chosen number of the used B flat tuba with four rotary valves, its mouthpiece, its padded gig bag and its playing stand lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-tuba.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

Every physical part is defined once per scale in the rest frame of its bone (u along the bone, v its normal, w lateral) and written twice: as a 3D solid of the `volumes` lists and as a 2D shape with a `solid` placement of the same profile, so the three views and the model agree in every pose and clip instant. Each scale has its own hand-drawn part list.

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


def run(segments, r0, r1=None):
    """🪈️ A tube centre line in the plane of the coil (a towards the bell, b towards the mouthpiece side) from `("line", (a, b))` points and `("arc", (ca, cb), R, a0, a1, n)` arcs, tapering linearly along its length from radius r0 to r1, returned in the horn frame as (u, w, r) with w = -b."""
    out = []
    for seg in segments:
        if seg[0] == "line":
            new = [seg[1]]
        else:
            new = arc(seg[1][0], seg[1][1], seg[2], seg[3], seg[4], seg[5])
        for p in new:
            if not out or math.hypot(out[-1][0] - p[0], out[-1][1] - p[1]) > 1e-7:
                out.append(p)
    total = sum(math.hypot(q[0] - p[0], q[1] - p[1]) for p, q in zip(out, out[1:]))
    r1 = r0 if r1 is None else r1
    res, s = [], 0.0
    for i, p in enumerate(out):
        if i:
            s += math.hypot(p[0] - out[i - 1][0], p[1] - out[i - 1][1])
        res.append((p[0], -p[1], r0 + (r1 - r0) * s / total))
    return res


def rel(path, a0, b0):
    """↔️ A horn-frame path relative to a bone whose origin lies at the coil-plane point (a0, b0)."""
    return [(u - a0, w + b0, r) for u, w, r in path]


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

    Kinds (bone-local metres): `box` lo/hi (u, v, w); `pv` an extrusion of a (u, w) profile along v from v0 to v1 (optional `holes`); `ru` a revolve about the bone axis u of an open (closed through the axis) or closed-loop profile (axial, radial), drawn with `outline` (default the profile closed to the axis); `tube` a loft of round sections along a path of (u, w, r) in the plane v = `v`, drawn as its band swept across v; `cap_v` a capsule along v at (u, w) from v0 to v1; `cap_u` a capsule along u at (v, w) from u0 to u1.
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


RHO_BRASS, RHO_NS, RHO_PAD, RHO_WEB = 8530.0, 8700.0, 75.0, 900.0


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


FIXED = {"type": "fixed"}


def frames(pose):
    """🧱️ World frames (origin, rotation columns u, v, w) of every bone for a pose given as {bone: offset}, for bounds, anchors and the playing position."""
    out = {}
    root = pose.get("__root", {})
    for b in RIG_BONES:
        off = pose.get(b["id"], {})
        if b["parent"] is None:
            out[b["id"]] = ([0.0, root.get("y", 0.0), 0.0], rot(0, 0, 0))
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
    """🔬️ Sample points of a part in its bone frame (corners, profile rings, path rings) for bounds and paint order."""
    g = p.geo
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
    """🧲️ Mass and centre (bone-local u, v, w) per bone from the parts' section-times-density masses."""
    acc = {}
    for p in plist:
        if p.mass <= 0:
            continue
        m, s = acc.get(p.bone, (0.0, (0.0, 0.0, 0.0)))
        acc[p.bone] = (m + p.mass, tuple(s[k] + p.mass * p.com[k] for k in range(3)))
    return {b: (m, tuple(c / m for c in s)) for b, (m, s) in acc.items()}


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


def mat(mid, en, de, eps, alpha, rho, k, cp, e=None, f=None, src="literature", ref="incropera-2018"):
    """🧪️ One material."""
    m = {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        m["elasticModulusPa"] = e
    if f:
        m["strengthPa"] = f
    m.update({"source": src, "reference": ref})
    return m


def tex_box(sid, bone_id, material, region, size, at):
    """🩹️ A thermal-only texture patch for a region a coarse scale cannot show as a body of its own."""
    return {"id": sid, "kind": "box", "bone": bone_id, "material": material, "role": "texture", "tone": 0.5, "size": [r6(c) for c in size], "transform": {"translation": [r6(c) for c in at]}, "texture": True, "region": region}


def marker(sid, bone_id, at, r, member, part, material="brass-lacquer"):
    """📌️ A joint or mass marker of the structure list."""
    return {"id": sid, "kind": "ellipsoid", "bone": bone_id, "material": material, "role": "detail", "tone": 0.25, "radii": [r6(r)] * 3, "transform": {"translation": [r6(c) for c in at]}, "member": member, "part": part}


_solid0, _shape0 = Part.solid, Part.shape
REST_Z = {}


def _solid(self):
    """🧊️ The 3D solid of a part, with the lateral extrusion `pw` (profile (u, v) pushed along w) and the tubes in the (u, v) plane (`tube_w`) and in the (v, w) plane (`tube_u`)."""
    g = self.geo
    if self.kind == "pw":
        s = {"kind": "extrude", "profile": pts(ccw(g["profile"])), "plane": "xy", "from": r6(g["w0"]), "to": r6(g["w1"])}
        if g.get("holes"):
            s["holes"] = [pts(ccw(h)[::-1]) for h in g["holes"]]
    elif self.kind == "tube_w":
        s = {"kind": "loft", "sections": [{"at": [r6(a), r6(b), r6(g["w"])], "rx": r6(r), "ry": r6(r)} for a, b, r in g["path"]], "capStart": True, "capEnd": True}
    elif self.kind == "tube_u":
        s = {"kind": "loft", "sections": [{"at": [r6(g["u"]), r6(a), r6(b)], "rx": r6(r), "ry": r6(r)} for a, b, r in g["path"]], "capStart": True, "capEnd": True}
    else:
        return _solid0(self)
    out = {"id": self.id, **s, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
    for key in ("slender", "sheet", "texture", "envelope"):
        if self.flags.get(key):
            out[key] = True
    out.update(self.extra)
    return out


def _shape(self, z):
    """✏️ The 2D shape of a part with its `solid` placement, with the three added kinds."""
    g = self.geo
    if self.kind in ("tube", "tube_w", "tube_u"):
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": True, "tone": self.tone}
        if len(self.regions) == 1:
            shape["region"] = self.region
        elif self.regions:
            shape["regions"] = self.regions
        shape["material"] = self.material
        if self.pen is not None:
            shape["penMm"] = self.pen
        shape.update({"kind": "loft", "sections": self.solid()["sections"]})
        return shape
    if self.kind != "pw":
        return _shape0(self, z)
    zr = REST_Z[self.bone]
    if self.kind == "pw":
        points, solid = g["profile"], {"kind": "extruded", "sweep": "w", "z0": r6(zr + g["w0"]), "z1": r6(zr + g["w1"])}
    elif self.kind == "tube_w":
        rmax = max(r for _, _, r in g["path"])
        points, solid = band(g["path"]), {"kind": "extruded", "sweep": "w", "z0": r6(zr + g["w"] - rmax), "z1": r6(zr + g["w"] + rmax)}
    else:
        rmax = max(r for _, _, r in g["path"])
        points, solid = band(g["path"]), {"kind": "extruded", "sweep": "u", "z0": r6(g["u"] - rmax), "z1": r6(g["u"] + rmax)}
    shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": True, "tone": self.tone}
    if len(self.regions) == 1:
        shape["region"] = self.region
    elif self.regions:
        shape["regions"] = self.regions
    shape["material"] = self.material
    if self.pen is not None:
        shape["penMm"] = self.pen
    ring = pts(ccw(points))
    if self.kind == "pw" and g.get("holes"):
        d = "M " + " L ".join(f"{a} {b}" for a, b in ring) + " Z " + " ".join("M " + " L ".join(f"{a} {b}" for a, b in pts(ccw(h)[::-1])) + " Z" for h in g["holes"])
        shape.update({"kind": "path", "d": d, "solid": solid})
    else:
        shape.update({"kind": "poly", "points": ring, "closed": True, "solid": solid})
    return shape


Part.solid, Part.shape = _solid, _shape
_points0 = part_points


def part_points(p):
    """🔬️ Sample points of a part in its bone frame, with the three added kinds."""
    g = p.geo
    if p.kind == "pw":
        return [(a, b, w) for a, b in g["profile"] for w in (g["w0"], g["w1"])]
    if p.kind == "tube_w":
        return [(a, b + r * math.cos(t), g["w"] + r * math.sin(t)) for a, b, r in g["path"] for t in [TAU * k / 8 for k in range(8)]]
    if p.kind == "tube_u":
        return [(g["u"] + r * math.cos(t), a, b + r * math.sin(t)) for a, b, r in g["path"] for t in [TAU * k / 8 for k in range(8)]]
    return _points0(p)


def trace(segments, r0, r1=None):
    """🧵️ A tube centre line of `("line", (a, b))` points and `("arc", (ca, cb), R, a0, a1, n)` arcs in the plane it is written in, tapering linearly from radius r0 to r1, as (a, b, r)."""
    return [(a, -w, r) for a, w, r in run(segments, r0, r1)]


# ---------------------------------------------------------------- reference numbers (report table)
WALL, WALL_BELL, WALL_SLIM = 0.0007, 0.0006, 0.0006
H_TUBA = 0.95
Q_BELL, Q_OUT, Q_IN, Q_VALVE, Q_RETURN, Q_GAP = 0.100, -0.110, -0.015, 0.055, -0.085, -0.0625
VF = 0.095
BOW_C, BOW_R = (0.1565, -0.005), 0.105
R_BOW_BELL, R_BOW_OUT, R_TOP, R_IN_TOP, R_IN_LOW, R_FRONT, R_SLIDE, R_BORE = 0.056, 0.047, 0.037, 0.033, 0.028, 0.024, 0.0125, 0.0105
DENT_A, DENT_HALF, DENT_DEPTH = 228.0, 22.0, 0.011
U_TOP, TOP_C, TOP_R = 0.69, (0.69, -0.0625), 0.0475
U_CROSS = 0.38
U_SLIDE, SLIDE_C, SLIDE_R = 0.52, (0.52, -0.05), 0.035
SMALL_C, SMALL_R = (0.275, -0.015), 0.07
U_LEAD = 0.60
V_RECEIVER, V_SHANK = -0.125, -0.105
BELL = [(0.36, 0.0560), (0.48, 0.0605), (0.60, 0.0660), (0.70, 0.0750), (0.78, 0.0900), (0.84, 0.1100), (0.885, 0.1370), (0.92, 0.1700), (0.94, 0.1970), (0.947, 0.2100)]
BEAD = (0.947, 0.2100, 0.0030)
U_VALVE = (0.470, 0.415, 0.360, 0.305)
CASING_R, CASING_H = 0.024, 0.030
SLIDE_L = (0.060, 0.035, 0.070, 0.070)
SLIDE_HALF = 0.014
W_ROD, PIVOT_V = 0.015, VF + CASING_H + 0.012
PAD_U = (0.440, 0.414, 0.388, 0.362)
LEVER_DEG = 12.0
VALVE_NAMES = ("1", "2", "3", "4")
MOUTHPIECE = [(0.0, 0.0062), (0.030, 0.0068), (0.050, 0.0100), (0.066, 0.0190), (0.078, 0.0235), (0.085, 0.0225)]
MP_LEN, MP_KG = 0.085, 0.150
ROTOR_KG, CAP_KG, LEVER_KG, FITTINGS_KG = 0.160, 0.020, 0.024, 1.60
LIP_N, LEVER_N = 25.0, 4.0

ZH, PAD = 0.235, 0.020
OUTLINE = [(0.285, 0.0), (-0.240, 0.0), (-0.240, 0.220), (-0.105, 0.500), (-0.105, 0.900), (-0.040, 0.995), (0.220, 0.995), (0.285, 0.930)]
INLINE = [(0.265, 0.020), (-0.220, 0.020), (-0.220, 0.214), (-0.085, 0.494), (-0.085, 0.906), (-0.032, 0.975), (0.212, 0.975), (0.265, 0.922)]
GRIP = (0.3125, 0.500, 0.0)
FLAP_AT = (0.0, PAD, -ZH + PAD)
TUBA_AT = (0.100, 0.969, 0.0)
POCKET = (-0.185, -0.105, 0.560, 0.650, -0.070, 0.070)
MP_STORE = (-0.145, 0.5870, -0.045)
CARRY_GRIP_Y = 0.76
LIPS = (-0.85, 1.15)
LEAN_DEG = 12.0
STAND_AT = (-0.660, 0.077)
SEAT = 0.588
RHO_STEEL = 7850.0


def bframe(x, y, z):
    """🎒️ World point of the rest pose to the frame of the bag bone (origin in the grip of the side handle)."""
    return (x - GRIP[0], y - GRIP[1], z - GRIP[2])


def bpoly(points):
    """🗺️ An elevation polygon of world (x, y) points in the (u, v) plane of the bag bone."""
    return [(x - GRIP[0], y - GRIP[1]) for x, y in points]


def fpoly(points):
    """🧭️ An elevation polygon of world (x, y) points of the closed flap in the (u, w) plane of the flap bone."""
    return [(x - FLAP_AT[0], y - FLAP_AT[1]) for x, y in points]


def bbox(pid, lo, hi, **kw):
    """🧳️ A box part of the bag bone from world corners of the rest pose."""
    return Part(pid, "bag", kw.pop("material", "nylon-padded"), "box", {"lo": bframe(*lo), "hi": bframe(*hi)}, **kw)


def tb(pid, bone, path, at=0.0, kind="tube", material="brass-lacquer", region="tuba-brass", tone=0.72, wall=WALL, rho=RHO_BRASS, extra_kg=0.0, **kw):
    """🎺️ A tube part with its thin-wall mass: `tube` in the (u, w) plane at the level v = `at`, `tube_w` in the (u, v) plane at w = `at`, `tube_u` in the (v, w) plane at u = `at`."""
    m, c = tube_mass(path, wall, rho, at)
    com = {"tube": c, "tube_w": (c[0], c[2], at), "tube_u": (at, c[0], c[2])}[kind]
    geo = {"path": path, {"tube": "v", "tube_w": "w", "tube_u": "u"}[kind]: at}
    return Part(pid, bone, material, kind, geo, region=region, tone=tone, mass=m + extra_kg, com=com, **kw)


NS = {"material": "nickel-silver", "region": "valve-nickel", "tone": 0.84, "rho": RHO_NS}
WORN = {"region": "worn-brass", "role": "texture", "tone": 0.5, "flags": {"texture": True}}


def bow(a0, a1, n, grow=0.0, dent=DENT_DEPTH):
    """🌙️ The bottom bow between two angles of its arc (90 the bell side, 180 the bottom, 270 the outer branch) as (u, w, r): the tube narrows from the bell to the branch, and the dent flattens its outer side by pulling the centre line in and the radius down by half its depth each."""
    out = []
    for k in range(n + 1):
        a = a0 + (a1 - a0) * k / n
        r = R_BOW_BELL + (R_BOW_OUT - R_BOW_BELL) * (a - 90.0) / 180.0
        d = dent * math.cos(math.pi / 2 * (a - DENT_A) / DENT_HALF) ** 2 if abs(a - DENT_A) < DENT_HALF else 0.0
        rr = BOW_R - d / 2
        out.append((BOW_C[0] + rr * math.cos(math.radians(a)), -(BOW_C[1] + rr * math.sin(math.radians(a))), r - d / 2 + grow))
    return out


def lever_outline(i, pad=0.010, tip_half=0.0035):
    """🎹️ Plan outline of lever i in its bone frame (u towards the valves, w up the tuba): the finger paddle, the neck over the rod and the arm skewed to the stop arm of its rotor."""
    wt = U_VALVE[i] - PAD_U[i]
    return [(-0.075, -pad), (-0.028, -pad), (-0.010, -0.004), (0.046, wt - tip_half), (0.046, wt + tip_half), (-0.010, 0.004), (-0.028, pad), (-0.075, pad)]


def slide_crook(length, r):
    """➰️ A valve slide crook in the frame of its slide bone (u away from the valves, w up the tuba): two legs and the bow at the far end."""
    return [(a, b, r) for a, b in [(-0.75 * length, SLIDE_HALF), (0.0, SLIDE_HALF)] + arc(0.0, 0.0, SLIDE_HALF, 90, -90, 6)[1:] + [(-0.75 * length, -SLIDE_HALF)]]


def bell_r(u):
    """🔔️ Radius of the bell at the height u."""
    for (a0, r0), (a1, r1) in zip(BELL, BELL[1:]):
        if a0 <= u <= a1:
            return r0 + (r1 - r0) * (u - a0) / (a1 - a0)
    return BELL[0][1]


# ---------------------------------------------------------------- the tuba, one hand-drawn list per scale
def tuba_50():
    """🎺️ The tuba at 1:50 (smallest feature 7.5 mm): every branch, bow, slide, rotor, lever, brace and ferrule and the spun bell as its own part."""
    P = []
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(BELL, WALL_BELL), "outline": [(BELL[0][0], 0.0)] + BELL + [(BELL[-1][0], 0.0)]}, region="tuba-brass", tone=0.78, mass=revolve_area(BELL) * WALL_BELL * RHO_BRASS, com=(0.74, 0, 0)))
    P.append(Part("bell-bead", "bell", "brass-lacquer", "ru", {"profile": torus(*BEAD, 10)}, region="tuba-brass", role="detail", tone=0.8, flags={"slender": True}, mass=TAU * BEAD[1] * math.pi * BEAD[2] ** 2 * RHO_BRASS, com=(BEAD[0], 0, 0)))
    rim = [(0.920, 0.1700), (0.940, 0.1970), (0.946, 0.2085)]
    loop = [(a - 0.0006, r + 0.0010) for a, r in rim] + [(a - 0.0003, r + 0.0005) for a, r in reversed(rim)]
    P.append(Part("bell-rim-wear", "bell", "brass-worn", "ru", {"profile": loop + [loop[0]], "outline": [(0.920, 0.0)] + [(a, r + 0.0010) for a, r in rim] + [(0.946, 0.0)]}, region="worn-brass", role="texture", tone=0.5, flags={"texture": True}))
    P.append(tb("bell-stack", "tuba", run([("line", (BOW_C[0], Q_BELL)), ("line", (0.362, Q_BELL))], R_BOW_BELL), tone=0.76))
    P.append(tb("bottom-bow", "tuba", bow(90, 270, 30), tone=0.74))
    P.append(tb("bow-guard", "tuba", bow(140, 262, 20, grow=0.0012), wall=0.0008, **dict(NS, tone=0.8), role="detail"))
    P.append(Part("bow-dent-crease", "tuba", "brass-worn", "tube", {"path": bow(DENT_A - 12, DENT_A + 12, 6, grow=0.0018), "v": 0.0}, **WORN))
    P.append(tb("outer-branch", "tuba", run([("line", (BOW_C[0], Q_OUT)), ("line", (U_TOP, Q_OUT))], R_BOW_OUT, R_TOP)))
    P.append(Part("outer-branch-wear", "tuba", "brass-worn", "tube", {"path": run([("line", (0.44, Q_OUT)), ("line", (0.60, Q_OUT))], 0.0425, 0.0395), "v": 0.0}, **WORN))
    P.append(tb("top-bow", "tuba", run([("arc", TOP_C, TOP_R, 270, 450, 16)], R_TOP, R_IN_TOP)))
    P.append(tb("inner-branch", "tuba", run([("line", (U_TOP, Q_IN)), ("line", (U_CROSS, Q_IN))], R_IN_TOP, R_IN_LOW)))
    P.append(tb("cross-bow", "tuba", trace([("arc", (U_CROSS, VF / 2), VF / 2, 270, 90, 14)], R_IN_LOW, R_FRONT), at=-Q_IN, kind="tube_w"))
    P.append(tb("front-branch", "tuba", run([("line", (U_CROSS, Q_IN)), ("line", (U_SLIDE - 0.05, Q_IN)), ("line", (U_SLIDE, Q_IN))], R_FRONT, 0.0135), at=VF))
    crook = run([("line", (U_SLIDE - 0.05, Q_IN)), ("line", (U_SLIDE, Q_IN)), ("arc", SLIDE_C, SLIDE_R, 90, -90, 10), ("line", (U_SLIDE - 0.05, Q_RETURN))], R_SLIDE + 0.0012)
    P.append(tb("main-crook", "main-slide", [(u - SLIDE_C[0], w + SLIDE_C[1], r) for u, w, r in crook], at=0.0, wall=WALL_SLIM * 2))
    P.append(tb("return-tube", "tuba", run([("line", (SMALL_C[0], Q_RETURN)), ("line", (U_SLIDE, Q_RETURN))], 0.0115, R_SLIDE), at=VF, wall=WALL_SLIM))
    P.append(tb("small-bow", "tuba", run([("arc", SMALL_C, SMALL_R, 90, 270, 16)], R_BORE, 0.0115), at=VF, wall=WALL_SLIM))
    P.append(tb("valve-line", "tuba", run([("line", (0.530, Q_VALVE)), ("line", (SMALL_C[0], Q_VALVE))], R_BORE), at=VF, wall=WALL_SLIM, **NS))
    lead_a = [("line", (V_RECEIVER, -Q_GAP)), ("line", (0.060, -Q_GAP)), ("arc", (0.060, -Q_GAP - 0.035), 0.035, 90, 0, 6), ("line", (VF, -0.020))]
    P.append(tb("leadpipe", "tuba", trace(lead_a, 0.0068, 0.0092), at=U_LEAD, kind="tube_u", wall=WALL_SLIM))
    P.append(tb("leadpipe-front", "tuba", run([("line", (U_LEAD, 0.020)), ("arc", (U_LEAD - 0.035, 0.020), 0.035, 0, 90, 6), ("line", (0.530, Q_VALVE))], 0.0092, R_BORE), at=VF, wall=WALL_SLIM))
    P.append(tb("receiver", "tuba", trace([("line", (V_RECEIVER - 0.002, -Q_GAP)), ("line", (V_RECEIVER + 0.034, -Q_GAP))], 0.0088), at=U_LEAD, kind="tube_u", wall=0.001, **NS))
    P.append(Part("leadpipe-wear", "tuba", "brass-worn", "tube_u", {"path": trace([("line", (-0.085, -Q_GAP)), ("line", (-0.045, -Q_GAP))], 0.0078, 0.0080), "u": U_LEAD}, **WORN))
    P.append(tb("leadpipe-brace", "tuba", trace([("line", (0.0, -Q_GAP - 0.0070)), ("line", (0.0, -Q_IN + 0.0320))], 0.0035), at=U_LEAD, kind="tube_u", wall=0.0015, **dict(NS, tone=0.86), role="detail"))
    for j, u in enumerate((0.42, 0.56)):
        P.append(tb(f"bell-brace-{j + 1}", "tuba", run([("line", (u, Q_IN + 0.028)), ("line", (u, Q_BELL - bell_r(u) + 0.002))], 0.0040), wall=0.0015, **dict(NS, tone=0.86), role="detail"))
    for pid, u, q, r in (("ferrule-bell", 0.356, Q_BELL, R_BOW_BELL), ("ferrule-bow-bell", BOW_C[0], Q_BELL, R_BOW_BELL), ("ferrule-bow-outer", BOW_C[0], Q_OUT, R_BOW_OUT), ("ferrule-top-outer", U_TOP, Q_OUT, R_TOP), ("ferrule-top-inner", U_TOP, Q_IN, R_IN_TOP)):
        P.append(tb(pid, "tuba", run([("line", (u - 0.007, q)), ("line", (u + 0.007, q))], r + 0.0014), wall=0.0010, **dict(NS, tone=0.86)))
    for i, name in enumerate(VALVE_NAMES):
        vb, rb = f"valve-{name}", f"rotor-{name}"
        shell_kg = TAU * CASING_R * 2 * CASING_H * 0.0014 * RHO_NS
        P.append(Part(f"casing-{name}", vb, "nickel-silver", "ru", {"profile": [(-CASING_H, CASING_R), (CASING_H, CASING_R)]}, region="valve-nickel", tone=0.8, mass=shell_kg + ROTOR_KG, com=(0, 0, 0)))
        P.append(Part(f"bearing-{name}", vb, "nickel-silver", "ru", {"profile": [(CASING_H, 0.016), (CASING_H + 0.002, 0.016)]}, region="valve-nickel", role="detail", tone=0.86, mass=0.010, com=(CASING_H, 0, 0)))
        P.append(Part(f"cap-{name}", vb, "nickel-silver", "ru", {"profile": [(-CASING_H - 0.0080, 0.0075), (-CASING_H - 0.0055, 0.0205), (-CASING_H, 0.0205)]}, region="valve-nickel", role="detail", tone=0.88, mass=CAP_KG, com=(-CASING_H - 0.004, 0, 0)))
        P.append(Part(f"hub-{name}", rb, "nickel-silver", "ru", {"profile": [(0.0, 0.0075), (0.0060, 0.0075)]}, region="valve-nickel", role="detail", tone=0.9, mass=0.005, com=(0.003, 0, 0)))
        P.append(Part(f"stop-arm-{name}", rb, "nickel-silver", "box", {"lo": (0.0005, -0.0040, 0.0), "hi": (0.0055, 0.0040, 0.0220)}, region="valve-nickel", role="detail", tone=0.9, mass=0.005, com=(0.003, 0, 0.011)))
        P.append(Part(f"lever-{name}", f"lever-{name}", "nickel-silver", "pv", {"profile": lever_outline(i), "v0": -0.002, "v1": 0.002}, region="valve-nickel", role="detail", tone=0.9, mass=LEVER_KG, com=(-0.02, 0, 0)))
        ln = SLIDE_L[i]
        q0 = Q_VALVE + CASING_R - 0.004
        for j, du in enumerate((SLIDE_HALF, -SLIDE_HALF)):
            P.append(tb(f"stub-{name}-{'ab'[j]}", "tuba", run([("line", (U_VALVE[i] + du, q0)), ("line", (U_VALVE[i] + du, q0 + 0.004 + 0.55 * ln))], 0.0118), at=VF, wall=WALL_SLIM, **NS))
        P.append(tb(f"crook-{name}", f"slide-{name}", slide_crook(ln, 0.0108), at=0.0, wall=WALL_SLIM * 1.6))
    P.append(Part("lever-rod", "tuba", "nickel-silver", "tube", {"path": [(PAD_U[3] - 0.022, W_ROD, 0.0030), (PAD_U[0] + 0.022, W_ROD, 0.0030)], "v": PIVOT_V - 0.0045}, region="valve-nickel", role="detail", tone=0.88, flags={"slender": True}, mass=0.045, com=(0.40, PIVOT_V - 0.0045, W_ROD)))
    for j, u in enumerate((0.384, 0.456)):
        r_branch = R_FRONT + (0.0135 - R_FRONT) * (u - U_CROSS) / (U_SLIDE - U_CROSS)
        P.append(Part(f"rod-post-{j + 1}", "tuba", "nickel-silver", "cap_v", {"u": u, "w": W_ROD, "v0": VF + r_branch - 0.002, "v1": PIVOT_V - 0.0045, "r": 0.0030}, region="valve-nickel", role="detail", tone=0.86, mass=0.006, com=(u, 0.125, W_ROD)))
    P.append(Part("mouthpiece", "mouthpiece", "silver-plate", "ru", {"profile": MOUTHPIECE}, region="mouthpiece", tone=0.92, mass=MP_KG, com=(0.055, 0, 0)))
    return P


def casing_merged(name, i, grow):
    """🥁️ A rotor casing with bearing and cap in one stepped profile."""
    prof = [(-CASING_H - 0.008, 0.0200), (-CASING_H, 0.0200), (-CASING_H, CASING_R + grow), (CASING_H, CASING_R + grow), (CASING_H, 0.0180), (CASING_H + 0.008, 0.0180)]
    return Part(f"casing-{name}", f"valve-{name}", "nickel-silver", "ru", {"profile": prof}, region="valve-nickel", tone=0.8, mass=TAU * CASING_R * 2 * CASING_H * 0.0014 * RHO_NS + ROTOR_KG + CAP_KG + 0.020, com=(0, 0, 0))


def tuba_100():
    """🎷️ The tuba at 1:100 (15 mm): stack and bottom bow one tube, outer branch, top bow and inner branch one tube, return tube and small bow one tube, caps in the casings, each slide one crook from the casing."""
    P = []
    flare = [(0.36, 0.0560), (0.60, 0.0660), (0.70, 0.0750), (0.78, 0.0900), (0.84, 0.1100), (0.885, 0.1370), (0.92, 0.1700), (0.95, 0.2130)]
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(flare, 0.0010), "outline": [(0.36, 0.0)] + flare + [(0.95, 0.0)]}, region=["tuba-brass", "worn-brass"], tone=0.78, mass=revolve_area(BELL) * WALL_BELL * RHO_BRASS + 0.23, com=(0.74, 0, 0)))
    P.append(tb("bottom-bow", "tuba", [(0.362, -Q_BELL, R_BOW_BELL)] + bow(90, 270, 16, dent=0.0), tone=0.74, extra_kg=0.30))
    P.append(tb("bow-guard", "tuba", bow(140, 262, 10, grow=0.0015, dent=0.0), wall=0.0008, **dict(NS, tone=0.8)))
    body = run([("line", (BOW_C[0], Q_OUT)), ("line", (U_TOP, Q_OUT)), ("arc", TOP_C, TOP_R, 270, 450, 10), ("line", (U_CROSS, Q_IN))], R_BOW_OUT, R_IN_LOW)
    P.append(tb("body-branch", "tuba", body, extra_kg=FITTINGS_KG))
    P.append(tb("cross-bow", "tuba", trace([("arc", (U_CROSS, VF / 2), VF / 2, 270, 90, 8)], R_IN_LOW, R_FRONT), at=-Q_IN, kind="tube_w"))
    P.append(tb("front-branch", "tuba", run([("line", (U_CROSS, Q_IN)), ("line", (U_SLIDE, Q_IN))], R_FRONT, 0.0140), at=VF))
    crook = run([("line", (U_SLIDE - 0.05, Q_IN)), ("line", (U_SLIDE, Q_IN)), ("arc", SLIDE_C, SLIDE_R, 90, -90, 6), ("line", (U_SLIDE - 0.05, Q_RETURN))], 0.0140)
    P.append(tb("main-crook", "main-slide", [(u - SLIDE_C[0], w + SLIDE_C[1], r) for u, w, r in crook], at=0.0, wall=WALL_SLIM * 2))
    P.append(tb("return-tube", "tuba", run([("line", (U_SLIDE, Q_RETURN)), ("line", (SMALL_C[0], Q_RETURN)), ("arc", SMALL_C, SMALL_R, 270, 90, 8), ("line", (0.530, Q_VALVE))], 0.0120), at=VF, wall=WALL_SLIM * 1.5))
    lead_a = [("line", (V_RECEIVER, -Q_GAP)), ("line", (0.060, -Q_GAP)), ("arc", (0.060, -Q_GAP - 0.035), 0.035, 90, 0, 3), ("line", (VF, -0.020))]
    P.append(tb("leadpipe", "tuba", trace(lead_a, 0.0080, 0.0095), at=U_LEAD, kind="tube_u", wall=WALL_SLIM, region=["tuba-brass", "worn-brass"]))
    P.append(tb("leadpipe-front", "tuba", run([("line", (U_LEAD, 0.020)), ("arc", (U_LEAD - 0.035, 0.020), 0.035, 0, 90, 3), ("line", (0.530, Q_VALVE))], 0.0095, 0.0120), at=VF, wall=WALL_SLIM))
    for i, name in enumerate(VALVE_NAMES):
        P.append(casing_merged(name, i, 0.0015))
        wt = U_VALVE[i] - PAD_U[i]
        P.append(Part(f"lever-{name}", f"lever-{name}", "nickel-silver", "pv", {"profile": [(-0.075, -0.0100), (-0.012, -0.0100), (0.070, wt - 0.006), (0.070, wt + 0.006), (-0.012, 0.0100), (-0.075, 0.0100)], "v0": -0.0125, "v1": -0.0045}, region="valve-nickel", role="detail", tone=0.9, mass=LEVER_KG + 0.015, com=(-0.02, -0.008, 0)))
        ln = SLIDE_L[i]
        path = [(a, b, 0.0120) for a, b in [(-ln - 0.004, SLIDE_HALF), (0.0, SLIDE_HALF)] + arc(0.0, 0.0, SLIDE_HALF, 90, -90, 4)[1:] + [(-ln - 0.004, -SLIDE_HALF)]]
        P.append(tb(f"crook-{name}", f"slide-{name}", path, at=0.0, wall=WALL_SLIM * 2.2, **NS))
    P.append(Part("mouthpiece", "mouthpiece", "silver-plate", "ru", {"profile": [(0.0, 0.0075), (0.045, 0.0085), (0.070, 0.0235), (0.085, 0.0235)]}, region="mouthpiece", tone=0.92, mass=MP_KG, com=(0.055, 0, 0)))
    return P


def tuba_200():
    """🎶️ The tuba at 1:200 (30 mm): the bell, one tube from the stack round the bottom bow, one body branch over the top bow, the front tubing one loop, one valve block under one lever plate, one slide deck."""
    P = []
    flare = [(0.36, 0.0560), (0.70, 0.0750), (0.84, 0.1100), (0.92, 0.1700), (0.95, 0.2130)]
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(flare, 0.0020), "outline": [(0.36, 0.0)] + flare + [(0.95, 0.0)]}, region=["tuba-brass", "worn-brass"], tone=0.78, mass=revolve_area(BELL) * WALL_BELL * RHO_BRASS + 0.23, com=(0.74, 0, 0)))
    P.append(tb("bottom-bow", "tuba", [(0.362, -Q_BELL, R_BOW_BELL)] + bow(90, 270, 10, dent=0.0), tone=0.74, extra_kg=0.30))
    body = run([("line", (BOW_C[0], Q_OUT)), ("line", (U_TOP, Q_OUT)), ("arc", TOP_C, TOP_R, 270, 450, 6), ("line", (U_CROSS - 0.03, Q_IN))], R_BOW_OUT, 0.0300)
    P.append(tb("body-branch", "tuba", body, extra_kg=FITTINGS_KG))
    P.append(Part("cross-knuckle", "tuba", "brass-lacquer", "cap_v", {"u": U_CROSS - 0.03, "w": -Q_IN, "v0": 0.0, "v1": VF, "r": 0.0260}, region="tuba-brass", tone=0.72, mass=0.20, com=(U_CROSS - 0.03, VF / 2, -Q_IN)))
    loop = run([("line", (U_CROSS - 0.03, Q_IN)), ("line", (U_SLIDE, Q_IN)), ("arc", SLIDE_C, SLIDE_R, 90, -90, 4), ("line", (SMALL_C[0], Q_RETURN)), ("arc", SMALL_C, SMALL_R, 270, 90, 5)], 0.0200, 0.0150)
    P.append(tb("front-loop", "tuba", loop, at=VF, wall=WALL_SLIM * 1.5, extra_kg=0.25))
    P.append(Part("valve-block", "tuba", "nickel-silver", "box", {"lo": (0.275, VF - CASING_H, -Q_VALVE - 0.030), "hi": (0.500, VF + CASING_H, -Q_VALVE + 0.030)}, region="valve-nickel", tone=0.8, mass=4 * 0.30 + 0.1, com=(0.39, VF, -Q_VALVE)))
    P.append(Part("lever-plate", "tuba", "nickel-silver", "pv", {"profile": rect(0.345, 0.460, -Q_VALVE - 0.010, W_ROD + 0.075), "v0": VF + CASING_H, "v1": VF + CASING_H + 0.012}, region="valve-nickel", tone=0.9, mass=4 * LEVER_KG + 0.08, com=(0.40, VF + CASING_H + 0.006, 0.01)))
    P.append(Part("slide-deck", "tuba", "nickel-silver", "pv", {"profile": [(0.275, -0.085), (0.390, -0.085), (0.390, -0.168), (0.275, -0.168)] + [(0.275 + 0.0, -0.168)][:0] + [], "v0": VF - 0.015, "v1": VF + 0.015}, region="valve-nickel", tone=0.84, mass=0.50, com=(0.33, VF, -0.125)))
    P.append(Part("slide-deck-short", "tuba", "nickel-silver", "pv", {"profile": [(0.390, -0.085), (0.500, -0.085), (0.500, -0.150), (0.390, -0.150)], "v0": VF - 0.015, "v1": VF + 0.015}, region="valve-nickel", tone=0.84, mass=0.30, com=(0.445, VF, -0.118)))
    lead_a = [("line", (V_RECEIVER, -Q_GAP)), ("line", (0.060, -Q_GAP)), ("arc", (0.060, -Q_GAP - 0.035), 0.035, 90, 0, 2), ("line", (VF, -0.020))]
    P.append(tb("leadpipe", "tuba", trace(lead_a, 0.0080, 0.0095), at=U_LEAD, kind="tube_u", wall=WALL_SLIM, region=["tuba-brass", "worn-brass"]))
    P.append(tb("leadpipe-front", "tuba", run([("line", (U_LEAD, 0.020)), ("arc", (U_LEAD - 0.035, 0.020), 0.035, 0, 90, 2), ("line", (0.495, Q_VALVE))], 0.0095, 0.0120), at=VF, wall=WALL_SLIM))
    P.append(Part("mouthpiece", "mouthpiece", "silver-plate", "ru", {"profile": [(0.0, 0.0080), (0.050, 0.0100), (0.085, 0.0235)]}, region="mouthpiece", tone=0.92, mass=MP_KG, com=(0.055, 0, 0)))
    return P


def tuba_500():
    """🔔️ The tuba at 1:500 (75 mm): the filled flare of the bell, the body as one U of the big branches, the valves, slides and front tubing as one mass, the leadpipe."""
    P = []
    flare = [(0.34, 0.0560), (0.70, 0.0750), (0.84, 0.1100), (0.92, 0.1700), (0.95, 0.2130)]
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": flare}, region=["tuba-brass", "worn-brass"], tone=0.78, mass=revolve_area(BELL) * WALL_BELL * RHO_BRASS + 0.23, com=(0.74, 0, 0)))
    body = [(0.345, -Q_BELL, R_BOW_BELL)] + bow(90, 270, 8, dent=0.0) + run([("line", (BOW_C[0], Q_OUT)), ("line", (U_TOP, Q_OUT)), ("arc", TOP_C, TOP_R, 270, 450, 5), ("line", (0.36, Q_IN))], R_BOW_OUT, 0.0375)[1:]
    P.append(tb("body-loop", "tuba", body, extra_kg=FITTINGS_KG + 0.5, tone=0.74))
    P.append(Part("valve-mass", "tuba", "nickel-silver", "box", {"lo": (0.270, 0.030, -0.130), "hi": (0.500, 0.135, 0.090)}, region="valve-nickel", tone=0.82, mass=2.9, com=(0.39, 0.09, -0.03)))
    P.append(tb("leadpipe", "tuba", trace([("line", (V_RECEIVER, -Q_GAP)), ("line", (0.060, -Q_GAP))], 0.0080), at=U_LEAD, kind="tube_u", wall=WALL_SLIM, region=["tuba-brass", "worn-brass", "mouthpiece"], tone=0.74))
    P.append(tb("leadpipe-front", "tuba", trace([("line", (0.060, -Q_GAP)), ("line", (0.060, -Q_GAP + 0.001))], 0.0080)[:0] or run([("line", (U_LEAD + 0.008, -0.050)), ("line", (0.495, -0.050))], 0.0080), at=0.060, wall=WALL_SLIM, tone=0.74))
    return P


# ---------------------------------------------------------------- the gig bag, one hand-drawn list per scale
BAG_KW = {"material": "nylon-padded", "region": "bag-shell", "tone": 0.16}
WEB_KW = {"material": "webbing", "region": "bag-hardware", "tone": 0.3}
OUT_AREA, IN_AREA = abs(area2(OUTLINE)), abs(area2(INLINE))
FLAP_LINE = [(x, max(y, PAD)) for x, y in OUTLINE]
HANDLE = [(0.285, 0.420), (0.325, 0.445), (0.325, 0.555), (0.285, 0.580), (0.285, 0.560), (0.300, 0.545), (0.300, 0.455), (0.285, 0.440)]


def centroid(poly):
    """🎯️ Centroid of a polygon."""
    a = area2(poly)
    n = len(poly)
    cx = sum((poly[i][0] + poly[(i + 1) % n][0]) * (poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1]) for i in range(n)) / (6 * a)
    cy = sum((poly[i][1] + poly[(i + 1) % n][1]) * (poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1]) for i in range(n)) / (6 * a)
    return cx, cy


OUT_C = centroid(OUTLINE)


def shell_parts(sheet):
    """👜️ Back panel, gusset band and flap of the bag: 20 mm of foam between nylon and plush, at their true thickness at every scale."""
    flags = {"sheet": True} if sheet else {}
    P = []
    P.append(Part("back-panel", "bag", "nylon-padded", "pw", {"profile": bpoly(OUTLINE), "w0": ZH - PAD, "w1": ZH}, region="bag-shell", tone=0.14, flags=dict(flags), mass=OUT_AREA * PAD * RHO_PAD, com=bframe(OUT_C[0], OUT_C[1], ZH - PAD / 2)))
    P.append(Part("gusset", "bag", "nylon-padded", "pw", {"profile": bpoly(OUTLINE), "w0": -ZH + PAD, "w1": ZH - PAD}, region="bag-shell", tone=0.18, solid3d=False))
    P.append(Part("gusset-lining", "bag", "nylon-padded", "pw", {"profile": bpoly(INLINE), "w0": -ZH + PAD, "w1": ZH - PAD}, region="bag-shell", tone=0.1, solid3d=False))
    P.append(Part("gusset", "bag", "nylon-padded", "pw", {"profile": bpoly(OUTLINE), "holes": [bpoly(INLINE)], "w0": -ZH + PAD, "w1": ZH - PAD}, region="bag-shell", tone=0.18, draw=False, mass=(OUT_AREA - IN_AREA) * (2 * ZH - 2 * PAD) * RHO_PAD, com=bframe(OUT_C[0], OUT_C[1], 0.0)))
    fc = centroid(FLAP_LINE)
    P.append(Part("flap", "flap", "nylon-padded", "pv", {"profile": fpoly(FLAP_LINE), "v0": 0.0, "v1": PAD}, region="bag-shell", tone=0.2, flags=dict(flags), mass=abs(area2(FLAP_LINE)) * PAD * RHO_PAD, com=(fc[0] - FLAP_AT[0], PAD / 2, fc[1] - FLAP_AT[1])))
    return P


def pocket_parts(sheet):
    """👝️ The open accessory pocket on the narrow side of the bag: four fabric walls, each a closed sheet of its own, round a bottom; the wall towards the viewer of the side elevation hides the mouthpiece that lies in it."""
    x0, x1, y0, y1, z0, z1 = POCKET
    flags = {"sheet": True}
    t = 0.004
    walls = [("pocket-wall-near", (x0, y0 + t, z0), (x1, y1, z0 + t)), ("pocket-wall-far", (x0, y0 + t, z1 - t), (x1, y1, z1)), ("pocket-wall-end", (x0, y0 + t, z0 + t), (x0 + t, y1, z1 - t)), ("pocket-wall-back", (x1 - t, y0 + t, z0 + t), (x1, y1, z1 - t))]
    return [bbox(pid, lo, hi, region="bag-shell", tone=0.22, flags=dict(flags), mass=0.0075, com=bframe(*[(p + q) / 2 for p, q in zip(lo, hi)])) for pid, lo, hi in walls] + [
        bbox("pocket-bottom", (x0, y0, z0), (x1, y0 + 0.004, z1), region="bag-shell", tone=0.2, flags=dict(flags), mass=0.01, com=bframe((x0 + x1) / 2, y0, 0)),
    ]


def bag_50():
    """🎒️ The gig bag at 1:50: back panel, gusset band, flap, side handle, two shoulder straps with their buckles, the accessory pocket, a sewn repair patch, the scuffed base and the flattened plush of the flap."""
    P = shell_parts(False)
    P.append(Part("handle", "bag", "webbing", "pw", {"profile": bpoly(HANDLE), "w0": -0.0125, "w1": 0.0125}, mass=0.06, com=bframe(0.31, 0.5, 0), region="bag-hardware", role="detail", tone=0.3))
    for j, x in enumerate((-0.020, 0.120)):
        P.append(bbox(f"strap-{j + 1}", (x - 0.025, 0.200, ZH), (x + 0.025, 0.880, ZH + 0.008), mass=0.05 * 0.008 * 0.68 * RHO_WEB, com=bframe(x, 0.54, ZH + 0.004), **WEB_KW))
        P.append(bbox(f"buckle-{j + 1}", (x - 0.030, 0.300, ZH + 0.008), (x + 0.030, 0.340, ZH + 0.016), material="buckle-plastic", region="bag-hardware", role="detail", tone=0.1, mass=0.02, com=bframe(x, 0.32, ZH + 0.012)))
    P += pocket_parts(True)
    P.append(bbox("repair-patch", (0.285, 0.120, -0.110), (0.2854, 0.260, 0.030), material="nylon-worn", region="bag-shell", role="texture", tone=0.4, flags={"texture": True}))
    P.append(bbox("base-scuff", (-0.200, 0.000, ZH), (0.250, 0.060, ZH + 0.0004), material="nylon-worn", region="bag-shell", role="texture", tone=0.4, flags={"texture": True}))
    press = [(x - FLAP_AT[0], y - FLAP_AT[1]) for x, y in [(-0.010, 0.450), (0.130, 0.450), (0.130, 0.720), (-0.010, 0.720)]]
    P.append(Part("plush-pressed", "flap", "nylon-worn", "pv", {"profile": press, "v0": -0.0004, "v1": 0.0}, region="bag-shell", role="texture", tone=0.4, flags={"texture": True}))
    return P


def bag_100():
    """🧳️ The gig bag at 1:100: panels at their true 20 mm, the handle one loop of 15 mm webbing, the straps two bands of 15 mm, the pocket."""
    P = shell_parts(False)
    P.append(Part("handle", "bag", "webbing", "pw", {"profile": bpoly(HANDLE), "w0": -0.0125, "w1": 0.0125}, mass=0.06, com=bframe(0.31, 0.5, 0), region="bag-hardware", role="detail", tone=0.3))
    for j, x in enumerate((-0.020, 0.120)):
        P.append(bbox(f"strap-{j + 1}", (x - 0.025, 0.200, ZH), (x + 0.025, 0.880, ZH + 0.015), mass=0.05 * 0.008 * 0.68 * RHO_WEB + 0.02, com=bframe(x, 0.54, ZH + 0.004), **WEB_KW))
    P += pocket_parts(True)
    return P


def bag_200():
    """💼️ The gig bag at 1:200: the three panels as declared sheets, the handle one block of 30 mm, the pocket."""
    P = shell_parts(True)
    P.append(bbox("handle", (0.285, 0.425, -0.015), (0.320, 0.575, 0.015), mass=0.06, com=bframe(0.30, 0.5, 0), **dict(WEB_KW, role="body")))
    P += pocket_parts(True)
    return P


def bag_500():
    """🛍️ The gig bag at 1:500: the three panels as declared sheets and the handle as one block of 75 mm with its outer face in place."""
    P = shell_parts(True)
    P.append(bbox("handle", (0.250, 0.4625, -0.0375), (0.325, 0.5375, 0.0375), mass=0.06, com=bframe(0.30, 0.5, 0), **dict(WEB_KW, role="body")))
    return P


# ---------------------------------------------------------------- the playing stand, one hand-drawn list per scale
ST_KW = {"region": "stand-steel", "tone": 0.3}
BASE_KG = math.pi * 0.140 ** 2 * 0.010 * RHO_STEEL
COLUMN_KG = math.pi * (0.014 ** 2 - 0.0125 ** 2) * 0.328 * RHO_STEEL
ROD_KG = math.pi * (0.010 ** 2 - 0.0085 ** 2) * (SEAT - 0.250) * RHO_STEEL
CRADLE_KG = (0.136 + 2 * 0.060) * 0.080 * 0.003 * RHO_STEEL + 0.12


def cradle(wall, arm):
    """🪝️ The U of the cradle in the (u, v) plane of the stand: a seat at the height of the bottom bow between two prongs."""
    h, a, b = SEAT, 0.058, 0.058 + wall
    return [(h - wall, -b), (h - wall, b), (h + arm, b), (h + arm, a), (h, a), (h, -a), (h + arm, -a), (h + arm, -b)]


def stand_50():
    """🪑️ The playing stand at 1:50: a round base plate of 280 mm with its socket, the 28 mm column, the clamp collar with its wing screw, the 20 mm inner tube and the rubber-dipped cradle of 10 mm that takes the bottom bow."""
    P = []
    P.append(Part("stand-base", "stand", "steel-coated", "ru", {"profile": [(0.0, 0.140), (0.008, 0.140), (0.012, 0.134), (0.012, 0.026), (0.040, 0.022)]}, mass=BASE_KG, com=(0.006, 0, 0), **ST_KW))
    P.append(Part("stand-column", "stand", "steel-coated", "ru", {"profile": [(0.012, 0.014), (0.340, 0.014)]}, mass=COLUMN_KG, com=(0.176, 0, 0), **dict(ST_KW, tone=0.34)))
    P.append(Part("stand-rod", "stand", "steel-coated", "ru", {"profile": [(0.340, 0.010), (SEAT - 0.010, 0.010)]}, mass=ROD_KG, com=(0.42, 0, 0), **dict(ST_KW, tone=0.4)))
    P.append(Part("stand-clamp", "stand", "steel-coated", "ru", {"profile": [(0.322, 0.020), (0.352, 0.020)]}, role="detail", mass=0.06, com=(0.337, 0, 0), **dict(ST_KW, tone=0.26)))
    P.append(Part("stand-screw", "stand", "steel-coated", "cap_v", {"u": 0.337, "w": 0.0, "v0": 0.018, "v1": 0.046, "r": 0.006}, role="detail", mass=0.02, com=(0.337, 0.032, 0), **dict(ST_KW, tone=0.26)))
    P.append(Part("stand-cradle", "stand", "steel-coated", "pw", {"profile": cradle(0.010, 0.060), "w0": -0.040, "w1": 0.040}, mass=CRADLE_KG, com=(SEAT + 0.01, 0, 0), **dict(ST_KW, tone=0.22)))
    return P


def stand_100():
    """🪜️ The playing stand at 1:100: the base plate at 15 mm, one column of 28 mm up to the cradle, the cradle with walls of 15 mm."""
    P = []
    P.append(Part("stand-base", "stand", "steel-coated", "ru", {"profile": [(0.0, 0.140), (0.015, 0.140)]}, mass=BASE_KG, com=(0.006, 0, 0), **ST_KW))
    P.append(Part("stand-column", "stand", "steel-coated", "ru", {"profile": [(0.015, 0.014), (SEAT - 0.015, 0.014)]}, mass=COLUMN_KG + ROD_KG + 0.08, com=(0.26, 0, 0), **dict(ST_KW, tone=0.34)))
    P.append(Part("stand-cradle", "stand", "steel-coated", "pw", {"profile": cradle(0.015, 0.060), "w0": -0.040, "w1": 0.040}, mass=CRADLE_KG, com=(SEAT + 0.01, 0, 0), **dict(ST_KW, tone=0.22)))
    return P


def stand_200():
    """🗼️ The playing stand at 1:200: the base plate and the column at 30 mm, the cradle a saddle plate of 30 mm under the bottom bow."""
    P = []
    P.append(Part("stand-base", "stand", "steel-coated", "ru", {"profile": [(0.0, 0.140), (0.030, 0.140)]}, mass=BASE_KG, com=(0.006, 0, 0), **ST_KW))
    P.append(Part("stand-column", "stand", "steel-coated", "ru", {"profile": [(0.030, 0.015), (SEAT - 0.030, 0.015)]}, mass=COLUMN_KG + ROD_KG + 0.08, com=(0.26, 0, 0), **dict(ST_KW, tone=0.34)))
    P.append(Part("stand-cradle", "stand", "steel-coated", "pw", {"profile": rect(SEAT - 0.030, SEAT, -0.075, 0.075), "w0": -0.040, "w1": 0.040}, mass=CRADLE_KG, com=(SEAT - 0.015, 0, 0), **dict(ST_KW, tone=0.22)))
    return P


def stand_500():
    """📍️ The playing stand at 1:500: one turned body, the base plate and the column widened to 75 mm, a head of 150 mm under the bottom bow."""
    return [Part("stand", "stand", "steel-coated", "ru", {"profile": [(0.0, 0.140), (0.075, 0.140), (0.075, 0.0375), (SEAT - 0.075, 0.0375), (SEAT - 0.075, 0.075), (SEAT, 0.075)]}, mass=BASE_KG + COLUMN_KG + ROD_KG + 0.08 + CRADLE_KG, com=(0.12, 0, 0), **ST_KW)]


PARTS = {50: lambda: bag_50() + tuba_50() + stand_50(), 100: lambda: bag_100() + tuba_100() + stand_100(), 200: lambda: bag_200() + tuba_200() + stand_200(), 500: lambda: bag_500() + tuba_500() + stand_500()}


def parts(s):
    """🗂️ Every part of scale 1:s."""
    return PARTS[s]()


# ---------------------------------------------------------------- rig
R_TUBA = rot(-90, 0, 90)
assert [[round(c) for c in row] for row in R_TUBA] == [[0, 0, 1], [-1, 0, 0], [0, -1, 0]], R_TUBA
TC = bframe(*TUBA_AT)
RECEIVER_IN = (U_LEAD, V_SHANK, -Q_GAP)
_store = [MP_STORE[i] - TUBA_AT[i] for i in range(3)]
STORE_T = [sum(R_TUBA[k][i] * _store[k] for k in range(3)) for i in range(3)]
RAIL_D = [STORE_T[i] - RECEIVER_IN[i] for i in range(3)]
RAIL_LEN = math.sqrt(sum(c * c for c in RAIL_D))
RAIL_ANGLES = (math.degrees(math.atan2(RAIL_D[1], RAIL_D[0])), math.degrees(math.asin(RAIL_D[2] / RAIL_LEN)))
MP_ANGLES = angles(mul(transpose(rot(RAIL_ANGLES[0], RAIL_ANGLES[1], 0)), rot(-90, 0, 0)))
RIG_BONES = [
    bone("floor", None, "Floor of the dealer's shop under the bag", "Boden des Händlerladens unter der Tasche", 0, 0, 0, 0, 0, FIXED),
    bone("bag", "floor", "Gig bag from the grip of its side handle: back panel and gusset; turns under the hand when carried", "Gigbag ab dem Griff seines Seitengriffs: Rückwand und Steg; dreht beim Tragen unter der Hand", GRIP[0], GRIP[1], GRIP[2], 0, 0.55, {"type": "revolute", "minDeg": 0, "maxDeg": 120}),
    bone("flap", "bag", "Front flap on the fold along the bottom of the zip; lies open on the floor in front of the bag", "Frontklappe am Falz entlang dem unteren Ende des Reißverschlusses; liegt offen vor der Tasche auf dem Boden", *bframe(*FLAP_AT), 0, 0.525, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -90, "twistMaxDeg": 0}, twist=180),
    bone("tuba-shift", "bag", "Way of the tuba from the bag back to the seated player", "Weg der Tuba aus der Tasche zurück zum sitzenden Spieler", TC[0], TC[1], TC[2], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -1.5, "maxM": 0}),
    bone("tuba-lift", "tuba-shift", "Lift of the tuba out of the bag on to the playing stand", "Anheben der Tuba aus der Tasche auf den Spielständer", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": -1.0, "maxM": 1.0}),
    bone("tuba", "tuba-lift", "Tuba body from the bottom of the bottom bow along the bell axis to the bell rim, standing on its bell in the bag; turned upright into the cradle of the playing stand when played", "Tubakorpus von der Unterseite des Unterbogens entlang der Schallstückachse zum Schallstückrand, in der Tasche auf dem Schallstück stehend; beim Spielen aufrecht in die Gabel des Spielständers gedreht", 0, 0, 0, -90, H_TUBA, {"type": "revolute", "minDeg": -180, "maxDeg": 180, "twistMinDeg": -180, "twistMaxDeg": 180}, twist=90),
    bone("bell", "tuba", "Bell on its axis beside the body: stack ferrule to rim", "Schallstück auf seiner Achse neben dem Korpus: Zwinge bis Rand", 0, 0, -Q_BELL, 0, H_TUBA, FIXED),
    bone("mouthpiece-rail", "tuba", "Way of the mouthpiece from the receiver to the accessory pocket of the bag", "Weg des Mundstücks von der Mundrohrhülse in die Zubehörtasche des Gigbags", RECEIVER_IN[0], RECEIVER_IN[1], RECEIVER_IN[2], RAIL_ANGLES[0], 0, FIXED, abduction=RAIL_ANGLES[1]),
    bone("mouthpiece", "mouthpiece-rail", "Mouthpiece from the tip of its shank to the rim, lying in the pocket; pushed into the receiver to play", "Mundstück von der Schaftspitze zum Rand, in der Tasche liegend; zum Spielen in die Hülse gesteckt", RAIL_LEN, 0, 0, MP_ANGLES[0], 0, {"type": "prismatic", "axisDeg": 0, "minM": -r6(RAIL_LEN), "maxM": 0}, abduction=MP_ANGLES[1], twist=MP_ANGLES[2]),
    bone("main-slide", "tuba", "Main tuning slide crook on the front, pulled upwards", "Bogen des Hauptstimmzugs auf der Vorderseite, nach oben ausgezogen", SLIDE_C[0], VF, -SLIDE_C[1], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 0.02}),
    bone("slide-deck", "tuba", "Plane of the valve slides on the front, towards the bell side", "Ebene der Ventilzüge auf der Vorderseite, zur Schallstückseite hin", 0, VF, 0, 0, 0, FIXED, abduction=-90),
    bone("stand-foot", "floor", "Place of the playing stand on the floor beside the bag; it stays on the floor when the bag is lifted and carried away", "Platz des Spielständers auf dem Boden neben der Tasche; er bleibt am Boden, wenn die Tasche angehoben und weggetragen wird", STAND_AT[0], 0, STAND_AT[1], 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": -0.5, "maxM": 0}),
    bone("stand", "stand-foot", "Playing stand from the floor up its column to the seat of the cradle that takes the bottom bow", "Spielständer vom Boden die Säule hinauf zum Sitz der Gabel, die den Unterbogen aufnimmt", 0, 0, 0, 90, SEAT, FIXED),
]
for i, name in enumerate(VALVE_NAMES):
    RIG_BONES.append(bone(f"slide-{name}", "slide-deck", f"Slide crook of valve {name}", f"Zugbogen des {name}. Ventils", Q_VALVE + CASING_R + SLIDE_L[i], 0, U_VALVE[i], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": round(0.5 * SLIDE_L[i], 4)}))
for i, name in enumerate(VALVE_NAMES):
    RIG_BONES.append(bone(f"valve-{name}", "tuba", f"Rotor casing of valve {name} along its axis towards the stop arm", f"Gehäuse des {name}. Ventils entlang seiner Achse zum Anschlagflügel", U_VALVE[i], VF, -Q_VALVE, 90, 0, FIXED))
    RIG_BONES.append(bone(f"rotor-{name}", f"valve-{name}", f"Rotor of valve {name} with hub and stop arm, turning a quarter", f"Wechsel des {name}. Ventils mit Nabe und Anschlagflügel, dreht eine Vierteldrehung", CASING_H + 0.002, 0, 0, 0, 0, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -90, "twistMaxDeg": 0}))
    RIG_BONES.append(bone(f"lever-{name}", "tuba", f"Lever of valve {name} on the lever rod, pressed {LEVER_DEG:.0f} degrees", f"Hebel des {name}. Ventils auf der Hebelachse, {LEVER_DEG:.0f} Grad gedrückt", PAD_U[i], PIVOT_V, W_ROD, 0, 0, {"type": "revolute", "minDeg": 0, "maxDeg": LEVER_DEG}, abduction=-90))
REST_Z.update({bid: fr[0][2] for bid, fr in frames({}).items()})

P50 = parts(50)
P50[[p.id for p in P50].index("outer-branch")].mass += FITTINGS_KG
MASS = bone_masses(P50)
M_TOTAL = sum(m for m, _ in MASS.values())
BAG_BONES = ("bag", "flap")
STAND_BONES = ("stand",)
M_STAND = MASS["stand"][0]
M_BAG = MASS["bag"][0] + MASS["flap"][0]
M_TUBA = sum(m for b, (m, _) in MASS.items() if b not in BAG_BONES + STAND_BONES and b != "mouthpiece")


def com_in(bones, frame_bone, pose=None):
    """🎯️ Centre of mass of a set of bones in the frame of one bone."""
    fr = frames(pose or {})
    o, r = fr[frame_bone]
    m, acc = 0.0, [0.0, 0.0, 0.0]
    for b in bones:
        mb, c = MASS[b]
        p = world(fr, b, c)
        loc = [sum(r[k][i] * (p[k] - o[k]) for k in range(3)) for i in range(3)]
        m += mb
        acc = [acc[i] + mb * loc[i] for i in range(3)]
    return [a / m for a in acc]


CLOSED = {"flap": {"twistDeg": -90.0}}
CCOM = com_in([b for b in MASS if b not in STAND_BONES], "bag", CLOSED)
CARRY_DEG = round((-90.0 - math.degrees(math.atan2(CCOM[1], CCOM[0]))) % 360.0, 2)
CARRY_Y = CARRY_GRIP_Y - GRIP[1]
LIFT_DEG = 25.0
assert math.radians(LIFT_DEG) * (GRIP[0] - OUTLINE[1][0]) < CARRY_Y, "the far bottom corner of the bag would turn into the floor while the hand lifts"
CARRIED = {"flap": {"twistDeg": -90.0}, "bag": {"angleDeg": CARRY_DEG}, "stand-foot": {"dy": r6(-CARRY_Y)}}

# ---------------------------------------------------------------- playing position
_c, _s = math.cos(math.radians(LEAN_DEG)), math.sin(math.radians(LEAN_DEG))
U_DIR, V_DIR, W_DIR = [0.0, _c, _s], [1.0, 0.0, 0.0], [0.0, _s, -_c]
PLAY_R = [[U_DIR[i], V_DIR[i], W_DIR[i]] for i in range(3)]
PLAY_ANGLES = angles(mul(transpose(R_TUBA), PLAY_R))
RIM_T = (U_LEAD, V_SHANK - MP_LEN, -Q_GAP)
_rim = [sum(PLAY_R[i][k] * RIM_T[k] for k in range(3)) for i in range(3)]
PLAY_DX = LIPS[0] - _rim[0] - TUBA_AT[0]
PLAY_DY = LIPS[1] - _rim[1] - TUBA_AT[1]
PLAYED = {"tuba-shift": {"dx": r6(PLAY_DX)}, "tuba-lift": {"dy": r6(PLAY_DY)}, "tuba": {"angleDeg": PLAY_ANGLES[0], "abductionDeg": PLAY_ANGLES[1], "twistDeg": PLAY_ANGLES[2]}, "mouthpiece": {"dx": -r6(RAIL_LEN)}}
assert abs(frames(PLAYED)["tuba"][0][0] - STAND_AT[0]) < 0.002, frames(PLAYED)["tuba"][0]

# ---------------------------------------------------------------- anchors
BG = bframe(0.0225, 0.0, 0.0)
ANCHORS = [
    {"id": "bag-floor", "bone": "bag", "x": r6(BG[0]), "y": r6(BG[1]), "kind": "contact", "title": T("Bottom of the bag on the shop floor", "Taschenboden auf dem Ladenboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.525, "footprintWidthM": 2 * ZH, "frictionCoefficient": 0.6},
    {"id": "grip", "bone": "bag", "x": 0, "y": 0, "kind": "support", "title": T("Hand round the side handle", "Hand um den Seitengriff"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.03},
    {"id": "stand-floor", "bone": "stand-foot", "x": 0, "y": 0, "kind": "contact", "title": T("Base plate of the playing stand on the shop floor", "Fußplatte des Spielständers auf dem Ladenboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.28, "footprintWidthM": 0.28, "frictionCoefficient": 0.5},
    {"id": "left-hand", "bone": "tuba", "x": 0.62, "y": 0.037, "z": r6(-Q_OUT), "kind": "support", "title": T("Left hand on the outer branch below the top bow", "Linke Hand am Außenrohr unter dem Oberbogen"), "support": "pin", "normalDeg": 0, "footprintLengthM": 0.09, "footprintWidthM": 0.04},
    {"id": "lips", "bone": "mouthpiece", "x": MP_LEN, "y": 0.0, "kind": "load", "title": T("Lips on the mouthpiece rim", "Lippen am Mundstückrand")},
    {"id": "bell-mouth", "bone": "bell", "x": H_TUBA, "y": 0.0, "kind": "emitter", "title": T("Mouth of the bell, where the breath leaves", "Mündung des Schallstücks, wo der Atem austritt")},
]
for i, name in enumerate(VALVE_NAMES):
    ANCHORS.append({"id": f"paddle-{name}", "bone": f"lever-{name}", "x": -0.050, "y": 0.002, "kind": "load", "title": T(f"Finger on lever {name}", f"Finger auf Hebel {name}")})

REGIONS = ["bag-shell", "bag-hardware", "tuba-brass", "valve-nickel", "worn-brass", "mouthpiece", "stand-steel"]
INSIDE = {r: 0.1 for r in ("tuba-brass", "valve-nickel", "worn-brass", "mouthpiece")}
PRESS_DIR = [-c for c in V_DIR]


def lever_loads():
    """👆️ The finger forces on the four lever paddles (driven by the clip tracks), pressing against the tuba."""
    return [{"id": f"press-{name}", "kind": "live", "title": T(f"Finger force on lever {name}", f"Fingerkraft auf Hebel {name}"), "anchor": f"paddle-{name}", "fxN": round(LEVER_N * PRESS_DIR[0], 2), "fyN": round(LEVER_N * PRESS_DIR[1], 2), "fzN": round(LEVER_N * PRESS_DIR[2], 2), "source": "authored-estimate", "reference": "tuba-catalogues"} for name in VALVE_NAMES]


POSES = [
    {"id": "stored", "title": T("Stored on its bell in the open bag", "Auf dem Schallstück in der offenen Tasche gelagert"), "description": T("The gig bag stands on the shop floor with its zip open and the front flap lying on the floor in front of it; the tuba stands in it on its bell, the bottom bow with its dent up, the valves and slides facing out of the opening; the mouthpiece lies in the accessory pocket on the narrow side. Beside the bag stands the empty playing stand.", "Der Gigbag steht auf dem Ladenboden, der Reißverschluss offen, die Frontklappe liegt davor auf dem Boden; die Tuba steht darin auf dem Schallstück, der Unterbogen mit seiner Delle oben, Ventile und Züge zur Öffnung hin; das Mundstück liegt in der Zubehörtasche an der Schmalseite. Neben der Tasche steht der leere Spielständer."),
     "bones": {}, "ground": "authored", "contacts": ["bag-floor", "stand-floor"], "thermal": binding({}, {"bag-shell": (0.08, 19)}, 0), "loads": []},
    {"id": "closed", "title": T("Bag closed", "Tasche geschlossen"), "description": T("The flap is folded up over the tuba and zipped; the bag stands on the floor as in the depot.", "Die Klappe ist über die Tuba hochgeschlagen und zugezogen; die Tasche steht wie im Lager auf dem Boden."),
     "bones": CLOSED, "ground": "authored", "contacts": ["bag-floor", "stand-floor"], "thermal": binding(INSIDE, {"bag-shell": (0.05, 19)}, 0), "loads": []},
    {"id": "carried", "title": T("Carried by the side handle", "Am Seitengriff getragen"), "description": T(f"The closed bag hangs from the hand round its side handle at 0.76 m, turned {CARRY_DEG:.0f} degrees on to its long side so that its centre of mass lies under the grip; the tuba stays in the bag, the playing stand stays on the floor.", f"Die geschlossene Tasche hängt an der Hand um ihren Seitengriff auf 0,76 m, um {CARRY_DEG:.0f} Grad auf die Längsseite gedreht, so dass ihr Schwerpunkt unter dem Griff liegt; die Tuba bleibt in der Tasche, der Spielständer bleibt am Boden stehen."),
     "bones": CARRIED, "root": {"y": r6(CARRY_Y)}, "ground": "authored", "contacts": ["grip", "stand-floor"], "thermal": binding(INSIDE, {"bag-hardware": (0.10, 32)}, 0), "loads": []},
    {"id": "played", "title": T("Played seated", "Im Sitzen gespielt"), "description": T(f"The tuba is taken out of the open bag and played by a player seated beside it: upright with the bell up and to the player's left, leaning {LEAN_DEG:.0f} degrees, the bottom bow resting in the cradle of the playing stand at 0.59 m beside the left thigh, the mouthpiece in the receiver at the lips at 1.15 m, the left hand on the outer branch, the right hand round the body with four fingers on the levers; the player's warm moist breath leaves at the bell.", f"Die Tuba ist aus der offenen Tasche genommen und wird von einem daneben sitzenden Spieler gespielt: aufrecht, das Schallstück oben und links vom Spieler, um {LEAN_DEG:.0f} Grad geneigt, der Unterbogen in der Gabel des Spielständers auf 0,59 m neben dem linken Oberschenkel, das Mundstück in der Hülse an den Lippen auf 1,15 m, die linke Hand am Außenrohr, die rechte Hand um den Korpus mit vier Fingern auf den Hebeln; der warme, feuchte Atem des Spielers tritt am Schallstück aus."),
     "bones": PLAYED, "ground": "authored", "contacts": ["bag-floor", "left-hand", "stand-floor"],
     "thermal": binding({}, {"bag-shell": (0.08, 19), "worn-brass": (0.4, 33), "tuba-brass": (0.04, 33), "valve-nickel": (0.05, 33), "mouthpiece": (0.15, 35)}, 1),
     "loads": [{"id": "lip-pressure", "kind": "live", "title": T("Mouthpiece pressure of the lips, 25 N along the mouthpiece", "Mundstückdruck der Lippen, 25 N entlang des Mundstücks"), "anchor": "lips", "fxN": round(LIP_N * V_DIR[0], 2), "fyN": round(LIP_N * V_DIR[1], 2), "fzN": round(LIP_N * V_DIR[2], 2), "source": "authored-estimate", "reference": "barbenel-1988"}] + lever_loads()},
]

NOTES = [("b1", ()), ("c", (3,)), ("d", (0, 1)), ("e", (0,)), ("f", ()), ("g", (0, 1)), ("a", (1,)), ("b2", ())]
NOTE_S = 0.5


def valve_state(pressed):
    """🎼️ Lever and rotor offsets of one fingering."""
    b = {}
    for i, name in enumerate(VALVE_NAMES):
        b[f"lever-{name}"] = {"angleDeg": LEVER_DEG if i in pressed else 0.0}
        b[f"rotor-{name}"] = {"twistDeg": -90.0 if i in pressed else 0.0}
    return b


def valve_clip():
    """🎵️ The B flat major scale in 4 s: each fingering is reached in 80 ms and held."""
    keys, tracks = [], {i: [] for i in range(4)}
    prev = ()
    for n, (_, pressed) in enumerate(NOTES):
        t = n * NOTE_S
        keys.append({"t": r6(t), "pose": "played", "ease": "linear", "bones": valve_state(prev)})
        keys.append({"t": r6(t + 0.08), "pose": "played", "ease": "step", "bones": valve_state(pressed)})
        for i in range(4):
            tracks[i] += [{"t": r6(t), "v": 1.0 if i in prev else 0.0}, {"t": r6(t + 0.08), "v": 1.0 if i in pressed else 0.0}]
        prev = pressed
    keys.append({"t": 4.0, "pose": "played", "ease": "linear", "bones": valve_state(())})
    for i in range(4):
        tracks[i].append({"t": 4.0, "v": 0.0})
    names = {"b1": ("B flat", "B"), "c": ("C", "C"), "d": ("D", "D"), "e": ("E flat", "Es"), "f": ("F", "F"), "g": ("G", "G"), "a": ("A", "A"), "b2": ("upper B flat", "oberes B")}
    return {"id": "valves", "title": T("Valve cycle: a B flat major scale", "Ventilspiel: eine B-Dur-Tonleiter"), "description": T("Eight notes of the B flat major scale in 4 s, each fingering pressed in 80 ms and held: the pressed lever tips 12 degrees towards the tuba and its rotor turns a quarter; open, 4, 1+2, 1, open, 1+2, 2, open; the finger forces of 4 N follow the levers.", "Acht Töne der B-Dur-Tonleiter in 4 s, jeder Griff in 80 ms gedrückt und gehalten: der gedrückte Hebel kippt 12 Grad zur Tuba und sein Wechsel dreht eine Vierteldrehung; leer, 4, 1+2, 1, leer, 1+2, 2, leer; die Fingerkräfte von 4 N folgen den Hebeln."),
            "durationS": 4.0, "fps": 30, "loop": True, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": a, "fromS": 0, "toS": 4.0} for a in ("bag-floor", "left-hand", "stand-floor")],
            "phases": [{"id": f"note-{nid}", "fromS": r6(n * NOTE_S), "toS": r6((n + 1) * NOTE_S), "title": T(f"Note {names[nid][0]}", f"Ton {names[nid][1]}")} for n, (nid, _) in enumerate(NOTES)],
            "events": [{"t": r6(n * NOTE_S), "kind": "load-on", "title": T(f"Fingering for {names[nid][0]}", f"Griff für {names[nid][1]}"), "target": f"press-{VALVE_NAMES[pressed[0]]}"} for n, (nid, pressed) in enumerate(NOTES) if pressed],
            "tracks": [{"target": f"load:press-{VALVE_NAMES[i]}", "ease": "step", "keys": tracks[i]} for i in range(4)]}


CLIPS = [
    {"id": "carry", "title": T("Zip up and carry away", "Zuziehen und wegtragen"), "description": T(f"The flap is folded up and zipped in 1.4 s, the hand takes the side handle and lifts it to 0.76 m in 1 s, the bag tipping {LIFT_DEG:.0f} degrees with its far bottom corner just clear of the floor; then it swings on to its long side, {CARRY_DEG:.0f} degrees, until it hangs under the grip.", f"Die Klappe wird in 1,4 s hochgeschlagen und zugezogen, die Hand fasst den Seitengriff und hebt ihn in 1 s auf 0,76 m, wobei die Tasche um {LIFT_DEG:.0f} Grad kippt und ihre ferne untere Ecke knapp über dem Boden bleibt; dann schwingt sie um {CARRY_DEG:.0f} Grad auf die Längsseite, bis sie unter dem Griff hängt."),
     "durationS": 4.4, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.4, "pose": "closed", "ease": "linear"}, {"t": 1.8, "pose": "closed", "ease": "in"}, {"t": 2.8, "pose": "carried", "ease": "smooth", "bones": {"bag": {"angleDeg": LIFT_DEG}}}, {"t": 3.6, "pose": "carried", "ease": "smooth"}, {"t": 4.4, "pose": "carried", "ease": "smooth"}],
     "contacts": [{"anchor": "bag-floor", "fromS": 0, "toS": 1.9}, {"anchor": "grip", "fromS": 1.7, "toS": 4.4}, {"anchor": "stand-floor", "fromS": 0, "toS": 4.4}],
     "phases": [{"id": "close", "fromS": 0, "toS": 1.4, "title": T("Closing the flap", "Klappe schließen")}, {"id": "grip", "fromS": 1.4, "toS": 1.8, "title": T("Taking the handle", "Griff fassen")}, {"id": "lift", "fromS": 1.8, "toS": 3.6, "title": T("Lifting", "Anheben")}, {"id": "carry", "fromS": 3.6, "toS": 4.4, "title": T("Carrying", "Tragen")}],
     "events": [{"t": 1.7, "kind": "contact-on", "title": T("Hand takes the handle", "Hand fasst den Griff"), "target": "grip"}, {"t": 1.9, "kind": "contact-off", "title": T("Bag leaves the floor", "Tasche verlässt den Boden"), "target": "bag-floor"}],
     "tracks": []},
    valve_clip(),
]

# ---------------------------------------------------------------- references, materials, tags
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46, 553-590; English: Baines, A., Wachsmann, K. P. (1961). Classification of Musical Instruments. Galpin Society Journal 14, 3-29 (tuba 423.232: lip-vibrated aerophone, chromatic by valves, wide conical bore)."},
    {"id": "baines-1976", "citation": "Baines, A. (1976). Brass Instruments: Their History and Development. Faber and Faber, London, chapter 10 (the bass and contrabass tubas: the contrabass tuba in B flat with rotary valves of the German and Bohemian workshops, wrap, bell and mouthpiece)."},
    {"id": "campbell-gilbert-myers-2021", "citation": "Campbell, M., Gilbert, J., Myers, A. (2021). The Science of Brass Instruments. ASA Press / Springer, Cham, chapters 2, 6 and 9 (contrabass tuba in B flat with about 5.4 m of tubing, valve bore about 19 to 21 mm, bell about 400 to 480 mm; rotary valves; blowing pressures and air flows of the player)."},
    {"id": "fletcher-rossing-1998", "citation": "Fletcher, N. H., Rossing, T. D. (1998). The Physics of Musical Instruments, 2nd ed. Springer, New York, chapter 14 (lip-driven brass instruments, horn profiles, the cup mouthpiece)."},
    {"id": "barbenel-1988", "citation": "Barbenel, J. C., Kenny, P., Davies, J. B. (1988). Mouthpiece forces produced while playing the trumpet. Journal of Biomechanics 21(5), 417-424 (force of a brass mouthpiece on the lips rising with pitch and loudness, from a few newtons to several tens of newtons; taken at its lower range for the wide tuba mouthpiece)."},
    {"id": "tuba-catalogues", "citation": "Catalogue data of standard 4/4 B flat tubas with four rotary valves for students, bands and orchestras and of their padded gig bags as music shops, band rooms and used-instrument dealers list them, including the Markneukirchen, Graslitz and Geretsried workshop patterns as types, never as brands (height 0.93 to 1.00 m, bell 400 to 450 mm, bore 19 to 21 mm, 8.5 to 10.5 kg; cup mouthpiece about 85 mm with a rim of about 46 to 48 mm outside, about 150 g; nylon gig bag with 20 mm foam, side handle and shoulder straps, 2.5 to 4 kg) (authored-estimate)."},
    {"id": "stand-catalogues", "citation": "Catalogue data of floor-standing, height-adjustable playing stands (rests) for tuba and euphonium as music shops list them, as a type, never as a brand (a padded cradle under the bottom bow on a telescopic steel column, seat height about 0.45 to 0.75 m, a few kilograms) (authored-estimate)."},
    {"id": "cda-c26000", "citation": "Copper Development Association (2019). C26000 Cartridge Brass 70 %: physical and mechanical properties (density 8.53 g/cm3, thermal conductivity 120 W/(m K), specific heat 375 J/(kg K), modulus of elasticity 110 GPa); C75200 nickel silver 65-18 (density 8.73 g/cm3, thermal conductivity 33 W/(m K))."},
    {"id": "iso-10456-2007", "citation": "EN ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (thermal conductivity and specific heat of polyurethane and polyethylene foam, polyamide and textiles)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed. Wiley, table A.11 (emissivities: polished and oxidised brass, lacquered metal, polished and tarnished silver, nickel, textiles and plastics)."},
    {"id": "din-33402-2", "citation": "DIN 33402-2:2020 Ergonomics - Human body dimensions - Part 2: Values (seated: seat height about 0.45 m, thigh clearance about 0.15 m, eye height above the seat about 0.74 to 0.79 m, hence lips at about 1.15 m; knuckle height of the hanging arm about 0.76 m)."},
    {"id": "ashrae-2021", "citation": "ASHRAE (2021). Handbook - Fundamentals, chapter 9 Thermal Comfort (exhaled air near 34 degC and close to saturation; skin temperature of the hands about 33 degC)."},
]

MATERIALS = [
    mat("nylon-padded", "Black polyamide fabric over 20 mm of polyethylene foam with a plush lining, faded and dusty", "Schwarzes Polyamidgewebe über 20 mm Polyethylenschaum mit Plüschfutter, ausgeblichen und staubig", 0.9, 0.85, RHO_PAD, 0.045, 1500, 2.0e7, 1.0e6, "authored-estimate", "iso-10456-2007"),
    mat("nylon-worn", "Scuffed and re-sewn polyamide fabric and flattened plush", "Aufgescheuertes und nachgenähtes Polyamidgewebe und plattgedrückter Plüsch", 0.9, 0.7, RHO_PAD, 0.045, 1500, None, None, "authored-estimate", "iso-10456-2007"),
    mat("webbing", "Polyamide webbing of the handle and shoulder straps, frayed at the edges", "Polyamid-Gurtband von Griff und Schultergurten, an den Kanten ausgefranst", 0.9, 0.85, RHO_WEB, 0.25, 1600, 2.5e9, 6.0e7, "authored-estimate", "iso-10456-2007"),
    mat("buckle-plastic", "Black acetal ladder buckles of the shoulder straps", "Schwarze Leiterschnallen der Schultergurte aus Acetal", 0.92, 0.9, 1410, 0.3, 1470, 2.8e9, 6.5e7, "literature", "iso-10456-2007"),
    mat("brass-lacquer", "Yellow brass CuZn30 under clear lacquer, yellowed and hazed with age", "Messing CuZn30 unter Klarlack, mit dem Alter vergilbt und eingetrübt", 0.6, 0.4, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "cda-c26000"),
    mat("brass-worn", "Bare brass where the lacquer is worn off by the hands, the floor and the knock that left the dent, tarnished brown", "Blankes Messing, wo Hände, Boden und der Stoß der Delle den Lack abgerieben haben, braun angelaufen", 0.3, 0.55, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
    mat("nickel-silver", "Nickel silver CuNi18Zn20 of rotor casings, valve tubing, levers, ferrules and the bow guard, tarnished", "Neusilber CuNi18Zn20 der Ventilgehäuse, Ventilrohre, Hebel, Zwingen und der Bogenkappe, angelaufen", 0.15, 0.45, RHO_NS, 33, 380, 1.25e11, 4.0e8, "literature", "cda-c26000"),
    mat("steel-coated", "Black powder-coated steel of the playing stand, the cradle dipped in rubber", "Schwarz pulverbeschichteter Stahl des Spielständers, die Gabel in Gummi getaucht", 0.9, 0.9, RHO_STEEL, 50, 480, 2.1e11, 2.35e8, "literature", "incropera-2018"),
    mat("silver-plate", "Silver-plated brass mouthpiece, the plating worn through at the rim", "Versilbertes Messing-Mundstück, die Versilberung am Rand durchgerieben", 0.06, 0.25, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
]

TAG_TITLES = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"tuba": ("tuba", "Tuba"), "contrabass-tuba": ("contrabass tuba", "Kontrabasstuba"), "rotary-valves": ("rotary valves", "Drehventile"), "worn-lacquer": ("worn lacquer", "abgegriffener Lack"), "dented": ("dented", "verbeult"), "foam": ("foam", "Schaumstoff")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "brass", "tuba", "contrabass-tuba", "rotary-valves", "aerophone", "lip-reed", "mouthpiece", "gig-bag", "soft-case", "nylon", "foam", "instrument-stand", "powder-coated-steel", "lacquered-brass", "worn-lacquer", "dented", "nickel-silver", "silver-plated", "band", "orchestra", "seated", "student-instrument", "passive"]
TAGS = [{"id": t, "title": TAG_TITLES[t] if t in TAG_TITLES else T(*NEW_TAGS[t])} for t in TAG_IDS]

# ---------------------------------------------------------------- thermal
REGION_TITLES = {
    "bag-shell": ("Gig bag: padded nylon of back panel, gusset, flap and pocket, outside and plush inside", "Gigbag: gepolstertes Nylon von Rückwand, Steg, Klappe und Tasche, außen und Plüsch innen", "nylon-padded", "vertical-plate", 1.0),
    "bag-hardware": ("Side handle, shoulder straps and buckles", "Seitengriff, Schultergurte und Schnallen", "webbing", "vertical-plate", 0.05),
    "tuba-brass": ("Lacquered brass of the tuba: bell inside and out, bows, branches, tuning slide and leadpipe", "Lackiertes Messing der Tuba: Schallstück innen und außen, Bögen, Rohre, Stimmzug und Mundrohr", "brass-lacquer", "cylinder", 0.08),
    "valve-nickel": ("Nickel silver of the rotor casings, valve tubing and slides, levers, ferrules, braces and the bow guard", "Neusilber der Ventilgehäuse, Ventilrohre und Züge, Hebel, Zwingen, Stützen und der Bogenkappe", "nickel-silver", "cylinder", 0.025),
    "worn-brass": ("Bare worn brass of the bell rim it stands on, of the outer branch under the left hand, of the leadpipe and in the dent of the bottom bow", "Blankgeriebenes Messing des Schallstückrands, auf dem sie steht, des Außenrohrs unter der linken Hand, des Mundrohrs und in der Delle des Unterbogens", "brass-worn", "cylinder", 0.08),
    "mouthpiece": ("Silver-plated cup mouthpiece", "Versilbertes Kesselmundstück", "silver-plate", "cylinder", 0.04),
    "stand-steel": ("Coated steel of the playing stand: base plate, column, inner tube and cradle", "Beschichteter Stahl des Spielständers: Fußplatte, Säule, Innenrohr und Gabel", "steel-coated", "cylinder", 0.028),
}
LAYER = {"bag-shell": (PAD, RHO_PAD, 1500, "iso-10456-2007"), "bag-hardware": (0.003, RHO_WEB, 1600, "iso-10456-2007"), "tuba-brass": (WALL, RHO_BRASS, 375, "cda-c26000"), "valve-nickel": (0.001, RHO_NS, 380, "cda-c26000"), "worn-brass": (WALL, RHO_BRASS, 375, "cda-c26000"), "mouthpiece": (0.004, RHO_BRASS, 375, "cda-c26000"), "stand-steel": (0.0015, RHO_STEEL, 480, "incropera-2018")}
BREATH_R, BREATH_U = 0.085, 0.800


def thermal_model(areas):
    """🌡️ The passive thermal model with the breath stream of the player."""
    regions = []
    for rid in REGIONS:
        en, de, material, geometry, lc = REGION_TITLES[rid]
        t, rho, cp, ref = LAYER[rid]
        reg = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, 1.0), 4), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.5,
               "layers": [], "heatCapacityJM2K": round(t * rho * cp), "source": "authored-estimate", "reference": ref}
        if rid in ("bag-shell", "tuba-brass"):
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    return {
        "environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions,
        "emitters": [{"id": "breath-bell", "kind": "vent", "title": T("Warm moist breath of the player rising out of the bell", "Warmer, feuchter Atem des Spielers, der aus dem Schallstück aufsteigt"), "anchor": "bell-mouth", "directionDeg": 90, "diameterM": 2 * BREATH_R, "volumeFlowM3S": 0.0006, "temperatureRiseK": 3, "vapourKgPerKg": 0.016, "region": "tuba-brass", "source": "authored-estimate", "reference": "campbell-gilbert-myers-2021"}],
        "assumptions": [
            T("The tuba, its mouthpiece and its gig bag are acoustic and passive: the tuba brass and the bag shell each state their nameplate as 0 W passive. All regions are inert surfaces in a shop at 21 degC without sun; the bell counts its inside, which the room air and the breath reach, the tubes only their outside, the open bag its plush inside.", "Tuba, Mundstück und Gigbag sind akustisch und passiv: Tubamessing und Taschenhülle nennen ihr Typenschild als 0 W passiv. Alle Regionen sind träge Flächen in einem Laden bei 21 °C ohne Sonne; das Schallstück zählt seine Innenseite, die Raumluft und Atem erreichen, die Rohre nur ihre Außenseite, die offene Tasche ihr Plüschinneres."),
            T("Played: the breath of the player (about 0.6 l/s at a mezzo-forte, the tuba takes the most air of the brass; exhaled near 34 degC and saturated, cooled to about 24 degC after 5.4 m of brass, where part of its vapour has condensed as the water the player empties from the slides) rises out of the bell as a stream 3 K above the room; the left hand and arm cover about 40 % of the worn brass at 33 degC, hands and chest 4 % of the lacquered brass and 5 % of the nickel silver, the lips 15 % of the mouthpiece at 35 degC. Aged surfaces: yellowed clear lacquer on brass emits about 0.6, the bare tarnished brass 0.3 instead of 0.05 to 0.1 when polished, tarnished nickel silver 0.15, the worn silver plating 0.06, dusty faded nylon 0.9.", "Gespielt: der Atem des Spielers (etwa 0,6 l/s im Mezzoforte, die Tuba braucht von den Blechbläsern die meiste Luft; nahe 34 °C und gesättigt ausgeatmet, nach 5,4 m Messing auf etwa 24 °C abgekühlt, wobei ein Teil des Dampfs als das Wasser kondensiert ist, das der Spieler aus den Zügen leert) steigt als Strom 3 K über der Raumluft aus dem Schallstück; linke Hand und Arm bedecken etwa 40 % des abgegriffenen Messings bei 33 °C, Hände und Brust 4 % des lackierten Messings und 5 % des Neusilbers, die Lippen 15 % des Mundstücks bei 35 °C. Gealterte Oberflächen: vergilbter Klarlack auf Messing strahlt etwa 0,6, das blanke angelaufene Messing 0,3 statt 0,05 bis 0,1 poliert, angelaufenes Neusilber 0,15, die abgeriebene Versilberung 0,06, staubiges ausgeblichenes Nylon 0,9."),
        ],
    }


# ---------------------------------------------------------------- volumes
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def breath_outlet(depth):
    """💨️ The breath outlet: a disc across the bell where the stream leaves, tagged for the emitter."""
    return {"id": "th-breath-bell", "kind": "revolve", "bone": "bell", "material": "brass-lacquer", "role": "detail", "tone": 0.2, "region": "tuba-brass", "tags": ["emitter", "breath-bell"], "profile": [[r6(BREATH_U - depth), BREATH_R], [BREATH_U, BREATH_R]], "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}


def thermal_list(plist, s):
    """♨️ The thermal list: references to the body solids of every region, the patches of the regions a coarse scale merges, and the breath outlet in the bell."""
    out = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in plist if p.solid3d and p.region and not (p.flags.get("texture") and p.region != "worn-brass")]
    if s >= 100:
        out.append(tex_box("th-outer-wear", "tuba", "brass-worn", "worn-brass", (0.200, 0.0010, 0.160 if s == 100 else 0.060), (0.52, 0.0445, -Q_OUT)))
        sleeve = [(0.920, 0.1720), (0.945, 0.2070), (0.945, 0.2060), (0.920, 0.1710), (0.920, 0.1720)]
        out.append({"id": "th-bell-rim-wear", "kind": "revolve", "bone": "bell", "material": "brass-worn", "role": "texture", "tone": 0.5, "profile": pts(sleeve), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0], "texture": True, "region": "worn-brass"})
    if s == 500:
        out.append(tex_box("th-mouthpiece", "tuba", "silver-plate", "mouthpiece", (0.0010, 0.085, 0.040), (U_LEAD + 0.0085, -0.08, -Q_GAP)))
    out.append(breath_outlet(0.0075 if s == 50 else FEATURE[s]))
    return out


STRUCT_MEMBERS = {50: {"back-panel": "bag", "gusset": "bag", "flap": "flap", "bell-stack": "tuba", "bottom-bow": "tuba", "outer-branch": "tuba", "top-bow": "tuba", "inner-branch": "tuba", "cross-bow": "tuba", "front-branch": "tuba", "valve-line": "tuba", "leadpipe": "tuba", "leadpipe-front": "tuba", "bell": "bell", "stand-base": "stand", "stand-column": "stand", "stand-rod": "stand", "stand-cradle": "stand"},
                  100: {"back-panel": "bag", "gusset": "bag", "flap": "flap", "bottom-bow": "tuba", "body-branch": "tuba", "cross-bow": "tuba", "front-branch": "tuba", "leadpipe": "tuba", "leadpipe-front": "tuba", "bell": "bell", "stand-base": "stand", "stand-column": "stand", "stand-cradle": "stand"},
                  200: {"back-panel": "bag", "gusset": "bag", "flap": "flap", "bottom-bow": "tuba", "body-branch": "tuba", "cross-knuckle": "tuba", "front-loop": "tuba", "valve-block": "tuba", "bell": "bell", "stand-base": "stand", "stand-column": "stand", "stand-cradle": "stand"},
                  500: {"back-panel": "bag", "gusset": "bag", "flap": "flap", "body-loop": "tuba", "valve-mass": "tuba", "bell": "bell", "stand": "stand"}}


def structure_list(plist, s):
    """🏗️ The structure list: the bag panels as sheet members, the bell, the bottom bow, the branches and the leadpipe as the tube frame of the tuba; joints along the fold of the flap, at the grip and at the valve cluster that braces the front tubing; mass marks at the centres of mass."""
    f = FEATURE[s]
    out = [{"id": f"st-{p.id}", "of": p.id, "member": STRUCT_MEMBERS[s][p.id], "part": "member"} for p in plist if p.solid3d and p.id in STRUCT_MEMBERS[s]]
    jr = max(f, 0.008)
    fa = bframe(*FLAP_AT)
    out.append({"id": "joint-fold", "kind": "capsule", "bone": "bag", "material": "nylon-padded", "role": "detail", "tone": 0.25, "p0": [r6(-0.20 - GRIP[0]), r6(fa[1]), r6(fa[2])], "p1": [r6(0.24 - GRIP[0]), r6(fa[1]), r6(fa[2])], "r0": r6(jr), "r1": r6(jr), "member": "bag", "part": "joint"})
    out.append({"id": "joint-grip", "kind": "capsule", "bone": "bag", "material": "webbing", "role": "detail", "tone": 0.25, "p0": [-0.022, -0.03, 0.0], "p1": [-0.022, 0.03, 0.0], "r0": r6(max(jr, 0.012)), "r1": r6(max(jr, 0.012)), "member": "bag", "part": "joint"})
    out.append(marker("joint-valves", "tuba", (0.40, VF, -Q_IN), max(jr * 1.4, 0.02), "tuba", "joint", "nickel-silver"))
    rr = f * 0.6
    for b, bones in (("bag", ("bag",)), ("flap", ("flap",)), ("tuba", tuple(x for x in MASS if x not in BAG_BONES + STAND_BONES and x not in ("bell", "mouthpiece"))), ("bell", ("bell",)), ("stand", ("stand",))):
        out.append(marker(f"mass-{b}", b, com_in(bones, b), rr, b, "mass", "brass-lacquer" if b in ("tuba", "bell") else "steel-coated" if b == "stand" else "nylon-padded"))
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature. The gig bag panel by panel at its true 20 mm of padded nylon: the back panel in the outline of a tuba standing on its bell, the gusset band round it as a hollow extrusion 0.43 m deep, the flap lying on the floor on its fold; the side handle as a webbing loop, two shoulder straps of 50 by 8 mm with their buckles on the back, the open accessory pocket of 4 mm fabric (declared sheets) on the narrow side; a re-sewn patch, the scuffed base and the plush pressed flat by the valves as texture sheets 0.4 mm proud. The tuba stands on its bell: the bell as a 0.6 mm closed-loop shell of 420 mm with its rim bead, the stack, the bottom bow narrowing from 112 to 94 mm with its dent of 11 mm (centre line and radius each pulled in by half the depth over 44 degrees of the bow) under the nickel-silver guard that follows it, the outer branch, the top bow, the inner branch, the cross bow that carries the tubing 95 mm forward to the front, the front branch, the main tuning slide crook on its bone, the return tube and the small bow into the valve line; four rotor casings of 48 mm with bearing plate and domed cap on their own axes, hub and stop arm on each rotor, four levers with paddle and skewed arm on the lever rod with its two posts, four slide crooks on their stubs, the leadpipe in two planes with its receiver and brace, two bell braces, five ferrules; the worn bands as sleeves 0.6 to 1 mm proud; the mouthpiece.", "Körper für das Merkmal von 7,5 mm. Der Gigbag Bahn für Bahn in seinen wahren 20 mm gepolstertem Nylon: die Rückwand im Umriss einer auf dem Schallstück stehenden Tuba, der umlaufende Steg als hohle Extrusion von 0,43 m Tiefe, die Klappe an ihrem Falz auf dem Boden liegend; der Seitengriff als Gurtschlaufe, zwei Schultergurte 50 mal 8 mm mit ihren Schnallen auf dem Rücken, die offene Zubehörtasche aus 4-mm-Gewebe (deklarierte Bleche) an der Schmalseite; ein nachgenähter Flicken, der aufgescheuerte Boden und der von den Ventilen plattgedrückte Plüsch als 0,4 mm vorstehende Texturbleche. Die Tuba steht auf dem Schallstück: das Schallstück als geschlossene 0,6-mm-Schale von 420 mm mit Randwulst, der Schallstückstock, der Unterbogen von 112 auf 94 mm verjüngt mit seiner Delle von 11 mm (Mittellinie und Radius über 44 Grad des Bogens je um die halbe Tiefe eingezogen) unter der Neusilberkappe, die ihr folgt, das Außenrohr, der Oberbogen, das Innenrohr, der Querbogen, der das Rohr 95 mm nach vorn trägt, das Vorderrohr, der Hauptstimmzugbogen auf seinem Knochen, das Rücklaufrohr und der kleine Bogen in die Ventillinie; vier Ventilgehäuse von 48 mm mit Lagerplatte und gewölbtem Deckel auf eigenen Achsen, Nabe und Anschlagflügel auf jedem Wechsel, vier Hebel mit Drücker und schrägem Arm auf der Hebelachse mit zwei Stützen, vier Zugbögen auf ihren Stutzen, das Mundrohr in zwei Ebenen mit Hülse und Stütze, zwei Schallstückstützen, fünf Zwingen; die abgegriffenen Bänder als 0,6 bis 1 mm vorstehende Hülsen; das Mundstück."),
        T("Thermal: references to the body solids of seven regions (bag shell, bag hardware, lacquered brass, nickel silver, worn brass, mouthpiece, stand steel) and the breath outlet as a disc across the bell tagged for the emitter. Structure: the bag panels as sheet members, the bell, the stack, the bows, the branches, the valve line and the leadpipe as the tube frame of the tuba; joints along the fold of the flap, at the grip and at the valve cluster, mass marks at the centres of mass of bag, flap, tuba and bell; the stand is a member of its own (base plate, column, inner tube, cradle) with its mass mark.", "Thermik: Verweise auf die Körper von sieben Regionen (Taschenhülle, Taschenbeschläge, lackiertes Messing, Neusilber, abgegriffenes Messing, Mundstück, Ständerstahl) und der Atemauslass als Scheibe quer im Schallstück, für den Emitter markiert. Tragwerk: die Taschenbahnen als Blechstäbe, Schallstück, Stock, Bögen, Rohre, Ventillinie und Mundrohr als Rohrtragwerk der Tuba; Gelenke entlang dem Falz der Klappe, am Griff und am Ventilstock, Massemarken in den Schwerpunkten von Tasche, Klappe, Tuba und Schallstück."),
    ],
    100: [
        T("Body for the 15 mm feature: the three bag panels at their true 20 mm, the handle loop, the straps as two bands of 50 by 15 mm, the pocket; stack and bottom bow one tube without the dent under its guard, outer branch, top bow and inner branch one tube, the cross bow, the front branch, the main slide crook of 28 mm, return tube and small bow one tube of 24 mm into the valves, the four casings with bearing and cap in one stepped profile, four simpler levers of 8 mm lying on the casings, each valve slide one crook of 24 mm from its casing, the leadpipe of 16 to 24 mm in two planes, the bell with the bead in its rim and a 1 mm wall, the mouthpiece as four points.", "Körper für das Merkmal von 15 mm: die drei Taschenbahnen in ihren wahren 20 mm, die Griffschlaufe, die Gurte als zwei Bänder 50 mal 15 mm, die Tasche; Stock und Unterbogen ein Rohr ohne die Delle unter seiner Kappe, Außenrohr, Oberbogen und Innenrohr ein Rohr, der Querbogen, das Vorderrohr, der Hauptzugbogen von 28 mm, Rücklaufrohr und kleiner Bogen ein Rohr von 24 mm in die Ventile, die vier Gehäuse mit Lager und Deckel in einem gestuften Profil, vier einfachere Hebel von 8 mm auf den Gehäusen liegend, jeder Ventilzug ein Bogen von 24 mm ab seinem Gehäuse, das Mundrohr von 16 bis 24 mm in zwei Ebenen, das Schallstück mit dem Wulst im Rand und 1 mm Wand, das Mundstück als vier Punkte."),
        T("Thermal: the body solids by reference; the worn brass is two thermal patches on the outer branch and round the bell rim. Structure follows the body; joints and mass marks are 15 mm.", "Thermik: die Körper per Verweis; das abgegriffene Messing ist zwei thermische Flecken am Außenrohr und um den Schallstückrand. Das Tragwerk folgt dem Körper; Gelenke und Massemarken messen 15 mm."),
    ],
    200: [
        T("Body for the 30 mm feature: the three bag panels as declared sheets of 20 mm, the handle one block of 30 mm, the pocket; the bell with a 2 mm wall, stack and bottom bow one tube, the body branch over the top bow kept at 60 mm at its thin end, one knuckle of 52 mm to the front, the front tubing one loop of 30 to 40 mm, the four valves one block of 60 by 60 by 225 mm under one lever plate, the four slides two decks of 30 mm, the leadpipe at 16 to 24 mm, the mouthpiece three points.", "Körper für das Merkmal von 30 mm: die drei Taschenbahnen als deklarierte Bleche von 20 mm, der Griff ein Block von 30 mm, die Tasche; das Schallstück mit 2 mm Wand, Stock und Unterbogen ein Rohr, das Korpusrohr über den Oberbogen am dünnen Ende bei 60 mm gehalten, ein Stutzen von 52 mm nach vorn, das Vorderrohr eine Schleife von 30 bis 40 mm, die vier Ventile ein Block von 60 mal 60 mal 225 mm unter einer Hebelplatte, die vier Züge zwei Decks von 30 mm, das Mundrohr mit 16 bis 24 mm, das Mundstück drei Punkte."),
        T("Thermal: the body solids by reference, the worn brass as thermal patches. Structure follows the body; joints and mass marks are 30 mm.", "Thermik: die Körper per Verweis, das abgegriffene Messing als thermische Flecken. Das Tragwerk folgt dem Körper; Gelenke und Massemarken messen 30 mm."),
    ],
    500: [
        T("Body for the 75 mm feature, the model already minimal: the bag is its three panels as declared sheets of 20 mm (back, gusset band, flap on the floor) and the handle as one 75 mm block with its outer face in place; the tuba is the filled flare of the bell of 426 mm, the stack, the bottom bow and the big branches as one U whose thin end is widened from 56 to 75 mm, the valves, levers, slides and front tubing as one mass of 230 by 105 by 220 mm, and the leadpipe at 16 mm. Mouthpiece, pocket, straps and the dent are below the feature and left out.", "Körper für das Merkmal von 75 mm, das Modell bereits minimal: die Tasche ist ihre drei Bahnen als deklarierte Bleche von 20 mm (Rückwand, Steg, Klappe auf dem Boden) und der Griff als ein 75-mm-Block mit der Außenfläche am Ort; die Tuba ist der gefüllte Trichter des Schallstücks von 426 mm, Stock, Unterbogen und die großen Rohre als ein U, dessen dünnes Ende von 56 auf 75 mm verbreitert ist, Ventile, Hebel, Züge und Vorderrohre als eine Masse von 230 mal 105 mal 220 mm und das Mundrohr mit 16 mm. Mundstück, Tasche, Gurte und die Delle liegen unter dem Merkmal und entfallen."),
        T("Thermal: the body solids by reference; worn brass and mouthpiece as thermal patches in place. Structure: the panels, the body loop, the valve mass and the bell as members; joints and mass marks are 75 mm.", "Thermik: die Körper per Verweis; abgegriffenes Messing und Mundstück als thermische Flecken am Ort. Tragwerk: die Bahnen, die Korpusschleife, die Ventilmasse und das Schallstück als Stäbe; Gelenke und Massemarken messen 75 mm."),
    ],
}


def volume(s):
    """🧊️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist if p.solid3d], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.15, "texture": None, "glazing": None, "ground": 0.25}, 200: {"body": 0.2, "detail": 0.15, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REP_DECISIONS = {
    50: {
        "silhouette": T("The open gig bag as the dealer shows it: the padded outline of a tuba standing on its bell, 0.53 m wide and 1.0 m high, the flap lying on the floor in front; in it the tuba on its bell, seen from its valve side: the 420 mm bell at the floor, the stack rising beside the inner and outer branch to the bottom bow with its dent at the top, the four rotary valves with levers and slide crooks, the main tuning slide and the leadpipe on the front. Every part is drawn as the solid it is (extrusions, tubes and revolves placed with the bones), so the tuba turned upright on its playing stand, the closing flap and the turned bag read right in all three views.", "Der offene Gigbag, wie ihn der Händler zeigt: der gepolsterte Umriss einer auf dem Schallstück stehenden Tuba, 0,53 m breit und 1,0 m hoch, die Klappe davor auf dem Boden; darin die Tuba auf ihrem Schallstück, von der Ventilseite gesehen: das 420-mm-Schallstück am Boden, der Stock neben Innen- und Außenrohr hinauf zum Unterbogen mit seiner Delle oben, die vier Drehventile mit Hebeln und Zugbögen, der Hauptstimmzug und das Mundrohr auf der Vorderseite. Jedes Teil ist als der Körper gezeichnet, der es ist (Extrusionen, Rohre und Rotationskörper mit den Knochen platziert), so dass die aufrecht auf ihren Spielständer gedrehte Tuba, die sich schließende Klappe und die gedrehte Tasche in allen drei Ansichten stimmen."),
        "retained": T("Back panel, gusset, flap, handle, straps, buckles, pocket; repair patch, base scuff and pressed plush; the whole tuba with bell, bead, stack, bottom bow with dent and guard, outer branch, top bow, inner branch, cross bow, front branch, main slide, return tube, small bow, valve line, four casings with bearings, caps, hubs and stop arms, four levers on their rod and posts, four slide crooks on stubs, leadpipe with receiver, braces, ferrules; the worn bands; the mouthpiece.", "Rückwand, Steg, Klappe, Griff, Gurte, Schnallen, Tasche; Flicken, Bodenscheuerstelle und gedrückter Plüsch; die ganze Tuba mit Schallstück, Wulst, Stock, Unterbogen mit Delle und Kappe, Außenrohr, Oberbogen, Innenrohr, Querbogen, Vorderrohr, Hauptzug, Rücklaufrohr, kleinem Bogen, Ventillinie, vier Gehäusen mit Lagern, Deckeln, Naben und Anschlagflügeln, vier Hebeln auf Achse und Stützen, vier Zugbögen auf Stutzen, Mundrohr mit Hülse, Stützen, Zwingen; die abgegriffenen Bänder; das Mundstück."),
        "merged": T("The linkage is the skewed lever arm that ends over the stop arm; the long loops of the third and fourth valve are one crook each; the wrap of the small tubing is one plane on the front.", "Die Mechanik ist der schräge Hebelarm, der über dem Anschlagflügel endet; die langen Schleifen des dritten und vierten Ventils sind je ein Bogen; die Windung der engen Rohre ist eine Ebene auf der Vorderseite."),
        "omitted": T("The rotors inside the casings, springs, corks and bumpers, water keys, the thumb ring, the zip teeth and the bore of the mouthpiece, which no view sees or which are under 7.5 mm.", "Die Wechsel in den Gehäusen, Federn, Korken und Anschläge, Wasserklappen, der Daumenring, die Reißverschlusszähne und die Bohrung des Mundstücks, die keine Ansicht sieht oder die unter 7,5 mm liegen."),
        "thinElements": T("The 20 mm bag panels and the 4 mm pocket fabric are drawn at their true thickness; levers 4 mm, lever rod 6 mm, braces 7 to 8 mm and the bell bead 6 mm at true size; wear, patch and scuff are 0.1 mm texture outlines.", "Die 20-mm-Taschenbahnen und das 4-mm-Taschengewebe sind in wahrer Dicke gezeichnet; Hebel 4 mm, Hebelachse 6 mm, Stützen 7 bis 8 mm und der Schallstückwulst 6 mm in wahrer Größe; Abrieb, Flicken und Scheuerstelle sind Texturumrisse von 0,1 mm."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.25 mm, detail 0.18 mm, texture 0.1 mm, ground 0.35 mm; black nylon dark, webbing a little lighter, lacquered brass light, nickel silver and the silver mouthpiece lightest, bare worn brass middle.", "Körperstift 0,25 mm, Detail 0,18 mm, Textur 0,1 mm, Boden 0,35 mm; schwarzes Nylon dunkel, Gurtband etwas heller, lackiertes Messing hell, Neusilber und das Silbermundstück am hellsten, blankes abgegriffenes Messing mittel."),
        "overlays": T("Seven regions: bag shell, bag hardware, lacquered brass, nickel silver, worn brass, mouthpiece and stand steel; each drawn shape names its region.", "Sieben Regionen: Taschenhülle, Taschenbeschläge, lackiertes Messing, Neusilber, abgegriffenes Messing, Mundstück und Ständerstahl; jede gezeichnete Form nennt ihre Region."),
    },
    100: {
        "silhouette": T("The open bag with its flap on the floor and the tuba standing in it on its bell, drawn anew for 1:100: bell, one tube round the bottom bow, one body branch over the top bow, the front tubing, four valve drums under four levers, four slide crooks, the leadpipe.", "Die offene Tasche mit der Klappe auf dem Boden und der darin auf dem Schallstück stehenden Tuba, für 1:100 neu gezeichnet: Schallstück, ein Rohr um den Unterbogen, ein Korpusrohr über den Oberbogen, die Vorderrohre, vier Ventiltrommeln unter vier Hebeln, vier Zugbögen, das Mundrohr."),
        "retained": T("Back panel, gusset, flap, handle, straps, pocket; bell, bottom bow with stack, body branch, cross bow, front branch, main slide, return tube, casings, levers, slide crooks, leadpipe, mouthpiece.", "Rückwand, Steg, Klappe, Griff, Gurte, Tasche; Schallstück, Unterbogen mit Stock, Korpusrohr, Querbogen, Vorderrohr, Hauptzug, Rücklaufrohr, Gehäuse, Hebel, Zugbögen, Mundrohr, Mundstück."),
        "merged": T("Stack into the bottom bow, outer branch, top bow and inner branch into one tube, return tube, small bow and valve line into one, bearing and cap into the casing profiles, stubs into the crooks, the bead into the bell rim, buckles into the straps.", "Stock in den Unterbogen, Außenrohr, Oberbogen und Innenrohr zu einem Rohr, Rücklaufrohr, kleiner Bogen und Ventillinie zu einem, Lager und Deckel in die Gehäuseprofile, Stutzen in die Bögen, der Wulst in den Schallstückrand, Schnallen in die Gurte."),
        "omitted": T("The dent, ferrules, braces, stop arms, lever rod, receiver and all texture.", "Die Delle, Zwingen, Stützen, Anschlagflügel, Hebelachse, Hülse und alle Texturen."),
        "thinElements": T("Panels 20 mm, tubes 16 to 28 mm and levers at true size through the 0.2 mm pen.", "Bahnen 20 mm, Rohre 16 bis 28 mm und Hebel in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.2 mm, detail 0.15 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Detail 0,15 mm, Boden 0,25 mm."),
        "overlays": T("The same seven regions; the bell and the leadpipe carry the worn brass with the lacquered brass.", "Dieselben sieben Regionen; Schallstück und Mundrohr tragen das abgegriffene Messing mit dem lackierten."),
    },
    200: {
        "silhouette": T("A bag in the outline of a tuba with its flap on the floor and the tuba standing in it: bell, bottom bow, body branch, a loop of front tubing, a valve block under a lever plate, two slide decks, the leadpipe.", "Eine Tasche im Umriss einer Tuba mit der Klappe auf dem Boden und der darin stehenden Tuba: Schallstück, Unterbogen, Korpusrohr, eine Schleife Vorderrohr, ein Ventilblock unter einer Hebelplatte, zwei Zugdecks, das Mundrohr."),
        "retained": T("Back panel, gusset, flap, handle, pocket; bell, bottom bow, body branch, knuckle, front loop, valve block, lever plate, slide decks, leadpipe, mouthpiece.", "Rückwand, Steg, Klappe, Griff, Tasche; Schallstück, Unterbogen, Korpusrohr, Stutzen, Vorderschleife, Ventilblock, Hebelplatte, Zugdecks, Mundrohr, Mundstück."),
        "merged": T("The four valves into one block, the levers into one plate, the four slides into two decks, the front tubing into one loop, the cross bow into a knuckle.", "Die vier Ventile zu einem Block, die Hebel zu einer Platte, die vier Züge zu zwei Decks, die Vorderrohre zu einer Schleife, der Querbogen zu einem Stutzen."),
        "omitted": T("Straps, the main slide as a part of its own and all detail and texture.", "Gurte, der Hauptzug als eigenes Teil und alle Details und Texturen."),
        "thinElements": T("Bag panels 20 mm and the leadpipe of 16 mm at true size through the 0.2 mm pen.", "Taschenbahnen 20 mm und das Mundrohr von 16 mm in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.2 mm, detail 0.15 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Detail 0,15 mm, Boden 0,25 mm."),
        "overlays": T("The bell and the leadpipe carry the worn brass with the lacquered brass.", "Schallstück und Mundrohr tragen das abgegriffene Messing mit dem lackierten."),
    },
    500: {
        "silhouette": T("A sign of 1.1 mm by 2 mm: the outline of the bag with its flap as a line on the floor, and in it the tuba as the wide flare of the bell at the floor under one U of tube with a filled valve mass on it.", "Ein Zeichen von 1,1 mm mal 2 mm: der Umriss der Tasche mit ihrer Klappe als Linie auf dem Boden und darin die Tuba als weiter Trichter des Schallstücks am Boden unter einem U aus Rohr mit einer gefüllten Ventilmasse darauf."),
        "retained": T("Back panel, gusset, flap, handle; bell, body loop, valve mass, leadpipe.", "Rückwand, Steg, Klappe, Griff; Schallstück, Korpusschleife, Ventilmasse, Mundrohr."),
        "merged": T("Stack, bottom bow, outer branch, top bow and inner branch are one loop; valves, levers, slides and front tubing one mass; the bell is filled.", "Stock, Unterbogen, Außenrohr, Oberbogen und Innenrohr sind eine Schleife; Ventile, Hebel, Züge und Vorderrohre eine Masse; das Schallstück ist gefüllt."),
        "omitted": T("The hollow of the bell, the pocket, the straps, the mouthpiece and the dent.", "Die Höhlung des Schallstücks, die Tasche, die Gurte, das Mundstück und die Delle."),
        "thinElements": T("Widened for the print: the thin end of the body loop from 56 to 75 mm, the handle to a 75 mm block; the bag panels of 20 mm and the leadpipe of 16 mm are carried by the body pen of 0.2 mm to the 0.2 mm print feature.", "Für den Druck verbreitert: das dünne Ende der Korpusschleife von 56 auf 75 mm, der Griff zu einem 75-mm-Block; die Taschenbahnen von 20 mm und das Mundrohr von 16 mm trägt der Körperstift von 0,2 mm auf das Druckmerkmal von 0,2 mm."),
        "hatching": T("None.", "Keine."),
        "styles": T("Bag 0.14 to 0.2, handle 0.3, brass 0.74 to 0.78, nickel silver 0.82; one body pen of 0.2 mm.", "Tasche 0,14 bis 0,2, Griff 0,3, Messing 0,74 bis 0,78, Neusilber 0,82; ein Körperstift von 0,2 mm."),
        "overlays": T("The bell carries the worn brass with the lacquered brass, the leadpipe also the mouthpiece.", "Das Schallstück trägt das abgegriffene Messing mit dem lackierten, das Mundrohr auch das Mundstück."),
    },
}
STAND_VOLUME = {
    50: ("Beside the bag the playing stand: a turned base plate of 280 mm and 10 mm with its socket, the column of 28 mm, the clamp collar with its wing screw, the inner tube of 20 mm and the cradle, a U of 10 mm with a seat 116 mm wide at 0.588 m, in which the bottom bow rests when the tuba is played.", "Neben der Tasche der Spielständer: eine gedrehte Fußplatte von 280 mm und 10 mm mit ihrer Muffe, die Säule von 28 mm, der Klemmring mit seiner Flügelschraube, das Innenrohr von 20 mm und die Gabel, ein U von 10 mm mit einem 116 mm breiten Sitz auf 0,588 m, in dem der Unterbogen ruht, wenn die Tuba gespielt wird."),
    100: ("The playing stand: the base plate at 15 mm, column and inner tube one tube of 28 mm, the cradle a U of 15 mm; clamp and screw are left out.", "Der Spielständer: die Fußplatte mit 15 mm, Säule und Innenrohr ein Rohr von 28 mm, die Gabel ein U von 15 mm; Klemmring und Schraube entfallen."),
    200: ("The playing stand: the base plate and the column at 30 mm, the cradle a saddle plate of 150 by 80 by 30 mm under the bottom bow.", "Der Spielständer: Fußplatte und Säule mit 30 mm, die Gabel eine Sattelplatte von 150 mal 80 mal 30 mm unter dem Unterbogen."),
    500: ("The playing stand is one turned body, widened for the print: the base plate from 10 to 75 mm, the column from 28 to 75 mm, the cradle a head of 150 mm.", "Der Spielständer ist ein gedrehter Körper, für den Druck verbreitert: die Fußplatte von 10 auf 75 mm, die Säule von 28 auf 75 mm, die Gabel ein Kopf von 150 mm."),
}
STAND_SILHOUETTE = {
    50: ("Half a metre beside the bag stands the playing stand the tuba is played on: a round base plate, a thin column with its clamp and a U-shaped cradle at 0.59 m.", "Einen halben Meter neben der Tasche steht der Spielständer, auf dem die Tuba gespielt wird: eine runde Fußplatte, eine dünne Säule mit ihrer Klemme und eine U-förmige Gabel auf 0,59 m."),
    100: ("Beside the bag the playing stand: base plate, column, cradle.", "Neben der Tasche der Spielständer: Fußplatte, Säule, Gabel."),
    200: ("Beside the bag the playing stand: base plate, column and saddle plate.", "Neben der Tasche der Spielständer: Fußplatte, Säule und Sattelplatte."),
    500: ("Beside the bag the playing stand as one turned sign: base, column, head.", "Neben der Tasche der Spielständer als ein gedrehtes Zeichen: Fuß, Säule, Kopf."),
}
STAND_RETAINED = {50: ("The playing stand with base plate, column, clamp, wing screw, inner tube and cradle.", "Der Spielständer mit Fußplatte, Säule, Klemmring, Flügelschraube, Innenrohr und Gabel."), 100: ("The playing stand with base plate, column and cradle.", "Der Spielständer mit Fußplatte, Säule und Gabel."), 200: ("The playing stand with base plate, column and saddle plate.", "Der Spielständer mit Fußplatte, Säule und Sattelplatte."), 500: ("The playing stand as one body.", "Der Spielständer als ein Körper.")}
for _s in (50, 100, 200, 500):
    VOLUME_DECISIONS[_s][0] = T(VOLUME_DECISIONS[_s][0]["en"] + " " + STAND_VOLUME[_s][0], VOLUME_DECISIONS[_s][0]["de"] + " " + STAND_VOLUME[_s][1])
    for _k, _d in (("silhouette", STAND_SILHOUETTE), ("retained", STAND_RETAINED)):
        REP_DECISIONS[_s][_k] = T(REP_DECISIONS[_s][_k]["en"] + " " + _d[_s][0], REP_DECISIONS[_s][_k]["de"] + " " + _d[_s][1])
REP_DECISIONS[500]["thinElements"] = T(REP_DECISIONS[500]["thinElements"]["en"] + " The base plate of the stand from 10 to 75 mm and its column from 28 to 75 mm.", REP_DECISIONS[500]["thinElements"]["de"] + " Die Fußplatte des Ständers von 10 auf 75 mm und seine Säule von 28 auf 75 mm.")
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}
SHELL_IDS = {"back-panel", "gusset", "gusset-lining", "base-scuff"}


def paint_group(p, view):
    """🎨️ Paint group of a part in a view: in the side elevation the shell stands behind the tuba and the flap in front of all; from ahead and from above the shell covers what stands in it; the stand beside the bag is the farthest thing seen from ahead."""
    if view == "elevation":
        if p.bone == "flap":
            return 3
        if p.bone == "bag":
            return 0 if p.id in SHELL_IDS or p.id.startswith(("strap", "buckle")) else 2
        return 1
    if p.bone == "stand":
        return -2 if view == "front" else 1
    if p.id == "gusset-lining":
        return -1
    if p.bone == "bag":
        if p.id.startswith("pocket"):
            return (0 if view == "front" else 3)
        return 2 if p.id in SHELL_IDS else 4
    if p.bone == "flap":
        return 0
    if p.bone == "mouthpiece":
        return 1 if view == "front" else 3
    return 1


def representation(s):
    """🗺️ One authored representation: the same solid-placed shapes in elevation, front and plan, each view painted farthest first by the rest-pose nearness of the part."""
    plist = [p for p in parts(s) if p.draw]
    fr = frames({})
    geometry = {}
    for view, near in NEARNESS.items():
        def key(k):
            q = [near(world(fr, plist[k].bone, x)) for x in part_points(plist[k])]
            return (paint_group(plist[k], view), sum(q) / len(q) + (0.0005 if plist[k].role == "texture" else 0.0), k)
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
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": "iso-10456-2007" if bid in BAG_BONES else "stand-catalogues" if bid in STAND_BONES else "tuba-catalogues"}
    w, h = 2 * ZH, 0.525
    by["bag"]["section"] = {"areaM2": r6(w * h - (w - 2 * PAD) * (h - 2 * PAD)), "secondMomentM4": float(f"{(w * h ** 3 - (w - 2 * PAD) * (h - 2 * PAD) ** 3) / 12:.4e}"), "extremeFibreM": r6(h / 2), "material": "nylon-padded", "title": T("Box section 470 x 525 mm of 20 mm padded nylon", "Kastenquerschnitt 470 x 525 mm aus 20 mm gepolstertem Nylon")}
    by["flap"]["section"] = {"areaM2": r6(0.525 * PAD), "secondMomentM4": float(f"{0.525 * PAD ** 3 / 12:.4e}"), "extremeFibreM": r6(PAD / 2), "material": "nylon-padded", "title": T("Padded panel 525 x 20 mm", "Gepolsterte Bahn 525 x 20 mm")}
    a_out = math.pi * (R_BOW_OUT ** 2 - (R_BOW_OUT - WALL) ** 2)
    a_in = math.pi * (R_IN_LOW ** 2 - (R_IN_LOW - WALL) ** 2)
    a_st = math.pi * (R_BOW_BELL ** 2 - (R_BOW_BELL - WALL) ** 2)
    i_own = math.pi / 4 * ((R_BOW_OUT ** 4 - (R_BOW_OUT - WALL) ** 4) + (R_IN_LOW ** 4 - (R_IN_LOW - WALL) ** 4) + (R_BOW_BELL ** 4 - (R_BOW_BELL - WALL) ** 4))
    by["tuba"]["section"] = {"areaM2": float(f"{a_out + a_in + a_st:.4e}"), "secondMomentM4": float(f"{i_own + a_out * Q_OUT ** 2 + a_in * Q_IN ** 2 + a_st * Q_BELL ** 2:.4e}"), "extremeFibreM": r6(Q_BELL + R_BOW_BELL), "material": "brass-lacquer", "title": T("Body cut across: outer branch 94 mm, inner branch 56 mm and stack 112 mm of 0.7 mm brass, 0.21 m apart", "Korpus im Querschnitt: Außenrohr 94 mm, Innenrohr 56 mm und Stock 112 mm aus 0,7 mm Messing, 0,21 m auseinander")}
    by["stand"]["section"] = {"areaM2": float(f"{math.pi * (0.014 ** 2 - 0.0125 ** 2):.4e}"), "secondMomentM4": float(f"{math.pi / 4 * (0.014 ** 4 - 0.0125 ** 4):.4e}"), "extremeFibreM": 0.014, "material": "steel-coated", "title": T("Column, 28 mm steel tube of 1.5 mm wall", "Säule, 28-mm-Stahlrohr mit 1,5 mm Wand")}
    rb, rbi = R_BOW_BELL, R_BOW_BELL - WALL_BELL
    by["bell"]["section"] = {"areaM2": float(f"{math.pi * (rb ** 2 - rbi ** 2):.4e}"), "secondMomentM4": float(f"{math.pi / 4 * (rb ** 4 - rbi ** 4):.4e}"), "extremeFibreM": rb, "material": "brass-lacquer", "title": T("Bell throat, 112 mm brass tube of 0.6 mm wall", "Schallstückkehle, 112-mm-Messingrohr mit 0,6 mm Wand")}


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T("Stored and closed, the whole asset rests with the bag bottom on the floor (a contact of 0.53 x 0.47 m; the empty playing stand stands beside it on its own base plate) and the tuba stands in it on its bell rim; carried, the hand round the side handle is the only support (pin) and the bag hangs turned so that its centre of mass lies under it; played, the tuba rests with its bottom bow in the cradle of the playing stand, whose base plate of 280 mm stands on the floor (contact), and is steadied by the left hand on the outer branch (pin), while the lips press 25 N against the mouthpiece rim and up to two fingers press 4 N on the lever paddles; the bag stays on the floor.", "Gelagert und geschlossen ruht das ganze Asset mit dem Taschenboden auf dem Boden (ein Kontakt von 0,53 x 0,47 m; der leere Spielständer steht daneben auf seiner eigenen Fußplatte), und die Tuba steht darin auf ihrem Schallstückrand; getragen ist die Hand um den Seitengriff das einzige Auflager (Gelenk), und die Tasche hängt so gedreht, dass ihr Schwerpunkt darunter liegt; gespielt ruht die Tuba mit dem Unterbogen in der Gabel des Spielständers, dessen Fußplatte von 280 mm auf dem Boden steht (Kontakt), und wird von der linken Hand am Außenrohr gehalten (Gelenk), während die Lippen 25 N gegen den Mundstückrand drücken und bis zu zwei Finger mit 4 N auf die Hebeldrücker drücken; die Tasche bleibt am Boden."),
        T("The solver treats the asset as one rigid body, so in the played pose the split between the floor under the bag, the hand and the floor under the stand follows its equal-stiffness assumption, not separate bodies; the same holds for the stand left on the floor while the bag is carried. Masses are thin-walled sections times length times density: branches and bows 0.7 mm and the bell 0.6 mm of brass (8530 kg/m3), slim tubing 0.6 mm, slide tubes doubled where they telescope, nickel-silver casings 1.4 mm with 160 g rotors, and 1.6 kg of bow caps, garland, braces, bearings, linkage, water keys, the folded loops of the third and fourth valve and solder that the model does not draw, placed on the outer branch; the bag 20 mm of foam between nylon and plush (75 kg/m3 together), webbing 900 kg/m3; the stand a steel base plate of 10 mm, tubes of 1.5 mm wall and a cradle of 3 mm sheet (7850 kg/m3).", "Der Löser behandelt das Asset als einen starren Körper, daher folgt in der gespielten Pose die Aufteilung zwischen dem Boden unter der Tasche, der Hand und dem Boden unter dem Ständer seiner Annahme gleicher Steifigkeit, nicht getrennten Körpern; dasselbe gilt für den am Boden bleibenden Ständer, während die Tasche getragen wird. Massen sind dünnwandige Querschnitte mal Länge mal Dichte: Rohre und Bögen 0,7 mm und das Schallstück 0,6 mm Messing (8530 kg/m3), enge Rohre 0,6 mm, Zugrohre doppelt, wo sie ineinander laufen, Neusilbergehäuse 1,4 mm mit 160 g schweren Wechseln und 1,6 kg Bogenkappen, Kranz, Stützen, Lager, Mechanik, Wasserklappen, den gefalteten Schleifen des dritten und vierten Ventils und Lot, die das Modell nicht zeichnet, am Außenrohr angesetzt; die Tasche 20 mm Schaum zwischen Nylon und Plüsch (zusammen 75 kg/m3), Gurtband 900 kg/m3; der Ständer eine Stahlfußplatte von 10 mm, Rohre mit 1,5 mm Wand und eine Gabel aus 3-mm-Blech (7850 kg/m3)."),
    ],
    "clinical": False,
}


def build(areas):
    """🏁️ Assembles and writes the document."""
    finish_rig()
    (bx, by_, bz) = bounds(P50, {})
    tubing = sum(path_length(p.geo["path"]) for p in P50 if p.kind in ("tube", "tube_w", "tube_u") and p.region in ("tuba-brass", "valve-nickel") and not p.flags and p.role == "body") + (BELL[-1][0] - BELL[0][0])
    asset = {
        "id": "used-tuba",
        "category": "objects",
        "title": T("Used Tuba", "Gebrauchte Tuba"),
        "summary": T(
            f"A second-hand B flat tuba as a used-instrument dealer or a brass band's rehearsal room offers it, cleaned, oiled and ready to play again: {H_TUBA:.2f} m high with a 420 mm bell of yellow brass, a bore of 21 mm, four rotary valves with their levers and slide crooks, the main tuning slide and the leadpipe on the front; the clear lacquer yellowed, a dent of 11 mm in the bottom bow under its nickel-silver guard, the brass bare on the bell rim it stands on, on the outer branch under the left hand and on the leadpipe; a silver-plated cup mouthpiece with its rim worn to brass. It stands on its bell in a padded black nylon gig bag of 0.53 x 0.47 x 1.0 m, open with the flap on the floor, with a side handle, two frayed shoulder straps, a re-sewn patch and a scuffed base; beside it stands its height-adjustable playing stand of black coated steel, a round base plate under a column with a cradle at 0.59 m, on which the bottom bow rests while the seated player plays; {M_TOTAL:.1f} kg together, the tuba {M_TUBA:.1f} kg, the stand {M_STAND:.1f} kg. Poses: stored open, closed, carried by the side handle, played seated resting on the stand.",
            f"Eine gebrauchte B-Tuba, wie sie ein Gebrauchtinstrumentenhandel oder der Probenraum einer Blaskapelle anbietet, gereinigt, geölt und wieder spielbereit: {H_TUBA:.2f} m hoch mit einem 420-mm-Schallstück aus Gelbmessing, 21 mm Bohrung, vier Drehventilen mit ihren Hebeln und Zugbögen, Hauptstimmzug und Mundrohr auf der Vorderseite; der Klarlack vergilbt, eine Delle von 11 mm im Unterbogen unter seiner Neusilberkappe, das Messing blank am Schallstückrand, auf dem sie steht, am Außenrohr unter der linken Hand und am Mundrohr; ein versilbertes Kesselmundstück mit bis aufs Messing abgeriebenem Rand. Sie steht auf dem Schallstück in einem gepolsterten schwarzen Nylon-Gigbag von 0,53 x 0,47 x 1,0 m, offen mit der Klappe auf dem Boden, mit Seitengriff, zwei ausgefransten Schultergurten, einem nachgenähten Flicken und aufgescheuertem Boden; daneben steht ihr höhenverstellbarer Spielständer aus schwarz beschichtetem Stahl, eine runde Fußplatte unter einer Säule mit einer Gabel auf 0,59 m, auf der der Unterbogen ruht, während der sitzende Spieler spielt; zusammen {M_TOTAL:.1f} kg, die Tuba {M_TUBA:.1f} kg, der Ständer {M_STAND:.1f} kg. Posen: offen gelagert, geschlossen, am Seitengriff getragen, im Sitzen auf dem Ständer ruhend gespielt."),
        "tags": TAGS,
        "provenance": with_source_statement({"author": "Semio staffage instrument authors (used and reclaimed completion, row 37)", "method": "handcrafted", "created": "2026-12-24", "references": REFS,
                       "notes": T(
                           f"Contrabass tuba in B flat (Hornbostel-Sachs 423.232) with four rotary valves; modelled tubing {tubing:.2f} m of the real 5.4 m, the rest inside the valves and in the folded valve loops the model merges; {H_TUBA:.2f} m from the bottom bow to the bell rim, bell 420 mm (426 mm over the bead) on its own axis 0.21 m beside the outer branch, valve casings 48 mm at 55 mm pitch, bore 21 mm, branches 56 to 112 mm with 0.7 mm walls, bell wall 0.6 mm; {M_TUBA:.2f} kg from thin-walled sections and fittings. Mouthpiece 85 mm, rim 47 mm, {MP_KG * 1000:.0f} g. Gig bag 525 x 470 x 995 mm of 20 mm padded nylon, {M_BAG:.2f} kg. Playing stand: base plate 280 mm of 10 mm steel, column 28 mm, inner tube 20 mm, cradle seat 116 mm wide at 0.588 m, {M_STAND:.2f} kg; it carries the tuba in the played pose because no player or chair is part of the asset. All dimensions are catalogue-typical values chosen by the author (authored-estimate); nothing is measured. Traces of use: the dent in the bottom bow, the lacquer worn through on the bell rim, the outer branch and the leadpipe, yellowed lacquer, dull nickel silver, worn silver at the mouthpiece rim, a re-sewn patch, a scuffed base, frayed webbing and flattened plush. Nothing that stops it from being played.",
                           f"Kontrabasstuba in B (Hornbostel-Sachs 423.232) mit vier Drehventilen; modellierte Rohrlänge {tubing:.2f} m der wirklichen 5,4 m, der Rest in den Ventilen und in den gefalteten Ventilschleifen, die das Modell zusammenfasst; {H_TUBA:.2f} m vom Unterbogen zum Schallstückrand, Schallstück 420 mm (426 mm über den Wulst) auf eigener Achse 0,21 m neben dem Außenrohr, Ventilgehäuse 48 mm bei 55 mm Teilung, Bohrung 21 mm, Rohre 56 bis 112 mm mit 0,7 mm Wand, Schallstückwand 0,6 mm; {M_TUBA:.2f} kg aus dünnwandigen Querschnitten und Beschlägen. Mundstück 85 mm, Rand 47 mm, {MP_KG * 1000:.0f} g. Gigbag 525 x 470 x 995 mm aus 20 mm gepolstertem Nylon, {M_BAG:.2f} kg. Spielständer: Fußplatte 280 mm aus 10 mm Stahl, Säule 28 mm, Innenrohr 20 mm, Gabelsitz 116 mm breit auf 0,588 m, {M_STAND:.2f} kg; er trägt die Tuba in der gespielten Pose, weil weder Spieler noch Stuhl Teil des Assets sind. Alle Maße sind katalogtypische, vom Autor gewählte Werte (authored-estimate); nichts ist gemessen. Gebrauchsspuren: die Delle im Unterbogen, der Lack an Schallstückrand, Außenrohr und Mundrohr durchgerieben, vergilbter Lack, stumpfes Neusilber, abgeriebenes Silber am Mundstückrand, ein nachgenähter Flicken, ein aufgescheuerter Boden, ausgefranstes Gurtband und plattgedrückter Plüsch. Nichts, was das Spielen verhindert.")}),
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
        "presentation": {"defaultPose": "stored", "defaultClip": "valves", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] masses { {b: round(m, 3) for b, (m, _) in MASS.items()} }")
    print(f"[DEBUG] total {M_TOTAL:.3f} tuba {M_TUBA:.3f} bag {M_BAG:.3f}; tubing {tubing:.2f} m; carry {CARRY_DEG} com {[round(c, 3) for c in CCOM]}")
    print(f"[DEBUG] bounds stored {[[round(c, 3) for c in b] for b in (bx, by_, bz)]}")
    for name, pose in (("closed", CLOSED), ("carried", {**CARRIED, "__root": {"y": CARRY_Y}}), ("played", PLAYED)):
        print(f"[DEBUG] bounds {name} {[[round(c, 3) for c in b] for b in bounds(P50, pose)]}")
    fr = frames(PLAYED)
    print(f"[DEBUG] played angles {PLAY_ANGLES} lips {[round(c, 3) for c in world(fr, 'mouthpiece', (MP_LEN, 0, 0))]} tuba {[round(c, 3) for c in fr['tuba'][0]]} bell centre {[round(c, 3) for c in world(fr, 'bell', (H_TUBA, 0, 0))]}")
    fr = frames({})
    print(f"[DEBUG] stored mouthpiece tip {[round(c, 3) for c in world(fr, 'mouthpiece', (0, 0, 0))]} rim {[round(c, 3) for c in world(fr, 'mouthpiece', (MP_LEN, 0, 0))]} bell {[round(c, 3) for c in world(fr, 'bell', (H_TUBA, 0, 0))]} valve-1 {[round(c, 3) for c in world(fr, 'valve-1', (0, 0, 0))]} lever pad {[round(c, 3) for c in world(fr, 'lever-1', (-0.05, 0, 0))]} slide {[round(c, 3) for c in world(fr, 'slide-1', (0, 0, 0))]}")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} parts {len(pl)} mass {sum(p.mass for p in pl):.3f}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
