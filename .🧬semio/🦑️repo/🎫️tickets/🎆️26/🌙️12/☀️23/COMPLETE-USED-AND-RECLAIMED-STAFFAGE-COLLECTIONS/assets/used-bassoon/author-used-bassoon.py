"""🎼️ Authoritative generator of the staffage asset `used-bassoon`: every hand-chosen number of the used maple bassoon (four joints, bocal and seat strap lying in the open plush-lined case) lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-bassoon.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

Every physical part is defined once in the rest frame of its bone (u along the bone, v its normal, w lateral) and written twice: as a 3D solid of the `volumes` lists and as 2D shapes with a `solid` placement (or a loft shape) of the same geometry, so the three views and the model agree in every pose and clip instant.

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


def mitres(path):
    """🪚️ Per point of a (u, w, r) tube path the section rotation (x = v, y in the plane of the path, so that no run twists) and the mitre factor that keeps the tube round and equally thick through its bends."""
    turns = [math.atan2(b1 - b0, a1 - a0) for (a0, b0, _), (a1, b1, _) in zip(path, path[1:])]
    out = []
    for before, after in zip(turns[:1] + turns, turns + turns[-1:]):
        half = math.remainder(after - before, TAU) / 2
        c, s = math.cos((before + half) / 2) / 2, -math.sin((before + half) / 2) / 2
        out.append(([round(c + s, 9), round(c + s, 9), round(c - s, 9), round(c - s, 9)], 1 / math.cos(half)))
    return out


class Part:
    """🧩️ One physical part of one scale on one bone: its 3D solid and its 2D shapes with the same geometry.

    Kinds (bone-local metres): `box` lo/hi (u, v, w), drawn as a v sweep of its (u, w) rectangle; `pv` an extrusion of a (u, w) profile along v; `pu` an extrusion of a (v, w) profile along u;
    `ring` a (u, w) rectangle `outer` pierced by the rectangle `hole`, extruded along v (the wall ring of a tray), drawn as its four wall strips; `ru` a revolve about the bone axis u of an open profile (axial, radial) closed through the axis;
    `rh` a hollow revolve: the wall between the profiles `outer` and `inner`, drawn by its outer profile; `loft` a loft of sections (u, v, w, half v, half w) with the limb rotation, drawn as the same loft shape;
    `tube` a loft of round sections along a path of (u, w, r) in the plane v = 0, each mitred by `mitres`, drawn as the same loft shape.
    """

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, pen=None, mass=0.0, com=None, filled=True):
        self.id, self.bone, self.material, self.kind, self.geo, self.region, self.role, self.tone = pid, bone, material, kind, geo, region, role, tone
        self.flags, self.pen, self.mass, self.com, self.filled = flags or {}, pen, mass, com, filled

    def sections(self):
        """🍥️ The loft sections of a loft or tube part."""
        if self.kind == "loft":
            return [{"at": [r6(u), r6(v), r6(w)], "rx": r6(hv), "ry": r6(hw), "rotation": LIMB} for u, v, w, hv, hw in self.geo["sections"]]
        return [{"at": [r6(a), 0.0, r6(b)], "rx": r6(r), "ry": r6(r * m), "rotation": q} for (a, b, r), (q, m) in zip(self.geo["path"], mitres(self.geo["path"]))]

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
        elif self.kind == "ring":
            s = {"kind": "extrude", "profile": pts([(w, u) for u, w in ccw(g["outer"])]), "holes": [pts([(w, u) for u, w in ccw(g["hole"])][::-1])], "plane": "zx", "from": r6(g["v0"]), "to": r6(g["v1"])}
        elif self.kind == "ru":
            s = {"kind": "revolve", "profile": pts(g["profile"]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind == "rh":
            loop = list(g["outer"]) + list(g["inner"])[::-1]
            s = {"kind": "revolve", "profile": pts(loop + [loop[0]]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind in ("loft", "tube"):
            s = {"kind": "loft", "sections": self.sections(), "capStart": True, "capEnd": True}
        else:
            raise ValueError(self.kind)
        out = {"id": self.id, **s, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out

    def cells(self):
        """🧱️ The drawn pieces of the part: (id, kind, geometry), four wall strips for a ring, else the part itself."""
        g = self.geo
        if self.kind != "ring":
            return [(self.id, self.kind, g)]
        (a0, b0), (a1, b1) = g["outer"][0], g["outer"][2]
        (c0, d0), (c1, d1) = g["hole"][0], g["hole"][2]
        strips = [("near", rect(a0, a1, b0, d0)), ("far", rect(a0, a1, d1, b1)), ("start", rect(a0, c0, d0, d1)), ("end", rect(c1, a1, d0, d1))]
        return [(f"{self.id}-{n}", "pv", {"profile": c, "v0": g["v0"], "v1": g["v1"]}) for n, c in strips]

    def shapes(self):
        """✏️ The 2D shapes of the part (the same in elevation, front and plan), each with its sample points."""
        out = []
        for sid, kind, g in self.cells():
            shape = {"id": sid, "bone": self.bone, "role": self.role, "z": 0, "filled": self.filled, "tone": self.tone}
            if self.region:
                shape["region"] = self.region
            shape["material"] = self.material
            if self.pen is not None:
                shape["penMm"] = self.pen
            if kind in ("loft", "tube"):
                shape.update({"kind": "loft", "sections": self.sections()})
            else:
                if kind == "box":
                    lo, hi = g["lo"], g["hi"]
                    points, solid = rect(lo[0], hi[0], lo[2], hi[2]), {"kind": "extruded", "sweep": "v", "z0": r6(lo[1]), "z1": r6(hi[1])}
                elif kind == "pv":
                    points, solid = g["profile"], {"kind": "extruded", "sweep": "v", "z0": r6(g["v0"]), "z1": r6(g["v1"])}
                elif kind == "pu":
                    points, solid = g["profile"], {"kind": "extruded", "sweep": "u", "z0": r6(g["u0"]), "z1": r6(g["u1"])}
                elif kind in ("ru", "rh"):
                    prof = g["profile"] if kind == "ru" else g["outer"]
                    points = [(prof[0][0], 0.0)] + list(prof) + [(prof[-1][0], 0.0)]
                    solid = {"kind": "revolved", "axisBone": self.bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}
                else:
                    raise ValueError(kind)
                shape.update({"kind": "poly", "points": pts(points if kind in ("ru", "rh") else ccw(points)), "closed": True, "solid": solid})
            out.append((shape, sample(kind, g)))
        return out

    def points(self):
        """📍️ Sample points of the part in its bone frame, for the bounds."""
        return [q for _, kind, g in self.cells() for q in sample(kind, g)]


def sample(kind, g):
    """📍️ Sample points of one drawn piece in its bone frame, for bounds and paint order."""
    if kind == "box":
        lo, hi = g["lo"], g["hi"]
        return [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
    if kind == "pv":
        return [(a, v, b) for a, b in g["profile"] for v in (g["v0"], g["v1"])]
    if kind == "pu":
        return [(u, a, b) for a, b in g["profile"] for u in (g["u0"], g["u1"])]
    if kind in ("ru", "rh"):
        prof = g["profile"] if kind == "ru" else g["outer"]
        return [(a, r * math.cos(t), r * math.sin(t)) for a, r in prof for t in [TAU * k / 16 for k in range(16)]]
    if kind == "loft":
        return [(u, v + hv * math.cos(t), w + hw * math.sin(t)) for u, v, w, hv, hw in g["sections"] for t in [TAU * k / 16 for k in range(16)]]
    return [(a + da, r * math.cos(t), b + db) for a, b, r in g["path"] for t in [TAU * k / 8 for k in range(8)] for da, db in ((r * math.sin(t), 0), (0, r * math.sin(t)))]


TX = {"role": "texture", "flags": {"texture": True}, "filled": False}
SHEET = {"sheet": True}
SLENDER = {"slender": True}

# ---------------------------------------------------------------- reference numbers (report table)
L, D, HB, HL, WT = 0.700, 0.340, 0.090, 0.050, 0.008
PAD, LID_PAD, DIV_H, DIV_T = 0.010, 0.012, 0.040, 0.008
Y0 = WT + PAD
OPEN = 100.0
RHO_MAPLE, RHO_PLY, RHO_PLUSH, RHO_NS, RHO_STEEL, RHO_LEATHER = 630.0, 520.0, 120.0, 8700.0, 7850.0, 900.0
BOOT_L, WING_L, LONG_L, BELL_L, TENON = 0.445, 0.480, 0.555, 0.340, 0.035
BORE_GAP = 0.0145
BOOT_HV, BOOT_HW = 0.0230, 0.0320
KG = {"boot": 1.17, "boot-key": 0.03, "wing": 0.65, "long": 0.90, "long-key": 0.02, "bell": 0.48, "bocal": 0.05}
WING = [(-TENON, 0.0125), (0.0, 0.0125), (0.0, 0.0175), (0.10, 0.0172), (0.40, 0.0150), (0.455, 0.0135)]
WING_RING = [(0.455, 0.0155), (0.480, 0.0155)]
WING_FLARE = [(0.165, -0.004, 0.0, 0.0100, 0.0120), (0.215, -0.0115, 0.0, 0.0145, 0.0170), (0.335, -0.0115, 0.0, 0.0145, 0.0170), (0.405, -0.004, 0.0, 0.0100, 0.0120)]
FLARE_V = 0.0260
LONGJ = [(-TENON, 0.0145), (0.0, 0.0145), (0.0, 0.0185), (LONG_L, 0.0215), (LONG_L, 0.0155), (LONG_L + 0.030, 0.0155)]
BELL_OUT = [(0.0, 0.0235), (0.020, 0.0245), (0.100, 0.0235), (0.280, 0.0275), (0.315, 0.0285)]
BELL_IN = [(0.0, 0.0155), (0.315, 0.0195)]
RING_OUT = [(0.315, 0.0310), (0.335, 0.0310), (0.340, 0.0295)]
RING_IN = [(0.315, 0.0195), (0.340, 0.0200)]
BOCAL = [(-0.020, 0.0, 0.0055), (0.050, 0.002, 0.0050), (0.090, 0.012, 0.0046), (0.120, 0.035, 0.0043), (0.135, 0.065, 0.0040), (0.135, 0.095, 0.0038), (0.120, 0.125, 0.0036), (0.095, 0.150, 0.0034), (0.065, 0.170, 0.0032), (0.040, 0.183, 0.0030)]
BOCAL_100 = [(-0.020, 0.0, 0.0055), (0.060, 0.003, 0.0050), (0.115, 0.030, 0.0044), (0.137, 0.080, 0.0039), (0.118, 0.128, 0.0036), (0.075, 0.164, 0.0033), (0.040, 0.183, 0.0030)]
BOCAL_200 = [(-0.020, 0.0, 0.0055), (0.070, 0.005, 0.0048), (0.132, 0.060, 0.0040), (0.118, 0.128, 0.0036), (0.040, 0.183, 0.0030)]
BOCAL_500 = [(-0.020, 0.0, 0.0055), (0.065, 0.004, 0.0048), (0.118, 0.034, 0.0043), (0.136, 0.082, 0.0038), (0.112, 0.134, 0.0035), (0.040, 0.183, 0.0030)]
LIPS = (-0.004, 0.0, 0.206)
STRAP_L, STRAP_W, STRAP_T = 0.250, 0.045, 0.002
HOOK = [(STRAP_L - 0.006, 0.0, 0.002), (STRAP_L + 0.016, 0.0, 0.002), (STRAP_L + 0.026, 0.005, 0.002), (STRAP_L + 0.024, 0.012, 0.002), (STRAP_L + 0.014, 0.013, 0.002)]
HOOK_TIP = (STRAP_L + 0.024, -0.001, 0.006)
EYE = [(0.004, -0.007, 0.0015), (-0.008, -0.007, 0.0015), (-0.013, 0.0, 0.0015), (-0.008, 0.007, 0.0015), (0.004, 0.007, 0.0015)]
EYE_AT = (-0.012, 0.0, 0.0)
REST = {"boot": (0.030, Y0 + 0.0265, 0.005), "wing": (0.050, Y0 + FLARE_V, 0.072), "long": (0.050, Y0 + 0.0215, 0.130), "bell": (0.015, Y0 + 0.0310, -0.075), "bocal": (0.540, Y0 + 0.0055, -0.150), "strap": (0.050, Y0, -0.139)}
ASSEMBLED = {"wing": (BOOT_L, 0.0, BORE_GAP), "long": (BOOT_L, 0.0, -BORE_GAP), "bell": (LONG_L, 0.0, 0.0), "bocal": (WING_L, 0.0, 0.0)}
PARENT = {"wing": "boot", "long": "boot", "bell": "long", "bocal": "wing"}
KEY_BOOT = dict(hinge=0.135, v=BOOT_HV + 0.006, cup=-0.035, cup_r=0.014, lift=0.004)
KEY_LONG = dict(hinge=0.300, v=0.0260, cup=-0.050, cup_r=0.011, touch=-0.140, lift=0.003)
PRESS_BOOT = round(math.degrees(math.atan(KEY_BOOT["lift"] / -KEY_BOOT["cup"])), 2)
PRESS_LONG = round(math.degrees(math.atan(KEY_LONG["lift"] / -KEY_LONG["cup"])), 2)
TILT, LEAN = 110.0, -15.0
MOUTH = (0.0, 1.170, 0.780)
SEAT_Y = 0.450
CARRY_Y = 0.750
HANDLE_OUT = 0.030
MAPLE, WORN, NS, RING, SHELL, SCUFF, PLUSH, LEATHER, STEEL, TAPE, PAPER = "maple-varnished", "maple-worn", "nickel-silver-tarnished", "plastic-ring-yellowed", "leathercloth-plywood", "leathercloth-scuffed", "plush-lining", "leather-worn", "nickel-steel", "cloth-tape", "paper-label"
TONE = {MAPLE: 0.5, WORN: 0.28, NS: 0.2, RING: 0.08, SHELL: 0.8, SCUFF: 0.5, PLUSH: 0.6, LEATHER: 0.68, STEEL: 0.25, TAPE: 0.35, PAPER: 0.05}


def P(pid, bone, material, kind, geo, region=None, **kw):
    """🧩️ A part in the tone of its material."""
    kw.setdefault("tone", TONE[material])
    return Part(pid, bone, material, kind, geo, region, **kw)


def cup(pid, bone, u, w, r, v0, v1, n=12, **kw):
    """🔘️ A round key cup or plate standing on the tube."""
    return P(pid, bone, NS, "pv", {"profile": circle(u, w, r, n), "v0": min(v0, v1), "v1": max(v0, v1)}, "keywork", role="detail", pen=0.18, **kw)


def rod(pid, bone, u0, u1, v0, v1, w, r=0.002):
    """📏️ A key rod along the joint."""
    return P(pid, bone, NS, "loft", {"sections": [(u0, v0, w, r, r), (u1, v1, w, r, r)]}, "keywork", role="detail", pen=0.18, flags=SLENDER)


def patch(pid, bone, material, u0, u1, w0, w1, v, up=1, region=None, **kw):
    """🩹️ A thin texture patch lying on a face at the height v, standing proud towards `up` (+1 or -1 along v)."""
    a, b = sorted((v - up * 0.0005, v + up * 0.0012))
    return P(pid, bone, material, "pv", {"profile": rect(u0, u1, w0, w1), "v0": a, "v1": b}, region, **{**TX, **kw})


def case_parts(s):
    """🧳️ The lower shell of the case with lining, partitions, handle, latches and hinges at scale 1:s."""
    out = []
    outer = rect(0.0, L, -D / 2, D / 2)
    wall = WT if s < 500 else 0.020
    hole = rect(wall, L - wall, -D / 2 + wall, D / 2 - wall)
    m_floor, m_wall = L * D * WT * RHO_PLY, 2 * (L + D - 2 * WT) * WT * (HB - WT) * RHO_PLY
    out.append(P("case-floor", "case", SHELL, "box", {"lo": (0.0, 0.0, -D / 2), "hi": (L, WT, D / 2)}, "case-shell", flags=SHEET, pen=0.2 if s == 500 else None, mass=m_floor, com=(L / 2, WT / 2, 0.0)))
    out.append(P("case-walls", "case", SHELL, "ring", {"outer": outer, "hole": hole, "v0": WT, "v1": HB}, "case-shell", mass=m_wall, com=(L / 2, (WT + HB) / 2, 0.0)))
    if s == 500:
        out.append(P("lining-face", "case", PLUSH, "pv", {"profile": rect(0.020, 0.680, -0.150, 0.150), "v0": WT, "v1": WT + 0.001}, "case-lining", **TX))
        out.append(P("handle", "handle", LEATHER, "box", {"lo": (-0.060, -0.040, -HANDLE_OUT), "hi": (0.060, 0.025, 0.0)}, "leather"))
        out.append(P("latch-face", "case", STEEL, "box", {"lo": (0.110, 0.050, -D / 2 - 0.001), "hi": (0.190, 0.090, -D / 2)}, "case-fittings", **TX))
        return out
    m_pad = (L - 2 * WT) * (D - 2 * WT) * PAD * RHO_PLUSH
    out.append(P("lining-bed", "case", PLUSH, "box", {"lo": (WT, WT, -D / 2 + WT), "hi": (L - WT, Y0, D / 2 - WT)}, "case-lining", flags=SHEET, mass=m_pad, com=(L / 2, WT + PAD / 2, 0.0)))
    if s == 50:
        dividers = [("divider-long", 0.008, 0.692, 0.097, 0.105), ("divider-wing", 0.008, 0.692, 0.043, 0.051), ("divider-boot", 0.008, 0.490, -0.041, -0.033), ("divider-bell", 0.008, 0.366, -0.1155, -0.1075),
                    ("partition-bell", 0.358, 0.366, -0.1075, -0.041), ("partition-boot", 0.482, 0.490, -0.033, 0.043)]
        for pid, u0, u1, w0, w1 in dividers:
            out.append(P(pid, "case", PLUSH, "box", {"lo": (u0, Y0, w0), "hi": (u1, Y0 + DIV_H, w1)}, "case-lining", tone=0.66, mass=(u1 - u0) * (w1 - w0) * DIV_H * 250.0, com=((u0 + u1) / 2, Y0 + DIV_H / 2, (w0 + w1) / 2)))
        for i, u in enumerate((0.150, 0.550)):
            out.append(P(f"latch-{i + 1}", "case", STEEL, "box", {"lo": (u - 0.018, HB - 0.032, -D / 2 - 0.007), "hi": (u + 0.018, HB, -D / 2)}, "case-fittings", role="detail", pen=0.18, mass=0.04, com=(u, HB - 0.016, -D / 2)))
        for i, (u0, u1) in enumerate(((0.0, 0.055), (L - 0.055, L))):
            out.append(P(f"scuff-front-{i + 1}", "case", SCUFF, "box", {"lo": (u0, 0.0, -D / 2 - 0.0012), "hi": (u1, 0.040, -D / 2 + 0.0005)}, None, **TX))
            out.append(P(f"scuff-back-{i + 1}", "case", SCUFF, "box", {"lo": (u0, 0.0, D / 2 - 0.0005), "hi": (u1, 0.040, D / 2 + 0.0012)}, None, **TX))
        for i, (u0, u1) in enumerate(((-0.0012, 0.0005), (L - 0.0005, L + 0.0012))):
            out.append(P(f"scuff-end-{i + 1}", "case", SCUFF, "box", {"lo": (u0, 0.0, -D / 2), "hi": (u1, 0.040, -D / 2 + 0.060)}, None, **TX))
        out.append(P("depot-sticker", "case", PAPER, "box", {"lo": (0.425, 0.028, -D / 2 - 0.0012), "hi": (0.505, 0.072, -D / 2 + 0.0005)}, None, **TX))
        out.append(P("sticker-ghost", "case", SCUFF, "box", {"lo": (0.215, 0.034, -D / 2 - 0.0012), "hi": (0.275, 0.074, -D / 2 + 0.0005)}, None, **TX))
        out.append(P("hinge-1", "hinge", STEEL, "tube", {"path": [(-0.230, 0.0, 0.006), (-0.170, 0.0, 0.006)]}, "case-fittings", role="detail", pen=0.18, mass=0.03, com=(-0.2, 0.0, 0.0)))
        out.append(P("hinge-2", "hinge", STEEL, "tube", {"path": [(0.170, 0.0, 0.006), (0.230, 0.0, 0.006)]}, "case-fittings", role="detail", pen=0.18, mass=0.03, com=(0.2, 0.0, 0.0)))
        out.append(P("handle", "handle", LEATHER, "tube", {"path": [(-0.062, 0.002, 0.007), (-0.058, -0.016, 0.007), (-0.044, -HANDLE_OUT + 0.007, 0.007), (0.044, -HANDLE_OUT + 0.007, 0.007), (0.058, -0.016, 0.007), (0.062, 0.002, 0.007)]}, "leather", role="detail", pen=0.2, mass=0.09, com=(0.0, 0.0, -0.018)))
        out.append(P("handle-tape", "handle", TAPE, "tube", {"path": [(-0.030, -HANDLE_OUT + 0.007, 0.0092), (0.012, -HANDLE_OUT + 0.007, 0.0092)]}, "leather", role="detail", pen=0.18, mass=0.01, com=(-0.01, 0.0, -0.023)))
    elif s == 100:
        out.append(P("handle", "handle", LEATHER, "tube", {"path": [(-0.062, 0.002, 0.0075), (-0.052, -HANDLE_OUT + 0.0075, 0.0075), (0.052, -HANDLE_OUT + 0.0075, 0.0075), (0.062, 0.002, 0.0075)]}, "leather", role="detail", pen=0.2))
        for i, u in enumerate((0.150, 0.550)):
            out.append(P(f"latch-{i + 1}-face", "case", STEEL, "box", {"lo": (u - 0.022, HB - 0.040, -D / 2 - 0.001), "hi": (u + 0.022, HB, -D / 2)}, "case-fittings", **TX))
        for i, u in enumerate((0.150, 0.550)):
            out.append(P(f"hinge-{i + 1}-face", "case", STEEL, "box", {"lo": (u - 0.030, HB - 0.020, D / 2), "hi": (u + 0.030, HB, D / 2 + 0.001)}, "case-fittings", **TX))
    else:
        out.append(P("handle", "handle", LEATHER, "box", {"lo": (-0.060, -0.015, -HANDLE_OUT), "hi": (0.060, 0.015, 0.0)}, "leather"))
        out.append(P("latch-face", "case", STEEL, "box", {"lo": (0.130, HB - 0.036, -D / 2 - 0.001), "hi": (0.190, HB, -D / 2)}, "case-fittings", **TX))
    return out


def lid_parts(s):
    """🚪️ The lid on its hinge line: u from the hinge to the front edge, v from the rim to the outer face, w along the hinge."""
    out = []
    outer = rect(0.0, D, -L / 2, L / 2)
    hole = rect(WT, D - WT, -L / 2 + WT, L / 2 - WT)
    m_top, m_wall = L * D * WT * RHO_PLY, 2 * (L + D - 2 * WT) * WT * (HL - WT) * RHO_PLY
    if s == 500:
        out.append(P("lid-slab", "lid", SHELL, "box", {"lo": (0.0, -0.025, -L / 2), "hi": (D, HL, L / 2)}, "case-shell"))
        out.append(patch("lid-lining-face", "lid", PLUSH, 0.020, D - 0.020, -L / 2 + 0.020, L / 2 - 0.020, -0.025, up=-1, region="case-lining"))
        return out
    out.append(P("lid-walls", "lid", SHELL, "ring", {"outer": outer, "hole": hole, "v0": 0.0, "v1": HL - WT}, "case-shell", mass=m_wall, com=(D / 2, (HL - WT) / 2, 0.0)))
    out.append(P("lid-top", "lid", SHELL, "box", {"lo": (0.0, HL - WT, -L / 2), "hi": (D, HL, L / 2)}, "case-shell", flags=SHEET, mass=m_top, com=(D / 2, HL - WT / 2, 0.0)))
    if s <= 100:
        m = (L - 2 * WT) * (D - 2 * WT) * LID_PAD * RHO_PLUSH
        out.append(P("lid-lining", "lid", PLUSH, "box", {"lo": (WT, HL - WT - LID_PAD, -L / 2 + WT), "hi": (D - WT, HL - WT, L / 2 - WT)}, "case-lining", flags=SHEET, mass=m, com=(D / 2, HL - WT - LID_PAD / 2, 0.0)))
    if s == 50:
        for i, w in enumerate((-0.200, 0.200)):
            out.append(P(f"hasp-{i + 1}", "lid", STEEL, "box", {"lo": (D, 0.0, w - 0.018), "hi": (D + 0.007, 0.022, w + 0.018)}, "case-fittings", role="detail", pen=0.18, mass=0.03, com=(D, 0.011, w)))
        for i, w in enumerate((-L / 2, L / 2 - 0.055)):
            out.append(P(f"lid-scuff-{i + 1}", "lid", SCUFF, "box", {"lo": (D - 0.0005, 0.0, w), "hi": (D + 0.0012, HL, w + 0.055)}, None, **TX))
    return out


def boot_parts(s):
    """👢️ The boot joint: oval maple body with the two bores side by side, U-bend cap, top band and its keys."""
    out = []
    hv, hw = BOOT_HV, BOOT_HW
    if s == 500:
        out.append(P("boot-bar", "boot", MAPLE, "box", {"lo": (0.0, WT - REST["boot"][1], -0.080), "hi": (BOOT_L, WT + 0.075 - REST["boot"][1], -0.005)}, "maple", flags={"envelope": True}))
        return out
    if s == 200:
        out.append(P("boot-body", "boot", MAPLE, "loft", {"sections": [(0.0, 0.0, 0.0, hv + 0.0015, hw + 0.0015), (BOOT_L, 0.0, 0.0, hv + 0.0015, hw + 0.0015)]}, "maple"))
        out.append(patch("boot-keys-face", "boot", NS, 0.070, 0.330, -0.016, 0.016, hv + 0.0015, region="keywork"))
        return out
    out.append(P("boot-cap", "boot", NS, "loft", {"sections": [(0.0, 0.0, 0.0, hv - 0.005, hw - 0.005), (0.007, 0.0, 0.0, hv + 0.0015, hw + 0.0015), (0.040, 0.0, 0.0, hv + 0.0015, hw + 0.0015)]}, "keywork", mass=0.10, com=(0.02, 0.0, 0.0)))
    if s == 100:
        out.append(P("boot-body", "boot", MAPLE, "loft", {"sections": [(0.040, 0.0, 0.0, hv, hw), (BOOT_L, 0.0, 0.0, hv + 0.0015, hw + 0.0015)]}, "maple"))
        out.append(patch("boot-keys-face", "boot", NS, 0.070, 0.330, -0.016, 0.016, hv, region="keywork"))
        k = KEY_BOOT
        out.append(cup("pancake-key", "boot-key", k["cup"], 0.0, k["cup_r"], -0.002, 0.004))
        return out
    out.append(P("boot-body", "boot", MAPLE, "loft", {"sections": [(0.040, 0.0, 0.0, hv, hw), (0.425, 0.0, 0.0, hv, hw)]}, "maple", mass=KG["boot"] - 0.37, com=(0.235, 0.0, 0.0)))
    out.append(P("boot-band", "boot", NS, "loft", {"sections": [(0.425, 0.0, 0.0, hv + 0.0015, hw + 0.0015), (BOOT_L, 0.0, 0.0, hv + 0.0015, hw + 0.0015)]}, "keywork", mass=0.05, com=(0.435, 0.0, 0.0)))
    out.append(P("boot-eye", "boot", NS, "tube", {"path": EYE}, "keywork", role="detail", pen=0.18))
    out.append(P("boot-socket-wing", "boot", MAPLE, "pu", {"profile": circle(0.0, BORE_GAP, 0.0125, 10), "u0": BOOT_L - 0.006, "u1": BOOT_L + 0.0006}, None, role="detail", tone=0.92, flags={"texture": True}, pen=0.18))
    out.append(P("boot-socket-long", "boot", MAPLE, "pu", {"profile": circle(0.0, -BORE_GAP, 0.0145, 10), "u0": BOOT_L - 0.006, "u1": BOOT_L + 0.0006}, None, role="detail", tone=0.92, flags={"texture": True}, pen=0.18))
    for pid, u, w, r in (("boot-key-f", 0.085, 0.004, 0.012), ("boot-key-a-flat", 0.130, -0.013, 0.008), ("boot-key-g", 0.300, 0.008, 0.010)):
        out.append(cup(pid, "boot", u, w, r, -hv + 0.0005, -hv - 0.0035, mass=0.03, com=(u, -hv, w)))
    for pid, u, w, r in (("boot-key-b-flat", 0.195, -0.010, 0.009), ("boot-key-f-sharp", 0.245, 0.010, 0.009)):
        out.append(cup(pid, "boot", u, w, r, hv - 0.0005, hv + 0.0045, mass=0.03, com=(u, hv, w)))
    out.append(rod("boot-rod-thumb", "boot", 0.070, 0.330, hv + 0.0025, hv + 0.0025, 0.020))
    out.append(rod("boot-rod-finger", "boot", 0.070, 0.330, -hv - 0.0015, -hv - 0.0015, -0.022))
    for i, u in enumerate((0.070, 0.330)):
        out.append(P(f"boot-post-{i + 1}", "boot", NS, "box", {"lo": (u - 0.003, hv - 0.004, 0.017), "hi": (u + 0.003, hv + 0.0045, 0.023)}, "keywork", role="detail", pen=0.18))
    out.append(patch("boot-worn-fingers", "boot", WORN, 0.150, 0.270, -0.014, 0.016, -hv, up=-1))
    out.append(patch("boot-worn-thumb", "boot", WORN, 0.150, 0.180, -0.014, 0.012, hv))
    k = KEY_BOOT
    out.append(P("pancake-saddle", "boot", NS, "box", {"lo": (k["hinge"] - 0.004, hv - 0.001, -0.005), "hi": (k["hinge"] + 0.004, k["v"] + 0.003, 0.005)}, "keywork", role="detail", pen=0.18, mass=0.06, com=(k["hinge"], hv, 0.0)))
    out.append(cup("pancake-key", "boot-key", k["cup"], 0.0, k["cup_r"], -0.002, 0.003, mass=0.02, com=(k["cup"], 0.0, 0.0)))
    out.append(P("pancake-lever", "boot-key", NS, "box", {"lo": (k["cup"], 0.002, -0.003), "hi": (0.004, 0.0055, 0.003)}, "keywork", role="detail", pen=0.18, mass=0.01, com=(-0.015, 0.003, 0.0)))
    return out


def wing_parts(s):
    """🪽️ The wing (tenor) joint: slim turned tube with the thickened wing that carries the three slanted finger holes."""
    out = []
    if s == 500:
        out.append(P("wing-bar", "wing", MAPLE, "box", {"lo": (-TENON, WT - REST["wing"][1], -0.072), "hi": (WING_L, WT + 0.075 - REST["wing"][1], 0.003)}, "maple", flags={"envelope": True}))
        return out
    if s == 200:
        out.append(P("wing-body", "wing", MAPLE, "ru", {"profile": [(0.0, 0.0180), (0.170, 0.0180), (0.210, 0.0225), (0.350, 0.0225), (0.400, 0.0160), (WING_L, 0.0150)]}, "maple"))
        return out
    if s == 100:
        out.append(P("wing-body", "wing", MAPLE, "ru", {"profile": [(-TENON, 0.0125), (0.0, 0.0125), (0.0, 0.0175), (0.455, 0.0140), (0.455, 0.0155), (WING_L, 0.0155)]}, "maple"))
        out.append(P("wing-flare", "wing", MAPLE, "loft", {"sections": [(0.170, -0.004, 0.0, 0.0100, 0.0120), (0.275, -0.0115, 0.0, 0.0145, 0.0170), (0.400, -0.004, 0.0, 0.0100, 0.0120)]}, "maple"))
        out.append(patch("wing-keys-face", "wing", NS, 0.080, 0.470, -0.009, 0.009, 0.0150, region="keywork"))
        return out
    out.append(P("wing-body", "wing", MAPLE, "ru", {"profile": WING}, "maple", mass=KG["wing"] - 0.10, com=(0.215, 0.0, 0.0)))
    out.append(P("wing-ring", "wing", NS, "ru", {"profile": WING_RING}, "keywork", mass=0.03, com=(0.467, 0.0, 0.0)))
    out.append(P("wing-flare", "wing", MAPLE, "loft", {"sections": WING_FLARE}, "maple"))
    for i, u in enumerate((0.240, 0.282, 0.322)):
        out.append(P(f"wing-hole-{i + 1}", "wing", WORN, "pv", {"profile": circle(u, (i - 1) * 0.003, 0.0042, 10), "v0": -FLARE_V - 0.0006, "v1": -FLARE_V + 0.002}, None, role="texture", tone=0.92, flags={"texture": True}, filled=False))
    for pid, u, w in (("wing-key-a", 0.090, -0.008), ("wing-key-c", 0.115, 0.002), ("wing-key-d", 0.140, 0.009)):
        out.append(cup(pid, "wing", u, w, 0.007, radius_at(WING, u) - 0.0008, radius_at(WING, u) + 0.0035, n=10))
    out.append(rod("wing-rod-whisper", "wing", 0.140, 0.462, 0.0195, 0.0175, 0.006))
    out.append(cup("wing-key-whisper", "wing", 0.462, 0.006, 0.006, 0.0140, 0.0195, n=10, mass=0.07, com=(0.30, 0.018, 0.0)))
    out.append(patch("wing-worn-thumb", "wing", WORN, 0.050, 0.160, -0.012, 0.012, 0.0172))
    return out


def long_parts(s):
    """📯️ The long (bass) joint: the conical maple tube with the left-thumb keys and their long rods."""
    out = []
    if s == 500:
        out.append(P("long-bar", "long", MAPLE, "box", {"lo": (-TENON, WT - REST["long"][1], -0.055), "hi": (LONG_L + 0.030, WT + 0.075 - REST["long"][1], 0.020)}, "maple", flags={"envelope": True}))
        return out
    if s == 200:
        out.append(P("long-body", "long", MAPLE, "ru", {"profile": [(0.0, 0.0185), (LONG_L + 0.030, 0.0215)]}, "maple"))
        out.append(patch("long-keys-face", "long", NS, 0.060, 0.520, -0.012, 0.012, 0.0195, region="keywork"))
        return out
    if s == 100:
        out.append(P("long-body", "long", MAPLE, "ru", {"profile": [(-TENON, 0.0145), (0.0, 0.0145), (0.0, 0.0185), (LONG_L, 0.0215), (LONG_L, 0.0155), (LONG_L + 0.030, 0.0155)]}, "maple"))
        out.append(patch("long-keys-face", "long", NS, 0.060, 0.520, -0.012, 0.012, 0.0190, region="keywork"))
        k = KEY_LONG
        out.append(cup("low-d-key", "long-key", k["cup"], 0.0, k["cup_r"], -0.003, 0.003))
        return out
    out.append(P("long-body", "long", MAPLE, "ru", {"profile": LONGJ}, "maple", mass=KG["long"] - 0.12, com=(0.290, 0.0, 0.0)))
    body = LONGJ[2:4]
    for pid, u, w, r in (("long-key-b", 0.075, -0.008, 0.009), ("long-key-c", 0.105, 0.009, 0.010)):
        out.append(cup(pid, "long", u, w, r, radius_at(body, u) - 0.0008, radius_at(body, u) + 0.004, mass=0.02, com=(u, 0.02, w)))
    for pid, u, r in (("long-cup-c", 0.400, 0.012), ("long-cup-b", 0.500, 0.013)):
        out.append(cup(pid, "long", u, 0.0, r, radius_at(body, u) - 0.0008, radius_at(body, u) + 0.0045, mass=0.02, com=(u, 0.02, 0.0)))
    out.append(rod("long-rod-1", "long", 0.075, 0.500, radius_at(body, 0.075) + 0.002, radius_at(body, 0.500) + 0.002, -0.0145))
    out.append(rod("long-rod-2", "long", 0.105, 0.400, radius_at(body, 0.105) + 0.002, radius_at(body, 0.400) + 0.002, 0.0150))
    out.append(patch("long-worn-palm", "long", WORN, 0.150, 0.250, -0.012, 0.004, -radius_at(body, 0.2), up=-1))
    k = KEY_LONG
    rs = radius_at(body, k["hinge"])
    out.append(P("low-d-saddle", "long", NS, "box", {"lo": (k["hinge"] - 0.004, rs - 0.001, -0.005), "hi": (k["hinge"] + 0.004, k["v"] + 0.001, 0.005)}, "keywork", role="detail", pen=0.18, mass=0.04, com=(k["hinge"], rs, 0.0)))
    out.append(cup("low-d-key", "long-key", k["cup"], 0.0, k["cup_r"], -0.0035, 0.0005, mass=0.01, com=(k["cup"], 0.0, 0.0)))
    out.append(P("low-d-lever", "long-key", NS, "box", {"lo": (k["touch"], 0.0, -0.003), "hi": (0.004, 0.0035, 0.003)}, "keywork", role="detail", pen=0.18, mass=0.006, com=(-0.07, 0.002, 0.0)))
    out.append(cup("low-d-touch", "long-key", k["touch"], 0.0, 0.009, 0.001, 0.0045, n=10, mass=0.004, com=(k["touch"], 0.003, 0.0)))
    return out


def bell_parts(s):
    """🔔️ The bell: a hollow turned maple tube with its pale ring at the mouth and the low B flat key."""
    out = []
    if s == 500:
        out.append(P("bell-bar", "bell", MAPLE, "box", {"lo": (0.0, WT - REST["bell"][1], -0.075), "hi": (BELL_L, WT + 0.075 - REST["bell"][1], 0.0)}, "maple", flags={"envelope": True}))
        out.append(patch("bell-ring-face", "bell", RING, 0.300, BELL_L, -0.075, 0.0, WT + 0.075 - REST["bell"][1], region="bell-ring"))
        return out
    if s == 200:
        out.append(P("bell-body", "bell", MAPLE, "ru", {"profile": [(0.0, 0.0240), (0.100, 0.0240), (0.300, 0.0290), (BELL_L, 0.0310)]}, "maple"))
        out.append(P("bell-ring-face", "bell", RING, "pu", {"profile": circle(0.0, 0.0, 0.031, 12), "u0": BELL_L - 0.0005, "u1": BELL_L + 0.001}, "bell-ring", **TX))
        return out
    if s == 100:
        out.append(P("bell-body", "bell", MAPLE, "rh", {"outer": [(0.0, 0.0240), (0.100, 0.0240), (0.315, 0.0285)], "inner": BELL_IN}, "maple"))
        out.append(P("bell-ring", "bell", RING, "rh", {"outer": [(0.315, 0.0310), (0.340, 0.0310)], "inner": RING_IN}, "bell-ring"))
        return out
    out.append(P("bell-body", "bell", MAPLE, "rh", {"outer": BELL_OUT, "inner": BELL_IN}, "maple", mass=KG["bell"] - 0.07, com=(0.165, 0.0, 0.0)))
    out.append(P("bell-ring", "bell", RING, "rh", {"outer": RING_OUT, "inner": RING_IN}, "bell-ring", mass=0.03, com=(0.327, 0.0, 0.0)))
    out.append(P("bell-mouth", "bell", MAPLE, "pu", {"profile": circle(0.0, 0.0, 0.0200, 12), "u0": BELL_L - 0.014, "u1": BELL_L - 0.008}, None, role="detail", tone=0.92, flags={"texture": True}, pen=0.18))
    rb = radius_at(BELL_OUT, 0.105)
    out.append(cup("bell-key-b-flat", "bell", 0.105, 0.0, 0.014, rb - 0.0008, rb + 0.0045, mass=0.03, com=(0.105, rb, 0.0)))
    out.append(rod("bell-rod", "bell", 0.004, 0.105, 0.0265, rb + 0.0055, 0.0, r=0.002))
    out.append(P("bell-post", "bell", NS, "box", {"lo": (0.002, 0.022, -0.003), "hi": (0.008, 0.0285, 0.003)}, "keywork", role="detail", pen=0.18, mass=0.01, com=(0.005, 0.025, 0.0)))
    return out


def bocal_parts(s):
    """🪝️ The bocal (crook): a tapered nickel-silver tube lying flat, its bend in the u-w plane."""
    path = {50: BOCAL, 100: BOCAL_100, 200: BOCAL_200, 500: BOCAL_500}[s]
    flags = None if s == 50 else SLENDER
    return [P("bocal", "bocal", NS, "tube", {"path": path}, "keywork", role="detail" if s < 500 else "body", pen=0.25 if s == 50 else 0.2, flags=flags, mass=KG["bocal"] if s == 50 else 0.0, com=(0.085, 0.0, 0.080))]


def strap_parts(s):
    """🪢️ The leather seat strap, folded once in the case, with its steel hook."""
    out = []
    if s == 500:
        return out
    out.append(P("strap", "strap", LEATHER, "box", {"lo": (0.0, 0.0, -STRAP_W / 2), "hi": (STRAP_L, STRAP_T, STRAP_W / 2)}, "leather", flags=SHEET, mass=0.03 if s == 50 else 0.0, com=(STRAP_L / 2, 0.001, 0.0)))
    out.append(P("strap-end", "strap-end", LEATHER, "box", {"lo": (0.0, -STRAP_T, -STRAP_W / 2), "hi": (STRAP_L, 0.0, STRAP_W / 2)}, "leather", flags=SHEET, mass=0.03 if s == 50 else 0.0, com=(STRAP_L / 2, -0.001, 0.0)))
    if s == 50:
        out.append(P("strap-hook", "strap-end", STEEL, "tube", {"path": HOOK}, "case-fittings", role="detail", pen=0.18, flags=None, mass=0.02, com=(STRAP_L + 0.015, 0.0, 0.006)))
        out.append(patch("strap-shine", "strap-end", SCUFF, 0.030, 0.130, -STRAP_W / 2 + 0.004, STRAP_W / 2 - 0.004, -STRAP_T, up=-1, tone=0.9))
    return out


def parts(s):
    """📋️ Every part of scale 1:s."""
    return case_parts(s) + lid_parts(s) + boot_parts(s) + wing_parts(s) + long_parts(s) + bell_parts(s) + bocal_parts(s) + strap_parts(s)

# ---------------------------------------------------------------- references, tags and materials
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46 (class 422.112, oboes with conical bore: the bassoon is the double-reed aerophone with a conical bore folded once). Cited from general knowledge, not opened for this asset (authored-estimate)."},
    {"id": "bassoon-sizes-web", "citation": "Web search of 2026-12-24, result summaries only (no page was opened): an encyclopedia article on the bassoon (overall height 1.34 m), the instrument page of a Vienna sample library (height about 135 cm), a retailer's online guide for parents (about 1.40 m, up to about 3.5 kg depending on the model) and a museum catalogue entry of one historic bassoon measured without tenons (wing joint 470 mm, butt joint 438 mm, long joint 490 mm, bell 327 mm)."},
    {"id": "bassoon-catalogues", "citation": "Catalogue-typical data of German-system student and orchestra bassoons in maple with nickel-silver keywork and of their wooden cases and seat straps, as types, never as brands; cited from general knowledge, no catalogue was opened for this asset (boot about 0.44 m with an oval section near 46 x 64 mm, wing joint about 0.48 m, long joint about 0.56 m, bell about 0.34 m, bocal about 0.33 m of tube, bore 4 mm at the bocal tip to 40 mm at the bell over 2.5 m, 3.0 to 3.5 kg; apportioning of the mass to the joints, key positions and sizes, case 0.70 x 0.34 x 0.14 m) (authored-estimate)."},
    {"id": "reed-acoustics", "citation": "Textbook values of reed woodwinds, after Fletcher, N. H., Rossing, T. D., The Physics of Musical Instruments, Springer; cited from general knowledge, not opened for this asset (blowing pressures of a few kPa, air flows of the bassoon of the order of 0.1 l/s) (authored-estimate)."},
    {"id": "wood-properties", "citation": "Handbook values of wood and plywood, after Forest Products Laboratory, Wood Handbook (FPL-GTR-190) and EN ISO 10456 design values; cited from general knowledge, not opened for this asset (sycamore maple 630 kg/m3, 0.16 W/(m K), 1600 J/(kg K), 10 GPa; poplar plywood with covering about 520 kg/m3, 0.13 W/(m K)) (authored-estimate)."},
    {"id": "metal-properties", "citation": "Data-sheet values of nickel silver CuNi18Zn20 (8700 kg/m3, about 33 W/(m K), 400 J/(kg K), 130 GPa) and of mild steel (7850 kg/m3, 50 W/(m K), 480 J/(kg K), 210 GPa); cited from general knowledge, not opened for this asset (authored-estimate)."},
    {"id": "soft-materials", "citation": "Table values of leather, textile pile on foam, cloth tape and plastics as building-physics and materials handbooks list them; cited from general knowledge, not opened for this asset (vegetable-tanned leather about 900 kg/m3 and 0.16 W/(m K); plush on foam about 120 kg/m3 and 0.045 W/(m K); ABS-like plastics 1050 kg/m3 and 0.2 W/(m K)) (authored-estimate)."},
    {"id": "emissivities", "citation": "Table values of total emissivity as heat-transfer textbooks list them; cited from general knowledge, not opened for this asset (varnished and bare wood, leather, textiles, plastics and paper about 0.9; tarnished nickel silver about 0.25 against 0.05 to 0.1 when polished; nickel-plated steel with wear about 0.3) (authored-estimate)."},
    {"id": "body-data", "citation": "Ergonomic and physiological values, after DIN 33402-2 and the ASHRAE Handbook of Fundamentals; cited from general knowledge, not opened for this asset (seat height 0.45 m, mouth height of seated adults about 1.15 to 1.20 m, knuckle height about 0.75 m; exhaled air near 34 degC and saturated, hand skin about 33 degC) (authored-estimate)."},
]
KNOWN_TAGS = json.loads((HERE / ".." / ".." / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"woodwind": ("woodwind", "Holzblasinstrument"), "bassoon": ("bassoon", "Fagott"), "double-reed": ("double reed", "Doppelrohrblatt"), "bocal": ("bocal", "S-Bogen"), "seat-strap": ("seat strap", "Sitzgurt"), "plush-lined": ("plush-lined", "plüschgefüttert")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "woodwind", "bassoon", "double-reed", "aerophone", "orchestra", "orchestral", "music-school", "bocal", "seat-strap", "seated", "instrument-case", "hard-case", "case", "plush-lined", "maple", "nickel-silver", "leather", "plywood", "wood", "stickered", "stored", "passive"]


def tag(tid):
    """🏷️ One tag with its title from the ticket's tag table, or a new handwritten one."""
    if tid in KNOWN_TAGS:
        return {"id": tid, "title": KNOWN_TAGS[tid]}
    return {"id": tid, "title": T(*NEW_TAGS[tid])}


