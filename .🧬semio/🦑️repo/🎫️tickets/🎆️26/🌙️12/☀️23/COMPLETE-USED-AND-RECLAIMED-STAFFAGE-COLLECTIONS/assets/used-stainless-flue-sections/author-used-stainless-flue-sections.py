"""🏭️ Authoritative generator of the staffage asset `used-stainless-flue-sections`: every hand-chosen number of the dismantled double-wall stainless chimney DN 150/210 (five 1.0 m pipes, tee, 45 degree bend, rain cap, wall console, two wall clamps, locking bands, yoke frames, pallet) lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-stainless-flue-sections.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model).

Every physical part is defined once in the rest frame of its bone (u along the bone, v its normal, w lateral) and written twice: as a 3D solid of the `volumes` lists and as a 2D shape with a `solid` placement of the same numbers, so the three views and the model agree when the elements are turned upright and stacked at the wall.

@see ../../brief.md
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md — "Solid placements", "Body shapes", "Volume"
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts — `VolumeSolid`, `Shape`, `Solid`
"""
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TAU = 2 * math.pi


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


def circle(ca, cb, r, n):
    """⭕️ A polygon of n points on a circle."""
    return [(ca + r * math.cos(TAU * k / n), cb + r * math.sin(TAU * k / n)) for k in range(n)]


def keyhole(ca, cb, ro, ri, n):
    """🍩️ An annulus as one ring: the outer circle counter-clockwise, a bridge, the inner circle clockwise."""
    outer = circle(ca, cb, ro, n)
    inner = circle(ca, cb, ri, n)
    return outer + [outer[0], inner[0]] + inner[:0:-1] + [inner[0]]


# ---------------------------------------------------------------- reference numbers (report table)
RO = 0.105
TS = 0.0005
RSI = RO - TS
RLI = 0.075
RLO = 0.0755
RSP_O, RSP_I = 0.0745, 0.074
SP = 0.06
LE = 0.94
LT = 0.50
UB = 0.25
VB0 = 0.0756
VB1 = 0.255
SPB = 0.04
BAND_W = 0.03
RBAND = 0.113
LA = 0.08
RB = 0.21
KNEE = math.radians(45)
LB = 0.08
CAP_COLLAR = 0.16
CAP_CONE = 0.20
CAP_HOOD0, CAP_HOOD1, CAP_HOOD_R = 0.275, 0.34, 0.15
RHO_SS = 7900.0
RHO_WOOL = 100.0
RHO_TIMBER = 450.0
PAL_L, PAL_W, PAL_H = 1.2, 1.0, 0.144
BOARD_T = 0.022
ZS = (-0.385, -0.155, 0.075)
Y1 = PAL_H + 0.05 + RO
Y2 = Y1 + 0.26
X_YOKE = (0.28, 0.63, 0.98)
YOKE_W = 0.06
YOKE_Z = (-0.5, 0.20)
LOW = (PAL_H, PAL_H + 0.10)
UPP = (Y1 + 0.055, Y1 + 0.195)
ROD_Z = (-0.27, -0.04)
ROD_R = 0.006
ROD_TOP = UPP[1] + 0.016
ZF = 0.345
ZCAP = 0.35
XS = -0.45
Y_PLATE = 0.40
Y_TEE = Y_PLATE + SP
WALL = 0.155
PIPES = [f"pipe-{k}" for k in (1, 2, 3, 4, 5)]
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
M_BAND = 0.29
M_CLAMP = 1.0
LIFT = 0.30
G = 9.81


