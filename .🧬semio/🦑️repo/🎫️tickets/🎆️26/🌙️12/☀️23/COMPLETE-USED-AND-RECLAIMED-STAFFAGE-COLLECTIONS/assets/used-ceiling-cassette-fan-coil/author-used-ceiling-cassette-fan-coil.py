"""❄ Authoritative generator of the used four-way ceiling cassette fan coil: every hand-chosen number of the 840 mm chassis stored upside down on foam on a EUR pallet with its 950 mm grille panel laid beside it, drawn in 2D and modelled in 3D scale by scale, written to 🔣️.json next to this file."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
TICKET = os.path.dirname(os.path.dirname(HERE))
SLUG = "used-ceiling-cassette-fan-coil"
ALL = ("elevation", "front", "plan")


def T(en, de):
    """🗣 A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """✂ A number rounded to the micrometre."""
    return round(v + 0.0, 6)


PAL_X, PAL_Z, PAL_H = (-0.6, 0.6), 0.4, 0.144
FOAM_T = 0.03
U_BOT = PAL_H + FOAM_T
U_H = 0.29
U_TOP = U_BOT + U_H
U_HALF = 0.42
CHAMFER = 0.07
WALL = 0.02
BASE_T = 0.02
PAN_T = 0.06
PAN_Y = U_TOP - PAN_T
SLOT_C, SLOT_W, SLOT_L = 0.365, 0.06, 0.56
THROAT_R, MOUTH_R = 0.198, 0.235
FAN_R = 0.21
P_CX = 1.225
P_HALF = 0.475
STRIP_S = 0.055
P_T = 0.045
P_Y0, P_Y1 = STRIP_S, STRIP_S + P_T
P_SLOT_C, P_SLOT_W = 0.375, 0.07
G_HALF = 0.29
LOUVRE_Y = P_Y1 - 0.008
CEILING = 2.70
OPEN_DEG = 40

UNIT_O = (0.0, U_BOT + U_H / 2)
PANEL_O = (P_CX, (P_Y0 + P_Y1) / 2)
FAN_O = (0.0, U_BOT + BASE_T)
GRILLE_O = (P_CX - G_HALF, P_Y1 - 0.02)
HOIST_DY = CEILING + U_H / 2 - UNIT_O[1]
LUG_Y = U_BOT + 0.045
ROD_L, ROD_R, NUT_R, NUT_U = 0.4, 0.005, 0.0085, (0.02, 0.032)
ROD_X, ROD_Z = 0.33, U_HALF + 0.025
ROD_Y = U_TOP + ROD_R
ROD_DY = CEILING + U_H / 2 + UNIT_O[1] - LUG_Y - 0.005 - NUT_U[1] - ROD_Y
RODS = (("front-left", 1, 0.25), ("rear-left", -1, 0.32), ("front-right", 1, -0.25), ("rear-right", -1, -0.32))
TURNED = ("unit", "fan", "panel")
CARRY = (-P_CX, CEILING - P_T / 2 - PANEL_O[1])
CARRY_LEN = math.hypot(*CARRY)
CARRY_DEG = math.degrees(math.atan2(CARRY[1], CARRY[0]))

FRAME = {
    "floor": ((0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)),
    "pallet": ((PAL_X[0], 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)),
    "strips": ((P_CX - 0.3, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)),
    "unit": ((UNIT_O[0], UNIT_O[1], 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)),
    "fan": ((FAN_O[0], FAN_O[1], 0), (0, 1, 0), (-1, 0, 0), (0, 0, 1)),
    "panel": ((PANEL_O[0], PANEL_O[1], 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)),
    "grille": ((GRILLE_O[0], GRILLE_O[1], 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)),
    "louvre-front": ((P_CX + P_SLOT_C, LOUVRE_Y, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)),
    "louvre-left": ((P_CX, LOUVRE_Y, P_SLOT_C), (0, 0, 1), (0, 1, 0), (-1, 0, 0)),
    "louvre-rear": ((P_CX - P_SLOT_C, LOUVRE_Y, 0), (-1, 0, 0), (0, 1, 0), (0, 0, -1)),
    "louvre-right": ((P_CX, LOUVRE_Y, -P_SLOT_C), (0, 0, -1), (0, 1, 0), (1, 0, 0)),
    "rods": ((0, ROD_Y, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)),
}
for _name, _sx, _z in RODS:
    FRAME[f"rod-{_name}"] = ((_sx * ROD_X, ROD_Y, _z), (-_sx, 0, 0), (0, -_sx, 0), (0, 0, 1))
LOUVRES = ("louvre-front", "louvre-left", "louvre-rear", "louvre-right")
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def dot(a, b):
    """✖ Scalar product of two 3-vectors."""
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def local(bone, p):
    """📍 A world rest point in the rest frame of a bone."""
    o, u, v, w = FRAME[bone]
    d = (p[0] - o[0], p[1] - o[1], p[2] - o[2])
    return [r6(dot(d, u)), r6(dot(d, v)), r6(dot(d, w))]


def lvec(bone, a):
    """🧭 A world direction in the rest frame of a bone."""
    _, u, v, w = FRAME[bone]
    return [r6(dot(a, u)), r6(dot(a, v)), r6(dot(a, w))]


def world(bone, q):
    """🌍 A bone-local rest point in world coordinates."""
    o, u, v, w = FRAME[bone]
    return tuple(o[k] + q[0] * u[k] + q[1] * v[k] + q[2] * w[k] for k in range(3))


def octagon(half, cut):
    """🛑 A square of the given half side with 45 degree corner cuts, as plan points (x, z)."""
    a, b = half, half - cut
    return [(a, -b), (a, b), (b, a), (-b, a), (-a, b), (-a, -b), (-b, -a), (b, -a)]


def circle(cx, cz, r, n=32):
    """⭕ A regular polygon standing for a circle, as plan points (x, z)."""
    return [(cx + r * math.cos(2 * math.pi * k / n), cz + r * math.sin(2 * math.pi * k / n)) for k in range(n)]


def rect(x0, z0, x1, z1):
    """▭ An axis-parallel rectangle as plan points (x, z)."""
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def rounded(cx, cz, half, r, n=4):
    """🔲 A square with rounded corners as plan points (x, z)."""
    pts = []
    for q, (sx, sz) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
        for k in range(n + 1):
            a = math.pi / 2 * (q + k / n)
            pts.append((cx + sx * (half - r) + r * math.cos(a), cz + sz * (half - r) + r * math.sin(a)))
    return pts


def slots(cx, c, w, length):
    """🕳 The four outlet slots round a centre as plan rectangles (x, z): front, left, rear, right."""
    h, l = w / 2, length / 2
    return [rect(cx + c - h, -l, cx + c + h, l), rect(cx - l, c - h, cx + l, c + h), rect(cx - c - h, -l, cx - c + h, l), rect(cx - l, -c - h, cx + l, -c + h)]


def ring_d(cx, cy, r, ri):
    """🍩 An SVG annulus: the outer circle and the bore as a hole."""
    return (f"M {r6(cx - r)} {r6(cy)} A {r} {r} 0 1 0 {r6(cx + r)} {r6(cy)} A {r} {r} 0 1 0 {r6(cx - r)} {r6(cy)} Z "
            f"M {r6(cx - ri)} {r6(cy)} A {ri} {ri} 0 1 1 {r6(cx + ri)} {r6(cy)} A {ri} {ri} 0 1 1 {r6(cx - ri)} {r6(cy)} Z")


def poly_d(rings):
    """🧵 An SVG path of straight closed rings; the first is the outline, the others are holes."""
    return " ".join("M " + " L ".join(f"{r6(a)} {r6(b)}" for a, b in ring) + " Z" for ring in rings)


