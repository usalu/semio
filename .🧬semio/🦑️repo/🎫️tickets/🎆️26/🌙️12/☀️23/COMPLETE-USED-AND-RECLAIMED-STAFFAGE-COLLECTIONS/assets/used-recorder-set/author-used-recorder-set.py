"""🪈️ Authoritative generator of the staffage asset `used-recorder-set`: every hand-chosen number of the used school recorder consort (soprano, alto, tenor and bass recorder on a beech peg rack) lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-recorder-set.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

Every physical part is defined once in the rest frame of its bone (u along the bone, v its normal, w lateral) and written twice: as a 3D solid of the `volumes` lists and as a 2D shape with a `solid` placement (or a loft shape) of the same geometry, so the three views and the model agree in every pose and clip instant.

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


class Part:
    """🧩️ One physical part of one scale on one bone: its 3D solid and its 2D shape with the same geometry.

    Kinds (bone-local metres): `box` lo/hi (u, v, w), drawn as a v sweep of its (u, w) rectangle; `pv` an extrusion of a (u, w) profile along v from v0 to v1; `pu` an extrusion of a (v, w) profile along u from u0 to u1;
    `pw` an extrusion of a (u, v) profile along w from w0 to w1 (`zrest` is the rest lateral position of the bone origin); `ru` a revolve about the bone axis u of an open profile (axial, radial) closed through the axis;
    `loft` a loft of sections (u, v, w, half v, half w) with the limb rotation, drawn as the same loft shape; `tube` a loft of round sections along a path of (u, w, r) in the plane v = 0, drawn as the same loft shape.
    """

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, pen=None, mass=0.0, com=None, filled=True):
        self.id, self.bone, self.material, self.kind, self.geo, self.region, self.role, self.tone = pid, bone, material, kind, geo, region, role, tone
        self.flags, self.pen, self.mass, self.com, self.filled = flags or {}, pen, mass, com, filled

    def sections(self):
        """🍥️ The loft sections of a loft or tube part."""
        if self.kind == "loft":
            return [{"at": [r6(u), r6(v), r6(w)], "rx": r6(hv), "ry": r6(hw), "rotation": LIMB} for u, v, w, hv, hw in self.geo["sections"]]
        return [{"at": [r6(a), 0.0, r6(b)], "rx": r6(r), "ry": r6(r)} for a, b, r in self.geo["path"]]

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
        elif self.kind == "pw":
            s = {"kind": "extrude", "profile": pts(ccw(g["profile"])), "plane": "xy", "from": r6(g["w0"]), "to": r6(g["w1"])}
        elif self.kind == "ru":
            s = {"kind": "revolve", "profile": pts(g["profile"]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind in ("loft", "tube"):
            s = {"kind": "loft", "sections": self.sections(), "capStart": True, "capEnd": True}
        else:
            raise ValueError(self.kind)
        out = {"id": self.id, **s, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out

    def shape(self, z):
        """✏️ The 2D shape of the part (the same in elevation, front and plan)."""
        g = self.geo
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": self.filled, "tone": self.tone}
        if self.region:
            shape["region"] = self.region
        shape["material"] = self.material
        if self.pen is not None:
            shape["penMm"] = self.pen
        if self.kind in ("loft", "tube"):
            shape.update({"kind": "loft", "sections": self.sections()})
            return shape
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            points, solid = rect(lo[0], hi[0], lo[2], hi[2]), {"kind": "extruded", "sweep": "v", "z0": r6(lo[1]), "z1": r6(hi[1])}
        elif self.kind == "pv":
            points, solid = g["profile"], {"kind": "extruded", "sweep": "v", "z0": r6(g["v0"]), "z1": r6(g["v1"])}
        elif self.kind == "pu":
            points, solid = g["profile"], {"kind": "extruded", "sweep": "u", "z0": r6(g["u0"]), "z1": r6(g["u1"])}
        elif self.kind == "pw":
            points, solid = g["profile"], {"kind": "extruded", "sweep": "w", "z0": r6(g.get("zrest", 0.0) + g["w0"]), "z1": r6(g.get("zrest", 0.0) + g["w1"])}
        elif self.kind == "ru":
            points = [(g["profile"][0][0], 0.0)] + list(g["profile"]) + [(g["profile"][-1][0], 0.0)]
            solid = {"kind": "revolved", "axisBone": self.bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}
        else:
            raise ValueError(self.kind)
        shape.update({"kind": "poly", "points": pts(points if self.kind == "ru" else ccw(points)), "closed": True, "solid": solid})
        return shape

    def points(self):
        """📍️ Sample points of the part in its bone frame, for bounds and paint order."""
        g = self.geo
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            return [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
        if self.kind == "pv":
            return [(a, v, b) for a, b in g["profile"] for v in (g["v0"], g["v1"])]
        if self.kind == "pu":
            return [(u, a, b) for a, b in g["profile"] for u in (g["u0"], g["u1"])]
        if self.kind == "pw":
            return [(a, b, w) for a, b in g["profile"] for w in (g["w0"], g["w1"])]
        if self.kind == "ru":
            return [(a, r * math.cos(t), r * math.sin(t)) for a, r in g["profile"] for t in [TAU * k / 16 for k in range(16)]]
        if self.kind == "loft":
            return [(u, v + hv * math.cos(t), w + hw * math.sin(t)) for u, v, w, hv, hw in g["sections"] for t in [TAU * k / 16 for k in range(16)]]
        return [(a + da, r * math.cos(t), b + db) for a, b, r in g["path"] for t in [TAU * k / 8 for k in range(8)] for da, db in ((r * math.sin(t), 0), (0, r * math.sin(t)))]


# ---------------------------------------------------------------- reference numbers (report table)
RHO_PEAR = 700.0
RHO_MAPLE = 630.0
RHO_BEECH = 720.0
RHO_BRASS = 8530.0
BOARD_L, BOARD_W, BOARD_T = 0.620, 0.200, 0.027
COLLAR = 0.005
SEAT = BOARD_T + COLLAR
PITCH = 0.150
MOUTH_Y = 1.450
MOUTH_Z = 0.550
CARRY_Y = 0.750
ORDER = ["soprano", "alto", "tenor", "bass"]
R = {
    "soprano": dict(en="soprano", de="Sopran", note=("c''", "c''"), L=0.325, Lf=0.055, H=0.205, B=0.290, rb=0.0165, rw=0.0120, rr=0.0150, m0=0.0118, m1=0.0128, rg=0.0160, rh=0.0140, bore=0.0110, rho=RHO_PEAR, wood="pear-lacquer", region="pearwood",
                    holes=[0.188, 0.166, 0.143, 0.116, 0.094, 0.073], h7=0.0275, thumb=0.196, hole_r=0.0030, win=(0.272, 0.010, 0.005), ramp=0.012, sticker=(0.241, 0.254, 0.006), tilt=45.0, xp=-0.90, peg_u=0.085, peg=(0.0042, 0.0032, 0.060), flow=0.00015, tone=0.32),
    "alto": dict(en="alto", de="Alt", note=("f'", "f'"), L=0.475, Lf=0.080, H=0.300, B=0.428, rb=0.0230, rw=0.0160, rr=0.0205, m0=0.0155, m1=0.0170, rg=0.0225, rh=0.0190, bore=0.0170, rho=RHO_PEAR, wood="pear-lacquer", region="pearwood",
                 holes=[0.275, 0.243, 0.209, 0.170, 0.138, 0.107], h7=0.040, thumb=0.287, hole_r=0.0038, win=(0.405, 0.013, 0.006), ramp=0.017, sticker=(0.345, 0.375, 0.009), tilt=45.0, xp=-0.30, peg_u=0.235, peg=(0.0060, 0.0048, 0.080), flow=0.00020, tone=0.32),
    "tenor": dict(en="tenor", de="Tenor", note=("c'", "c'"), L=0.645, Lf=0.115, H=0.415, B=0.585, rb=0.0285, rw=0.0200, rr=0.0260, m0=0.0195, m1=0.0215, rg=0.0280, rh=0.0235, bore=0.0220, rho=RHO_MAPLE, wood="maple-stained", region="maple",
                  holes=[0.373, 0.330, 0.284, 0.231, 0.187, 0.145], h7=None, thumb=0.390, hole_r=0.0045, win=(0.555, 0.016, 0.007), ramp=0.022, sticker=(0.470, 0.515, 0.012), tilt=42.0, xp=0.30, peg_u=0.385, peg=(0.0080, 0.0065, 0.110), flow=0.00025, tone=0.55,
                  key=dict(hinge=0.095, pad=0.058, cup_r=0.010, cup_t=0.004, lift=0.003, lever=(-0.045, 0.004, 0.003), touch=(-0.024, -0.008, 0.007))),
    "bass": dict(en="bass", de="Bass", note=("f", "f"), L=0.930, Lf=0.190, H=0.600, B=0.850, rb=0.0390, rw=0.0270, rr=0.0340, m0=0.0260, m1=0.0285, rg=0.0360, rh=0.0310, bore=0.0310, rho=RHO_MAPLE, wood="maple-stained", region="maple", rcap=0.0350,
                 holes=[0.545, 0.480, 0.415, 0.335, 0.270, 0.210], h7=None, thumb=0.565, hole_r=0.0055, win=(0.800, 0.020, 0.009), ramp=0.028, sticker=(0.690, 0.745, 0.016), tilt=18.0, xp=0.90, peg_u=0.535, peg=(0.0110, 0.0090, 0.150), flow=0.00030, tone=0.55,
                 key=dict(hinge=0.160, pad=0.095, cup_r=0.014, cup_t=0.005, lift=0.0035, lever=(-0.078, 0.005, 0.004), touch=(-0.040, -0.015, 0.010))),
}
BOCAL = [(-0.012, 0.0), (0.020, 0.0), (0.033, 0.004), (0.043, 0.012), (0.049, 0.024), (0.051, 0.038), (0.049, 0.052), (0.043, 0.066), (0.034, 0.078), (0.024, 0.088)]
BOCAL_R = 0.003
BOCAL_100 = [(-0.012, 0.0), (0.022, 0.0), (0.041, 0.010), (0.050, 0.030), (0.048, 0.054), (0.038, 0.074), (0.024, 0.088)]
BOCAL_200 = [(-0.012, 0.0), (0.022, 0.0), (0.040, 0.009), (0.050, 0.030), (0.046, 0.060), (0.024, 0.088)]
BOCAL_500 = [(-0.030, 0.0), (0.024, 0.0), (0.045, 0.016), (0.049, 0.048), (0.024, 0.088)]
BOCAL_KG = 0.045
KEY_KG = {"tenor": 0.012, "bass": 0.022}


def foot_profile(q):
    """🦶️ Foot joint: bell rim, waist and the socket ring that takes the middle tenon."""
    f = q["Lf"]
    return [(0.0, q["rb"] - 0.0015), (0.05 * f, q["rb"]), (0.12 * f, q["rb"] - 0.001), (0.35 * f, q["rw"] + 0.0008), (0.62 * f, q["rw"]), (0.72 * f, q["rr"]), (0.92 * f, q["rr"]), (f, q["rr"] - 0.002)]


def middle_profile(q):
    """🎚️ Middle joint: the slightly conical tube with the finger holes."""
    return [(q["Lf"], q["m0"]), (q["H"], q["m1"])]


def head_profile(q):
    """🗣️ Head joint from its socket bulge to the start of the beak (bass: to the cap)."""
    h, lh = q["H"], q["B"] - q["H"]
    return [(h, q["rg"] - 0.0015), (h + 0.03 * lh, q["rg"]), (h + 0.14 * lh, q["rg"]), (h + 0.22 * lh, q["rh"] + 0.0008), (h + 0.30 * lh, q["rh"]), (q["B"], q["rh"])]


def cap_profile(q):
    """🎩️ Domed cap of the bass that takes the bocal."""
    b, l, c = q["B"], q["L"], q["rcap"]
    return [(b, c - 0.002), (b + 0.006, c), (l - 0.020, c), (l - 0.006, c - 0.006), (l, c - 0.018)]


def beak_sections(q, n):
    """👄️ Beak: the head cylinder cut away on the lip side to a flat tip on the windway side (n sections)."""
    out = []
    for k in range(n):
        t = k / (n - 1)
        e = t ** 1.6
        hw = q["rh"] - (q["rh"] - 0.19 * q["rh"] * 2) * e
        out.append((q["B"] + (q["L"] - q["B"]) * t, 0.0, -(q["rh"] - hw), q["rh"] * (1 - 0.22 * t), hw))
    return out


def wood_mass(q, profile):
    """⚖️ Mass and axial centre of a turned joint: outer volume less the bore, times density."""
    v = revolve_volume(profile) - math.pi / 4 * q["bore"] ** 2 * (profile[-1][0] - profile[0][0])
    return v * q["rho"], (revolve_centre(profile), 0.0, 0.0)


def key_frame(q):
    """🔑️ Key bone placement on the recorder (u of the hinge, lateral offset of the hinge plane on the window side)."""
    return q["key"]["hinge"], -(q["rr"] + 0.004)


def recorder_parts(name, s):
    """🪈️ The parts of one recorder at scale 1:s, each scale drawn for its own smallest feature."""
    q = R[name]
    wood, region, tone = q["wood"], q["region"], q["tone"]
    out = []
    foot, middle, head = foot_profile(q), middle_profile(q), head_profile(q)
    mf, cf = wood_mass(q, foot)
    mm, cm = wood_mass(q, middle)
    mh, ch = wood_mass(q, head + ([] if name != "bass" else []))
    worn = "pear-worn" if region == "pearwood" else "maple-worn"
    if s == 50:
        out.append(Part(f"{name}-foot", name, wood, "ru", {"profile": foot}, region, tone=tone, mass=mf, com=cf))
        out.append(Part(f"{name}-middle", name, wood, "ru", {"profile": middle}, region, tone=tone, mass=mm, com=cm))
        out.append(Part(f"{name}-head", name, wood, "ru", {"profile": head}, region, tone=tone, mass=mh, com=ch))
        if name == "bass":
            cap = cap_profile(q)
            mc = revolve_volume(cap) * 0.55 * q["rho"]
            out.append(Part("bass-cap", name, wood, "ru", {"profile": cap}, region, tone=tone, mass=mc, com=(revolve_centre(cap), 0.0, 0.0)))
            out.append(Part("bass-bocal", "bass-bocal", "brass-tarnished", "tube", {"path": [(a, b, BOCAL_R) for a, b in BOCAL]}, "brass", role="detail", tone=0.3, pen=0.25, mass=BOCAL_KG, com=(0.035, 0.0, 0.040)))
            out.append(Part("bass-strap-eye", name, "brass-tarnished", "box", {"lo": (0.496, -0.004, q["m1"] - 0.003), "hi": (0.504, 0.004, q["m1"] + 0.006)}, "brass", role="detail", tone=0.3, mass=0.004, com=(0.5, 0.0, q["m1"])))
        else:
            sec = beak_sections(q, 4)
            vol = sum((b[0] - a[0]) * math.pi * (a[3] * a[4] + b[3] * b[4]) / 2 for a, b in zip(sec, sec[1:])) * 0.6
            out.append(Part(f"{name}-beak", name, worn, "loft", {"sections": sec}, "worn-beaks", tone=tone + 0.12, mass=vol * q["rho"], com=(q["B"] + 0.4 * (q["L"] - q["B"]), 0.0, 0.0)))
        uw, ww, wh = q["win"]
        rwn = q["rh"]
        out.append(Part(f"{name}-window", name, worn, "box", {"lo": (uw - wh / 2, -ww / 2, -rwn - 0.0005), "hi": (uw + wh / 2, ww / 2, -rwn + 0.003)}, None, role="detail", tone=0.92, flags={"texture": True}, pen=0.18))
        out.append(Part(f"{name}-labium", name, worn, "box", {"lo": (uw - wh / 2 - q["ramp"], -ww / 2, -rwn - 0.0004), "hi": (uw - wh / 2, ww / 2, -rwn + 0.003)}, None, role="texture", tone=0.7, flags={"texture": True}, filled=False))
        for i, u in enumerate(q["holes"]):
            rs = radius_at(middle, u)
            out.append(Part(f"{name}-hole-{i + 1}", name, worn, "pw", {"profile": circle(u, 0.0, q["hole_r"], 10), "w0": -rs - 0.0005, "w1": -rs + 0.003}, None, role="texture", tone=0.92, flags={"texture": True}, filled=False))
        if q["h7"] is not None:
            rs = radius_at(foot, q["h7"])
            out.append(Part(f"{name}-hole-7", name, worn, "pw", {"profile": circle(q["h7"], 0.004, q["hole_r"], 10), "w0": -rs - 0.0005, "w1": -rs + 0.003}, None, role="texture", tone=0.92, flags={"texture": True}, filled=False))
        rs = radius_at(middle, q["thumb"])
        out.append(Part(f"{name}-thumb-hole", name, worn, "pw", {"profile": circle(q["thumb"], 0.0, q["hole_r"], 10), "w0": rs - 0.003, "w1": rs + 0.0005}, None, role="texture", tone=0.92, flags={"texture": True}, filled=False))
        s0, s1, sw = q["sticker"]
        out.append(Part(f"{name}-sticker", name, "paper-label", "box", {"lo": (s0, -sw, -q["rh"] - 0.0003), "hi": (s1, sw, -q["rh"] + 0.004)}, None, role="texture", tone=0.05, flags={"texture": True}, filled=False))
        if "key" in q:
            k = q["key"]
            kb = f"{name}-key"
            hinge, plane = key_frame(q)
            pad_u = k["pad"] - hinge
            v_cup = radius_at(foot, k["pad"]) + k["lift"] + plane
            out.append(Part(f"{name}-key-saddle", name, "brass-tarnished", "box", {"lo": (hinge - 0.004, -0.005, plane - 0.0005), "hi": (hinge + 0.004, 0.005, -q["rr"] + 0.001)}, "brass", role="detail", tone=0.3, pen=0.2, mass=0.002, com=(hinge, 0.0, plane)))
            out.append(Part(f"{name}-key-cup", kb, "brass-tarnished", "pv", {"profile": circle(pad_u, 0.0, k["cup_r"], 12), "v0": v_cup, "v1": v_cup + k["cup_t"]}, "brass", role="detail", tone=0.3, pen=0.2, mass=KEY_KG[name] * 0.45, com=(pad_u, v_cup, 0.0)))
            l0, l1, lw = k["lever"]
            out.append(Part(f"{name}-key-lever", kb, "brass-tarnished", "box", {"lo": (l0, v_cup + k["cup_t"] - 0.0005, -lw), "hi": (l1, 0.001, lw)}, "brass", role="detail", tone=0.3, pen=0.2, mass=KEY_KG[name] * 0.35, com=((l0 + l1) / 2, 0.0, 0.0)))
            t0, t1, tw = k["touch"]
            out.append(Part(f"{name}-key-touch", kb, "brass-tarnished", "box", {"lo": (t0, 0.001, -tw), "hi": (t1, 0.004, tw)}, "brass", role="detail", tone=0.3, pen=0.2, mass=KEY_KG[name] * 0.20, com=((t0 + t1) / 2, 0.002, 0.0)))
    elif s == 100:
        f = q["Lf"]
        body = [(0.0, q["rb"]), (0.15 * f, q["rb"] - 0.001), (0.50 * f, q["rw"]), (0.70 * f, q["rr"]), (f, q["rr"]), (f + 0.012, q["m0"]), (q["H"], q["m1"])]
        out.append(Part(f"{name}-body", name, wood, "ru", {"profile": body}, region, tone=tone))
        top = q["B"] if name != "bass" else q["L"]
        hd = [(q["H"], q["rg"]), (q["H"] + 0.16 * (q["B"] - q["H"]), q["rg"]), (q["H"] + 0.26 * (q["B"] - q["H"]), q["rh"]), (q["B"], q["rh"])]
        if name == "bass":
            hd += [(q["B"], q["rcap"]), (q["L"] - 0.012, q["rcap"]), (q["L"], q["rcap"] - 0.014)]
            out.append(Part("bass-bocal", "bass-bocal", "brass-tarnished", "tube", {"path": [(a, b, BOCAL_R) for a, b in BOCAL_100]}, "brass", role="detail", tone=0.3, pen=0.2))
        else:
            out.append(Part(f"{name}-beak", name, worn, "loft", {"sections": beak_sections(q, 3)}, "worn-beaks", tone=tone + 0.12))
        out.append(Part(f"{name}-head", name, wood, "ru", {"profile": hd}, region, tone=tone))
        if "key" in q:
            k = q["key"]
            hinge, plane = key_frame(q)
            v0 = radius_at(foot_profile(q), k["pad"]) + plane
            out.append(Part(f"{name}-key", f"{name}-key", "brass-tarnished", "box", {"lo": (k["lever"][0] - 0.004, v0, -1.5 * k["lever"][2]), "hi": (k["lever"][1], 0.004, 1.5 * k["lever"][2])}, "brass", role="detail", tone=0.3, pen=0.2))
    elif s == 200:
        f = q["Lf"]
        top = q["B"] if name != "bass" else q["L"]
        body = [(-COLLAR, q["rb"]), (0.45 * f, q["rw"] + 0.001), (f, q["rr"] - 0.002), (f, q["m0"] + 0.0005), (q["H"], q["m1"]), (q["H"], q["rg"]), (q["H"] + 0.20 * (q["B"] - q["H"]), q["rh"] + 0.001), (q["B"], q["rh"])]
        if name == "bass":
            body += [(q["B"], q["rcap"]), (q["L"], q["rcap"] - 0.006)]
            out.append(Part("bass-bocal", "bass-bocal", "brass-tarnished", "tube", {"path": [(a, b, BOCAL_R) for a, b in BOCAL_200]}, "brass", role="detail", tone=0.3, pen=0.2, flags={"slender": True}))
        else:
            sec = beak_sections(q, 2)
            out.append(Part(f"{name}-beak", name, worn, "loft", {"sections": sec}, "worn-beaks", tone=tone + 0.12))
        out.append(Part(f"{name}-body", name, wood, "ru", {"profile": body}, region, tone=tone))
    else:
        top = q["L"] if name == "bass" else q["L"] - 0.075
        out.append(Part(f"{name}-body", name, wood, "box", {"lo": (-COLLAR, -PITCH / 2, -0.040), "hi": (top, PITCH / 2, 0.040)}, region, tone=tone, flags={"envelope": True}))
        if name == "bass":
            out.append(Part("bass-bocal", "bass-bocal", "brass-tarnished", "tube", {"path": [(a, b, BOCAL_R) for a, b in BOCAL_500]}, "brass", role="body", tone=0.3, pen=0.2, flags={"slender": True}))
        else:
            out.append(Part(f"{name}-beak", name, worn, "box", {"lo": (top, -PITCH / 2, -0.040), "hi": (q["L"], PITCH / 2, 0.040)}, "worn-beaks", tone=tone + 0.12, flags={"envelope": True}))
    return out


def rack_parts(s):
    """🪵️ The beech peg rack at scale 1:s."""
    out = []
    mb = BOARD_L * BOARD_W * BOARD_T * RHO_BEECH
    if s == 50:
        c = 0.005
        prof = [(0.0, -BOARD_W / 2), (BOARD_T - c, -BOARD_W / 2), (BOARD_T, -BOARD_W / 2 + c), (BOARD_T, BOARD_W / 2 - c), (BOARD_T - c, BOARD_W / 2), (0.0, BOARD_W / 2)]
        out.append(Part("board", "rack", "beech-oiled", "pu", {"profile": prof, "u0": 0.0, "u1": BOARD_L}, "rack-beech", tone=0.22, mass=mb, com=(BOARD_L / 2, BOARD_T / 2, 0.0)))
        out.append(Part("rack-sticker", "rack", "paper-label", "box", {"lo": (0.270, BOARD_T - 0.003, -0.090), "hi": (0.350, BOARD_T + 0.0003, -0.055)}, None, role="texture", tone=0.05, flags={"texture": True}, filled=False))
        out.append(Part("rack-scuff", "rack", "beech-oiled", "box", {"lo": (0.004, 0.004, -BOARD_W / 2 - 0.0003), "hi": (0.150, 0.020, -BOARD_W / 2 + 0.003)}, None, role="texture", tone=0.45, flags={"texture": True}, filled=False))
    else:
        t = BOARD_T if s == 100 else SEAT
        out.append(Part("board", "rack", "beech-oiled", "box", {"lo": (0.0, 0.0, -BOARD_W / 2), "hi": (BOARD_L, t, BOARD_W / 2)}, "rack-beech", tone=0.22))
    for name in ORDER:
        q = R[name]
        r0, r1, h = q["peg"]
        rc = q["rb"] - 0.002
        if s == 50:
            prof = [(0.0, rc), (COLLAR - 0.001, rc), (COLLAR, rc - 0.001), (COLLAR, r0), (h - 0.004, r1), (h, r1 - 0.002)]
            mp = revolve_volume(prof) * RHO_BEECH
            out.append(Part(f"peg-{name}", f"peg-{name}", "beech-oiled", "ru", {"profile": prof}, "rack-beech", tone=0.22, pen=0.25, mass=mp, com=(revolve_centre(prof), 0.0, 0.0)))
        elif s == 100:
            out.append(Part(f"peg-{name}", f"peg-{name}", "beech-oiled", "ru", {"profile": [(0.0, rc), (COLLAR, rc), (COLLAR, (r0 + r1) / 2), (h, (r0 + r1) / 2)]}, "rack-beech", tone=0.22, pen=0.2))
    return out


def parts(s):
    """📋️ Every part of scale 1:s; the rack first, then the recorders from soprano to bass."""
    out = rack_parts(s)
    for name in ORDER:
        out += recorder_parts(name, s)
    return out


# ---------------------------------------------------------------- references, tags and materials
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46 (class 421.221.12, open duct flute with internal duct and fingerholes). Recalled from memory, not opened for this asset (authored-estimate)."},
    {"id": "recorder-sizes-web", "citation": "Web search of 2026-12-23, result summaries only (the pages themselves refused automated reading and were not opened): h2g2 entry A471359, https://h2g2.com/entry/A471359 (descant about 30 cm, treble about 45 cm, tenor about 60 cm, bass about 90 cm); Grinnell College Musical Instrument Collection, item 941, https://omeka-s.grinnell.edu/s/MusicalInstruments/item/941 (a maple baroque bass recorder in three sections, 37 in = 0.94 m long); Thomann online guide to recorders, https://www.thomann.co.uk/onlineexpert_page_recorders_design_models.html (lowest notes bass f, tenor c', treble f', descant c''; maple and pearwood as the usual light woods)."},
    {"id": "recorder-catalogues", "citation": "Recalled catalogue-typical data of school and consort recorders in pearwood and maple and of wooden peg stands, as types, never as brands; no catalogue was opened for this asset (soprano 0.32 to 0.33 m and 80 to 100 g; alto 0.47 to 0.48 m and 180 to 250 g; tenor 0.64 to 0.65 m and 350 to 500 g with one key; bass 0.93 to 1.0 m and 0.9 to 1.3 kg with cap, brass bocal and one key; diameters, bores, hole positions, key and peg sizes) (authored-estimate)."},
    {"id": "flue-acoustics", "citation": "Recalled textbook values of flue instruments, after Fletcher, N. H., Rossing, T. D., The Physics of Musical Instruments, Springer; not opened for this asset (blowing pressures of roughly 100 to 600 Pa, jet velocities of 15 to 30 m/s, from which the air flows are estimated with the windway sections) (authored-estimate)."},
    {"id": "wood-properties", "citation": "Recalled handbook values of wood, after Forest Products Laboratory, Wood Handbook (FPL-GTR-190) and EN ISO 10456 design values; not opened for this asset (maple 630, beech 720, pear 700 kg/m3; 0.16 to 0.18 W/(m K); 1600 J/(kg K); moduli 8 to 14 GPa) (authored-estimate)."},
    {"id": "brass-properties", "citation": "Recalled data-sheet values of cartridge brass CuZn30 (C26000); not opened for this asset (8530 kg/m3, 120 W/(m K), 375 J/(kg K), 110 GPa) (authored-estimate)."},
    {"id": "emissivities", "citation": "Recalled table values of total emissivity as heat-transfer textbooks list them; not opened for this asset (lacquered and bare wood about 0.9, paper 0.9, tarnished brass about 0.3, polished brass 0.05 to 0.1) (authored-estimate)."},
    {"id": "body-data", "citation": "Recalled ergonomic and physiological values, after DIN 33402-2 and the ASHRAE Handbook of Fundamentals; not opened for this asset (mouth height of standing adolescents and adults about 1.40 to 1.52 m, knuckle height about 0.76 m; exhaled air near 34 degC and saturated, hand skin about 33 degC) (authored-estimate)."},
]
KNOWN_TAGS = json.loads((HERE / ".." / ".." / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"woodwind": ("woodwind", "Holzblasinstrument"), "recorder": ("recorder", "Blockflöte"), "duct-flute": ("duct flute", "Kernspaltflöte"), "consort": ("consort", "Consort"), "quartet": ("quartet", "Quartett"),
            "pearwood": ("pearwood", "Birnbaum"), "bass-recorder": ("bass recorder", "Bassblockflöte"), "peg-rack": ("peg rack", "Zapfenständer")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "woodwind", "recorder", "duct-flute", "aerophone", "consort", "quartet", "bass-recorder", "instrument-stand", "peg-rack", "school", "student-instrument", "pearwood", "maple", "beech", "brass", "wood", "passive"]


def tag(tid):
    """🏷️ One tag with its title from the ticket's tag table, or a new handwritten one."""
    if tid in KNOWN_TAGS:
        return {"id": tid, "title": KNOWN_TAGS[tid]}
    return {"id": tid, "title": T(*NEW_TAGS[tid])}


