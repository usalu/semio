"""📯️ Authoritative generator of the staffage asset `used-alphorn`: every hand-chosen number of the used three-part spruce alphorn in F (hand tube, middle tube, bell tube with rattan binding, brass ferrules, maple mouthpiece and support foot, taken apart on two notched bearers) lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-alphorn.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

Every physical part is defined once in the rest frame of its bone (u along the bone, v its normal, w lateral) and written twice: as a 3D solid of the `volumes` lists and as a 2D shape with a `solid` placement (or a loft shape) of the same geometry; the inner line work of each view is added by hand below (`strokes`).

@see ../../brief.md
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md — "Solid placements", "Loft shapes", "Volume"
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts — `VolumeSolid`, `Shape`, `Solid`
"""
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TAU = 2 * math.pi
LIMB = [0.5, 0.5, 0.5, 0.5]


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


def radius_at(profile, a):
    """📏️ Radius of a revolve profile at the axial position a."""
    for (a0, r0), (a1, r1) in zip(profile, profile[1:]):
        if a0 <= a <= a1 and a1 > a0:
            return r0 + (r1 - r0) * (a - a0) / (a1 - a0)
    return profile[-1][1]


def revolve_volume(profile):
    """🧮️ Volume of an open revolve profile closed through the axis."""
    return sum(math.pi / 3 * (a1 - a0) * (r0 * r0 + r0 * r1 + r1 * r1) for (a0, r0), (a1, r1) in zip(profile, profile[1:]))


def revolve_centre(profile):
    """🎯️ Axial centre of volume of an open revolve profile."""
    v = revolve_volume(profile)
    m = sum(math.pi / 3 * (a1 - a0) * (r0 * r0 + r0 * r1 + r1 * r1) * (a0 + a1) / 2 for (a0, r0), (a1, r1) in zip(profile, profile[1:]))
    return m / v


def de(x, n):
    """🇩🇪️ A number with a decimal comma."""
    return f"{x:.{n}f}".replace(".", ",")


def lerp(profile, a):
    """📈️ Radius of a profile at a, clamped to its ends."""
    if a <= profile[0][0]:
        return profile[0][1]
    return radius_at(profile, a)


def cut(profile, a0, a1, dr=0.0):
    """✂️ The stretch a0..a1 of a profile, moved outwards by dr."""
    inner = [(a, r + dr) for a, r in profile if a0 < a < a1]
    return [(a0, lerp(profile, a0) + dr)] + inner + [(a1, lerp(profile, a1) + dr)]


