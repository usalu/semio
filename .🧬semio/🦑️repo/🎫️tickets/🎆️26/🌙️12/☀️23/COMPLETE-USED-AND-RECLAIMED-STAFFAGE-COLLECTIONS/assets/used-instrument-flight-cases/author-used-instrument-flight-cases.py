"""🧳️ Authors `used-instrument-flight-cases` from nothing: every hand-chosen number of the rig, the four scale models, the 2D drawings, thermal, structure, poses and clips, written to `🔣️.json` next to this file.

Run: `python3 author-used-instrument-flight-cases.py` (regenerates the whole document).

@see ../../brief.md — the binding brief of this ticket
@see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts — typed twin of the contract
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
TAGS_FILE = os.path.join(HERE, "..", "..", "tags.json")
SCALES = [50, 100, 200, 500]
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
GRAVITY = 9.80665


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r5(x):
    """🔢️ A number rounded to 10 micrometres."""
    return round(x, 5) + 0.0


def hull(points):
    """🪢️ Convex hull of 2D points, counter-clockwise."""
    pts = sorted(set((round(p[0], 5), round(p[1], 5)) for p in points))
    if len(pts) <= 2:
        return pts

    def cross(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])

    lower, upper = [], []
    for p in pts:
        while len(lower) >= 2 and cross(lower[-2], lower[-1], p) <= 1e-12:
            lower.pop()
        lower.append(p)
    for p in reversed(pts):
        while len(upper) >= 2 and cross(upper[-2], upper[-1], p) <= 1e-12:
            upper.pop()
        upper.append(p)
    return lower[:-1] + upper[:-1]


def ccw(ring):
    """🔁️ The ring in counter-clockwise order."""
    area = sum(ring[i][0] * ring[(i + 1) % len(ring)][1] - ring[(i + 1) % len(ring)][0] * ring[i][1] for i in range(len(ring)))
    return list(ring) if area > 0 else list(reversed(ring))


def unit(v):
    """📏️ The vector scaled to length one."""
    n = math.sqrt(sum(c * c for c in v))
    return tuple(c / n for c in v)


def basis(axis):
    """📐️ Two unit vectors perpendicular to an axis."""
    a = unit(axis)
    h = (1.0, 0.0, 0.0) if abs(a[0]) < 0.9 else (0.0, 1.0, 0.0)
    e1 = unit((a[1] * h[2] - a[2] * h[1], a[2] * h[0] - a[0] * h[2], a[0] * h[1] - a[1] * h[0]))
    e2 = (a[1] * e1[2] - a[2] * e1[1], a[2] * e1[0] - a[0] * e1[2], a[0] * e1[1] - a[1] * e1[0])
    return e1, e2


def base(sid, bone, kind, material, role, tone, extra):
    """🧱️ The common fields of a solid."""
    s = {"id": sid, "kind": kind, "bone": bone, "material": material, "role": role, "tone": tone}
    s.update(extra)
    return s


PLY = 0.009
EDGE = 0.030
PROUD = 0.002
BALL_R = 0.026
BALL_IN = 0.015
BALL_CUT = 0.005
SIT = 0.0105
A = {"x0": -0.60, "x1": 0.60, "y0": 0.128, "yj": 0.578, "y1": 0.728, "z0": -0.30, "z1": 0.30}
B = {"x0": -0.57, "x1": 0.03, "y0": A["y1"] + SIT, "yj": A["y1"] + SIT + 0.30, "y1": A["y1"] + SIT + 0.40, "z0": -0.25, "z1": 0.25}
C = {"x0": 0.17, "x1": 0.57, "y0": A["y1"] + SIT, "yj": A["y1"] + SIT + 0.17, "y1": A["y1"] + SIT + 0.25, "z0": -0.27, "z1": 0.27}
HINGE_OUT = 0.008
WHEEL_R = 0.05
WHEEL_W = 0.032
CASTOR_X = 0.51
CASTOR_Z = 0.22
TRAIL = 0.035
AXLE_F = CASTOR_X - TRAIL
AXLE_R = -CASTOR_X - TRAIL
LIFT = 0.30
OPEN_DEG = 95
ROLL_M = 10 * math.pi * WHEEL_R
ROLL_DEG = -1800
MASS = {"trunk": 38.5, "wheels-front": 0.9, "wheels-rear": 0.9, "case-b": 16.8, "case-c": 7.8, "lid-c": 4.4}


def bones():
    """🦴️ The rig: the trunk on its castors as root, the two wheel pairs, the case stacked on the left, the small case on the right and its hinged lid."""
    return [
        {"id": "trunk", "parent": None, "title": T("Trunk case 1200 x 600 x 600 mm with its castor mounts, from the middle of the floor line ahead", "Truhencase 1200 x 600 x 600 mm mit seinen Rollenhaltern, von der Mitte der Bodenlinie nach vorn"), "x": 0.0, "y": 0.0, "angleDeg": 0, "lengthM": 0.6, "joint": {"type": "fixed"},
         "mass": {"kg": MASS["trunk"], "comX": 0.0, "comY": 0.40, "distribution": "point", "source": "authored-estimate", "reference": "flight-case-hardware"}},
        {"id": "wheels-front", "parent": "trunk", "title": T("Front pair of 100 mm castor wheels on their axles", "Vorderes Paar der 100-mm-Rollenräder auf ihren Achsen"), "x": AXLE_F, "y": WHEEL_R, "angleDeg": 0, "lengthM": WHEEL_R, "joint": {"type": "revolute"},
         "mass": {"kg": MASS["wheels-front"], "comX": 0.0, "comY": 0.0, "distribution": "point", "source": "authored-estimate", "reference": "castor-catalogue"}},
        {"id": "wheels-rear", "parent": "trunk", "title": T("Rear pair of castor wheels, the right one replaced", "Hinteres Paar der Rollenräder, das rechte ersetzt"), "x": AXLE_R, "y": WHEEL_R, "angleDeg": 0, "lengthM": WHEEL_R, "joint": {"type": "revolute"},
         "mass": {"kg": MASS["wheels-rear"], "comX": 0.0, "comY": 0.0, "distribution": "point", "source": "authored-estimate", "reference": "castor-catalogue"}},
        {"id": "case-b", "parent": "trunk", "title": T("Case 600 x 500 x 400 mm stacked on the rear half of the trunk", "Case 600 x 500 x 400 mm, auf die hintere Hälfte der Truhe gestapelt"), "x": B["x0"], "y": B["y0"], "angleDeg": 0, "lengthM": 0.6, "joint": {"type": "fixed"},
         "mass": {"kg": MASS["case-b"], "comX": 0.30, "comY": 0.20, "distribution": "point", "source": "authored-estimate", "reference": "flight-case-hardware"}},
        {"id": "case-c", "parent": "trunk", "title": T("Base of the small case 400 x 540 x 250 mm, lifted off by its two end handles", "Unterteil des kleinen Cases 400 x 540 x 250 mm, an zwei Stirngriffen abzuheben"), "x": C["x0"], "y": C["y0"], "angleDeg": 0, "lengthM": 0.4,
         "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0.0, "maxM": 0.6}, "mass": {"kg": MASS["case-c"], "comX": 0.20, "comY": 0.075, "distribution": "point", "source": "authored-estimate", "reference": "flight-case-hardware"}},
        {"id": "lid-c", "parent": "case-c", "title": T("Hinged lid of the small case, from the hinge pin to the latch edge", "Klappdeckel des kleinen Cases, vom Scharnierstift bis zur Verschlusskante"), "x": -HINGE_OUT, "y": C["yj"] - C["y0"], "angleDeg": 0, "lengthM": 0.408,
         "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 100}, "mass": {"kg": MASS["lid-c"], "comX": 0.208, "comY": 0.045, "distribution": "point", "source": "authored-estimate", "reference": "flight-case-hardware"}},
    ]


RIG = bones()
ORIGIN = {"trunk": (0.0, 0.0, 0.0), "wheels-front": (AXLE_F, WHEEL_R, 0.0), "wheels-rear": (AXLE_R, WHEEL_R, 0.0), "case-b": (B["x0"], B["y0"], 0.0), "case-c": (C["x0"], C["y0"], 0.0), "lid-c": (C["x0"] - HINGE_OUT, C["yj"], 0.0)}
TURNING = {"wheels-front", "wheels-rear", "lid-c"}


def loc(bone, p):
    """🏠️ A world rest point in the frame of a bone (every bone rests level: u ahead, v up, w lateral)."""
    o = ORIGIN[bone]
    return [r5(p[0] - o[0]), r5(p[1] - o[1]), r5(p[2] - o[2])]


def elev(bone, pts):
    """🖼️ World (x, y) points as side-elevation coordinates of a bone."""
    o = ORIGIN[bone]
    return [[r5(p[0] - o[0]), r5(p[1] - o[1])] for p in pts]


def box(sid, bone, material, role, tone, x0, x1, y0, y1, z0, z1, **extra):
    """📦️ A world-aligned box between two corners."""
    s = base(sid, bone, "box", material, role, tone, extra)
    s["size"] = [r5(x1 - x0), r5(y1 - y0), r5(z1 - z0)]
    s["transform"] = {"translation": loc(bone, ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2))}
    return s, [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]


def turned(sid, bone, material, role, tone, p0, p1, profile, **extra):
    """⚙️ A turned part: the [axial, radial] profile about the axis from the world point `p0` towards `p1`; a number is a plain cylinder of that radius."""
    axis = unit(tuple(p1[i] - p0[i] for i in range(3)))
    length = math.dist(p0, p1)
    if not isinstance(profile, list):
        profile = [(0.0, 0.0), (0.0, profile), (length, profile), (length, 0.0)]
    s = base(sid, bone, "revolve", material, role, tone, extra)
    s["profile"] = [[r5(a), r5(b)] for a, b in profile]
    s["axis"] = [r5(c) for c in axis]
    s["origin"] = loc(bone, p0)
    e1, e2 = basis(axis)
    pts = []
    for a, rad in profile:
        c = tuple(p0[i] + axis[i] * a for i in range(3))
        if rad <= 0:
            pts.append(c)
            continue
        for j in range(24):
            t = 2 * math.pi * j / 24
            pts.append(tuple(c[i] + rad * (math.cos(t) * e1[i] + math.sin(t) * e2[i]) for i in range(3)))
    return s, pts


def ball(sid, bone, material, role, tone, c, r, **extra):
    """🔮️ A sphere about a world point."""
    s = base(sid, bone, "ellipsoid", material, role, tone, extra)
    s["radii"] = [r, r, r]
    s["transform"] = {"translation": loc(bone, c)}
    pts = []
    for i in range(-6, 7):
        la = math.pi * i / 12
        for j in range(24):
            lo = 2 * math.pi * j / 24
            pts.append((c[0] + r * math.cos(la) * math.cos(lo), c[1] + r * math.sin(la), c[2] + r * math.cos(la) * math.sin(lo)))
    return s, pts


def ball_corner(sid, bone, material, role, tone, c, sx, sy, sz, turns, rings, **extra):
    """🥚️ The ball corner of the case that opens: the sphere about `c` without the part that would reach into the hollow, cut inside the plywood `BALL_CUT` behind its three outer faces; (sx, sy, sz) point into the case. Rings run about the diagonal from the cut edge to the outer pole."""
    s = base(sid, bone, "polyhedron", material, role, tone, extra)
    a, e1, e2 = unit((1.0, 1.0, 1.0)), unit((1.0, 1.0, -2.0)), unit((1.0, -1.0, 0.0))
    limit = (BALL_CUT - BALL_IN) / BALL_R
    points = []
    for j in range(turns):
        t = 2 * math.pi * j / turns
        across = [math.cos(t) * e1[i] + math.sin(t) * e2[i] for i in range(3)]
        low, high = 0.0, math.pi / 2
        for _ in range(50):
            mid = (low + high) / 2
            inside = min(math.cos(mid) * a[i] + math.sin(mid) * across[i] for i in range(3)) > limit
            low, high = (mid, high) if inside else (low, mid)
        for k in range(rings):
            p = low + (math.pi - low) * k / rings
            points.append([BALL_R * (math.cos(p) * a[i] + math.sin(p) * across[i]) for i in range(3)])
    points += [[-BALL_R * a[i] for i in range(3)], [BALL_CUT - BALL_IN] * 3]
    pole, apex = turns * rings, turns * rings + 1
    triangles = []
    for j in range(turns):
        n, m = j * rings, (j + 1) % turns * rings
        triangles.append([apex, m, n])
        for k in range(rings - 1):
            triangles += [[n + k, m + k, n + k + 1], [m + k, m + k + 1, n + k + 1]]
        triangles.append([n + rings - 1, m + rings - 1, pole])
    sign = (sx, sy, sz)
    if sx * sy * sz < 0:
        triangles = [[t[0], t[2], t[1]] for t in triangles]
    s["vertices"] = [[r5(p[i] * sign[i]) for i in range(3)] for p in points]
    s["triangles"] = triangles
    s["transform"] = {"translation": loc(bone, c)}
    return s, ball(sid, bone, material, role, tone, c, BALL_R)[1]


def prism_y(sid, bone, material, role, tone, plan, y0, y1, hole=None, **extra):
    """🏛️ An upright prism: the plan polygon (x, z) pushed from the height `y0` to `y1`."""
    o = ORIGIN[bone]
    s = base(sid, bone, "extrude", material, role, tone, extra)
    s["plane"] = "zx"
    to = lambda q: [(z - o[2], x - o[0]) for x, z in q]
    s["profile"] = [[r5(a), r5(b)] for a, b in ccw(to(plan))]
    if hole:
        s["holes"] = [[[r5(a), r5(b)] for a, b in reversed(ccw(to(hole)))]]
    s["from"], s["to"] = r5(y0 - o[1]), r5(y1 - o[1])
    return s, [(x, y, z) for x, z in plan for y in (y0, y1)]


def prism_z(sid, bone, material, role, tone, side, z0, z1, **extra):
    """🧇️ A prism across the asset: the side polygon (x, y) pushed from `z0` to `z1`."""
    o = ORIGIN[bone]
    s = base(sid, bone, "extrude", material, role, tone, extra)
    s["plane"] = "xy"
    s["profile"] = [[r5(a), r5(b)] for a, b in ccw([(x - o[0], y - o[1]) for x, y in side])]
    s["from"], s["to"] = r5(z0 - o[2]), r5(z1 - o[2])
    return s, [(x, y, z) for x, y in side for z in (z0, z1)]


def rect(x0, x1, z0, z1, d=0.0):
    """⬛️ A plan rectangle grown by `d` on every side."""
    return [(x0 - d, z0 - d), (x1 + d, z0 - d), (x1 + d, z1 + d), (x0 - d, z1 + d)]


def tube(sid, bone, material, role, tone, c, y0, y1, wall, grow=0.0, **extra):
    """🧱️ The four walls of a case between two heights: the plan rectangle of the case grown by `grow`, hollow, `wall` thick."""
    return prism_y(sid, bone, material, role, tone, rect(c["x0"], c["x1"], c["z0"], c["z1"], grow), y0, y1, hole=rect(c["x0"], c["x1"], c["z0"], c["z1"], grow - wall), **extra)


def P(made, region, views="efp", along=None, hatch=None, struct=None, role2d=None, tone2d=None, custom=None, cast=""):
    """🧩️ One part: its body solid, the world sample points of every copy, its thermal region, the views it is drawn in and its structural label. `along` = (count, world step) repeats it by translation; the views in `cast` draw it as the projection of its solid."""
    solid, pts = made
    copies = [pts]
    if along:
        count, step = along
        solid["repeat"] = {"count": count, "translation": [r5(c) for c in step]}
        copies = [[(p[0] + step[0] * k, p[1] + step[1] * k, p[2] + step[2] * k) for p in pts] for k in range(count)]
    return {"solid": solid, "copies": copies, "region": region, "views": views, "hatch": hatch, "struct": struct, "role2d": role2d, "tone2d": tone2d, "custom": custom or {}, "cast": cast}


def ring_path(c, grow, inset):
    """⭕️ The plan of a flat edging ring as an even-odd path: the outer rectangle and the inner one."""
    def sub(q):
        return "M " + " L ".join(f"{r5(x)} {r5(z)}" for x, z in q) + " Z"
    return {"kind": "path", "d": sub(rect(c["x0"], c["x1"], c["z0"], c["z1"], grow)) + " " + sub(rect(c["x0"], c["x1"], c["z0"], c["z1"], -inset))}


TONE = {"ply": 0.14, "alu": 0.74, "zinc": 0.62, "dish": 0.5, "grip": 0.08, "wheel": 0.3, "spare": 0.55, "foam": 0.22}


def seen(p, views):
    """👁️ The views in which a part of the small case is drawn as the projection of its solid, so that its open lid and its hollow read at every angle; the closed cases need none."""
    return views if p == "c" else ""


def lid_profile(p, b, bl, c, h, g):
    """🧷️ The tongue-and-groove lid profile as one band `h` high and `g` proud on each side of the joint; on the small case it clasps the plywood edge and is its rim."""
    wall = g + PLY if p == "c" else g
    return [
        P(tube(f"{p}-joint-band-base", b, "aluminium", "detail", TONE["alu"], c, c["yj"] - h, c["yj"], wall, g), "edging", views="ef" + seen(p, "p"), cast="p", struct=(b, "member") if p == "c" else None),
        P(tube(f"{p}-joint-band-lid", bl, "aluminium", "detail", TONE["alu"], c, c["yj"], c["yj"] + h, wall, g), "edging", views="ef" + seen(p, "p"), cast=seen(p, "fp"), struct=(bl, "member") if p == "c" else None),
    ]


def corner_ball(p, sid, bone, at, signs, turns, rings):
    """🔮️ One ball corner: a sphere on the cases that stay closed, cut out of the hollow on the small case."""
    return ball_corner(sid, bone, "zinc-steel", "detail", TONE["zinc"], at, *signs, turns, rings) if p == "c" else ball(sid, bone, "zinc-steel", "detail", TONE["zinc"], at, BALL_R)


def shell_parts(p, b, bl, c, band):
    """📦️ The plywood of one case at its true 9 mm: base walls, floor, lid walls and lid top (the same construction at every scale; the edging and hardware around it are authored per scale). The walls of the small case, the one that opens, end in the grooves of its lid profile, `band` high on each side of the joint."""
    gap = band if p == "c" else 0.0
    dots = {"elevation": "hexaboard", "front": "hexaboard", "plan": "hexaboard"}
    return [
        P(tube(f"{p}-base-walls", b, "laminate-ply", "body", TONE["ply"], c, c["y0"], c["yj"] - gap, PLY), "panels", hatch=dots, struct=(b, "member"), cast=seen(p, "p")),
        P(box(f"{p}-base-floor", b, "laminate-ply", "body", TONE["ply"], c["x0"] + PLY, c["x1"] - PLY, c["y0"], c["y0"] + PLY, c["z0"] + PLY, c["z1"] - PLY, sheet=True), "panels", views="", struct=(b, "member")),
        P(tube(f"{p}-lid-walls", bl, "laminate-ply", "body", TONE["ply"], c, c["yj"] + gap, c["y1"], PLY), "panels", views="ef" if p == "c" else "efp", hatch=dots, struct=(bl, "member"), cast=seen(p, "f")),
        P(box(f"{p}-lid-top", bl, "laminate-ply", "body", TONE["ply"], c["x0"] + PLY, c["x1"] - PLY, c["y1"] - PLY, c["y1"], c["z0"] + PLY, c["z1"] - PLY, sheet=True), "panels", views=seen(p, "fp"), hatch=dots, struct=(bl, "member"), cast="fp"),
    ]


def corner_l(cx, cz, sx, sz):
    """📐️ The plan of an edge angle 30 x 30 x 2 mm wrapped around the case corner (cx, cz); (sx, sz) point into the case."""
    return [(cx - sx * PROUD, cz - sz * PROUD), (cx + sx * (EDGE - PROUD), cz - sz * PROUD), (cx + sx * (EDGE - PROUD), cz), (cx, cz), (cx, cz + sz * (EDGE - PROUD)), (cx - sx * PROUD, cz + sz * (EDGE - PROUD))]


CORNERS = (("rr", 0, 0), ("rl", 0, 1), ("fr", 1, 0), ("fl", 1, 1))


def corner_of(c, ix, iz):
    """📍️ A plan corner of a case with the signs that point into it."""
    return (c["x1"] if ix else c["x0"]), (c["z1"] if iz else c["z0"]), (-1 if ix else 1), (-1 if iz else 1)


def edging_50(p, b, bl, c):
    """🪟️ 1:50 edging of one case: aluminium angle 30 x 30 x 2 as band and flat rings at bottom and top, the tongue-and-groove lid profile as one band on each side of the joint, eight upright angles, eight ball corners."""
    parts = [
        P(tube(f"{p}-bottom-band", b, "aluminium", "detail", TONE["alu"], c, c["y0"], c["y0"] + EDGE - PROUD, PROUD, PROUD), "edging", views="ef"),
        P(prism_y(f"{p}-bottom-flange", b, "aluminium", "detail", TONE["alu"], rect(c["x0"], c["x1"], c["z0"], c["z1"], PROUD), c["y0"] - PROUD, c["y0"], hole=rect(c["x0"], c["x1"], c["z0"], c["z1"], -(EDGE - PROUD)), sheet=True), "edging", views=""),
        *lid_profile(p, b, bl, c, 0.022, PROUD),
        P(tube(f"{p}-top-band", bl, "aluminium", "detail", TONE["alu"], c, c["y1"] - (EDGE - PROUD), c["y1"], PROUD, PROUD), "edging", views="ef", cast=seen(p, "f")),
        P(prism_y(f"{p}-top-flange", bl, "aluminium", "detail", TONE["alu"], rect(c["x0"], c["x1"], c["z0"], c["z1"], PROUD), c["y1"], c["y1"] + PROUD, hole=rect(c["x0"], c["x1"], c["z0"], c["z1"], -(EDGE - PROUD)), sheet=True), "edging", views="p" + seen(p, "f"), cast=seen(p, "fp"),
          custom={"plan": ring_path(c, PROUD, EDGE - PROUD)}),
    ]
    for name, ix, iz in CORNERS:
        cx, cz, sx, sz = corner_of(c, ix, iz)
        parts.append(P(prism_y(f"{p}-base-angle-{name}", b, "aluminium", "detail", TONE["alu"], corner_l(cx, cz, sx, sz), c["y0"] + EDGE - PROUD, c["yj"] - 0.022), "edging", views="ef"))
        parts.append(P(prism_y(f"{p}-lid-angle-{name}", bl, "aluminium", "detail", TONE["alu"], corner_l(cx, cz, sx, sz), c["yj"] + 0.022, c["y1"] - (EDGE - PROUD)), "edging", views="ef" + seen(p, "p"), cast=seen(p, "fp")))
        bx, bz = cx + sx * BALL_IN, cz + sz * BALL_IN
        parts.append(P(corner_ball(p, f"{p}-ball-bottom-{name}", b, (bx, c["y0"] + BALL_IN, bz), (sx, 1, sz), 24, 7), "fittings", views="ef" + seen(p, "p"), cast="p", struct=(b, "member")))
        parts.append(P(corner_ball(p, f"{p}-ball-top-{name}", bl, (bx, c["y1"] - BALL_IN, bz), (sx, -1, sz), 24, 7), "fittings", cast=seen(p, "fp")))
    return parts


def plate_on(sid, bone, material, tone, c, face, at, y0, y1, half, t0, t1, **extra):
    """🪪️ A plate on one face of a case (`z-`, `z+`, `x-` or `x+`), `half` wide about `at` along that face, from `t0` to `t1` proud of the plywood."""
    if face == "z-":
        return box(sid, bone, material, "detail", tone, at - half, at + half, y0, y1, c["z0"] - t1, c["z0"] - t0, **extra)
    if face == "z+":
        return box(sid, bone, material, "detail", tone, at - half, at + half, y0, y1, c["z1"] + t0, c["z1"] + t1, **extra)
    if face == "x-":
        return box(sid, bone, material, "detail", tone, c["x0"] - t1, c["x0"] - t0, y0, y1, at - half, at + half, **extra)
    return box(sid, bone, material, "detail", tone, c["x1"] + t0, c["x1"] + t1, y0, y1, at - half, at + half, **extra)


LATCHES = {"a": ("z-", (-0.33, 0.33), 0.086, 0.077, 0.050), "b": ("z-", (-0.42, -0.12), 0.054, 0.061, 0.041), "c": ("x+", (-0.15, 0.15), 0.054, 0.061, 0.041)}
HANDLES = {"a": (("x-", -0.14), ("x-", 0.14), ("x+", -0.14), ("x+", 0.14)), "b": (("x-", 0.0), ("x+", 0.0)), "c": (("z-", 0.37), ("z+", 0.37))}
HANDLE_Y = {"a": 0.27, "b": 0.15, "c": 0.085}
HINGES = {"a": (-0.42, 0.0, 0.42), "b": (-0.42, -0.12)}
CASES = {"a": A, "b": B, "c": C}
FACING = {"z-": "e", "z+": "", "x-": "", "x+": "f"}


def hardware_50(p, b, bl, c):
    """🦋️ 1:50 hardware of one case: two butterfly latches (dish below the joint, keeper above, the wing on the dish), the sprung handles in their dishes and the hinge knuckles."""
    parts = []
    face, places, half, below, above = LATCHES[p]
    for i, at in enumerate(places):
        parts.append(P(plate_on(f"{p}-latch-{i + 1}-dish", b, "zinc-steel", TONE["dish"], c, face, at, c["yj"] - below, c["yj"], half, 0.0, 0.008), "fittings"))
        parts.append(P(plate_on(f"{p}-latch-{i + 1}-keeper", bl, "zinc-steel", TONE["dish"], c, face, at, c["yj"], c["yj"] + above, half, 0.0, 0.008), "fittings", cast=seen(p, "fp")))
        parts.append(P(plate_on(f"{p}-latch-{i + 1}-wing", b, "zinc-steel", TONE["zinc"] + 0.14, c, face, at, c["yj"] - below * 0.5 - 0.012, c["yj"] - below * 0.5 + 0.012, half * 0.52, 0.008, 0.016), "fittings", views=FACING[face]))
    for i, (hface, at) in enumerate(HANDLES[p]):
        y = c["y0"] + HANDLE_Y[p]
        parts.append(P(plate_on(f"{p}-handle-{i + 1}-dish", b, "zinc-steel", TONE["dish"], c, hface, at, y - 0.0525, y + 0.0525, 0.075, 0.0, 0.008), "fittings"))
        parts.append(P(plate_on(f"{p}-handle-{i + 1}-grip", b, "grip-pvc", TONE["grip"], c, hface, at, y - 0.032, y - 0.016, 0.055, 0.008, 0.016), "fittings", views=FACING[hface]))
    if p == "c":
        zh = 0.17
        parts.append(P(turned("c-hinge", b, "zinc-steel", "detail", TONE["zinc"], (c["x0"] - HINGE_OUT, c["yj"], -zh - 0.035), (c["x0"] - HINGE_OUT, c["yj"], -zh + 0.035), 0.008), "fittings", views="ep", along=(2, (0.0, 0.0, 2 * zh)), struct=("lid-c", "joint")))
    else:
        for i, at in enumerate(HINGES[p]):
            parts.append(P(turned(f"{p}-hinge-{i + 1}", b, "zinc-steel", "detail", TONE["zinc"], (at - 0.035, c["yj"], c["z1"] + HINGE_OUT), (at + 0.035, c["yj"], c["z1"] + HINGE_OUT), 0.008), "fittings"))
    return parts


def fork_side(cx):
    """🍴️ The side of a castor fork: from the swivel head down to the axle that trails 35 mm behind the kingpin."""
    ax = cx - TRAIL
    return [(cx + 0.036, 0.108), (cx + 0.028, 0.085), (ax + 0.022, 0.036), (ax, 0.028), (ax - 0.022, 0.036), (ax - 0.030, 0.070), (cx - 0.045, 0.100), (cx - 0.045, 0.108)]


def castors_50():
    """🛞️ 1:50 castors: top plate, swivel head, the two fork cheeks, the axle bolt and the wheel of each of the four castors, brake pedals on the front pair; the rear right wheel is a grey rubber replacement with a flat tread."""
    parts = []
    tread = [(0.0, 0.0), (0.0, 0.030), (0.003, 0.044), (0.008, WHEEL_R), (WHEEL_W - 0.008, WHEEL_R), (WHEEL_W - 0.003, 0.044), (WHEEL_W, 0.030), (WHEEL_W, 0.0)]
    spare = [(0.0, 0.0), (0.0, 0.024), (0.004, 0.024), (0.004, WHEEL_R), (0.036, WHEEL_R), (0.036, 0.024), (0.040, 0.024), (0.040, 0.0)]
    for end, cx, wb in (("front", CASTOR_X, "wheels-front"), ("rear", -CASTOR_X, "wheels-rear")):
        ax = cx - TRAIL
        step = (0.0, 0.0, 2 * CASTOR_Z)
        parts.append(P(box(f"castor-{end}-plate", "trunk", "zinc-steel", "detail", TONE["zinc"], cx - 0.0525, cx + 0.0525, A["y0"] - 0.004, A["y0"], -CASTOR_Z - 0.0425, -CASTOR_Z + 0.0425, sheet=True), "castors", along=(2, step), struct=("trunk", "member")))
        parts.append(P(turned(f"castor-{end}-head", "trunk", "zinc-steel", "detail", TONE["zinc"], (cx, 0.108, -CASTOR_Z), (cx, A["y0"] - 0.004, -CASTOR_Z), 0.036), "castors", along=(2, step), struct=("trunk", "member")))
        for name, zc in (("r", -CASTOR_Z), ("l", CASTOR_Z)):
            parts.append(P(prism_z(f"castor-{end}-{name}-fork", "trunk", "zinc-steel", "detail", TONE["zinc"] - 0.1, fork_side(cx), zc - 0.022, zc - 0.0195, sheet=True), "castors", along=(2, (0.0, 0.0, 0.0415)), struct=("trunk", "member")))
        parts.append(P(turned(f"castor-{end}-axle", "trunk", "zinc-steel", "detail", TONE["zinc"], (ax, WHEEL_R, -CASTOR_Z - 0.025), (ax, WHEEL_R, -CASTOR_Z + 0.025), 0.006), "castors", along=(2, step), struct=("trunk", "member")))
        if end == "front":
            parts.append(P(box("castor-front-brake", "trunk", "zinc-steel", "detail", TONE["zinc"] + 0.1, cx + 0.020, cx + 0.070, 0.096, 0.108, -CASTOR_Z - 0.014, -CASTOR_Z + 0.014), "castors", along=(2, step)))
            parts.append(P(turned("wheel-front", wb, "wheel-pu", "body", TONE["wheel"], (ax, WHEEL_R, -CASTOR_Z - WHEEL_W / 2), (ax, WHEEL_R, -CASTOR_Z + WHEEL_W / 2), tread), "castors", along=(2, step), struct=(wb, "member")))
        else:
            parts.append(P(turned("wheel-rear-spare", wb, "wheel-rubber", "body", TONE["spare"], (ax, WHEEL_R, -CASTOR_Z - 0.020), (ax, WHEEL_R, -CASTOR_Z + 0.020), spare), "castors", struct=(wb, "member")))
            parts.append(P(turned("wheel-rear-left", wb, "wheel-pu", "body", TONE["wheel"], (ax, WHEEL_R, CASTOR_Z - WHEEL_W / 2), (ax, WHEEL_R, CASTOR_Z + WHEEL_W / 2), tread), "castors", struct=(wb, "member")))
    return parts


def foam_parts(s):
    """🧽️ The polyethylene foam on the floor and under the lid of the small case, seen when it is open: 20 mm, at 1:200 thickened to 30 mm, at 1:500 one 75 mm block on the floor."""
    c = coarse_case(C, s)
    t = {50: 0.02, 100: 0.02, 200: 0.03, 500: 0.075}[s]
    weave = {view: "foam" for view in ("front", "plan")}
    floor = P(box("c-foam-floor", "case-c", "pe-foam", "body", TONE["foam"], c["x0"] + PLY, c["x1"] - PLY, c["y0"] + PLY, c["y0"] + PLY + t, c["z0"] + PLY, c["z1"] - PLY), "lining", views="p", cast="p", hatch=weave, tone2d=0.42)
    if s == 500:
        return [floor]
    return [floor, P(box("c-foam-lid", "lid-c", "pe-foam", "body", TONE["foam"], c["x0"] + PLY, c["x1"] - PLY, c["y1"] - PLY - t, c["y1"] - PLY, c["z0"] + PLY, c["z1"] - PLY), "lining", views="fp", cast="fp", hatch=weave, tone2d=0.42)]


def coarse_case(c, s):
    """🪜️ The case as it stands at a coarse scale: without ball corners it sits directly on the lid below."""
    return c if s < 500 or c is A else {**c, "y0": A["y1"]}


def edging_100(p, b, bl, c):
    """🪟️ 1:100 edging of one case: three bands of 30 mm standing 3 mm proud (bottom, joint, top), four corner posts per bone and the eight ball corners."""
    g = 0.003
    parts = [
        P(tube(f"{p}-bottom-band", b, "aluminium", "detail", TONE["alu"], c, c["y0"], c["y0"] + 0.03, g, g), "edging", views="ef"),
        *lid_profile(p, b, bl, c, 0.025, g),
        P(tube(f"{p}-top-band", bl, "aluminium", "detail", TONE["alu"], c, c["y1"] - 0.03, c["y1"] + g, 0.03 + g, g), "edging", cast=seen(p, "fp"), custom={"plan": ring_path(c, g, 0.03)}),
    ]
    for name, ix, iz in CORNERS:
        cx, cz, sx, sz = corner_of(c, ix, iz)
        post = [(cx - sx * g, cz - sz * g), (cx + sx * 0.03, cz - sz * g), (cx + sx * 0.03, cz + sz * 0.03), (cx - sx * g, cz + sz * 0.03)]
        if p == "c":
            post[2:3] = [(cx + sx * 0.03, cz + sz * BALL_CUT), (cx + sx * BALL_CUT, cz + sz * BALL_CUT), (cx + sx * BALL_CUT, cz + sz * 0.03)]
        parts.append(P(prism_y(f"{p}-base-angle-{name}", b, "aluminium", "detail", TONE["alu"], post, c["y0"] + 0.03, c["yj"] - 0.025), "edging", views="ef"))
        if c["y1"] - c["yj"] - 0.055 >= 0.015:
            parts.append(P(prism_y(f"{p}-lid-angle-{name}", bl, "aluminium", "detail", TONE["alu"], post, c["yj"] + 0.025, c["y1"] - 0.03), "edging", views="ef" + seen(p, "p"), cast=seen(p, "fp")))
        bx, bz = cx + sx * BALL_IN, cz + sz * BALL_IN
        parts.append(P(corner_ball(p, f"{p}-ball-bottom-{name}", b, (bx, c["y0"] + BALL_IN, bz), (sx, 1, sz), 18, 6), "fittings", views="ef" + seen(p, "p"), cast="p", struct=(b, "member")))
        parts.append(P(corner_ball(p, f"{p}-ball-top-{name}", bl, (bx, c["y1"] - BALL_IN, bz), (sx, -1, sz), 18, 6), "fittings", cast=seen(p, "fp")))
    return parts


def hardware_100(p, b, bl, c):
    """🦋️ 1:100 hardware: each latch as dish and keeper sheets, each handle as its dish sheet; wings, grips and hinge knuckles are below 15 mm and left out."""
    parts = []
    face, places, half, below, above = LATCHES[p]
    for i, at in enumerate(places):
        parts.append(P(plate_on(f"{p}-latch-{i + 1}-dish", b, "zinc-steel", TONE["dish"], c, face, at, c["yj"] - below, c["yj"], half, 0.003, 0.005, sheet=True), "fittings"))
        parts.append(P(plate_on(f"{p}-latch-{i + 1}-keeper", bl, "zinc-steel", TONE["dish"], c, face, at, c["yj"], c["yj"] + above, half, 0.003, 0.005, sheet=True), "fittings", cast=seen(p, "fp")))
    for i, (hface, at) in enumerate(HANDLES[p]):
        y = c["y0"] + HANDLE_Y[p]
        parts.append(P(plate_on(f"{p}-handle-{i + 1}-dish", b, "zinc-steel", TONE["dish"], c, hface, at, y - 0.0525, y + 0.0525, 0.075, 0.0, 0.002, sheet=True), "fittings"))
    return parts


def castors_coarse(s):
    """🛞️ Castors of the coarse scales: one housing block for plate, head and fork over each wheel; at 1:500 housing and wheel are widened to the 75 mm feature."""
    parts = []
    h0 = {100: 0.070, 200: 0.085, 500: 0.053}[s]
    hx = {100: (-0.045, 0.040), 200: (-0.050, 0.045), 500: (-0.0625, 0.0425)}[s]
    hz = {100: 0.0225, 200: 0.0425, 500: 0.0425}[s]
    ww = {100: WHEEL_W, 200: WHEEL_W, 500: 0.075}[s]
    for end, cx, wb in (("front", CASTOR_X, "wheels-front"), ("rear", -CASTOR_X, "wheels-rear")):
        ax = cx - TRAIL
        step = (0.0, 0.0, 2 * CASTOR_Z)
        parts.append(P(box(f"castor-{end}-housing", "trunk", "zinc-steel", "body", TONE["zinc"], cx + hx[0], cx + hx[1], h0, A["y0"], -CASTOR_Z - hz, -CASTOR_Z + hz), "castors", along=(2, step), struct=("trunk", "member")))
        if end == "front" or s >= 200:
            parts.append(P(turned(f"wheel-{end}", wb, "wheel-pu", "body", TONE["wheel"], (ax, WHEEL_R, -CASTOR_Z - ww / 2), (ax, WHEEL_R, -CASTOR_Z + ww / 2), WHEEL_R), "castors", along=(2, step), struct=(wb, "member")))
        else:
            parts.append(P(turned("wheel-rear-spare", wb, "wheel-rubber", "body", TONE["spare"], (ax, WHEEL_R, -CASTOR_Z - 0.020), (ax, WHEEL_R, -CASTOR_Z + 0.020), WHEEL_R), "castors", struct=(wb, "member")))
            parts.append(P(turned("wheel-rear-left", wb, "wheel-pu", "body", TONE["wheel"], (ax, WHEEL_R, CASTOR_Z - ww / 2), (ax, WHEEL_R, CASTOR_Z + ww / 2), WHEEL_R), "castors", struct=(wb, "member")))
    return parts


def edging_200(p, b, bl, c):
    """🪟️ 1:200 edging of one case: four bands of 30 mm standing 3 mm proud (bottom, both sides of the joint, top) and the eight ball corners; the upright angles are left to the box edge."""
    g = 0.003
    parts = [
        P(tube(f"{p}-bottom-band", b, "aluminium", "detail", TONE["alu"], c, c["y0"], c["y0"] + 0.03, g, g), "edging", views="ef"),
        *lid_profile(p, b, bl, c, 0.03, g),
        P(tube(f"{p}-top-band", bl, "aluminium", "detail", TONE["alu"], c, c["y1"] - 0.03, c["y1"] + g, 0.03 + g, g), "edging", cast=seen(p, "fp"), custom={"plan": ring_path(c, g, 0.03)}),
    ]
    for name, ix, iz in CORNERS:
        cx, cz, sx, sz = corner_of(c, ix, iz)
        bx, bz = cx + sx * BALL_IN, cz + sz * BALL_IN
        parts.append(P(corner_ball(p, f"{p}-ball-bottom-{name}", b, (bx, c["y0"] + BALL_IN, bz), (sx, 1, sz), 12, 5), "fittings", views="ef" + seen(p, "p"), cast="p"))
        parts.append(P(corner_ball(p, f"{p}-ball-top-{name}", bl, (bx, c["y1"] - BALL_IN, bz), (sx, -1, sz), 12, 5), "fittings", cast=seen(p, "fp")))
    return parts


GROW_500 = 0.011


def case_500(p, b, bl, c):
    """📦️ 1:500 case: the box outline widened by 11 mm on every side so that it takes ball corners and hardware in, hollow, divided at the lid joint; a band ring at bottom and top, each latch and handle as one sheet."""
    g = GROW_500
    parts = [
        P(tube(f"{p}-base-walls", b, "laminate-ply", "body", TONE["ply"], c, c["y0"], c["yj"], g + PLY, g), "panels", struct=(b, "member"), cast=seen(p, "p")),
        P(box(f"{p}-base-floor", b, "laminate-ply", "body", TONE["ply"], c["x0"] + PLY, c["x1"] - PLY, c["y0"], c["y0"] + PLY, c["z0"] + PLY, c["z1"] - PLY, sheet=True), "panels", views="", struct=(b, "member")),
        P(tube(f"{p}-lid-walls", bl, "laminate-ply", "body", TONE["ply"], c, c["yj"], c["y1"], g + PLY, g), "panels", struct=(bl, "member"), cast=seen(p, "f")),
        P(box(f"{p}-lid-top", bl, "laminate-ply", "body", TONE["ply"], c["x0"] + PLY, c["x1"] - PLY, c["y1"] - PLY, c["y1"], c["z0"] + PLY, c["z1"] - PLY, sheet=True), "panels", views=seen(p, "fp"), struct=(bl, "member"), cast="fp"),
        P(tube(f"{p}-bottom-band", b, "aluminium", "body", TONE["alu"], c, c["y0"], c["y0"] + 0.03, 0.002, g + 0.002), "edging", views="ef"),
        P(tube(f"{p}-top-band", bl, "aluminium", "body", TONE["alu"], c, c["y1"] - 0.03, c["y1"], 0.002, g + 0.002), "edging", views="ef", cast=seen(p, "f")),
    ]
    face, places, half, below, above = LATCHES[p]
    for i, at in enumerate(places):
        parts.append(P(plate_on(f"{p}-latch-{i + 1}-dish", b, "zinc-steel", TONE["dish"], c, face, at, c["yj"] - below, c["yj"] + (0.0 if p == "c" else above), half, g, g + 0.002, sheet=True), "fittings"))
    for i, (hface, at) in enumerate(HANDLES[p]):
        y = c["y0"] + HANDLE_Y[p]
        parts.append(P(plate_on(f"{p}-handle-{i + 1}-dish", b, "zinc-steel", TONE["dish"], c, hface, at, y - 0.0525, y + 0.0525, 0.075, g, g + 0.002, sheet=True), "fittings"))
    return parts


PARTS = {}
BONES_OF = {"a": ("trunk", "trunk"), "b": ("case-b", "case-b"), "c": ("case-c", "lid-c")}


def all_parts(s):
    """🗃️ Every part of the asset at scale 1:s."""
    if s in PARTS:
        return PARTS[s]
    parts = []
    for p in ("a", "b", "c"):
        b, bl = BONES_OF[p]
        c = coarse_case(CASES[p], s)
        if s == 500:
            parts += case_500(p, b, bl, c) + (foam_parts(s) if p == "c" else [])
            continue
        parts += shell_parts(p, b, bl, c, {50: 0.022, 100: 0.025, 200: 0.03}[s])
        if s == 50:
            parts += edging_50(p, b, bl, c) + hardware_50(p, b, bl, c)
        elif s == 100:
            parts += edging_100(p, b, bl, c) + hardware_100(p, b, bl, c)
        else:
            parts += edging_200(p, b, bl, c) + hardware_100(p, b, bl, c)
    if s == 50:
        parts += castors_50() + foam_parts(s)
        parts.append(P(box("a-tape-remains", "trunk", "tape", "texture", 0.6, 0.06, 0.15, A["y1"], A["y1"] + 0.0015, -0.11, -0.062, texture=True, sheet=True), "panels", views=""))
    else:
        parts += castors_coarse(s)
        if s < 500:
            parts += foam_parts(s)
    PARTS[s] = parts
    return parts

VIEW_SCORE = {"elevation": lambda pts: -min(p[2] for p in pts), "front": lambda pts: max(p[0] for p in pts), "plan": lambda pts: max(p[1] for p in pts)}


LID_LAYERS = {"front": ("c-lid-top", "c-top-flange", "c-foam-lid", "c-lid-walls", "c-joint-band-lid", "c-top-band", "c-lid-angle", "c-latch", "c-ball-top"),
              "plan": ("c-foam-lid", "c-joint-band-lid", "c-lid-walls", "c-lid-angle", "c-lid-top", "c-top-band", "c-top-flange", "c-latch", "c-ball-top")}


LATCH_FACE = {50: (0.0, PROUD, 0.022, 0.028), 100: (0.0, 0.003, 0.025, 0.03), 200: (0.0, 0.003, 0.03, 0.03), 500: (GROW_500, GROW_500 + 0.002, 0.0, 0.03)}


def lid_from_above(scale):
    """🔝️ What the plan sees of the lid of the small case once it stands open: its latch wall on top with the lid profile and the top band as strips of their own, and the hinge wall deep in the hollow; closed, all of it lies under the lid top."""
    skin, metal, joint, top = LATCH_FACE[scale]
    c = coarse_case(C, scale)
    y0, y1, z0, z1 = c["yj"] + joint, c["y1"], c["z0"] - skin, c["z1"] + skin
    dots = "hexaboard" if scale <= 100 else None
    plate = lambda sid, z, x0, x1, ya, yb, grow, region, material, tone, hatch=None: slab(sid, "lid-c", "body" if scale > 50 else "detail", z, x0, x1, ya, yb, c["z0"] - grow, c["z1"] + grow, region, material, tone, hatch)
    out = [plate("c-hinge-wall-inside", 4.94, c["x0"] - skin, c["x0"] + PLY, y0, y1, skin, "panels", "laminate-ply", TONE["ply"]),
           plate("c-latch-wall", 4.95, c["x1"] - PLY, c["x1"] + skin, y0, y1, skin, "panels", "laminate-ply", TONE["ply"], dots),
           plate("c-latch-wall-top-band", 4.96, c["x1"] + skin, c["x1"] + metal, y1 - top, y1, metal, "edging", "aluminium", TONE["alu"])]
    if joint:
        out.append(plate("c-latch-wall-joint-band", 4.97, c["x1"], c["x1"] + metal, c["yj"], y0, metal, "edging", "aluminium", TONE["alu"]))
    return out


def layer(sid, bone, view):
    """🪜️ The hand-set paint order of the parts the small case shows only when it is open, judged on the closed case: its lid from the inside to the skin, the corners on its hinge side behind everything seen from ahead, and its lower ball corners under the foam floor; nothing for every other part."""
    if view == "plan" and sid.startswith("c-ball-bottom"):
        return 4.5
    if bone != "lid-c" or view == "elevation":
        return None
    if view == "front" and sid in ("c-ball-top-rr", "c-ball-top-rl", "c-lid-angle-rr", "c-lid-angle-rl"):
        return 3.3
    return {"front": 4.16, "plan": 4.99}[view] + 0.004 * next(i for i, name in enumerate(LID_LAYERS[view]) if sid.startswith(name))


def swept(bone, world):
    """🌀️ The side profile of a part on a turning bone with its lateral span, so that front and plan follow the bone at every pose."""
    ring = [list(p) for p in hull([tuple(q) for q in elev(bone, [(p[0], p[1]) for p in world])])]
    return {"kind": "poly", "points": ring, "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": r5(min(p[2] for p in world)), "z1": r5(max(p[2] for p in world))}}


def shapes_of_part(part, scale, counters):
    """✏️ The filled outline of every copy of one part in the side elevation, the front elevation and the plan."""
    s = part["solid"]
    bone = s["bone"]
    out = {"elevation": [], "front": [], "plan": []}
    role = part["role2d"] or ("detail" if s["role"] == "detail" and scale == 50 else "body")
    tone = part["tone2d"] if part["tone2d"] is not None else s["tone"]
    for view, key in (("elevation", "e"), ("front", "f"), ("plan", "p")):
        if key not in part["views"]:
            continue
        for index, world in enumerate(part["copies"]):
            sid = s["id"] if len(part["copies"]) == 1 else f"{s['id']}-{index + 1}"
            counters[view] += 1
            hand = layer(sid, bone, view)
            depth = round((3.0 + VIEW_SCORE[view](world) * 2.0 if hand is None else hand) + counters[view] * (1e-4 if hand is None else 1e-6), 6)
            shape = {"id": sid, "bone": bone, "role": role, "z": depth, "filled": True, "tone": tone, "material": s["material"], "region": part["region"]}
            if part["hatch"] and part["hatch"].get(view) and scale <= 100:
                shape["hatch"] = part["hatch"][view]
            if key in part["cast"] and scale == 50 and "-keeper" in sid:
                shape.update(swept(bone, [(max(p[0], C["x1"] + PROUD), p[1], p[2]) for p in world]))
            elif key in part["cast"]:
                shape.update({"kind": "body", "of": [s["id"]]})
            elif view in part["custom"]:
                shape.update(part["custom"][view])
            elif view == "elevation":
                shape.update({"kind": "poly", "points": [list(p) for p in hull([tuple(q) for q in elev(bone, [(p[0], p[1]) for p in world])])], "closed": True})
            elif bone in TURNING:
                shape.update(swept(bone, world))
            elif view == "front":
                shape.update({"kind": "poly", "points": [[r5(p[0]), r5(p[1])] for p in hull([(p[2], p[1]) for p in world])], "closed": True})
            else:
                shape.update({"kind": "poly", "points": [[r5(p[0]), r5(p[1])] for p in hull([(p[0], p[2]) for p in world])], "closed": True})
            out[view].append(shape)
    return out


def stroke(sid, bone, role, z, pts, region, material, tone=0.3, closed=False, filled=False, pen=None, hatch=None):
    """〰️ A hand-drawn stroke or patch."""
    d = {"id": sid, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone, "region": region, "material": material, "kind": "poly", "points": [[r5(p[0]), r5(p[1])] for p in pts], "closed": closed}
    if pen is not None:
        d["penMm"] = pen
    if hatch:
        d["hatch"] = hatch
    return d


def slab(sid, bone, role, z, x0, x1, y0, y1, z0, z1, region, material, tone, hatch=None):
    """🧈️ A filled patch on a turning bone: its side profile in world rest coordinates with its lateral span."""
    d = stroke(sid, bone, role, z, elev(bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]), region, material, tone=tone, closed=True, filled=True, hatch=hatch)
    d["solid"] = {"kind": "extruded", "sweep": "w", "z0": r5(z0), "z1": r5(z1)}
    return d


def circle(cx, cy, r, n=20):
    """⭕️ A polygon around a circle."""
    return [(cx + r * math.cos(2 * math.pi * i / n), cy + r * math.sin(2 * math.pi * i / n)) for i in range(n)]


SEGMENTS = {"0": "abcdef", "1": "bc", "2": "abged", "3": "abgcd", "4": "fgbc", "5": "afgcd", "6": "afgedc", "7": "abc", "8": "abcdefg", "9": "abfgcd"}


def stencil(text, x, y, h, gap=0.04):
    """🔢️ Stencilled digits as their painted bars with the bridges of the stencil left open: rectangles (x0, y0, x1, y1), the first digit starting at (x, y), `h` high."""
    w, s, g = 0.55 * h, 0.14 * h, gap * h
    bars = []
    for i, ch in enumerate(text):
        ox = x + i * (w + 0.22 * h)
        seg = {"a": (s + g, h - s, w - s - g, h), "d": (s + g, 0, w - s - g, s), "g": (s + g, h / 2 - s / 2, w - s - g, h / 2 + s / 2),
               "f": (0, h / 2 + g, s, h - g), "b": (w - s, h / 2 + g, w, h - g), "e": (0, g, s, h / 2 - g), "c": (w - s, g, w, h / 2 - g)}
        for k in SEGMENTS[ch]:
            a = seg[k]
            bars.append((ox + a[0], y + a[1], ox + a[2], y + a[3]))
    return bars


def arrow(x, y, w, h):
    """⬆️ A stencilled arrow pointing up: the outline from the foot of the shaft around the head."""
    return [(x - w * 0.18, y), (x + w * 0.18, y), (x + w * 0.18, y + h * 0.55), (x + w * 0.5, y + h * 0.55), (x, y + h), (x - w * 0.5, y + h * 0.55), (x - w * 0.18, y + h * 0.55)]


def butterfly(cx, cy, k):
    """🦋️ The wing of a butterfly latch, `k` times its 60 mm span."""
    return [(cx + dx * k, cy + dy * k) for dx, dy in ((-0.030, 0.014), (-0.006, 0.005), (0.006, 0.005), (0.030, 0.014), (0.030, -0.014), (0.006, -0.005), (-0.006, -0.005), (-0.030, -0.014))]


def detail_strokes(scale):
    """🖊️ The hand-drawn line work of one scale, view by view (marks on the trunk lid lie under the cases on it, marks on the upper case under the small case ahead of it): latch dishes and wings, handle recesses and grips, rivet rows, stencilled numbers and arrows, label ghosts, tape remains, scratches and scuffs."""
    out = {"elevation": [], "front": [], "plan": []}
    e, f, pl = out["elevation"], out["front"], out["plan"]
    if scale == 500:
        return out
    ea = lambda pts: elev("trunk", pts)
    eb = lambda pts: elev("case-b", pts)
    ec = lambda pts: elev("case-c", pts)
    fr = lambda pts: pts
    n = [0]

    def add(view, sid, bone, role, pts, region, material, **kw):
        n[0] += 1
        under = 4.49 if view is pl and bone == "trunk" else 3.2 if view is f and bone == "case-b" else 9.0
        view.append(stroke(sid, bone, role, round(under + n[0] * (1e-3 if under == 9.0 else 1e-5), 5), pts, region, material, **kw))

    def box2(x0, y0, x1, y1):
        return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]

    if scale == 200:
        for i, at in enumerate(LATCHES["a"][1]):
            add(e, f"a-latch-{i + 1}-mark", "trunk", "detail", ea(box2(at - 0.086, A["yj"] - 0.077, at + 0.086, A["yj"] + 0.05)), "fittings", "zinc-steel", tone=0.5, closed=True, filled=True)
        for i, at in enumerate(LATCHES["b"][1]):
            add(e, f"b-latch-{i + 1}-mark", "case-b", "detail", eb(box2(at - 0.054, B["yj"] - 0.061, at + 0.054, B["yj"] + 0.041)), "fittings", "zinc-steel", tone=0.5, closed=True, filled=True)
        add(e, "c-handle-mark", "case-c", "detail", ec(box2(0.295, A["y1"] + 0.04, 0.445, A["y1"] + 0.14)), "fittings", "zinc-steel", tone=0.5, closed=True, filled=True)
        for i, at in enumerate(LATCHES["c"][1]):
            add(f, f"c-latch-{i + 1}-mark", "case-c", "detail", fr(box2(at - 0.054, C["yj"] - 0.061, at + 0.054, C["yj"])), "fittings", "zinc-steel", tone=0.5, closed=True, filled=True)
        for i, at in enumerate((-0.14, 0.14)):
            add(f, f"a-handle-{i + 1}-mark", "trunk", "detail", fr(box2(at - 0.075, A["y0"] + 0.2175, at + 0.075, A["y0"] + 0.3225)), "fittings", "zinc-steel", tone=0.5, closed=True, filled=True)
        add(pl, "b-hinge-edge", "case-b", "detail", [(B["x0"] + 0.03, B["z1"] - 0.02), (B["x1"] - 0.03, B["z1"] - 0.02)], "edging", "aluminium", tone=0.7)
        add(pl, "a-hinge-edge", "trunk", "detail", [(B["x1"] + 0.03, A["z1"] - 0.02), (C["x0"] - 0.03, A["z1"] - 0.02)], "edging", "aluminium", tone=0.7)
        add(pl, "b-lid-field", "case-b", "detail", box2(B["x0"] + 0.04, B["z0"] + 0.04, B["x1"] - 0.04, B["z1"] - 0.04), "panels", "laminate-ply", tone=0.3, closed=True)
        return out

    fine = scale == 50
    for p, bone, c, m in (("a", "trunk", A, ea), ("b", "case-b", B, eb)):
        face, places, half, below, above = LATCHES[p]
        for i, at in enumerate(places):
            add(e, f"{p}-latch-{i + 1}-recess", bone, "detail", m(box2(at - half + 0.012, c["yj"] - below + 0.012, at + half - 0.012, c["yj"] - 0.006)), "fittings", "zinc-steel", tone=0.1, closed=True, filled=True)
            if fine:
                add(e, f"{p}-latch-{i + 1}-wing-mark", bone, "detail", m(butterfly(at, c["yj"] - below * 0.5, half / 0.054 * 0.82)), "fittings", "zinc-steel", tone=0.85, closed=True, filled=True)
                add(e, f"{p}-latch-{i + 1}-hook", bone, "texture", m([(at, c["yj"] - below * 0.5 + 0.01), (at, c["yj"] + above - 0.012)]), "fittings", "zinc-steel", tone=0.2)
                add(e, f"{p}-latch-{i + 1}-catch", bone, "texture", m([(at - 0.016, c["yj"] + above - 0.012), (at + 0.016, c["yj"] + above - 0.012)]), "fittings", "zinc-steel", tone=0.2)
    y = C["y0"] + HANDLE_Y["c"]
    add(e, "c-handle-recess", "case-c", "detail", ec(box2(0.37 - 0.062, y - 0.040, 0.37 + 0.062, y + 0.040)), "fittings", "zinc-steel", tone=0.1, closed=True, filled=True)
    if fine:
        add(e, "c-handle-bail", "case-c", "texture", ec([(0.37 - 0.05, y + 0.03), (0.37 - 0.05, y - 0.024), (0.37 + 0.05, y - 0.024), (0.37 + 0.05, y + 0.03)]), "fittings", "grip-pvc", tone=0.75)
    h7 = 0.12 if fine else 0.13
    for i, bar in enumerate(stencil("07", -0.10, A["y0"] + 0.17, h7, 0.04 if fine else 0.0)):
        add(e, f"a-stencil-07-{i + 1}", "trunk", "texture" if fine else "detail", ea(box2(*bar)), "panels", "stencil-paint", tone=0.88, closed=True, filled=True)
    hb = 0.10 if fine else 0.11
    for i, bar in enumerate(stencil("12", -0.335, B["y0"] + 0.09, hb, 0.04 if fine else 0.0)):
        add(e, f"b-stencil-12-{i + 1}", "case-b", "texture" if fine else "detail", eb(box2(*bar)), "panels", "stencil-paint", tone=0.88, closed=True, filled=True)
    add(e, "a-label-ghost", "trunk", "texture", ea([(-0.56, A["y0"] + 0.10), (-0.44, A["y0"] + 0.10), (-0.44, A["y0"] + 0.19), (-0.56, A["y0"] + 0.19)]), "panels", "tape", tone=0.3, closed=True, filled=True)
    add(e, "a-scratch-long", "trunk", "texture", ea([(-0.50, A["y0"] + 0.06), (-0.30, A["y0"] + 0.075), (0.02, A["y0"] + 0.068), (0.22, A["y0"] + 0.082)]), "panels", "laminate-ply", tone=0.55)
    for i, at in enumerate((-0.14, 0.14)):
        ya = A["y0"] + HANDLE_Y["a"]
        add(f, f"a-handle-{i + 1}-recess", "trunk", "detail", fr(box2(at - 0.062, ya - 0.040, at + 0.062, ya + 0.040)), "fittings", "zinc-steel", tone=0.1, closed=True, filled=True)
        if fine:
            add(f, f"a-handle-{i + 1}-bail", "trunk", "texture", fr([(at - 0.05, ya + 0.03), (at - 0.05, ya - 0.024), (at + 0.05, ya - 0.024), (at + 0.05, ya + 0.03)]), "fittings", "grip-pvc", tone=0.75)
    for i, at in enumerate(LATCHES["c"][1]):
        add(f, f"c-latch-{i + 1}-recess", "case-c", "detail", fr(box2(at - 0.042, C["yj"] - 0.049, at + 0.042, C["yj"] - 0.006)), "fittings", "zinc-steel", tone=0.1, closed=True, filled=True)
        if fine:
            add(f, f"c-latch-{i + 1}-wing-mark", "case-c", "detail", fr(butterfly(at, C["yj"] - 0.0305, 0.82)), "fittings", "zinc-steel", tone=0.85, closed=True, filled=True)
    for i, bar in enumerate(stencil("03", -0.046 if fine else -0.071, C["y0"] + (0.045 if fine else 0.034), 0.07 if fine else 0.108, 0.04 if fine else 0.0)):
        add(f, f"c-stencil-03-{i + 1}", "case-c", "texture" if fine else "detail", fr(box2(*bar)), "panels", "stencil-paint", tone=0.88, closed=True, filled=True)
    add(f, "a-end-scratch", "trunk", "texture", fr([(-0.24, A["y0"] + 0.09), (-0.05, A["y0"] + 0.12), (0.10, A["y0"] + 0.105)]), "panels", "laminate-ply", tone=0.55)
    add(pl, "b-tape-strip", "case-b", "texture", [(-0.40, -0.10), (-0.22, -0.085), (-0.222, -0.040), (-0.402, -0.055)], "panels", "tape", tone=0.6, closed=True, filled=True)
    add(pl, "a-tape-remains-mark", "trunk", "texture", box2(0.06, -0.11, 0.15, -0.062), "panels", "tape", tone=0.6, closed=True, filled=True)
    pl.append(slab("c-label-ghost", "lid-c", "texture", 9.9, 0.24, 0.36, C["y1"], C["y1"] + 0.001, 0.02, 0.16, "panels", "tape", 0.3))
    pl.append(stroke("c-foam-pressed", "case-c", "texture", 4.6, [(0.225, -0.195), (0.235, -0.205), (0.47, -0.205), (0.48, -0.195), (0.48, 0.10), (0.43, 0.15), (0.43, 0.19), (0.42, 0.20), (0.285, 0.20), (0.275, 0.19), (0.275, 0.15), (0.225, 0.10)], "lining", "pe-foam", tone=0.3, closed=True, filled=True))
    if not fine:
        add(pl, "b-scratch", "case-b", "texture", [(-0.50, 0.12), (-0.30, 0.15), (-0.12, 0.13)], "panels", "laminate-ply", tone=0.55)
        return out

    for i, (ax_, ay) in enumerate(((0.47, A["y0"] + 0.20), (0.54, A["y0"] + 0.20))):
        add(e, f"a-stencil-arrow-{i + 1}", "trunk", "texture", ea(arrow(ax_, ay, 0.05, 0.14)), "panels", "stencil-paint", tone=0.88, closed=True, filled=True)
    add(e, "a-label-rest", "trunk", "texture", ea([(-0.56, A["y0"] + 0.155), (-0.50, A["y0"] + 0.16), (-0.485, A["y0"] + 0.19), (-0.56, A["y0"] + 0.19)]), "panels", "tape", tone=0.82, closed=True, filled=True)
    add(e, "a-lid-tape", "trunk", "texture", ea([(-0.20, A["yj"] + 0.052), (-0.07, A["yj"] + 0.058), (-0.072, A["yj"] + 0.092), (-0.202, A["yj"] + 0.086)]), "panels", "tape", tone=0.6, closed=True, filled=True)
    for i, (x0, y0, x1, y1, x2, y2) in enumerate(((-0.52, 0.045, -0.40, 0.052, -0.33, 0.040), (0.10, 0.31, 0.19, 0.35, 0.24, 0.345), (-0.26, 0.38, -0.20, 0.33, -0.19, 0.29), (0.30, 0.05, 0.42, 0.06, 0.55, 0.048), (-0.05, 0.10, 0.04, 0.115, 0.07, 0.14))):
        add(e, f"a-scratch-{i + 1}", "trunk", "texture", ea([(x0, A["y0"] + y0), (x1, A["y0"] + y1), (x2, A["y0"] + y2)]), "panels", "laminate-ply", tone=0.55)
    for i in range(9):
        x = -0.54 + 0.135 * i
        add(e, f"a-kick-scuff-{i + 1}", "trunk", "texture", ea([(x, A["y0"] + 0.034), (x + 0.03 + 0.008 * (i % 3), A["y0"] + 0.036 + 0.004 * (i % 2))]), "panels", "laminate-ply", tone=0.5)
    for i, (x0, y0, x1, y1) in enumerate(((-0.52, 0.22, -0.46, 0.25), (-0.10, 0.04, -0.03, 0.05), (-0.16, 0.26, -0.13, 0.20))):
        add(e, f"b-scratch-{i + 1}", "case-b", "texture", eb([(x0, B["y0"] + y0), ((x0 + x1) / 2, B["y0"] + (y0 + y1) / 2 + 0.006), (x1, B["y0"] + y1)]), "panels", "laminate-ply", tone=0.55)
    add(e, "b-label-ghost", "case-b", "texture", eb(box2(-0.53, B["yj"] + 0.028, -0.44, B["yj"] + 0.066)), "panels", "tape", tone=0.3, closed=True, filled=True)
    for i, (x0, y0, x1, y1) in enumerate(((0.19, 0.045, 0.27, 0.035), (0.46, 0.12, 0.53, 0.10))):
        add(e, f"c-scratch-{i + 1}", "case-c", "texture", ec([(x0, C["y0"] + y0), (x1, C["y0"] + y1)]), "panels", "laminate-ply", tone=0.55)
    rows = lambda c: (c["y0"] + 0.014, c["yj"] - 0.011, c["yj"] + 0.011, c["y1"] - 0.014)
    for p, bone, c, m, xs in (("a", "trunk", A, ea, [-0.55 + 0.1 * i for i in range(12)]), ("b", "case-b", B, eb, [-0.52 + 0.1 * i for i in range(6)]), ("c", "case-c", C, ec, [0.22 + 0.1 * i for i in range(4)])):
        skip = [(at, LATCHES[p][2]) for at in LATCHES[p][1]] if LATCHES[p][0] == "z-" else []
        for j, yr in enumerate(rows(c)):
            if p == "c" and j >= 2:
                continue
            for i, x in enumerate(xs):
                if j in (1, 2) and any(abs(x - at) < half + 0.005 for at, half in skip):
                    continue
                add(e, f"{p}-rivet-{j + 1}-{i + 1}", bone, "texture", m(circle(x, yr, 0.004, 6)), "edging", "aluminium", tone=0.35, closed=True, filled=True)
    for j, yr in enumerate(rows(C)[2:]):
        for i in range(4):
            add(e, f"c-lid-rivet-{j + 1}-{i + 1}", "lid-c", "texture", elev("lid-c", circle(0.22 + 0.1 * i, yr, 0.004, 6)), "edging", "aluminium", tone=0.35, closed=True, filled=True)
    for j, yr in enumerate(rows(C)[:2]):
        for i in range(6):
            z = -0.23 + 0.092 * i
            if j == 1 and any(abs(z - at) < 0.06 for at in LATCHES["c"][1]):
                continue
            add(f, f"c-front-rivet-{j + 1}-{i + 1}", "case-c", "texture", fr(circle(z, yr, 0.004, 6)), "edging", "aluminium", tone=0.35, closed=True, filled=True)
    for j, yr in enumerate(rows(A)):
        for i in range(6):
            add(f, f"a-end-rivet-{j + 1}-{i + 1}", "trunk", "texture", fr(circle(-0.25 + 0.1 * i, yr, 0.004, 6)), "edging", "aluminium", tone=0.35, closed=True, filled=True)
    for j, yr in enumerate(rows(B)[2:]):
        for i in range(5):
            add(f, f"b-end-rivet-{j + 1}-{i + 1}", "case-b", "texture", fr(circle(-0.2 + 0.1 * i, yr, 0.004, 6)), "edging", "aluminium", tone=0.35, closed=True, filled=True)
    for i, at in enumerate(LATCHES["c"][1]):
        add(f, f"c-latch-{i + 1}-hook", "case-c", "texture", fr([(at, C["yj"] - 0.022), (at, C["yj"] - 0.002)]), "fittings", "zinc-steel", tone=0.2)
    for i, (z0, y0, z1, y1) in enumerate(((0.05, 0.40, 0.20, 0.43), (-0.26, 0.05, -0.12, 0.04), (0.14, 0.06, 0.27, 0.075))):
        add(f, f"a-end-scratch-{i + 1}", "trunk", "texture", fr([(z0, A["y0"] + y0), (z1, A["y0"] + y1)]), "panels", "laminate-ply", tone=0.55)
    add(f, "a-end-arrow", "trunk", "texture", fr(arrow(0.0, A["y0"] + 0.20, 0.05, 0.14)), "panels", "stencil-paint", tone=0.88, closed=True, filled=True)
    add(f, "b-end-scratch", "case-b", "texture", fr([(-0.18, B["yj"] - 0.03), (-0.02, B["yj"] - 0.038), (0.09, B["yj"] - 0.03)]), "panels", "laminate-ply", tone=0.55)
    add(pl, "b-tape-strip-2", "case-b", "texture", [(-0.335, -0.16), (-0.29, -0.158), (-0.30, 0.02), (-0.345, 0.018)], "panels", "tape", tone=0.6, closed=True, filled=True)
    add(pl, "b-label-ghost-top", "case-b", "texture", box2(-0.18, 0.06, -0.06, 0.15), "panels", "tape", tone=0.3, closed=True, filled=True)
    for i, (x0, z0, x1, z1, x2, z2) in enumerate(((-0.52, 0.10, -0.40, 0.16, -0.30, 0.17), (-0.15, -0.18, -0.08, -0.10, -0.04, -0.09), (-0.50, -0.19, -0.44, -0.17, -0.40, -0.19))):
        add(pl, f"b-top-scratch-{i + 1}", "case-b", "texture", [(x0, z0), (x1, z1), (x2, z2)], "panels", "laminate-ply", tone=0.55)
    add(pl, "a-top-scratch", "trunk", "texture", [(0.05, 0.10), (0.10, 0.20), (0.15, 0.23)], "panels", "laminate-ply", tone=0.55)
    for j, z in enumerate((B["z0"] + 0.013, B["z1"] - 0.013)):
        for i in range(6):
            add(pl, f"b-top-rivet-{j + 1}-{i + 1}", "case-b", "texture", circle(-0.52 + 0.1 * i, z, 0.004, 6), "edging", "aluminium", tone=0.35, closed=True, filled=True)
    for i, (z0, z1) in enumerate(((-0.20, -0.12), (-0.022, -0.016), (-0.24, -0.215))):
        pl.append(slab(f"c-top-scratch-{i + 1}", "lid-c", "texture", 9.91 + i * 1e-3, 0.21 + 0.07 * i, 0.216 + 0.07 * i + 0.09 * (i == 1), C["y1"], C["y1"] + 0.001, z0, z1, "panels", "laminate-ply", 0.5))
    return out


HATCHES = {50: [{"id": "hexaboard", "title": T("Phenolic film with hexagon embossing", "Phenolharzfilm mit Wabenprägung"), "pattern": "dots", "angleDeg": 30, "spacingMm": 0.5, "penMm": 0.1}, {"id": "foam", "title": T("Foam lining, anthracite", "Schaumauskleidung, anthrazit"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.45, "penMm": 0.1}],
           100: [{"id": "hexaboard", "title": T("Phenolic film with hexagon embossing", "Phenolharzfilm mit Wabenprägung"), "pattern": "lines", "angleDeg": 30, "spacingMm": 0.6, "penMm": 0.1}, {"id": "foam", "title": T("Foam lining, anthracite", "Schaumauskleidung, anthrazit"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.7, "penMm": 0.1}],
           200: [], 500: []}
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.13, "glazing": 0.13, "ground": 0.35},
        100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.13, "ground": 0.35},
        200: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": 0.13, "ground": 0.25},
        500: {"body": 0.2, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def geometry_of(scale):
    """🗺️ The three views of one scale: the outline of every part and the hand-drawn line work."""
    counters = {"elevation": 0, "front": 0, "plan": 0}
    views = {"elevation": [], "front": [], "plan": []}
    for part in all_parts(scale):
        shapes = shapes_of_part(part, scale, counters)
        for v in views:
            views[v].extend(shapes[v])
    views["plan"].extend(lid_from_above(scale))
    details = detail_strokes(scale)
    for v in views:
        views[v].extend(details[v])
    return views


def body_solids(scale):
    """🧱️ The body list of one scale."""
    return [p["solid"] for p in all_parts(scale)]


def thermal_solids(scale):
    """🌡️ The thermal list of one scale: every body surface by reference in its region."""
    out = [{"id": "th-" + p["solid"]["id"], "of": p["solid"]["id"], "region": p["region"]} for p in all_parts(scale) if not p["solid"].get("texture") and p["region"] != "lining"]
    c = C
    t = {50: 0.02, 100: 0.025, 200: 0.03, 500: 0.075}[scale]
    y0 = (A["y1"] if scale == 500 else c["y0"]) + PLY
    s, _ = box("th-c-foam-floor", "case-c", "pe-foam", "body", TONE["foam"], c["x0"] + PLY, c["x1"] - PLY, y0, y0 + t, c["z0"] + PLY, c["z1"] - PLY)
    s["region"] = "lining"
    out.append(s)
    if scale < 500:
        s, _ = box("th-c-foam-lid", "lid-c", "pe-foam", "body", TONE["foam"], c["x0"] + PLY, c["x1"] - PLY, c["y1"] - PLY - t, c["y1"] - PLY, c["z0"] + PLY, c["z1"] - PLY)
        s["region"] = "lining"
        out.append(s)
    return out


SUPPORTS = (("castor-front-right", AXLE_F, -CASTOR_Z), ("castor-front-left", AXLE_F, CASTOR_Z), ("castor-rear-right", AXLE_R, -CASTOR_Z), ("castor-rear-left", AXLE_R, CASTOR_Z))
MASS_AT = {"trunk": (0.0, 0.40, 0.0), "case-b": (-0.27, B["y0"] + 0.20, 0.0), "case-c": (0.37, C["y0"] + 0.075, 0.0), "lid-c": (0.37, C["y1"] - 0.035, 0.0)}


def structure_solids(scale):
    """🏗️ The structure list of one scale: the plywood shells, ball corners, castor parts and wheels as members by reference, the lid hinge as joint, a pad under every wheel as support and the masses."""
    out = []
    for p in all_parts(scale):
        if p["struct"]:
            out.append({"id": "st-" + p["solid"]["id"], "of": p["solid"]["id"], "member": p["struct"][0], "part": p["struct"][1]})
    if scale > 50:
        r = {100: 0.008, 200: 0.015, 500: 0.0375}[scale]
        zh = {100: 0.07, 200: 0.10, 500: 0.20}[scale]
        s, _ = turned("joint-lid-c", "case-c", "zinc-steel", "detail", TONE["zinc"], (C["x0"] - HINGE_OUT, C["yj"], -zh), (C["x0"] - HINGE_OUT, C["yj"], zh), r)
        s.update({"member": "lid-c", "part": "joint"})
        out.append(s)
    if scale == 200:
        for p, bone, c in (("b", "case-b", B), ("c", "case-c", C)):
            for name, ix, iz in CORNERS:
                cx, cz, sx, sz = corner_of(c, ix, iz)
                s, _ = box(f"st-{p}-foot-{name}", bone, "zinc-steel", "detail", TONE["zinc"], min(cx, cx + sx * 0.04), max(cx, cx + sx * 0.04), c["y0"] - SIT, c["y0"] + 0.03, min(cz, cz + sz * 0.04), max(cz, cz + sz * 0.04))
                s.update({"member": bone, "part": "member"})
                out.append(s)
    pad = max(FEATURE[scale], 0.012)
    wide = max(0.04, FEATURE[scale])
    for anchor, x, z in SUPPORTS:
        s, _ = box("support-" + anchor, "trunk", "wheel-pu", "detail", 0.3, x - wide / 2, x + wide / 2, 0.0, pad, z - wide / 2, z + wide / 2)
        s.update({"member": "trunk", "part": "support", "anchor": anchor})
        out.append(s)
    r = {50: 0.03, 100: 0.04, 200: 0.05, 500: 0.08}[scale]
    for bone, c in MASS_AT.items():
        s, _ = ball("mass-" + bone, bone, "laminate-ply", "detail", 0.15, c, r) if scale < 500 else box("mass-" + bone, bone, "laminate-ply", "detail", 0.15, c[0] - r, c[0] + r, c[1] - r, c[1] + r, c[2] - r, c[2] + r)
        s.update({"member": bone, "part": "mass"})
        out.append(s)
    return out


MATERIALS = [
    ("laminate-ply", "Birch plywood 9 mm under dark brown phenolic film with hexagon embossing, scratched and scuffed at the foot", "Birkensperrholz 9 mm unter dunkelbraunem Phenolharzfilm mit Wabenprägung, zerkratzt und am Fuß abgestoßen", 0.90, 0.85, 700, 0.17, 1600, "literature", "iso-10456-2007"),
    ("aluminium", "Aluminium edge extrusions (angle 30 x 30 x 2 mm, tongue-and-groove lid profile), anodising dulled and scored", "Aluminium-Kantenprofile (Winkel 30 x 30 x 2 mm, Nut-und-Feder-Deckelprofil), Eloxal matt und gerieft", 0.25, 0.4, 2700, 160, 900, "authored-estimate", "incropera-2018"),
    ("zinc-steel", "Zinc-plated pressed steel of ball corners, latch and handle dishes, hinges and castor forks, plating dulled", "Verzinktes Pressstahlblech der Kugelecken, Verschluss- und Griffschalen, Scharniere und Rollengabeln, Verzinkung matt", 0.30, 0.6, 7850, 50, 480, "authored-estimate", "incropera-2018"),
    ("grip-pvc", "Black PVC sleeve over the sprung steel bail of the handles", "Schwarzer PVC-Überzug über dem gefederten Stahlbügel der Griffe", 0.92, 0.9, 1400, 0.17, 1000, "literature", "iso-10456-2007"),
    ("wheel-pu", "Blue elastic rubber tread on a polyamide wheel centre, 100 x 32 mm, grey with dust", "Blaue Elastikgummi-Lauffläche auf Polyamidfelge, 100 x 32 mm, grau verstaubt", 0.92, 0.8, 1150, 0.25, 1700, "authored-estimate", "castor-catalogue"),
    ("wheel-rubber", "Grey solid-rubber replacement wheel 100 x 32 mm with a flat tread", "Ersatzrad aus grauem Vollgummi 100 x 32 mm mit flacher Lauffläche", 0.93, 0.85, 1300, 0.2, 1500, "authored-estimate", "castor-catalogue"),
    ("pe-foam", "Polyethylene foam lining 20 mm, anthracite, pressed flat where the load stood", "Polyethylen-Schaumauskleidung 20 mm, anthrazit, unter der Last flachgedrückt", 0.90, 0.9, 30, 0.04, 2300, "literature", "iso-10456-2007"),
    ("tape", "Remains of cloth tape and the ghosts of removed paper labels", "Reste von Gewebeband und Schatten entfernter Papieretiketten", 0.90, 0.5, 900, 0.2, 1400, "authored-estimate", "iso-10456-2007"),
    ("stencil-paint", "White stencil paint of the inventory numbers and arrows, rubbed thin", "Weiße Schablonenfarbe der Inventarnummern und Pfeile, dünn gerieben", 0.90, 0.3, 1200, 0.2, 1400, "authored-estimate", "iso-10456-2007"),
]


def materials():
    """🧱️ The material table with sources."""
    return [{"id": m[0], "title": T(m[1], m[2]), "emissivity": m[3], "solarAbsorptivity": m[4], "densityKgM3": m[5], "conductivityWmK": m[6], "specificHeatJKgK": m[7], "source": m[8], "reference": m[9]} for m in MATERIALS]


AREAS = {"panels": 5.98, "edging": 2.0, "fittings": 0.45, "castors": 0.21, "lining": 0.87}
AREAS_FILE = os.path.join(HERE, "author-areas.json")
if os.path.exists(AREAS_FILE):
    with open(AREAS_FILE, encoding="utf8") as _f:
        AREAS.update(json.load(_f))
REGION_DEFS = [
    ("panels", T("Laminated plywood panels of the three cases", "Beschichtete Sperrholzplatten der drei Cases"), "laminate-ply", 0.6, "vertical-plate", 10080, "iso-10456-2007"),
    ("edging", T("Aluminium edge angles and lid profiles", "Aluminium-Kantenwinkel und Deckelprofile"), "aluminium", 0.03, "vertical-plate", 4860, "incropera-2018"),
    ("fittings", T("Ball corners, butterfly latches, handle dishes and hinges", "Kugelecken, Butterfly-Verschlüsse, Griffschalen und Scharniere"), "zinc-steel", 0.1, "vertical-plate", 5650, "incropera-2018"),
    ("castors", T("Four swivel castors with plates, forks and wheels", "Vier Lenkrollen mit Platten, Gabeln und Rädern"), "zinc-steel", 0.1, "cylinder", 9000, "castor-catalogue"),
    ("lining", T("Foam lining inside the small case", "Schaumauskleidung im kleinen Case"), "pe-foam", 0.4, "horizontal-plate-up", 1380, "iso-10456-2007"),
]


def regions():
    """🌡️ The thermal regions with their areas; nothing here draws power."""
    out = []
    for rid, title, material, char, geom, cap, ref in REGION_DEFS:
        r = {"id": rid, "title": title, "kind": "surface", "model": "passive", "material": material, "areaM2": round(AREAS[rid], 4), "characteristicLengthM": char, "geometry": geom, "skyViewFactor": 0.4, "layers": [],
             "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": ref, "ratedPowerW": 0, "ratedPowerBasis": "passive"}
        if rid == "lining":
            r["hidden"] = T("The foam lies inside the closed small case; no view of the stored stack shows it, it is exposed only in the pose with the lid open.", "Der Schaum liegt im geschlossenen kleinen Case; keine Ansicht des gelagerten Stapels zeigt ihn, frei liegt er nur in der Pose mit offenem Deckel.")
        out.append(r)
    return out


def anchors():
    """📍️ The four wheel contacts, the two hands on the small case, the pushing hands, the rolling resistance at the wheels and the hand on the open lid."""
    out = []
    names = {"castor-front-right": T("Front right wheel on the floor", "Rad vorn rechts auf dem Boden"), "castor-front-left": T("Front left wheel on the floor", "Rad vorn links auf dem Boden"),
             "castor-rear-right": T("Rear right (replaced) wheel on the floor", "Rad hinten rechts (ersetzt) auf dem Boden"), "castor-rear-left": T("Rear left wheel on the floor", "Rad hinten links auf dem Boden")}
    for anchor, x, z in SUPPORTS:
        out.append({"id": anchor, "bone": "trunk", "x": r5(x), "y": 0.0, "z": z, "kind": "contact", "title": names[anchor], "support": "contact", "normalDeg": 90, "footprintLengthM": 0.02, "footprintWidthM": 0.03, "frictionCoefficient": 0.6})
    out += [
        {"id": "c-grips", "bone": "case-c", "x": 0.20, "y": 0.07, "z": 0.0, "kind": "support", "title": T("Both hands in the end handles of the small case", "Beide Hände in den Stirngriffen des kleinen Cases"), "support": "pin", "footprintLengthM": 0.11, "footprintWidthM": 0.57},
        {"id": "push-hands", "bone": "case-b", "x": 0.0, "y": 0.26, "z": 0.0, "kind": "support", "title": T("Both hands pushing at the rear end of the upper case, 1.0 m above the floor", "Beide Hände schieben an der hinteren Stirn des oberen Cases, 1,0 m über dem Boden"), "support": "roller", "normalDeg": 0, "footprintLengthM": 0.1, "footprintWidthM": 0.4},
        {"id": "rolling-front", "bone": "trunk", "x": r5(AXLE_F), "y": 0.0, "z": 0.0, "kind": "load", "title": T("Rolling resistance at the front wheels", "Rollwiderstand an den Vorderrädern")},
        {"id": "rolling-rear", "bone": "trunk", "x": r5(AXLE_R), "y": 0.0, "z": 0.0, "kind": "load", "title": T("Rolling resistance at the rear wheels", "Rollwiderstand an den Hinterrädern")},
        {"id": "lid-hand", "bone": "lid-c", "x": 0.40, "y": 0.04, "z": 0.0, "kind": "load", "title": T("Hand on the latch edge of the open lid", "Hand an der Verschlusskante des offenen Deckels")},
    ]
    return out


def binding(carried=False, open_=False):
    """🌬️ The thermal binding of a pose: every region; nothing operates, nothing emits."""
    regs = {rid: {"exposedFraction": 1, "sunlitFraction": 0} for rid, *_ in REGION_DEFS}
    regs["castors"] = {"exposedFraction": 0.99, "sunlitFraction": 0, "contact": {"fraction": 0.01, "tempC": 18}}
    regs["lining"] = {"exposedFraction": 1 if open_ else 0, "sunlitFraction": 0}
    if carried:
        regs["fittings"] = {"exposedFraction": 0.97, "sunlitFraction": 0, "contact": {"fraction": 0.03, "tempC": 33}}
    return {"regions": regs, "emitters": {}}


TOTAL_KG = round(sum(MASS.values()), 3)
ROLL_N = round(0.02 * TOTAL_KG * GRAVITY / 2, 1)


def poses():
    """🧍️ The named poses: stored as a braked stack, the small case lifted off, the stack rolled (start and end of the roll), the small case open."""
    wheels = ["castor-front-right", "castor-front-left", "castor-rear-right", "castor-rear-left"]
    drag = [{"id": f"rolling-resistance-{end}", "kind": "live", "title": T(f"Rolling resistance of the {end} wheel pair, {ROLL_N} N against the travel", f"Rollwiderstand des {'vorderen' if end == 'front' else 'hinteren'} Radpaars, {ROLL_N} N gegen die Fahrt"), "anchor": f"rolling-{end}", "fxN": -ROLL_N, "fyN": 0.0, "fzN": 0.0, "source": "authored-estimate", "reference": "handling-forces"} for end in ("front", "rear")]
    hand = [{"id": "lid-rest", "kind": "live", "title": T("Hand resting on the open lid against its hinge stops, 5 N", "Hand ruht am offenen Deckel gegen die Scharnieranschläge, 5 N"), "anchor": "lid-hand", "fxN": -5.0, "fyN": 0.0, "fzN": 0.0, "source": "authored-estimate", "reference": "handling-forces"}]
    return [
        {"id": "stored", "title": T("Stored as a stack in the depot", "Als Stapel im Depot gelagert"), "description": T("The trunk stands braked on its four castors, the 600 x 500 x 400 mm case sits on the rear half of its lid and the small case on the front half, both on their ball corners, all lids latched; the top of the stack is 1.15 m above the floor.", "Die Truhe steht gebremst auf ihren vier Rollen, das Case 600 x 500 x 400 mm sitzt auf der hinteren Hälfte ihres Deckels, das kleine Case auf der vorderen, beide auf ihren Kugelecken, alle Deckel verschlossen; die Oberkante des Stapels liegt 1,15 m über dem Boden."),
         "bones": {}, "ground": "auto", "contacts": wheels, "thermal": binding(), "loads": []},
        {"id": "carried", "title": T("Small case lifted off the stack", "Kleines Case vom Stapel gehoben"), "description": T("Two hands in the sprung end handles lift the 12.2 kg small case 0.30 m straight up off the trunk lid; the trunk and the other case stay.", "Zwei Hände in den gefederten Stirngriffen heben das 12,2 kg schwere kleine Case 0,30 m senkrecht vom Truhendeckel; Truhe und das andere Case bleiben stehen."),
         "bones": {"case-c": {"dy": LIFT}}, "ground": "auto", "contacts": wheels + ["c-grips"], "thermal": binding(carried=True), "loads": []},
        {"id": "rolled", "title": T("Stack rolled, brakes off", "Stapel gerollt, Bremsen gelöst"), "description": T("Brakes released, two hands push at the rear end of the upper case 1.0 m above the floor; the 69.3 kg stack rolls ahead on its four castors against about 14 N of rolling resistance.", "Bremsen gelöst, zwei Hände schieben an der hinteren Stirn des oberen Cases 1,0 m über dem Boden; der 69,3 kg schwere Stapel rollt auf seinen vier Rollen gegen etwa 14 N Rollwiderstand nach vorn."),
         "bones": {"wheels-front": {"angleDeg": 0}, "wheels-rear": {"angleDeg": 0}}, "root": {"x": 0, "y": 0, "angleDeg": 0}, "ground": "auto", "contacts": wheels + ["push-hands"], "thermal": binding(), "loads": drag},
        {"id": "rolled-far", "title": T("Stack rolled five wheel turns ahead", "Stapel fünf Radumdrehungen weiter gerollt"), "description": T("The same stack 1.57 m further ahead: five full turns of the 100 mm wheels.", "Derselbe Stapel 1,57 m weiter vorn: fünf volle Umdrehungen der 100-mm-Räder."),
         "bones": {"wheels-front": {"angleDeg": ROLL_DEG}, "wheels-rear": {"angleDeg": ROLL_DEG}}, "root": {"x": round(ROLL_M, 4), "y": 0, "angleDeg": 0}, "ground": "auto", "contacts": wheels + ["push-hands"], "thermal": binding(), "loads": drag},
        {"id": "played", "title": T("Small case open at the stage", "Kleines Case an der Bühne geöffnet"), "description": T("Both butterfly latches of the small case are released and its lid stands open at 95 degrees against the stops of its hinges, the foam lining lies free; the stack stays braked.", "Beide Butterfly-Verschlüsse des kleinen Cases sind gelöst, sein Deckel steht mit 95 Grad an den Anschlägen der Scharniere offen, die Schaumauskleidung liegt frei; der Stapel bleibt gebremst."),
         "bones": {"lid-c": {"angleDeg": OPEN_DEG}}, "ground": "auto", "contacts": wheels, "thermal": binding(open_=True), "loads": hand},
    ]


def clips():
    """🎞️ Lifting the small case off, rolling the stack five wheel turns, opening the lid."""
    wheels = ["castor-front-right", "castor-front-left", "castor-rear-right", "castor-rear-left"]
    span = lambda d: [{"anchor": a, "fromS": 0, "toS": d} for a in wheels]
    return [
        {"id": "carry", "title": T("Lift the small case off the stack", "Kleines Case vom Stapel heben"), "description": T("Both hands reach into the end handles, take the weight and lift the small case straight up off the trunk lid.", "Beide Hände greifen in die Stirngriffe, nehmen das Gewicht auf und heben das kleine Case senkrecht vom Truhendeckel."),
         "durationS": 3, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.6, "pose": "stored", "ease": "smooth"}, {"t": 2.4, "pose": "carried", "ease": "smooth"}, {"t": 3, "pose": "carried", "ease": "step"}],
         "contacts": span(3) + [{"anchor": "c-grips", "fromS": 0.5, "toS": 3}],
         "phases": [{"id": "grip", "fromS": 0, "toS": 0.6, "title": T("Taking hold", "Zugreifen")}, {"id": "lift", "fromS": 0.6, "toS": 2.4, "title": T("Lifting off", "Abheben")}, {"id": "hold", "fromS": 2.4, "toS": 3, "title": T("Holding", "Halten")}],
         "events": [{"t": 0.5, "kind": "contact-on", "title": T("Hands in the end handles", "Hände in den Stirngriffen"), "target": "c-grips"}, {"t": 0.6, "kind": "motion", "title": T("Ball corners leave the trunk lid", "Kugelecken verlassen den Truhendeckel")}],
         "tracks": []},
        {"id": "roll", "title": T("Roll the stack", "Stapel rollen"), "description": T("The stack is pushed 1.57 m ahead at walking pace; the four wheels make five turns.", "Der Stapel wird im Schritttempo 1,57 m nach vorn geschoben; die vier Räder machen fünf Umdrehungen."),
         "durationS": 3, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "rolled", "ease": "linear"}, {"t": 3, "pose": "rolled-far", "ease": "linear"}],
         "contacts": span(3) + [{"anchor": "push-hands", "fromS": 0, "toS": 3}],
         "phases": [{"id": "rolling", "fromS": 0, "toS": 3, "title": T("Rolling", "Rollen")}],
         "events": [{"t": 0, "kind": "motion", "title": T("Wheels start to turn", "Räder beginnen zu drehen")}],
         "tracks": []},
        {"id": "lid-open", "title": T("Open the small case", "Kleines Case öffnen"), "description": T("The two butterfly latches are turned and folded down, then the lid swings up on its two hinges to 95 degrees and rests against their stops.", "Die beiden Butterfly-Verschlüsse werden gedreht und abgeklappt, dann schwingt der Deckel an seinen zwei Scharnieren auf 95 Grad und liegt an deren Anschlägen an."),
         "durationS": 3, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.8, "pose": "stored", "ease": "smooth"}, {"t": 2.6, "pose": "played", "ease": "smooth"}, {"t": 3, "pose": "played", "ease": "step"}],
         "contacts": span(3),
         "phases": [{"id": "unlatch", "fromS": 0, "toS": 0.8, "title": T("Releasing the latches", "Verschlüsse lösen")}, {"id": "swing", "fromS": 0.8, "toS": 2.6, "title": T("Lid swings up", "Deckel schwingt auf")}, {"id": "rest", "fromS": 2.6, "toS": 3, "title": T("Lid rests on the hinge stops", "Deckel liegt an den Scharnieranschlägen")}],
         "events": [{"t": 0.8, "kind": "motion", "title": T("Lid leaves the tongue-and-groove joint", "Deckel verlässt die Nut-und-Feder-Fuge")}],
         "tracks": []},
    ]

REFERENCES = [
    ("hornbostel-sachs-1914", "von Hornbostel, E. M., Sachs, C. (1914). Systematik der Musikinstrumente. Zeitschrift für Ethnologie 46, 553-590: transport cases are accessories of the instruments and equipment they hold and have no class of their own."),
    ("flight-case-hardware", "Catalogue-typical data of touring flight cases and their hardware: 9 mm birch plywood under phenolic film (about 6.5 kg/m2), aluminium angle 30 x 30 x 2 mm (0.31 kg/m), tongue-and-groove lid extrusion about 22 mm high on each side of the joint (0.45 kg/m the pair), pressed-steel ball corners with 60 mm legs, recessed butterfly latches 108 x 102 mm and 172 x 127 mm, recessed sprung handles in dishes 150 x 105 mm, truck-pack footprints 600 x 400, 600 x 600 and 1200 x 600 mm."),
    ("castor-catalogue", "Catalogue-typical data of 100 mm swivel castors for transport cases: wheel 100 x 32 mm with elastic rubber tread on a polyamide centre, top plate 105 x 85 mm, overall height 128 mm, kingpin offset 35 mm, load 100 to 150 kg each, brake on two of four, about 1.1 kg."),
    ("ata-300", "ATA Specification 300, Specification for Packaging of Airline Supplies, Category I reusable containers (the origin of the name flight case: rigid reusable shipping containers designed for a minimum of 100 round trips)."),
    ("en-12532-1998", "EN 12532:1998 Castors and wheels - Castors and wheels for applications up to 1.1 m/s (3 km/h)."),
    ("handling-forces", "Authored estimates of handling forces: rolling resistance of elastic rubber castors on a hard floor about 2 percent of the weight; a resting hand 5 N; lifting 12.2 kg with two hands (EN 1005-2 reference mass 25 kg not exceeded)."),
    ("incropera-2018", "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivities of anodised aluminium and zinc-plated steel, new and weathered)."),
    ("iso-10456-2007", "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (plywood, plastics, rubber, polyethylene foam)."),
]


def bbox(scale):
    """📦️ World bounding box of the body of a scale in the rest pose."""
    pts = [p for part in all_parts(scale) if not part["solid"].get("texture") for copy in part["copies"] for p in copy]
    return [min(p[i] for p in pts) for i in range(3)], [max(p[i] for p in pts) for i in range(3)]


SCALE_TEXT = {
    50: {
        "silhouette": T("At 1:50 the stack is 23 mm high and 24 mm long. The side elevation looks at the long latch side of the trunk: the trunk on four castors, the 600 mm case on its rear half and the small case seen from its handle end on the front half, every case with its edge bands, lid joint and ball corners.", "Bei 1:50 ist der Stapel 23 mm hoch und 24 mm lang. Die Seitenansicht blickt auf die lange Verschlussseite der Truhe: die Truhe auf vier Rollen, das 600-mm-Case auf ihrer hinteren Hälfte und das kleine Case von seiner Griffstirn gesehen auf der vorderen, jedes Case mit Kantenbändern, Deckelfuge und Kugelecken."),
        "retained": T("Every solid is drawn as its own closed outline where it is seen: plywood walls, edge bands and upright angles, lid profiles on both sides of each joint, 24 ball corners, latch dishes, keepers and wings, handle dishes and grips, hinge knuckles, castor plates, heads, forks, axles, brakes and wheels. Each view has its own line work: the elevation the recesses and wings of four latches, rivet rows, the stencilled numbers 07 and 12, two arrows, label ghosts, tape and scratches; the front the two latches of the small case with the number 03, the two end handles of the trunk, an arrow and rivets; the plan the lid fields inside the edge rings, tape strips, label ghosts and scratches. The lid and the hollow of the small case are drawn with their inside: opened, the front shows the rim of the lid and its foam, the plan the rim of the base, the foam floor with the field pressed flat by the load, and the latch wall of the lid on top.", "Jeder Körper ist dort, wo er zu sehen ist, als eigene geschlossene Kontur gezeichnet: Sperrholzwände, Kantenbänder und stehende Winkel, Deckelprofile beidseits jeder Fuge, 24 Kugelecken, Verschlussschalen, Gegenstücke und Flügel, Griffschalen und Griffe, Scharnierrollen, Rollenplatten, Köpfe, Gabeln, Achsen, Bremsen und Räder. Jede Ansicht hat ihre eigene Binnenzeichnung: die Seitenansicht die Mulden und Flügel von vier Verschlüssen, Nietreihen, die Schablonennummern 07 und 12, zwei Pfeile, Etikettenschatten, Klebeband und Kratzer; die Vorderansicht die zwei Verschlüsse des kleinen Cases mit der Nummer 03, die zwei Stirngriffe der Truhe, einen Pfeil und Nieten; der Grundriss die Deckelfelder in den Kantenringen, Klebestreifen, Etikettenschatten und Kratzer. Deckel und Hohlraum des kleinen Cases sind mit ihrer Innenseite gezeichnet: Geöffnet zeigt die Vorderansicht den Rand des Deckels und seinen Schaum, der Grundriss den Rand des Unterteils, den Schaumboden mit dem von der Last flachgedrückten Feld und oben die Verschlusswand des Deckels."),
        "merged": T("The two fork cheeks of a castor are one outline each side; the tongue and the groove of the lid profile are one band each.", "Die zwei Gabelwangen einer Rolle sind je Seite eine Kontur; Nut und Feder des Deckelprofils sind je ein Band."),
        "omitted": T("The recesses of latch and handle dishes are not cut into the plywood: the dishes are drawn as plates with a dark recess field. Rivet heads are drawn only on the faces towards the viewer, lid stays and the insides of the two closed cases are not drawn; no lettering other than inventory numbers, no brand marks.", "Die Mulden der Verschluss- und Griffschalen sind nicht ins Sperrholz geschnitten: die Schalen sind als Platten mit dunklem Muldenfeld gezeichnet. Nietköpfe sind nur auf den Flächen zum Betrachter gezeichnet, Deckelhalter und das Innere der zwei geschlossenen Cases fehlen; keine Schrift außer Inventarnummern, keine Marken."),
        "thinElements": T("The 2 mm aluminium angles are drawn at their true section, 0.04 mm on paper, and read through their 30 mm faces; rivets are 8 mm dots.", "Die 2-mm-Aluminiumwinkel sind im wahren Querschnitt gezeichnet, 0,04 mm auf dem Papier, und lesen sich über ihre 30-mm-Flächen; Nieten sind 8-mm-Punkte."),
        "hatching": T("The phenolic film of the plywood carries a dot hatch at 30 degrees in all three views, the foam a stipple; metal stays blank.", "Der Phenolharzfilm des Sperrholzes trägt in allen drei Ansichten eine Punktschraffur unter 30 Grad, der Schaum eine Punktierung; Metall bleibt frei."),
        "styles": T("Body 0.25 mm, details 0.18 mm, textures 0.13 mm; monochrome: dark plywood, light aluminium, mid-grey zinc, white stencil paint.", "Körper 0,25 mm, Details 0,18 mm, Texturen 0,13 mm; einfarbig: dunkles Sperrholz, helles Aluminium, mittelgrauer Zink, weiße Schablonenfarbe."),
        "overlays": T("None.", "Keine."),
    },
    100: {
        "silhouette": T("At 1:100 the stack is 11.5 mm high and 12 mm long: three cases with edge bands, joint and ball corners on four castors.", "Bei 1:100 ist der Stapel 11,5 mm hoch und 12 mm lang: drei Cases mit Kantenbändern, Fuge und Kugelecken auf vier Rollen."),
        "retained": T("Plywood walls, three edge bands and four corner posts per case, ball corners, latches as dish and keeper, handle dishes, castor housings and wheels. Own line work: dark latch and handle recesses, the numbers 07, 12 and 03 as solid digits, one label ghost and one long scratch in the elevation, the end handles and a scratch in the front, a tape strip, a label ghost and a scratch in the plan; the opened small case shows its rims, its foam and the pressed field.", "Sperrholzwände, drei Kantenbänder und vier Eckpfosten je Case, Kugelecken, Verschlüsse als Schale und Gegenstück, Griffschalen, Rollengehäuse und Räder. Eigene Binnenzeichnung: dunkle Verschluss- und Griffmulden, die Nummern 07, 12 und 03 als volle Ziffern, ein Etikettenschatten und ein langer Kratzer in der Seitenansicht, die Stirngriffe und ein Kratzer in der Vorderansicht, ein Klebestreifen, ein Etikettenschatten und ein Kratzer im Grundriss; das geöffnete kleine Case zeigt seine Ränder, seinen Schaum und das flachgedrückte Feld."),
        "merged": T("Plate, swivel head and fork of each castor are one housing; angle and flange of each edge are one band; latch wings and handle grips are taken into their dishes.", "Platte, Drehkopf und Gabel jeder Rolle sind ein Gehäuse; Winkel und Flansch jeder Kante sind ein Band; Verschlussflügel und Griffbügel gehen in ihren Schalen auf."),
        "omitted": T("Rivets, hinge knuckles, axles, brake pedals, arrows and the small scratches are below 15 mm and left out.", "Nieten, Scharnierrollen, Achsen, Bremspedale, Pfeile und die kleinen Kratzer liegen unter 15 mm und fehlen."),
        "thinElements": T("Latch and handle dishes are 2 mm sheets on the faces.", "Verschluss- und Griffschalen sind 2-mm-Bleche auf den Flächen."),
        "hatching": T("The plywood carries a line hatch at 30 degrees, the foam a stipple.", "Das Sperrholz trägt eine Linienschraffur unter 30 Grad, der Schaum eine Punktierung."),
        "styles": T("Body 0.25 mm, details 0.13 mm, textures 0.1 mm; monochrome.", "Körper 0,25 mm, Details 0,13 mm, Texturen 0,1 mm; einfarbig."),
        "overlays": T("None.", "Keine."),
    },
    200: {
        "silhouette": T("At 1:200 the stack is 5.7 mm high and 6 mm long: three boxes, each divided at its lid joint, on four castors.", "Bei 1:200 ist der Stapel 5,7 mm hoch und 6 mm lang: drei Kisten, jede an der Deckelfuge geteilt, auf vier Rollen."),
        "retained": T("Base and lid of each case as separate outlines with edge bands, ball corners and the sheets of latches and handles, castor housings and wheels. Own line work: the latches of trunk and upper case and the end handle of the small case as grey marks in the elevation, the two latches of the small case and the two end handles of the trunk in the front, the lid field of the upper case and the hinge edges in the plan; the opened small case shows its rims and its foam as a lighter field.", "Unterteil und Deckel jedes Cases als eigene Konturen mit Kantenbändern, Kugelecken und den Blechen der Verschlüsse und Griffe, Rollengehäuse und Räder. Eigene Binnenzeichnung: die Verschlüsse von Truhe und oberem Case und der Stirngriff des kleinen Cases als graue Marken in der Seitenansicht, die zwei Verschlüsse des kleinen Cases und die zwei Stirngriffe der Truhe in der Vorderansicht, das Deckelfeld des oberen Cases und die Scharnierkanten im Grundriss; das geöffnete kleine Case zeigt seine Ränder und seinen Schaum als helleres Feld."),
        "merged": T("The upright angles go into the box edges; dish and wing of each latch are one sheet, each castor is housing and wheel.", "Die stehenden Winkel gehen in den Kistenkanten auf; Schale und Flügel jedes Verschlusses sind ein Blech, jede Rolle ist Gehäuse und Rad."),
        "omitted": T("Stencils, labels, tape, scratches, rivets, hinges and grips.", "Schablonen, Etiketten, Klebeband, Kratzer, Nieten, Scharniere und Griffbügel."),
        "thinElements": T("Edge bands 30 mm high and the 2 mm hardware sheets are kept at their true size.", "Die 30 mm hohen Kantenbänder und die 2-mm-Beschlagbleche bleiben in wahrer Größe."),
        "hatching": T("None; tones only.", "Keine; nur Töne."),
        "styles": T("Body 0.25 mm, details 0.13 mm; dark boxes, light bands, grey marks.", "Körper 0,25 mm, Details 0,13 mm; dunkle Kisten, helle Bänder, graue Marken."),
        "overlays": T("None.", "Keine."),
    },
    500: {
        "silhouette": T("At 1:500 the stack is 2.3 mm high and 2.4 mm long: the stepped outline of three boxes on four castor blocks, in clean filled shapes.", "Bei 1:500 ist der Stapel 2,3 mm hoch und 2,4 mm lang: der gestufte Umriss dreier Kisten auf vier Rollenblöcken, in sauberen gefüllten Flächen."),
        "retained": T("Trunk, upper case and small case, each as base and lid in filled outlines with a band at bottom and top and the patches of latches and handles, the foam floor of the small case as a lighter field when it is open, the four castors as housing and wheel.", "Truhe, oberes Case und kleines Case, je als Unterteil und Deckel in gefüllten Konturen mit einem Band unten und oben und den Flecken der Verschlüsse und Griffe, der Schaumboden des kleinen Cases als helleres Feld, wenn es offen ist, die vier Rollen als Gehäuse und Rad."),
        "merged": T("Ball corners, upright angles and lid profiles go into the box outlines, which are widened by 11 mm on every side for them.", "Kugelecken, stehende Winkel und Deckelprofile gehen in den Kistenkonturen auf, die dafür allseitig um 11 mm verbreitert sind."),
        "omitted": T("All inner line work.", "Jede Binnenzeichnung."),
        "thinElements": T("The castor wheels are widened from 32 to 75 mm and the housings to 105 x 75 x 85 mm so that they print; the box outlines are widened by 11 mm on every side.", "Die Rollenräder sind von 32 auf 75 mm verbreitert und die Gehäuse auf 105 x 75 x 85 mm, damit sie drucken; die Kistenkonturen sind allseitig um 11 mm verbreitert."),
        "hatching": T("None.", "Keine."),
        "styles": T("Body 0.2 mm; dark boxes, light bands, grey hardware and castors.", "Körper 0,2 mm; dunkle Kisten, helle Bänder, graue Beschläge und Rollen."),
        "overlays": T("None.", "Keine."),
    },
}
VOLUME_TEXT = {
    50: [T("Own 1:50 model. Each case is hollow: four walls and a floor of 9 mm plywood, the lid as four walls and a top, divided at the lid joint (trunk 450 + 150 mm, upper case 300 + 100 mm, small case 170 + 80 mm). Edging at its true section: aluminium angle 30 x 30 x 2 mm as a band ring and a flat ring at bottom and top, eight upright angles, the lid profile as a 22 mm band on each side of the joint, eight ball corners of 52 mm standing 11 mm proud, on which the upper cases sit on the trunk lid. On the small case, the one that opens, the plywood ends in the grooves of the lid profile, whose 11 mm wide faces are its rim, and the ball corners are shells cut off inside the plywood, so that nothing reaches into the hollow.", "Eigenes 1:50-Modell. Jedes Case ist hohl: vier Wände und ein Boden aus 9-mm-Sperrholz, der Deckel als vier Wände und eine Decke, an der Deckelfuge geteilt (Truhe 450 + 150 mm, oberes Case 300 + 100 mm, kleines Case 170 + 80 mm). Kanten im wahren Querschnitt: Aluminiumwinkel 30 x 30 x 2 mm als Bandring und Flachring unten und oben, acht stehende Winkel, das Deckelprofil als 22-mm-Band beidseits der Fuge, acht Kugelecken von 52 mm, die 11 mm vorstehen und auf denen die oberen Cases auf dem Truhendeckel sitzen. Am kleinen Case, das sich öffnet, endet das Sperrholz in den Nuten des Deckelprofils, dessen 11 mm breite Flächen den Rand bilden, und die Kugelecken sind im Sperrholz abgeschnittene Schalen, sodass nichts in den Hohlraum ragt."),
         T("Hardware: butterfly latches as dish below and keeper above the joint with the wing on the dish, typified as plates 8 mm proud because the recess is not cut into the plywood; sprung handles as dish and grip; hinge knuckles of 16 mm on the back of every case, those of the small case on its hinge axis. Castors: 4 mm top plate, swivel head, two 3 mm fork cheeks, 12 mm axle bolt and the turned wheel 100 x 32 mm on each; brake pedals on the front pair; the rear right wheel is a grey rubber replacement with a flat tread of 32 mm between 4 mm hub shoulders. The small case carries 20 mm foam on floor and lid. A strip of tape on the trunk lid is a texture.", "Beschläge: Butterfly-Verschlüsse als Schale unter und Gegenstück über der Fuge mit dem Flügel auf der Schale, als 8 mm vorstehende Platten typisiert, weil die Mulde nicht ins Sperrholz geschnitten ist; gefederte Griffe als Schale und Bügel; Scharnierrollen von 16 mm an der Rückseite jedes Cases, die des kleinen Cases auf seiner Scharnierachse. Rollen: 4-mm-Platte, Drehkopf, zwei 3-mm-Gabelwangen, 12-mm-Achsbolzen und das gedrehte Rad 100 x 32 mm; Bremspedale am vorderen Paar; das Rad hinten rechts ist ein graues Gummi-Ersatzrad mit flacher Lauffläche von 32 mm zwischen 4-mm-Nabenschultern. Das kleine Case trägt 20 mm Schaum an Boden und Deckel. Ein Klebestreifen auf dem Truhendeckel ist Textur."),
         T("Thermal list: every body surface by reference in its region; the foam is enclosed until the lid opens. Structure list: plywood shells, the ball corners the upper cases stand on, castor plates, heads, forks, axles and wheels as members by reference, the hinge knuckles of the small case as joint, a pad under every wheel as support, one mass marker per case and lid.", "Thermikliste: jede Körperfläche per Verweis in ihrer Region; der Schaum ist eingeschlossen, bis der Deckel öffnet. Strukturliste: Sperrholzschalen, die Kugelecken, auf denen die oberen Cases stehen, Rollenplatten, Köpfe, Gabeln, Achsen und Räder als Stäbe per Verweis, die Scharnierrollen des kleinen Cases als Gelenk, ein Polster unter jedem Rad als Auflager, je eine Massenmarke pro Case und Deckel.")],
    100: [T("Own 1:100 model for a 15 mm feature: the hollow plywood shells stay at 9 mm; each edge is one band of 30 mm standing 3 mm proud (the top band takes the flange in as a ring 33 mm wide), the lid profile one 25 mm band on each side of the joint, the upright angles square posts of 33 mm, the ball corners spheres of 52 mm. Latch dishes, keepers and handle dishes are 2 mm sheets; wings, grips, hinge knuckles, axles and brake pedals are left out. Each castor is one housing block of 85 x 58 x 45 mm over its wheel; the replaced wheel keeps its own solid and tone. The foam stays; the ball corners and upright angles of the small case are cut off inside its plywood and its lid profile clasps the plywood edge.", "Eigenes 1:100-Modell für 15 mm Mindestmaß: die hohlen Sperrholzschalen bleiben bei 9 mm; jede Kante ist ein 30-mm-Band, das 3 mm vorsteht (das obere Band nimmt den Flansch als 33 mm breiten Ring auf), das Deckelprofil je ein 25-mm-Band beidseits der Fuge, die stehenden Winkel quadratische Pfosten von 33 mm, die Kugelecken Kugeln von 52 mm. Verschlussschalen, Gegenstücke und Griffschalen sind 2-mm-Bleche; Flügel, Bügel, Scharnierrollen, Achsen und Bremspedale fehlen. Jede Rolle ist ein Gehäuseblock von 85 x 58 x 45 mm über ihrem Rad; das ersetzte Rad behält eigenen Körper und Ton. Der Schaum bleibt; die Kugelecken und stehenden Winkel des kleinen Cases sind in seinem Sperrholz abgeschnitten, und sein Deckelprofil fasst die Sperrholzkante.")],
    200: [T("Own 1:200 model for a 30 mm feature: each case is its hollow base and lid with four bands of 30 mm standing 3 mm proud (bottom, both sides of the joint, top ring) and its eight ball corners of 52 mm, on which the upper cases still stand; upright angles are left out. Latch dishes, keepers and handle dishes are 2 mm sheets. Each castor is a housing of 95 x 43 x 85 mm over a plain wheel cylinder 100 x 32 mm; the replaced wheel is no longer told apart. The foam is thickened to 30 mm; the ball corners of the small case are cut off inside its plywood. In the structure list the feet of the upper cases are 40 mm blocks instead of the spheres.", "Eigenes 1:200-Modell für 30 mm Mindestmaß: jedes Case ist sein hohles Unterteil und sein Deckel mit vier 30-mm-Bändern, die 3 mm vorstehen (unten, beidseits der Fuge, oberer Ring), und seinen acht Kugelecken von 52 mm, auf denen die oberen Cases weiter stehen; stehende Winkel fehlen. Verschlussschalen, Gegenstücke und Griffschalen sind 2-mm-Bleche. Jede Rolle ist ein Gehäuse von 95 x 43 x 85 mm über einem glatten Radzylinder 100 x 32 mm; das ersetzte Rad ist nicht mehr unterschieden. Der Schaum ist auf 30 mm verdickt; die Kugelecken des kleinen Cases sind in seinem Sperrholz abgeschnitten. In der Strukturliste sind die Füße der oberen Cases 40-mm-Klötze statt der Kugeln.")],
    500: [T("Own 1:500 model for a 75 mm feature: three hollow boxes whose outline is widened by 11 mm on every side so that it takes ball corners and hardware in (walls 20 mm in the model), each still divided into base and lid so that the lid of the small case can open; without ball corners the two upper cases stand directly on the trunk lid. A 30 mm band ring at bottom and top of each case, each latch and each handle dish as one 2 mm sheet, the latches of the small case ending at its joint. The castors are widened to print: housings 105 x 75 x 85 mm and wheels 100 x 75 mm instead of 32 mm. The foam is one 75 mm block on the floor of the small case.", "Eigenes 1:500-Modell für 75 mm Mindestmaß: drei hohle Kisten, deren Umriss allseitig um 11 mm verbreitert ist, sodass er Kugelecken und Beschläge aufnimmt (Wände im Modell 20 mm), jede weiter in Unterteil und Deckel geteilt, damit der Deckel des kleinen Cases öffnen kann; ohne Kugelecken stehen die zwei oberen Cases direkt auf dem Truhendeckel. Ein 30-mm-Bandring unten und oben an jedem Case, jeder Verschluss und jede Griffschale als ein 2-mm-Blech, die Verschlüsse des kleinen Cases enden an seiner Fuge. Die Rollen sind zum Drucken verbreitert: Gehäuse 105 x 75 x 85 mm und Räder 100 x 75 mm statt 32 mm. Der Schaum ist ein 75-mm-Block am Boden des kleinen Cases.")],
}
TAGS = ["used", "instrument", "music", "second-hand", "stage", "instrument-case", "hard-case", "wheeled-case", "castors", "plywood", "birch-plywood", "aluminium", "stacked", "stack", "stored", "reuse-depot", "band", "concert", "storage", "stickered"]
NEW_TAGS = {"flight-case": T("flight case", "Flightcase"), "butterfly-latch": T("butterfly latch", "Butterfly-Verschluss"), "ball-corner": T("ball corner", "Kugelecke"), "stencilled": T("stencilled", "schabloniert")}


def tags():
    """🏷️ The tags with their titles: existing ids from the shared table, new ids handwritten."""
    with open(TAGS_FILE, encoding="utf8") as f:
        table = json.load(f)
    return [{"id": t, "title": table[t]} for t in TAGS] + [{"id": t, "title": title} for t, title in NEW_TAGS.items()]


def asset():
    """🧳️ The whole asset."""
    lo, hi = bbox(50)
    return {
        "id": "used-instrument-flight-cases", "category": "objects",
        "title": T("Used Instrument Flight Cases", "Gebrauchte Flightcases"),
        "summary": T("A stack of three second-hand flight cases as a band, a rental company or a reuse depot stores them: a trunk of 1200 x 600 x 600 mm on four 100 mm swivel castors, a case of 600 x 500 x 400 mm and a small case of 400 x 540 x 250 mm with a hinged lid standing on its lid, 1.15 m high and 69 kg empty; 9 mm birch plywood under dark phenolic film, aluminium edge angles, zinc-plated ball corners, butterfly latches and sprung handles. Use left scratched and scuffed film, stencilled inventory numbers 07, 12 and 03, label ghosts and tape remains, dulled metal and one castor wheel replaced in grey rubber.",
                     "Ein Stapel aus drei gebrauchten Flightcases, wie eine Band, ein Verleih oder ein Gebrauchtlager sie aufbewahrt: eine Truhe von 1200 x 600 x 600 mm auf vier 100-mm-Lenkrollen, darauf ein Case von 600 x 500 x 400 mm und ein kleines Case von 400 x 540 x 250 mm mit Klappdeckel, 1,15 m hoch und leer 69 kg schwer; 9-mm-Birkensperrholz unter dunklem Phenolharzfilm, Aluminium-Kantenwinkel, verzinkte Kugelecken, Butterfly-Verschlüsse und gefederte Griffe. Der Gebrauch hinterließ zerkratzten und abgestoßenen Film, schablonierte Inventarnummern 07, 12 und 03, Etikettenschatten und Klebebandreste, mattes Metall und ein in grauem Gummi ersetztes Rollenrad."),
        "tags": tags(),
        "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion, row 53)", "method": "handcrafted", "created": "2026-12-24", "references": [{"id": r[0], "citation": r[1]} for r in REFERENCES],
                       "notes": T("Types, not brands: touring cases in truck-pack footprints as they are built from standard plywood, extrusions and hardware. Every number is in the reference table of the report (K/reports/used-instrument-flight-cases.md); dimensions and hardware sizes are catalogue-typical values from general knowledge, masses are summed from area, length and piece weights, forces are authored estimates; nothing is measured.",
                                  "Typen, keine Marken: Tourcases in Truckpack-Rastermaßen, wie sie aus üblichem Sperrholz, Profilen und Beschlägen gebaut werden. Jede Zahl steht in der Referenztabelle des Berichts (K/reports/used-instrument-flight-cases.md); Maße und Beschlaggrößen sind katalogtypische Werte aus allgemeiner Kenntnis, Massen aus Fläche, Länge und Stückgewichten summiert, Kräfte sind Schätzwerte; nichts ist gemessen.")}),
        "dimensions": {"heightM": round(hi[1] - lo[1], 4), "widthM": round(hi[0] - lo[0], 4), "depthM": round(hi[2] - lo[2], 4), "massKg": TOTAL_KG},
        "materials": materials(),
        "rig": {"kind": "mechanical", "root": "trunk", "bones": RIG},
        "anchors": anchors(),
        "representations": {str(s): {"status": "authored", "denominator": s, "validRange": {"minDenominator": RANGES[s][0], "maxDenominator": RANGES[s][1]}, "pens": PENS[s], "hatches": HATCHES[s], "geometry": geometry_of(s), "decisions": SCALE_TEXT[s]} for s in SCALES},
        "symbols": [],
        "poses": poses(),
        "clips": clips(),
        "thermal": {"environment": {"airTempC": 18, "meanRadiantTempC": 18, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
                    "passengers": [], "operating": [], "regions": regions(), "emitters": [],
                    "assumptions": [T("The cases are passive: no region draws power, every nameplate is 0 W. They follow the depot air at 18 degrees C; the 9 mm plywood (10 kJ/m2K) lags the thin metal edging.", "Die Cases sind passiv: keine Region nimmt Leistung auf, jedes Typenschild ist 0 W. Sie folgen der Depotluft von 18 Grad C; das 9-mm-Sperrholz (10 kJ/m2K) hinkt den dünnen Metallkanten nach."),
                                    T("Aged surfaces: the scratched phenolic film is matt (emissivity 0.90); dulled, scored anodising radiates more than new bright aluminium (0.25 against 0.05 to 0.1), dulled zinc plating 0.30 against 0.1 to 0.25 when new; both are authored estimates within the range of weathered metal in the literature.", "Gealterte Oberflächen: der zerkratzte Phenolharzfilm ist matt (Emissionsgrad 0,90); mattes, gerieftes Eloxal strahlt mehr als neues blankes Aluminium (0,25 statt 0,05 bis 0,1), matte Verzinkung 0,30 statt neu 0,1 bis 0,25; beides Schätzwerte im Literaturbereich bewitterter Metalle."),
                                    T("Carried, 3 percent of the fittings (the two grips) take the hand temperature of 33 degrees C; open, the foam lining is exposed to the room.", "Getragen nehmen 3 Prozent der Beschläge (die zwei Griffe) die Handtemperatur von 33 Grad C an; geöffnet liegt die Schaumauskleidung zum Raum frei.")]},
        "structure": {"gravityMS2": GRAVITY, "dynamics": "quasi-static", "supports": ["castor-front-right", "castor-front-left", "castor-rear-right", "castor-rear-left"],
                      "assumptions": [T("Each case is a box of 9 mm plywood panels joined along aluminium angles; the two upper cases stand with their four lower ball corners on the lid panel of the trunk, the trunk passes the 69.3 kg through its floor into four castor plates, forks, axles and wheels. Lifted off, the small case hangs as a rigid body on a pin at its two end handles; rolled, two hands are a horizontal roller 1.0 m above the floor against 2 x 6.8 N of rolling resistance.", "Jedes Case ist ein Kasten aus 9-mm-Sperrholzplatten, entlang von Aluminiumwinkeln gefügt; die zwei oberen Cases stehen mit ihren vier unteren Kugelecken auf der Deckelplatte der Truhe, die Truhe leitet die 69,3 kg über ihren Boden in vier Rollenplatten, Gabeln, Achsen und Räder. Abgehoben hängt das kleine Case als starrer Körper an einem Gelenk in seinen zwei Stirngriffen; gerollt sind zwei Hände ein horizontales Rollenlager 1,0 m über dem Boden gegen 2 x 6,8 N Rollwiderstand."),
                                      T("Masses from area, length and piece weights (empty cases): trunk 40.3 kg (plywood 3.6 m2 23.4, angle 9.6 m 3.0, lid profile 3.2, corners 0.7, latches 0.7, handles 1.6, hinges and rivets 1.8, foam 1.5, castors 4.4 of which the four wheels 1.8), upper case 16.8 kg (plywood 1.48 m2 9.6, angle 1.9, lid profile 2.0, hardware 2.7, foam 0.6), small case 12.2 kg (base 7.8, lid 4.4).", "Massen aus Fläche, Länge und Stückgewichten (leere Cases): Truhe 40,3 kg (Sperrholz 3,6 m2 23,4, Winkel 9,6 m 3,0, Deckelprofil 3,2, Ecken 0,7, Verschlüsse 0,7, Griffe 1,6, Scharniere und Nieten 1,8, Schaum 1,5, Rollen 4,4, davon die vier Räder 1,8), oberes Case 16,8 kg (Sperrholz 1,48 m2 9,6, Winkel 1,9, Deckelprofil 2,0, Beschläge 2,7, Schaum 0,6), kleines Case 12,2 kg (Unterteil 7,8, Deckel 4,4).")],
                      "clinical": False},
        "volumes": {str(s): {"status": "authored", "denominator": s, "body": body_solids(s), "thermal": thermal_solids(s), "structure": structure_solids(s), "decisions": VOLUME_TEXT[s]} for s in SCALES},
        "presentation": {"defaultPose": "stored", "defaultClip": "lid-open", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }


def main():
    """💾️ Writes the asset document."""
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset()}
    with open(OUT, "w", encoding="utf8") as f:
        json.dump(doc, f, ensure_ascii=False)
    a = doc["asset"]
    print("[DEBUG] dimensions", a["dimensions"], "bones", len(a["rig"]["bones"]))
    for s in SCALES:
        v = a["volumes"][str(s)]
        g = a["representations"][str(s)]["geometry"]
        lo, hi = bbox(s)
        print(f"[DEBUG] 1:{s} body {len(v['body'])} thermal {len(v['thermal'])} structure {len(v['structure'])} shapes e {len(g['elevation'])} f {len(g['front'])} p {len(g['plan'])} box {[round(hi[i] - lo[i], 3) for i in range(3)]}")


if __name__ == "__main__":
    main()