class Part:
    """🧩️ One physical part of one scale on one bone: its 3D solid and its 2D shape with the same geometry.

    Kinds (bone-local metres): `box` lo/hi (u, v, w) with an optional `repeat` (count, step), drawn as a v sweep of its (u, w) rectangle; `pu` an extrusion of a (v, w) profile along u; `pv` of a (u, w) profile along v; `pw` of a (u, v) profile along w (`zrest` the rest lateral position of the bone origin);
    `tube` a hollow or solid round bar about the bone axis `u` or about `v` through (`cu`, `cw`) from `a0` to `a1` with the radii `ri`, `ro` (an optional `loop` gives the 3D wall its true profile), drawn as the sweep of its annulus so the bore shows end-on;
    `rev` a body of revolution about u, `loop` its 3D profile and `outline` its half outline for the drawing; `raw` a ready solid drawn as a `body` shape.
    """

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, pen=None, mass=0.0, com=None, filled=True, layer=None, st=False, draw=True):
        self.id, self.bone, self.material, self.kind, self.geo, self.region, self.role, self.tone = pid, bone, material, kind, geo, region, role, tone
        self.flags, self.pen, self.mass, self.com, self.filled, self.layer, self.st, self.draw = flags or {}, pen, mass, com, filled, layer, st, draw

    def solid(self):
        """🧊️ The 3D solid of the part."""
        g = self.geo
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            s = {"kind": "box", "size": [r6(h - l) for l, h in zip(lo, hi)], "transform": {"translation": [r6((l + h) / 2) for l, h in zip(lo, hi)]}}
            if "repeat" in g:
                s["repeat"] = {"count": g["repeat"][0], "translation": [r6(c) for c in g["repeat"][1]]}
        elif self.kind == "pu":
            s = {"kind": "extrude", "profile": pts(ccw(g["profile"])), "plane": "yz", "from": r6(g["u0"]), "to": r6(g["u1"])}
        elif self.kind == "pv":
            s = {"kind": "extrude", "profile": pts(ccw([(w, u) for u, w in g["profile"]])), "plane": "zx", "from": r6(g["v0"]), "to": r6(g["v1"])}
        elif self.kind == "pw":
            s = {"kind": "extrude", "profile": pts(ccw(g["profile"])), "plane": "xy", "from": r6(g["w0"]), "to": r6(g["w1"])}
        elif self.kind == "tube":
            loop = g.get("loop")
            if loop is None:
                loop = [(g["a0"], g["ri"]), (g["a1"], g["ri"]), (g["a1"], g["ro"]), (g["a0"], g["ro"]), (g["a0"], g["ri"])] if g["ri"] > 0 else [(g["a0"], g["ro"]), (g["a1"], g["ro"])]
            axis, origin = ([1.0, 0.0, 0.0], [0.0, 0.0, 0.0]) if g.get("axis", "u") == "u" else ([0.0, 1.0, 0.0], [r6(g.get("cu", 0.0)), 0.0, r6(g.get("cw", 0.0))])
            s = {"kind": "revolve", "profile": pts(loop), "axis": axis, "origin": origin}
        elif self.kind == "rev":
            s = {"kind": "revolve", "profile": pts(g["loop"]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind == "raw":
            s = dict(g["solid"])
        else:
            raise ValueError(self.kind)
        out = {"id": self.id, **s, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out

    def shapes(self, z):
        """✏️ The 2D shapes of the part (the same in elevation, front and plan)."""
        g = self.geo
        base = {"bone": self.bone, "role": self.role, "z": round(z, 3), "filled": self.filled, "tone": self.tone}
        if self.region:
            base["region"] = self.region
        base["material"] = self.material
        if self.pen is not None:
            base["penMm"] = self.pen
        if self.kind == "raw":
            return [{"id": self.id, **base, "kind": "body", "of": [self.id]}]
        out = []
        if self.kind == "box":
            n, step = g.get("repeat", (1, (0.0, 0.0, 0.0)))
            for k in range(n):
                lo = [a + k * d for a, d in zip(g["lo"], step)]
                hi = [a + k * d for a, d in zip(g["hi"], step)]
                out.append((self.id if n == 1 else f"{self.id}-{k + 1}", [(lo[0], lo[2]), (hi[0], lo[2]), (hi[0], hi[2]), (lo[0], hi[2])], {"kind": "extruded", "sweep": "v", "z0": r6(lo[1]), "z1": r6(hi[1])}))
        elif self.kind == "pu":
            out.append((self.id, ccw(g["profile"]), {"kind": "extruded", "sweep": "u", "z0": r6(g["u0"]), "z1": r6(g["u1"])}))
        elif self.kind == "pv":
            out.append((self.id, ccw(g["profile"]), {"kind": "extruded", "sweep": "v", "z0": r6(g["v0"]), "z1": r6(g["v1"])}))
        elif self.kind == "pw":
            out.append((self.id, ccw(g["profile"]), {"kind": "extruded", "sweep": "w", "z0": r6(g.get("zrest", 0.0) + g["w0"]), "z1": r6(g.get("zrest", 0.0) + g["w1"])}))
        elif self.kind == "tube":
            n = g.get("n", 24)
            axial = g.get("axis", "u") == "u"
            ca, cb = (0.0, 0.0) if axial else (g.get("cu", 0.0), g.get("cw", 0.0))
            ring = keyhole(ca, cb, g["ro"], g["ri"], n) if g["ri"] > 0 else circle(ca, cb, g["ro"], n)
            out.append((self.id, ring, {"kind": "extruded", "sweep": "u" if axial else "v", "z0": r6(g["a0"]), "z1": r6(g["a1"])}))
        elif self.kind == "rev":
            o = g["outline"]
            out.append((self.id, [(o[0][0], 0.0)] + list(o) + [(o[-1][0], 0.0)], {"kind": "revolved", "axisBone": self.bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}))
        else:
            raise ValueError(self.kind)
        return [{"id": sid, **base, "kind": "poly", "points": pts(points), "closed": True, "solid": solid} for sid, points, solid in out]

    def points(self):
        """📍️ Sample points of the part in its bone frame, for bounds and paint order."""
        g = self.geo
        if self.kind == "box":
            n, step = g.get("repeat", (1, (0.0, 0.0, 0.0)))
            lo, hi = g["lo"], [a + (n - 1) * d for a, d in zip(g["hi"], step)]
            return [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
        if self.kind == "pu":
            return [(u, a, b) for a, b in g["profile"] for u in (g["u0"], g["u1"])]
        if self.kind == "pv":
            return [(a, v, b) for a, b in g["profile"] for v in (g["v0"], g["v1"])]
        if self.kind == "pw":
            return [(a, b, w) for a, b in g["profile"] for w in (g["w0"], g["w1"])]
        if self.kind == "tube":
            ring = [(g["ro"] * math.cos(TAU * k / 16), g["ro"] * math.sin(TAU * k / 16)) for k in range(16)]
            if g.get("axis", "u") == "u":
                return [(a, p, q) for a in (g["a0"], g["a1"]) for p, q in ring]
            return [(g.get("cu", 0.0) + p, a, g.get("cw", 0.0) + q) for a in (g["a0"], g["a1"]) for p, q in ring]
        if self.kind == "rev":
            return [(a, r * math.cos(TAU * k / 16), r * math.sin(TAU * k / 16)) for a, r in g["outline"] for k in range(16)]
        return list(g["points"])


# ---------------------------------------------------------------- double-wall elements
SHELL, LINER, WOOL, BANDM, TINT, TIMBER, RODM, LABEL = "stainless-shell", "stainless-liner", "mineral-wool", "stainless-band", "heat-tint", "softwood", "galvanised-rod", "label-residue"
TONE = {"shell": 0.78, "liner": 0.25, "band": 0.58, "tint": 0.5, "timber": 0.62, "pallet": 0.55, "fitting": 0.66, "rod": 0.4, "hood": 0.7}


def m_shell(length, flanges=2):
    """⚖️ Mass of an outer shell of a given length with its end rings."""
    return (TAU * (RO + RSI) / 2 * TS * length + flanges * math.pi * (RSI ** 2 - RLO ** 2) * TS) * RHO_SS


def m_liner(length):
    """⚖️ Mass of a 0.5 mm liner of a given length."""
    return TAU * (RLI + RLO) / 2 * (RLO - RLI) * length * 8000.0


def m_wool(length):
    """⚖️ Mass of the mineral-wool fill of a given length."""
    return math.pi * (RSI ** 2 - RLO ** 2) * length * RHO_WOOL


def clasp(pid, bone, u):
    """🔒️ The toggle clasp of a locking band about u, on the +v side."""
    return Part(pid, bone, BANDM, "box", {"lo": (u - 0.02, RBAND - 0.001, -0.012), "hi": (u + 0.02, RBAND + 0.010, 0.012)}, "fittings", role="detail", tone=TONE["band"], pen=0.18)


def run(bone, s, length, spigot=True, flange_lo=True, flange_hi=True, band=True, label=False, key=None):
    """🧱️ A straight double-wall run along the bone from 0 to `length`: outer shell, wool, liner with its crimped spigot, locking band at the socket end, heat tint and weld seam."""
    k = key or bone
    out = []
    lo = -SP if spigot else 0.0
    if s == 50:
        a, b = (TS if flange_lo else 0.0), (length - TS if flange_hi else length)
        loop = [(0.0, RLO if flange_lo else RSI), (0.0, RO), (length, RO), (length, RLO if flange_hi else RSI)]
        loop += [(b, RLO), (b, RSI)] if flange_hi else []
        loop += [(a, RSI), (a, RLO)] if flange_lo else []
        loop.append(loop[0])
        out.append(Part(f"{k}-shell", bone, SHELL, "tube", {"a0": 0.0, "a1": length, "ri": RLO, "ro": RO, "loop": loop}, "shells", tone=TONE["shell"], mass=m_shell(length, flange_lo + flange_hi), com=(length / 2, 0.0, 0.0), layer="sheet", st=True))
        out.append(Part(f"{k}-wool", bone, WOOL, "tube", {"a0": a, "a1": b, "ri": RLO, "ro": RSI}, "shells", role="detail", tone=0.9, mass=m_wool(b - a), com=(length / 2, 0.0, 0.0), layer="wool", draw=False))
        loop = [(lo, RSP_I), (-0.008, RSP_I), (0.0, RLI), (length, RLI), (length, RLO), (0.0, RLO), (-0.008, RSP_O), (lo, RSP_O), (lo, RSP_I)] if spigot else None
        out.append(Part(f"{k}-liner", bone, LINER, "tube", {"a0": lo, "a1": length, "ri": RLI, "ro": RLO, **({"loop": loop} if loop else {})}, "liners", role="detail", tone=TONE["liner"], pen=0.18, mass=m_liner(length - lo), com=((length + lo) / 2, 0.0, 0.0)))
        if band:
            out.append(Part(f"{k}-band", bone, BANDM, "tube", {"a0": length - BAND_W / 2, "a1": length + BAND_W / 2, "ri": RO, "ro": RBAND}, "fittings", role="detail", tone=TONE["band"], pen=0.18, mass=M_BAND, com=(length, 0.0, 0.0)))
            out.append(clasp(f"{k}-clasp", bone, length))
        hi = length - (BAND_W / 2 if band else 0.0)
        out.append(Part(f"{k}-tint-top", bone, TINT, "tube", {"a0": hi - 0.09, "a1": hi, "ri": RO, "ro": RO + 0.0004}, None, role="texture", tone=TONE["tint"], flags={"texture": True}, pen=0.1))
        out.append(Part(f"{k}-tint-foot", bone, TINT, "tube", {"a0": 0.0, "a1": 0.06, "ri": RO, "ro": RO + 0.0004}, None, role="texture", tone=TONE["tint"], flags={"texture": True}, pen=0.1))
        out.append(Part(f"{k}-seam", bone, SHELL, "box", {"lo": (0.06, RO - 0.002, -0.002), "hi": (hi - 0.09, RO + 0.0004, 0.002)}, None, role="texture", tone=0.6, flags={"texture": True}, filled=False, pen=0.1))
        if label:
            out.append(Part(f"{k}-label", bone, LABEL, "box", {"lo": (0.36, -0.035, -RO - 0.0004), "hi": (0.50, 0.035, -RO + 0.007)}, None, role="texture", tone=0.45, flags={"texture": True}, filled=False, pen=0.1))
    elif s == 100:
        out.append(Part(f"{k}-shell", bone, SHELL, "tube", {"a0": 0.0, "a1": length, "ri": RLI, "ro": RO, "n": 20}, "shells", tone=TONE["shell"], st=True))
        if spigot:
            out.append(Part(f"{k}-liner", bone, LINER, "tube", {"a0": lo, "a1": 0.0, "ri": RSP_I, "ro": RLO, "n": 20}, "liners", role="detail", tone=TONE["liner"], pen=0.2))
        if band:
            out.append(Part(f"{k}-band", bone, BANDM, "tube", {"a0": length - BAND_W / 2, "a1": length + BAND_W / 2, "ri": RO, "ro": RBAND, "n": 20}, "fittings", role="detail", tone=TONE["band"], pen=0.2, flags={"slender": True}))
    elif s == 200:
        out.append(Part(f"{k}-shell", bone, SHELL, "tube", {"a0": 0.0, "a1": length, "ri": RLI, "ro": RO, "n": 16}, "shells", tone=TONE["shell"], st=True))
        if spigot:
            out.append(Part(f"{k}-liner", bone, LINER, "tube", {"a0": lo, "a1": 0.0, "ri": RSP_I, "ro": RLO, "n": 16}, "liners", role="detail", tone=TONE["liner"], pen=0.2))
    else:
        out.append(Part(f"{k}-shell", bone, SHELL, "tube", {"a0": 0.0, "a1": length, "ri": 0.0, "ro": RO, "n": 12}, "shells", tone=TONE["shell"], st=True))
        if spigot:
            out.append(Part(f"{k}-liner", bone, LINER, "tube", {"a0": lo, "a1": 0.0, "ri": 0.0, "ro": RLO, "n": 12}, "liners", tone=TONE["liner"]))
    return out


def segment(side, n):
    """🌙️ The cheek of the tee saddle in the (u, w) plane: the part of the branch circle beyond the liner radius on one side."""
    a = math.asin(VB0 / RO)
    arc = [(UB + RO * math.cos(a + (math.pi - 2 * a) * k / n), RO * math.sin(a + (math.pi - 2 * a) * k / n)) for k in range(n + 1)]
    return [(u, side * w) for u, w in arc]


def half_ring(sign, ro, ri, n):
    """🥐️ Half of the pipe section as a revolve loop [axial, radial] about the knee axis: the wall between `ri` and `ro` on one side of the bend plane."""
    outer = [(sign * ro * math.sin(math.pi * k / n), RB - ro * math.cos(math.pi * k / n)) for k in range(n + 1)]
    if ri <= 0:
        return outer + [outer[0]]
    inner = [(sign * ri * math.sin(math.pi * k / n), RB - ri * math.cos(math.pi * k / n)) for k in range(n, -1, -1)]
    return outer + inner + [outer[0]]


KNEE_END = (LA + RB * math.sin(KNEE), RB * (1 - math.cos(KNEE)))


def knee(pid, material, region, ro, ri, n, tone, mass=0.0, layer=None, draw=True, role="body", st=False):
    """🦵️ The 45 degree knee of the bend as two swept halves of the pipe wall, turned about the axis across the bend plane."""
    out = []
    samples = [(LA + (RB + sr * ro) * math.sin(KNEE * k / 4), RB - (RB + sr * ro) * math.cos(KNEE * k / 4), sw * ro) for k in range(5) for sr in (-1, 1) for sw in (-1, 1)]
    for name, sign in (("a", 1), ("b", -1)):
        solid = {"kind": "revolve", "profile": pts(half_ring(sign, ro, ri, n)), "axis": [0.0, 0.0, 1.0], "origin": [0.0, 0.0, 0.0], "sweepRad": r6(KNEE), "transform": {"rotation": [0.0, 0.0, r6(-math.sqrt(0.5)), r6(math.sqrt(0.5))], "translation": [LA, RB, 0.0]}}
        out.append(Part(f"{pid}-{name}", "bend", material, "raw", {"solid": solid, "points": samples}, region, role=role, tone=tone, mass=mass / 2, com=(LA + 0.08, 0.02, 0.0), layer=layer, draw=draw, st=st))
    return out


def tee_parts(s):
    """🔧️ The cleaning tee: a 0.5 m run with a branch of the same diameter at mid length, its saddle cheeks, the branch spigot and both locking bands."""
    out = run("tee", s, LT)
    n = {50: 24, 100: 20, 200: 16, 500: 12}[s]
    cheeks = [Part(f"tee-cheek-{name}", "tee", SHELL, "pv", {"profile": segment(side, n // 3), "v0": 0.0, "v1": VB0 + 0.002}, "shells", tone=TONE["shell"]) for name, side in (("r", -1), ("l", 1))]
    if s == 50:
        loop = [(VB0, RSI), (VB0, RO), (VB1, RO), (VB1, RLO), (VB1 - TS, RLO), (VB1 - TS, RSI), (VB0, RSI)]
        out.append(Part("tee-branch-shell", "tee", SHELL, "tube", {"axis": "v", "cu": UB, "a0": VB0, "a1": VB1, "ri": RLO, "ro": RO, "loop": loop}, "shells", tone=TONE["shell"], mass=m_shell(VB1 - RO, 1), com=(UB, 0.18, 0.0), layer="sheet"))
        out.append(Part("tee-branch-wool", "tee", WOOL, "tube", {"axis": "v", "cu": UB, "a0": VB0, "a1": VB1 - TS, "ri": RLO, "ro": RSI}, "shells", role="detail", tone=0.9, mass=m_wool(VB1 - RO), com=(UB, 0.18, 0.0), layer="wool", draw=False))
        loop = [(VB0, RLI), (VB1, RLI), (VB1 + 0.006, RSP_I), (VB1 + SPB, RSP_I), (VB1 + SPB, RSP_O), (VB1 + 0.006, RSP_O), (VB1, RLO), (VB0, RLO), (VB0, RLI)]
        out.append(Part("tee-branch-liner", "tee", LINER, "tube", {"axis": "v", "cu": UB, "a0": VB0, "a1": VB1 + SPB, "ri": RLI, "ro": RLO, "loop": loop}, "liners", role="detail", tone=TONE["liner"], pen=0.18, mass=m_liner(VB1 + SPB - RLI), com=(UB, 0.19, 0.0)))
        out += cheeks
        out.append(Part("tee-branch-band", "tee", BANDM, "tube", {"axis": "v", "cu": UB, "a0": VB1 - BAND_W / 2, "a1": VB1 + BAND_W / 2, "ri": RO, "ro": RBAND}, "fittings", role="detail", tone=TONE["band"], pen=0.18, mass=M_BAND, com=(UB, VB1, 0.0)))
        out.append(Part("tee-branch-clasp", "tee", BANDM, "box", {"lo": (UB + RBAND - 0.001, VB1 - 0.02, -0.012), "hi": (UB + RBAND + 0.010, VB1 + 0.02, 0.012)}, "fittings", role="detail", tone=TONE["band"], pen=0.18))
        out.append(Part("tee-branch-tint", "tee", TINT, "tube", {"axis": "v", "cu": UB, "a0": 0.13, "a1": VB1 - BAND_W / 2, "ri": RO, "ro": RO + 0.0004}, None, role="texture", tone=TONE["tint"], flags={"texture": True}, pen=0.1))
    elif s == 100:
        out.append(Part("tee-branch-shell", "tee", SHELL, "tube", {"axis": "v", "cu": UB, "a0": VB0, "a1": VB1, "ri": RLI, "ro": RO, "n": 20}, "shells", tone=TONE["shell"]))
        out.append(Part("tee-branch-liner", "tee", LINER, "tube", {"axis": "v", "cu": UB, "a0": VB1, "a1": VB1 + SPB, "ri": RSP_I, "ro": RLO, "n": 20}, "liners", role="detail", tone=TONE["liner"], pen=0.2))
        out += cheeks
        out.append(Part("tee-branch-band", "tee", BANDM, "tube", {"axis": "v", "cu": UB, "a0": VB1 - BAND_W / 2, "a1": VB1 + BAND_W / 2, "ri": RO, "ro": RBAND, "n": 20}, "fittings", role="detail", tone=TONE["band"], pen=0.2, flags={"slender": True}))
    elif s == 200:
        out.append(Part("tee-branch-shell", "tee", SHELL, "tube", {"axis": "v", "cu": UB, "a0": VB0, "a1": VB1 + SPB, "ri": RLI, "ro": RO, "n": 16}, "shells", tone=TONE["shell"]))
        out += cheeks
    else:
        out.append(Part("tee-branch-shell", "tee", SHELL, "tube", {"axis": "v", "cu": UB, "a0": 0.0, "a1": VB1 + SPB, "ri": 0.0, "ro": RO, "n": 12}, "shells", tone=TONE["shell"]))
    return out


def bend_parts(s):
    """↪️ The 45 degree bend: a socket leg, the knee and the leg with the spigot on its own bone."""
    arc = RB * KNEE
    if s == 50:
        out = run("bend", s, LA, spigot=False, flange_hi=False, band=False, key="bend-in")
        out = [p for p in out if not p.id.endswith(("tint-top", "seam"))]
        out += knee("bend-knee-shell", SHELL, "shells", RO, RSI, 12, TONE["shell"], mass=m_shell(arc, 0), layer="sheet", st=True)
        out += knee("bend-knee-wool", WOOL, "shells", RSI, RLO, 12, 0.8, mass=m_wool(arc), layer="wool", draw=False, role="detail")
        out += knee("bend-knee-liner", LINER, "liners", RLO, RLI, 12, TONE["liner"], mass=m_liner(arc), role="detail")
        leg = run("bend-out", s, LB, spigot=False, flange_lo=False, band=False)
        leg = [p for p in leg if not p.id.endswith(("tint-top", "tint-foot", "seam", "liner"))]
        loop = [(0.0, RLI), (LB, RLI), (LB + 0.008, RSP_I), (LB + SP, RSP_I), (LB + SP, RSP_O), (LB + 0.008, RSP_O), (LB, RLO), (0.0, RLO), (0.0, RLI)]
        leg.append(Part("bend-out-liner", "bend-out", LINER, "tube", {"a0": 0.0, "a1": LB + SP, "ri": RLI, "ro": RLO, "loop": loop}, "liners", role="detail", tone=TONE["liner"], pen=0.18, mass=m_liner(LB + SP), com=((LB + SP) / 2, 0.0, 0.0)))
        return out + leg
    if s == 100:
        out = [Part("bend-in-shell", "bend", SHELL, "tube", {"a0": 0.0, "a1": LA, "ri": RLI, "ro": RO, "n": 20}, "shells", tone=TONE["shell"], st=True)]
        out += knee("bend-knee-shell", SHELL, "shells", RO, RLI, 8, TONE["shell"], st=True)
        out.append(Part("bend-out-shell", "bend-out", SHELL, "tube", {"a0": 0.0, "a1": LB, "ri": RLI, "ro": RO, "n": 20}, "shells", tone=TONE["shell"], st=True))
        out.append(Part("bend-out-liner", "bend-out", LINER, "tube", {"a0": LB, "a1": LB + SP, "ri": RSP_I, "ro": RLO, "n": 20}, "liners", role="detail", tone=TONE["liner"], pen=0.2))
        return out
    ri = RLI if s == 200 else 0.0
    n = 16 if s == 200 else 12
    out = [Part("bend-in-shell", "bend", SHELL, "tube", {"a0": 0.0, "a1": LA, "ri": ri, "ro": RO, "n": n}, "shells", tone=TONE["shell"], st=True)]
    out += knee("bend-knee-shell", SHELL, "shells", RO, ri, 6 if s == 200 else 5, TONE["shell"], st=True)
    out.append(Part("bend-out-shell", "bend-out", SHELL, "tube", {"a0": 0.0, "a1": LB + SP, "ri": ri, "ro": RO, "n": n}, "shells", tone=TONE["shell"], st=True))
    return out


def strut(k, t, w, u0, u1, r0):
    """🦯️ One of the three hood straps of the rain cap: a flat bar turned by k thirds of a turn about the axis."""
    a = TAU * k / 3 + TAU / 4
    c, s_ = math.cos(a), math.sin(a)
    return [(r * c - q * s_, r * s_ + q * c) for r, q in ((r0, -w / 2), (r0 + t, -w / 2), (r0 + t, w / 2), (r0, w / 2))], u0, u1


def cap_parts(s):
    """🎩️ The rain cap: an insulated collar with spigot, the mouth cone, three straps and the conical hood."""
    hood_loop = [(CAP_HOOD0, CAP_HOOD_R), (CAP_HOOD1, 0.0), (CAP_HOOD1 - 0.0012, 0.0), (CAP_HOOD0, CAP_HOOD_R - 0.0012), (CAP_HOOD0, CAP_HOOD_R)]
    hood = Part("cap-hood", "cap", SHELL, "rev", {"loop": hood_loop, "outline": [(CAP_HOOD0, CAP_HOOD_R), (CAP_HOOD1, 0.0)]}, "rain-cap", tone=TONE["hood"], mass=math.pi * CAP_HOOD_R * math.hypot(CAP_HOOD_R, CAP_HOOD1 - CAP_HOOD0) * 0.0006 * RHO_SS, com=(0.30, 0.0, 0.0))
    cone_loop = [(CAP_COLLAR, RO), (CAP_CONE, 0.080), (CAP_CONE, 0.0794), (CAP_COLLAR, RO - 0.0006), (CAP_COLLAR, RO)]
    cone = Part("cap-cone", "cap", SHELL, "rev", {"loop": cone_loop, "outline": [(CAP_COLLAR, RO), (CAP_CONE, 0.080)]}, "rain-cap", tone=TONE["hood"], mass=0.12, com=(0.18, 0.0, 0.0))
    if s in (50, 100):
        out = [p for p in run("cap", s, CAP_COLLAR, band=False, key="cap-collar") if not p.id.endswith("seam")]
        out += [cone]
        t = 0.008 if s == 50 else 0.015
        for k in range(3):
            prof, u0, u1 = strut(k, t, 0.025, 0.18, 0.301 if s == 50 else 0.297, 0.082)
            out.append(Part(f"cap-strap-{k + 1}", "cap", BANDM, "pu", {"profile": prof, "u0": u0, "u1": u1}, "rain-cap", role="detail", tone=TONE["band"], pen=0.18 if s == 50 else 0.2, mass=0.03 if s == 50 else 0.0, com=(0.24, 0.0, 0.0)))
        out.append(hood)
        if s == 50:
            out.append(Part("cap-tint", "cap", TINT, "rev", {"loop": [(CAP_HOOD0 + 0.012, 0.1228), (CAP_HOOD1 - 0.012, 0.0283), (CAP_HOOD1 - 0.0118, 0.0283), (CAP_HOOD0 + 0.0122, 0.1228), (CAP_HOOD0 + 0.012, 0.1228)], "outline": [(CAP_HOOD0 + 0.012, 0.1228), (CAP_HOOD1 - 0.012, 0.0283)]}, None, role="texture", tone=TONE["tint"], flags={"texture": True}, filled=False, pen=0.1))
        return out
    if s == 200:
        return run("cap", s, CAP_COLLAR, band=False, key="cap-collar") + [
                Part("cap-neck", "cap", SHELL, "tube", {"a0": CAP_COLLAR, "a1": 0.245, "ri": 0.045, "ro": 0.080, "n": 16}, "rain-cap", tone=TONE["hood"]),
                Part("cap-hood", "cap", SHELL, "rev", {"loop": [(0.24, CAP_HOOD_R), (CAP_HOOD1, 0.0)], "outline": [(0.24, CAP_HOOD_R), (CAP_HOOD1, 0.0)]}, "rain-cap", tone=TONE["hood"])]
    return run("cap", s, 0.22, band=False, key="cap-collar") + [
            Part("cap-hood", "cap", SHELL, "rev", {"loop": [(0.22, CAP_HOOD_R), (0.265, CAP_HOOD_R), (CAP_HOOD1, 0.0)], "outline": [(0.22, CAP_HOOD_R), (0.265, CAP_HOOD_R), (CAP_HOOD1, 0.0)]}, "rain-cap", tone=TONE["hood"])]


ARM = [(-WALL, -0.003), (0.13, -0.003), (0.13, -0.03), (-0.125, -0.30), (-WALL, -0.30)]


def console_parts(s):
    """🪜️ The wall console: base plate with the socket stub for the tee, condensate drain, two triangular arms and the first locking band."""
    plate_kg = 0.285 * 0.26 * 0.003 * RHO_SS
    arm_kg = abs(area2(ARM)) * 0.003 * RHO_SS
    out = []
    if s in (50, 100):
        out.append(Part("console-plate", "console", SHELL, "box", {"lo": (-WALL, -0.003, -0.13), "hi": (0.13, 0.0, 0.13)}, "fittings", tone=TONE["fitting"], flags={"sheet": True}, mass=plate_kg, com=(-0.0125, 0.0, 0.0), st=True))
        for name, w0 in (("r", -0.13), ("l", 0.127)):
            out.append(Part(f"console-arm-{name}", "console", SHELL, "pw", {"profile": ARM, "w0": w0, "w1": w0 + 0.003, "zrest": ZF}, "fittings", tone=TONE["fitting"], flags={"sheet": True}, mass=arm_kg, com=(-0.06, -0.10, 0.0), st=True))
        ri = RSI if s == 50 else RLI
        out.append(Part("console-stub", "console", SHELL, "tube", {"axis": "v", "a0": 0.0, "a1": SP, "ri": ri, "ro": RO, "n": 24 if s == 50 else 20}, "fittings", tone=TONE["fitting"], mass=m_shell(SP, 0), com=(0.0, 0.03, 0.0), st=True))
        if s == 50:
            out.append(Part("console-drain", "console", SHELL, "tube", {"axis": "v", "a0": -0.05, "a1": -0.003, "ri": 0.0125, "ro": 0.014, "n": 12}, "fittings", role="detail", tone=TONE["fitting"], pen=0.18, mass=0.05, com=(0.0, -0.025, 0.0)))
            out.append(Part("console-band", "console", BANDM, "tube", {"axis": "v", "a0": SP - BAND_W / 2, "a1": SP + BAND_W / 2, "ri": RO, "ro": RBAND}, "fittings", role="detail", tone=TONE["band"], pen=0.18, mass=M_BAND, com=(0.0, SP, 0.0)))
        else:
            out.append(Part("console-band", "console", BANDM, "tube", {"axis": "v", "a0": SP - BAND_W / 2, "a1": SP + BAND_W / 2, "ri": RO, "ro": RBAND, "n": 20}, "fittings", role="detail", tone=TONE["band"], pen=0.2, flags={"slender": True}))
    elif s == 200:
        out.append(Part("console-plate", "console", SHELL, "box", {"lo": (-WALL, -0.03, -0.13), "hi": (0.13, 0.0, 0.13)}, "fittings", tone=TONE["fitting"], st=True))
        for name, w0 in (("r", -0.13), ("l", 0.10)):
            out.append(Part(f"console-arm-{name}", "console", SHELL, "pw", {"profile": ARM, "w0": w0, "w1": w0 + 0.03, "zrest": ZF}, "fittings", tone=TONE["fitting"], st=True))
        out.append(Part("console-stub", "console", SHELL, "tube", {"axis": "v", "a0": 0.0, "a1": SP, "ri": RLI, "ro": RO, "n": 16}, "fittings", tone=TONE["fitting"], st=True))
    else:
        wedge = [(-WALL, SP), (0.13, SP), (0.13, -0.075), (-0.08, -0.30), (-WALL, -0.30)]
        out.append(Part("console-plate", "console", SHELL, "pw", {"profile": wedge, "w0": -0.13, "w1": 0.13, "zrest": ZF}, "fittings", tone=TONE["fitting"], st=True))
    return out


def clamp_parts(s, k):
    """🗜️ One wall clamp: the ring around the pipe, two stand-off bars and the wall plate."""
    b = f"clamp-{k}"
    reach = -math.sqrt(RBAND ** 2 - 0.06 ** 2) + 0.004
    if s == 50:
        return [Part(f"{b}-ring", b, BANDM, "tube", {"axis": "v", "a0": 0.0, "a1": 0.04, "ri": RO, "ro": RBAND}, "fittings", tone=TONE["band"], mass=0.45, com=(0.0, 0.02, 0.0), st=True),
                Part(f"{b}-plate", b, BANDM, "box", {"lo": (-WALL, 0.0, -0.10), "hi": (-WALL + 0.008, 0.04, 0.10)}, "fittings", tone=TONE["band"], mass=0.40, com=(-WALL, 0.02, 0.0), st=True),
                Part(f"{b}-bar-r", b, BANDM, "box", {"lo": (-WALL + 0.008, 0.0, -0.064), "hi": (reach, 0.04, -0.056)}, "fittings", tone=TONE["band"], mass=0.075, com=(-0.125, 0.02, -0.06), st=True),
                Part(f"{b}-bar-l", b, BANDM, "box", {"lo": (-WALL + 0.008, 0.0, 0.056), "hi": (reach, 0.04, 0.064)}, "fittings", tone=TONE["band"], mass=0.075, com=(-0.125, 0.02, 0.06), st=True)]
    if s == 100:
        return [Part(f"{b}-ring", b, BANDM, "tube", {"axis": "v", "a0": 0.0, "a1": 0.04, "ri": RO, "ro": RO + 0.015, "n": 20}, "fittings", tone=TONE["band"], st=True),
                Part(f"{b}-plate", b, BANDM, "box", {"lo": (-WALL, 0.0, -0.10), "hi": (-WALL + 0.015, 0.04, 0.10)}, "fittings", tone=TONE["band"], st=True),
                Part(f"{b}-bar-r", b, BANDM, "box", {"lo": (-WALL + 0.015, 0.0, -0.0675), "hi": (-0.09, 0.04, -0.0525)}, "fittings", tone=TONE["band"], st=True),
                Part(f"{b}-bar-l", b, BANDM, "box", {"lo": (-WALL + 0.015, 0.0, 0.0525), "hi": (-0.09, 0.04, 0.0675)}, "fittings", tone=TONE["band"], st=True)]
    if s == 200:
        return [Part(f"{b}-ring", b, BANDM, "tube", {"axis": "v", "a0": 0.0, "a1": 0.04, "ri": RO, "ro": RO + 0.03, "n": 16}, "fittings", tone=TONE["band"], st=True),
                Part(f"{b}-plate", b, BANDM, "box", {"lo": (-WALL, 0.0, -0.10), "hi": (-0.115, 0.04, 0.10)}, "fittings", tone=TONE["band"], st=True)]
    return [Part(f"{b}-plate", b, BANDM, "box", {"lo": (-WALL - 0.02, 0.0, -0.10), "hi": (-0.08, 0.075, 0.10)}, "fittings", tone=TONE["band"], st=True)]


def arc_notch(cy, cz, y_edge, top, n):
    """🌘️ The points of a round notch of radius RO about (cy, cz) cut into an edge at y_edge, left to right (increasing z)."""
    h = math.sqrt(RO ** 2 - (y_edge - cy) ** 2)
    a0 = math.acos(h / RO)
    out = []
    for k in range(n + 1):
        a = a0 + (math.pi - 2 * a0) * k / n
        out.append((cy + (-1 if top else 1) * RO * math.sin(a), cz - RO * math.cos(a)))
    return out


def yoke(y0, y1, bottom, top, n):
    """🪵️ The (v, w) section of a notched yoke timber between y0 and y1: round notches about the given centres in its lower and upper edge."""
    p = [(y0, YOKE_Z[0])]
    for cy, cz in bottom:
        p += arc_notch(cy, cz, y0, False, n)
    p += [(y0, YOKE_Z[1]), (y1, YOKE_Z[1])]
    for cy, cz in reversed(top):
        p += arc_notch(cy, cz, y1, True, n)[::-1]
    p.append((y1, YOKE_Z[0]))
    return p


def frame_parts(s):
    """🪚️ The three yoke frames: a lower and an upper notched timber, tied by two threaded rods between the pipes."""
    out = []
    n = {50: 10, 100: 6, 200: 4, 500: 0}[s]
    for i, x in enumerate(X_YOKE):
        u0, u1 = (x - YOKE_W / 2, x + YOKE_W / 2) if s < 500 else (x - 0.04, x + 0.04)
        if s < 500:
            low = yoke(LOW[0], LOW[1], [], [(Y1, z) for z in ZS], n)
            upp = yoke(UPP[0], UPP[1], [(Y1, z) for z in ZS], [(Y2, z) for z in ZS], n)
            out.append(Part(f"yoke-low-{i + 1}", "frames", TIMBER, "pu", {"profile": low, "u0": u0, "u1": u1}, "timber", tone=TONE["timber"], mass=abs(area2(low)) * YOKE_W * RHO_TIMBER, com=(x, 0.18, -0.15), st=True))
            out.append(Part(f"yoke-top-{i + 1}", "frames", TIMBER, "pu", {"profile": upp, "u0": u0, "u1": u1}, "timber", tone=TONE["timber"], mass=abs(area2(upp)) * YOKE_W * RHO_TIMBER, com=(x, 0.43, -0.15), st=True))
        else:
            out.append(Part(f"yoke-low-{i + 1}", "frames", TIMBER, "box", {"lo": (u0, LOW[0], YOKE_Z[0]), "hi": (u1, LOW[1], YOKE_Z[1])}, "timber", tone=TONE["timber"], st=True))
            out.append(Part(f"yoke-top-{i + 1}", "frames", TIMBER, "box", {"lo": (u0, UPP[0], YOKE_Z[0]), "hi": (u1, UPP[1], YOKE_Z[1])}, "timber", tone=TONE["timber"], st=True))
        for j, z in enumerate(ROD_Z):
            flags = {} if s == 50 else {"slender": True}
            out.append(Part(f"rod-{i + 1}-{j + 1}", "frames", RODM, "tube", {"axis": "v", "cu": x, "cw": z, "a0": LOW[0], "a1": ROD_TOP, "ri": 0.0, "ro": ROD_R, "n": 8}, "fittings", role="detail", tone=TONE["rod"], pen=0.18 if s == 50 else 0.2, flags=flags, mass=math.pi * ROD_R ** 2 * (ROD_TOP - LOW[0]) * 7850 if s == 50 else 0.0, com=(x, 0.33, z), st=True))
    return out


def pallet_parts(s):
    """🪵️ The 1200 x 1000 mm flat pallet: seven deck boards on three cross boards, nine blocks and three skids."""
    out = []
    kg = lambda lo, hi, n=1: n * (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]) * RHO_TIMBER
    if s in (50, 100):
        lo, hi = (0.0, 0.122, -0.5), (PAL_L, PAL_H, -0.4 if s == 50 else -0.403)
        out.append(Part("deck-board", "pallet", TIMBER, "box", {"lo": lo, "hi": hi, "repeat": (7, (0.0, 0.0, 0.15 if s == 50 else 0.1505))}, "timber", tone=TONE["pallet"], mass=kg(lo, hi, 7) if s == 50 else 0.0, com=(0.6, 0.133, 0.0), st=True))
        lo, hi = (0.0, 0.100, -0.5), (0.145, 0.122, 0.5)
        out.append(Part("cross-board", "pallet", TIMBER, "box", {"lo": lo, "hi": hi, "repeat": (3, (0.5275, 0.0, 0.0))}, "timber", tone=TONE["pallet"], mass=kg(lo, hi, 3) if s == 50 else 0.0, com=(0.6, 0.111, 0.0), st=True))
    elif s == 200:
        for name, z0, z1 in (("r", -0.5, -0.25), ("c", -0.2, 0.2), ("l", 0.25, 0.5)):
            out.append(Part(f"deck-{name}", "pallet", TIMBER, "box", {"lo": (0.0, 0.114, z0), "hi": (PAL_L, PAL_H, z1)}, "timber", tone=TONE["pallet"], st=True))
        out.append(Part("cross-board", "pallet", TIMBER, "box", {"lo": (0.0, 0.084, -0.5), "hi": (0.145, 0.114, 0.5), "repeat": (3, (0.5275, 0.0, 0.0))}, "timber", tone=TONE["pallet"], st=True))
    else:
        out.append(Part("deck", "pallet", TIMBER, "box", {"lo": (0.0, 0.0, -0.5), "hi": (PAL_L, PAL_H, 0.5)}, "timber", tone=TONE["pallet"], st=True))
    if s in (50, 100):
        for name, z in (("r", -0.5), ("c", -0.05), ("l", 0.4)):
            lo, hi = (0.0, BOARD_T, z), (0.145, 0.100, z + 0.1)
            out.append(Part(f"block-{name}", "pallet", TIMBER, "box", {"lo": lo, "hi": hi, "repeat": (3, (0.5275, 0.0, 0.0))}, "timber", tone=TONE["pallet"], mass=kg(lo, hi, 3) if s == 50 else 0.0, com=(0.6, 0.061, z + 0.05), st=True))
        lo, hi = (0.0, 0.0, -0.5), (PAL_L, BOARD_T, -0.4)
        out.append(Part("skid", "pallet", TIMBER, "box", {"lo": lo, "hi": hi, "repeat": (3, (0.0, 0.0, 0.45))}, "timber", tone=TONE["pallet"], mass=kg(lo, hi, 3) if s == 50 else 0.0, com=(0.6, 0.011, 0.0), st=True))
    elif s == 200:
        out.append(Part("runner", "pallet", TIMBER, "box", {"lo": (0.0, 0.0, -0.5), "hi": (PAL_L, 0.084, -0.4), "repeat": (3, (0.0, 0.0, 0.45))}, "timber", tone=TONE["pallet"], st=True))
    return out


def parts(s):
    """📋️ Every part of scale 1:s."""
    out = pallet_parts(s) + frame_parts(s)
    for k, b in enumerate(PIPES):
        out += run(b, s, LE, label=k in (0, 2))
    out += tee_parts(s) + bend_parts(s) + cap_parts(s) + console_parts(s) + clamp_parts(s, 1) + clamp_parts(s, 2)
    return out


# ---------------------------------------------------------------- references, tags and materials
REFS = [
    {"id": "en-1856-1", "citation": "EN 1856-1, Chimneys. Requirements for metal chimneys. Part 1: System chimney products (designation by temperature class, pressure class, condensate and corrosion resistance, soot-fire resistance and distance to combustibles, e.g. T450 N1 W V2 L50050 G50; wall thicknesses and jointing). Cited from general knowledge, not opened for this asset (authored-estimate)."},
    {"id": "din-18160-1", "citation": "DIN 18160-1, Abgasanlagen. Teil 1: Planung und Ausfuehrung (wall brackets and their spacing, cleaning openings, height above the roof, connection pieces rising to the chimney). Cited from general knowledge, not opened for this asset (authored-estimate)."},
    {"id": "en-13384-1", "citation": "EN 13384-1, Chimneys. Thermal and fluid dynamic calculation methods. Part 1: Chimneys serving one combustion appliance (flue gas mass flow, temperature drop along the flue, draught). Cited from general knowledge, not opened for this asset (authored-estimate)."},
    {"id": "flue-catalogues", "citation": "Recalled catalogue-typical data of double-wall stainless system chimneys with 25 to 32.5 mm mineral-wool insulation, as types, never as brands; no catalogue was opened for this asset (nominal 150 mm liner in 0.5 to 0.6 mm 1.4404, outer shell 200 to 215 mm in 0.5 to 0.6 mm 1.4301, element lengths 1000, 500 and 250 mm with about 60 mm of insertion, 5 to 7 kg per metre, tee with 90 degree branch, 45 degree bend, rain cap, wall console, wall clamps at up to 4 m, locking bands) (authored-estimate)."},
    {"id": "flue-web", "citation": "Web search of 2026-12-24, result summaries only (retail product pages for 1000 mm double-wall elements of 150 mm inner diameter; the pages themselves were not opened): one summary names 32.5 mm of insulation over the whole length and 5 kg for the element; no summary gave the outer diameter or the effective length."},
    {"id": "en-10088-2", "citation": "EN 10088-2, Stainless steels. Part 2: Technical delivery conditions for sheet/plate and strip of corrosion resisting steels for general purposes (1.4301 and 1.4404: 7900 to 8000 kg/m3, 15 W/(m K), 500 J/(kg K), 200 GPa, proof strength 210 to 220 MPa). Cited from general knowledge, not opened for this asset (literature)."},
    {"id": "iso-6780", "citation": "ISO 6780, Flat pallets for intercontinental materials handling. Principal dimensions and tolerances (1200 x 1000 mm). Cited from general knowledge, not opened for this asset (literature)."},
    {"id": "en-338", "citation": "EN 338, Structural timber. Strength classes (C24: 11 GPa, 24 MPa, mean density 420 to 450 kg/m3). Cited from general knowledge, not opened for this asset (literature)."},
    {"id": "en-1991-1-4", "citation": "EN 1991-1-4, Eurocode 1: Actions on structures. Part 1-4: Wind actions (force coefficient of a smooth circular cylinder about 0.7, peak velocity pressure about 0.5 kN/m2 for a low building inland). Cited from general knowledge, not opened for this asset (authored-estimate)."},
    {"id": "incropera-2018", "citation": "Bergman, T. L., Lavine, A. S., Incropera, F. P., DeWitt, D. P., Fundamentals of Heat and Mass Transfer, Wiley (emissivities of clean, oxidised and sooted stainless steel, wood and mineral wool; film coefficients; conductivity of mineral wool rising with temperature). Recalled table values, not opened for this asset (authored-estimate)."},
]
KNOWN_TAGS = json.loads((HERE / ".." / ".." / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"chimney": ("chimney", "Schornstein"), "system-chimney": ("system chimney", "Systemschornstein"), "flue-pipe": ("flue pipe", "Abgasrohr"), "cleaning-tee": ("cleaning tee", "Reinigungs-T-Stück"), "pipe-bend": ("pipe bend", "Rohrbogen"),
            "locking-band": ("locking band", "Klemmband"), "wall-bracket": ("wall bracket", "Wandhalter"), "heat-tint": ("heat tint", "Anlauffarben"), "rain-cap": ("rain cap", "Regenhaube")}
TAG_IDS = ["component", "reclaimed", "used", "hvac", "heating", "flue", "chimney", "system-chimney", "flue-pipe", "double-walled", "stainless-steel", "mineral-wool", "insulation", "cleaning-tee", "pipe-bend", "rain-cap", "wall-bracket", "locking-band", "pipe-clamp",
           "heat-tint", "pallet", "softwood", "stacked", "stored", "dismantled", "wall-mounted", "combustion", "plume", "passive"]


def tag(tid):
    """🏷️ One tag with its title from the ticket's tag table, or a new handwritten one."""
    if tid in KNOWN_TAGS:
        return {"id": tid, "title": KNOWN_TAGS[tid]}
    return {"id": tid, "title": T(*NEW_TAGS[tid])}


def mat(mid, en, de, eps, alpha, rho, k, cp, e=None, f=None, src="authored-estimate", ref="incropera-2018"):
    """🧱️ One material."""
    m = {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        m["elasticModulusPa"] = e
    if f:
        m["strengthPa"] = f
    m.update({"source": src, "reference": ref})
    return m


MATERIALS = [
    mat(SHELL, "Stainless steel 1.4301 of the outer shells, bright rolled, dulled by weather and fingerprints", "Edelstahl 1.4301 der Außenmäntel, blank gewalzt, von Wetter und Fingerabdrücken matt", 0.28, 0.42, RHO_SS, 15, 500, 2.0e11, 2.1e8, "literature", "en-10088-2"),
    mat(LINER, "Stainless steel 1.4404 of the liners, the gas side coated with a thin brown-black soot film", "Edelstahl 1.4404 der Innenrohre, die Abgasseite mit dünnem braunschwarzem Rußfilm belegt", 0.85, 0.9, 8000.0, 15, 500, 2.0e11, 2.2e8, "authored-estimate", "incropera-2018"),
    mat(TINT, "Heat tint on the outer shell next to the joints: straw-yellow to blue oxide film", "Anlauffarben auf dem Außenmantel neben den Stößen: strohgelber bis blauer Oxidfilm", 0.45, 0.6, RHO_SS, 15, 500, 2.0e11, 2.1e8, "authored-estimate", "incropera-2018"),
    mat(BANDM, "Stainless steel of the locking bands, clamps and cap straps, scratched where the clasps were driven home", "Edelstahl der Klemmbänder, Schellen und Haubenstege, an den Verschlüssen zerkratzt", 0.32, 0.45, RHO_SS, 15, 500, 2.0e11, 2.1e8, "literature", "en-10088-2"),
    mat(WOOL, "Mineral wool fill of the annular gap, about 100 kg/m3", "Mineralwollefüllung des Ringspalts, etwa 100 kg/m3", 0.9, 0.8, RHO_WOOL, 0.06, 840, None, None, "authored-estimate", "incropera-2018"),
    mat(TIMBER, "Sawn softwood of pallet and yoke frames, greyed and scuffed", "Sägeraues Nadelholz von Palette und Jochrahmen, vergraut und abgestoßen", 0.9, 0.65, RHO_TIMBER, 0.13, 1600, 1.1e10, 2.4e7, "literature", "en-338"),
    mat(RODM, "Galvanised threaded rod M12 of the yoke frames", "Verzinkte Gewindestange M12 der Jochrahmen", 0.28, 0.6, 7850.0, 50, 480, 2.1e11, 2.4e8, "authored-estimate", "incropera-2018"),
    mat(LABEL, "Grey adhesive residue where the type label was peeled off", "Grauer Kleberest an der Stelle des abgezogenen Typenschilds", 0.9, 0.6, 900.0, 0.2, 1400, None, None, "authored-estimate", "incropera-2018"),
]


# ---------------------------------------------------------------- rig
def bone(bid, parent, en, de, x, y, z, angle, length, joint):
    """🦴️ One bone."""
    b = {"id": bid, "parent": parent, "title": T(en, de), "x": r6(x), "y": r6(y)}
    if z:
        b["z"] = r6(z)
    b.update({"angleDeg": r6(angle), "lengthM": r6(length), "joint": joint})
    return b


FIXED = {"type": "fixed"}
RUN_JOINT = {"type": "prismatic", "axisDeg": 0, "minM": -2.5, "maxM": 2.5, "swayMinM": -0.6, "swayMaxM": 0.6}
RISE_JOINT = {"type": "prismatic", "axisDeg": 90, "minM": -0.5, "maxM": 6.0}
STORED = {"pipe-1": (0.16, Y2, ZS[0]), "pipe-2": (0.16, Y2, ZS[1]), "tee": (0.20, Y2, ZS[2]), "pipe-3": (0.16, Y1, ZS[0]), "pipe-4": (0.16, Y1, ZS[1]), "pipe-5": (0.16, Y1, ZS[2]),
          "console": (0.10, PAL_H + WALL, ZF), "bend": (0.66, PAL_H, ZF), "cap": (0.96, PAL_H + SP, ZCAP), "clamp-1": (0.96, PAL_H, ZCAP), "clamp-2": (0.96, PAL_H + 0.04, ZCAP)}
REST_ANGLE = {"console": 90, "bend": 90, "cap": 90}
BRANCH_END = (XS - VB1, Y_TEE + UB)
PLACED = {"console": (XS, Y_PLATE, 0, 0), "tee": (XS, Y_TEE, 0, 90), "bend": (BRANCH_END[0], BRANCH_END[1], 0, 180), "cap": (XS, Y_TEE + LT + 5 * LE, 0, 90), "clamp-1": (XS, 2.37, 0, 0), "clamp-2": (XS, 4.25, 0, 0)}
for _k, _b in enumerate(PIPES):
    PLACED[_b] = (XS, Y_TEE + LT + _k * LE, 0, 90)
ORDER = ["console", "tee", "pipe-1", "pipe-2", "pipe-3", "pipe-4", "pipe-5", "clamp-1", "clamp-2", "cap", "bend"]
TITLES = {
    "pipe-1": ("Pipe 1 (upper layer, right): 1.0 m double-wall element, first above the tee", "Rohr 1 (obere Lage, rechts): doppelwandiges Element 1,0 m, erstes über dem T-Stück"),
    "pipe-2": ("Pipe 2 (upper layer, middle): 1.0 m double-wall element", "Rohr 2 (obere Lage, Mitte): doppelwandiges Element 1,0 m"),
    "pipe-3": ("Pipe 3 (lower layer, right): 1.0 m double-wall element", "Rohr 3 (untere Lage, rechts): doppelwandiges Element 1,0 m"),
    "pipe-4": ("Pipe 4 (lower layer, middle): 1.0 m double-wall element", "Rohr 4 (untere Lage, Mitte): doppelwandiges Element 1,0 m"),
    "pipe-5": ("Pipe 5 (lower layer, left): 1.0 m double-wall element, last under the rain cap", "Rohr 5 (untere Lage, links): doppelwandiges Element 1,0 m, letztes unter der Regenhaube"),
    "tee": ("Cleaning tee: 0.5 m run with a 90 degree branch of the same diameter, from the spigot to the socket", "Reinigungs-T-Stück: 0,5 m Durchgang mit 90-Grad-Abzweig gleichen Durchmessers, vom Einsteckende zur Muffe"),
    "console": ("Wall console: base plate with socket stub and condensate drain on two triangular arms, from the pipe axis away from the wall", "Wandkonsole: Grundplatte mit Muffenstutzen und Kondensatablauf auf zwei Dreiecksauslegern, von der Rohrachse von der Wand weg"),
    "bend": ("45 degree bend, socket leg from the socket end to the knee", "45-Grad-Bogen, Muffenschenkel vom Muffenende zum Knie"),
    "cap": ("Rain cap: insulated collar, mouth cone, three straps and the conical hood, from the spigot up", "Regenhaube: gedämmter Kragen, Mündungskonus, drei Stege und Kegelhaube, vom Einsteckende aufwärts"),
    "clamp-1": ("Lower wall clamp: ring, two stand-off bars and wall plate", "Unterer Wandhalter: Ring, zwei Abstandsstege und Wandplatte"),
    "clamp-2": ("Upper wall clamp: ring, two stand-off bars and wall plate", "Oberer Wandhalter: Ring, zwei Abstandsstege und Wandplatte"),
}
RIG_BONES = [
    bone("pallet", None, "Flat pallet 1200 x 1000 mm, along its length (lifted by the forks with everything on it)", "Flachpalette 1200 x 1000 mm, in Längsrichtung (wird mit allem darauf von den Gabeln gehoben)", 0, 0, 0, 0, PAL_L, FIXED),
    bone("frames", "pallet", "Three yoke frames: notched timbers tied by threaded rods, staying on the pallet", "Drei Jochrahmen: ausgeklinkte Hölzer mit Gewindestangen verspannt, bleiben auf der Palette", 0, 0, 0, 0, PAL_L, FIXED),
]
for _b in ORDER:
    _x, _y, _z = STORED[_b]
    _en, _de = TITLES[_b]
    _short_en, _short_de = _en.split(":")[0].split(",")[0].lower(), _de.split(":")[0].split(",")[0]
    RIG_BONES.append(bone(f"{_b}-run", "pallet", f"Horizontal way of the {_short_en} from the pallet to the wall (massless carrier)", f"Waagrechter Weg von {_short_de} von der Palette zur Wand (masseloser Träger)", _x, _y, _z, 0, 0, RUN_JOINT))
    if _b in ("cap", "clamp-1", "clamp-2"):
        RIG_BONES.append(bone(_b, f"{_b}-run", _en, _de, 0, 0, 0, REST_ANGLE.get(_b, 0), 0.34 if _b == "cap" else 0.1, RISE_JOINT))
    else:
        RIG_BONES.append(bone(f"{_b}-rise", f"{_b}-run", f"Lift of the {_short_en} to its height at the wall (massless carrier)", f"Hub von {_short_de} auf die Höhe an der Wand (masseloser Träger)", 0, 0, 0, 0, 0, RISE_JOINT))
        RIG_BONES.append(bone(_b, f"{_b}-rise", _en, _de, 0, 0, 0, REST_ANGLE.get(_b, 0), {"tee": LT, "console": 0.13, "bend": LA}.get(_b, LE), {"type": "revolute", "minDeg": -95, "maxDeg": 95}))
RIG_BONES.append(bone("bend-out", "bend", "Spigot leg of the 45 degree bend, from the knee to the spigot", "Einsteckschenkel des 45-Grad-Bogens, vom Knie zum Einsteckende", KNEE_END[0], KNEE_END[1], 0, 45, LB + SP, FIXED))


def offsets(names):
    """🚚️ The pose offsets that bring the named elements from the pallet to their place at the wall."""
    out = {}
    for b in names:
        x, y, z = STORED[b]
        tx, ty, tz, angle = PLACED[b]
        out[f"{b}-run"] = {"dx": r6(tx - x), "dz": r6(tz - z)}
        if b in ("cap", "clamp-1", "clamp-2"):
            out[b] = {"dy": r6(ty - y)}
        else:
            out[f"{b}-rise"] = {"dy": r6(ty - y)}
            out[b] = {"angleDeg": angle - REST_ANGLE.get(b, 0)}
    return out


INSTALLED = offsets(ORDER)


def frames(pose):
    """📐️ World frames (origin, rotation columns u, v, w) of every bone for a pose given as {bone: offset}."""
    def mul(a, b):
        return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]

    def rw(d):
        c, s = math.cos(math.radians(d)), math.sin(math.radians(d))
        return [[c, -s, 0], [s, c, 0], [0, 0, 1]]

    out = {}
    for b in RIG_BONES:
        off = pose.get(b["id"], {})
        if b["parent"] is None:
            out[b["id"]] = ([0.0, pose.get("__root", {}).get("y", 0.0), 0.0], rw(0))
            continue
        po, pr = out[b["parent"]]
        local = [b["x"] + off.get("dx", 0.0), b["y"] + off.get("dy", 0.0), b.get("z", 0.0) + off.get("dz", 0.0)]
        o = [po[i] + sum(pr[i][k] * local[k] for k in range(3)) for i in range(3)]
        out[b["id"]] = (o, mul(mul(pr, rw(b["angleDeg"])), rw(off.get("angleDeg", 0))))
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
M_PIPE = MASS["pipe-1"][0]
M_FLUE = sum(m for b, (m, _) in MASS.items() if b not in ("pallet", "frames"))
STACK_TOP = PLACED["cap"][1] + CAP_HOOD1

# ---------------------------------------------------------------- anchors, poses, clips
ANCHORS = [
    {"id": f"skid-{n}", "bone": "pallet", "x": 0.6, "y": 0, "z": z, "kind": "contact", "title": T(f"{en} skid on the yard floor", f"{de} Kufe auf dem Hofboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": PAL_L, "footprintWidthM": 0.1, "frictionCoefficient": 0.5}
    for n, z, en, de in (("right", -0.45, "Right", "Rechte"), ("centre", 0.0, "Centre", "Mittlere"), ("left", 0.45, "Left", "Linke"))
] + [
    {"id": f"fork-{n}", "bone": "pallet", "x": x, "y": 0.1, "z": z, "kind": "support", "title": T(f"Fork tine under the deck, {en}", f"Gabelzinke unter dem Deck, {de}"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.4, "footprintWidthM": 0.1}
    for n, x, z, en, de in (("front-right", 0.9, -0.22, "front right", "vorne rechts"), ("front-left", 0.9, 0.22, "front left", "vorne links"), ("back-right", 0.3, -0.22, "back right", "hinten rechts"), ("back-left", 0.3, 0.22, "back left", "hinten links"))
] + [
    {"id": "console-wall", "bone": "console", "x": -WALL, "y": -0.15, "kind": "support", "title": T("Console arms anchored to the wall", "Konsolenausleger an der Wand verankert"), "support": "pin", "normalDeg": 0, "footprintLengthM": 0.3, "footprintWidthM": 0.26},
    {"id": "clamp-1-wall", "bone": "clamp-1", "x": -WALL, "y": 0.02, "kind": "support", "title": T("Wall plate of the lower clamp", "Wandplatte des unteren Halters"), "support": "roller", "normalDeg": 0, "footprintLengthM": 0.04, "footprintWidthM": 0.2},
    {"id": "clamp-2-wall", "bone": "clamp-2", "x": -WALL, "y": 0.02, "kind": "support", "title": T("Wall plate of the upper clamp", "Wandplatte des oberen Halters"), "support": "roller", "normalDeg": 0, "footprintLengthM": 0.04, "footprintWidthM": 0.2},
    {"id": "flue-mouth", "bone": "cap", "x": 0.24, "y": 0.0, "kind": "emitter", "title": T("Mouth of the flue under the hood of the rain cap", "Mündung der Abgasanlage unter der Haube der Regenhaube")},
    {"id": "wind-centre", "bone": "pipe-3", "x": 0.47, "y": 0.0, "kind": "load", "title": T("Middle of the free-standing stack, where the wind resultant acts", "Mitte des freistehenden Zugs, Angriffspunkt der Windresultierenden")},
    {"id": "branch-inlet", "bone": "bend-out", "x": LB + SP, "y": 0.0, "kind": "load", "title": T("Spigot of the bend, where the connecting pipe of the appliance pushes in", "Einsteckende des Bogens, an dem das Verbindungsstück des Wärmeerzeugers ansteckt")},
]
SKIDS = ["skid-right", "skid-centre", "skid-left"]
FORKS = ["fork-front-right", "fork-front-left", "fork-back-right", "fork-back-left"]
WALLS = ["console-wall", "clamp-1-wall", "clamp-2-wall"]
REGIONS = ["shells", "liners", "rain-cap", "fittings", "timber"]
WIND_N = round(0.7 * 500 * 0.21 * (STACK_TOP - Y_TEE), 0)


def binding(level, ground=True):
    """🌬️ The thermal binding of every region, the flue-gas key and the plume."""
    reg = {r: {"exposedFraction": 1, "sunlitFraction": 0} for r in REGIONS}
    if ground:
        reg["timber"] = {"exposedFraction": 0.94, "sunlitFraction": 0, "contact": {"fraction": 0.06, "tempC": 8}}
    return {"operating": {"flue-gas": level}, "regions": reg, "emitters": {"plume": level}}


LOADS = [
    {"id": "wind", "kind": "imposed", "title": T(f"Wind on the stack, {WIND_N:.0f} N across the flue towards the wall", f"Wind auf den Zug, {WIND_N:.0f} N quer zur Abgasanlage zur Wand hin"), "anchor": "wind-centre", "fxN": -WIND_N, "fyN": 0, "source": "authored-estimate", "reference": "en-1991-1-4"},
    {"id": "connector", "kind": "imposed", "title": T("Connecting pipe of the appliance resting in the bend, 30 N", "Verbindungsstück des Wärmeerzeugers liegt im Bogen auf, 30 N"), "anchor": "branch-inlet", "fxN": 0, "fyN": -30, "source": "authored-estimate", "reference": "din-18160-1"},
]
POSES = [
    {"id": "stored", "title": T("Stored on the pallet", "Auf der Palette gelagert"), "description": T("The five pipes and the tee lie in two layers in three yoke frames on the pallet, spigots to the back, locking bands closed loosely on the socket ends; console and bend stand beside them on the deck, the rain cap on its own spigot with the two wall clamps laid around its foot. The pallet stands on its three skids in the dealer's hall.", "Die fünf Rohre und das T-Stück liegen in zwei Lagen in drei Jochrahmen auf der Palette, die Einsteckenden nach hinten, die Klemmbänder lose auf den Muffenenden geschlossen; Konsole und Bogen stehen daneben auf dem Deck, die Regenhaube auf ihrem eigenen Einsteckende, die zwei Wandhalter um ihren Fuß gelegt. Die Palette steht auf ihren drei Kufen in der Halle des Händlers."),
     "bones": {}, "ground": "authored", "contacts": SKIDS, "thermal": binding(0), "loads": []},
    {"id": "lifted", "title": T("Lifted by the forklift", "Vom Stapler angehoben"), "description": T(f"The forks carry the pallet under its deck {LIFT * 1000:.0f} mm above the floor with the whole {M_TOTAL:.0f} kg load in its frames.", f"Die Gabeln tragen die Palette unter dem Deck {LIFT * 1000:.0f} mm über dem Boden mit der ganzen Ladung von {M_TOTAL:.0f} kg in ihren Rahmen."),
     "bones": {}, "root": {"y": LIFT}, "ground": "authored", "contacts": FORKS, "thermal": binding(0, False), "loads": []},
    {"id": "reinstalled", "title": T("Reinstalled at the wall, firing", "An der Wand wieder aufgebaut, in Betrieb"), "description": T(f"Stacked again as a wall-mounted flue: the tee stands on the console 0.46 m above the ground with its branch through the wall and the bend rising to it, the five pipes follow socket up with a locking band on every joint, two wall clamps hold the run and the rain cap closes it {STACK_TOP:.1f} m above the ground. A 15 kW log boiler sends 200 degC flue gas through it; the plume leaves under the hood. The empty frames stay on the pallet.", f"Wieder als Außenwand-Abgasanlage gesteckt: das T-Stück steht auf der Konsole 0,46 m über dem Boden, der Abzweig durch die Wand und der Bogen steigt zu ihm an, die fünf Rohre folgen mit der Muffe nach oben und einem Klemmband an jedem Stoß, zwei Wandhalter fassen den Zug und die Regenhaube schließt ihn {STACK_TOP:.1f} m über dem Boden ab. Ein 15-kW-Scheitholzkessel schickt 200 °C heißes Abgas hindurch; die Fahne tritt unter der Haube aus. Die leeren Rahmen bleiben auf der Palette."),
     "bones": INSTALLED, "ground": "authored", "contacts": SKIDS + WALLS, "thermal": binding(1), "loads": LOADS},
    {"id": "reinstalled-cold", "title": T("Reinstalled at the wall, cold", "An der Wand wieder aufgebaut, kalt"), "description": T("The same flue with the appliance off: shells and liners at outdoor temperature, no plume.", "Dieselbe Abgasanlage bei ausgeschaltetem Wärmeerzeuger: Mäntel und Innenrohre auf Außentemperatur, keine Fahne."),
     "bones": INSTALLED, "ground": "authored", "contacts": SKIDS + WALLS, "thermal": binding(0), "loads": LOADS},
]


def install_clip():
    """🏗️ The assembly: every element leaves the pallet in its turn, is turned upright and set on the stack."""
    keys = [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 1.0, "pose": "stored", "ease": "in"}]
    phases, events = [], []
    done = []
    t = 1.0
    for b in ORDER:
        x, y, z = STORED[b]
        first = offsets(done)
        if b in ("pipe-3", "pipe-4", "pipe-5"):
            first[f"{b}-run"] = {"dx": 1.15, "dz": 0.0}
        elif b in ("cap", "clamp-1", "clamp-2"):
            first[b] = {"dy": 0.45}
        else:
            first[f"{b}-rise"] = {"dy": 0.45}
        keys.append({"t": r6(t + 1.2), "pose": "stored", "ease": "out", "bones": first})
        done.append(b)
        keys.append({"t": r6(t + 4.0), "pose": "stored", "ease": "linear" if b == ORDER[-1] else "in", "bones": offsets(done)})
        en, de = TITLES[b]
        phases.append({"id": b, "fromS": r6(t), "toS": r6(t + 4.0), "title": T(en.split(":")[0].split(",")[0], de.split(":")[0].split(",")[0])})
        t += 4.0
    keys.append({"t": r6(t + 1.0), "pose": "reinstalled-cold", "ease": "linear"})
    events.append({"t": 5.0, "kind": "contact-on", "title": T("Console anchored to the wall", "Konsole an der Wand verankert"), "target": "console-wall"})
    events.append({"t": 33.0, "kind": "contact-on", "title": T("Lower wall clamp closed", "Unterer Wandhalter geschlossen"), "target": "clamp-1-wall"})
    events.append({"t": 37.0, "kind": "contact-on", "title": T("Upper wall clamp closed", "Oberer Wandhalter geschlossen"), "target": "clamp-2-wall"})
    total = r6(t + 1.0)
    return {"id": "install", "title": T("Assemble the flue at the wall", "Abgasanlage an der Wand aufbauen"), "description": T("Eleven steps of four seconds: console, tee, the two pipes of the upper layer lifted out, the three of the lower layer drawn out of the frames lengthwise, each turned upright and set socket up on the stack, then the two wall clamps, the rain cap and the bend on the branch.", "Elf Schritte von je vier Sekunden: Konsole, T-Stück, die zwei Rohre der oberen Lage herausgehoben, die drei der unteren Lage längs aus den Rahmen gezogen, jedes aufgerichtet und mit der Muffe nach oben auf den Zug gesteckt, dann die zwei Wandhalter, die Regenhaube und der Bogen am Abzweig."),
            "durationS": total, "fps": 15, "loop": False, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": a, "fromS": 0, "toS": total} for a in SKIDS] + [{"anchor": "console-wall", "fromS": 5.0, "toS": total}, {"anchor": "clamp-1-wall", "fromS": 33.0, "toS": total}, {"anchor": "clamp-2-wall", "fromS": 37.0, "toS": total}],
            "phases": phases, "events": events, "tracks": []}


WARM = [{"t": 0, "v": 0}, {"t": 60, "v": 0}, {"t": 600, "v": 1}, {"t": 1800, "v": 1}]
CLIPS = [
    {"id": "lift", "title": T("Lift the pallet", "Palette anheben"), "description": T("The forks enter under the deck, take the load after one second and raise the pallet 0.3 m in three seconds.", "Die Gabeln fahren unter das Deck, übernehmen nach einer Sekunde die Last und heben die Palette in drei Sekunden um 0,3 m."),
     "durationS": 5.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 1.0, "pose": "stored", "ease": "smooth"}, {"t": 4.0, "pose": "lifted", "ease": "linear"}, {"t": 5.0, "pose": "lifted", "ease": "linear"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 1.1} for a in SKIDS] + [{"anchor": a, "fromS": 0.9, "toS": 5.0} for a in FORKS],
     "phases": [{"id": "forks-in", "fromS": 0, "toS": 1.0, "title": T("Forks under the deck", "Gabeln unter dem Deck")}, {"id": "raise", "fromS": 1.0, "toS": 4.0, "title": T("Raising", "Anheben")}, {"id": "hold", "fromS": 4.0, "toS": 5.0, "title": T("Holding", "Halten")}],
     "events": [{"t": 0.9, "kind": "contact-on", "title": T("Forks take the deck", "Gabeln fassen das Deck"), "target": "fork-front-right"}, {"t": 1.1, "kind": "contact-off", "title": T("Skids leave the floor", "Kufen verlassen den Boden"), "target": "skid-centre"}],
     "tracks": []},
    install_clip(),
    {"id": "firing", "title": T("Firing up after reinstallation", "Anheizen nach dem Wiederaufbau"), "description": T("The reinstalled flue stands cold; after one minute the boiler is lit, within nine minutes the flue gas reaches 200 degC at the tee and the plume its full flow, and the outer shells settle some twenty kelvin above the air.", "Die wieder aufgebaute Abgasanlage steht kalt; nach einer Minute wird der Kessel angeheizt, innerhalb von neun Minuten erreicht das Abgas 200 °C am T-Stück und die Fahne ihren vollen Strom, und die Außenmäntel pendeln sich rund zwanzig Kelvin über der Luft ein."),
     "durationS": 1800, "fps": 1, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "reinstalled-cold", "ease": "step"}, {"t": 60, "pose": "reinstalled", "ease": "step"}, {"t": 1800, "pose": "reinstalled", "ease": "step"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 1800} for a in SKIDS + WALLS],
     "phases": [{"id": "cold", "fromS": 0, "toS": 60, "title": T("Cold", "Kalt")}, {"id": "heating-up", "fromS": 60, "toS": 600, "title": T("Heating up", "Anheizen")}, {"id": "nominal", "fromS": 600, "toS": 1800, "title": T("Nominal load", "Nennlast")}],
     "events": [{"t": 60, "kind": "ignition", "title": T("Boiler lit", "Kessel angeheizt"), "target": "flue-gas"}, {"t": 600, "kind": "operating", "title": T("Nominal load reached", "Nennlast erreicht"), "target": "flue-gas"}],
     "tracks": [{"target": "operating:flue-gas", "ease": "smooth", "keys": WARM}, {"target": "emitter:plume", "ease": "smooth", "keys": WARM}]},
]

# ---------------------------------------------------------------- thermal
N_TUBES = 5 * (LE + SP) + (LT + SP) + (VB1 + SPB - RLI) + (LA + RB * KNEE + LB + SP) + (CAP_COLLAR + SP)
AREA0 = {
    "shells": TAU * RO * (5 * LE + LT + (VB1 - RO) + LA + RB * KNEE + LB + CAP_COLLAR) + 15 * math.pi * (RO ** 2 - RLO ** 2),
    "liners": TAU * (RLI + RLO) * N_TUBES,
    "rain-cap": 2 * math.pi * CAP_HOOD_R * math.hypot(CAP_HOOD_R, CAP_HOOD1 - CAP_HOOD0) + 2 * math.pi * (RO + 0.08) * 0.047 + 6 * 0.033 * 0.121,
    "fittings": 8 * TAU * RBAND * BAND_W * 2 + 2 * (0.285 * 0.26 * 2 + 4 * abs(area2(ARM))) / 2 + 2 * 0.12 + 6 * TAU * ROD_R * 0.35,
    "timber": 2 * (7 * 1.2 * 0.144 + 3 * 1.0 * 0.167 + 9 * 0.49 * 0.078 + 3 * 1.2 * 0.122) + 3 * 2 * (0.7 * 0.36),
}


def layer(lid, en, de, kind, material, t, k, rho, cp, src="authored-estimate", ref="flue-catalogues"):
    """🥞️ One layer of a thermal region."""
    return {"id": lid, "title": T(en, de), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": float(f"{t / k:.4g}"), "heatCapacityJM2K": round(t * rho * cp, 1), "source": src, "reference": ref}


def thermal_model(areas):
    """🌡️ The thermal model: gas-heated liners and shells behind their insulation, the single-wall rain cap, passive fittings and timber, and the plume at the mouth."""
    rows = [{"v": 0.3, "supplyTempC": 120.0, "returnTempC": 95.0}, {"v": 1, "supplyTempC": 200.0, "returnTempC": 170.0}]
    wool = layer("wool", "Mineral wool 29 mm", "Mineralwolle 29 mm", "insulation", WOOL, 0.029, 0.06, RHO_WOOL, 840, ref="incropera-2018")
    sheet = layer("sheet", "Outer shell 1.4301, 0.5 mm", "Außenmantel 1.4301, 0,5 mm", "metal", SHELL, TS, 15, RHO_SS, 500, "literature", "en-10088-2")
    inner = layer("liner", "Liner 1.4404, 0.5 mm", "Innenrohr 1.4404, 0,5 mm", "metal", LINER, 0.0005, 15, 8000.0, 500, "literature", "en-10088-2")
    hood = layer("hood", "Hood and mouth cone 1.4301, 0.6 mm", "Haube und Mündungskonus 1.4301, 0,6 mm", "metal", SHELL, 0.0006, 15, RHO_SS, 500, "literature", "en-10088-2")
    steel = layer("steel", "Stainless flat and sheet, 3 mm", "Edelstahlflach und -blech, 3 mm", "metal", BANDM, 0.003, 15, RHO_SS, 500, "literature", "en-10088-2")
    board = layer("board", "Softwood board 22 mm", "Nadelholzbrett 22 mm", "timber", TIMBER, BOARD_T, 0.13, RHO_TIMBER, 1600, "literature", "en-338")

    def region(rid, en, de, material, lc, geometry, layers, extra, ref):
        return {"id": rid, "title": T(en, de), "kind": "surface", "model": extra.pop("model"), "material": material, "areaM2": round(areas.get(rid, AREA0[rid]), 3), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.4,
                "layers": layers, "heatCapacityJM2K": round(sum(l["heatCapacityJM2K"] for l in layers), 1), "source": "authored-estimate", "reference": ref, **extra}

    regions = [
        region("shells", "Outer shells of pipes, tee, bend and cap collar behind 29 mm of mineral wool", "Außenmäntel von Rohren, T-Stück, Bogen und Haubenkragen hinter 29 mm Mineralwolle", SHELL, 0.21, "cylinder", [wool, sheet],
               {"model": "hydronic", "hydronic": {"key": "flue-gas", "rows": rows, "flowPosition": 0.5, "filmM2KW": 0.03}, "ratedPowerW": 0, "ratedPowerBasis": "passive"}, "en-13384-1"),
        region("liners", "Liners and spigots in the flue gas", "Innenrohre und Einsteckenden im Abgas", LINER, 0.15, "cylinder", [inner],
               {"model": "hydronic", "hydronic": {"key": "flue-gas", "rows": rows, "flowPosition": 0.5, "filmM2KW": 0.03}, "ratedPowerW": 0, "ratedPowerBasis": "passive"}, "en-13384-1"),
        region("rain-cap", "Single-wall mouth cone, straps and hood of the rain cap in the leaving gas", "Einwandiger Mündungskonus, Stege und Haube der Regenhaube im austretenden Abgas", SHELL, 0.3, "horizontal-plate-up", [hood],
               {"model": "hydronic", "hydronic": {"key": "flue-gas", "rows": rows, "flowPosition": 1.0, "filmM2KW": 0.08}}, "en-13384-1"),
        region("fittings", "Locking bands, wall clamps, console and the rods of the yoke frames", "Klemmbänder, Wandhalter, Konsole und die Stangen der Jochrahmen", BANDM, 0.2, "cylinder", [steel], {"model": "passive"}, "flue-catalogues"),
        region("timber", "Softwood of the pallet and the yoke frames", "Nadelholz der Palette und der Jochrahmen", TIMBER, 1.0, "horizontal-plate-up", [board], {"model": "passive"}, "en-338"),
    ]
    return {
        "environment": {"airTempC": 8, "meanRadiantTempC": 8, "relativeHumidity": 0.7, "windMS": 1.0, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [],
        "operating": [{"id": "flue-gas", "title": T("Flue gas of the connected appliance", "Abgas des angeschlossenen Wärmeerzeugers"), "levels": [{"v": 0, "title": T("Off, drained of gas", "Aus, ohne Abgas")}, {"v": 0.3, "title": T("Part load (120 degC)", "Teillast (120 °C)")}, {"v": 1, "title": T("Nominal load of a 15 kW log boiler (200 degC)", "Nennlast eines 15-kW-Scheitholzkessels (200 °C)")}]}],
        "regions": regions,
        "emitters": [{"id": "plume", "kind": "flue", "title": T("Warm, moist flue gas leaving under the hood of the rain cap", "Warmes, feuchtes Abgas, das unter der Haube der Regenhaube austritt"), "anchor": "flue-mouth", "directionDeg": 90, "diameterM": 0.15, "operatingKey": "flue-gas", "volumeFlowM3S": 0.015, "temperatureRiseK": 160, "vapourKgPerKg": 0.06, "source": "authored-estimate", "reference": "en-13384-1"}],
        "assumptions": [
            T("The flue is a fed pipe and states 0 W passive: the heat is the fuel input of the appliance, not of the chimney. Reinstalled, 12 g/s of flue gas (0.015 m3/s at the mouth) enter the tee at 200 degC and leave at about 170 degC; the gas stream is the circuit of the `hydronic` model, so liners follow the gas behind a film of 0.03 m2K/W and the outer shells sit behind 29 mm of mineral wool (0.06 W/(m K) at the mean wool temperature), which leaves them about twenty kelvin above the 8 degC air in a 1 m/s breeze.", "Die Abgasanlage ist ein durchströmtes Rohr und nennt 0 W passiv: die Wärme ist die Brennstoffleistung des Wärmeerzeugers, nicht des Schornsteins. Eingebaut treten 12 g/s Abgas (0,015 m3/s an der Mündung) mit 200 °C in das T-Stück ein und verlassen es mit etwa 170 °C; der Gasstrom ist der Kreis des Modells `hydronic`, die Innenrohre folgen also dem Gas hinter einem Film von 0,03 m2K/W, und die Außenmäntel liegen hinter 29 mm Mineralwolle (0,06 W/(m K) bei mittlerer Wolltemperatur), was sie bei 1 m/s Wind rund zwanzig Kelvin über der 8 °C kalten Luft lässt."),
            T("Used surfaces differ from new ones: the sooted gas side of the liners emits 0.85 instead of about 0.2 for bright stainless steel, the weathered outer shells 0.28 and their heat-tinted zones beside the joints 0.45; greyed softwood absorbs 0.65 of the sun. Areas are the outer surfaces of the 1:50 model that the air reaches; the liners count with both faces of their open bores when stored.", "Gebrauchte Oberflächen unterscheiden sich von neuen: die berußte Abgasseite der Innenrohre strahlt 0,85 statt etwa 0,2 für blanken Edelstahl, die bewitterten Außenmäntel 0,28 und ihre Anlauffarben-Zonen neben den Stößen 0,45; vergrautes Nadelholz absorbiert 0,65 der Sonne. Flächen sind die von der Luft erreichten Außenflächen des Modells 1:50; die Innenrohre zählen gelagert mit beiden Seiten ihrer offenen Bohrungen."),
        ],
    }


# ---------------------------------------------------------------- volumes


TH = {100: 0.0, 200: 0.002}


def marker(mid, b, at, s, kind, material=SHELL):
    """📍️ A joint or mass mark of the structure list."""
    f = FEATURE[s]
    r = min(0.6 * f, 0.015) if s < 500 else 0.6 * f
    return {"id": mid, "kind": "ellipsoid", "bone": b, "material": material, "role": "detail", "tone": 0.2 if kind == "mass" else 0.25, "radii": [r6(r)] * 3, "transform": {"translation": [r6(c) for c in at]}, "member": b, "part": kind}


def thermal_list(plist, s):
    """🌡️ The thermal list: references to the body solids of every region (the shell and its wool as the two layers at 1:50); where the body merges an element into one wall or one bar, the wall stands here as its own outer shell and gas-side liner, so each region keeps its faces; and the outlet patch of the plume."""
    out = []
    for p in plist:
        if not p.region or p.flags.get("texture"):
            continue
        if s == 500 and p.kind == "tube" and p.region == "shells":
            g = p.geo
            axis, origin = ([1.0, 0.0, 0.0], [0.0, 0.0, 0.0]) if g.get("axis", "u") == "u" else ([0.0, 1.0, 0.0], [r6(g.get("cu", 0.0)), 0.0, r6(g.get("cw", 0.0))])
            out.append({"id": f"th-{p.id}", "of": p.id, "region": "shells"})
            out.append({"id": f"th-{p.id}-gas-side", "kind": "revolve", "bone": p.bone, "material": LINER, "role": "body", "tone": TONE["liner"], "profile": pts([(g["a0"], RLO), (g["a1"], RLO)]), "axis": axis, "origin": origin, "region": "liners"})
            continue
        if s > 50 and p.kind == "tube" and p.region == "shells":
            g = p.geo
            axis, origin = ([1.0, 0.0, 0.0], [0.0, 0.0, 0.0]) if g.get("axis", "u") == "u" else ([0.0, 1.0, 0.0], [r6(g.get("cu", 0.0)), 0.0, r6(g.get("cw", 0.0))])
            a0 = max(g["a0"], VB0) if g.get("axis", "u") == "v" else g["a0"]
            a1 = g["a1"]
            rf = RLO + TH[s]
            shell = [(a0, rf), (a0, RO), (a1, RO), (a1, rf), (a1 - TS, rf), (a1 - TS, RSI), (a0 + TS, RSI), (a0 + TS, rf), (a0, rf)]
            lo = RLO
            for name, region, material, loop, tone in (("", "shells", SHELL, shell, TONE["shell"]), ("-gas-side", "liners", LINER, [(a0, RLI), (a1, RLI), (a1, lo), (a0, lo), (a0, RLI)], TONE["liner"])):
                out.append({"id": f"th-{p.id}{name}", "kind": "revolve", "bone": p.bone, "material": material, "role": "body", "tone": tone, "profile": pts(loop), "axis": axis, "origin": origin, "region": region})
            continue
        t = {"id": f"th-{p.id}", "of": p.id, "region": p.region}
        if p.layer and s == 50:
            t["layer"] = p.layer
        out.append(t)
    f = FEATURE[s]
    out.append({"id": "th-plume", "kind": "revolve", "bone": "cap", "material": SHELL, "role": "detail", "tone": 0.2, "profile": pts([(CAP_CONE if s < 200 else 0.2, 0.06), (max(CAP_CONE if s < 200 else 0.2, 0.245 - f) + f, 0.06)]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0], "region": "rain-cap", "tags": ["emitter", "plume"]})
    return out


def structure_list(plist, s):
    """🏗️ The structure list: pallet and frames, every element as its shell tube, joint marks at the spigots and mass marks at the centres of mass."""
    out = [{"id": f"st-{p.id}", "of": p.id, "member": p.bone, "part": "member"} for p in plist if p.st]
    v = 0.09 if s < 500 else 0.0
    for b in PIPES + ["tee", "cap"]:
        out.append(marker(f"joint-{b}", b, (0.0 if s < 500 else 0.05, v, 0.0), s, "joint"))
    out.append(marker("joint-bend", "bend", (0.0 if s < 500 else 0.04, v, 0.0), s, "joint"))
    for b, (m, c) in MASS.items():
        if b in ("pallet", "frames", "console") or b.startswith("clamp"):
            continue
        out.append(marker(f"mass-{b}", b, (min(max(c[0], 0.03), 0.9) if b != "bend-out" else 0.04, v, 0.0), s, "mass"))
    out.append(marker("mass-pallet", "pallet", (0.6, {200: 0.114, 500: 0.07}.get(s, 0.133), 0.0), s, "mass", TIMBER))
    out.append(marker("mass-frames", "frames", (X_YOKE[1], 0.429, -0.27 if s < 500 else -0.15), s, "mass", TIMBER))
    out.append(marker("mass-console", "console", (0.0, 0.03, 0.09) if s < 500 else (0.0, -0.03, 0.0), s, "mass"))
    for k in (1, 2):
        out.append(marker(f"mass-clamp-{k}", f"clamp-{k}", (-WALL + (0.004 if s == 50 else 0.0075 if s == 100 else 0.02), 0.02, 0.0), s, "mass", BANDM))
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature: every double-wall element is hollow and layered as built, a 0.5 mm outer shell with its two end rings (one revolved wall), the mineral-wool fill, and the 0.5 mm liner with its crimped spigot standing 60 mm out of the lower end; a locking band of 30 x 8 mm with its toggle clasp sits on each socket end. The tee carries a branch of the same diameter with shell, wool, liner and a 40 mm spigot, joined to the run by two saddle cheeks; the 45 degree bend is a socket leg, a knee swept in two halves per layer and a spigot leg on its own bone; the rain cap has an insulated collar, a mouth cone, three straps and a conical hood. Console: 3 mm plate and arms (declared sheets), socket stub and drain. Pallet: seven deck boards, three cross boards, nine blocks, three skids; three yoke frames of notched timbers with M12 rods.", "Körper für das Merkmal von 7,5 mm: jedes doppelwandige Element ist hohl und geschichtet wie gebaut, ein 0,5-mm-Außenmantel mit seinen zwei Stirnringen (eine rotierte Wand), die Mineralwollefüllung und das 0,5-mm-Innenrohr mit gesicktem Einsteckende, das 60 mm aus dem unteren Ende ragt; ein Klemmband 30 x 8 mm mit Spannverschluss sitzt auf jedem Muffenende. Das T-Stück trägt einen Abzweig gleichen Durchmessers mit Mantel, Wolle, Innenrohr und 40 mm Einsteckende, über zwei Sattelwangen an den Durchgang geschlossen; der 45-Grad-Bogen ist ein Muffenschenkel, ein in zwei Hälften je Schicht gezogenes Knie und ein Einsteckschenkel auf eigenem Knochen; die Regenhaube hat einen gedämmten Kragen, einen Mündungskonus, drei Stege und eine Kegelhaube. Konsole: 3-mm-Platte und -Ausleger (deklarierte Bleche), Muffenstutzen und Ablauf. Palette: sieben Deckbretter, drei Querbretter, neun Klötze, drei Kufen; drei Jochrahmen aus ausgeklinkten Hölzern mit M12-Stangen."),
        T("Deviations from the reference, stated: locking bands, wall-clamp rings, stand-off bars and wall plates are drawn 8 mm thick and the cap straps 25 x 8 mm (real 1.5 to 3 mm flat steel), so that they exist at the 7.5 mm feature; their masses are the real ones. The liner of the tee is not cut open at the saddle. Heat tint beside every joint, the longitudinal weld seams, two label ghosts and the tint ring on the hood are texture solids 0.4 mm proud of the shell.", "Abweichungen von der Referenz, ausdrücklich: Klemmbänder, Ringe, Abstandsstege und Wandplatten der Wandhalter sind 8 mm dick und die Haubenstege 25 x 8 mm gezeichnet (wirklich 1,5 bis 3 mm Flachstahl), damit sie beim Merkmal von 7,5 mm bestehen; ihre Massen sind die wirklichen. Das Innenrohr des T-Stücks ist am Sattel nicht aufgeschnitten. Anlauffarben neben jedem Stoß, die Längsschweißnähte, zwei Etikettenreste und der Anlaufring auf der Haube sind Texturkörper, 0,4 mm über dem Mantel."),
        T("Thermal: references to the body solids; shell and wool are the two nested layers of the region `shells`, the liners their own region, an outlet disc under the hood is tagged for the plume. Structure: shells, console, clamps, timbers and rods as members, joint marks at the spigot ends, mass marks in the walls at the centres of mass.", "Thermik: Verweise auf die Körper; Mantel und Wolle sind die zwei geschachtelten Schichten der Region `shells`, die Innenrohre eine eigene Region, eine Auslassscheibe unter der Haube ist für die Fahne markiert. Tragwerk: Mäntel, Konsole, Halter, Hölzer und Stangen als Stäbe, Gelenkmarken an den Einsteckenden, Massemarken in den Wänden an den Schwerpunkten."),
    ],
    100: [
        T("Body for the 15 mm feature: each element is one hollow wall of 30 mm (shell, wool and liner merged) with its spigot as a thin tube; locking bands stay as slender hoops at their 30 x 8 mm section. The knee of the bend is one swept wall in two halves, the cap keeps cone, hood and three straps of 25 x 15 mm; the console keeps plate and arms as sheets and a 30 mm stub; clamp rings, plates and bars are 15 mm thick. The pallet keeps its boards, drawn 97 mm wide so that the gaps of 53 mm print to 1:150, over blocks and skids; the yoke notches have six facets, the rods are slender.", "Körper für das Merkmal von 15 mm: jedes Element ist eine hohle Wand von 30 mm (Mantel, Wolle und Innenrohr verschmolzen) mit dem Einsteckende als dünnem Rohr; die Klemmbänder bleiben schlanke Reifen in ihrem Querschnitt 30 x 8 mm. Das Knie des Bogens ist eine gezogene Wand in zwei Hälften, die Haube behält Konus, Kegel und drei Stege von 25 x 15 mm; die Konsole behält Platte und Ausleger als Bleche und einen Stutzen von 30 mm; Ringe, Platten und Stege der Halter sind 15 mm dick. Die Palette behält ihre Bretter, 97 mm breit gezeichnet, damit die Fugen von 53 mm bis 1:150 drucken, über Klötzen und Kufen; die Jochausklinkungen haben sechs Facetten, die Stangen sind schlank."),
        T("Thermal: every merged wall stands as its own 0.5 mm outer shell with end rings and its 0.5 mm liner, so each region keeps its faces. Structure follows the body; marks of 18 mm in the walls.", "Thermik: jede verschmolzene Wand steht als eigener 0,5-mm-Außenmantel mit Stirnringen und eigenes 0,5-mm-Innenrohr, so behält jede Region ihre Flächen. Das Tragwerk folgt dem Körper; Marken von 18 mm in den Wänden."),
    ],
    200: [
        T("Body for the 30 mm feature: each element is one hollow 30 mm wall with its 60 mm spigot as a thin tube, no bands; the tee keeps branch and cheeks, the bend its three pieces; the rain cap is collar, a 35 mm neck for cone and straps, and a solid cone for the hood; console plate and arms are 30 mm thick, each clamp a 30 mm ring with one block for bars and plate. Pallet: the deck typified as three planks with two of the six real gaps, joined by three cross boards (planks and cross boards 30 mm thick, real 22 mm) on three 100 mm runners; yoke notches with four facets, slender rods.", "Körper für das Merkmal von 30 mm: jedes Element ist eine hohle Wand von 30 mm mit seinem 60-mm-Einsteckende als dünnem Rohr, keine Bänder; das T-Stück behält Abzweig und Wangen, der Bogen seine drei Stücke; die Regenhaube ist Kragen, ein Hals von 35 mm für Konus und Stege und ein Vollkegel für die Haube; Platte und Ausleger der Konsole sind 30 mm dick, jeder Halter ein Ring von 30 mm mit einem Block für Stege und Platte. Palette: das Deck zu drei Bohlen mit zwei der sechs wirklichen Fugen typisiert, verbunden durch drei Querbretter (Bohlen und Querbretter 30 mm dick, wirklich 22 mm) auf drei Kufen von 100 mm; Jochausklinkungen mit vier Facetten, schlanke Stangen."),
        T("Thermal and structure as at 1:100, marks of 24 mm.", "Thermik und Tragwerk wie bei 1:100, Marken von 24 mm."),
    ],
    500: [
        T("Body for the 75 mm feature. Widening, stated: at 1:500 a pipe is 0.42 mm thick on paper and its 30 mm wall 0.06 mm, which does not print; every element is therefore a solid round bar of its true 210 mm diameter and full length, the tee a bar with a solid branch, the bend two bars and a solid knee, the rain cap one mushroom of collar and hood (the hood rim thickened to 45 mm). The console is one wedge 260 mm wide, each wall clamp one block 75 x 75 x 200 mm for its bracket (the ring merges into the pipe), the yoke timbers are plain bars widened from 60 to 80 mm that the pipes pass through, the pallet is one slab; the M12 rods stay slender. Locking bands are left out.", "Körper für das Merkmal von 75 mm. Verbreiterung, ausdrücklich: bei 1:500 ist ein Rohr auf dem Papier 0,42 mm dick und seine 30-mm-Wand 0,06 mm, was nicht druckt; jedes Element ist deshalb ein voller Rundstab seines wahren Durchmessers von 210 mm und voller Länge, das T-Stück ein Stab mit vollem Abzweig, der Bogen zwei Stäbe und ein volles Knie, die Regenhaube ein Pilz aus Kragen und Haube (der Haubenrand auf 45 mm verdickt). Die Konsole ist ein 260 mm breiter Keil, jeder Wandhalter ein Block 75 x 75 x 200 mm für seine Halterung (der Ring geht im Rohr auf), die Jochhölzer sind glatte, von 60 auf 80 mm verbreiterte Balken, durch die die Rohre laufen, die Palette ist eine Platte; die M12-Stangen bleiben schlank. Die Klemmbänder entfallen."),
        T("Thermal: the bars count for the shells, and a gas column of the liner diameter inside every bar stands for the liners, so both regions keep their areas. Structure: the bars as members, marks of 90 mm on the axes.", "Thermik: die Stäbe zählen für die Mäntel, und eine Gassäule vom Durchmesser des Innenrohrs in jedem Stab steht für die Innenrohre, so behalten beide Regionen ihre Flächen. Tragwerk: die Stäbe als Glieder, Marken von 90 mm auf den Achsen."),
    ],
}


def volume(s):
    """🧊️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.2, "texture": None, "glazing": None, "ground": 0.25},
        200: {"body": 0.2, "detail": 0.2, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.18, "detail": 0.18, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REP_DECISIONS = {
    50: {
        "silhouette": T("The dismantled flue as the dealer stores it: two layers of three round sections in notched yoke frames on a 1.2 x 1.0 m pallet, the tee with its branch standing up at the left of the upper layer, console, bend and rain cap in a row beside the stack. End-on the front elevation shows six double rings, bore inside wall; from the side the spigots stand out of the shells at the back and the locking bands ring the socket ends at the front. Every part is drawn as the solid it is, so the pipes turned upright at the wall read right in all three views.", "Die abgebaute Abgasanlage, wie der Händler sie lagert: zwei Lagen von je drei runden Querschnitten in ausgeklinkten Jochrahmen auf einer Palette von 1,2 x 1,0 m, das T-Stück mit aufragendem Abzweig links in der oberen Lage, Konsole, Bogen und Regenhaube in einer Reihe neben dem Stapel. Stirnseitig zeigt die Vorderansicht sechs Doppelringe, Bohrung in Wand; von der Seite ragen hinten die Einsteckenden aus den Mänteln, und vorn umfassen die Klemmbänder die Muffenenden. Jedes Teil ist als der Körper gezeichnet, der es ist, so dass die an der Wand aufgerichteten Rohre in allen drei Ansichten stimmen."),
        "retained": T("Shell and liner of every element with spigot, locking bands with clasps, tee branch with cheeks and spigot, bend with knee, cap with cone, straps and hood, console with plate, arms, stub and drain, both wall clamps, yoke timbers with their notches, rods, deck boards, cross boards, blocks and skids; heat tint beside the joints, weld seams, two label ghosts.", "Mantel und Innenrohr jedes Elements mit Einsteckende, Klemmbänder mit Verschlüssen, T-Abzweig mit Wangen und Einsteckende, Bogen mit Knie, Haube mit Konus, Stegen und Kegel, Konsole mit Platte, Auslegern, Stutzen und Ablauf, beide Wandhalter, Jochhölzer mit Ausklinkungen, Stangen, Deckbretter, Querbretter, Klötze und Kufen; Anlauffarben neben den Stößen, Schweißnähte, zwei Etikettenreste."),
        "merged": T("The two end rings of a shell into the shell outline; the rolled bead of the socket into the band.", "Die zwei Stirnringe eines Mantels in den Mantelumriss; die Sicke der Muffe in das Band."),
        "omitted": T("The mineral wool, which no view sees behind the end rings; rivets, nuts and washers of the rods, nails of the pallet.", "Die Mineralwolle, die hinter den Stirnringen keine Ansicht sieht; Niete, Muttern und Scheiben der Stangen, Nägel der Palette."),
        "thinElements": T("Liners of 0.5 mm and console sheets of 3 mm are carried by the 0.18 and 0.25 mm pens; heat tint, seams and label ghosts are 0.1 mm texture strokes.", "Innenrohre von 0,5 mm und Konsolenbleche von 3 mm werden vom Stift mit 0,18 und 0,25 mm getragen; Anlauffarben, Nähte und Etikettenreste sind Texturstriche von 0,1 mm."),
        "hatching": T("None; the heat tint is a tone band, not a hatch.", "Keine; die Anlauffarbe ist ein Tonband, keine Schraffur."),
        "styles": T("Body pen 0.25 mm, detail 0.18 mm, texture 0.1 mm, ground 0.35 mm; timber lightest, bright shells light, fittings and bands a step darker, heat tint darker still, sooted liners darkest.", "Körperstift 0,25 mm, Detail 0,18 mm, Textur 0,1 mm, Boden 0,35 mm; Holz am hellsten, blanke Mäntel hell, Formteile und Bänder eine Stufe dunkler, Anlauffarben noch dunkler, berußte Innenrohre am dunkelsten."),
        "overlays": T("Five regions: shells, liners, rain cap, fittings and timber; every drawn body shape names its region.", "Fünf Regionen: Mäntel, Innenrohre, Regenhaube, Formteile und Holz; jede gezeichnete Körperform nennt ihre Region."),
    },
    100: {
        "silhouette": T("The same stack generalised for 1:100: six thick rings end-on, spigots and bands still read from the side.", "Derselbe Stapel für 1:100 verallgemeinert: sechs dicke Ringe stirnseitig, Einsteckenden und Bänder von der Seite noch lesbar."),
        "retained": T("One wall per element with spigot and band, tee branch, bend, cap with cone, straps and hood, console, clamps, yokes, rods, pallet with blocks and skids.", "Eine Wand je Element mit Einsteckende und Band, T-Abzweig, Bogen, Haube mit Konus, Stegen und Kegel, Konsole, Halter, Joche, Stangen, Palette mit Klötzen und Kufen."),
        "merged": T("Shell, wool and liner into one wall.", "Mantel, Wolle und Innenrohr zu einer Wand."),
        "omitted": T("Clasps, drain, heat tint, seams, label ghosts.", "Verschlüsse, Ablauf, Anlauffarben, Nähte, Etikettenreste."),
        "thinElements": T("Spigots, bands and rods at true size through the 0.2 mm pen.", "Einsteckenden, Bänder und Stangen in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body and detail pen 0.2 mm, ground 0.25 mm.", "Körper- und Detailstift 0,2 mm, Boden 0,25 mm."),
        "overlays": T("The same five regions as at 1:50.", "Dieselben fünf Regionen wie bei 1:50."),
    },
    200: {
        "silhouette": T("Six rings in two rows between yoke bars on a three-plank deck with three runners, the branch of the tee, the leaning bend and the mushroom of the cap beside them.", "Sechs Ringe in zwei Reihen zwischen Jochbalken auf einem Deck aus drei Bohlen mit drei Kufen, daneben der Abzweig des T-Stücks, der geneigte Bogen und der Pilz der Haube."),
        "retained": T("One wall per element at its full metre, tee branch, bend, cap as collar, neck and hood, console, clamps, yokes, rods, pallet.", "Eine Wand je Element in ihrem vollen Meter, T-Abzweig, Bogen, Haube als Kragen, Hals und Kegel, Konsole, Halter, Joche, Stangen, Palette."),
        "merged": T("Shell, wool and liner into one wall, cone and straps into a neck, bars and plate of a clamp into one block, blocks and skids into runners.", "Mantel, Wolle und Innenrohr zu einer Wand, Konus und Stege zu einem Hals, Stege und Platte eines Halters zu einem Block, Klötze und Kufen zu Kufen."),
        "omitted": T("Locking bands and all detail.", "Klemmbänder und alle Details."),
        "thinElements": T("The rods at their true 12 mm through the 0.2 mm pen.", "Die Stangen in ihren wahren 12 mm über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body and detail pen 0.2 mm, ground 0.25 mm.", "Körper- und Detailstift 0,2 mm, Boden 0,25 mm."),
        "overlays": T("The same five regions.", "Dieselben fünf Regionen."),
    },
    500: {
        "silhouette": T("A low slab with two rows of three filled dots end-on and six bars from the side, the tee's branch as a stub on top, a wedge, a leaning stub and a mushroom beside them. The pipes are filled at their true 210 mm, because their 30 mm walls would be 0.06 mm on paper; yoke bars are widened from 60 to 80 mm.", "Eine niedrige Platte mit zwei Reihen von je drei gefüllten Punkten stirnseitig und sechs Stäben von der Seite, der Abzweig des T-Stücks als Stummel obenauf, daneben ein Keil, ein geneigter Stummel und ein Pilz. Die Rohre sind in ihren wahren 210 mm gefüllt, weil ihre 30-mm-Wände auf dem Papier 0,06 mm wären; die Jochbalken sind von 60 auf 80 mm verbreitert."),
        "retained": T("Six bars, branch, bend, cap, console wedge, two clamp blocks, yoke bars, rods, pallet slab.", "Sechs Stäbe, Abzweig, Bogen, Haube, Konsolenkeil, zwei Halterblöcke, Jochbalken, Stangen, Palettenplatte."),
        "merged": T("Each element with its bore into a bar, collar and hood into one mushroom, the console into a wedge, the pallet into a slab.", "Jedes Element samt Bohrung zu einem Stab, Kragen und Haube zu einem Pilz, die Konsole zu einem Keil, die Palette zu einer Platte."),
        "omitted": T("Bores, bands, spigots as separate parts, notches, blocks.", "Bohrungen, Bänder, Einsteckenden als eigene Teile, Ausklinkungen, Klötze."),
        "thinElements": T("The rods at their true 12 mm through a 0.18 mm pen; every other shape is at least 75 mm thick.", "Die Stangen in ihren wahren 12 mm über einen 0,18-mm-Stift; jede andere Form ist mindestens 75 mm dick."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body and detail pen 0.18 mm, ground 0.25 mm.", "Körper- und Detailstift 0,18 mm, Boden 0,25 mm."),
        "overlays": T("The same five regions; the liners have no drawn shape at this scale.", "Dieselben fünf Regionen; die Innenrohre haben in diesem Maßstab keine gezeichnete Form."),
    },
}
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}


def representation(s):
    """🗺️ One authored representation: the same solid-placed shapes in elevation, front and plan, each view painted farthest first by the rest-pose nearness of the part."""
    plist = [p for p in parts(s) if p.draw]
    fr = frames({})
    geometry = {}
    for view, near in NEARNESS.items():
        def key(k):
            q = [near(world(fr, plist[k].bone, x)) for x in plist[k].points()]
            return (round(max(q) + (0.002 if plist[k].flags.get("texture") else 0.0) + (0.001 if plist[k].role == "detail" else 0.0), 4), k)
        shapes = []
        for rank, k in enumerate(sorted(range(len(plist)), key=key)):
            shapes += plist[k].shapes(2.0 + rank * 0.01)
        geometry[view] = shapes
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": [], "geometry": geometry, "decisions": REP_DECISIONS[s]}


# ---------------------------------------------------------------- rig masses and sections
A_TUBE = TAU * ((RO + RSI) / 2 * TS + (RLI + RLO) / 2 * 0.0005)
I_TUBE = math.pi * (((RO + RSI) / 2) ** 3 * TS + ((RLI + RLO) / 2) ** 3 * 0.0005)


def finish_rig():
    """🦴️ Masses and sections into the rig."""
    by = {b["id"]: b for b in RIG_BONES}
    for bid, (m, c) in MASS.items():
        timber = bid in ("pallet", "frames")
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "uniform" if bid in PIPES or timber else "point", "source": "authored-estimate", "reference": "en-338" if timber else "flue-catalogues"}
    for bid in PIPES + ["tee", "bend", "bend-out", "cap"]:
        by[bid]["section"] = {"areaM2": float(f"{A_TUBE:.4e}"), "secondMomentM4": float(f"{I_TUBE:.4e}"), "extremeFibreM": RO, "material": SHELL, "title": T("Two concentric stainless tubes: shell 210 x 0.5 mm and liner 151 x 0.5 mm", "Zwei konzentrische Edelstahlrohre: Mantel 210 x 0,5 mm und Innenrohr 151 x 0,5 mm")}
    by["pallet"]["section"] = {"areaM2": 0.0154, "secondMomentM4": 2.6e-05, "extremeFibreM": 0.072, "material": TIMBER, "title": T("Seven deck boards 100 x 22 mm over three skids, along the pallet", "Sieben Deckbretter 100 x 22 mm über drei Kufen, in Palettenlängsrichtung")}
    by["frames"]["section"] = {"areaM2": 0.006, "secondMomentM4": 5.0e-06, "extremeFibreM": 0.05, "material": TIMBER, "title": T("Yoke timber 60 x 100 mm, net of the notches", "Jochholz 60 x 100 mm, netto der Ausklinkungen")}


STRUCTURE = {
    "gravityMS2": G, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T(f"No support is permanent: each pose names its contacts. Stored, the pallet stands on its three skids (contacts, friction 0.5) and carries {M_FLUE:.0f} kg of flue parts in the yoke frames; lifted, four points of the two fork tines under the deck are pins; reinstalled, the console anchored to the wall is a pin that takes the whole weight of the stack and the two wall clamps are rollers that only hold it against the wall, as wall clamps of a system chimney do.", f"Kein Auflager ist dauerhaft: jede Pose nennt ihre Kontakte. Gelagert steht die Palette auf ihren drei Kufen (Kontakte, Reibung 0,5) und trägt {M_FLUE:.0f} kg Abgasteile in den Jochrahmen; gehoben sind vier Punkte der zwei Gabelzinken unter dem Deck Gelenke; eingebaut ist die an der Wand verankerte Konsole ein Gelenk, das das ganze Gewicht des Zugs aufnimmt, und die zwei Wandhalter sind Rollenlager, die ihn nur an der Wand halten, wie es Wandhalter eines Systemschornsteins tun."),
        T(f"The solver treats the asset as one rigid body, so in the reinstalled poses the pallet left on the ground shares the reactions with the wall fixings. The wind of {WIND_N:.0f} N is 0.5 kN/m2 on the projected 0.21 m width with a force coefficient of 0.7; each element is two concentric tubes (A {A_TUBE * 1e4:.2f} cm2, I {I_TUBE * 1e8:.0f} cm4). Masses are sheet areas times thickness times 7900 to 8000 kg/m3, wool at 100 kg/m3, timber at 450 kg/m3.", f"Der Löser behandelt das Asset als einen starren Körper, daher teilt sich in den Einbauposen die am Boden gebliebene Palette die Reaktionen mit den Wandbefestigungen. Der Wind von {WIND_N:.0f} N sind 0,5 kN/m2 auf die projizierte Breite von 0,21 m mit einem Kraftbeiwert von 0,7; jedes Element sind zwei konzentrische Rohre (A {A_TUBE * 1e4:.2f} cm2, I {I_TUBE * 1e8:.0f} cm4). Massen sind Blechflächen mal Dicke mal 7900 bis 8000 kg/m3, Wolle mit 100 kg/m3, Holz mit 450 kg/m3."),
    ],
    "clinical": False,
}
STATEMENT = ("Standards and literature are cited from general knowledge; the documents were not opened for this model.", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")


def build(areas):
    """🏗️ Assembles and writes the document."""
    finish_rig()
    bx, by_, bz = bounds(P50, {})
    asset = {
        "id": "used-stainless-flue-sections",
        "category": "components",
        "title": T("Used Stainless Steel Flue Sections", "Gebrauchte Edelstahl-Schornsteinelemente"),
        "summary": T(
            f"A dismantled double-wall stainless system chimney DN 150/210 as an HVAC reuse dealer offers it: five 1.0 m pipes ({M_PIPE:.1f} kg each), a cleaning tee, a 45 degree bend, a rain cap, a wall console, two wall clamps and eight locking bands, brushed out and stacked in three yoke frames on a 1.2 x 1.0 m pallet, {M_TOTAL:.0f} kg together. The shells carry straw-to-blue heat tint beside every joint, the liners a soot film, and two pipes the grey ghost of a peeled type label. Poses: stored, lifted by the forklift, and reinstalled as a {STACK_TOP:.0f} m wall-mounted flue, cold or firing with a warm plume under the hood.",
            f"Ein abgebauter doppelwandiger Edelstahl-Systemschornstein DN 150/210, wie ihn ein Händler für gebrauchte Haustechnik anbietet: fünf Rohre von 1,0 m (je {M_PIPE:.1f} kg), ein Reinigungs-T-Stück, ein 45-Grad-Bogen, eine Regenhaube, eine Wandkonsole, zwei Wandhalter und acht Klemmbänder, ausgebürstet und in drei Jochrahmen auf einer Palette von 1,2 x 1,0 m gestapelt, zusammen {M_TOTAL:.0f} kg. Die Mäntel tragen neben jedem Stoß strohgelbe bis blaue Anlauffarben, die Innenrohre einen Rußfilm und zwei Rohre den grauen Rest eines abgezogenen Typenschilds. Posen: gelagert, vom Stapler angehoben und als {STACK_TOP:.0f} m hohe Außenwand-Abgasanlage wieder aufgebaut, kalt oder in Betrieb mit warmer Fahne unter der Haube."),
        "tags": [tag(t) for t in TAG_IDS],
        "provenance": {"author": "Semio staffage authors (used and reclaimed completion, row 75)", "method": "handcrafted", "created": "2026-12-24", "references": REFS,
                       "notes": T(
                           f"Double-wall system chimney, liner 150 mm inside in 0.5 mm 1.4404, outer shell 210 mm in 0.5 mm 1.4301, 29 mm of mineral wool; elements 1.0 m long over all with a 60 mm spigot (0.94 m effective), tee 0.5 m with a branch 150 mm proud of the shell, bend with a 210 mm centre-line radius, rain cap 0.34 m high with a 300 mm hood, console plate 285 x 260 x 3 mm on two 300 mm arms 50 mm off the wall. Masses from sheet area, thickness and density: pipe {M_PIPE:.2f} kg, tee {MASS['tee'][0]:.2f} kg, bend {MASS['bend'][0] + MASS['bend-out'][0]:.2f} kg, cap {MASS['cap'][0]:.2f} kg, console {MASS['console'][0]:.2f} kg, pallet {MASS['pallet'][0]:.1f} kg, frames {MASS['frames'][0]:.1f} kg. All dimensions are catalogue-typical values recalled for the type (authored-estimate); one web search of this session gave only result summaries (32.5 mm of insulation and 5 kg for one 1.0 m element of this bore). Traces of use: heat tint beside the joints, sooted liners, two label ghosts, scratched band clasps; drained of condensate and brushed, nothing that stops the flue from being built again. {STATEMENT[0]}",
                           f"Doppelwandiger Systemschornstein, Innenrohr 150 mm licht in 0,5 mm 1.4404, Außenmantel 210 mm in 0,5 mm 1.4301, 29 mm Mineralwolle; Elemente 1,0 m lang über alles mit 60 mm Einsteckende (0,94 m Nutzlänge), T-Stück 0,5 m mit 150 mm über den Mantel ragendem Abzweig, Bogen mit 210 mm Achsradius, Regenhaube 0,34 m hoch mit 300-mm-Kegel, Konsolenplatte 285 x 260 x 3 mm auf zwei Auslegern von 300 mm, 50 mm Wandabstand. Massen aus Blechfläche, Dicke und Dichte: Rohr {M_PIPE:.2f} kg, T-Stück {MASS['tee'][0]:.2f} kg, Bogen {MASS['bend'][0] + MASS['bend-out'][0]:.2f} kg, Haube {MASS['cap'][0]:.2f} kg, Konsole {MASS['console'][0]:.2f} kg, Palette {MASS['pallet'][0]:.1f} kg, Rahmen {MASS['frames'][0]:.1f} kg. Alle Maße sind für den Typ erinnerte katalogtypische Werte (authored-estimate); eine Websuche dieser Sitzung ergab nur Ergebniszusammenfassungen (32,5 mm Dämmung und 5 kg für ein Element von 1,0 m dieser Nennweite). Gebrauchsspuren: Anlauffarben neben den Stößen, berußte Innenrohre, zwei Etikettenreste, zerkratzte Bandverschlüsse; kondensatfrei und ausgebürstet, nichts, was den Wiederaufbau verhindert. {STATEMENT[1]}")},
        "dimensions": {"heightM": round(by_[1], 3), "widthM": round(bx[1] - bx[0], 3), "depthM": round(bz[1] - bz[0], 3), "massKg": round(M_TOTAL, 3)},
        "materials": MATERIALS,
        "rig": {"kind": "mechanical", "root": "pallet", "bones": RIG_BONES},
        "anchors": ANCHORS,
        "representations": {str(s): representation(s) for s in (50, 100, 200, 500)},
        "symbols": [],
        "poses": POSES,
        "clips": CLIPS,
        "thermal": thermal_model(areas),
        "structure": STRUCTURE,
        "volumes": {str(s): volume(s) for s in (50, 100, 200, 500)},
        "presentation": {"defaultPose": "stored", "defaultClip": "install", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] masses { {b: round(m, 3) for b, (m, _) in MASS.items()} } total {M_TOTAL:.2f} flue {M_FLUE:.2f}")
    print(f"[DEBUG] stored bounds x {bx} y {by_} z {bz}")
    print(f"[DEBUG] reinstalled bounds {bounds(P50, INSTALLED)}")
    print(f"[DEBUG] areas {AREA0}")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} body {len(pl)} thermal {len(thermal_list(pl, s))} structure {len(structure_list(pl, s))}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