class Part:
    """🧱 One physical part of one scale: its 3D solid in the rest frame of its bone and its three 2D projections from the same numbers."""

    def __init__(self, pid, bone, kind, geo, material, tone, region, views=ALL, role="body", **extra):
        self.id, self.bone, self.kind, self.geo, self.material, self.tone, self.region = pid, bone, kind, geo, material, tone, region
        self.views, self.role, self.extra = views, role, extra

    def bounds(self):
        """📦 World rest bounds (x0, y0, z0), (x1, y1, z1)."""
        g = self.geo
        if self.kind == "box":
            return g[:3], g[3:]
        if self.kind == "cylx":
            x0, x1, cy, cz, r = g
            return (x0, cy - r, cz - r), (x1, cy + r, cz + r)
        if self.kind in ("cyly", "ringy"):
            cx, cz, y0, y1, r = g[:5]
            return (cx - r, y0, cz - r), (cx + r, y1, cz + r)
        if self.kind == "prism":
            outer, _, y0, y1 = g
            return (min(p[0] for p in outer), y0, min(p[1] for p in outer)), (max(p[0] for p in outer), y1, max(p[1] for p in outer))
        if self.kind == "lx":
            prof, x0, x1 = g
            return (x0, min(p[0] for p in prof), min(p[1] for p in prof)), (x1, max(p[0] for p in prof), max(p[1] for p in prof))
        if self.kind == "swept":
            prof, w0, w1 = g
            pts = [world(self.bone, (a, b, w)) for a, b in prof for w in (w0, w1)]
            return tuple(min(p[k] for p in pts) for k in range(3)), tuple(max(p[k] for p in pts) for k in range(3))
        if self.kind == "crimp":
            x0, x1, cy, cz, r, flat = g
            return (x0, cy - r, cz - flat), (x1, cy + r, cz + flat)
        if self.kind == "rod":
            u0, u1, r, dv, dw = g
            pts = [world(self.bone, (u, dv + a, dw + b)) for u in (u0, u1) for a in (-r, r) for b in (-r, r)]
            return tuple(min(p[k] for p in pts) for k in range(3)), tuple(max(p[k] for p in pts) for k in range(3))
        raise ValueError(self.kind)

    def solid(self):
        """🧊 The volume solid of the part."""
        g, b = self.geo, self.bone
        s = {"id": self.id, "bone": b, "material": self.material, "role": self.role, "tone": self.tone}
        if self.kind == "box":
            c = local(b, [(g[k] + g[k + 3]) / 2 for k in range(3)])
            s.update(kind="box", size=[r6(g[3] - g[0]), r6(g[4] - g[1]), r6(g[5] - g[2])], transform={"translation": c})
            if "radius" in self.extra:
                s["cornerRadius"] = self.extra["radius"]
        elif self.kind == "cylx":
            x0, x1, cy, cz, r = g
            s.update(kind="revolve", profile=[[0, 0], [0, r], [r6(x1 - x0), r], [r6(x1 - x0), 0]], axis=lvec(b, (1, 0, 0)), origin=local(b, (x0, cy, cz)))
        elif self.kind == "cyly":
            cx, cz, y0, y1, r = g
            s.update(kind="revolve", profile=[[0, 0], [0, r], [r6(y1 - y0), r], [r6(y1 - y0), 0]], axis=lvec(b, (0, 1, 0)), origin=local(b, (cx, y0, cz)))
        elif self.kind == "ringy":
            cx, cz, y0, y1, r, loop = g
            s.update(kind="revolve", profile=[[r6(a - y0), r6(rr)] for a, rr in loop + [loop[0]]], axis=lvec(b, (0, 1, 0)), origin=local(b, (cx, y0, cz)))
        elif self.kind == "prism":
            outer, holes, y0, y1 = g
            o = FRAME[b][0]
            s.update(kind="extrude", plane="zx", profile=[[r6(z), r6(x - o[0])] for x, z in outer], **{"from": r6(y0 - o[1]), "to": r6(y1 - o[1])})
            if holes:
                s["holes"] = [[[r6(z), r6(x - o[0])] for x, z in h] for h in holes]
        elif self.kind == "lx":
            prof, x0, x1 = g
            o = FRAME[b][0]
            s.update(kind="extrude", plane="yz", profile=[[r6(y - o[1]), r6(z)] for y, z in prof], **{"from": r6(x0 - o[0]), "to": r6(x1 - o[0])})
        elif self.kind == "swept":
            prof, w0, w1 = g
            s.update(kind="extrude", plane="xy", profile=[[r6(a), r6(c)] for a, c in prof], **{"from": r6(w0), "to": r6(w1)})
        elif self.kind == "crimp":
            x0, x1, cy, cz, r, flat = g
            o = FRAME[b][0]
            q = [0.5, 0.5, 0.5, 0.5]
            secs = [(x0, r, r), (x1 - 0.028, r, r), (x1 - 0.012, 0.004, flat - 0.001), (x1, 0.0025, flat)]
            s.update(kind="loft", sections=[{"at": [r6(x - o[0]), r6(cy - o[1]), cz], "rx": rx, "ry": ry, "exponent": 2, "rotation": q} for x, rx, ry in secs], capStart=True, capEnd=True)
        elif self.kind == "rod":
            u0, u1, r, dv, dw = g
            s.update(kind="revolve", profile=[[0, 0], [0, r], [r6(u1 - u0), r], [r6(u1 - u0), 0]], axis=[1, 0, 0], origin=[r6(u0), r6(dv), r6(dw)])
        for key in ("slender", "sheet", "texture", "envelope", "repeat", "sectionFaces"):
            if key in self.extra:
                s[key] = self.extra[key]
        return s

    def shape(self, view):
        """✏ The filled 2D shape of the part in one viewpoint, in the frame of that viewpoint."""
        (x0, y0, z0), (x1, y1, z1) = self.bounds()
        o = FRAME[self.bone][0]
        depth = {"elevation": 5 - z0, "front": 5 + x1, "plan": 5 + y1}[view]
        s = {"id": self.id, "bone": self.bone, "role": self.extra.get("pen", self.role), "z": round(depth, 4), "filled": True, "tone": self.tone, "material": self.material}
        s["regions" if isinstance(self.region, list) else "region"] = self.region
        if "hatch" in self.extra and view in self.extra["hatch"][1]:
            s["hatch"] = self.extra["hatch"][0]
        g = self.geo
        if self.kind == "swept":
            prof, w0, w1 = g
            return dict(s, kind="poly", closed=True, points=[[r6(a), r6(c)] for a, c in prof], solid={"kind": "extruded", "sweep": "w", "z0": r6(o[2] + w0), "z1": r6(o[2] + w1)})
        if self.kind == "rod":
            return dict(s, kind="loft", z=round(depth + 1, 4), sections=[{"at": [r6(u), r6(g[3]), r6(g[4])], "rx": g[2], "ry": g[2], "exponent": 2, "rotation": [0.5, 0.5, 0.5, 0.5]} for u in g[:2]])
        if view != "elevation" and self.bone in TURNED:
            return self.placed(s, view)
        if view == "elevation":
            if self.kind == "crimp":
                ax, bx, cy, _, r, _ = g
                pts = [(ax, cy - r), (bx - 0.028, cy - r), (bx - 0.012, cy - 0.004), (bx, cy - 0.0025), (bx, cy + 0.0025), (bx - 0.012, cy + 0.004), (bx - 0.028, cy + r), (ax, cy + r)]
                return dict(s, kind="poly", closed=True, points=[[r6(a - o[0]), r6(c - o[1])] for a, c in pts])
            return dict(s, kind="rect", x=r6(x0 - o[0]), y=r6(y0 - o[1]), w=r6(x1 - x0), h=r6(y1 - y0))
        if view == "front":
            if self.kind == "cylx":
                return dict(s, kind="ellipse", cx=r6(g[3]), cy=r6(g[2]), rx=g[4], ry=g[4])
            if self.kind == "lx":
                return dict(s, kind="poly", closed=True, points=[[r6(z), r6(y)] for y, z in g[0]])
            if self.kind == "crimp":
                return dict(s, kind="rect", x=r6(g[3] - g[5]), y=r6(g[2] - 0.0025), w=r6(2 * g[5]), h=0.005)
            return dict(s, kind="rect", x=r6(z0), y=r6(y0), w=r6(z1 - z0), h=r6(y1 - y0))
        if self.kind == "cyly":
            return dict(s, kind="ellipse", cx=r6(g[0]), cy=r6(g[1]), rx=g[4], ry=g[4])
        if self.kind == "ringy":
            radii = [rr for _, rr in g[5]]
            return dict(s, kind="path", d=ring_d(r6(g[0]), r6(g[1]), max(radii), min(radii)))
        if self.kind == "prism":
            return dict(s, kind="path", d=poly_d([g[0]] + list(g[1])))
        if self.kind == "crimp":
            ax, bx, _, cz, r, flat = g
            pts = [(ax, cz - r), (bx - 0.028, cz - r), (bx - 0.012, cz - flat + 0.001), (bx, cz - flat), (bx, cz + flat), (bx - 0.012, cz + flat - 0.001), (bx - 0.028, cz + r), (ax, cz + r)]
            return dict(s, kind="poly", closed=True, points=[[r6(a), r6(c)] for a, c in pts])
        return dict(s, kind="rect", x=r6(x0), y=r6(z0), w=r6(x1 - x0), h=r6(z1 - z0))


def _placed(self, s, view):
    """🔄 The front or plan shape of a part on a bone that a pose turns over: a body of its own in the frame of its bone, so the paint order follows the pose."""
    g, o = self.geo, FRAME[self.bone][0]
    (x0, y0, z0), (x1, y1, z1) = self.bounds()
    if self.bone == "fan":
        along = {"kind": "extruded", "sweep": "u", "z0": r6(y0 - o[1]), "z1": r6(y1 - o[1])}
        if self.kind == "cyly":
            return dict(s, kind="ellipse", cx=0, cy=0, rx=g[4], ry=g[4], solid=along)
        radii = [rr for _, rr in g[5]]
        return dict(s, kind="path", d=ring_d(0, 0, max(radii), min(radii)), solid=along)
    up = {"kind": "extruded", "sweep": "v", "z0": r6(y0 - o[1]), "z1": r6(y1 - o[1])}
    q = [0.5, 0.5, 0.5, 0.5]
    if self.kind == "cylx":
        return dict(s, kind="loft", sections=[{"at": [r6(x - o[0]), r6(g[2] - o[1]), g[3]], "rx": g[4], "ry": g[4], "exponent": 2, "rotation": q} for x in g[:2]])
    if self.kind == "crimp":
        return dict(s, kind="loft", sections=self.solid()["sections"])
    if self.kind == "lx":
        return dict(s, kind="poly", closed=True, points=[[r6(y - o[1]), r6(z)] for y, z in g[0]], solid={"kind": "extruded", "sweep": "u", "z0": r6(g[1] - o[0]), "z1": r6(g[2] - o[0])})
    if self.kind == "ringy":
        radii = [rr for _, rr in g[5]]
        return dict(s, kind="path", d=ring_d(r6(g[0] - o[0]), r6(g[1]), max(radii), min(radii)), solid=up)
    if self.kind == "prism":
        rings = [g[0]] + (list(g[1]) if view == "plan" else [])
        bore = self.extra.get("bore") if view == "plan" else None
        if bore:
            rings.pop(1)
        return dict(s, kind="path", d=poly_d([[(x - o[0], z) for x, z in ring] for ring in rings]) + (f" M {-bore} 0 A {bore} {bore} 0 1 1 {bore} 0 A {bore} {bore} 0 1 1 {-bore} 0 Z" if bore else ""), solid=up)
    return dict(s, kind="rect", x=r6(x0 - o[0]), y=r6(z0), w=r6(x1 - x0), h=r6(z1 - z0), solid=up)


Part.placed = _placed


def rods(radius, nuts, dw=0.0, **extra):
    """🔩 The four M10 threaded hanger rods of one scale, each on its own bone: lying on the upturned pan when stored, standing in the lugs when hung."""
    P = []
    for name, sx, _ in RODS:
        b = f"rod-{name}"
        side = dw if name.startswith("front") else -dw
        lift = -sx * (radius - ROD_R)
        P.append(Part(b, b, "rod", (0.0, ROD_L, radius, lift, side if FRAME[b][0][2] > 0 else -side), "galvanised-steel", 0.42, "casing", **extra))
        if nuts:
            P.append(Part(f"nut-{name}", b, "rod", (NUT_U[0], NUT_U[1], NUT_R, 0.0, 0.0), "galvanised-steel", 0.34, "casing", role="detail", **extra))
    return P


