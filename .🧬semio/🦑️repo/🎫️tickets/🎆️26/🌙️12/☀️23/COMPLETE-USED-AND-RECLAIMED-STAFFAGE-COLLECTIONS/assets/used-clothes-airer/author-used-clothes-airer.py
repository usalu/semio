"""🧺️ Authors the staffage asset `used-clothes-airer`: a second-hand folding wing clothes airer, stored folded on its long edge against the laundry basket of household linen it came with, carried, set up and in use with the linen hung wet and drying by evaporation.

Every number is hand-chosen for the real product type (reference table in `../../reports/used-clothes-airer.md`); the script only places the parts in the rig and writes the document `🔣️.json` next to itself.

@see ../../brief.md — the binding brief of the wave
"""
import json
import math
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import author_texts as TX

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
G = 9.80665

LEAN = 15.0
TW = 90.0 - LEAN
FRAME_Y = 0.89
HU, HW, RT, RC = 0.51, 0.265, 0.010, 0.03
WIRE_R = 0.00225
WIRES_C = [0.044 * k for k in range(-5, 6)]
SAG_W, SAG = -0.220, 0.014
WIRES_WING = [-0.198, -0.154, -0.110, -0.066, -0.022, 0.022, 0.066, 0.110, 0.154, 0.198]
MISSING_A = 0.154
RAILS_C = (-0.220, -0.132, -0.044, 0.022, 0.088, 0.176)
RAILS_WING = (-0.198, -0.110, -0.022, 0.066, 0.154)
PIV_U, PIV_V = -0.36, -0.022
LEG_A, LEG_AW = 1.1178, 0.243
RIV = 0.5589
LEG_BT, LEG_BW = 0.5289, 0.221
LEG_OPEN = 49.9
HINGE_U, HINGE_V = 0.53, 0.010
WING_L, WING_W, WING_R, QA = 0.37, 0.257, 0.008, 0.010
STORE_Y = 0.2759
STORE_Z = -0.1831
KNUCKLE = 0.283
USE_Z = -0.484
BASKET_X, BASKET_Z = -0.16, 0.0665
BK = dict(lx=0.62, lz=0.42, h=0.27, r=0.06, wall=0.0025, taper=0.894, floor=0.003)

KGM = {"tube20": 0.333, "tube16": 0.264, "wire": 0.0674, "rod6": 0.222}


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def rnd(v):
    """🔢️ A number rounded to a hundredth of a millimetre."""
    return round(float(v), 5) + 0.0


def rnd7(v):
    """🎯️ A quaternion component at nine decimals, so the quaternion stays of unit length."""
    return round(float(v), 9) + 0.0


def mul(a, b):
    """✖️ The product of two 3 x 3 matrices."""
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def apply(m, p):
    """➡️ A matrix applied to a vector."""
    return [sum(m[i][k] * p[k] for k in range(3)) for i in range(3)]


def placement(angle, twist):
    """🧭️ The rotation Rw(angle) · Ru(twist) of a bone in its parent, columns u, v, w (README, rest placement of a bone)."""
    a, t = math.radians(angle), math.radians(twist)
    rw = [[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1]]
    ru = [[1, 0, 0], [0, math.cos(t), math.sin(t)], [0, -math.sin(t), math.cos(t)]]
    return mul(rw, ru)


BONES = {}
ORDER = []


def bone(id, parent, x, y, z, angle, twist, length, joint, title):
    """🦴️ Declares a rig bone at rest."""
    BONES[id] = dict(id=id, parent=parent, x=x, y=y, z=z, angle=angle, twist=twist, length=length, joint=joint, title=title)
    ORDER.append(id)


def solve(offsets=None):
    """🧮️ The world frames (origin, rotation) of every bone for pose offsets, by the chain of the README."""
    offsets = offsets or {}
    frames = {}
    for id in ORDER:
        b = BONES[id]
        o = offsets.get(id, {})
        rest = placement(b["angle"], b["twist"])
        off = placement(o.get("angleDeg", 0), o.get("twistDeg", 0))
        local = [b["x"] + o.get("dx", 0), b["y"] + o.get("dy", 0), b["z"] + o.get("dz", 0)]
        if b["parent"] is None:
            frames[id] = (local, mul(rest, off))
        else:
            po, pr = frames[b["parent"]]
            q = apply(pr, local)
            frames[id] = ([po[i] + q[i] for i in range(3)], mul(mul(pr, rest), off))
    return frames


def world(frames, id, p):
    """🌍️ A bone-local point in world coordinates (x ahead, y up, z left)."""
    o, r = frames[id]
    q = apply(r, p)
    return [o[i] + q[i] for i in range(3)]


LAUNDRY = [
    dict(id="tea-towel-1", region="tea-towels", material="cotton-woven", len=0.50, drop=0.35, th=0.006, hx=-0.25, hw=0.176, lx=0.0, lz=0.0, kg=0.070, tone=0.92),
    dict(id="guest-towel-1", region="terry-towels", material="cotton-terry", len=0.30, drop=0.25, th=0.012, hx=-0.72, hw=0.066, lx=-0.08, lz=0.03, kg=0.068, tone=0.7),
    dict(id="tea-towel-2", region="tea-towels", material="cotton-woven", len=0.50, drop=0.35, th=0.006, hx=0.25, hw=0.088, lx=0.0, lz=0.0, kg=0.070, tone=0.92),
    dict(id="pillowcase", region="pillowcase", material="cotton-percale", len=0.40, drop=0.30, th=0.008, hx=-0.28, hw=-0.044, lx=-0.03, lz=0.02, kg=0.062, tone=0.82),
    dict(id="tea-towel-3", region="tea-towels", material="cotton-woven", len=0.50, drop=0.35, th=0.006, hx=0.02, hw=-0.132, lx=0.0, lz=0.0, kg=0.070, tone=0.92),
    dict(id="guest-towel-2", region="terry-towels", material="cotton-terry", len=0.30, drop=0.25, th=0.012, hx=0.72, hw=-0.110, lx=0.07, lz=-0.03, kg=0.068, tone=0.7),
]


def place_laundry():
    """🧺️ Stack heights in the basket, the pivot about which each piece swings from lying to hanging and its profile in the bone frame."""
    y = BK["floor"]
    for p in LAUNDRY:
        yl = y + p["th"] / 2
        y += p["th"]
        zl = BASKET_Z + p["lz"]
        yh = FRAME_Y + WIRE_R + 0.001 - p["drop"] / 2
        zh = USE_Z + p["hw"]
        pz = (zh + zl + yh - yl) / 2
        py = yh + zl - pz
        dy, dz = yl - py, zl - pz
        rad = math.hypot(dy, dz)
        phi = math.degrees(math.atan2(-dz, dy))
        c, s = math.cos(math.radians(phi)), math.sin(math.radians(phi))
        prof = []
        for a, b in ((-p["th"] / 2, -p["drop"] / 2), (p["th"] / 2, -p["drop"] / 2), (p["th"] / 2, p["drop"] / 2), (-p["th"] / 2, p["drop"] / 2)):
            prof.append([rnd(rad + a * c - b * s), rnd(a * s + b * c)])
        p.update(py=py, pz=pz, rad=rad, phi=phi, prof=prof, yl=yl, wx=BASKET_X + p["lx"])


place_laundry()

FIXED = {"type": "fixed"}
bone("ground", None, 0, 0, 0, 0, 0, 0, FIXED, TX.BONE["ground"])
bone("basket", "ground", BASKET_X, 0, BASKET_Z, 0, 0, 0, FIXED, TX.BONE["basket"])
for p in LAUNDRY:
    bone(p["id"] + "-slide", "basket", p["lx"], p["py"], p["pz"] - BASKET_Z, 0, 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -1.0, "maxM": 1.0}, T(TX.LAUNDRY[p["id"]][0] + ": travel along the rails from the basket to its place", TX.LAUNDRY[p["id"]][1] + ": Weg entlang der Stäbe vom Korb an seinen Platz"))
    bone(p["id"], p["id"] + "-slide", 0, 0, 0, 0, p["phi"], 0, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -90, "twistMaxDeg": 0}, T(TX.LAUNDRY[p["id"]][0] + " (swings a quarter turn from lying in the basket to hanging over its rail)", TX.LAUNDRY[p["id"]][1] + " (schwenkt eine Vierteldrehung vom Liegen im Korb zum Hängen über seinem Stab)"))
bone("lift", "ground", 0, STORE_Y, STORE_Z, 0, 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.75, "swayMinM": -0.45, "swayMaxM": 0}, TX.BONE["lift"])
bone("airer", "lift", 0, 0, 0, 0, TW, HU, {"type": "revolute", "minDeg": -20, "maxDeg": 20, "twistMinDeg": -TW, "twistMaxDeg": LEAN}, TX.BONE["airer"])
bone("wing-a", "airer", -HINGE_U, HINGE_V, 0, 0, 0, WING_L, {"type": "revolute", "minDeg": 0, "maxDeg": 180}, TX.BONE["wing-a"])
bone("wing-b", "airer", HINGE_U, HINGE_V, 0, 180, 0, WING_L, {"type": "revolute", "minDeg": -180, "maxDeg": 0}, TX.BONE["wing-b"])
bone("leg-a", "airer", PIV_U, PIV_V, 0, 0, 0, LEG_A, {"type": "revolute", "minDeg": -LEG_OPEN, "maxDeg": 0}, TX.BONE["leg-a"])
bone("leg-b", "leg-a", RIV, 0, 0, 0, 0, LEG_BT, {"type": "revolute", "minDeg": 0, "maxDeg": 2 * LEG_OPEN}, TX.BONE["leg-b"])

REST = solve()
USE_Y = FRAME_Y - STORE_Y
STAND = {"lift": {"dy": rnd(USE_Y), "dz": rnd(USE_Z - STORE_Z)}, "airer": {"twistDeg": -TW}, "leg-a": {"angleDeg": -LEG_OPEN}, "leg-b": {"angleDeg": 2 * LEG_OPEN}}
SET_UP = dict(STAND, **{"wing-a": {"angleDeg": 150}, "wing-b": {"angleDeg": -150}})
IN_USE = dict(STAND, **{"wing-a": {"angleDeg": 180}, "wing-b": {"angleDeg": -180}})
for p in LAUNDRY:
    IN_USE[p["id"] + "-slide"] = {"dx": rnd(p["hx"] - p["wx"])}
    IN_USE[p["id"]] = {"twistDeg": -90}
