"""🪑 Authoritative author script of the staffage asset `used-balcony-furniture-set`: states every hand-chosen number of the used folding balcony set (slatted hardwood table 60 x 60 x 74 cm on scissor legs, two folding slat chairs 40 x 52.5 x 85.5 cm, greyed by the weather) and writes `🔣️.json` next to this file.

Run: `python3 author-used-balcony-furniture-set.py` (writes the candidate and prints the reference measurements).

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
WOOD, FRESH, ZINC = "hardwood-weathered", "hardwood-oiled", "steel-galvanised"
RHO = {WOOD: 720.0, FRESH: 720.0, ZINC: 7850.0}
AREA = {"table-top": 0.887, "table-frame": 0.398, "chair-a": 0.706, "chair-b": 0.706}
PIECES = ("chair-b", "chair-a", "table")


def rnd(value, digits=5):
    """🔢 Rounds numbers in nested lists."""
    if isinstance(value, (list, tuple)):
        return [rnd(v, digits) for v in value]
    return round(value, digits) + 0.0


def rot(deg, p):
    """🔄 Rotates a 2D point counter-clockwise."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return (c * p[0] - s * p[1], s * p[0] + c * p[1])


def cross_at(a0, a1, b0, b1):
    """❌ The parameters of the crossing of two segments."""
    r, q = (a1[0] - a0[0], a1[1] - a0[1]), (b1[0] - b0[0], b1[1] - b0[1])
    den = r[0] * q[1] - r[1] * q[0]
    d = (b0[0] - a0[0], b0[1] - a0[1])
    return (d[0] * q[1] - d[1] * q[0]) / den, (d[0] * r[1] - d[1] * r[0]) / den


def angle_of(a, b):
    """📐 The direction from a to b in degrees."""
    return math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))


TABLE_H, TOP, SLAT_T, SLAT_W, SLAT_GAP = 0.74, 0.60, 0.015, 0.095, 0.006
HINGE_Y = TABLE_H - SLAT_T - 0.019
C_FOOT, C_HINGE = (0.05, 0.0), (0.52, HINGE_Y)
D_FOOT, D_TOP = (0.55, 0.0), (0.10, HINGE_Y - 0.022)
LC, LD = math.dist(C_FOOT, C_HINGE), math.dist(D_FOOT, D_TOP)
ANG_C, ANG_D = angle_of(C_FOOT, C_HINGE), angle_of(D_FOOT, D_TOP)
_s, _t = cross_at(C_FOOT, C_HINGE, D_FOOT, D_TOP)
C_X, D_FOOT_U, D_TOP_U = _s * LC, _t * LD, (1 - _t) * LD
DELTA, TAU = ANG_D - ANG_C, 180.0 - ANG_C
H_LEG = 0.0175
ZC, ZD, ZCLEAT = (0.240, 0.260), (0.219, 0.239), (0.261, 0.289)

A_FOOT, A_TOP = (0.455, 0.0), (0.01, 0.84)
B_FOOT, B_TOP = (-0.03, 0.0), (0.40, 0.425)
LA, LB = math.dist(A_FOOT, A_TOP), math.dist(B_FOOT, B_TOP)
ANG_A, ANG_B = angle_of(A_FOOT, A_TOP), angle_of(B_FOOT, B_TOP)
_s, _t = cross_at(A_FOOT, A_TOP, B_FOOT, B_TOP)
A_X, B_FOOT_U, B_TOP_U = _s * LA, _t * LB, (1 - _t) * LB
BETA = ANG_B - ANG_A
_p = 0.415 / 0.84
PIN = (A_FOOT[0] + _p * (A_TOP[0] - A_FOOT[0]), 0.415)
L_HP = math.dist(B_TOP, PIN)
H_B = 0.014
ZA, ZB, ZRAIL, Z_SEAT = (0.180, 0.200), (0.159, 0.179), (0.138, 0.158), 0.158
SEAT_SLAT, SEAT_PITCH, SEAT_FRONT = 0.064, 0.074, -0.045


def seat_fold(f):
    """🪑 The relative angles of rear legs and seat of the unmirrored chair for an opening fraction: the seat pin slides along the stile (slider-crank)."""
    beta = f * BETA
    c, s = math.cos(math.radians(beta)), math.sin(math.radians(beta))
    d = B_TOP_U * c + math.sqrt(L_HP ** 2 - (B_TOP_U * s) ** 2)
    seat = math.degrees(math.atan2(-B_TOP_U * s, d - B_TOP_U * c))
    return beta, seat - beta, d


assert abs(seat_fold(1.0)[2] - (_p * LA - A_X)) < 1e-6

MAIN = {"table": "table-legs", "chair-a": "chair-a-back", "chair-b": "chair-b-back"}
MIRROR = {"chair-a": 1.0, "chair-b": -1.0}
CHILDREN = {
    "table": [("table-cross", "table-legs", (C_X, 0.0)), ("table-top", "table-legs", (LC, 0.0))],
    "chair-a": [("chair-a-legs", "chair-a-back", (A_X, 0.0)), ("chair-a-seat", "chair-a-legs", (B_TOP_U, 0.0))],
    "chair-b": [("chair-b-legs", "chair-b-back", (A_X, 0.0)), ("chair-b-seat", "chair-b-legs", (B_TOP_U, 0.0))],
}
BONE_PIECE = {bone: piece for piece in PIECES for bone in [MAIN[piece]] + [c[0] for c in CHILDREN[piece]]}


def table_state(angle, f, at):
    """🍽️ A state of the table: the world angle of the hinged leg frame, the opening fraction and a bone-local point at a world target."""
    return {"angle": angle, "rel": {"table-cross": f * DELTA, "table-top": 180.0 + f * (TAU - 180.0)}, "at": at}


def chair_state(piece, angle, f, at):
    """💺 A state of a chair: the world angle of its stiles, the opening fraction and a bone-local point at a world target."""
    beta, seat, _ = seat_fold(f)
    m = MIRROR[piece]
    return {"angle": angle, "rel": {f"{piece}-legs": m * beta, f"{piece}-seat": m * seat}, "at": at}


def frames_of(config):
    """🦴 Solves the planar chains of a configuration: bone -> (origin, world angle in degrees)."""
    out = {"ground": ((0.0, 0.0), 0.0)}
    for piece in PIECES:
        state = config[piece]
        local = {MAIN[piece]: ((0.0, 0.0), state["angle"])}
        for bone, parent, at in CHILDREN[piece]:
            po, pa = local[parent]
            r = rot(pa, at)
            local[bone] = ((po[0] + r[0], po[1] + r[1]), pa + state["rel"][bone])
        bone, point, target = state["at"]
        o, a = local[bone]
        r = rot(a, point)
        shift = (target[0] - o[0] - r[0], target[1] - o[1] - r[1])
        for bone, (o, a) in local.items():
            out[bone] = ((o[0] + shift[0], o[1] + shift[1]), a)
        out[f"{piece}-lift"] = out[f"{piece}-slide"] = ((0.0, 0.0), 0.0)
    return out


def world(fr, bone, p):
    """🌍 A bone-local point (u, v) in world metres."""
    o, a = fr[bone]
    r = rot(a, p)
    return (o[0] + r[0], o[1] + r[1])


def local(fr, bone, p):
    """🏠 A world point in the local frame of a bone."""
    o, a = fr[bone]
    return rot(-a, (p[0] - o[0], p[1] - o[1]))


def area(poly):
    """🟦 Signed area of a polygon."""
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(poly, poly[1:] + poly[:1])) / 2


def centroid(poly):
    """🎯 Centroid of a polygon."""
    a = area(poly)
    cx = sum((p[0] + q[0]) * (p[0] * q[1] - q[0] * p[1]) for p, q in zip(poly, poly[1:] + poly[:1])) / (6 * a)
    cy = sum((p[1] + q[1]) * (p[0] * q[1] - q[0] * p[1]) for p, q in zip(poly, poly[1:] + poly[:1])) / (6 * a)
    return cx, cy


def ccw(poly):
    """↺ The polygon in counter-clockwise order."""
    return list(poly) if area(poly) > 0 else list(reversed(poly))


def box(u0, u1, v0, v1):
    """⬛ A rectangle as a polygon."""
    return [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]


def leg(u_foot, u_top, h, use_deg):
    """🦵 A leg in the (u, v) plane of its bone: the foot cut level with the floor of the set-up state, the top rounded about its pivot."""
    cot = h / math.tan(math.radians(use_deg))
    k = 0.7071 * h
    return [(u_foot + cot, -h), (u_top, -h), (u_top + k, -k), (u_top + h, 0.0), (u_top + k, k), (u_top, h), (u_foot - cot, h)]


def bar(u_foot, u_top, h, true_h, use_deg):
    """🪵 A bar widened to the half depth h around a leg of the true half depth true_h, in the (u, v) plane of its bone: the foot cut level with the floor of the set-up state, the flank that would run on past the true toe stopped square there, so the folded bar reaches no deeper than the leg it stands for; the top square."""
    cot, toe = h / math.tan(math.radians(use_deg)), true_h / math.tan(math.radians(use_deg))
    if cot > 0:
        return [(u_foot + cot, -h), (u_top, -h), (u_top, h), (u_foot - toe, h), (u_foot - toe, true_h)]
    return [(u_foot + toe, -true_h), (u_foot + toe, -h), (u_top, -h), (u_top, h), (u_foot - cot, h)]


def flip(points, m):
    """🪞 Points (u, v) of the mirrored chair."""
    return [(u, m * v) for u, v in points]


REST = None
NORMAL = rot(101.0 - 90.0, (1.0, 0.0))