BLOCK_X = ((-0.6, -0.455), (-0.0725, 0.0725), (0.455, 0.6))
RUN_Z = ((-0.4, -0.3), (-0.0725, 0.0725), (0.3, 0.4))
DECK_Z = ((-0.4, -0.255), (-0.21375, -0.11375), (-0.0725, 0.0725), (0.11375, 0.21375), (0.255, 0.4))
STRIP_X = ((P_CX - 0.3, P_CX - 0.25), (P_CX + 0.25, P_CX + 0.3))
STUB_Z, STUB_Y, STUB_R, SLEEVE_R = -0.22, (U_BOT + 0.088, U_BOT + 0.158), 0.011, 0.021
STUB_X = (U_HALF, U_HALF + 0.07)
DRAIN = (0.22, U_BOT + 0.055, 0.016)
BOX = (-0.20, U_BOT + 0.04, -P_HALF, 0.06, U_BOT + 0.18, -U_HALF)
LUG_X = (0.30, 0.36)
LUG_REACH = 0.04
BLADE_MID = ((0.105, 0.0), (0.14, -0.16), (0.175, -0.36), (0.205, -0.6))
BLADE_LAG = (0.105, 0.079, 0.063, 0.054)
BLADE = [(r * math.cos(a), r * math.sin(a)) for r, a in BLADE_MID] + [(r * math.cos(a - d), r * math.sin(a - d)) for (r, a), d in reversed(list(zip(BLADE_MID, BLADE_LAG)))]
AERO = [(-0.03, 0.0), (-0.015, 0.004), (0.0, 0.0055), (0.015, 0.004), (0.03, 0.0), (0.015, -0.002), (0.0, -0.0025), (-0.015, -0.002)]


def lug(name, sx, sz, t):
    """🪝 One hanging lug as an angle bracket of thickness t: tab out from the casing wall and leg up along it, extruded along x."""
    z0, z1 = sz * U_HALF, sz * (U_HALF + LUG_REACH)
    prof = [(LUG_Y, z0), (LUG_Y, z1), (LUG_Y + t, z1), (LUG_Y + t, z0 + sz * t), (LUG_Y + 0.055, z0 + sz * t), (LUG_Y + 0.055, z0)]
    xa = sx * LUG_X[0] if sx > 0 else -LUG_X[1]
    return Part(f"lug-{name}", "unit", "lx", (prof, xa, xa + 0.06), "galvanised-steel", 0.5, "casing")


def pallet_50():
    """🪵 The EUR pallet board by board: three skids, nine blocks, three stringer boards and five deck boards."""
    P = []
    for k, (z0, z1) in enumerate(RUN_Z):
        P.append(Part(f"skid-{k}", "pallet", "box", (PAL_X[0], 0.0, z0, PAL_X[1], 0.022, z1), "softwood", 0.6, "pallet", views=ALL if k == 0 else ("front", "plan"), pen="detail"))
        for j, (x0, x1) in enumerate(BLOCK_X):
            P.append(Part(f"block-{j}-{k}", "pallet", "box", (x0, 0.022, z0, x1, 0.1, z1), "softwood", 0.56, "pallet", views=tuple(v for v, ok in (("elevation", k == 0), ("front", j == 2), ("plan", True)) if ok),
                          pen="detail", hatch=("end-grain", ("front",))))
    for j, (x0, x1) in enumerate(BLOCK_X):
        P.append(Part(f"stringer-{j}", "pallet", "box", (x0, 0.1, -PAL_Z, x1, 0.122, PAL_Z), "softwood", 0.6, "pallet", views=ALL if j == 2 else ("elevation", "plan"), pen="detail", hatch=("end-grain", ("elevation",))))
    for k, (z0, z1) in enumerate(DECK_Z):
        P.append(Part(f"deck-{k}", "pallet", "box", (PAL_X[0], 0.122, z0, PAL_X[1], PAL_H, z1), "softwood", 0.64, "pallet", views=ALL if k == 0 else ("front", "plan"), pen="detail", hatch=("end-grain", ("front",))))
    return P


def parts_50():
    """🔬 The part list of 1:50 (smallest feature 7.5 mm): every board, bracket, stub, blade and slat of the real object."""
    P = pallet_50()
    P.append(Part("foam-sheet", "pallet", "box", (-0.44, PAL_H, -PAL_Z, 0.44, U_BOT, PAL_Z), "pe-foam", 0.93, "foam"))
    P.append(Part("casing-top-plate", "unit", "prism", (octagon(U_HALF, CHAMFER), [], U_BOT, U_BOT + BASE_T), "galvanised-steel", 0.62, "casing"))
    P.append(Part("casing-wall", "unit", "prism", (octagon(U_HALF, CHAMFER), [octagon(U_HALF - WALL, CHAMFER - 0.008)], U_BOT + BASE_T, PAN_Y), "galvanised-steel", 0.66, "casing"))
    P.append(Part("drain-pan", "unit", "prism", (octagon(U_HALF, CHAMFER), [circle(0, 0, MOUTH_R)] + slots(0, SLOT_C, SLOT_W, SLOT_L), PAN_Y, U_TOP), "eps", 0.88, "drain-pan", bore=MOUTH_R))
    P.append(Part("bellmouth", "unit", "ringy", (0, 0, PAN_Y, U_TOP, MOUTH_R, [(PAN_Y, MOUTH_R), (U_TOP, MOUTH_R), (U_TOP, 0.215), (PAN_Y + 0.02, THROAT_R), (PAN_Y, THROAT_R)]), "abs-black", 0.3, "drain-pan", views=("plan",)))
    P.append(Part("fan-motor", "fan", "cyly", (0, 0, FAN_O[1], FAN_O[1] + 0.106, 0.065), "galvanised-steel", 0.45, "fan", views=()))
    P.append(Part("fan-backplate", "fan", "ringy", (0, 0, FAN_O[1] + 0.106, FAN_O[1] + 0.166, FAN_R, [(FAN_O[1] + 0.106, 0.0), (FAN_O[1] + 0.106, FAN_R), (FAN_O[1] + 0.114, FAN_R), (FAN_O[1] + 0.114, 0.08), (FAN_O[1] + 0.166, 0.055), (FAN_O[1] + 0.166, 0.0)]),
                  "abs-black", 0.28, "fan", views=()))
    o = FRAME["fan"][0]
    P.append(Part("fan-blade", "fan", "raw", None, "abs-black", 0.22, "fan", views=()))
    P[-1].raw = {"id": "fan-blade", "bone": "fan", "material": "abs-black", "role": "detail", "tone": 0.22, "kind": "extrude", "plane": "yz", "profile": [[r6(-x), r6(z)] for x, z in BLADE], "from": 0.114, "to": 0.204,
                 "repeat": {"count": 7, "rotationAxis": [1, 0, 0], "rotationRad": r6(2 * math.pi / 7), "origin": [0, 0, 0]}}
    P.append(Part("fan-shroud", "fan", "ringy", (0, 0, o[1] + 0.204, o[1] + 0.212, FAN_R, [(o[1] + 0.204, 0.165), (o[1] + 0.204, FAN_R), (o[1] + 0.212, FAN_R), (o[1] + 0.212, 0.165)]), "abs-black", 0.26, "fan", views=("plan",)))
    for name, sx, sz in (("front-left", 1, 1), ("front-right", 1, -1), ("rear-left", -1, 1), ("rear-right", -1, -1)):
        P.append(lug(name, sx, sz, 0.005))
    for k, y in enumerate(STUB_Y):
        name = ("supply", "return")[k]
        P.append(Part(f"sleeve-{name}", "unit", "cylx", (STUB_X[0], STUB_X[0] + 0.03, y, STUB_Z, SLEEVE_R), "elastomer-foam", 0.18, "connections", pen="detail"))
        P.append(Part(f"stub-{name}", "unit", "crimp", (STUB_X[0] + 0.03, STUB_X[1], y, STUB_Z, STUB_R, 0.0165), "copper", 0.45, "connections"))
    P.append(Part("drain-stub", "unit", "cylx", (U_HALF, U_HALF + 0.05, DRAIN[1], DRAIN[0], DRAIN[2]), "pvc", 0.7, "drain-pan"))
    P.append(Part("control-box", "unit", "box", BOX, "painted-steel", 0.5, "casing", radius=0.004))
    P.append(Part("panel-frame", "panel", "prism", (rounded(P_CX, 0, P_HALF, 0.04), [rect(P_CX - G_HALF, -G_HALF, P_CX + G_HALF, G_HALF)] + slots(P_CX, P_SLOT_C, P_SLOT_W, SLOT_L), P_Y0, P_Y1), "abs-yellowed", 0.8, "panel"))
    P.append(Part("grille-plate", "grille", "swept", ([(0.0, -0.017), (2 * G_HALF, -0.017), (2 * G_HALF, 0.01), (0.0, 0.01)], -G_HALF, G_HALF), "abs-yellowed", 0.7, "panel"))
    for k in range(14):
        u = 0.03 + 0.04 * k
        P.append(Part(f"grille-slat-{k}", "grille", "swept", ([(u - 0.004, 0.01), (u + 0.004, 0.01), (u + 0.004, 0.02), (u - 0.004, 0.02)], -0.28, 0.28), "abs-yellowed", 0.78, "panel", role="detail"))
    for b in LOUVRES:
        P.append(Part(b, b, "swept", (AERO, -SLOT_L / 2, SLOT_L / 2), "abs-yellowed", 0.74, "louvres"))
    for k, (x0, x1) in enumerate(STRIP_X):
        P.append(Part(f"foam-strip-{k}", "strips", "box", (x0, 0.0, -P_HALF, x1, STRIP_S, P_HALF), "pe-foam", 0.93, "foam", views=ALL if k == 1 else ("elevation", "plan")))
    return P + rods(ROD_R, True, pen="detail")


