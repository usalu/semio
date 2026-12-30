"""🧺 Authoritative author script of the staffage asset `used-ironing-board`: states every hand-chosen number of the used folding steel ironing board (120 x 38 cm, scissor legs of steel tube, iron rest, scorched cover) and writes `🔣️.json` next to this file.

Run: `python3 author-used-ironing-board.py` (writes the candidate and prints the reference measurements).

@see ./author_texts.py — the bilingual texts of the document
@see ../../brief.md — the brief this asset follows
"""
import json
import math
import os

from author_texts import ASSUMPTIONS_STRUCTURE, ASSUMPTIONS_THERMAL, NOTES, REFERENCES, REP_DECISIONS, SUMMARY, VOLUME_DECISIONS, T

HERE = os.path.dirname(os.path.abspath(__file__))
VIEWS = ("elevation", "front", "plan")
G = 9.80665

LEG = 1.14
PIVOT = 0.40
U_FIX = 0.36
V_AXIS = -0.018
R_TUBE = 0.011
R_CAP = 0.013
Z_INNER = 0.14
Z_OUTER = 0.165
FOOT_HALF = 0.218
LEAN = -80.0
LIFT_CLEAR = 0.20
RISE = {"low": 0.66, "mid-low": 0.74, "use": 0.82, "high": 0.90}
TUBE_KG_M = 7850 * math.pi * (0.011 ** 2 - 0.010 ** 2)
AREA = {"cover": 0.9416, "tray": 1.1049, "rest": 0.1244, "legs": 0.4297, "plastics": 0.01706}


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def rnd(value, digits=5):
    """🔢 Rounds numbers in nested lists."""
    if isinstance(value, (list, tuple)):
        return [rnd(v, digits) for v in value]
    return round(value, digits) + 0.0


def theta(rise):
    """📐 The opening angle of the scissor legs in degrees for a rise between the foot axis and the leg top axis."""
    return math.degrees(math.asin(rise / LEG))


def slide_u(rise):
    """🛝 The position of the sliding leg top along the board for a rise."""
    return U_FIX + 2 * PIVOT * math.cos(math.radians(theta(rise)))


