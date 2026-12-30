"""🎼️ Authoritative generator of the staffage asset `used-clarinet`: every hand-chosen number of the used B flat clarinet in five parts in its open double case lives here, and the asset document `🔣️.json` next to this file is written from it.

Run: `python3 author-used-clarinet.py [areas.json]` (writes `🔣️.json`; the optional JSON holds the outer area per thermal region measured on this very model by `r3-validate.ts --scale 50 --rules thermal-coverage`).

Every physical part is defined once in the rest frame of its bone (u along the bone, v its normal, w lateral) and written twice: as a 3D solid of the `volumes` lists and as a 2D shape with a `solid` placement of the same geometry; pens, hatches, view-only strokes and the paint order are chosen per view.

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
VIEWS = ("elevation", "front", "plan")


def T(en, de):
    """🌐️ A bilingual text, English first."""
    return {"en": en, "de": de}


def dec(x, n=2):
    """🇩🇪️ A number with a decimal comma for the German texts."""
    return f"{x:.{n}f}".replace(".", ",")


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


def half_outline(profile):
    """✏️ A revolve profile (axial, radial) closed to the axis for a mirrored 2D revolved shape."""
    return [(profile[0][0], 0.0)] + list(profile) + [(profile[-1][0], 0.0)]


def shell(outer, inner):
    """🔔️ Closed loop of a turned hollow part: the outer profile forward and the bore profile back (first point repeated)."""
    loop = list(outer) + list(inner)
    return loop + [loop[0]]


def loop_volume(loop):
    """🧮️ Volume of the body a closed (axial, radial) loop sweeps about the axis (Pappus)."""
    p = loop[:-1] if loop[0] == loop[-1] else loop
    return abs(TAU / 6 * sum((p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1]) * (p[i][1] + p[(i + 1) % len(p)][1]) for i in range(len(p))))


class Part:
    """🧩️ One physical part of one scale on one bone: its 3D solid and its 2D `solid` shape with the same geometry.

    Kinds (bone-local metres): `box` lo/hi (u, v, w); `pv` an extrusion of a (u, w) profile along v from v0 to v1 (optional `holes`); `pw` an extrusion of a (u, v) profile along w from w0 to w1, `z0` and `z1` being the same span as rest positions of the asset; `ru` a revolve about the bone axis u of an open (closed through the axis) or closed-loop profile (axial, radial), drawn with `outline`; `cap_v` a capsule along v at (u, w) from v0 to v1; `cap_u` a capsule along u at (v, w) from u0 to u1; `loft` a loft of sections (u, v, w, half v, half w) with the limb rotation.
    `tone` is given as darkness (0 white paper, 1 black) and written as the lightness the schema asks for. `views` limits the 2D shape to the named views, `hatch` is (hatch id, views), `pens` a pen per view, `solid3d` False makes a drawing-only stroke, `member` names the structure member bone.
    """

    def __init__(self, pid, bone, material, kind, geo, region=None, role="body", tone=0.5, flags=None, pen=None, mass=0.0, com=None, filled=None, views=None, hatch=None, pens=None, solid3d=True, member=None, group=0):
        self.id, self.bone, self.material, self.kind, self.geo, self.role, self.tone = pid, bone, material, kind, geo, role, round(1 - tone, 3)
        self.regions = [region] if isinstance(region, str) else list(region or [])
        self.region = self.regions[0] if self.regions else None
        self.flags, self.pen, self.mass, self.com = flags or {}, pen, mass, com
        self.filled = (role != "texture") if filled is None else filled
        self.views, self.hatch, self.pens, self.solid3d, self.member, self.group = views, hatch, pens or {}, solid3d, member, group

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
        elif self.kind == "pw":
            s = {"kind": "extrude", "profile": pts(ccw(g["profile"])), "plane": "xy", "from": r6(g["w0"]), "to": r6(g["w1"])}
        elif self.kind == "ru":
            s = {"kind": "revolve", "profile": pts(g["profile"]), "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]}
        elif self.kind == "cap_v":
            s = {"kind": "capsule", "p0": [r6(g["u"]), r6(g["v0"]), r6(g["w"])], "p1": [r6(g["u"]), r6(g["v1"]), r6(g["w"])], "r0": r6(g["r"]), "r1": r6(g["r"])}
        elif self.kind == "cap_u":
            s = {"kind": "capsule", "p0": [r6(g["u0"] + g["r"]), r6(g["v"]), r6(g["w"])], "p1": [r6(g["u1"] - g["r"]), r6(g["v"]), r6(g["w"])], "r0": r6(g["r"]), "r1": r6(g["r"])}
        elif self.kind == "loft":
            s = {"kind": "loft", "sections": self.sections(), "capStart": True, "capEnd": True}
        else:
            raise ValueError(self.kind)
        out = {"id": self.id, **s, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                out[key] = True
        return out

    def sections(self):
        """🍥️ The loft sections of a loft part."""
        return [{"at": [r6(u), r6(v), r6(w)], "rx": r6(hv), "ry": r6(hw), "rotation": LIMB} for u, v, w, hv, hw in self.geo["sections"]]

    def shape(self, z, view):
        """✏️ The 2D shape of the part in one view, with its `solid` placement."""
        g = self.geo
        shape = {"id": self.id, "bone": self.bone, "role": self.role, "z": round(z, 3), "filled": self.filled, "tone": self.tone}
        if len(self.regions) == 1:
            shape["region"] = self.region
        elif self.regions:
            shape["regions"] = self.regions
        shape["material"] = self.material
        pen = self.pens.get(view, self.pen)
        if pen is not None:
            shape["penMm"] = pen
        if self.hatch and view in self.hatch[1]:
            shape["hatch"] = self.hatch[0]
        if self.kind == "loft":
            shape.update({"kind": "loft", "sections": self.sections()})
            return shape
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            points, solid = rect(lo[0], hi[0], lo[2], hi[2]), {"kind": "extruded", "sweep": "v", "z0": r6(lo[1]), "z1": r6(hi[1])}
        elif self.kind == "pv":
            points, solid = g["profile"], {"kind": "extruded", "sweep": "v", "z0": r6(g["v0"]), "z1": r6(g["v1"])}
        elif self.kind == "pw":
            points, solid = g["profile"], {"kind": "extruded", "sweep": "w", "z0": r6(g["z0"]), "z1": r6(g["z1"])}
        elif self.kind == "ru":
            points = g.get("outline") or half_outline(g["profile"])
            solid = {"kind": "revolved", "axisBone": self.bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}
        elif self.kind == "cap_v":
            points, solid = circle(g["u"], g["w"], g["r"], 12), {"kind": "extruded", "sweep": "v", "z0": r6(min(g["v0"], g["v1"])), "z1": r6(max(g["v0"], g["v1"]))}
        elif self.kind == "cap_u":
            points, solid = circle(g["v"], g["w"], g["r"], 12), {"kind": "extruded", "sweep": "u", "z0": r6(g["u0"]), "z1": r6(g["u1"])}
        else:
            raise ValueError(self.kind)
        ring = pts(points if self.kind == "ru" else ccw(points))
        if self.kind == "pv" and g.get("holes"):
            d = "M " + " L ".join(f"{a} {b}" for a, b in ring) + " Z " + " ".join("M " + " L ".join(f"{a} {b}" for a, b in pts(ccw(h)[::-1])) + " Z" for h in g["holes"])
            shape.update({"kind": "path", "d": d, "solid": solid})
        else:
            shape.update({"kind": "poly", "points": ring, "closed": True, "solid": solid})
        return shape

    def points(self):
        """🔬️ Sample points of the part in its bone frame, for bounds and paint order."""
        g = self.geo
        if self.kind == "box":
            lo, hi = g["lo"], g["hi"]
            return [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
        if self.kind == "pv":
            return [(a, v, b) for a, b in g["profile"] for v in (g["v0"], g["v1"])]
        if self.kind == "pw":
            return [(a, b, w) for a, b in g["profile"] for w in (g["w0"], g["w1"])]
        if self.kind == "ru":
            return [(a, r * math.cos(t), r * math.sin(t)) for a, r in g["profile"] for t in [TAU * k / 16 for k in range(16)]]
        if self.kind == "cap_v":
            return [(g["u"] + g["r"] * math.cos(t), v, g["w"] + g["r"] * math.sin(t)) for v in (g["v0"], g["v1"]) for t in [TAU * k / 8 for k in range(8)]]
        if self.kind == "cap_u":
            return [(u, g["v"] + g["r"] * math.cos(t), g["w"] + g["r"] * math.sin(t)) for u in (g["u0"], g["u1"]) for t in [TAU * k / 8 for k in range(8)]]
        return [(u, v + hv * math.cos(t), w + hw * math.sin(t)) for u, v, w, hv, hw in g["sections"] for t in [TAU * k / 16 for k in range(16)]]


# ---------------------------------------------------------------- reference numbers (report table)
RHO_PLY, RHO_GREN, RHO_NS, RHO_EBONITE, RHO_CORK, RHO_BED, RHO_PAD, RHO_STEEL = 480.0, 1270.0, 8700.0, 1150.0, 200.0, 60.0, 150.0, 7850.0
CL, CW, HB, HLID, SH = 0.425, 0.290, 0.062, 0.045, 0.007
HX, HZ = CL / 2, CW / 2
XI, ZI = HX - SH, HZ - SH
PAD_TOP, BED_TOP, LINING = 0.012, 0.034, 0.005
GRIP = (-HX, 0.034, -HZ - 0.022)
HINGE = (-HX, HB, HZ)
LID_OPEN = 105.0
CARRY_Y = 0.72
MOUTH = (-0.30, 1.13, 0.62)
PLAY_DEG = -50.0
LAP = (-0.33, 0.62, 0.62)

BORE = 0.0073
TENON_R, SOCKET_R = 0.0108, 0.0110
R_U, R_L = 0.01425, 0.0150
L_MP, L_MP_VIS, L_BARREL, L_UPPER, L_LOWER, L_BELL = 0.089, 0.072, 0.065, 0.185, 0.237, 0.101
TENON = 0.018
ZU, ZL, ZB = -0.026, -0.104, -0.091
REST = {
    "mouthpiece": (0.035, PAD_TOP + 0.0148, ZU),
    "barrel": (0.134, PAD_TOP + 0.0178, ZU),
    "upper-joint": (-0.178, PAD_TOP + R_U, ZU),
    "lower-joint": (-0.190, PAD_TOP + 0.0172, ZL),
    "bell": (0.094, PAD_TOP + 0.040, ZB),
}
CHAIN = {"mouthpiece": 0.0, "barrel": L_MP_VIS, "upper-joint": L_MP_VIS + L_BARREL, "lower-joint": L_MP_VIS + L_BARREL + L_UPPER, "bell": L_MP_VIS + L_BARREL + L_UPPER + L_LOWER}
L_TOTAL = CHAIN["bell"] + L_BELL
PARTS = ["mouthpiece", "barrel", "upper-joint", "lower-joint", "bell"]
PARTS_DE = {"mouthpiece": "Mundstück", "barrel": "Birne", "upper-joint": "Oberstück", "lower-joint": "Unterstück", "bell": "Becher"}
PART_LEN = {"mouthpiece": L_MP, "barrel": L_BARREL, "upper-joint": L_UPPER, "lower-joint": L_LOWER, "bell": L_BELL}
HOLES = {
    "lower-joint": (-0.201, 0.068, -0.129, -0.079), "bell": (0.090, 0.199, -0.133, -0.049), "upper-joint": (-0.199, 0.029, -0.049, -0.003), "mouthpiece": (0.032, 0.128, -0.043, -0.009), "barrel": (0.131, 0.202, -0.046, -0.006),
    "a-lower-joint": (-0.089, 0.201, 0.079, 0.129), "a-bell": (-0.201, -0.094, 0.050, 0.133), "a-upper-joint": (-0.049, 0.201, 0.004, 0.048), "a-barrel": (-0.122, -0.052, 0.006, 0.046), "accessories": (-0.2025, -0.128, 0.004, 0.044),
}
GREASE_AT = (-0.198, PAD_TOP + 0.0098, 0.024)
SWAB = ((-0.190, PAD_TOP, 0.062), (-0.110, 0.030, 0.122))
GHOST_AT, GHOST_DEG = (0.1655, 0.037), 6.0
GHOST = [(-0.0155, -0.012), (0.0155, -0.012), (0.018, -0.0095), (0.018, 0.0095), (0.0155, 0.012), (-0.0155, 0.012), (-0.018, 0.0095), (-0.018, -0.0095)]
GHOST_SCRAP = [(-0.018, 0.0095), (-0.018, 0.003), (-0.0135, 0.0045), (-0.0115, 0.0075), (-0.0075, 0.0085), (-0.006, 0.012), (-0.0155, 0.012)]
GHOST_GLUE = [(-0.010, 0.012, 0.0035), (-0.013, 0.009, -0.002), (-0.006, 0.014, -0.007)]
REG_PIVOT = (0.070, -(R_U + 0.003))
A_PIVOT = (0.058, R_U + 0.003)
REG_DEG, A_DEG = 3.0, -6.0
BREATH_R = 0.037

UPPER_OUT = [(-0.017, TENON_R), (0.0, TENON_R), (0.0, 0.0138), (0.002, R_U), (0.183, R_U), (0.185, 0.0138), (0.185, TENON_R), (0.203, TENON_R)]
LOWER_OUT = [(0.0, 0.0160), (0.010, 0.0160), (0.014, R_L), (0.225, R_L), (0.235, 0.0156), (0.237, R_L), (0.237, TENON_R), (0.255, TENON_R)]
LOWER_IN = [(0.255, BORE), (0.018, BORE), (0.018, SOCKET_R), (0.0, SOCKET_R)]
BARREL_OUT = [(0.0, 0.0155), (0.003, 0.0165), (0.008, 0.0165), (0.011, 0.0152), (0.022, 0.0168), (0.0325, 0.0178), (0.043, 0.0168), (0.054, 0.0152), (0.057, 0.0165), (0.062, 0.0165), (0.065, 0.0155)]
BARREL_IN = [(0.065, SOCKET_R), (0.047, SOCKET_R), (0.047, BORE), (0.018, BORE), (0.018, SOCKET_R), (0.0, SOCKET_R)]
BELL_OUT = [(0.0, 0.0165), (0.018, 0.0165), (0.022, 0.0150), (0.050, 0.0175), (0.075, 0.0245), (0.090, 0.0330), (0.098, 0.0385), (0.101, 0.0400)]
BELL_IN = [(0.101, 0.0372), (0.090, 0.0290), (0.075, 0.0200), (0.050, 0.0125), (0.022, SOCKET_R), (0.0, SOCKET_R)]
MP_SECTIONS = [(0.0, -0.0090, 0.0, 0.0015, 0.0065), (0.012, -0.0060, 0.0, 0.0045, 0.0085), (0.030, -0.0015, 0.0, 0.0095, 0.0105), (0.045, 0.0, 0.0, 0.0125, 0.0125), (L_MP_VIS, 0.0, 0.0, 0.0140, 0.0140)]

WOOD = dict(region="grenadilla", tone=0.88)
KEY = dict(material="silver-plate-worn", region="keywork", role="detail", tone=0.15, pen=0.2)
SHELL = dict(material="case-ply-leatherette", region="case-shell", tone=0.8)
PLUSH = dict(material="plush-lining", region="case-lining", tone=0.45)
HARD = dict(material="nickel-hardware", region="case-hardware", role="detail", tone=0.25, pen=0.2)
TEX = dict(role="texture", flags={"texture": True})


def cframe(x, y, z):
    """📦️ World point of the rest pose in the frame of the case bone (origin on the handle grip)."""
    return (x - GRIP[0], y - GRIP[1], z - GRIP[2])


def lframe(x, y, z):
    """🗃️ World point of the closed lid in the frame of the lid bone (origin on the hinge line)."""
    return (x - HINGE[0], y - HINGE[1], z - HINGE[2])


def cbox(pid, lo, hi, **kw):
    """🧳️ A box part of the case bone from world corners of the rest pose."""
    return Part(pid, "case", kw.pop("material"), "box", {"lo": cframe(*lo), "hi": cframe(*hi)}, **kw)


def lbox(pid, lo, hi, **kw):
    """🗄️ A box part of the lid bone from world corners of the closed lid."""
    return Part(pid, "lid", kw.pop("material"), "box", {"lo": lframe(*lo), "hi": lframe(*hi)}, **kw)


def cface(pid, outline, proud0, proud1, **kw):
    """🏷️ A flat part on the front wall of the case: a world (x, y) outline extruded from `proud0` to `proud1` metres in front of the wall."""
    return Part(pid, "case", kw.pop("material"), "pw", {"profile": [cframe(x, y, 0)[:2] for x, y in outline], "w0": -HZ - proud1 - GRIP[2], "w1": -HZ - proud0 - GRIP[2], "z0": -HZ - proud1, "z1": -HZ - proud0}, **kw)


def askew(outline, centre, deg):
    """🧭️ An (x, y) outline about its own origin, turned by `deg` and set on `centre`."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return [(centre[0] + x * c - y * s, centre[1] + x * s + y * c) for x, y in outline]