def parts_100():
    """🔎 The part list of 1:100 (smallest feature 15 mm): the pallet still board by board, the cassette without blades, the grille with seven typified bars."""
    P = []
    for k, (z0, z1) in enumerate(RUN_Z):
        P.append(Part(f"skid-{k}", "pallet", "box", (PAL_X[0], 0.0, z0, PAL_X[1], 0.022, z1), "softwood", 0.6, "pallet", views=ALL if k == 0 else ("front", "plan"), pen="detail"))
        for j, (x0, x1) in enumerate(BLOCK_X):
            P.append(Part(f"block-{j}-{k}", "pallet", "box", (x0, 0.022, z0, x1, 0.1, z1), "softwood", 0.56, "pallet", views=tuple(v for v, ok in (("elevation", k == 0), ("front", j == 2), ("plan", True)) if ok), pen="detail"))
    P.append(Part("deck", "pallet", "box", (PAL_X[0], 0.1, -PAL_Z, PAL_X[1], PAL_H, PAL_Z), "softwood", 0.62, "pallet", pen="detail"))
    P.append(Part("foam-sheet", "pallet", "box", (-0.44, PAL_H, -PAL_Z, 0.44, U_BOT, PAL_Z), "pe-foam", 0.93, "foam"))
    P.append(Part("casing-top-plate", "unit", "prism", (octagon(U_HALF, CHAMFER), [], U_BOT, U_BOT + BASE_T), "galvanised-steel", 0.62, "casing"))
    P.append(Part("casing-wall", "unit", "prism", (octagon(U_HALF, CHAMFER), [octagon(U_HALF - WALL, CHAMFER - 0.008)], U_BOT + BASE_T, PAN_Y), "galvanised-steel", 0.66, "casing"))
    P.append(Part("drain-pan", "unit", "prism", (octagon(U_HALF, CHAMFER), [circle(0, 0, THROAT_R, 24)] + slots(0, SLOT_C, SLOT_W, SLOT_L), PAN_Y, U_TOP), "eps", 0.88, "drain-pan"))
    P.append(Part("fan-wheel", "fan", "ringy", (0, 0, FAN_O[1], FAN_O[1] + 0.21, FAN_R, [(FAN_O[1], 0.0), (FAN_O[1], 0.065), (FAN_O[1] + 0.106, 0.065), (FAN_O[1] + 0.106, FAN_R), (FAN_O[1] + 0.21, FAN_R), (FAN_O[1] + 0.21, 0.165), (FAN_O[1] + 0.125, 0.165), (FAN_O[1] + 0.166, 0.055), (FAN_O[1] + 0.166, 0.0)]),
                  "abs-black", 0.26, "fan", views=()))
    for name, sx, sz in (("front-left", 1, 1), ("front-right", 1, -1), ("rear-left", -1, 1), ("rear-right", -1, -1)):
        xa = sx * LUG_X[0] if sx > 0 else -LUG_X[1]
        zs = sorted((sz * U_HALF, sz * (U_HALF + LUG_REACH)))
        P.append(Part(f"lug-{name}", "unit", "box", (xa, LUG_Y - 0.005, zs[0], xa + 0.06, LUG_Y + 0.01, zs[1]), "galvanised-steel", 0.5, "casing"))
    for k, y in enumerate(STUB_Y):
        name = ("supply", "return")[k]
        P.append(Part(f"stub-{name}", "unit", "cylx", (STUB_X[0], STUB_X[1], y, STUB_Z, 0.013), "copper", 0.45, "connections", pen="detail"))
    P.append(Part("drain-stub", "unit", "cylx", (U_HALF, U_HALF + 0.05, DRAIN[1], DRAIN[0], DRAIN[2]), "pvc", 0.7, "drain-pan"))
    P.append(Part("control-box", "unit", "box", BOX, "painted-steel", 0.5, "casing"))
    P.append(Part("panel-frame", "panel", "prism", (rounded(P_CX, 0, P_HALF, 0.04, 2), [rect(P_CX - G_HALF, -G_HALF, P_CX + G_HALF, G_HALF)] + slots(P_CX, P_SLOT_C, P_SLOT_W, SLOT_L), P_Y0, P_Y1), "abs-yellowed", 0.8, "panel"))
    P.append(Part("grille-plate", "grille", "swept", ([(0.0, -0.017), (2 * G_HALF, -0.017), (2 * G_HALF, 0.004), (0.0, 0.004)], -G_HALF, G_HALF), "abs-yellowed", 0.7, "panel"))
    for k in range(7):
        u = 0.05 + 0.08 * k
        P.append(Part(f"grille-bar-{k}", "grille", "swept", ([(u - 0.01, 0.004), (u + 0.01, 0.004), (u + 0.01, 0.02), (u - 0.01, 0.02)], -0.28, 0.28), "abs-yellowed", 0.78, "panel", role="detail", envelope=True))
    for b in LOUVRES:
        P.append(Part(b, b, "swept", ([(-0.03, -0.0075), (0.03, -0.0075), (0.03, 0.0075), (-0.03, 0.0075)], -SLOT_L / 2, SLOT_L / 2), "abs-yellowed", 0.74, "louvres"))
    for k, (x0, x1) in enumerate(STRIP_X):
        P.append(Part(f"foam-strip-{k}", "strips", "box", (x0, 0.0, -P_HALF, x1, STRIP_S, P_HALF), "pe-foam", 0.93, "foam", views=ALL if k == 1 else ("elevation", "plan")))
    return P + rods(0.0075, False, pen="detail")


def parts_200():
    """🔭 The part list of 1:200 (smallest feature 30 mm): pallet as a deck on nine feet, the cassette as an open octagonal box, the panel as frame and grille."""
    P = []
    for k, (z0, z1) in enumerate(RUN_Z):
        for j, (x0, x1) in enumerate(BLOCK_X):
            P.append(Part(f"foot-{j}-{k}", "pallet", "box", (x0, 0.0, z0, x1, 0.1, z1), "softwood", 0.56, "pallet", views=tuple(v for v, ok in (("elevation", k == 0), ("front", j == 2), ("plan", True)) if ok)))
    P.append(Part("deck", "pallet", "box", (PAL_X[0], 0.1, -PAL_Z, PAL_X[1], PAL_H, PAL_Z), "softwood", 0.62, "pallet"))
    P.append(Part("foam-sheet", "pallet", "box", (-0.44, PAL_H, -PAL_Z, 0.44, U_BOT, PAL_Z), "pe-foam", 0.93, "foam"))
    P.append(Part("casing-top-plate", "unit", "prism", (octagon(U_HALF, CHAMFER), [], U_BOT, U_BOT + 0.03), "galvanised-steel", 0.62, "casing"))
    P.append(Part("casing-wall", "unit", "prism", (octagon(U_HALF, CHAMFER), [octagon(U_HALF - 0.03, CHAMFER - 0.012)], U_BOT + 0.03, PAN_Y), "galvanised-steel", 0.66, "casing"))
    P.append(Part("drain-pan", "unit", "prism", (octagon(U_HALF, CHAMFER), [circle(0, 0, THROAT_R, 16)], PAN_Y, U_TOP), "eps", 0.88, "drain-pan"))
    P.append(Part("fan-wheel", "fan", "cyly", (0, 0, U_BOT + 0.03, PAN_Y - 0.004, 0.19), "abs-black", 0.26, "fan", views=("plan",)))
    for name, sx, sz in (("front-left", 1, 1), ("front-right", 1, -1), ("rear-left", -1, 1), ("rear-right", -1, -1)):
        xa = sx * LUG_X[0] if sx > 0 else -LUG_X[1]
        zs = sorted((sz * U_HALF, sz * (U_HALF + LUG_REACH)))
        P.append(Part(f"lug-{name}", "unit", "box", (xa, LUG_Y - 0.015, zs[0], xa + 0.06, LUG_Y + 0.015, zs[1]), "galvanised-steel", 0.5, "casing"))
    P.append(Part("stub-pair", "unit", "box", (STUB_X[0], STUB_Y[0] - 0.015, STUB_Z - 0.015, STUB_X[1], STUB_Y[1] + 0.015, STUB_Z + 0.015), "copper", 0.4, "connections"))
    P.append(Part("drain-stub", "unit", "cylx", (U_HALF, U_HALF + 0.05, DRAIN[1], DRAIN[0], DRAIN[2]), "pvc", 0.7, "drain-pan"))
    P.append(Part("control-box", "unit", "box", BOX, "painted-steel", 0.5, "casing"))
    P.append(Part("panel-frame", "panel", "prism", (rounded(P_CX, 0, P_HALF, 0.04, 1), [rect(P_CX - G_HALF, -G_HALF, P_CX + G_HALF, G_HALF)], P_Y0, P_Y1), "abs-yellowed", 0.8, ["panel", "louvres"]))
    P.append(Part("grille-plate", "grille", "swept", ([(0.0, -0.014), (2 * G_HALF, -0.014), (2 * G_HALF, 0.016), (0.0, 0.016)], -G_HALF, G_HALF), "abs-yellowed", 0.68, "panel"))
    for k, (x0, x1) in enumerate(STRIP_X):
        P.append(Part(f"foam-strip-{k}", "strips", "box", (x0, 0.0, -P_HALF, x1, STRIP_S, P_HALF), "pe-foam", 0.93, "foam", views=ALL if k == 1 else ("elevation", "plan")))
    return P + rods(0.014, False, dw=0.021)


S5 = 0.075
PLATE5 = S5


def parts_500():
    """🛰 The part list of 1:500 (smallest feature 75 mm): four masses that keep the outline, the pallet with its foam, the open cassette box with its stub block, and the panel on its strips."""
    P = [Part("pallet-block", "pallet", "box", (PAL_X[0], 0.0, -U_HALF, PAL_X[1], U_BOT, U_HALF), "softwood", 0.62, ["pallet", "foam"])]
    P.append(Part("casing-top-plate", "unit", "box", (-U_HALF, U_BOT, -U_HALF, U_HALF, U_BOT + PLATE5, U_HALF), "galvanised-steel", 0.64, "casing", views=("plan",)))
    P.append(Part("casing-wall", "unit", "prism", (rect(-U_HALF, -U_HALF, U_HALF, U_HALF), [circle(0, 0, 0.23, 12)], U_BOT + PLATE5, U_TOP), "galvanised-steel", 0.66, ["casing", "drain-pan"], views=("plan",)))
    P.append(Part("stub-block", "unit", "box", (U_HALF, U_BOT + PLATE5, STUB_Z - 0.0375, U_HALF + S5, U_BOT + PLATE5 + 0.11, STUB_Z + 0.0375), "copper", 0.4, "connections", views=("elevation", "plan")))
    P.append(Part("panel-slab", "panel", "box", (P_CX - P_HALF, 0.0, -P_HALF, P_CX + P_HALF, P_Y1, P_HALF), "abs-yellowed", 0.8, ["panel", "louvres", "foam"]))
    return P


SHAFT_R = {50: 0.006, 100: 0.0075, 200: 0.015, 500: 0.0375}
MASS_R = {50: 0.02, 100: 0.025, 200: 0.03, 500: 0.0375}
PARTS = {50: parts_50, 100: parts_100, 200: parts_200, 500: parts_500}