def mat(mid, en, de, eps, alpha, rho, k, cp, e=None, f=None, ref="emissivities"):
    """🧱️ One material."""
    m = {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        m["elasticModulusPa"] = e
    if f:
        m["strengthPa"] = f
    m.update({"source": "authored-estimate", "reference": ref})
    return m


MATERIALS = [
    mat(MAPLE, "Sycamore maple stained red-brown under varnish, dulled and scratched", "Bergahorn rotbraun gebeizt unter Lack, stumpf und verkratzt", 0.9, 0.75, RHO_MAPLE, 0.16, 1600, 1.0e10, 9.0e7, "wood-properties"),
    mat(WORN, "Pale bare maple where hands and thumbs have worn the varnish through", "Heller, blanker Ahorn, wo Hände und Daumen den Lack durchgerieben haben", 0.92, 0.5, RHO_MAPLE, 0.16, 1600, 1.0e10, 9.0e7, "emissivities"),
    mat(NS, "Nickel silver of keys, bands, cap and bocal, the silver plating worn and tarnished", "Neusilber der Klappen, Ringe, Kappe und des S-Bogens, die Versilberung abgegriffen und angelaufen", 0.25, 0.5, RHO_NS, 33, 400, 1.3e11, 4.0e8, "metal-properties"),
    mat(RING, "Yellowed plastic ring of the bell mouth", "Vergilbter Kunststoffring der Schallstückmündung", 0.9, 0.4, 1050, 0.2, 1400, 2.3e9, 4.0e7, "soft-materials"),
    mat(SHELL, "Poplar plywood of the case under black leathercloth", "Pappelsperrholz des Koffers unter schwarzem Kunstleder", 0.92, 0.9, RHO_PLY, 0.13, 1600, 8.0e9, 4.0e7, "wood-properties"),
    mat(SCUFF, "Leathercloth scuffed grey at corners and edges, the weave showing", "An Ecken und Kanten grau gescheuertes Kunstleder, das Gewebe sichtbar", 0.92, 0.7, RHO_PLY, 0.13, 1600, None, None, "emissivities"),
    mat(PLUSH, "Wine-red plush on foam, flattened where the joints lie", "Weinroter Plüsch auf Schaumstoff, an den Auflagen der Teile plattgedrückt", 0.9, 0.8, RHO_PLUSH, 0.045, 1400, None, None, "soft-materials"),
    mat(LEATHER, "Dark leather of seat strap and handle, polished and creased by use", "Dunkles Leder von Sitzgurt und Griff, vom Gebrauch blank und knittrig", 0.9, 0.8, RHO_LEATHER, 0.16, 1500, 1.0e8, 2.0e7, "soft-materials"),
    mat(STEEL, "Nickel-plated steel of latches, hinges and strap hook, the plating worn", "Vernickelter Stahl der Schlösser, Scharniere und des Gurthakens, die Vernickelung abgegriffen", 0.3, 0.5, RHO_STEEL, 50, 480, 2.1e11, 2.5e8, "metal-properties"),
    mat(TAPE, "Grey cloth tape wound round the split handle", "Graues Gewebeband um den aufgeplatzten Griff gewickelt", 0.9, 0.6, 900, 0.2, 1400, None, None, "soft-materials"),
    mat(PAPER, "Paper inventory sticker of the orchestra depot, yellowed", "Papierner Inventaraufkleber des Orchesterlagers, vergilbt", 0.9, 0.35, 800, 0.1, 1300, None, None, "soft-materials"),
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


def rel(name, parent=None):
    """📌️ Rest position of a part in the case, relative to its parent part."""
    return tuple(REST[name][i] - (REST[parent][i] if parent else 0.0) for i in range(3))


FIXED = {"type": "fixed"}


def slide(lo, hi, s0, s1):
    """↔️ A prismatic carrier along the parent's u with a sideways channel."""
    return {"type": "prismatic", "axisDeg": 0, "minM": lo, "maxM": hi, "swayMinM": s0, "swayMaxM": s1}


def lift(lo, hi):
    """↕️ A prismatic carrier along the parent's v."""
    return {"type": "prismatic", "axisDeg": 90, "minM": lo, "maxM": hi}


RIG_BONES = [
    bone("floor", None, "Floor of the instrument depot under the case", "Boden des Instrumentenlagers unter dem Koffer", 0, 0, 0, 0, 0, FIXED),
    bone("case", "floor", "Lower shell of the case from its left to its right end, lying on its bottom; rolls a quarter turn about this edge to stand on the hinge side when carried", "Unterschale des Koffers vom linken zum rechten Ende, auf dem Boden liegend; rollt zum Tragen eine Vierteldrehung um diese Kante auf die Scharnierseite", -L / 2, 0, 0, 0, L, {"type": "revolute", "minDeg": -5, "maxDeg": 5}),
    bone("lid", "case", "Lid from the hinge line to its front edge, standing open 100 degrees; closes forward", "Deckel von der Scharnierlinie zur Vorderkante, 100 Grad offen stehend; schließt nach vorn", L / 2, HB, D / 2, 90, D, {"type": "revolute", "minDeg": -OPEN, "maxDeg": 5}, abduction=OPEN - 90, twist=-90),
    bone("hinge", "case", "Hinge line on the rear rim of the shell", "Scharnierlinie am hinteren Rand der Unterschale", L / 2, HB, D / 2, 0, 0, FIXED),
    bone("handle", "case", "Handle on the front wall of the shell", "Griff an der Vorderwand der Unterschale", L / 2, HB - 0.025, -D / 2, 0, 0, FIXED),
    bone("boot-shift", "case", "Way of the boot joint along and across the case to the player's right thigh", "Weg des Stiefels längs und quer zum Koffer an den rechten Oberschenkel des Spielers", *REST["boot"], 0, 0, slide(-0.3, 0.9, -0.2, 1.2)),
    bone("boot-lift", "boot-shift", "Lift of the boot joint out of its bed", "Anheben des Stiefels aus seinem Bett", 0, 0, 0, 0, 0, lift(0, 1.0)),
    bone("boot", "boot-lift", "Boot joint from the U-bend cap to the two sockets, lying with the thumb side up; stands up and leans to the player's left when played", "Stiefel von der Kappe am Knie zu den zwei Zapfenlöchern, mit der Daumenseite nach oben liegend; richtet sich zum Spielen auf und neigt sich nach links", 0, 0, 0, 0, BOOT_L, {"type": "revolute", "minDeg": -5, "maxDeg": 120}),
    bone("boot-key", "boot", f"Low E plate key on the thumb side of the boot, standing open on its hinge; pressed {PRESS_BOOT} degrees to close", f"Tief-E-Tellerklappe an der Daumenseite des Stiefels, an ihrer Achse offen stehend; zum Schließen {PRESS_BOOT} Grad gedrückt", KEY_BOOT["hinge"], KEY_BOOT["v"], 0, 0, 0, {"type": "revolute", "minDeg": 0, "maxDeg": round(PRESS_BOOT + 0.5, 2)}),
    bone("wing-shift", "boot", "Way of the wing joint from its bed to the small socket of the boot", "Weg des Flügels von seinem Bett zum kleinen Zapfenloch des Stiefels", *rel("wing", "boot"), 0, 0, slide(-0.1, 0.6, -0.2, 0.2)),
    bone("wing", "wing-shift", "Wing joint from its tenon shoulder to the bocal socket, thumb side up", "Flügel von der Zapfenschulter zur S-Bogen-Aufnahme, Daumenseite oben", 0, 0, 0, 0, WING_L, lift(-0.05, 0.05)),
    bone("long-shift", "boot", "Way of the long joint from its bed to the large socket of the boot", "Weg der Bassröhre von ihrem Bett zum großen Zapfenloch des Stiefels", *rel("long", "boot"), 0, 0, slide(-0.1, 0.6, -0.3, 0.2)),
    bone("long", "long-shift", "Long joint from its tenon shoulder to the bell tenon, thumb keys up", "Bassröhre von der Zapfenschulter zum Schallstückzapfen, Daumenklappen oben", 0, 0, 0, 0, LONG_L, lift(-0.05, 0.05)),
    bone("long-key", "long", f"Low D key of the left thumb on the long joint, standing open; pressed {PRESS_LONG} degrees to close", f"Tief-D-Klappe des linken Daumens an der Bassröhre, offen stehend; zum Schließen {PRESS_LONG} Grad gedrückt", KEY_LONG["hinge"], KEY_LONG["v"], 0, 0, 0, {"type": "revolute", "minDeg": 0, "maxDeg": round(PRESS_LONG + 0.5, 2)}),
    bone("bell-shift", "long", "Way of the bell from its bed onto the tenon of the long joint", "Weg des Schallstücks von seinem Bett auf den Zapfen der Bassröhre", *rel("bell", "long"), 0, 0, slide(-0.1, 0.7, -0.3, 0.3)),
    bone("bell", "bell-shift", "Bell from its socket to the ringed mouth", "Schallstück von seiner Zapfenaufnahme zur Mündung mit Ring", 0, 0, 0, 0, BELL_L, lift(-0.05, 0.05)),
    bone("bocal-shift", "wing", "Way of the bocal from the accessory compartment to the top of the wing joint", "Weg des S-Bogens aus dem Zubehörfach auf den Flügel", *rel("bocal", "wing"), 0, 0, slide(-0.6, 0.6, -0.3, 0.3)),
    bone("bocal-lift", "bocal-shift", "Lift of the bocal out of the compartment", "Anheben des S-Bogens aus dem Fach", 0, 0, 0, 0, 0, lift(-0.05, 0.1)),
    bone("bocal", "bocal-lift", "Bocal from its cork to the reed end, lying flat; turns a quarter about its cork so the bend points to the player", "S-Bogen vom Kork zum Rohrende, flach liegend; dreht sich um seinen Kork eine Vierteldrehung, so dass der Bogen zum Spieler zeigt", 0, 0, 0, 0, 0.14, {"type": "revolute", "minDeg": -5, "maxDeg": 5}),
    bone("strap-shift", "case", "Way of the seat strap from the front compartment onto the chair", "Weg des Sitzgurts aus dem vorderen Fach auf den Stuhl", *REST["strap"], 0, 0, slide(-0.6, 0.6, -0.2, 1.2)),
    bone("strap", "strap-shift", "Lower half of the seat strap from its free end to the fold, lying flat", "Untere Hälfte des Sitzgurts vom freien Ende zur Falte, flach liegend", 0, 0, 0, 0, STRAP_L, lift(0, 0.6)),
    bone("strap-end", "strap", "Upper half of the seat strap from the fold to the hook, folded back on the lower half; unfolds and hangs down to the boot", "Obere Hälfte des Sitzgurts von der Falte zum Haken, auf die untere zurückgefaltet; klappt auf und hängt zum Stiefel hinab", STRAP_L, STRAP_T, 0, 180, STRAP_L, {"type": "revolute", "minDeg": -240, "maxDeg": 5}),
]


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
M_BASSOON = sum(MASS[b][0] for b in ("boot", "boot-key", "wing", "long", "long-key", "bell", "bocal"))
M_CASE = sum(MASS[b][0] for b in ("case", "lid", "hinge", "handle"))
M_STRAP = MASS["strap"][0] + MASS["strap-end"][0]


# ---------------------------------------------------------------- poses
def played_offsets():
    """🎶️ Offsets that take the joints out of their beds and put the bassoon together in the hands of a seated player behind the case: lips on the reed at 1.17 m, the boot beside the right thigh, the seat strap across the chair hooked into the eye of the boot cap."""
    out = {"boot": {"angleDeg": TILT, "abductionDeg": LEAN, "twistDeg": -90.0}}
    for name in ("wing", "long", "bell", "bocal"):
        r, a = rel(name, PARENT[name]), ASSEMBLED[name]
        out[f"{name}-shift"] = {"dx": r6(a[0] - r[0]), "dz": r6(a[2] - r[2])}
        out["bocal-lift" if name == "bocal" else name] = {"dy": r6(a[1] - r[1])}
    out["bocal"] = {"twistDeg": 90.0}
    lips = world(frames(out), "bocal", LIPS)
    out["boot-shift"] = {"dx": r6(MOUTH[0] - lips[0]), "dz": r6(MOUTH[2] - lips[2])}
    out["boot-lift"] = {"dy": r6(MOUTH[1] - lips[1])}
    eye = world(frames(out), "boot", EYE_AT)
    reach = HOOK_TIP[0] - STRAP_L + STRAP_L
    drop = SEAT_Y + STRAP_T - eye[1]
    theta = math.degrees(math.asin(drop / reach))
    fold_x = eye[0] - reach * math.cos(math.radians(theta))
    out["strap-shift"] = {"dx": r6(fold_x - STRAP_L + L / 2 - REST["strap"][0]), "dz": r6(eye[2] - HOOK_TIP[2] - REST["strap"][2])}
    out["strap"] = {"dy": r6(SEAT_Y - REST["strap"][1])}
    out["strap-end"] = {"angleDeg": r6(-180.0 - theta)}
    return out


PLAYED = played_offsets()
CLOSED = {"lid": {"angleDeg": -OPEN}}
CARRIED = {"lid": {"angleDeg": -OPEN}, "case": {"twistDeg": -90.0}}
CARRY_ROOT = r6(CARRY_Y - D / 2 - HANDLE_OUT)
REGIONS = ["maple", "keywork", "bell-ring", "case-shell", "case-lining", "leather", "case-fittings"]


def binding(contacts, breath):
    """🌬️ The thermal binding of every region and of the breath emitter."""
    regions = {}
    for r in REGIONS:
        c = contacts.get(r)
        regions[r] = {"exposedFraction": r6(1 - c[0]) if c else 1, "sunlitFraction": 0}
        if c:
            regions[r]["contact"] = {"fraction": c[0], "tempC": c[1]}
    return {"regions": regions, "emitters": {"breath": breath}}


ANCHORS = [
    {"id": "case-floor", "bone": "case", "x": r6(L / 2), "y": 0, "kind": "contact", "title": T("Bottom of the case on the floor", "Kofferboden auf dem Fußboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": L, "footprintWidthM": D, "frictionCoefficient": 0.5},
    {"id": "handle-grip", "bone": "handle", "x": 0.0, "y": 0.0, "z": r6(-HANDLE_OUT + 0.007), "kind": "support", "title": T("Hand in the taped handle", "Hand im umwickelten Griff"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.03},
    {"id": "seat", "bone": "strap", "x": 0.10, "y": 0.0, "kind": "support", "title": T("Seat strap clamped between the chair and the player's thighs", "Sitzgurt zwischen Stuhl und Oberschenkeln des Spielers eingeklemmt"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.20, "footprintWidthM": STRAP_W},
    {"id": "left-hand", "bone": "long", "x": 0.170, "y": 0.0195, "kind": "support", "title": T("Left hand round wing and long joint, the thumb on its keys", "Linke Hand um Flügel und Bassröhre, der Daumen auf seinen Klappen"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.08, "footprintWidthM": 0.04},
    {"id": "right-hand", "bone": "boot", "x": 0.250, "y": BOOT_HV, "kind": "support", "title": T("Right hand on the boot joint", "Rechte Hand am Stiefel"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.08, "footprintWidthM": 0.05},
    {"id": "lips", "bone": "bocal", "x": LIPS[0], "y": 0.0, "z": LIPS[2], "kind": "load", "title": T("Lips on the reed, 50 mm beyond the tip of the bocal (the reed is the player's own and no part of the asset)", "Lippen am Rohr, 50 mm vor der Spitze des S-Bogens (das Rohr gehört dem Spieler und ist nicht Teil des Assets)")},
    {"id": "pancake-touch", "bone": "boot-key", "x": KEY_BOOT["cup"], "y": 0.003, "kind": "load", "title": T("Right thumb on the low E plate", "Rechter Daumen auf der Tief-E-Platte")},
    {"id": "low-d-touch", "bone": "long-key", "x": KEY_LONG["touch"], "y": 0.0045, "kind": "load", "title": T("Left thumb on the low D touch", "Linker Daumen auf dem Tief-D-Drücker")},
    {"id": "bell-mouth", "bone": "bell", "x": BELL_L, "y": 0.0, "kind": "emitter", "title": T("Mouth of the bell, where the breath leaves on the lowest notes", "Mündung des Schallstücks, wo der Atem bei den tiefsten Tönen austritt")},
]
PLAY_CONTACTS = ["case-floor", "seat", "left-hand", "right-hand"]


def play_loads():
    """👆️ Lip and thumb forces in world newtons: the lips push the reed along the bocal tip, the thumbs press their keys towards the tube."""
    fr = frames(PLAYED)
    tip, lips = world(fr, "bocal", (BOCAL[-1][0], 0.0, BOCAL[-1][1])), world(fr, "bocal", LIPS)
    d = [tip[i] - lips[i] for i in range(3)]
    n = math.sqrt(sum(c * c for c in d))
    v = [fr["boot"][1][i][1] for i in range(3)]

    def load(lid, en, de, anchor, f, vec):
        return {"id": lid, "kind": "live", "title": T(en, de), "anchor": anchor, "fxN": round(f * vec[0], 2), "fyN": round(f * vec[1], 2), "fzN": round(f * vec[2], 2), "source": "authored-estimate", "reference": "bassoon-catalogues"}

    return [load("lips-on-reed", "Lips holding the reed, 3 N along the bocal tip", "Lippen halten das Rohr, 3 N in Richtung der S-Bogen-Spitze", "lips", 3.0, [c / n for c in d]),
            load("press-low-e", "Right thumb closing the low E plate, 2 N", "Rechter Daumen schließt die Tief-E-Platte, 2 N", "pancake-touch", 2.0, [-c for c in v]),
            load("press-low-d", "Left thumb closing the low D key, 1.5 N", "Linker Daumen schließt die Tief-D-Klappe, 1,5 N", "low-d-touch", 1.5, [-c for c in v])]


FLOOR = {"case-shell": (0.17, 19)}
POSES = [
    {"id": "stored", "title": T("Stored in the open case", "Im offenen Koffer gelagert"), "description": T("The case lies open on the floor of the depot, the lid standing 100 degrees; long joint, wing joint, boot and bell lie side by side in their plush beds with the thumb sides up, the bocal flat in the accessory compartment and the seat strap folded once along the front wall.", "Der Koffer liegt offen auf dem Boden des Lagers, der Deckel steht 100 Grad; Bassröhre, Flügel, Stiefel und Schallstück liegen nebeneinander in ihren Plüschbetten, die Daumenseiten oben, der S-Bogen flach im Zubehörfach und der Sitzgurt einmal gefaltet an der Vorderwand."),
     "bones": {}, "ground": "authored", "contacts": ["case-floor"], "thermal": binding(FLOOR, 0), "loads": []},
    {"id": "closed", "title": T("Case closed", "Koffer geschlossen"), "description": T("The lid is shut and latched over the joints; the case lies on the floor.", "Der Deckel ist über den Teilen geschlossen und verriegelt; der Koffer liegt am Boden."),
     "bones": CLOSED, "ground": "authored", "contacts": ["case-floor"], "thermal": binding(FLOOR, 0), "loads": []},
    {"id": "carried", "title": T("Carried in the case", "Im Koffer getragen"), "description": T("One hand carries the closed case by its taped handle at 0.75 m; the case hangs on edge, hinge side down, with the joints in their beds.", "Eine Hand trägt den geschlossenen Koffer am umwickelten Griff auf 0,75 m; der Koffer hängt hochkant, Scharnierseite unten, die Teile in ihren Betten."),
     "bones": CARRIED, "root": {"y": CARRY_ROOT}, "ground": "authored", "contacts": ["handle-grip"], "thermal": binding({"leather": (0.25, 33)}, 0), "loads": []},
    {"id": "played", "title": T("Played seated", "Im Sitzen gespielt"), "description": T("A player sits behind the open, empty case and holds the assembled bassoon across the body: the boot beside the right thigh, the bell 20 degrees to the left and 15 degrees forward, the bocal bringing the reed to the lips at 1.17 m. The seat strap lies over the chair at 0.45 m and hangs down to the eye of the boot cap, carrying most of the weight; both hands steady the instrument and the thumbs work their keys.", "Ein Spieler sitzt hinter dem offenen, leeren Koffer und hält das zusammengesetzte Fagott quer vor dem Körper: der Stiefel neben dem rechten Oberschenkel, das Schallstück 20 Grad nach links und 15 Grad nach vorn, der S-Bogen bringt das Rohr auf 1,17 m an die Lippen. Der Sitzgurt liegt auf 0,45 m über dem Stuhl und hängt zur Öse der Stiefelkappe hinab, er trägt den größten Teil des Gewichts; beide Hände führen das Instrument, die Daumen bedienen ihre Klappen."),
     "bones": PLAYED, "ground": "authored", "contacts": PLAY_CONTACTS, "thermal": binding({**FLOOR, "maple": (0.08, 33), "keywork": (0.10, 33), "leather": (0.35, 34)}, 1), "loads": play_loads()},
]


def key_bones(e, d):
    """🔑️ Key offsets of one instant of the scale."""
    return {"boot-key": {"angleDeg": PRESS_BOOT if e else 0.0}, "long-key": {"angleDeg": PRESS_LONG if d else 0.0}}


def play_clip():
    """🎼️ Four beats down to the low notes: F, low E (plate closed), low D (both closed), breath."""
    states = [(0.0, False, False), (1.0, True, False), (2.0, True, True), (3.0, False, False)]
    keys, te, td = [], [], []
    prev = (False, False)
    for t, e, d in states:
        keys.append({"t": t, "pose": "played", "ease": "linear", "bones": key_bones(*prev)})
        keys.append({"t": r6(t + 0.06), "pose": "played", "ease": "step", "bones": key_bones(e, d)})
        te += [{"t": t, "v": 1.0 if prev[0] else 0.0}, {"t": r6(t + 0.06), "v": 1.0 if e else 0.0}]
        td += [{"t": t, "v": 1.0 if prev[1] else 0.0}, {"t": r6(t + 0.06), "v": 1.0 if d else 0.0}]
        prev = (e, d)
    keys.append({"t": 4.0, "pose": "played", "ease": "linear", "bones": key_bones(False, False)})
    te.append({"t": 4.0, "v": 0.0})
    td.append({"t": 4.0, "v": 0.0})
    breath = [{"t": 0.0, "v": 1.0}, {"t": 3.0, "v": 1.0}, {"t": 3.1, "v": 0.0}, {"t": 3.9, "v": 0.0}, {"t": 4.0, "v": 1.0}]
    return {"id": "play", "title": T("Down to the low D", "Hinab zum tiefen D"), "description": T("Four beats of one second: low F, low E with the plate closed by the right thumb in 60 ms, low D with the left thumb's key closed as well, then a breath in which the air stream at the bell stops; the thumb forces follow the keys.", "Vier Schläge von je einer Sekunde: tiefes F, tiefes E mit der vom rechten Daumen in 60 ms geschlossenen Platte, tiefes D mit zusätzlich geschlossener Klappe des linken Daumens, dann ein Atemzug, in dem der Luftstrom am Schallstück aussetzt; die Daumenkräfte folgen den Klappen."),
            "durationS": 4.0, "fps": 30, "loop": True, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": a, "fromS": 0, "toS": 4.0} for a in PLAY_CONTACTS],
            "phases": [{"id": "low-f", "fromS": 0, "toS": 1.0, "title": T("Low F", "Tiefes F")}, {"id": "low-e", "fromS": 1.0, "toS": 2.0, "title": T("Low E", "Tiefes E")}, {"id": "low-d", "fromS": 2.0, "toS": 3.0, "title": T("Low D", "Tiefes D")}, {"id": "breath", "fromS": 3.0, "toS": 4.0, "title": T("Breath", "Atemzug")}],
            "events": [{"t": 1.0, "kind": "load-on", "title": T("Low E plate closes", "Tief-E-Platte schließt"), "target": "press-low-e"}, {"t": 2.0, "kind": "load-on", "title": T("Low D key closes", "Tief-D-Klappe schließt"), "target": "press-low-d"}, {"t": 3.0, "kind": "load-off", "title": T("Both keys open", "Beide Klappen öffnen"), "target": "press-low-e"}, {"t": 3.0, "kind": "load-off", "title": T("Low D key opens", "Tief-D-Klappe öffnet"), "target": "press-low-d"}],
            "tracks": [{"target": "load:press-low-e", "ease": "step", "keys": te}, {"target": "load:press-low-d", "ease": "step", "keys": td}, {"target": "emitter:breath", "ease": "linear", "keys": breath}]}


LIFTED = {"boot-lift": {"dy": 0.300}, "strap": {"dy": 0.200}}
CLIPS = [
    {"id": "carry", "title": T("Close, lift and carry the case", "Koffer schließen, anheben und tragen"), "description": T("The lid closes in 1.5 s, a hand takes the handle, the case swings on edge and rises in 2.5 s to hang at 0.75 m.", "Der Deckel schließt in 1,5 s, eine Hand fasst den Griff, der Koffer schwenkt hochkant und steigt in 2,5 s auf 0,75 m."),
     "durationS": 5.5, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.5, "pose": "closed", "ease": "linear"}, {"t": 2.0, "pose": "closed", "ease": "smooth"}, {"t": 4.5, "pose": "carried", "ease": "smooth"}, {"t": 5.5, "pose": "carried", "ease": "smooth"}],
     "contacts": [{"anchor": "case-floor", "fromS": 0, "toS": 2.1}, {"anchor": "handle-grip", "fromS": 1.8, "toS": 5.5}],
     "phases": [{"id": "close", "fromS": 0, "toS": 1.5, "title": T("Closing the lid", "Deckel schließen")}, {"id": "grip", "fromS": 1.5, "toS": 2.0, "title": T("Taking the handle", "Griff fassen")}, {"id": "lift", "fromS": 2.0, "toS": 4.5, "title": T("Lifting on edge", "Hochkant anheben")}, {"id": "carry", "fromS": 4.5, "toS": 5.5, "title": T("Carrying", "Tragen")}],
     "events": [{"t": 1.8, "kind": "contact-on", "title": T("Hand takes the handle", "Hand fasst den Griff"), "target": "handle-grip"}, {"t": 2.1, "kind": "contact-off", "title": T("Case leaves the floor", "Koffer verlässt den Boden"), "target": "case-floor"}],
     "tracks": []},
    {"id": "assemble", "title": T("Take out and put together", "Herausnehmen und zusammensetzen"), "description": T("The joints rise 0.3 m out of their beds in 1.2 s; then wing and long joint slide into the boot, the bell onto the long joint and the bocal into the wing while the bassoon turns upright into the player's hands and the seat strap unfolds onto the chair; at 5 s the reed is at the lips.", "Die Teile heben sich in 1,2 s 0,3 m aus ihren Betten; dann gleiten Flügel und Bassröhre in den Stiefel, das Schallstück auf die Bassröhre und der S-Bogen in den Flügel, während sich das Fagott in die Hände des Spielers aufrichtet und der Sitzgurt sich auf den Stuhl entfaltet; nach 5 s ist das Rohr an den Lippen."),
     "durationS": 6.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.2, "pose": "stored", "ease": "smooth", "bones": LIFTED}, {"t": 5.0, "pose": "played", "ease": "smooth"}, {"t": 6.0, "pose": "played", "ease": "smooth"}],
     "contacts": [{"anchor": "case-floor", "fromS": 0, "toS": 6.0}, {"anchor": "left-hand", "fromS": 0.2, "toS": 6.0}, {"anchor": "right-hand", "fromS": 0.2, "toS": 6.0}, {"anchor": "seat", "fromS": 4.6, "toS": 6.0}],
     "phases": [{"id": "lift-out", "fromS": 0, "toS": 1.2, "title": T("Lifting out", "Herausheben")}, {"id": "join", "fromS": 1.2, "toS": 5.0, "title": T("Joining and raising", "Zusammenstecken und Aufrichten")}, {"id": "ready", "fromS": 5.0, "toS": 6.0, "title": T("Ready to play", "Spielbereit")}],
     "events": [{"t": 0.2, "kind": "contact-on", "title": T("Hands take the joints", "Hände fassen die Teile"), "target": "right-hand"}, {"t": 4.6, "kind": "contact-on", "title": T("Seat strap takes the weight", "Sitzgurt übernimmt das Gewicht"), "target": "seat"}],
     "tracks": []},
    play_clip(),
]

# ---------------------------------------------------------------- thermal
REGION_DATA = {
    "maple": ("Varnished maple of boot, wing joint, long joint and bell", "Lackierter Ahorn von Stiefel, Flügel, Bassröhre und Schallstück", MAPLE, 0.045, "cylinder", (0.008, RHO_MAPLE, 1600), "wood-properties"),
    "keywork": ("Tarnished nickel silver of keys, rods, boot cap, bands and bocal", "Angelaufenes Neusilber der Klappen, Achsen, Stiefelkappe, Ringe und des S-Bogens", NS, 0.012, "cylinder", (0.0015, RHO_NS, 400), "metal-properties"),
    "bell-ring": ("Yellowed plastic ring of the bell mouth", "Vergilbter Kunststoffring der Schallstückmündung", RING, 0.025, "cylinder", (0.010, 1050, 1400), "soft-materials"),
    "case-shell": ("Leathercloth-covered plywood of shell and lid, inside and outside", "Kunstlederbezogenes Sperrholz von Unterschale und Deckel, innen und außen", SHELL, 0.34, "horizontal-plate-up", (WT, RHO_PLY, 1600), "wood-properties"),
    "case-lining": ("Plush lining of bed, partitions and lid", "Plüschfutter von Bett, Stegen und Deckel", PLUSH, 0.30, "horizontal-plate-up", (PAD, RHO_PLUSH, 1400), "soft-materials"),
    "leather": ("Leather of the seat strap and the taped handle", "Leder des Sitzgurts und des umwickelten Griffs", LEATHER, 0.045, "horizontal-plate-up", (STRAP_T, RHO_LEATHER, 1500), "soft-materials"),
    "case-fittings": ("Nickel-plated steel of latches, hinges and strap hook", "Vernickelter Stahl der Schlösser, Scharniere und des Gurthakens", STEEL, 0.03, "cylinder", (0.0015, RHO_STEEL, 480), "metal-properties"),
}
BREATH_D = 0.040


def thermal_model(areas):
    """🌡️ The passive thermal model with the breath of the player leaving at the bell."""
    regions = []
    for rid in REGIONS:
        en, de, material, lc, geometry, (t, rho, cp), ref = REGION_DATA[rid]
        reg = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, 1.0), 4), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.5,
               "layers": [], "heatCapacityJM2K": round(t * rho * cp), "source": "authored-estimate", "reference": ref}
        if rid in ("maple", "case-shell"):
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    emitters = [{"id": "breath", "kind": "vent", "title": T("Warm moist breath of the player leaving at the mouth of the bell", "Warmer, feuchter Atem des Spielers, der an der Mündung des Schallstücks austritt"), "anchor": "bell-mouth", "directionDeg": 90, "diameterM": BREATH_D, "volumeFlowM3S": 0.00012, "temperatureRiseK": 4, "vapourKgPerKg": 0.014, "region": "maple", "source": "authored-estimate", "reference": "reed-acoustics"}]
    return {
        "environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions, "emitters": emitters,
        "assumptions": [
            T("The bassoon, its strap and its case are acoustic and passive: the maple and the case shell state their nameplate as 0 W passive. All regions are inert surfaces in a depot or music room at 21 degC without sun; the areas are the surfaces the room air reaches in the open case, measured on the 1:50 model (the bores of the joints are not modelled except the open bell; the case counts inside and outside).", "Das Fagott, sein Gurt und sein Koffer sind akustisch und passiv: der Ahorn und die Kofferschale nennen ihr Typenschild als 0 W passiv. Alle Regionen sind träge Flächen in einem Lager oder Musikraum bei 21 °C ohne Sonne; die Flächen sind jene, die die Raumluft im offenen Koffer erreicht, am Modell 1:50 gemessen (die Bohrungen der Teile sind bis auf das offene Schallstück nicht modelliert; der Koffer zählt innen und außen)."),
            T("Played: the breath (about 0.12 l/s, exhaled near 34 degC and saturated) has cooled along 2.5 m of bore and leaves at the bell on the lowest notes as a stream 4 K above the room with 14 g of vapour per kg; on higher notes it leaves through the open tone holes instead, which the single emitter stands for. The hands cover about 8 % of the maple and 10 % of the keywork at 33 degC, the player sits on a third of the strap. Aged surfaces: tarnished nickel silver emits about 0.25 instead of 0.05 to 0.1 when polished, the worn-through varnish and the scuffed leathercloth are paler and absorb less than the fresh finish.", "Gespielt: der Atem (etwa 0,12 l/s, nahe 34 °C und gesättigt ausgeatmet) ist auf 2,5 m Bohrung abgekühlt und tritt bei den tiefsten Tönen am Schallstück als Strom 4 K über der Raumluft mit 14 g Dampf je kg aus; bei höheren Tönen verlässt er das Rohr durch die offenen Tonlöcher, wofür der eine Emitter steht. Die Hände bedecken etwa 8 % des Ahorns und 10 % der Mechanik bei 33 °C, der Spieler sitzt auf einem Drittel des Gurts. Gealterte Oberflächen: angelaufenes Neusilber strahlt etwa 0,25 statt 0,05 bis 0,1 poliert, der durchgeriebene Lack und das gescheuerte Kunstleder sind heller und absorbieren weniger als die frische Oberfläche."),
        ],
    }