def cpoly(x0, x1, z0, z1, frame=cframe):
    """🗺️ A plan rectangle of world x and z in the (u, w) plane of the case or lid bone."""
    return [frame(x, 0, z)[0::2] for x, z in rect(x0, x1, z0, z1)]


def box_mass(lo, hi, rho):
    """⚖️ Mass and centre of a solid box."""
    return abs((hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2])) * rho, tuple((a + b) / 2 for a, b in zip(lo, hi))


def turned(pid, bone, outer, inner, com_u, **kw):
    """🪵️ A turned hollow grenadilla part with its mass from the swept loop."""
    loop = shell(outer, inner)
    return Part(pid, bone, "grenadilla", "ru", {"profile": loop, "outline": half_outline(outer)}, region="grenadilla", tone=0.88, mass=loop_volume(loop) * RHO_GREN, com=(com_u, 0.0, 0.0), member=bone, **kw)


def cup(pid, bone, u, w, v0, v1, r, mass=0.0, **kw):
    """🥄️ A key cup, ring or pad as an upright capsule."""
    return Part(pid, bone, KEY["material"], "cap_v", {"u": u, "w": w, "v0": v0, "v1": v1, "r": r}, region="keywork", role="detail", tone=0.15, pen=0.2, mass=1.4 * mass, com=(u, (v0 + v1) / 2, w), **kw)


def kbox(pid, bone, lo, hi, mass=0.0, **kw):
    """🎚️ A key lever, touch piece or rest as a box."""
    return Part(pid, bone, KEY["material"], "box", {"lo": lo, "hi": hi}, region="keywork", role="detail", tone=0.15, pen=0.2, mass=1.4 * mass, com=tuple((a + b) / 2 for a, b in zip(lo, hi)), **kw)


def tone_hole(pid, bone, u, r_body, r=0.0038, side=1):
    """🕳️ The dark mouth of a tone hole on the key side (side 1) or the thumb side (side -1)."""
    v0, v1 = (r_body - 0.001, r_body + 0.0031) if side > 0 else (-r_body - 0.0034, -r_body + 0.001)
    return Part(pid, bone, "grenadilla", "cap_v", {"u": u, "w": 0.0, "v0": v0, "v1": v1, "r": r}, role="texture", tone=0.98, flags={"texture": True}, filled=True, pen=0.2, group=1)


def cork(pid, bone, u0, u1):
    """🍾️ A tenon cork, compressed and dark with grease."""
    loop = [(u0, TENON_R - 0.0002), (u1, TENON_R - 0.0002), (u1, TENON_R + 0.0005), (u0, TENON_R + 0.0005), (u0, TENON_R - 0.0002)]
    return Part(pid, bone, "cork-greased", "ru", {"profile": loop, "outline": [(u0, 0.0), (u0, TENON_R + 0.0005), (u1, TENON_R + 0.0005), (u1, 0.0)]}, role="texture", tone=0.55, flags={"texture": True}, filled=True, group=1)


# ---------------------------------------------------------------- the clarinet, one hand-drawn list per scale
def clarinet_50():
    """🎷️ The five parts at 1:50: turned hollow joints with tenons and sockets, the Boehm keywork as cups, rings, levers and rods, mouthpiece with reed and ligature, and the traces of use."""
    P = []
    mv = sum((b[0] - a[0]) * math.pi * (a[3] * a[4] + b[3] * b[4]) / 2 for a, b in zip(MP_SECTIONS, MP_SECTIONS[1:])) * 0.72
    P.append(Part("mouthpiece-body", "mouthpiece", "ebonite", "loft", {"sections": MP_SECTIONS}, region="mouthpiece", tone=0.93, mass=mv * RHO_EBONITE, com=(0.045, 0.0, 0.0), member="mouthpiece"))
    P.append(Part("mouthpiece-tenon", "mouthpiece", "ebonite", "ru", {"profile": [(L_MP_VIS, TENON_R), (L_MP, TENON_R)]}, region="mouthpiece", tone=0.93, mass=math.pi * (TENON_R ** 2 - BORE ** 2) * 0.017 * RHO_EBONITE, com=(0.080, 0.0, 0.0)))
    P.append(cork("mouthpiece-cork", "mouthpiece", L_MP_VIS + 0.003, L_MP - 0.002))
    P.append(Part("reed", "mouthpiece", "cane-reed", "box", {"lo": (0.0005, -0.0128, -0.0062), "hi": (0.058, -0.0105, 0.0062)}, region="mouthpiece", role="detail", tone=0.3, pen=0.2, mass=0.001, com=(0.03, -0.0115, 0.0)))
    P.append(Part("ligature", "mouthpiece", KEY["material"], "ru", {"profile": [(0.024, 0.0128), (0.046, 0.0148)]}, region="keywork", role="detail", tone=0.15, pen=0.2, mass=0.024, com=(0.035, 0.0, 0.0)))
    P.append(kbox("ligature-screws", "mouthpiece", (0.028, -0.0185, -0.004), (0.042, -0.012, 0.004), mass=0.004))
    P.append(Part("bite-marks", "mouthpiece", "ebonite", "box", {"lo": (0.005, -0.0045, -0.004), "hi": (0.016, -0.0005, 0.004)}, tone=0.6, **TEX))

    P.append(turned("barrel-body", "barrel", BARREL_OUT, BARREL_IN, 0.0325))
    for i, u in enumerate((0.003, 0.057)):
        P.append(Part(f"barrel-ring-{i + 1}", "barrel", KEY["material"], "ru", {"profile": [(u, 0.0172), (u + 0.005, 0.0172)]}, region="keywork", role="detail", tone=0.15, pen=0.2, mass=0.005, com=(u + 0.0025, 0.0, 0.0)))

    P.append(turned("upper-body", "upper-joint", UPPER_OUT, [(0.203, BORE), (-0.017, BORE)], 0.093))
    P.append(cork("upper-cork-top", "upper-joint", -0.014, -0.003))
    P.append(cork("upper-cork-bottom", "upper-joint", 0.188, 0.200))
    P.append(cup("throat-a-cup", "a-key", -0.018, 0.0, -0.004, 0.0015, 0.006, mass=0.004))
    P.append(kbox("throat-a-lever", "a-key", (-0.018, -0.001, -0.0025), (0.022, 0.0015, 0.0025), mass=0.003))
    P.append(kbox("throat-a-touch", "a-key", (0.012, -0.001, -0.0045), (0.024, 0.002, 0.0045), mass=0.002))
    P.append(cup("gsharp-cup", "upper-joint", 0.053, 0.0085, 0.0105, 0.0160, 0.0055, mass=0.004))
    P.append(kbox("gsharp-lever", "upper-joint", (0.053, 0.0130, 0.0060), (0.082, 0.0155, 0.0100), mass=0.003))
    P.append(cup("register-cup", "register-key", -0.046, 0.0, -0.0015, 0.0032, 0.0045, mass=0.003))
    P.append(kbox("register-lever", "register-key", (-0.046, -0.0012, -0.0022), (0.036, 0.0012, 0.0022), mass=0.004))
    P.append(kbox("register-touch", "register-key", (0.028, -0.002, -0.006), (0.042, 0.0012, 0.006), mass=0.002))
    P.append(cup("thumb-ring", "upper-joint", 0.118, 0.0, -R_U - 0.003, -R_U + 0.0005, 0.0068, mass=0.003))
    P.append(tone_hole("thumb-hole", "upper-joint", 0.118, R_U, side=-1))
    for i, u in enumerate((0.096, 0.120)):
        P.append(cup(f"ring-{i + 1}", "upper-joint", u, 0.0, R_U - 0.0005, R_U + 0.0028, 0.0072, mass=0.003))
    for i, u in enumerate((0.096, 0.120, 0.146)):
        P.append(tone_hole(f"hole-{i + 1}", "upper-joint", u, R_U, 0.0038 if i < 2 else 0.0042))
    P.append(Part("upper-rod", "upper-joint", KEY["material"], "cap_u", {"u0": 0.086, "u1": 0.130, "v": 0.0078, "w": 0.0141, "r": 0.0016}, region="keywork", role="detail", tone=0.15, pen=0.2, mass=0.004, com=(0.108, 0.0078, 0.0141)))
    P.append(kbox("trill-lever-1", "upper-joint", (0.046, 0.0055, -R_U - 0.0040), (0.189, 0.0085, -R_U - 0.0012), mass=0.014))
    P.append(kbox("trill-lever-2", "upper-joint", (0.076, 0.0005, -R_U - 0.0040), (0.189, 0.0035, -R_U - 0.0012), mass=0.011))
    P.append(kbox("trill-cup-1", "upper-joint", (0.042, 0.0040, -R_U - 0.0045), (0.054, 0.0120, -R_U + 0.0020), mass=0.004))
    P.append(kbox("trill-cup-2", "upper-joint", (0.072, -0.0010, -R_U - 0.0045), (0.084, 0.0070, -R_U + 0.0020), mass=0.004))
    P.append(cup("csharp-cup", "upper-joint", 0.168, 0.006, 0.0125, 0.0180, 0.0058, mass=0.004))
    P.append(kbox("csharp-lever", "upper-joint", (0.150, 0.0120, 0.0080), (0.168, 0.0150, 0.0120), mass=0.003))
    P.append(kbox("csharp-touch", "upper-joint", (0.140, 0.0060, R_U - 0.0010), (0.160, 0.0095, R_U + 0.0080), mass=0.005))
    P.append(Part("worn-csharp-touch", "upper-joint", "nickel-silver-bare", "box", {"lo": (0.143, 0.0093, R_U + 0.0005), "hi": (0.157, 0.0099, R_U + 0.0070)}, tone=0.4, **TEX, group=2))
    P.append(Part("worn-register-touch", "register-key", "nickel-silver-bare", "box", {"lo": (0.030, -0.0026, -0.0045), "hi": (0.040, -0.0019, 0.0045)}, tone=0.4, **TEX, group=2))

    P.append(turned("lower-body", "lower-joint", LOWER_OUT, LOWER_IN, 0.125))
    P.append(Part("lower-ring", "lower-joint", KEY["material"], "ru", {"profile": [(0.0005, 0.0172), (0.0065, 0.0172)]}, region="keywork", role="detail", tone=0.15, pen=0.2, mass=0.006, com=(0.0035, 0.0, 0.0)))
    P.append(cork("lower-cork", "lower-joint", 0.240, 0.252))
    P.append(cup("ring-pad-cup", "lower-joint", 0.028, -0.004, R_L - 0.001, R_L + 0.0045, 0.006, mass=0.005))
    for i, u in enumerate((0.050, 0.076, 0.102)):
        P.append(cup(f"ring-{i + 3}", "lower-joint", u, 0.0, R_L - 0.0005, R_L + 0.0028, 0.0075, mass=0.004))
        P.append(tone_hole(f"hole-{i + 4}", "lower-joint", u, R_L, 0.0040))
    P.append(Part("lower-rod", "lower-joint", KEY["material"], "cap_u", {"u0": 0.022, "u1": 0.110, "v": 0.0082, "w": -0.0148, "r": 0.0016}, region="keywork", role="detail", tone=0.15, pen=0.2, mass=0.007, com=(0.066, 0.0082, -0.0148)))
    P.append(cup("cup-ab", "lower-joint", 0.144, -0.008, 0.0118, 0.0175, 0.0068, mass=0.009))
    for name, u in (("fsharp", 0.166), ("e", 0.190), ("f", 0.214)):
        P.append(cup(f"cup-{name}", "lower-joint", u, 0.003, R_L - 0.001, R_L + 0.0050, 0.0085, mass=0.011))
    P.append(Part("low-rod", "lower-joint", KEY["material"], "cap_u", {"u0": 0.150, "u1": 0.224, "v": 0.0090, "w": 0.0140, "r": 0.0016}, region="keywork", role="detail", tone=0.15, pen=0.2, mass=0.006, com=(0.187, 0.009, 0.014)))
    P.append(kbox("rh-touches", "lower-joint", (0.112, 0.0080, -0.0190), (0.140, 0.0125, -0.0050), mass=0.016))
    P.append(kbox("rh-touch-low", "lower-joint", (0.126, 0.0030, -0.0210), (0.146, 0.0075, -0.0120), mass=0.008))
    P.append(kbox("lh-lever-1", "lower-joint", (-0.006, 0.0040, R_L + 0.0008), (0.165, 0.0070, R_L + 0.0036), mass=0.016))
    P.append(kbox("lh-lever-2", "lower-joint", (0.006, -0.0030, R_L + 0.0008), (0.190, 0.0000, R_L + 0.0036), mass=0.016))
    P.append(kbox("lh-touches", "lower-joint", (-0.008, -0.0040, R_L + 0.0036), (0.018, 0.0090, R_L + 0.0085), mass=0.010))
    P.append(kbox("thumb-rest-plate", "lower-joint", (0.060, -R_L - 0.0030, -0.0065), (0.086, -R_L + 0.0008, 0.0065), mass=0.008))
    P.append(kbox("thumb-rest-hook", "lower-joint", (0.080, -R_L - 0.0120, -0.0065), (0.086, -R_L - 0.0030, 0.0065), mass=0.006))
    P.append(Part("worn-rh-touches", "lower-joint", "nickel-silver-bare", "box", {"lo": (0.115, 0.0123, -0.0175), "hi": (0.137, 0.0129, -0.0065)}, tone=0.4, **TEX, group=2))
    P.append(Part("worn-lh-touches", "lower-joint", "nickel-silver-bare", "box", {"lo": (-0.006, 0.0088, R_L + 0.0042), "hi": (0.016, 0.0094, R_L + 0.0080)}, tone=0.4, **TEX, group=2))
    P.append(Part("polished-thumb-wood", "lower-joint", "grenadilla-polished", "box", {"lo": (0.040, -R_L - 0.0004, -0.007), "hi": (0.060, -R_L + 0.003, 0.007)}, tone=0.7, **TEX, group=2))

    P.append(turned("bell-body", "bell", BELL_OUT, BELL_IN, 0.060))
    P.append(Part("bell-ring", "bell", KEY["material"], "ru", {"profile": [(0.0005, 0.0178), (0.0065, 0.0178)]}, region="keywork", role="detail", tone=0.15, pen=0.2, mass=0.007, com=(0.0035, 0.0, 0.0)))
    return P