def mat(mid, en, de, eps, alpha, rho, k, cp, e=None, f=None, src="authored-estimate", ref="emissivities"):
    """🧱️ One material."""
    m = {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        m["elasticModulusPa"] = e
    if f:
        m["strengthPa"] = f
    m.update({"source": src, "reference": ref})
    return m


MATERIALS = [
    mat("pear-lacquer", "Pearwood under clear lacquer, yellowed and dulled where the fingers lie", "Birnbaum unter Klarlack, vergilbt und an den Fingerauflagen stumpf", 0.9, 0.55, RHO_PEAR, 0.18, 1600, 7.8e9, 8.0e7, "authored-estimate", "wood-properties"),
    mat("pear-worn", "Bare pearwood of the beak, the lacquer bitten and worn off, darkened by moisture", "Blankes Birnbaumholz des Schnabels, der Lack abgebissen und abgegriffen, von Feuchtigkeit nachgedunkelt", 0.92, 0.7, RHO_PEAR, 0.18, 1600, 7.8e9, 8.0e7, "authored-estimate", "emissivities"),
    mat("maple-stained", "Maple stained chestnut brown under lacquer, rubbed pale at the thumb rest", "Ahorn kastanienbraun gebeizt unter Lack, an der Daumenauflage hell gerieben", 0.9, 0.7, RHO_MAPLE, 0.16, 1600, 1.0e10, 9.0e7, "authored-estimate", "wood-properties"),
    mat("maple-worn", "Bare maple of the tenor beak, the stain worn through to the pale wood", "Blanker Ahorn des Tenorschnabels, die Beize bis aufs helle Holz durchgerieben", 0.92, 0.5, RHO_MAPLE, 0.16, 1600, 1.0e10, 9.0e7, "authored-estimate", "emissivities"),
    mat("brass-tarnished", "Brass of the keys and the bocal, the lacquer gone, tarnished brown", "Messing der Klappen und des Anblasrohrs, der Lack abgegriffen, braun angelaufen", 0.3, 0.55, RHO_BRASS, 120, 375, 1.1e11, 3.0e8, "authored-estimate", "brass-properties"),
    mat("beech-oiled", "Oiled beech of the rack, scuffed along the edges", "Geölte Buche des Ständers, an den Kanten verschrammt", 0.9, 0.5, RHO_BEECH, 0.17, 1600, 1.4e10, 1.0e8, "authored-estimate", "wood-properties"),
    mat("paper-label", "Paper inventory sticker of the school, yellowed, a corner lifting", "Papierner Inventaraufkleber der Schule, vergilbt, eine Ecke gelöst", 0.9, 0.35, 800, 0.1, 1300, None, None, "authored-estimate", "wood-properties"),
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
RIG_BONES = [
    bone("floor", None, "Floor of the music room under the rack", "Boden des Musikraums unter dem Ständer", 0, 0, 0, 0, 0, FIXED),
    bone("rack", "floor", "Beech base board of the peg rack, from the soprano end to the bass end", "Buchenbrett des Zapfenständers, vom Sopran- zum Bassende", -BOARD_L / 2, 0, 0, 0, BOARD_L, FIXED),
]
for _n in ORDER:
    _q = R[_n]
    RIG_BONES.append(bone(f"peg-{_n}", "rack", f"Turned peg of the {_q['en']} recorder with its collar, standing on the board", f"Gedrechselter Zapfen der {_q['de']}blockflöte mit Kragen, auf dem Brett stehend", _q["peg_u"], BOARD_T, 0, 90, 0, FIXED))
for _n in ORDER:
    _q = R[_n]
    RIG_BONES.append(bone(f"{_n}-shift", "rack", f"Way of the {_q['en']} recorder along and across the row to its player", f"Weg der {_q['de']}blockflöte längs und quer zur Reihe zu ihrem Spieler", _q["peg_u"], SEAT, 0, 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -0.8, "maxM": 0.8, "swayMinM": -0.3, "swayMaxM": 0.6}))
    RIG_BONES.append(bone(f"{_n}-lift", f"{_n}-shift", f"Lift of the {_q['en']} recorder off its peg", f"Abheben der {_q['de']}blockflöte von ihrem Zapfen", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.3}))
    RIG_BONES.append(bone(_n, f"{_n}-lift", f"{_q['de'] and _q['en'].capitalize()} recorder in {_q['note'][0]} from the foot end to the top, the window facing the listener; leans back to the player's mouth", f"{_q['de']}blockflöte in {_q['note'][1]} vom Fußende zur Spitze, das Labium zum Zuhörer; neigt sich zum Mund des Spielers zurück", 0, 0, 0, 90, _q["L"], {"type": "revolute", "minDeg": -5, "maxDeg": 5}))
    if "key" in _q:
        hinge, plane = key_frame(_q)
        press = round(math.degrees(math.atan(_q["key"]["lift"] / (hinge - _q["key"]["pad"]))), 2)
        _q["press"] = press
        RIG_BONES.append(bone(f"{_n}-key", _n, f"Open-standing key of the {_q['en']} recorder on its hinge, pad towards the foot; pressed {press} degrees to close", f"Offen stehende Klappe der {_q['de']}blockflöte an ihrer Achse, Polster zum Fuß; zum Schließen {press} Grad gedrückt", hinge, 0, plane, 0, 0, {"type": "revolute", "minDeg": 0, "maxDeg": round(press + 0.5, 2)}, twist=90))