def stroke(sid, bone, pts, role="detail", region=None, tone=0.25, z=9.0, closed=False, filled=False, material=None, solid=None):
    """🖋 One open or closed stroke of a drawing; with a solid it lies at a height of its bone and is hidden when the bone turns it away."""
    s = {"id": sid, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone, "kind": "poly", "closed": closed, "points": [[r6(a), r6(b)] for a, b in pts]}
    if region:
        s["region"] = region
    if material:
        s["material"] = material
    if solid:
        s["solid"] = solid
    return s


def laid(bone, y, t=0.001):
    """🥞 The placement of a plan mark of thickness t on the face at world rest height y of a bone: its (u, w) outline swept along the bone normal."""
    return {"kind": "extruded", "sweep": "v", "z0": r6(y - FRAME[bone][0][1]), "z1": r6(y - FRAME[bone][0][1] + t)}


def wheel(u0, u1):
    """🎡 The placement of a plan mark of the fan wheel: its (v, w) outline swept along the shaft from u0 to u1."""
    return {"kind": "extruded", "sweep": "u", "z0": r6(u0), "z1": r6(u1)}


def disc(sid, r, u0, u1, tone, role="body"):
    """⚫ A round part of the fan wheel seen along its shaft."""
    return {"id": sid, "bone": "fan", "role": role, "z": round(5 + FAN_O[1] + u1, 4), "filled": True, "tone": tone, "material": "abs-black", "region": "fan", "kind": "ellipse", "cx": 0, "cy": 0, "rx": r, "ry": r, "solid": wheel(u0, u1)}


def sliver(pts, t=0.004):
    """🪡 An open mark closed to a thin streak of width t, so that it has a face of its own."""
    return pts + [(a, b + t) for a, b in reversed(pts)]


def turned(pts, k, n=7):
    """🌀 Plan points turned k steps of a full turn divided by n about the fan axis."""
    a = 2 * math.pi * k / n
    return [(x * math.cos(a) - z * math.sin(a), x * math.sin(a) + z * math.cos(a)) for x, z in pts]


def details_50():
    """🖊 The hand-drawn detail of 1:50: slot depths, fan wheel seen through the bellmouth, labels, stains, scuffs, nail rows and the receiver window."""
    e, f, p = [], [], []
    uo, po = UNIT_O, PANEL_O
    for k, s in enumerate(slots(0, SLOT_C, SLOT_W, SLOT_L)):
        p.append(stroke(f"slot-depth-{k}", "unit", s, region="casing", tone=0.12, z=5.3, closed=True, filled=True, material="galvanised-steel", solid=laid("unit", U_BOT + BASE_T, 0.002)))
    p.append(disc("fan-backplate", FAN_R, 0.106, 0.114, 0.28))
    for k in range(7):
        p.append(stroke(f"fan-blade-{k}", "fan", turned([(-x, z) for x, z in BLADE], k), region="fan", tone=0.18, z=5.39, closed=True, filled=True, material="abs-black", solid=wheel(0.114, 0.204)))
    for k in range(7):
        p.append(stroke(f"fan-blade-line-{k}", "fan", [(-v, w) for v, w in turned([(-r * math.cos(a - d / 2), r * math.sin(a - d / 2)) for (r, a), d in zip(BLADE_MID, BLADE_LAG)], k)], region="fan", tone=0.1, z=5.4))
    for k in range(14):
        x = P_CX - G_HALF + 0.03 + 0.04 * k
        p.append(stroke(f"grille-slat-line-{k}", "grille", [(x, -0.28), (x, 0.28)], region="panel", tone=0.3, z=5.101))
    p.append(dict(disc("fan-hub", 0.055, 0.114, 0.166, 0.34, "detail"), z=5.38))
    e.append(stroke("type-plate", "unit", [(-0.17 - uo[0], BOX[1] + 0.03 - uo[1]), (-0.07, BOX[1] + 0.03 - uo[1]), (-0.07, BOX[1] + 0.09 - uo[1]), (-0.17, BOX[1] + 0.09 - uo[1])], region="casing", tone=0.82, z=5.6, closed=True, filled=True, material="aluminium-label"))
    for k in range(3):
        e.append(stroke(f"type-plate-line-{k}", "unit", [(-0.16, BOX[1] + 0.045 + 0.015 * k - uo[1]), (-0.08 - 0.02 * (k % 2), BOX[1] + 0.045 + 0.015 * k - uo[1])], role="texture", region="casing", z=5.61))
    e.append(stroke("box-cover-seam", "unit", [(BOX[0] + 0.012, BOX[1] + 0.012 - uo[1]), (BOX[3] - 0.012, BOX[1] + 0.012 - uo[1]), (BOX[3] - 0.012, BOX[4] - 0.012 - uo[1]), (BOX[0] + 0.012, BOX[4] - 0.012 - uo[1])], region="casing", z=5.55, closed=True))
    e.append(stroke("cable-gland", "unit", [(BOX[3], BOX[1] + 0.03 - uo[1]), (BOX[3] + 0.02, BOX[1] + 0.03 - uo[1]), (BOX[3] + 0.02, BOX[1] + 0.055 - uo[1]), (BOX[3], BOX[1] + 0.055 - uo[1])], region="casing", tone=0.3, z=5.5, closed=True, filled=True, material="painted-steel"))
    e.append(stroke("casing-seam", "unit", [(-U_HALF, U_BOT + 0.045 - uo[1]), (U_HALF, U_BOT + 0.045 - uo[1])], region="casing", z=5.43))
    e.append(stroke("scuff", "unit", [(0.16, 0.02), (0.2, 0.035), (0.26, 0.03), (0.3, 0.01)], role="texture", region="casing", tone=0.4, z=5.44))
    e.append(stroke("dust-edge", "unit", [(-0.4, PAN_Y - 0.006 - uo[1]), (0.4, PAN_Y - 0.004 - uo[1])], role="texture", region="casing", tone=0.45, z=5.44))
    for k, x in enumerate((-0.31, 0.12, 0.33)):
        e.append(stroke(f"pan-stain-{k}", "unit", [(x, PAN_Y + 0.05 - uo[1]), (x + 0.004, PAN_Y + 0.03 - uo[1]), (x - 0.003, PAN_Y + 0.012 - uo[1])], role="texture", region="drain-pan", tone=0.5, z=5.44))
    for k, x in enumerate((-0.33, 0.33)):
        e.append(stroke(f"lug-slot-{k}", "unit", [(x - 0.012, LUG_Y + 0.03 - uo[1]), (x + 0.012, LUG_Y + 0.03 - uo[1])], region="casing", tone=0.2, z=5.47))
    f.append(stroke("casing-seam", "unit", [(-U_HALF, U_BOT + 0.045), (U_HALF, U_BOT + 0.045)], region="casing", z=5.43))
    f.append(stroke("pan-stain", "unit", [(0.08, PAN_Y + 0.05), (0.084, PAN_Y + 0.028), (0.077, PAN_Y + 0.012)], role="texture", region="drain-pan", tone=0.5, z=5.44))
    for name, y in zip(("supply", "return"), STUB_Y):
        f.append(stroke(f"crimp-fold-{name}", "unit", [(y - uo[1] - 0.0006, STUB_Z - 0.012), (y - uo[1] + 0.0006, STUB_Z - 0.012), (y - uo[1] + 0.0006, STUB_Z + 0.012), (y - uo[1] - 0.0006, STUB_Z + 0.012)], role="texture", region="connections", tone=0.2, z=5.6, closed=True,
                        solid={"kind": "extruded", "sweep": "u", "z0": r6(STUB_X[1]), "z1": r6(STUB_X[1] + 0.0005)}))
    for k, x in enumerate((-0.5275, 0.0, 0.5275)):
        for j, z in enumerate((-0.3275, -0.16375, 0.0, 0.16375, 0.3275)):
            if abs(x) > 0.45:
                p.append(stroke(f"nail-{k}-{j}", "pallet", [(x - 0.03, z), (x + 0.03, z)], role="texture", region="pallet", tone=0.35, z=5.15))
    on_pan, on_panel = laid("unit", U_TOP + 0.0005), laid("panel", P_Y1 + 0.0005)
    p.append(stroke("pan-drain-channel", "unit", circle(0, 0, 0.29, 24), role="texture", region="drain-pan", tone=0.55, z=5.47, closed=True, solid=on_pan))
    p.append(stroke("pump-float", "unit", rect(0.3, 0.3, 0.345, 0.345), region="drain-pan", tone=0.4, z=5.47, closed=True, solid=on_pan))
    p.append(stroke("receiver-window", "panel", rect(0.385, -0.44, 0.44, -0.4), region="panel", tone=0.3, z=5.2, closed=True, filled=True, material="abs-black", solid=on_panel))
    p.append(stroke("grille-latch", "panel", rect(0.262, -0.03, 0.282, 0.03), region="panel", tone=0.5, z=5.2, closed=True, solid=on_panel))
    for k, (a, b) in enumerate(((-0.44, 0.31), (-0.2, 0.445), (0.33, -0.33))):
        p.append(stroke(f"yellowing-{k}", "panel", sliver([(a, b), (a + 0.05, b + 0.012), (a + 0.09, b + 0.004)]), role="texture", region="panel", tone=0.6, z=5.2, closed=True, solid=on_panel))
    e.append(stroke("panel-edge-lip", "panel", [(-P_HALF, 0.012), (P_HALF, 0.012)], region="panel", z=5.48))
    f.append(stroke("panel-edge-lip", "panel", [(-P_HALF, P_Y1 - 0.0105), (P_HALF, P_Y1 - 0.0105)], region="panel", z=6.75))
    return e, f, p


def details_100():
    """🖍 The detail of 1:100: slot depths, the fan wheel in the mouth and the seam of the control box."""
    e, f, p = [], [], []
    uo = UNIT_O
    for k, s in enumerate(slots(0, SLOT_C, SLOT_W, SLOT_L)):
        p.append(stroke(f"slot-depth-{k}", "unit", s, region="casing", tone=0.12, z=5.3, closed=True, filled=True, material="galvanised-steel", solid=laid("unit", U_BOT + BASE_T, 0.002)))
    p.append(dict(disc("fan-wheel", FAN_R, 0.106, 0.21, 0.26), z=5.36))
    p.append(dict(disc("fan-hub", 0.06, 0.21, 0.212, 0.36, "detail"), z=5.38))
    e.append(stroke("type-plate", "unit", [(-0.17, BOX[1] + 0.03 - uo[1]), (-0.07, BOX[1] + 0.03 - uo[1]), (-0.07, BOX[1] + 0.09 - uo[1]), (-0.17, BOX[1] + 0.09 - uo[1])], region="casing", tone=0.82, z=5.6, closed=True, filled=True, material="aluminium-label"))
    e.append(stroke("casing-seam", "unit", [(-U_HALF, U_BOT + 0.045 - uo[1]), (U_HALF, U_BOT + 0.045 - uo[1])], region="casing", z=5.43))
    return e, f, p