def clarinet_100():
    """🎵️ The five parts at 1:100: hollow joints without ring profiles, the keywork as one strip of cups on the key side and one strip of levers on a flank of each joint."""
    P = []
    P.append(Part("mouthpiece-body", "mouthpiece", "ebonite", "loft", {"sections": [(0.0, -0.008, 0.0, 0.002, 0.0065), (0.035, -0.001, 0.0, 0.0105, 0.011), (L_MP_VIS, 0.0, 0.0, 0.014, 0.014), (L_MP, 0.0, 0.0, TENON_R, TENON_R)]}, region="mouthpiece", tone=0.93, member="mouthpiece"))
    P.append(Part("ligature", "mouthpiece", KEY["material"], "ru", {"profile": [(0.024, 0.0130), (0.046, 0.0150)]}, region="keywork", role="detail", tone=0.15, pen=0.2))
    P.append(turned("barrel-body", "barrel", [(0.0, 0.0165), (0.0325, 0.0178), (0.065, 0.0165)], [(0.065, SOCKET_R), (0.0, SOCKET_R)], 0.0325))
    P.append(turned("upper-body", "upper-joint", [(-0.017, TENON_R), (0.0, TENON_R), (0.0, R_U), (0.185, R_U), (0.185, TENON_R), (0.203, TENON_R)], [(0.203, BORE), (-0.017, BORE)], 0.093))
    P.append(kbox("upper-keys", "upper-joint", (0.036, R_U - 0.002, -0.008), (0.176, R_U + 0.005, 0.008)))
    P.append(kbox("upper-side-keys", "upper-joint", (0.046, 0.0, -R_U - 0.004), (0.189, 0.008, -R_U + 0.001)))
    P.append(turned("lower-body", "lower-joint", [(0.0, 0.0165), (0.012, 0.0165), (0.012, R_L), (0.237, R_L), (0.237, TENON_R), (0.255, TENON_R)], [(0.255, BORE), (0.018, BORE), (0.018, SOCKET_R), (0.0, SOCKET_R)], 0.125))
    P.append(kbox("lower-keys", "lower-joint", (0.024, R_L - 0.002, -0.009), (0.222, R_L + 0.005, 0.009)))
    P.append(kbox("lower-side-keys", "lower-joint", (-0.006, -0.003, R_L - 0.001), (0.180, 0.007, R_L + 0.006)))
    P.append(turned("bell-body", "bell", [(0.0, 0.0172), (0.020, 0.0160), (0.055, 0.0185), (0.085, 0.0300), (0.101, 0.0400)], [(0.101, 0.0370), (0.085, 0.0260), (0.055, 0.0140), (0.0, SOCKET_R)], 0.060))
    return P


def clarinet_200():
    """🎶️ The five parts at 1:200: one turned body per part at 30 mm or more, the bell still hollow, no keywork."""
    P = []
    P.append(Part("mouthpiece-body", "mouthpiece", "ebonite", "loft", {"sections": [(0.0, -0.006, 0.0, 0.0045, 0.008), (0.040, 0.0, 0.0, 0.015, 0.015), (L_MP, 0.0, 0.0, 0.015, 0.015)]}, region="mouthpiece", tone=0.93, member="mouthpiece"))
    P.append(Part("barrel-body", "barrel", "grenadilla", "ru", {"profile": [(0.0, 0.0170), (0.0325, 0.0178), (0.065, 0.0170)]}, member="barrel", **WOOD))
    P.append(Part("upper-body", "upper-joint", "grenadilla", "ru", {"profile": [(0.0, 0.0150), (0.185, 0.0150)]}, member="upper-joint", region=["grenadilla", "keywork"], tone=0.8))
    P.append(Part("lower-body", "lower-joint", "grenadilla", "ru", {"profile": [(0.0, 0.0165), (0.012, 0.0155), (0.237, 0.0155)]}, member="lower-joint", region=["grenadilla", "keywork"], tone=0.8))
    P.append(turned("bell-body", "bell", [(0.0, 0.0165), (0.030, 0.0160), (0.075, 0.0245), (0.101, 0.0400)], [(0.101, 0.0365), (0.075, 0.0200), (0.030, SOCKET_R), (0.0, SOCKET_R)], 0.060))
    return P


def clarinet_500():
    """🎹️ The five parts at 1:500, widened for the 75 mm feature: each part is a block of its true length and 75 mm across that lies inside the tray, the bell a block of 100 mm that stands proud of it."""
    P = []
    for name, u0, u1, half_w in (("mouthpiece", 0.0, L_MP, 0.0375), ("barrel", -0.005, 0.070, 0.0375), ("upper-joint", 0.0, L_UPPER, 0.0375), ("lower-joint", 0.0, L_LOWER, 0.0375)):
        ay = REST[name][1]
        material, region, tone = ("ebonite", "mouthpiece", 0.93) if name == "mouthpiece" else ("grenadilla", ["grenadilla", "keywork"] if "joint" in name else "grenadilla", 0.88)
        P.append(Part(f"{name.split('-')[0]}-body", name, material, "box", {"lo": (u0, 0.002 - ay, -half_w), "hi": (u1, 0.077 - ay, half_w)}, region=region, tone=tone, flags={"envelope": True}, member=name))
    P.append(Part("bell-body", "bell", "grenadilla", "box", {"lo": (0.0, -0.050, -0.050), "hi": (L_BELL, 0.050, 0.050)}, region="grenadilla", tone=0.88, flags={"envelope": True}, member="bell"))
    return P


# ---------------------------------------------------------------- the double case, one hand-drawn list per scale
def bed_holes(names):
    """🕳️ The recess cut-outs of the bed as (u, w) rectangles of the case bone."""
    return [cpoly(*HOLES[n]) for n in names]


def case_50():
    """🧳️ The double case at 1:50: panel by panel, the plush pad and the bed with the five occupied recesses of the B flat clarinet, the four empty ones of the missing A clarinet and the accessory compartment, the hardware, the cork grease, the swab and the traces of use."""
    P = []
    for pid, lo, hi in [("bottom", (-HX, 0.0, -HZ), (HX, SH, HZ)), ("wall-front", (-HX, SH, -HZ), (HX, HB, -ZI)), ("wall-back", (-HX, SH, ZI), (HX, HB, HZ)), ("wall-left-end", (-HX, SH, -ZI), (-XI, HB, ZI)), ("wall-right-end", (XI, SH, -ZI), (HX, HB, ZI))]:
        m, c = box_mass(lo, hi, RHO_PLY)
        P.append(cbox(pid, lo, hi, flags={"sheet": pid == "bottom"}, mass=m, com=cframe(*c), member="case", pens={"elevation": 0.3, "front": 0.3}, **SHELL))
    m, c = box_mass((-XI, SH, -ZI), (XI, PAD_TOP, ZI), RHO_PAD)
    P.append(cbox("pad", (-XI, SH, -ZI), (XI, PAD_TOP, ZI), flags={"sheet": True}, mass=m, com=cframe(*c), member="case", hatch=("plush", ("plan",)), **dict(PLUSH, tone=0.55)))
    area = 4 * XI * ZI - sum((h[1] - h[0]) * (h[3] - h[2]) for h in HOLES.values())
    P.append(Part("bed", "case", "plush-lining", "pv", {"profile": cpoly(-XI, XI, -ZI, ZI), "holes": bed_holes(HOLES), "v0": PAD_TOP - GRIP[1], "v1": BED_TOP - GRIP[1]}, region="case-lining", tone=0.4, mass=area * (BED_TOP - PAD_TOP) * RHO_BED, com=cframe(0, 0.023, 0), member="case", pens={"plan": 0.18}))
    for i, x in enumerate((-0.125, 0.125)):
        P.append(cbox(f"latch-{i + 1}", (x - 0.015, 0.036, -HZ - 0.005), (x + 0.015, HB, -HZ), mass=0.035, com=cframe(x, 0.05, -HZ - 0.002), **HARD))
        P.append(lbox(f"hasp-{i + 1}", (x - 0.011, HB, -HZ - 0.004), (x + 0.011, HB + 0.016, -HZ), mass=0.012, com=lframe(x, HB + 0.008, -HZ - 0.002), **HARD))
        P.append(Part(f"hinge-{i + 1}", "case", "nickel-hardware", "cap_u", {"u0": x - 0.025 - GRIP[0], "u1": x + 0.025 - GRIP[0], "v": HB - GRIP[1], "w": HZ + 0.003 - GRIP[2], "r": 0.004}, region="case-hardware", role="detail", tone=0.25, pen=0.2, mass=0.022, com=cframe(x, HB, HZ + 0.003)))
    P.append(Part("handle-grip", "case", "handle-leather", "cap_u", {"u0": HX - 0.055, "u1": HX + 0.055, "v": 0.0, "w": 0.0, "r": 0.008}, region="case-hardware", tone=0.7, mass=0.045, com=(HX, 0, 0)))
    P.append(Part("handle-tape", "case", "cloth-tape", "cap_u", {"u0": HX - 0.030, "u1": HX + 0.022, "v": 0.0, "w": 0.0, "r": 0.0097}, region="case-hardware", role="detail", tone=0.2, pen=0.2, mass=0.006, com=(HX, 0, 0), group=1))
    for i, x in enumerate((-0.062, 0.048)):
        P.append(cbox(f"handle-post-{i + 1}", (x, GRIP[1] - 0.007, GRIP[2]), (x + 0.014, GRIP[1] + 0.007, -HZ), mass=0.014, com=cframe(x + 0.007, GRIP[1], -HZ - 0.011), **HARD))
    P.append(cbox("scuffed-front-edge", (-HX + 0.004, 0.0, -HZ - 0.0004), (HX - 0.004, 0.010, -HZ), material="leatherette-scuffed", region="case-shell", tone=0.45, hatch=("scuff", ("elevation",)), views=("elevation",), **TEX))
    for i, x in enumerate((-HX, HX - 0.022)):
        P.append(cbox(f"scuffed-corner-{i + 1}", (x, 0.0, -HZ - 0.0004), (x + 0.022, 0.024, -HZ), material="leatherette-scuffed", region="case-shell", tone=0.45, hatch=("scuff", ("elevation",)), views=("elevation",), **TEX))
    P.append(cbox("scuffed-end", (HX, 0.0, -HZ + 0.004), (HX + 0.0004, 0.012, HZ - 0.004), material="leatherette-scuffed", region="case-shell", tone=0.45, hatch=("scuff", ("front",)), views=("front",), **TEX))
    P.append(cface("sticker-ghost", askew(GHOST, GHOST_AT, GHOST_DEG), 0.0, 0.0004, material="leatherette-scuffed", region="case-shell", tone=0.55, views=("elevation",), pen=0.13, **TEX))
    P.append(cface("sticker-scrap", askew(GHOST_SCRAP, GHOST_AT, GHOST_DEG), 0.0004, 0.0006, material="paper-label", region="case-shell", tone=0.05, views=("elevation",), filled=True, pen=0.1, group=1, **TEX))
    for i, (x0, x1, y) in enumerate(GHOST_GLUE):
        P.append(cface(f"sticker-glue-{i + 1}", askew([(x0, y - 0.0003), (x1, y - 0.0003), (x1, y + 0.0003), (x0, y + 0.0003)], GHOST_AT, GHOST_DEG), 0.0004, 0.0005, material="leatherette-scuffed", tone=0.3, views=("elevation",), solid3d=False, **TEX))
    P.append(cbox("front-seam", (-HX + 0.003, HB - 0.0045, -HZ - 0.0003), (HX - 0.003, HB - 0.004, -HZ), material="case-ply-leatherette", tone=0.95, views=("elevation",), solid3d=False, **TEX))
    P.append(cbox("end-seam", (HX, HB - 0.0045, -HZ + 0.003), (HX + 0.0003, HB - 0.004, HZ - 0.003), material="case-ply-leatherette", tone=0.95, views=("front",), solid3d=False, **TEX))
    P.append(cbox("swab", SWAB[0], SWAB[1], material="cotton-swab", region="accessories", tone=0.3, mass=0.020, com=cframe(-0.150, 0.021, 0.092), pens={"plan": 0.2}))
    P.append(cbox("swab-fold", (-0.186, 0.030, 0.090), (-0.114, 0.0303, 0.0905), material="cotton-swab", tone=0.7, views=("plan",), solid3d=False, **TEX))
    top0 = HB + HLID - SH
    lid = dict(SHELL, tone=0.84)
    for pid, lo, hi in [("lid-top", (-HX, top0, -HZ), (HX, HB + HLID, HZ)), ("lid-rim-front", (-HX, HB, -HZ), (HX, top0, -ZI)), ("lid-rim-back", (-HX, HB, ZI), (HX, top0, HZ)), ("lid-rim-left-end", (-HX, HB, -ZI), (-XI, top0, ZI)), ("lid-rim-right-end", (XI, HB, -ZI), (HX, top0, ZI))]:
        m, c = box_mass(lo, hi, RHO_PLY)
        P.append(lbox(pid, lo, hi, flags={"sheet": pid == "lid-top"}, mass=m, com=lframe(*c), member="lid", pens={"elevation": 0.3, "front": 0.3}, **lid))
    m, c = box_mass((-XI, top0 - LINING, -ZI), (XI, top0, ZI), RHO_PAD)
    P.append(lbox("lid-lining", (-XI, top0 - LINING, -ZI), (XI, top0, ZI), flags={"sheet": True}, mass=m, com=lframe(*c), hatch=("plush", ("elevation",)), **PLUSH))
    P.append(lbox("inventory-label", (0.090, top0 - LINING - 0.0004, -0.060), (0.170, top0 - LINING, -0.010), material="paper-label", region="case-lining", tone=0.05, views=("elevation",), filled=True, pen=0.1, group=1, **TEX))
    P.append(lbox("lining-crease", (-XI + 0.010, top0 - LINING - 0.0003, -0.0005), (XI - 0.010, top0 - LINING, 0.0005), material="plush-lining", tone=0.8, views=("elevation",), solid3d=False, group=1, **TEX))
    P.append(Part("cork-grease-tube", "cork-grease", "pp-tube", "ru", {"profile": [(0.0, 0.0080), (0.0015, 0.0095), (0.040, 0.0095)]}, region="accessories", tone=0.1, mass=0.016, com=(0.02, 0, 0)))
    P.append(Part("cork-grease-cap", "cork-grease", "pp-tube", "ru", {"profile": [(0.040, 0.0098), (0.061, 0.0098), (0.062, 0.0090)]}, region="accessories", role="detail", tone=0.6, pen=0.2, mass=0.004, com=(0.051, 0, 0)))
    return P