# ---------------------------------------------------------------- volumes
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def thermal_list(plist, s):
    """🌡️ The thermal list: references to the body solids of every region and the breath outlet at the bell mouth."""
    out = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in plist if p.region]
    f = FEATURE[s]
    d = max(BREATH_D, f)
    top = BELL_L if s < 500 else BELL_L
    out.append({"id": "th-breath", "kind": "box", "bone": "bell", "material": MAPLE, "role": "detail", "tone": 0.2, "size": [r6(f), r6(d), r6(d)], "transform": {"translation": [r6(top - f / 2 - (0.012 if s <= 100 else 0.0)), 0.0, r6(-0.0375 if s == 500 else 0.0)]}, "region": "maple", "tags": ["emitter", "breath"]})
    return out


MEMBERS = {"case": ("case-floor", "case-walls", "lining-bed"), "lid": ("lid-walls", "lid-top", "lid-slab"), "boot": ("boot-body", "boot-cap", "boot-band", "boot-key-f", "boot-key-a-flat", "boot-key-g", "boot-rod-finger", "boot-bar"),
           "wing": ("wing-body", "wing-flare", "wing-bar"), "long": ("long-body", "long-bar"), "bell": ("bell-body", "bell-ring", "bell-bar"), "bocal": ("bocal",), "strap": ("strap",), "strap-end": ("strap-end",), "handle": ("handle",)}