RIG_BONES.append(bone("bass-bocal", "bass", "Brass bocal of the bass, from the cap towards the player's lips", "Messing-Anblasrohr des Basses, von der Kappe zu den Lippen des Spielers", R["bass"]["L"], 0, 0, 0, 0, FIXED))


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
    root = pose.get("__root", {})
    for b in RIG_BONES:
        off = pose.get(b["id"], {})
        if b["parent"] is None:
            out[b["id"]] = ([0.0, root.get("y", 0.0), 0.0], rot(0, 0, 0))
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


def bounds(plist, pose):
    """📦️ World bounding box of the non-texture parts in a pose."""
    fr = frames(pose)
    acc = [[], [], []]
    for p in plist:
        if p.flags.get("texture"):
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


def instrument_kg(name):
    """⚖️ Mass of one recorder with its key and bocal."""
    return sum(m for b, (m, _) in MASS.items() if b == name or b.startswith(name + "-"))


M_RACK = MASS["rack"][0] + sum(MASS[f"peg-{n}"][0] for n in ORDER)

# ---------------------------------------------------------------- poses
BOCAL_TIP = (R["bass"]["L"] + BOCAL[-1][0], BOCAL[-1][1])


def played_offsets():
    """🎶️ Offsets that bring every recorder from its peg to the mouth of its standing player (mouth line 1.45 m high, 0.55 m behind the row, 0.6 m between players)."""
    out = {}
    for name in ORDER:
        q = R[name]
        a = math.radians(q["tilt"])
        ut, wt = (q["L"], -0.38 * q["rh"]) if name != "bass" else BOCAL_TIP
        yf = MOUTH_Y - ut * math.cos(a) + wt * math.sin(a)
        zf = MOUTH_Z - ut * math.sin(a) - wt * math.cos(a)
        out[f"{name}-shift"] = {"dx": r6(q["xp"] - (q["peg_u"] - BOARD_L / 2)), "dz": r6(zf)}
        out[f"{name}-lift"] = {"dy": r6(yf - SEAT)}
        out[name] = {"abductionDeg": q["tilt"]}
    return out