def wall_boxes(bone, y0, y1, **kw):
    """🔲️ The four walls of the base or the rims of the lid as panels at their true 7 mm."""
    make, prefix = (cbox, "wall") if bone == "case" else (lbox, "lid-rim")
    spans = [("front", (-HX, y0, -HZ), (HX, y1, -ZI)), ("back", (-HX, y0, ZI), (HX, y1, HZ)), ("left-end", (-HX, y0, -ZI), (-XI, y1, ZI)), ("right-end", (XI, y0, -ZI), (HX, y1, ZI))]
    return [make(f"{prefix}-{n}", lo, hi, member=bone, material="case-ply-leatherette", region="case-shell", **kw) for n, lo, hi in spans]


def case_100():
    """💼️ The double case at 1:100: floor, pad and lid as declared sheets, the walls as hollow extrusions, the bed with one trough per clarinet, handle, hinge line, grease tube and swab."""
    P = [cbox("bottom", (-HX, 0.0, -HZ), (HX, SH, HZ), flags={"sheet": True}, member="case", **SHELL),
         *wall_boxes("case", SH, HB, tone=0.8, pens={"elevation": 0.25, "front": 0.25}),
         cbox("pad", (-XI, SH, -ZI), (XI, PAD_TOP, ZI), flags={"sheet": True}, member="case", **dict(PLUSH, tone=0.55)),
         Part("bed", "case", "plush-lining", "pv", {"profile": cpoly(-XI, XI, -ZI, ZI), "holes": [cpoly(-0.201, 0.201, -0.133, -0.004), cpoly(-0.201, 0.201, 0.004, 0.133)], "v0": PAD_TOP - GRIP[1], "v1": BED_TOP - GRIP[1]}, region="case-lining", tone=0.4, member="case"),
         Part("handle-grip", "case", "handle-leather", "cap_u", {"u0": HX - 0.055, "u1": HX + 0.055, "v": 0.0, "w": 0.0, "r": 0.008}, region="case-hardware", tone=0.7),
         Part("hinge-line", "case", "nickel-hardware", "cap_u", {"u0": 0.06, "u1": CL - 0.06, "v": HB - GRIP[1], "w": HZ + 0.003 - GRIP[2], "r": 0.004}, region="case-hardware", role="detail", tone=0.25, pen=0.2, flags={"slender": True}),
         cbox("swab", SWAB[0], SWAB[1], material="cotton-swab", region="accessories", tone=0.3),
         Part("cork-grease-tube", "cork-grease", "pp-tube", "ru", {"profile": [(0.0, 0.0095), (0.062, 0.0095)]}, region="accessories", tone=0.1)]
    for i, x in enumerate((-0.062, 0.048)):
        P.append(cbox(f"handle-post-{i + 1}", (x, GRIP[1] - 0.008, GRIP[2]), (x + 0.015, GRIP[1] + 0.008, -HZ), **dict(HARD, pen=0.2)))
    top0 = HB + HLID - SH
    P.append(lbox("lid-top", (-HX, top0, -HZ), (HX, HB + HLID, HZ), flags={"sheet": True}, member="lid", **dict(SHELL, tone=0.84)))
    P += wall_boxes("lid", HB, top0, tone=0.84, pens={"elevation": 0.25, "front": 0.25})
    P.append(lbox("lid-lining", (-XI, top0 - LINING, -ZI), (XI, top0, ZI), flags={"sheet": True}, **PLUSH))
    return P


def case_200():
    """🧰️ The double case at 1:200: an open tray of floor, pad and wall ring, the lid of top, lining and rim ring, the handle widened to a 30 mm lug."""
    top0 = HB + HLID - SH
    return [cbox("bottom", (-HX, 0.0, -HZ), (HX, SH, HZ), flags={"sheet": True}, member="case", **SHELL),
            *wall_boxes("case", SH, HB, tone=0.8),
            cbox("pad", (-XI, SH, -ZI), (XI, PAD_TOP, ZI), flags={"sheet": True}, member="case", material="plush-lining", region=["case-lining", "accessories"], tone=0.55),
            cbox("handle-grip", (-0.055, GRIP[1] - 0.015, -HZ - 0.030), (0.055, GRIP[1] + 0.015, -HZ), material="handle-leather", region="case-hardware", tone=0.7),
            lbox("lid-top", (-HX, top0, -HZ), (HX, HB + HLID, HZ), flags={"sheet": True}, member="lid", **dict(SHELL, tone=0.84)),
            *wall_boxes("lid", HB, top0, tone=0.84),
            lbox("lid-lining", (-XI, top0 - LINING, -ZI), (XI, top0, ZI), flags={"sheet": True}, **PLUSH)]


T500 = 0.078


def case_500():
    """📦️ The double case at 1:500, widened for the 75 mm feature: the base a filled tray 78 mm high, the lid a slab 75 mm thick."""
    return [cbox("tray", (-HX, 0.0, -HZ), (HX, T500, HZ), member="case", material="case-ply-leatherette", region=["case-shell", "case-lining", "accessories"], tone=0.8),
            cbox("handle-grip", (-0.055, 0.0, -HZ - 0.032), (0.055, 0.075, -HZ + 0.043), material="handle-leather", region="case-hardware", tone=0.7),
            lbox("lid-slab", (-HX, HB + HLID - 0.075, -HZ), (HX, HB + HLID, HZ), member="lid", **dict(SHELL, tone=0.84))]


def parts(s):
    """📋️ Every part of scale 1:s; the case first, then the clarinet from the mouthpiece to the bell."""
    return {50: case_50, 100: case_100, 200: case_200, 500: case_500}[s]() + {50: clarinet_50, 100: clarinet_100, 200: clarinet_200, 500: clarinet_500}[s]()


# ---------------------------------------------------------------- rig
def mul(a, b):
    """✖️ Product of two 3 x 3 matrices."""
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def rot(a, b, t):
    """🧭️ The rest or offset rotation of a bone: about w by the angle, then about v by the abduction, then about u by the twist (columns are the images of u, v, w)."""
    ca, sa, cb, sb, ct, st = math.cos(math.radians(a)), math.sin(math.radians(a)), math.cos(math.radians(b)), math.sin(math.radians(b)), math.cos(math.radians(t)), math.sin(math.radians(t))
    return mul(mul([[ca, -sa, 0], [sa, ca, 0], [0, 0, 1]], [[cb, 0, -sb], [0, 1, 0], [sb, 0, cb]]), [[1, 0, 0], [0, ct, st], [0, -st, ct]])


def bone(bid, parent, en, de, x, y, z, angle, length, joint, twist=None):
    """🦴️ One bone."""
    b = {"id": bid, "parent": parent, "title": T(en, de), "x": r6(x), "y": r6(y)}
    if z:
        b["z"] = r6(z)
    b["angleDeg"] = r6(angle)
    if twist:
        b["twistDeg"] = r6(twist)
    b.update({"lengthM": r6(length), "joint": joint})
    return b


FIXED = {"type": "fixed"}
PART_TEXT = {
    "mouthpiece": ("Ebonite mouthpiece from its tip to the tenon, reed side down in its recess", "Ebonit-Mundstück von der Spitze zum Zapfen, Blattseite unten in seiner Mulde"),
    "barrel": ("Barrel from the mouthpiece socket to the socket of the upper joint", "Birne von der Mundstückhülse zur Hülse des Oberstücks"),
    "upper-joint": ("Upper joint from its shoulder to the lower tenon, keys up in its recess", "Oberstück von der Schulter zum unteren Zapfen, Klappen oben in seiner Mulde"),
    "lower-joint": ("Lower joint from its socket ring to the bell tenon, keys up in its recess", "Unterstück vom Hülsenring zum Becherzapfen, Klappen oben in seiner Mulde"),
    "bell": ("Bell from its socket ring to the rim, lying on its rim in the deep recess", "Becher vom Hülsenring zum Rand, auf dem Rand in der tiefen Mulde liegend"),
}
RIG_BONES = [
    bone("floor", None, "Floor of the dealer's shop under the case", "Boden des Händlerladens unter dem Etui", 0, 0, 0, 0, 0, FIXED),
    bone("case", "floor", "Case base along its length on the axis of the handle grip; rolls under the hand when carried", "Etuiunterteil in Längsrichtung auf der Achse des Tragegriffs; rollt beim Tragen unter der Hand", GRIP[0], GRIP[1], GRIP[2], 0, CL, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -120, "twistMaxDeg": 0}),
    bone("lid", "case", "Lid on the hinge line along the back edge; rests open at 105 degrees", "Deckel auf der Scharnierlinie an der hinteren Kante; ruht 105 Grad offen", 0, HINGE[1] - GRIP[1], HINGE[2] - GRIP[2], 0, CL, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": 0, "twistMaxDeg": LID_OPEN}, twist=-LID_OPEN),
    bone("cork-grease", "case", "Tube of cork grease lying in the accessory compartment", "Tube Korkfett im Zubehörfach liegend", *cframe(*GREASE_AT), 0, 0, FIXED),
]
for _n in PARTS:
    _c = cframe(*REST[_n])
    _en, _de = PART_TEXT[_n]
    _short = _n.replace("-", " ")
    RIG_BONES.append(bone(f"{_n}-shift", "case", f"Way of the {_short} out of its recess along and across the case to the player", f"Weg des Teils ({PARTS_DE[_n]}) aus seiner Mulde längs und quer zum Etui zum Spieler", _c[0], _c[1], _c[2], 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -1.0, "maxM": 1.0, "swayMinM": -0.3, "swayMaxM": 1.0}))
    RIG_BONES.append(bone(f"{_n}-lift", f"{_n}-shift", f"Lift of the {_short} out of its recess", f"Anheben des Teils ({_short}) aus seiner Mulde", 0, 0, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.4}))
    RIG_BONES.append(bone(_n, f"{_n}-lift", _en + "; turned into the line of the instrument and twisted home when assembled", _de + "; beim Zusammenbau in die Linie des Instruments gedreht und mit einer Drehung eingesteckt", 0, 0, 0, 0, PART_LEN[_n], {"type": "revolute", "minDeg": -180, "maxDeg": 180, "twistMinDeg": -90, "twistMaxDeg": 90}))
RIG_BONES.append(bone("register-key", "upper-joint", f"Register key on its pivot on the thumb side, touch towards the bell; pressed {REG_DEG:.0f} degrees to open the vent", f"Überblasklappe an ihrer Achse auf der Daumenseite, Drücker zum Becher; {REG_DEG:.0f} Grad gedrückt öffnet sie das Überblasloch", REG_PIVOT[0], REG_PIVOT[1], 0, 0, 0, {"type": "revolute", "minDeg": 0, "maxDeg": REG_DEG + 0.5}))
RIG_BONES.append(bone("a-key", "upper-joint", f"Throat A key on its pivot on the key side, touch towards the bell; pressed {-A_DEG:.0f} degrees to lift the pad", f"A-Klappe an ihrer Achse auf der Klappenseite, Drücker zum Becher; {-A_DEG:.0f} Grad gedrückt hebt sie das Polster", A_PIVOT[0], A_PIVOT[1], 0, 0, 0, {"type": "revolute", "minDeg": A_DEG - 0.5, "maxDeg": 0}))


def frames(pose):
    """📐️ World frames (origin, rotation columns u, v, w) of every bone for a pose given as {bone: offset}."""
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
        r = mul(mul(pr, rot(b["angleDeg"], 0, b.get("twistDeg", 0))), rot(off.get("angleDeg", 0), off.get("abductionDeg", 0), off.get("twistDeg", 0)))
        out[b["id"]] = (o, r)
    return out


def world(fr, bid, p):
    """🌍️ A bone-local point in world coordinates."""
    o, r = fr[bid]
    return [o[i] + sum(r[i][k] * p[k] for k in range(3)) for i in range(3)]


def bounds(plist, pose):
    """📦️ World bounding box of the non-texture parts in a pose."""
    fr = frames(pose)
    q = [world(fr, p.bone, x) for p in plist if not p.flags.get("texture") and p.solid3d for x in p.points()]
    return tuple((min(c[i] for c in q), max(c[i] for c in q)) for i in range(3))


def bone_masses(plist):
    """⚖️ Mass and centre (bone-local) per bone from the parts' masses."""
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
CASE_BONES = ("case", "lid", "cork-grease")
M_CASE = sum(m for b, (m, _) in MASS.items() if b in ("case", "lid")) - 0.020
M_CLARINET = sum(m for b, (m, _) in MASS.items() if b not in CASE_BONES)
CLOSED = {"lid": {"twistDeg": LID_OPEN}}


def closed_com():
    """🎒️ Centre of mass of the closed case with its contents in the frame of the case bone."""
    fr = frames(CLOSED)
    o, r = fr["case"]
    m, acc = 0.0, [0.0, 0.0, 0.0]
    for b, (mb, c) in MASS.items():
        p = world(fr, b, c)
        m += mb
        acc = [acc[i] + mb * sum(r[k][i] * (p[k] - o[k]) for k in range(3)) for i in range(3)]
    return [a / m for a in acc]


CCOM = closed_com()
CARRY_TWIST = round(math.degrees(math.atan2(-CCOM[2], -CCOM[1])), 2)
CARRIED = {"lid": {"twistDeg": LID_OPEN}, "case": {"twistDeg": CARRY_TWIST}}


def in_line(names, at, deg, slide=None, twist=None):
    """🧵️ Offsets that bring the named parts out of their recesses into the line of the instrument: the mouthpiece tip at `at`, the axis `deg` degrees in the sagittal plane; `slide` parts wait that far short of home along the axis and `twist` parts are still turned."""
    out = {}
    d = (math.cos(math.radians(deg)), math.sin(math.radians(deg)))
    for n in names:
        s = CHAIN[n] + (slide or {}).get(n, 0.0)
        target = (at[0] + s * d[0], at[1] + s * d[1], at[2])
        out[f"{n}-shift"] = {"dx": r6(target[0] - REST[n][0]), "dz": r6(target[2] - REST[n][2])}
        out[f"{n}-lift"] = {"dy": r6(target[1] - REST[n][1])}
        out[n] = {"angleDeg": deg}
        if (twist or {}).get(n):
            out[n]["twistDeg"] = twist[n]
    return out


ASSEMBLED = in_line(PARTS, LAP, 0.0)
PLAYED = in_line(PARTS, MOUTH, PLAY_DEG)
V_PLAY = (-math.sin(math.radians(PLAY_DEG)), math.cos(math.radians(PLAY_DEG)))