class Scale:
    """🗂️ Collects the drawing and the three solid lists of one scale from parts that state both at once."""

    def __init__(self, denominator, pen):
        self.denominator = denominator
        self.pen = pen
        self.geometry = {view: [] for view in VIEWS}
        self.body = []
        self.thermal = []
        self.structure = []
        self.elevation = []
        self.mass = {}
        self.count = 0

    def order(self, bone, points, z_near):
        """🎚️ The paint order of a part in the three views from where it lies in the stored stack: nearer to the viewer is later."""
        self.count += 1
        if REST is None:
            return (0.0, 0.0, 0.0)
        reach = max(world(REST, bone, p)[0] * NORMAL[0] + world(REST, bone, p)[1] * NORMAL[1] for p in points)
        tie = self.count * 1e-4
        return (rnd(50 - 100 * z_near + tie, 4), rnd(50 + 100 * reach + tie, 4), rnd(50 + 100 * reach + tie, 4))

    def shape(self, sid, bone, geometry, tone, region, material, order, role, pen, views, filled=True):
        """✏️ The same 3D-placed shape in the three views, each with its own paint order."""
        for view, z in zip(VIEWS, order):
            if view in views:
                self.geometry[view].append({"id": sid, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone, **geometry, "region": region, "material": material, "penMm": pen or self.pen})

    def solid(self, solid, region, drawn, surface=None, **flags):
        """🧊 A body solid and the thermal surface it is, or the narrower lateral span `surface` of a part widened only for print."""
        if not drawn:
            return
        solid.update(flags)
        self.body.append(solid)
        if surface:
            self.thermal.append({**solid, "id": f"th-{solid['id']}", "from": surface[0], "to": surface[1], "region": region})
        else:
            self.thermal.append({"id": f"th-{solid['id']}", "of": solid["id"], "region": region})

    def weigh(self, bone, material, volume, u, v):
        """⚖️ Adds the mass of a part to its bone."""
        kg = volume * RHO[material]
        m = self.mass.setdefault(bone, [0.0, 0.0, 0.0])
        m[0], m[1], m[2] = m[0] + kg, m[1] + kg * u, m[2] + kg * v

    def prism_w(self, sid, bone, profile, z0, z1, material, region, tone, role="body", pen=None, views=VIEWS, solid=True, lift=0.0, **flags):
        """📦 A part with a profile in the (u, v) plane of its bone, swept laterally."""
        order = self.order(bone, profile, z0)
        self.shape(sid, bone, {"kind": "poly", "points": rnd(profile), "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}}, tone, region, material, [o + lift for o in order], role, pen, views, solid)
        self.solid({"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": role, "tone": tone, "profile": rnd(ccw(profile)), "plane": "xy", "from": z0, "to": z1}, region, solid, **flags)
        if solid:
            self.elevation.append((sid, bone, list(profile), z0, z1))
            self.weigh(bone, material, abs(area(profile)) * (z1 - z0), *centroid(profile))

    def prism_v(self, sid, bone, outline, v0, v1, material, region, tone, role="body", pen=None, views=VIEWS, solid=True, lift=0.0, fill=False, **flags):
        """🫓 A part with an outline in the (u, w) plane of its bone, swept along the bone normal."""
        v0, v1 = min(v0, v1), max(v0, v1)
        us, ws = [p[0] for p in outline], [p[1] for p in outline]
        side = box(min(us), max(us), v0, v1)
        order = self.order(bone, side, min(ws))
        self.shape(sid, bone, {"kind": "poly", "points": rnd(outline), "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": v0, "z1": v1}}, tone, region, material, [o + lift for o in order], role, pen, views, solid or fill)
        self.solid({"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": role, "tone": tone, "profile": rnd(ccw([(w, u) for u, w in outline])), "plane": "zx", "from": v0, "to": v1}, region, solid, **flags)
        if solid:
            self.elevation.append((sid, bone, side, min(ws), max(ws)))
            self.weigh(bone, material, abs(area(outline)) * (v1 - v0), centroid(outline)[0], (v0 + v1) / 2)

    def round_w(self, sid, bone, u, v, z0, z1, diameter, material, region, tone, role="detail", pen=None, views=VIEWS, **flags):
        """➖ A round bar across the bone: a circle swept laterally in the drawing, a cylinder in the model."""
        r = diameter / 2
        ring = [(u + r * math.cos(math.radians(a)), v + r * math.sin(math.radians(a))) for a in range(0, 360, 45)]
        order = self.order(bone, ring, z0)
        self.shape(sid, bone, {"kind": "ellipse", "cx": rnd(u), "cy": rnd(v), "rx": r, "ry": r, "solid": {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}}, tone, region, material, order, role, pen, views)
        self.solid({"id": sid, "kind": "revolve", "bone": bone, "material": material, "role": role, "tone": tone, "profile": rnd([[0, 0], [0, r], [z1 - z0, r], [z1 - z0, 0]]), "axis": [0.0, 0.0, 1.0],
                    "origin": rnd([u, v, z0])}, region, True, **flags)
        self.elevation.append((sid, bone, ring, z0, z1))
        self.weigh(bone, material, math.pi * r * r * (z1 - z0), u, v)

    def strokes(self, sid, bone, lines, z0, z1, material, region, tone, pen, views):
        """🖊️ Open strokes in the (u, v) plane of a bone, lying on a lateral face: a surface mark too narrow for an outline."""
        order = self.order(bone, [p for line in lines for p in line], z0)
        d = " ".join("M " + " L ".join(f"{rnd(u)} {rnd(v)}" for u, v in line) for line in lines)
        self.shape(sid, bone, {"kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}}, tone, region, material, [o + 0.5 for o in order], "texture", pen, views, False)

    def hatched(self, sid, bone, outline, v0, v1, material, region, tone, hatch, views):
        """🪵 A slatted board in the (u, w) plane of its bone whose joints are a hatch of the slat pitch: face-on it reads as slats, edge-on as one clean board, because the hatch keeps its pitch on paper."""
        v0, v1 = min(v0, v1), max(v0, v1)
        us, ws = [p[0] for p in outline], [p[1] for p in outline]
        order = self.order(bone, box(min(us), max(us), v0, v1), min(ws))
        self.shape(sid, bone, {"kind": "poly", "points": rnd(outline), "closed": True, "hatch": hatch, "solid": {"kind": "extruded", "sweep": "v", "z0": v0, "z1": v1}}, tone, region, material, order, "body", None, views, True)

    def ref(self, of, member, part="member"):
        """🔗 A structure solid that is a body solid."""
        self.structure.append({"id": f"{'m' if part == 'member' else 'j'}-{of}", "of": of, "member": member, "part": part})

    def node(self, sid, bone, at, radius, member, part, material=ZINC):
        """⚪ A joint or mass marker."""
        self.structure.append({"id": sid, "kind": "ellipsoid", "radii": [radius] * 3, "bone": bone, "material": material, "role": "detail", "tone": 0.4, "transform": {"translation": rnd(list(at))}, "member": member, "part": part})


def pair(zs):
    """👯 The left and the right span of a mirrored pair."""
    return (("l", zs[0], zs[1]), ("r", -zs[1], -zs[0]))


def outer(z0, z1):
    """🌡️ The outer 40 mm of the lateral span of a leg widened for print: the surface that exchanges heat."""
    return (z1 - 0.04, z1) if z0 > 0 else (z0, z0 + 0.04)


def slat_u(i):
    """📏 The span of table slat i (0 at the far edge, 5 over the hinge) along the top bone."""
    x0 = i * (SLAT_W + SLAT_GAP)
    return C_HINGE[0] - x0 - SLAT_W, C_HINGE[0] - x0


def arc_band(cu, cw, r0, r1, a0, a1, n):
    """⭕ A band of a ring in the (u, w) plane."""
    angles = [a0 + (a1 - a0) * i / n for i in range(n + 1)]
    return [(cu + r1 * math.cos(math.radians(a)), cw + r1 * math.sin(math.radians(a))) for a in angles] + [(cu + r0 * math.cos(math.radians(a)), cw + r0 * math.sin(math.radians(a))) for a in reversed(angles)]


CLEAT = [(-0.06, -0.019), (0.50, -0.019), (0.50, -0.005), (0.49, 0.003), (-0.05, 0.003), (-0.06, -0.005)]
RACK = [(0.24, -0.019), (0.47, -0.019), (0.47, 0.030), (0.4335, 0.030), (0.4335, 0.022), (0.4295, 0.0125), (0.42, 0.0085), (0.4105, 0.0125), (0.4065, 0.022), (0.4065, 0.030), (0.26, 0.030), (0.24, 0.010)]
MASS_AT = {}
HATCHES = {den: [{"id": "seat-joints", "title": T("Joints between the seat slats", "Fugen zwischen den Sitzlatten"), "pattern": "lines", "angleDeg": 0, "spacingMm": spacing, "penMm": 0.13}] if spacing else [] for den, spacing in ((50, 1.44), (100, 0.72), (200, None), (500, None))}


def joints(s, radius):
    """🔩 The joints of the three scissors and the mass markers of the nine bodies."""
    for side, sign in (("l", 1), ("r", -1)):
        s.node(f"j-table-x-{side}", "table-legs", (C_X, 0.0, sign * 0.2395), radius, "table-cross", "joint")
        s.node(f"j-table-hinge-{side}", "table-legs", (LC, 0.0, sign * 0.2605), radius, "table-top", "joint")
        for piece in ("chair-a", "chair-b"):
            s.node(f"j-{piece}-x-{side}", f"{piece}-back", (A_X, 0.0, sign * 0.1795), radius, f"{piece}-legs", "joint")
            s.node(f"j-{piece}-hinge-{side}", f"{piece}-legs", (B_TOP_U, 0.0, sign * 0.1585), radius, f"{piece}-seat", "joint")
    for bone, (u, v) in MASS_AT.items():
        s.node(f"mass-{bone}", bone, (u, v, 0.169 if bone.endswith("-legs") and bone != "table-legs" else 0.0), radius, bone, "mass", WOOD)


def table_50(s):
    """🔍 The table at 1:50: six slats, two cleats, the notched rack, two leg frames with rails and dowel, four bolts and the traces of its use."""
    for i in range(6):
        u0, u1 = slat_u(i)
        outline = [(u0, -0.30), (u1, -0.30), (u1, 0.30), (u0, 0.30)]
        if i == 0:
            outline = [(u0, -0.30), (u1, -0.30), (u1, 0.262), (u1 - 0.048, 0.30), (u0, 0.30)]
        s.prism_v(f"table-slat-{i}", "table-top", outline, -0.034 if i != 3 else -0.032, -0.019, FRESH if i == 3 else WOOD, "table-top", 0.82 if i == 3 else 0.62)
        s.ref(f"table-slat-{i}", "table-top")
    for side, z0, z1 in pair(ZCLEAT):
        s.prism_w(f"table-cleat-{side}", "table-top", CLEAT, z0, z1, WOOD, "table-top", 0.58)
        s.ref(f"table-cleat-{side}", "table-top")
    s.prism_w("table-rack", "table-top", RACK, -0.02, 0.02, WOOD, "table-top", 0.56)
    s.ref("table-rack", "table-top")
    for side, z0, z1 in pair(ZC):
        s.prism_w(f"table-leg-c-{side}", "table-legs", leg(0.0, LC, H_LEG, ANG_C), z0, z1, WOOD, "table-frame", 0.6)
        s.ref(f"table-leg-c-{side}", "table-legs")
    for side, z0, z1 in pair(ZD):
        s.prism_w(f"table-leg-d-{side}", "table-cross", leg(-D_FOOT_U, D_TOP_U, H_LEG, ANG_D), z0, z1, WOOD, "table-frame", 0.64)
        s.ref(f"table-leg-d-{side}", "table-cross")
    s.prism_v("table-rail-c", "table-legs", box(0.10, 0.135, -0.26, 0.26), 0.0175, 0.0375, WOOD, "table-frame", 0.6)
    s.ref("table-rail-c", "table-legs")
    s.prism_v("table-rail-d", "table-cross", box(-D_FOOT_U + 0.09, -D_FOOT_U + 0.125, -0.219, 0.219), -0.010, 0.010, WOOD, "table-frame", 0.64)
    s.ref("table-rail-d", "table-cross")
    s.round_w("table-dowel", "table-cross", D_TOP_U, 0.0, -0.219, 0.219, 0.025, WOOD, "table-frame", 0.66, role="body")
    s.ref("table-dowel", "table-cross")
    for side, sign in (("l", 1), ("r", -1)):
        a, b = sorted((sign * 0.215, sign * 0.266))
        s.round_w(f"table-bolt-x-{side}", "table-legs", C_X, 0.0, a, b, 0.010, ZINC, "table-frame", 0.3)
        a, b = sorted((sign * 0.236, sign * 0.295))
        s.round_w(f"table-bolt-hinge-{side}", "table-legs", LC, 0.0, a, b, 0.010, ZINC, "table-frame", 0.3)
        a, b = sorted((sign * 0.260, sign * 0.261))
        s.strokes(f"table-rust-{side}", "table-legs", [[(C_X - 0.018, 0.0), (C_X - 0.045, 0.001), (C_X - 0.070, -0.001)], [(C_X - 0.088, -0.001), (C_X - 0.112, 0.001), (C_X - 0.130, 0.0)]], a, b, ZINC, "table-frame", 0.42, 0.13,
                  ("elevation",))
    s.prism_v("table-ring-mark", "table-top", arc_band(0.20, 0.09, 0.052, 0.060, 20, 330, 14), -0.035, -0.034, WOOD, "table-top", 0.44, role="texture", pen=0.13, views=("front", "plan"), solid=False, lift=0.5)
    for n, (i, w0, length, side) in enumerate(((1, 0.30, 0.11, -1), (4, -0.30, 0.15, 1), (5, 0.30, 0.08, -1))):
        u0, u1 = slat_u(i)
        um = u0 + (0.35 + 0.1 * n) * SLAT_W
        s.prism_v(f"table-check-{n}", "table-top", [(um - 0.002, w0), (um + 0.002, w0), (um + 0.004, w0 + side * 0.6 * length), (um + 0.001, w0 + side * length)], -0.035, -0.034, WOOD, "table-top", 0.25, role="texture", pen=0.13,
                  views=("front", "plan"), solid=False, lift=0.5)


def chair_50(s, piece):
    """🔍 A chair at 1:50: two stiles with two back slats and the front rail, the rear legs with their rail, the seat of five slats on two rails, six bolts and pins."""
    m, back, legs, seat = MIRROR[piece], f"{piece}-back", f"{piece}-legs", f"{piece}-seat"
    for side, z0, z1 in pair(ZA):
        s.prism_w(f"{piece}-stile-{side}", back, flip(leg(0.0, LA, H_LEG, ANG_A), m), z0, z1, WOOD, piece, 0.6)
        s.ref(f"{piece}-stile-{side}", back)
    for n, (u0, u1) in enumerate(((LA - 0.055, LA - 0.010), (LA - 0.115, LA - 0.070))):
        fresh = piece == "chair-b" and n == 0
        s.prism_v(f"{piece}-back-slat-{n}", back, box(u0, u1, -0.180, 0.180), -0.006, 0.006, FRESH if fresh else WOOD, piece, 0.82 if fresh else 0.64)
        s.ref(f"{piece}-back-slat-{n}", back)
    s.prism_v(f"{piece}-front-rail", back, box(0.09, 0.125, -0.20, 0.20), -0.0325 * m, -0.0175 * m, WOOD, piece, 0.6)
    s.ref(f"{piece}-front-rail", back)
    for side, z0, z1 in pair(ZB):
        s.prism_w(f"{piece}-leg-{side}", legs, flip(leg(-B_FOOT_U, B_TOP_U, H_B, ANG_B), m), z0, z1, WOOD, piece, 0.64)
        s.ref(f"{piece}-leg-{side}", legs)
    s.prism_v(f"{piece}-rear-rail", legs, box(-B_FOOT_U + 0.09, -B_FOOT_U + 0.118, -0.159, 0.159), -0.010, 0.010, WOOD, piece, 0.64)
    s.ref(f"{piece}-rear-rail", legs)
    rail = [(-0.040, -0.012), (0.305, -0.012), (0.312, -0.004), (0.312, 0.012), (-0.034, 0.012), (-0.040, 0.004)]
    for side, z0, z1 in pair(ZRAIL):
        s.prism_w(f"{piece}-seat-rail-{side}", seat, flip(rail, m), z0, z1, WOOD, piece, 0.58)
        s.ref(f"{piece}-seat-rail-{side}", seat)
    for j in range(5):
        u0 = SEAT_FRONT + j * SEAT_PITCH
        s.prism_v(f"{piece}-seat-slat-{j}", seat, box(u0, u0 + SEAT_SLAT, -Z_SEAT, Z_SEAT), -0.024 * m, -0.012 * m, WOOD, piece, 0.62, views=("elevation", "plan"))
        s.ref(f"{piece}-seat-slat-{j}", seat)
    s.hatched(f"{piece}-seat-deck", seat, box(SEAT_FRONT, SEAT_FRONT + 4 * SEAT_PITCH + SEAT_SLAT, -Z_SEAT, Z_SEAT), -0.024 * m, -0.012 * m, WOOD, piece, 0.62, "seat-joints", ("front",))
    for side, sign in (("l", 1), ("r", -1)):
        a, b = sorted((sign * 0.155, sign * 0.206))
        s.round_w(f"{piece}-bolt-x-{side}", back, A_X, 0.0, a, b, 0.010, ZINC, piece, 0.3)
        a, b = sorted((sign * 0.130, sign * 0.179))
        s.round_w(f"{piece}-bolt-hinge-{side}", legs, B_TOP_U, 0.0, a, b, 0.010, ZINC, piece, 0.3)
        a, b = sorted((sign * 0.150, sign * 0.192))
        s.round_w(f"{piece}-pin-{side}", seat, L_HP, 0.0, a, b, 0.008, ZINC, piece, 0.3)
        a, b = sorted((sign * 0.200, sign * 0.201))
        s.strokes(f"{piece}-rust-{side}", back, [flip([(A_X - 0.018, 0.0), (A_X - 0.040, 0.001), (A_X - 0.062, -0.001)], m), flip([(A_X - 0.080, -0.001), (A_X - 0.100, 0.001), (A_X - 0.120, 0.0)], m)], a, b, ZINC, piece, 0.42, 0.13,
                  ("elevation",))
    if piece == "chair-a":
        u0 = SEAT_FRONT + 2 * SEAT_PITCH
        s.prism_v("chair-a-check", seat, [(u0 + 0.030, -Z_SEAT), (u0 + 0.034, -Z_SEAT), (u0 + 0.037, -0.05), (u0 + 0.032, 0.02)], -0.025 * m, -0.024 * m, WOOD, piece, 0.25, role="texture", pen=0.13, views=("plan",),
                  solid=False, lift=0.5)


def scale_50():
    """🔍 1:50, smallest feature 7.5 mm: every board, rail, bolt and pin of the three pieces."""
    s = Scale(50, 0.2)
    chair_50(s, "chair-b")
    chair_50(s, "chair-a")
    table_50(s)
    joints(s, 0.012)
    return s


def table_100(s):
    """🔎 The table at 1:100: the top one slab with its joints drawn, cleats, a plain rack, the leg frames with rails and dowel."""
    s.prism_v("table-slab", "table-top", [(-0.08, -0.30), (0.52, -0.30), (0.52, 0.27), (0.48, 0.30), (-0.08, 0.30)], -0.034, -0.019, WOOD, "table-top", 0.62)
    s.ref("table-slab", "table-top")
    for i in range(1, 6):
        u0, u1 = slat_u(i)
        s.prism_v(f"table-joint-{i}", "table-top", box(u1, u1 + SLAT_GAP, -0.30, 0.30), -0.035, -0.034, WOOD, "table-top", 0.3, role="detail", pen=0.13, views=("front", "plan"), solid=False, lift=0.5)
    u0, u1 = slat_u(3)
    s.prism_v("table-fresh-slat", "table-top", box(u0, u1, -0.30, 0.30), -0.035, -0.034, FRESH, "table-top", 0.82, role="detail", pen=0.2, views=("front", "plan"), solid=False, lift=0.4, fill=True)
    for side, z0, z1 in pair(ZCLEAT):
        s.prism_w(f"table-cleat-{side}", "table-top", box(-0.06, 0.50, -0.019, 0.003), z0, z1, WOOD, "table-top", 0.58)
        s.ref(f"table-cleat-{side}", "table-top")
    s.prism_w("table-rack", "table-top", box(0.24, 0.40, -0.019, 0.030), -0.02, 0.02, WOOD, "table-top", 0.56)
    s.ref("table-rack", "table-top")
    for side, z0, z1 in pair(ZC):
        s.prism_w(f"table-leg-c-{side}", "table-legs", leg(0.0, LC, H_LEG, ANG_C), z0, z1, WOOD, "table-frame", 0.6)
        s.ref(f"table-leg-c-{side}", "table-legs")
    for side, z0, z1 in pair(ZD):
        s.prism_w(f"table-leg-d-{side}", "table-cross", leg(-D_FOOT_U, D_TOP_U, H_LEG, ANG_D), z0, z1, WOOD, "table-frame", 0.64)
        s.ref(f"table-leg-d-{side}", "table-cross")
    s.prism_v("table-rail-c", "table-legs", box(0.10, 0.135, -0.26, 0.26), 0.0175, 0.0375, WOOD, "table-frame", 0.6)
    s.ref("table-rail-c", "table-legs")
    s.prism_v("table-rail-d", "table-cross", box(-D_FOOT_U + 0.09, -D_FOOT_U + 0.125, -0.219, 0.219), -0.010, 0.010, WOOD, "table-frame", 0.64)
    s.ref("table-rail-d", "table-cross")
    s.round_w("table-dowel", "table-cross", D_TOP_U, 0.0, -0.219, 0.219, 0.025, WOOD, "table-frame", 0.66, role="body")
    s.ref("table-dowel", "table-cross")


def chair_100(s, piece):
    """🔎 A chair at 1:100: stiles, one back panel of 15 mm, the front rail, the rear legs with their rail, the seat as one slab with its joints drawn."""
    m, back, legs, seat = MIRROR[piece], f"{piece}-back", f"{piece}-legs", f"{piece}-seat"
    for side, z0, z1 in pair(ZA):
        s.prism_w(f"{piece}-stile-{side}", back, flip(leg(0.0, LA, H_LEG, ANG_A), m), z0, z1, WOOD, piece, 0.6)
        s.ref(f"{piece}-stile-{side}", back)
    s.prism_v(f"{piece}-back-panel", back, box(LA - 0.115, LA - 0.010, -0.180, 0.180), -0.0075, 0.0075, WOOD, piece, 0.64)
    s.ref(f"{piece}-back-panel", back)
    s.prism_v(f"{piece}-back-joint", back, box(LA - 0.070, LA - 0.055, -0.180, 0.180), -0.0085 * m, -0.0075 * m, WOOD, piece, 0.3, role="detail", pen=0.13, views=("front", "plan"), solid=False, lift=0.5)
    s.prism_v(f"{piece}-front-rail", back, box(0.09, 0.125, -0.20, 0.20), -0.0325 * m, -0.0175 * m, WOOD, piece, 0.6)
    s.ref(f"{piece}-front-rail", back)
    for side, z0, z1 in pair(ZB):
        s.prism_w(f"{piece}-leg-{side}", legs, flip(leg(-B_FOOT_U, B_TOP_U, H_B, ANG_B), m), z0, z1, WOOD, piece, 0.64)
        s.ref(f"{piece}-leg-{side}", legs)
    s.prism_v(f"{piece}-rear-rail", legs, box(-B_FOOT_U + 0.09, -B_FOOT_U + 0.118, -0.159, 0.159), -0.010, 0.010, WOOD, piece, 0.64)
    s.ref(f"{piece}-rear-rail", legs)
    s.prism_v(f"{piece}-seat-slab", seat, box(SEAT_FRONT, 0.315, -Z_SEAT, Z_SEAT), -0.024 * m, 0.012 * m, WOOD, piece, 0.62, views=("elevation", "plan"))
    s.ref(f"{piece}-seat-slab", seat)
    s.hatched(f"{piece}-seat-deck", seat, box(SEAT_FRONT, 0.315, -Z_SEAT, Z_SEAT), -0.024 * m, 0.012 * m, WOOD, piece, 0.62, "seat-joints", ("front",))
    for j in range(1, 5):
        u0 = SEAT_FRONT + j * SEAT_PITCH
        s.prism_v(f"{piece}-seat-joint-{j}", seat, box(u0 - 0.010, u0, -Z_SEAT, Z_SEAT), -0.025 * m, -0.024 * m, WOOD, piece, 0.3, role="detail", pen=0.13, views=("plan",), solid=False, lift=0.5)


def scale_100():
    """🔎 1:100, smallest feature 15 mm: slats merged into slabs with drawn joints, no bolts, pins or surface marks."""
    s = Scale(100, 0.2)
    chair_100(s, "chair-b")
    chair_100(s, "chair-a")
    table_100(s)
    joints(s, 0.016)
    return s


def table_200(s):
    """🔭 The table at 1:200: top and cleats one slab of 37 mm, the legs at their true section with feet cut level, rails and dowel of 30 mm."""
    s.prism_v("table-slab", "table-top", box(-0.08, 0.52, -0.30, 0.30), -0.034, 0.003, WOOD, "table-top", 0.62)
    s.ref("table-slab", "table-top")
    for side, z0, z1 in pair(ZC):
        s.prism_w(f"table-leg-c-{side}", "table-legs", leg(0.0, LC, H_LEG, ANG_C), z0, z1, WOOD, "table-frame", 0.6)
        s.ref(f"table-leg-c-{side}", "table-legs")
    for side, z0, z1 in pair(ZD):
        s.prism_w(f"table-leg-d-{side}", "table-cross", leg(-D_FOOT_U, D_TOP_U, H_LEG, ANG_D), z0, z1, WOOD, "table-frame", 0.64)
        s.ref(f"table-leg-d-{side}", "table-cross")
    s.prism_v("table-rail-c", "table-legs", box(0.10, 0.135, -0.26, 0.26), 0.0175, 0.0475, WOOD, "table-frame", 0.6)
    s.ref("table-rail-c", "table-legs")
    s.prism_v("table-rail-d", "table-cross", box(-D_FOOT_U + 0.09, -D_FOOT_U + 0.125, -0.219, 0.219), -0.015, 0.015, WOOD, "table-frame", 0.64)
    s.ref("table-rail-d", "table-cross")
    s.round_w("table-dowel", "table-cross", D_TOP_U, 0.0, -0.219, 0.219, 0.030, WOOD, "table-frame", 0.66, role="body")
    s.ref("table-dowel", "table-cross")


def chair_200(s, piece):
    """🔭 A chair at 1:200: stiles and rear legs at their true section, back panel and rails of 30 mm, the seat one slab of 36 mm."""
    m, back, legs, seat = MIRROR[piece], f"{piece}-back", f"{piece}-legs", f"{piece}-seat"
    for side, z0, z1 in pair(ZA):
        s.prism_w(f"{piece}-stile-{side}", back, flip(leg(0.0, LA, H_LEG, ANG_A), m), z0, z1, WOOD, piece, 0.6)
        s.ref(f"{piece}-stile-{side}", back)
    s.prism_v(f"{piece}-back-panel", back, box(LA - 0.115, LA - 0.010, -0.180, 0.180), -0.015, 0.015, WOOD, piece, 0.64)
    s.ref(f"{piece}-back-panel", back)
    s.prism_v(f"{piece}-front-rail", back, box(0.09, 0.125, -0.20, 0.20), -0.0475 * m, -0.0175 * m, WOOD, piece, 0.6)
    s.ref(f"{piece}-front-rail", back)
    for side, z0, z1 in pair(ZB):
        s.prism_w(f"{piece}-leg-{side}", legs, flip(leg(-B_FOOT_U, B_TOP_U, H_B, ANG_B), m), z0, z1, WOOD, piece, 0.64)
        s.ref(f"{piece}-leg-{side}", legs)
    s.prism_v(f"{piece}-rear-rail", legs, box(-B_FOOT_U + 0.09, -B_FOOT_U + 0.125, -0.159, 0.159), -0.015, 0.015, WOOD, piece, 0.64)
    s.ref(f"{piece}-rear-rail", legs)
    s.prism_v(f"{piece}-seat-slab", seat, box(SEAT_FRONT, 0.315, -Z_SEAT, Z_SEAT), -0.024 * m, 0.012 * m, WOOD, piece, 0.62)
    s.ref(f"{piece}-seat-slab", seat)


def scale_200():
    """🔭 1:200, smallest feature 30 mm: slabs, panels and rails of at least 30 mm, the legs slender at their true 20 x 35 mm."""
    s = Scale(200, 0.2)
    chair_200(s, "chair-b")
    chair_200(s, "chair-a")
    table_200(s)
    joints(s, 0.02)
    return s


def scale_500():
    """🛰️ 1:500, smallest feature 75 mm: every piece its top or seat as a slab on four widened legs with feet cut level, the chairs with their backrest board, open between the legs."""
    s = Scale(500, 0.25)
    for piece in ("chair-b", "chair-a"):
        m, back, legs, seat = MIRROR[piece], f"{piece}-back", f"{piece}-legs", f"{piece}-seat"
        for side, z0, z1 in pair((0.125, 0.20)):
            s.prism_w(f"{piece}-stile-{side}", back, flip(bar(0.0, LA + H_LEG, 0.02, H_LEG, ANG_A), m), z0, z1, WOOD, piece, 0.6, surface=outer(z0, z1))
            s.ref(f"{piece}-stile-{side}", back)
            s.prism_w(f"{piece}-leg-{side}", legs, flip(bar(-B_FOOT_U, B_TOP_U + H_B, 0.02, H_B, ANG_B), m), z0, z1, WOOD, piece, 0.64, surface=outer(z0, z1))
            s.ref(f"{piece}-leg-{side}", legs)
        s.prism_v(f"{piece}-back-panel", back, box(LA - 0.115, LA + H_LEG, -0.20, 0.20), -0.02, 0.02, WOOD, piece, 0.64)
        s.ref(f"{piece}-back-panel", back)
        s.prism_v(f"{piece}-seat-slab", seat, box(SEAT_FRONT, 0.315, -Z_SEAT, Z_SEAT), -0.028 * m, 0.016 * m, WOOD, piece, 0.62)
        s.ref(f"{piece}-seat-slab", seat)
    s.prism_v("table-slab", "table-top", box(-0.08, 0.52, -0.30, 0.30), -0.040, 0.005, WOOD, "table-top", 0.62)
    s.ref("table-slab", "table-top")
    for side, z0, z1 in pair((0.215, 0.29)):
        s.prism_w(f"table-leg-c-{side}", "table-legs", bar(0.0, LC + H_LEG, 0.02, H_LEG, ANG_C), z0, z1, WOOD, "table-frame", 0.6, surface=outer(z0, z1))
        s.ref(f"table-leg-c-{side}", "table-legs")
        s.prism_w(f"table-leg-d-{side}", "table-cross", bar(-D_FOOT_U, D_TOP_U + H_LEG, 0.02, H_LEG, ANG_D), z0, z1, WOOD, "table-frame", 0.64, surface=outer(z0, z1))
        s.ref(f"table-leg-d-{side}", "table-cross")
    joints(s, 0.04)
    return s


def polygons(s, fr, piece):
    """🗺️ The parts of a piece as world polygons of the side elevation with their lateral spans."""
    return [(sid, bone, [world(fr, bone, p) for p in points], z0, z1) for sid, bone, points, z0, z1 in s.elevation if BONE_PIECE[bone] == piece]


def push(moving, fixed):
    """🧱 The shift ahead that brings the moving parts into contact with the fixed ones, and the touching point."""
    best = (-1e9, None, None)
    for _, bone, a, a0, a1 in moving:
        for _, _, b, b0, b1 in fixed:
            if a1 <= b0 or b1 <= a0:
                continue
            for point, ring, sign in [(p, b, 1) for p in a] + [(p, a, -1) for p in b]:
                for q0, q1 in zip(ring, ring[1:] + ring[:1]):
                    if min(q0[1], q1[1]) <= point[1] <= max(q0[1], q1[1]) and abs(q1[1] - q0[1]) > 1e-12:
                        x = q0[0] + (q1[0] - q0[0]) * (point[1] - q0[1]) / (q1[1] - q0[1])
                        need = sign * (x - point[0])
                        if need > best[0]:
                            best = (need, bone if sign > 0 else None, point if sign > 0 else (x, point[1]))
    return best


def stored_config(s):
    """🧺 The stored stack: chair B against the wall at 9 degrees, chair A on it at 10.5, the table on both at 12, each standing on its feet and touching the piece behind it near its top."""
    config, contacts, fixed = {}, {}, []
    for piece, lean in (("chair-b", 99.0), ("chair-a", 100.5), ("table", 102.0)):
        state = table_state(lean, 0.0, (MAIN[piece], (0.0, 0.0), (0.0, 0.0))) if piece == "table" else chair_state(piece, lean, 0.0, (MAIN[piece], (0.0, 0.0), (0.0, 0.0)))
        trial = {**{p: table_state(90.0, 0.0, ("table-legs", (0.0, 0.0), (9.0, 9.0))) if p == "table" else chair_state(p, 90.0, 0.0, (MAIN[p], (0.0, 0.0), (9.0, 9.0))) for p in PIECES}, **config, piece: state}
        parts = polygons(s, frames_of(trial), piece)
        low = min((p[1], p[0], bone, sid, z0, z1) for sid, bone, pts, z0, z1 in parts for p in pts)
        parts = [(sid, bone, [(p[0], p[1] - low[0]) for p in pts], z0, z1) for sid, bone, pts, z0, z1 in parts]
        if fixed:
            shift, bone, point = push(parts, fixed)
            shift += 0.0005
        else:
            left = min((p[0], p[1], bone) for _, bone, pts, _, _ in parts for p in pts)
            shift, bone, point = -left[0], left[2], (left[0], left[1])
        state["at"] = (MAIN[piece], (0.0, 0.0), (shift, -low[0]))
        config[piece] = state
        fr = frames_of({**trial, piece: state})
        touch = (point[0] + shift, point[1])
        lean_bone = bone or MAIN[piece]
        contacts[piece] = {"floor": (low[2], local(fr, low[2], (low[1] + shift, 0.0)), (abs(low[4]) + abs(low[5])) / 2), "lean": (lean_bone, local(fr, lean_bone, touch))}
        fixed += polygons(s, fr, piece)
    return config, contacts


def offsets_of(config, rest):
    """🎚️ The bone offsets that turn the rest configuration into another one."""
    fr, fr0, out = frames_of(config), frames_of(rest), {}
    for piece in PIECES:
        main = MAIN[piece]
        dx, dy = fr[main][0][0] - fr0[main][0][0], fr[main][0][1] - fr0[main][0][1]
        if abs(dy) > 1e-6:
            out[f"{piece}-lift"] = {"dy": rnd(dy)}
        if abs(dx) > 1e-6:
            out[f"{piece}-slide"] = {"dx": rnd(dx)}
        turn = config[piece]["angle"] - rest[piece]["angle"]
        if abs(turn) > 1e-6:
            out[main] = {"angleDeg": rnd(turn, 4)}
        for bone, _, _ in CHILDREN[piece]:
            turn = config[piece]["rel"][bone] - rest[piece]["rel"][bone]
            if abs(turn) > 1e-6:
                out[bone] = {"angleDeg": rnd(turn, 4)}
    return out


PLACE = {"table": 1.35, "chair-a": 1.20, "chair-b": 2.00}


def placed(piece, f, lift=0.0):
    """📍 A piece at its place on the balcony, opened by a fraction and lifted by the hands."""
    if piece == "table":
        return table_state(ANG_C, f, ("table-legs", (0.0, 0.0), (PLACE[piece], lift)))
    return chair_state(piece, ANG_A if MIRROR[piece] > 0 else 180.0 - ANG_A, f, (MAIN[piece], (0.0, 0.0), (PLACE[piece], lift)))


def anchors_of(rest, contacts):
    """📍 The anchors: floor and leaning contacts of the stored stack, the twelve feet set up, the grips of the hands and the load points."""
    out = []

    def contact(aid, bone, at, z, normal, en, de):
        out.append({"id": aid, "bone": bone, "x": rnd(at[0]), "y": rnd(at[1]), "z": z, "kind": "contact", "title": T(en, de), "support": "contact", "normalDeg": normal, "footprintLengthM": 0.02, "footprintWidthM": 0.02,
                    "frictionCoefficient": 0.5})

    names = {"table": ("table", "Tisch"), "chair-a": ("chair A", "Stuhl A"), "chair-b": ("chair B", "Stuhl B")}
    for piece in PIECES:
        en, de = names[piece]
        bone, at, z = contacts[piece]["floor"]
        lean_bone, lean_at = contacts[piece]["lean"]
        behind = {"chair-b": ("the wall", "an der Wand"), "chair-a": ("chair B", "an Stuhl B"), "table": ("chair A", "an Stuhl A")}[piece]
        for side, sign, sen, sde in (("l", 1, "left", "links"), ("r", -1, "right", "rechts")):
            contact(f"{piece}-floor-{side}", bone, at, rnd(sign * z), 90, f"Stored: {sen} foot of the folded {en} on the floor", f"Gelagert: Fuß {sde} des geklappten {de}s auf dem Boden" if piece == "table" else f"Gelagert: Fuß {sde} von {de} auf dem Boden")
            contact(f"{piece}-lean-{side}", lean_bone, lean_at, sign * 0.15, 0, f"Stored: the folded {en} leans against {behind[0]} ({sen})", f"Gelagert: {de} lehnt geklappt {behind[1]} ({sde})")
        if piece == "table":
            contact("table-foot-hinged-l", "table-legs", (0.0, 0.0), 0.25, 90, "Set up: left foot of the hinged leg frame", "Aufgestellt: linker Fuß des angeschlagenen Beinrahmens")
            contact("table-foot-hinged-r", "table-legs", (0.0, 0.0), -0.25, 90, "Set up: right foot of the hinged leg frame", "Aufgestellt: rechter Fuß des angeschlagenen Beinrahmens")
            contact("table-foot-cross-l", "table-cross", (-D_FOOT_U, 0.0), 0.229, 90, "Set up: left foot of the locking leg frame", "Aufgestellt: linker Fuß des einrastenden Beinrahmens")
            contact("table-foot-cross-r", "table-cross", (-D_FOOT_U, 0.0), -0.229, 90, "Set up: right foot of the locking leg frame", "Aufgestellt: rechter Fuß des einrastenden Beinrahmens")
            out.append({"id": "table-grip-low", "bone": "table-legs", "x": 0.62, "y": 0.0, "z": 0.25, "kind": "support", "title": T("Carrying hand on the left leg of the folded table", "Tragende Hand am linken Bein des geklappten Tischs"), "support": "pin"})
            out.append({"id": "table-grip-high", "bone": "table-legs", "x": 0.25, "y": 0.0, "z": -0.25, "kind": "support", "title": T("Steadying hand on the right leg of the folded table", "Führende Hand am rechten Bein des geklappten Tischs"),
                        "support": "roller", "normalDeg": 90})
            out.append({"id": "table-load", "bone": "table-top", "x": 0.22, "y": -0.034, "z": 0.0, "kind": "load", "title": T("Middle of the table top", "Mitte der Tischplatte")})
        else:
            m = MIRROR[piece]
            for side, sign, sen, sde in (("l", 1, "left", "linker"), ("r", -1, "right", "rechter")):
                contact(f"{piece}-foot-front-{side}", f"{piece}-back", (0.0, 0.0), sign * 0.19, 90, f"Set up: {sen} front foot of {en}", f"Aufgestellt: {sde} Vorderfuß von {de}")
                contact(f"{piece}-foot-rear-{side}", f"{piece}-legs", (-B_FOOT_U, 0.0), sign * 0.169, 90, f"Set up: {sen} rear foot of {en}", f"Aufgestellt: {sde} Hinterfuß von {de}")
            out.append({"id": f"{piece}-grip", "bone": f"{piece}-back", "x": rnd(LA - 0.0325), "y": 0.0, "z": 0.0, "kind": "support", "title": T(f"Hand on the top back slat of {en}", f"Hand an der oberen Lehnenlatte von {de}"), "support": "pin"})
            out.append({"id": f"{piece}-steady", "bone": f"{piece}-back", "x": 0.25, "y": 0.0, "z": -0.19, "kind": "support", "title": T(f"Second hand on the right stile of {en}", f"Zweite Hand am rechten Holm von {de}"), "support": "roller",
                        "normalDeg": 90})
            out.append({"id": f"{piece}-seat-load", "bone": f"{piece}-seat", "x": 0.15, "y": rnd(-0.024 * m), "z": 0.0, "kind": "load", "title": T(f"Seat of {en}", f"Sitz von {de}")})
            out.append({"id": f"{piece}-back-load", "bone": f"{piece}-back", "x": rnd(LA - 0.0625), "y": rnd(-0.006 * m), "z": 0.0, "kind": "load", "title": T(f"Backrest of {en}", f"Lehne von {de}")})
    return out


def binding(**over):
    """🌡️ The thermal state of a pose: every region exposed, with the stated differences."""
    regions = {rid: {"exposedFraction": 1.0, "sunlitFraction": 0.0} for rid in AREA}
    for rid, change in over.items():
        regions[rid.replace("_", "-")] = {**regions[rid.replace("_", "-")], **change}
    return {"regions": regions, "emitters": {}}


def load(lid, anchor, fy, en, de, kind="occupant", fx=0.0, reference="en-581-2"):
    """🏋️ A load at an anchor."""
    return {"id": lid, "kind": kind, "title": T(en, de), "anchor": anchor, "fxN": rnd(fx, 3), "fyN": rnd(fy, 3), "source": "authored-estimate", "reference": reference}


def groups():
    """🤝 The anchor ids by piece and state."""
    stored = {p: [f"{p}-floor-l", f"{p}-floor-r", f"{p}-lean-l", f"{p}-lean-r"] for p in PIECES}
    grips = {"table": ["table-grip-low", "table-grip-high"], "chair-a": ["chair-a-grip", "chair-a-steady"], "chair-b": ["chair-b-grip", "chair-b-steady"]}
    feet = {"table": ["table-foot-hinged-l", "table-foot-hinged-r", "table-foot-cross-l", "table-foot-cross-r"]}
    for p in ("chair-a", "chair-b"):
        feet[p] = [f"{p}-foot-front-l", f"{p}-foot-front-r", f"{p}-foot-rear-l", f"{p}-foot-rear-r"]
    return stored, grips, feet


def poses_of(rest):
    """🧍 The poses: stored, the table carried, the pieces opened one after the other, set up and in use."""
    stored, grips, feet = groups()
    depot = {"exposedFraction": 0.75, "sunlitFraction": 0.0, "contact": {"fraction": 0.01, "tempC": 17.0}}
    hand = {"exposedFraction": 1.0, "sunlitFraction": 0.0, "contact": {"fraction": 0.02, "tempC": 32.0}}
    sun = {"exposedFraction": 1.0, "sunlitFraction": 0.45}
    carried = {**rest, "table": table_state(25.0, 0.0, ("table-legs", (0.45, 0.0), (0.95, 0.82)))}
    table_up = {**rest, "table": placed("table", 1.0)}
    a_up = {**table_up, "chair-a": placed("chair-a", 1.0)}
    up = {**a_up, "chair-b": placed("chair-b", 1.0)}

    def pose(pid, en, de, den, dde, config, contacts, thermal, loads=(), key=False):
        out = {"id": pid, "title": T(en, de), "description": T(den, dde)}
        if key:
            out["key"] = True
        return {**out, "bones": offsets_of(config, rest), "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": list(loads)}

    sit = 0.8 * 75 * G
    loads = [
        load("occupant-a", "chair-a-seat-load", -sit, "Person of 75 kg on chair A, four fifths of the weight on the seat", "Person von 75 kg auf Stuhl A, vier Fünftel des Gewichts auf dem Sitz"),
        load("occupant-a-back", "chair-a-back-load", 0.0, "The person on chair A leans back with 60 N", "Die Person auf Stuhl A lehnt sich mit 60 N an", fx=-60.0),
        load("occupant-b", "chair-b-seat-load", -sit, "Person of 75 kg on chair B, four fifths of the weight on the seat", "Person von 75 kg auf Stuhl B, vier Fünftel des Gewichts auf dem Sitz"),
        load("occupant-b-back", "chair-b-back-load", 0.0, "The person on chair B leans back with 60 N", "Die Person auf Stuhl B lehnt sich mit 60 N an", fx=60.0),
        load("tableware", "table-load", -8.0 * G, "Breakfast for two on the table: crockery, pot and forearms, 8 kg", "Frühstück für zwei auf dem Tisch: Geschirr, Kanne und Unterarme, 8 kg", kind="live", reference="semio-used-balcony"),
    ]
    return [
        pose("stored", "Stored: folded and leaned against the wall", "Gelagert: geklappt an die Wand gelehnt",
             "In the reuse depot the three folded pieces lean in one stack against the wall: chair B at 9 degrees, chair A on it, the table with its slats towards the chairs on top, each standing on its own feet.",
             "Im Gebrauchtwarenlager lehnen die drei geklappten Teile als ein Stapel an der Wand: Stuhl B mit 9 Grad, darauf Stuhl A, obenauf der Tisch mit den Latten zu den Stühlen, jedes Teil auf seinen eigenen Füßen.",
             rest, stored["chair-b"] + stored["chair-a"] + stored["table"], binding(table_top=depot, table_frame=depot, chair_a=depot, chair_b=depot)),
        pose("carried", "Table carried by one person", "Tisch von einer Person getragen",
             "The folded table (6.9 kg) is taken off the stack and carried at the hip, slats up and the hinge end ahead at 25 degrees, one hand on each leg; the two chairs stay leaning against the wall.",
             "Der geklappte Tisch (6,9 kg) wird vom Stapel genommen und an der Hüfte getragen, Latten nach oben und das Scharnierende mit 25 Grad voraus, je eine Hand an einem Bein; die beiden Stühle bleiben an der Wand gelehnt.",
             carried, stored["chair-b"] + stored["chair-a"] + grips["table"], binding(table_top=hand, table_frame=hand, chair_a=depot, chair_b=depot)),
        pose("table-opening-key", "Table opening (key)", "Tisch öffnet sich (Schlüssel)", "Held 0.14 m above its place, the scissor four fifths open and the top swinging up on its hinge.",
             "0,14 m über seinem Platz gehalten, die Schere zu vier Fünfteln offen, die Platte schwenkt an ihrem Scharnier hoch.", {**rest, "table": placed("table", 0.8, 0.14)},
             stored["chair-b"] + stored["chair-a"] + grips["table"], binding(table_top=hand, table_frame=hand, chair_a=depot, chair_b=depot), key=True),
        pose("table-set-key", "Table set up, chairs still stored (key)", "Tisch aufgestellt, Stühle noch gelagert (Schlüssel)", "The table stands on its four feet, the dowel of the locking frame sits in the notch of the rack.",
             "Der Tisch steht auf seinen vier Füßen, der Rundstab des einrastenden Rahmens sitzt in der Kerbe der Rastleiste.", table_up, stored["chair-b"] + stored["chair-a"] + feet["table"],
             binding(chair_a=depot, chair_b=depot), key=True),
        pose("chair-a-lifted-key", "Chair A lifted off the stack (key)", "Stuhl A vom Stapel gehoben (Schlüssel)", "Chair A, still folded, is lifted 0.2 m off the floor and carried half way to its place, tipped to 15 degrees from the vertical, clear of chair B and of the table.",
             "Stuhl A wird, noch geklappt, 0,2 m vom Boden gehoben und den halben Weg an seinen Platz getragen, auf 15 Grad aus der Senkrechten gekippt, frei von Stuhl B und vom Tisch.",
             {**table_up, "chair-a": chair_state("chair-a", 105.0, 0.0, ("chair-a-back", (0.0, 0.0), (0.85, 0.20)))}, stored["chair-b"] + feet["table"] + grips["chair-a"], binding(chair_a=hand, chair_b=depot), key=True),
        pose("chair-a-opening-key", "Chair A opening (key)", "Stuhl A öffnet sich (Schlüssel)", "Chair A is held 0.16 m above its place, the rear legs swung out four fifths and the seat pin most of the way down its groove.",
             "Stuhl A wird 0,16 m über seinem Platz gehalten, die Hinterbeine zu vier Fünfteln ausgeschwenkt, der Sitzzapfen fast am Ende seiner Nut.", {**table_up, "chair-a": placed("chair-a", 0.8, 0.16)},
             stored["chair-b"] + feet["table"] + grips["chair-a"], binding(chair_a=hand, chair_b=depot), key=True),
        pose("chair-a-set-key", "Chair A set up (key)", "Stuhl A aufgestellt (Schlüssel)", "Chair A stands on its four feet at the table, chair B still leans against the wall.",
             "Stuhl A steht auf seinen vier Füßen am Tisch, Stuhl B lehnt noch an der Wand.", a_up, stored["chair-b"] + feet["table"] + feet["chair-a"], binding(chair_b=depot), key=True),
        pose("chair-b-lifted-key", "Chair B lifted off the wall (key)", "Stuhl B von der Wand gehoben (Schlüssel)", "Chair B, still folded, is lifted 0.9 m straight up at the wall and tipped to 30 degrees from the vertical.",
             "Stuhl B wird, noch geklappt, an der Wand 0,9 m gerade hochgehoben und auf 30 Grad aus der Senkrechten gekippt.", {**a_up, "chair-b": chair_state("chair-b", 120.0, 0.0, ("chair-b-back", (0.0, 0.0), (0.45, 1.0)))},
             feet["table"] + feet["chair-a"] + grips["chair-b"], binding(chair_b=hand), key=True),
        pose("chair-b-over-key", "Chair B passed over the table (key)", "Stuhl B über den Tisch gereicht (Schlüssel)", "The folded chair B is passed almost level over chair A and the table, 0.26 m above the top.",
             "Der geklappte Stuhl B wird fast waagrecht über Stuhl A und den Tisch gereicht, 0,26 m über der Platte.", {**a_up, "chair-b": chair_state("chair-b", 165.0, 0.0, ("chair-b-back", (0.0, 0.0), (2.08, 1.02)))},
             feet["table"] + feet["chair-a"] + grips["chair-b"], binding(chair_b=hand), key=True),
        pose("chair-b-opening-key", "Chair B opening (key)", "Stuhl B öffnet sich (Schlüssel)", "Chair B is held 0.16 m above its place on the far side of the table, four fifths open.",
             "Stuhl B wird 0,16 m über seinem Platz auf der anderen Tischseite gehalten, zu vier Fünfteln geöffnet.", {**a_up, "chair-b": placed("chair-b", 0.8, 0.16)}, feet["table"] + feet["chair-a"] + grips["chair-b"],
             binding(chair_b=hand), key=True),
        pose("set-up", "Set up on the balcony, empty", "Auf dem Balkon aufgestellt, leer",
             "Back in use: the table 0.74 m high between the two chairs facing each other, seats at 0.45 m, the set 1.81 m long over the chair backs; the grey slats lie in the sun.",
             "Wieder in Gebrauch: der Tisch 0,74 m hoch zwischen den beiden einander zugewandten Stühlen, Sitze auf 0,45 m, die Gruppe über die Lehnen 1,81 m lang; die grauen Latten liegen in der Sonne.",
             up, feet["table"] + feet["chair-a"] + feet["chair-b"], binding(table_top=sun, table_frame={"exposedFraction": 1.0, "sunlitFraction": 0.15}, chair_a=sun, chair_b=sun)),
        pose("in-use", "In use: breakfast for two", "In Gebrauch: Frühstück zu zweit",
             "Two people of 75 kg sit facing each other and lean back with 60 N each, 8 kg of crockery and forearms rest on the table; the bodies shade and warm the seats and backs.",
             "Zwei Personen von 75 kg sitzen einander gegenüber und lehnen sich mit je 60 N an, 8 kg Geschirr und Unterarme liegen auf dem Tisch; die Körper beschatten und wärmen Sitze und Lehnen.",
             up, feet["table"] + feet["chair-a"] + feet["chair-b"],
             binding(table_top={"exposedFraction": 0.85, "sunlitFraction": 0.3}, table_frame={"exposedFraction": 1.0, "sunlitFraction": 0.1}, chair_a={"exposedFraction": 0.7, "sunlitFraction": 0.15, "contact": {"fraction": 0.2, "tempC": 33.0}},
                     chair_b={"exposedFraction": 0.7, "sunlitFraction": 0.15, "contact": {"fraction": 0.2, "tempC": 33.0}}), loads),
    ]


def clips_of():
    """🎞️ The clips: carry the table, unfold the set, and breakfast. In `unfold` every piece waits for the hands, leaves its rest with `in`, is lifted clear before it is opened, and is set down with `out`, so no spline carries the speed of the next move into a standing piece and presses it into the floor; only the passes in the air between two moving keys are `smooth`."""
    stored, grips, feet = groups()

    def span(anchors, a, b):
        return [{"anchor": anchor, "fromS": a, "toS": b} for anchor in anchors]

    def phase(pid, a, b, en, de):
        return {"id": pid, "fromS": a, "toS": b, "title": T(en, de)}

    def event(t, kind, en, de, target=None):
        out = {"t": t, "kind": kind, "title": T(en, de)}
        if target:
            out["target"] = target
        return out

    carry = {"id": "carry", "title": T("Take the table off the stack and carry it", "Den Tisch vom Stapel nehmen und tragen"),
             "description": T("Both hands take the legs of the folded table, lift it off the two chairs and swing it flat to the hip; the chairs stay against the wall.",
                              "Beide Hände fassen die Beine des geklappten Tischs, heben ihn von den beiden Stühlen und schwenken ihn flach an die Hüfte; die Stühle bleiben an der Wand."),
             "durationS": 3.0, "fps": 30, "loop": False, "rootMotion": "none",
             "keys": [{"t": 0.0, "pose": "stored", "ease": "smooth"}, {"t": 2.5, "pose": "carried", "ease": "linear"}, {"t": 3.0, "pose": "carried", "ease": "linear"}],
             "contacts": span(stored["chair-b"] + stored["chair-a"], 0.0, 3.0) + span(stored["table"], 0.0, 0.4) + span(grips["table"], 0.2, 3.0),
             "phases": [phase("lift", 0.0, 2.5, "Lift and swing", "Anheben und schwenken"), phase("carry", 2.5, 3.0, "Carry", "Tragen")],
             "events": [event(0.2, "contact-on", "Hands take the legs", "Hände fassen die Beine", "table-grip-low"), event(0.4, "contact-off", "The table leaves the floor and chair A", "Der Tisch verlässt Boden und Stuhl A", "table-floor-l"),
                        event(2.5, "motion", "Carrying position reached", "Tragehaltung erreicht")],
             "tracks": []}
    unfold = {"id": "unfold", "title": T("Unfold and set up the set", "Die Gruppe aufklappen und aufstellen"),
              "description": T("One piece after the other: the table is carried to its place, the scissor opened until the dowel drops into the rack; then chair A is lifted off the stack and chair B is passed over the table, both are opened until the seat pins reach the ends of their grooves and set down facing each other.",
                               "Ein Teil nach dem anderen: der Tisch wird an seinen Platz getragen, die Schere geöffnet, bis der Rundstab in die Rastleiste fällt; dann wird Stuhl A vom Stapel gehoben und Stuhl B über den Tisch gereicht, beide werden geöffnet, bis die Sitzzapfen am Ende ihrer Nuten anliegen, und einander zugewandt abgestellt."),
              "durationS": 14.0, "fps": 30, "loop": False, "rootMotion": "none",
              "keys": [{"t": 0.0, "pose": "stored", "ease": "in"}, {"t": 2.0, "pose": "carried", "ease": "smooth"}, {"t": 4.0, "pose": "table-opening-key", "ease": "out"}, {"t": 5.5, "pose": "table-set-key", "ease": "linear"},
                       {"t": 6.0, "pose": "table-set-key", "ease": "in"}, {"t": 7.0, "pose": "chair-a-lifted-key", "ease": "smooth"}, {"t": 8.0, "pose": "chair-a-opening-key", "ease": "out"}, {"t": 9.5, "pose": "chair-a-set-key", "ease": "linear"},
                       {"t": 9.7, "pose": "chair-a-set-key", "ease": "in"}, {"t": 10.4, "pose": "chair-b-lifted-key", "ease": "smooth"}, {"t": 11.4, "pose": "chair-b-over-key", "ease": "smooth"}, {"t": 12.5, "pose": "chair-b-opening-key", "ease": "out"},
                       {"t": 13.5, "pose": "set-up", "ease": "linear"}, {"t": 14.0, "pose": "set-up", "ease": "linear"}],
              "contacts": span(stored["table"], 0.0, 0.4) + span(grips["table"], 0.2, 5.7) + span(feet["table"], 5.5, 14.0) + span(stored["chair-a"], 0.0, 6.2) + span(grips["chair-a"], 6.0, 9.7) + span(feet["chair-a"], 9.5, 14.0)
              + span(stored["chair-b"], 0.0, 9.9) + span(grips["chair-b"], 9.7, 13.7) + span(feet["chair-b"], 13.5, 14.0),
              "phases": [phase("table", 0.0, 5.5, "Table", "Tisch"), phase("chair-a", 5.5, 9.5, "Chair A", "Stuhl A"), phase("chair-b", 9.5, 14.0, "Chair B", "Stuhl B")],
              "events": [event(0.2, "contact-on", "Hands take the table", "Hände fassen den Tisch", "table-grip-low"), event(5.5, "contact-on", "Table on its feet, dowel in the rack", "Tisch auf seinen Füßen, Rundstab in der Rastleiste", "table-foot-hinged-l"),
                         event(6.0, "contact-on", "Hands take chair A", "Hände fassen Stuhl A", "chair-a-grip"), event(9.5, "contact-on", "Chair A on its feet", "Stuhl A auf seinen Füßen", "chair-a-foot-front-l"),
                         event(9.7, "contact-on", "Hands take chair B", "Hände fassen Stuhl B", "chair-b-grip"), event(13.5, "contact-on", "Chair B on its feet", "Stuhl B auf seinen Füßen", "chair-b-foot-front-l")],
              "tracks": []}
    ramp = [(0.0, 0.0), (1.0, 1.0), (7.0, 1.0), (8.0, 0.0)]
    lean = [(0.0, 0.0), (1.5, 0.0), (2.5, 1.0), (4.0, 0.3), (5.5, 1.0), (7.0, 0.0), (8.0, 0.0)]
    everything = feet["table"] + feet["chair-a"] + feet["chair-b"]
    breakfast = {"id": "breakfast", "title": T("Sit down, lean back, get up", "Hinsetzen, anlehnen, aufstehen"),
                 "description": T("Two people sit down within a second, lean back twice and get up again: the seat loads rise to 588 N each, the backrest loads swing up to 60 N.",
                                  "Zwei Personen setzen sich innerhalb einer Sekunde, lehnen sich zweimal an und stehen wieder auf: die Sitzlasten steigen auf je 588 N, die Lehnenlasten schwanken bis 60 N."),
                 "durationS": 8.0, "fps": 30, "loop": True, "rootMotion": "none", "keys": [{"t": 0.0, "pose": "in-use", "ease": "linear"}, {"t": 8.0, "pose": "in-use", "ease": "linear"}],
                 "contacts": span(everything, 0.0, 8.0), "phases": [phase("sit", 0.0, 1.0, "Sit down", "Hinsetzen"), phase("stay", 1.0, 7.0, "Sit", "Sitzen"), phase("rise", 7.0, 8.0, "Get up", "Aufstehen")],
                 "events": [event(0.0, "load-on", "Sitting down", "Hinsetzen", "occupant-a"), event(7.0, "load-off", "Getting up", "Aufstehen", "occupant-a")],
                 "tracks": [{"target": f"load:occupant-{k}", "ease": "smooth", "keys": [{"t": t, "v": v} for t, v in ramp]} for k in "ab"]
                 + [{"target": f"load:occupant-{k}-back", "ease": "smooth", "keys": [{"t": t, "v": v} for t, v in lean]} for k in "ab"]}
    return [carry, unfold, breakfast]


def materials_of():
    """🧱 The materials with their sources."""
    def m(mid, en, de, e, a, rho, k, c, source, ref, **extra):
        return {"id": mid, "title": T(en, de), "emissivity": e, "solarAbsorptivity": a, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": c, **extra, "source": source, "reference": ref}

    return [
        m(WOOD, "Acacia hardwood, oil worn off, weathered silver grey", "Akazien-Hartholz, Öl abgewittert, silbergrau verwittert", 0.9, 0.72, 720, 0.18, 1600, "authored-estimate", "iso-10456-2007", elasticModulusPa=11e9, strengthPa=30e6),
        m(FRESH, "Acacia hardwood, replacement board, freshly oiled", "Akazien-Hartholz, Ersatzbrett, frisch geölt", 0.88, 0.58, 720, 0.18, 1600, "authored-estimate", "iso-10456-2007", elasticModulusPa=11e9, strengthPa=30e6),
        m(ZINC, "Galvanised steel bolts and pins, dull with rust at the heads", "Verzinkte Stahlschrauben und Zapfen, stumpf, an den Köpfen rostig", 0.3, 0.7, 7850, 50, 450, "literature", "incropera-2018", elasticModulusPa=210e9, strengthPa=235e6),
    ]


def regions_of():
    """🔥 The thermal regions, one timber layer each."""
    def region(rid, en, de, length, geometry, thick, extra=None):
        cap = round(720 * thick * 1600)
        out = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": WOOD, "areaM2": AREA[rid], "areaBasis": "total", "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.5,
               "layers": [{"id": f"{rid}-timber", "title": T(f"Acacia {round(thick * 1000)} mm", f"Akazie {round(thick * 1000)} mm"), "kind": "timber", "material": WOOD, "thicknessM": thick, "resistanceM2KW": rnd(thick / 0.18, 6),
                           "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": "iso-10456-2007"}],
               "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": "iso-10456-2007"}
        return {**out, **(extra or {})}

    return [
        region("table-top", "Table top: six slats on two cleats with the rack (weathered acacia)", "Tischplatte: sechs Latten auf zwei Gratleisten mit der Rastleiste (verwitterte Akazie)", 0.6, "horizontal-plate-up", 0.015,
               {"ratedPowerW": 0.0, "ratedPowerBasis": "passive"}),
        region("table-frame", "Table leg frames with rails, dowel and bolts", "Beinrahmen des Tischs mit Riegeln, Rundstab und Schrauben", 0.035, "vertical-plate", 0.02),
        region("chair-a", "Chair A: stiles, legs, seat and back slats", "Stuhl A: Holme, Beine, Sitz- und Lehnenlatten", 0.36, "vertical-plate", 0.012),
        region("chair-b", "Chair B: stiles, legs, seat and back slats", "Stuhl B: Holme, Beine, Sitz- und Lehnenlatten", 0.36, "vertical-plate", 0.012),
    ]


def rig_of(rest, kg):
    """🦴 The rig: per piece lift, slide, the main frame and its two folding parts."""
    fr = frames_of(rest)

    def mass(bone):
        return {"kg": kg[bone], "comX": rnd(MASS_AT[bone][0]), "comY": rnd(MASS_AT[bone][1]), "distribution": "point", "source": "authored-estimate", "reference": "semio-used-balcony"}

    def pair_section(b, h, en, de):
        return {"areaM2": rnd(2 * b * h, 9), "secondMomentM4": rnd(2 * b * h ** 3 / 12, 12), "extremeFibreM": h / 2, "material": WOOD, "title": T(en, de)}

    def slab_section(b, h, en, de):
        return {"areaM2": rnd(b * h, 9), "secondMomentM4": rnd(b * h ** 3 / 12, 12), "extremeFibreM": h / 2, "material": WOOD, "title": T(en, de)}

    legs35 = pair_section(0.020, 0.035, "Two legs 20 x 35 mm, acacia D30", "Zwei Beine 20 x 35 mm, Akazie D30")
    legs28 = pair_section(0.020, 0.028, "Two legs 20 x 28 mm, acacia D30", "Zwei Beine 20 x 28 mm, Akazie D30")
    bones = [{"id": "ground", "parent": None, "title": T("Floor marker at the foot of the wall", "Bodenmarke am Fuß der Wand"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}}]
    names = {"table": ("the table", "des Tischs"), "chair-a": ("chair A", "von Stuhl A"), "chair-b": ("chair B", "von Stuhl B")}
    for piece in PIECES:
        en, de = names[piece]
        main = MAIN[piece]
        (ox, oy), angle = fr[main]
        bones.append({"id": f"{piece}-lift", "parent": "ground", "title": T(f"Lift of {en} off the floor", f"Hub {de} vom Boden"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 1.5}})
        bones.append({"id": f"{piece}-slide", "parent": f"{piece}-lift", "title": T(f"Travel of {en} away from the wall", f"Weg {de} von der Wand"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0,
                      "joint": {"type": "prismatic", "axisDeg": 0, "minM": -0.5, "maxM": 3.0}})
        if piece == "table":
            bones.append({"id": main, "parent": "table-slide", "title": T("Hinged leg frame of the table, from its feet to the hinge bolts under the top", "Angeschlagener Beinrahmen des Tischs, von den Füßen zu den Scharnierschrauben unter der Platte"),
                          "x": rnd(ox), "y": rnd(oy), "angleDeg": rnd(angle, 4), "lengthM": rnd(LC), "joint": {"type": "revolute", "minDeg": -120, "maxDeg": 30}, "mass": mass(main), "section": legs35})
            bones.append({"id": "table-cross", "parent": main, "title": T("Locking leg frame, from the scissor bolt to the dowel that drops into the rack", "Einrastender Beinrahmen, von der Scherenschraube zum Rundstab, der in die Rastleiste fällt"),
                          "x": rnd(C_X), "y": 0, "angleDeg": 0, "lengthM": rnd(D_TOP_U), "joint": {"type": "revolute", "minDeg": 0, "maxDeg": rnd(DELTA + 2, 2)}, "mass": mass("table-cross"), "section": legs35})
            bones.append({"id": "table-top", "parent": main, "title": T("Table top from the hinge to its far edge: slats, cleats and rack", "Tischplatte vom Scharnier zur fernen Kante: Latten, Gratleisten und Rastleiste"),
                          "x": rnd(LC), "y": 0, "angleDeg": 180, "lengthM": 0.52, "joint": {"type": "revolute", "minDeg": rnd(TAU - 180 - 2, 2), "maxDeg": 0}, "mass": mass("table-top"),
                          "section": slab_section(0.60, 0.015, "Slatted top 600 x 15 mm", "Lattenplatte 600 x 15 mm")})
        else:
            m = MIRROR[piece]
            beta, seat, _ = seat_fold(1.0)
            lo_b, hi_b = sorted((0.0, m * (beta - 2)))
            lo_s, hi_s = sorted((0.0, m * (seat + 2)))
            bones.append({"id": main, "parent": f"{piece}-slide", "title": T(f"Stiles of {en} from the front feet to the backrest", f"Holme {de} von den Vorderfüßen zur Lehne"), "x": rnd(ox), "y": rnd(oy), "angleDeg": rnd(angle, 4),
                          "lengthM": rnd(LA), "joint": {"type": "revolute", "minDeg": -120, "maxDeg": 120}, "mass": mass(main), "section": legs35})
            bones.append({"id": f"{piece}-legs", "parent": main, "title": T(f"Rear legs of {en} from the scissor bolt to the seat hinge", f"Hinterbeine {de} von der Scherenschraube zum Sitzscharnier"), "x": rnd(A_X), "y": 0, "angleDeg": 0,
                          "lengthM": rnd(B_TOP_U), "joint": {"type": "revolute", "minDeg": rnd(lo_b, 2), "maxDeg": rnd(hi_b, 2)}, "mass": mass(f"{piece}-legs"), "section": legs28})
            bones.append({"id": f"{piece}-seat", "parent": f"{piece}-legs", "title": T(f"Seat of {en} from its hinge to the pin that slides in the stiles", f"Sitz {de} vom Scharnier zum Zapfen, der in den Holmen gleitet"), "x": rnd(B_TOP_U),
                          "y": 0, "angleDeg": 0, "lengthM": rnd(L_HP), "joint": {"type": "revolute", "minDeg": rnd(lo_s, 2), "maxDeg": rnd(hi_s, 2)}, "mass": mass(f"{piece}-seat"),
                          "section": pair_section(0.020, 0.024, "Two seat rails 20 x 24 mm", "Zwei Sitzzargen 20 x 24 mm")})
    return {"kind": "mechanical", "root": "ground", "bones": bones}


def tag(tid, en, de):
    """🏷️ A tag."""
    return {"id": tid, "title": T(en, de)}


def main():
    """🚀 Builds the document and writes it."""
    global REST
    dry = scale_50()
    rest, contacts = stored_config(dry)
    REST = frames_of(rest)
    kg = {bone: rnd(m[0], 3) for bone, m in dry.mass.items()}
    MASS_AT.update({bone: (m[1] / m[0], m[2] / m[0]) for bone, m in dry.mass.items()})
    scales = {50: scale_50(), 100: scale_100(), 200: scale_200(), 500: scale_500()}
    pens = {50: {"body": 0.2, "detail": 0.2, "texture": 0.13, "glazing": None, "ground": 0.5}, 100: {"body": 0.2, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
            200: {"body": 0.2, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.25, "detail": None, "texture": None, "glazing": None, "ground": 0.35}}
    bands = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
    reps, vols = {}, {}
    for den, s in scales.items():
        for view in VIEWS:
            s.geometry[view].sort(key=lambda shape: shape["z"])
        reps[str(den)] = {"status": "authored", "denominator": den, "validRange": {"minDenominator": bands[den][0], "maxDenominator": bands[den][1]}, "pens": pens[den], "hatches": HATCHES[den], "geometry": s.geometry,
                          "decisions": REP_DECISIONS[den]}
        vols[str(den)] = {"status": "authored", "denominator": den, "body": s.body, "thermal": s.thermal, "structure": s.structure, "decisions": VOLUME_DECISIONS[den]}
    points = [p for piece in PIECES for _, _, pts, _, _ in polygons(scales[50], REST, piece) for p in pts]
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    total = rnd(sum(kg.values()), 3)
    dims = {"heightM": rnd(max(ys), 3), "widthM": rnd(max(xs) - min(xs), 3), "depthM": 0.60, "massKg": total}
    asset = {
        "id": "used-balcony-furniture-set", "category": "objects", "title": T("Used Balcony Furniture Set", "Gebrauchte Balkonmöbel"), "summary": SUMMARY,
        "tags": [tag("used", "used", "gebraucht"), tag("household", "household", "Haushalt"), tag("second-hand", "second-hand", "Second-Hand"), tag("balcony", "balcony", "Balkon"), tag("outdoor", "outdoor", "Außenbereich"),
                 tag("furniture", "furniture", "Möbel"), tag("table", "table", "Tisch"), tag("chair", "chair", "Stuhl"), tag("folding", "folding", "klappbar"), tag("hardwood", "hardwood", "Laubholz"), tag("solid-wood", "solid wood", "Massivholz"),
                 tag("weathered", "weathered", "verwittert"), tag("slatted", "slatted", "aus Latten"), tag("balcony-set", "balcony set", "Balkonset")],
        "provenance": {"author": "Semio staffage content (used and reclaimed completion, row 23)", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES, "notes": NOTES},
        "dimensions": dims, "materials": materials_of(), "rig": rig_of(rest, kg), "anchors": anchors_of(rest, contacts), "representations": reps, "symbols": [], "poses": poses_of(rest), "clips": clips_of(),
        "thermal": {"environment": {"airTempC": 18.0, "meanRadiantTempC": 18.0, "relativeHumidity": 0.5, "windMS": 0.05, "windDirectionDeg": 0.0, "solarWM2": 0.0, "diffuseFraction": 1.0, "pressurePa": 101325.0},
                    "passengers": [], "operating": [], "regions": regions_of(), "emitters": [], "assumptions": ASSUMPTIONS_THERMAL},
        "structure": {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": ASSUMPTIONS_STRUCTURE, "clinical": False},
        "volumes": vols, "presentation": {"defaultPose": "stored", "defaultClip": "unfold", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"], "completion": "authored",
    }
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump({"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}, f, ensure_ascii=False, indent=1)
    print(f"[DEBUG] dimensions {dims} stored x {min(xs):.4f}..{max(xs):.4f}")
    print(f"[DEBUG] masses {kg}")
    print(f"[DEBUG] table: LC {LC:.4f} angC {ANG_C:.2f} LD {LD:.4f} X at {C_X:.4f}, D foot {D_FOOT_U:.4f} top {D_TOP_U:.4f}, delta {DELTA:.2f}")
    print(f"[DEBUG] chair: LA {LA:.4f} angA {ANG_A:.2f} LB {LB:.4f} X at {A_X:.4f}, B foot {B_FOOT_U:.4f} top {B_TOP_U:.4f}, beta {BETA:.2f}, seat fold {seat_fold(1.0)}, LHP {L_HP:.4f}")
    up = frames_of({p: placed(p, 1.0) for p in PIECES})
    for piece in PIECES:
        pts = [p for _, _, ps, _, _ in polygons(scales[50], up, piece) for p in ps]
        print(f"[DEBUG] set up {piece}: x {min(p[0] for p in pts):.4f}..{max(p[0] for p in pts):.4f} y {min(p[1] for p in pts):.4f}..{max(p[1] for p in pts):.4f}")
        pts = [p for _, _, ps, _, _ in polygons(scales[50], REST, piece) for p in ps]
        print(f"[DEBUG] stored {piece}: x {min(p[0] for p in pts):.4f}..{max(p[0] for p in pts):.4f} y {min(p[1] for p in pts):.4f}..{max(p[1] for p in pts):.4f} contacts {contacts[piece]}")
    for key in ("chair-a-seat", "chair-b-seat"):
        print(f"[DEBUG] set up {key}: seat top front {world(up, key, (SEAT_FRONT, -0.024 * MIRROR[key[:7]]))} rear {world(up, key, (0.315, -0.024 * MIRROR[key[:7]]))}")
    for den, s in scales.items():
        print(f"[DEBUG] 1:{den} solids body {len(s.body)} thermal {len(s.thermal)} structure {len(s.structure)} shapes {[len(s.geometry[v]) for v in VIEWS]}")


if __name__ == "__main__":
    main()