JOINTS = {"lid": ("hinge-1", "hinge-2")}


def structure_list(plist, s):
    """🏗️ The structure list: shell, bed and lid of the case, the joints of the bassoon lying in the bed, bocal and strap as members; hinge barrels and tenon seats as joints; mass marks at the centres of mass."""
    f = FEATURE[s]
    ids = {p.id for p in plist}
    out = [{"id": f"st-{pid}", "of": pid, "member": b, "part": "member"} for b, pids in MEMBERS.items() for pid in pids if pid in ids]
    out += [{"id": f"st-{pid}", "of": pid, "member": b, "part": "joint"} for b, pids in JOINTS.items() for pid in pids if pid in ids]
    jr = r6(0.6 * f)
    if s <= 100:
        for jid, b, u in (("joint-wing-tenon", "wing", -TENON / 2), ("joint-long-tenon", "long", -TENON / 2), ("joint-bell-tenon", "long", LONG_L + 0.015)):
            out.append({"id": jid, "kind": "ellipsoid", "bone": b, "material": MAPLE, "role": "detail", "tone": 0.25, "radii": [jr] * 3, "transform": {"translation": [r6(u), 0.0, 0.0]}, "member": b, "part": "joint"})
    if s == 500:
        for b, lo, hi in (("strap", 0.0, STRAP_T), ("strap-end", -STRAP_T, 0.0)):
            out.append({"id": f"st-{b}", "kind": "box", "bone": b, "material": LEATHER, "role": "body", "tone": 0.6, "slender": True, "size": [STRAP_L, STRAP_T, STRAP_W], "transform": {"translation": [STRAP_L / 2, r6((lo + hi) / 2), 0.0]}, "member": b, "part": "member"})
    marks = {"case": SHELL, "lid": SHELL, "boot": MAPLE, "wing": MAPLE, "long": MAPLE, "bell": MAPLE}
    for b, material in marks.items():
        m, c = MASS[b]
        at = [r6(c[0]), r6(c[1]), r6(c[2])]
        if s == 500 and b in ("boot", "wing", "long", "bell"):
            at = [r6(c[0]), 0.0, {"boot": -0.0425, "wing": -0.0345, "long": -0.0175, "bell": -0.0375}[b]]
        out.append({"id": f"mass-{b}", "kind": "ellipsoid", "bone": b, "material": material, "role": "detail", "tone": 0.2, "radii": [jr] * 3, "transform": {"translation": at}, "member": b, "part": "mass"})
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature. Case: 8 mm floor sheet, the four walls as one pierced extrusion, 10 mm plush bed, six 8 mm partitions forming the four beds and the accessory compartment, two latches, two hinge barrels, the leather handle as a bent tube with its cloth-tape wrap as a thicker sleeve; lid as wall ring, top sheet, 12 mm lining and two hasps on its own bone. Bassoon: boot as an oval loft with U-bend cap, top band, strap eye and two dark socket mouths; wing joint as a revolve with tenon, bocal ring and the thickened wing as a loft with three finger holes; long joint as a conical revolve with both tenons; bell as a hollow revolve with its pale ring; bocal as a tapered tube of ten sections. Keywork: 13 cups and plates, five rods, posts and saddles, the low E plate and the low D key on their hinge bones, standing 4 and 3 mm open. Seat strap as two 2 mm leather sheets on a fold hinge with a wire hook. Traces of use that change the form are solids (the tape sleeve on the handle); thin ones are texture solids at true size: varnish worn through on boot, wing and long joint, scuffed case corners and lid corners, the depot sticker and the ghost of a removed one on the front wall, the strap polished where it was sat on.", "Körper für das Merkmal von 7,5 mm. Koffer: 8-mm-Bodenplatte, die vier Wände als eine durchbrochene Extrusion, 10-mm-Plüschbett, sechs 8-mm-Stege für die vier Betten und das Zubehörfach, zwei Schlösser, zwei Scharnierrollen, der Ledergriff als gebogenes Rohr mit seiner Gewebebandwicklung als dickerer Hülse; der Deckel als Wandring, Deckplatte, 12-mm-Futter und zwei Schließbleche auf eigenem Knochen. Fagott: Stiefel als ovaler Loft mit Kappe, oberem Ring, Gurtöse und zwei dunklen Zapfenlöchern; Flügel als Rotationskörper mit Zapfen, S-Bogen-Ring und dem verdickten Flügel als Loft mit drei Grifflöchern; Bassröhre als konischer Rotationskörper mit beiden Zapfen; Schallstück als hohler Rotationskörper mit hellem Ring; S-Bogen als konisches Rohr aus zehn Schnitten. Mechanik: 13 Deckel und Platten, fünf Achsen, Säulchen und Böckchen, die Tief-E-Platte und die Tief-D-Klappe auf ihren Achsknochen, 4 und 3 mm offen stehend. Sitzgurt als zwei 2-mm-Lederplatten an einem Faltgelenk mit Drahthaken. Formverändernde Gebrauchsspuren sind Körper (die Bandhülse am Griff); dünne sind Texturkörper in wahrer Größe: durchgeriebener Lack an Stiefel, Flügel und Bassröhre, gescheuerte Koffer- und Deckelecken, der Lageraufkleber und der Schatten eines entfernten an der Vorderwand, der blank gesessene Gurt."),
        T("Thermal: references to the body solids of seven regions (maple, keywork, bell ring, case shell, case lining, leather, case fittings) and a breath outlet patch in the bell mouth, tagged for its emitter. Structure: floor, walls and bed of the shell, wall ring and top of the lid, the four joints with the cups the boot lies on, bocal, strap halves and handle as members; the hinge barrels and the three tenon seats as joints; mass marks at the centres of mass.", "Thermik: Verweise auf die Körper von sieben Regionen (Ahorn, Mechanik, Schallstückring, Kofferschale, Kofferfutter, Leder, Kofferbeschläge) und ein Atemauslass in der Schallstückmündung, für seinen Emitter markiert. Tragwerk: Boden, Wände und Bett der Unterschale, Wandring und Deckplatte des Deckels, die vier Teile mit den Deckeln, auf denen der Stiefel liegt, S-Bogen, Gurthälften und Griff als Stäbe; die Scharnierrollen und die drei Zapfensitze als Gelenke; Massemarken in den Schwerpunkten."),
    ],
    100: [
        T("Body for the 15 mm feature, drawn anew: shell and lid keep their true 8 mm walls as hollow extrusions and their floor, bed, top and lining as sheets; partitions, hinges and hasps are left out, the latches are texture faces and the handle is a 15 mm tube of four points. The boot is its cap and one oval loft that takes the band in; the wing joint a revolve with the wing as a three-section loft; the long joint one revolve; the bell a hollow revolve with a plain ring; the bocal a slender tube of seven sections. The keywork of each joint is one texture face on the thumb side; of the two hinged keys only the cups remain. The strap keeps its two sheets, the hook is left out.", "Körper für das Merkmal von 15 mm, neu gezeichnet: Unterschale und Deckel behalten ihre wahren 8-mm-Wände als hohle Extrusionen und Boden, Bett, Deckplatte und Futter als Platten; Stege, Scharniere und Schließbleche entfallen, die Schlösser sind Texturflächen und der Griff ein 15-mm-Rohr aus vier Punkten. Der Stiefel ist seine Kappe und ein ovaler Loft, der den Ring aufnimmt; der Flügel ein Rotationskörper mit dem Flügel als Loft aus drei Schnitten; die Bassröhre ein Rotationskörper; das Schallstück ein hohler Rotationskörper mit glattem Ring; der S-Bogen ein schlankes Rohr aus sieben Schnitten. Die Mechanik jedes Teils ist eine Texturfläche auf der Daumenseite; von den zwei Gelenkklappen bleiben nur die Deckel. Der Gurt behält seine zwei Platten, der Haken entfällt."),
        T("Thermal and structure follow the body; joints and mass marks measure 18 mm.", "Thermik und Tragwerk folgen dem Körper; Gelenke und Massemarken messen 18 mm."),
    ],
    200: [
        T("Body for the 30 mm feature: shell and lid as wall rings with floor, bed and top sheets (the lid lining is left out), the handle one 30 mm block, one latch face as texture. Each joint is one solid: the boot an oval loft with the cap merged, the wing joint a revolve whose swelling stands for the wing (tenon merged), the long joint one cone, the bell a solid cone with its ring as a texture face on the mouth; the bocal a slender tube of five sections; the folded strap one 4 mm sheet. Keywork is a texture face on boot and long joint; the key bones carry nothing.", "Körper für das Merkmal von 30 mm: Unterschale und Deckel als Wandringe mit Boden-, Bett- und Deckplatte (das Deckelfutter entfällt), der Griff ein Block von 30 mm, ein Schloss als Texturfläche. Jedes Teil ist ein Körper: der Stiefel ein ovaler Loft mit eingeschmolzener Kappe, der Flügel ein Rotationskörper, dessen Verdickung für den Flügel steht (Zapfen eingeschmolzen), die Bassröhre ein Kegel, das Schallstück ein voller Kegel mit seinem Ring als Texturfläche auf der Mündung; der S-Bogen ein schlankes Rohr aus fünf Schnitten; der gefaltete Gurt eine Platte von 4 mm. Die Mechanik ist eine Texturfläche auf Stiefel und Bassröhre; die Klappenknochen tragen nichts."),
        T("Thermal follows the body. Structure: the same solids as members, mass marks of 36 mm, no joint marks.", "Thermik folgt dem Körper. Tragwerk: dieselben Körper als Stäbe, Massemarken von 36 mm, keine Gelenkmarken."),
    ],
    500: [
        T("Body for the 75 mm feature. Widening, stated: at 1:500 the joints are 0.07 to 0.12 mm thick on paper and 0.03 mm apart, which neither prints nor reads; each of the four joints is therefore typified as one bar of its true length widened from 35 to 65 mm of real thickness to a 75 x 75 mm section (envelope solids), the four lying side by side across the 300 mm of the tray so that their staggered ends keep the plan of the filled case. The shell walls are thickened from 8 to 20 mm, the lid is one slab widened from 50 to 75 mm, standing open; the floor stays a sheet. The bocal stays a slender tube of its true section in the free corner. Bed, handle, latch and bell ring are texture faces; strap, keys and partitions are left out.", "Körper für das Merkmal von 75 mm. Verbreiterung, ausdrücklich: bei 1:500 sind die Teile auf dem Papier 0,07 bis 0,12 mm dick und 0,03 mm auseinander, was weder druckt noch lesbar ist; jedes der vier Teile ist deshalb als ein Stab seiner wahren Länge typisiert, von 35 bis 65 mm wahrer Dicke auf einen Querschnitt von 75 x 75 mm verbreitert (Hüllkörper), die vier nebeneinander über die 300 mm der Wanne, so dass ihre gestaffelten Enden den Grundriss des gefüllten Koffers behalten. Die Wände der Unterschale sind von 8 auf 20 mm verdickt, der Deckel ist eine von 50 auf 75 mm verbreiterte, offen stehende Platte; der Boden bleibt eine Platte. Der S-Bogen bleibt ein schlankes Rohr seines wahren Querschnitts in der freien Ecke. Bett, Griff, Schloss und Schallstückring sind Texturflächen; Gurt, Klappen und Stege entfallen."),
        T("Thermal: the bars give the maple its coverage (envelope solids count for no area), the keywork is the bocal, the other regions are their texture faces. Structure: floor, walls, lid slab, the four bars and the bocal as members, mass marks of 90 mm.", "Thermik: die Stäbe geben dem Ahorn seine Abdeckung (Hüllkörper zählen für keine Fläche), die Mechanik ist der S-Bogen, die übrigen Regionen sind ihre Texturflächen. Tragwerk: Boden, Wände, Deckelplatte, die vier Stäbe und der S-Bogen als Stäbe, Massemarken von 90 mm."),
    ],
}


