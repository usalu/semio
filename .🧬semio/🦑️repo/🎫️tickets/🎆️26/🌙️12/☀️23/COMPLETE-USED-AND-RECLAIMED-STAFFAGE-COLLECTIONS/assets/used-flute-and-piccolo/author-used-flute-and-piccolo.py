"""🎶️ Authoritative generator of the staffage asset `used-flute-and-piccolo`: every hand-chosen number of the used silver-plated concert flute in three joints, the piccolo in two, their two hard cases and the sheet-steel music stand lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-flute-and-piccolo.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the 1:50 outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

Every physical part is defined once in the rest frame of its bone (u along the bone, v its normal, w lateral) and written twice: as a 3D solid of the `volumes` lists and as a 2D shape with a `solid` placement (or a loft shape) of the same geometry; each view then gets its own inner line work (`views`, `hatch`) and paint order.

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



def oval(cx, cy, a, b, n=16):
    """🥚️ A polygon of n points on an ellipse."""
    return [(cx + a * math.cos(TAU * k / n), cy + b * math.sin(TAU * k / n)) for k in range(n)]


class Part:
    """🧩️ One physical part of one scale on one bone: its 3D solid and its 2D shape with the same geometry.

    Kinds (bone-local metres): `box` lo/hi (u, v, w), drawn as a v sweep of its (u, w) rectangle; `pv` an extrusion of a (u, w) profile along v; `pu` an extrusion of a (v, w) profile along u;
    `ru` a revolve about the bone axis u of an open profile (axial, radial) closed through the axis; `rh` a hollow revolve (`loop` the closed wall section, `outer` its outer profile for the drawing and the thermal surface);
    `t3` a round tube along a path of (u, v, w, r), drawn as the same loft shape. `views` limits the drawn shape to some views, `hatch` names a hatch per view, `bias` shifts the paint order per view.
    """

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, pen=None, mass=0.0, com=None, filled=True, views=None, hatch=None, bias=None, member=False):
        self.id, self.bone, self.material, self.kind, self.geo, self.region, self.role, self.tone = pid, bone, material, kind, geo, region, role, tone
        self.flags, self.pen, self.mass, self.filled, self.views, self.hatch, self.bias, self.member = flags or {}, pen, mass, filled, views, hatch or {}, bias or {}, member
        if com is None:
            q = self.points()
            com = tuple(sum(p[i] for p in q) / len(q) for i in range(3))
        self.com = com

    def sections(self):
        """🍥️ The loft sections of a tube."""
        return [{"at": [r6(u), r6(v), r6(w)], "rx": r6(r), "ry": r6(r)} for u, v, w, r in self.geo["path"]]

    def outer(self):
        """🌓️ The outer profile of a revolve, closed through the axis."""
        return self.geo["profile"] if self.kind == "ru" else self.geo["outer"]

    def solid(self, thermal=False):
        """🧊️ The 3D solid of the part (`thermal`: a hollow revolve as its outer body, the bore not counted)."""
        g = self.geo
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            s = {"kind": "box", "size": [r6(h - l) for l, h in zip(lo, hi)], "transform": {"translation": [r6((l + h) / 2) for l, h in zip(lo, hi)]}}
        elif self.kind == "pv":
            s = {"kind": "extrude", "profile": pts([(w, u) for u, w in ccw(g["profile"])]), "plane": "zx", "from": r6(g["v0"]), "to": r6(g["v1"])}
        elif self.kind == "pu":
            s = {"kind": "extrude", "profile": pts(ccw(g["profile"])), "plane": "yz", "from": r6(g["u0"]), "to": r6(g["u1"])}
        elif self.kind == "ru" or (self.kind == "rh" and thermal):
            s = {"kind": "revolve", "profile": pts(self.outer()), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind == "rh":
            s = {"kind": "revolve", "profile": pts(g["loop"]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind == "t3":
            s = {"kind": "loft", "sections": self.sections(), "capStart": True, "capEnd": True}
        else:
            raise ValueError(self.kind)
        out = {"id": ("th-" if thermal else "") + self.id, **s, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out

    def shape(self, z, view):
        """✏️ The 2D shape of the part in one view."""
        g = self.geo
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": self.filled, "tone": self.tone}
        if self.region:
            shape["region"] = self.region
        shape["material"] = self.material
        if view in self.hatch:
            shape["hatch"] = self.hatch[view]
        if self.pen is not None:
            shape["penMm"] = self.pen
        if self.kind == "t3":
            shape.update({"kind": "loft", "sections": self.sections()})
            return shape
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            points, solid = rect(lo[0], hi[0], lo[2], hi[2]), {"kind": "extruded", "sweep": "v", "z0": r6(lo[1]), "z1": r6(hi[1])}
        elif self.kind == "pv":
            points, solid = g["profile"], {"kind": "extruded", "sweep": "v", "z0": r6(g["v0"]), "z1": r6(g["v1"])}
        elif self.kind == "pu":
            points, solid = g["profile"], {"kind": "extruded", "sweep": "u", "z0": r6(g["u0"]), "z1": r6(g["u1"])}
        else:
            o = self.outer()
            points = [(o[0][0], 0.0)] + list(o) + [(o[-1][0], 0.0)]
            solid = {"kind": "revolved", "axisBone": self.bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}
        shape.update({"kind": "poly", "points": pts(points if self.kind in ("ru", "rh") else ccw(points)), "closed": True, "solid": solid})
        return shape

    def points(self):
        """📍️ Sample points of the part in its bone frame, for bounds, centres and paint order."""
        g = self.geo
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            return [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
        if self.kind == "pv":
            return [(a, v, b) for a, b in g["profile"] for v in (g["v0"], g["v1"])]
        if self.kind == "pu":
            return [(u, a, b) for a, b in g["profile"] for u in (g["u0"], g["u1"])]
        if self.kind in ("ru", "rh"):
            return [(a, r * math.cos(t), r * math.sin(t)) for a, r in self.outer() for t in [TAU * k / 16 for k in range(16)]]
        return [(u + d[0] * r, v + d[1] * r, w + d[2] * r) for u, v, w, r in g["path"] for d in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))]


# ---------------------------------------------------------------- reference numbers (report table)
RHO_NS = 8700.0
RHO_STEEL = 7850.0
RT, RI = 0.0099, 0.0090
BODY_L, BODY_TENON, BARREL, R_BARREL, R_SOCKET_IN = 0.338, 0.012, 0.308, 0.0108, 0.0097
HEAD_L, HEAD_TENON, R_CROWN_END, EMB_U = 0.195, 0.025, 0.0088, 0.145
FOOT_L = 0.137
LIP_V = 0.0150
CUPS = [("c", 0.272, 0.0065, 0.0), ("b", 0.246, 0.0085, 0.0), ("a", 0.222, 0.0088, 0.0), ("g1", 0.197, 0.0088, 0.0), ("g2", 0.173, 0.0088, 0.003), ("fs", 0.118, 0.0090, 0.0)]
TRILLS = [("trill-1", 0.150, 0.0050, -0.006), ("trill-2", 0.134, 0.0050, -0.006)]
RH_CUPS = [("f", 0.094, 0.0090), ("e", 0.069, 0.0090), ("d", 0.044, 0.0090)]
FOOT_CUPS = [("e-flat", 0.097, 0.0090, 0.004), ("c-sharp", 0.062, 0.0095, 0.0), ("c", 0.032, 0.0095, 0.0)]
ROD_V, ROD_W, ROD_R = 0.0085, -0.0125, 0.0015
RH_U0 = 0.030
KEY_LIFT = 0.0025
PRESS = round(math.degrees(math.atan(KEY_LIFT / -ROD_W)), 2)
PICC_BODY_L, PICC_HEAD_L, PICC_TENON, PICC_EMB = 0.185, 0.135, 0.015, 0.100
PICC_CUPS = [0.040, 0.058, 0.076, 0.100, 0.118, 0.136]
FC_L, FC_W, FC_TRAY, FC_LID, FC_WALL, FC_BED = 0.400, 0.110, 0.030, 0.020, 0.004, 0.012
PC_L, PC_W, PC_TRAY, PC_LID, PC_WALL, PC_BED = 0.200, 0.075, 0.024, 0.016, 0.003, 0.010
Z0 = 0.21
FC_AT = (-0.55, Z0 - 0.42)
PC_AT = (-0.50, Z0 - 0.62)
FLUTE_AXIS_V = FC_BED + RT + 0.0001
PICC_AXIS_V = 0.0166
BODY_IN_CASE = (0.022, FLUTE_AXIS_V, 0.026)
HEAD_REST, HEAD_JOINED = (0.163, -0.052), (BODY_L, 0.0)
FOOT_REST, FOOT_JOINED = (-0.010, -0.052), (-FOOT_L, 0.0)
PICC_BODY_IN_CASE = (0.008, PICC_AXIS_V, 0.016)
PICC_HEAD_REST, PICC_HEAD_JOINED = (0.032, -0.032), (PICC_BODY_L, 0.0)
LID_OPEN = -100.0
STAND_X = 0.30
STAND_H = 1.16
DESK_TILT = -20.0
DESK_U0, DESK_U1, DESK_HW, DESK_V, DESK_T = -0.12, 0.22, 0.24, 0.007, 0.001
DESK_T_200, DESK_T_500 = 0.030, 0.075
LEDGE_D = 0.045
LEG_HUB, LEG_R, LEG_REACH = 0.30, 0.006, 0.25
LEG_DIRS = [(-1.0, 0.0), (0.5, 0.866025), (0.5, -0.866025)]
MOUTH = (-0.38, 1.50, Z0)
CARRY_Y = 0.75
TP, TW, TC, TL, TS, TD, TN = 0.12, 0.30, 0.82, 0.62, 0.78, 0.70, 0.25
PL, WORN, CASE, PLUSH, STEEL, NICKEL, LABEL = "silver-plate-tarnished", "plating-worn", "leatherette", "plush-lining", "steel-painted", "steel-nickel", "paper-label"
CONTENTS = {"body", "head", "foot", "rh-keys", "picc-body", "picc-head"}
TEX = {"texture": True}


def texture(pid, bone_, material, kind, geo, tone=0.45, views=None, filled=False, role="texture", pen=None):
    """🩹️ A thin surface mark: a texture solid, drawn as a fine outline."""
    return Part(pid, bone_, material, kind, geo, None, role=role, tone=tone, flags=TEX, filled=filled, views=views, pen=pen)


def leg_path(k, r=LEG_R):
    """🦵️ One tripod leg from the hub to its foot on the floor."""
    dv, dw = LEG_DIRS[k]
    return [(LEG_HUB, 0.010 * dv, 0.010 * dw, r), (r, LEG_REACH * dv, LEG_REACH * dw, r)]


def stand_parts(s):
    """🎼️ The sheet-steel music stand at scale 1:s."""
    out = []
    slender = {"slender": True}
    if s == 50:
        out.append(Part("stand-lower-tube", "stand", STEEL, "ru", {"profile": [(0.100, 0.0080), (0.102, 0.0095), (0.720, 0.0095)]}, "stand", tone=TS, flags=slender, mass=0.33, com=(0.41, 0, 0), member=True))
        out.append(Part("stand-upper-tube", "stand", STEEL, "ru", {"profile": [(0.720, 0.0065), (STAND_H - 0.005, 0.0065)]}, "stand", tone=TS, flags=slender, mass=0.16, com=(0.94, 0, 0), member=True))
        out.append(Part("stand-hub", "stand", STEEL, "ru", {"profile": [(0.285, 0.0140), (0.288, 0.0165), (0.312, 0.0165), (0.315, 0.0140)]}, "stand", role="detail", tone=TS, mass=0.05, com=(0.30, 0, 0)))
        out.append(Part("stand-collar", "stand", STEEL, "ru", {"profile": [(0.130, 0.0140), (0.150, 0.0140)]}, "stand", role="detail", tone=TS, mass=0.03, com=(0.14, 0, 0)))
        out.append(Part("stand-clamp", "stand", STEEL, "ru", {"profile": [(0.700, 0.0125), (0.703, 0.0140), (0.727, 0.0140), (0.730, 0.0110)]}, "stand", role="detail", tone=TS, mass=0.05, com=(0.715, 0, 0)))
        out.append(Part("stand-wing-screw", "stand", NICKEL, "box", {"lo": (0.708, -0.032, -0.004), "hi": (0.722, -0.012, 0.004)}, "stand", role="detail", tone=TN, mass=0.01))
        for k in range(3):
            dv, dw = LEG_DIRS[k]
            p = leg_path(k)
            out.append(Part(f"stand-leg-{k + 1}", "stand", STEEL, "t3", {"path": p}, "stand", tone=TS, flags=slender, mass=0.094, member=True))
            t = 0.55
            mid = tuple(p[0][i] + t * (p[1][i] - p[0][i]) for i in range(3))
            out.append(Part(f"stand-strut-{k + 1}", "stand", STEEL, "t3", {"path": [(0.140, 0.012 * dv, 0.012 * dw, 0.003), (*mid, 0.003)]}, "stand", role="detail", tone=TS, flags=slender, mass=0.01))
            out.append(Part(f"stand-foot-{k + 1}", "stand", "rubber", "box", {"lo": (0.0, LEG_REACH * dv - 0.009, LEG_REACH * dw - 0.009), "hi": (0.016, LEG_REACH * dv + 0.009, LEG_REACH * dw + 0.009)}, "stand", role="detail", tone=0.9, mass=0.006))
        out.append(Part("desk-block", "stand-desk", STEEL, "box", {"lo": (-0.016, -0.014, -0.012), "hi": (0.016, DESK_V, 0.012)}, "stand", role="detail", tone=TS, mass=0.06, member=True))
        out.append(Part("desk-sheet", "stand-desk", STEEL, "box", {"lo": (DESK_U0, DESK_V, -DESK_HW), "hi": (DESK_U1, DESK_V + DESK_T, DESK_HW)}, "stand", tone=TD, flags={"sheet": True}, hatch={"front": "sheet"}, mass=1.28, member=True))
        out.append(Part("desk-ledge", "stand-desk", STEEL, "box", {"lo": (DESK_U0, DESK_V + DESK_T, -DESK_HW), "hi": (DESK_U0 + 0.008, DESK_V + DESK_T + LEDGE_D, DESK_HW)}, "stand", tone=TD, mass=0.20))
        out.append(Part("desk-lip", "stand-desk", STEEL, "box", {"lo": (DESK_U0 + 0.008, DESK_V + DESK_T + LEDGE_D - 0.004, -DESK_HW), "hi": (DESK_U0 + 0.020, DESK_V + DESK_T + LEDGE_D, DESK_HW)}, "stand", role="detail", tone=TD, mass=0.05))
        for i, u in enumerate((0.02, 0.14)):
            out.append(texture(f"desk-bead-{i + 1}", "stand-desk", STEEL, "box", {"lo": (u, DESK_V - 0.003, -DESK_HW + 0.02), "hi": (u + 0.006, DESK_V + 0.0002, DESK_HW - 0.02)}, tone=0.9, views={"front"}))
        out.append(texture("desk-wear", "stand-desk", STEEL, "pv", {"profile": [(0.150, 0.150), (0.185, 0.140), (0.215, 0.165), (0.205, 0.215), (0.165, 0.225), (0.140, 0.190)], "v0": DESK_V - 0.003, "v1": DESK_V + DESK_T + 0.0003}, tone=0.9, views={"front"}))
        for i, (u0, u1) in enumerate(((0.335, 0.375), (0.520, 0.585), (0.690, 0.700))):
            out.append(texture(f"stand-chip-{i + 1}", "stand", "steel-bare", "ru", {"profile": [(u0, 0.0097), (u1, 0.0097)]}, tone=0.2, views={"elevation", "front"}))
    elif s == 100:
        out.append(Part("stand-lower-tube", "stand", STEEL, "ru", {"profile": [(0.100, 0.0095), (0.720, 0.0095)]}, "stand", tone=TS, flags=slender, member=True))
        out.append(Part("stand-upper-tube", "stand", STEEL, "ru", {"profile": [(0.720, 0.0065), (STAND_H, 0.0065)]}, "stand", tone=TS, flags=slender, member=True))
        out.append(Part("stand-hub", "stand", STEEL, "ru", {"profile": [(0.285, 0.0165), (0.315, 0.0165)]}, "stand", role="detail", tone=TS))
        for k in range(3):
            out.append(Part(f"stand-leg-{k + 1}", "stand", STEEL, "t3", {"path": leg_path(k)}, "stand", tone=TS, flags=slender, member=True))
        out.append(Part("desk-sheet", "stand-desk", STEEL, "box", {"lo": (DESK_U0, DESK_V, -DESK_HW), "hi": (DESK_U1, DESK_V + DESK_T, DESK_HW)}, "stand", tone=TD, flags={"sheet": True}, member=True))
        out.append(Part("desk-ledge", "stand-desk", STEEL, "box", {"lo": (DESK_U0, DESK_V + DESK_T, -DESK_HW), "hi": (DESK_U0 + 0.015, DESK_V + DESK_T + LEDGE_D, DESK_HW)}, "stand", tone=TD))
    elif s == 200:
        out.append(Part("stand-lower-tube", "stand", STEEL, "ru", {"profile": [(0.050, 0.0095), (0.720, 0.0095)]}, "stand", tone=TS, flags=slender, member=True))
        out.append(Part("stand-upper-tube", "stand", STEEL, "ru", {"profile": [(0.720, 0.0065), (STAND_H - 0.010, 0.0065)]}, "stand", tone=TS, flags=slender, member=True))
        for k in range(3):
            out.append(Part(f"stand-leg-{k + 1}", "stand", STEEL, "t3", {"path": leg_path(k)}, "stand", tone=TS, flags=slender, member=True))
        out.append(Part("desk-sheet", "stand-desk", STEEL, "box", {"lo": (DESK_U0, DESK_V + DESK_T - DESK_T_200, -DESK_HW), "hi": (DESK_U1, DESK_V + DESK_T, DESK_HW)}, "stand", tone=TD, member=True))
        out.append(Part("desk-ledge", "stand-desk", STEEL, "box", {"lo": (DESK_U0, DESK_V + DESK_T, -DESK_HW), "hi": (DESK_U0 + 0.030, DESK_V + DESK_T + LEDGE_D, DESK_HW)}, "stand", tone=TD))
    else:
        out.append(Part("stand-mast", "stand", STEEL, "ru", {"profile": [(0.0, 0.0095), (STAND_H - 0.030, 0.0095)]}, "stand", tone=TS, flags=slender, member=True))
        for k in range(3):
            out.append(Part(f"stand-leg-{k + 1}", "stand", STEEL, "t3", {"path": leg_path(k)}, "stand", tone=TS, flags=slender, member=True))
        out.append(Part("desk-sheet", "stand-desk", STEEL, "box", {"lo": (DESK_U0, DESK_V + DESK_T - DESK_T_500, -DESK_HW), "hi": (DESK_U1, DESK_V + DESK_T, DESK_HW)}, "stand", tone=TD, member=True))
    return out


def channel(height, half, wall, lid=False):
    """🗃️ Section (v, w) of a case half: the tray open upwards from w = -half to +half, the lid open downwards from w = -2 half to 0."""
    if lid:
        return [(0.0, 0.0), (height, 0.0), (height, -2 * half), (0.0, -2 * half), (0.0, -2 * half + wall), (height - wall, -2 * half + wall), (height - wall, -wall), (0.0, -wall)]
    return [(0.0, -half), (0.0, half), (height, half), (height, half - wall), (wall, half - wall), (wall, -half + wall), (height, -half + wall), (height, -half)]


def case_parts(s, pre, length, width, tray, lid, wall, bed, kg, big):
    """🧳️ One hard case (tray on `<pre>-case`, lid on `<pre>-lid`) at scale 1:s."""
    cb, lb, half = f"{pre}-case", f"{pre}-lid", width / 2
    out = []
    if s <= 100:
        out.append(Part(f"{pre}-bed", cb, PLUSH, "box", {"lo": (wall, wall, -half + wall), "hi": (length - wall, bed, half - wall)}, "cases", tone=TL, hatch={"plan": "plush"} if s == 50 else None, mass=kg * 0.07, member=True))
        out.append(Part(f"{pre}-tray", cb, CASE, "pu", {"profile": channel(tray, half, wall), "u0": wall, "u1": length - wall}, "cases", tone=TC, bias={"plan": -0.02}, mass=kg * 0.40, com=(length / 2, tray / 3, 0.0), member=True))
        out.append(Part(f"{pre}-tray-end-1", cb, CASE, "box", {"lo": (0.0, 0.0, -half), "hi": (wall, tray, half)}, "cases", tone=TC, mass=kg * 0.04))
        out.append(Part(f"{pre}-tray-end-2", cb, CASE, "box", {"lo": (length - wall, 0.0, -half), "hi": (length, tray, half)}, "cases", tone=TC, mass=kg * 0.04))
        out.append(Part(f"{pre}-lid-shell", lb, CASE, "pu", {"profile": channel(lid, half, wall, True), "u0": wall, "u1": length - wall}, "cases", tone=TC, mass=kg * 0.37, com=(length / 2, lid * 0.6, -half), member=True))
        out.append(Part(f"{pre}-lid-end-1", lb, CASE, "box", {"lo": (0.0, 0.0, -width), "hi": (wall, lid, 0.0)}, "cases", tone=TC, mass=kg * 0.04))
        out.append(Part(f"{pre}-lid-end-2", lb, CASE, "box", {"lo": (length - wall, 0.0, -width), "hi": (length, lid, 0.0)}, "cases", tone=TC, mass=kg * 0.04))
    if s == 50:
        latches = (0.085, 0.290) if big else (0.088,)
        for i, u in enumerate(latches):
            out.append(Part(f"{pre}-latch-{i + 1}", cb, NICKEL, "box", {"lo": (u, tray - 0.014, -half - 0.004), "hi": (u + 0.025, tray, -half + 0.001)}, "cases", role="detail", tone=TN, mass=0.012))
            out.append(Part(f"{pre}-hinge-{i + 1}", cb, NICKEL, "box", {"lo": (u, tray - 0.008, half - 0.001), "hi": (u + 0.025, tray, half + 0.003)}, "cases", role="detail", tone=TN, mass=0.006))
        if big:
            out.append(Part("flute-handle", cb, CASE, "t3", {"path": [(0.160, 0.015, -half + 0.002, 0.004), (0.166, 0.015, -half - 0.014, 0.004), (0.182, 0.015, -half - 0.022, 0.004), (0.218, 0.015, -half - 0.022, 0.004), (0.234, 0.015, -half - 0.014, 0.004), (0.240, 0.015, -half + 0.002, 0.004)]}, "cases", role="detail", tone=TC, mass=0.02))
            out.append(texture("flute-case-label", lb, LABEL, "box", {"lo": (0.150, lid - wall - 0.0005, -0.085), "hi": (0.250, lid - wall + 0.003, -0.030)}, tone=0.05, views={"elevation"}))
        for i, (u0, u1) in enumerate(((0.0, 0.030), (length - 0.030, length))):
            out.append(texture(f"{pre}-scuff-{i + 1}", cb, CASE, "box", {"lo": (u0 + 0.002, 0.002, -half - 0.0004), "hi": (u1 - 0.002, 0.014, -half + 0.003)}, tone=0.35, views={"elevation"}))
    elif s == 200:
        out.append(Part(f"{pre}-tray", cb, CASE, "box", {"lo": (0.0, 0.0, -half), "hi": (length, tray, half)}, "cases", tone=TC, member=True))
        out.append(Part(f"{pre}-lid-shell", lb, CASE, "box", {"lo": (0.0, 0.0, -width), "hi": (length, lid, 0.0)}, "cases", tone=TC, member=True))
    elif s == 500:
        out.append(Part(f"{pre}-block", cb, CASE, "box", {"lo": (0.0, 0.0, -half), "hi": (length, 0.075, half)}, "cases", tone=TC, flags={"envelope": True}, member=True))
    return out


def tube(outer, inner):
    """🕳️ The closed wall section of a hollow turned tube: the outer profile forwards, the bore backwards."""
    return list(outer) + [(a, r) for a, r in reversed(inner)] + [outer[0]]


def flute_parts(s):
    """🪈️ The concert flute in its three joints at scale 1:s."""
    out = []
    head_outer = [(-HEAD_TENON, 0.0094), (0.0, 0.0094), (0.0, RT), (0.187, R_CROWN_END)]
    body_outer = [(-BODY_TENON, 0.0095), (0.0, 0.0095), (0.0, RT), (BARREL - 0.002, RT), (BARREL, R_BARREL), (BODY_L, R_BARREL)]
    foot_outer = [(0.0, 0.0104), (0.004, 0.0104), (0.004, RT), (FOOT_L - 0.014, RT), (FOOT_L - 0.014, R_BARREL), (FOOT_L, R_BARREL)]
    if s == 50:
        out.append(Part("head-tube", "head", PL, "rh", {"outer": head_outer, "loop": tube(head_outer, [(-HEAD_TENON, 0.0088), (0.187, 0.0081)])}, "plating", tone=TP, mass=0.060, com=(0.075, 0, 0), member=True))
        out.append(Part("head-crown", "head", PL, "ru", {"profile": [(0.165, 0.0081), (0.187, 0.0081), (0.187, 0.0096), (0.1935, 0.0096), (HEAD_L, 0.0080)]}, "plating", tone=TP, mass=0.012, com=(0.185, 0, 0)))
        out.append(Part("head-lip-plate", "head", WORN, "pv", {"profile": oval(EMB_U, 0.0, 0.024, 0.0135), "v0": 0.0082, "v1": LIP_V}, "plating", tone=TW, mass=0.013, com=(EMB_U, 0.012, 0)))
        out.append(texture("head-embouchure", "head", WORN, "pv", {"profile": oval(EMB_U, 0.0, 0.006, 0.005, 12), "v0": LIP_V - 0.003, "v1": LIP_V + 0.0003}, tone=0.92, filled=True, role="detail"))
        out.append(texture("head-tarnish", "head", PL, "pv", {"profile": [(0.020, -0.004), (0.050, -0.006), (0.085, -0.003), (0.100, 0.003), (0.070, 0.006), (0.035, 0.005)], "v0": 0.006, "v1": RT + 0.0003}, views={"plan"}))
        out.append(Part("body-tube", "body", PL, "rh", {"outer": body_outer, "loop": tube(body_outer, [(-BODY_TENON, RI), (BARREL + 0.002, RI), (BARREL + 0.002, R_SOCKET_IN), (BODY_L, R_SOCKET_IN)])}, "plating", tone=TP, mass=0.105, com=(0.165, 0, 0), member=True))
        for name, u, r, w in CUPS + TRILLS:
            out.append(Part(f"body-cup-{name}", "body", PL, "pv", {"profile": circle(u, w, r, 12), "v0": 0.0092, "v1": 0.0162 if r > 0.006 else 0.0150}, "plating", role="detail", tone=TP, mass=0.008 if r > 0.006 else 0.004))
            out.append(Part(f"body-arm-{name}", "body", PL, "box", {"lo": (u - 0.002, 0.0100, ROD_W), "hi": (u + 0.002, 0.0130, w - r + 0.002)}, "plating", role="detail", tone=TP, mass=0.002))
        for name, u, r in RH_CUPS:
            out.append(Part(f"body-chimney-{name}", "body", PL, "pv", {"profile": circle(u, 0.0, 0.0075, 12), "v0": 0.0092, "v1": 0.0092 + KEY_LIFT}, "plating", role="detail", tone=TP, mass=0.002))
            out.append(Part(f"rh-cup-{name}", "rh-keys", PL, "pv", {"profile": circle(-ROD_W, -(u - RH_U0), r, 12), "v0": 0.0092 + KEY_LIFT - ROD_V, "v1": 0.0162 + KEY_LIFT - ROD_V}, "plating", role="detail", tone=TP, mass=0.008))
            out.append(Part(f"rh-arm-{name}", "rh-keys", PL, "box", {"lo": (0.0, 0.0025, -(u - RH_U0) - 0.002), "hi": (-ROD_W - r + 0.002, 0.0055, -(u - RH_U0) + 0.002)}, "plating", role="detail", tone=TP, mass=0.002))
        out.append(Part("rh-rod", "rh-keys", PL, "t3", {"path": [(0.0, 0.0, 0.004, ROD_R + 0.0005), (0.0, 0.0, -0.076, ROD_R + 0.0005)]}, "plating", role="detail", tone=TP, flags={"slender": True}, mass=0.004))
        out.append(Part("body-rod", "body", PL, "t3", {"path": [(0.030, ROD_V, ROD_W, ROD_R), (0.285, ROD_V, ROD_W, ROD_R)]}, "plating", role="detail", tone=TP, flags={"slender": True}, mass=0.030))
        for i, u in enumerate((0.030, 0.108, 0.160, 0.210, 0.285)):
            out.append(Part(f"body-post-{i + 1}", "body", PL, "box", {"lo": (u - 0.002, 0.0040, -0.0145), "hi": (u + 0.002, 0.0110, -0.0085)}, "plating", role="detail", tone=TP, mass=0.002))
        out.append(Part("body-thumb-key", "body", PL, "pv", {"profile": circle(0.250, 0.0, 0.0080, 12), "v0": -0.0155, "v1": -0.0092}, "plating", role="detail", tone=TP, mass=0.010))
        out.append(Part("body-g-sharp-lever", "body", PL, "box", {"lo": (0.150, 0.0020, 0.0090), "hi": (0.186, 0.0060, 0.0170)}, "plating", role="detail", tone=TP, mass=0.006))
        out.append(texture("body-tarnish-1", "body", PL, "pv", {"profile": [(0.286, -0.005), (0.300, -0.007), (0.304, 0.002), (0.292, 0.006)], "v0": 0.006, "v1": RT + 0.0003}, views={"plan"}))
        out.append(texture("body-tarnish-2", "body", PL, "pv", {"profile": [(0.004, -0.006), (0.026, -0.004), (0.030, 0.004), (0.012, 0.007)], "v0": 0.006, "v1": RT + 0.0003}, views={"plan"}))
        out.append(Part("foot-tube", "foot", PL, "rh", {"outer": foot_outer, "loop": tube(foot_outer, [(0.0, RI), (FOOT_L - 0.016, RI), (FOOT_L - 0.016, R_SOCKET_IN), (FOOT_L, R_SOCKET_IN)])}, "plating", tone=TP, mass=0.045, com=(0.07, 0, 0), member=True))
        for name, u, r, w in FOOT_CUPS:
            out.append(Part(f"foot-cup-{name}", "foot", PL, "pv", {"profile": circle(u, w, r, 12), "v0": 0.0092, "v1": 0.0162}, "plating", role="detail", tone=TP, mass=0.008))
            out.append(Part(f"foot-arm-{name}", "foot", PL, "box", {"lo": (u - 0.002, 0.0100, ROD_W), "hi": (u + 0.002, 0.0130, w - r + 0.002)}, "plating", role="detail", tone=TP, mass=0.002))
        out.append(Part("foot-rod", "foot", PL, "t3", {"path": [(0.014, ROD_V, ROD_W, ROD_R), (0.116, ROD_V, ROD_W, ROD_R)]}, "plating", role="detail", tone=TP, flags={"slender": True}, mass=0.008))
        for i, u in enumerate((0.014, 0.116)):
            out.append(Part(f"foot-post-{i + 1}", "foot", PL, "box", {"lo": (u - 0.002, 0.0040, -0.0145), "hi": (u + 0.002, 0.0110, -0.0085)}, "plating", role="detail", tone=TP, mass=0.002))
        out.append(Part("foot-touches", "foot", PL, "box", {"lo": (0.102, 0.0040, 0.0060), "hi": (0.124, 0.0120, 0.0180)}, "plating", role="detail", tone=TP, mass=0.008))
        out.append(texture("foot-tarnish", "foot", PL, "pv", {"profile": [(0.006, -0.005), (0.018, -0.007), (0.022, 0.003), (0.010, 0.006)], "v0": 0.006, "v1": RT + 0.0003}, views={"plan"}))
    elif s == 100:
        ho = [(-HEAD_TENON, 0.0094), (0.0, RT), (0.187, R_CROWN_END), (0.187, 0.0096), (HEAD_L, 0.0096)]
        out.append(Part("head-tube", "head", PL, "rh", {"outer": ho, "loop": tube(ho, [(-HEAD_TENON, 0.0086), (0.170, 0.0080), (0.170, 0.0010), (HEAD_L, 0.0010)])}, "plating", tone=TP, member=True))
        out.append(Part("head-lip-plate", "head", WORN, "box", {"lo": (EMB_U - 0.024, 0.0082, -0.0135), "hi": (EMB_U + 0.024, LIP_V, 0.0135)}, "plating", tone=TW))
        bo = [(-BODY_TENON, RT), (BARREL, RT), (BARREL, R_BARREL), (BODY_L, R_BARREL)]
        out.append(Part("body-tube", "body", PL, "rh", {"outer": bo, "loop": tube(bo, [(-BODY_TENON, RI), (BODY_L, RI)])}, "plating", tone=TP, member=True))
        out.append(Part("body-keys", "body", PL, "box", {"lo": (0.034, 0.0092, -0.0125), "hi": (0.281, 0.0162, 0.0090)}, "plating", role="detail", tone=TP))
        fo = [(0.0, RT), (FOOT_L - 0.014, RT), (FOOT_L - 0.014, R_BARREL), (FOOT_L, R_BARREL)]
        out.append(Part("foot-tube", "foot", PL, "rh", {"outer": fo, "loop": tube(fo, [(0.0, RI), (FOOT_L, RI)])}, "plating", tone=TP, member=True))
        out.append(Part("foot-keys", "foot", PL, "box", {"lo": (0.022, 0.0092, -0.0125), "hi": (0.107, 0.0162, 0.0095)}, "plating", role="detail", tone=TP))
    elif s == 200:
        out.append(Part("head-rod", "head", PL, "ru", {"profile": [(-HEAD_TENON, 0.0094), (0.0, RT), (0.187, R_CROWN_END), (HEAD_L, 0.0096)]}, "plating", tone=TP, member=True))
        out.append(Part("body-rod", "body", PL, "ru", {"profile": [(-BODY_TENON, RT), (BARREL, RT), (BARREL, R_BARREL), (BODY_L, R_BARREL)]}, "plating", tone=TP, member=True))
        out.append(Part("foot-rod", "foot", PL, "ru", {"profile": [(0.0, RT), (FOOT_L - 0.014, RT), (FOOT_L - 0.014, R_BARREL), (FOOT_L, R_BARREL)]}, "plating", tone=TP, member=True))
    else:
        out.append(Part("head-rod", "head", PL, "ru", {"profile": [(-HEAD_TENON, 0.015), (HEAD_L, 0.015)]}, "plating", tone=TP, member=True))
        out.append(Part("body-rod", "body", PL, "ru", {"profile": [(-BODY_TENON, 0.015), (BODY_L, 0.015)]}, "plating", tone=TP, member=True))
        out.append(Part("foot-rod", "foot", PL, "ru", {"profile": [(0.0, 0.015), (FOOT_L, 0.015)]}, "plating", tone=TP, member=True))
    return out


def piccolo_parts(s):
    """🐦️ The piccolo in its two joints at scale 1:s."""
    out = []
    body_outer = [(0.0, 0.0052), (0.160, 0.0064), (0.165, 0.0072), (PICC_BODY_L, 0.0072)]
    head_outer = [(-PICC_TENON, 0.0060), (0.0, 0.0060), (0.0, 0.0066), (0.127, 0.0066)]
    if s == 50:
        out.append(Part("picc-body-tube", "picc-body", PL, "rh", {"outer": body_outer, "loop": tube(body_outer, [(0.0, 0.0040), (0.163, 0.0052), (0.167, 0.0062), (PICC_BODY_L, 0.0062)])}, "plating", tone=TP, mass=0.045, com=(0.10, 0, 0), member=True))
        for i, u in enumerate(PICC_CUPS):
            out.append(Part(f"picc-cup-{i + 1}", "picc-body", PL, "pv", {"profile": circle(u, 0.0, 0.0048, 10), "v0": 0.0048, "v1": 0.0095}, "plating", role="detail", tone=TP, mass=0.004))
        out.append(Part("picc-rod", "picc-body", PL, "t3", {"path": [(0.030, 0.0050, -0.0075, 0.0012), (0.146, 0.0050, -0.0075, 0.0012)]}, "plating", role="detail", tone=TP, flags={"slender": True}, mass=0.012))
        for i, u in enumerate((0.030, 0.088, 0.146)):
            out.append(Part(f"picc-post-{i + 1}", "picc-body", PL, "box", {"lo": (u - 0.0015, 0.0020, -0.0090), "hi": (u + 0.0015, 0.0065, -0.0050)}, "plating", role="detail", tone=TP, mass=0.001))
        out.append(Part("picc-touch", "picc-body", PL, "box", {"lo": (0.012, 0.0020, 0.0040), "hi": (0.028, 0.0075, 0.0110)}, "plating", role="detail", tone=TP, mass=0.004))
        out.append(Part("picc-head-tube", "picc-head", PL, "rh", {"outer": head_outer, "loop": tube(head_outer, [(-PICC_TENON, 0.0054), (0.127, 0.0056)])}, "plating", tone=TP, mass=0.034, com=(0.055, 0, 0), member=True))
        out.append(Part("picc-crown", "picc-head", PL, "ru", {"profile": [(0.112, 0.0056), (0.127, 0.0056), (0.127, 0.0070), (0.1335, 0.0070), (PICC_HEAD_L, 0.0058)]}, "plating", tone=TP, mass=0.008, com=(0.127, 0, 0)))
        out.append(Part("picc-lip-plate", "picc-head", WORN, "pv", {"profile": oval(PICC_EMB, 0.0, 0.012, 0.0080, 12), "v0": 0.0055, "v1": 0.0105}, "plating", tone=TW, mass=0.005, com=(PICC_EMB, 0.008, 0)))
        out.append(texture("picc-embouchure", "picc-head", WORN, "pv", {"profile": oval(PICC_EMB, 0.0, 0.0045, 0.0038, 10), "v0": 0.0080, "v1": 0.0108}, tone=0.92, filled=True, role="detail"))
        out.append(texture("picc-tarnish", "picc-head", PL, "pv", {"profile": [(0.010, -0.003), (0.040, -0.004), (0.060, 0.002), (0.030, 0.004)], "v0": 0.004, "v1": 0.0069}, views={"plan"}))
    elif s == 100:
        out.append(Part("picc-body-tube", "picc-body", PL, "ru", {"profile": [(0.0, 0.0052), (0.162, 0.0064), (0.162, 0.0072), (PICC_BODY_L, 0.0072)]}, "plating", tone=TP, member=True))
        out.append(Part("picc-keys", "picc-body", PL, "box", {"lo": (0.034, 0.0048, -0.0075), "hi": (0.142, 0.0095, 0.0048)}, "plating", role="detail", tone=TP))
        out.append(Part("picc-head-tube", "picc-head", PL, "ru", {"profile": [(-PICC_TENON, 0.0060), (0.0, 0.0066), (0.127, 0.0066), (0.127, 0.0070), (PICC_HEAD_L, 0.0070)]}, "plating", tone=TP, member=True))
    elif s == 200:
        out.append(Part("picc-body-rod", "picc-body", PL, "ru", {"profile": [(0.0, 0.0052), (PICC_BODY_L, 0.0070)]}, "plating", tone=TP, member=True))
        out.append(Part("picc-head-rod", "picc-head", PL, "ru", {"profile": [(-PICC_TENON, 0.0066), (PICC_HEAD_L, 0.0066)]}, "plating", tone=TP, member=True))
    else:
        out.append(Part("picc-body-rod", "picc-body", PL, "ru", {"profile": [(0.0, 0.010), (PICC_BODY_L, 0.010)]}, "plating", tone=TP, member=True))
        out.append(Part("picc-head-rod", "picc-head", PL, "ru", {"profile": [(-PICC_TENON, 0.010), (PICC_HEAD_L, 0.010)]}, "plating", tone=TP, member=True))
    return out


def parts(s):
    """📋️ Every part of scale 1:s: the stand, the two cases, then the instruments."""
    return stand_parts(s) + case_parts(s, "flute", FC_L, FC_W, FC_TRAY, FC_LID, FC_WALL, FC_BED, 0.55, True) + case_parts(s, "picc", PC_L, PC_W, PC_TRAY, PC_LID, PC_WALL, PC_BED, 0.20, False) + flute_parts(s) + piccolo_parts(s)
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



# ---------------------------------------------------------------- references, tags and materials
GENERAL = " Cited from general knowledge, the document was not opened for this model (authored-estimate)."
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46 (class 421.121.12, side-blown open flute with fingerholes)." + GENERAL},
    {"id": "flute-sizes-web", "citation": "Web search of 2026-12-24, result summaries only (no page was opened): Vienna Symphonic Library Academy, https://www.vsl.co.at/academy/woodwinds/concert-flute (tubing 67 to 68 cm, bore about 19 mm, three pieces of tubing); a maker's specification quoted by a third page (head joint about 22 cm); a manufacturer's guide, https://hub.yamaha.com/winds/wood/whats-the-difference-between-a-flute-and-a-piccolo (flute about 26 in, three pieces; piccolo two pieces); National Music Museum record of a piccolo of about 1910, https://emuseum.nmmusd.org/objects/80873/piccolo-flute-c (overall length 323 mm, bore 10.3 mm at the bottom of the head joint)."},
    {"id": "flute-catalogues", "citation": "Catalogue-typical data of silver-plated nickel-silver student flutes with C foot and of metal student piccolos, of their hard cases and of sheet-steel orchestra music stands, as types, never as brands (flute 0.67 m and 400 to 450 g, tube 19.0 mm bore with about 0.4 mm wall, head joint 0.22 m, lip plate about 48 x 27 mm; piccolo 0.32 m and 130 to 170 g; flute case about 400 x 110 x 50 mm, piccolo case about 200 x 75 x 40 mm; stand desk about 480 x 340 mm on a 19 mm tube with a tripod)." + GENERAL},
    {"id": "flute-acoustics", "citation": "Fletcher, N. H., Rossing, T. D., The Physics of Musical Instruments, Springer (flute blowing pressures of roughly 200 to 1000 Pa, jet velocities of 20 to 40 m/s and lip openings of some 10 mm2, from which the air flow of 0.2 to 0.5 l/s is estimated)." + GENERAL},
    {"id": "metal-properties", "citation": "Data-sheet values of nickel silver CuNi18Zn20 (8700 kg/m3, 33 W/(m K), 400 J/(kg K), 125 GPa) and of structural steel S235 (7850 kg/m3, 50 W/(m K), 480 J/(kg K), 210 GPa, 235 MPa)." + GENERAL},
    {"id": "case-materials", "citation": "Handbook values of plywood under PVC leathercloth, polyester plush and rubber, after EN ISO 10456 (plywood 500 to 700 kg/m3 and 0.13 W/(m K); textile pile 0.05 W/(m K); rubber 1200 kg/m3 and 0.17 W/(m K))." + GENERAL},
    {"id": "emissivities", "citation": "Table values of total emissivity as heat-transfer textbooks list them (polished silver 0.02 to 0.03, tarnished silver plating about 0.1, bare nickel silver about 0.15, nickel plating 0.1, painted steel and leathercloth 0.9, textile 0.92)." + GENERAL},
    {"id": "body-data", "citation": "Ergonomic and physiological values after DIN 33402-2 and the ASHRAE Handbook of Fundamentals (mouth height of standing adults about 1.45 to 1.55 m, knuckle height about 0.75 m; exhaled air near 34 degC and saturated, hand skin about 33 degC)." + GENERAL},
]
KNOWN_TAGS = json.loads((HERE / ".." / ".." / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"woodwind": ("woodwind", "Holzblasinstrument"), "flute": ("flute", "Querflöte"), "piccolo": ("piccolo", "Piccoloflöte"), "transverse-flute": ("transverse flute", "Traversflöte"), "tarnished": ("tarnished", "angelaufen"),
            "music-stand": ("music stand", "Notenständer"), "plush": ("plush", "Plüsch")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "woodwind", "flute", "piccolo", "transverse-flute", "aerophone", "silver-plated", "nickel-silver", "tarnished", "instrument-case", "hard-case", "faux-leather", "plush", "music-stand", "tripod", "sheet-steel",
           "student-instrument", "music-school", "orchestra", "passive"]
MATERIALS = [
    mat(PL, "Silver plating on nickel silver, dulled and tarnished yellow-brown where it was not wiped", "Versilberung auf Neusilber, stumpf und gelbbraun angelaufen, wo nicht gewischt wurde", 0.1, 0.35, RHO_NS, 33, 400, 1.25e11, 4.0e8, "authored-estimate", "emissivities"),
    mat(WORN, "Lip plate with the silver worn through to the bare nickel silver by chin and lip", "Mundlochplatte, die Versilberung von Kinn und Lippe bis aufs blanke Neusilber durchgerieben", 0.15, 0.4, RHO_NS, 33, 400, 1.25e11, 4.0e8, "authored-estimate", "emissivities"),
    mat(CASE, "Plywood case under black leathercloth, scuffed grey at the corners", "Sperrholzkoffer unter schwarzem Kunstleder, an den Ecken grau gescheuert", 0.9, 0.9, 600, 0.13, 1500, 8.0e9, 3.0e7, "authored-estimate", "case-materials"),
    mat(PLUSH, "Dark blue plush lining of the cases, pressed flat where the joints lie", "Dunkelblaues Plüschfutter der Koffer, an den Auflagen der Teile flach gedrückt", 0.92, 0.85, 120, 0.05, 1300, None, None, "authored-estimate", "case-materials"),
    mat(STEEL, "Sheet steel and steel tube of the stand under black paint", "Stahlblech und Stahlrohr des Ständers unter schwarzem Lack", 0.9, 0.9, RHO_STEEL, 50, 480, 2.1e11, 2.35e8, "authored-estimate", "metal-properties"),
    mat("steel-bare", "Bare steel where the black paint is chipped off the stand tube", "Blanker Stahl, wo der schwarze Lack vom Ständerrohr abgeplatzt ist", 0.3, 0.5, RHO_STEEL, 50, 480, 2.1e11, 2.35e8, "authored-estimate", "emissivities"),
    mat(NICKEL, "Nickel-plated steel of the latches, hinges and the wing screw", "Vernickelter Stahl der Schlösser, Scharniere und der Flügelschraube", 0.1, 0.4, RHO_STEEL, 50, 480, 2.1e11, 2.35e8, "authored-estimate", "emissivities"),
    mat("rubber", "Black rubber caps of the three stand feet", "Schwarze Gummikappen der drei Ständerfüße", 0.92, 0.9, 1200, 0.17, 1400, None, None, "authored-estimate", "case-materials"),
    mat(LABEL, "Paper inventory label of the music school inside the flute case lid, yellowed", "Papiernes Inventaretikett der Musikschule im Deckel des Flötenkoffers, vergilbt", 0.9, 0.35, 800, 0.1, 1300, None, None, "authored-estimate", "case-materials"),
]

# ---------------------------------------------------------------- rig
FIXED = {"type": "fixed"}
FREE = {"type": "revolute", "minDeg": -180, "maxDeg": 180, "twistMinDeg": -180, "twistMaxDeg": 180}
HINGE = {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -10, "twistMaxDeg": 100}
RIG_BONES = [
    bone("floor", None, "Floor of the rehearsal room under the stand and the cases", "Boden des Probenraums unter Ständer und Koffern", 0, 0, 0, 0, 0, FIXED),
    bone("stand", "floor", "Music stand from the floor between its three feet up the telescopic tube to the tilt joint of the desk", "Notenständer vom Boden zwischen seinen drei Füßen das Teleskoprohr hinauf zum Neigegelenk des Pults", STAND_X, 0, Z0, 90, STAND_H, FIXED),
    bone("stand-desk", "stand", "Sheet-steel desk of the stand, from the tilt joint up the sheet, 20 degrees back from the vertical; the ledge faces the player", "Stahlblechpult des Ständers, vom Neigegelenk das Blech hinauf, 20 Grad aus der Senkrechten zurückgeneigt; die Ablage zeigt zum Spieler", STAND_H, 0, 0, DESK_TILT, DESK_U1, {"type": "revolute", "minDeg": -25, "maxDeg": 20}),
    bone("flute-case-lift", "floor", "Lift of the flute case off the floor", "Anheben des Flötenkoffers vom Boden", FC_AT[0], 0, FC_AT[1], 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.2}),
    bone("flute-case", "flute-case-lift", "Tray of the flute case along its length, the latches and the handle on the long side away from the player; turns a quarter about its length to hang from the handle", "Unterteil des Flötenkoffers in seiner Länge, Schlösser und Griff an der dem Spieler abgewandten Längsseite; dreht ein Viertel um seine Länge, um am Griff zu hängen", 0, 0, 0, 0, FC_L, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -95, "twistMaxDeg": 5}),
    bone("flute-lid", "flute-case", "Lid of the flute case along its hinge line, standing open 100 degrees; closes about the hinges", "Deckel des Flötenkoffers entlang seiner Scharnierlinie, 100 Grad offen stehend; schließt um die Scharniere", 0, FC_TRAY, FC_W / 2, 0, FC_L, HINGE, twist=LID_OPEN),
    bone("flute-shift", "flute-case", "Way of the flute along and across the case to the player", "Weg der Flöte längs und quer zum Koffer zum Spieler", BODY_IN_CASE[0], BODY_IN_CASE[1], BODY_IN_CASE[2], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -1.5, "maxM": 1.5, "swayMinM": -1.5, "swayMaxM": 1.5}),
    bone("flute-lift", "flute-shift", "Lift of the flute out of its case", "Herausheben der Flöte aus ihrem Koffer", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.8}),
    bone("body", "flute-lift", "Middle joint of the flute from the foot tenon to the barrel, the keys on top; turns freely in the hands", "Mittelstück der Flöte vom Fußzapfen zur Hülse, die Klappen oben; dreht frei in den Händen", 0, 0, 0, 0, BODY_L, FREE),
    bone("head", "body", "Head joint from its tenon shoulder to the crown, lip plate on top; slides out of its bed into the barrel", "Kopfstück von der Zapfenschulter zur Krone, Mundlochplatte oben; gleitet aus seinem Bett in die Hülse", HEAD_REST[0], 0, HEAD_REST[1], 0, HEAD_L, {"type": "prismatic", "axisDeg": 0, "minM": -0.05, "maxM": 0.2, "swayMinM": -0.01, "swayMaxM": 0.06}),
    bone("foot", "body", "C foot joint from its open end to its socket; slides out of its bed onto the foot tenon", "C-Fußstück vom offenen Ende zur Hülse; gleitet aus seinem Bett auf den Fußzapfen", FOOT_REST[0], 0, FOOT_REST[1], 0, FOOT_L, {"type": "prismatic", "axisDeg": 0, "minM": -0.15, "maxM": 0.02, "swayMinM": -0.01, "swayMaxM": 0.06}),
    bone("rh-keys", "body", f"Open-standing F, E and D keys of the right hand on their rod, from the rod across to the cups; pressed {PRESS} degrees to close", f"Offen stehende F-, E- und D-Klappe der rechten Hand auf ihrer Achse, von der Achse hinüber zu den Deckeln; zum Schließen {PRESS} Grad gedrückt", RH_U0, ROD_V, ROD_W, 0, -ROD_W, {"type": "revolute", "minDeg": round(-PRESS - 0.5, 2), "maxDeg": 0}, abduction=90),
    bone("picc-case-lift", "floor", "Lift of the piccolo case off the floor", "Anheben des Piccolokoffers vom Boden", PC_AT[0], 0, PC_AT[1], 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.2}),
    bone("picc-case", "picc-case-lift", "Tray of the piccolo case along its length", "Unterteil des Piccolokoffers in seiner Länge", 0, 0, 0, 0, PC_L, FIXED),
    bone("picc-lid", "picc-case", "Lid of the piccolo case along its hinge line, standing open 100 degrees", "Deckel des Piccolokoffers entlang seiner Scharnierlinie, 100 Grad offen stehend", 0, PC_TRAY, PC_W / 2, 0, PC_L, HINGE, twist=LID_OPEN),
    bone("picc-shift", "picc-case", "Way of the piccolo along and across its case to the ledge of the stand", "Weg des Piccolos längs und quer zum Koffer zur Ablage des Ständers", PICC_BODY_IN_CASE[0], PICC_BODY_IN_CASE[1], PICC_BODY_IN_CASE[2], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -1.5, "maxM": 1.5, "swayMinM": -1.5, "swayMaxM": 1.5}),
    bone("picc-lift", "picc-shift", "Lift of the piccolo out of its case", "Herausheben des Piccolos aus seinem Koffer", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.8}),
    bone("picc-body", "picc-lift", "Body joint of the piccolo from its open end to the socket, keys on top", "Unterstück des Piccolos vom offenen Ende zur Hülse, Klappen oben", 0, 0, 0, 0, PICC_BODY_L, FREE),
    bone("picc-head", "picc-body", "Head joint of the piccolo from its tenon shoulder to the crown; slides into the socket", "Kopfstück des Piccolos von der Zapfenschulter zur Krone; gleitet in die Hülse", PICC_HEAD_REST[0], 0, PICC_HEAD_REST[1], 0, PICC_HEAD_L, {"type": "prismatic", "axisDeg": 0, "minM": -0.05, "maxM": 0.2, "swayMinM": -0.01, "swayMaxM": 0.04}),
]


def mul(a, b):
    """✖️ Product of two 3 x 3 matrices."""
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def rot(a, b, t):
    """🔄️ Rest or offset rotation: `angleDeg` about w, then `abductionDeg` about v, then `twistDeg` about u (columns u, v, w)."""
    ca, sa, cb, sb, ct, st = (f(math.radians(d)) for d in (a, b, t) for f in (math.cos, math.sin))
    return mul(mul([[ca, -sa, 0], [sa, ca, 0], [0, 0, 1]], [[cb, 0, -sb], [0, 1, 0], [sb, 0, cb]]), [[1, 0, 0], [0, ct, st], [0, -st, ct]])


def euler(m):
    """🧭️ The offsets (angleDeg, abductionDeg, twistDeg) of a rotation matrix with columns u, v, w."""
    b = math.asin(max(-1.0, min(1.0, m[2][0])))
    a = math.atan2(m[1][0], m[0][0])
    base = rot(math.degrees(a), math.degrees(b), 0)
    rest = mul([[base[j][i] for j in range(3)] for i in range(3)], m)
    return {"angleDeg": round(math.degrees(a), 3), "abductionDeg": round(math.degrees(b), 3), "twistDeg": round(math.degrees(math.atan2(rest[1][2], rest[1][1])), 3)}


def frames(pose):
    """📐️ World frames (origin, rotation columns u, v, w) of every bone for a pose given as {bone: offset}."""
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
KG = {"flute": sum(MASS[b][0] for b in ("body", "head", "foot", "rh-keys")), "piccolo": MASS["picc-body"][0] + MASS["picc-head"][0], "flute-case": MASS["flute-case"][0] + MASS["flute-lid"][0],
      "picc-case": MASS["picc-case"][0] + MASS["picc-lid"][0], "stand": MASS["stand"][0] + MASS["stand-desk"][0]}

# ---------------------------------------------------------------- poses
def cross(a, b):
    """❎️ Vector product."""
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    """📏️ A vector of length one."""
    n = math.sqrt(sum(c * c for c in a))
    return [c / n for c in a]


def columns(u, v):
    """🧱️ A rotation matrix from its u column and the direction its v column leans to."""
    u = unit(u)
    d = sum(a * b for a, b in zip(u, v))
    v = unit([b - d * a for a, b in zip(u, v)])
    w = cross(u, v)
    return [[u[i], v[i], w[i]] for i in range(3)]


def free_offsets(prefix, origin_rest, target_origin, target_rotation):
    """🖐️ Offsets of a shift, lift and free bone chain that put the free bone at a world frame."""
    d = [t - o for t, o in zip(target_origin, origin_rest)]
    return {f"{prefix}-shift": {"dx": r6(d[0]), "dz": r6(d[2])}, f"{prefix}-lift": {"dy": r6(d[1])}}, euler(target_rotation)


REST = frames({})
FLUTE_ROT = columns([-0.172, 0.139, 0.975], [-0.26, 0.966, 0.0])
EMB_BODY = (BODY_L + EMB_U, LIP_V, 0.0)
FLUTE_AT = [MOUTH[i] - sum(FLUTE_ROT[i][k] * EMB_BODY[k] for k in range(3)) for i in range(3)]
_desk_o, _desk_r = REST["stand-desk"]
PICC_ROT = columns([_desk_r[i][2] for i in range(3)], [_desk_r[i][0] for i in range(3)])
PICC_ON_LEDGE = (DESK_U0 + 0.008 + 0.0074, DESK_V + DESK_T + 0.0095, -0.160)
PICC_AT = world(REST, "stand-desk", PICC_ON_LEDGE)
_f, _fb = free_offsets("flute", REST["body"][0], FLUTE_AT, FLUTE_ROT)
_p, _pb = free_offsets("picc", REST["picc-body"][0], PICC_AT, PICC_ROT)
JOIN_HEAD = {"dx": r6(HEAD_JOINED[0] - HEAD_REST[0]), "dz": r6(HEAD_JOINED[1] - HEAD_REST[1])}
JOIN_FOOT = {"dx": r6(FOOT_JOINED[0] - FOOT_REST[0]), "dz": r6(FOOT_JOINED[1] - FOOT_REST[1])}
JOIN_PICC = {"dx": r6(PICC_HEAD_JOINED[0] - PICC_HEAD_REST[0]), "dz": r6(PICC_HEAD_JOINED[1] - PICC_HEAD_REST[1])}
PLAYED = {**_f, "body": _fb, "head": JOIN_HEAD, "foot": JOIN_FOOT, **_p, "picc-body": _pb, "picc-head": JOIN_PICC}
CLOSED = {"flute-lid": {"twistDeg": -LID_OPEN}, "picc-lid": {"twistDeg": -LID_OPEN}}
CARRIED = {**CLOSED, "flute-case-lift": {"dy": CARRY_Y}, "flute-case": {"twistDeg": -90.0}, "picc-case-lift": {"dy": CARRY_Y + 0.05}}
REGIONS = ["plating", "cases", "stand"]


def binding(contacts, breath):
    """🌬️ The thermal binding of every region and of the breath."""
    regions = {}
    for r in REGIONS:
        c = contacts.get(r)
        regions[r] = {"exposedFraction": r6(1 - c[0]) if c else 1, "sunlitFraction": 0}
        if c:
            regions[r]["contact"] = {"fraction": c[0], "tempC": c[1]}
    return {"regions": regions, "emitters": {"breath-flute": breath}}


def pin(aid, bone_, x, y, z, en, de, length=0.02, width=0.015):
    """📌️ A support anchor of a hand, a lip or a thumb."""
    return {"id": aid, "bone": bone_, "x": r6(x), "y": r6(y), "z": r6(z), "kind": "support", "title": T(en, de), "support": "pin", "normalDeg": 90, "footprintLengthM": length, "footprintWidthM": width}


ANCHORS = [
    {"id": "stand-floor", "bone": "stand", "x": 0.0, "y": 0.0, "kind": "contact", "title": T("Three rubber feet of the stand on the floor", "Drei Gummifüße des Ständers auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.375, "footprintWidthM": 0.433, "frictionCoefficient": 0.6},
    {"id": "flute-case-floor", "bone": "flute-case", "x": r6(FC_L / 2), "y": 0.0, "kind": "contact", "title": T("Underside of the flute case on the floor", "Unterseite des Flötenkoffers auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": FC_L, "footprintWidthM": FC_W, "frictionCoefficient": 0.5},
    {"id": "picc-case-floor", "bone": "picc-case", "x": r6(PC_L / 2), "y": 0.0, "kind": "contact", "title": T("Underside of the piccolo case on the floor", "Unterseite des Piccolokoffers auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": PC_L, "footprintWidthM": PC_W, "frictionCoefficient": 0.5},
    pin("flute-case-handle", "flute-case", 0.200, 0.015, -FC_W / 2 - 0.022, "Right hand in the handle of the flute case", "Rechte Hand im Griff des Flötenkoffers", 0.08, 0.02),
    pin("picc-case-grip", "picc-case", PC_L / 2, 0.0, 0.0, "Left hand under the piccolo case", "Linke Hand unter dem Piccolokoffer", 0.09, 0.075),
    pin("flute-chin", "head", EMB_U, 0.010, 0.0135, "Chin and lower lip against the lip plate", "Kinn und Unterlippe an der Mundlochplatte"),
    pin("flute-left-index", "body", 0.255, 0.0, -RT, "Base of the left index finger against the body, from the far side", "Grundgelenk des linken Zeigefingers am Mittelstück, von der abgewandten Seite"),
    pin("flute-right-thumb", "body", 0.085, -RT, 0.0, "Right thumb under the body", "Rechter Daumen unter dem Mittelstück"),
    {"id": "flute-rh-fingers", "bone": "rh-keys", "x": r6(-ROD_W), "y": 0.008, "z": r6(-(RH_CUPS[1][1] - RH_U0)), "kind": "load", "title": T("Right-hand fingers on the F, E and D keys", "Finger der rechten Hand auf F-, E- und D-Klappe")},
    {"id": "flute-pinky", "bone": "foot", "x": 0.113, "y": 0.012, "z": 0.012, "kind": "load", "title": T("Right little finger on the E flat touch", "Rechter kleiner Finger auf dem Es-Drücker")},
    {"id": "flute-embouchure", "bone": "head", "x": EMB_U, "y": r6(LIP_V), "z": 0.0, "kind": "emitter", "title": T("Embouchure hole, where the breath splits on the far edge", "Mundloch, an dessen Kante sich der Atem teilt")},
]
_fv = [FLUTE_ROT[i][1] for i in range(3)]
LOADS = [
    {"id": "fingers-rh", "kind": "live", "title": T("Right-hand fingers closing the F, E and D keys, 2 N", "Finger der rechten Hand schließen F-, E- und D-Klappe, 2 N"), "anchor": "flute-rh-fingers", "fxN": round(-2.0 * _fv[0], 2), "fyN": round(-2.0 * _fv[1], 2), "fzN": round(-2.0 * _fv[2], 2), "source": "authored-estimate", "reference": "flute-catalogues"},
    {"id": "pinky-e-flat", "kind": "live", "title": T("Little finger holding the E flat key open, 1 N", "Kleiner Finger hält die Es-Klappe offen, 1 N"), "anchor": "flute-pinky", "fxN": round(-1.0 * _fv[0], 2), "fyN": round(-1.0 * _fv[1], 2), "fzN": round(-1.0 * _fv[2], 2), "source": "authored-estimate", "reference": "flute-catalogues"},
]
FLOOR = ["stand-floor", "flute-case-floor", "picc-case-floor"]
HOLD = ["flute-chin", "flute-left-index", "flute-right-thumb"]
POSES = [
    {"id": "stored", "title": T("Unpacked at the stand", "Am Ständer ausgepackt"), "description": T("The music stand is set up with its desk at 1.05 to 1.37 m; to the player's right the two cases lie open on the floor, lids standing at 100 degrees: the flute in its three joints and the piccolo in its two on the plush, as a dealer or a music school shows them.", "Der Notenständer ist aufgestellt, das Pult auf 1,05 bis 1,37 m; rechts vom Spieler liegen die zwei Koffer offen am Boden, die Deckel stehen auf 100 Grad: die Querflöte in ihren drei Teilen und das Piccolo in seinen zwei auf dem Plüsch, wie Händler oder Musikschule sie zeigen."),
     "bones": {}, "ground": "authored", "contacts": FLOOR, "thermal": binding({"cases": (0.25, 19)}, 0), "loads": []},
    {"id": "carried", "title": T("Carried in the cases", "In den Koffern getragen"), "description": T("Both lids are closed and latched; the right hand carries the flute case by its handle with the long side down at 0.75 m, the left hand the piccolo case at 0.80 m. The stand stays where it is.", "Beide Deckel sind geschlossen und verriegelt; die rechte Hand trägt den Flötenkoffer am Griff mit der Längsseite nach unten auf 0,75 m, die linke den Piccolokoffer auf 0,80 m. Der Ständer bleibt stehen."),
     "bones": CARRIED, "ground": "authored", "contacts": ["stand-floor", "flute-case-handle", "picc-case-grip"], "thermal": binding({"cases": (0.08, 32)}, 0), "loads": []},
    {"id": "played", "title": T("Played standing at the stand", "Im Stehen am Ständer gespielt"), "description": T("The flute is put together and held to the player's right, 8 degrees down and 10 degrees forward, the embouchure hole at the lips at 1.50 m, 0.6 m in front of the desk; chin, the base of the left index finger and the right thumb carry it. The piccolo lies assembled on the ledge of the stand, ready for the change; both cases stay open on the floor.", "Die Flöte ist zusammengesteckt und wird nach rechts gehalten, 8 Grad abwärts und 10 Grad nach vorn, das Mundloch an den Lippen auf 1,50 m, 0,6 m vor dem Pult; Kinn, Grundgelenk des linken Zeigefingers und rechter Daumen tragen sie. Das Piccolo liegt zusammengesteckt auf der Ablage des Ständers, bereit für den Wechsel; beide Koffer bleiben offen am Boden."),
     "bones": PLAYED, "ground": "authored", "contacts": FLOOR + HOLD, "thermal": binding({"plating": (0.2, 33), "cases": (0.25, 19)}, 1), "loads": LOADS},
]


def step(prev, cur):
    """🪜️ Two keys of the play clip that move the right-hand keys in 60 ms."""
    return [{"pose": "played", "ease": "linear", "bones": {"rh-keys": {"angleDeg": -PRESS if prev else 0.0}}}, {"pose": "played", "ease": "step", "bones": {"rh-keys": {"angleDeg": -PRESS if cur else 0.0}}}]


def play_clip():
    """🎼️ A four-beat phrase: A, low F with the right hand down, A, breath."""
    states = [(0.0, False), (1.0, True), (2.0, False), (3.0, False)]
    keys, track, prev = [], [], False
    for t, down in states:
        a, b = step(prev, down)
        keys += [{"t": t, **a}, {"t": r6(t + 0.06), **b}]
        track += [{"t": t, "v": 1.0 if prev else 0.0}, {"t": r6(t + 0.06), "v": 1.0 if down else 0.0}]
        prev = down
    keys.append({"t": 4.0, "pose": "played", "ease": "linear", "bones": {"rh-keys": {"angleDeg": 0.0}}})
    track.append({"t": 4.0, "v": 0.0})
    breath = [{"t": 0.0, "v": 1.0}, {"t": 3.0, "v": 1.0}, {"t": 3.1, "v": 0.0}, {"t": 3.9, "v": 0.0}, {"t": 4.0, "v": 1.0}]
    return {"id": "play", "title": T("Phrase on the flute", "Phrase auf der Flöte"), "description": T(f"Four beats of one second: an A, the F below it with the right-hand keys pressed {PRESS} degrees shut in 60 ms by 2 N, the A again, then a breath in which the air stream at the embouchure stops.", f"Vier Schläge von je einer Sekunde: ein A, das F darunter mit den in 60 ms um {PRESS} Grad zugedrückten Klappen der rechten Hand (2 N), wieder das A, dann ein Atemzug, in dem der Luftstrom am Mundloch aussetzt."),
            "durationS": 4.0, "fps": 30, "loop": True, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": a, "fromS": 0, "toS": 4.0} for a in FLOOR + HOLD],
            "phases": [{"id": "a-1", "fromS": 0, "toS": 1.0, "title": T("A", "A")}, {"id": "f", "fromS": 1.0, "toS": 2.0, "title": T("F", "F")}, {"id": "a-2", "fromS": 2.0, "toS": 3.0, "title": T("A again", "Wieder A")}, {"id": "breath", "fromS": 3.0, "toS": 4.0, "title": T("Breath", "Atemzug")}],
            "events": [{"t": 1.0, "kind": "load-on", "title": T("Right-hand keys close", "Klappen der rechten Hand schließen"), "target": "fingers-rh"}, {"t": 2.0, "kind": "load-off", "title": T("Right-hand keys open", "Klappen der rechten Hand öffnen"), "target": "fingers-rh"}],
            "tracks": [{"target": "load:fingers-rh", "ease": "step", "keys": track}, {"target": "emitter:breath-flute", "ease": "linear", "keys": breath}]}


OUT = {"flute-lift": {"dy": 0.30}}
OUT_HEAD = {**OUT, "head": JOIN_HEAD}
OUT_ALL = {**OUT_HEAD, "foot": JOIN_FOOT, "picc-lift": {"dy": 0.20}, "picc-head": JOIN_PICC}
CLIPS = [
    {"id": "carry", "title": T("Close the cases and carry them", "Koffer schließen und tragen"), "description": T("Both lids swing shut in 1.2 s and are latched; then the right hand lifts the flute case by its handle, turning it a quarter so that it hangs, and the left hand the piccolo case, in 2.2 s to carrying height.", "Beide Deckel schwenken in 1,2 s zu und werden verriegelt; dann hebt die rechte Hand den Flötenkoffer am Griff, wobei er sich um ein Viertel dreht und hängt, und die linke den Piccolokoffer, in 2,2 s auf Tragehöhe."),
     "durationS": 5.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.2, "pose": "stored", "ease": "smooth", "bones": CLOSED}, {"t": 1.8, "pose": "stored", "ease": "smooth", "bones": CLOSED}, {"t": 4.0, "pose": "carried", "ease": "smooth"}, {"t": 5.0, "pose": "carried", "ease": "smooth"}],
     "contacts": [{"anchor": "stand-floor", "fromS": 0, "toS": 5.0}, {"anchor": "flute-case-floor", "fromS": 0, "toS": 1.9}, {"anchor": "picc-case-floor", "fromS": 0, "toS": 1.9}, {"anchor": "flute-case-handle", "fromS": 1.7, "toS": 5.0}, {"anchor": "picc-case-grip", "fromS": 1.7, "toS": 5.0}],
     "phases": [{"id": "close", "fromS": 0, "toS": 1.2, "title": T("Closing the lids", "Deckel schließen")}, {"id": "latch", "fromS": 1.2, "toS": 1.8, "title": T("Latching", "Verriegeln")}, {"id": "lift", "fromS": 1.8, "toS": 4.0, "title": T("Lifting", "Anheben")}, {"id": "carry", "fromS": 4.0, "toS": 5.0, "title": T("Carrying", "Tragen")}],
     "events": [{"t": 1.7, "kind": "contact-on", "title": T("Hands take the cases", "Hände fassen die Koffer"), "target": "flute-case-handle"}, {"t": 1.9, "kind": "contact-off", "title": T("Cases leave the floor", "Koffer verlassen den Boden"), "target": "flute-case-floor"}],
     "tracks": []},
    {"id": "assemble", "title": T("Put the flute and the piccolo together", "Flöte und Piccolo zusammenstecken"), "description": T("The middle joint is lifted 0.3 m out of the case; the head joint slides into the barrel, then the foot joint onto its tenon, the piccolo head into its socket; at 6.5 s the flute is at the lips and the piccolo lies on the ledge of the stand.", "Das Mittelstück wird 0,3 m aus dem Koffer gehoben; das Kopfstück gleitet in die Hülse, dann das Fußstück auf seinen Zapfen, der Piccolokopf in seine Hülse; nach 6,5 s ist die Flöte an den Lippen, und das Piccolo liegt auf der Ablage des Ständers."),
     "durationS": 7.5, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.0, "pose": "stored", "ease": "smooth", "bones": OUT}, {"t": 2.4, "pose": "stored", "ease": "smooth", "bones": OUT_HEAD}, {"t": 3.8, "pose": "stored", "ease": "smooth", "bones": OUT_ALL}, {"t": 6.5, "pose": "played", "ease": "smooth"}, {"t": 7.5, "pose": "played", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 7.5} for a in FLOOR] + [{"anchor": a, "fromS": 0.2, "toS": 7.5} for a in HOLD],
     "phases": [{"id": "lift-out", "fromS": 0, "toS": 1.0, "title": T("Lifting the middle joint out", "Mittelstück herausheben")}, {"id": "head", "fromS": 1.0, "toS": 2.4, "title": T("Head joint in", "Kopfstück einstecken")}, {"id": "foot", "fromS": 2.4, "toS": 3.8, "title": T("Foot joint and piccolo", "Fußstück und Piccolo")}, {"id": "raise", "fromS": 3.8, "toS": 6.5, "title": T("Raising to the lips", "An die Lippen führen")}, {"id": "ready", "fromS": 6.5, "toS": 7.5, "title": T("Ready to play", "Spielbereit")}],
     "events": [{"t": 0.2, "kind": "contact-on", "title": T("Hands take the middle joint", "Hände fassen das Mittelstück"), "target": "flute-right-thumb"}],
     "tracks": []},
    play_clip(),
]

# ---------------------------------------------------------------- thermal
REGION_DATA = {
    "plating": ("Tarnished silver plating of the flute and the piccolo, tubes and keys", "Angelaufene Versilberung von Flöte und Piccolo, Rohre und Klappen", PL, 0.02, "cylinder", (0.0004, RHO_NS, 400), "emissivities"),
    "cases": ("Leathercloth shells of the two cases with their plush beds", "Kunstlederschalen der zwei Koffer mit ihren Plüschbetten", CASE, 0.2, "horizontal-plate-up", (0.004, 600, 1500), "case-materials"),
    "stand": ("Black painted sheet steel and tube of the music stand", "Schwarz lackiertes Stahlblech und Rohr des Notenständers", STEEL, 0.34, "cylinder", (0.001, RHO_STEEL, 480), "metal-properties"),
}
BREATH_M3S = 0.0003


def thermal_model(areas):
    """🌡️ The passive thermal model with the breath of the flautist."""
    regions = []
    for rid in REGIONS:
        en, de, material, lc, geometry, (t, rho, cp), ref = REGION_DATA[rid]
        regions.append({"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, 1.0), 4), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.5,
                        "layers": [], "heatCapacityJM2K": round(t * rho * cp), "source": "authored-estimate", "reference": ref, "ratedPowerW": 0, "ratedPowerBasis": "passive"})
    emitters = [{"id": "breath-flute", "kind": "vent", "title": T("Warm moist breath of the player, split on the edge of the embouchure hole and blown across the lip plate", "Warmer, feuchter Atem des Spielers, an der Mundlochkante geteilt und über die Mundlochplatte geblasen"), "anchor": "flute-embouchure", "directionDeg": 0, "diameterM": 0.011, "volumeFlowM3S": BREATH_M3S, "temperatureRiseK": 11, "vapourKgPerKg": 0.03, "region": "plating", "source": "authored-estimate", "reference": "flute-acoustics"}]
    return {
        "environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions, "emitters": emitters,
        "assumptions": [
            T("Flute, piccolo, cases and stand are acoustic and passive: every region states its nameplate as 0 W passive. All regions are inert surfaces in a rehearsal room at 21 degC without sun; the areas are measured on the 1:50 model. The plating counts the outer surfaces of tubes and keys (the bores of 19 and 11 mm are modelled hollow in the body but not counted), the cases count the leathercloth shells inside and out together with the plush beds, which are not a region of their own.", "Flöte, Piccolo, Koffer und Ständer sind akustisch und passiv: jede Region nennt ihr Typenschild als 0 W passiv. Alle Regionen sind träge Flächen in einem Probenraum bei 21 °C ohne Sonne; die Flächen sind am Modell 1:50 gemessen. Die Versilberung zählt die Außenflächen von Rohren und Klappen (die Bohrungen von 19 und 11 mm sind im Körper hohl modelliert, aber nicht gezählt), die Koffer zählen die Kunstlederschalen innen und außen samt den Plüschbetten, die keine eigene Region sind."),
            T("Played: the breath (about 0.3 l/s, exhaled near 34 degC and saturated) leaves at the embouchure hole as a stream 11 K above the room with 30 g of vapour per kg, half of it across the lip plate into the room; the hands, the chin and the lips cover about 20 % of the plating at 33 degC. Aged surfaces: tarnished silver plating emits about 0.1 instead of 0.02 to 0.03 when polished, the lip plate worn to the bare nickel silver about 0.15, the chipped bare steel of the stand tube 0.3 instead of 0.9 under paint.", "Gespielt: der Atem (etwa 0,3 l/s, nahe 34 °C und gesättigt ausgeatmet) tritt am Mundloch als Strom 11 K über der Raumluft mit 30 g Dampf je kg aus, zur Hälfte über die Mundlochplatte in den Raum; Hände, Kinn und Lippen bedecken etwa 20 % der Versilberung bei 33 °C. Gealterte Oberflächen: angelaufene Versilberung strahlt etwa 0,1 statt 0,02 bis 0,03 poliert, die bis aufs blanke Neusilber abgeriebene Mundlochplatte etwa 0,15, der abgeplatzte blanke Stahl des Ständerrohrs 0,3 statt 0,9 unter Lack."),
        ],
    }


# ---------------------------------------------------------------- volumes
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def thermal_list(plist, s):
    """🌡️ The thermal list: every region part by reference (hollow tubes as their outer bodies) and the breath outlet at the embouchure."""
    out = []
    for p in plist:
        if not p.region or p.flags.get("texture"):
            continue
        out.append({**p.solid(True), "region": p.region} if p.kind == "rh" else {"id": f"th-{p.id}", "of": p.id, "region": p.region})
    f = FEATURE[s]
    top = LIP_V if s <= 100 else (RT if s == 200 else 0.015)
    out.append({"id": "th-breath-flute", "kind": "box", "bone": "head", "material": PL, "role": "detail", "tone": 0.2, "size": [r6(max(0.012, f)), r6(f), r6(max(0.010, f))], "transform": {"translation": [EMB_U, r6(top + 0.001 - f / 2), 0.0]}, "region": "plating", "tags": ["emitter", "breath-flute"]})
    return out


JOINTS = [("stand-hub", "stand", (LEG_HUB, 0, 0), STEEL, (50, 100, 200, 500)), ("stand-clamp", "stand", (0.72, 0, 0), STEEL, (50, 100, 200)), ("desk-tilt", "stand-desk", (0, DESK_V, 0), STEEL, (50, 100, 200, 500)),
          ("flute-hinge", "flute-lid", (FC_L / 2, 0, 0), CASE, (50, 100, 200)), ("picc-hinge", "picc-lid", (PC_L / 2, 0, 0), CASE, (50, 100, 200)),
          ("barrel", "body", (BODY_L - 0.014, 0, 0), PL, (50, 100)), ("foot-socket", "foot", (FOOT_L - 0.007, 0, 0), PL, (50, 100)), ("picc-socket", "picc-body", (PICC_BODY_L - 0.010, 0, 0), PL, (50,))]


def structure_list(plist, s):
    """🏗️ The structure list: tubes, legs and desk of the stand, the case shells, the joints of flute and piccolo as tubes, joints at the hub, clamp, tilt, hinges, barrel and sockets, mass marks at the centres of mass."""
    f = FEATURE[s]
    out = [{"id": f"st-{p.id}", "of": p.id, "member": p.bone, **({"members": [p.bone.replace("-case", "-lid")]} if p.flags.get("envelope") else {}), "part": "member"} for p in plist if p.member]
    bones_with = {p.bone for p in plist if p.member}
    for jid, b, at, material, scales in JOINTS:
        if s in scales and b in bones_with:
            rj = 0.6 * f if b in ("stand", "stand-desk", "flute-lid", "picc-lid") else (0.0095 if b != "picc-body" else 0.0062)
            out.append({"id": f"joint-{jid}", "kind": "ellipsoid", "bone": b, "material": material, "role": "detail", "tone": 0.25, "radii": [r6(rj)] * 3, "transform": {"translation": [r6(c) for c in at]}, "member": b, "part": "joint"})
    for b, (m, c) in MASS.items():
        if b in bones_with:
            out.append({"id": f"mass-{b}", "kind": "ellipsoid", "bone": b, "material": next(p.material for p in plist if p.bone == b and p.member), "role": "detail", "tone": 0.2, "radii": [r6(0.6 * f)] * 3, "transform": {"translation": [r6(c[0]), r6(c[1]), r6(c[2])]}, "member": b, "part": "mass"})
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature. Stand: lower and upper tube, hub, sliding collar, clamp with wing screw, three legs with struts and rubber feet, the desk as a 1 mm steel sheet (declared sheet) with tilt block, ledge and retaining lip. Cases: each tray a hollow channel with two end walls and the plush bed, each lid a hollow channel with two end walls on its hinge bone, standing open 100 degrees; latches, hinges and the handle of the flute case. Flute: head, middle and foot joint as hollow turned tubes with their true tenons, barrel and socket (walls drawn 0.6 to 0.9 mm so that they tessellate, real wall 0.4 mm), the crown with its cork plug, the oval lip plate, six closed-standing cups, two trill cups, the thumb key, the G sharp lever, rod and posts on the middle joint, the F, E and D cups with their arms on the key bone, standing 2.5 mm open over their chimneys, three cups, rod, posts and touches on the foot. Piccolo: two hollow joints, crown, lip plate, six cups, rod, posts and one touch.", "Körper für das Merkmal von 7,5 mm. Ständer: unteres und oberes Rohr, Nabe, Schiebemuffe, Klemme mit Flügelschraube, drei Beine mit Streben und Gummifüßen, das Pult als 1-mm-Stahlblech (als Blech erklärt) mit Neigeblock, Ablage und Haltekante. Koffer: jedes Unterteil eine hohle Rinne mit zwei Stirnwänden und dem Plüschbett, jeder Deckel eine hohle Rinne mit zwei Stirnwänden auf seinem Scharnierknochen, 100 Grad offen stehend; Schlösser, Scharniere und der Griff des Flötenkoffers. Flöte: Kopf-, Mittel- und Fußstück als hohle gedrehte Rohre mit ihren wahren Zapfen, Hülse und Muffe (Wände 0,6 bis 0,9 mm gezeichnet, damit sie tessellieren, wirkliche Wand 0,4 mm), die Krone mit Korkstopfen, die ovale Mundlochplatte, sechs geschlossen stehende Deckel, zwei Trillerdeckel, die Daumenklappe, der Gis-Hebel, Achse und Säulchen am Mittelstück, die F-, E- und D-Deckel mit ihren Armen auf dem Klappenknochen, 2,5 mm offen über ihren Kaminen, drei Deckel, Achse, Säulchen und Drücker am Fuß. Piccolo: zwei hohle Teile, Krone, Mundlochplatte, sechs Deckel, Achse, Säulchen und ein Drücker."),
        T("Traces of use as texture solids at true size: tarnish patches on the head, the middle joint, the foot and the piccolo head, the embouchure holes in the worn lip plates, scuffed lower corners of both cases, the inventory label inside the flute lid, three places where the paint is chipped off the stand tube, two stiffening beads and a worn patch on the back of the desk. Thermal: references to the body solids of the three regions, the hollow tubes as their outer bodies (bores not counted), and the breath outlet at the embouchure. Structure: stand tubes, legs and desk sheet, tray and lid shells, the five instrument tubes; joints at hub, clamp, tilt, hinges, barrel and sockets; mass marks.", "Gebrauchsspuren als Texturkörper in wahrer Größe: Anlaufflecken auf Kopf, Mittelstück, Fuß und Piccolokopf, die Mundlöcher in den abgeriebenen Mundlochplatten, gescheuerte untere Ecken beider Koffer, das Inventaretikett im Flötendeckel, drei Stellen mit abgeplatztem Lack am Ständerrohr, zwei Versteifungssicken und eine abgewetzte Stelle auf der Pultrückseite. Thermik: Verweise auf die Körper der drei Regionen, die hohlen Rohre als ihre Außenkörper (Bohrungen nicht gezählt), und der Atemauslass am Mundloch. Tragwerk: Ständerrohre, Beine und Pultblech, Unterteil- und Deckelschalen, die fünf Instrumentenrohre; Gelenke an Nabe, Klemme, Neigung, Scharnieren, Hülse und Muffen; Massemarken."),
    ],
    100: [
        T("Body for the 15 mm feature: the stand as two tubes, hub, three legs, desk sheet and a 15 mm ledge; the cases still hollow (tray, end walls, bed, lid shell); the three flute joints as hollow tubes with the bore of 18 mm, the lip plate as a block and the keywork of the middle joint and of the foot as one band each; the piccolo as two solid turned joints with one key band. Struts, feet, clamp, latches, hinges, handle and all single cups are left out.", "Körper für das Merkmal von 15 mm: der Ständer als zwei Rohre, Nabe, drei Beine, Pultblech und eine 15-mm-Ablage; die Koffer noch hohl (Unterteil, Stirnwände, Bett, Deckelschale); die drei Flötenteile als hohle Rohre mit der 18-mm-Bohrung, die Mundlochplatte als Block und das Klappenwerk von Mittelstück und Fuß als je ein Band; das Piccolo als zwei volle gedrehte Teile mit einem Klappenband. Streben, Füße, Klemme, Schlösser, Scharniere, Griff und alle einzelnen Deckel entfallen."),
        T("Thermal and structure follow the body; joints and mass marks measure up to 18 mm.", "Thermik und Tragwerk folgen dem Körper; Gelenke und Massemarken messen bis 18 mm."),
    ],
    200: [
        T("Body for the 30 mm feature: the stand as two slender tubes, three legs, the desk and a 30 mm ledge; widening, stated: the desk sheet is 30 mm thick instead of 1 mm, thickened to the back only, so that its tilted edge shows in the side elevation and joins mast and ledge; each case a solid tray block and a solid lid block (cavities of 22 and 16 mm are below the feature); every joint of flute and piccolo one solid turned rod of its true diameter lying in the top of its tray block.", "Körper für das Merkmal von 30 mm: der Ständer als zwei schlanke Rohre, drei Beine, das Pult und eine 30-mm-Ablage; Verbreiterung, ausdrücklich: das Pultblech ist 30 statt 1 mm dick, nur nach hinten aufgedickt, damit seine geneigte Kante in der Seitenansicht sichtbar ist und Mast und Ablage verbindet; jeder Koffer ein voller Unterteilblock und ein voller Deckelblock (Hohlräume von 22 und 16 mm liegen unter dem Merkmal); jedes Teil von Flöte und Piccolo ein voller gedrehter Stab in seinem wahren Durchmesser, in der Oberseite seines Unterteilblocks liegend."),
        T("Thermal follows the body. Structure: tubes, legs, sheet, the case blocks and the five rods; joints at hub, clamp, tilt and hinges; mass marks of 36 mm.", "Thermik folgt dem Körper. Tragwerk: Rohre, Beine, Blech, die Kofferblöcke und die fünf Stäbe; Gelenke an Nabe, Klemme, Neigung und Scharnieren; Massemarken von 36 mm."),
    ],
    500: [
        T("Body for the 75 mm feature. Widening, stated: at 1:500 the flute is 0.04 mm thick on paper and the cases 0.1 and 0.08 mm high, which neither prints nor reads. Each case is therefore one block of its true plan, raised from 50 and 40 mm to 75 mm (envelope solids, lids not drawn), the flute joints are rods of 30 mm instead of 20 mm and the piccolo joints rods of 20 mm instead of 13 mm, lying inside their case blocks until they are played. The stand is one slender mast of the lower tube section with three legs and the desk, whose sheet is 75 mm thick instead of 1 mm, thickened to the back only, so that the tilted desk shows in the side elevation; hub, ledge and clamp are left out.", "Körper für das Merkmal von 75 mm. Verbreiterung, ausdrücklich: bei 1:500 ist die Flöte auf dem Papier 0,04 mm dick, und die Koffer sind 0,1 und 0,08 mm hoch, was weder druckt noch lesbar ist. Jeder Koffer ist deshalb ein Block seines wahren Grundrisses, von 50 und 40 mm auf 75 mm erhöht (Hüllkörper, Deckel nicht gezeichnet), die Flötenteile sind Stäbe von 30 statt 20 mm und die Piccoloteile Stäbe von 20 statt 13 mm, die in ihren Kofferblöcken liegen, bis sie gespielt werden. Der Ständer ist ein schlanker Mast im Querschnitt des unteren Rohrs mit drei Beinen und dem Pult, dessen Blech 75 statt 1 mm dick ist, nur nach hinten aufgedickt, damit das geneigte Pult in der Seitenansicht sichtbar ist; Nabe, Ablage und Klemme entfallen."),
        T("Thermal follows the body (envelope solids count for no area). Structure: mast, legs, sheet, case blocks and rods; joints at hub and tilt; mass marks of 90 mm.", "Thermik folgt dem Körper (Hüllkörper zählen für keine Fläche). Tragwerk: Mast, Beine, Blech, Kofferblöcke und Stäbe; Gelenke an Nabe und Neigung; Massemarken von 90 mm."),
    ],
}


def volume(s):
    """🧊️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.2, "texture": None, "glazing": None, "ground": 0.25},
        200: {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
HATCHES = {50: [{"id": "plush", "title": T("Plush pile of the case beds, in the plan", "Plüschflor der Kofferbetten, im Grundriss"), "pattern": "dots", "angleDeg": 45, "spacingMm": 0.8, "penMm": 0.1},
                {"id": "sheet", "title": T("Back of the painted steel desk, in the front elevation", "Rückseite des lackierten Stahlpults, in der Vorderansicht"), "pattern": "lines", "angleDeg": 45, "spacingMm": 1.2, "penMm": 0.1}], 100: [], 200: [], 500: []}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REP_DECISIONS = {
    50: {
        "silhouette": T("A music stand 1.37 m high on its tripod and, 0.4 m to the player's right, two open cases on the floor: the 0.40 m flute case with the flute in three joints and the 0.20 m piccolo case with the piccolo in two, lids standing at 100 degrees. Every part is drawn as the solid it is, placed with its bone, so the closed cases of the carried pose and the flute at the lips read right in all three views.", "Ein 1,37 m hoher Notenständer auf seinem Dreibein und, 0,4 m rechts vom Spieler, zwei offene Koffer am Boden: der 0,40 m lange Flötenkoffer mit der Flöte in drei Teilen und der 0,20 m lange Piccolokoffer mit dem Piccolo in zweien, die Deckel auf 100 Grad. Jedes Teil ist als der Körper gezeichnet, der es ist, mit seinem Knochen platziert, so dass die geschlossenen Koffer der Tragepose und die Flöte an den Lippen in allen drei Ansichten stimmen."),
        "retained": T("Stand tubes, hub, collar, clamp, wing screw, legs, struts, feet, desk sheet, tilt block, ledge and lip; trays, beds, lids, latches, hinges, handle; flute tubes with tenons, barrel and socket, crown, lip plate, every cup, the rods, posts, arms, thumb key, levers and touches; the piccolo likewise.", "Ständerrohre, Nabe, Muffe, Klemme, Flügelschraube, Beine, Streben, Füße, Pultblech, Neigeblock, Ablage und Kante; Unterteile, Betten, Deckel, Schlösser, Scharniere, Griff; Flötenrohre mit Zapfen, Hülse und Muffe, Krone, Mundlochplatte, jeder Deckel, die Achsen, Säulchen, Arme, Daumenklappe, Hebel und Drücker; das Piccolo ebenso."),
        "merged": T("The split E mechanism, the springs and the pads disappear in the cups; the two rollers of the foot are one touch block; the keywork of the piccolo has one rod.", "E-Mechanik, Federn und Polster verschwinden in den Deckeln; die zwei Rollen des Fußes sind ein Drückerblock; das Klappenwerk des Piccolos hat eine Achse."),
        "omitted": T("The cork and its screw inside the head, the moulded recesses of the beds, the cleaning rod, the folding joints of the stand legs.", "Der Kork und seine Schraube im Kopf, die geformten Mulden der Betten, der Wischerstab, die Klappgelenke der Ständerbeine."),
        "thinElements": T("Desk sheet 1 mm, key rods 3 mm, struts 6 mm, legs 12 mm: at true size through the 0.18 to 0.25 mm pen; tarnish, scuffs, label, paint chips and beads are 0.1 mm texture outlines.", "Pultblech 1 mm, Klappenachsen 3 mm, Streben 6 mm, Beine 12 mm: in wahrer Größe über den Stift von 0,18 bis 0,25 mm; Anlaufflecken, Scheuerstellen, Etikett, Lackabplatzer und Sicken sind Texturumrisse von 0,1 mm."),
        "hatching": T("Each view has its own inner line work. Plan: the plush beds carry a dot hatch, the tarnish patches lie on the tubes, the embouchure holes are black. Side elevation: the scuffed case corners, the label inside the flute lid and the chipped paint of the stand tube. Front elevation: the back of the desk with a 45 degree line hatch, its two beads and its worn patch, and the chipped paint.", "Jede Ansicht hat ihr eigenes Binnenwerk. Grundriss: die Plüschbetten tragen eine Punktschraffur, die Anlaufflecken liegen auf den Rohren, die Mundlöcher sind schwarz. Seitenansicht: die gescheuerten Kofferecken, das Etikett im Flötendeckel und der abgeplatzte Lack des Ständerrohrs. Vorderansicht: die Pultrückseite mit Linienschraffur unter 45 Grad, ihre zwei Sicken und ihre abgewetzte Stelle sowie der abgeplatzte Lack."),
        "styles": T("Body pen 0.25 mm, detail 0.18 mm, texture 0.1 mm, ground 0.35 mm. Monochrome: silver plating lightest, the worn lip plates a step darker, nickel latches light, plush middle, desk, stand and leathercloth dark, rubber feet and embouchure holes black.", "Körperstift 0,25 mm, Detail 0,18 mm, Textur 0,1 mm, Boden 0,35 mm. Einfarbig: Versilberung am hellsten, die abgeriebenen Mundlochplatten eine Stufe dunkler, vernickelte Schlösser hell, Plüsch mittel, Pult, Ständer und Kunstleder dunkel, Gummifüße und Mundlöcher schwarz."),
        "overlays": T("Three regions: plating, cases and stand; each drawn body shape names its region.", "Drei Regionen: Versilberung, Koffer und Ständer; jede gezeichnete Körperform nennt ihre Region."),
    },
    100: {
        "silhouette": T("Stand with tripod, desk and ledge; two open cases with their lids up and the joints lying in them as tubes with a key band.", "Ständer mit Dreibein, Pult und Ablage; zwei offene Koffer mit aufgestellten Deckeln und den darin liegenden Teilen als Rohre mit Klappenband."),
        "retained": T("Tubes, hub, legs, sheet, ledge; trays, beds, lids; five instrument joints, lip plate, three key bands.", "Rohre, Nabe, Beine, Blech, Ablage; Unterteile, Betten, Deckel; fünf Instrumententeile, Mundlochplatte, drei Klappenbänder."),
        "merged": T("All cups, rods and posts of a joint into one band; crown into the head tube; ledge and lip into one bar.", "Alle Deckel, Achsen und Säulchen eines Teils zu einem Band; die Krone in das Kopfrohr; Ablage und Kante zu einer Leiste."),
        "omitted": T("Struts, feet, collar, clamp, latches, hinges, handle, all traces of use.", "Streben, Füße, Muffe, Klemme, Schlösser, Scharniere, Griff, alle Gebrauchsspuren."),
        "thinElements": T("Desk sheet, legs and the piccolo joints of 13 mm at true size through the 0.2 mm pen.", "Pultblech, Beine und die Piccoloteile von 13 mm in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("No hatch; the paint order differs per view (contents under the shells in the elevations, over the beds in the plan).", "Keine Schraffur; die Malreihenfolge unterscheidet sich je Ansicht (Inhalt unter den Schalen in den Ansichten, über den Betten im Grundriss)."),
        "styles": T("Body and detail pen 0.2 mm, ground 0.25 mm.", "Körper- und Detailstift 0,2 mm, Boden 0,25 mm."),
        "overlays": T("The same three regions as at 1:50.", "Dieselben drei Regionen wie bei 1:50."),
    },
    200: {
        "silhouette": T("A mast on three legs with a tilted desk, and two low case blocks with upright lid blocks beside it, five thin rods lying on them.", "Ein Mast auf drei Beinen mit geneigtem Pult, daneben zwei niedrige Kofferblöcke mit aufrechten Deckelblöcken, darauf fünf dünne Stäbe."),
        "retained": T("Two tubes, legs, sheet, ledge; tray and lid block of each case; one rod per joint.", "Zwei Rohre, Beine, Blech, Ablage; Unterteil- und Deckelblock jedes Koffers; ein Stab je Teil."),
        "merged": T("Each case half into one block, each joint with its keywork into one rod.", "Jede Kofferhälfte zu einem Block, jedes Teil mit seinem Klappenwerk zu einem Stab."),
        "omitted": T("Hub, lip plates, key bands and all detail.", "Nabe, Mundlochplatten, Klappenbänder und alle Details."),
        "thinElements": T("Rods of 13 to 20 mm and legs at true size through the 0.2 mm pen; the desk sheet widened from 1 to 30 mm, 0.15 mm on paper, so that its edge also shows where only the fill is drawn.", "Stäbe von 13 bis 20 mm und Beine in wahrer Größe über den 0,2-mm-Stift; das Pultblech von 1 auf 30 mm verbreitert, 0,15 mm auf dem Papier, damit seine Kante auch dort sichtbar ist, wo nur die Füllung gezeichnet wird."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.2 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Boden 0,25 mm."),
        "overlays": T("The same three regions.", "Dieselben drei Regionen."),
    },
    500: {
        "silhouette": T("A mast with a desk on three legs and two small blocks at its foot. Widening, stated: the case blocks are 75 mm high instead of 50 and 40 mm, the flute rods 30 mm instead of 20 mm, the piccolo rods 20 mm instead of 13 mm and the desk 75 mm thick instead of 1 mm, because their true sizes are at most 0.1 mm on paper.", "Ein Mast mit Pult auf drei Beinen und zwei kleine Blöcke an seinem Fuß. Verbreiterung, ausdrücklich: die Kofferblöcke sind 75 statt 50 und 40 mm hoch, die Flötenstäbe 30 statt 20 mm, die Piccolostäbe 20 statt 13 mm und das Pult 75 statt 1 mm dick, weil ihre wahren Maße auf dem Papier höchstens 0,1 mm betragen."),
        "retained": T("Mast, legs, desk sheet, one block per case, one rod per joint.", "Mast, Beine, Pultblech, ein Block je Koffer, ein Stab je Teil."),
        "merged": T("Tray and lid of each case into one block; both stand tubes into one mast.", "Unterteil und Deckel jedes Koffers zu einem Block; beide Ständerrohre zu einem Mast."),
        "omitted": T("Ledge, hub, open lids, all detail.", "Ablage, Nabe, offene Deckel, alle Details."),
        "thinElements": T("Mast 19 mm and legs 12 mm at true size through the 0.2 mm pen; the desk sheet widened from 1 to 75 mm, 0.15 mm on paper.", "Mast 19 mm und Beine 12 mm in wahrer Größe über den 0,2-mm-Stift; das Pultblech von 1 auf 75 mm verbreitert, 0,15 mm auf dem Papier."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.2 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Boden 0,25 mm."),
        "overlays": T("The same three regions.", "Dieselben drei Regionen."),
    },
}
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}


def representation(s):
    """🗺️ One authored representation: per view the shapes that view draws, with its own hatches and paint order (farthest first by rest-pose nearness; the contents of the cases under their shells in the two elevations, the beds over the trays in the plan)."""
    plist = parts(s)
    geometry = {}
    for view, near in NEARNESS.items():
        shown = [k for k in range(len(plist)) if plist[k].views is None or view in plist[k].views]

        def key(k):
            p = plist[k]
            q = [near(world(REST, p.bone, x)) for x in p.points()]
            d = sum(q) / len(q) + (0.05 if p.flags.get("texture") else 0.0) + p.bias.get(view, 0.0)
            if view != "plan" and p.bone in CONTENTS:
                d -= 10.0
            return (round(d, 4), k)
        geometry[view] = [plist[k].shape(2.0 + rank * 0.01, view) for rank, k in enumerate(sorted(shown, key=key))]
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": HATCHES[s], "geometry": geometry, "decisions": REP_DECISIONS[s]}


# ---------------------------------------------------------------- rig masses and sections
def ring(d, t, material, en, de):
    """⭕️ Section of a round tube of outer diameter d and wall t."""
    di = d - 2 * t
    return {"areaM2": float(f"{math.pi / 4 * (d * d - di * di):.4e}"), "secondMomentM4": float(f"{math.pi / 64 * (d ** 4 - di ** 4):.4e}"), "extremeFibreM": r6(d / 2), "material": material, "title": T(en, de)}


def finish_rig():
    """🦴️ Masses and sections into the rig."""
    by = {b["id"]: b for b in RIG_BONES}
    for bid, (m, c) in MASS.items():
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": "flute-catalogues"}
    by["stand"]["section"] = ring(0.019, 0.0012, STEEL, "Lower stand tube 19 x 1.2 mm", "Unteres Ständerrohr 19 x 1,2 mm")
    by["stand-desk"]["section"] = {"areaM2": r6(2 * DESK_HW * DESK_T), "secondMomentM4": float(f"{2 * DESK_HW * DESK_T ** 3 / 12:.4e}"), "extremeFibreM": r6(DESK_T / 2), "material": STEEL, "title": T("Desk sheet 480 x 1 mm", "Pultblech 480 x 1 mm")}
    for bid, en, de in (("body", "Middle joint", "Mittelstück"), ("head", "Head joint", "Kopfstück"), ("foot", "Foot joint", "Fußstück")):
        by[bid]["section"] = ring(0.0198, 0.0004, PL, f"{en}: tube 19.8 x 0.4 mm", f"{de}: Rohr 19,8 x 0,4 mm")
    for bid, en, de in (("picc-body", "Piccolo body", "Piccolo-Unterstück"), ("picc-head", "Piccolo head", "Piccolo-Kopfstück")):
        by[bid]["section"] = ring(0.0128, 0.0004, PL, f"{en}: tube 12.8 x 0.4 mm", f"{de}: Rohr 12,8 x 0,4 mm")


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T("Stored, the stand rests on its three rubber feet (one contact over the tripod of 0.25 m reach) and both cases lie flat on the floor; carried, the handle of the flute case and the hand under the piccolo case are pins and the stand stays on the floor; played, the flute rests on the chin, the base of the left index finger and the right thumb (three pins), the right-hand fingers press 2 N on the keys and the little finger 1 N on the E flat touch, the piccolo lies on the ledge of the stand and the cases stay on the floor.", "Gelagert steht der Ständer auf seinen drei Gummifüßen (ein Kontakt über dem Dreibein von 0,25 m Ausladung), und beide Koffer liegen flach am Boden; getragen sind der Griff des Flötenkoffers und die Hand unter dem Piccolokoffer Gelenke, und der Ständer bleibt am Boden; gespielt ruht die Flöte auf Kinn, Grundgelenk des linken Zeigefingers und rechtem Daumen (drei Gelenke), die Finger der rechten Hand drücken mit 2 N auf die Klappen und der kleine Finger mit 1 N auf den Es-Drücker, das Piccolo liegt auf der Ablage des Ständers, und die Koffer bleiben am Boden."),
        T("The solver treats the asset as one rigid body, so the split between the floor and the hands follows its equal-stiffness assumption, not four separate bodies. Masses are catalogue-typical totals spread over the parts (tube sections times the density of nickel silver for the tubes, the remainder as keywork; steel sections times 7850 kg/m3 for the stand, its ledge counted as folded 1 mm sheet).", "Der Löser behandelt das Asset als einen starren Körper, daher folgt die Aufteilung zwischen Boden und Händen seiner Annahme gleicher Steifigkeit, nicht vier getrennten Körpern. Massen sind katalogtypische Gesamtwerte, auf die Teile verteilt (Rohrquerschnitte mal Dichte von Neusilber für die Rohre, der Rest als Klappenwerk; Stahlquerschnitte mal 7850 kg/m3 für den Ständer, seine Ablage als gekantetes 1-mm-Blech gezählt)."),
    ],
    "clinical": False,
}
NOTE_EN = "Standards and literature are cited from general knowledge; the documents were not opened for this model."
NOTE_DE = "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."


def build(areas):
    """🏗️ Assembles and writes the document."""
    finish_rig()
    bx, by_, bz = bounds(P50, {})
    asset = {
        "id": "used-flute-and-piccolo",
        "category": "objects",
        "title": T("Used Flute and Piccolo", "Gebrauchte Querflöte und Piccolo"),
        "summary": T(
            f"A second-hand silver-plated student flute with C foot (0.67 m, {KG['flute'] * 1000:.0f} g) in its three joints and a metal piccolo (0.32 m, {KG['piccolo'] * 1000:.0f} g) in its two, as a music school hands them out again: each in its open plush-lined hard case (400 x 110 x 50 mm and 200 x 75 x 40 mm) on the floor beside a black sheet-steel music stand 1.37 m high. The plating is tarnished in patches and worn through on the lip plates, the case corners are scuffed, the flute lid carries an inventory label, the paint of the stand tube is chipped and the back of the desk is worn. {M_TOTAL:.2f} kg together. Poses: unpacked at the stand, carried in the closed cases, played standing with the piccolo ready on the ledge.",
            f"Eine gebrauchte versilberte Schülerquerflöte mit C-Fuß (0,67 m, {KG['flute'] * 1000:.0f} g) in ihren drei Teilen und ein Metallpiccolo (0,32 m, {KG['piccolo'] * 1000:.0f} g) in seinen zwei, wie eine Musikschule sie wieder ausgibt: jedes in seinem offenen, mit Plüsch gefütterten Hartschalenkoffer (400 x 110 x 50 mm und 200 x 75 x 40 mm) am Boden neben einem schwarzen, 1,37 m hohen Notenständer aus Stahlblech. Die Versilberung ist fleckig angelaufen und an den Mundlochplatten durchgerieben, die Kofferecken sind gescheuert, der Flötendeckel trägt ein Inventaretikett, der Lack des Ständerrohrs ist abgeplatzt, und die Pultrückseite ist abgewetzt. Zusammen {M_TOTAL:.2f} kg. Posen: am Ständer ausgepackt, in den geschlossenen Koffern getragen, im Stehen gespielt mit dem Piccolo bereit auf der Ablage."),
        "tags": [tag(t) for t in TAG_IDS],
        "provenance": {"author": "Semio staffage authors (used and reclaimed completion, row 41)", "method": "handcrafted", "created": "2026-12-24", "references": REFS,
                       "notes": T(
                           f"Concert flute (Hornbostel-Sachs 421.121.12) with C foot: sounding assembly 0.670 m (head joint 0.220 m with a 25 mm tenon, middle joint 0.350 m with a 12 mm tenon, foot joint 0.137 m), tube 19.8 mm outside over a 19 mm bore, lip plate 48 x 27 mm, {KG['flute'] * 1000:.0f} g. Piccolo: 0.320 m (head 0.150 m with a 15 mm tenon, body 0.185 m), tube 10.4 to 14.4 mm outside, {KG['piccolo'] * 1000:.0f} g. Cases {KG['flute-case']:.2f} and {KG['picc-case']:.2f} kg, stand {KG['stand']:.2f} kg with a desk of 480 x 340 mm. One web search of this session gave, in its result summaries only, 67 to 68 cm and a bore of about 19 mm for the flute, a head joint of about 22 cm and a museum piccolo of 323 mm (literature); every other dimension, every mass and every thermal value is an authored estimate from catalogue-typical data. {NOTE_EN} Traces of use: tarnish patches, lip plates worn to the nickel silver, scuffed case corners, an inventory label, chipped paint on the stand tube, a worn desk back. Nothing that stops the instruments from being played.",
                           f"Querflöte (Hornbostel-Sachs 421.121.12) mit C-Fuß: zusammengesteckt 0,670 m (Kopfstück 0,220 m mit 25-mm-Zapfen, Mittelstück 0,350 m mit 12-mm-Zapfen, Fußstück 0,137 m), Rohr außen 19,8 mm über 19 mm Bohrung, Mundlochplatte 48 x 27 mm, {KG['flute'] * 1000:.0f} g. Piccolo: 0,320 m (Kopf 0,150 m mit 15-mm-Zapfen, Unterstück 0,185 m), Rohr außen 10,4 bis 14,4 mm, {KG['piccolo'] * 1000:.0f} g. Koffer {KG['flute-case']:.2f} und {KG['picc-case']:.2f} kg, Ständer {KG['stand']:.2f} kg mit einem Pult von 480 x 340 mm. Eine Websuche dieser Sitzung ergab, nur in ihren Ergebniszusammenfassungen, 67 bis 68 cm und etwa 19 mm Bohrung für die Flöte, ein Kopfstück von etwa 22 cm und ein Museumspiccolo von 323 mm (literature); jedes andere Maß, jede Masse und jeder thermische Wert ist eine Autorenschätzung aus katalogtypischen Daten. {NOTE_DE} Gebrauchsspuren: Anlaufflecken, bis aufs Neusilber abgeriebene Mundlochplatten, gescheuerte Kofferecken, ein Inventaretikett, abgeplatzter Lack am Ständerrohr, eine abgewetzte Pultrückseite. Nichts, was das Spielen verhindert.")},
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
        "presentation": {"defaultPose": "stored", "defaultClip": "assemble", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] kg { {n: round(v, 4) for n, v in KG.items()} } total {M_TOTAL:.3f}")
    print(f"[DEBUG] stored bounds x {bx} y {by_} z {bz}")
    print(f"[DEBUG] played bounds {bounds(P50, PLAYED)} carried {bounds(P50, CARRIED)}")
    fr = frames(PLAYED)
    print(f"[DEBUG] embouchure {[round(c, 3) for c in world(fr, 'head', (EMB_U, LIP_V, 0))]} foot end {[round(c, 3) for c in world(fr, 'foot', (0, 0, 0))]} crown {[round(c, 3) for c in world(fr, 'head', (HEAD_L, 0, 0))]}")
    print(f"[DEBUG] piccolo ends {[round(c, 3) for c in world(fr, 'picc-body', (0, 0, 0))]} {[round(c, 3) for c in world(fr, 'picc-head', (PICC_HEAD_L, 0, 0))]} body offsets {PLAYED['body']} {PLAYED['picc-body']}")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} body {len(pl)} thermal {len(thermal_list(pl, s))} structure {len(structure_list(pl, s))}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