# ---------------------------------------------------------------- anchors, poses, clips
ANCHORS = [
    {"id": "case-floor", "bone": "case", "x": r6(HX), "y": r6(-GRIP[1]), "z": r6(-GRIP[2]), "kind": "contact", "title": T("Bottom of the case on the shop floor", "Etuiboden auf dem Ladenboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": CL, "footprintWidthM": CW, "frictionCoefficient": 0.5},
    {"id": "grip", "bone": "case", "x": r6(HX), "y": 0, "kind": "support", "title": T("Hand round the taped handle", "Hand um den umwickelten Tragegriff"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.02},
    {"id": "thumb-rest", "bone": "lower-joint", "x": 0.078, "y": r6(-R_L - 0.003), "kind": "support", "title": T("Right thumb under the thumb rest", "Rechter Daumen unter dem Daumenhalter"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.02, "footprintWidthM": 0.013},
    {"id": "embouchure", "bone": "mouthpiece", "x": 0.012, "y": -0.0105, "kind": "support", "title": T("Lower lip under the reed, upper teeth on the beak", "Unterlippe unter dem Blatt, obere Zähne auf dem Schnabel"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.012, "footprintWidthM": 0.012},
    {"id": "left-hand", "bone": "upper-joint", "x": 0.110, "y": r6(-R_U), "kind": "support", "title": T("Left hand round the upper joint", "Linke Hand um das Oberstück"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.07, "footprintWidthM": 0.028},
    {"id": "right-hand", "bone": "lower-joint", "x": 0.080, "y": r6(-R_L), "kind": "support", "title": T("Right hand round the lower joint", "Rechte Hand um das Unterstück"), "support": "pin", "normalDeg": 90, "footprintLengthM": 0.07, "footprintWidthM": 0.03},
    {"id": "left-fingers", "bone": "upper-joint", "x": 0.120, "y": r6(R_U), "kind": "load", "title": T("Left-hand fingers on the rings of the upper joint", "Finger der linken Hand auf den Ringen des Oberstücks")},
    {"id": "right-fingers", "bone": "lower-joint", "x": 0.076, "y": r6(R_L), "kind": "load", "title": T("Right-hand fingers on the rings of the lower joint", "Finger der rechten Hand auf den Ringen des Unterstücks")},
    {"id": "register-touch", "bone": "register-key", "x": 0.035, "y": -0.002, "kind": "load", "title": T("Left thumb on the register key", "Linker Daumen auf der Überblasklappe")},
    {"id": "a-touch", "bone": "a-key", "x": 0.018, "y": 0.002, "kind": "load", "title": T("Left forefinger on the throat A key", "Linker Zeigefinger auf der A-Klappe")},
    {"id": "bell-mouth", "bone": "bell", "x": L_BELL, "y": 0.0, "kind": "emitter", "title": T("Mouth of the bell, where the breath leaves", "Mündung des Bechers, wo der Atem austritt")},
]
REGIONS = ["case-shell", "case-lining", "case-hardware", "grenadilla", "keywork", "mouthpiece", "accessories"]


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


INSIDE = {r: 0.1 for r in ("case-lining", "grenadilla", "keywork", "mouthpiece", "accessories")}
FLOOR = {"case-shell": (0.2, 19)}
FINGER_N, KEY_N = 6.0, 1.5


def press(lid_, anchor, en, de, n, sign):
    """👆️ A finger force normal to the instrument axis in the playing position (sign 1 presses on the key side, -1 on the thumb side)."""
    return {"id": lid_, "kind": "live", "title": T(en, de), "anchor": anchor, "fxN": round(-sign * n * V_PLAY[0], 2), "fyN": round(-sign * n * V_PLAY[1], 2), "source": "authored-estimate", "reference": "clarinet-catalogues"}


PLAY_LOADS = [
    press("fingers-left", "left-fingers", "Left-hand fingers closing the rings, 6 N", "Finger der linken Hand schließen die Ringe, 6 N", FINGER_N, 1),
    press("fingers-right", "right-fingers", "Right-hand fingers closing the rings, 6 N", "Finger der rechten Hand schließen die Ringe, 6 N", FINGER_N, 1),
    press("press-register", "register-touch", "Left thumb on the register key, 1.5 N", "Linker Daumen auf der Überblasklappe, 1,5 N", KEY_N, -1),
    press("press-a", "a-touch", "Left forefinger on the throat A key, 1.5 N", "Linker Zeigefinger auf der A-Klappe, 1,5 N", KEY_N, 1),
]
POSES = [
    {"id": "stored", "title": T("Stored open at the dealer", "Offen beim Händler gelagert"), "description": T("The double case lies open on the floor of the shop, the lid resting 105 degrees back: mouthpiece, barrel, upper joint, lower joint and bell of the B flat clarinet lie in their plush recesses, the four recesses of the A clarinet are empty but for a swab, the cork grease lies in the accessory compartment.", "Das Doppeletui liegt offen auf dem Ladenboden, der Deckel ruht 105 Grad zurückgeklappt: Mundstück, Birne, Oberstück, Unterstück und Becher der B-Klarinette liegen in ihren Plüschmulden, die vier Mulden der A-Klarinette sind bis auf einen Durchziehwischer leer, das Korkfett liegt im Zubehörfach."),
     "bones": {}, "ground": "authored", "contacts": ["case-floor"], "thermal": binding({}, FLOOR, 0), "loads": []},
    {"id": "closed", "title": T("Case closed", "Etui geschlossen"), "description": T("The lid is shut over the five parts and the accessories; the case lies on the floor.", "Der Deckel ist über den fünf Teilen und dem Zubehör geschlossen; das Etui liegt am Boden."),
     "bones": CLOSED, "ground": "authored", "contacts": ["case-floor"], "thermal": binding(INSIDE, FLOOR, 0), "loads": []},
    {"id": "carried", "title": T("Carried by the handle", "Am Griff getragen"), "description": T(f"The closed case hangs from the hand round the taped handle at {CARRY_Y:.2f} m, turned {-CARRY_TWIST:.0f} degrees so that its centre of mass lies under the grip.", f"Das geschlossene Etui hängt an der Hand um den umwickelten Griff auf {dec(CARRY_Y)} m, um {-CARRY_TWIST:.0f} Grad gedreht, sodass sein Schwerpunkt unter dem Griff liegt."),
     "bones": CARRIED, "root": {"y": CARRY_Y}, "ground": "authored", "contacts": ["grip"], "thermal": binding(INSIDE, {"case-hardware": (0.2, 32)}, 0), "loads": []},
    {"id": "assembled", "title": T("Assembled across the lap", "Zusammengesteckt auf dem Schoß"), "description": T(f"The five parts are pushed together to the {L_TOTAL:.2f} m instrument, held level in both hands at {LAP[1]:.2f} m beside the open case.", f"Die fünf Teile sind zum {dec(L_TOTAL)} m langen Instrument zusammengesteckt, das beide Hände auf {dec(LAP[1])} m waagrecht neben dem offenen Etui halten."),
     "bones": ASSEMBLED, "ground": "authored", "contacts": ["case-floor", "left-hand", "right-hand"], "thermal": binding({}, {**FLOOR, "grenadilla": (0.25, 33), "keywork": (0.2, 33)}, 0), "loads": []},
    {"id": "played", "title": T("Played seated", "Im Sitzen gespielt"), "description": T(f"The player sits beside the open case with the mouthpiece at the lips at {MOUTH[1]:.2f} m; the clarinet points {90 + PLAY_DEG:.0f} degrees forward of the vertical, carried by the right thumb under the thumb rest and by the embouchure, the fingers on the rings; the breath leaves at the bell.", f"Der Spieler sitzt neben dem offenen Etui, das Mundstück an den Lippen auf {dec(MOUTH[1])} m; die Klarinette zeigt {90 + PLAY_DEG:.0f} Grad aus der Senkrechten nach vorn, getragen vom rechten Daumen unter dem Daumenhalter und vom Ansatz, die Finger auf den Ringen; der Atem tritt am Becher aus."),
     "bones": PLAYED, "ground": "authored", "contacts": ["case-floor", "thumb-rest", "embouchure"], "thermal": binding({}, {**FLOOR, "grenadilla": (0.2, 33), "keywork": (0.25, 33), "mouthpiece": (0.3, 35)}, 1), "loads": PLAY_LOADS},
]


def assemble_clip():
    """🔧️ The assembly: lower joint in the hand, then bell, upper joint, barrel and mouthpiece pushed home with a twist, then raised to the lips."""
    keys = [{"t": 0, "pose": "stored", "ease": "smooth"}]
    held, t = ["lower-joint"], 1.2
    keys.append({"t": t, "pose": "stored", "ease": "smooth", "bones": in_line(held, LAP, 0.0)})
    phases = [{"id": "take-lower-joint", "fromS": 0, "toS": 1.2, "title": T("Taking the lower joint", "Unterstück nehmen")}]
    names = {"bell": ("bell", "Becher"), "upper-joint": ("upper joint", "Oberstück"), "barrel": ("barrel", "Birne"), "mouthpiece": ("mouthpiece", "Mundstück")}
    for n in ("bell", "upper-joint", "barrel", "mouthpiece"):
        side = 0.030 if n == "bell" else -0.030
        keys.append({"t": r6(t + 1.0), "pose": "stored", "ease": "smooth", "bones": in_line(held + [n], LAP, 0.0, slide={n: side}, twist={n: 40.0})})
        held = held + [n]
        keys.append({"t": r6(t + 1.5), "pose": "stored", "ease": "smooth", "bones": in_line(held, LAP, 0.0)})
        phases.append({"id": f"fit-{n}", "fromS": r6(t), "toS": r6(t + 1.5), "title": T(f"Fitting the {names[n][0]}", f"{names[n][1]} aufstecken")})
        t += 1.5
    keys[-1] = {"t": r6(t), "pose": "assembled", "ease": "smooth"}
    keys += [{"t": r6(t + 1.5), "pose": "played", "ease": "smooth"}, {"t": r6(t + 2.0), "pose": "played", "ease": "smooth"}]
    phases.append({"id": "raise", "fromS": r6(t), "toS": r6(t + 2.0), "title": T("Raising to the lips", "An die Lippen führen")})
    end = r6(t + 2.0)
    return {"id": "assemble", "title": T("Assemble the clarinet", "Klarinette zusammenstecken"), "description": T("The lower joint is lifted out of the case, then the bell, the upper joint, the barrel and the mouthpiece are each brought up 30 mm short of home, turned 40 degrees, and pushed in with a twist over the greased cork; the finished instrument is raised from the lap to the lips.", "Das Unterstück wird aus dem Etui gehoben, dann werden Becher, Oberstück, Birne und Mundstück jeweils 30 mm vor dem Sitz und um 40 Grad verdreht angesetzt und mit einer Drehung über den gefetteten Kork eingesteckt; das fertige Instrument wird vom Schoß an die Lippen geführt."),
            "durationS": end, "fps": 30, "loop": False, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": "case-floor", "fromS": 0, "toS": end}, {"anchor": "right-hand", "fromS": 1.0, "toS": r6(t + 1.5)}, {"anchor": "left-hand", "fromS": 3.7, "toS": r6(t + 1.5)}, {"anchor": "thumb-rest", "fromS": r6(t + 1.5), "toS": end}, {"anchor": "embouchure", "fromS": r6(t + 1.5), "toS": end}],
            "phases": phases,
            "events": [{"t": 1.0, "kind": "contact-on", "title": T("Right hand takes the lower joint", "Rechte Hand fasst das Unterstück"), "target": "right-hand"}, {"t": 3.7, "kind": "contact-on", "title": T("Left hand takes the upper joint", "Linke Hand fasst das Oberstück"), "target": "left-hand"}, {"t": r6(t + 1.5), "kind": "contact-on", "title": T("Mouthpiece at the lips", "Mundstück an den Lippen"), "target": "embouchure"}],
            "tracks": []}


def key_state(a, reg):
    """🎼️ Key offsets of one fingering of the throat notes."""
    return {"a-key": {"angleDeg": A_DEG if a else 0.0}, "register-key": {"angleDeg": REG_DEG if reg else 0.0}}


def play_clip():
    """🎵️ The throat notes G, A and B flat: open, A key, A key with the register key, and a breath."""
    states = [(0.0, False, False), (1.0, True, False), (2.0, True, True), (3.0, False, False)]
    keys, ka, kr = [], [], []
    prev = (False, False)
    for t, a, reg in states:
        keys.append({"t": t, "pose": "played", "ease": "linear", "bones": key_state(*prev)})
        keys.append({"t": r6(t + 0.06), "pose": "played", "ease": "step", "bones": key_state(a, reg)})
        ka += [{"t": t, "v": 1.0 if prev[0] else 0.0}, {"t": r6(t + 0.06), "v": 1.0 if a else 0.0}]
        kr += [{"t": t, "v": 1.0 if prev[1] else 0.0}, {"t": r6(t + 0.06), "v": 1.0 if reg else 0.0}]
        prev = (a, reg)
    keys.append({"t": 4.0, "pose": "played", "ease": "linear", "bones": key_state(False, False)})
    ka.append({"t": 4.0, "v": 0.0})
    kr.append({"t": 4.0, "v": 0.0})
    breath = [{"t": 0.0, "v": 1.0}, {"t": 3.0, "v": 1.0}, {"t": 3.1, "v": 0.0}, {"t": 3.9, "v": 0.0}, {"t": 4.0, "v": 1.0}]
    return {"id": "throat-notes", "title": T("Throat notes G, A and B flat", "Halstöne G, A und B"), "description": T("Four beats of one second: the open G, the A with the throat A key lifted in 60 ms, the B flat with the register key added by the thumb, then a breath in which the air stream at the bell stops; the finger forces of 1.5 N follow the keys.", "Vier Schläge von je einer Sekunde: das offene G, das A mit in 60 ms gehobener A-Klappe, das B mit der vom Daumen dazugenommenen Überblasklappe, dann ein Atemzug, in dem der Luftstrom am Becher aussetzt; die Fingerkräfte von 1,5 N folgen den Klappen."),
            "durationS": 4.0, "fps": 30, "loop": True, "rootMotion": "none", "keys": keys,
            "contacts": [{"anchor": a, "fromS": 0, "toS": 4.0} for a in ("case-floor", "thumb-rest", "embouchure")],
            "phases": [{"id": "open-g", "fromS": 0, "toS": 1.0, "title": T("Open G", "Offenes G")}, {"id": "throat-a", "fromS": 1.0, "toS": 2.0, "title": T("Throat A", "Hals-A")}, {"id": "throat-b-flat", "fromS": 2.0, "toS": 3.0, "title": T("Throat B flat", "Hals-B")}, {"id": "breath", "fromS": 3.0, "toS": 4.0, "title": T("Breath", "Atemzug")}],
            "events": [{"t": 1.0, "kind": "load-on", "title": T("A key lifts", "A-Klappe hebt"), "target": "press-a"}, {"t": 2.0, "kind": "load-on", "title": T("Register key opens", "Überblasklappe öffnet"), "target": "press-register"}, {"t": 3.0, "kind": "load-off", "title": T("Keys released", "Klappen losgelassen"), "target": "press-a"}],
            "tracks": [{"target": "load:press-a", "ease": "step", "keys": ka}, {"target": "load:press-register", "ease": "step", "keys": kr}, {"target": "emitter:breath-bell", "ease": "linear", "keys": breath}]}


CLIPS = [
    {"id": "carry", "title": T("Close and carry away", "Schließen und wegtragen"), "description": T(f"The lid is shut in 1.2 s, the hand takes the handle and lifts the case to {CARRY_Y:.2f} m while it turns under the grip.", f"Der Deckel wird in 1,2 s geschlossen, die Hand fasst den Griff und hebt das Etui auf {dec(CARRY_Y)} m, während es sich unter dem Griff dreht."),
     "durationS": 4.0, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.2, "pose": "closed", "ease": "linear"}, {"t": 1.6, "pose": "closed", "ease": "smooth"}, {"t": 3.2, "pose": "carried", "ease": "linear"}, {"t": 4.0, "pose": "carried", "ease": "smooth"}],
     "contacts": [{"anchor": "case-floor", "fromS": 0, "toS": 1.7}, {"anchor": "grip", "fromS": 1.5, "toS": 4.0}],
     "phases": [{"id": "close", "fromS": 0, "toS": 1.2, "title": T("Closing the lid", "Deckel schließen")}, {"id": "grip", "fromS": 1.2, "toS": 1.6, "title": T("Taking the handle", "Griff fassen")}, {"id": "lift", "fromS": 1.6, "toS": 3.2, "title": T("Lifting", "Anheben")}, {"id": "carry", "fromS": 3.2, "toS": 4.0, "title": T("Carrying", "Tragen")}],
     "events": [{"t": 1.5, "kind": "contact-on", "title": T("Hand takes the handle", "Hand fasst den Griff"), "target": "grip"}, {"t": 1.7, "kind": "contact-off", "title": T("Case leaves the floor", "Etui verlässt den Boden"), "target": "case-floor"}],
     "tracks": []},
    assemble_clip(),
    play_clip(),
]

# ---------------------------------------------------------------- references, tags, materials
GENERAL = ("Standards and literature are cited from general knowledge; the documents were not opened for this model.", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")
REFS = [
    {"id": "hornbostel-sachs-1914", "citation": "Hornbostel, E. M. von, Sachs, C. (1914). Systematik der Musikinstrumente. Ein Versuch. Zeitschrift fuer Ethnologie 46 (class 422.211.2, single clarinet with cylindrical bore and fingerholes). Cited from general knowledge, not opened for this asset."},
    {"id": "clarinet-web-search", "citation": "Web search of 2026-12-24, result summaries only (the pages themselves were not opened): Vienna Symphonic Library, Clarinet in Bb, https://www.vsl.co.at/academy/woodwinds/clarinet (total length about 66 cm); manufacturer and dealer listings of B flat barrels of 64 to 67 mm, 65 mm on student models; dealer listings of B flat and A double cases (inner lengths for a B flat clarinet: upper joint 22 cm, lower joint 25.5 cm, bell 10 cm; a wooden double case 42.5 x 29 x 11 cm at 1.55 kg; other double cases 1.3 to 2.7 kg)."},
    {"id": "clarinet-catalogues", "citation": "Catalogue-typical data of Boehm-system B flat student and orchestra clarinets in grenadilla with 17 keys and 6 rings and of wooden double cases, as types, never as brands; recalled, no catalogue was opened for this asset (mouthpiece 89 mm, bore 14.6 mm, body 28.5 to 30 mm, bell rim 80 mm, 0.75 to 0.82 kg ready to play; key positions, cup and ring sizes, tenon and socket sizes, finger and embouchure forces) (authored-estimate)."},
    {"id": "fletcher-rossing-1998", "citation": "Fletcher, N. H., Rossing, T. D. (1998). The Physics of Musical Instruments, 2nd edition, Springer (reed woodwinds: blowing pressures of 2 to 5 kPa and mean air flows of 0.1 to 0.3 l/s for the clarinet). Cited from general knowledge, not opened for this asset (authored-estimate)."},
    {"id": "wood-properties", "citation": "Forest Products Laboratory (2010). Wood Handbook, FPL-GTR-190, and EN ISO 10456:2007 design values; African blackwood (grenadilla) about 1270 kg/m3, poplar plywood about 480 kg/m3, cork 200 kg/m3. Cited from general knowledge, not opened for this asset (authored-estimate)."},
    {"id": "metal-properties", "citation": "Data-sheet values of nickel silver CuNi12Zn24 (8700 kg/m3, 40 W/(m K), 400 J/(kg K), 125 GPa), of mild steel and of hard rubber (ebonite, 1150 kg/m3, 0.16 W/(m K)). Cited from general knowledge, not opened for this asset (authored-estimate)."},
    {"id": "emissivities", "citation": "Table values of total emissivity as heat-transfer textbooks list them (wood, textile, leatherette and hard rubber 0.9 to 0.95, bright silver plating 0.03, worn nickel silver about 0.2, nickel-plated steel about 0.1). Cited from general knowledge, not opened for this asset (authored-estimate)."},
    {"id": "body-data", "citation": "DIN 33402-2 body dimensions and ASHRAE Handbook of Fundamentals (mouth height of seated adults about 1.10 to 1.18 m on a 0.45 m seat, knuckle height about 0.72 to 0.76 m; exhaled air near 34 degC and saturated, hand skin about 33 degC). Cited from general knowledge, not opened for this asset (authored-estimate)."},
]
KNOWN_TAGS = json.loads((HERE / ".." / ".." / "tags.json").read_text(encoding="utf-8"))
NEW_TAGS = {"woodwind": ("woodwind", "Holzblasinstrument"), "clarinet": ("clarinet", "Klarinette"), "single-reed": ("single reed", "Einfachrohrblatt"), "grenadilla": ("grenadilla", "Grenadill"), "boehm-system": ("Boehm system", "Böhm-System"),
            "double-case": ("double case", "Doppeletui"), "cork-grease": ("cork grease", "Korkfett")}
TAG_IDS = ["used", "instrument", "music", "second-hand", "woodwind", "clarinet", "single-reed", "aerophone", "boehm-system", "grenadilla", "nickel-silver", "double-case", "instrument-case", "cork-grease", "student-instrument", "music-school", "orchestra", "plywood", "wood", "passive"]


def tag(tid):
    """🏷️ One tag with its title from the ticket's tag table, or a new handwritten one."""
    return {"id": tid, "title": KNOWN_TAGS[tid] if tid in KNOWN_TAGS else T(*NEW_TAGS[tid])}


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
    mat("case-ply-leatherette", "Poplar plywood of the case under black leatherette", "Pappelsperrholz des Etuis unter schwarzem Kunstleder", 0.92, 0.9, RHO_PLY, 0.13, 1500, 7.0e9, 3.0e7, "wood-properties"),
    mat("leatherette-scuffed", "Leatherette scuffed through to the grey fabric at the edges and corners, and the paler ghost of a removed sticker", "An Kanten und Ecken bis aufs graue Gewebe durchgescheuertes Kunstleder und der hellere Schatten eines entfernten Aufklebers", 0.9, 0.6, RHO_PLY, 0.13, 1500, None, None, "emissivities"),
    mat("plush-lining", "Blue plush over the shaped bed, flattened where the parts lie", "Blauer Plüsch über dem Formbett, flachgedrückt, wo die Teile liegen", 0.93, 0.75, RHO_BED, 0.04, 1400, None, None, "emissivities"),
    mat("nickel-hardware", "Nickel-plated steel of latches and hinges, dulled", "Vernickelter Stahl der Schlösser und Scharniere, matt geworden", 0.12, 0.4, RHO_STEEL, 50, 460, 2.1e11, 2.5e8, "metal-properties"),
    mat("handle-leather", "Leather-covered handle", "Lederbezogener Tragegriff", 0.92, 0.85, 900, 0.16, 1500, None, None, "emissivities"),
    mat("cloth-tape", "Cloth tape wound round the cracked handle", "Gewebeband, um den rissigen Griff gewickelt", 0.9, 0.5, 1000, 0.2, 1400, None, None, "emissivities"),
    mat("grenadilla", "Grenadilla (African blackwood), oiled, the bore dull", "Grenadill (afrikanisches Schwarzholz), geölt, die Bohrung matt", 0.9, 0.9, RHO_GREN, 0.25, 1300, 1.7e10, 1.2e8, "wood-properties"),
    mat("grenadilla-polished", "Grenadilla polished bright by the thumb above the thumb rest", "Vom Daumen über dem Daumenhalter blank poliertes Grenadill", 0.85, 0.85, RHO_GREN, 0.25, 1300, 1.7e10, 1.2e8, "emissivities"),
    mat("silver-plate-worn", "Silver-plated nickel-silver keywork, tarnished, the plating thin", "Versilberte Neusilbermechanik, angelaufen, die Versilberung dünn", 0.1, 0.4, RHO_NS, 40, 400, 1.25e11, 4.0e8, "metal-properties"),
    mat("nickel-silver-bare", "Bare yellowish nickel silver where the fingers wore the plating off the touch pieces", "Blankes, gelbliches Neusilber, wo die Finger die Versilberung von den Drückern abgegriffen haben", 0.2, 0.45, RHO_NS, 40, 400, 1.25e11, 4.0e8, "emissivities"),
    mat("cork-greased", "Tenon cork, compressed and darkened by grease", "Zapfenkork, zusammengedrückt und vom Fett nachgedunkelt", 0.9, 0.7, RHO_CORK, 0.045, 1800, None, None, "wood-properties"),
    mat("ebonite", "Hard rubber of the mouthpiece, faded to olive, with tooth marks on the beak", "Hartgummi des Mundstücks, ins Olivgrüne verblichen, mit Zahnspuren auf dem Schnabel", 0.93, 0.9, RHO_EBONITE, 0.16, 1400, 2.5e9, 5.0e7, "metal-properties"),
    mat("cane-reed", "Cane reed", "Rohrblatt aus Schilfrohr", 0.9, 0.5, 500, 0.12, 1600, None, None, "wood-properties"),
    mat("pp-tube", "Plastic tube of cork grease, half used", "Kunststoffhülse mit Korkfett, halb aufgebraucht", 0.92, 0.3, 950, 0.2, 1900, None, None, "emissivities"),
    mat("cotton-swab", "Cotton pull-through swab, grey from use", "Durchziehwischer aus Baumwolle, vom Gebrauch grau", 0.9, 0.5, 300, 0.05, 1300, None, None, "emissivities"),
    mat("paper-label", "Paper inventory label of the dealer inside the lid, yellowed", "Papiernes Inventaretikett des Händlers im Deckel, vergilbt", 0.9, 0.35, 800, 0.1, 1300, None, None, "emissivities"),
]

# ---------------------------------------------------------------- thermal
REGION_DATA = {
    "case-shell": ("Case shell: leatherette-covered plywood of base and lid", "Etuischale: kunstlederbezogenes Sperrholz von Unterteil und Deckel", "case-ply-leatherette", "vertical-plate", 0.29, (SH, RHO_PLY, 1500), "wood-properties"),
    "case-lining": ("Plush pad, shaped bed with its recesses and lid lining", "Plüschauflage, Formbett mit seinen Mulden und Deckelfutter", "plush-lining", "horizontal-plate-up", 0.27, (0.010, RHO_BED, 1400), "emissivities"),
    "case-hardware": ("Latches, hasps, hinges and the taped handle", "Schlösser, Überfallen, Scharniere und der umwickelte Griff", "nickel-hardware", "vertical-plate", 0.03, (0.001, RHO_STEEL, 460), "metal-properties"),
    "grenadilla": ("Grenadilla of barrel, upper joint, lower joint and bell", "Grenadill von Birne, Oberstück, Unterstück und Becher", "grenadilla", "cylinder", 0.03, (0.007, RHO_GREN, 1300), "wood-properties"),
    "keywork": ("Worn silver-plated keywork, body rings and ligature", "Abgegriffene versilberte Mechanik, Korpusringe und Blattschraube", "silver-plate-worn", "cylinder", 0.012, (0.0015, RHO_NS, 400), "metal-properties"),
    "mouthpiece": ("Ebonite mouthpiece with its reed", "Ebonit-Mundstück mit seinem Blatt", "ebonite", "cylinder", 0.028, (0.006, RHO_EBONITE, 1400), "metal-properties"),
    "accessories": ("Tube of cork grease and the swab", "Korkfetthülse und Durchziehwischer", "pp-tube", "cylinder", 0.02, (0.002, 950, 1900), "emissivities"),
}


def thermal_model(areas):
    """🌡️ The passive thermal model with the breath stream of the player."""
    regions = []
    for rid in REGIONS:
        en, de, material, geometry, lc, (t, rho, cp), ref = REGION_DATA[rid]
        reg = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(areas.get(rid, 1.0), 4), "characteristicLengthM": lc, "geometry": geometry, "skyViewFactor": 0.5,
               "layers": [], "heatCapacityJM2K": round(t * rho * cp), "source": "authored-estimate", "reference": ref}
        if rid in ("case-shell", "grenadilla"):
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    return {
        "environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions,
        "emitters": [{"id": "breath-bell", "kind": "vent", "title": T("Warm moist breath of the player leaving at the bell and the open tone holes", "Warmer, feuchter Atem des Spielers, der am Becher und an den offenen Tonlöchern austritt"), "anchor": "bell-mouth", "directionDeg": 0, "diameterM": 2 * BREATH_R, "volumeFlowM3S": 0.0002, "temperatureRiseK": 8, "vapourKgPerKg": 0.022, "region": "grenadilla", "source": "authored-estimate", "reference": "fletcher-rossing-1998"}],
        "assumptions": [
            T("The clarinet and its case are acoustic and passive: no electrical power, 0 W stated on the shell and the wood. Stored, everything is at room temperature; the floor under the case is two kelvin cooler. Aged surfaces differ from new ones: the thin, tarnished silver plating is taken at an emissivity of 0.1 instead of 0.03, bare nickel silver at 0.2, the faded ebonite at 0.93 (authored-estimate).", "Klarinette und Etui sind akustisch und passiv: keine elektrische Leistung, 0 W an Schale und Holz angegeben. Gelagert hat alles Raumtemperatur; der Boden unter dem Etui ist zwei Kelvin kühler. Gealterte Oberflächen unterscheiden sich von neuen: die dünne, angelaufene Versilberung ist mit einem Emissionsgrad von 0,1 statt 0,03 angesetzt, blankes Neusilber mit 0,2, das verblichene Ebonit mit 0,93 (authored-estimate)."),
            T("Played: the breath (about 0.2 l/s, 34 degC, saturated) passes the 14.6 mm bore, warms the wood from inside and leaves about 8 K above the room at the bell and the open tone holes, modelled as one vent at the bell mouth; the hands at 33 degC cover a fifth of the wood and a quarter of the keywork, the lips at 35 degC a third of the mouthpiece.", "Gespielt: der Atem (etwa 0,2 l/s, 34 °C, gesättigt) durchströmt die Bohrung von 14,6 mm, erwärmt das Holz von innen und tritt etwa 8 K über Raumtemperatur am Becher und an den offenen Tonlöchern aus, modelliert als ein Auslass an der Bechermündung; die Hände mit 33 °C bedecken ein Fünftel des Holzes und ein Viertel der Mechanik, die Lippen mit 35 °C ein Drittel des Mundstücks."),
        ],
    }


# ---------------------------------------------------------------- volumes
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def tex_box(sid, bone_id, material, region, size, at):
    """🩹️ A thermal-only patch for a region that a coarse scale merges into another mass."""
    return {"id": sid, "kind": "box", "bone": bone_id, "material": material, "role": "texture", "tone": 0.5, "size": [r6(c) for c in size], "transform": {"translation": [r6(c) for c in at]}, "texture": True, "region": region}


def thermal_list(plist, s):
    """♨️ The thermal list: references to the body solids of every region, patches for the regions a coarse scale merges away, and the breath outlet across the bell mouth."""
    out = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in plist if p.solid3d and p.region and not p.flags.get("texture")]
    if s >= 200:
        for n, r, a, b in (("upper-joint", R_U, 0.036, 0.176), ("lower-joint", R_L, 0.024, 0.222)):
            top = (0.0155 if s == 200 else 0.077 - REST[n][1]) + 0.0006
            out.append(tex_box(f"th-{n.split('-')[0]}-keys", n, "silver-plate-worn", "keywork", (b - a, 0.001, 0.030 if s == 200 else 0.070), ((a + b) / 2, top, 0.0)))
        out.append(tex_box("th-accessories", "case", "pp-tube", "accessories", (0.074, 0.001, 0.040), cframe(-0.165, (PAD_TOP if s == 200 else T500) + 0.0006, 0.024)))
    if s == 500:
        out.append(tex_box("th-lining", "case", "plush-lining", "case-lining", (0.20, 0.001, 0.26), cframe(-0.10, T500 + 0.0006, 0.0)))
        out.append(tex_box("th-lid-lining", "lid", "plush-lining", "case-lining", (0.40, 0.001, 0.27), lframe(0.0, HB + HLID - 0.0756, 0.0)))
    depth = 0.0075 if s == 50 else FEATURE[s]
    radius = BREATH_R if s < 500 else 0.0375
    out.append({"id": "th-breath-bell", "kind": "revolve", "bone": "bell", "material": "grenadilla", "role": "detail", "tone": 0.2, "region": "grenadilla", "tags": ["emitter", "breath-bell"], "profile": [[r6(L_BELL - depth), radius], [L_BELL, radius]], "axis": [1.0, 0.0, 0.0], "origin": [0.0, 0.0, 0.0]})
    return out


def marker(sid, bone_id, at, r, member, part, material):
    """📌️ A joint or mass marker of the structure list."""
    return {"id": sid, "kind": "ellipsoid", "bone": bone_id, "material": material, "role": "detail", "tone": 0.25, "radii": [r6(r)] * 3, "transform": {"translation": [r6(c) for c in at]}, "member": member, "part": part}


def structure_list(plist, s):
    """🏗️ The structure list: the case panels and the lid as box members, every clarinet part as the turned tube it is, joints at the hinge line, the grip and the four tenons, mass marks at the centres of mass."""
    f = FEATURE[s]
    out = [{"id": f"st-{p.id}", "of": p.id, "member": p.member, "part": "member"} for p in plist if p.member and p.solid3d]
    jr = max(0.6 * f, 0.005)
    out.append({"id": "joint-hinge", "kind": "capsule", "bone": "case", "material": "nickel-hardware", "role": "detail", "tone": 0.25, "p0": [0.08, r6(HB - GRIP[1]), r6(HZ - GRIP[2])], "p1": [r6(CL - 0.08), r6(HB - GRIP[1]), r6(HZ - GRIP[2])], "r0": r6(jr), "r1": r6(jr), "member": "case", "part": "joint"})
    out.append({"id": "joint-grip", "kind": "capsule", "bone": "case", "material": "handle-leather", "role": "detail", "tone": 0.25, "p0": [r6(HX), 0.0, 0.0], "p1": [r6(HX), 0.0, r6(-GRIP[2] - HZ)], "r0": r6(max(jr, 0.008)), "r1": r6(max(jr, 0.008)), "member": "case", "part": "joint"})
    rr = 0.6 * f
    fr = frames({})
    o, r = fr["case"]
    for b, bones in (("case", ("case", "cork-grease")), ("lid", ("lid",))):
        m, acc = 0.0, [0.0, 0.0, 0.0]
        for x in bones:
            p = world(fr, x, MASS[x][1])
            m += MASS[x][0]
            acc = [acc[i] + MASS[x][0] * p[i] for i in range(3)]
        c = [a / m for a in acc]
        ob, rb = fr[b]
        out.append(marker(f"mass-{b}", b, [sum(rb[k][i] * (c[k] - ob[k]) for k in range(3)) for i in range(3)], rr, b, "mass", "case-ply-leatherette"))
    for n in PARTS:
        m, c = MASS[n]
        out.append(marker(f"mass-{n}", n, (c[0], 0.0, 0.0), rr, n, "mass", "ebonite" if n == "mouthpiece" else "grenadilla"))
    return out


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature: the case panel by panel as declared 7 mm sheets, the pad, the bed as one extrusion with ten cut-outs (five occupied, four empty for the A clarinet, one accessory compartment), latches, hasps, hinges, the handle with its tape; the clarinet as five turned hollow parts with tenons and sockets, the keywork as cups, rings, levers, rods and the thumb rest at true size, two keys on their own pivots; worn plating, corks, tone holes, scuffs and labels are texture solids.", "Körper für das Merkmal von 7,5 mm: das Etui Platte für Platte als deklarierte 7-mm-Scheiben, die Auflage, das Bett als eine Extrusion mit zehn Ausschnitten (fünf belegt, vier leer für die A-Klarinette, ein Zubehörfach), Schlösser, Überfallen, Scharniere, der Griff mit seinem Band; die Klarinette als fünf gedrechselte hohle Teile mit Zapfen und Hülsen, die Mechanik als Deckel, Ringe, Hebel, Achsen und der Daumenhalter in wahrer Größe, zwei Klappen an eigenen Achsen; abgegriffene Versilberung, Korke, Tonlöcher, Scheuerstellen und Etiketten sind Textur-Körper."),
        T("Thermal: references to the body solids of seven regions and the breath outlet as a disc across the bell mouth. Structure: panels, pad and bed as the case, the lid panels, each clarinet part as its turned tube; joints at the hinge line and the grip; mass marks.", "Thermik: Verweise auf die Körper von sieben Regionen und der Atemauslass als Scheibe über der Bechermündung. Tragwerk: Platten, Auflage und Bett als Etui, die Deckelplatten, jedes Klarinettenteil als sein gedrechseltes Rohr; Gelenke an Scharnierlinie und Griff; Massenmarken."),
    ],
    100: [
        T("Body for the 15 mm feature, drawn by hand for it: floor, pad, lid top and lid lining as sheets, the walls and the lid rims as hollow extrusions, the bed with one trough per clarinet instead of ten recesses, the handle with two posts, the hinges as one line; the joints as plain hollow tubes, the keywork of each joint as one strip of cups on the key side and one strip of levers on a flank, the ligature as a band.", "Körper für das Merkmal von 15 mm, dafür von Hand gezeichnet: Boden, Auflage, Deckelplatte und Deckelfutter als Scheiben, die Wände und die Deckelränder als hohle Extrusionen, das Bett mit einer Wanne je Klarinette statt zehn Mulden, der Griff mit zwei Stegen, die Scharniere als eine Linie; die Stücke als glatte hohle Rohre, die Mechanik jedes Stücks als ein Streifen Deckel auf der Klappenseite und ein Streifen Hebel an einer Flanke, die Blattschraube als Band."),
        T("Thermal and structure follow the body; latches, single keys and all textures are left out.", "Thermik und Tragwerk folgen dem Körper; Schlösser, einzelne Klappen und alle Texturen entfallen."),
    ],
    200: [
        T("Body for the 30 mm feature: an open tray of floor, pad and wall ring with the five parts lying in it as plain turned bodies (upper joint and mouthpiece widened from 28.5 to 30 mm), the bell still hollow; the lid as top, lining and rim ring; the handle widened from 16 to a 30 mm lug. No bed, no keywork, no accessories.", "Körper für das Merkmal von 30 mm: eine offene Schale aus Boden, Auflage und Wandring mit den fünf darin liegenden Teilen als glatte Drehkörper (Oberstück und Mundstück von 28,5 auf 30 mm verbreitert), der Becher weiterhin hohl; der Deckel als Platte, Futter und Randring; der Griff von 16 auf eine 30-mm-Lasche verbreitert. Kein Bett, keine Mechanik, kein Zubehör."),
        T("Thermal: the body solids by reference, the keywork as a strip on the two joints and the accessories as a patch on the pad. Structure follows the body.", "Thermik: die Körper per Verweis, die Mechanik als Streifen auf den zwei Stücken und das Zubehör als Fläche auf der Auflage. Das Tragwerk folgt dem Körper."),
    ],
    500: [
        T("Body for the 75 mm feature, with stated widening: the base is a filled tray 78 mm high instead of 62 mm, the lid a slab 75 mm thick instead of 45 mm (thickened towards the inside, its outer face in place); every clarinet part is a block of its true length and 75 mm across instead of 29 to 36 mm (`envelope: true`), lying inside the tray, the barrel lengthened from 65 to 75 mm, the bell a block of 100 mm instead of 80 mm that stands proud of the tray. Assembled, the blocks form one rod of 0.66 m with the bell block at its end.", "Körper für das Merkmal von 75 mm, mit ausgewiesener Verbreiterung: das Unterteil ist eine gefüllte Schale von 78 mm statt 62 mm Höhe, der Deckel eine 75 mm statt 45 mm dicke Platte (nach innen verdickt, die Außenfläche am Ort); jedes Klarinettenteil ist ein Block seiner wahren Länge und 75 mm statt 29 bis 36 mm breit (`envelope: true`), in der Schale liegend, die Birne von 65 auf 75 mm verlängert, der Becher ein Block von 100 mm statt 80 mm, der über die Schale ragt. Zusammengesteckt bilden die Blöcke einen Stab von 0,66 m mit dem Becherblock am Ende."),
        T("Thermal: the blocks by reference; lining, hardware, keywork and accessories as thin patches on tray, lid and blocks. Structure: tray, lid slab and the five blocks as members.", "Thermik: die Blöcke per Verweis; Futter, Beschläge, Mechanik und Zubehör als dünne Flächen auf Schale, Deckel und Blöcken. Tragwerk: Schale, Deckelplatte und die fünf Blöcke als Stäbe."),
    ],
}