PLAYED = played_offsets()
REGIONS = ["pearwood", "maple", "worn-beaks", "brass", "rack-beech"]
EMITTERS = [f"breath-{n}" for n in ORDER]


def binding(contacts, breath):
    """🌬️ The thermal binding of every region and every breath emitter."""
    regions = {}
    for r in REGIONS:
        c = contacts.get(r)
        regions[r] = {"exposedFraction": r6(1 - c[0]) if c else 1, "sunlitFraction": 0}
        if c:
            regions[r]["contact"] = {"fraction": c[0], "tempC": c[1]}
    return {"regions": regions, "emitters": {e: breath for e in EMITTERS}}


ANCHORS = [
    {"id": "rack-floor", "bone": "rack", "x": r6(BOARD_L / 2), "y": 0, "kind": "contact", "title": T("Underside of the base board on the floor", "Unterseite des Bodenbretts auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": BOARD_L, "footprintWidthM": BOARD_W, "frictionCoefficient": 0.5},
    {"id": "grip-soprano-end", "bone": "rack", "x": 0.0, "y": 0.0, "kind": "support", "title": T("Hand under the board at the soprano end", "Hand unter dem Brett am Sopranende"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.03, "footprintWidthM": 0.09},
    {"id": "grip-bass-end", "bone": "rack", "x": BOARD_L, "y": 0.0, "kind": "support", "title": T("Hand under the board at the bass end", "Hand unter dem Brett am Bassende"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.03, "footprintWidthM": 0.09},
]
for _n in ORDER:
    _q = R[_n]
    ANCHORS.append({"id": f"{_n}-thumb", "bone": _n, "x": _q["holes"][3], "y": 0.0, "z": r6(radius_at(middle_profile(_q), _q["holes"][3])), "kind": "support", "title": T(f"Right thumb under the {_q['en']} recorder", f"Rechter Daumen unter der {_q['de']}blockflöte"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.02, "footprintWidthM": 0.015})
    if _n == "bass":
        ANCHORS.append({"id": "bass-strap", "bone": "bass", "x": 0.5, "y": 0.0, "z": r6(_q["m1"] + 0.006), "kind": "support", "title": T("Neck strap hooked into the eye on the back of the bass", "Tragegurt in der Öse an der Rückseite des Basses"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.01, "footprintWidthM": 0.01})
        ANCHORS.append({"id": "bass-lips", "bone": "bass-bocal", "x": BOCAL[-1][0], "y": 0.0, "z": BOCAL[-1][1], "kind": "load", "title": T("Lips on the tip of the bocal", "Lippen an der Spitze des Anblasrohrs")})
    else:
        ANCHORS.append({"id": f"{_n}-lip", "bone": _n, "x": _q["L"], "y": 0.0, "z": r6(-0.38 * _q["rh"]), "kind": "support", "title": T(f"Lower lip under the beak of the {_q['en']} recorder", f"Unterlippe unter dem Schnabel der {_q['de']}blockflöte"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.012, "footprintWidthM": 0.012})
    ANCHORS.append({"id": f"{_n}-fingers", "bone": _n, "x": _q["holes"][2], "y": 0.0, "z": r6(-radius_at(middle_profile(_q), _q["holes"][2])), "kind": "load", "title": T(f"Fingers on the holes of the {_q['en']} recorder", f"Finger auf den Grifflöchern der {_q['de']}blockflöte")})
    ANCHORS.append({"id": f"{_n}-window", "bone": _n, "x": _q["win"][0], "y": 0.0, "z": r6(-_q["rh"]), "kind": "emitter", "title": T(f"Window of the {_q['en']} recorder, where the breath leaves over the labium", f"Aufschnitt der {_q['de']}blockflöte, wo der Atem über das Labium austritt")})
    if "key" in _q:
        ANCHORS.append({"id": f"{_n}-key-touch", "bone": f"{_n}-key", "x": r6((_q["key"]["touch"][0] + _q["key"]["touch"][1]) / 2), "y": 0.004, "kind": "load", "title": T(f"Little finger on the key of the {_q['en']} recorder", f"Kleiner Finger auf der Klappe der {_q['de']}blockflöte")})
FINGER_N = 3.0
KEY_N = 1.5


def play_loads():
    """👆️ Finger forces on the tubes (towards the player, normal to the tilted axis) and on the two keys."""
    out = []
    for name in ORDER:
        q = R[name]
        a = math.radians(q["tilt"])
        out.append({"id": f"fingers-{name}", "kind": "live", "title": T(f"Fingers closing the holes of the {q['en']} recorder, 3 N", f"Finger schließen die Grifflöcher der {q['de']}blockflöte, 3 N"), "anchor": f"{name}-fingers", "fxN": 0, "fyN": round(-FINGER_N * math.sin(a), 2), "fzN": round(FINGER_N * math.cos(a), 2), "source": "authored-estimate", "reference": "recorder-catalogues"})
        if "key" in q:
            out.append({"id": f"key-press-{name}", "kind": "live", "title": T(f"Little finger on the {q['en']} key, 1.5 N", f"Kleiner Finger auf der {q['de']}klappe, 1,5 N"), "anchor": f"{name}-key-touch", "fxN": 0, "fyN": round(-KEY_N * math.sin(a), 2), "fzN": round(KEY_N * math.cos(a), 2), "source": "authored-estimate", "reference": "recorder-catalogues"})
    return out


PLAY_CONTACTS = ["rack-floor"] + [f"{n}-thumb" for n in ORDER] + [f"{n}-lip" for n in ORDER if n != "bass"] + ["bass-strap"]
HANDS = {"pearwood": (0.3, 33), "maple": (0.22, 33), "worn-beaks": (0.3, 35), "rack-beech": (0.4, 19)}
POSES = [
    {"id": "stored", "title": T("Stored on the rack", "Auf dem Ständer gelagert"), "description": T("The four recorders stand upright on their pegs in a row from soprano to bass, windows to the room, the bocal of the bass pointing back; the rack stands on the floor of the instrument depot.", "Die vier Blockflöten stehen aufrecht auf ihren Zapfen in einer Reihe vom Sopran zum Bass, die Labien zum Raum, das Anblasrohr des Basses nach hinten; der Ständer steht auf dem Boden des Instrumentenlagers."),
     "bones": {}, "ground": "authored", "contacts": ["rack-floor"], "thermal": binding({"rack-beech": (0.4, 19)}, 0), "loads": []},
    {"id": "carried", "title": T("Carried on the rack", "Auf dem Ständer getragen"), "description": T("Two hands under the ends of the board carry the rack with all four recorders on their pegs at 0.75 m, level, from the depot to the rehearsal.", "Zwei Hände unter den Brettenden tragen den Ständer mit allen vier Blockflöten auf ihren Zapfen auf 0,75 m waagrecht vom Lager zur Probe."),
     "bones": {}, "root": {"y": CARRY_Y}, "ground": "authored", "contacts": ["grip-soprano-end", "grip-bass-end"], "thermal": binding({"rack-beech": (0.04, 32)}, 0), "loads": []},
    {"id": "played", "title": T("Played standing as a quartet", "Im Stehen als Quartett gespielt"), "description": T("Four players stand 0.6 m apart behind the rack: soprano, alto and tenor lean back 42 to 45 degrees from the vertical with the beak at the lips at 1.45 m, the lower lip and the right thumb carrying them; the bass hangs 18 degrees from the vertical on its neck strap with the bocal at the lips. The breath leaves at the four windows; the empty pegs stay on the floor.", "Vier Spieler stehen im Abstand von 0,6 m hinter dem Ständer: Sopran, Alt und Tenor lehnen 42 bis 45 Grad aus der Senkrechten zurück, der Schnabel an den Lippen auf 1,45 m, von Unterlippe und rechtem Daumen getragen; der Bass hängt 18 Grad aus der Senkrechten an seinem Tragegurt, das Anblasrohr an den Lippen. Der Atem tritt an den vier Aufschnitten aus; die leeren Zapfen bleiben am Boden."),
     "bones": PLAYED, "ground": "authored", "contacts": PLAY_CONTACTS, "thermal": binding(HANDS, 1), "loads": play_loads()},
]


def key_bones(tenor, bass):
    """🔑️ Key offsets of one instant of the cadence."""
    return {"tenor-key": {"angleDeg": R["tenor"]["press"] if tenor else 0.0}, "bass-key": {"angleDeg": R["bass"]["press"] if bass else 0.0}}


def play_clip():
    """🎼️ A four-beat cadence: chord, tenor low C (key closed), bass low F (key closed), breath."""
    states = [(0.0, False, False), (1.0, True, False), (2.0, False, True), (3.0, False, False)]
    keys, tk, bk, breath = [], [], [], []
    prev = (False, False)
    for t, ten, bas in states:
        keys.append({"t": t, "pose": "played", "ease": "linear", "bones": key_bones(*prev)})
        keys.append({"t": r6(t + 0.06), "pose": "played", "ease": "step", "bones": key_bones(ten, bas)})
        tk += [{"t": t, "v": 1.0 if prev[0] else 0.0}, {"t": r6(t + 0.06), "v": 1.0 if ten else 0.0}]
        bk += [{"t": t, "v": 1.0 if prev[1] else 0.0}, {"t": r6(t + 0.06), "v": 1.0 if bas else 0.0}]
        prev = (ten, bas)
    keys.append({"t": 4.0, "pose": "played", "ease": "linear", "bones": key_bones(False, False)})
    tk.append({"t": 4.0, "v": 0.0})
    bk.append({"t": 4.0, "v": 0.0})
    breath = [{"t": 0.0, "v": 1.0}, {"t": 3.0, "v": 1.0}, {"t": 3.1, "v": 0.0}, {"t": 3.9, "v": 0.0}, {"t": 4.0, "v": 1.0}]
    return {"id": "play", "title": T("Cadence of the quartet", "Kadenz des Quartetts"), "description": T("Four beats of one second: a chord, the tenor's low C with its key closed in 60 ms, the bass's low F with its key closed, then a breath in which the air streams at the windows stop; the finger forces of 1.5 N follow the keys.", "Vier Schläge von je einer Sekunde: ein Akkord, das tiefe C des Tenors mit in 60 ms geschlossener Klappe, das tiefe F des Basses mit geschlossener Klappe, dann ein Atemzug, in dem die Luftströme an den Aufschnitten aussetzen; die Fingerkräfte von 1,5 N folgen den Klappen."),
            "durationS": 4.0, "fps": 30, "loop": True, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": a, "fromS": 0, "toS": 4.0} for a in PLAY_CONTACTS],
            "phases": [{"id": "chord", "fromS": 0, "toS": 1.0, "title": T("Chord", "Akkord")}, {"id": "tenor-low-c", "fromS": 1.0, "toS": 2.0, "title": T("Tenor low C", "Tiefes C des Tenors")}, {"id": "bass-low-f", "fromS": 2.0, "toS": 3.0, "title": T("Bass low F", "Tiefes F des Basses")}, {"id": "breath", "fromS": 3.0, "toS": 4.0, "title": T("Breath", "Atemzug")}],
            "events": [{"t": 1.0, "kind": "load-on", "title": T("Tenor key closes", "Tenorklappe schließt"), "target": "key-press-tenor"}, {"t": 2.0, "kind": "load-off", "title": T("Tenor key opens", "Tenorklappe öffnet"), "target": "key-press-tenor"}, {"t": 2.0, "kind": "load-on", "title": T("Bass key closes", "Bassklappe schließt"), "target": "key-press-bass"}, {"t": 3.0, "kind": "load-off", "title": T("Bass key opens", "Bassklappe öffnet"), "target": "key-press-bass"}],
            "tracks": [{"target": "load:key-press-tenor", "ease": "step", "keys": tk}, {"target": "load:key-press-bass", "ease": "step", "keys": bk}] + [{"target": f"emitter:{e}", "ease": "linear", "keys": breath} for e in EMITTERS]}


LIFTED = {f"{n}-lift": {"dy": r6(R[n]["peg"][2] + 0.06)} for n in ORDER}
CLIPS = [
    {"id": "carry", "title": T("Lift and carry the rack", "Ständer anheben und tragen"), "description": T("Two hands reach under the ends of the board, lift the rack with the four recorders in 2.2 s to 0.75 m and carry it level.", "Zwei Hände greifen unter die Brettenden, heben den Ständer mit den vier Blockflöten in 2,2 s auf 0,75 m und tragen ihn waagrecht."),
     "durationS": 4.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 0.8, "pose": "stored", "ease": "smooth"}, {"t": 3.0, "pose": "carried", "ease": "linear"}, {"t": 4.0, "pose": "carried", "ease": "linear"}],
     "contacts": [{"anchor": "rack-floor", "fromS": 0, "toS": 0.9}, {"anchor": "grip-soprano-end", "fromS": 0.7, "toS": 4.0}, {"anchor": "grip-bass-end", "fromS": 0.7, "toS": 4.0}],
     "phases": [{"id": "grip", "fromS": 0, "toS": 0.8, "title": T("Taking the board", "Brett fassen")}, {"id": "lift", "fromS": 0.8, "toS": 3.0, "title": T("Lifting", "Anheben")}, {"id": "carry", "fromS": 3.0, "toS": 4.0, "title": T("Carrying", "Tragen")}],
     "events": [{"t": 0.7, "kind": "contact-on", "title": T("Hands take the board", "Hände fassen das Brett"), "target": "grip-soprano-end"}, {"t": 0.9, "kind": "contact-off", "title": T("Rack leaves the floor", "Ständer verlässt den Boden"), "target": "rack-floor"}],
     "tracks": []},
    {"id": "take-up", "title": T("Take the recorders off the rack", "Blockflöten vom Ständer nehmen"), "description": T("The four players lift their recorders straight off the pegs in 0.9 s, step back to their places and raise them to the lips; at 3.2 s the quartet is ready to play.", "Die vier Spieler heben ihre Blockflöten in 0,9 s gerade von den Zapfen, treten an ihre Plätze zurück und führen sie an die Lippen; nach 3,2 s ist das Quartett spielbereit."),
     "durationS": 4.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.9, "pose": "stored", "ease": "smooth", "bones": LIFTED}, {"t": 3.2, "pose": "played", "ease": "smooth"}, {"t": 4.0, "pose": "played", "ease": "smooth"}],
     "contacts": [{"anchor": "rack-floor", "fromS": 0, "toS": 4.0}] + [{"anchor": a, "fromS": 0.1, "toS": 4.0} for a in PLAY_CONTACTS[1:]],
     "phases": [{"id": "lift-off", "fromS": 0, "toS": 0.9, "title": T("Lifting off the pegs", "Von den Zapfen heben")}, {"id": "raise", "fromS": 0.9, "toS": 3.2, "title": T("Raising to the lips", "An die Lippen führen")}, {"id": "ready", "fromS": 3.2, "toS": 4.0, "title": T("Ready to play", "Spielbereit")}],
     "events": [{"t": 0.1, "kind": "contact-on", "title": T("Hands take the recorders", "Hände fassen die Blockflöten"), "target": "soprano-thumb"}],
     "tracks": []},
    play_clip(),
]

# ---------------------------------------------------------------- thermal
REGION_DATA = {
    "pearwood": ("Lacquered pearwood of the soprano and the alto recorder", "Lackierter Birnbaum der Sopran- und der Altblockflöte", "pear-lacquer", 0.03, (0.006, RHO_PEAR, 1600), "wood-properties"),
    "maple": ("Stained maple of the tenor and the bass recorder", "Gebeizter Ahorn der Tenor- und der Bassblockflöte", "maple-stained", 0.05, (0.009, RHO_MAPLE, 1600), "wood-properties"),
    "worn-beaks": ("Bare worn wood of the three beaks", "Blankes, abgegriffenes Holz der drei Schnäbel", "pear-worn", 0.03, (0.006, RHO_PEAR, 1600), "emissivities"),
    "brass": ("Tarnished brass of the bocal, the two keys and the strap eye", "Angelaufenes Messing des Anblasrohrs, der zwei Klappen und der Gurtöse", "brass-tarnished", 0.006, (0.001, RHO_BRASS, 375), "brass-properties"),
    "rack-beech": ("Oiled beech of the base board and the four pegs", "Geölte Buche des Bodenbretts und der vier Zapfen", "beech-oiled", 0.2, (BOARD_T, RHO_BEECH, 1600), "wood-properties"),
}


def thermal_model(areas):
    """🌡️ The passive thermal model with the four breath streams of the players."""
    regions = []
    for rid in REGIONS:
        en, de, material, lc, (t, rho, cp), ref = REGION_DATA[rid]
        reg = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, 1.0), 4), "characteristicLengthM": lc, "geometry": "horizontal-plate-up" if rid == "rack-beech" else "cylinder", "skyViewFactor": 0.5,
               "layers": [], "heatCapacityJM2K": round(t * rho * cp), "source": "authored-estimate", "reference": ref}
        if rid in ("pearwood", "maple", "rack-beech"):
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    emitters = []
    for name in ORDER:
        q = R[name]
        emitters.append({"id": f"breath-{name}", "kind": "vent", "title": T(f"Warm moist breath of the player leaving at the window of the {q['en']} recorder", f"Warmer, feuchter Atem des Spielers, der am Aufschnitt der {q['de']}blockflöte austritt"), "anchor": f"{name}-window", "directionDeg": 90, "diameterM": round(math.sqrt(4 * q["win"][1] * q["win"][2] / math.pi), 4), "volumeFlowM3S": q["flow"], "temperatureRiseK": 9, "vapourKgPerKg": 0.025, "region": q["region"], "source": "authored-estimate", "reference": "flue-acoustics"})
    return {
        "environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions, "emitters": emitters,
        "assumptions": [
            T("The recorders and their rack are acoustic and passive: pearwood, maple and the beech rack each state their nameplate as 0 W passive. All regions are inert surfaces in a music room at 21 degC without sun; the areas are the turned outer surfaces (the bores of 11 to 31 mm are not modelled), measured on the 1:50 model.", "Die Blockflöten und ihr Ständer sind akustisch und passiv: Birnbaum, Ahorn und der Buchenständer nennen ihr Typenschild als 0 W passiv. Alle Regionen sind träge Flächen in einem Musikraum bei 21 °C ohne Sonne; die Flächen sind die gedrechselten Außenflächen (die Bohrungen von 11 bis 31 mm sind nicht modelliert), am Modell 1:50 gemessen."),
            T("Played: the breath (0.15 l/s on the soprano to 0.30 l/s on the bass at 200 to 300 Pa, exhaled near 34 degC and saturated, about 30 degC after the windway) leaves at each window as a stream 9 K above the room with 25 g of vapour per kg; the hands cover about 30 % of the soprano and alto and 22 % of the tenor and bass at 33 degC, the lips 30 % of the beaks at 35 degC. Aged surfaces: the bare, moisture-darkened wood of the beaks emits 0.92 and absorbs more than the yellowed lacquer, the tarnished brass of bocal and keys emits about 0.3 instead of 0.05 to 0.1 when polished.", "Gespielt: der Atem (0,15 l/s am Sopran bis 0,30 l/s am Bass bei 200 bis 300 Pa, nahe 34 °C und gesättigt ausgeatmet, nach dem Windkanal etwa 30 °C) tritt an jedem Aufschnitt als Strom 9 K über der Raumluft mit 25 g Dampf je kg aus; die Hände bedecken etwa 30 % von Sopran und Alt und 22 % von Tenor und Bass bei 33 °C, die Lippen 30 % der Schnäbel bei 35 °C. Gealterte Oberflächen: das blanke, von Feuchtigkeit nachgedunkelte Holz der Schnäbel strahlt 0,92 und absorbiert mehr als der vergilbte Lack, das angelaufene Messing von Anblasrohr und Klappen strahlt etwa 0,3 statt 0,05 bis 0,1 poliert."),
        ],
    }