def details_200():
    """🖌 The detail of 1:200: none beyond the parts; the dark fan wheel in the mouth of the pan is the plan shape of its part."""
    return [], [], []


def details_500():
    """⚫ The drawing of 1:500 beyond the projected parts: the casing as one closed box in elevation and front, and its dark mouth as one filled disc in plan."""
    p = [stroke("mouth", "unit", circle(0, 0, 0.23, 12), role="body", region="casing", tone=0.2, z=round(5 + U_TOP - 0.01, 4), closed=True, filled=True, material="galvanised-steel", solid=laid("unit", U_BOT + PLATE5, 0.002))]
    box = {"bone": "unit", "role": "body", "filled": True, "tone": 0.66, "material": "galvanised-steel", "regions": ["casing", "drain-pan"], "kind": "rect", "w": 2 * U_HALF, "h": U_H}
    e = [dict(box, id="casing", z=5 + U_HALF, x=-U_HALF, y=-U_H / 2)]
    f = [dict(box, id="casing", z=5 + U_HALF, x=-U_HALF, y=U_BOT)]
    return e, f, p


DETAILS = {50: details_50, 100: details_100, 200: details_200, 500: details_500}
PENS = {50: {"body": 0.35, "detail": 0.13, "texture": 0.1, "glazing": None, "ground": 0.5},
        100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.25},
        500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def representation(scale):
    """🖨 The authored representation of one scale: the projected part shapes, the detail strokes, pens, hatches and decisions."""
    geo = {"elevation": [], "front": [], "plan": []}
    for part in PARTS[scale]():
        if part.kind == "raw":
            continue
        for view in part.views:
            geo[view].append(part.shape(view))
    e, f, p = DETAILS[scale]()
    geo["elevation"] += e
    geo["front"] += f
    geo["plan"] += p
    hatches = [{"id": "end-grain", "title": T("Sawn end grain of the pallet boards and blocks", "Gesägtes Hirnholz der Palettenbretter und -klötze"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1}] if scale == 50 else []
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale], "hatches": hatches, "geometry": geo, "decisions": DECISIONS_2D[scale]}


def own(sid, bone, box, material, tone, **labels):
    """📦 One own box solid of a thermal or structure list from world rest bounds."""
    s = Part(sid, bone, "box", box, material, tone, None).solid()
    s.update(labels)
    return s


def own_cyl(sid, bone, geo, material, tone, **labels):
    """🛢 One own vertical cylinder solid of a thermal or structure list from world rest numbers."""
    s = Part(sid, bone, "cyly", geo, material, tone, None).solid()
    s.update(labels)
    return s


def thermal_list(scale, parts):
    """🌡 The thermal list of one scale: every body surface by reference with its region, the hidden coil and condensate pump as own solids inside the casing, and the four outlet patches of the jets."""
    out = []
    for part in parts:
        region = part.region if isinstance(part.region, str) else part.region[0]
        if region == "fan":
            out.append(dict(part.raw if part.kind == "raw" else part.solid(), id=f"th-{part.id}", region="fan"))
        else:
            out.append({"id": f"th-{part.id}", "of": part.id, "region": region})
    f = FEATURE[scale]
    if scale == 500:
        out.append(own("th-foam", "pallet", (-0.44, U_BOT - 0.004, -U_HALF, 0.44, U_BOT, U_HALF), "pe-foam", 0.93, region="foam", sheet=True))
        out.append(own("th-drain-pan", "unit", (-U_HALF, U_TOP - 0.004, -U_HALF, -0.25, U_TOP, U_HALF), "eps", 0.88, region="drain-pan", sheet=True))
        out.append(own("th-louvres", "panel", (P_CX - 0.425, P_Y1 - 0.004, -0.28, P_CX - 0.325, P_Y1, 0.28), "abs-yellowed", 0.74, region="louvres", sheet=True))
        out.append(own("th-pallet-deck", "pallet", (PAL_X[0], U_BOT - 0.08, -U_HALF, PAL_X[1], U_BOT - 0.076, U_HALF), "softwood", 0.62, region="pallet", sheet=True))
    if scale == 200:
        out.append(own("th-louvres", "panel", (P_CX + 0.325, P_Y1 - 0.004, -0.28, P_CX + 0.425, P_Y1, 0.28), "abs-yellowed", 0.74, region="louvres", sheet=True))
    coil_t = max(0.045, f)
    for k, (cx, cz, lx, lz) in enumerate(((0.29, 0, coil_t, 0.52), (0, 0.29, 0.52, coil_t), (-0.29, 0, coil_t, 0.52), (0, -0.29, 0.52, coil_t))):
        if scale >= 200 and k:
            break
        if scale >= 200:
            out.append({"id": "th-coil", "kind": "extrude", "bone": "unit", "material": "aluminium-fin", "role": "body", "tone": 0.6, "plane": "zx", "profile": [[r6(z), r6(x)] for x, z in rect(-0.32, -0.32, 0.32, 0.32)],
                        "holes": [[[r6(z), r6(x)] for x, z in rect(-0.24, -0.24, 0.24, 0.24)]], "from": r6(U_BOT + 0.085 - UNIT_O[1]), "to": r6(PAN_Y - 0.01 - UNIT_O[1]), "region": "coil"})
        else:
            out.append(own(f"th-coil-{k}", "unit", (cx - lx / 2, U_BOT + 0.03, cz - lz / 2, cx + lx / 2, PAN_Y - 0.01, cz + lz / 2), "aluminium-fin", 0.6, region="coil"))
    ps = max(0.07, f)
    out.append(own("th-condensate-pump", "unit", (0.3 - (ps - 0.07), U_BOT + 0.1, 0.3 - (ps - 0.07), 0.37, U_BOT + 0.1 + max(0.09, f), 0.37) if scale < 500 else (0.26, U_BOT + 0.1, 0.26, 0.335, U_BOT + 0.175, 0.335), "abs-black", 0.3, region="condensate-pump"))
    if scale >= 200:
        out.append(own_cyl("th-fan", "fan", (0, 0, U_BOT + PLATE5 + 0.005, PAN_Y - 0.01, 0.19), "abs-black", 0.26, region="fan") if scale == 500 else None)
    top = P_Y1 - (0.022 if scale < 200 else 0.01)
    jw = max(0.025, f / 2)
    for b, name in zip(LOUVRES, ("front", "left", "rear", "right")):
        o, u, v, w = FRAME[b]
        half = (jw, 0.25) if u[0] else (0.25, jw)
        out.append(dict(own(f"th-jet-{name}", "panel", (o[0] - half[0], top - f, o[2] - half[1], o[0] + half[0], top, o[2] + half[1]), "abs-yellowed", 0.4, region="louvres", tags=[f"jet-{name}"]), role="detail"))
    return [s for s in out if s]


