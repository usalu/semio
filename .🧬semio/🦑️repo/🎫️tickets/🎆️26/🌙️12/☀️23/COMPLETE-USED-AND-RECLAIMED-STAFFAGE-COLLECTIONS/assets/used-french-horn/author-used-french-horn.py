"""📯️ Authoritative generator of the staffage asset `used-french-horn`: every hand-chosen number of the used F/B flat double horn, its mouthpiece, its rotor oil and cloth and its worn fixed-bell case lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-french-horn.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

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


def section_turns(path):
    """🧭️ The rotation (x, y, z, w) of every round section of a tube path of (u, w, r) points: x along the bone normal v, z along the path (central difference, one-sided at the ends), so no ring starts elsewhere than its neighbours and the skin never twists where the path runs along the bone.

    The turn about v by the heading h of the path in the (u, w) plane, after the turn [0.5, 0.5, 0.5, 0.5] that lays a section across the bone.
    """
    out = []
    for i in range(len(path)):
        p, q = path[max(0, i - 1)], path[min(len(path) - 1, i + 1)]
        h = math.atan2(-(q[1] - p[1]), q[0] - p[0]) / 2
        c, n = math.cos(h) / 2, math.sin(h) / 2
        out.append([round(c + n, 9), round(c + n, 9), round(c - n, 9), round(c - n, 9)])
    return out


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

    Kinds (bone-local metres): `box` lo/hi (u, v, w); `pv` an extrusion of a (u, w) profile along v from v0 to v1 (optional `holes`); `ru` a revolve about the bone axis u of an open (closed through the axis) or closed-loop profile (axial, radial), drawn with `outline` (default the profile closed to the axis); `tube` a loft of round sections along a path of (u, w, r) in the plane v = `v`, drawn as a `loft` shape of the same sections, so a turned horn is drawn round as it is built; `cap_v` a capsule along v at (u, w) from v0 to v1; `cap_u` a capsule along u at (v, w) from u0 to u1.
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
            s = {"kind": "loft", "sections": [{"at": [r6(a), r6(g["v"]), r6(b)], "rx": r6(r), "ry": r6(r), "rotation": q} for (a, b, r), q in zip(g["path"], section_turns(g["path"]))], "capStart": True, "capEnd": True}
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
        points = solid = None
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
        elif self.kind == "cap_v":
            points, solid = circle(g["u"], g["w"], g["r"], 12), {"kind": "extruded", "sweep": "v", "z0": r6(min(g["v0"], g["v1"])), "z1": r6(max(g["v0"], g["v1"]))}
        elif self.kind == "cap_u":
            points, solid = circle(g["v"], g["w"], g["r"], 12), {"kind": "extruded", "sweep": "u", "z0": r6(g["u0"]), "z1": r6(g["u1"])}
        elif self.kind != "tube":
            raise ValueError(self.kind)
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": True, "tone": self.tone}
        if len(self.regions) == 1:
            shape["region"] = self.region
        elif self.regions:
            shape["regions"] = self.regions
        shape["material"] = self.material
        if self.pen is not None:
            shape["penMm"] = self.pen
        if self.kind == "tube":
            shape.update({"kind": "loft", "sections": self.solid()["sections"]})
            return shape
        ring = pts(ccw(points) if self.kind != "ru" else points)
        if self.kind == "pv" and g.get("holes"):
            d = "M " + " L ".join(f"{a} {b}" for a, b in ring) + " Z " + " ".join("M " + " L ".join(f"{a} {b}" for a, b in pts(ccw(h)[::-1])) + " Z" for h in g["holes"])
            shape.update({"kind": "path", "d": d, "solid": solid})
        else:
            shape.update({"kind": "poly", "points": ring, "closed": True, "solid": solid})
        return shape


# ---------------------------------------------------------------- reference numbers (report table)
RHO_BRASS, RHO_NS, RHO_CASE, RHO_FOAM, RHO_PE, RHO_STEEL = 8530.0, 8700.0, 480.0, 45.0, 950.0, 7850.0
WALL_TUBE, WALL_LEAD, WALL_BELL = 0.00045, 0.0005, 0.0005

HL, HW, H_BASE, H_LID, SHELL = 0.315, 0.215, 0.210, 0.150, 0.006
XI, ZI = HL - SHELL, HW - SHELL
PAD_TOP = 0.022
GRIP = (-HL, 0.150, -HW - 0.028)
HINGE = (-HL, H_BASE, HW)
LID_OPEN = 105.0
HORN_AT = (-0.095, 0.226, -0.012)
CARRY_Y = 0.610
LIPS = (-0.80, 1.13)

RA, RB, RC = 0.145, 0.132, 0.1385
V_C = -0.0108
TA, TB = 0.0060, 0.0062
MDIR = (math.cos(math.radians(105)), math.sin(math.radians(105)))
TANGENT = (RA * math.cos(math.radians(195)), RA * math.sin(math.radians(195)))
S_REC, S_SHANK, MP_LEN = 0.215, 0.195, 0.065


def lead(s):
    """📏️ The point of the straight leadpipe at distance s from where it leaves the coil, in the plane of the coil."""
    return (TANGENT[0] + MDIR[0] * s, TANGENT[1] + MDIR[1] * s)


HAIRPIN = (RA * math.cos(math.radians(100)) + 0.022 * math.cos(math.radians(280)), RA * math.sin(math.radians(100)) + 0.022 * math.sin(math.radians(280)))
MS_B = (0.100, 0.078)
MS_BOW = (0.062, 0.089)
VA = -0.035
VB = (0.066, 0.024, -0.018, -0.060)
CASING_R, CASING_H = 0.019, 0.027
DECK = 0.014
SLIDE_F = (0.075, 0.040, 0.105)
SLIDE_B = (0.045, 0.024, 0.062)
SLIDE_A0 = -0.018
PIVOT_A, PIVOT_V = -0.098, 0.036
PAD_B = (0.072, 0.040, 0.016, -0.008)
LEVER_DEG = 12.0
TAIL_C, TAIL_R = (-0.020, 0.040), 0.095
BELL_B, BELL_V = -0.055, -0.048
BELL_A0, BELL_A1 = 0.115, 0.385
BELL = [(0.115, 0.0190), (0.160, 0.0225), (0.200, 0.0270), (0.240, 0.0340), (0.275, 0.0440), (0.305, 0.0580), (0.330, 0.0760), (0.350, 0.0970), (0.365, 0.1180), (0.376, 0.1370), (0.383, 0.1500), (0.385, 0.1540)]
BEAD = (0.3856, 0.1540, 0.0020)
MOUTHPIECE = [(0.0, 0.0036), (0.022, 0.0042), (0.040, 0.0060), (0.055, 0.0105), (0.062, 0.0125), (0.065, 0.0118)]
MP_KG = 0.062
MP_STORE = (0.200, 0.118)
BOTTLE = [(0.0, 0.0140), (0.002, 0.0150), (0.058, 0.0150), (0.064, 0.0100), (0.066, 0.0062)]
BOTTLE_CAP = [(0.066, 0.0066), (0.080, 0.0058), (0.086, 0.0028), (0.088, 0.0010)]
COMP_FLOOR = 0.140
ROTOR_KG, CAP_KG, LEVER_KG, FITTINGS_KG = 0.085, 0.012, 0.016, 0.28
LIP_N, LEVER_N, HAND_N = 20.0, 3.0, 6.0


def cframe(x, y, z):
    """📦️ World point of the rest pose to the frame of the case bone (origin on the handle axis at the bell-far end)."""
    return (x - GRIP[0], y - GRIP[1], z - GRIP[2])


def lframe(x, y, z):
    """🗃️ World point of the closed lid to the frame of the lid bone (origin on the hinge axis)."""
    return (x - HINGE[0], y - HINGE[1], z - HINGE[2])


def cbox(pid, lo, hi, **kw):
    """🧳️ A box part of the case bone from world corners of the rest pose."""
    return Part(pid, "case", kw.pop("material", "case-ply-tolex"), "box", {"lo": cframe(*lo), "hi": cframe(*hi)}, zrest=GRIP[2], **kw)


def lbox(pid, lo, hi, **kw):
    """🗄️ A box part of the lid bone from world corners of the closed lid."""
    return Part(pid, "lid", kw.pop("material", "case-ply-tolex"), "box", {"lo": lframe(*lo), "hi": lframe(*hi)}, **kw)


def cpoly(points):
    """🗺️ A plan polygon of world (x, z) points in the (u, w) plane of the case bone."""
    return [cframe(x, 0, z)[0::2] for x, z in points]


def lpoly(points):
    """🧭️ A plan polygon of world (x, z) points of the closed lid in the (u, w) plane of the lid bone."""
    return [lframe(x, 0, z)[0::2] for x, z in points]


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


def tube(pid, bone, path, v, material="brass-lacquer", region="horn-brass", tone=0.72, wall=WALL_TUBE, rho=RHO_BRASS, extra_kg=0.0, **kw):
    """🎺️ A tube part with its thin-wall mass."""
    m, c = tube_mass(path, wall, rho, v)
    return Part(pid, bone, material, "tube", {"path": path, "v": v}, region=region, tone=tone, mass=m + extra_kg, com=c, **kw)


NS = {"material": "nickel-silver", "region": "valve-nickel", "tone": 0.84, "rho": RHO_NS}

# ---------------------------------------------------------------- the horn, one hand-drawn list per scale
ROTOR_NAMES = ("thumb", "1", "2", "3")


def lever_outline(i, tip_half=0.003):
    """🎹️ Plan outline of lever i in its bone frame: the finger paddle, the neck over the pivot and the arm skewed to the stop arm of its rotor."""
    wt = -(VB[i] - PAD_B[i])
    pad = 0.0095 if i == 0 else 0.0075
    return [(-0.070, -pad), (-0.022, -pad), (-0.008, -0.004), (0.046, wt - tip_half), (0.046, wt + tip_half), (-0.008, 0.004), (-0.022, pad), (-0.070, pad)]


def horn_50():
    """📯️ The horn at 1:50 (smallest feature 7.5 mm): every tube, slide, rotor, lever, brace and the spun bell as its own part."""
    P = []
    straight = run([("line", lead(S_REC)), ("line", lead(0.0))], 0.0048, 0.0058)
    P.append(tube("leadpipe", "horn", straight, 0.0, wall=WALL_LEAD))
    P.append(tube("receiver", "horn", run([("line", lead(S_REC + 0.002)), ("line", lead(S_REC - 0.030))], 0.0066), 0.0, wall=0.001, **NS))
    P.append(Part("leadpipe-wear", "horn", "brass-worn", "tube", {"path": run([("line", lead(0.150)), ("line", lead(0.050))], 0.0056, 0.0059), "v": 0.0}, region="worn-brass", role="texture", tone=0.5, flags={"texture": True}))
    ring_a = run([("arc", (0, 0), RA, 195, 460, 34), ("arc", HAIRPIN, 0.022, 100, 280, 9), ("line", (0.004, MS_B[0]))], 0.0058, TA)
    P.append(tube("ring-a", "horn", ring_a, 0.0))
    P.append(tube("ring-b-bell-side", "horn", run([("arc", (0, 0), RB, -90, 90, 23)], TB), 0.0))
    P.append(tube("ring-b-lever-side", "horn", run([("arc", (0, 0), RB, 90, 270, 23)], TB), 0.0))
    P.append(tube("ring-c", "horn", run([("arc", (0, 0), RC, 200, 480, 35)], TB), V_C))
    P.append(tube("main-stock-upper", "horn", run([("line", (0.004, MS_B[0])), ("line", (0.036, MS_B[0]))], 0.0066), 0.0, wall=0.0005, **NS))
    P.append(tube("main-stock-lower", "horn", run([("line", (0.036, MS_B[1])), ("line", (-0.016, MS_B[1]))], 0.0066), 0.0, wall=0.0005, **NS))
    crook = run([("line", (0.020, MS_B[0])), ("line", (MS_BOW[0], MS_B[0])), ("arc", MS_BOW, 0.011, 90, -90, 8), ("line", (0.020, MS_B[1]))], 0.0058)
    P.append(tube("main-crook", "main-slide", rel(crook, *MS_BOW), 0.0, wall=WALL_TUBE * 2))
    P.append(tube("valve-outlet", "horn", run([("line", (VA, VB[3] - 0.0185)), ("line", (VA, -0.1215))], TB), 0.0))
    for i in range(3):
        P.append(tube(f"port-{i + 1}", "horn", run([("line", (VA, VB[i] - 0.0175)), ("line", (VA, VB[i + 1] + 0.0175))], 0.0080), 0.0, wall=0.0008, **NS))
    for i, name in enumerate(ROTOR_NAMES):
        vb, rb = f"valve-{name}", f"rotor-{name}"
        shell_kg = TAU * CASING_R * 2 * CASING_H * 0.0012 * RHO_NS
        P.append(Part(f"casing-{name}", vb, "nickel-silver", "ru", {"profile": [(-CASING_H, CASING_R), (CASING_H, CASING_R)]}, region="valve-nickel", tone=0.8, mass=shell_kg + ROTOR_KG, com=(0, 0, 0)))
        P.append(Part(f"bearing-{name}", vb, "nickel-silver", "ru", {"profile": [(CASING_H, 0.013), (CASING_H + 0.002, 0.013)]}, region="valve-nickel", role="detail", tone=0.86, mass=0.006, com=(CASING_H, 0, 0)))
        P.append(Part(f"cap-{name}", vb, "nickel-silver", "ru", {"profile": [(-CASING_H - 0.0065, 0.0060), (-CASING_H - 0.0045, 0.0165), (-CASING_H, 0.0165)]}, region="valve-nickel", role="detail", tone=0.88, mass=CAP_KG, com=(-CASING_H - 0.003, 0, 0)))
        P.append(Part(f"hub-{name}", rb, "nickel-silver", "ru", {"profile": [(0.0, 0.0060), (0.0050, 0.0060)]}, region="valve-nickel", role="detail", tone=0.9, mass=0.003, com=(0.002, 0, 0)))
        P.append(Part(f"stop-arm-{name}", rb, "nickel-silver", "box", {"lo": (0.0005, 0.0, -0.003), "hi": (0.0045, 0.017, 0.003)}, region="valve-nickel", role="detail", tone=0.9, mass=0.003, com=(0.002, 0.009, 0)))
        P.append(Part(f"lever-{name}", f"lever-{name}", "nickel-silver", "pv", {"profile": lever_outline(i), "v0": -0.002, "v1": 0.002}, region="valve-nickel", role="detail", tone=0.9, mass=LEVER_KG, com=(-0.02, 0, 0)))
    for i in range(3):
        b = VB[i + 1]
        for deck, lengths, key, lvl in (("f", SLIDE_F, "upper", DECK), ("b", SLIDE_B, "lower", -DECK)):
            ln = lengths[i]
            end = SLIDE_A0 + ln
            for j, sb in enumerate((b + 0.009, b - 0.009)):
                P.append(tube(f"stub-{deck}{i + 1}-{'ab'[j]}", "horn", run([("line", (SLIDE_A0, sb)), ("line", (SLIDE_A0 + 0.55 * ln, sb))], 0.0062), lvl, wall=0.0005, **NS))
            path = run([("line", (SLIDE_A0 + 0.25 * ln, b + 0.009)), ("line", (end, b + 0.009)), ("arc", (end, b), 0.009, 90, -90, 6), ("line", (SLIDE_A0 + 0.25 * ln, b - 0.009))], 0.0055)
            P.append(tube(f"crook-{deck}{i + 1}", f"slide-{deck}{i + 1}", rel(path, end, b), 0.0, wall=WALL_TUBE * 1.6))
    rod = run([("line", (PIVOT_A, -0.0884)), ("line", (PIVOT_A, 0.0884))], 0.0030)
    P.append(Part("lever-rod", "horn", "nickel-silver", "tube", {"path": rod, "v": PIVOT_V - 0.006}, region="valve-nickel", role="detail", tone=0.88, flags={"slender": True}, mass=0.038, com=(PIVOT_A, 0.03, 0)))
    for j, b in enumerate((0.0884, -0.0884)):
        P.append(Part(f"rod-post-{j + 1}", "horn", "nickel-silver", "cap_v", {"u": PIVOT_A, "w": -b, "v0": 0.0055, "v1": PIVOT_V - 0.006, "r": 0.0030}, region="valve-nickel", role="detail", tone=0.86, mass=0.005, com=(PIVOT_A, 0.018, -b)))
    hook_at = lead(0.0078)
    hc = (hook_at[0] + 0.0148 * MDIR[1], hook_at[1] - 0.0148 * MDIR[0])
    P.append(Part("finger-hook", "horn", "nickel-silver", "tube", {"path": run([("arc", hc, 0.009, 195, -20, 8)], 0.0022), "v": 0.0045}, region="valve-nickel", role="detail", tone=0.88, mass=0.006, com=(hc[0], 0.004, -hc[1])))
    ang = math.radians(155.4)
    P.append(Part("leadpipe-brace", "horn", "nickel-silver", "tube", {"path": run([("line", (0.137 * math.cos(ang), 0.137 * math.sin(ang))), ("line", (0.1835 * math.cos(ang), 0.1835 * math.sin(ang)))], 0.0024), "v": 0.0}, region="valve-nickel", role="detail", tone=0.86, mass=0.006, com=(0.16 * math.cos(ang), 0, -0.16 * math.sin(ang))))
    tail = run([("arc", TAIL_C, TAIL_R, 120, 270, 15), ("line", (BELL_A0 + 0.003, BELL_B))], 0.0065, 0.0190)
    P.append(tube("bell-tail", "bell", rel(tail, 0.0, BELL_B), 0.0, wall=WALL_BELL, tone=0.74))
    P.append(Part("tail-knuckle", "horn", "brass-lacquer", "cap_v", {"u": TAIL_C[0] + TAIL_R * math.cos(math.radians(120)), "w": -(TAIL_C[1] + TAIL_R * math.sin(math.radians(120))), "v0": BELL_V, "v1": V_C, "r": 0.0062}, region="horn-brass", role="detail", tone=0.7, mass=0.012, com=(-0.0675, -0.03, -0.1223)))
    P.append(Part("bell-brace", "horn", "nickel-silver", "cap_v", {"u": 0.127, "w": -BELL_B, "v0": -0.030, "v1": -0.0160, "r": 0.0030}, region="valve-nickel", role="detail", tone=0.86, mass=0.004, com=(0.127, -0.023, -BELL_B)))
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(BELL, WALL_BELL), "outline": [(BELL_A0, 0.0)] + BELL + [(BELL_A1, 0.0)]}, region="horn-brass", tone=0.78, mass=revolve_area(BELL) * WALL_BELL * RHO_BRASS, com=(0.31, 0, 0)))
    P.append(Part("bell-bead", "bell", "brass-lacquer", "ru", {"profile": torus(*BEAD, 10)}, region="horn-brass", role="detail", tone=0.8, flags={"slender": True}, mass=TAU * BEAD[1] * math.pi * BEAD[2] ** 2 * RHO_BRASS, com=(BEAD[0], 0, 0)))
    band_pts = [(0.330, 0.0760), (0.340, 0.0865), (0.350, 0.0970)]
    loop = [(a, r + 0.0008) for a, r in band_pts] + [(a, r + 0.0004) for a, r in reversed(band_pts)]
    P.append(Part("bell-wear", "bell", "brass-worn", "ru", {"profile": loop + [loop[0]], "outline": [(0.330, 0.0)] + [(a, r + 0.0008) for a, r in band_pts] + [(0.350, 0.0)]}, region="worn-brass", role="texture", tone=0.5, flags={"texture": True}))
    P.append(Part("mouthpiece", "mouthpiece", "silver-plate", "ru", {"profile": MOUTHPIECE}, region="mouthpiece", tone=0.92, mass=MP_KG, com=(0.045, 0, 0)))
    return P


def horn_100():
    """🎷️ The horn at 1:100 (15 mm): leadpipe and outer ring one tube, the two inner rings one doubled ring, caps in the casings, each slide one crook."""
    P = []
    pipe = run([("line", lead(S_REC)), ("line", lead(0.0)), ("arc", (0, 0), RA, 195, 460, 18), ("arc", HAIRPIN, 0.022, 100, 280, 4), ("line", (0.030, MS_B[0]))], 0.0052, 0.0064)
    P.append(tube("leadpipe-and-ring", "horn", pipe, 0.0, wall=WALL_LEAD, extra_kg=0.02))
    P.append(tube("coil-bell-side", "horn", run([("arc", (0, 0), 0.1335, -90, 90, 16)], 0.0090), -0.0040, wall=WALL_TUBE * 1.85))
    P.append(tube("coil-lever-side", "horn", run([("arc", (0, 0), 0.1335, 90, 270, 16)], 0.0090), -0.0040, wall=WALL_TUBE * 1.85))
    crook = run([("line", (0.030, MS_B[0])), ("line", (MS_BOW[0], MS_B[0])), ("arc", MS_BOW, 0.011, 90, -90, 4), ("line", (-0.016, MS_B[1]))], 0.0064)
    P.append(tube("main-crook", "main-slide", rel(crook, *MS_BOW), 0.0, wall=WALL_TUBE * 2.4))
    P.append(tube("valve-outlet", "horn", run([("line", (VA, VB[3] - 0.0185)), ("line", (VA, -0.1220))], 0.0066), 0.0))
    for i, name in enumerate(ROTOR_NAMES):
        prof = [(-CASING_H - 0.006, 0.0160), (-CASING_H, 0.0160), (-CASING_H, CASING_R + 0.0015), (CASING_H, CASING_R + 0.0015), (CASING_H, 0.0180), (CASING_H + 0.006, 0.0180)]
        P.append(Part(f"casing-{name}", f"valve-{name}", "nickel-silver", "ru", {"profile": prof}, region="valve-nickel", tone=0.8, mass=TAU * CASING_R * 2 * CASING_H * 0.0012 * RHO_NS + ROTOR_KG + CAP_KG + 0.012, com=(0, 0, 0)))
        wt = -(VB[i] - PAD_B[i])
        P.append(Part(f"lever-{name}", f"lever-{name}", "nickel-silver", "pv", {"profile": [(-0.070, -0.0080), (-0.010, -0.0080), (0.046, wt - 0.004), (0.046, wt + 0.004), (-0.010, 0.0080), (-0.070, 0.0080)], "v0": -0.0040, "v1": 0.0040}, region="valve-nickel", role="detail", tone=0.9, mass=LEVER_KG, com=(-0.02, 0, 0)))
    for i in range(3):
        b = VB[i + 1]
        for deck, lengths, lvl in (("f", SLIDE_F, DECK), ("b", SLIDE_B, -DECK)):
            end = SLIDE_A0 + lengths[i]
            path = run([("line", (SLIDE_A0, b + 0.009)), ("line", (end, b + 0.009)), ("arc", (end, b), 0.009, 90, -90, 3), ("line", (SLIDE_A0, b - 0.009))], 0.0062)
            P.append(tube(f"crook-{deck}{i + 1}", f"slide-{deck}{i + 1}", rel(path, end, b), 0.0, wall=WALL_TUBE * 2.2, **NS))
    tail = run([("arc", TAIL_C, TAIL_R, 120, 270, 8), ("line", (BELL_A0 + 0.003, BELL_B))], 0.0075, 0.0190)
    P.append(tube("bell-tail", "bell", rel(tail, 0.0, BELL_B), 0.0, wall=WALL_BELL, tone=0.74))
    P.append(Part("tail-knuckle", "horn", "brass-lacquer", "cap_v", {"u": -0.0660, "w": -0.1200, "v0": BELL_V, "v1": -0.0040, "r": 0.0075}, region="horn-brass", role="detail", tone=0.7, mass=0.012, com=(-0.066, -0.03, -0.12)))
    flare = [(0.115, 0.0190), (0.200, 0.0270), (0.275, 0.0440), (0.330, 0.0760), (0.365, 0.1180), (0.383, 0.1500), (0.3876, 0.1560)]
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(flare, 0.0010), "outline": [(BELL_A0, 0.0)] + flare + [(0.3876, 0.0)]}, region=["horn-brass", "worn-brass"], tone=0.78, mass=revolve_area(BELL) * WALL_BELL * RHO_BRASS + 0.105, com=(0.31, 0, 0)))
    P.append(Part("mouthpiece", "mouthpiece", "silver-plate", "ru", {"profile": [(0.0, 0.0040), (0.040, 0.0060), (0.060, 0.0125), (0.065, 0.0125)]}, region="mouthpiece", tone=0.92, mass=MP_KG, com=(0.045, 0, 0)))
    return P


def horn_200():
    """🎶️ The horn at 1:200 (30 mm): one coil ring, one valve block under one lever plate, one slide deck, the bell with its tail."""
    P = []
    P.append(tube("leadpipe", "horn", run([("line", lead(S_REC)), ("line", lead(0.010))], 0.0060), 0.0, wall=WALL_LEAD, region=["horn-brass", "worn-brass"]))
    coil_kg = 1.02
    P.append(tube("coil-bell-side", "horn", run([("arc", (0, 0), 0.1380, -90, 90, 12)], 0.0125), -0.0030, wall=0.0, extra_kg=coil_kg / 2))
    P.append(tube("coil-lever-side", "horn", run([("arc", (0, 0), 0.1380, 90, 270, 12)], 0.0125), -0.0030, wall=0.0, extra_kg=coil_kg / 2))
    P[-2].com, P[-1].com = (0.088, -0.003, 0.0), (-0.088, -0.003, 0.0)
    P.append(Part("valve-block", "horn", "nickel-silver", "box", {"lo": (VA - 0.021, -0.030, -0.087), "hi": (VA + 0.021, 0.030, 0.081)}, region="valve-nickel", tone=0.8, mass=4 * 0.165 + 0.05, com=(VA, 0, -0.003)))
    P.append(Part("lever-plate", "horn", "nickel-silver", "pv", {"profile": rect(-0.168, -0.050, -0.0820, 0.0160), "v0": 0.030, "v1": 0.038}, region="valve-nickel", tone=0.9, mass=4 * LEVER_KG + 0.06, com=(-0.11, 0.034, -0.033)))
    deck = [(-0.014, -0.036), (0.066, -0.036), (0.066, 0.006), (0.031, 0.006), (0.031, 0.048), (0.096, 0.048), (0.096, 0.072), (-0.014, 0.072)]
    P.append(Part("slide-deck", "horn", "nickel-silver", "pv", {"profile": deck, "v0": -0.0195, "v1": 0.0195}, region="valve-nickel", tone=0.84, mass=0.46, com=(0.03, 0, 0.02)))
    crook = run([("line", (-0.016, MS_B[0])), ("line", (MS_BOW[0], MS_B[0])), ("arc", MS_BOW, 0.011, 90, -90, 2), ("line", (-0.016, MS_B[1]))], 0.0066)
    P.append(tube("main-crook", "main-slide", rel(crook, *MS_BOW), 0.0, wall=WALL_TUBE * 2.4))
    tail = run([("arc", TAIL_C, TAIL_R, 150, 270, 4), ("line", (BELL_A0 + 0.003, BELL_B))], 0.0090, 0.0190)
    P.append(tube("bell-tail", "bell", rel(tail, 0.0, BELL_B), 0.0, wall=WALL_BELL, tone=0.74, extra_kg=0.03))
    P.append(Part("tail-knuckle", "horn", "brass-lacquer", "cap_v", {"u": -0.1020, "w": -0.0880, "v0": BELL_V, "v1": -0.0030, "r": 0.0090}, region="horn-brass", tone=0.7, mass=0.012, com=(-0.102, -0.03, -0.088)))
    flare = [(0.115, 0.0190), (0.240, 0.0340), (0.330, 0.0760), (0.376, 0.1370), (0.3876, 0.1560)]
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": shell_loop(flare, 0.0020), "outline": [(BELL_A0, 0.0)] + flare + [(0.3876, 0.0)]}, region="horn-brass", tone=0.78, mass=revolve_area(BELL) * WALL_BELL * RHO_BRASS + 0.105, com=(0.31, 0, 0)))
    P.append(Part("mouthpiece", "mouthpiece", "silver-plate", "ru", {"profile": [(0.0, 0.0045), (0.045, 0.0070), (0.065, 0.0125)]}, region="mouthpiece", tone=0.92, mass=MP_KG, com=(0.045, 0, 0)))
    return P


def horn_500():
    """🔔️ The horn at 1:500 (75 mm): a widened coil ring round one valve mass, the leadpipe and the filled flare of the bell on its tail."""
    P = []
    P.append(tube("leadpipe", "horn", run([("line", lead(S_REC)), ("line", lead(0.020))], 0.0075), 0.0, wall=WALL_LEAD, region=["horn-brass", "worn-brass", "mouthpiece"], tone=0.74))
    P.append(tube("coil-bell-side", "horn", run([("arc", (0, 0), 0.1320, -90, 90, 8)], 0.0190), 0.0, wall=0.0, extra_kg=0.51))
    P.append(tube("coil-lever-side", "horn", run([("arc", (0, 0), 0.1320, 90, 270, 8)], 0.0190), 0.0, wall=0.0, extra_kg=0.51))
    P[-2].com, P[-1].com = (0.084, 0.0, 0.0), (-0.084, 0.0, 0.0)
    P.append(Part("valve-mass", "horn", "nickel-silver", "box", {"lo": (-0.0900, -0.0375, -0.0900), "hi": (0.0600, 0.0375, 0.0900)}, region="valve-nickel", tone=0.82, mass=1.30, com=(-0.015, 0, 0)))
    flare = [(-0.020, 0.0190), (0.240, 0.0340), (0.330, 0.0760), (0.3876, 0.1560)]
    P.append(Part("bell", "bell", "brass-lacquer", "ru", {"profile": flare}, region="horn-brass", tone=0.78, mass=revolve_area(BELL) * WALL_BELL * RHO_BRASS + 0.23, com=(0.28, 0, 0)))
    return P


# ---------------------------------------------------------------- the case, one hand-drawn list per scale
SHELL_KW = {"material": "case-ply-tolex", "region": "case-shell", "tone": 0.12}
FOAM_KW = {"material": "foam-plush", "region": "case-lining", "tone": 0.34}
HW_KW = {"material": "nickel-steel", "region": "case-hardware", "role": "detail", "tone": 0.7}
BED_U = [(-XI, -ZI), (0.070, -ZI), (0.070, -0.160), (-0.222, -0.160), (-0.222, 0.105), (0.010, 0.105), (0.010, ZI), (-XI, ZI)]
BED_AREA = abs(area2(BED_U))
BOTTLE_AT = (0.150, COMP_FLOOR + 0.015, -0.168)
HINGE_C = cframe(0, HINGE[1], HINGE[2])


WALL_BOXES = [("wall-near", (-HL, -HW), (HL, -ZI)), ("wall-far", (-HL, ZI), (HL, HW)), ("wall-mouthpiece-end", (-HL, -ZI), (-XI, ZI)), ("wall-bell-end", (XI, -ZI), (HL, ZI))]


def drawn_walls(y0, y1):
    """🖍️ The four walls of the base as drawing-only boxes for a scale whose model is one hollow wall ring (a ring with a hole has no true side view as one shape)."""
    return [cbox(pid, (a[0], y0, a[1]), (b[0], y1, b[1]), solid3d=False, **SHELL_KW) for pid, a, b in WALL_BOXES]


def drawn_rims(y0, y1):
    """🖌️ The four rims of the lid as drawing-only boxes beside its hollow rim ring."""
    return [lbox("lid-rim" + pid[4:], (a[0], y0, a[1]), (b[0], y1, b[1]), solid3d=False, **dict(SHELL_KW, tone=0.14)) for pid, a, b in WALL_BOXES]


def case_50():
    """🧳️ The fixed-bell case at 1:50: panel by panel, the foam bed with its bell well and accessory compartment, the hardware and the traces of use."""
    P = []
    for pid, lo, hi in [("bottom", (-HL, 0.0, -HW), (HL, SHELL, HW)), ("wall-near", (-HL, SHELL, -HW), (HL, H_BASE, -ZI)), ("wall-far", (-HL, SHELL, ZI), (HL, H_BASE, HW)),
                        ("wall-mouthpiece-end", (-HL, SHELL, -ZI), (-XI, H_BASE, ZI)), ("wall-bell-end", (XI, SHELL, -ZI), (HL, H_BASE, ZI))]:
        m, c = box_mass(lo, hi, RHO_CASE)
        P.append(cbox(pid, lo, hi, flags={"sheet": True}, mass=m, com=cframe(*c), **SHELL_KW))
    m, c = box_mass((-XI, SHELL, -ZI), (XI, PAD_TOP, ZI), RHO_FOAM)
    P.append(cbox("bed-pad", (-XI, SHELL, -ZI), (XI, PAD_TOP, ZI), mass=m, com=cframe(*c), **FOAM_KW))
    bed_top = HORN_AT[1] + V_C - TB
    P.append(Part("bed-block", "case", "foam-plush", "pv", {"profile": cpoly(BED_U), "v0": PAD_TOP - GRIP[1], "v1": bed_top - GRIP[1]}, region="case-lining", tone=0.36, mass=BED_AREA * (bed_top - PAD_TOP) * RHO_FOAM, com=cframe(-0.16, 0.115, 0.0)))
    for pid, lo, hi in [("partition-long", (0.077, PAD_TOP, -0.125), (XI, bed_top, -0.118)), ("partition-short", (0.070, PAD_TOP, -0.160), (0.077, bed_top, -0.118))]:
        m, c = box_mass(lo, hi, RHO_FOAM * 3)
        P.append(cbox(pid, lo, hi, mass=m, com=cframe(*c), **FOAM_KW))
    m, c = box_mass((0.077, PAD_TOP, -ZI), (XI, COMP_FLOOR, -0.125), RHO_FOAM)
    P.append(cbox("compartment-floor", (0.070, PAD_TOP, -ZI), (XI, COMP_FLOOR, -0.125), mass=m, com=cframe(*c), **dict(FOAM_KW, tone=0.3)))
    P.append(cbox("cloth", (0.245, COMP_FLOOR, -0.203), (0.303, COMP_FLOOR + 0.012, -0.131), material="microfibre", region="case-lining", tone=0.62, mass=0.014, com=cframe(0.274, COMP_FLOOR + 0.006, -0.167)))
    for i, x in enumerate((-0.20, 0.20)):
        P.append(cbox(f"latch-{i + 1}", (x - 0.022, 0.176, -HW - 0.008), (x + 0.022, 0.222, -HW), mass=0.040, com=cframe(x, 0.2, -HW - 0.004), **dict(HW_KW, role="body")))
        P.append(Part(f"hinge-{i + 1}", "case", "nickel-steel", "cap_u", {"u0": x - 0.035 - GRIP[0], "u1": x + 0.035 - GRIP[0], "v": HINGE_C[1], "w": HINGE_C[2], "r": 0.0050}, region="case-hardware", role="detail", tone=0.7, mass=0.030, com=cframe(x, HINGE[1], HINGE[2])))
    for i, (sx, sz) in enumerate([(-1, -1), (1, -1), (-1, 1), (1, 1)]):
        lo = (min(sx * (HL + 0.002), sx * (HL - 0.030)), 0.0, min(sz * (HW + 0.002), sz * (HW - 0.030)))
        hi = (max(sx * (HL + 0.002), sx * (HL - 0.030)), 0.030, max(sz * (HW + 0.002), sz * (HW - 0.030)))
        P.append(cbox(f"corner-{i + 1}", lo, hi, mass=0.022, com=cframe(sx * (HL - 0.014), 0.015, sz * (HW - 0.014)), **HW_KW))
    for pid, lo, hi in [("valance-near", (-HL, H_BASE - 0.012, -HW - 0.001), (HL, H_BASE, -HW)), ("valance-far", (-HL, H_BASE - 0.012, HW), (HL, H_BASE, HW + 0.001))]:
        P.append(cbox(pid, lo, hi, mass=2 * HL * 0.012 * 0.001 * 2700, com=cframe(0, H_BASE - 0.006, (lo[2] + hi[2]) / 2), material="nickel-steel", region="case-hardware", role="body", tone=0.75))
    P.append(Part("handle-grip", "case", "handle-pvc", "cap_u", {"u0": HL - 0.065, "u1": HL + 0.065, "v": 0.0, "w": 0.0, "r": 0.011}, region="case-hardware", tone=0.15, mass=0.090, com=(HL, 0, 0)))
    for i, x in enumerate((-0.075, 0.055)):
        P.append(cbox(f"handle-post-{i + 1}", (x, GRIP[1] - 0.012, GRIP[2]), (x + 0.020, GRIP[1] + 0.012, -HW), material="handle-pvc", region="case-hardware", tone=0.18, mass=0.022, com=cframe(x + 0.01, GRIP[1], -HW - 0.014)))
    tex = {"role": "texture", "flags": {"texture": True}}
    P.append(cbox("tolex-tear", (0.215, 0.030, -HW - 0.0004), (0.285, 0.080, -HW), material="tolex-torn", region="case-shell", tone=0.55, **tex))
    P.append(cbox("scuffed-edge", (-0.260, 0.0, -HW - 0.0004), (0.180, 0.012, -HW), material="tolex-torn", region="case-shell", tone=0.4, **tex))
    top0 = H_BASE + H_LID - SHELL
    lid = dict(SHELL_KW, tone=0.14)
    for pid, lo, hi in [("lid-top", (-HL, top0, -HW), (HL, H_BASE + H_LID, HW)), ("lid-rim-near", (-HL, H_BASE, -HW), (HL, top0, -ZI)), ("lid-rim-far", (-HL, H_BASE, ZI), (HL, top0, HW)),
                        ("lid-rim-mouthpiece-end", (-HL, H_BASE, -ZI), (-XI, top0, ZI)), ("lid-rim-bell-end", (XI, H_BASE, -ZI), (HL, top0, ZI))]:
        m, c = box_mass(lo, hi, RHO_CASE)
        P.append(lbox(pid, lo, hi, flags={"sheet": True}, mass=m, com=lframe(*c), **lid))
    m, c = box_mass((-XI, top0 - 0.020, -ZI), (XI, top0, ZI), RHO_FOAM)
    P.append(lbox("lid-foam", (-XI, top0 - 0.020, -ZI), (XI, top0, ZI), mass=m, com=lframe(*c), **FOAM_KW))
    for i, (sx, sz) in enumerate([(-1, -1), (1, -1), (-1, 1), (1, 1)]):
        lo = (min(sx * (HL + 0.002), sx * (HL - 0.030)), H_BASE + H_LID - 0.030, min(sz * (HW + 0.002), sz * (HW - 0.030)))
        hi = (max(sx * (HL + 0.002), sx * (HL - 0.030)), H_BASE + H_LID + 0.002, max(sz * (HW + 0.002), sz * (HW - 0.030)))
        P.append(lbox(f"lid-corner-{i + 1}", lo, hi, mass=0.022, com=lframe(sx * (HL - 0.014), H_BASE + H_LID - 0.015, sz * (HW - 0.014)), **HW_KW))
    P.append(lbox("inventory-sticker", (-0.150, H_BASE + H_LID, -0.110), (-0.060, H_BASE + H_LID + 0.0004, -0.050), material="tolex-torn", region="case-shell", role="texture", tone=0.95, flags={"texture": True}))
    P.append(lbox("lid-scuff", (0.090, H_BASE + H_LID, 0.040), (0.250, H_BASE + H_LID + 0.0004, 0.150), material="tolex-torn", region="case-shell", role="texture", tone=0.35, flags={"texture": True}))
    P.append(Part("oil-bottle", "oil-bottle", "pe-bottle", "ru", {"profile": BOTTLE}, region="accessories", tone=0.88, mass=0.012 + 0.030, com=(0.03, 0, 0)))
    P.append(Part("oil-bottle-cap", "oil-bottle", "pe-bottle", "ru", {"profile": BOTTLE_CAP}, region="accessories", role="detail", tone=0.3, mass=0.003, com=(0.076, 0, 0)))
    return P


def case_100():
    """💼️ The case at 1:100: wall ring and lid rim ring as hollow extrusions, the bed as one stepped block, one latch pair, one hinge line, one handle block."""
    P = []
    ring = (4 * HL * HW - 4 * XI * ZI)
    P.append(Part("walls", "case", "case-ply-tolex", "pv", {"profile": cpoly(rect(-HL, HL, -HW, HW)), "holes": [cpoly(rect(-XI, XI, -ZI, ZI))], "v0": -GRIP[1], "v1": H_BASE - GRIP[1]}, region="case-shell", tone=0.12, mass=ring * H_BASE * RHO_CASE, com=cframe(0, H_BASE / 2, 0), draw=False))
    P += drawn_walls(0.0, H_BASE)
    for i, (sx, sz) in enumerate([(-1, -1), (1, -1), (-1, 1), (1, 1)]):
        lo = (min(sx * (HL + 0.001), sx * (HL - 0.032)), 0.0, min(sz * (HW + 0.001), sz * (HW - 0.032)))
        hi = (max(sx * (HL + 0.001), sx * (HL - 0.032)), 0.032, max(sz * (HW + 0.001), sz * (HW - 0.032)))
        P.append(cbox(f"corner-{i + 1}", lo, hi, mass=0.022, com=cframe(sx * (HL - 0.014), 0.015, sz * (HW - 0.014)), **dict(HW_KW, role="body")))
    m, c = box_mass((-HL, 0, -HW), (HL, SHELL, HW), RHO_CASE)
    P.append(cbox("bottom-and-pad", (-XI, 0.0, -ZI), (XI, 0.024, ZI), mass=m + 4 * XI * ZI * 0.016 * RHO_FOAM, com=cframe(0, 0.008, 0), **SHELL_KW))
    P.append(Part("bed-block", "case", "foam-plush", "pv", {"profile": cpoly(BED_U), "v0": 0.024 - GRIP[1], "v1": 0.2105 - GRIP[1]}, region="case-lining", tone=0.36, mass=BED_AREA * 0.187 * RHO_FOAM, com=cframe(-0.16, 0.115, 0.0)))
    m, c = box_mass((0.070, 0.024, -ZI), (XI, COMP_FLOOR, -0.118), RHO_FOAM * 1.15)
    P.append(cbox("compartment-floor", (0.070, 0.024, -ZI), (XI, COMP_FLOOR, -0.118), mass=m, com=cframe(*c), **dict(FOAM_KW, tone=0.3)))
    P.append(cbox("cloth", (0.240, COMP_FLOOR, -0.203), (0.303, COMP_FLOOR + 0.015, -0.128), material="microfibre", region="case-lining", tone=0.62, mass=0.014, com=cframe(0.27, COMP_FLOOR + 0.007, -0.165)))
    for i, x in enumerate((-0.20, 0.20)):
        P.append(cbox(f"latch-{i + 1}", (x - 0.024, 0.172, -HW - 0.010), (x + 0.024, 0.224, -HW), mass=0.040, com=cframe(x, 0.2, -HW - 0.005), **dict(HW_KW, role="body")))
    P.append(Part("hinge-line", "case", "nickel-steel", "cap_u", {"u0": 0.075, "u1": 2 * HL - 0.075, "v": HINGE_C[1], "w": HINGE_C[2], "r": 0.0080}, region="case-hardware", tone=0.7, mass=0.060 + 0.034, com=cframe(0, HINGE[1], HINGE[2])))
    P.append(cbox("handle", (-0.075, GRIP[1] - 0.013, GRIP[2] - 0.011), (0.075, GRIP[1] + 0.013, -HW), material="handle-pvc", region="case-hardware", tone=0.15, mass=0.134, com=cframe(0, GRIP[1], -HW - 0.02)))
    top0 = H_BASE + H_LID - SHELL
    P.append(Part("lid-rims", "lid", "case-ply-tolex", "pv", {"profile": lpoly(rect(-HL, HL, -HW, HW)), "holes": [lpoly(rect(-XI, XI, -ZI, ZI))], "v0": 0.0, "v1": top0 - H_BASE}, region="case-shell", tone=0.14, mass=ring * (H_LID - SHELL) * RHO_CASE, com=lframe(0, H_BASE + 0.07, 0), draw=False))
    P += drawn_rims(H_BASE, top0)
    for i, (sx, sz) in enumerate([(-1, -1), (1, -1), (-1, 1), (1, 1)]):
        lo = (min(sx * (HL + 0.001), sx * (HL - 0.032)), H_BASE + H_LID - 0.032, min(sz * (HW + 0.001), sz * (HW - 0.032)))
        hi = (max(sx * (HL + 0.001), sx * (HL - 0.032)), H_BASE + H_LID + 0.001, max(sz * (HW + 0.001), sz * (HW - 0.032)))
        P.append(lbox(f"lid-corner-{i + 1}", lo, hi, mass=0.022, com=lframe(sx * (HL - 0.014), H_BASE + H_LID - 0.015, sz * (HW - 0.014)), **dict(HW_KW, role="body")))
    m, c = box_mass((-HL, top0, -HW), (HL, H_BASE + H_LID, HW), RHO_CASE)
    P.append(lbox("lid-top", (-HL, top0, -HW), (HL, H_BASE + H_LID, HW), flags={"sheet": True}, mass=m, com=lframe(*c), **dict(SHELL_KW, tone=0.14)))
    m, c = box_mass((-XI, top0 - 0.020, -ZI), (XI, top0, ZI), RHO_FOAM)
    P.append(lbox("lid-foam", (-XI, top0 - 0.020, -ZI), (XI, top0, ZI), mass=m, com=lframe(*c), **FOAM_KW))
    P.append(Part("oil-bottle", "oil-bottle", "pe-bottle", "ru", {"profile": [(0.0, 0.0150), (0.060, 0.0150), (0.068, 0.0075), (0.088, 0.0075)]}, region="accessories", tone=0.88, mass=0.045, com=(0.03, 0, 0)))
    return P


def case_200():
    """📦️ The case at 1:200: wall ring, floor mass, the bed as two cheeks beside the horn, lid rims with their top, hinge line and handle block."""
    P = []
    ring = (4 * HL * HW - 4 * XI * ZI)
    P.append(Part("walls", "case", "case-ply-tolex", "pv", {"profile": cpoly(rect(-HL, HL, -HW, HW)), "holes": [cpoly(rect(-XI, XI, -ZI, ZI))], "v0": -GRIP[1], "v1": H_BASE - GRIP[1]}, region="case-shell", tone=0.12, mass=ring * H_BASE * RHO_CASE, com=cframe(0, H_BASE / 2, 0), draw=False))
    P += drawn_walls(0.0, H_BASE)
    m, c = box_mass((-HL, 0, -HW), (HL, SHELL, HW), RHO_CASE)
    P.append(cbox("floor-mass", (-XI, 0.0, -ZI), (XI, 0.030, ZI), mass=m + 4 * XI * ZI * 0.016 * RHO_FOAM, com=cframe(0, 0.008, 0), **SHELL_KW))
    cheek = [(-XI, -ZI), (XI, -ZI), (XI, -0.120), (0.070, -0.120), (0.070, -0.165), (-0.225, -0.165), (-0.225, 0.110), (0.010, 0.110), (0.010, ZI), (-XI, ZI)]
    P.append(Part("bed-block", "case", "foam-plush", "pv", {"profile": cpoly(cheek), "v0": 0.030 - GRIP[1], "v1": 0.2105 - GRIP[1]}, region=["case-lining", "accessories"], tone=0.36, mass=BED_AREA * 0.187 * RHO_FOAM + 0.045 + 0.014 + 0.11, com=cframe(-0.12, 0.115, 0.0)))
    P.append(Part("hinge-line", "case", "nickel-steel", "cap_u", {"u0": 0.060, "u1": 2 * HL - 0.060, "v": HINGE_C[1], "w": HINGE_C[2], "r": 0.0150}, region="case-hardware", tone=0.7, mass=0.060 + 8 * 0.022 + 0.034 + 0.080, com=cframe(0, HINGE[1], HINGE[2])))
    P.append(cbox("handle", (-0.080, GRIP[1] - 0.015, GRIP[2] - 0.011), (0.080, GRIP[1] + 0.015, -HW), material="handle-pvc", region="case-hardware", tone=0.15, mass=0.134, com=cframe(0, GRIP[1], -HW - 0.02)))
    top0 = H_BASE + H_LID - SHELL
    P.append(Part("lid-rims", "lid", "case-ply-tolex", "pv", {"profile": lpoly(rect(-HL, HL, -HW, HW)), "holes": [lpoly(rect(-XI, XI, -ZI, ZI))], "v0": 0.0, "v1": top0 - 0.024 - H_BASE}, region="case-shell", tone=0.14, mass=ring * (H_LID - SHELL) * RHO_CASE, com=lframe(0, H_BASE + 0.07, 0), draw=False))
    P += drawn_rims(H_BASE, top0 - 0.024)
    m, c = box_mass((-HL, top0, -HW), (HL, H_BASE + H_LID, HW), RHO_CASE)
    P.append(lbox("lid-top", (-HL, top0 - 0.024, -HW), (HL, H_BASE + H_LID, HW), region=["case-shell", "case-lining"], material="case-ply-tolex", tone=0.14, mass=m + 4 * XI * ZI * 0.020 * RHO_FOAM, com=lframe(*c)))
    return P


def case_500():
    """🧱️ The case at 1:500: the open tray as a wall ring over its floor sheet with the bed as one block beside the open bell well, the lid as a rim ring under a 75 mm top, the handle as one 75 mm block."""
    P = []
    ring = (4 * HL * HW - 4 * XI * ZI)
    P.append(Part("walls", "case", "case-ply-tolex", "pv", {"profile": cpoly(rect(-HL, HL, -HW, HW)), "holes": [cpoly(rect(-XI, XI, -ZI, ZI))], "v0": -GRIP[1], "v1": H_BASE - GRIP[1]}, region="case-shell", tone=0.12, mass=ring * H_BASE * RHO_CASE, com=cframe(0, H_BASE / 2, 0), draw=False))
    P += drawn_walls(0.0, H_BASE)
    P.append(cbox("floor", (-XI, 0.0, -ZI), (XI, 0.020, ZI), flags={"sheet": True}, mass=4 * HL * HW * SHELL * RHO_CASE + 4 * XI * ZI * 0.016 * RHO_FOAM, com=cframe(0, 0.008, 0), **SHELL_KW))
    P.append(cbox("bed", (-XI, 0.020, -ZI), (0.010, 0.2100, ZI), material="foam-plush", region=["case-lining", "accessories"], tone=0.36, mass=BED_AREA * 0.187 * RHO_FOAM + 0.169, com=cframe(-0.15, 0.115, 0.0)))
    P.append(cbox("handle", (-0.0375, GRIP[1] - 0.0375, GRIP[2] - 0.011), (0.0375, GRIP[1] + 0.0375, GRIP[2] + 0.064), material="handle-pvc", region="case-hardware", tone=0.15, mass=0.134 + 0.35, com=cframe(0, GRIP[1], -HW - 0.02)))
    P.append(Part("lid-rims", "lid", "case-ply-tolex", "pv", {"profile": lpoly(rect(-HL, HL, -HW, HW)), "holes": [lpoly(rect(-XI, XI, -ZI, ZI))], "v0": 0.0, "v1": 0.075}, region="case-shell", tone=0.14, mass=ring * (H_LID - SHELL) * RHO_CASE, com=lframe(0, H_BASE + 0.07, 0), draw=False))
    P += drawn_rims(H_BASE, H_BASE + 0.075)
    m, c = box_mass((-HL, H_BASE + 0.075, -HW), (HL, H_BASE + H_LID, HW), 1.0)
    P.append(lbox("lid-top", (-HL, H_BASE + 0.075, -HW), (HL, H_BASE + H_LID, HW), region=["case-shell", "case-lining"], material="case-ply-tolex", tone=0.14, mass=4 * HL * HW * SHELL * RHO_CASE + 4 * XI * ZI * 0.020 * RHO_FOAM, com=lframe(*c)))
    return P


PARTS = {50: lambda: case_50() + horn_50(), 100: lambda: case_100() + horn_100(), 200: lambda: case_200() + horn_200(), 500: lambda: case_500() + horn_500()}


def parts(s):
    """🗂️ Every part of scale 1:s; the boxes and capsules of the unrotated case bone are drawn as lateral sweeps."""
    return PARTS[s]()


# ---------------------------------------------------------------- rig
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
HC = cframe(*HORN_AT)
SHANK_IN = lead(S_SHANK)
MP_REST_LEVEL = COMP_FLOOR + 0.0125 - HORN_AT[1]
RAIL_D = (MP_STORE[0] - SHANK_IN[0], MP_REST_LEVEL, -(MP_STORE[1] - SHANK_IN[1]))
RAIL_LEN = math.sqrt(sum(c * c for c in RAIL_D))
RAIL_ANGLES = (math.degrees(math.atan2(RAIL_D[1], RAIL_D[0])), math.degrees(math.asin(RAIL_D[2] / RAIL_LEN)))
MP_ANGLES = angles(mul(transpose(rot(RAIL_ANGLES[0], RAIL_ANGLES[1], 0)), rot(0, math.degrees(math.atan2(-MDIR[1], MDIR[0])), 0)))
RIG_BONES = [
    bone("floor", None, "Floor of the dealer's shop under the case", "Boden des Händlerladens unter dem Koffer", 0, 0, 0, 0, 0, FIXED),
    bone("case", "floor", "Case body along its length on the axis of the handle grip; rolls under the hand when carried", "Kofferunterteil in Längsrichtung auf der Achse des Tragegriffs; rollt beim Tragen unter der Hand", GRIP[0], GRIP[1], GRIP[2], 0, 2 * HL, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -120, "twistMaxDeg": 0}),
    bone("lid", "case", "Lid on the hinge axis along the far edge; rests open at 105 degrees against its stay", "Deckel auf der Scharnierachse an der hinteren Kante; ruht 105 Grad offen an seinem Halter", 0, HINGE[1] - GRIP[1], HINGE[2] - GRIP[2], 0, 2 * HL, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": 0, "twistMaxDeg": LID_OPEN}, twist=-LID_OPEN),
    bone("oil-bottle", "case", "Rotor-oil bottle lying in the accessory compartment", "Ventilölflasche im Zubehörfach liegend", *cframe(*BOTTLE_AT), 0, 0, FIXED),
    bone("horn-shift", "case", "Way of the horn from its bed back to the seated player", "Weg des Horns aus seinem Bett zurück zum sitzenden Spieler", HC[0], HC[1], HC[2], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -1.0, "maxM": 0}),
    bone("horn-lift", "horn-shift", "Lift of the horn out of its bed to the player's lips", "Anheben des Horns aus seinem Bett an die Lippen des Spielers", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.0}),
    bone("horn", "horn-lift", "Horn body from the centre of its coil towards the bell, lying flat in the case with the levers up; turned on to the right thigh when played", "Hornkorpus von der Mitte der Windung zum Schallstück, flach im Koffer mit den Hebeln oben; beim Spielen auf den rechten Oberschenkel gedreht", 0, 0, 0, 0, BELL_A1, {"type": "revolute", "minDeg": -180, "maxDeg": 180, "twistMinDeg": -180, "twistMaxDeg": 180}),
    bone("bell", "horn", "Bell section on the bell axis, behind the plane of the coil: tail and spun bell", "Schallstückteil auf der Schallstückachse hinter der Windungsebene: Anstoß und gedrücktes Schallstück", 0, BELL_V, -BELL_B, 0, BELL_A1, FIXED),
    bone("mouthpiece-rail", "horn", "Way of the mouthpiece from the receiver to its place in the accessory compartment", "Weg des Mundstücks von der Mundrohrhülse an seinen Platz im Zubehörfach", SHANK_IN[0], 0, -SHANK_IN[1], RAIL_ANGLES[0], 0, FIXED, abduction=RAIL_ANGLES[1]),
    bone("mouthpiece", "mouthpiece-rail", "Mouthpiece from the tip of its shank to the rim, lying in the compartment; pushed into the receiver to play", "Mundstück von der Schaftspitze zum Rand, im Fach liegend; zum Spielen in die Hülse gesteckt", RAIL_LEN, 0, 0, MP_ANGLES[0], 0, {"type": "prismatic", "axisDeg": 0, "minM": -r6(RAIL_LEN), "maxM": 0}, abduction=MP_ANGLES[1], twist=MP_ANGLES[2]),
    bone("main-slide", "horn", "Main tuning slide crook", "Bogen des Hauptstimmzugs", MS_BOW[0], 0, -MS_BOW[1], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 0.025}),
]
for i in range(3):
    for deck, lengths, lvl, en, de in (("f", SLIDE_F, DECK, "F", "F"), ("b", SLIDE_B, -DECK, "B flat", "B")):
        RIG_BONES.append(bone(f"slide-{deck}{i + 1}", "horn", f"{en} slide of valve {i + 1}", f"{de}-Zug des {i + 1}. Ventils", SLIDE_A0 + lengths[i], lvl, -VB[i + 1], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": round(0.5 * lengths[i], 4)}))
for i, name in enumerate(ROTOR_NAMES):
    en = "thumb change valve" if i == 0 else f"valve {i}"
    de = "Daumen-Umschaltventil" if i == 0 else f"{i}. Ventil"
    RIG_BONES.append(bone(f"valve-{name}", "horn", f"Rotor casing of the {en} along its axis towards the stop arm", f"Gehäuse: {de}, entlang seiner Achse zum Anschlagflügel", VA, 0, -VB[i], 90, 0, FIXED))
    RIG_BONES.append(bone(f"rotor-{name}", f"valve-{name}", f"Rotor of the {en} with hub and stop arm, turning a quarter", f"Wechsel: {de}, mit Nabe und Anschlagflügel, dreht eine Vierteldrehung", CASING_H + 0.002, 0, 0, 0, 0, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -90, "twistMaxDeg": 0}))
    RIG_BONES.append(bone(f"lever-{name}", "horn", f"Lever of the {en} on the lever rod, pressed {LEVER_DEG:.0f} degrees", f"Hebel: {de}, auf der Hebelachse, {LEVER_DEG:.0f} Grad gedrückt", PIVOT_A, PIVOT_V, -PAD_B[i], 0, 0, {"type": "revolute", "minDeg": 0, "maxDeg": LEVER_DEG}))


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


P50 = parts(50)
P50[[p.id for p in P50].index("ring-a")].mass += FITTINGS_KG
MASS = bone_masses(P50)
M_TOTAL = sum(m for m, _ in MASS.values())
CASE_BONES = ("case", "lid", "oil-bottle")
M_CASE = MASS["case"][0] + MASS["lid"][0]
M_HORN = sum(m for b, (m, _) in MASS.items() if b not in CASE_BONES and b != "mouthpiece")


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


def closed_com():
    """🎒️ Centre of mass of the closed case with everything in it, in the case frame."""
    fr = frames({"lid": {"twistDeg": LID_OPEN}})
    o, r = fr["case"]
    m, acc = 0.0, [0.0, 0.0, 0.0]
    for b, (mb, c) in MASS.items():
        p = world(fr, b, c)
        m += mb
        acc = [acc[i] + mb * sum(r[k][i] * (p[k] - o[k]) for k in range(3)) for i in range(3)]
    return [a / m for a in acc]


CCOM = closed_com()
CARRY_TWIST = round(math.degrees(math.atan2(-CCOM[2], -CCOM[1])), 2)

# ---------------------------------------------------------------- playing position
BELL_DIR = norm([-0.22, -0.52, -0.82])
MP_AIM = norm([-0.62, 0.74, 0.25])
_dot = sum(a * b for a, b in zip(MP_AIM, BELL_DIR))
B_DIR = norm([m - _dot * u for m, u in zip(MP_AIM, BELL_DIR)])
W_DIR = [-c for c in B_DIR]
V_DIR = cross(W_DIR, BELL_DIR)
PLAY_R = [[BELL_DIR[i], V_DIR[i], W_DIR[i]] for i in range(3)]
PLAY_ANGLES = angles(PLAY_R)
RIM_AT = lead(S_SHANK + MP_LEN)
_rim = [sum(PLAY_R[i][k] * (RIM_AT[0], 0.0, -RIM_AT[1])[k] for k in range(3)) for i in range(3)]
PLAY_DX = LIPS[0] - _rim[0] - HORN_AT[0]
PLAY_DY = LIPS[1] - _rim[1] - HORN_AT[1]
PLAYED = {"horn-shift": {"dx": r6(PLAY_DX)}, "horn-lift": {"dy": r6(PLAY_DY)}, "horn": {"angleDeg": PLAY_ANGLES[0], "abductionDeg": PLAY_ANGLES[1], "twistDeg": PLAY_ANGLES[2]}, "mouthpiece": {"dx": -r6(RAIL_LEN)}}
CLOSED = {"lid": {"twistDeg": LID_OPEN}}
CARRIED = {"lid": {"twistDeg": LID_OPEN}, "case": {"twistDeg": CARRY_TWIST}}

# ---------------------------------------------------------------- anchors
ANCHORS = [
    {"id": "case-floor", "bone": "case", "x": r6(HL), "y": r6(-GRIP[1]), "z": r6(-GRIP[2]), "kind": "contact", "title": T("Bottom of the case on the shop floor", "Kofferboden auf dem Ladenboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 2 * HL, "footprintWidthM": 2 * HW, "frictionCoefficient": 0.5},
    {"id": "grip", "bone": "case", "x": r6(HL), "y": 0, "kind": "support", "title": T("Hand round the handle grip", "Hand um den Tragegriff"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.03},
    {"id": "left-hand", "bone": "horn", "x": r6(lead(0.03)[0]), "y": 0.0, "z": r6(-lead(0.03)[1]), "kind": "support", "title": T("Left hand round the leadpipe at the finger hook, fingers on the levers", "Linke Hand um das Mundrohr am Fingerhaken, Finger auf den Hebeln"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.08, "footprintWidthM": 0.03},
    {"id": "thigh", "bone": "bell", "x": 0.376, "y": -0.137, "kind": "support", "title": T("Bell rim resting on the right thigh", "Schallstückrand auf dem rechten Oberschenkel"), "support": "roller", "normalDeg": 90, "footprintLengthM": 0.06, "footprintWidthM": 0.02},
    {"id": "right-hand", "bone": "bell", "x": 0.300, "y": 0.0, "kind": "load", "title": T("Right hand in the bell throat", "Rechte Hand in der Schallstückkehle")},
    {"id": "lips", "bone": "mouthpiece", "x": MP_LEN, "y": 0.0, "kind": "load", "title": T("Lips on the mouthpiece rim", "Lippen am Mundstückrand")},
    {"id": "bell-mouth", "bone": "bell", "x": BELL_A1, "y": 0.0, "kind": "emitter", "title": T("Mouth of the bell, where the breath leaves", "Mündung des Schallstücks, wo der Atem austritt")},
]
for i, name in enumerate(ROTOR_NAMES):
    en = "Thumb on the change-valve lever" if i == 0 else f"Finger on lever {i}"
    de = "Daumen auf dem Umschalthebel" if i == 0 else f"Finger auf Hebel {i}"
    ANCHORS.append({"id": f"paddle-{name}", "bone": f"lever-{name}", "x": -0.050, "y": 0.002, "kind": "load", "title": T(en, de)})

REGIONS = ["case-shell", "case-lining", "case-hardware", "horn-brass", "valve-nickel", "worn-brass", "mouthpiece", "accessories"]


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


INSIDE = {r: 0.1 for r in ("case-lining", "horn-brass", "valve-nickel", "worn-brass", "mouthpiece", "accessories")}
PRESS_DIR = [-c for c in V_DIR]


def lever_loads():
    """👆️ The finger and thumb forces on the four lever paddles (driven by the clip tracks), pressing against the horn."""
    return [{"id": f"press-{name}", "kind": "live", "title": T("Thumb force on the change-valve lever" if i == 0 else f"Finger force on lever {i}", "Daumenkraft auf dem Umschalthebel" if i == 0 else f"Fingerkraft auf Hebel {i}"), "anchor": f"paddle-{name}", "fxN": round(LEVER_N * PRESS_DIR[0], 2), "fyN": round(LEVER_N * PRESS_DIR[1], 2), "fzN": round(LEVER_N * PRESS_DIR[2], 2), "source": "authored-estimate", "reference": "horn-catalogues"} for i, name in enumerate(ROTOR_NAMES)]


LIP_DIR = [-(MDIR[0] * BELL_DIR[i] + MDIR[1] * B_DIR[i]) for i in range(3)]
POSES = [
    {"id": "stored", "title": T("Stored open at the dealer", "Offen beim Händler gelagert"), "description": T("The case lies on the shop floor with its lid open against its stay; the horn lies flat on the foam bed with the levers up and the bell standing in its well, the mouthpiece, the rotor oil and a cloth in the accessory compartment.", "Der Koffer liegt auf dem Ladenboden, der Deckel offen an seinem Halter; das Horn liegt flach auf dem Schaumbett, die Hebel oben, das Schallstück steht in seiner Mulde, Mundstück, Ventilöl und ein Tuch im Zubehörfach."),
     "bones": {}, "ground": "authored", "contacts": ["case-floor"], "thermal": binding({}, {"case-shell": (0.12, 19)}, 0), "loads": []},
    {"id": "closed", "title": T("Case closed", "Koffer geschlossen"), "description": T("The lid is shut over the horn and its accessories and the two latches are closed; the case lies on the floor as in the depot.", "Der Deckel ist über Horn und Zubehör geschlossen, die zwei Schlösser sind zu; der Koffer liegt wie im Lager auf dem Boden."),
     "bones": CLOSED, "ground": "authored", "contacts": ["case-floor"], "thermal": binding(INSIDE, {"case-shell": (0.12, 19)}, 0), "loads": []},
    {"id": "carried", "title": T("Carried by the handle", "Am Griff getragen"), "description": T(f"The closed case hangs from the hand round its handle at 0.76 m, rolled {abs(CARRY_TWIST):.0f} degrees on to its long side so that its centre of mass lies under the grip; the horn stays in its bed.", f"Der geschlossene Koffer hängt an der Hand um seinen Griff auf 0,76 m, um {abs(CARRY_TWIST):.0f} Grad auf die Längsseite gerollt, so dass sein Schwerpunkt unter dem Griff liegt; das Horn bleibt in seinem Bett."),
     "bones": CARRIED, "root": {"y": CARRY_Y}, "ground": "authored", "contacts": ["grip"], "thermal": binding(INSIDE, {"case-hardware": (0.06, 32)}, 0), "loads": []},
    {"id": "played", "title": T("Played seated", "Im Sitzen gespielt"), "description": T("The horn is taken out of the open case and played by a player seated behind it: the mouthpiece in the receiver at the lips at 1.13 m, the coil turned down to the right with the bell rim on the right thigh and the bell opening backwards to the right, the left hand round the leadpipe with the little finger in the hook and the fingers on the levers, the right hand in the bell throat; the player's warm moist breath leaves at the bell.", "Das Horn ist aus dem offenen Koffer genommen und wird von einem dahinter sitzenden Spieler gespielt: das Mundstück in der Hülse an den Lippen auf 1,13 m, die Windung nach rechts unten gedreht, der Schallstückrand auf dem rechten Oberschenkel, die Stürze nach hinten rechts offen, die linke Hand um das Mundrohr mit dem kleinen Finger im Haken und den Fingern auf den Hebeln, die rechte Hand in der Schallstückkehle; der warme, feuchte Atem des Spielers tritt am Schallstück aus."),
     "bones": PLAYED, "ground": "authored", "contacts": ["case-floor", "left-hand", "thigh"],
     "thermal": binding({}, {"case-shell": (0.12, 19), "worn-brass": (0.5, 33), "horn-brass": (0.05, 33), "valve-nickel": (0.05, 33), "mouthpiece": (0.15, 35)}, 1),
     "loads": [{"id": "lip-pressure", "kind": "live", "title": T("Mouthpiece pressure of the lips, 20 N along the leadpipe", "Mundstückdruck der Lippen, 20 N entlang des Mundrohrs"), "anchor": "lips", "fxN": round(LIP_N * LIP_DIR[0], 2), "fyN": round(LIP_N * LIP_DIR[1], 2), "fzN": round(LIP_N * LIP_DIR[2], 2), "source": "authored-estimate", "reference": "barbenel-1988"},
               {"id": "hand-in-bell", "kind": "live", "title": T("Weight of the right hand cupped in the bell, 6 N", "Gewicht der rechten Hand in der Stürze, 6 N"), "anchor": "right-hand", "fxN": 0, "fyN": -HAND_N, "source": "authored-estimate", "reference": "din-33402-2"}] + lever_loads()},
]

NOTES = [("c", ()), ("d", (1,)), ("e", ()), ("f", (1,)), ("g", ()), ("a", (1, 2)), ("b", (2,)), ("c2", (0,))]
NOTE_S = 0.5


def valve_state(pressed):
    """🎼️ Lever and rotor offsets of one fingering (0 is the thumb change valve)."""
    b = {}
    for i, name in enumerate(ROTOR_NAMES):
        b[f"lever-{name}"] = {"angleDeg": LEVER_DEG if i in pressed else 0.0}
        b[f"rotor-{name}"] = {"twistDeg": -90.0 if i in pressed else 0.0}
    return b


def valve_clip():
    """🎵️ A written C major scale on the F horn in 4 s: each fingering is reached in 60 ms and held; the last note changes to the B flat horn with the thumb."""
    keys, tracks = [], {i: [] for i in range(4)}
    prev = ()
    for n, (_, pressed) in enumerate(NOTES):
        t = n * NOTE_S
        keys.append({"t": r6(t), "pose": "played", "ease": "linear", "bones": valve_state(prev)})
        keys.append({"t": r6(t + 0.06), "pose": "played", "ease": "step", "bones": valve_state(pressed)})
        for i in range(4):
            tracks[i] += [{"t": r6(t), "v": 1.0 if i in prev else 0.0}, {"t": r6(t + 0.06), "v": 1.0 if i in pressed else 0.0}]
        prev = pressed
    keys.append({"t": 4.0, "pose": "played", "ease": "linear", "bones": valve_state(())})
    for i in range(4):
        tracks[i].append({"t": 4.0, "v": 0.0})
    names = {"c": ("C", "C"), "d": ("D", "D"), "e": ("E", "E"), "f": ("F", "F"), "g": ("G", "G"), "a": ("A", "A"), "b": ("B", "H"), "c2": ("high C", "hohes C")}
    return {"id": "valves", "title": T("Valve cycle: a C major scale", "Ventilspiel: eine C-Dur-Tonleiter"), "description": T("Eight notes of the written C major scale in 4 s, each fingering pressed in 60 ms and held: the pressed lever tips 12 degrees towards the horn and its rotor turns a quarter; open, 1, open, 1, open, 1+2, 2, and the high C on the B flat horn with the thumb valve; the finger forces of 3 N follow the levers.", "Acht Töne der notierten C-Dur-Tonleiter in 4 s, jeder Griff in 60 ms gedrückt und gehalten: der gedrückte Hebel kippt 12 Grad zum Horn und sein Wechsel dreht eine Vierteldrehung; leer, 1, leer, 1, leer, 1+2, 2 und das hohe C auf dem B-Horn mit dem Daumenventil; die Fingerkräfte von 3 N folgen den Hebeln."),
            "durationS": 4.0, "fps": 30, "loop": True, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": a, "fromS": 0, "toS": 4.0} for a in ("case-floor", "left-hand", "thigh")],
            "phases": [{"id": f"note-{nid}", "fromS": r6(n * NOTE_S), "toS": r6((n + 1) * NOTE_S), "title": T(f"Note {names[nid][0]}", f"Ton {names[nid][1]}")} for n, (nid, _) in enumerate(NOTES)],
            "events": [{"t": r6(n * NOTE_S), "kind": "load-on", "title": T(f"Fingering for {names[nid][0]}", f"Griff für {names[nid][1]}"), "target": f"press-{ROTOR_NAMES[pressed[0]]}"} for n, (nid, pressed) in enumerate(NOTES) if pressed],
            "tracks": [{"target": f"load:press-{ROTOR_NAMES[i]}", "ease": "step", "keys": tracks[i]} for i in range(4)]}


CLIPS = [
    {"id": "carry", "title": T("Close and carry away", "Schließen und wegtragen"), "description": T(f"The lid is shut in 1.2 s, the hand takes the handle, lifts the case and lets it roll {abs(CARRY_TWIST):.0f} degrees on to its long side until it hangs under the grip at 0.76 m.", f"Der Deckel wird in 1,2 s geschlossen, die Hand fasst den Griff, hebt den Koffer und lässt ihn um {abs(CARRY_TWIST):.0f} Grad auf die Längsseite rollen, bis er auf 0,76 m unter dem Griff hängt."),
     "durationS": 4.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.2, "pose": "closed", "ease": "linear"}, {"t": 1.6, "pose": "closed", "ease": "smooth"}, {"t": 3.2, "pose": "carried", "ease": "smooth"}, {"t": 4.0, "pose": "carried", "ease": "smooth"}],
     "contacts": [{"anchor": "case-floor", "fromS": 0, "toS": 1.7}, {"anchor": "grip", "fromS": 1.5, "toS": 4.0}],
     "phases": [{"id": "close", "fromS": 0, "toS": 1.2, "title": T("Closing the lid", "Deckel schließen")}, {"id": "grip", "fromS": 1.2, "toS": 1.6, "title": T("Taking the handle", "Griff fassen")}, {"id": "lift", "fromS": 1.6, "toS": 3.2, "title": T("Lifting", "Anheben")}, {"id": "carry", "fromS": 3.2, "toS": 4.0, "title": T("Carrying", "Tragen")}],
     "events": [{"t": 1.5, "kind": "contact-on", "title": T("Hand takes the handle", "Hand fasst den Griff"), "target": "grip"}, {"t": 1.7, "kind": "contact-off", "title": T("Case leaves the floor", "Koffer verlässt den Boden"), "target": "case-floor"}],
     "tracks": []},
    valve_clip(),
]

# ---------------------------------------------------------------- references, materials, tags
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46, 553-590; English: Baines, A., Wachsmann, K. P. (1961). Classification of Musical Instruments. Galpin Society Journal 14, 3-29 (horn with valves 423.232: lip-vibrated aerophone, chromatic by valves, narrow predominantly conical bore)."},
    {"id": "baines-1976", "citation": "Baines, A. (1976). Brass Instruments: Their History and Development. Faber and Faber, London, chapter 8 (the valve horn: the German double horn in F and B flat with four rotary valves and a thumb change valve, wraps, bell and mouthpiece)."},
    {"id": "campbell-gilbert-myers-2021", "citation": "Campbell, M., Gilbert, J., Myers, A. (2021). The Science of Brass Instruments. ASA Press / Springer, Cham, chapters 2, 6 and 9 (horn in F about 3.7 m and in B flat about 2.8 m of tubing, valve bore about 12 mm, bell about 305 to 310 mm; rotary valves; blowing pressures and air flows of the player; the hand in the bell)."},
    {"id": "fletcher-rossing-1998", "citation": "Fletcher, N. H., Rossing, T. D. (1998). The Physics of Musical Instruments, 2nd ed. Springer, New York, chapter 14 (lip-driven brass instruments, horn profiles, the funnel mouthpiece)."},
    {"id": "barbenel-1988", "citation": "Barbenel, J. C., Kenny, P., Davies, J. B. (1988). Mouthpiece forces produced while playing the trumpet. Journal of Biomechanics 21(5), 417-424 (force of a brass mouthpiece on the lips rising with pitch and loudness, from a few newtons to several tens of newtons; taken at its lower range for the horn)."},
    {"id": "horn-catalogues", "citation": "Catalogue data of standard F/B flat double horns for students and orchestras and of their fixed-bell cases as music shops, school and orchestra depots and used-instrument dealers list them, including the Markneukirchen and Mainz workshop patterns as types, never as brands (bell 305 to 310 mm, bore 11.9 to 12.1 mm, four rotary valves with string or ball-joint linkage, 2.3 to 2.7 kg, about 0.56 to 0.60 m long over the bell without mouthpiece; funnel mouthpiece about 65 mm with a rim of about 24 to 25 mm, about 60 g; shaped plywood case with tolex cover and foam bed about 0.60 to 0.64 m by 0.42 to 0.44 m by 0.33 to 0.36 m, 4 to 5 kg) (authored-estimate)."},
    {"id": "cda-c26000", "citation": "Copper Development Association (2019). C26000 Cartridge Brass 70 %: physical and mechanical properties (density 8.53 g/cm3, thermal conductivity 120 W/(m K), specific heat 375 J/(kg K), modulus of elasticity 110 GPa); C75200 nickel silver 65-18 (density 8.73 g/cm3, thermal conductivity 33 W/(m K))."},
    {"id": "wood-handbook-2010", "citation": "Forest Products Laboratory (2010). Wood Handbook - Wood as an Engineering Material, General Technical Report FPL-GTR-190. USDA Forest Service, Madison WI (density, stiffness and thermal properties of plywood)."},
    {"id": "iso-10456-2007", "citation": "EN ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (thermal conductivity and specific heat of plywood, PVC, polyethylene and polyurethane foam and textiles)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed. Wiley, table A.11 (emissivities: polished and oxidised brass, lacquered metal, polished and tarnished silver, nickel, PVC, textiles)."},
    {"id": "din-33402-2", "citation": "DIN 33402-2:2020 Ergonomics - Human body dimensions - Part 2: Values (seated: seat height about 0.45 m, thigh clearance about 0.15 m, eye height above the seat about 0.74 to 0.79 m, hence lips at about 1.13 m; knuckle height of the hanging arm about 0.76 m; mass of a hand about 0.6 % of the body)."},
    {"id": "ashrae-2021", "citation": "ASHRAE (2021). Handbook - Fundamentals, chapter 9 Thermal Comfort (exhaled air near 34 degC and close to saturation; skin temperature of the hands about 33 degC)."},
]


def mat(mid, en, de, eps, alpha, rho, k, cp, e=None, f=None, src="literature", ref="incropera-2018"):
    """🧪️ One material."""
    m = {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        m["elasticModulusPa"] = e
    if f:
        m["strengthPa"] = f
    m.update({"source": src, "reference": ref})
    return m


MATERIALS = [
    mat("case-ply-tolex", "Poplar plywood 5 mm under black PVC tolex 1 mm, scuffed matt", "Pappelsperrholz 5 mm unter schwarzem PVC-Tolex 1 mm, matt verschrammt", 0.92, 0.9, RHO_CASE, 0.15, 1500, 6.0e9, 3.0e7, "authored-estimate", "wood-handbook-2010"),
    mat("tolex-torn", "Torn or scuffed tolex with the plywood showing, and an aged paper inventory sticker", "Eingerissenes oder verschrammtes Tolex mit sichtbarem Sperrholz und ein gealterter Inventaraufkleber aus Papier", 0.9, 0.6, RHO_CASE, 0.15, 1500, None, None, "authored-estimate", "wood-handbook-2010"),
    mat("foam-plush", "Polyurethane foam bed under blue velour, the pile flattened where the horn lay", "Polyurethan-Schaumbett unter blauem Velours, der Flor plattgedrückt, wo das Horn lag", 0.9, 0.7, RHO_FOAM, 0.04, 1400, None, None, "literature", "iso-10456-2007"),
    mat("nickel-steel", "Nickel-plated steel hardware, dulled and rust-spotted", "Vernickelte Stahlbeschläge, stumpf und rostfleckig", 0.2, 0.45, RHO_STEEL, 50, 460, 2.0e11, 3.5e8, "authored-estimate", "incropera-2018"),
    mat("handle-pvc", "PVC-sheathed steel handle, worn shiny on the grip", "PVC-ummantelter Stahlgriff, am Griff blankgegriffen", 0.9, 0.85, 1400, 0.2, 1200, 3.0e9, 4.0e7, "authored-estimate", "iso-10456-2007"),
    mat("brass-lacquer", "Yellow brass CuZn30 under clear lacquer, yellowed and hazed with age", "Messing CuZn30 unter Klarlack, mit dem Alter vergilbt und eingetrübt", 0.6, 0.4, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "cda-c26000"),
    mat("brass-worn", "Bare brass where the lacquer is worn off by the hands and the thigh, tarnished brown", "Blankes Messing, wo Hände und Oberschenkel den Lack abgerieben haben, braun angelaufen", 0.3, 0.55, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
    mat("nickel-silver", "Nickel silver CuNi18Zn20 of rotor casings, slides, levers and ferrules, tarnished", "Neusilber CuNi18Zn20 der Ventilgehäuse, Züge, Hebel und Zwingen, angelaufen", 0.15, 0.45, RHO_NS, 33, 380, 1.25e11, 4.0e8, "literature", "cda-c26000"),
    mat("silver-plate", "Silver-plated brass mouthpiece, the plating worn through at the rim", "Versilbertes Messing-Mundstück, die Versilberung am Rand durchgerieben", 0.06, 0.25, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "incropera-2018"),
    mat("pe-bottle", "Polyethylene rotor-oil bottle, half full", "Polyethylen-Ventilölflasche, halb voll", 0.9, 0.5, RHO_PE, 0.4, 1900, 1.0e9, 2.0e7, "literature", "iso-10456-2007"),
    mat("microfibre", "Folded microfibre polishing cloth, grey with tarnish", "Gefaltetes Mikrofaser-Poliertuch, grau vom Anlaufen", 0.9, 0.6, 300, 0.05, 1300, None, None, "authored-estimate", "iso-10456-2007"),
]

TAG_TITLES = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"horn": ("horn", "Horn"), "french-horn": ("French horn", "Waldhorn"), "double-horn": ("double horn", "Doppelhorn"), "rotary-valves": ("rotary valves", "Drehventile"), "worn-lacquer": ("worn lacquer", "abgegriffener Lack")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "brass", "horn", "french-horn", "double-horn", "rotary-valves", "aerophone", "lip-reed", "mouthpiece", "valve-oil", "instrument-case", "hard-case", "tolex", "plywood", "foam", "lacquered-brass", "worn-lacquer", "nickel-silver", "silver-plated", "orchestra", "seated", "student-instrument", "passive"]
TAGS = [{"id": t, "title": TAG_TITLES[t] if t in TAG_TITLES else T(*NEW_TAGS[t])} for t in TAG_IDS]

# ---------------------------------------------------------------- thermal
REGION_TITLES = {
    "case-shell": ("Case shell: tolex-covered plywood base and lid", "Kofferschale: tolexbezogenes Sperrholz von Unterteil und Deckel", "case-ply-tolex", "vertical-plate", 0.43),
    "case-lining": ("Foam bed with the bell well, lid foam, compartment and the cloth lying in it", "Schaumbett mit der Schallstückmulde, Deckelschaum, Fach und das darin liegende Tuch", "foam-plush", "horizontal-plate-up", 0.40),
    "case-hardware": ("Latches, hinges, corners, edge strips and handle", "Schlösser, Scharniere, Ecken, Kantenleisten und Griff", "nickel-steel", "vertical-plate", 0.04),
    "horn-brass": ("Lacquered brass of the horn: leadpipe, coil, bell tail and the bell inside and out", "Lackiertes Messing des Horns: Mundrohr, Windung, Anstoß und Schallstück innen und außen", "brass-lacquer", "cylinder", 0.012),
    "valve-nickel": ("Nickel silver of the rotor casings, valve slides, levers and ferrules", "Neusilber der Ventilgehäuse, Ventilzüge, Hebel und Zwingen", "nickel-silver", "cylinder", 0.012),
    "worn-brass": ("Bare worn brass of the leadpipe under the left hand and of the bell where it rests on the thigh", "Blankgegriffenes Messing des Mundrohrs unter der linken Hand und des Schallstücks, wo es auf dem Oberschenkel liegt", "brass-worn", "cylinder", 0.03),
    "mouthpiece": ("Silver-plated funnel mouthpiece", "Versilbertes Trichtermundstück", "silver-plate", "cylinder", 0.02),
    "accessories": ("Rotor-oil bottle", "Ventilölflasche", "pe-bottle", "cylinder", 0.03),
}
LAYER = {"case-shell": (SHELL, RHO_CASE, 1500, "wood-handbook-2010"), "case-lining": (0.020, RHO_FOAM, 1400, "iso-10456-2007"), "case-hardware": (0.001, RHO_STEEL, 460, "incropera-2018"),
         "horn-brass": (WALL_TUBE, RHO_BRASS, 375, "cda-c26000"), "valve-nickel": (0.0008, RHO_NS, 380, "cda-c26000"), "worn-brass": (WALL_LEAD, RHO_BRASS, 375, "cda-c26000"), "mouthpiece": (0.003, RHO_BRASS, 375, "cda-c26000"), "accessories": (0.0015, RHO_PE, 1900, "iso-10456-2007")}
BREATH_R = 0.070


def thermal_model(areas):
    """🌡️ The passive thermal model with the breath stream of the player."""
    regions = []
    for rid in REGIONS:
        en, de, material, geometry, lc = REGION_TITLES[rid]
        t, rho, cp, ref = LAYER[rid]
        reg = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, 1.0), 4), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.5,
               "layers": [], "heatCapacityJM2K": round(t * rho * cp), "source": "authored-estimate", "reference": ref}
        if rid in ("case-shell", "horn-brass"):
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    return {
        "environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions,
        "emitters": [{"id": "breath-bell", "kind": "vent", "title": T("Warm moist breath of the player leaving at the bell past the right hand", "Warmer, feuchter Atem des Spielers, der am Schallstück an der rechten Hand vorbei austritt"), "anchor": "bell-mouth", "directionDeg": 0, "diameterM": 2 * BREATH_R, "volumeFlowM3S": 0.00025, "temperatureRiseK": 4, "vapourKgPerKg": 0.018, "region": "horn-brass", "source": "authored-estimate", "reference": "campbell-gilbert-myers-2021"}],
        "assumptions": [
            T("The horn, its mouthpiece and its case are acoustic and passive: the horn brass and the case shell each state their nameplate as 0 W passive. All regions are inert surfaces in a shop at 21 degC without sun; the bell counts its inside, which the room air, the hand and the breath reach, the tubes only their outside, the open case its foam bed, the well and the lid foam.", "Horn, Mundstück und Koffer sind akustisch und passiv: Hornmessing und Kofferschale nennen ihr Typenschild als 0 W passiv. Alle Regionen sind träge Flächen in einem Laden bei 21 °C ohne Sonne; das Schallstück zählt seine Innenseite, die Raumluft, Hand und Atem erreichen, die Rohre nur ihre Außenseite, der offene Koffer sein Schaumbett, die Mulde und den Deckelschaum."),
            T("Played: the breath of the player (about 0.25 l/s at a mezzo-forte, exhaled near 34 degC and saturated, cooled to about 25 degC after 3.7 m of brass, where part of its vapour has condensed as the water the player empties from the slides) leaves at the bell as a stream 4 K above the room; the left hand covers about half of the worn leadpipe brass at 33 degC, hands and thigh 5 % of the lacquered brass and of the nickel silver, the lips 15 % of the mouthpiece at 35 degC. Aged surfaces: yellowed clear lacquer on brass emits about 0.6, the bare tarnished brass under the hands 0.3 instead of 0.05 to 0.1 when polished, tarnished nickel silver 0.15, the worn silver plating 0.06, scuffed PVC tolex 0.92.", "Gespielt: der Atem des Spielers (etwa 0,25 l/s im Mezzoforte, nahe 34 °C und gesättigt ausgeatmet, nach 3,7 m Messing auf etwa 25 °C abgekühlt, wobei ein Teil des Dampfs als das Wasser kondensiert ist, das der Spieler aus den Zügen leert) tritt am Schallstück als Strom 4 K über der Raumluft aus; die linke Hand bedeckt etwa die Hälfte des abgegriffenen Mundrohrmessings bei 33 °C, Hände und Oberschenkel 5 % des lackierten Messings und des Neusilbers, die Lippen 15 % des Mundstücks bei 35 °C. Gealterte Oberflächen: vergilbter Klarlack auf Messing strahlt etwa 0,6, das blanke angelaufene Messing unter den Händen 0,3 statt 0,05 bis 0,1 poliert, angelaufenes Neusilber 0,15, die abgeriebene Versilberung 0,06, verschrammtes PVC-Tolex 0,92."),
        ],
    }


# ---------------------------------------------------------------- volumes
def tex_box(sid, bone_id, material, region, size, at):
    """🩹️ A thermal-only texture patch for a region a coarse scale cannot show as a body of its own."""
    return {"id": sid, "kind": "box", "bone": bone_id, "material": material, "role": "texture", "tone": 0.5, "size": [r6(c) for c in size], "transform": {"translation": [r6(c) for c in at]}, "texture": True, "region": region}


def breath_outlet(depth):
    """💨️ The breath outlet: a disc across the bell throat where the stream leaves past the hand, tagged for the emitter."""
    return {"id": "th-breath-bell", "kind": "revolve", "bone": "bell", "material": "brass-lacquer", "role": "detail", "tone": 0.2, "region": "horn-brass", "tags": ["emitter", "breath-bell"], "profile": [[r6(0.345 - depth), BREATH_R], [0.345, BREATH_R]], "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}


def thermal_list(plist, s):
    """♨️ The thermal list: references to the body solids of every region, the patches of the regions a coarse scale merges, and the breath outlet in the bell."""
    out = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in plist if p.solid3d and p.region and not (p.flags.get("texture") and p.region != "worn-brass")]
    mid = lead(0.10)
    if s == 100:
        out.append(tex_box("th-leadpipe-wear", "horn", "brass-worn", "worn-brass", (0.012, 0.0006, 0.100), (mid[0], 0.0066, -mid[1])))
        sleeve = [(0.330, 0.0790), (0.346, 0.0982), (0.346, 0.0972), (0.330, 0.0780), (0.330, 0.0790)]
        out.append({"id": "th-bell-wear", "kind": "revolve", "bone": "bell", "material": "brass-worn", "role": "texture", "tone": 0.5, "profile": pts(sleeve), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0], "texture": True, "region": "worn-brass"})
    if s == 200:
        out.append(tex_box("th-bell-wear", "bell", "brass-worn", "worn-brass", (0.050, 0.0006, 0.090), (0.328, -0.0790, 0.0)))
    if s == 500:
        out.append(tex_box("th-bell-wear", "bell", "brass-worn", "worn-brass", (0.075, 0.0010, 0.090), (0.300, -0.0600, 0.0)))
        out.append(tex_box("th-mouthpiece", "horn", "silver-plate", "mouthpiece", (0.026, 0.0010, 0.065), (lead(0.2)[0], 0.0085, -lead(0.2)[1])))
    if s >= 200:
        out.append(tex_box("th-bottle", "oil-bottle", "pe-bottle", "accessories", (0.088, 0.0010, 0.030), (0.044, 0.016, 0.0)))
    out.append(breath_outlet(0.0075 if s == 50 else FEATURE[s]))
    return out


STRUCT_MEMBERS = {50: {"bottom": "case", "wall-near": "case", "wall-far": "case", "wall-mouthpiece-end": "case", "wall-bell-end": "case", "lid-top": "lid", "lid-rim-near": "lid", "lid-rim-far": "lid", "lid-rim-mouthpiece-end": "lid", "lid-rim-bell-end": "lid",
                       "leadpipe": "horn", "ring-a": "horn", "ring-b-bell-side": "horn", "ring-b-lever-side": "horn", "ring-c": "horn", "tail-knuckle": "horn", "bell-tail": "bell", "bell": "bell",
                       "valve-outlet": "horn", "port-1": "horn", "port-2": "horn", "port-3": "horn", "casing-thumb": "horn", "casing-1": "horn", "casing-2": "horn", "casing-3": "horn", "main-stock-lower": "horn"},
                  100: {"walls": "case", "bottom-and-pad": "case", "lid-rims": "lid", "lid-top": "lid", "leadpipe-and-ring": "horn", "coil-bell-side": "horn", "coil-lever-side": "horn", "tail-knuckle": "horn", "bell-tail": "bell", "bell": "bell", "valve-outlet": "horn", "casing-thumb": "horn", "casing-1": "horn", "casing-2": "horn", "casing-3": "horn"},
                  200: {"walls": "case", "floor-mass": "case", "lid-rims": "lid", "lid-top": "lid", "leadpipe": "horn", "coil-bell-side": "horn", "coil-lever-side": "horn", "tail-knuckle": "horn", "bell-tail": "bell", "bell": "bell", "valve-block": "horn"},
                  500: {"walls": "case", "floor": "case", "lid-rims": "lid", "lid-top": "lid", "leadpipe": "horn", "coil-bell-side": "horn", "coil-lever-side": "horn", "valve-mass": "horn"}}
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def marker(sid, bone_id, at, r, member, part, material="brass-lacquer"):
    """📌️ A joint or mass marker of the structure list."""
    return {"id": sid, "kind": "ellipsoid", "bone": bone_id, "material": material, "role": "detail", "tone": 0.25, "radii": [r6(r)] * 3, "transform": {"translation": [r6(c) for c in at]}, "member": member, "part": part}


def structure_list(plist, s):
    """🏗️ The structure list: the case shell and lid as box members, the leadpipe, the coil and the bell on its tail as the tube frame of the horn; joints along the hinge, at the grip and at the valve cluster that braces the coil; mass marks at the centres of mass."""
    f = FEATURE[s]
    out = [{"id": f"st-{p.id}", "of": p.id, "member": STRUCT_MEMBERS[s][p.id], "part": "member"} for p in plist if p.id in STRUCT_MEMBERS[s]]
    if s == 500:
        out.append({"id": "st-bell-axis", "kind": "capsule", "bone": "bell", "material": "brass-lacquer", "role": "body", "tone": 0.3, "p0": [0.02, 0.0, 0.0], "p1": [0.33, 0.0, 0.0], "r0": 0.019, "r1": 0.0375, "member": "bell", "part": "member"})
    jr = max(f, 0.008)
    out.append({"id": "joint-hinge", "kind": "capsule", "bone": "case", "material": "nickel-steel", "role": "detail", "tone": 0.25, "p0": [0.10, r6(HINGE_C[1]), r6(HINGE_C[2])], "p1": [r6(2 * HL - 0.10), r6(HINGE_C[1]), r6(HINGE_C[2])], "r0": r6(jr), "r1": r6(jr), "member": "case", "part": "joint"})
    out.append({"id": "joint-grip", "kind": "capsule", "bone": "case", "material": "handle-pvc", "role": "detail", "tone": 0.25, "p0": [r6(HL), 0.0, 0.0], "p1": [r6(HL), 0.0, 0.030], "r0": r6(max(jr, 0.012)), "r1": r6(max(jr, 0.012)), "member": "case", "part": "joint"})
    out.append(marker("joint-valves", "horn", (VA, 0.0, -0.003), max(jr * 1.4, 0.015), "horn", "joint", "nickel-silver"))
    rr = f * 0.6
    fr = frames({})
    for b, bones in (("case", ("case", "oil-bottle")), ("lid", ("lid",)), ("horn", tuple(x for x in MASS if x not in CASE_BONES and x not in ("bell", "mouthpiece"))), ("bell", ("bell",))):
        out.append(marker(f"mass-{b}", b, com_in(bones, b), rr, b, "mass", "brass-lacquer" if b in ("horn", "bell") else "case-ply-tolex"))
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature: the case panel by panel from 6 mm tolex-covered plywood (declared sheets): bottom, four walls, lid top and four lid rims; the foam pad, the U-shaped foam bed that carries the coil and leaves the bell well and the hollow under the valves free, the two partitions and the raised floor of the accessory compartment, 20 mm of lid foam; two latches, two hinges, eight corners, two edge strips, the PVC handle on two posts; torn tolex, the scuffed bottom edge, an inventory sticker and a lid scuff as texture sheets 0.4 mm proud. The horn lies flat with the levers up: the tapered leadpipe with its receiver, the outer ring with the hairpin into the main tuning slide, the two halves of the F ring and the B flat ring one tube lower, the main slide crook on its bone, four rotor casings with bearing plate and domed cap on their own axes, hub and stop arm on each rotor, four levers with paddle and skewed arm on the lever rod with its two posts, the finger hook, three F slides above and three B flat slides below with their stockings and crooks, three ports and the outlet into the coil, the bell tail growing from 13 to 38 mm round the valves behind the coil plane with its knuckle and brace, and the bell as a 0.5 mm closed-loop shell of 308 mm with its rim bead; the bare worn brass of the leadpipe and of the bell where it lies on the thigh as texture sleeves; the mouthpiece and the oil bottle with its cap lie in the compartment beside the cloth.", "Körper für das Merkmal von 7,5 mm: der Koffer Platte für Platte aus 6-mm-Sperrholz mit Tolexbezug (deklarierte Platten): Boden, vier Wände, Deckelplatte und vier Deckelränder; die Schaumauflage, das U-förmige Schaumbett, das die Windung trägt und die Schallstückmulde und den Hohlraum unter den Ventilen frei lässt, die zwei Trennwände und der erhöhte Boden des Zubehörfachs, 20 mm Deckelschaum; zwei Schlösser, zwei Scharniere, acht Ecken, zwei Kantenleisten, der PVC-Griff auf zwei Stegen; eingerissenes Tolex, die verschrammte Bodenkante, ein Inventaraufkleber und eine Deckelschramme als 0,4 mm aufliegende Texturblätter. Das Horn liegt flach mit den Hebeln oben: das konische Mundrohr mit seiner Hülse, der äußere Ring mit der Haarnadel in den Hauptstimmzug, die zwei Hälften des F-Rings und der B-Ring ein Rohr tiefer, der Hauptzugbogen an seinem Knochen, vier Ventilgehäuse mit Lagerplatte und gewölbtem Deckel auf ihren eigenen Achsen, Nabe und Anschlagflügel an jedem Wechsel, vier Hebel mit Drücker und schrägem Arm auf der Hebelachse mit ihren zwei Stützen, der Fingerhaken, drei F-Züge oben und drei B-Züge unten mit ihren Hülsen und Bögen, drei Durchgänge und der Auslass in die Windung, der Anstoß, der hinter der Windungsebene von 13 auf 38 mm um die Ventile wächst, mit Stutzen und Stütze, und das Schallstück als 0,5 mm starke geschlossene Schale von 308 mm mit seinem Randwulst; das blankgegriffene Messing des Mundrohrs und des Schallstücks, wo es auf dem Oberschenkel liegt, als Texturhülsen; Mundstück und Ölflasche mit Kappe liegen im Fach neben dem Tuch."),
        T("Thermal: references to the body solids of eight regions (case shell, lining, hardware, lacquered brass, nickel silver, worn brass, mouthpiece, accessories) and the breath outlet as a disc across the bell throat tagged for the emitter. Structure: the shell and lid panels as box members, the leadpipe, the three coil rings, the tail with its knuckle and the bell as the tube frame of the horn; joints along the hinge, at the grip and at the valve cluster that braces the coil, mass marks at the centres of mass of case, lid, horn and bell.", "Thermik: Verweise auf die Körper von acht Regionen (Kofferschale, Auskleidung, Beschläge, lackiertes Messing, Neusilber, abgegriffenes Messing, Mundstück, Zubehör) und der Atemauslass als Scheibe quer in der Schallstückkehle, für den Emitter markiert. Tragwerk: Schalen- und Deckelplatten als Kastenstäbe, Mundrohr, die drei Windungsringe, Anstoß mit Stutzen und Schallstück als Rohrtragwerk des Horns; Gelenke entlang des Scharniers, am Griff und am Ventilstock, der die Windung aussteift, Massemarken in den Schwerpunkten von Koffer, Deckel, Horn und Schallstück."),
    ],
    100: [
        T("Body for the 15 mm feature, drawn at true size where the drawing is (feature rule C13): the base walls one extrusion with its hollow over a 24 mm floor of plywood and pad, the bed one block, the compartment one raised floor with the cloth, the lid rims one extrusion under the top sheet and the lid foam; one latch pair, one hinge line that takes the corners in, the handle one block. The horn: leadpipe, outer ring and hairpin one tapered tube, the F and B flat rings one doubled ring of 18 mm, the four casings with bearing and cap in one stepped profile, four simpler levers reaching the casings, each of the six valve slides one crook with its stockings, the main slide crook, the outlet, the tail of nine sections with a 15 mm knuckle, the bell with the bead in its rim and a 1 mm wall, the mouthpiece as four points, the bottle as four points.", "Körper für das Merkmal von 15 mm, in wahrer Größe, wo die Zeichnung es ist (Merkmalsregel C13): die Wände des Unterteils eine Extrusion mit ihrem Hohlraum über einem 24-mm-Boden aus Sperrholz und Auflage, das Bett ein Block, das Fach ein erhöhter Boden mit dem Tuch, die Deckelränder eine Extrusion unter Deckelplatte und Deckelschaum; ein Schlosspaar, eine Scharnierlinie, die die Ecken aufnimmt, der Griff ein Block. Das Horn: Mundrohr, äußerer Ring und Haarnadel ein konisches Rohr, F- und B-Ring ein verdoppelter Ring von 18 mm, die vier Gehäuse mit Lager und Deckel in einem gestuften Profil, vier einfachere Hebel bis an die Gehäuse, jeder der sechs Ventilzüge ein Bogen samt Hülsen, der Hauptzugbogen, der Auslass, der Anstoß aus neun Schnitten mit einem 15-mm-Stutzen, das Schallstück mit dem Wulst im Rand und 1 mm Wand, das Mundstück als vier Punkte, die Flasche als vier Punkte."),
        T("Thermal: the body solids by reference; the worn brass is two thermal patches on the leadpipe and under the bell. Structure follows the body; joints and mass marks are 15 mm.", "Thermik: die Körper per Verweis; das abgegriffene Messing ist zwei thermische Flecken am Mundrohr und unter dem Schallstück. Das Tragwerk folgt dem Körper; Gelenke und Massemarken messen 15 mm."),
    ],
    200: [
        T("Body for the 30 mm feature: case walls and lid rims as hollow extrusions, plywood bottom and pad one 30 mm floor mass, the bed with the compartment one block that keeps the bell well and the hollow under the valves, the lid top with its foam one 30 mm slab, one hinge line, the handle one block. The horn: the straight leadpipe at its true 12 mm, the whole coil one ring of 25 mm, the four valves one block of 42 by 60 by 168 mm under one lever plate, the six valve slides one stepped deck of 39 mm, the main slide crook at true size, the tail of five sections with its knuckle, the bell with a 2 mm wall, the mouthpiece three points.", "Körper für das Merkmal von 30 mm: Kofferwände und Deckelränder als hohle Extrusionen, Sperrholzboden und Auflage eine Bodenmasse von 30 mm, das Bett mit dem Fach ein Block, der die Schallstückmulde und den Hohlraum unter den Ventilen behält, die Deckelplatte mit ihrem Schaum eine Platte von 30 mm, eine Scharnierlinie, der Griff ein Block. Das Horn: das gerade Mundrohr in seinen wahren 12 mm, die ganze Windung ein Ring von 25 mm, die vier Ventile ein Block von 42 mal 60 mal 168 mm unter einer Hebelplatte, die sechs Ventilzüge ein gestuftes Deck von 39 mm, der Hauptzugbogen in wahrer Größe, der Anstoß aus fünf Schnitten mit seinem Stutzen, das Schallstück mit 2 mm Wand, das Mundstück drei Punkte."),
        T("Thermal: the body solids by reference, the worn brass and the oil bottle as thermal patches. Structure follows the body; joints and mass marks are 30 mm.", "Thermik: die Körper per Verweis, das abgegriffene Messing und die Ölflasche als thermische Flecken. Das Tragwerk folgt dem Körper; Gelenke und Massemarken messen 30 mm."),
    ],
    500: [
        T("Body for the 75 mm feature, the model already minimal: the open case is one filled tray of 630 by 430 by 210 mm, the lid one block of 150 mm leaning open, the handle one 75 mm block with its outer face in place; the horn is the leadpipe widened from 12 to 15 mm, the coil as one ring widened from 25 to 38 mm so that its hollow stays open, the valves, levers and slides as one mass of 150 by 75 by 180 mm in it, and the tail with the bell as one filled flare of 308 mm on its true axis behind the coil. Mouthpiece, oil bottle, cloth, latches, hinge and main slide are below the feature and left out.", "Körper für das Merkmal von 75 mm, das Modell bereits minimal: der offene Koffer ist eine gefüllte Schale von 630 mal 430 mal 210 mm, der Deckel ein offen angelehnter Block von 150 mm, der Griff ein 75-mm-Block mit der Außenfläche am Ort; das Horn ist das von 12 auf 15 mm verbreiterte Mundrohr, die Windung als ein von 25 auf 38 mm verbreiterter Ring, damit ihre Öffnung offen bleibt, Ventile, Hebel und Züge als eine Masse von 150 mal 75 mal 180 mm darin und Anstoß mit Schallstück als ein gefüllter Trichter von 308 mm auf seiner wahren Achse hinter der Windung. Mundstück, Ölflasche, Tuch, Schlösser, Scharnier und Hauptzug liegen unter dem Merkmal und entfallen."),
        T("Thermal: the body solids by reference; lining, worn brass, mouthpiece and oil bottle as thermal patches in place. Structure: tray and lid as 75 mm rings, the handle, the leadpipe and the coil as members, the bell as a rod on its axis; joints and mass marks are 75 mm.", "Thermik: die Körper per Verweis; Auskleidung, abgegriffenes Messing, Mundstück und Ölflasche als thermische Flecken am Ort. Tragwerk: Schale und Deckel als 75-mm-Ringe, Griff, Mundrohr und Windung als Stäbe, das Schallstück als Stab auf seiner Achse; Gelenke und Massemarken messen 75 mm."),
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
        "silhouette": T("The open fixed-bell case as the dealer shows it: the 0.63 x 0.43 m base on the floor with its lid standing open at 105 degrees behind it; in it the horn lies flat on the foam bed, the coil of three tubes round the four rotary valves with the levers up, the leadpipe leaving to the near corner and the 308 mm bell standing in its well at the far end, half of it above the rim. Every part is drawn as the solid it is (extrusions, tubes and revolves placed with the bones), so the horn turned on to the thigh, the closing lid and the rolled case read right in all three views.", "Der offene Hornkoffer, wie ihn der Händler zeigt: das Unterteil 0,63 x 0,43 m auf dem Boden, dahinter der um 105 Grad offenstehende Deckel; darin liegt das Horn flach auf dem Schaumbett, die Windung aus drei Rohren um die vier Drehventile mit den Hebeln oben, das Mundrohr zur vorderen Ecke hin und das 308-mm-Schallstück in seiner Mulde am hinteren Ende, zur Hälfte über dem Rand. Jedes Teil ist als der Körper gezeichnet, der es ist (Extrusionen, Rohre und Rotationskörper mit den Knochen platziert), so dass das auf den Oberschenkel gedrehte Horn, der sich schließende Deckel und der gerollte Koffer in allen drei Ansichten stimmen."),
        "retained": T("Base panels, pad, bed, partitions, compartment floor, cloth, latches, hinges, corners, edge strips, handle; lid panels, lid foam and corners; torn tolex, scuffed edge, sticker and lid scuff; the whole horn with receiver, leadpipe, three rings, hairpin, main slide, four casings with bearings, caps, hubs and stop arms, four levers on their rod and posts, finger hook, six valve slides with stockings, ports, outlet, braces, tail, knuckle, bell and bead; the worn bands; mouthpiece; oil bottle with cap.", "Platten des Unterteils, Auflage, Bett, Trennwände, Fachboden, Tuch, Schlösser, Scharniere, Ecken, Kantenleisten, Griff; Deckelplatten, Deckelschaum und Ecken; eingerissenes Tolex, verschrammte Kante, Aufkleber und Deckelschramme; das ganze Horn mit Hülse, Mundrohr, drei Ringen, Haarnadel, Hauptzug, vier Gehäusen mit Lagern, Deckeln, Naben und Anschlagflügeln, vier Hebeln auf Achse und Stützen, Fingerhaken, sechs Ventilzügen mit Hülsen, Durchgängen, Auslass, Stützen, Anstoß, Stutzen, Schallstück und Wulst; die abgegriffenen Bänder; Mundstück; Ölflasche mit Kappe."),
        "merged": T("The string or ball-joint linkage is the skewed lever arm that ends over the stop arm; the F extension and the B flat branch are one ring each; the thumb lever lies on the lever rod with the finger levers.", "Die Schnur- oder Kugelgelenkmechanik ist der schräge Hebelarm, der über dem Anschlagflügel endet; F-Verlängerung und B-Zweig sind je ein Ring; der Daumenhebel liegt mit den Fingerhebeln auf der Hebelachse."),
        "omitted": T("The rotors inside the casings, springs, corks and bumpers, the F tuning slide, water keys and the bore of the mouthpiece, which no view sees or which are under 7.5 mm.", "Die Wechsel in den Gehäusen, Federn, Korken und Anschläge, der F-Stimmzug, Wasserklappen und die Bohrung des Mundstücks, die keine Ansicht sieht oder die unter 7,5 mm liegen."),
        "thinElements": T("The 6 mm shell panels are drawn at their true thickness; tubes of 11 to 13 mm, levers 4 mm, lever rod 6 mm, braces 5 mm, finger hook 4.4 mm and the bell bead 4 mm at true size; wear and stickers are 0.1 mm texture outlines.", "Die 6-mm-Schalenplatten sind in wahrer Dicke gezeichnet; Rohre von 11 bis 13 mm, Hebel 4 mm, Hebelachse 6 mm, Stützen 5 mm, Fingerhaken 4,4 mm und der Schallstückwulst 4 mm in wahrer Größe; Abrieb und Aufkleber sind Texturumrisse von 0,1 mm."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.25 mm, detail 0.18 mm, texture 0.1 mm, ground 0.35 mm; black tolex dark, the blue foam middle, lacquered brass light, nickel silver and the silver mouthpiece lightest.", "Körperstift 0,25 mm, Detail 0,18 mm, Textur 0,1 mm, Boden 0,35 mm; schwarzes Tolex dunkel, der blaue Schaum mittel, lackiertes Messing hell, Neusilber und das Silbermundstück am hellsten."),
        "overlays": T("Eight regions: case shell, lining, hardware, lacquered brass, nickel silver, worn brass, mouthpiece and accessories; each drawn shape names its region.", "Acht Regionen: Kofferschale, Auskleidung, Beschläge, lackiertes Messing, Neusilber, abgegriffenes Messing, Mundstück und Zubehör; jede gezeichnete Form nennt ihre Region."),
    },
    100: {
        "silhouette": T("The open case with its lid and the horn lying in it, drawn anew for 1:100: the coil as a slim outer tube round one doubled ring, four valve drums under four levers, six slide crooks, the bell in its well.", "Der offene Koffer mit Deckel und dem darin liegenden Horn, für 1:100 neu gezeichnet: die Windung als schlankes Außenrohr um einen verdoppelten Ring, vier Ventiltrommeln unter vier Hebeln, sechs Zugbögen, das Schallstück in seiner Mulde."),
        "retained": T("Base walls, floor, bed, compartment floor, cloth, latches, hinge line, handle; lid rims, top and foam; leadpipe with outer ring, doubled ring, main slide, casings, levers, valve slides, outlet, tail, knuckle, bell, mouthpiece, bottle.", "Wände, Boden, Bett, Fachboden, Tuch, Schlösser, Scharnierlinie, Griff; Deckelränder, Deckelplatte und Schaum; Mundrohr mit äußerem Ring, verdoppelter Ring, Hauptzug, Gehäuse, Hebel, Ventilzüge, Auslass, Anstoß, Stutzen, Schallstück, Mundstück, Flasche."),
        "merged": T("Panels into hollow extrusions, the F and B flat rings into one, bearing and cap into the casing profiles, stockings into the crooks, the bead into the bell rim, corners into the hinge line and walls.", "Platten zu hohlen Extrusionen, F- und B-Ring zu einem, Lager und Deckel in die Gehäuseprofile, Hülsen in die Bögen, der Wulst in den Schallstückrand, Ecken in Scharnierlinie und Wände."),
        "omitted": T("Edge strips, partitions, ports, stop arms, lever rod, finger hook, braces and all texture.", "Kantenleisten, Trennwände, Durchgänge, Anschlagflügel, Hebelachse, Fingerhaken, Stützen und alle Texturen."),
        "thinElements": T("Shell 6 mm, tubes 12 to 18 mm and levers at true size through the 0.2 mm pen.", "Schale 6 mm, Rohre 12 bis 18 mm und Hebel in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.2 mm, detail 0.15 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Detail 0,15 mm, Boden 0,25 mm."),
        "overlays": T("The same eight regions; the bell carries the worn brass with the lacquered brass.", "Dieselben acht Regionen; das Schallstück trägt das abgegriffene Messing mit dem lackierten."),
    },
    200: {
        "silhouette": T("A box with its lid open and a horn lying in it: the coil as one ring, a valve block under a lever plate, a slide deck, the leadpipe to the corner and the bell on its tail in the well.", "Ein Kasten mit offenem Deckel und einem darin liegenden Horn: die Windung als ein Ring, ein Ventilblock unter einer Hebelplatte, ein Zugdeck, das Mundrohr zur Ecke und das Schallstück an seinem Anstoß in der Mulde."),
        "retained": T("Walls, floor mass, bed, hinge line, handle, lid rims and top; leadpipe, coil ring, valve block, lever plate, slide deck, main slide, tail, knuckle, bell, mouthpiece.", "Wände, Bodenmasse, Bett, Scharnierlinie, Griff, Deckelränder und Deckelplatte; Mundrohr, Windungsring, Ventilblock, Hebelplatte, Zugdeck, Hauptzug, Anstoß, Stutzen, Schallstück, Mundstück."),
        "merged": T("The three rings into one, the four valves into one block, the levers into one plate, the six slides into one deck, bed and compartment into one block, lid top and foam into one slab.", "Die drei Ringe zu einem, die vier Ventile zu einem Block, die Hebel zu einer Platte, die sechs Züge zu einem Deck, Bett und Fach zu einem Block, Deckelplatte und Schaum zu einer Platte."),
        "omitted": T("Latches, the oil bottle, the cloth, the outlet, the hairpin and all detail and texture.", "Schlösser, die Ölflasche, das Tuch, der Auslass, die Haarnadel und alle Details und Texturen."),
        "thinElements": T("Shell, leadpipe and main slide at true size through the 0.2 mm pen.", "Schale, Mundrohr und Hauptzug in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.2 mm, detail 0.15 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Detail 0,15 mm, Boden 0,25 mm."),
        "overlays": T("The leadpipe carries the worn brass with the lacquered brass, the bed the accessories with the lining.", "Das Mundrohr trägt das abgegriffene Messing mit dem lackierten, das Bett das Zubehör mit der Auskleidung."),
    },
    500: {
        "silhouette": T("A tray of 1.3 mm by 0.9 mm with its lid standing behind it and in it the sign of a horn: a ring with a filled centre, a stroke to the corner and the round flare of the bell beside it, half above the rim.", "Eine Schale von 1,3 mm mal 0,9 mm mit dem dahinter stehenden Deckel und darin das Zeichen eines Horns: ein Ring mit gefüllter Mitte, ein Strich zur Ecke und daneben der runde Trichter des Schallstücks, zur Hälfte über dem Rand."),
        "retained": T("Tray, handle, lid, leadpipe, coil ring, valve mass and bell.", "Schale, Griff, Deckel, Mundrohr, Windungsring, Ventilmasse und Schallstück."),
        "merged": T("Walls, floor and bed are one filled tray; lid rims, top and foam one lid block; valves, levers and slides one mass; tail and bell one flare.", "Wände, Boden und Bett sind eine gefüllte Schale; Deckelränder, Deckelplatte und Schaum ein Deckelblock; Ventile, Hebel und Züge eine Masse; Anstoß und Schallstück ein Trichter."),
        "omitted": T("The hollow of the tray, latches, hinge, oil bottle, cloth, mouthpiece, main slide and knuckle.", "Die Höhlung der Schale, Schlösser, Scharnier, Ölflasche, Tuch, Mundstück, Hauptzug und Stutzen."),
        "thinElements": T("Widened for the print: the leadpipe from 12 to 15 mm, the coil ring from 25 to 38 mm, the handle to a 75 mm block; the body pen of 0.2 mm carries them to the 0.2 mm print feature.", "Für den Druck verbreitert: das Mundrohr von 12 auf 15 mm, der Windungsring von 25 auf 38 mm, der Griff zu einem 75-mm-Block; der Körperstift von 0,2 mm trägt sie auf das Druckmerkmal von 0,2 mm."),
        "hatching": T("None.", "Keine."),
        "styles": T("Tray 0.12, handle 0.15, lid 0.14, brass 0.72 to 0.78, nickel silver 0.82; one body pen of 0.2 mm.", "Schale 0,12, Griff 0,15, Deckel 0,14, Messing 0,72 bis 0,78, Neusilber 0,82; ein Körperstift von 0,2 mm."),
        "overlays": T("The tray carries shell, lining and accessories, the handle the hardware, the leadpipe the brass with the worn brass and the mouthpiece.", "Die Schale trägt Schale, Auskleidung und Zubehör, der Griff die Beschläge, das Mundrohr das Messing mit dem abgegriffenen Messing und dem Mundstück."),
    },
}
INTERIOR = {"bottom", "bed-pad", "bed-block", "partition-long", "partition-short", "compartment-floor", "cloth", "bottom-and-pad", "floor-mass", "floor", "bed"}
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}


def paint_group(p, view):
    """🎨️ Paint group of a part in a view: the case shell is painted over what lies in it where it stands in front of it, the bed under the contents in plan, the open lid behind them in elevation."""
    if p.bone == "lid" and p.role == "texture":
        return -1
    if view == "elevation":
        if p.bone == "lid":
            return 0
        if p.bone != "case":
            return 1
        if p.id in INTERIOR:
            return 0
        return 4 if p.region == "case-hardware" else 3
    if p.bone == "case":
        return 0 if (view == "plan" and p.id in INTERIOR) else 2
    if p.bone == "lid":
        return 0 if view == "front" else 2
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
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": "wood-handbook-2010" if bid in ("case", "lid") else "horn-catalogues"}
    w, h = 2 * HW, H_BASE
    by["case"]["section"] = {"areaM2": r6(w * h - (w - 2 * SHELL) * (h - SHELL)), "secondMomentM4": float(f"{(w * h ** 3 - (w - 2 * SHELL) * (h - SHELL) ** 3) / 12:.4e}"), "extremeFibreM": r6(h / 2), "material": "case-ply-tolex", "title": T("Open box section 430 x 210 mm of 6 mm plywood", "Offener Kastenquerschnitt 430 x 210 mm aus 6-mm-Sperrholz")}
    h = H_LID
    by["lid"]["section"] = {"areaM2": r6(w * h - (w - 2 * SHELL) * (h - SHELL)), "secondMomentM4": float(f"{(w * h ** 3 - (w - 2 * SHELL) * (h - SHELL) ** 3) / 12:.4e}"), "extremeFibreM": r6(h / 2), "material": "case-ply-tolex", "title": T("Tray section 430 x 150 mm of 6 mm plywood", "Schalenquerschnitt 430 x 150 mm aus 6-mm-Sperrholz")}
    ro, ri = TA, TA - WALL_TUBE
    a1 = math.pi * (ro ** 2 - ri ** 2)
    by["horn"]["section"] = {"areaM2": float(f"{6 * a1:.4e}"), "secondMomentM4": float(f"{6 * math.pi / 4 * (ro ** 4 - ri ** 4) + 4 * a1 * RB ** 2:.4e}"), "extremeFibreM": r6(RA + TA), "material": "brass-lacquer", "title": T("Coil cut across: six 12 mm brass tubes of 0.45 mm wall, three on each side 0.27 m apart", "Windung im Querschnitt: sechs 12-mm-Messingrohre mit 0,45 mm Wand, je drei auf jeder Seite im Abstand von 0,27 m")}
    rb, rbi = 0.019, 0.019 - WALL_BELL
    by["bell"]["section"] = {"areaM2": float(f"{math.pi * (rb ** 2 - rbi ** 2):.4e}"), "secondMomentM4": float(f"{math.pi / 4 * (rb ** 4 - rbi ** 4):.4e}"), "extremeFibreM": rb, "material": "brass-lacquer", "title": T("Bell throat, 38 mm brass tube of 0.5 mm wall", "Schallstückkehle, 38-mm-Messingrohr mit 0,5 mm Wand")}


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T("Stored and closed, the whole asset rests with the case bottom on the floor (one contact of 0.63 x 0.43 m); carried, the hand round the handle is the only support (pin) and the case hangs rolled so that its centre of mass lies under it; played, the horn is held by the left hand round the leadpipe at the finger hook (pin) and rests with the bell rim on the right thigh (roller), while the lips press 20 N against the mouthpiece rim along the leadpipe, the right hand lies with 6 N in the bell throat and up to three fingers and the thumb press 3 N on the lever paddles; the case stays on the floor.", "Gelagert und geschlossen ruht das ganze Asset mit dem Kofferboden auf dem Boden (ein Kontakt von 0,63 x 0,43 m); getragen ist die Hand um den Griff das einzige Auflager (Gelenk), und der Koffer hängt so gerollt, dass sein Schwerpunkt darunter liegt; gespielt hält die linke Hand das Horn am Mundrohr beim Fingerhaken (Gelenk), und es ruht mit dem Schallstückrand auf dem rechten Oberschenkel (Rollenlager), während die Lippen 20 N entlang des Mundrohrs gegen den Mundstückrand drücken, die rechte Hand mit 6 N in der Schallstückkehle liegt und bis zu drei Finger und der Daumen mit 3 N auf die Hebeldrücker drücken; der Koffer bleibt am Boden."),
        T("The solver treats the asset as one rigid body, so in the played pose the split between the floor under the case, the hand and the thigh follows its equal-stiffness assumption, not two separate bodies. Masses are thin-walled sections times length times density: tubes 0.45 mm and the leadpipe 0.5 mm of brass (8530 kg/m3), slide tubes doubled where they telescope, the bell and its tail 0.5 mm, nickel-silver casings 1.2 mm with 85 g rotors, and 0.28 kg of ferrules, braces, bearings, the F tuning slide and solder that the model does not draw, placed on the outer ring; the case 6 mm plywood with tolex (480 kg/m3), foam 45 kg/m3, sheet-metal hardware.", "Der Löser behandelt das Asset als einen starren Körper, daher folgt in der gespielten Pose die Aufteilung zwischen dem Boden unter dem Koffer, der Hand und dem Oberschenkel seiner Annahme gleicher Steifigkeit, nicht zwei getrennten Körpern. Massen sind dünnwandige Querschnitte mal Länge mal Dichte: Rohre 0,45 mm und das Mundrohr 0,5 mm Messing (8530 kg/m3), Zugrohre doppelt, wo sie ineinander laufen, Schallstück und Anstoß 0,5 mm, Neusilbergehäuse 1,2 mm mit 85 g schweren Wechseln und 0,28 kg Zwingen, Stützen, Lager, F-Stimmzug und Lot, die das Modell nicht zeichnet, auf dem äußeren Ring angesetzt; der Koffer 6-mm-Sperrholz mit Tolex (480 kg/m3), Schaum 45 kg/m3, Blechbeschläge."),
    ],
    "clinical": False,
}


def build(areas):
    """🏁️ Assembles and writes the document."""
    finish_rig()
    (bx, by_, bz) = bounds(P50, {})
    tubing = sum(path_length(p.geo["path"]) for p in P50 if p.kind == "tube" and p.region in ("horn-brass", "valve-nickel") and not p.flags and p.id not in ("lever-rod", "finger-hook", "leadpipe-brace", "receiver"))
    asset = {
        "id": "used-french-horn",
        "category": "objects",
        "title": T("Used French Horn", "Gebrauchtes Waldhorn"),
        "summary": T(
            f"A second-hand F/B flat double horn as a used-instrument dealer or the depot of a music school or orchestra offers it, cleaned, oiled and ready to play again: a coil of 0.30 m round four rotary valves with their levers, six valve slides in two decks, a tapered leadpipe and a 308 mm bell of yellow brass, 0.59 m long over the bell; the clear lacquer yellowed and worn through to tarnished brass on the leadpipe under the left hand and on the bell where it rests on the thigh, the nickel silver of the valves dull; a silver-plated funnel mouthpiece with its rim worn to brass, a half-full bottle of rotor oil and a cloth, all in a 0.63 x 0.43 x 0.36 m fixed-bell plywood case with black tolex, torn at one corner and scuffed along the bottom edge, with an inventory sticker on the lid; {M_TOTAL:.2f} kg together, the horn {M_HORN:.2f} kg. Poses: stored open, closed, carried by the handle, played seated with the bell on the right thigh and the hand in the bell.",
            f"Ein gebrauchtes F/B-Doppelhorn, wie es ein Gebrauchtinstrumentenhandel oder das Lager einer Musikschule oder eines Orchesters anbietet, gereinigt, geölt und wieder spielbereit: eine Windung von 0,30 m um vier Drehventile mit ihren Hebeln, sechs Ventilzüge in zwei Lagen, ein konisches Mundrohr und ein 308-mm-Schallstück aus Gelbmessing, 0,59 m lang über das Schallstück; der Klarlack vergilbt und am Mundrohr unter der linken Hand und am Schallstück, wo es auf dem Oberschenkel liegt, bis aufs angelaufene Messing durchgegriffen, das Neusilber der Ventile stumpf; ein versilbertes Trichtermundstück mit bis aufs Messing abgeriebenem Rand, eine halbvolle Flasche Ventilöl und ein Tuch, alles in einem Sperrholz-Hornkoffer 0,63 x 0,43 x 0,36 m mit schwarzem Tolex, an einer Ecke eingerissen und an der Bodenkante verschrammt, mit einem Inventaraufkleber auf dem Deckel; zusammen {M_TOTAL:.2f} kg, das Horn {M_HORN:.2f} kg. Posen: offen gelagert, geschlossen, am Griff getragen, im Sitzen gespielt mit dem Schallstück auf dem rechten Oberschenkel und der Hand in der Stürze."),
        "tags": TAGS,
        "provenance": with_source_statement({"author": "Semio staffage instrument authors (used and reclaimed completion, row 36)", "method": "handcrafted", "created": "2026-12-23", "references": REFS,
                       "notes": T(
                           f"Double horn (Hornbostel-Sachs 423.232) in F and B flat with four rotary valves; modelled tubing {tubing:.2f} m of the real 3.7 m (F) and 2.8 m (B flat), the rest inside the valves and in the wraps the model merges; 0.585 m from the far side of the coil to the bell rim, coil 0.30 m, bell 308 mm on its own axis 48 mm behind the plane of the coil, valve casings 38 mm at 42 mm pitch, tubes 11 to 13 mm with 0.45 mm walls, bell wall 0.5 mm; {M_HORN:.3f} kg from thin-walled sections and fittings. Mouthpiece 65 mm, rim 25 mm, {MP_KG * 1000:.0f} g. Case 630 x 430 x 360 mm of 6 mm tolex-covered plywood with a foam bed, {M_CASE:.2f} kg. Traces of use: the lacquer worn through on the leadpipe and under the bell, yellowed lacquer, dull nickel silver, worn silver at the mouthpiece rim, torn tolex, scuffed bottom edge, dull rust-spotted hardware, a handle worn shiny, flattened velour and an inventory sticker. Nothing that stops it from being played.",
                           f"Doppelhorn (Hornbostel-Sachs 423.232) in F und B mit vier Drehventilen; modellierte Rohrlänge {tubing:.2f} m der wirklichen 3,7 m (F) und 2,8 m (B), der Rest in den Ventilen und in den Windungen, die das Modell zusammenfasst; 0,585 m von der fernen Seite der Windung zum Schallstückrand, Windung 0,30 m, Schallstück 308 mm auf eigener Achse 48 mm hinter der Windungsebene, Ventilgehäuse 38 mm bei 42 mm Teilung, Rohre 11 bis 13 mm mit 0,45 mm Wand, Schallstückwand 0,5 mm; {M_HORN:.3f} kg aus dünnwandigen Querschnitten und Beschlägen. Mundstück 65 mm, Rand 25 mm, {MP_KG * 1000:.0f} g. Koffer 630 x 430 x 360 mm aus 6-mm-Sperrholz mit Tolexbezug und Schaumbett, {M_CASE:.2f} kg. Gebrauchsspuren: der Lack an Mundrohr und unter dem Schallstück durchgegriffen, vergilbter Lack, stumpfes Neusilber, abgeriebenes Silber am Mundstückrand, eingerissenes Tolex, verschrammte Bodenkante, stumpfe, rostfleckige Beschläge, ein blankgegriffener Griff, plattgedrückter Velours und ein Inventaraufkleber. Nichts, was das Spielen verhindert.")}),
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
    print(f"[DEBUG] masses { {b: round(m, 4) for b, (m, _) in MASS.items()} }")
    print(f"[DEBUG] total {M_TOTAL:.3f} horn {M_HORN:.3f} case {M_CASE:.3f}; tubing {tubing:.2f} m; carry twist {CARRY_TWIST} com {[round(c, 3) for c in CCOM]}")
    print(f"[DEBUG] bounds stored {[[round(c, 3) for c in b] for b in (bx, by_, bz)]}")
    for name, pose in (("closed", CLOSED), ("carried", {**CARRIED, "__root": {"y": CARRY_Y}}), ("played", PLAYED)):
        print(f"[DEBUG] bounds {name} {[[round(c, 3) for c in b] for b in bounds(P50, pose)]}")
    fr = frames(PLAYED)
    print(f"[DEBUG] played angles {PLAY_ANGLES} v {[round(c, 3) for c in V_DIR]} lips {[round(c, 3) for c in world(fr, 'mouthpiece', (MP_LEN, 0, 0))]} horn {[round(c, 3) for c in fr['horn'][0]]} bell centre {[round(c, 3) for c in world(fr, 'bell', (BELL_A1, 0, 0))]} thigh {[round(c, 3) for c in world(fr, 'bell', (0.376, -0.137, 0))]}")
    fr = frames({})
    print(f"[DEBUG] stored mouthpiece tip {[round(c, 3) for c in world(fr, 'mouthpiece', (0, 0, 0))]} rim {[round(c, 3) for c in world(fr, 'mouthpiece', (MP_LEN, 0, 0))]} rail {RAIL_LEN:.4f} {RAIL_ANGLES} mp {MP_ANGLES}")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} parts {len(pl)} mass {sum(p.mass for p in pl):.3f}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