# ---------------------------------------------------------------- volumes
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def thermal_list(plist, s):
    """🌡️ The thermal list: references to the body solids of every region, at 1:500 the worn beak tops and the bocal as solids of their own, and the breath outlets at the windows."""
    out = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in plist if p.region and not p.flags.get("texture")]
    for name in ORDER:
        q = R[name]
        uw, ww, wh = q["win"]
        f = FEATURE[s]
        face = q["rh"] if s < 500 else 0.040
        out.append({"id": f"th-breath-{name}", "kind": "box", "bone": name, "material": q["wood"], "role": "detail", "tone": 0.2, "size": [r6(max(wh, f)), r6(max(ww, f)), r6(f)], "transform": {"translation": [r6(uw), 0.0, r6(-face - 0.001 + f / 2)]}, "region": q["region"], "tags": ["emitter", f"breath-{name}"]})
    return out


def structure_list(plist, s):
    """🏗️ The structure list: the board and the pegs as the rack, each recorder as a turned tube on its peg (its joints at 1:50 and 1:100, one rod of the middle-joint section at 1:200 and 1:500), joints at the peg seats and the tenons, mass marks at the centres of mass."""
    f = FEATURE[s]
    ids = {p.id for p in plist}
    out = [{"id": "st-board", "of": "board", "member": "rack", "part": "member"}]
    out += [{"id": f"st-peg-{n}", "of": f"peg-{n}", "member": "rack", "part": "member"} for n in ORDER if f"peg-{n}" in ids]
    for name in ORDER:
        q = R[name]
        if s <= 100:
            out += [{"id": f"st-{pid}", "of": pid, "member": name, "part": "member"} for pid in (f"{name}-foot", f"{name}-middle", f"{name}-head", f"{name}-body") if pid in ids]
        else:
            top = q["L"] if name == "bass" else q["B"]
            prof = [(-COLLAR, q["m0"]), (top, q["m1"])] if s == 200 else [(-COLLAR, (q["m0"] + q["m1"]) / 2), (q["L"], (q["m0"] + q["m1"]) / 2)]
            out.append({"id": f"st-{name}-tube", "kind": "revolve", "bone": name, "material": q["wood"], "role": "body", "tone": 0.4, "slender": True, "profile": pts(prof), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0], "member": name, "part": "member"})
        jr = max(0.6 * f, q["rr"] * 0.6)
        seats = ([0.0] if s < 500 else []) + ([q["Lf"], q["H"]] if s == 50 else [])
        for i, u in enumerate(seats):
            out.append({"id": f"joint-{name}-{('seat', 'foot-tenon', 'head-tenon')[i]}", "kind": "ellipsoid", "bone": name, "material": q["wood"], "role": "detail", "tone": 0.25, "radii": [r6(jr)] * 3, "transform": {"translation": [r6(u + (jr if i == 0 else 0.0)), 0.0, 0.0]}, "member": name, "part": "joint"})
        m, c = MASS[name]
        out.append({"id": f"mass-{name}", "kind": "ellipsoid", "bone": name, "material": q["wood"], "role": "detail", "tone": 0.2, "radii": [r6(0.6 * f)] * 3, "transform": {"translation": [r6(c[0]), 0.0, 0.0]}, "member": name, "part": "mass"})
    out.append({"id": "mass-rack", "kind": "ellipsoid", "bone": "rack", "material": "beech-oiled", "role": "detail", "tone": 0.2, "radii": [r6(0.6 * f)] * 3, "transform": {"translation": [r6(BOARD_L / 2), r6(BOARD_T / 2), 0.0]}, "member": "rack", "part": "mass"})
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature: the beech board with its chamfered top edges, four turned pegs with collars on their own bones; every recorder as its three turned joints (foot with bell rim, waist and socket ring, conical middle joint, head with its socket bulge), the beak of soprano, alto and tenor as a loft cut away on the lip side, the bass with its domed cap, the 6 mm brass bocal and the strap eye; tenor and bass keys with saddle, lever, touch and pad cup on their hinge bones, standing 3 and 3.5 mm open. Windows, labium ramps, finger holes, thumb holes, the school stickers and the scuffed board edge are texture solids, drawn at true size. The bores (11 to 31 mm) are not modelled; the pegs stand inside the foot joints.", "Körper für das Merkmal von 7,5 mm: das Buchenbrett mit gefasten Oberkanten, vier gedrechselte Zapfen mit Kragen auf eigenen Knochen; jede Blockflöte als ihre drei gedrechselten Teile (Fuß mit Becherrand, Taille und Zapfenring, konisches Mittelstück, Kopf mit Wulst), der Schnabel von Sopran, Alt und Tenor als lippenseitig abgeschnittener Loft, der Bass mit gewölbter Kappe, dem 6-mm-Anblasrohr aus Messing und der Gurtöse; Tenor- und Bassklappe mit Böckchen, Hebel, Drücker und Polsterdeckel auf ihren Achsknochen, 3 und 3,5 mm offen stehend. Aufschnitte, Labiumbahnen, Grifflöcher, Daumenlöcher, die Schulaufkleber und die verschrammte Brettkante sind Texturkörper in wahrer Größe. Die Bohrungen (11 bis 31 mm) sind nicht modelliert; die Zapfen stehen in den Fußstücken."),
        T("Thermal: references to the body solids of five regions (pearwood, maple, worn beaks, brass, beech rack) and a breath outlet patch at each window, tagged for its emitter. Structure: board and pegs as the rack, the three joints of every recorder as its tube, joints at the peg seat and the two tenons, mass marks at the centres of mass.", "Thermik: Verweise auf die Körper von fünf Regionen (Birnbaum, Ahorn, abgegriffene Schnäbel, Messing, Buchenständer) und ein Atemauslass an jedem Aufschnitt, für seinen Emitter markiert. Tragwerk: Brett und Zapfen als Ständer, die drei Teile jeder Blockflöte als ihr Rohr, Gelenke am Zapfensitz und an den zwei Zapfenverbindungen, Massemarken in den Schwerpunkten."),
    ],
    100: [
        T("Body for the 15 mm feature: a plain board, pegs as cylinders on their collars; foot and middle joint of every recorder merged into one turned body with bell, waist and ring, the head with its bulge (the bass with its cap in the same profile), the beaks as three-section lofts, the bocal as a seven-point tube, each key as one block. Windows, holes, stickers, saddle and strap eye are left out.", "Körper für das Merkmal von 15 mm: ein glattes Brett, die Zapfen als Zylinder auf ihren Kragen; Fuß und Mittelstück jeder Blockflöte zu einem gedrechselten Körper mit Becher, Taille und Ring verschmolzen, der Kopf mit Wulst (beim Bass mit der Kappe im selben Profil), die Schnäbel als Lofts aus drei Schnitten, das Anblasrohr als Rohr aus sieben Punkten, jede Klappe ein Block. Aufschnitte, Löcher, Aufkleber, Böckchen und Gurtöse entfallen."),
        T("Thermal and structure follow the body; joints and mass marks measure 18 mm.", "Thermik und Tragwerk folgen dem Körper; Gelenke und Massemarken messen 18 mm."),
    ],
    200: [
        T("Body for the 30 mm feature: the board thickened by the 5 mm of the collars to 32 mm, no pegs; every recorder one turned body from the board to the beak with bell, socket step and head bulge, the beaks as two-section lofts, the bass with its cap and the bocal as a slender six-point tube at its true 6 mm. Keys are left out.", "Körper für das Merkmal von 30 mm: das Brett um die 5 mm der Kragen auf 32 mm verdickt, keine Zapfen; jede Blockflöte ein gedrechselter Körper vom Brett bis zum Schnabel mit Becher, Zapfenstufe und Kopfwulst, die Schnäbel als Lofts aus zwei Schnitten, der Bass mit Kappe und dem Anblasrohr als schlankem Rohr aus sechs Punkten in seinen wahren 6 mm. Die Klappen entfallen."),
        T("Thermal follows the body. Structure: the board and one conical rod of the middle-joint section per recorder (slender), a joint at each peg seat, mass marks of 36 mm.", "Thermik folgt dem Körper. Tragwerk: das Brett und je Blockflöte ein konischer Stab mit dem Querschnitt des Mittelstücks (schlank), ein Gelenk an jedem Zapfensitz, Massemarken von 36 mm."),
    ],
    500: [
        T("Body for the 75 mm feature. Widening, stated: at 1:500 the recorders are 0.05 to 0.15 mm thick on paper and 0.3 mm apart, which neither prints nor reads; each is therefore typified as one upright block of its true height, widened from 28 to 78 mm of real diameter to its 150 mm share of the row and to 80 mm of depth (envelope solids), so that the four touch and read as one stepped organ-pipe outline on the 32 mm board; the top 75 mm of the three beaked blocks is the worn beak, and the bocal stays a slender tube of its true 6 mm on the bass block. Pegs and keys are left out.", "Körper für das Merkmal von 75 mm. Verbreiterung, ausdrücklich: bei 1:500 sind die Blockflöten auf dem Papier 0,05 bis 0,15 mm dick und 0,3 mm auseinander, was weder druckt noch lesbar ist; jede ist deshalb als ein aufrechter Block ihrer wahren Höhe typisiert, von 28 bis 78 mm wahrem Durchmesser auf ihren Anteil von 150 mm an der Reihe und auf 80 mm Tiefe verbreitert (Hüllkörper), so dass die vier sich berühren und als ein gestufter Orgelpfeifen-Umriss auf dem 32-mm-Brett lesbar sind; die obersten 75 mm der drei Schnabelblöcke sind der abgegriffene Schnabel, und das Anblasrohr bleibt ein schlankes Rohr seiner wahren 6 mm auf dem Bassblock. Zapfen und Klappen entfallen."),
        T("Thermal: the blocks give pearwood, maple and the worn beaks their coverage (envelope solids count for no area), the brass is the bocal. Structure: the board and one cylindrical rod of the mean middle-joint section per recorder (slender), mass marks of 90 mm; the rods stand on the board without joint marks.", "Thermik: die Blöcke geben Birnbaum, Ahorn und den abgegriffenen Schnäbeln ihre Abdeckung (Hüllkörper zählen für keine Fläche), das Messing ist das Anblasrohr. Tragwerk: das Brett und je Blockflöte ein zylindrischer Stab mit dem mittleren Querschnitt des Mittelstücks (schlank), Massemarken von 90 mm; die Stäbe stehen ohne Gelenkmarken auf dem Brett."),
    ],
}