def structure_list(scale, parts):
    """🏗 The structural idealisation of one scale: the pallet timbers and the foam seat under the cassette, the casing box hanging on its four lugs, the fan shaft, the panel frame on its strips with the grille and the louvres, and the centres of mass."""
    ids = {p.id for p in parts}
    out = []
    for p in parts:
        if p.bone == "pallet" and p.id != "foam-sheet":
            out.append({"id": f"member-{p.id}", "of": p.id, "member": "pallet", "part": "member"})
        if p.bone == "strips":
            out.append({"id": f"member-{p.id}", "of": p.id, "member": "strips", "part": "member"})
        if p.id.startswith("lug-"):
            out.append({"id": f"joint-{p.id}", "of": p.id, "member": "unit", "part": "joint"})
        if p.bone.startswith("rod-"):
            out.append({"id": f"member-{p.id}", "of": p.id, "member": p.bone, "part": "member"} if p.id == p.bone else {"id": f"joint-{p.id}", "of": p.id, "member": p.bone, "part": "joint"})
    if "foam-sheet" in ids:
        out.append({"id": "joint-seat", "of": "foam-sheet", "member": "unit", "part": "joint"})
    out.append({"id": "member-casing-top-plate", "of": "casing-top-plate", "member": "unit", "part": "member"})
    out.append({"id": "member-casing-wall", "of": "casing-wall", "member": "unit", "part": "member"})
    out.append(dict(own_cyl("member-fan-shaft", "fan", (0, 0, FAN_O[1] if scale < 200 else U_BOT + (0.03 if scale == 200 else PLATE5), PAN_Y - 0.004, SHAFT_R[scale]), "galvanised-steel", 0.3, member="fan", part="member", **({} if scale == 500 else {"slender": True})), role="detail"))
    if scale == 500:
        out.append(own("member-rods", "rods", (-ROD_X, U_TOP, -0.35, ROD_X, U_TOP + 0.004, 0.35), "galvanised-steel", 0.42, member="rods", members=[f"rod-{name}" for name, _, _ in RODS], part="member", sheet=True))
        out.append({"id": "member-panel", "of": "panel-slab", "member": "panel", "members": ["grille"] + list(LOUVRES), "part": "member"})
        out.append(own("member-strips", "strips", (P_CX - 0.3, 0.0, -P_HALF, P_CX + 0.3, 0.004, P_HALF), "pe-foam", 0.93, member="strips", part="member", sheet=True))
    else:
        if scale == 200:
            out.append({"id": "member-panel-frame", "of": "panel-frame", "member": "panel", "members": list(LOUVRES), "part": "member"})
        else:
            out.append({"id": "member-panel-frame", "of": "panel-frame", "member": "panel", "part": "member"})
            for b in LOUVRES:
                out.append({"id": f"member-{b}", "of": b, "member": b, "part": "member"})
        out.append({"id": "member-grille", "of": "grille-plate", "member": "grille", "part": "member"})
    mr = MASS_R[scale]
    for bone, (x, y) in (("unit", COM["unit"]), ("pallet", COM["pallet"]), ("panel", COM["panel"])):
        o = FRAME[bone][0]
        out.append({"id": f"mass-{bone}", "kind": "ellipsoid", "bone": bone, "material": MASS_MATERIAL[bone], "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [r6(x - o[0]), r6(y - o[1]), 0]}, "member": bone, "part": "mass"})
    return out


def volume(scale):
    """🧊 The authored volume of one scale: body from the part list, thermal and structure lists, and the decisions."""
    parts = PARTS[scale]()
    body = [p.raw if p.kind == "raw" else p.solid() for p in parts]
    return {"status": "authored", "denominator": scale, "body": body, "thermal": thermal_list(scale, parts), "structure": structure_list(scale, parts), "decisions": DECISIONS_3D[scale]}


exec(open(os.path.join(HERE, "author-texts.py"), encoding="utf8").read())


def bone(bid, parent, title, x, y, length, joint, mass=None, **extra):
    """🦴 One bone of the rig."""
    b = {"id": bid, "parent": parent, "title": title, "x": r6(x), "y": r6(y), "angleDeg": 0, "lengthM": length, "joint": joint}
    b.update(extra)
    if mass:
        b["mass"] = {"kg": r6(mass[0]), "comX": r6(mass[1]), "comY": r6(mass[2]), "distribution": "point", "source": "authored-estimate", "reference": "cassette-class-data"}
    return b


def document():
    """📄 The whole asset document."""
    regions = [r["id"] for r in THERMAL["regions"]]
    fixed = {"type": "fixed"}
    flap = {"type": "revolute", "minDeg": 0, "maxDeg": 70}
    lm = M["louvre"]
    rig = {"kind": "mechanical", "root": "floor", "bones": [
        bone("floor", None, T("Hall floor frame (massless, fixed root)", "Hallenboden-Bezug (masselos, feste Wurzel)"), 0, 0, 0.01, fixed),
        bone("pallet", "floor", T("EUR pallet 1200 x 800 mm with the 30 mm foam sheet (stays on the floor)", "Europalette 1200 x 800 mm mit der 30 mm Schaumstoffplatte (bleibt am Boden)"), PAL_X[0], 0, 1.2, fixed, (M["pallet"], COM["pallet"][0] - PAL_X[0], COM["pallet"][1])),
        bone("strips", "floor", T("Two foam strips 50 x 55 x 950 mm under the grille panel (stay on the floor)", "Zwei Schaumstoffstreifen 50 x 55 x 950 mm unter der Blende (bleiben am Boden)"), P_CX - 0.3, 0, 0.6, fixed, (M["strips"], 0.3, STRIP_S / 2)),
        bone("hoist", "floor", T("Vertical travel of the cassette: sling hook when lifted, threaded rods in the ceiling void", "Vertikaler Weg der Kassette: Kranhaken beim Heben, Gewindestangen im Deckenhohlraum"), UNIT_O[0], UNIT_O[1], 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 3.0}),
        bone("unit", "hoist", T("Cassette chassis: galvanised casing with lining, coil, drain pan, condensate pump, control box, four hanging lugs and the cut connections; turned over between storage and ceiling", "Kassettengehäuse: verzinktes Gehäuse mit Auskleidung, Register, Kondensatwanne, Kondensatpumpe, Schaltkasten, vier Aufhängelaschen und den abgetrennten Anschlüssen; zwischen Lager und Decke gewendet"),
             0, 0, U_HALF, {"type": "revolute", "minDeg": 0, "maxDeg": 180}, (M["unit"], COM["unit"][0] - UNIT_O[0], COM["unit"][1] - UNIT_O[1])),
        bone("fan", "unit", T("Turbo fan wheel on its external-rotor motor (vertical shaft)", "Turbolüfterrad auf seinem Außenläufermotor (senkrechte Welle)"), FAN_O[0] - UNIT_O[0], FAN_O[1] - UNIT_O[1], 0.212, {"type": "revolute", "continuousTwist": True}, (M["fan"], 0.1, 0), angleDeg=90),
        bone("carrier", "floor", T("Way of the grille panel from its foam strips up under the cassette", "Weg der Blende von ihren Schaumstoffstreifen unter die Kassette"), PANEL_O[0], PANEL_O[1], 0, {"type": "prismatic", "axisDeg": CARRY_DEG, "minM": 0, "maxM": 3.0}),
        bone("panel", "carrier", T("Grille panel 950 x 950 x 45 mm of yellowed ABS; turned over like the cassette", "Blende 950 x 950 x 45 mm aus vergilbtem ABS; wie die Kassette gewendet"), 0, 0, P_HALF, {"type": "revolute", "minDeg": 0, "maxDeg": 180}, (M["panel"], 0, 0)),
        bone("grille", "panel", T("Hinged intake grille 580 x 580 mm with the filter behind it", "Klappbares Ansauggitter 580 x 580 mm mit dem Filter dahinter"), GRILLE_O[0] - PANEL_O[0], GRILLE_O[1] - PANEL_O[1], 2 * G_HALF, {"type": "revolute", "minDeg": 0, "maxDeg": 85}, (M["grille"], G_HALF, 0)),
        bone("louvre-front", "panel", T("Motorised outlet louvre, front slot", "Motorische Ausblaslamelle, vorderer Schlitz"), P_SLOT_C, LOUVRE_Y - PANEL_O[1], 0.03, flap, (lm, 0, 0)),
        bone("louvre-left", "panel", T("Motorised outlet louvre, left slot", "Motorische Ausblaslamelle, linker Schlitz"), 0, LOUVRE_Y - PANEL_O[1], 0.03, flap, (lm, 0, 0), z=P_SLOT_C, abductionDeg=90),
        bone("louvre-rear", "panel", T("Motorised outlet louvre, rear slot", "Motorische Ausblaslamelle, hinterer Schlitz"), -P_SLOT_C, LOUVRE_Y - PANEL_O[1], 0.03, flap, (lm, 0, 0), abductionDeg=180),
        bone("louvre-right", "panel", T("Motorised outlet louvre, right slot", "Motorische Ausblaslamelle, rechter Schlitz"), 0, LOUVRE_Y - PANEL_O[1], 0.03, flap, (lm, 0, 0), z=-P_SLOT_C, abductionDeg=-90),
        bone("rods", "floor", T("Way of the four hanger rods: on the upturned pan when stored and lifted, up into the ceiling void when hung", "Weg der vier Gewindestangen: gelagert und gehoben auf der umgedrehten Wanne, eingebaut hinauf in den Deckenhohlraum"), 0, ROD_Y, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 3.0}),
    ] + [
        bone(f"rod-{name}", "rods", T(f"Threaded hanger rod M10 x 400 mm with its nut, hanging {en} in the ceiling; origin at its lower end", f"Gewindestange M10 x 400 mm mit ihrer Mutter, in der Decke {de} hängend; Ursprung am unteren Ende"), sx * ROD_X, 0, ROD_L,
             {"type": "revolute", "minDeg": min(0, -90 * sx), "maxDeg": max(0, -90 * sx), "swayMinM": min(0.0, r6(ROD_Z * (1 if z > 0 else -1) - z)), "swayMaxM": max(0.0, r6(ROD_Z * (1 if z > 0 else -1) - z))}, (M["rod"], ROD_L / 2, 0), z=z, angleDeg=90 + 90 * sx)
        for (name, sx, z), en, de in zip(RODS, ("front left", "rear left", "front right", "rear right"), ("vorn links", "hinten links", "vorn rechts", "hinten rechts"))
    ]}
    anchors = []
    for k, (z0, z1) in enumerate(RUN_Z):
        anchors.append({"id": f"skid-ground-{k}", "bone": "pallet", "x": 0.6, "y": 0, "z": r6((z0 + z1) / 2), "kind": "contact", "support": "contact", "footprintLengthM": 1.2, "footprintWidthM": r6(z1 - z0), "frictionCoefficient": 0.5,
                        "title": T(f"{('Right', 'Middle', 'Left')[k]} skid of the pallet on the hall floor", f"{('Rechte', 'Mittlere', 'Linke')[k]} Kufe der Palette auf dem Hallenboden")})
    for k in range(2):
        anchors.append({"id": f"strip-ground-{k}", "bone": "strips", "x": 0.025 + 0.55 * k, "y": 0, "z": 0, "kind": "contact", "support": "contact", "footprintLengthM": 0.05, "footprintWidthM": 0.95, "frictionCoefficient": 0.6,
                        "title": T(f"{('Rear', 'Front')[k]} foam strip on the hall floor", f"{('Hinterer', 'Vorderer')[k]} Schaumstoffstreifen auf dem Hallenboden")})
    lugs = []
    for name, sx, sz, en, de in (("front-left", 1, 1, "front left", "vorn links"), ("front-right", 1, -1, "front right", "vorn rechts"), ("rear-left", -1, 1, "rear left", "hinten links"), ("rear-right", -1, -1, "rear right", "hinten rechts")):
        lugs.append(f"lug-{name}")
        anchors.append({"id": f"lug-{name}", "bone": "unit", "x": sx * 0.33, "y": r6(LUG_Y + 0.0025 - UNIT_O[1]), "z": sz * (U_HALF + 0.025), "kind": "support", "support": "pin", "footprintLengthM": 0.03, "footprintWidthM": 0.012,
                        "title": T(f"Slotted hanging lug {en}: sling shackle or M10 threaded rod", f"Geschlitzte Aufhängelasche {de}: Schäkel des Gehänges oder Gewindestange M10")})
    tops = []
    for (name, sx, z), en, de in zip(RODS, ("front left", "rear left", "front right", "rear right"), ("vorn links", "hinten links", "vorn rechts", "hinten rechts")):
        tops.append(f"rod-top-{name}")
        anchors.append({"id": f"rod-top-{name}", "bone": f"rod-{name}", "x": ROD_L, "y": 0, "kind": "support", "support": "pin", "footprintLengthM": 0.01, "footprintWidthM": 0.01,
                        "title": T(f"Upper end of the hanger rod {en}, where it is anchored in the slab above the ceiling", f"Oberes Ende der Gewindestange {de}, wo sie in der Decke über dem Hohlraum verankert ist")})
    for b, en, de in zip(LOUVRES, ("front", "left", "rear", "right"), ("vorderen", "linken", "hinteren", "rechten")):
        anchors.append({"id": f"jet-{en}", "bone": b, "x": 0, "y": 0, "kind": "emitter", "title": T(f"Middle of the {en} outlet slot at its louvre", f"Mitte des {de} Ausblasschlitzes an seiner Lamelle")})
    anchors.append({"id": "coil-connection", "bone": "unit", "x": r6(STUB_X[1]), "y": r6((STUB_Y[0] + STUB_Y[1]) / 2 - UNIT_O[1]), "z": STUB_Z, "kind": "load", "title": T("Crimped coil stubs, where the chilled-water hoses are connected again", "Verpresste Registerstutzen, an denen die Kaltwasserschläuche wieder angeschlossen werden")})
    anchors.append({"id": "drain-connection", "bone": "unit", "x": r6(U_HALF + 0.05), "y": r6(DRAIN[1] - UNIT_O[1]), "z": DRAIN[0], "kind": "load", "title": T("Drain stub of the condensate pump", "Ablaufstutzen der Kondensatpumpe")})
    ground = [f"skid-ground-{k}" for k in range(3)] + ["strip-ground-0", "strip-ground-1"]
    hung = {"hoist": {"dy": r6(HOIST_DY)}, "unit": {"angleDeg": 180}, "carrier": {"dx": CARRY_LEN * math.cos(math.radians(CARRY_DEG)), "dy": CARRY_LEN * math.sin(math.radians(CARRY_DEG))}, "panel": {"angleDeg": 180}, "rods": {"dy": r6(ROD_DY)}}
    for name, sx, z in RODS:
        hung[f"rod-{name}"] = {"angleDeg": -90 * sx, "dz": r6(ROD_Z * (1 if z > 0 else -1) - z)}

    def blown(deg):
        return dict(hung, **{b: {"angleDeg": deg} for b in LOUVRES})

    off = {"cooling": 0, "fan": 0}
    on = {"cooling": 1, "fan": 1}
    jets0 = {f"jet-{n}": 0 for n in ("front", "left", "rear", "right")}
    jets1 = {f"jet-{n}": 1 for n in ("front", "left", "rear", "right")}
    service = [
        {"id": "coil-water", "kind": "carried", "title": T(f"Chilled water {WATER_L:.1f} l in the coil", f"Kaltwasser {WATER_L:.1f} l im Register"), "bone": "unit", "x": 0, "y": 0, "z": 0, "fxN": 0, "fyN": r6(-WATER_L * 9.81), "source": "authored-estimate", "reference": "cassette-class-data"},
        {"id": "hoses", "kind": "imposed", "title": T("Two flexible chilled-water hoses with their valves on the coil stubs, 40 N", "Zwei flexible Kaltwasserschläuche mit ihren Ventilen an den Registerstutzen, 40 N"), "anchor": "coil-connection", "fxN": 0, "fyN": -40, "source": "authored-estimate"},
        {"id": "drain-hose", "kind": "imposed", "title": T("Condensate hose on the drain stub, 10 N", "Kondensatschlauch am Ablaufstutzen, 10 N"), "anchor": "drain-connection", "fxN": 0, "fyN": -10, "source": "authored-estimate"},
    ]

    def th(operating, jets, state):
        return {"operating": operating, "regions": binding(regions, state), "emitters": jets}

    poses = [
        {"id": "stored", "title": T("Stored on the pallet", "Auf der Palette gelagert"), "description": POSE_TEXT["stored"], "bones": {}, "ground": "authored", "contacts": ground, "thermal": th(off, jets0, "stored"), "loads": []},
        {"id": "lifted", "title": T("Lifted by the four lugs", "An den vier Laschen angehoben"), "description": POSE_TEXT["lifted"], "bones": {"hoist": {"dy": 0.4}, "rods": {"dy": 0.4}}, "ground": "authored", "contacts": lugs, "thermal": th(off, jets0, "lifted"), "loads": []},
        {"id": "reinstalled", "title": T("Reinstalled in a ceiling, cooling", "Wieder in eine Decke eingebaut, kühlend"), "description": POSE_TEXT["reinstalled"], "bones": blown(OPEN_DEG), "ground": "authored", "contacts": tops, "thermal": th(on, jets1, "hung"), "loads": service},
        {"id": "reinstalled-off", "title": T("Reinstalled in a ceiling, switched off", "Wieder in eine Decke eingebaut, ausgeschaltet"), "description": POSE_TEXT["reinstalled-off"], "bones": hung, "ground": "authored", "contacts": tops, "thermal": th(off, jets0, "hung"), "loads": service},
        {"id": "filter-service", "title": T("Intake grille swung down for the filter", "Ansauggitter für den Filter abgeklappt"), "description": POSE_TEXT["filter-service"], "bones": dict(hung, grille={"angleDeg": 80}), "ground": "authored", "contacts": tops, "thermal": th(off, jets0, "hung"), "loads": service},
        {"id": "swing-flat", "key": True, "title": T("Louvres swung flat", "Lamellen flach geschwenkt"), "description": POSE_TEXT["swing-flat"], "bones": blown(20), "ground": "authored", "contacts": tops, "thermal": th(on, jets1, "hung"), "loads": service},
        {"id": "swing-steep", "key": True, "title": T("Louvres swung steep", "Lamellen steil geschwenkt"), "description": POSE_TEXT["swing-steep"], "bones": blown(65), "ground": "authored", "contacts": tops, "thermal": th(on, jets1, "hung"), "loads": service},
    ]
    held = lambda end: [{"anchor": a, "fromS": 0, "toS": end} for a in tops]
    clips = [
        {"id": "lift", "title": T("Lift off the pallet", "Von der Palette abheben"), "description": CLIP_TEXT["lift"], "durationS": 10, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 8, "pose": "lifted", "ease": "smooth"}, {"t": 10, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 2.2} for a in ground] + [{"anchor": a, "fromS": 2, "toS": 10} for a in lugs],
         "phases": [{"id": "sling-on", "fromS": 0, "toS": 2, "title": T("Slinging", "Anschlagen")}, {"id": "hoist", "fromS": 2, "toS": 8, "title": T("Hoisting", "Heben")}, {"id": "hold", "fromS": 8, "toS": 10, "title": T("Holding", "Halten")}],
         "events": [{"t": 2.2, "kind": "contact-off", "title": T("Cassette leaves the foam", "Kassette verlässt den Schaumstoff"), "target": "unit"}], "tracks": []},
        {"id": "louvre-swing", "title": T("Louvre swing while cooling", "Lamellenschwenk im Kühlbetrieb"), "description": CLIP_TEXT["louvre-swing"], "durationS": 12, "fps": 12, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "swing-flat", "ease": "smooth", "bones": {"fan": {"twistDeg": 0}}}, {"t": 6, "pose": "swing-steep", "ease": "smooth", "bones": {"fan": {"twistDeg": 1440}}}, {"t": 12, "pose": "swing-flat", "ease": "smooth", "bones": {"fan": {"twistDeg": 2880}}}],
         "contacts": held(12),
         "phases": [{"id": "down", "fromS": 0, "toS": 6, "title": T("Louvres sweep down", "Lamellen schwenken nach unten")}, {"id": "up", "fromS": 6, "toS": 12, "title": T("Louvres sweep up", "Lamellen schwenken nach oben")}],
         "events": [{"t": 6, "kind": "motion", "title": T("Steepest louvre angle", "Steilster Lamellenwinkel"), "target": "louvre-front"}], "tracks": []},
        {"id": "start-cooling", "title": T("Switch on and cool down", "Einschalten und Abkühlen"), "description": CLIP_TEXT["start-cooling"], "durationS": 600, "fps": 1, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-off", "ease": "smooth"}, {"t": 5, "pose": "reinstalled-off", "ease": "smooth"}, {"t": 15, "pose": "reinstalled", "ease": "linear"}, {"t": 600, "pose": "reinstalled", "ease": "linear"}],
         "contacts": held(600),
         "phases": [{"id": "off", "fromS": 0, "toS": 5, "title": T("Off", "Aus")}, {"id": "start", "fromS": 5, "toS": 15, "title": T("Louvres open, fan runs up", "Lamellen öffnen, Ventilator läuft hoch")}, {"id": "cooling", "fromS": 15, "toS": 600, "title": T("Cooling at 7/12 degC", "Kühlen mit 7/12 °C")}],
         "events": [{"t": 5, "kind": "operating", "title": T("Switched on", "Eingeschaltet"), "target": "fan"}, {"t": 15, "kind": "operating", "title": T("Valve opens, chilled water flows", "Ventil öffnet, Kaltwasser fließt"), "target": "cooling"}],
         "tracks": [{"target": "operating:fan", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 5, "v": 0}, {"t": 15, "v": 1}, {"t": 600, "v": 1}]},
                    {"target": "operating:cooling", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 15, "v": 0}, {"t": 120, "v": 1}, {"t": 600, "v": 1}]}] +
                   [{"target": f"emitter:jet-{n}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 5, "v": 0}, {"t": 15, "v": 1}, {"t": 600, "v": 1}]} for n in ("front", "left", "rear", "right")]},
    ]
    known = json.load(open(os.path.join(TICKET, "tags.json"), encoding="utf8"))
    tags = [{"id": t, "title": NEW_TAGS[t] if t in NEW_TAGS else known[t]} for t in TAGS]
    asset = {
        "id": SLUG, "category": "components", "title": T("Used Ceiling Cassette Fan Coil", "Gebrauchter Kassetten-Klimakonvektor"), "summary": SUMMARY, "tags": tags, "provenance": PROVENANCE,
        "dimensions": {"heightM": r6(ROD_Y + NUT_R), "widthM": r6(P_CX + P_HALF - PAL_X[0]), "depthM": 2 * P_HALF, "massKg": r6(M_TOTAL)},
        "materials": MATERIALS, "rig": rig,
        "volumes": {str(s): volume(s) for s in (50, 100, 200, 500)},
        "anchors": anchors,
        "representations": {str(s): representation(s) for s in (50, 100, 200, 500)},
        "symbols": [], "poses": poses, "clips": clips, "thermal": THERMAL, "structure": STRUCTURE,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


if __name__ == "__main__":
    doc = document()
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf8") as fh:
        json.dump(doc, fh, ensure_ascii=False, indent=1)
        fh.write("\n")
    print("[DEBUG] " + ", ".join(f"{k} {v:.2f} kg" for k, v in M.items()) + f"; total {M_TOTAL:.2f} kg; water {WATER_L:.2f} l; hoist {HOIST_DY:.3f}; carry {CARRY_LEN:.4f} m at {CARRY_DEG:.3f} deg")
    for s in (50, 100, 200, 500):
        v = doc["asset"]["volumes"][str(s)]
        print(f"[DEBUG] 1:{s} body {len(v['body'])} thermal {len(v['thermal'])} structure {len(v['structure'])}")