CARRIED = {"lift": {"dy": 0.24, "dz": -0.22}, "airer": {"twistDeg": LEAN}}
LIFTING = {"lift": {"dy": 0.05, "dz": -0.05}, "airer": {"twistDeg": LEAN / 2}}
UNFOLDING = {"lift": {"dy": rnd(USE_Y * 0.75), "dz": rnd(USE_Z - STORE_Z)}, "airer": {"twistDeg": -TW}, "leg-a": {"angleDeg": -24}, "leg-b": {"angleDeg": 48}}
LEVEL = {"lift": {"dy": 0.33, "dz": -0.2}, "airer": {"twistDeg": -TW / 2}}


class Scale:
    """🧰️ The model of one scale under construction: body, thermal and structure solids and the shapes that draw them."""

    def __init__(self, n):
        self.n, self.body, self.thermal, self.structure, self.shapes, self.flat = n, [], [], [], [], {"elevation": [], "front": [], "plan": []}
        self.ref, self.area, self.box, self.plan = {}, {}, [], {}

    def solid(self, s, region, pts, pad, area=0.0, struct=None, thermal=True):
        """🧱️ Adds a body solid with its thermal reference, an optional structure reference and its extent for depth ranking and dimensions."""
        self.body.append(s)
        if thermal and not s.get("texture"):
            self.thermal.append({"id": "th-" + s["id"], "of": s["id"], "region": region})
            self.area[region] = self.area.get(region, 0.0) + area
        if struct:
            self.structure.append({"id": ("m-" if struct == "member" else "j-") + s["id"], "of": s["id"], "member": s["bone"], "part": struct})
        w = [world(REST, s["bone"], p) for p in pts]
        self.ref[s["id"]] = [sum(q[i] for q in w) / len(w) for i in range(3)]
        if not s.get("texture"):
            for q in w:
                self.box.append(([q[i] - pad for i in range(3)], [q[i] + pad for i in range(3)]))
        return s

    def tube(self, id, b, p0, p1, r, material, region, tone, struct="member", slender=False, role="body", pen=None, texture=False, draw=True, ink=None, wide=None, across=None):
        """🥢️ A round bar between two bone-local points: a capsule solid and the member shape that draws it in every view, on paper in the tone `ink` where the solid keeps the tone of its surface, `across` metres wide in every view where the bar is thinner than a line can be compared at, and in plan `wide` metres across with a 0.102 mm pen, so that stacked bars keep a pale core. A slender bar is drawn from tip to tip of its round ends, so drawing and solid end at the same place however the bar is turned."""
        s = {"id": id, "kind": "capsule", "bone": b, "material": material, "role": role, "tone": tone, "p0": [rnd(v) for v in p0], "p1": [rnd(v) for v in p1], "r0": r, "r1": r}
        if slender:
            s["slender"] = True
        if texture:
            s["texture"] = True
        length = math.dist(p0, p1)
        self.solid(s, region, [p0, p1], r, 2 * math.pi * r * length, None if texture else struct)
        if draw:
            tip = r / length if slender else 0.0
            ends = [[rnd(p[i] + e * tip * (p1[i] - p0[i])) for i in range(3)] for p, e in ((p0, -1), (p1, 1))]
            sh = {"kind": "member", "id": id, "bone": b, "role": role, "filled": True, "tone": tone if ink is None else ink, "region": region, "material": material, "from": dict(zip("xyz", ends[0])), "to": dict(zip("xyz", ends[1])), "section": {"kind": "circle", "d": rnd(across or 2 * r)}}
            if pen:
                sh["penMm"] = pen
            if wide:
                self.plan[id] = {"section": {"kind": "circle", "d": wide}, "penMm": 0.102}
            self.shapes.append((sh, id))
        return s

    def group(self, id, b, ids, material, region, tone, role="body", pen=None, hatch=None, regions=None, rank=None):
        """🖼️ A body shape that draws named solids of one bone as their projection in every view."""
        sh = {"kind": "body", "id": id, "bone": b, "role": role, "filled": True, "tone": tone, "region": region, "material": material, "of": ids}
        sh = {k: v for k, v in sh.items() if v is not None}
        if pen:
            sh["penMm"] = pen
        if hatch:
            sh["hatch"] = hatch
        if regions:
            sh["regions"] = regions
        if rank:
            self.ref["rank:" + id] = world(REST, b, rank)
        self.shapes.append((sh, "rank:" + id if rank else ids[0]))

    def cyl(self, id, b, p0, p1, r, material, region, tone, struct=None, role="body", texture=False):
        """🛢️ A solid cylinder between two bone-local points (a revolve about its own axis)."""
        length = math.dist(p0, p1)
        axis = [(p1[i] - p0[i]) / length for i in range(3)]
        s = {"id": id, "kind": "revolve", "bone": b, "material": material, "role": role, "tone": tone, "profile": [[0, 0], [0, r], [rnd(length), r], [rnd(length), 0]], "axis": [rnd(v) for v in axis], "origin": [rnd(v) for v in p0]}
        if texture:
            s["texture"] = True
        e = [1, 0, 0] if abs(axis[0]) < 0.9 else [0, 1, 0]
        a = [axis[1] * e[2] - axis[2] * e[1], axis[2] * e[0] - axis[0] * e[2], axis[0] * e[1] - axis[1] * e[0]]
        n = math.sqrt(sum(v * v for v in a))
        a = [v / n for v in a]
        c = [axis[1] * a[2] - axis[2] * a[1], axis[2] * a[0] - axis[0] * a[2], axis[0] * a[1] - axis[1] * a[0]]
        rim = [[p[i] + r * (math.cos(t) * a[i] + math.sin(t) * c[i]) for i in range(3)] for p in (p0, p1) for t in (k * math.pi / 8 for k in range(16))]
        return self.solid(s, region, rim, 0.0, 2 * math.pi * r * length + 2 * math.pi * r * r, struct)

    def block(self, id, b, c, size, material, region, tone, struct=None, role="body", corner=None, flags=None, area=None, thermal=True):
        """📦️ A box centred at a bone-local point with its edges along u, v, w."""
        s = {"id": id, "kind": "box", "bone": b, "material": material, "role": role, "tone": tone, "size": [rnd(v) for v in size], "transform": {"translation": [rnd(v) for v in c]}}
        if corner:
            s["cornerRadius"] = corner
        s.update(flags or {})
        h = [v / 2 for v in size]
        pts = [[c[0] + i * h[0], c[1] + j * h[1], c[2] + k * h[2]] for i in (-1, 1) for j in (-1, 1) for k in (-1, 1)]
        a = 2 * (size[0] * size[1] + size[1] * size[2] + size[0] * size[2]) if area is None else area
        return self.solid(s, region, pts, 0.0, a, struct, thermal)

    def prism(self, id, b, profile, plane, a, c, material, region, tone, holes=None, taper=None, flags=None, role="body", area=0.0):
        """🧇️ An extruded profile on a bone plane."""
        s = {"id": id, "kind": "extrude", "bone": b, "material": material, "role": role, "tone": tone, "profile": [[rnd(p[0]), rnd(p[1])] for p in profile]}
        if holes:
            s["holes"] = [[[rnd(p[0]), rnd(p[1])] for p in h] for h in holes]
        s.update({"plane": plane, "from": rnd(a), "to": rnd(c)})
        if taper:
            s["taperTo"] = taper
        s.update(flags or {})
        pts = []
        for p in profile:
            for e in (a, c):
                pts.append({"xy": [p[0], p[1], e], "yz": [e, p[0], p[1]], "zx": [p[1], e, p[0]]}[plane])
        return self.solid(s, region, pts, 0.0, area)

    def mass(self, r):
        """⚖️ A mass marker at the centre of mass of every bone that carries mass."""
        for id, (kg, com) in MASSES.items():
            self.structure.append({"id": "mass-" + id, "kind": "ellipsoid", "bone": id, "material": MASS_MATERIAL.get(id, "steel-coated"), "role": "detail", "tone": 0.4, "radii": [r, r, r], "transform": {"translation": [rnd(com[0]), rnd(com[1]), MASS_W.get(id, 0)]}, "member": id, "part": "mass"})

    def emitters(self, t):
        """💨️ The outlet patches of the three vapour emitters: a pad proud of the hung cloth at the middle of one piece per region."""
        for eid, pid in EMITTERS:
            p = next(q for q in LAUNDRY if q["id"] == pid)
            c, s = math.cos(math.radians(p["phi"])), math.sin(math.radians(p["phi"]))
            h = max(t, p["th"] + 0.002) / 2
            w = max(0.05, 4 * t)
            prof = [[rnd(p["rad"] + a * c - e * s), rnd(a * s + e * c)] for a, e in ((-h, -w), (h, -w), (h, w), (-h, w))]
            self.thermal.append({"id": "th-" + eid, "kind": "extrude", "bone": pid, "material": p["material"], "role": "detail", "tone": p["tone"], "profile": prof, "plane": "yz", "from": rnd(-w), "to": rnd(w), "tags": [eid], "region": p["region"]})

    def laundry(self, pen=None, hatch=None):
        """👕️ The six pieces of linen: thin slabs that keep their physical thickness as declared sheets."""
        for p in LAUNDRY:
            a = 2 * p["len"] * p["drop"] + 2 * (p["len"] + p["drop"]) * p["th"]
            s = self.prism(p["id"], p["id"], p["prof"], "yz", -p["len"] / 2, p["len"] / 2, p["material"], p["region"], p["tone"], flags={"sheet": True}, area=a)
            s["profile"] = [[rnd(i * p["th"] / 2), rnd(j * p["drop"] / 2)] for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            s["transform"] = {"translation": [0, rnd(p["rad"]), 0], "rotation": [rnd7(math.sin(math.radians(p["phi"]) / 2)), 0, 0, rnd7(math.cos(math.radians(p["phi"]) / 2))]}
            self.group(p["id"], p["id"], [p["id"]], p["material"], p["region"], p["tone"], pen=pen, hatch=hatch if p["region"] == "terry-towels" else None)


EMITTERS = [("vapour-tea-towels", "tea-towel-3"), ("vapour-terry-towels", "guest-towel-1"), ("vapour-pillowcase", "pillowcase")]
MASS_MATERIAL = {"basket": "pp-basket", "tea-towel-1": "cotton-woven", "tea-towel-2": "cotton-woven", "tea-towel-3": "cotton-woven", "guest-towel-1": "cotton-terry", "guest-towel-2": "cotton-terry", "pillowcase": "cotton-percale"}
ST, WI, PL = "steel-coated", "wire-pvc", "pp-yellowed"
MASS_W = {"wing-a": 0.022, "wing-b": 0.022}


def rounded(lx, lz, r, n):
    """⭕️ A rounded rectangle about the origin as (w, u) points for the plane zx, counter-clockwise."""
    out = []
    for cx, cz, a0 in ((lx / 2 - r, lz / 2 - r, 0), (-(lx / 2 - r), lz / 2 - r, 90), (-(lx / 2 - r), -(lz / 2 - r), 180), (lx / 2 - r, -(lz / 2 - r), 270)):
        for k in range(n + 1):
            a = math.radians(a0 + 90 * k / n)
            out.append((cz + r * math.sin(a), cx + r * math.cos(a)))
    return out


def ring_area(lx, lz, r):
    """📐️ Area and perimeter of a rounded rectangle."""
    return lx * lz - (4 - math.pi) * r * r, 2 * (lx - 2 * r) + 2 * (lz - 2 * r) + 2 * math.pi * r


def corner(sc, id, b, c, su, sw, r, rt, n, plane_v, material=ST, region="frame", tone=0.9, pen=None):
    """↪️ A bent tube corner as n chords of its centre-line arc from the side tube to the cross tube."""
    pts = []
    for k in range(n + 1):
        a = math.radians(90 * k / n)
        pts.append([c[0] + su * r * math.sin(a), plane_v, c[1] + sw * r * math.cos(a)])
    for k in range(n):
        sc.tube(f"{id}-{k + 1}", b, pts[k], pts[k + 1], rt, material, region, tone, pen=pen)


def wing_q(b):
    """🪽️ The sign of the wing plane offset: wing-b rests turned half a turn, so its normal is reversed."""
    return QA if b == "wing-a" else -QA


def basket50(sc):
    """🧺️ 1:50: the basket as a tapered shell with rolled rim, thin floor and the chipped rim corner."""
    top = rounded(BK["lx"], BK["lz"], BK["r"], 5)
    inner = rounded(BK["lx"] - 2 * BK["wall"], BK["lz"] - 2 * BK["wall"], BK["r"] - BK["wall"], 5)
    a_top, per_top = ring_area(BK["lx"], BK["lz"], BK["r"])
    k = BK["taper"]
    wall = (per_top * (1 + k) / 2) * 0.262 * 2
    sc.prism("basket-wall", "basket", top, "zx", 0.0, 0.262, "pp-basket", "basket", 0.55, holes=[inner], taper=[k, 1], area=wall)
    bottom = rounded(BK["lx"] * k, BK["lz"] * k, BK["r"] * k, 5)
    sc.prism("basket-floor", "basket", bottom, "zx", 0.0, BK["floor"], "pp-basket", "basket", 0.5, flags={"sheet": True}, area=2 * a_top * k * k)
    rim = rounded(BK["lx"] + 0.016, BK["lz"] + 0.016, BK["r"] + 0.008, 5)
    chipped = []
    for w, u in rim:
        chipped.append((w, u))
    notch = [(0.218, 0.10), (0.2125, 0.105), (0.2125, 0.145), (0.218, 0.15)]
    i = next(j for j, (w, u) in enumerate(chipped) if abs(w - 0.218) < 1e-9 and u < 0.2)
    rim = chipped[: i + 1] if chipped[i][1] > 0.15 else chipped
    out = []
    done = False
    for j, (w, u) in enumerate(chipped):
        out.append((w, u))
        nw, nu = chipped[(j + 1) % len(chipped)]
        if not done and abs(w - 0.218) < 1e-9 and abs(nw - 0.218) < 1e-9 and min(u, nu) < 0.10 and max(u, nu) > 0.15:
            out += notch if u < nu else notch[::-1]
            done = True
    assert done
    sc.prism("basket-rim", "basket", out, "zx", 0.260, BK["h"], "pp-basket", "basket", 0.6, holes=[inner], area=per_top * (0.0105 * 2 + 0.01 * 2))
    sc.group("basket-floor", "basket", ["basket-floor"], "pp-basket", "basket", 0.5)
    sc.group("basket", "basket", ["basket-wall", "basket-rim"], "pp-basket", "basket", 0.55)


def frame_rect(sc, corners, pen):
    """🔲️ The centre frame of the airer: two long side tubes, two end tubes and the bent corners."""
    x = HU - RC
    z = HW - RC
    for side, sw in (("l", 1), ("r", -1)):
        sc.tube(f"frame-side-{side}", "airer", [-x, 0, sw * HW], [x, 0, sw * HW], RT, ST, "frame", 0.9, pen=pen)
    for end, su in (("a", -1), ("b", 1)):
        sc.tube(f"frame-end-{end}", "airer", [su * HU, 0, -z], [su * HU, 0, z], RT, ST, "frame", 0.9, pen=pen)
        for side, sw in (("l", 1), ("r", -1)):
            corner(sc, f"frame-corner-{end}{side}", "airer", (su * x, sw * z), su, sw, RC, RT, corners, 0, pen=pen)


def leg_frames(sc, corners, pen, tone_a=0.86, tone_b=0.8):
    """🦵️ The two U-shaped leg frames: side tubes, floor tube and bends of each."""
    for side, sw in (("l", 1), ("r", -1)):
        sc.tube(f"leg-a-side-{side}", "leg-a", [-0.015, 0, sw * LEG_AW], [LEG_A - RC, 0, sw * LEG_AW], RT, ST, "frame", tone_a, pen=pen)
        corner(sc, f"leg-a-corner-{side}", "leg-a", (LEG_A - RC, sw * (LEG_AW - RC)), 1, sw, RC, RT, corners, 0, tone=tone_a, pen=pen)
        sc.tube(f"leg-b-side-{side}", "leg-b", [-LEG_BT, 0, sw * LEG_BW], [LEG_BT, 0, sw * LEG_BW], RT, ST, "frame", tone_b, pen=pen)
        corner(sc, f"leg-b-corner-{side}", "leg-b", (-LEG_BT, sw * (LEG_BW - RC)), -1, sw, RC, RT, corners, 0, tone=tone_b, pen=pen)
    sc.tube("leg-a-floor", "leg-a", [LEG_A, 0, -(LEG_AW - RC)], [LEG_A, 0, LEG_AW - RC], RT, ST, "frame", tone_a, pen=pen)
    sc.tube("leg-b-floor", "leg-b", [-RIV, 0, -(LEG_BW - RC)], [-RIV, 0, LEG_BW - RC], RT, ST, "frame", tone_b, pen=pen)


def wing_frame(sc, b, corners, pen, tone=0.94):
    """🪽️ One wing: two arms, the outer tube and its bends."""
    q = wing_q(b)
    for side, sw in (("l", 1), ("r", -1)):
        sc.tube(f"{b}-arm-{side}", b, [0, q, sw * WING_W], [WING_L - 0.025, q, sw * WING_W], WING_R, ST, "frame", tone, pen=pen)
        corner(sc, f"{b}-corner-{side}", b, (WING_L - 0.025, sw * (WING_W - 0.025)), 1, sw, 0.025, WING_R, corners, q, tone=tone, pen=pen)
    sc.tube(f"{b}-outer", b, [WING_L, q, -(WING_W - 0.025)], [WING_L, q, WING_W - 0.025], WING_R, ST, "frame", tone, pen=pen)


def build50():
    """🔍️ 1:50, smallest feature 7.5 mm: every tube with its bends in two chords, every rail, the fittings and the traces of use."""
    sc = Scale(50)
    basket50(sc)
    sc.laundry(hatch="terry")
    leg_frames(sc, 2, 0.18)
    for side, sw in (("l", 1), ("r", -1)):
        sc.cyl(f"leg-a-sleeve-{side}", "leg-a", [LEG_A, 0, sw * 0.115], [LEG_A, 0, sw * 0.195], 0.013, PL if side == "l" else "cloth-tape", "fittings", 0.72 if side == "l" else 0.45)
        sc.cyl(f"leg-b-sleeve-{side}", "leg-b", [-RIV, 0, sw * 0.095], [-RIV, 0, sw * 0.175], 0.013, PL, "fittings", 0.72)
        sc.cyl(f"rivet-{side}", "leg-a", [RIV, 0, sw * 0.209], [RIV, 0, sw * 0.255], 0.007, "zinc-steel", "fittings", 0.4, struct="joint")
        sc.tube(f"catch-arm-{side}", "leg-b", [LEG_BT, 0, sw * LEG_BW], [LEG_BT + 0.0214, 0.018, sw * LEG_BW], 0.007, PL, "fittings", 0.72, struct=None, draw=False)
        sc.block(f"catch-saddle-{side}", "leg-b", [LEG_BT + 0.0214, 0.0185, sw * 0.243], [0.024, 0.010, 0.058], PL, "fittings", 0.72)
        sc.block(f"pivot-saddle-{side}", "airer", [PIV_U, -0.008, sw * 0.254], [0.034, 0.048, 0.048], PL, "fittings", 0.72, struct="joint", corner=0.005)
    sc.cyl("tape-wrap", "leg-a", [0.30, 0, -LEG_AW], [0.36, 0, -LEG_AW], 0.0118, "cloth-tape", "fittings", 0.45)
    sc.group("leg-a-fittings", "leg-a", ["leg-a-sleeve-l", "leg-a-sleeve-r", "rivet-l", "rivet-r", "tape-wrap"], PL, "fittings", 0.6, role="detail")
    sc.group("leg-b-fittings", "leg-b", ["leg-b-sleeve-l", "leg-b-sleeve-r", "catch-arm-l", "catch-arm-r", "catch-saddle-l", "catch-saddle-r"], PL, "fittings", 0.72, role="detail")
    frame_rect(sc, 2, 0.18)
    for k, w in enumerate(WIRES_C):
        if abs(w - SAG_W) < 1e-9:
            sc.tube("rail-c-sag-a", "airer", [-0.50, 0, w], [0, -SAG, w], WIRE_R, WI, "wires", 0.8, slender=True, role="detail", pen=0.18)
            sc.tube("rail-c-sag-b", "airer", [0, -SAG, w], [0.50, 0, w], WIRE_R, WI, "wires", 0.8, slender=True, role="detail", pen=0.18)
        else:
            sc.tube(f"rail-c-{k + 1}", "airer", [-0.50, 0, w], [0.50, 0, w], WIRE_R, WI, "wires", 0.8, slender=True, role="detail", **(dict(pen=0.18) if k == 10 else dict(pen=0.142, wide=0.0075)))
    for k, w in enumerate((0.088, 0.176, 0.220, -0.088)):
        sc.tube(f"rust-{k + 1}", "airer", [0.478, 0, w], [0.50, 0, w], 0.004, "rust", "wires", 0.3, role="texture", texture=True, draw=False)
    sc.group("rust", "airer", ["rust-1", "rust-2", "rust-3", "rust-4"], "rust", "wires", 0.3, role="texture", pen=0.13)
    for k, (u, w) in enumerate(((0.30, 0.176), (0.34, 0.176), (-0.10, -0.132))):
        sc.block(f"peg-{k + 1}", "airer", [u, -0.028, w], [0.010, 0.072, 0.012], "beech-peg", "fittings", 0.6)
    for side, sw in (("l", 1), ("r", -1)):
        sc.group(f"pivot-saddle-{side}", "airer", [f"pivot-saddle-{side}"], PL, "fittings", 0.72, role="detail", rank=[PIV_U, -0.008, sw * 0.279])
    sc.group("pegs", "airer", ["peg-1", "peg-2", "peg-3"], "beech-peg", "fittings", 0.6, role="detail")
    for b in ("wing-a", "wing-b"):
        q = wing_q(b)
        wing_frame(sc, b, 2, 0.18)
        sc.tube(f"{b}-rod", b, [0.018, q, -WING_W], [0.018, q, WING_W], 0.003, ST, "frame", 0.9, slender=True, role="detail", pen=0.142, wide=0.0075)
        for k, w in enumerate(WIRES_WING):
            if b == "wing-a" and abs(w - MISSING_A) < 1e-9:
                continue
            sc.tube(f"{b}-rail-{k + 1}", b, [0.018, q, w], [WING_L, q, w], WIRE_R, WI, "wires", 0.8, slender=True, role="detail", pen=0.142, wide=0.0075)
        for side, sw in (("l", 1), ("r", -1)):
            sc.cyl(f"{b}-hinge-{side}", b, [0, 0, sw * 0.247], [0, 0, sw * KNUCKLE], 0.020, PL, "fittings", 0.72, struct="joint")
        for side, sw in (("l", 1), ("r", -1)):
            sc.group(f"{b}-hinge-{side}", b, [f"{b}-hinge-{side}"], PL, "fittings", 0.72, role="detail", rank=[0, 0, sw * 0.285])
    sc.mass(0.009)
    sc.emitters(0.0075)
    return sc


def build100():
    """🔎️ 1:100, smallest feature 15 mm: tubes with single-chord bends, every rail, hinges, pivot saddles, catches and foot sleeves; pegs, rivets, tape and the sag are below the feature."""
    sc = Scale(100)
    top = rounded(BK["lx"], BK["lz"], BK["r"], 3)
    inner = rounded(BK["lx"] - 2 * BK["wall"], BK["lz"] - 2 * BK["wall"], BK["r"] - BK["wall"], 3)
    a_top, per_top = ring_area(BK["lx"], BK["lz"], BK["r"])
    sc.prism("basket-wall", "basket", top, "zx", 0.0, 0.254, "pp-basket", "basket", 0.55, holes=[inner], taper=[BK["taper"], 1], area=per_top * (1 + BK["taper"]) / 2 * 0.254 * 2)
    sc.prism("basket-floor", "basket", rounded(BK["lx"] * BK["taper"], BK["lz"] * BK["taper"], BK["r"] * BK["taper"], 3), "zx", 0.0, BK["floor"], "pp-basket", "basket", 0.5, flags={"sheet": True}, area=2 * a_top * BK["taper"] ** 2)
    sc.prism("basket-rim", "basket", rounded(BK["lx"] + 0.016, BK["lz"] + 0.016, BK["r"] + 0.008, 3), "zx", 0.254, BK["h"], "pp-basket", "basket", 0.6, holes=[inner], area=per_top * (0.0105 * 2 + 0.016 * 2))
    sc.group("basket-floor", "basket", ["basket-floor"], "pp-basket", "basket", 0.5)
    sc.group("basket", "basket", ["basket-wall", "basket-rim"], "pp-basket", "basket", 0.55)
    sc.laundry()
    leg_frames(sc, 1, 0.18)
    for side, sw in (("l", 1), ("r", -1)):
        sc.cyl(f"leg-a-sleeve-{side}", "leg-a", [LEG_A, 0, sw * 0.11], [LEG_A, 0, sw * 0.20], 0.013, PL, "fittings", 0.7)
        sc.cyl(f"leg-b-sleeve-{side}", "leg-b", [-RIV, 0, sw * 0.09], [-RIV, 0, sw * 0.18], 0.013, PL, "fittings", 0.7)
        sc.tube(f"catch-arm-{side}", "leg-b", [LEG_BT, 0, sw * LEG_BW], [LEG_BT + 0.0214, 0.018, sw * LEG_BW], 0.0075, PL, "fittings", 0.7, struct=None, draw=False)
        sc.block(f"catch-saddle-{side}", "leg-b", [LEG_BT + 0.0214, 0.0205, sw * 0.243], [0.024, 0.015, 0.058], PL, "fittings", 0.7)
        sc.block(f"pivot-saddle-{side}", "airer", [PIV_U, -0.008, sw * 0.254], [0.036, 0.048, 0.048], PL, "fittings", 0.7, struct="joint")
    sc.group("leg-a-fittings", "leg-a", ["leg-a-sleeve-l", "leg-a-sleeve-r"], PL, "fittings", 0.7, role="detail")
    sc.group("leg-b-fittings", "leg-b", ["leg-b-sleeve-l", "leg-b-sleeve-r", "catch-arm-l", "catch-arm-r", "catch-saddle-l", "catch-saddle-r"], PL, "fittings", 0.7, role="detail")
    frame_rect(sc, 1, 0.25)
    for k, w in enumerate(WIRES_C):
        sc.tube(f"rail-c-{k + 1}", "airer", [-0.50, 0, w], [0.50, 0, w], WIRE_R, WI, "wires", 0.8, slender=True, role="detail", pen=0.18)
    for side, sw in (("l", 1), ("r", -1)):
        sc.group(f"pivot-saddle-{side}", "airer", [f"pivot-saddle-{side}"], PL, "fittings", 0.7, role="detail", pen=0.18, rank=[PIV_U, -0.008, sw * 0.279])
    for b in ("wing-a", "wing-b"):
        q = wing_q(b)
        wing_frame(sc, b, 1, 0.18)
        for k, w in enumerate(WIRES_WING):
            if b == "wing-a" and abs(w - MISSING_A) < 1e-9:
                continue
            sc.tube(f"{b}-rail-{k + 1}", b, [0.012, q, w], [WING_L, q, w], WIRE_R, WI, "wires", 0.8, slender=True, role="detail", pen=0.18)
        sc.tube(f"{b}-rod", b, [0.012, q, -WING_W], [0.012, q, WING_W], 0.003, ST, "frame", 0.9, slender=True, role="detail", pen=0.18)
        for side, sw in (("l", 1), ("r", -1)):
            sc.cyl(f"{b}-hinge-{side}", b, [0, 0, sw * 0.249], [0, 0, sw * KNUCKLE], 0.020, PL, "fittings", 0.7, struct="joint")
        for side, sw in (("l", 1), ("r", -1)):
            sc.group(f"{b}-hinge-{side}", b, [f"{b}-hinge-{side}"], PL, "fittings", 0.7, role="detail", pen=0.18, rank=[0, 0, sw * 0.285])
    sc.mass(0.016)
    sc.emitters(0.015)
    return sc


def build200():
    """🔭️ 1:200, smallest feature 30 mm: every frame as four straight tubes at their true section, the rails typified to six and five that stay where the linen hangs, hinge, pivot and catch blocks at the feature."""
    sc = Scale(200)
    top = rounded(BK["lx"] + 0.016, BK["lz"] + 0.016, BK["r"] + 0.008, 2)
    inner = rounded(BK["lx"] - 2 * BK["wall"], BK["lz"] - 2 * BK["wall"], BK["r"] - BK["wall"], 2)
    a_top, per_top = ring_area(BK["lx"], BK["lz"], BK["r"])
    sc.prism("basket-wall", "basket", top, "zx", 0.0, BK["h"], "pp-basket", "basket", 0.55, holes=[inner], taper=[BK["taper"], 1], area=per_top * (1 + BK["taper"]) / 2 * BK["h"] * 2)
    sc.prism("basket-floor", "basket", rounded(BK["lx"] * BK["taper"], BK["lz"] * BK["taper"], BK["r"] * BK["taper"], 2), "zx", 0.0, BK["floor"], "pp-basket", "basket", 0.5, flags={"sheet": True}, area=2 * a_top * BK["taper"] ** 2)
    sc.group("basket-floor", "basket", ["basket-floor"], "pp-basket", "basket", 0.5, pen=0.2)
    sc.group("basket", "basket", ["basket-wall"], "pp-basket", "basket", 0.55)
    sc.laundry(pen=0.2)
    sl = dict(slender=True, pen=0.18)
    thin = dict(across=0.01, pen=0.18)
    for side, sw in (("l", 1), ("r", -1)):
        sc.tube(f"leg-a-side-{side}", "leg-a", [-0.01, 0, sw * LEG_AW], [LEG_A, 0, sw * LEG_AW], RT, ST, "frame", 0.86, ink=0.12, **sl)
        sc.tube(f"leg-b-side-{side}", "leg-b", [-RIV, 0, sw * LEG_BW], [LEG_BT, 0, sw * LEG_BW], RT, ST, "frame", 0.8, ink=0.22, **sl)
        sc.tube(f"frame-side-{side}", "airer", [-HU, 0, sw * HW], [HU, 0, sw * HW], RT, ST, "frame", 0.9, slender=True, pen=0.25, ink=0.08)
        sc.block(f"catch-block-{side}", "leg-b", [LEG_BT + 0.004, 0.024, sw * 0.2425], [0.03, 0.03, 0.065], PL, "fittings", 0.7)
        sc.block(f"pivot-block-{side}", "airer", [PIV_U, -0.008, sw * 0.252], [0.04, 0.05, 0.05], PL, "fittings", 0.7, struct="joint")
    sc.tube("leg-a-floor", "leg-a", [LEG_A, 0, -LEG_AW], [LEG_A, 0, LEG_AW], RT, ST, "frame", 0.86, ink=0.12, **sl)
    sc.tube("leg-b-floor", "leg-b", [-RIV, 0, -LEG_BW], [-RIV, 0, LEG_BW], RT, ST, "frame", 0.8, ink=0.22, **sl)
    for end, su in (("a", -1), ("b", 1)):
        sc.tube(f"frame-end-{end}", "airer", [su * HU, 0, -HW], [su * HU, 0, HW], RT, ST, "frame", 0.9, slender=True, pen=0.25, ink=0.08)
    for k, w in enumerate(RAILS_C):
        sc.tube(f"rail-c-{k + 1}", "airer", [-HU, 0, w], [HU, 0, w], WIRE_R, WI, "wires", 0.8, slender=True, role="detail", ink=0.22, **thin)
    for side, sw in (("l", 1), ("r", -1)):
        sc.group(f"pivot-block-{side}", "airer", [f"pivot-block-{side}"], PL, "fittings", 0.05, role="detail", pen=0.18, rank=[PIV_U, -0.008, sw * 0.279])
    sc.group("catch-blocks", "leg-b", ["catch-block-l", "catch-block-r"], PL, "fittings", 0.05, role="detail", pen=0.18)
    for b in ("wing-a", "wing-b"):
        q = wing_q(b)
        for side, sw in (("l", 1), ("r", -1)):
            sc.tube(f"{b}-arm-{side}", b, [0, q, sw * WING_W], [WING_L, q, sw * WING_W], WING_R, ST, "frame", 0.94, ink=0.16, **sl)
            sc.block(f"{b}-hinge-{side}", b, [0, 0, sw * 0.263], [0.04, 0.04, 0.04], PL, "fittings", 0.7, struct="joint")
        sc.tube(f"{b}-outer", b, [WING_L, q, -WING_W], [WING_L, q, WING_W], WING_R, ST, "frame", 0.94, ink=0.16, **sl)
        sc.tube(f"{b}-rod", b, [0.012, q, -WING_W], [0.012, q, WING_W], 0.003, ST, "frame", 0.9, slender=True, role="detail", ink=0.22, **thin)
        for k, w in enumerate(RAILS_WING):
            sc.tube(f"{b}-rail-{k + 1}", b, [0.012, q, w], [WING_L, q, w], WIRE_R, WI, "wires", 0.8, slender=True, role="detail", ink=0.22, **thin)
        for side, sw in (("l", 1), ("r", -1)):
            sc.group(f"{b}-hinge-{side}", b, [f"{b}-hinge-{side}"], PL, "fittings", 0.05, role="detail", pen=0.18, rank=[0, 0, sw * 0.285])
    sc.mass(0.02)
    sc.emitters(0.03)
    return sc


def build500():
    """🛰️ 1:500, smallest feature 75 mm: the rack and the wings as three filled envelope plates, the leg frames as six true tubes, those of the inner frame ending under the rack where the catches hold it, the basket as an open tub with the linen in it."""
    sc = Scale(500)
    top = [(0.21, 0.28), (0.18, 0.31), (-0.18, 0.31), (-0.21, 0.28), (-0.21, -0.28), (-0.18, -0.31), (0.18, -0.31), (0.21, -0.28)]
    inner = [(w * 0.988, u * 0.992) for w, u in top]
    a_top, per_top = ring_area(BK["lx"], BK["lz"], BK["r"])
    sc.prism("basket-tub", "basket", top, "zx", 0.0, BK["h"], "pp-basket", "basket", 0.55, holes=[inner], taper=[BK["taper"], 1], area=per_top * (1 + BK["taper"]) / 2 * BK["h"] * 2)
    sc.prism("basket-floor", "basket", [(w * BK["taper"], u * BK["taper"]) for w, u in top], "zx", 0.0, BK["floor"], "pp-basket", "basket", 0.5, flags={"sheet": True}, area=2 * a_top * BK["taper"] ** 2)
    sc.group("basket-floor", "basket", ["basket-floor"], "pp-basket", "basket", 0.5)
    sc.group("basket", "basket", ["basket-tub"], "pp-basket", "basket", 0.55)
    sc.laundry(pen=0.25)
    sl = dict(slender=True, pen=0.25)
    for side, sw in (("l", 1), ("r", -1)):
        sc.tube(f"leg-a-side-{side}", "leg-a", [0, 0, sw * LEG_AW], [LEG_A, 0, sw * LEG_AW], RT, ST, "frame", 0.86, ink=0.12, **sl)
        sc.tube(f"leg-b-side-{side}", "leg-b", [-RIV, 0, sw * LEG_BW], [LEG_BT + 0.02, 0.021, sw * LEG_BW], RT, ST, "frame", 0.8, ink=0.22, **sl)
    sc.tube("leg-a-floor", "leg-a", [LEG_A, 0, -LEG_AW], [LEG_A, 0, LEG_AW], RT, ST, "frame", 0.86, ink=0.12, **sl)
    sc.tube("leg-b-floor", "leg-b", [-RIV, 0, -LEG_BW], [-RIV, 0, LEG_BW], RT, ST, "frame", 0.8, ink=0.22, **sl)
    sc.block("rack-plate", "airer", [0, 0, 0], [2 * HU + 0.02, 0.02, 2 * KNUCKLE], ST, "frame", 0.9, flags={"sheet": True, "envelope": True}, thermal=False)
    sc.group("rack-plate", "airer", ["rack-plate"], None, None, 0.5, regions=["frame", "wires", "fittings"])
    for b in ("wing-a", "wing-b"):
        q = wing_q(b)
        sc.block(f"{b}-plate", b, [WING_L / 2 - 0.004, q, 0], [WING_L + 0.024, 0.016, 2 * WING_W + 0.016], ST, "frame", 0.94, flags={"sheet": True, "envelope": True}, thermal=False)
        sc.group(f"{b}-plate", b, [f"{b}-plate"], None, None, 0.62, regions=["frame", "wires", "fittings"])
    own = dict(material=ST, role="body", tone=0.9, slender=True)
    for side, sw in (("l", 1), ("r", -1)):
        t = {"id": f"frame-side-{side}", "kind": "capsule", "bone": "airer", "p0": [-HU, 0, sw * HW], "p1": [HU, 0, sw * HW], "r0": RT, "r1": RT}
        sc.thermal.append(dict(t, **own, id="th-" + t["id"], region="frame"))
        sc.structure.append(dict(t, **own, id="m-" + t["id"], member="airer", part="member"))
        for b in ("wing-a", "wing-b"):
            t = {"id": f"{b}-arm-{side}", "kind": "capsule", "bone": b, "p0": [0, wing_q(b), sw * WING_W], "p1": [WING_L, wing_q(b), sw * WING_W], "r0": WING_R, "r1": WING_R}
            sc.thermal.append(dict(t, **own, id="th-" + t["id"], region="frame"))
            sc.structure.append(dict(t, **own, id="m-" + t["id"], member=b, part="member"))
    rod = dict(kind="capsule", material=WI, role="detail", tone=0.8, slender=True, r0=WIRE_R, r1=WIRE_R, region="wires")
    for k, w in enumerate(RAILS_C):
        sc.thermal.append(dict(rod, id=f"th-rail-c-{k + 1}", bone="airer", p0=[-HU, 0, w], p1=[HU, 0, w]))
    for end, su in (("a", -1), ("b", 1)):
        sc.thermal.append(dict(own, id=f"th-frame-end-{end}", kind="capsule", bone="airer", p0=[su * HU, 0, -HW], p1=[su * HU, 0, HW], r0=RT, r1=RT, region="frame"))
    for b in ("wing-a", "wing-b"):
        q = wing_q(b)
        sc.thermal.append(dict(own, id=f"th-{b}-outer", kind="capsule", bone=b, p0=[WING_L, q, -WING_W], p1=[WING_L, q, WING_W], r0=WING_R, r1=WING_R, region="frame"))
        for k, w in enumerate(RAILS_WING):
            sc.thermal.append(dict(rod, id=f"th-{b}-rail-{k + 1}", bone=b, p0=[0, q, w], p1=[WING_L, q, w]))
        for side, sw in (("l", 1), ("r", -1)):
            sc.thermal.append({"id": f"th-{b}-hinge-{side}", "kind": "box", "bone": b, "material": PL, "role": "detail", "tone": 0.7, "size": [0.075, 0.075, 0.075], "transform": {"translation": [0, 0, sw * 0.2375]}, "region": "fittings"})
    for side, sw in (("l", 1), ("r", -1)):
        sc.thermal.append({"id": f"th-pivot-block-{side}", "kind": "box", "bone": "airer", "material": PL, "role": "detail", "tone": 0.7, "size": [0.075, 0.075, 0.075], "transform": {"translation": [PIV_U, -0.0275, sw * 0.23]}, "region": "fittings"})
    sc.mass(0.04)
    sc.emitters(0.075)
    return sc


def bone_masses():
    """⚖️ Mass and centre of mass (u, v) of every bone from tube lengths times linear density, the fittings and the linen."""
    def bar(parts):
        m = sum(k * l for k, l, _ in parts)
        return m, (sum(k * l * c[0] for k, l, c in parts) / m, sum(k * l * c[1] for k, l, c in parts) / m)
    t20, t16, wi, rod = KGM["tube20"], KGM["tube16"], KGM["wire"], KGM["rod6"]
    arc = math.pi / 2 * RC
    out = {}
    out["airer"] = bar([(t20, 2 * (2 * (HU - RC)) + 2 * (2 * (HW - RC)) + 4 * arc, (0, 0)), (wi, 11 * 1.0, (0, 0)), (1, 0.06, (PIV_U, -0.008)), (1, 0.015, (0.18, -0.028))])
    for b, n in (("wing-a", 9), ("wing-b", 10)):
        q = wing_q(b)
        arcw = math.pi / 2 * 0.025
        out[b] = bar([(t16, 2 * (WING_L - 0.025), ((WING_L - 0.025) / 2, q)), (t16, 2 * (WING_W - 0.025) + 2 * arcw, (WING_L, q)), (rod, 2 * WING_W, (0.018, q)), (wi, n * (WING_L - 0.018), ((WING_L + 0.018) / 2, q)), (1, 0.04, (0, 0))])
    out["leg-a"] = bar([(t20, 2 * (LEG_A - RC + 0.015), ((LEG_A - RC - 0.015) / 2, 0)), (t20, 2 * (LEG_AW - RC) + 2 * arc, (LEG_A, 0)), (1, 0.03, (LEG_A, 0)), (1, 0.025, (RIV, 0))])
    out["leg-b"] = bar([(t20, 2 * (2 * LEG_BT), (0, 0)), (t20, 2 * (LEG_BW - RC) + 2 * arc, (-RIV, 0)), (1, 0.03, (-RIV, 0)), (1, 0.03, (LEG_BT + 0.02, 0.018))])
    out["basket"] = (1.1, (0, 0.11))
    for p in LAUNDRY:
        out[p["id"]] = (p["kg"], (0, p["rad"]))
    return out


MASSES = bone_masses()


def tube_section(d, t, title):
    """🎡️ The section of two parallel round tubes of a frame: area, second moment and extreme fibre."""
    a = math.pi * (d * d - (d - 2 * t) ** 2) / 4
    i = math.pi * (d ** 4 - (d - 2 * t) ** 4) / 64
    return {"areaM2": float(f"{2 * a:.6g}"), "secondMomentM4": float(f"{2 * i:.6g}"), "extremeFibreM": d / 2, "material": "steel-coated", "title": title}


SECTIONS = {
    "airer": tube_section(0.020, 0.0007, T("Two frame side tubes 20 x 0.7 mm", "Zwei Rahmenlängsrohre 20 x 0,7 mm")),
    "leg-a": tube_section(0.020, 0.0007, T("Two leg tubes 20 x 0.7 mm", "Zwei Beinrohre 20 x 0,7 mm")),
    "leg-b": tube_section(0.020, 0.0007, T("Two leg tubes 20 x 0.7 mm", "Zwei Beinrohre 20 x 0,7 mm")),
    "wing-a": tube_section(0.016, 0.0007, T("Two wing arms 16 x 0.7 mm", "Zwei Flügelarme 16 x 0,7 mm")),
    "wing-b": tube_section(0.016, 0.0007, T("Two wing arms 16 x 0.7 mm", "Zwei Flügelarme 16 x 0,7 mm")),
}
MASS_REF = {"basket": "semio-used-household", "airer": "en-10305-3", "leg-a": "en-10305-3", "leg-b": "en-10305-3", "wing-a": "en-10305-3", "wing-b": "en-10305-3"}


def rig():
    """🌳️ The rig with masses and member sections."""
    bones = []
    for id in ORDER:
        b = BONES[id]
        out = {"id": id, "parent": b["parent"], "title": b["title"], "x": rnd(b["x"]), "y": rnd(b["y"])}
        if b["z"]:
            out["z"] = rnd(b["z"])
        out["angleDeg"] = b["angle"]
        if b["twist"]:
            out["twistDeg"] = rnd(b["twist"])
        out.update({"lengthM": rnd(b["length"]), "joint": b["joint"]})
        if id in MASSES:
            m, c = MASSES[id]
            out["mass"] = {"kg": round(m, 4), "comX": rnd(c[0]), "comY": rnd(c[1]), "distribution": "point", "source": "authored-estimate", "reference": MASS_REF.get(id, "incropera-2018")}
        if id in SECTIONS:
            out["section"] = SECTIONS[id]
        bones.append(out)
    return {"kind": "mechanical", "root": "ground", "bones": bones}


def anchor(id, b, p, kind, title, **extra):
    """📍️ An anchor at a bone-local point."""
    a = {"id": id, "bone": b, "x": rnd(p[0]), "y": rnd(p[1]), "z": rnd(p[2]), "kind": kind, "title": title}
    a.update(extra)
    return a


C78, S78 = math.cos(math.radians(TW)), math.sin(math.radians(TW))
CO, SO = math.cos(math.radians(LEG_OPEN)), math.sin(math.radians(LEG_OPEN))
EDGES = ["edge-a", "edge-b"]
BASKET_FEET = ["basket-fl", "basket-fr", "basket-rl", "basket-rr"]
FEET = ["foot-a-l", "foot-a-r", "foot-b-l", "foot-b-r"]
GRIPS = ["grip-front", "grip-rear"]


def anchors():
    """🪝️ Floor contacts of the three states, the two carrying grips, the hanging points of the wet loads and the vapour outlets."""
    floor = dict(support="contact", normalDeg=90, frictionCoefficient=0.5)
    out = []
    for id, u in (("edge-a", -HINGE_U), ("edge-b", HINGE_U)):
        out.append(anchor(id, "airer", [u, HINGE_V - 0.020, -KNUCKLE], "contact", TX.ANCHOR[id], footprintLengthM=0.02, footprintWidthM=0.004, **floor))
    for id, x, z in (("basket-fl", 0.22, 0.13), ("basket-fr", 0.22, -0.13), ("basket-rl", -0.22, 0.13), ("basket-rr", -0.22, -0.13)):
        out.append(anchor(id, "basket", [x, 0, z], "contact", TX.ANCHOR[id], footprintLengthM=0.1, footprintWidthM=0.1, **floor))
    for id, sw in (("foot-a-l", 1), ("foot-a-r", -1)):
        out.append(anchor(id, "leg-a", [LEG_A + 0.013 * SO, -0.013 * CO, sw * 0.155], "contact", TX.ANCHOR[id], footprintLengthM=0.08, footprintWidthM=0.01, **floor))
    for id, sw in (("foot-b-l", 1), ("foot-b-r", -1)):
        out.append(anchor(id, "leg-b", [-RIV - 0.013 * SO, -0.013 * CO, sw * 0.135], "contact", TX.ANCHOR[id], footprintLengthM=0.08, footprintWidthM=0.01, **floor))
    out.append(anchor("grip-front", "airer", [0.40, 0, HW], "support", TX.ANCHOR["grip-front"], support="pin"))
    out.append(anchor("grip-rear", "airer", [-0.15, 0, HW], "support", TX.ANCHOR["grip-rear"], support="pin"))
    out.append(anchor("hang-centre", "airer", [0, 0, 0], "load", TX.ANCHOR["hang-centre"]))
    out.append(anchor("hang-wing-a", "wing-a", [0.19, QA, 0], "load", TX.ANCHOR["hang-wing-a"]))
    out.append(anchor("hang-wing-b", "wing-b", [0.19, -QA, 0], "load", TX.ANCHOR["hang-wing-b"]))
    for eid, pid in EMITTERS:
        p = next(q for q in LAUNDRY if q["id"] == pid)
        out.append(anchor(eid + "-outlet", pid, [0, p["rad"], 0], "emitter", TX.ANCHOR[eid]))
    return out


REGIONS = ["frame", "wires", "fittings", "basket", "tea-towels", "terry-towels", "pillowcase"]
WET = ["tea-towels", "terry-towels", "pillowcase"]


def binding(state, moisture=0.0, grip=False):
    """🌡️ The thermal binding of a pose: exposure, wetness and contact of every region, the three vapour outlets and the moisture level."""
    r = {k: {"exposedFraction": 1, "sunlitFraction": 0} for k in REGIONS}
    r["basket"] = {"exposedFraction": 0.86, "sunlitFraction": 0, "contact": {"fraction": 0.14, "tempC": 19}}
    if state == "stack":
        r["tea-towels"] = {"exposedFraction": 0.2, "sunlitFraction": 0, "contact": {"fraction": 0.8, "tempC": 20}}
        r["terry-towels"] = {"exposedFraction": 0.3, "sunlitFraction": 0, "contact": {"fraction": 0.7, "tempC": 20}}
        r["pillowcase"] = {"exposedFraction": 0.1, "sunlitFraction": 0, "contact": {"fraction": 0.9, "tempC": 20}}
    else:
        for k in WET:
            r[k] = {"exposedFraction": 1, "sunlitFraction": 0, "wettedness": moisture}
    if grip:
        r["frame"] = {"exposedFraction": 0.97, "sunlitFraction": 0, "contact": {"fraction": 0.03, "tempC": 32}}
    return {"operating": {"moisture": moisture}, "regions": r, "emitters": {e: moisture for e, _ in EMITTERS}}


WATER = [("water-centre", "hang-centre", 0.136, TX.LOAD["water-centre"]), ("water-wing-a", "hang-wing-a", 0.034, TX.LOAD["water-wing-a"]), ("water-wing-b", "hang-wing-b", 0.034, TX.LOAD["water-wing-b"])]
FULL = [("wash-centre", "hang-centre", 9.0, TX.LOAD["wash-centre"]), ("wash-wing-a", "hang-wing-a", 3.0, TX.LOAD["wash-wing-a"]), ("wash-wing-b", "hang-wing-b", 3.0, TX.LOAD["wash-wing-b"])]


def loads(rows, kind, reference):
    """🏋️ Vertical loads at the hanging points."""
    return [{"id": i, "kind": kind, "title": t, "anchor": a, "fxN": 0, "fyN": rnd(-kg * G), "source": "authored-estimate", "reference": reference} for i, a, kg, t in rows]


def pose(id, bones, contacts, thermal, load, key=False):
    """🧍️ A pose with authored ground: the basket never leaves the floor."""
    p = {"id": id, "title": TX.POSE[id][0], "description": TX.POSE[id][1]}
    if key:
        p["key"] = True
    p.update({"bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": load})
    return p


def poses():
    """🎭️ Stored, carried, set up, in use, fully loaded and the keys of the clips."""
    return [
        pose("stored", {}, EDGES + BASKET_FEET, binding("stack"), []),
        pose("carried", CARRIED, GRIPS, binding("stack", grip=True), []),
        pose("set-up", SET_UP, FEET + BASKET_FEET, binding("stack"), []),
        pose("in-use", IN_USE, FEET + BASKET_FEET, binding("hung", 1.0), loads(WATER, "imposed", "eu-2019-2014")),
        pose("full-load", IN_USE, FEET + BASKET_FEET, binding("hung", 1.0), loads(WATER, "imposed", "eu-2019-2014") + loads(FULL, "imposed", "semio-used-household")),
        pose("lifting-key", LIFTING, GRIPS, binding("stack", grip=True), [], key=True),
        pose("level-key", LEVEL, GRIPS, binding("stack", grip=True), [], key=True),
        pose("unfolding-key", UNFOLDING, GRIPS, binding("stack", grip=True), [], key=True),
        pose("legs-open-key", STAND, FEET + BASKET_FEET, binding("stack"), [], key=True),
    ]


def clips():
    """🎞️ Carrying the folded airer away, setting it up and a time-lapse of the linen drying."""
    def clip(id, dur, keys, contacts, phases, events, tracks, loop=False):
        return {"id": id, "title": TX.CLIP[id][0], "description": TX.CLIP[id][1], "durationS": dur, "fps": 30, "loop": loop, "rootMotion": "none", "keys": [{"t": t, "pose": p, "ease": "smooth"} for t, p in keys], "contacts": [{"anchor": a, "fromS": f, "toS": t} for a, f, t in contacts], "phases": [{"id": i, "fromS": f, "toS": t, "title": TX.PHASE[i]} for i, f, t in phases], "events": events, "tracks": tracks}
    dry = [{"t": 0, "v": 1}, {"t": 6, "v": 0.8}, {"t": 18, "v": 0.3}, {"t": 30, "v": 0.03}]
    return [
        clip("carry", 4, [(0, "stored"), (0.8, "stored"), (1.5, "lifting-key"), (2.8, "carried"), (4, "carried")], [(a, 0, 1.2) for a in EDGES] + [(a, 0, 4) for a in BASKET_FEET] + [(a, 0.6, 4) for a in GRIPS], [("grip", 0, 0.8), ("lift", 0.8, 2.8), ("hold", 2.8, 4)],
             [{"t": 0.6, "kind": "contact-on", "title": TX.EVENT["hands-on"], "target": "grip-front"}, {"t": 1.2, "kind": "contact-off", "title": TX.EVENT["edge-off"], "target": "edge-a"}], []),
        clip("set-up", 8, [(0, "stored"), (1.2, "lifting-key"), (2.6, "level-key"), (4.2, "unfolding-key"), (5.4, "legs-open-key"), (7, "set-up"), (8, "set-up")], [(a, 0, 0.9) for a in EDGES] + [(a, 0, 8) for a in BASKET_FEET] + [(a, 0.5, 5.4) for a in GRIPS] + [(a, 5.2, 8) for a in FEET], [("lift", 0, 2.6), ("unfold", 2.6, 5.4), ("wings", 5.4, 7), ("ready", 7, 8)],
             [{"t": 5.3, "kind": "contact-on", "title": TX.EVENT["feet-down"], "target": "foot-a-l"}, {"t": 5.4, "kind": "motion", "title": TX.EVENT["catch"]}, {"t": 7, "kind": "motion", "title": TX.EVENT["ratchet"]}], []),
        clip("drying", 30, [(0, "in-use"), (30, "in-use")], [(a, 0, 30) for a in FEET + BASKET_FEET], [("constant-rate", 0, 18), ("falling-rate", 18, 30)],
             [{"t": 0, "kind": "thermal", "title": TX.EVENT["wet"]}, {"t": 18, "kind": "thermal", "title": TX.EVENT["falling"]}, {"t": 30, "kind": "load-off", "title": TX.EVENT["dry"], "target": "water-centre"}],
             [{"target": "operating:moisture", "ease": "linear", "keys": dry}] + [{"target": f"emitter:{e}", "ease": "linear", "keys": dry} for e, _ in EMITTERS] + [{"target": f"region:{r}:wettedness", "ease": "linear", "keys": dry} for r in WET] + [{"target": f"load:{i}", "ease": "linear", "keys": dry} for i, _, _, _ in WATER]),
    ]


def materials():
    """🧱️ The materials, aged where the surface has aged."""
    def m(id, e, a, rho, k, c, colour, source="literature", reference="iso-10456-2007", E=None, f=None):
        out = {"id": id, "title": TX.MATERIAL[id], "emissivity": e, "solarAbsorptivity": a, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": c}
        if E:
            out.update({"elasticModulusPa": E, "strengthPa": f})
        out.update({"source": source, "reference": reference})
        return out
    return [
        m("steel-coated", 0.9, 0.35, 7850, 50, 450, "#e9e6da", "authored-estimate", "incropera-2018", 210e9, 235e6),
        m("wire-pvc", 0.92, 0.4, 5650, 0.17, 700, "#dedbd0", "authored-estimate", "iso-10456-2007"),
        m("pp-yellowed", 0.92, 0.5, 910, 0.22, 1800, "#d8cfa8", "authored-estimate", "iso-10456-2007"),
        m("pp-basket", 0.92, 0.6, 910, 0.22, 1800, "#7d9bb5", "authored-estimate", "iso-10456-2007"),
        m("cloth-tape", 0.9, 0.7, 950, 0.2, 1600, "#7b7b78", "authored-estimate", "incropera-2018"),
        m("zinc-steel", 0.25, 0.6, 7850, 50, 450, "#a9aaa6", "literature", "incropera-2018"),
        m("beech-peg", 0.9, 0.5, 710, 0.18, 1600, "#caa772", "literature", "iso-10456-2007"),
        m("rust", 0.75, 0.8, 5200, 0.6, 650, "#8a4b2a", "authored-estimate", "incropera-2018"),
        m("cotton-woven", 0.9, 0.3, 480, 0.06, 1300, "#efe9da", "literature", "incropera-2018"),
        m("cotton-terry", 0.9, 0.55, 110, 0.05, 1300, "#b98a6a", "literature", "incropera-2018"),
        m("cotton-percale", 0.9, 0.35, 420, 0.06, 1300, "#d9dfe6", "literature", "incropera-2018"),
    ]


def layer(id, title, kind, material, t, k, rho, c, source="literature", reference="iso-10456-2007", vapour=None):
    """🧶️ One thermal layer with resistance and areal heat capacity from its thickness."""
    out = {"id": id, "title": title, "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": float(f"{t / k:.4g}"), "heatCapacityJM2K": float(f"{t * rho * c:.5g}"), "source": source, "reference": reference}
    if vapour:
        out["vapourResistanceM2PaW"] = vapour
    return out


def thermal(area):
    """🌡️ The thermal model: a room with still air, seven passive regions and the vapour of the drying linen."""
    def reg(id, kind, material, L, geom, svf, lay, source="authored-estimate", reference="iso-10456-2007", extra=None):
        r = {"id": id, "title": TX.REGION[id], "kind": kind, "model": "passive", "material": material, "areaM2": float(f"{area[id]:.4g}"), "characteristicLengthM": L, "geometry": geom, "skyViewFactor": svf, "layers": [lay], "heatCapacityJM2K": lay["heatCapacityJM2K"], "source": source, "reference": reference}
        r.update(extra or {})
        return r
    regions = [
        reg("frame", "surface", "steel-coated", 0.02, "cylinder", 0.5, layer("frame-wall", TX.LAYER["frame-wall"], "metal", "steel-coated", 0.0007, 50, 7850, 450, reference="en-10305-3"), reference="incropera-2018", extra={"ratedPowerW": 0, "ratedPowerBasis": "passive"}),
        reg("wires", "surface", "wire-pvc", 0.0045, "cylinder", 0.5, layer("wire-core", TX.LAYER["wire-core"], "polymer", "wire-pvc", 0.00075, 0.17, 1390, 900)),
        reg("fittings", "surface", "pp-yellowed", 0.03, "cylinder", 0.5, layer("fitting-pp", TX.LAYER["fitting-pp"], "polymer", "pp-yellowed", 0.003, 0.22, 910, 1800)),
        reg("basket", "surface", "pp-basket", 0.27, "vertical-plate", 0.4, layer("basket-pp", TX.LAYER["basket-pp"], "polymer", "pp-basket", 0.0025, 0.22, 910, 1800)),
        reg("tea-towels", "surface", "cotton-woven", 0.35, "vertical-plate", 0.4, layer("tea-towel-cotton", TX.LAYER["tea-towel-cotton"], "clothing", "cotton-woven", 0.003, 0.06, 480, 1300, reference="incropera-2018", vapour=2.5), reference="incropera-2018"),
        reg("terry-towels", "surface", "cotton-terry", 0.25, "vertical-plate", 0.4, layer("terry-cotton", TX.LAYER["terry-cotton"], "clothing", "cotton-terry", 0.006, 0.05, 110, 1300, reference="incropera-2018", vapour=6.0), reference="incropera-2018"),
        reg("pillowcase", "surface", "cotton-percale", 0.3, "vertical-plate", 0.4, layer("percale-cotton", TX.LAYER["percale-cotton"], "clothing", "cotton-percale", 0.004, 0.06, 420, 1300, reference="incropera-2018", vapour=3.0), reference="incropera-2018"),
    ]
    emitters = [{"id": e, "kind": "vent", "title": TX.EMITTER[e], "anchor": e + "-outlet", "directionDeg": 90, "diameterM": 0.1, "operatingKey": "moisture", "volumeFlowM3S": 0.001, "temperatureRiseK": -2, "vapourKgPerKg": 0.002, "region": r, "source": "authored-estimate", "reference": "din-fachbericht-4108-8"} for (e, _), r in zip(EMITTERS, ("tea-towels", "terry-towels", "pillowcase"))]
    return {
        "environment": {"airTempC": 20, "meanRadiantTempC": 20, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
        "passengers": [],
        "operating": [{"id": "moisture", "title": T("Moisture of the hung linen", "Feuchte der aufgehängten Wäsche"), "levels": [{"v": 0, "title": T("Dry", "Trocken")}, {"v": 0.3, "title": T("Damp, falling drying rate", "Klamm, fallende Trocknungsrate")}, {"v": 1, "title": T("Freshly spun, 50 % residual moisture", "Frisch geschleudert, 50 % Restfeuchte")}]}],
        "regions": regions,
        "emitters": emitters,
        "assumptions": TX.THERMAL_ASSUMPTIONS,
    }


PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.13, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.13, "glazing": 0.13, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35}, 500: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def stroke(id, role, pts, tone=0.3, closed=False, pen=None):
    """🖊️ A hand-placed stroke on the basket, which never moves (the side view is drawn from the bone, front and plan in the lateral metres of the rest pose)."""
    s = {"id": id, "bone": "basket", "role": role, "z": 0, "filled": False, "tone": tone, "kind": "poly", "points": [[rnd(a), rnd(b)] for a, b in pts], "closed": closed, "region": "basket"}
    if pen:
        s["penMm"] = pen
    return s


def basket_details(sc):
    """🧺️ The hand-drawn details of the basket per scale: ventilation slots, grip holes and the inner rim line."""
    n = sc.n
    k = BK["taper"]
    if n == 50:
        for i in range(9):
            x = -0.24 + 0.06 * i
            sc.flat["elevation"].append(stroke(f"slot-e-{i + 1}", "texture", [(x * (k + (1 - k) * 0.25), 0.06), (x * (k + (1 - k) * 0.8), 0.215)]))
        for i in range(5):
            z = -0.12 + 0.06 * i
            sc.flat["front"].append(stroke(f"slot-f-{i + 1}", "texture", [(z * (k + (1 - k) * 0.25), 0.06), (z * (k + (1 - k) * 0.7), 0.19)]))
        sc.flat["front"].append(stroke("grip-hole", "detail", [(-0.055, 0.212), (0.055, 0.212), (0.06, 0.224), (0.055, 0.238), (-0.055, 0.238), (-0.06, 0.224)], closed=True))
        sc.flat["elevation"].append(stroke("rim-line-e", "detail", [(-0.305, 0.26), (0.305, 0.26)]))
        sc.flat["front"].append(stroke("rim-line-f", "detail", [(-0.205, 0.26), (0.205, 0.26)]))
        sc.flat["elevation"].append(stroke("cable-tie", "detail", [(-0.21, 0.255), (-0.21, 0.272)], pen=0.25))
        sc.flat["plan"].append(stroke("rim-line-p", "detail", [(BASKET_X + u, BASKET_Z + w) for w, u in rounded(BK["lx"] - 0.02, BK["lz"] - 0.02, BK["r"] - 0.01, 5)], closed=True))
        sc.flat["plan"].append(stroke("cable-tie-p", "detail", [(BASKET_X - 0.21, BASKET_Z - 0.222), (BASKET_X - 0.21, BASKET_Z - 0.205)], pen=0.25))
    if n == 100:
        for i in range(5):
            x = -0.24 + 0.12 * i
            sc.flat["elevation"].append(stroke(f"slot-e-{i + 1}", "texture", [(x * (k + (1 - k) * 0.25), 0.06), (x * (k + (1 - k) * 0.8), 0.21)]))
        sc.flat["elevation"].append(stroke("rim-line-e", "detail", [(-0.30, 0.254), (0.30, 0.254)]))
        sc.flat["front"].append(stroke("rim-line-f", "detail", [(-0.20, 0.254), (0.20, 0.254)]))
        sc.flat["plan"].append(stroke("rim-line-p", "detail", [(BASKET_X + u, BASKET_Z + w) for w, u in rounded(BK["lx"] - 0.02, BK["lz"] - 0.02, BK["r"] - 0.01, 3)], closed=True))
    for view, shift in (("front", BASKET_Z),):
        for f in sc.flat[view]:
            f["points"] = [[rnd(p[0] + shift), p[1]] for p in f["points"]]


def geometry(sc):
    """🗺️ The three views of one scale: the shapes of the solids in painting order (the nearer part later) and the hand-drawn basket details."""
    basket_details(sc)
    out = {}
    for view, axis, sign in (("elevation", 2, -1), ("front", 0, 1), ("plan", 1, 1)):
        ranked = sorted(sc.shapes, key=lambda e: sign * sc.ref[e[1]][axis])
        shapes = []
        z = 0
        for sh, _ in ranked:
            z += 1
            s = dict(sh, **(sc.plan.get(sh["id"], {}) if view == "plan" else {}))
            s["z"] = z
            s = {k: s[k] for k in ("id", "kind", "bone", "role", "z", "filled", "tone", "region", "regions", "material", "of", "from", "to", "section", "penMm", "hatch") if k in s}
            shapes.append(s)
            if sh["id"] == "basket":
                for f in sc.flat[view]:
                    z += 1
                    shapes.append(dict(f, z=z))
        out[view] = shapes
    return out


def representation(sc):
    """🖼️ The authored representation of one scale."""
    n = sc.n
    hatches = [{"id": "terry", "title": T("Terry loops of the guest towels", "Frotteeschlingen der Gästehandtücher"), "pattern": "dots", "angleDeg": 0, "spacingMm": 0.6, "penMm": 0.13}] if n == 50 else []
    return {"status": "authored", "denominator": n, "validRange": {"minDenominator": RANGES[n][0], "maxDenominator": RANGES[n][1]}, "pens": PENS[n], "hatches": hatches, "geometry": geometry(sc), "decisions": TX.DRAWING[n]}


def symbol(d):
    """🔣️ A true-extent pictogram of the stored state in three views."""
    def poly(id, pts, tone):
        return {"id": id, "bone": "ground", "role": "body", "z": 0, "filled": True, "tone": tone, "kind": "poly", "points": [[rnd(a), rnd(b)] for a, b in pts], "closed": True}
    x0, x1 = -0.55, 0.771
    bx0, bx1 = BASKET_X - 0.31, BASKET_X + 0.31
    bz0, bz1 = BASKET_Z - 0.21, BASKET_Z + 0.21
    k = BK["taper"]
    g = {
        "elevation": [poly("sym-basket", [(BASKET_X - 0.31 * k, 0), (BASKET_X + 0.31 * k, 0), (bx1, 0.27), (bx0, 0.27)], 0.55), poly("sym-airer", [(x0, 0), (0.55, 0), (0.55, 0.03), (x1, 0.03), (x1, 0.527), (0.55, 0.527), (0.55, 0.557), (x0, 0.557)], 0.9)],
        "front": [poly("sym-basket", [(BASKET_Z - 0.21 * k, 0), (BASKET_Z + 0.21 * k, 0), (bz1, 0.27), (bz0, 0.27)], 0.55), poly("sym-airer", [(-0.285, 0), (-0.225, 0), (-0.08, 0.557), (-0.14, 0.557)], 0.9)],
        "plan": [poly("sym-basket", [(bx0, bz0), (bx1, bz0), (bx1, bz1), (bx0, bz1)], 0.55), poly("sym-airer", [(x0, -0.285), (x1, -0.285), (x1, -0.08), (x0, -0.08)], 0.9)],
    }
    for v in g:
        for i, s in enumerate(g[v]):
            s["z"] = i + 1
    return [{"id": "used-clothes-airer-symbol", "title": TX.SYMBOL["title"], "description": TX.SYMBOL["description"], "semantics": "true-extent", "units": "model-m", "denominators": [500, 200], "pens": {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35}, "hatches": [], "geometry": g, "dimensionalNote": TX.SYMBOL["note"]}]


def dims(sc):
    """📏️ The real envelope of the stored rest pose from the 1:50 solids and the total mass."""
    lo = [min(b[0][i] for b in sc.box) for i in range(3)]
    hi = [max(b[1][i] for b in sc.box) for i in range(3)]
    return {"heightM": round(hi[1] - max(lo[1], 0), 3), "widthM": round(hi[0] - lo[0], 3), "depthM": round(hi[2] - lo[2], 3), "massKg": round(sum(round(m, 4) for m, _ in MASSES.values()), 3)}, lo, hi


def structure():
    """🏗️ The structural model: the supports come from the pose."""
    return {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": TX.STRUCTURE_ASSUMPTIONS}


def check_poses():
    """🧪️ Hand checks of the kinematics: feet on the floor in use, the catch under the frame tube, every piece over its rail."""
    f = solve(IN_USE)
    notes = []
    for b, p in (("leg-a", [LEG_A, 0, 0.2]), ("leg-b", [-RIV, 0, 0.2])):
        notes.append((b + " floor tube axis y", round(world(f, b, p)[1], 4)))
    notes.append(("catch saddle top y", round(world(f, "leg-b", [LEG_BT + 0.0214, 0.0235, 0.243])[1], 4), "frame tube bottom", FRAME_Y - RT))
    for p in LAUNDRY:
        c = world(f, p["id"], [0, p["rad"], 0])
        notes.append((p["id"], [round(v, 4) for v in c], "rail z", p["hw"]))
    s = solve()
    notes.append(("stored knuckle low y", round(world(s, "airer", [HINGE_U, HINGE_V - 0.020, -KNUCKLE])[1], 4)))
    notes.append(("stored leg-b floor tube at rim", [round(v, 4) for v in world(s, "leg-b", [-RIV, 0, -0.0002])], "rim z", BASKET_Z - 0.218))
    return notes


def asset():
    """🏺️ The whole asset document."""
    scales = {50: build50(), 100: build100(), 200: build200(), 500: build500()}
    d, lo, hi = dims(scales[50])
    area = {k: v for k, v in scales[50].area.items()}
    volumes = {}
    for n, sc in scales.items():
        volumes[str(n)] = {"status": "authored", "denominator": n, "body": sc.body, "thermal": sc.thermal, "structure": sc.structure, "decisions": TX.VOLUME[n]}
    a = {
        "id": "used-clothes-airer",
        "category": "objects",
        "title": T("Used Folding Clothes Airer", "Gebrauchter Wäscheständer"),
        "summary": TX.SUMMARY,
        "tags": TX.TAGS,
        "provenance": {"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-23", "references": TX.REFERENCES, "notes": TX.notes(d)},
        "dimensions": d,
        "materials": materials(),
        "rig": rig(),
        "anchors": anchors(),
        "representations": {str(n): representation(sc) for n, sc in scales.items()},
        "symbols": symbol(d),
        "poses": poses(),
        "clips": clips(),
        "thermal": thermal(area),
        "structure": structure(),
        "volumes": volumes,
        "presentation": {"defaultPose": "stored", "defaultClip": "set-up", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": a}, scales, (lo, hi)


if __name__ == "__main__":
    doc, scales, (lo, hi) = asset()
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
    print("[DEBUG] dims", doc["asset"]["dimensions"], "lo", [round(v, 4) for v in lo], "hi", [round(v, 4) for v in hi])
    print("[DEBUG] masses", {b: round(m, 3) for b, (m, _) in MASSES.items()})
    print("[DEBUG] areas", {k: round(v, 4) for k, v in scales[50].area.items()})
    for n, sc in scales.items():
        print("[DEBUG] solids", n, len(sc.body), len(sc.thermal), len(sc.structure), "shapes", len(sc.shapes))
    for note in check_poses():
        print("[DEBUG]", *note)