def rot(deg, p):
    """🔄 Rotates a 2D point counter-clockwise."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return (c * p[0] - s * p[1], s * p[0] + c * p[1])


_cap = rot(LEAN, (U_FIX + LEG, V_AXIS))
BOARD_AT = (-_cap[0], R_CAP - _cap[1])
BONES = [
    ("ground", None, 0.0, 0.0, 0.0),
    ("lift", "ground", 0.0, 0.0, 0.0),
    ("slide", "lift", 0.0, 0.0, 0.0),
    ("board", "slide", BOARD_AT[0], BOARD_AT[1], LEAN),
    ("leg-inner", "board", U_FIX, V_AXIS, 0.0),
    ("leg-outer", "leg-inner", PIVOT, 0.0, 180.0),
]


def frames(offsets=None):
    """🦴 Solves the planar chain: bone -> (origin, world angle in degrees)."""
    offsets = offsets or {}
    out = {}
    for bone, parent, x, y, angle in BONES:
        o = offsets.get(bone, {})
        at = (x + o.get("dx", 0.0), y + o.get("dy", 0.0))
        if parent is None:
            out[bone] = (at, angle + o.get("angleDeg", 0.0))
        else:
            po, pa = out[parent]
            r = rot(pa, at)
            out[bone] = ((po[0] + r[0], po[1] + r[1]), pa + angle + o.get("angleDeg", 0.0))
    return out


def world(fr, bone, p):
    """🌍 A bone-local point (u, v) in world metres."""
    o, a = fr[bone]
    r = rot(a, p)
    return (o[0] + r[0], o[1] + r[1])


def local_of(fr, bone, direction, length):
    """🧭 A world direction of a given length in the local frame of a bone."""
    return rot(-fr[bone][1], (direction[0] * length, direction[1] * length))


REST = frames()


def placed(offsets, bone, point, target):
    """📌 Completes pose offsets with the lift and slide that put a bone-local point at a world target."""
    fr = frames(offsets)
    at = world(fr, bone, point)
    out = dict(offsets)
    out["lift"] = {"dy": rnd(target[1] - at[1])}
    out["slide"] = {"dx": rnd(target[0] - at[0])}
    return out


def legs(rise):
    """✂️ The offsets of the two legs for a rise: the inner leg opens by theta, the outer one by twice theta against it."""
    t = theta(rise)
    return {"leg-inner": {"angleDeg": rnd(-t, 4)}, "leg-outer": {"angleDeg": rnd(2 * t, 4)}}


def mirror(half):
    """🦋 A closed outline in (u, w) from its +w half, nose tip first."""
    return list(half) + [(u, -w) for u, w in reversed(half) if w > 1e-9]


def area(poly):
    """🟦 Signed area of a polygon."""
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(poly, poly[1:] + poly[:1])) / 2


def perimeter(poly):
    """📏 Perimeter of a polygon."""
    return sum(math.dist(a, b) for a, b in zip(poly, poly[1:] + poly[:1]))


def ccw(poly):
    """↺ The polygon in counter-clockwise order."""
    return list(poly) if area(poly) > 0 else list(reversed(poly))


def offset(poly, distance):
    """➿ Mitred parallel curve of a convex polygon, outward for a positive distance."""
    pts = ccw(poly)
    n = len(pts)
    lines = []
    for i in range(n):
        a, b = pts[i], pts[(i + 1) % n]
        length = math.dist(a, b)
        nx, ny = (b[1] - a[1]) / length, -(b[0] - a[0]) / length
        lines.append(((a[0] + nx * distance, a[1] + ny * distance), (b[0] - a[0], b[1] - a[1])))
    out = []
    for i in range(n):
        (p, r), (q, s) = lines[i - 1], lines[i]
        cross = r[0] * s[1] - r[1] * s[0]
        if abs(cross) < 1e-12:
            out.append(q)
            continue
        t = ((q[0] - p[0]) * s[1] - (q[1] - p[1]) * s[0]) / cross
        out.append((p[0] + r[0] * t, p[1] + r[1] * t))
    return out


def turned(points, deg, at):
    """🧲 Points rotated and moved in the board plane."""
    return [(at[0] + rot(deg, p)[0], at[1] + rot(deg, p)[1]) for p in points]


OUTLINE = {
    50: mirror([(0.0, 0.0), (0.004, 0.022), (0.014, 0.042), (0.032, 0.060), (0.060, 0.078), (0.110, 0.100), (0.180, 0.124), (0.260, 0.146), (0.340, 0.163), (0.420, 0.176), (0.500, 0.185),
                (0.580, 0.189), (0.660, 0.190), (1.170, 0.190), (1.185, 0.186), (1.196, 0.175), (1.200, 0.160)]),
    100: mirror([(0.0, 0.0), (0.010, 0.036), (0.045, 0.070), (0.110, 0.100), (0.220, 0.136), (0.340, 0.163), (0.480, 0.183), (0.640, 0.190), (1.180, 0.190), (1.200, 0.170)]),
    200: mirror([(0.0, 0.0), (0.020, 0.050), (0.110, 0.100), (0.300, 0.155), (0.520, 0.187), (0.680, 0.190), (1.200, 0.190)]),
    500: mirror([(0.0, 0.0), (0.050, 0.075), (0.300, 0.155), (0.600, 0.190), (1.200, 0.190)]),
}
SCORCH = {
    50: [(-0.105, 0.0), (-0.07, 0.03), (-0.02, 0.05), (0.05, 0.0575), (0.095, 0.052), (0.105, 0.03), (0.105, -0.03), (0.095, -0.052), (0.05, -0.0575), (-0.02, -0.05), (-0.07, -0.03)],
    100: [(-0.105, 0.0), (-0.04, 0.045), (0.06, 0.057), (0.105, 0.04), (0.105, -0.04), (0.06, -0.057), (-0.04, -0.045)],
    200: [(-0.10, 0.0), (0.0, 0.055), (0.10, 0.05), (0.10, -0.05), (0.0, -0.055)],
}
NOTCHES = [slide_u(RISE["high"]), slide_u(RISE["use"]), slide_u(RISE["mid-low"]), slide_u(RISE["low"]), U_FIX + 2 * PIVOT]


class Scale:
    """🗂️ Collects the drawing and the three solid lists of one scale from parts that state both at once."""

    def __init__(self, denominator, tube_pen):
        self.denominator = denominator
        self.tube_pen = tube_pen
        self.geometry = {view: [] for view in VIEWS}
        self.body = []
        self.thermal = []
        self.structure = []
        self.merged = {}

    def shape(self, sid, bone, geometry, tone, region, material, order, role="body", pen=None, views=VIEWS):
        """✏️ The same 3D-placed shape in the three views, each with its own paint order."""
        for view, z in zip(VIEWS, order):
            if view not in views:
                continue
            out = {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, **geometry, "region": region, "material": material}
            if sid in self.merged:
                del out["region"]
                out["regions"] = self.merged[sid]
            if pen is not None:
                out["penMm"] = pen
            self.geometry[view].append(out)

    def solid(self, solid, region, **flags):
        """🧊 A body solid and the thermal surface it is."""
        solid.update(flags)
        self.body.append(solid)
        self.thermal.append({"id": f"th-{solid['id']}", "of": solid["id"], "region": region})

    def prism_w(self, sid, bone, profile, z0, z1, material, region, tone, order, role="body", pen=None, views=VIEWS, **flags):
        """📦 A part with a profile in the (u, v) plane of its bone, swept laterally."""
        self.shape(sid, bone, {"kind": "poly", "points": rnd(profile), "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}}, tone, region, material, order, role, pen, views)
        self.solid({"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": role, "tone": tone, "profile": rnd(ccw(profile)), "plane": "xy", "from": z0, "to": z1}, region, **flags)

    def prism_v(self, sid, bone, outline, v0, v1, material, region, tone, order, role="body", pen=None, views=VIEWS, holes=None, drawn=True, drawn_from=None, **flags):
        """🫓 A part with an outline in the (u, w) plane of its bone, swept along the bone normal."""
        if drawn:
            self.shape(sid, bone, {"kind": "poly", "points": rnd(outline), "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": v0 if drawn_from is None else drawn_from, "z1": v1}}, tone, region, material, order, role, pen, views)
        solid = {"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": role, "tone": tone, "profile": rnd(ccw([(w, u) for u, w in outline])), "plane": "zx", "from": v0, "to": v1}
        if holes:
            solid["holes"] = [rnd(ccw([(w, u) for u, w in hole])) for hole in holes]
        self.solid(solid, region, **flags)

    def tube(self, sid, bone, p0, p1, diameter, material, region, tone, order, role="body", pen=None, views=VIEWS, **flags):
        """🧪 A round bar between two bone-local points (u, v, w): a member in the drawing, a cylinder in the model."""
        ends = [{"x": p[0], "y": p[1], "z": p[2]} for p in (p0, p1)]
        self.shape(sid, bone, {"kind": "member", "from": ends[0], "to": ends[1], "section": {"kind": "circle", "d": diameter}}, tone, region, material, order, role, pen or self.tube_pen, views)
        length = math.dist(p0, p1)
        axis = [(b - a) / length for a, b in zip(p0, p1)]
        self.solid({"id": sid, "kind": "revolve", "bone": bone, "material": material, "role": role, "tone": tone, "profile": rnd([[0, 0], [0, diameter / 2], [length, diameter / 2], [length, 0]]),
                    "axis": rnd(axis, 6), "origin": rnd(list(p0))}, region, **flags)

    def cross(self, sid, bone, u, v, z0, z1, diameter, material, region, tone, order, role="body", pen=None, views=VIEWS, **flags):
        """➖ A round bar across the bone: a circle swept laterally in the drawing, a cylinder in the model."""
        r = diameter / 2
        self.shape(sid, bone, {"kind": "ellipse", "cx": u, "cy": v, "rx": r, "ry": r, "solid": {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}}, tone, region, material, order, role, pen or self.tube_pen, views)
        self.solid({"id": sid, "kind": "revolve", "bone": bone, "material": material, "role": role, "tone": tone, "profile": rnd([[0, 0], [0, r], [z1 - z0, r], [z1 - z0, 0]]), "axis": [0.0, 0.0, 1.0],
                    "origin": rnd([u, v, z0])}, region, **flags)

    def ref(self, sid, of, member, part="member"):
        """🔗 A structure solid that is a body solid."""
        self.structure.append({"id": sid, "of": of, "member": member, "part": part})

    def node(self, sid, bone, at, radius, member, part, material="steel-painted", block=False):
        """⚪ A joint or mass marker: a ball, or a block where the joint is a riveted pair of tubes."""
        shape = {"kind": "box", "size": [2 * radius] * 3} if block else {"kind": "ellipsoid", "radii": [radius] * 3}
        self.structure.append({"id": sid, **shape, "bone": bone, "material": material, "role": "detail", "tone": 0.4, "transform": {"translation": rnd(list(at))},
                               "member": member, "part": part})

    def plate(self, sid, inset, thickness, base=0.0):
        """🧱 The pressed tray as the plate member of the board."""
        outline = offset(OUTLINE[self.denominator], -inset)
        self.structure.append({"id": sid, "kind": "extrude", "bone": "board", "material": "steel-galvanised", "role": "body", "tone": 0.5, "profile": rnd(ccw([(w, u) for u, w in outline])), "plane": "zx",
                               "from": base, "to": base + thickness, "member": "board", "part": "member"})


STEEL, ZINC, COTTON, BURNT, PP, RUBBER = "steel-painted", "steel-galvanised", "cotton-cover", "cotton-scorched", "pp-white", "rubber-black"
COM = {"board": (0.813, 0.012), "leg-inner": (0.600, 0.0), "leg-outer": (0.190, 0.0)}


def rail_profile(notches, depth, top):
    """🪚 The ratchet rail in the (u, v) plane: a strip under the tray with the notches the sliding leg top engages."""
    points = [(1.19, 0.0), (0.82, 0.0), (0.82, -depth)]
    for c in notches:
        points += [(c - 0.012, -depth), (c - 0.012, top), (c + 0.012, top), (c + 0.012, -depth)]
    return points + [(1.19, -depth)]


def rest_outline(u0, u1, half, chamfer):
    """🍽️ The iron rest in the (u, w) plane."""
    if chamfer == 0:
        return [(u0, half), (u1, half), (u1, -half), (u0, -half)]
    return [(u0, half), (u1 - chamfer, half), (u1 - 0.3 * chamfer, half - 0.3 * chamfer), (u1, half - chamfer), (u1, -half + chamfer), (u1 - 0.3 * chamfer, -half + 0.3 * chamfer), (u1 - chamfer, -half), (u0, -half)]


def legs_of(s, diameter, cap_d, cap_len, tops, caps, rivets):
    """🦵 The two tube frames at the numbers of one scale."""
    r = diameter / 2
    for side, sign in (("l", 1), ("r", -1)):
        near = 3 if sign > 0 else 5
        s.tube(f"inner-tube-{side}", "leg-inner", (0.0, 0.0, sign * Z_INNER), (LEG, 0.0, sign * Z_INNER), diameter, STEEL, "legs", 0.86, (near, 2.2, 1.6))
        s.tube(f"outer-tube-{side}", "leg-outer", (-PIVOT, 0.0, sign * Z_OUTER), (LEG - PIVOT, 0.0, sign * Z_OUTER), diameter, STEEL, "legs", 0.86, (near + 0.2, 1.2, 1.2))
    if tops:
        s.cross("inner-top", "leg-inner", 0.0, 0.0, -Z_INNER - r, Z_INNER + r, diameter, STEEL, "legs", 0.86, (4, 2, 1.5))
        s.cross("outer-top", "leg-outer", -PIVOT, 0.0, -Z_OUTER - r, Z_OUTER + r, diameter, STEEL, "legs", 0.86, (4.2, 1, 1.1))
    if caps:
        s.cross("inner-foot", "leg-inner", LEG, 0.0, -FOOT_HALF, FOOT_HALF, diameter, STEEL, "legs", 0.86, (4, 2.1, 1.7))
        s.cross("outer-foot", "leg-outer", LEG - PIVOT, 0.0, -FOOT_HALF, FOOT_HALF, diameter, STEEL, "legs", 0.86, (4.2, 1.1, 1.3))
        end = 0.230
        long = end + (0.006 if cap_len < 0.04 else 0.0)
        s.cross("inner-cap-r", "leg-inner", LEG, 0.0, -end, -end + cap_len, cap_d, PP, "plastics", 0.93, (6, 2.3, 1.8), pen=s.tube_pen)
        s.cross("inner-cap-l", "leg-inner", LEG, 0.0, end - cap_len - (0.002 if cap_len < 0.04 else 0.0), long, cap_d, RUBBER, "plastics", 0.15, (3.5, 2.3, 1.8), pen=s.tube_pen)
        s.cross("outer-cap-r", "leg-outer", LEG - PIVOT, 0.0, -end, -end + cap_len, cap_d, PP, "plastics", 0.93, (6.2, 1.3, 1.4), pen=s.tube_pen)
        s.cross("outer-cap-l", "leg-outer", LEG - PIVOT, 0.0, end - cap_len, end, cap_d, PP, "plastics", 0.93, (3.7, 1.3, 1.4), pen=s.tube_pen)
    if rivets:
        for side, sign in (("l", 1), ("r", -1)):
            a, b = sorted((sign * 0.127, sign * 0.178))
            s.cross(f"rivet-{side}", "leg-inner", PIVOT, 0.0, a, b, 0.010, ZINC, "legs", 0.5, (6.5 if sign < 0 else 3.4, 2.4, 1.9), role="detail", pen=0.13)


def frame_members(s, tops, feet):
    """🏗️ The tube frames as the members they are."""
    for side in ("l", "r"):
        s.ref(f"m-inner-tube-{side}", f"inner-tube-{side}", "leg-inner")
        s.ref(f"m-outer-tube-{side}", f"outer-tube-{side}", "leg-outer")
    if tops:
        s.ref("m-inner-top", "inner-top", "leg-inner")
        s.ref("m-outer-top", "outer-top", "leg-outer")
    if feet:
        s.ref("m-inner-foot", "inner-foot", "leg-inner")
        s.ref("m-outer-foot", "outer-foot", "leg-outer")


def masses(s, radius):
    """⚖️ The mass markers at the centres of mass of the three bodies."""
    for bone, (u, v) in COM.items():
        s.node(f"mass-{bone}", bone, (u, v, 0.0), radius, bone, "mass")


def scale_50():
    """🔍 1:50, smallest feature 7.5 mm: every part of the real board."""
    s = Scale(50, 0.18)
    o = OUTLINE[50]
    s.prism_v("tray", "board", o, 0.0, 0.020, ZINC, "tray", 0.6, (1, 4, 3), holes=[offset(o, -0.014)])
    s.prism_v("tray-mesh", "board", offset(o, -0.012), 0.014, 0.018, ZINC, "tray", 0.55, (1, 4, 3), drawn=False, sheet=True)
    s.prism_v("cover", "board", offset(o, 0.004), 0.008, 0.030, COTTON, "cover", 0.84, (2, 6, 4))
    s.prism_v("scorch", "board", turned(SCORCH[50], 12, (0.52, 0.035)), 0.030, 0.031, BURNT, "cover", 0.38, (2.1, 7, 6), role="detail", pen=0.13, views=("front", "plan"), drawn_from=0.008, texture=True)
    s.prism_v("rest", "board", rest_outline(1.20, 1.47, 0.10, 0.02), 0.008, 0.020, ZINC, "rest", 0.7, (2, 5, 5))
    for side, sign in (("l", 1), ("r", -1)):
        s.tube(f"rest-rod-{side}", "board", (1.15, 0.004, sign * 0.07), (1.44, 0.004, sign * 0.07), 0.008, ZINC, "rest", 0.6, (1.8, 4.5, 2.8), role="detail", pen=0.13, slender=True)
        z = sorted((sign * 0.092, sign * 0.108))
        s.prism_w(f"clip-{side}", "board", [(0.345, -0.034), (0.375, -0.034), (0.375, 0.001), (0.345, 0.001)], z[0], z[1], ZINC, "tray", 0.55, (2.5, 3, 2.5), role="detail", pen=0.13)
    s.prism_w("rail", "board", rail_profile(NOTCHES, 0.024, -0.006), -0.008, 0.008, ZINC, "tray", 0.55, (1.5, 3, 2.4), role="detail", pen=0.13)
    s.tube("lever", "board", (0.775, -0.003, -0.180), (0.775, -0.003, -0.004), 0.006, ZINC, "tray", 0.5, (1.6, 3.1, 2.6), role="detail", pen=0.13, slender=True)
    s.tube("lever-grip", "board", (0.775, -0.007, -0.185), (0.845, -0.007, -0.185), 0.014, RUBBER, "plastics", 0.15, (7, 3.2, 2.7), role="detail", pen=0.13)
    legs_of(s, 0.022, 0.026, 0.032, True, True, True)
    s.plate("m-board", 0.02, 0.020)
    s.ref("m-rest-rod-l", "rest-rod-l", "board")
    s.ref("m-rest-rod-r", "rest-rod-r", "board")
    s.ref("m-lever", "lever", "board")
    s.ref("m-lever-grip", "lever-grip", "board")
    frame_members(s, True, True)
    for side, sign in (("l", 1), ("r", -1)):
        s.node(f"j-clip-{side}", "board", (U_FIX, -0.012, sign * 0.10), 0.016, "leg-inner", "joint", ZINC)
        s.ref(f"j-rivet-{side}", f"rivet-{side}", "leg-outer", "joint")
    s.node("j-slide", "board", (U_FIX + 2 * PIVOT, -0.010, 0.0), 0.014, "leg-outer", "joint", ZINC)
    masses(s, 0.02)
    return s


def scale_100():
    """🔎 1:100, smallest feature 15 mm: tray and cover as two plain slabs, the rail without notches, no lever, rods or rivets."""
    s = Scale(100, 0.18)
    o = OUTLINE[100]
    s.prism_v("tray", "board", o, 0.0, 0.020, ZINC, "tray", 0.6, (1, 4, 3))
    s.prism_v("cover", "board", offset(o, 0.004), 0.008, 0.030, COTTON, "cover", 0.84, (2, 6, 4))
    s.prism_v("scorch", "board", turned(SCORCH[100], 12, (0.52, 0.035)), 0.030, 0.031, BURNT, "cover", 0.38, (2.1, 7, 6), role="detail", pen=0.13, views=("front", "plan"), drawn_from=0.008, texture=True)
    s.prism_v("rest", "board", rest_outline(1.20, 1.47, 0.10, 0.02), 0.005, 0.020, ZINC, "rest", 0.7, (2, 5, 5))
    for side, sign in (("l", 1), ("r", -1)):
        z = sorted((sign * 0.090, sign * 0.110))
        s.prism_w(f"clip-{side}", "board", [(0.345, -0.031), (0.375, -0.031), (0.375, 0.001), (0.345, 0.001)], z[0], z[1], ZINC, "tray", 0.55, (2.5, 3, 2.5), role="detail", pen=0.13)
    s.prism_w("rail", "board", [(0.82, 0.0), (0.82, -0.024), (1.19, -0.024), (1.19, 0.0)], -0.008, 0.008, ZINC, "tray", 0.55, (1.5, 3, 2.4), role="detail", pen=0.13)
    legs_of(s, 0.022, 0.026, 0.034, True, True, False)
    s.plate("m-board", 0.03, 0.020)
    frame_members(s, True, True)
    for side, sign in (("l", 1), ("r", -1)):
        s.node(f"j-clip-{side}", "board", (U_FIX, -0.010, sign * 0.10), 0.014, "leg-inner", "joint", ZINC)
        s.node(f"j-x-{side}", "leg-inner", (PIVOT, 0.0, sign * 0.1525), 0.008, "leg-outer", "joint", block=True)
    s.node("j-slide", "board", (U_FIX + 2 * PIVOT, -0.008, 0.0), 0.012, "leg-outer", "joint", ZINC)
    masses(s, 0.02)
    return s


def scale_200():
    """🔭 1:200, smallest feature 30 mm: the board as tray, cover and rest plates, one pivot bracket, the rail a bar, the frames as tubes with plugged feet."""
    s = Scale(200, 0.18)
    o = OUTLINE[200]
    s.prism_v("tray", "board", o, 0.0, 0.014, ZINC, "tray", 0.6, (1, 4, 3))
    s.prism_v("cover", "board", offset(o, 0.004), 0.010, 0.030, COTTON, "cover", 0.84, (2, 6, 4))
    s.prism_v("scorch", "board", turned(SCORCH[200], 12, (0.52, 0.035)), 0.030, 0.031, BURNT, "cover", 0.38, (2.1, 7, 6), role="detail", pen=0.18, views=("front", "plan"), drawn_from=0.010, texture=True)
    s.prism_v("rest", "board", rest_outline(1.20, 1.47, 0.10, 0), 0.006, 0.020, ZINC, "rest", 0.7, (2, 5, 5))
    s.prism_w("bracket", "board", [(0.345, -0.031), (0.375, -0.031), (0.375, 0.001), (0.345, 0.001)], -0.12, 0.12, ZINC, "tray", 0.55, (2.5, 3, 2.5), pen=0.18)
    s.prism_w("rail", "board", [(0.84, 0.0), (0.84, -0.024), (1.18, -0.024), (1.18, 0.0)], -0.015, 0.015, ZINC, "tray", 0.55, (1.5, 3, 2.4), pen=0.18)
    legs_of(s, 0.022, 0.030, 0.040, True, True, False)
    s.plate("m-board", 0.04, 0.014)
    frame_members(s, True, True)
    s.node("j-pivot", "board", (U_FIX, -0.010, 0.0), 0.02, "leg-inner", "joint", ZINC)
    for side, sign in (("l", 1), ("r", -1)):
        s.node(f"j-x-{side}", "leg-inner", (PIVOT, 0.0, sign * 0.1525), 0.016, "leg-outer", "joint", block=True)
    s.node("j-slide", "board", (U_FIX + 2 * PIVOT, -0.008, 0.0), 0.02, "leg-outer", "joint", ZINC)
    masses(s, 0.02)
    return s


def scale_500():
    """🛰️ 1:500, smallest feature 75 mm: three widened plates for tray, cover and rest, the frames as widened tubes with their feet."""
    s = Scale(500, 0.25)
    o = OUTLINE[500]
    s.prism_v("tray", "board", o, -0.005, 0.015, ZINC, "tray", 0.6, (1, 4, 3))
    s.prism_v("cover", "board", offset(o, 0.005), 0.013, 0.035, COTTON, "cover", 0.84, (2, 6, 4))
    s.prism_v("rest", "board", rest_outline(1.20, 1.47, 0.10, 0), 0.0, 0.022, ZINC, "rest", 0.7, (2, 5, 5))
    slab = [(0.0, -0.015), (LEG, -0.015), (LEG, 0.015), (0.0, 0.015)]
    s.merged = {"inner-foot": ["legs", "plastics"], "outer-foot": ["legs", "plastics"]}
    s.prism_w("inner-frame", "leg-inner", slab, -0.155, 0.155, STEEL, "legs", 0.86, (3, 2.2, 1.6), envelope=True)
    s.prism_w("outer-frame", "leg-outer", [(u - PIVOT, v) for u, v in slab], -0.18, 0.18, STEEL, "legs", 0.86, (3.2, 1.2, 1.2), envelope=True)
    s.cross("inner-foot", "leg-inner", LEG, 0.0, -0.23, 0.23, 0.030, STEEL, "legs", 0.86, (4, 2.1, 1.7))
    s.cross("outer-foot", "leg-outer", LEG - PIVOT, 0.0, -0.23, 0.23, 0.030, STEEL, "legs", 0.86, (4.2, 1.1, 1.3))
    for bone, u in (("leg-inner", LEG), ("leg-outer", LEG - PIVOT)):
        for side, z in (("l", 0.155), ("r", -0.23)):
            material = RUBBER if (bone, side) == ("leg-inner", "l") else PP
            s.thermal.append({"id": f"th-{bone[4:]}-cap-{side}", "kind": "revolve", "bone": bone, "material": material, "role": "body", "tone": 0.9, "profile": [[0, 0], [0, 0.0155], [0.075, 0.0155], [0.075, 0]],
                              "axis": [0.0, 0.0, 1.0], "origin": rnd([u, 0.0, z]), "region": "plastics"})
    s.plate("m-board", 0.05, 0.020, -0.005)
    for name, bone in (("inner", "leg-inner"), ("outer", "leg-outer")):
        s.ref(f"m-{name}-frame", f"{name}-frame", bone)
        s.ref(f"m-{name}-foot", f"{name}-foot", bone)
    masses(s, 0.04)
    return s


def anchors_of():
    """📍 The anchors: floor and wall contacts of the stored board, the four feet in use, the two grips and the load points."""
    down, back = (0.0, -1.0), (-1.0, 0.0)
    use = frames({"board": {"angleDeg": -LEAN}, **legs(RISE["use"])})
    out = []

    def contact(aid, bone, base, fr, direction, z, normal, en, de):
        d = local_of(fr, bone, direction, R_CAP)
        out.append({"id": aid, "bone": bone, "x": rnd(base + d[0]), "y": rnd(d[1]), "z": z, "kind": "contact", "title": T(en, de), "support": "contact", "normalDeg": normal, "footprintLengthM": 0.012,
                    "footprintWidthM": 0.032, "frictionCoefficient": 0.5})

    for side, sign, en, de in (("l", 1, "left", "links"), ("r", -1, "right", "rechts")):
        z = sign * 0.214
        contact(f"floor-{side}", "leg-inner", LEG, REST, down, z, 90, f"Stored: {en} cap of the rear foot on the floor", f"Gelagert: Kappe {de} des hinteren Fußes auf dem Boden")
        contact(f"wall-{side}", "leg-outer", LEG - PIVOT, REST, back, z, 0, f"Stored: {en} cap of the front foot against the wall", f"Gelagert: Kappe {de} des vorderen Fußes an der Wand")
        contact(f"foot-rear-{side}", "leg-inner", LEG, use, down, z, 90, f"Set up: {en} cap of the rear foot on the floor", f"Aufgestellt: Kappe {de} des hinteren Fußes auf dem Boden")
        contact(f"foot-front-{side}", "leg-outer", LEG - PIVOT, use, down, z, 90, f"Set up: {en} cap of the front foot on the floor", f"Aufgestellt: Kappe {de} des vorderen Fußes auf dem Boden")
    out.append({"id": "grip-low", "bone": "board", "x": 0.95, "y": 0.015, "z": 0.19, "kind": "support", "title": T("Lower hand on the left edge (holds and steers)", "Untere Hand an der linken Kante (hält und führt)"), "support": "pin"})
    out.append({"id": "grip-high", "bone": "board", "x": 0.50, "y": 0.015, "z": -0.19, "kind": "support", "title": T("Upper hand on the right edge (lifts)", "Obere Hand an der rechten Kante (hebt)"), "support": "roller",
                "normalDeg": 90})
    out.append({"id": "press-point", "bone": "board", "x": 0.45, "y": 0.030, "z": 0.0, "kind": "load", "title": T("Ironing zone on the cover", "Bügelzone auf dem Bezug")})
    out.append({"id": "rest-point", "bone": "board", "x": 1.34, "y": 0.020, "z": 0.0, "kind": "load", "title": T("Iron rest", "Bügeleisenablage")})
    return out


def binding(**over):
    """🌡️ The thermal state of a pose: every region exposed indoors, with the stated differences."""
    regions = {rid: {"exposedFraction": 1.0, "sunlitFraction": 0.0} for rid in AREA}
    for rid, change in over.items():
        regions[rid] = {**regions[rid], **change}
    return {"regions": regions, "emitters": {}}


def load(lid, anchor, fy, en, de, kind="live", fx=0.0):
    """🏋️ A load at an anchor."""
    return {"id": lid, "kind": kind, "title": T(en, de), "anchor": anchor, "fxN": rnd(fx, 3), "fyN": rnd(fy, 3), "source": "authored-estimate", "reference": "semio-used-household"}


def poses_of():
    """🧍 The poses: stored against the wall, carried, set up, in use, iron parked, lowered, and the keys of the clips."""
    floor, wall, grips = ["floor-l", "floor-r"], ["wall-l", "wall-r"], ["grip-low", "grip-high"]
    feet = ["foot-rear-l", "foot-rear-r", "foot-front-l", "foot-front-r"]
    held = {"cover": {"contact": {"fraction": 0.03, "tempC": 32.0}}}
    stand = {"plastics": {"contact": {"fraction": 0.05, "tempC": 17.0}}}
    home = {"plastics": {"contact": {"fraction": 0.08, "tempC": 19.0}}}

    def up(rise):
        return placed({"board": {"angleDeg": -LEAN}, **legs(rise)}, "leg-inner", (LEG, 0.0), (U_FIX + LEG * math.cos(math.radians(theta(rise))), R_CAP))

    def pose(pid, en, de, den, dde, bones, contacts, thermal, loads=(), key=False):
        out = {"id": pid, "title": T(en, de), "description": T(den, dde)}
        if key:
            out["key"] = True
        return {**out, "bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": list(loads)}

    carried = placed({"board": {"angleDeg": -45.0}}, "board", (0.95, 0.015), (0.30, 0.78))
    upright = placed({"board": {"angleDeg": -10.0}}, "leg-inner", (LEG, 0.0), (0.0, R_CAP))
    swung = placed({"board": {"angleDeg": -LEAN}}, "board", (0.0, 0.0), (0.0, 0.95))
    opening = placed({"board": {"angleDeg": -LEAN}, **legs(LEG * math.sin(math.radians(24)))}, "board", (0.0, 0.0), (0.0, 0.91))
    press = load("iron-pressing", "press-point", -(1.4 * G + 20), "Iron of 1.4 kg pressed down with 20 N and pushed along the board", "Bügeleisen von 1,4 kg, mit 20 N angedrückt und über das Brett geschoben", fx=6.0)
    shirt = load("shirt", "press-point", -0.25 * G, "Damp cotton shirt of 0.25 kg on the cover", "Feuchtes Baumwollhemd von 0,25 kg auf dem Bezug")
    parked = load("iron-parked", "rest-point", -1.4 * G, "Iron of 1.4 kg laid on the rest", "Bügeleisen von 1,4 kg auf der Ablage", kind="equipment")
    return [
        pose("stored", "Stored folded against the wall", "Zusammengeklappt an der Wand gelagert",
             "In the reuse depot: folded flat, the board stands on the two caps of its rear foot and leans 10 degrees back with the caps of its front foot against the wall, the scorched cover facing the room.",
             "Im Gebrauchtwarenlager: flach zusammengeklappt steht das Brett auf den beiden Kappen seines hinteren Fußes und lehnt 10 Grad zurück mit den Kappen des vorderen Fußes an der Wand, der versengte Bezug zeigt in den Raum.",
             {}, floor + wall, binding(**stand)),
        pose("upright-key", "Tipped off the wall (key)", "Von der Wand gekippt (Schlüssel)", "Both hands on the long edges, the folded board tipped upright on its rear foot.",
             "Beide Hände an den Längskanten, das geklappte Brett auf seinem hinteren Fuß senkrecht gestellt.", upright, floor + grips, binding(**held, **stand), key=True),
        pose("carried", "Carried by one person", "Von einer Person getragen",
             "Folded and carried in front of the body, nose up and ahead at 55 degrees: the lower hand holds the left edge at 0.78 m, the upper hand lifts the right edge at 1.15 m; the rear foot swings 0.3 m clear of the floor.",
             "Zusammengeklappt vor dem Körper getragen, Spitze mit 55 Grad nach vorn oben: die untere Hand hält die linke Kante auf 0,78 m, die obere hebt die rechte Kante auf 1,15 m; der hintere Fuß schwebt 0,3 m über dem Boden.",
             carried, grips, binding(**held)),
        pose("swung-key", "Swung level (key)", "Waagrecht geschwenkt (Schlüssel)", "Held level at hip height a step away from the wall, the legs still locked in the transport notch.",
             "Einen Schritt von der Wand in Hüfthöhe waagrecht gehalten, die Beine noch in der Transportraste.", swung, grips, binding(**held), key=True),
        pose("opening-key", "Legs opening (key)", "Beine öffnen sich (Schlüssel)", "The lever is squeezed, the sliding leg top runs along the rail and the scissor opens to 24 degrees.",
             "Der Hebel ist gezogen, das gleitende Beinende läuft die Rastschiene entlang und die Schere öffnet sich auf 24 Grad.", opening, grips, binding(**held), key=True),
        pose("set-up", "Set up, empty", "Aufgestellt, leer",
             "Back in a home: the scissor legs stand at 46 degrees on four caps 1.03 m apart, the leg top locked in the third notch, the ironing surface level at 0.88 m; nothing on it yet.",
             "Wieder in einer Wohnung: die Scherenbeine stehen mit 46 Grad auf vier Kappen im Abstand von 1,03 m, das Beinende in der dritten Raste, die Bügelfläche waagrecht auf 0,88 m; noch nichts darauf.",
             up(RISE["use"]), feet, binding(**home)),
        pose("in-use", "In use: ironing a shirt", "In Gebrauch: ein Hemd wird gebügelt",
             "A damp shirt lies over the nose and a 1.4 kg iron at the cotton setting is pressed down with 20 N and pushed along the cover; the soleplate heats 4 % of the cover to 150 degC.",
             "Ein feuchtes Hemd liegt über der Spitze und ein 1,4-kg-Bügeleisen in Baumwollstufe wird mit 20 N angedrückt und über den Bezug geschoben; die Sohle erwärmt 4 % des Bezugs auf 150 °C.",
             up(RISE["use"]), feet, binding(cover={"exposedFraction": 0.8, "contact": {"fraction": 0.04, "tempC": 150.0}}, **home), [press, shirt]),
        pose("iron-parked", "Iron parked on the rest", "Bügeleisen auf der Ablage abgestellt",
             "The hot iron lies on the steel rest behind the square end while the shirt is turned; its soleplate keeps 18 % of the rest at 160 degC.",
             "Das heiße Bügeleisen liegt auf der Stahlablage hinter dem geraden Ende, während das Hemd gewendet wird; seine Sohle hält 18 % der Ablage auf 160 °C.",
             up(RISE["use"]), feet, binding(rest={"contact": {"fraction": 0.18, "tempC": 160.0}}, cover={"exposedFraction": 0.8}, **home), [parked, shirt]),
        pose("lowered", "Lowered for ironing seated", "Abgesenkt zum Bügeln im Sitzen",
             "The leg top locked in the first notch: the scissor closes to 35 degrees, the feet stand 1.20 m apart and the ironing surface comes down to 0.72 m.",
             "Das Beinende in der ersten Raste: die Schere schließt sich auf 35 Grad, die Füße stehen 1,20 m auseinander und die Bügelfläche sinkt auf 0,72 m.",
             up(RISE["low"]), feet, binding(**home)),
    ]


def clips_of():
    """🎞️ The clips: carry, unfold and ironing."""
    def span(anchors, a, b):
        return [{"anchor": anchor, "fromS": a, "toS": b} for anchor in anchors]

    def phase(pid, a, b, en, de):
        return {"id": pid, "fromS": a, "toS": b, "title": T(en, de)}

    def event(t, kind, en, de, target=None):
        out = {"t": t, "kind": kind, "title": T(en, de)}
        if target:
            out["target"] = target
        return out

    floor, wall, grips = ["floor-l", "floor-r"], ["wall-l", "wall-r"], ["grip-low", "grip-high"]
    feet = ["foot-rear-l", "foot-rear-r", "foot-front-l", "foot-front-r"]
    tip = [{"t": t, "pose": "upright-key", "ease": e, "bones": placed({"board": {"angleDeg": -deg}}, "leg-inner", (LEG, 0.0), (0.0, R_CAP))} for t, deg, e in ((0.34, 2.5, "linear"), (0.5, 5.0, "linear"), (0.66, 7.5, "out"))]
    lifted = placed({"board": {"angleDeg": -10.0}}, "leg-inner", (LEG, 0.0), (0.0, R_CAP + LIFT_CLEAR))
    assert LIFT_CLEAR > 0.06, "the tail of the board passes 0.05 m under the cap height while it swings level"
    carry = {"id": "carry", "title": T("Tip off the wall and carry", "Von der Wand kippen und tragen"),
             "description": T("Both hands take the long edges, tip the folded board upright on its rear foot, lift it and swing the nose up and ahead into the carrying position.",
                              "Beide Hände fassen die Längskanten, kippen das geklappte Brett auf seinem hinteren Fuß senkrecht, heben es an und schwenken die Spitze nach vorn oben in die Tragehaltung."),
             "durationS": 3.5, "fps": 30, "loop": False, "rootMotion": "none",
             "keys": [{"t": 0.0, "pose": "stored", "ease": "in"}, *tip, {"t": 1.0, "pose": "upright-key", "ease": "smooth"}, {"t": 3.0, "pose": "carried", "ease": "linear"},
                      {"t": 3.5, "pose": "carried", "ease": "linear"}],
             "contacts": span(wall, 0.0, 0.3) + span(floor, 0.0, 1.1) + span(grips, 0.2, 3.5),
             "phases": [phase("tip", 0.0, 1.0, "Tip upright", "Aufrichten"), phase("lift", 1.0, 3.0, "Lift and swing", "Anheben und schwenken"), phase("carry", 3.0, 3.5, "Carry", "Tragen")],
             "events": [event(0.2, "contact-on", "Hands take the edges", "Hände fassen die Kanten", "grip-low"), event(0.3, "contact-off", "Front foot leaves the wall", "Vorderer Fuß verlässt die Wand", "wall-l"),
                        event(1.1, "contact-off", "Rear foot leaves the floor", "Hinterer Fuß verlässt den Boden", "floor-l"), event(3.0, "motion", "Carrying position reached", "Tragehaltung erreicht")],
             "tracks": []}
    unfold = {"id": "unfold", "title": T("Unfold and set up", "Aufklappen und aufstellen"),
              "description": T("The folded board is tipped off the wall, lifted and swung level a step into the room; the lever releases the sliding leg top, the scissor opens to 46 degrees and the four caps are set down, the ironing surface at 0.88 m.",
                               "Das geklappte Brett wird von der Wand gekippt, angehoben und einen Schritt im Raum waagrecht geschwenkt; der Hebel gibt das gleitende Beinende frei, die Schere öffnet sich auf 46 Grad und die vier Kappen werden abgesetzt, die Bügelfläche auf 0,88 m."),
              "durationS": 6.0, "fps": 30, "loop": False, "rootMotion": "none",
              "keys": [{"t": 0.0, "pose": "stored", "ease": "in"}, *tip, {"t": 1.0, "pose": "upright-key", "ease": "in"},
                       {"t": 1.5, "pose": "upright-key", "ease": "smooth", "bones": lifted}, {"t": 2.8, "pose": "swung-key", "ease": "smooth"}, {"t": 4.0, "pose": "opening-key", "ease": "smooth"},
                       {"t": 5.4, "pose": "set-up", "ease": "linear"}, {"t": 6.0, "pose": "set-up", "ease": "linear"}],
              "contacts": span(wall, 0.0, 0.3) + span(floor, 0.0, 1.1) + span(grips, 0.2, 5.7) + span(feet, 5.4, 6.0),
              "phases": [phase("tip", 0.0, 1.0, "Tip upright", "Aufrichten"), phase("swing", 1.0, 2.8, "Lift and swing level", "Anheben und waagrecht schwenken"), phase("open", 2.8, 5.4, "Open the legs", "Beine öffnen"),
                         phase("stand", 5.4, 6.0, "Set down", "Absetzen")],
              "events": [event(0.2, "contact-on", "Hands take the edges", "Hände fassen die Kanten", "grip-low"), event(0.3, "contact-off", "Front foot leaves the wall", "Vorderer Fuß verlässt die Wand", "wall-l"),
                         event(1.1, "contact-off", "Rear foot leaves the floor", "Hinterer Fuß verlässt den Boden", "floor-l"), event(2.8, "motion", "Lever squeezed, leg top released", "Hebel gezogen, Beinende frei"),
                         event(5.4, "contact-on", "Four caps on the floor, notch engaged", "Vier Kappen am Boden, Raste eingerastet", "foot-rear-l"), event(5.7, "contact-off", "Hands let go", "Hände lassen los", "grip-low")],
              "tracks": []}
    strokes = [(0.0, 0.3), (0.6, 1.0), (1.4, 0.55), (2.2, 1.0), (3.0, 0.55), (3.8, 1.0), (4.6, 0.55), (5.4, 1.0), (6.0, 0.3)]
    ironing = {"id": "ironing", "title": T("Ironing strokes", "Bügelzüge"),
               "description": T("Four strokes of the iron along the shirt on the nose: the pressing force swings between the weight of the iron and the full 34 N while the hot soleplate travels over the cover.",
                                "Vier Züge des Bügeleisens über das Hemd auf der Spitze: die Andruckkraft schwankt zwischen dem Gewicht des Eisens und den vollen 34 N, während die heiße Sohle über den Bezug wandert."),
               "durationS": 6.0, "fps": 30, "loop": True, "rootMotion": "none", "keys": [{"t": 0.0, "pose": "in-use", "ease": "linear"}, {"t": 6.0, "pose": "in-use", "ease": "linear"}],
               "contacts": span(feet, 0.0, 6.0), "phases": [phase("iron", 0.0, 6.0, "Ironing", "Bügeln")],
               "events": [event(t, "motion", f"Stroke {i + 1}", f"Zug {i + 1}") for i, t in enumerate((0.6, 2.2, 3.8, 5.4))],
               "tracks": [{"target": "load:iron-pressing", "ease": "smooth", "keys": [{"t": t, "v": v} for t, v in strokes]}]}
    return [carry, unfold, ironing]


def materials_of():
    """🧱 The materials with their sources."""
    def m(mid, en, de, e, a, rho, k, c, source, ref, colour, **extra):
        return {"id": mid, "title": T(en, de), "emissivity": e, "solarAbsorptivity": a, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": c, **extra, "source": source, "reference": ref}

    return [
        m(STEEL, "Steel tube E235, white epoxy powder coat", "Stahlrohr E235, weiß epoxidpulverbeschichtet", 0.9, 0.3, 7850, 50, 450, "literature", "iso-10456-2007", "#e4e2da",
          elasticModulusPa=210e9, strengthPa=235e6),
        m(ZINC, "Galvanised sheet steel and expanded metal, dulled", "Verzinktes Stahlblech und Streckmetall, matt angelaufen", 0.28, 0.65, 7850, 50, 450, "literature", "incropera-2018", "#9aa0a3", elasticModulusPa=210e9,
          strengthPa=140e6),
        m(COTTON, "Cotton cover over polyester felt, washed out and yellowed", "Baumwollbezug über Polyesterfilz, ausgewaschen und vergilbt", 0.88, 0.45, 160, 0.05, 1300, "authored-estimate", "iso-10456-2007", "#c9d3d8"),
        m(BURNT, "Scorched cotton, brown", "Versengte Baumwolle, braun", 0.9, 0.75, 160, 0.05, 1300, "authored-estimate", "incropera-2018", "#8a6a48"),
        m(PP, "Polypropylene foot cap, white", "Fußkappe aus Polypropylen, weiß", 0.92, 0.35, 910, 0.22, 1800, "literature", "iso-10456-2007", "#eceae4"),
        m(RUBBER, "Black rubber: replacement foot cap and lever grip", "Schwarzer Gummi: Ersatz-Fußkappe und Hebelgriff", 0.94, 0.9, 1200, 0.17, 1400, "literature", "iso-10456-2007", "#2b2b2b"),
    ]


def regions_of():
    """🔥 The thermal regions, one layer each."""
    def region(rid, en, de, material, length, geometry, sky, layer, extra=None):
        lid, len_, lde, kind, thick, k, rho, c, source, ref = layer
        cap = round(rho * thick * c)
        out = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": AREA[rid], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky,
               "layers": [{"id": lid, "title": T(len_, lde), "kind": kind, "material": material, "thicknessM": thick, "resistanceM2KW": rnd(thick / k, 6), "heatCapacityJM2K": cap, "source": source, "reference": ref}],
               "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": ref}
        return {**out, **(extra or {})}

    return [
        region("cover", "Cover and pad (cotton, scorched and yellowed)", "Bezug und Polster (Baumwolle, versengt und vergilbt)", COTTON, 0.38, "vertical-plate", 0.5,
               ("cover-pad", "Cotton cover on 6 mm polyester felt, 8 mm", "Baumwollbezug auf 6 mm Polyesterfilz, 8 mm", "insulation", 0.008, 0.05, 160, 1300, "authored-estimate", "iso-10456-2007"),
               {"ratedPowerW": 0.0, "ratedPowerBasis": "passive"}),
        region("tray", "Tray of expanded metal with rail, brackets and lever (galvanised steel)", "Wanne aus Streckmetall mit Rastschiene, Lagern und Hebel (verzinkter Stahl)", ZINC, 0.38, "vertical-plate", 0.5,
               ("tray-sheet", "Sheet steel 0.8 mm", "Stahlblech 0,8 mm", "metal", 0.0008, 50, 7850, 450, "literature", "iso-10456-2007")),
        region("rest", "Iron rest (galvanised sheet steel on two rods)", "Bügeleisenablage (verzinktes Stahlblech auf zwei Stäben)", ZINC, 0.2, "vertical-plate", 0.5,
               ("rest-sheet", "Sheet steel 1 mm", "Stahlblech 1 mm", "metal", 0.001, 50, 7850, 450, "literature", "iso-10456-2007")),
        region("legs", "Scissor legs (powder-coated steel tube)", "Scherenbeine (pulverbeschichtetes Stahlrohr)", STEEL, 0.022, "cylinder", 0.5,
               ("tube-wall", "Tube wall 1 mm", "Rohrwand 1 mm", "metal", 0.001, 50, 7850, 450, "literature", "iso-10456-2007")),
        region("plastics", "Foot caps and lever grip (polypropylene and rubber)", "Fußkappen und Hebelgriff (Polypropylen und Gummi)", PP, 0.026, "cylinder", 0.5,
               ("cap-wall", "Cap wall 2 mm", "Kappenwand 2 mm", "polymer", 0.002, 0.22, 910, 1800, "literature", "iso-10456-2007")),
    ]


def rig_of(kg):
    """🦴 The rig: floor marker, lift and slide of the whole board, the board, and the two legs of the scissor."""
    tube = {"areaM2": rnd(2 * math.pi * (0.011 ** 2 - 0.010 ** 2), 9), "secondMomentM4": rnd(2 * math.pi / 4 * (0.011 ** 4 - 0.010 ** 4), 12), "extremeFibreM": 0.011, "material": STEEL,
            "title": T("Two steel tubes Ø22 x 1.0 mm", "Zwei Stahlrohre Ø22 x 1,0 mm")}

    def mass(bone, ref):
        return {"kg": kg[bone], "comX": COM[bone][0], "comY": COM[bone][1], "distribution": "point", "source": "authored-estimate", "reference": ref}

    return {"kind": "mechanical", "root": "ground", "bones": [
        {"id": "ground", "parent": None, "title": T("Floor marker under the rear foot of the stored board", "Bodenmarke unter dem hinteren Fuß des gelagerten Bretts"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0,
         "joint": {"type": "fixed"}},
        {"id": "lift", "parent": "ground", "title": T("Lift of the whole board off the floor", "Hub des ganzen Bretts vom Boden"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0,
         "joint": {"type": "prismatic", "axisDeg": 90, "minM": -1.0, "maxM": 1.0}},
        {"id": "slide", "parent": "lift", "title": T("Travel of the whole board away from the wall", "Weg des ganzen Bretts von der Wand"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0,
         "joint": {"type": "prismatic", "axisDeg": 0, "minM": -0.5, "maxM": 2.0}},
        {"id": "board", "parent": "slide", "title": T("Board: tray, pad and cover, rail and iron rest, from the nose to the end of the rest", "Brett: Wanne, Polster und Bezug, Rastschiene und Ablage, von der Spitze bis zum Ende der Ablage"),
         "x": rnd(BOARD_AT[0]), "y": rnd(BOARD_AT[1]), "angleDeg": LEAN, "lengthM": 1.47, "joint": {"type": "revolute", "minDeg": -60, "maxDeg": 95}, "mass": mass("board", "semio-used-household"),
         "section": {"areaM2": 2.16e-4, "secondMomentM4": 1.2e-8, "extremeFibreM": 0.012, "material": ZINC, "title": T("Pressed tray: 20 mm rim and expanded metal 0.8 mm", "Gepresste Wanne: 20 mm Rand und Streckmetall 0,8 mm")}},
        {"id": "leg-inner", "parent": "board", "title": T("Inner leg frame, hinged under the tray near the nose, with the rear foot", "Inneres Beingestell, nahe der Spitze unter der Wanne gelagert, mit dem hinteren Fuß"),
         "x": U_FIX, "y": V_AXIS, "angleDeg": 0, "lengthM": LEG, "joint": {"type": "revolute", "minDeg": -60, "maxDeg": 0}, "mass": mass("leg-inner", "en-10305-3"), "section": tube},
        {"id": "leg-outer", "parent": "leg-inner", "title": T("Outer leg frame from the scissor rivet to the front foot; its top slides in the ratchet rail", "Äußeres Beingestell vom Scherenniet zum vorderen Fuß; sein oberes Ende gleitet in der Rastschiene"),
         "x": PIVOT, "y": 0, "angleDeg": 180, "lengthM": LEG - PIVOT, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 120}, "mass": mass("leg-outer", "en-10305-3"), "section": tube},
    ]}


def tag(tid, en, de):
    """🏷️ A tag."""
    return {"id": tid, "title": T(en, de)}


def main():
    """🚀 Builds the document and writes it."""
    scales = {50: scale_50(), 100: scale_100(), 200: scale_200(), 500: scale_500()}
    pens = {50: {"body": 0.35, "detail": 0.18, "texture": 0.13, "glazing": None, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
            200: {"body": 0.18, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.25, "detail": None, "texture": None, "glazing": None, "ground": 0.35}}
    bands = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
    reps, vols = {}, {}
    for den, s in scales.items():
        for view in VIEWS:
            s.geometry[view].sort(key=lambda shape: shape["z"])
        reps[str(den)] = {"status": "authored", "denominator": den, "validRange": {"minDenominator": bands[den][0], "maxDenominator": bands[den][1]}, "pens": pens[den], "hatches": [], "geometry": s.geometry,
                          "decisions": REP_DECISIONS[den]}
        vols[str(den)] = {"status": "authored", "denominator": den, "body": s.body, "thermal": s.thermal, "structure": s.structure, "decisions": VOLUME_DECISIONS[den]}
    tube_kg = lambda metres: TUBE_KG_M * metres
    inner_kg = tube_kg(2 * LEG + 2 * (Z_INNER + R_TUBE) + 2 * FOOT_HALF) + 0.006 + 0.014 + 0.016
    outer_kg = tube_kg(2 * LEG + 2 * (Z_OUTER + R_TUBE) + 2 * FOOT_HALF) + 0.012
    board_parts = {"tray": 2.00, "rail": 0.22, "brackets": 0.06, "lever": 0.06, "rest": 0.71, "pad and cover": 0.47}
    kg = {"board": rnd(sum(board_parts.values()), 3), "leg-inner": rnd(inner_kg, 3), "leg-outer": rnd(outer_kg, 3)}
    total = rnd(sum(kg.values()), 3)
    corners = [world(REST, "board", p) for p in ((-0.004, 0.030), (1.204, 0.030), (1.47, 0.020), (1.47, 0.008))]
    for bone, u in (("leg-inner", LEG), ("leg-outer", LEG - PIVOT)):
        c = world(REST, bone, (u, 0.0))
        corners += [(c[0] - R_CAP, c[1] - R_CAP), (c[0] + R_CAP, c[1] + R_CAP)]
    xs, ys = [c[0] for c in corners], [c[1] for c in corners]
    dims = {"heightM": rnd(max(ys), 3), "widthM": rnd(max(xs) - min(xs), 3), "depthM": 0.466, "massKg": total}
    print(f"[DEBUG] rest extents x {min(xs):.4f}..{max(xs):.4f} y {min(ys):.4f}..{max(ys):.4f}")
    asset = {
        "id": "used-ironing-board", "category": "objects", "title": T("Used Ironing Board", "Gebrauchtes Bügelbrett"), "summary": SUMMARY,
        "tags": [tag("used", "used", "gebraucht"), tag("household", "household", "Haushalt"), tag("second-hand", "second-hand", "Second-Hand"), tag("utility", "utility", "Hauswirtschaft"), tag("laundry", "laundry", "Wäsche"),
                 tag("ironing-board", "ironing board", "Bügelbrett"), tag("folding", "folding", "klappbar"), tag("height-adjustable", "height adjustable", "höhenverstellbar"), tag("steel-tube", "steel tube", "Stahlrohr"),
                 tag("sheet-steel", "sheet steel", "Stahlblech"), tag("fabric", "fabric", "Stoff"), tag("scorch-mark", "scorch mark", "Brandfleck"), tag("iron-rest", "iron rest", "Bügeleisenablage")],
        "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion, row 19)", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": NOTES}),
        "dimensions": dims, "materials": materials_of(), "rig": rig_of(kg), "anchors": anchors_of(), "representations": reps, "symbols": [], "poses": poses_of(), "clips": clips_of(),
        "thermal": {"environment": {"airTempC": 18.0, "meanRadiantTempC": 18.0, "relativeHumidity": 0.5, "windMS": 0.05, "windDirectionDeg": 0.0, "solarWM2": 0.0, "diffuseFraction": 1.0, "pressurePa": 101325.0},
                    "passengers": [], "operating": [], "regions": regions_of(), "emitters": [], "assumptions": ASSUMPTIONS_THERMAL},
        "structure": {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": ASSUMPTIONS_STRUCTURE, "clinical": False},
        "volumes": vols, "presentation": {"defaultPose": "stored", "defaultClip": "unfold", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"], "completion": "authored",
    }
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump({"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}, f, ensure_ascii=False, indent=1)
    print(f"[DEBUG] dimensions {dims}")
    print(f"[DEBUG] masses {kg} parts {board_parts} tube {TUBE_KG_M:.4f} kg/m")
    print(f"[DEBUG] board origin at rest {rnd(BOARD_AT)} theta use {theta(RISE['use']):.3f} notches {rnd(NOTCHES, 4)}")
    for name, rise in RISE.items():
        fr = frames(placed({"board": {"angleDeg": -LEAN}, **legs(rise)}, "leg-inner", (LEG, 0.0), (0.0, R_CAP)))
        print(f"[DEBUG] {name}: surface {world(fr, 'board', (0.6, 0.030))[1]:.3f} m, feet apart {abs(world(fr, 'leg-outer', (LEG - PIVOT, 0))[0] - world(fr, 'leg-inner', (LEG, 0))[0]):.3f} m, front foot y {world(fr, 'leg-outer', (LEG - PIVOT, 0))[1]:.4f}")
    o = OUTLINE[50]
    print(f"[DEBUG] outline area {abs(area(o)):.4f} m2 perimeter {perimeter(o):.3f} m; cover area {abs(area(offset(o, 0.004))):.4f} perimeter {perimeter(offset(o, 0.004)):.3f}")
    for den, s in scales.items():
        print(f"[DEBUG] 1:{den} solids body {len(s.body)} thermal {len(s.thermal)} structure {len(s.structure)} shapes {[len(s.geometry[v]) for v in VIEWS]}")


if __name__ == "__main__":
    main()