class Part:
    """🧩️ One physical part of one scale on one bone: its 3D solid and its 2D shape with the same geometry.

    Kinds (bone-local metres): `box` lo/hi (u, v, w); `pv` an extrusion of a (u, w) profile along v; `pu` an extrusion of a (v, w) profile along u; `ru` a revolve about u of an open profile closed through the axis;
    `rh` a hollow revolve about u (outer and inner profile joined into one closed loop: a tube wall), drawn as its outer profile; `tube` a loft of round sections along a path (u, w, r) in the plane v = 0; `rise` the same along a path (u, v, r) in the plane w = 0;
    `bend` half of a hollow torus segment (the bent bell tube, glued from two hollowed halves) as a revolve about -v with a transform, 3D only. `only2d` parts are drawing strokes, `only3d` parts have no shape; `views` limits a shape to the named views; `over` names the part a mark lies on: it is painted directly after that part, so whatever hides the part hides the mark too.
    """

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, pen=None, mass=0.0, com=None, filled=True, hatch=None, views=None, only2d=False, only3d=False, over=None, structural=True):
        self.id, self.bone, self.material, self.kind, self.geo, self.region, self.role, self.tone = pid, bone, material, kind, geo, region, role, tone
        self.flags, self.pen, self.mass, self.com, self.filled, self.hatch, self.views, self.only2d, self.only3d, self.over, self.structural = flags or {}, pen, mass, com, filled, hatch, views, only2d, only3d, over, structural

    def sections(self):
        """🍥️ The loft sections of a tube part."""
        return [{"at": [r6(a), r6(b), 0.0] if self.kind == "rise" else [r6(a), 0.0, r6(b)], "rx": r6(r), "ry": r6(r)} for a, b, r in self.geo["path"]]

    def solid(self):
        """🧊️ The 3D solid of the part."""
        g = self.geo
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            s = {"kind": "box", "size": [r6(h - l) for l, h in zip(lo, hi)], "transform": {"translation": [r6((l + h) / 2) for l, h in zip(lo, hi)]}}
        elif self.kind == "pv":
            s = {"kind": "extrude", "profile": pts([(w, u) for u, w in ccw(g["profile"])]), "plane": "zx", "from": r6(g["v0"]), "to": r6(g["v1"])}
        elif self.kind == "pu":
            s = {"kind": "extrude", "profile": pts(ccw(g["profile"])), "plane": "yz", "from": r6(g["u0"]), "to": r6(g["u1"])}
        elif self.kind == "ru":
            s = {"kind": "revolve", "profile": pts(g["profile"]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind == "rh":
            loop = list(g["outer"]) + list(g["inner"])[::-1]
            s = {"kind": "revolve", "profile": pts(loop + [loop[0]]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind in ("tube", "rise"):
            s = {"kind": "loft", "sections": self.sections(), "capStart": True, "capEnd": True}
        elif self.kind == "bend":
            sign, ro, ri, n = g["side"], g["ro"], g["ri"], g["n"]
            arc = [(sign * ro * math.sin(math.pi * k / n), BEND_R + ro * math.cos(math.pi * k / n)) for k in range(n + 1)] + [(sign * ri * math.sin(math.pi * k / n), BEND_R + ri * math.cos(math.pi * k / n)) for k in range(n, -1, -1)]
            half = math.radians(90 - BEND_DEG) / 2
            s = {"kind": "revolve", "profile": pts(arc + [arc[0]]), "axis": [0.0, -1.0, 0.0], "origin": [0.0, 0.0, 0.0], "sweepRad": r6(math.radians(BEND_DEG)), "transform": {"rotation": [0.0, r6(-math.sin(half)), 0.0, r6(math.cos(half))], "translation": [r6(g["u0"]), 0.0, r6(-BEND_R)]}}
        else:
            raise ValueError(self.kind)
        out = {"id": self.id, **s, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out

    def shape(self, z):
        """✏️ The 2D shape of the part."""
        g = self.geo
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": self.filled, "tone": self.tone}
        if self.region:
            shape["region"] = self.region
        shape["material"] = self.material
        if self.hatch:
            shape["hatch"] = self.hatch
        if self.pen is not None:
            shape["penMm"] = self.pen
        if self.kind in ("tube", "rise"):
            shape.update({"kind": "loft", "sections": self.sections()})
            return shape
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            points, solid = rect(lo[0], hi[0], lo[2], hi[2]), {"kind": "extruded", "sweep": "v", "z0": r6(lo[1]), "z1": r6(hi[1])}
        elif self.kind == "pv":
            points, solid = g["profile"], {"kind": "extruded", "sweep": "v", "z0": r6(g["v0"]), "z1": r6(g["v1"])}
        elif self.kind == "pu":
            points, solid = g["profile"], {"kind": "extruded", "sweep": "u", "z0": r6(g["u0"]), "z1": r6(g["u1"])}
        elif self.kind in ("ru", "rh"):
            prof = g["profile"] if self.kind == "ru" else g["outer"]
            points = [(prof[0][0], 0.0)] + list(prof) + [(prof[-1][0], 0.0)]
            solid = {"kind": "revolved", "axisBone": self.bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}
        else:
            raise ValueError(self.kind)
        shape.update({"kind": "poly", "points": pts(points if self.kind in ("ru", "rh") else ccw(points)), "closed": True, "solid": solid})
        return shape

    def points(self):
        """📍️ Sample points of the part in its bone frame, for bounds and paint order."""
        g = self.geo
        ring = [TAU * k / 16 for k in range(16)]
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            return [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
        if self.kind == "pv":
            return [(a, v, b) for a, b in g["profile"] for v in (g["v0"], g["v1"])]
        if self.kind == "pu":
            return [(u, a, b) for a, b in g["profile"] for u in (g["u0"], g["u1"])]
        if self.kind in ("ru", "rh"):
            return [(a, r * math.cos(t), r * math.sin(t)) for a, r in (g["profile"] if self.kind == "ru" else g["outer"]) for t in ring]
        if self.kind == "bend":
            return [(g["u0"] + BEND_R * math.sin(f) + q * math.sin(f), g["side"] * abs(v), -BEND_R * (1 - math.cos(f)) + q * math.cos(f)) for f in [math.radians(BEND_DEG) * k / 6 for k in range(7)] for q, v in ((g["ro"], 0), (-g["ro"], 0), (0, g["ro"]))]
        if self.kind == "rise":
            return [(a, b + r * math.cos(t), r * math.sin(t)) for a, b, r in g["path"] for t in ring]
        return [(a + da, r * math.cos(t), b + db) for a, b, r in g["path"] for t in ring for da, db in ((r * math.sin(t), 0), (0, r * math.sin(t)))]


# ---------------------------------------------------------------- reference numbers (report table)
RHO_SPRUCE, RHO_RATTAN, RHO_BRASS, RHO_MAPLE, RHO_TAPE, RHO_SOFT = 430.0, 450.0, 8530.0, 650.0, 900.0, 450.0
WALL = 0.007
RATTAN = 0.003
FERRULE = 0.0015
PITCH_DEG = 26.0
BEND_DEG = 60.0
BEND_R = 0.300
L_HAND, L_MIDDLE, L_STRAIGHT, L_CUP = 1.180, 1.200, 0.636, 0.250
L_ARC = BEND_R * math.radians(BEND_DEG)
L_TENON = 0.050
MP_OUT = 0.055
HAND = [(0.0, 0.0150), (L_HAND, 0.0210)]
MIDDLE = [(0.0, 0.0220), (L_MIDDLE, 0.0310)]
STRAIGHT = [(0.0, 0.0320), (L_STRAIGHT, 0.0450)]
R_BEND = 0.0450
CUP = [(0.0, 0.0450), (0.080, 0.0500), (0.150, 0.0600), (0.200, 0.0730), (0.235, 0.0900), (0.250, 0.1000)]
CUP_IN = [(0.0, 0.0380), (0.080, 0.0420), (0.150, 0.0520), (0.200, 0.0650), (0.235, 0.0810), (0.248, 0.0900), (0.250, 0.0920)]
R_RIM = CUP[-1][1]
MOUTHPIECE = [(-MP_OUT, 0.0150), (-0.052, 0.0160), (-0.036, 0.0160), (-0.024, 0.0110), (-0.012, 0.0085), (0.030, 0.0072)]
MOUTHPIECE_IN = [(-MP_OUT, 0.0095), (-0.043, 0.0095), (-0.038, 0.0030), (0.030, 0.0030)]
GRIP_GAP = (0.420, 0.520)
TAPE = (0.600, 0.670)
BAND = (0.095, 0.165)
RUBBED = (0.113, 0.137)
Y_AXIS = 0.100
BEARER_H, BEARER_T, BEARER_Z = 0.090, 0.050, (-0.010, 0.390)
X_A, X_B = -0.360, 0.060
REST = {"bell": (-0.450, 0.080), "middle": (-0.750, 0.270), "hand": (-0.720, 0.340)}
FOOT_U = 0.560
FOOT_L, FOOT_HALF = 0.100, 0.018
FOOT_TOP = 0.040
FOOT_HEEL = R_BEND + RATTAN + 0.085
TAN = math.tan(math.radians(PITCH_DEG))
FOOT = [(0.0, FOOT_TOP), (FOOT_L, FOOT_TOP), (FOOT_L, FOOT_HEEL - FOOT_L * TAN), (0.012, FOOT_HEEL - 0.012 * TAN), (0.0, FOOT_HEEL - 0.015)]
RISE_500 = 0.023
MOUTH_X = -1.600
Z_HORN = -0.200
SHOULDER_Y = 1.420
SHOULDER_U = 0.800
CARRY_DEG = 8.0
CARRY_HAND_U = 0.900
GRIP_U = 0.470
LIP_N = 12.0
FLOW = 0.0004
TUBES = {"hand": (HAND, L_HAND), "middle": (MIDDLE, L_MIDDLE), "bell": (STRAIGHT, L_STRAIGHT)}


def bore(profile):
    """🕳️ The bore profile of a tube wall."""
    return [(a, r - WALL) for a, r in profile]


def shell_kg(outer, inner, rho):
    """⚖️ Mass and axial centre of a hollow revolve."""
    vo, vi = revolve_volume(outer), revolve_volume(inner)
    return (vo - vi) * rho, ((vo * revolve_centre(outer) - vi * revolve_centre(inner)) / (vo - vi), 0.0, 0.0)


def sleeve(pid, bone, profile, a0, a1, t, material, region, tone, rho, **kw):
    """🧣️ A sleeve of thickness t over the stretch a0..a1 of a tube profile (rattan binding, ferrule, tape)."""
    outer, inner = cut(profile, a0, a1, t), cut(profile, a0, a1, 0.0)
    m, c = shell_kg(outer, inner, rho)
    return Part(pid, bone, material, "rh", {"outer": outer, "inner": inner}, region, tone=tone, mass=m, com=c, **kw)


def notch_radius(name, x):
    """🪚️ Outer radius of a tube over its binding at the world x of a bearer."""
    profile, _ = TUBES[name]
    return lerp(profile, x - REST[name][0]) + RATTAN


def bearer_profile(x, chamfer):
    """🪵️ (v, w) outline of a bearer: a spruce batten with three V notches cut to the radius of each tube where it lies."""
    z0, z1 = BEARER_Z
    out = [(0.0, z0), (0.0, z1), (BEARER_H - chamfer, z1)] + ([(BEARER_H, z1 - chamfer)] if chamfer else [])
    for name in ("hand", "middle", "bell"):
        apex = Y_AXIS - notch_radius(name, x) * math.sqrt(2)
        zc = REST[name][1]
        out += [(BEARER_H, zc + BEARER_H - apex), (apex, zc), (BEARER_H, zc - (BEARER_H - apex))]
    return out + ([(BEARER_H, z0 + chamfer)] if chamfer else []) + [(BEARER_H - chamfer, z0)]


T_SPRUCE, T_RATTAN, T_BRASS, T_MAPLE, T_TAPE, T_SOFT, T_DARK = 0.84, 0.60, 0.42, 0.70, 0.92, 0.76, 0.10
ARC_END = (L_STRAIGHT + BEND_R * math.sin(math.radians(BEND_DEG)), -BEND_R * (1 - math.cos(math.radians(BEND_DEG))))


def arc_path(n, r):
    """🌙️ Centre line of the bend as a loft path (u, w, r) with n spans."""
    return [(L_STRAIGHT + BEND_R * math.sin(math.radians(BEND_DEG) * k / n), -BEND_R * (1 - math.cos(math.radians(BEND_DEG) * k / n)), r) for k in range(n + 1)]


def bend_kg(ro, ri, rho):
    """⚖️ Mass of a half shell of the bend (Pappus)."""
    return math.pi / 2 * (ro * ro - ri * ri) * L_ARC * rho


BEND_COM = (L_STRAIGHT + BEND_R * math.sin(math.radians(BEND_DEG) / 2) * 0.955, 0.0, 0.0)


def disc(pid, bone, u, r, over, **kw):
    """⚫️ A dark drawing disc across an opening of the part `over`: the shadow in an open tube end."""
    return Part(pid, bone, "spruce-oiled", "ru", {"profile": [(u, r), (u + 0.0015, r)]}, None, role="detail", tone=T_DARK, only2d=True, over=over, pen=0.2, **kw)


def seam(pid, bone, profile, over):
    """🪡️ The glue seam of the two hollowed halves as a hair strip on the -w side of a surface of revolution, following its radius."""
    return Part(pid, bone, "spruce-oiled", "pv", {"profile": [(a, -q - 0.0003) for a, q in profile] + [(a, -q + 0.0003) for a, q in reversed(profile)], "v0": -0.0004, "v1": 0.0004}, None, role="texture", tone=0.35, only2d=True, filled=False, pen=0.1, views=("elevation",), over=over)


def parts(s):
    """📋️ Every part of scale 1:s, each scale drawn for its own smallest feature."""
    out = []
    hand_in, middle_in, straight_in = bore(HAND), bore(MIDDLE), bore(STRAIGHT)
    if s == 50:
        for b, x in (("bearer-a", X_A), ("bearer-b", X_B)):
            prof = bearer_profile(x, 0.004)
            out.append(Part(b, b, "softwood-raw", "pu", {"profile": prof, "u0": -BEARER_T / 2, "u1": BEARER_T / 2}, "bearers", tone=T_SOFT, mass=abs(area2(prof)) * BEARER_T * RHO_SOFT, com=(0.0, 0.04, 0.19)))
        m, c = shell_kg(HAND, hand_in, RHO_SPRUCE)
        out.append(Part("hand-wood", "hand", "spruce-oiled", "rh", {"outer": HAND, "inner": hand_in}, "spruce", tone=T_SPRUCE, mass=m, com=c))
        out.append(sleeve("hand-ferrule-mouth", "hand", HAND, 0.0, 0.030, FERRULE, "brass-tarnished", "brass", T_BRASS, RHO_BRASS, role="detail", pen=0.18))
        out.append(sleeve("hand-rattan-a", "hand", HAND, 0.030, GRIP_GAP[0], RATTAN, "rattan-binding", "rattan", T_RATTAN, RHO_RATTAN, hatch="winding"))
        out.append(sleeve("hand-rattan-b", "hand", HAND, GRIP_GAP[1], 1.120, RATTAN, "rattan-binding", "rattan", T_RATTAN, RHO_RATTAN, hatch="winding"))
        out.append(sleeve("hand-ferrule-end", "hand", HAND, 1.120, L_HAND, FERRULE, "brass-tarnished", "brass", T_BRASS, RHO_BRASS, role="detail", pen=0.18))
        ten = ([(L_HAND, 0.0148), (L_HAND + L_TENON, 0.0148)], [(L_HAND, 0.0130), (L_HAND + L_TENON, 0.0130)])
        m, c = shell_kg(*ten, RHO_BRASS)
        out.append(Part("hand-tenon", "hand", "brass-tarnished", "rh", {"outer": ten[0], "inner": ten[1]}, "brass", role="detail", tone=T_BRASS, pen=0.18, mass=m, com=c))
        m, c = shell_kg(MOUTHPIECE, [(MOUTHPIECE_IN[0][0], 0.003), (0.030, 0.003)], RHO_MAPLE)
        out.append(Part("mouthpiece", "mouthpiece", "maple-turned", "rh", {"outer": MOUTHPIECE, "inner": MOUTHPIECE_IN}, "spruce", role="detail", tone=T_MAPLE, pen=0.18, mass=m, com=c))
        m, c = shell_kg(MIDDLE, middle_in, RHO_SPRUCE)
        out.append(Part("middle-wood", "middle", "spruce-oiled", "rh", {"outer": MIDDLE, "inner": middle_in}, "spruce", tone=T_SPRUCE, mass=m, com=c))
        out.append(sleeve("middle-ferrule-socket", "middle", MIDDLE, 0.0, 0.050, FERRULE, "brass-tarnished", "brass", T_BRASS, RHO_BRASS, role="detail", pen=0.18))
        out.append(sleeve("middle-rattan-a", "middle", MIDDLE, 0.050, TAPE[0], RATTAN, "rattan-binding", "rattan", T_RATTAN, RHO_RATTAN, hatch="winding"))
        out.append(sleeve("middle-tape", "middle", MIDDLE, TAPE[0], TAPE[1], RATTAN + 0.0012, "linen-tape", "rattan", T_TAPE, RHO_TAPE, role="detail", pen=0.18, structural=False))
        out.append(sleeve("middle-rattan-b", "middle", MIDDLE, TAPE[1], 1.140, RATTAN, "rattan-binding", "rattan", T_RATTAN, RHO_RATTAN, hatch="winding"))
        out.append(sleeve("middle-ferrule-end", "middle", MIDDLE, 1.140, L_MIDDLE, FERRULE, "brass-tarnished", "brass", T_BRASS, RHO_BRASS, role="detail", pen=0.18))
        ten = ([(L_MIDDLE, 0.0248), (L_MIDDLE + L_TENON, 0.0248)], [(L_MIDDLE, 0.0228), (L_MIDDLE + L_TENON, 0.0228)])
        m, c = shell_kg(*ten, RHO_BRASS)
        out.append(Part("middle-tenon", "middle", "brass-tarnished", "rh", {"outer": ten[0], "inner": ten[1]}, "brass", role="detail", tone=T_BRASS, pen=0.18, mass=m, com=c))
        m, c = shell_kg(STRAIGHT, straight_in, RHO_SPRUCE)
        out.append(Part("bell-wood", "bell", "spruce-oiled", "rh", {"outer": STRAIGHT, "inner": straight_in}, "spruce", tone=T_SPRUCE, mass=m, com=c))
        out.append(sleeve("bell-ferrule-socket", "bell", STRAIGHT, 0.0, 0.060, FERRULE, "brass-tarnished", "brass", T_BRASS, RHO_BRASS, role="detail", pen=0.18))
        out.append(sleeve("bell-rattan", "bell", STRAIGHT, 0.060, L_STRAIGHT, RATTAN, "rattan-binding", "rattan", T_RATTAN, RHO_RATTAN, hatch="winding"))
        for side, tag in ((1, "a"), (-1, "b")):
            out.append(Part(f"bend-wood-{tag}", "bell", "spruce-oiled", "bend", {"side": side, "ro": R_BEND, "ri": R_BEND - WALL, "n": 8, "u0": L_STRAIGHT}, "spruce", tone=T_SPRUCE, only3d=True, mass=bend_kg(R_BEND, R_BEND - WALL, RHO_SPRUCE), com=BEND_COM))
            out.append(Part(f"bend-rattan-{tag}", "bell", "rattan-binding", "bend", {"side": side, "ro": R_BEND + RATTAN, "ri": R_BEND, "n": 8, "u0": L_STRAIGHT}, "rattan", tone=T_RATTAN, only3d=True, mass=bend_kg(R_BEND + RATTAN, R_BEND, RHO_RATTAN), com=BEND_COM))
        out.append(Part("bell-bend", "bell", "rattan-binding", "tube", {"path": arc_path(8, R_BEND + RATTAN)}, "rattan", tone=T_RATTAN, hatch="winding", only2d=True))
        out.append(Part("foot", "foot", "maple-turned", "pv", {"profile": FOOT, "v0": -FOOT_HALF, "v1": FOOT_HALF}, "spruce", role="detail", tone=T_MAPLE, pen=0.2, mass=abs(area2(FOOT)) * 2 * FOOT_HALF * RHO_MAPLE, com=(0.045, 0.0, 0.0)))
        ring = ([(-0.006, 0.0480), (-0.002, 0.0520), (0.008, 0.0520), (0.012, 0.0480)], [(-0.006, 0.0445), (0.012, 0.0445)])
        m, c = shell_kg(*ring, RHO_MAPLE)
        out.append(Part("bell-ring", "bell-cup", "maple-turned", "rh", {"outer": ring[0], "inner": ring[1]}, "spruce", role="detail", tone=T_MAPLE, pen=0.18, mass=m, com=c))
        m, c = shell_kg(CUP, CUP_IN[:-1] + [(0.250, 0.0900)], RHO_SPRUCE)
        out.append(Part("bell-cup", "bell-cup", "spruce-oiled", "rh", {"outer": CUP, "inner": CUP_IN}, "spruce", tone=T_SPRUCE, only3d=True, mass=m, com=c))
        out.append(Part("bell-paint", "bell-cup", "paint-worn", "rh", {"outer": cut(CUP, *BAND, 0.0006), "inner": cut(CUP, *BAND, -0.0005)}, None, role="texture", tone=0.5, flags={"texture": True}, only3d=True, structural=False))
        out.append(Part("bell-throat", "bell-cup", "spruce-oiled", "ru", {"profile": cut(CUP, 0.0, BAND[0])}, "spruce", tone=T_SPRUCE, only2d=True))
        out.append(Part("paint-throat", "bell-cup", "paint-worn", "ru", {"profile": cut(CUP, BAND[0], RUBBED[0])}, "spruce", role="detail", tone=0.5, only2d=True, pen=0.1, over="bell-throat"))
        out.append(Part("paint-rubbed", "bell-cup", "paint-worn", "ru", {"profile": cut(CUP, *RUBBED)}, "spruce", role="detail", tone=0.72, only2d=True, pen=0.1, over="bell-throat"))
        out.append(Part("paint-flare", "bell-cup", "paint-worn", "ru", {"profile": cut(CUP, RUBBED[1], BAND[1])}, "spruce", role="detail", tone=0.5, only2d=True, pen=0.1, over="bell-throat"))
        out.append(Part("bell-flare", "bell-cup", "spruce-oiled", "ru", {"profile": cut(CUP, BAND[1], L_CUP)}, "spruce", tone=T_SPRUCE, only2d=True, over="bell-throat"))
        out.append(seam("cup-seam", "bell-cup", cut(CUP, 0.012, 0.200, 0.0002), "bell-throat"))
        out.append(disc("bell-shadow", "bell-cup", L_CUP + 0.0005, 0.0890, "bell-throat"))
        out.append(disc("hand-bore", "hand", L_HAND + L_TENON, 0.0130, "hand-tenon", views=("front",)))
        out.append(disc("middle-bore", "middle", L_MIDDLE + L_TENON, 0.0228, "middle-tenon", views=("front",)))
        out.append(seam("bell-seam", "bell", cut(STRAIGHT, 0.060, L_STRAIGHT, RATTAN), "bell-rattan"))
        out.append(Part("hand-seam", "hand", "spruce-oiled", "box", {"lo": (GRIP_GAP[0], 0.0, -0.0004), "hi": (GRIP_GAP[1], 0.0175, 0.0004)}, None, role="texture", tone=0.35, only2d=True, filled=False, pen=0.1, views=("plan",), over="hand-wood"))
        for k, u in enumerate((GRIP_GAP[0] - 0.012, GRIP_GAP[0] - 0.005, GRIP_GAP[1] + 0.005, GRIP_GAP[1] + 0.014)):
            out.append(Part(f"hand-fray-{k + 1}", "hand", "rattan-binding", "ru", {"profile": [(u, lerp(HAND, u) + RATTAN + 0.0008), (u + 0.0005, lerp(HAND, u) + RATTAN + 0.0008)]}, None, role="texture", tone=0.3, only2d=True, filled=False, pen=0.1, views=("elevation", "plan"), over="hand-rattan-a" if u < GRIP_GAP[0] else "hand-rattan-b"))
        for k, u in enumerate((TAPE[0] + 0.023, TAPE[0] + 0.047)):
            out.append(Part(f"tape-turn-{k + 1}", "middle", "linen-tape", "ru", {"profile": [(u, lerp(MIDDLE, u) + RATTAN + 0.0014), (u + 0.0005, lerp(MIDDLE, u) + RATTAN + 0.0014)]}, None, role="texture", tone=0.4, only2d=True, filled=False, pen=0.1, views=("elevation", "plan"), over="middle-tape"))
    elif s == 100:
        for b, x in (("bearer-a", X_A), ("bearer-b", X_B)):
            out.append(Part(b, b, "softwood-raw", "pu", {"profile": bearer_profile(x, 0.0), "u0": -BEARER_T / 2, "u1": BEARER_T / 2}, "bearers", tone=T_SOFT))
        out.append(Part("hand-wood", "hand", "spruce-oiled", "rh", {"outer": HAND, "inner": hand_in}, "spruce", tone=T_SPRUCE))
        out.append(Part("hand-rattan", "hand", "rattan-binding", "rh", {"outer": [(0.0, 0.0180), (1.120, 0.0237)], "inner": [(0.0, 0.0150), (1.120, 0.0207)]}, "rattan", tone=T_RATTAN, hatch="winding"))
        out.append(Part("hand-tenon", "hand", "brass-tarnished", "rh", {"outer": [(1.120, 0.0245), (L_HAND, 0.0245), (L_HAND, 0.0148), (L_HAND + L_TENON, 0.0148)], "inner": [(1.120, 0.0130), (L_HAND + L_TENON, 0.0130)]}, "brass", role="detail", tone=T_BRASS))
        out.append(Part("mouthpiece", "mouthpiece", "maple-turned", "ru", {"profile": [(-MP_OUT, 0.0160), (-0.036, 0.0160), (-0.015, 0.0090), (0.0, 0.0090)]}, "spruce", role="detail", tone=T_MAPLE))
        out.append(Part("middle-wood", "middle", "spruce-oiled", "rh", {"outer": MIDDLE, "inner": middle_in}, "spruce", tone=T_SPRUCE))
        out.append(Part("middle-socket", "middle", "brass-tarnished", "rh", {"outer": [(0.0, 0.0255), (0.050, 0.0258)], "inner": [(0.0, 0.0220), (0.050, 0.0224)]}, "brass", role="detail", tone=T_BRASS))
        out.append(Part("middle-rattan", "middle", "rattan-binding", "rh", {"outer": [(0.050, 0.0254), (1.140, 0.0336)], "inner": [(0.050, 0.0224), (1.140, 0.0306)]}, "rattan", tone=T_RATTAN, hatch="winding"))
        out.append(Part("middle-tenon", "middle", "brass-tarnished", "rh", {"outer": [(1.140, 0.0345), (L_MIDDLE, 0.0345), (L_MIDDLE, 0.0248), (L_MIDDLE + L_TENON, 0.0248)], "inner": [(1.140, 0.0228), (L_MIDDLE + L_TENON, 0.0228)]}, "brass", role="detail", tone=T_BRASS))
        out.append(Part("bell-wood", "bell", "spruce-oiled", "rh", {"outer": STRAIGHT, "inner": straight_in}, "spruce", tone=T_SPRUCE))
        out.append(Part("bell-socket", "bell", "brass-tarnished", "rh", {"outer": [(0.0, 0.0355), (0.060, 0.0367)], "inner": [(0.0, 0.0320), (0.060, 0.0332)]}, "brass", role="detail", tone=T_BRASS))
        out.append(Part("bell-rattan", "bell", "rattan-binding", "rh", {"outer": [(0.060, 0.0362), (L_STRAIGHT, 0.0480)], "inner": [(0.060, 0.0332), (L_STRAIGHT, 0.0450)]}, "rattan", tone=T_RATTAN, hatch="winding"))
        for side, tag in ((1, "a"), (-1, "b")):
            out.append(Part(f"bend-wood-{tag}", "bell", "spruce-oiled", "bend", {"side": side, "ro": R_BEND, "ri": R_BEND - WALL, "n": 6, "u0": L_STRAIGHT}, "spruce", tone=T_SPRUCE, only3d=True))
            out.append(Part(f"bend-rattan-{tag}", "bell", "rattan-binding", "bend", {"side": side, "ro": R_BEND + RATTAN, "ri": R_BEND, "n": 6, "u0": L_STRAIGHT}, "rattan", tone=T_RATTAN, only3d=True))
        out.append(Part("bell-bend", "bell", "rattan-binding", "tube", {"path": arc_path(5, R_BEND + RATTAN)}, "rattan", tone=T_RATTAN, hatch="winding", only2d=True))
        out.append(Part("foot", "foot", "maple-turned", "pv", {"profile": FOOT, "v0": -FOOT_HALF, "v1": FOOT_HALF}, "spruce", role="detail", tone=T_MAPLE))
        out.append(Part("bell-cup", "bell-cup", "spruce-oiled", "rh", {"outer": [(-0.006, 0.0520), (0.012, 0.0520), (0.012, 0.0460), (0.150, 0.0600), (0.215, 0.0790), (0.250, 0.1000)], "inner": [(-0.006, 0.0380), (0.150, 0.0520), (0.215, 0.0710), (0.250, 0.0920)]}, "spruce", tone=T_SPRUCE))
        out.append(disc("bell-shadow", "bell-cup", L_CUP + 0.0005, 0.0890, "bell-cup"))
    elif s == 200:
        for b in ("bearer-a", "bearer-b"):
            out.append(Part(b, b, "softwood-raw", "box", {"lo": (-BEARER_T / 2, 0.0, BEARER_Z[0]), "hi": (BEARER_T / 2, BEARER_H, BEARER_Z[1])}, "bearers", tone=T_SOFT))
        out.append(Part("hand-tube", "hand", "rattan-binding", "ru", {"profile": [(-MP_OUT, 0.0160), (0.0, 0.0180), (1.120, 0.0237)]}, "rattan", tone=T_RATTAN))
        out.append(Part("hand-ferrule", "hand", "brass-tarnished", "ru", {"profile": [(1.120, 0.0250), (L_HAND, 0.0250), (L_HAND, 0.0150), (L_HAND + L_TENON, 0.0150)]}, "brass", role="detail", tone=T_BRASS))
        out.append(Part("middle-socket", "middle", "brass-tarnished", "rh", {"outer": [(0.0, 0.0265), (0.050, 0.0268)], "inner": [(0.0, 0.0150), (0.050, 0.0154)]}, "brass", role="detail", tone=T_BRASS))
        out.append(Part("middle-wood", "middle", "spruce-oiled", "rh", {"outer": [(0.050, 0.0224), (1.140, 0.0306)], "inner": [(0.050, 0.0154), (1.140, 0.0236)]}, "spruce", tone=T_SPRUCE))
        out.append(Part("middle-rattan", "middle", "rattan-binding", "rh", {"outer": [(0.050, 0.0254), (1.140, 0.0336)], "inner": [(0.050, 0.0224), (1.140, 0.0306)]}, "rattan", tone=T_RATTAN))
        out.append(Part("middle-ferrule", "middle", "brass-tarnished", "rh", {"outer": [(1.140, 0.0350), (L_MIDDLE, 0.0350), (L_MIDDLE, 0.0250), (L_MIDDLE + L_TENON, 0.0250)], "inner": [(1.140, 0.0236), (L_MIDDLE + L_TENON, 0.0236)]}, "brass", role="detail", tone=T_BRASS))
        out.append(Part("bell-socket", "bell", "brass-tarnished", "rh", {"outer": [(0.0, 0.0370), (0.060, 0.0380)], "inner": [(0.0, 0.0250), (0.060, 0.0262)]}, "brass", role="detail", tone=T_BRASS))
        out.append(Part("bell-wood", "bell", "spruce-oiled", "rh", {"outer": [(0.060, 0.0332), (L_STRAIGHT, 0.0450)], "inner": [(0.060, 0.0262), (L_STRAIGHT, 0.0380)]}, "spruce", tone=T_SPRUCE))
        out.append(Part("bell-rattan", "bell", "rattan-binding", "rh", {"outer": [(0.060, 0.0362), (L_STRAIGHT, 0.0480)], "inner": [(0.060, 0.0332), (L_STRAIGHT, 0.0450)]}, "rattan", tone=T_RATTAN))
        for side, tag in ((1, "a"), (-1, "b")):
            out.append(Part(f"bend-wood-{tag}", "bell", "spruce-oiled", "bend", {"side": side, "ro": R_BEND, "ri": R_BEND - WALL, "n": 4, "u0": L_STRAIGHT}, "spruce", tone=T_SPRUCE, only3d=True))
            out.append(Part(f"bend-rattan-{tag}", "bell", "rattan-binding", "bend", {"side": side, "ro": R_BEND + RATTAN, "ri": R_BEND, "n": 4, "u0": L_STRAIGHT}, "rattan", tone=T_RATTAN, only3d=True))
        out.append(Part("bell-bend", "bell", "rattan-binding", "tube", {"path": arc_path(4, R_BEND + RATTAN)}, "rattan", tone=T_RATTAN, only2d=True))
        out.append(Part("foot", "foot", "maple-turned", "pv", {"profile": FOOT, "v0": -FOOT_HALF, "v1": FOOT_HALF}, "spruce", role="detail", tone=T_MAPLE))
        out.append(Part("bell-cup", "bell-cup", "spruce-oiled", "rh", {"outer": [(0.0, 0.0480), (0.140, 0.0590), (0.210, 0.0770), (0.250, 0.1000)], "inner": [(0.0, 0.0380), (0.140, 0.0500), (0.210, 0.0680), (0.250, 0.0910)]}, "spruce", tone=T_SPRUCE))
        out.append(disc("bell-shadow", "bell-cup", L_CUP + 0.0005, 0.0880, "bell-cup"))
    else:
        for b in ("bearer-a", "bearer-b"):
            out.append(Part(b, b, "softwood-raw", "box", {"lo": (-0.0375, 0.0, BEARER_Z[0]), "hi": (0.0375, BEARER_H, BEARER_Z[1])}, "bearers", tone=T_SOFT))
        out.append(Part("hand-tube", "hand", "rattan-binding", "rise", {"path": [(-MP_OUT, RISE_500, 0.0375), (L_HAND + L_TENON, 0.0, 0.0375)]}, "rattan", tone=T_RATTAN))
        out.append(Part("middle-socket", "middle", "brass-tarnished", "ru", {"profile": [(0.0, 0.0400), (0.075, 0.0400)]}, "brass", role="detail", tone=T_BRASS))
        out.append(Part("middle-tube", "middle", "rattan-binding", "ru", {"profile": [(0.075, 0.0375), (L_MIDDLE + L_TENON, 0.0375)]}, "rattan", tone=T_RATTAN))
        out.append(Part("bell-socket", "bell", "brass-tarnished", "rh", {"outer": [(0.0, 0.0410), (0.075, 0.0420)], "inner": [(0.0, 0.0250), (0.075, 0.0265)]}, "brass", role="detail", tone=T_BRASS))
        out.append(Part("bell-wood", "bell", "spruce-oiled", "rh", {"outer": [(0.075, 0.0335), (L_STRAIGHT, 0.0440)], "inner": [(0.075, 0.0265), (L_STRAIGHT, 0.0380)]}, "spruce", tone=T_SPRUCE))
        out.append(Part("bell-rattan", "bell", "rattan-binding", "rh", {"outer": [(0.075, 0.0385), (L_STRAIGHT, 0.0480)], "inner": [(0.075, 0.0335), (L_STRAIGHT, 0.0440)]}, "rattan", tone=T_RATTAN))
        for side, tag in ((1, "a"), (-1, "b")):
            out.append(Part(f"bend-wood-{tag}", "bell", "spruce-oiled", "bend", {"side": side, "ro": R_BEND, "ri": R_BEND - WALL, "n": 4, "u0": L_STRAIGHT}, "spruce", tone=T_SPRUCE, only3d=True))
            out.append(Part(f"bend-rattan-{tag}", "bell", "rattan-binding", "bend", {"side": side, "ro": R_BEND + RATTAN, "ri": R_BEND, "n": 4, "u0": L_STRAIGHT}, "rattan", tone=T_RATTAN, only3d=True))
        out.append(Part("bell-bend", "bell", "rattan-binding", "tube", {"path": arc_path(3, R_BEND + RATTAN)}, "rattan", tone=T_RATTAN, only2d=True))
        out.append(Part("bell-cup", "bell-cup", "spruce-oiled", "rh", {"outer": [(0.0, 0.0480), (0.170, 0.0640), (0.250, 0.1000)], "inner": [(0.0, 0.0380), (0.170, 0.0540), (0.250, 0.0900)]}, "spruce", tone=T_SPRUCE))
    return out


# ---------------------------------------------------------------- references, tags and materials
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46 (class 423.121.12, end-blown straight natural trumpet with mouthpiece). Recalled from memory, not opened for this asset (authored-estimate)."},
    {"id": "alphorn-listings-web", "citation": "Web search of 2026-12-24, result summaries only (the pages themselves were not opened): retailer listings of three-part spruce alphorns in F, https://www.thomann.co.uk/thomann_matterhoernli_in_f_matt.htm (hand tube, centre tube and cup tube, total length 363 cm, hand tube 118 cm, bell diameter 200 mm, wall 7.0 mm, 2.1 kg unwrapped, mouthpiece with 19 mm cup and 5.5 mm bore) and https://www.kirstein.de/en/Wind-Instruments/Brass/Alpine-Horns/Lechgold-Alphorn-Top-Class-F-363-cm-3-Piece.html (363 cm, spruce wrapped with rattan, bell 25 cm, about 3.5 kg, maple mouthpiece)."},
    {"id": "alphorn-making", "citation": "Recalled general knowledge of alphorn making as types, never as brands; no book or workshop sheet was opened for this asset (two hollowed spruce halves glued along the bend plane, rattan binding over the tubes, metal ferrules and tenons at the two joints, a turned ring below the painted bell, a small foot under the bend, a turned wooden mouthpiece; outer diameters, bend radius, foot and bearer sizes) (authored-estimate)."},
    {"id": "brass-acoustics", "citation": "Recalled textbook values of lip-reed instruments, after Fletcher, N. H., Rossing, T. D., The Physics of Musical Instruments, Springer; not opened for this asset (mouth pressures of 1 to 5 kPa, air flows of 0.2 to 0.6 l/s, lip forces on the mouthpiece of 5 to 20 N) (authored-estimate)."},
    {"id": "wood-properties", "citation": "Recalled handbook values of wood and cane, after Forest Products Laboratory, Wood Handbook (FPL-GTR-190) and EN ISO 10456 design values; not opened for this asset (spruce 430 to 450, maple 650, rattan cane about 550 kg/m3; 0.11 to 0.16 W/(m K); 1600 J/(kg K); moduli 8 to 12 GPa) (authored-estimate)."},
    {"id": "brass-properties", "citation": "Recalled data-sheet values of cartridge brass CuZn30 (C26000); not opened for this asset (8530 kg/m3, 120 W/(m K), 375 J/(kg K), 110 GPa) (authored-estimate)."},
    {"id": "emissivities", "citation": "Recalled table values of total emissivity and solar absorptivity as heat-transfer textbooks list them; not opened for this asset (oiled and bare wood about 0.9, cane 0.9, cloth tape 0.9, tarnished brass about 0.3, polished brass 0.05 to 0.1) (authored-estimate)."},
    {"id": "body-data", "citation": "Recalled ergonomic and physiological values, after DIN 33402-2 and the ASHRAE Handbook of Fundamentals; not opened for this asset (mouth height of standing adults about 1.40 to 1.55 m, shoulder height about 1.35 to 1.48 m; exhaled air near 34 degC and saturated, hand skin about 33 degC) (authored-estimate)."},
]
KNOWN_TAGS = json.loads((HERE / ".." / ".." / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"alphorn": ("alphorn", "Alphorn"), "natural-horn": ("natural horn", "Naturhorn"), "rattan": ("rattan", "Peddigrohr"), "three-part": ("three-part", "dreiteilig"), "alpine": ("alpine", "alpin"), "support-foot": ("support foot", "Stützfuß")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "folk", "brass", "alphorn", "natural-horn", "aerophone", "lip-reed", "mouthpiece", "three-part", "dismantled", "stored-on-bearers", "support-foot", "alpine", "outdoor", "spruce", "rattan", "maple", "softwood", "wood", "turned", "breath-vapour", "passive"]


def tag(tid):
    """🏷️ One tag with its title from the ticket's tag table, or a new handwritten one."""
    if tid in KNOWN_TAGS:
        return {"id": tid, "title": KNOWN_TAGS[tid]}
    return {"id": tid, "title": T(*NEW_TAGS[tid])}


def mat(mid, en, de, eps, alpha, rho, k, cp, e=None, f=None, ref="wood-properties"):
    """🧱️ One material."""
    m = {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        m["elasticModulusPa"] = e
    if f:
        m["strengthPa"] = f
    m.update({"source": "authored-estimate", "reference": ref})
    return m


MATERIALS = [
    mat("spruce-oiled", "Alpine spruce of the horn under linseed oil, yellowed to honey, grey where the hand has rubbed it bare", "Bergfichte des Horns unter Leinöl, honiggelb nachgedunkelt, grau, wo die Hand sie blank gerieben hat", 0.9, 0.5, RHO_SPRUCE, 0.11, 1600, 1.0e10, 7.0e7),
    mat("rattan-binding", "Rattan cane wound turn by turn around the tubes, varnish dulled, frayed at the grip", "Peddigrohr, Windung an Windung um die Rohre gewickelt, der Lack stumpf, am Griff ausgefranst", 0.9, 0.6, RHO_RATTAN, 0.12, 1700, 9.0e9, 6.0e7),
    mat("brass-tarnished", "Brass of the ferrules and tenons, unlacquered, tarnished brown with bright scratches at the joints", "Messing der Zwingen und Zapfen, unlackiert, braun angelaufen mit blanken Kratzern an den Verbindungen", 0.3, 0.55, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "brass-properties"),
    mat("maple-turned", "Turned maple of the mouthpiece, the bell ring and the foot, darkened by lips and ground", "Gedrechselter Ahorn von Mundstück, Becherring und Fuß, von Lippen und Boden nachgedunkelt", 0.9, 0.55, RHO_MAPLE, 0.16, 1600, 1.0e10, 9.0e7),
    mat("linen-tape", "Linen tape of an old repair over a loose stretch of the binding, greyed", "Leinenband einer alten Reparatur über einer losen Strecke der Wicklung, vergraut", 0.9, 0.4, RHO_TAPE, 0.08, 1300, None, None, "emissivities"),
    mat("paint-worn", "Oil paint of the flower band on the bell, rubbed thin and chipped", "Ölfarbe des Blumenbands auf dem Becher, dünn gerieben und abgeplatzt", 0.92, 0.65, 1200, 0.2, 1500, None, None, "emissivities"),
    mat("softwood-raw", "Sawn spruce of the two notched bearers, raw, with pencil marks", "Gesägte Fichte der zwei gekerbten Lagerhölzer, roh, mit Bleistiftmarken", 0.9, 0.5, RHO_SOFT, 0.12, 1600, 1.0e10, 6.0e7),
]


# ---------------------------------------------------------------- rig
def bone(bid, parent, en, de, x, y, z, angle, length, joint, abduction=None, twist=None):
    """🦴️ One bone."""
    b = {"id": bid, "parent": parent, "title": T(en, de), "x": r6(x), "y": r6(y)}
    if z:
        b["z"] = r6(z)
    b["angleDeg"] = r6(angle)
    if abduction:
        b["abductionDeg"] = abduction
    if twist:
        b["twistDeg"] = twist
    b.update({"lengthM": r6(length), "joint": joint})
    return b


FIXED = {"type": "fixed"}
NAMES = {"bell": ("bell tube", "Becherrohr"), "middle": ("middle tube", "Mittelrohr"), "hand": ("hand tube", "Handrohr")}
RIG_BONES = [
    bone("floor", None, "Floor of the depot, later the meadow the horn is played on", "Boden des Lagers, später die Wiese, auf der das Horn gespielt wird", 0, 0, 0, 0, 0, FIXED),
    bone("bearer-a", "floor", "Notched bearer under the narrow ends of the three tubes", "Gekerbtes Lagerholz unter den schmalen Enden der drei Rohre", X_A, 0, 0, 0, 0, FIXED),
    bone("bearer-b", "floor", "Notched bearer under the wide ends of the three tubes", "Gekerbtes Lagerholz unter den weiten Enden der drei Rohre", X_B, 0, 0, 0, 0, FIXED),
]
for _n, _len in (("bell", L_STRAIGHT), ("middle", L_MIDDLE), ("hand", L_HAND)):
    _en, _de = NAMES[_n]
    RIG_BONES.append(bone(f"{_n}-shift", "floor", f"Way of the {_en} along and across the floor from its place on the bearers to its place in the horn", f"Weg des {_de}s längs und quer über den Boden von seinem Platz auf den Lagerhölzern an seinen Platz im Horn", REST[_n][0], Y_AXIS, REST[_n][1], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -3.0, "maxM": 3.0, "swayMinM": -0.6, "swayMaxM": 0.6}))
    RIG_BONES.append(bone(f"{_n}-lift", f"{_n}-shift", f"Lift of the {_en} off the bearers", f"Abheben des {_de}s von den Lagerhölzern", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 2.2}))
    RIG_BONES.append(bone(_n, f"{_n}-lift", f"{_en.capitalize()} from its narrow end towards the bell; pitches down from the player and turns about its axis", f"{_de} vom schmalen Ende zum Becher hin; neigt sich vom Spieler weg nach unten und dreht sich um seine Achse", 0, 0, 0, 0, _len, {"type": "revolute", "minDeg": -60, "maxDeg": 60}))
RIG_BONES.append(bone("bell-cup", "bell", "Bell from the end of the bend to the rim, 60 degrees out of the tube axis", "Becher vom Ende des Bogens bis zum Rand, 60 Grad aus der Rohrachse", ARC_END[0], 0, ARC_END[1], 0, L_CUP, FIXED, abduction=-BEND_DEG))
RIG_BONES.append(bone("foot", "bell", "Support foot under the start of the bend", "Stützfuß unter dem Beginn des Bogens", FOOT_U, 0, 0, 0, 0, FIXED))
RIG_BONES.append(bone("mouthpiece", "hand", "Turned mouthpiece in the ferrule of the hand tube", "Gedrechseltes Mundstück in der Zwinge des Handrohrs", 0, 0, 0, 0, 0, FIXED))


def frames(pose):
    """📐️ World frames (origin, rotation columns u, v, w) of every bone for a pose given as {bone: offset}."""
    def mul(a, b):
        return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]

    def rw(d):
        c, s = math.cos(math.radians(d)), math.sin(math.radians(d))
        return [[c, -s, 0], [s, c, 0], [0, 0, 1]]

    def rv(d):
        c, s = math.cos(math.radians(d)), math.sin(math.radians(d))
        return [[c, 0, -s], [0, 1, 0], [s, 0, c]]

    def ru(d):
        c, s = math.cos(math.radians(d)), math.sin(math.radians(d))
        return [[1, 0, 0], [0, c, s], [0, -s, c]]

    def rot(a, b, t):
        return mul(mul(rw(a), rv(b)), ru(t))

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


def bounds(plist, pose, ids=None):
    """📦️ World bounding box of the solid parts (or of the named ones) in a pose."""
    fr = frames(pose)
    acc = [[], [], []]
    for p in plist:
        if (p.flags.get("texture") or p.only2d) if ids is None else p.id not in ids:
            continue
        for q in p.points():
            for i, c in enumerate(world(fr, p.bone, q)):
                acc[i].append(c)
    return [(min(a), max(a)) for a in acc]


def bone_masses(plist):
    """⚖️ Mass and centre (bone-local) per bone from the parts' masses."""
    acc = {}
    for p in plist:
        if p.mass <= 0:
            continue
        m, s = acc.get(p.bone, (0.0, (0.0, 0.0, 0.0)))
        acc[p.bone] = (m + p.mass, tuple(s[i] + p.mass * p.com[i] for i in range(3)))
    return {b: (m, tuple(c / m for c in s)) for b, (m, s) in acc.items()}


P50 = parts(50)
MASS = bone_masses(P50)
M_TOTAL = sum(m for m, _ in MASS.values())
M_BEARERS = MASS["bearer-a"][0] + MASS["bearer-b"][0]
M_HORN = M_TOTAL - M_BEARERS
KG = {"hand": MASS["hand"][0] + MASS["mouthpiece"][0], "middle": MASS["middle"][0], "bell": MASS["bell"][0] + MASS["bell-cup"][0] + MASS["foot"][0]}


# ---------------------------------------------------------------- poses
def horn(angle, x, y, gaps=(0.0, 0.0), twist=-90.0):
    """📯️ Offsets that join the three tubes on one axis in the centre plane: hand-tube origin at (x, y), pitch `angle` (negative: bell down), the bend turned up; `gaps` pull the two joints apart along the axis."""
    c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    along = {"hand": 0.0, "middle": L_HAND + gaps[0], "bell": L_HAND + gaps[0] + L_MIDDLE + gaps[1]}
    out = {}
    for name, d in along.items():
        out[f"{name}-shift"] = {"dx": r6(x + d * c - REST[name][0]), "dz": r6(Z_HORN - REST[name][1])}
        out[f"{name}-lift"] = {"dy": r6(y + d * s - Y_AXIS)}
        out[name] = {"angleDeg": r6(angle), "twistDeg": twist} if name == "bell" else {"angleDeg": r6(angle)}
    return out


def low(pose, ids):
    """⬇️ Lowest world height of the named 1:50 parts in a pose."""
    return bounds(P50, pose, ids)[1][0]


def on_foot(angle, x, gaps=(0.0, 0.0)):
    """🦶️ The joined horn at a pitch with its foot standing on the ground and the hand-tube origin at x."""
    return horn(angle, x, -low(horn(angle, x, 0.0, gaps), {"foot"}), gaps)


def laid_angle():
    """📐️ Pitch at which the foot and the mouth ferrule both lie on the ground."""
    lo, hi = 0.0, 8.0
    for _ in range(40):
        mid = (lo + hi) / 2
        if low(on_foot(mid, 0.0), {"hand-ferrule-mouth"}) > 0:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


C26, S26 = math.cos(math.radians(PITCH_DEG)), math.sin(math.radians(PITCH_DEG))
HAND_X = MOUTH_X + MP_OUT * C26
PLAYED = on_foot(-PITCH_DEG, HAND_X)
LAID_DEG = laid_angle()
LAID = on_foot(LAID_DEG, HAND_X)
def shifted(pose, dx, dy=0.0):
    """↔️ A pose of the joined horn with each tube moved level along the ground by its own dx and lifted by dy, so a tube that lies on the ground stays on it."""
    out = {k: dict(v) for k, v in pose.items()}
    for name, d in dx.items():
        out[f"{name}-shift"]["dx"] = r6(out[f"{name}-shift"]["dx"] + d)
        out[f"{name}-lift"]["dy"] = r6(out[f"{name}-lift"]["dy"] + dy)
    return out


APART = shifted(LAID, {"hand": -0.16, "middle": 0.0, "bell": 0.16})
ALOFT = shifted(LAID, {"hand": -0.16, "middle": 0.0, "bell": 0.16}, 0.15)
_cc, _cs = math.cos(math.radians(CARRY_DEG)), math.sin(math.radians(CARRY_DEG))
_r_sh = lerp(MIDDLE, SHOULDER_U) + RATTAN
_d_sh = L_HAND + SHOULDER_U
CARRIED = horn(CARRY_DEG, -(_d_sh * _cc + _r_sh * _cs), SHOULDER_Y - _d_sh * _cs + _r_sh * _cc)
MOUTH_Y = world(frames(PLAYED), "mouthpiece", (-MP_OUT, 0.0, 0.0))[1]
REGIONS = ["rattan", "spruce", "brass", "bearers"]


def binding(contacts, breath, sun):
    """🌬️ The thermal binding of every region and of the breath."""
    regions = {}
    for r in REGIONS:
        c = contacts.get(r)
        regions[r] = {"exposedFraction": r6(1 - c[0]) if c else 1, "sunlitFraction": 0 if r == "bearers" else sun}
        if c:
            regions[r]["contact"] = {"fraction": c[0], "tempC": c[1]}
    return {"regions": regions, "emitters": {"breath": breath}}


_rg = lerp(HAND, GRIP_U)
ANCHORS = [
    {"id": "bearer-a-floor", "bone": "bearer-a", "x": 0.0, "y": 0.0, "z": 0.19, "kind": "contact", "title": T("Underside of the first bearer on the floor", "Unterseite des ersten Lagerholzes auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": BEARER_T, "footprintWidthM": BEARER_Z[1] - BEARER_Z[0], "frictionCoefficient": 0.5},
    {"id": "bearer-b-floor", "bone": "bearer-b", "x": 0.0, "y": 0.0, "z": 0.19, "kind": "contact", "title": T("Underside of the second bearer on the floor", "Unterseite des zweiten Lagerholzes auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": BEARER_T, "footprintWidthM": BEARER_Z[1] - BEARER_Z[0], "frictionCoefficient": 0.5},
    {"id": "rim-floor", "bone": "bell-cup", "x": L_CUP, "y": -R_RIM, "kind": "contact", "title": T("Rim of the bell resting on the floor while the bell tube lies on its side", "Becherrand auf dem Boden, solange das Becherrohr auf der Seite liegt"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.03, "footprintWidthM": 0.012, "frictionCoefficient": 0.4},
    {"id": "foot-ground", "bone": "foot", "x": 0.056, "y": 0.0, "z": r6(FOOT_HEEL - 0.056 * TAN), "kind": "contact", "title": T("Sole of the support foot on the ground", "Sohle des Stützfußes auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.088, "footprintWidthM": 2 * FOOT_HALF, "frictionCoefficient": 0.6},
    {"id": "mouth-end-ground", "bone": "hand", "x": 0.015, "y": r6(-(HAND[0][1] + FERRULE)), "kind": "contact", "title": T("Mouth ferrule of the hand tube lying on the ground", "Mundzwinge des Handrohrs auf dem Boden liegend"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.03, "footprintWidthM": 0.01, "frictionCoefficient": 0.5},
    {"id": "hand-grip", "bone": "hand", "x": GRIP_U, "y": r6(-_rg), "kind": "support", "title": T("Left hand under the hand tube where the binding is worn through", "Linke Hand unter dem Handrohr, wo die Wicklung durchgescheuert ist"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.03},
    {"id": "lips", "bone": "mouthpiece", "x": -MP_OUT, "y": 0.0, "kind": "load", "title": T("Lips on the rim of the mouthpiece", "Lippen am Rand des Mundstücks")},
    {"id": "shoulder", "bone": "middle", "x": SHOULDER_U, "y": r6(-_r_sh), "kind": "support", "title": T("Right shoulder under the middle tube", "Rechte Schulter unter dem Mittelrohr"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.10, "footprintWidthM": 0.04},
    {"id": "carry-hand", "bone": "hand", "x": CARRY_HAND_U, "y": r6(lerp(HAND, CARRY_HAND_U) + RATTAN), "kind": "support", "title": T("Right hand on the hand tube in front of the shoulder, holding the horn down", "Rechte Hand auf dem Handrohr vor der Schulter, die das Horn niederhält"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.03},
    {"id": "bell-mouth", "bone": "bell-cup", "x": L_CUP, "y": 0.0, "kind": "emitter", "title": T("Mouth of the bell, where the breath leaves", "Mündung des Bechers, wo der Atem austritt")},
]
LIP_LOAD = {"id": "lip-pressure", "kind": "live", "title": T("Lips pressing on the mouthpiece along the horn, 12 N", "Lippen drücken in Hornrichtung auf das Mundstück, 12 N"), "anchor": "lips", "fxN": round(LIP_N * C26, 2), "fyN": round(-LIP_N * S26, 2), "fzN": 0, "source": "authored-estimate", "reference": "brass-acoustics"}
BEARER_CONTACTS = ["bearer-a-floor", "bearer-b-floor"]
POSES = [
    {"id": "stored", "title": T("Taken apart on the bearers", "Zerlegt auf den Lagerhölzern"), "description": T("The three tubes lie side by side in the V notches of two spruce bearers on the floor of the depot: the bell tube on its side with the rim of the bell touching the floor and its mouth to the room, the middle tube and the hand tube with the mouthpiece behind it.", "Die drei Rohre liegen nebeneinander in den V-Kerben zweier Fichten-Lagerhölzer auf dem Boden des Lagers: das Becherrohr auf der Seite, der Becherrand berührt den Boden, die Mündung zum Raum, dahinter das Mittelrohr und das Handrohr mit dem Mundstück."),
     "bones": {}, "ground": "authored", "contacts": BEARER_CONTACTS + ["rim-floor"], "thermal": binding({"bearers": (0.2, 17)}, 0, 0), "loads": []},
    {"id": "laid-down", "title": T("Put together and laid down", "Zusammengesteckt und abgelegt"), "description": T(f"The tenons sit in their ferrules and the horn lies in the grass, 3.63 m long, on its foot and on the mouth ferrule of the hand tube, {abs(LAID_DEG):.1f} degrees off the level, the bell turned up; the bearers stay where they were.", f"Die Zapfen stecken in ihren Zwingen, und das Horn liegt 3,63 m lang im Gras, auf seinem Fuß und auf der Mundzwinge des Handrohrs, {de(abs(LAID_DEG), 1)} Grad aus der Waagrechten, der Becher nach oben gedreht; die Lagerhölzer bleiben, wo sie waren."),
     "bones": LAID, "ground": "authored", "contacts": BEARER_CONTACTS + ["foot-ground", "mouth-end-ground"], "thermal": binding({"spruce": (0.01, 14)}, 0, 0.4), "loads": []},
    {"id": "carried", "title": T("Carried on the shoulder", "Auf der Schulter getragen"), "description": T("The joined horn rides on the right shoulder under the middle tube at 1.42 m, 8 degrees off the level with the bell ahead and up, the right hand on the hand tube holding it down.", "Das zusammengesteckte Horn liegt auf der rechten Schulter unter dem Mittelrohr auf 1,42 m, 8 Grad aus der Waagrechten mit dem Becher voraus und oben, die rechte Hand auf dem Handrohr hält es nieder."),
     "bones": CARRIED, "ground": "authored", "contacts": BEARER_CONTACTS + ["shoulder", "carry-hand"], "thermal": binding({"rattan": (0.03, 30)}, 0, 0.4), "loads": []},
    {"id": "played", "title": T("Played standing outdoors", "Im Stehen im Freien gespielt"), "description": T(f"The player stands behind the mouthpiece at {MOUTH_Y:.2f} m; the horn falls away 26 degrees to its foot on the ground 3 m ahead, the bell opening forward and up at 34 degrees. The left hand carries the hand tube at the worn grip, the lips press on the mouthpiece, and the breath leaves at the bell.", f"Der Spieler steht hinter dem Mundstück auf {de(MOUTH_Y, 2)} m; das Horn fällt um 26 Grad zu seinem Fuß auf dem Boden 3 m voraus ab, der Becher öffnet sich unter 34 Grad nach vorn oben. Die linke Hand trägt das Handrohr am abgegriffenen Griff, die Lippen drücken auf das Mundstück, und der Atem tritt am Becher aus."),
     "bones": PLAYED, "ground": "authored", "contacts": BEARER_CONTACTS + ["foot-ground", "hand-grip"], "thermal": binding({"spruce": (0.03, 33)}, 1, 0.4), "loads": [LIP_LOAD]},
]


def raise_keys(t0, t1, n):
    """⤴️ Keys that raise the laid horn about its standing foot to the playing pitch, so the foot never leaves or enters the ground."""
    out = []
    for k in range(1, n):
        f = k / n
        e = f * f * (3 - 2 * f)
        out.append({"t": r6(t0 + (t1 - t0) * f), "pose": "played", "ease": "linear", "bones": on_foot(LAID_DEG + (-PITCH_DEG - LAID_DEG) * e, HAND_X)})
    return out


CLIPS = [
    {"id": "carry", "title": T("Put together and shoulder the horn", "Horn zusammenstecken und schultern"), "description": T("The three tubes are lifted off the bearers and lined up on the grass, the bell turned up; the tenons are pushed home, and at 3.4 s the horn is lifted from the grass onto the right shoulder.", "Die drei Rohre werden von den Lagerhölzern gehoben und im Gras in eine Linie gelegt, der Becher nach oben gedreht; die Zapfen werden eingeschoben, und nach 3,4 s wird das Horn aus dem Gras auf die rechte Schulter gehoben."),
     "durationS": 6.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 0.4, "pose": "stored", "ease": "smooth"}, {"t": 1.6, "pose": "laid-down", "ease": "smooth", "bones": ALOFT}, {"t": 2.2, "pose": "laid-down", "ease": "linear", "bones": APART}, {"t": 3.0, "pose": "laid-down", "ease": "linear"}, {"t": 3.4, "pose": "laid-down", "ease": "smooth"}, {"t": 5.2, "pose": "carried", "ease": "smooth"}, {"t": 6.0, "pose": "carried", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 6.0} for a in BEARER_CONTACTS] + [{"anchor": "rim-floor", "fromS": 0, "toS": 0.4}, {"anchor": "foot-ground", "fromS": 2.2, "toS": 3.4}, {"anchor": "mouth-end-ground", "fromS": 2.2, "toS": 3.4}, {"anchor": "shoulder", "fromS": 5.2, "toS": 6.0}, {"anchor": "carry-hand", "fromS": 3.4, "toS": 6.0}],
     "phases": [{"id": "line-up", "fromS": 0, "toS": 2.2, "title": T("Lining up the tubes", "Rohre auslegen")}, {"id": "join", "fromS": 2.2, "toS": 3.4, "title": T("Pushing the tenons home", "Zapfen einschieben")}, {"id": "shoulder", "fromS": 3.4, "toS": 6.0, "title": T("Shouldering", "Schultern")}],
     "events": [{"t": 0.4, "kind": "contact-off", "title": T("Bell leaves the floor", "Becher verlässt den Boden"), "target": "rim-floor"}, {"t": 3.4, "kind": "contact-off", "title": T("Horn leaves the grass", "Horn verlässt das Gras"), "target": "foot-ground"}, {"t": 5.2, "kind": "contact-on", "title": T("Horn settles on the shoulder", "Horn liegt auf der Schulter"), "target": "shoulder"}],
     "tracks": []},
    {"id": "assemble", "title": T("Put together and raise to the lips", "Zusammenstecken und ansetzen"), "description": T("The tubes are lined up on the grass and the tenons pushed home in 3 s; then the player lifts the hand tube while the horn turns about its standing foot, until the mouthpiece is at the lips at 5.6 s.", "Die Rohre werden im Gras ausgelegt und die Zapfen in 3 s eingeschoben; dann hebt der Spieler das Handrohr, während sich das Horn um seinen stehenden Fuß dreht, bis das Mundstück nach 5,6 s an den Lippen ist."),
     "durationS": 6.4, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 0.4, "pose": "stored", "ease": "smooth"}, {"t": 1.6, "pose": "laid-down", "ease": "smooth", "bones": ALOFT}, {"t": 2.2, "pose": "laid-down", "ease": "linear", "bones": APART}, {"t": 3.0, "pose": "laid-down", "ease": "linear"}, {"t": 3.6, "pose": "laid-down", "ease": "linear"}] + raise_keys(3.6, 5.6, 8) + [{"t": 5.6, "pose": "played", "ease": "smooth"}, {"t": 6.4, "pose": "played", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 6.4} for a in BEARER_CONTACTS] + [{"anchor": "rim-floor", "fromS": 0, "toS": 0.4}, {"anchor": "foot-ground", "fromS": 2.2, "toS": 6.4}, {"anchor": "mouth-end-ground", "fromS": 2.2, "toS": 3.6}, {"anchor": "hand-grip", "fromS": 3.6, "toS": 6.4}],
     "phases": [{"id": "line-up", "fromS": 0, "toS": 2.2, "title": T("Lining up the tubes", "Rohre auslegen")}, {"id": "join", "fromS": 2.2, "toS": 3.6, "title": T("Pushing the tenons home", "Zapfen einschieben")}, {"id": "raise", "fromS": 3.6, "toS": 5.6, "title": T("Raising to the lips", "Ansetzen")}, {"id": "ready", "fromS": 5.6, "toS": 6.4, "title": T("Ready to play", "Spielbereit")}],
     "events": [{"t": 0.4, "kind": "contact-off", "title": T("Bell leaves the floor", "Becher verlässt den Boden"), "target": "rim-floor"}, {"t": 2.2, "kind": "contact-on", "title": T("Foot stands on the grass", "Fuß steht im Gras"), "target": "foot-ground"}, {"t": 3.6, "kind": "contact-off", "title": T("Mouth end leaves the grass", "Mundende verlässt das Gras"), "target": "mouth-end-ground"}],
     "tracks": []},
    {"id": "play", "title": T("A call of four phrases", "Ein Ruf aus vier Phrasen"), "description": T("Eight seconds of a slow call: three blown phrases of 1.6 s with the lips pressing 12 N on the mouthpiece and 0.4 l/s of breath leaving at the bell, each followed by a breath of 0.4 s, then a long last note and a rest. Nothing on the horn moves; it stands on its foot.", "Acht Sekunden eines langsamen Rufs: drei geblasene Phrasen von 1,6 s, in denen die Lippen mit 12 N auf das Mundstück drücken und 0,4 l/s Atem am Becher austreten, jede gefolgt von einem Atemzug von 0,4 s, dann ein langer Schlusston und eine Pause. Am Horn bewegt sich nichts; es steht auf seinem Fuß."),
     "durationS": 8.0, "fps": 30, "loop": True, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "played", "ease": "linear"}, {"t": 8.0, "pose": "played", "ease": "linear"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 8.0} for a in BEARER_CONTACTS + ["foot-ground", "hand-grip"]],
     "phases": [{"id": "phrase-1", "fromS": 0, "toS": 2.0, "title": T("First phrase", "Erste Phrase")}, {"id": "phrase-2", "fromS": 2.0, "toS": 4.0, "title": T("Second phrase", "Zweite Phrase")}, {"id": "phrase-3", "fromS": 4.0, "toS": 6.0, "title": T("Third phrase", "Dritte Phrase")}, {"id": "last-note", "fromS": 6.0, "toS": 8.0, "title": T("Last note and rest", "Schlusston und Pause")}],
     "events": [{"t": 1.6, "kind": "load-off", "title": T("Breath", "Atemzug"), "target": "lip-pressure"}, {"t": 2.0, "kind": "load-on", "title": T("Second phrase begins", "Zweite Phrase beginnt"), "target": "lip-pressure"}, {"t": 3.6, "kind": "load-off", "title": T("Breath", "Atemzug"), "target": "lip-pressure"}, {"t": 4.0, "kind": "load-on", "title": T("Third phrase begins", "Dritte Phrase beginnt"), "target": "lip-pressure"}, {"t": 5.6, "kind": "load-off", "title": T("Breath", "Atemzug"), "target": "lip-pressure"}, {"t": 6.0, "kind": "load-on", "title": T("Last note begins", "Schlusston beginnt"), "target": "lip-pressure"}, {"t": 7.4, "kind": "load-off", "title": T("Rest", "Pause"), "target": "lip-pressure"}],
     "tracks": [{"target": t, "ease": e, "keys": [{"t": 0, "v": 1.0}, {"t": 1.6, "v": 1.0}, {"t": 1.7, "v": 0.0}, {"t": 1.9, "v": 0.0}, {"t": 2.0, "v": 1.0}, {"t": 3.6, "v": 1.0}, {"t": 3.7, "v": 0.0}, {"t": 3.9, "v": 0.0}, {"t": 4.0, "v": 1.0}, {"t": 5.6, "v": 1.0}, {"t": 5.7, "v": 0.0}, {"t": 5.9, "v": 0.0}, {"t": 6.0, "v": 1.0}, {"t": 7.4, "v": 1.0}, {"t": 7.5, "v": 0.0}, {"t": 7.9, "v": 0.0}, {"t": 8.0, "v": 1.0}]} for t, e in (("load:lip-pressure", "linear"), ("emitter:breath", "linear"))]},
]

# ---------------------------------------------------------------- thermal
REGION_DATA = {
    "rattan": ("Rattan binding over the three tubes and the bend with its linen tape repair", "Peddigrohrwicklung über den drei Rohren und dem Bogen mit ihrer Leinenbandreparatur", "rattan-binding", 0.05, 7600, "wood-properties", "cylinder"),
    "spruce": ("Bare oiled wood: the spruce of the bell, the worn grip and the bores, the maple of mouthpiece, bell ring and foot", "Blankes geöltes Holz: die Fichte von Becher, abgegriffenem Griff und Bohrungen, der Ahorn von Mundstück, Becherring und Fuß", "spruce-oiled", 0.10, 4800, "wood-properties", "cylinder"),
    "brass": ("Tarnished brass of the ferrules and tenons", "Angelaufenes Messing der Zwingen und Zapfen", "brass-tarnished", 0.05, 6400, "brass-properties", "cylinder"),
    "bearers": ("Raw spruce of the two notched bearers", "Rohe Fichte der zwei gekerbten Lagerhölzer", "softwood-raw", 0.05, 36000, "wood-properties", "horizontal-plate-up"),
}


def thermal_model(areas, present):
    """🌡️ The passive thermal model with the breath of the player leaving at the bell."""
    regions = []
    for rid in REGIONS:
        en, de_, material, lc, cap, ref, geometry = REGION_DATA[rid]
        reg = {"id": rid, "title": T(en, de_), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, 1.0), 4), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.5,
               "layers": [], "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": ref}
        if rid in ("rattan", "spruce", "bearers"):
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    return {
        "environment": {"airTempC": 16, "meanRadiantTempC": 14, "relativeHumidity": 0.6, "windMS": 1.5, "windDirectionDeg": 0, "solarWM2": 500, "diffuseFraction": 0.3, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions,
        "emitters": [{"id": "breath", "kind": "vent", "title": T("Breath of the player leaving at the bell after 3.6 m of cool wooden bore", "Atem des Spielers, der nach 3,6 m kühler Holzbohrung am Becher austritt"), "anchor": "bell-mouth", "directionDeg": round(BEND_DEG - PITCH_DEG), "diameterM": 0.18, "volumeFlowM3S": FLOW, "temperatureRiseK": 3, "vapourKgPerKg": 0.013, "region": "spruce", "source": "authored-estimate", "reference": "brass-acoustics"}],
        "assumptions": [
            T("The alphorn and its bearers are acoustic and passive: rattan, spruce and the bearers each state their nameplate as 0 W passive. The environment is a mountain meadow at 16 degC with 500 W/m2 of sun and 1.5 m/s of wind; stored in the depot the bindings take no sun. The areas are the outer surfaces the air reaches on the 1:50 model, the open bores included; the spruce under the binding is not counted.", "Das Alphorn und seine Lagerhölzer sind akustisch und passiv: Peddigrohr, Fichte und die Lagerhölzer nennen ihr Typenschild als 0 W passiv. Die Umgebung ist eine Bergwiese bei 16 °C mit 500 W/m2 Sonne und 1,5 m/s Wind; im Lager gelagert bekommen die Bindungen keine Sonne. Die Flächen sind die Außenflächen, die die Luft am Modell 1:50 erreicht, die offenen Bohrungen eingeschlossen; die Fichte unter der Wicklung zählt nicht."),
            T("Played: 0.4 l/s of breath (1 to 5 kPa at the lips, exhaled near 34 degC and saturated) cools and loses most of its water along the bore and leaves at the bell about 3 K above the air with 13 g of vapour per kg; the left hand and the lips cover about 3 % of the bare wood at 33 degC. Aged surfaces: the dulled rattan and the grey bare spruce absorb more sun (0.6 and 0.5) than fresh varnished cane, and the tarnished brass emits about 0.3 instead of 0.05 to 0.1 when polished.", "Gespielt: 0,4 l/s Atem (1 bis 5 kPa an den Lippen, nahe 34 °C und gesättigt ausgeatmet) kühlen entlang der Bohrung ab, verlieren den größten Teil ihres Wassers und treten am Becher etwa 3 K über der Luft mit 13 g Dampf je kg aus; die linke Hand und die Lippen bedecken etwa 3 % des blanken Holzes bei 33 °C. Gealterte Oberflächen: das stumpfe Peddigrohr und die graue blanke Fichte absorbieren mehr Sonne (0,6 und 0,5) als frisch lackiertes Rohr, und das angelaufene Messing strahlt etwa 0,3 statt 0,05 bis 0,1 in poliertem Zustand."),
        ],
    }


# ---------------------------------------------------------------- volumes
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
MEMBER = {"mouthpiece": "hand", "foot": "bell"}


def thermal_list(plist, s):
    """🌡️ The thermal list: references to the body solids of every region and the breath outlet inside the rim of the bell."""
    out = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in plist if p.region and not p.flags.get("texture") and not p.only2d]
    f = FEATURE[s]
    out.append({"id": "th-breath", "kind": "box", "bone": "bell-cup", "material": "spruce-oiled", "role": "detail", "tone": 0.2, "size": [r6(f), r6(f), r6(f)], "transform": {"translation": [r6(L_CUP - 0.012 - f / 2), r6(-(0.082 - f / 2)), 0.0]}, "region": "spruce", "tags": ["emitter", "breath"]})
    return out


def wall_radius(bid, u):
    """🎯️ Radius of the middle of the spruce wall of a bone at u, where joint and mass marks sit inside the material."""
    if bid == "bell-cup":
        return lerp(CUP, u) - 0.004
    return lerp(TUBES[bid][0], u) - WALL / 2


def structure_list(plist, s):
    """🏗️ The structure list: the bearers, every tube wall with its binding and ferrules as the member of its bone, joints at the two tenons and at the bell ring, mass marks at the centres of mass, all marks inside the wall."""
    f = FEATURE[s]
    out = [{"id": f"st-{p.id}", "of": p.id, "member": MEMBER.get(p.bone, p.bone), "part": "member"} for p in plist if p.region and p.structural and not p.flags.get("texture") and not p.only2d]
    jr = r6(0.6 * f)
    if s <= 200:
        for bid, u, en in (("middle", 0.025, "hand-tenon"), ("bell", 0.025, "middle-tenon"), ("bell-cup", 0.004, "bell-ring")):
            out.append({"id": f"joint-{en}", "kind": "ellipsoid", "bone": bid, "material": "brass-tarnished" if bid != "bell-cup" else "maple-turned", "role": "detail", "tone": 0.25, "radii": [jr] * 3, "transform": {"translation": [r6(u), r6(wall_radius(bid, u)), 0.0]}, "member": bid, "part": "joint"})
    for bid, (m, c) in MASS.items():
        if bid in ("mouthpiece", "foot"):
            continue
        at = [0.0, 0.04, 0.19] if bid.startswith("bearer") else [r6(c[0]), r6(wall_radius(bid, c[0])), 0.0]
        out.append({"id": f"mass-{bid}", "kind": "ellipsoid", "bone": bid, "material": "softwood-raw" if bid.startswith("bearer") else "spruce-oiled", "role": "detail", "tone": 0.2, "radii": [jr] * 3, "transform": {"translation": at}, "member": bid, "part": "mass"})
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature, every tube hollow: the three spruce walls of 7 mm as revolved shells with their true bores (16 to 76 mm), the rattan binding as 3 mm sleeves over them, interrupted at the left-hand grip of the hand tube where it is worn through to the wood (0.42 to 0.52 m) and covered on the middle tube by a 70 mm band of linen tape 1.2 mm proud; brass ferrules of 2 mm at the mouth end and at both sockets, brass tenons of 50 mm at the wide ends of hand and middle tube; the turned maple mouthpiece with its cup; the bend of 60 degrees at 0.30 m radius as the two hollowed halves it is glued from, wood and binding each as a pair of half shells; the turned maple ring, the bare bell as a hollow shell of 7 to 8 mm flaring to 200 mm, and the sawn maple foot with its worn heel. The rubbed flower band of the bell is a texture solid. Two bearers with chamfered edges and three V notches cut to the radius of each tube.", "Körper für das Merkmal von 7,5 mm, jedes Rohr hohl: die drei Fichtenwände von 7 mm als Rotationsschalen mit ihren wahren Bohrungen (16 bis 76 mm), die Peddigrohrwicklung als 3-mm-Hülsen darüber, am Griff der linken Hand auf dem Handrohr unterbrochen, wo sie bis aufs Holz durchgescheuert ist (0,42 bis 0,52 m), und auf dem Mittelrohr von einem 70 mm breiten, 1,2 mm auftragenden Leinenband überdeckt; Messingzwingen von 2 mm am Mundende und an beiden Buchsen, Messingzapfen von 50 mm an den weiten Enden von Hand- und Mittelrohr; das gedrechselte Ahornmundstück mit Kessel; der Bogen von 60 Grad mit 0,30 m Radius als die zwei ausgehöhlten Hälften, aus denen er verleimt ist, Holz und Wicklung je als Paar von Halbschalen; der gedrechselte Ahornring, der blanke Becher als Hohlschale von 7 bis 8 mm, auf 200 mm ausladend, und der gesägte Ahornfuß mit abgelaufener Ferse. Das abgeriebene Blumenband des Bechers ist ein Texturkörper. Zwei Lagerhölzer mit gefasten Kanten und drei V-Kerben, auf den Radius jedes Rohrs geschnitten."),
        T("Thermal: references to the body solids of four regions (rattan with its tape, bare wood, brass, bearers) and the breath outlet inside the rim of the bell, tagged for its emitter. Structure: the bearers, every wall with binding, ferrules and tenons as the member of its tube, the mouthpiece with the hand tube, the foot with the bell tube, joints at the two tenons and the bell ring, mass marks at the centres of mass.", "Thermik: Verweise auf die Körper von vier Regionen (Peddigrohr mit seinem Band, blankes Holz, Messing, Lagerhölzer) und der Atemauslass innen am Becherrand, für seinen Emitter markiert. Tragwerk: die Lagerhölzer, jede Wand mit Wicklung, Zwingen und Zapfen als Stab ihres Rohrs, das Mundstück beim Handrohr, der Fuß beim Becherrohr, Gelenke an den zwei Zapfen und am Becherring, Massemarken in den Schwerpunkten."),
    ],
    100: [
        T("Body for the 15 mm feature, still hollow throughout: each tube a spruce wall under one rattan sleeve, the worn grip and the tape band merged into the sleeve; the sockets as brass rings, each tenon with its end ferrule as one stepped brass sleeve, the mouthpiece a solid turned body; the bend as wood and binding half shells of six facets, the bell ring turned into the profile of the hollow bell, the foot a plain wedge; bearers without chamfers.", "Körper für das Merkmal von 15 mm, weiterhin durchgehend hohl: jedes Rohr eine Fichtenwand unter einer Peddigrohrhülse, der abgegriffene Griff und das Leinenband in der Hülse aufgegangen; die Buchsen als Messingringe, jeder Zapfen mit seiner Endzwinge als eine gestufte Messinghülse, das Mundstück ein voller Drehkörper; der Bogen als Halbschalen aus Holz und Wicklung mit sechs Facetten, der Becherring in das Profil des hohlen Bechers gedreht, der Fuß ein schlichter Keil; Lagerhölzer ohne Fasen."),
        T("Thermal and structure follow the body; joints and mass marks measure 18 mm and sit inside the walls.", "Thermik und Tragwerk folgen dem Körper; Gelenke und Massemarken messen 18 mm und sitzen in den Wänden."),
    ],
    200: [
        T("Body for the 30 mm feature: the hand tube with its mouthpiece one turned cone and its tenon a stepped brass body; middle tube, bell tube and bend stay hollow, each a spruce wall under its rattan sleeve, with brass socket rings and a stepped tenon sleeve; the hollow bell in four profile points; the foot a wedge; the bearers plain battens the tubes are sunk into instead of notched.", "Körper für das Merkmal von 30 mm: das Handrohr mit seinem Mundstück ein gedrehter Kegel und sein Zapfen ein gestufter Messingkörper; Mittelrohr, Becherrohr und Bogen bleiben hohl, je eine Fichtenwand unter ihrer Peddigrohrhülse, mit Messingbuchsen und gestufter Zapfenhülse; der hohle Becher in vier Profilpunkten; der Fuß ein Keil; die Lagerhölzer schlichte Latten, in die die Rohre eingesenkt statt gekerbt sind."),
        T("Thermal follows the body in all four regions. Structure: bearers, walls, sleeves and brass as members, joints of 36 mm at the tenons and the ring.", "Thermik folgt dem Körper in allen vier Regionen. Tragwerk: Lagerhölzer, Wände, Hülsen und Messing als Stäbe, Gelenke von 36 mm an den Zapfen und am Ring."),
    ],
    500: [
        T("Body for the 75 mm feature. Widening, stated: the hand tube (30 to 42 mm) and the middle tube (44 to 62 mm) are each one cylinder of 75 mm (the hand tube widened upwards only at its mouth end, its centre line rising 23 mm there, so that its underside stays the underside of the real ferrule and it lies on the ground, not in it, when the horn is laid down), the two sockets brass bands widened to 75 mm of length, the bearers widened from 50 to 75 mm, so the three tubes lie as one compact bundle; the bell tube and the bend keep their hollow wall under the binding at 77 to 96 mm, and the bell stays a hollow shell flaring to its true 200 mm, which keeps the characteristic hook of the outline. Foot, mouthpiece, end ferrules and tenons are left out.", "Körper für das Merkmal von 75 mm. Verbreiterung, ausdrücklich: das Handrohr (30 bis 42 mm) und das Mittelrohr (44 bis 62 mm) sind je ein Zylinder von 75 mm (das Handrohr am Mundende nur nach oben verbreitert, seine Mittellinie steigt dort um 23 mm, so dass seine Unterseite die der wirklichen Zwinge bleibt und es beim abgelegten Horn auf dem Boden liegt, nicht darin), die zwei Buchsen auf 75 mm Länge verbreiterte Messingbänder, die Lagerhölzer von 50 auf 75 mm verbreitert, so dass die drei Rohre als kompaktes Bündel liegen; Becherrohr und Bogen behalten ihre hohle Wand unter der Wicklung mit 77 bis 96 mm, und der Becher bleibt eine Hohlschale, die auf ihre wahren 200 mm auslädt und so den kennzeichnenden Haken des Umrisses hält. Fuß, Mundstück, Endzwingen und Zapfen entfallen."),
        T("Thermal follows the body in all four regions. Structure: bearers, cylinders, walls, sleeves and bell as members, mass marks of 90 mm, no joint marks.", "Thermik folgt dem Körper in allen vier Regionen. Tragwerk: Lagerhölzer, Zylinder, Wände, Hülsen und Becher als Stäbe, Massemarken von 90 mm, keine Gelenkmarken."),
    ],
}


def volume(s):
    """🧊️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist if not p.only2d], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.2, "texture": 0.13, "glazing": None, "ground": 0.25},
        200: {"body": 0.2, "detail": 0.2, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.18, "detail": 0.18, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
WINDING = T("Turns of the rattan binding across the tube", "Windungen der Peddigrohrwicklung quer zum Rohr")
HATCHES = {50: [{"id": "winding", "title": WINDING, "pattern": "lines", "angleDeg": 90, "spacingMm": 0.6, "penMm": 0.1}], 100: [{"id": "winding", "title": WINDING, "pattern": "lines", "angleDeg": 90, "spacingMm": 0.7, "penMm": 0.1}], 200: [], 500: []}


def stroke(sid, bone_id, points, closed=False, pen=0.1, tone=0.35):
    """🖊️ One hand-drawn stroke of a single view on a bearer (a fixed bone, so a flat shape is exact in every pose)."""
    return {"id": sid, "bone": bone_id, "role": "texture", "z": 9.0, "filled": False, "tone": tone, "material": "softwood-raw", "penMm": pen, "kind": "poly", "points": pts(points), "closed": closed}


def strokes(s, view):
    """🖊️ The inner line work of one view, drawn by hand for that view alone: growth rings on the end grain in the side elevation, long grain on the face in the front elevation, saw and pencil marks on the tops in the plan."""
    out = []
    if s > 100:
        return out
    pen = 0.1 if s == 50 else 0.13
    for b, x in (("bearer-a", X_A), ("bearer-b", X_B)):
        if view == "elevation":
            rings = [[(-0.022, 0.018), (-0.008, 0.026), (0.008, 0.024), (0.022, 0.014)], [(-0.022, 0.040), (-0.006, 0.050), (0.010, 0.047), (0.022, 0.036)], [(-0.022, 0.064), (-0.004, 0.074), (0.012, 0.070), (0.022, 0.060)]]
            for k, ring in enumerate(rings if s == 50 else rings[1:2]):
                out.append(stroke(f"{b}-ring-{k + 1}", b, ring, pen=pen))
        elif view == "front" and b == "bearer-b":
            out.append(stroke(f"{b}-grain-1", b, [(0.004, 0.011), (0.120, 0.013), (0.250, 0.010), (0.378, 0.013)], pen=pen))
            if s == 50:
                out.append(stroke(f"{b}-grain-2", b, [(0.010, 0.026), (0.150, 0.029), (0.300, 0.025), (0.372, 0.027)], pen=pen))
                out.append(stroke(f"{b}-knot", b, [(0.176, 0.040), (0.184, 0.036), (0.192, 0.040), (0.184, 0.045)], closed=True, pen=pen))
        elif view == "plan":
            out.append(stroke(f"{b}-saw-1", b, [(x - 0.021, 0.160), (x + 0.021, 0.163)], pen=pen))
            if s == 50:
                out.append(stroke(f"{b}-saw-2", b, [(x - 0.021, 0.186), (x + 0.021, 0.189)], pen=pen))
                out.append(stroke(f"{b}-pencil", b, [(x - 0.012, 0.371), (x + 0.012, 0.383)], pen=pen))
                out.append(stroke(f"{b}-pencil-cross", b, [(x - 0.012, 0.383), (x + 0.012, 0.371)], pen=pen))
    return out


NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}
JOINED_RANK = {"hand": 1, "mouthpiece": 1, "middle": 2, "bell": 3, "bell-cup": 3, "foot": 3}


def representation(s, decisions):
    """🗺️ One authored representation: the solid-placed shapes of the parts in each view, painted farthest first by the nearest point of the part at rest, every sleeve, ferrule and tenon directly after the tube wall it sits on and every mark directly after the part it lies on, and over them the strokes drawn for that view alone. Seen from ahead the three tubes never overlap at rest, so there they keep the order of the joined horn: hand tube, middle tube, bell tube in front."""
    plist = [p for p in parts(s) if not p.only3d]
    fr = frames({})
    geometry = {}
    for view, near in NEARNESS.items():
        shown = [p for p in plist if p.views is None or view in p.views]

        index = {p.id: k for k, p in enumerate(shown)}

        def key(k):
            p = shown[k]
            wall = f"{p.bone}-wood"
            host = p.over or (wall if p.kind == "rh" and p.bone in TUBES and wall in index and p.id != wall else None)
            if host:
                return key(index[host]) + (k,)
            nearest = max(near(world(fr, p.bone, x)) for x in p.points())
            return (JOINED_RANK.get(p.bone, 0) if view == "front" else 0, round(nearest, 4), k)
        geometry[view] = [shown[k].shape(2.0 + rank * 0.01) for rank, k in enumerate(sorted(range(len(shown)), key=key))] + strokes(s, view)
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": HATCHES[s], "geometry": geometry, "decisions": decisions}


REP_DECISIONS = {
    50: {
        "silhouette": T("The horn as it lies in the depot: three tubes side by side in the notches of two bearers, the bell tube in front on its side with the bell hooking 0.42 m out towards the viewer, its rim on the floor and its dark mouth open to the room. Every part is drawn as the solid it is and placed with its bone, so the 3.63 m horn of the played pose reads right in all three views.", "Das Horn, wie es im Lager liegt: drei Rohre nebeneinander in den Kerben zweier Lagerhölzer, das Becherrohr vorn auf der Seite, der Becher hakt 0,42 m zum Betrachter hin aus, sein Rand auf dem Boden, die dunkle Mündung zum Raum offen. Jedes Teil ist als der Körper gezeichnet, der es ist, und mit seinem Knochen platziert, so dass das 3,63 m lange Horn der Spielpose in allen drei Ansichten stimmt."),
        "retained": T("Spruce walls, rattan sleeves with the bare worn grip, the tape repair, four brass ferrules and two tenons, mouthpiece, bend, bell ring, bell, foot with worn heel; the rubbed flower band, the shadows in the bell and in the open bores; bearers with chamfers and notches.", "Fichtenwände, Peddigrohrhülsen mit dem blanken, abgegriffenen Griff, die Bandreparatur, vier Messingzwingen und zwei Zapfen, Mundstück, Bogen, Becherring, Becher, Fuß mit abgelaufener Ferse; das abgeriebene Blumenband, die Schatten im Becher und in den offenen Bohrungen; Lagerhölzer mit Fasen und Kerben."),
        "merged": T("The single turns of the cane are a line hatch across the tubes; the flowers of the band are gone: a darker band with a paler strip rubbed out of its middle.", "Die einzelnen Windungen des Rohrs sind eine Linienschraffur quer zu den Rohren; die Blumen des Bands sind verschwunden: ein dunkleres Band mit einem helleren, ausgeriebenen Streifen in der Mitte."),
        "omitted": T("Cork or thread lapping of the tenons, the screws of the foot, the cup throat of the mouthpiece.", "Kork- oder Fadenwicklung der Zapfen, die Schrauben des Fußes, die Seele des Mundstücks."),
        "thinElements": T("Ferrule steps of 2 mm, binding steps of 3 mm and the tape step of 1.2 mm read through the 0.18 to 0.25 mm pens; the glue seam, the frayed ends of the binding and the tape turns are 0.1 mm strokes.", "Zwingenstufen von 2 mm, Wicklungsstufen von 3 mm und die Bandstufe von 1,2 mm lesen sich über die Stifte von 0,18 bis 0,25 mm; die Leimfuge, die ausgefransten Enden der Wicklung und die Bandwindungen sind Striche von 0,1 mm."),
        "hatching": T("Line hatch at 90 degrees, 0.6 mm apart, on every rattan sleeve: the turns of the binding. Each view has its own line work besides: the side elevation the glue seam of the two halves along bell tube and bell and the growth rings on the end grain of the bearers; the front elevation the long grain and a knot on the bearer face; the plan the seam in the bare grip, saw marks and a pencil cross on the bearer tops.", "Linienschraffur unter 90 Grad im Abstand von 0,6 mm auf jeder Peddigrohrhülse: die Windungen der Wicklung. Dazu hat jede Ansicht ihr eigenes Linienwerk: die Seitenansicht die Leimfuge der zwei Hälften längs Becherrohr und Becher und die Jahrringe am Hirnholz der Lagerhölzer; die Vorderansicht die Längsmaserung und einen Ast auf der Lagerholzfläche; der Grundriss die Fuge im blanken Griff, Sägespuren und ein Bleistiftkreuz auf den Lagerholzoberseiten."),
        "styles": T("Body pen 0.25 mm, detail 0.18 mm, texture 0.1 mm, ground 0.35 mm; linen tape lightest, bare spruce light, raw bearers and maple a step darker, rattan middle, tarnished brass darker, the shadows in bell and bores near black.", "Körperstift 0,25 mm, Detail 0,18 mm, Textur 0,1 mm, Boden 0,35 mm; Leinenband am hellsten, blanke Fichte hell, rohe Lagerhölzer und Ahorn eine Stufe dunkler, Peddigrohr mittel, angelaufenes Messing dunkler, die Schatten in Becher und Bohrungen fast schwarz."),
        "overlays": T("Four regions: rattan binding with its tape, bare wood (spruce and maple), brass and bearers; each drawn body shape names its region.", "Vier Regionen: Peddigrohrwicklung mit ihrem Band, blankes Holz (Fichte und Ahorn), Messing und Lagerhölzer; jede gezeichnete Körperform nennt ihre Region."),
    },
    100: {
        "silhouette": T("Three wrapped tubes on two notched bearers and the hooked bell with its open mouth, generalised for 1:100.", "Drei umwickelte Rohre auf zwei gekerbten Lagerhölzern und der ausgehakte Becher mit offener Mündung, für 1:100 verallgemeinert."),
        "retained": T("One wrapped shell per tube, socket rings, tenon sleeves, mouthpiece, bend, bell with its ring, foot, the shadow in the bell, bearers.", "Eine umwickelte Schale je Rohr, Buchsenringe, Zapfenhülsen, Mundstück, Bogen, Becher mit Ring, Fuß, der Schatten im Becher, Lagerhölzer."),
        "merged": T("Wall and binding into one shell; worn grip, tape and mouth ferrule into the tubes; end ferrule and tenon into one sleeve; bell ring into the bell.", "Wand und Wicklung zu einer Schale; abgegriffener Griff, Band und Mundzwinge in die Rohre; Endzwinge und Zapfen zu einer Hülse; Becherring in den Becher."),
        "omitted": T("Flower band, seams, frayed ends, bore shadows, chamfers.", "Blumenband, Fugen, ausgefranste Enden, Bohrungsschatten, Fasen."),
        "thinElements": T("Tenons of 30 and 50 mm and the foot of 36 mm at true size through the 0.2 mm pen.", "Zapfen von 30 und 50 mm und der Fuß von 36 mm in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("Line hatch at 90 degrees, 0.7 mm apart, on the wrapped tubes. One growth ring per bearer in the side elevation, one grain line in the front elevation, one saw mark per bearer in the plan.", "Linienschraffur unter 90 Grad im Abstand von 0,7 mm auf den umwickelten Rohren. Ein Jahrring je Lagerholz in der Seitenansicht, eine Maserlinie in der Vorderansicht, eine Sägespur je Lagerholz im Grundriss."),
        "styles": T("Body and detail pen 0.2 mm, texture 0.13 mm, ground 0.25 mm.", "Körper- und Detailstift 0,2 mm, Textur 0,13 mm, Boden 0,25 mm."),
        "overlays": T("Four regions: rattan binding with its tape, bare wood (spruce and maple), brass and bearers; each drawn body shape names its region.", "Vier Regionen: Peddigrohrwicklung mit ihrem Band, blankes Holz (Fichte und Ahorn), Messing und Lagerhölzer; jede gezeichnete Körperform nennt ihre Region."),
    },
    200: {
        "silhouette": T("Three slim cones on two battens and the bell hooking out with its open mouth.", "Drei schlanke Kegel auf zwei Latten und der aushakende Becher mit offener Mündung."),
        "retained": T("One cone or sleeve per tube, brass rings and tenons, bend, hollow bell with its shadow, foot, bearers.", "Ein Kegel oder eine Hülse je Rohr, Messingringe und Zapfen, Bogen, hohler Becher mit Schatten, Fuß, Lagerhölzer."),
        "merged": T("Mouthpiece and mouth ferrule into the hand tube, each end ferrule into its tenon; the notches into plain battens.", "Mundstück und Mundzwinge in das Handrohr, jede Endzwinge in ihren Zapfen; die Kerben in schlichte Latten."),
        "omitted": T("All detail, hatch and line work.", "Alle Details, Schraffur und Linienwerk."),
        "thinElements": T("The hand tube of 36 to 48 mm and the foot of 36 mm at true size through the 0.2 mm pen.", "Das Handrohr von 36 bis 48 mm und der Fuß von 36 mm in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None; the tubes read through tone alone.", "Keine; die Rohre lesen sich allein über den Ton."),
        "styles": T("Body and detail pen 0.2 mm, ground 0.25 mm.", "Körper- und Detailstift 0,2 mm, Boden 0,25 mm."),
        "overlays": T("Four regions: rattan binding with its tape, bare wood (spruce and maple), brass and bearers; each drawn body shape names its region.", "Vier Regionen: Peddigrohrwicklung mit ihrem Band, blankes Holz (Fichte und Ahorn), Messing und Lagerhölzer; jede gezeichnete Körperform nennt ihre Region."),
    },
    500: {
        "silhouette": T("One compact bundle with a hook: three bars on two blocks and the bell flaring to its true 200 mm at the end of the bend. Hand and middle tube are widened from 30 to 62 mm to bars of 75 mm and the bearers from 50 to 75 mm, because lines 0.06 to 0.12 mm thick would not print.", "Ein kompaktes Bündel mit Haken: drei Stäbe auf zwei Klötzen und der Becher, der am Ende des Bogens auf seine wahren 200 mm auslädt. Hand- und Mittelrohr sind von 30 bis 62 mm auf Stäbe von 75 mm und die Lagerhölzer von 50 auf 75 mm verbreitert, weil Linien von 0,06 bis 0,12 mm Dicke nicht drucken würden."),
        "retained": T("Three bars, two brass bands, bend, hollow bell, two blocks.", "Drei Stäbe, zwei Messingbänder, Bogen, hohler Becher, zwei Klötze."),
        "merged": T("Each tube with mouthpiece, end ferrule and tenon into one bar.", "Jedes Rohr mit Mundstück, Endzwinge und Zapfen zu einem Stab."),
        "omitted": T("Foot, bell shadow, all detail.", "Fuß, Becherschatten, alle Details."),
        "thinElements": T("Nothing is thinner than 75 mm except the wall of the bell, which is drawn as its filled outline.", "Nichts ist dünner als 75 mm außer der Becherwand, die als ihr gefüllter Umriss gezeichnet ist."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.18 mm, ground 0.25 mm.", "Körperstift 0,18 mm, Boden 0,25 mm."),
        "overlays": T("Four regions: rattan binding with its tape, bare wood (spruce and maple), brass and bearers; each drawn body shape names its region.", "Vier Regionen: Peddigrohrwicklung mit ihrem Band, blankes Holz (Fichte und Ahorn), Messing und Lagerhölzer; jede gezeichnete Körperform nennt ihre Region."),
    },
}


# ---------------------------------------------------------------- rig masses and sections
def finish_rig():
    """🦴️ Masses and sections into the rig."""
    by = {b["id"]: b for b in RIG_BONES}
    for bid, (m, c) in MASS.items():
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": "alphorn-making"}
    for name, (profile, length) in TUBES.items():
        ro = lerp(profile, length / 2)
        ri = ro - WALL
        en, de_ = NAMES[name]
        by[name]["section"] = {"areaM2": float(f"{math.pi * (ro * ro - ri * ri):.4e}"), "secondMomentM4": float(f"{math.pi / 4 * (ro ** 4 - ri ** 4):.4e}"), "extremeFibreM": r6(ro), "material": "spruce-oiled", "title": T(f"{en.capitalize()} at mid length: spruce tube {2000 * ro:.0f} mm with a {2000 * ri:.0f} mm bore", f"{de_} in der Mitte: Fichtenrohr {2000 * ro:.0f} mm mit {2000 * ri:.0f} mm Bohrung")}
    by["bell-cup"]["section"] = {"areaM2": float(f"{math.pi * (0.06 ** 2 - 0.052 ** 2):.4e}"), "secondMomentM4": float(f"{math.pi / 4 * (0.06 ** 4 - 0.052 ** 4):.4e}"), "extremeFibreM": 0.06, "material": "spruce-oiled", "title": T("Bell at mid length: spruce shell 120 mm with an 8 mm wall", "Becher in der Mitte: Fichtenschale 120 mm mit 8 mm Wand")}


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T("Stored, each bearer rests flat on the floor and carries the three tubes in its notches, and the rim of the bell touches the floor; laid down, the joined horn spans 3.1 m between its foot and the mouth ferrule; carried, the right shoulder under the middle tube and the right hand on the hand tube are pins; played, the foot stands on the ground, the left hand carries the hand tube at the worn grip as a pin, and the lips press 12 N along the horn. The brass tenons carry the bending across the two joints.", "Gelagert liegt jedes Lagerholz flach auf dem Boden und trägt die drei Rohre in seinen Kerben, und der Becherrand berührt den Boden; abgelegt spannt das zusammengesteckte Horn 3,1 m zwischen Fuß und Mundzwinge; getragen sind die rechte Schulter unter dem Mittelrohr und die rechte Hand auf dem Handrohr Gelenke; gespielt steht der Fuß auf dem Boden, die linke Hand trägt das Handrohr am abgegriffenen Griff als Gelenk, und die Lippen drücken mit 12 N in Hornrichtung. Die Messingzapfen übertragen die Biegung über die zwei Verbindungen."),
        T("The solver treats the asset as one rigid body, so the split between the bearers on the floor and the supports of the horn follows its equal-stiffness assumption, not two separate bodies. Masses are shell volumes times density (spruce 430, rattan 550, maple 650, brass 8530, bearers 450 kg/m3).", "Der Löser behandelt das Asset als einen starren Körper, daher folgt die Aufteilung zwischen den Lagerhölzern am Boden und den Auflagern des Horns seiner Annahme gleicher Steifigkeit, nicht zwei getrennten Körpern. Massen sind Schalenvolumen mal Dichte (Fichte 430, Peddigrohr 550, Ahorn 650, Messing 8530, Lagerhölzer 450 kg/m3)."),
    ],
    "clinical": False,
}
STANDARDS_EN = "Standards and literature are cited from general knowledge; the documents were not opened for this model."
STANDARDS_DE = "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."


def build(areas):
    """🏗️ Assembles and writes the document."""
    finish_rig()
    bx, by_, bz = bounds(P50, {})
    px, py, pz = bounds(P50, PLAYED, {p.id for p in P50 if not p.bone.startswith("bearer") and not p.only2d and not p.flags.get("texture")})
    asset = {
        "id": "used-alphorn",
        "category": "objects",
        "title": T("Used Alphorn", "Gebrauchtes Alphorn"),
        "summary": T(
            f"A second-hand three-part alphorn in F as a used-instrument dealer offers it again, cleaned and oiled: hand tube, middle tube and bell tube of alpine spruce, 3.63 m long when joined with its turned maple mouthpiece, wound with rattan between tarnished brass ferrules, the bell flaring to 200 mm behind a turned ring, a maple foot under the bend; {M_HORN:.2f} kg. The binding is worn through to the bare wood where the left hand holds the hand tube, a loose stretch on the middle tube is bound with linen tape, the painted flower band of the bell is rubbed thin, and the heel of the foot is worn round. Taken apart, the three tubes lie in the notches of two spruce bearers ({bx[1] - bx[0]:.2f} x {bz[1] - bz[0]:.2f} m). Poses: taken apart on the bearers, put together and laid down, carried on the shoulder, played standing outdoors.",
            f"Ein gebrauchtes dreiteiliges Alphorn in F, wie es ein Gebrauchtinstrumentenhandel wieder anbietet, gereinigt und geölt: Handrohr, Mittelrohr und Becherrohr aus Bergfichte, zusammengesteckt mit dem gedrechselten Ahornmundstück 3,63 m lang, zwischen angelaufenen Messingzwingen mit Peddigrohr umwickelt, der Becher hinter einem gedrechselten Ring auf 200 mm ausladend, ein Ahornfuß unter dem Bogen; {de(M_HORN, 2)} kg. Die Wicklung ist dort, wo die linke Hand das Handrohr hält, bis aufs blanke Holz durchgescheuert, eine lose Strecke am Mittelrohr ist mit Leinenband gebunden, das gemalte Blumenband des Bechers ist dünn gerieben, und die Ferse des Fußes ist rund gelaufen. Zerlegt liegen die drei Rohre in den Kerben zweier Fichten-Lagerhölzer ({de(bx[1] - bx[0], 2)} x {de(bz[1] - bz[0], 2)} m). Posen: zerlegt auf den Lagerhölzern, zusammengesteckt und abgelegt, auf der Schulter getragen, im Stehen im Freien gespielt."),
        "tags": [tag(t) for t in TAG_IDS],
        "provenance": {"author": "Semio staffage authors (used and reclaimed completion, row 44)", "method": "handcrafted", "created": "2026-12-24", "references": REFS,
                       "notes": T(
                           f"Alphorn in F (Hornbostel-Sachs 423.121.12), three parts: hand tube 1.18 m, middle tube 1.20 m, bell tube 1.20 m along its centre line (0.636 m straight, a bend of 60 degrees at 0.30 m radius, a bell of 0.25 m), mouthpiece 55 mm proud: 3.63 m in all; outer diameters 30 to 42, 44 to 62 and 64 to 90 mm, wall 7 mm, bell 200 mm; masses {KG['hand']:.2f}, {KG['middle']:.2f} and {KG['bell']:.2f} kg from shell volume times density, {M_HORN:.2f} kg together; the two bearers {M_BEARERS:.2f} kg. Total length, hand-tube length, bell diameter, wall and the mass range of 2.1 kg unwrapped to 3.5 kg wrapped are the figures of the search summaries of two retailer listings (literature); every other dimension is an authored estimate. {STANDARDS_EN} Traces of use: binding worn through at the grip, a linen tape repair, a rubbed flower band, tarnished brass, a worn foot. Nothing that stops the horn from being played.",
                           f"Alphorn in F (Hornbostel-Sachs 423.121.12), drei Teile: Handrohr 1,18 m, Mittelrohr 1,20 m, Becherrohr 1,20 m längs seiner Mittellinie (0,636 m gerade, ein Bogen von 60 Grad mit 0,30 m Radius, ein Becher von 0,25 m), Mundstück 55 mm vorstehend: zusammen 3,63 m; Außendurchmesser 30 bis 42, 44 bis 62 und 64 bis 90 mm, Wand 7 mm, Becher 200 mm; Massen {de(KG['hand'], 2)}, {de(KG['middle'], 2)} und {de(KG['bell'], 2)} kg aus Schalenvolumen mal Dichte, zusammen {de(M_HORN, 2)} kg; die zwei Lagerhölzer {de(M_BEARERS, 2)} kg. Gesamtlänge, Handrohrlänge, Becherdurchmesser, Wand und der Massenbereich von 2,1 kg unumwickelt bis 3,5 kg umwickelt sind die Angaben der Suchzusammenfassungen zweier Händlerangebote (literature); jedes andere Maß ist eine Schätzung der Autoren. {STANDARDS_DE} Gebrauchsspuren: am Griff durchgescheuerte Wicklung, eine Reparatur mit Leinenband, ein abgeriebenes Blumenband, angelaufenes Messing, ein abgelaufener Fuß. Nichts, was das Spielen verhindert.")},
        "dimensions": {"heightM": round(by_[1], 3), "widthM": round(bx[1] - bx[0], 3), "depthM": round(bz[1] - bz[0], 3), "massKg": round(M_TOTAL, 3)},
        "materials": MATERIALS,
        "rig": {"kind": "mechanical", "root": "floor", "bones": RIG_BONES},
        "anchors": ANCHORS,
        "representations": {str(s): representation(s, REP_DECISIONS[s]) for s in (50, 100, 200, 500)},
        "symbols": [],
        "poses": POSES,
        "clips": CLIPS,
        "thermal": thermal_model(areas, None),
        "structure": STRUCTURE,
        "volumes": {str(s): volume(s) for s in (50, 100, 200, 500)},
        "presentation": {"defaultPose": "stored", "defaultClip": "assemble", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] kg {KG} horn {M_HORN:.3f} bearers {M_BEARERS:.3f} total {M_TOTAL:.3f}")
    print(f"[DEBUG] stored bounds x {bx} y {by_} z {bz}")
    print(f"[DEBUG] played horn bounds x {px} y {py} z {pz} mouth y {MOUTH_Y:.3f} laid {LAID_DEG:.3f} deg")
    print(f"[DEBUG] parts kg { {p.id: round(p.mass, 3) for p in P50 if p.mass} }")
    print(f"[DEBUG] played lows { {p.id: round(low(PLAYED, {p.id}), 4) for p in P50 if not p.only2d and low(PLAYED, {p.id}) < 0.02} }")
    print(f"[DEBUG] carried bounds {bounds(P50, CARRIED)}")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} body {len([p for p in pl if not p.only2d])} thermal {len(thermal_list(pl, s))} structure {len(structure_list(pl, s))}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