def volume(s):
    """🧊️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.25},
        200: {"body": 0.2, "detail": 0.2, "texture": 0.1, "glazing": None, "ground": 0.25}, 500: {"body": 0.18, "detail": None, "texture": 0.1, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REP_DECISIONS = {
    50: {
        "silhouette": T("The bassoon as the dealer shows it: a flat black case 0.70 x 0.34 m open on the floor, the lid standing behind it, and in the plan the four joints side by side in their beds (long joint, wing joint, boot, bell from back to front), the bocal in the corner compartment and the folded strap along the front wall. The elevation shows the front wall with handle and latches under the lining of the open lid, the front view the case end-on. Every part is drawn as the solid it is (extrusions, revolves and lofts placed with the bones), so the assembled, leaning bassoon of the played pose reads right in all three views.", "Das Fagott, wie der Händler es zeigt: ein flacher schwarzer Koffer von 0,70 x 0,34 m offen am Boden, der Deckel steht dahinter, und im Grundriss liegen die vier Teile nebeneinander in ihren Betten (Bassröhre, Flügel, Stiefel, Schallstück von hinten nach vorn), der S-Bogen im Eckfach und der gefaltete Gurt an der Vorderwand. Die Ansicht zeigt die Vorderwand mit Griff und Schlössern unter dem Futter des offenen Deckels, die Stirnansicht den Koffer von der Schmalseite. Jedes Teil ist als der Körper gezeichnet, der es ist (Extrusionen, Rotationskörper und Lofts mit den Knochen platziert), so dass das zusammengesetzte, geneigte Fagott der Spielpose in allen drei Ansichten stimmt."),
        "retained": T("Shell with floor, walls, bed and six partitions, lid with walls, top, lining and hasps, latches, hinge barrels, taped handle; boot with cap, band, eye, socket mouths, five cups, two rods and the low E plate; wing joint with tenon, wing, three holes, three thumb plates, whisper rod and cup, bocal ring; long joint with tenons, four cups, two rods and the low D key; bell with ring, mouth, key and rod; bocal; strap halves and hook; worn varnish, scuffs, sticker and sticker ghost.", "Unterschale mit Boden, Wänden, Bett und sechs Stegen, Deckel mit Wänden, Deckplatte, Futter und Schließblechen, Schlösser, Scharnierrollen, umwickelter Griff; Stiefel mit Kappe, Ring, Öse, Zapfenlöchern, fünf Deckeln, zwei Achsen und der Tief-E-Platte; Flügel mit Zapfen, Flügel, drei Löchern, drei Daumenplatten, Piano-Achse und -Deckel, S-Bogen-Ring; Bassröhre mit Zapfen, vier Deckeln, zwei Achsen und der Tief-D-Klappe; Schallstück mit Ring, Mündung, Klappe und Achse; S-Bogen; Gurthälften und Haken; durchgeriebener Lack, Scheuerstellen, Aufkleber und Aufkleberschatten."),
        "merged": T("About 25 keys of the real mechanism are drawn as 13 cups and plates with five rods; the cork and thread lapping of the tenons disappear in the tenon outlines; the lining of the walls is part of the shell.", "Etwa 25 Klappen der wirklichen Mechanik sind als 13 Deckel und Platten mit fünf Achsen gezeichnet; Kork und Fadenwicklung der Zapfen verschwinden in den Zapfenumrissen; das Futter der Wände gehört zur Schale."),
        "omitted": T("The bores of boot, wing and long joint, springs, pads and the hand rest; the reed, which is the player's own.", "Die Bohrungen von Stiefel, Flügel und Bassröhre, Federn, Polster und die Handstütze; das Rohr, das dem Spieler gehört."),
        "thinElements": T("Key rods and strap eye of 3 to 4 mm, cups 4 to 5 mm thick, the 2 mm strap, the 6 to 11 mm bocal and the 8 mm walls at true size through the 0.18 to 0.25 mm pens; holes, worn patches, scuffs and stickers are 0.1 mm texture outlines.", "Klappenachsen und Gurtöse von 3 bis 4 mm, Deckel 4 bis 5 mm dick, der 2-mm-Gurt, der S-Bogen von 6 bis 11 mm und die 8-mm-Wände in wahrer Größe über die Stifte von 0,18 bis 0,25 mm; Löcher, Lackschäden, Scheuerstellen und Aufkleber sind Texturumrisse von 0,1 mm."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.25 mm, detail 0.18 mm, texture 0.1 mm, ground 0.35 mm; monochrome tones: the black leathercloth darkest, the plush a step lighter, the red-brown maple middle, leather between, nickel silver and steel light, the bell ring and the sticker palest, socket and bell mouths black.", "Körperstift 0,25 mm, Detail 0,18 mm, Textur 0,1 mm, Boden 0,35 mm; einfarbige Töne: das schwarze Kunstleder am dunkelsten, der Plüsch eine Stufe heller, der rotbraune Ahorn mittel, Leder dazwischen, Neusilber und Stahl hell, Schallstückring und Aufkleber am hellsten, Zapfenlöcher und Mündung schwarz."),
        "overlays": T("Seven regions: maple, keywork, bell ring, case shell, case lining, leather and case fittings; each drawn body shape names its region.", "Sieben Regionen: Ahorn, Mechanik, Schallstückring, Kofferschale, Kofferfutter, Leder und Kofferbeschläge; jede gezeichnete Körperform nennt ihre Region."),
    },
    100: {
        "silhouette": T("Open case with standing lid; in the plan four joints of true outline in the bed, the bocal and the folded strap, generalised for 1:100.", "Offener Koffer mit stehendem Deckel; im Grundriss vier Teile in wahrem Umriss im Bett, S-Bogen und gefalteter Gurt, für 1:100 verallgemeinert."),
        "retained": T("Shell, bed, lid with lining, handle; boot with cap, wing joint with wing, long joint, hollow bell with ring, bocal, strap, the two hinged key cups.", "Unterschale, Bett, Deckel mit Futter, Griff; Stiefel mit Kappe, Flügel mit Flügel, Bassröhre, hohles Schallstück mit Ring, S-Bogen, Gurt, die zwei Gelenkklappendeckel."),
        "merged": T("The keywork of each joint into one texture face, the boot band into the boot, the latches into texture faces.", "Die Mechanik jedes Teils zu einer Texturfläche, der Stiefelring in den Stiefel, die Schlösser zu Texturflächen."),
        "omitted": T("Partitions, hinges, hasps, hook, eye, holes and all traces of use.", "Stege, Scharniere, Schließbleche, Haken, Öse, Löcher und alle Gebrauchsspuren."),
        "thinElements": T("Walls, sheets, strap and bocal at true size through the 0.2 mm pen.", "Wände, Platten, Gurt und S-Bogen in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body and detail pen 0.2 mm, texture 0.1 mm, ground 0.25 mm.", "Körper- und Detailstift 0,2 mm, Textur 0,1 mm, Boden 0,25 mm."),
        "overlays": T("The same seven regions as at 1:50.", "Dieselben sieben Regionen wie bei 1:50."),
    },
    200: {
        "silhouette": T("A tray with a standing lid; in the plan four plain bars of true thickness, the crook of the bocal and the strap.", "Eine Wanne mit stehendem Deckel; im Grundriss vier glatte Stäbe wahrer Dicke, der Bogen des S-Bogens und der Gurt."),
        "retained": T("Shell, bed, lid, handle block; one solid per joint, bocal, strap.", "Unterschale, Bett, Deckel, Griffblock; ein Körper je Teil, S-Bogen, Gurt."),
        "merged": T("Cap and band into the boot, wing and tenon into the wing joint, ring into the bell, the two strap halves into one sheet.", "Kappe und Ring in den Stiefel, Flügel und Zapfen in den Flügel, der Ring in das Schallstück, die zwei Gurthälften zu einer Platte."),
        "omitted": T("Lid lining, keys, partitions and all detail.", "Deckelfutter, Klappen, Stege und alle Details."),
        "thinElements": T("Walls, sheets and bocal at true size through the 0.2 mm pen.", "Wände, Platten und S-Bogen in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body and detail pen 0.2 mm, texture 0.1 mm, ground 0.25 mm.", "Körper- und Detailstift 0,2 mm, Textur 0,1 mm, Boden 0,25 mm."),
        "overlays": T("The same seven regions; keywork, bell ring and fittings as texture faces and the bocal.", "Dieselben sieben Regionen; Mechanik, Schallstückring und Beschläge als Texturflächen und der S-Bogen."),
    },
    500: {
        "silhouette": T("One L-shaped outline in elevation and front: the tray with its lid slab standing open; in the plan the tray filled by four bars with staggered ends. The joints are widened from 35 to 65 mm to 75 mm each, the walls from 8 to 20 mm and the lid from 50 to 75 mm, because lines 0.07 to 0.12 mm thick and 0.03 mm apart would not print.", "Ein L-förmiger Umriss in Ansicht und Stirnansicht: die Wanne mit ihrer offen stehenden Deckelplatte; im Grundriss die Wanne, gefüllt von vier Stäben mit gestaffelten Enden. Die Teile sind von 35 bis 65 mm auf je 75 mm verbreitert, die Wände von 8 auf 20 mm und der Deckel von 50 auf 75 mm, weil Linien von 0,07 bis 0,12 mm Dicke im Abstand von 0,03 mm nicht drucken würden."),
        "retained": T("Tray, lid slab, four bars, the bocal.", "Wanne, Deckelplatte, vier Stäbe, der S-Bogen."),
        "merged": T("Each joint with its keys into one bar, lid and lining into one slab.", "Jedes Teil mit seinen Klappen zu einem Stab, Deckel und Futter zu einer Platte."),
        "omitted": T("Strap, handle, partitions and all detail.", "Gurt, Griff, Stege und alle Details."),
        "thinElements": T("The bocal at its true 6 to 11 mm through a 0.2 mm pen; the floor is an 8 mm sheet.", "Der S-Bogen in seinen wahren 6 bis 11 mm über einen 0,2-mm-Stift; der Boden ist eine 8-mm-Platte."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.18 mm, texture 0.1 mm, ground 0.25 mm.", "Körperstift 0,18 mm, Textur 0,1 mm, Boden 0,25 mm."),
        "overlays": T("The same seven regions, five of them as texture faces.", "Dieselben sieben Regionen, fünf davon als Texturflächen."),
    },
}
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}


def representation(s):
    """🗺️ One authored representation: the same solid-placed shapes in elevation, front and plan, each view painted farthest first by the rest-pose nearness of the piece."""
    plist = parts(s)
    fr = frames({})
    pieces = [(shape, [world(fr, p.bone, x) for x in sample_points], bool(p.flags.get("texture"))) for p in plist for shape, sample_points in p.shapes()]
    geometry = {}
    for view, near in NEARNESS.items():
        def key(k):
            q = [near(x) for x in pieces[k][1]]
            return (round(sum(q) / len(q) + ((0.002 if s == 50 else 0.05) if pieces[k][2] else 0.0), 4), k)
        geometry[view] = [{**pieces[k][0], "z": round(2.0 + rank * 0.01, 3)} for rank, k in enumerate(sorted(range(len(pieces)), key=key))]
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": [], "geometry": geometry, "decisions": REP_DECISIONS[s]}


# ---------------------------------------------------------------- rig masses and sections
def finish_rig():
    """🦴️ Masses and sections into the rig."""
    by = {b["id"]: b for b in RIG_BONES}
    for bid, (m, c) in MASS.items():
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": "bassoon-catalogues" if bid not in ("case", "lid", "hinge", "handle") else "wood-properties"}

    def tube(d, bore):
        return {"areaM2": float(f"{math.pi / 4 * (d * d - bore * bore):.4e}"), "secondMomentM4": float(f"{math.pi / 64 * (d ** 4 - bore ** 4):.4e}"), "extremeFibreM": r6(d / 2)}

    by["case"]["section"] = {"areaM2": r6(D * WT + 2 * (HB - WT) * WT), "secondMomentM4": float(f"{D * WT ** 3 / 12 + 2 * WT * (HB - WT) ** 3 / 3:.4e}"), "extremeFibreM": r6(HB / 2), "material": SHELL, "title": T("Tray of 8 mm plywood: floor 340 mm wide with two walls 82 mm high", "Wanne aus 8-mm-Sperrholz: Boden 340 mm breit mit zwei Wänden von 82 mm")}
    by["lid"]["section"] = {"areaM2": r6(L * WT), "secondMomentM4": float(f"{L * WT ** 3 / 12:.4e}"), "extremeFibreM": r6(WT / 2), "material": SHELL, "title": T("Lid top of 8 mm plywood, 700 mm wide", "Deckplatte aus 8-mm-Sperrholz, 700 mm breit")}
    by["boot"]["section"] = {"areaM2": float(f"{math.pi * BOOT_HV * BOOT_HW - math.pi / 4 * (0.016 ** 2 + 0.024 ** 2):.4e}"), "secondMomentM4": float(f"{math.pi / 4 * BOOT_HW * BOOT_HV ** 3:.4e}"), "extremeFibreM": BOOT_HV, "material": MAPLE, "title": T("Boot: oval 46 x 64 mm with bores of 16 and 24 mm", "Stiefel: Oval 46 x 64 mm mit Bohrungen von 16 und 24 mm")}
    by["wing"]["section"] = {**tube(0.032, 0.012), "material": MAPLE, "title": T("Wing joint: tube 32 mm with a 12 mm bore", "Flügel: Rohr 32 mm mit 12 mm Bohrung")}
    by["long"]["section"] = {**tube(0.040, 0.028), "material": MAPLE, "title": T("Long joint: tube 40 mm with a 28 mm bore", "Bassröhre: Rohr 40 mm mit 28 mm Bohrung")}
    by["bell"]["section"] = {**tube(0.052, 0.035), "material": MAPLE, "title": T("Bell: tube 52 mm with a 35 mm bore", "Schallstück: Rohr 52 mm mit 35 mm Bohrung")}


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T("Stored and closed, the case lies flat on the floor (one contact of 0.70 x 0.34 m) and every joint lies in its plush bed; carried, one hand in the handle is a pin and the closed case hangs on edge below it; played, the seat strap clamped under the player is a pin that carries most of the weight through the eye of the boot cap, both hands are pins that steady the leaning instrument, the lips push 3 N on the reed and the thumbs 2 and 1.5 N on their keys, and the empty case stays on the floor.", "Gelagert und geschlossen liegt der Koffer flach am Boden (ein Kontakt von 0,70 x 0,34 m), und jedes Teil liegt in seinem Plüschbett; getragen ist eine Hand im Griff ein Gelenk, und der geschlossene Koffer hängt hochkant darunter; gespielt ist der unter dem Spieler eingeklemmte Sitzgurt ein Gelenk, das über die Öse der Stiefelkappe den größten Teil des Gewichts trägt, beide Hände sind Gelenke, die das geneigte Instrument führen, die Lippen drücken mit 3 N auf das Rohr und die Daumen mit 2 und 1,5 N auf ihre Klappen, und der leere Koffer bleibt am Boden."),
        T("The solver treats the asset as one rigid body, so in the played pose the split between the floor, the strap and the hands follows its equal-stiffness assumption, not two separate bodies. The mass of the bassoon (3.30 kg) is a catalogue-typical total apportioned to the joints by their wood volume and keywork; the case masses are plywood, plush and fittings from section times density.", "Der Löser behandelt das Asset als einen starren Körper, daher folgt in der Spielpose die Aufteilung zwischen Boden, Gurt und Händen seiner Annahme gleicher Steifigkeit, nicht zwei getrennten Körpern. Die Masse des Fagotts (3,30 kg) ist ein katalogtypischer Gesamtwert, nach Holzvolumen und Mechanik auf die Teile verteilt; die Koffermassen sind Sperrholz, Plüsch und Beschläge aus Querschnitt mal Dichte."),
    ],
    "clinical": False,
}


def build(areas):
    """🏗️ Assembles and writes the document."""
    finish_rig()
    bx, by_, bz = bounds(P50, {})
    asset = {
        "id": "used-bassoon",
        "category": "objects",
        "title": T("Used Bassoon", "Gebrauchtes Fagott"),
        "summary": T(
            f"A second-hand German-system bassoon of red-brown varnished maple with nickel-silver keywork as a dealer or an orchestra depot offers it again, cleaned and playable: 1.34 m tall when put together, {M_BASSOON:.2f} kg, taken apart in its plush-lined plywood case of 0.70 x 0.34 x 0.14 m ({M_CASE:.1f} kg) with long joint, wing joint, boot and bell side by side, the bocal in the corner compartment and the leather seat strap folded along the front wall. The varnish is worn through to the pale wood where the hands lie, the keys are tarnished, the case corners are scuffed grey, the split handle is wound with cloth tape and the front wall carries a depot sticker beside the ghost of an older one. Poses: stored in the open case, case closed, carried by the handle, played seated on the strap.",
            f"Ein gebrauchtes Fagott deutschen Systems aus rotbraun lackiertem Ahorn mit Neusilbermechanik, wie ein Händler oder ein Orchesterlager es wieder anbietet, gereinigt und spielbar: zusammengesetzt 1,34 m hoch, {M_BASSOON:.2f} kg, zerlegt in seinem plüschgefütterten Sperrholzkoffer von 0,70 x 0,34 x 0,14 m ({M_CASE:.1f} kg) mit Bassröhre, Flügel, Stiefel und Schallstück nebeneinander, dem S-Bogen im Eckfach und dem ledernen Sitzgurt gefaltet an der Vorderwand. Der Lack ist an den Handauflagen bis aufs helle Holz durchgerieben, die Klappen sind angelaufen, die Kofferecken grau gescheuert, der aufgeplatzte Griff ist mit Gewebeband umwickelt, und die Vorderwand trägt einen Lageraufkleber neben dem Schatten eines älteren. Posen: im offenen Koffer gelagert, Koffer geschlossen, am Griff getragen, im Sitzen am Gurt gespielt."),
        "tags": [tag(t) for t in TAG_IDS],
        "provenance": {"author": "Semio staffage authors (used and reclaimed completion, row 42)", "method": "handcrafted", "created": "2026-12-24", "references": REFS,
                       "notes": T(
                           f"Bassoon (Hornbostel-Sachs 422.112), German system: boot 0.445 m with an oval section of 46 x 64 mm, wing joint 0.48 m, long joint 0.555 m, bell 0.34 m, together 1.34 m from the boot cap to the bell ring; bocal with 0.35 m of tube tapering from 11 to 6 mm; mass {M_BASSOON:.2f} kg apportioned to the joints. Case 0.70 x 0.34 x 0.14 m of 8 mm covered plywood, {M_CASE:.2f} kg; seat strap 0.50 m of 45 mm leather with a hook, {M_STRAP * 1000:.0f} g. The overall height and the mass range agree with the summaries of a web search of this session (1.34 to 1.40 m, up to about 3.5 kg; one historic instrument with joints of 438 to 490 mm without tenons); every other dimension is a catalogue-typical value (authored-estimate). Standards and literature are cited from general knowledge; the documents were not opened for this model. Traces of use: varnish worn through at the hand positions, tarnished keywork, scuffed case corners and lid corners, a tape-wound handle, a depot sticker and the ghost of a removed one, a strap polished by sitting. Nothing that stops the bassoon from being played.",
                           f"Fagott (Hornbostel-Sachs 422.112), deutsches System: Stiefel 0,445 m mit ovalem Querschnitt von 46 x 64 mm, Flügel 0,48 m, Bassröhre 0,555 m, Schallstück 0,34 m, zusammen 1,34 m von der Stiefelkappe zum Schallstückring; S-Bogen mit 0,35 m Rohr, von 11 auf 6 mm verjüngt; Masse {M_BASSOON:.2f} kg, auf die Teile verteilt. Koffer 0,70 x 0,34 x 0,14 m aus 8 mm bezogenem Sperrholz, {M_CASE:.2f} kg; Sitzgurt 0,50 m aus 45 mm breitem Leder mit Haken, {M_STRAP * 1000:.0f} g. Gesamthöhe und Massebereich stimmen mit den Zusammenfassungen einer Websuche dieser Sitzung überein (1,34 bis 1,40 m, bis etwa 3,5 kg; ein historisches Instrument mit Teilen von 438 bis 490 mm ohne Zapfen); jedes andere Maß ist ein katalogtypischer Wert (authored-estimate). Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet. Gebrauchsspuren: an den Handauflagen durchgeriebener Lack, angelaufene Mechanik, gescheuerte Koffer- und Deckelecken, ein mit Band umwickelter Griff, ein Lageraufkleber und der Schatten eines entfernten, ein blank gesessener Gurt. Nichts, was das Spielen verhindert.")},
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
    print(f"[DEBUG] bassoon {M_BASSOON:.3f} case {M_CASE:.3f} strap {M_STRAP:.3f} total {M_TOTAL:.3f} kg")
    print(f"[DEBUG] stored bounds x {bx} y {by_} z {bz}")
    fr = frames(PLAYED)
    for label, bid, p in (("boot bottom", "boot", (0, 0, 0)), ("wing top", "wing", (WING_L, 0, 0)), ("bell top", "bell", (BELL_L, 0, 0)), ("lips", "bocal", LIPS), ("eye", "boot", EYE_AT), ("hook tip", "strap-end", HOOK_TIP), ("strap start", "strap", (0, 0, 0))):
        print(f"[DEBUG] played {label} {[round(c, 3) for c in world(fr, bid, p)]}")
    print(f"[DEBUG] played offsets { {k: v for k, v in PLAYED.items()} }")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} body {len(pl)} thermal {len(thermal_list(pl, s))} structure {len(structure_list(pl, s))}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