def volume(s):
    """🧊️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.2, "texture": None, "glazing": None, "ground": 0.25},
        200: {"body": 0.2, "detail": 0.2, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REP_DECISIONS = {
    50: {
        "silhouette": T("The consort as it stands in the depot: a low beech board with four recorders upright on their pegs, rising like organ pipes from the 0.33 m soprano to the 0.93 m bass with its bocal. Every part is drawn as the solid it is (revolves, extrusions and lofts placed with the bones), so the leaning recorders of the played pose read right in all three views.", "Das Consort, wie es im Lager steht: ein niedriges Buchenbrett mit vier aufrecht auf ihren Zapfen stehenden Blockflöten, wie Orgelpfeifen ansteigend vom 0,33 m langen Sopran zum 0,93 m langen Bass mit Anblasrohr. Jedes Teil ist als der Körper gezeichnet, der es ist (Rotationskörper, Extrusionen und Lofts mit den Knochen platziert), so dass die geneigten Blockflöten der Spielpose in allen drei Ansichten stimmen."),
        "retained": T("Board with chamfer, pegs with collars; foot, middle and head joints with bell rims, socket rings and bulges, beaks, bass cap, bocal, strap eye, both keys with saddle, lever, touch and cup; windows, labium ramps, finger and thumb holes, five inventory stickers, the scuffed board edge.", "Brett mit Fase, Zapfen mit Kragen; Fuß-, Mittel- und Kopfstücke mit Becherrändern, Zapfenringen und Wülsten, Schnäbel, Basskappe, Anblasrohr, Gurtöse, beide Klappen mit Böckchen, Hebel, Drücker und Deckel; Aufschnitte, Labiumbahnen, Griff- und Daumenlöcher, fünf Inventaraufkleber, die verschrammte Brettkante."),
        "merged": T("The double holes of the two lowest fingers are single holes; the thread lapping of the tenons disappears in the joint lines.", "Die Doppellöcher der zwei untersten Finger sind einfache Löcher; die Fadenwicklung der Zapfen verschwindet in den Fugen."),
        "omitted": T("The bores, the windways and blocks inside the heads, key springs and pads, which no view sees.", "Die Bohrungen, Windkanäle und Blöcke in den Köpfen, Klappenfedern und Polster, die keine Ansicht sieht."),
        "thinElements": T("Bocal 6 mm, key levers 6 to 8 mm wide and 3 mm thick, soprano peg 8 mm: at true size through the 0.2 to 0.25 mm pen; holes of 6 to 11 mm and stickers are 0.1 mm texture outlines.", "Anblasrohr 6 mm, Klappenhebel 6 bis 8 mm breit und 3 mm dick, Sopranzapfen 8 mm: in wahrer Größe über den Stift von 0,2 bis 0,25 mm; Löcher von 6 bis 11 mm und Aufkleber sind Texturumrisse von 0,1 mm."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.25 mm, detail 0.18 mm, texture 0.1 mm, ground 0.35 mm; pale beech lightest, yellowed pearwood light, stained maple middle, worn beaks a step darker, windows black.", "Körperstift 0,25 mm, Detail 0,18 mm, Textur 0,1 mm, Boden 0,35 mm; helle Buche am hellsten, vergilbter Birnbaum hell, gebeizter Ahorn mittel, abgegriffene Schnäbel eine Stufe dunkler, Aufschnitte schwarz."),
        "overlays": T("Five regions: pearwood, maple, worn beaks, brass and the beech rack; each drawn body shape names its region.", "Fünf Regionen: Birnbaum, Ahorn, abgegriffene Schnäbel, Messing und der Buchenständer; jede gezeichnete Körperform nennt ihre Region."),
    },
    100: {
        "silhouette": T("Board, pegs and four turned recorders with bell, ring, bulge and beak, generalised for 1:100.", "Brett, Zapfen und vier gedrechselte Blockflöten mit Becher, Ring, Wulst und Schnabel, für 1:100 verallgemeinert."),
        "retained": T("Board, pegs, body and head of every recorder, beaks, cap, bocal, both keys.", "Brett, Zapfen, Körper und Kopf jeder Blockflöte, Schnäbel, Kappe, Anblasrohr, beide Klappen."),
        "merged": T("Foot and middle joint into one body, cap into the bass head, each key into one block.", "Fuß und Mittelstück zu einem Körper, die Kappe in den Basskopf, jede Klappe zu einem Block."),
        "omitted": T("Windows, holes, stickers, chamfer, saddle, strap eye.", "Aufschnitte, Löcher, Aufkleber, Fase, Böckchen, Gurtöse."),
        "thinElements": T("Bocal, keys and pegs at true size through the 0.2 mm pen.", "Anblasrohr, Klappen und Zapfen in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body and detail pen 0.2 mm, ground 0.25 mm.", "Körper- und Detailstift 0,2 mm, Boden 0,25 mm."),
        "overlays": T("The same five regions as at 1:50.", "Dieselben fünf Regionen wie bei 1:50."),
    },
    200: {
        "silhouette": T("Four slim turned bodies of rising height on a board: bell, head bulge and slanted beak still read, the bass with cap and bocal.", "Vier schlanke gedrechselte Körper ansteigender Höhe auf einem Brett: Becher, Kopfwulst und schräger Schnabel sind noch lesbar, der Bass mit Kappe und Anblasrohr."),
        "retained": T("Board, one body per recorder, three beaks, the bocal.", "Brett, ein Körper je Blockflöte, drei Schnäbel, das Anblasrohr."),
        "merged": T("All joints of a recorder into one body, the collars into the board.", "Alle Teile einer Blockflöte zu einem Körper, die Kragen in das Brett."),
        "omitted": T("Pegs, keys and all detail.", "Zapfen, Klappen und alle Details."),
        "thinElements": T("The bocal at its true 6 mm through the 0.2 mm pen.", "Das Anblasrohr in seinen wahren 6 mm über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body and detail pen 0.2 mm, ground 0.25 mm.", "Körper- und Detailstift 0,2 mm, Boden 0,25 mm."),
        "overlays": T("The same five regions; brass is the bocal alone.", "Dieselben fünf Regionen; Messing ist nur das Anblasrohr."),
    },
    500: {
        "silhouette": T("One stepped organ-pipe outline: four touching blocks of the true heights 0.33, 0.48, 0.65 and 0.93 m on the board, the bocal a short crook on the tallest. Each block is widened from its real 28 to 78 mm to 150 mm along the row and 80 mm across, because four separate lines 0.05 to 0.15 mm thick and 0.3 mm apart would not print.", "Ein gestufter Orgelpfeifen-Umriss: vier sich berührende Blöcke der wahren Höhen 0,33, 0,48, 0,65 und 0,93 m auf dem Brett, das Anblasrohr ein kurzer Bogen auf dem höchsten. Jeder Block ist von seinen wirklichen 28 bis 78 mm auf 150 mm längs der Reihe und 80 mm quer verbreitert, weil vier getrennte Linien von 0,05 bis 0,15 mm Dicke im Abstand von 0,3 mm nicht drucken würden."),
        "retained": T("Board, one block per recorder with its beak top, the bocal.", "Brett, ein Block je Blockflöte mit Schnabelkopf, das Anblasrohr."),
        "merged": T("Each recorder with its joints and cap into one block.", "Jede Blockflöte mit ihren Teilen und der Kappe zu einem Block."),
        "omitted": T("Pegs, keys, all detail.", "Zapfen, Klappen, alle Details."),
        "thinElements": T("The bocal at its true 6 mm through a 0.2 mm pen; every other shape is at least 32 mm thick.", "Das Anblasrohr in seinen wahren 6 mm über einen 0,2-mm-Stift; jede andere Form ist mindestens 32 mm dick."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.18 mm, ground 0.25 mm.", "Körperstift 0,18 mm, Boden 0,25 mm."),
        "overlays": T("The same five regions.", "Dieselben fünf Regionen."),
    },
}
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}


def representation(s):
    """🗺️ One authored representation: the same solid-placed shapes in elevation, front and plan, each view painted farthest first by the rest-pose nearness of the part."""
    plist = parts(s)
    fr = frames({})
    geometry = {}
    for view, near in NEARNESS.items():
        def key(k):
            q = [near(world(fr, plist[k].bone, x)) for x in plist[k].points()]
            return (round(sum(q) / len(q) + (0.05 if plist[k].flags.get("texture") else 0.0), 4), k)
        geometry[view] = [plist[k].shape(2.0 + rank * 0.01) for rank, k in enumerate(sorted(range(len(plist)), key=key))]
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": [], "geometry": geometry, "decisions": REP_DECISIONS[s]}


# ---------------------------------------------------------------- rig masses and sections
def finish_rig():
    """🦴️ Masses and sections into the rig."""
    by = {b["id"]: b for b in RIG_BONES}
    for bid, (m, c) in MASS.items():
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": "recorder-catalogues" if not (bid == "rack" or bid.startswith("peg")) else "wood-properties"}
    by["rack"]["section"] = {"areaM2": r6(BOARD_W * BOARD_T), "secondMomentM4": float(f"{BOARD_W * BOARD_T ** 3 / 12:.4e}"), "extremeFibreM": r6(BOARD_T / 2), "material": "beech-oiled", "title": T("Beech board 200 x 27 mm, flat", "Buchenbrett 200 x 27 mm, flach")}
    for name in ORDER:
        q = R[name]
        d, b = q["m0"] + q["m1"], q["bore"]
        by[name]["section"] = {"areaM2": float(f"{math.pi / 4 * (d * d - b * b):.4e}"), "secondMomentM4": float(f"{math.pi / 64 * (d ** 4 - b ** 4):.4e}"), "extremeFibreM": r6(d / 2), "material": q["wood"], "title": T(f"Middle joint of the {q['en']} recorder: tube {d * 1000:.0f} mm with a {b * 1000:.0f} mm bore", f"Mittelstück der {q['de']}blockflöte: Rohr {d * 1000:.0f} mm mit {b * 1000:.0f} mm Bohrung")}


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T("Stored, the board rests flat on the floor (one contact of 0.62 x 0.20 m) and every recorder stands on the collar of its peg; carried, two hands under the board ends are pins and the board spans 0.62 m between them; played, each of the three beaked recorders rests on the lower lip and the right thumb (pins), the bass hangs on its neck strap and the right thumb, the fingers press 3 N on the holes and 1.5 N on a key, and the rack stays on the floor.", "Gelagert liegt das Brett flach auf dem Boden (ein Kontakt von 0,62 x 0,20 m), und jede Blockflöte steht auf dem Kragen ihres Zapfens; getragen sind zwei Hände unter den Brettenden Gelenke, und das Brett spannt 0,62 m zwischen ihnen; gespielt ruht jede der drei Schnabelflöten auf Unterlippe und rechtem Daumen (Gelenke), der Bass hängt an Tragegurt und rechtem Daumen, die Finger drücken mit 3 N auf die Löcher und mit 1,5 N auf eine Klappe, und der Ständer bleibt am Boden."),
        T("The solver treats the asset as one rigid body, so in the played pose the split between the floor and the hands follows its equal-stiffness assumption, not five separate bodies. Masses are turned volumes less the bore times density (pear 700, maple 630, beech 720 kg/m3), the brass bocal 45 g, the keys 12 and 22 g.", "Der Löser behandelt das Asset als einen starren Körper, daher folgt in der Spielpose die Aufteilung zwischen Boden und Händen seiner Annahme gleicher Steifigkeit, nicht fünf getrennten Körpern. Massen sind gedrechselte Volumen abzüglich der Bohrung mal Dichte (Birne 700, Ahorn 630, Buche 720 kg/m3), das Messing-Anblasrohr 45 g, die Klappen 12 und 22 g."),
    ],
    "clinical": False,
}


def build(areas):
    """🏗️ Assembles and writes the document."""
    finish_rig()
    bx, by_, bz = bounds(P50, {})
    kg = {n: instrument_kg(n) for n in ORDER}
    asset = {
        "id": "used-recorder-set",
        "category": "objects",
        "title": T("Used Recorder Consort", "Gebrauchtes Blockflötenquartett"),
        "summary": T(
            f"A second-hand school consort of four baroque-fingered recorders as the instrument depot of a music school hands it out again, cleaned and oiled: soprano in c'' (0.325 m, {kg['soprano'] * 1000:.0f} g) and alto in f' (0.475 m, {kg['alto'] * 1000:.0f} g) of yellowed pearwood, tenor in c' (0.645 m, {kg['tenor'] * 1000:.0f} g) with one brass key and bass in f (0.93 m, {kg['bass']:.2f} kg) with cap, brass bocal and one key of stained maple, standing upright on the four turned pegs of a 0.62 x 0.20 m beech rack; the beaks are worn to the bare wood, the brass is tarnished, every head and the board carry an inventory sticker of the school and one board edge is scuffed. {M_TOTAL:.2f} kg together. Poses: stored on the rack, carried on the rack by two hands, played standing by a quartet.",
            f"Ein gebrauchtes Schul-Consort aus vier Blockflöten barocker Griffweise, wie es das Instrumentenlager einer Musikschule wieder ausgibt, gereinigt und geölt: Sopran in c'' (0,325 m, {kg['soprano'] * 1000:.0f} g) und Alt in f' (0,475 m, {kg['alto'] * 1000:.0f} g) aus vergilbtem Birnbaum, Tenor in c' (0,645 m, {kg['tenor'] * 1000:.0f} g) mit einer Messingklappe und Bass in f (0,93 m, {kg['bass']:.2f} kg) mit Kappe, Messing-Anblasrohr und einer Klappe aus gebeiztem Ahorn, aufrecht auf den vier gedrechselten Zapfen eines Buchenständers von 0,62 x 0,20 m; die Schnäbel sind bis aufs blanke Holz abgegriffen, das Messing ist angelaufen, jeder Kopf und das Brett tragen einen Inventaraufkleber der Schule, und eine Brettkante ist verschrammt. Zusammen {M_TOTAL:.2f} kg. Posen: auf dem Ständer gelagert, auf dem Ständer mit zwei Händen getragen, im Stehen von einem Quartett gespielt."),
        "tags": [tag(t) for t in TAG_IDS],
        "provenance": {"author": "Semio staffage authors (used and reclaimed completion, row 43)", "method": "handcrafted", "created": "2026-12-23", "references": REFS,
                       "notes": T(
                           f"Recorder (Hornbostel-Sachs 421.221.12), consort of four: lengths 0.325, 0.475, 0.645 and 0.930 m (the bass to the top of its cap, 0.984 m to the crest of the bocal), largest diameters 33, 46, 57 and 78 mm at the bell rims, bores 11, 17, 22 and 31 mm, masses {kg['soprano'] * 1000:.0f} g, {kg['alto'] * 1000:.0f} g, {kg['tenor'] * 1000:.0f} g and {kg['bass'] * 1000:.0f} g from turned volume less bore times density. Rack: beech board 620 x 200 x 27 mm with four pegs at 150 mm pitch, {M_RACK:.2f} kg. All dimensions are recalled catalogue-typical values (authored-estimate); a web search of this session gave only rounded lengths (about 30, 45, 60 and 90 cm; a museum bass of 0.94 m in three sections) that the model agrees with. Traces of use: beaks worn to the bare wood, yellowed lacquer, tarnished bocal and keys, inventory stickers, a scuffed board edge. Nothing that stops the consort from being played.",
                           f"Blockflöte (Hornbostel-Sachs 421.221.12), Consort aus vier Instrumenten: Längen 0,325, 0,475, 0,645 und 0,930 m (der Bass bis zur Kappenoberkante, 0,984 m bis zum Bogen des Anblasrohrs), größte Durchmesser 33, 46, 57 und 78 mm an den Becherrändern, Bohrungen 11, 17, 22 und 31 mm, Massen {kg['soprano'] * 1000:.0f} g, {kg['alto'] * 1000:.0f} g, {kg['tenor'] * 1000:.0f} g und {kg['bass'] * 1000:.0f} g aus gedrechseltem Volumen abzüglich Bohrung mal Dichte. Ständer: Buchenbrett 620 x 200 x 27 mm mit vier Zapfen im Abstand von 150 mm, {M_RACK:.2f} kg. Alle Maße sind erinnerte katalogtypische Werte (authored-estimate); eine Websuche dieser Sitzung ergab nur gerundete Längen (etwa 30, 45, 60 und 90 cm; ein Museumsbass von 0,94 m in drei Teilen), mit denen das Modell übereinstimmt. Gebrauchsspuren: bis aufs blanke Holz abgegriffene Schnäbel, vergilbter Lack, angelaufenes Anblasrohr und Klappen, Inventaraufkleber, eine verschrammte Brettkante. Nichts, was das Spielen verhindert.")},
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
        "presentation": {"defaultPose": "stored", "defaultClip": "play", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] instruments kg { {n: round(v, 4) for n, v in kg.items()} } rack {M_RACK:.3f} total {M_TOTAL:.3f}")
    print(f"[DEBUG] stored bounds x {bx} y {by_} z {bz}")
    print(f"[DEBUG] played bounds {bounds(P50, PLAYED)}")
    fr = frames(PLAYED)
    for n in ORDER:
        tip = world(fr, "bass-bocal", (BOCAL[-1][0], 0, BOCAL[-1][1])) if n == "bass" else world(fr, n, (R[n]["L"], 0, -0.38 * R[n]["rh"]))
        print(f"[DEBUG] {n} mouth point {[round(c, 3) for c in tip]} foot {[round(c, 3) for c in fr[n][0]]}")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} body {len(pl)} thermal {len(thermal_list(pl, s))} structure {len(structure_list(pl, s))}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