def volume(s):
    """🧊️ The authored volume of scale 1:s."""
    plist = parts(s)
    return {"status": "authored", "denominator": s, "body": [p.solid() for p in plist if p.solid3d], "thermal": thermal_list(plist, s), "structure": structure_list(plist, s), "decisions": VOLUME_DECISIONS[s]}


# ---------------------------------------------------------------- representations
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 100: {"body": 0.2, "detail": 0.15, "texture": None, "glazing": None, "ground": 0.25}, 200: {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES = {50: [{"id": "plush", "title": T("Pile of the plush lining", "Flor des Plüschfutters"), "pattern": "dots", "angleDeg": 30, "spacingMm": 0.5, "penMm": 0.1},
                {"id": "scuff", "title": T("Leatherette scuffed to the fabric", "Bis aufs Gewebe gescheuertes Kunstleder"), "pattern": "lines", "angleDeg": 60, "spacingMm": 0.4, "penMm": 0.1}], 100: [], 200: [], 500: []}
REP_DECISIONS = {
    50: {
        "silhouette": T("The open double case as the dealer shows it: the low base with handle and latches, the lid standing 105 degrees back with its lining towards the viewer, the bell of the clarinet rising above the rim; in plan the bed with its ten recesses, five of them filled with the dark parts and their bright keywork.", "Das offene Doppeletui, wie der Händler es zeigt: das flache Unterteil mit Griff und Schlössern, der Deckel 105 Grad zurückgeklappt mit dem Futter zum Betrachter, der Becher der Klarinette über den Rand ragend; im Grundriss das Bett mit seinen zehn Mulden, fünf davon gefüllt mit den dunklen Teilen und ihrer hellen Mechanik."),
        "retained": T("Case panels, pad, bed with every recess, latches, hasps, hinges, handle with posts and tape, swab, cork grease tube with cap; mouthpiece with reed, ligature and screws, barrel with two rings, the joints with tenons, corks, tone holes, six rings, cups, levers, rods, touch pieces and thumb rest, the bell with its ring.", "Etuiplatten, Auflage, Bett mit jeder Mulde, Schlösser, Überfallen, Scharniere, Griff mit Stegen und Band, Durchziehwischer, Korkfetthülse mit Kappe; Mundstück mit Blatt, Blattschraube und Schrauben, Birne mit zwei Ringen, die Stücke mit Zapfen, Korken, Tonlöchern, sechs Ringen, Deckeln, Hebeln, Achsen, Drückern und Daumenhalter, der Becher mit seinem Ring."),
        "merged": T("The four trill keys into two levers with two cups, the three left little-finger levers into two with one touch block, the four right little-finger touches into two blocks; posts and springs into the rods.", "Die vier Trillerklappen zu zwei Hebeln mit zwei Deckeln, die drei Hebel des linken kleinen Fingers zu zweien mit einem Drückerblock, die vier Drücker des rechten kleinen Fingers zu zwei Blöcken; Säulchen und Federn in den Achsen."),
        "omitted": T("Pads, springs, screws, posts, the mouthpiece cap, lid stays, the lock keyholes.", "Polster, Federn, Schrauben, Säulchen, die Mundstückkapsel, Deckelhalter, die Schlüssellöcher."),
        "thinElements": T("Panels 7 mm, key levers 3 mm and rods 3.2 mm are drawn at true size and carried by the 0.13 to 0.3 mm pens.", "Platten 7 mm, Klappenhebel 3 mm und Achsen 3,2 mm sind in wahrer Größe gezeichnet und von den Stiften 0,13 bis 0,3 mm getragen."),
        "hatching": T("Each view has its own: in the elevation dots on the lid lining and slanted lines on the scuffed front edge and corners, in the front view slanted lines on the scuffed end, in the plan dots on the pad in the recess floors.", "Jede Ansicht hat ihre eigene: in der Seitenansicht Punkte auf dem Deckelfutter und schräge Linien an der gescheuerten Vorderkante und den Ecken, in der Vorderansicht schräge Linien an der gescheuerten Stirnseite, im Grundriss Punkte auf der Auflage in den Muldenböden."),
        "styles": T("Shell pen 0.3 mm in the two elevations and 0.25 mm in plan, bed 0.18 mm in plan, hardware 0.18 mm, keywork 0.13 mm, textures 0.1 mm; the seam under the rim, the crease of the lining, the label, the sticker ghost and the fold of the swab are strokes of one view only.", "Schalenstift 0,3 mm in den beiden Ansichten und 0,25 mm im Grundriss, Bett 0,18 mm im Grundriss, Beschläge 0,18 mm, Mechanik 0,13 mm, Texturen 0,1 mm; die Naht unter dem Rand, die Falte des Futters, das Etikett, der Aufkleberschatten und die Falte des Wischers sind Striche nur einer Ansicht."),
        "overlays": T("Seven regions: case shell, lining, hardware, grenadilla, keywork, mouthpiece, accessories; the breath leaves at the bell mouth.", "Sieben Regionen: Etuischale, Futter, Beschläge, Grenadill, Mechanik, Mundstück, Zubehör; der Atem tritt an der Bechermündung aus."),
    },
    100: {
        "silhouette": T("Base, standing lid and handle; in plan the two troughs of the bed, the front one with the five dark parts, each joint with a bright line of keywork.", "Unterteil, stehender Deckel und Griff; im Grundriss die zwei Wannen des Betts, die vordere mit den fünf dunklen Teilen, jedes Stück mit einer hellen Linie Mechanik."),
        "retained": T("Floor, walls, pad, bed, lid top, rims and lining, handle with posts, hinge line, swab, grease tube; the five parts, ligature, a strip of cups and a strip of levers per joint.", "Boden, Wände, Auflage, Bett, Deckelplatte, Ränder und Futter, Griff mit Stegen, Scharnierlinie, Wischer, Fetthülse; die fünf Teile, Blattschraube, je Stück ein Streifen Deckel und ein Streifen Hebel."),
        "merged": T("Ten recesses into two troughs, wall panels into rings, all keys of a joint into two strips, the two hinges into one line.", "Zehn Mulden zu zwei Wannen, Wandplatten zu Ringen, alle Klappen eines Stücks zu zwei Streifen, die zwei Scharniere zu einer Linie."),
        "omitted": T("Latches, hasps, tape, reed, body rings, corks, tone holes, thumb rest and all traces of use.", "Schlösser, Überfallen, Band, Blatt, Korpusringe, Korke, Tonlöcher, Daumenhalter und alle Gebrauchsspuren."),
        "thinElements": T("Panels 7 mm, key strips 7 mm and the 8 mm hinge line at true size through the 0.13 to 0.25 mm pens.", "Platten 7 mm, Klappenstreifen 7 mm und die 8-mm-Scharnierlinie in wahrer Größe über die Stifte 0,13 bis 0,25 mm."),
        "hatching": T("None: at this size the tones separate plush, leatherette, wood and metal.", "Keine: in dieser Größe trennen die Töne Plüsch, Kunstleder, Holz und Metall."),
        "styles": T("Shell pen 0.25 mm in the elevations and 0.2 mm in plan, detail 0.15 mm, keywork and hinge 0.13 mm.", "Schalenstift 0,25 mm in den Ansichten und 0,2 mm im Grundriss, Detail 0,15 mm, Mechanik und Scharnier 0,13 mm."),
        "overlays": T("The same seven regions.", "Dieselben sieben Regionen."),
    },
    200: {
        "silhouette": T("A shallow tray with its lid standing open, a lug for the handle and five dark turned bodies lying in the tray.", "Eine flache Schale mit offen stehendem Deckel, eine Lasche für den Griff und fünf dunkle Drehkörper in der Schale."),
        "retained": T("Floor, wall ring, pad, lid top, rim ring and lining, handle lug, the five parts.", "Boden, Wandring, Auflage, Deckelplatte, Randring und Futter, Grifflasche, die fünf Teile."),
        "merged": T("Handle and posts into one lug; tenons into the bodies.", "Griff und Stege zu einer Lasche; Zapfen in den Körpern."),
        "omitted": T("Bed, keywork, hinges, latches, accessories and all traces of use.", "Bett, Mechanik, Scharniere, Schlösser, Zubehör und alle Gebrauchsspuren."),
        "thinElements": T("The 7 mm panels at true size through the 0.2 mm pen.", "Die 7-mm-Platten in wahrer Größe über den 0,2-mm-Stift."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.2 mm, ground 0.25 mm.", "Körperstift 0,2 mm, Boden 0,25 mm."),
        "overlays": T("Keywork and accessories are carried by thermal patches only.", "Mechanik und Zubehör werden nur von thermischen Flächen getragen."),
    },
    500: {
        "silhouette": T("A tray of 0.85 by 0.58 mm on paper with a slab of a lid standing behind it and the bell block proud of the rim: widened for the print, the tray from 62 to 78 mm, the lid from 45 to 75 mm, the bell from 80 to 100 mm.", "Eine Schale von 0,85 mal 0,58 mm auf dem Papier mit einer Deckelplatte dahinter und dem Becherblock über dem Rand: für den Druck verbreitert, die Schale von 62 auf 78 mm, der Deckel von 45 auf 75 mm, der Becher von 80 auf 100 mm."),
        "retained": T("Tray, lid slab and one block per clarinet part.", "Schale, Deckelplatte und ein Block je Klarinettenteil."),
        "merged": T("Walls, floor, pad and bed into the filled tray; each part with its keywork into one block 75 mm across.", "Wände, Boden, Auflage und Bett zur gefüllten Schale; jedes Teil mit seiner Mechanik zu einem 75 mm breiten Block."),
        "omitted": T("The hollow of the tray, handle, hardware, accessories.", "Die Höhlung der Schale, Griff, Beschläge, Zubehör."),
        "thinElements": T("None: everything is at least 75 mm, 0.15 mm on paper.", "Keine: alles misst mindestens 75 mm, 0,15 mm auf dem Papier."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body pen 0.18 mm, ground 0.25 mm.", "Körperstift 0,18 mm, Boden 0,25 mm."),
        "overlays": T("Lining, hardware, keywork and accessories are carried by thermal patches only.", "Futter, Beschläge, Mechanik und Zubehör werden nur von thermischen Flächen getragen."),
    },
}
NEARNESS = {"elevation": lambda q: -q[2], "front": lambda q: q[0], "plan": lambda q: q[1]}


def representation(s):
    """🗺️ One authored representation: per view the parts that view shows, with its own pens, hatches and strokes, painted farthest first by the rest-pose nearness of the part."""
    plist = parts(s)
    fr = frames({})
    geometry = {}
    for view, near in NEARNESS.items():
        shown = [p for p in plist if p.views is None or view in p.views]

        def key(k):
            q = [near(world(fr, shown[k].bone, x)) for x in shown[k].points()]
            return (round(sum(q) / len(q) + 0.001 * shown[k].group, 5), k)
        geometry[view] = [shown[k].shape(2.0 + rank * 0.01, view) for rank, k in enumerate(sorted(range(len(shown)), key=key))]
    lo, hi = RANGES[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[s], "hatches": HATCHES[s], "geometry": geometry, "decisions": REP_DECISIONS[s]}


# ---------------------------------------------------------------- rig masses and sections
def tube_section(ro, material, en, de):
    """⭕️ The section of a turned tube with the 14.6 mm bore."""
    return {"areaM2": float(f"{math.pi * (ro ** 2 - BORE ** 2):.4e}"), "secondMomentM4": float(f"{math.pi / 4 * (ro ** 4 - BORE ** 4):.4e}"), "extremeFibreM": r6(ro), "material": material, "title": T(en, de)}


def finish_rig():
    """🦴️ Masses and sections into the rig."""
    by = {b["id"]: b for b in RIG_BONES}
    for bid, (m, c) in MASS.items():
        by[bid]["mass"] = {"kg": round(m, 4), "comX": r6(c[0]), "comY": r6(c[1]), "distribution": "point", "source": "authored-estimate", "reference": "wood-properties" if bid in ("case", "lid") else "clarinet-catalogues"}
    for bid, h, en, de in (("case", HB, "Open box section 290 x 62 mm of 7 mm plywood", "Offener Kastenquerschnitt 290 x 62 mm aus 7-mm-Sperrholz"), ("lid", HLID, "Tray section 290 x 45 mm of 7 mm plywood", "Schalenquerschnitt 290 x 45 mm aus 7-mm-Sperrholz")):
        by[bid]["section"] = {"areaM2": r6(CW * h - (CW - 2 * SH) * (h - SH)), "secondMomentM4": float(f"{(CW * h ** 3 - (CW - 2 * SH) * (h - SH) ** 3) / 12:.4e}"), "extremeFibreM": r6(h / 2), "material": "case-ply-leatherette", "title": T(en, de)}
    by["mouthpiece"]["section"] = tube_section(0.0125, "ebonite", "Mouthpiece shank: ebonite tube 25 mm with the 14.6 mm bore", "Mundstückschaft: Ebonitrohr 25 mm mit der Bohrung von 14,6 mm")
    by["barrel"]["section"] = tube_section(0.0165, "grenadilla", "Barrel: grenadilla tube 33 mm with the 14.6 mm bore", "Birne: Grenadillrohr 33 mm mit der Bohrung von 14,6 mm")
    by["upper-joint"]["section"] = tube_section(R_U, "grenadilla", "Upper joint: grenadilla tube 28.5 mm with the 14.6 mm bore", "Oberstück: Grenadillrohr 28,5 mm mit der Bohrung von 14,6 mm")
    by["lower-joint"]["section"] = tube_section(R_L, "grenadilla", "Lower joint: grenadilla tube 30 mm with the 14.6 mm bore", "Unterstück: Grenadillrohr 30 mm mit der Bohrung von 14,6 mm")
    by["bell"]["section"] = {"areaM2": float(f"{math.pi * (0.0175 ** 2 - 0.0125 ** 2):.4e}"), "secondMomentM4": float(f"{math.pi / 4 * (0.0175 ** 4 - 0.0125 ** 4):.4e}"), "extremeFibreM": 0.0175, "material": "grenadilla", "title": T("Bell throat: grenadilla shell 35 mm with a 25 mm bore", "Becherkehle: Grenadillschale 35 mm mit 25 mm Bohrung")}


STRUCTURE = {
    "gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [],
    "assumptions": [
        T("Stored and closed, the whole asset rests on the bottom panel of the case; carried, it hangs from the handle with its centre of mass under the grip; assembled, the two hands carry the instrument; played, the right thumb under the thumb rest carries nearly all of its weight and the embouchure steadies the mouthpiece, with finger forces of 6 N per hand on the rings and 1.5 N on a key (authored-estimate). The tenon joints are treated as rigid: a greased cork in its socket carries the bending of the 0.8 kg instrument without play.", "Gelagert und geschlossen ruht das ganze Asset auf der Bodenplatte des Etuis; getragen hängt es am Griff mit dem Schwerpunkt unter der Hand; zusammengesteckt tragen beide Hände das Instrument; gespielt trägt der rechte Daumen unter dem Daumenhalter fast das ganze Gewicht und der Ansatz führt das Mundstück, mit Fingerkräften von 6 N je Hand auf den Ringen und 1,5 N auf einer Klappe (authored-estimate). Die Zapfenverbindungen gelten als starr: ein gefetteter Kork in seiner Hülse trägt die Biegung des 0,8 kg schweren Instruments ohne Spiel."),
        T("The solver treats the asset as one rigid body per pose, so the reactions of the played instrument and of the case on the floor are summed; member masses come from turned volume less bore times density and from panel volume times density and sum to the stated mass.", "Der Löser behandelt das Asset je Pose als einen starren Körper, sodass die Auflagerkräfte des gespielten Instruments und des Etuis am Boden summiert sind; die Stabmassen stammen aus gedrechseltem Volumen abzüglich Bohrung mal Dichte und aus Plattenvolumen mal Dichte und ergeben zusammen die angegebene Masse."),
    ],
    "clinical": False,
}


def build(areas):
    """🏁️ Assembles and writes the document."""
    finish_rig()
    bx, by_, bz = bounds(P50, {})
    asset = {
        "id": "used-clarinet",
        "category": "objects",
        "title": T("Used Clarinet", "Gebrauchte Klarinette"),
        "summary": T(
            f"A second-hand Boehm-system B flat clarinet of grenadilla with 17 keys and 6 rings as a dealer or the depot of a music school offers it, cleaned and repadded: mouthpiece with reed and ligature, 65 mm barrel, upper joint, lower joint and bell ({L_TOTAL:.2f} m and {M_CLARINET:.2f} kg assembled) lie in five plush recesses of an open wooden double case of 425 x 290 x 107 mm ({M_CASE:.2f} kg) whose four recesses for the A clarinet are empty but for a swab, a tube of cork grease in the accessory compartment. The silver plating is tarnished and worn to the bare nickel silver on the touch pieces, the wood is polished by the thumb above the thumb rest, the tenon corks are dark with grease, the beak carries tooth marks, the handle is wound with cloth tape, the front edge and corners of the leatherette are scuffed and a removed sticker left its ghost. {M_TOTAL:.2f} kg together. Poses: stored open, closed, carried by the handle, assembled across the lap, played seated.",
            f"Eine gebrauchte B-Klarinette im Böhm-System aus Grenadill mit 17 Klappen und 6 Ringen, wie sie ein Händler oder das Instrumentenlager einer Musikschule anbietet, gereinigt und neu bepolstert: Mundstück mit Blatt und Blattschraube, Birne von 65 mm, Oberstück, Unterstück und Becher (zusammengesteckt {dec(L_TOTAL)} m und {dec(M_CLARINET)} kg) liegen in fünf Plüschmulden eines offenen hölzernen Doppeletuis von 425 x 290 x 107 mm ({dec(M_CASE)} kg), dessen vier Mulden für die A-Klarinette bis auf einen Durchziehwischer leer sind, eine Hülse Korkfett im Zubehörfach. Die Versilberung ist angelaufen und an den Drückern bis aufs blanke Neusilber abgegriffen, das Holz über dem Daumenhalter vom Daumen poliert, die Zapfenkorke sind dunkel vom Fett, der Schnabel trägt Zahnspuren, der Griff ist mit Gewebeband umwickelt, Vorderkante und Ecken des Kunstleders sind durchgescheuert, und ein entfernter Aufkleber hat seinen Schatten hinterlassen. Zusammen {dec(M_TOTAL)} kg. Posen: offen gelagert, geschlossen, am Griff getragen, zusammengesteckt auf dem Schoß, im Sitzen gespielt."),
        "tags": [tag(t) for t in TAG_IDS],
        "provenance": {"author": "Semio staffage authors (used and reclaimed completion, row 40)", "method": "handcrafted", "created": "2026-12-24", "references": REFS,
                       "notes": T(
                           f"Clarinet in B flat (Hornbostel-Sachs 422.211.2), Boehm system: mouthpiece 89 mm (72 mm showing), barrel 65 mm, upper joint 220 mm over its tenons (185 mm showing), lower joint 255 mm (237 mm showing), bell 101 mm with an 80 mm rim, {L_TOTAL:.3f} m assembled, bore 14.6 mm, body 28.5 and 30 mm; {M_CLARINET:.3f} kg from turned volume less bore times 1270 kg/m3 plus the keywork. Double case for a B flat and an A clarinet: 425 x 290 mm, base 62 mm and lid 45 mm of 7 mm plywood, {M_CASE:.3f} kg. The total length, the barrel length, the joint lengths and the size and mass range of double cases agree with the result summaries of two web searches of this session; every other dimension is a recalled catalogue-typical value (authored-estimate). The row asks for an open double case: it is read as the case for a pair of clarinets, of which only the B flat instrument is left. Nothing that makes the instrument unplayable is modelled. {GENERAL[0]}",
                           f"Klarinette in B (Hornbostel-Sachs 422.211.2), Böhm-System: Mundstück 89 mm (72 mm sichtbar), Birne 65 mm, Oberstück 220 mm über die Zapfen (185 mm sichtbar), Unterstück 255 mm (237 mm sichtbar), Becher 101 mm mit 80 mm Rand, zusammengesteckt {dec(L_TOTAL, 3)} m, Bohrung 14,6 mm, Korpus 28,5 und 30 mm; {dec(M_CLARINET, 3)} kg aus gedrechseltem Volumen abzüglich Bohrung mal 1270 kg/m3 zuzüglich der Mechanik. Doppeletui für eine B- und eine A-Klarinette: 425 x 290 mm, Unterteil 62 mm und Deckel 45 mm aus 7-mm-Sperrholz, {dec(M_CASE, 3)} kg. Gesamtlänge, Birnenlänge, Stücklängen sowie Größe und Massenbereich von Doppeletuis stimmen mit den Ergebniszusammenfassungen zweier Websuchen dieser Sitzung überein; jedes andere Maß ist ein erinnerter katalogtypischer Wert (authored-estimate). Die Zeile verlangt ein offenes Doppeletui: gelesen als Etui für ein Klarinettenpaar, von dem nur das B-Instrument geblieben ist. Nichts, was das Instrument unspielbar macht, ist modelliert. {GENERAL[1]}")},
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
    print(f"[DEBUG] masses { {b: round(m, 4) for b, (m, _) in MASS.items()} }")
    print(f"[DEBUG] total {M_TOTAL:.3f} clarinet {M_CLARINET:.3f} case {M_CASE:.3f} length {L_TOTAL:.3f} carry twist {CARRY_TWIST}")
    print(f"[DEBUG] bounds stored {[[round(c, 3) for c in b] for b in (bx, by_, bz)]}")
    for name, pose in (("closed", CLOSED), ("carried", {**CARRIED, "__root": {"y": CARRY_Y}}), ("assembled", ASSEMBLED), ("played", PLAYED)):
        print(f"[DEBUG] bounds {name} {[[round(c, 3) for c in b] for b in bounds(P50, pose)]}")
    for s in (50, 100, 200, 500):
        pl = parts(s)
        print(f"[DEBUG] 1:{s} body {len([p for p in pl if p.solid3d])} thermal {len(thermal_list(pl, s))} structure {len(structure_list(pl, s))}")


if __name__ == "__main__":
    build(json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) > 1 else {})
