"""🔊️ Authors `used-pa-system` from nothing: every hand-chosen number of the rig, the four scale models, the 2D drawings, thermal, structure, poses and clips, written to `🔣️.json` next to this file.

Run: `python3 author-used-pa-system.py` (regenerates the whole document).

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


SPK_X = 0.85
SPK_W, SPK_WB, SPK_D, SPK_H = 0.385, 0.245, 0.335, 0.615
ZF, ZB = -SPK_D / 2, SPK_D / 2
YB = 1.06
POLE_Y0, POLE_L, SOCKET = 0.16, 0.98, 0.08
MAST_Y0, MAST_Y1, MAST_R, POLE_R = 0.12, 1.02, 0.019, 0.0175
STAND_L = 1.04
HINGE_Y, BRACE_Y = 0.60, 0.30
LEG_R, FOOT_RAD, FOOT_Y, CAP_R = 0.0125, 0.55, 0.018, 0.018
JACK_DY = 0.20
ZJ = ZB + 0.045
CABLE_R = 0.004
JACK_Y = YB + JACK_DY
FEED_L = 0.66
MIX_W, MIX_H, MIX_D, MIX_FOOT = 0.48, 0.30, 0.28, 0.012
MZF, MZB, MZT = -MIX_D / 2, MIX_D / 2, -MIX_D / 2
OUT_X, OUT_Y = 0.20, 0.15
TAIL_X = 0.10
PANEL_P0 = (MZF, MIX_FOOT)
_pl = math.hypot(MZT - MZF, MIX_H - MIX_FOOT)
PANEL_D = ((MZT - MZF) / _pl, (MIX_H - MIX_FOOT) / _pl)
PANEL_N = (-PANEL_D[1], PANEL_D[0])
KNOB_ROWS = [0.100, 0.135, 0.170, 0.205, 0.240]
KNOB_X0, KNOB_DX = -0.200, 0.036
LIFT = 0.25
EXTEND = 0.45


def panel(s, n=0.0):
    """🎚️ A point (z, y) on the reclined control panel, `s` metres up the panel and `n` metres proud of the case."""
    return (PANEL_P0[0] + PANEL_D[0] * s + PANEL_N[0] * n, PANEL_P0[1] + PANEL_D[1] * s + PANEL_N[1] * n)


def bones():
    """🦴️ The rig: the floor, the powered mixer, and per side the tripod, the telescopic pole, the speaker and its cable."""
    out = [
        {"id": "floor", "parent": None, "title": T("Floor of the depot", "Boden des Depots"), "x": 0.0, "y": 0.0, "angleDeg": 0, "lengthM": 0.05, "joint": {"type": "fixed"}},
        {"id": "mixer", "parent": "floor", "title": T("Powered mixer in its case", "Powermixer in seinem Gehäuse"), "x": -MIX_W / 2, "y": 0.0, "angleDeg": 0, "lengthM": MIX_W, "joint": {"type": "fixed"},
         "mass": {"kg": 13.8, "comX": MIX_W / 2, "comY": 0.15, "distribution": "point", "source": "authored-estimate", "reference": "powered-mixer-catalogue"}},
    ]
    for side, k, en, de in (("l", -1, "left", "links"), ("r", 1, "right", "rechts")):
        x = k * SPK_X
        out += [
            {"id": f"stand-{side}", "parent": "floor", "title": T(f"Tripod base and outer tube of the {en} speaker stand", f"Dreibein und Außenrohr des Boxenstativs {de}"), "x": x, "y": 0.0, "angleDeg": 90, "lengthM": STAND_L, "joint": {"type": "fixed"},
             "mass": {"kg": 3.9, "comX": 0.50, "comY": 0.0, "distribution": "point", "source": "authored-estimate", "reference": "speaker-stand-catalogue"}},
            {"id": f"pole-{side}", "parent": f"stand-{side}", "title": T(f"Telescopic 35 mm pole of the {en} stand", f"Ausziehbares 35-mm-Rohr des Stativs {de}"), "x": POLE_Y0, "y": 0.0, "angleDeg": 0, "lengthM": POLE_L,
             "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0.0, "maxM": 0.6}, "mass": {"kg": 1.25, "comX": POLE_L / 2, "comY": 0.0, "distribution": "uniform", "source": "authored-estimate", "reference": "speaker-stand-catalogue"}},
            {"id": f"spk-{side}", "parent": f"pole-{side}", "title": T(f"Passive 12 inch speaker cabinet, {en}, from the pole socket to the top", f"Passive 12-Zoll-Box {de}, vom Hochständerflansch bis zur Oberseite"), "x": POLE_L - SOCKET, "y": 0.0, "angleDeg": 0, "lengthM": SPK_H,
             "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0.0, "maxM": 0.3}, "mass": {"kg": 16.0, "comX": 0.29, "comY": 0.0, "distribution": "point", "source": "authored-estimate", "reference": "pa-speaker-catalogue"}},
            {"id": f"cable-{side}", "parent": "floor", "title": T(f"Speaker cable of the {en} speaker, from the floor up to the jack", f"Lautsprecherkabel der Box {de}, vom Boden bis zur Buchse"), "x": x, "y": 0.0, "z": ZJ, "angleDeg": 90, "lengthM": JACK_Y, "joint": {"type": "fixed"},
             "mass": {"kg": 0.45, "comX": 0.35, "comY": 0.0, "distribution": "point", "source": "authored-estimate", "reference": "cable-catalogue"}},
        ]
    return out


RIG = bones()
ORIGIN = {"floor": (0.0, 0.0, 0.0), "mixer": (-MIX_W / 2, 0.0, 0.0)}
VERTICAL = set()
for _side, _k in (("l", -1), ("r", 1)):
    ORIGIN[f"stand-{_side}"] = (_k * SPK_X, 0.0, 0.0)
    ORIGIN[f"pole-{_side}"] = (_k * SPK_X, POLE_Y0, 0.0)
    ORIGIN[f"spk-{_side}"] = (_k * SPK_X, YB, 0.0)
    ORIGIN[f"cable-{_side}"] = (_k * SPK_X, 0.0, ZJ)
    VERTICAL |= {f"stand-{_side}", f"pole-{_side}", f"spk-{_side}", f"cable-{_side}"}
assert abs(POLE_Y0 + POLE_L - SOCKET - YB) < 1e-9


def loc(bone, p):
    """🏠️ A world rest point in the frame of a bone (upright bones: u up, v towards -x, w lateral)."""
    o = ORIGIN[bone]
    d = (p[0] - o[0], p[1] - o[1], p[2] - o[2])
    return [r5(d[1]), r5(-d[0]), r5(d[2])] if bone in VERTICAL else [r5(d[0]), r5(d[1]), r5(d[2])]


def locv(bone, v):
    """🧭️ A world vector in the frame of a bone."""
    return [r5(v[1]), r5(-v[0]), r5(v[2])] if bone in VERTICAL else [r5(v[0]), r5(v[1]), r5(v[2])]


def elev(bone, pts):
    """🖼️ World (x, y) points as side-elevation coordinates of a bone."""
    o = ORIGIN[bone]
    return [[r5(p[1] - o[1]), r5(-(p[0] - o[0]))] if bone in VERTICAL else [r5(p[0] - o[0]), r5(p[1] - o[1])] for p in pts]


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


def box(sid, bone, material, role, tone, x0, x1, y0, y1, z0, z1, r=0.0, **extra):
    """📦️ A world-aligned box between two corners."""
    size = (x1 - x0, y1 - y0, z1 - z0)
    s = base(sid, bone, "box", material, role, tone, extra)
    s["size"] = [r5(size[1]), r5(size[0]), r5(size[2])] if bone in VERTICAL else [r5(c) for c in size]
    if r > 0:
        s["cornerRadius"] = r
    s["transform"] = {"translation": loc(bone, ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2))}
    pts = [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]
    return s, pts


def turned(sid, bone, material, role, tone, p0, p1, profile, **extra):
    """⚙️ A turned part: the [axial, radial] profile about the axis from the world point `p0` towards `p1`; a number is a plain tube of that radius."""
    axis = unit(tuple(p1[i] - p0[i] for i in range(3)))
    length = math.dist(p0, p1)
    if not isinstance(profile, list):
        profile = [(0.0, 0.0), (0.0, profile), (length, profile), (length, 0.0)]
    s = base(sid, bone, "revolve", material, role, tone, extra)
    s["profile"] = [[r5(a), r5(b)] for a, b in profile]
    s["axis"] = locv(bone, axis)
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


def ball(sid, bone, material, role, tone, c, radii, **extra):
    """🔮️ An ellipsoid about a world point with world-aligned radii."""
    s = base(sid, bone, "ellipsoid", material, role, tone, extra)
    s["radii"] = [r5(radii[1]), r5(radii[0]), r5(radii[2])] if bone in VERTICAL else [r5(c_) for c_ in radii]
    s["transform"] = {"translation": loc(bone, c)}
    pts = []
    for i in range(-6, 7):
        la = math.pi * i / 12
        for j in range(24):
            lo = 2 * math.pi * j / 24
            pts.append((c[0] + radii[0] * math.cos(la) * math.cos(lo), c[1] + radii[1] * math.sin(la), c[2] + radii[2] * math.cos(la) * math.sin(lo)))
    return s, pts


def cord(sid, bone, material, role, tone, p0, p1, r, **extra):
    """〰️ A cable run: the capsule between two world points."""
    s = base(sid, bone, "capsule", material, role, tone, extra)
    s["p0"], s["p1"], s["r0"], s["r1"] = loc(bone, p0), loc(bone, p1), r, r
    pts = []
    for c in (p0, p1):
        pts += ball("", "floor", "", "", 0, c, (r, r, r))[1]
    return s, pts


def prism_y(sid, bone, material, role, tone, plan, y0, y1, hole=None, **extra):
    """🏛️ An upright prism: the plan polygon (x, z) pushed from the height `y0` to `y1`."""
    o = ORIGIN[bone]
    s = base(sid, bone, "extrude", material, role, tone, extra)
    if bone in VERTICAL:
        s["plane"], to = "yz", lambda q: [(-(x - o[0]), z - o[2]) for x, z in q]
    else:
        s["plane"], to = "zx", lambda q: [(z - o[2], x - o[0]) for x, z in q]
    s["profile"] = [[r5(a), r5(b)] for a, b in ccw(to(plan))]
    if hole:
        s["holes"] = [[[r5(a), r5(b)] for a, b in reversed(ccw(to(hole)))]]
    s["from"], s["to"] = r5(y0 - o[1]), r5(y1 - o[1])
    return s, [(x, y, z) for x, z in plan for y in (y0, y1)]


def prism_x(sid, bone, material, role, tone, side, x0, x1, hole=None, **extra):
    """🧇️ A prism along x on a level bone: the side polygon (z, y) pushed from `x0` to `x1`."""
    o = ORIGIN[bone]
    s = base(sid, bone, "extrude", material, role, tone, extra)
    s["plane"] = "yz"
    s["profile"] = [[r5(a), r5(b)] for a, b in ccw([(y - o[1], z - o[2]) for z, y in side])]
    if hole:
        s["holes"] = [[[r5(a), r5(b)] for a, b in reversed(ccw([(y - o[1], z - o[2]) for z, y in hole]))]]
    s["from"], s["to"] = r5(x0 - o[0]), r5(x1 - o[0])
    return s, [(x, y, z) for z, y in side for x in (x0, x1)]


def P(made, region, views="efp", along=None, turn=None, hatch=None, thermal="ref", struct=None, role2d=None, tone2d=None, custom=None):
    """🧩️ One part: its body solid, the world sample points of every copy, its thermal region, the views it is drawn in and its structural labels. `along` = (count, world step) repeats it by translation, `turn` = (count, x, z) about the upright axis through that point."""
    solid, pts = made
    copies = [pts]
    bone = solid["bone"]
    if along:
        count, step = along
        solid["repeat"] = {"count": count, "translation": locv(bone, step)}
        copies = [[(p[0] + step[0] * k, p[1] + step[1] * k, p[2] + step[2] * k) for p in pts] for k in range(count)]
    if turn:
        count, cx, cz = turn
        solid["repeat"] = {"count": count, "rotationAxis": [1, 0, 0], "rotationRad": round(2 * math.pi / count, 6), "origin": loc(bone, (cx, ORIGIN[bone][1], cz))}
        copies = []
        for k in range(count):
            a = 2 * math.pi * k / count
            copies.append([(cx + (p[0] - cx) * math.cos(a) - (p[2] - cz) * math.sin(a), p[1], cz + (p[0] - cx) * math.sin(a) + (p[2] - cz) * math.cos(a)) for p in pts])
    return {"solid": solid, "copies": copies, "region": region, "views": views, "hatch": hatch, "thermal": thermal, "struct": struct or [], "role2d": role2d, "tone2d": tone2d, "custom": custom or {}}


def trapezoid(x, front, back, zf, zb):
    """🔷️ The plan of a trapezoidal cabinet about the axis x: `front` wide at `zf`, `back` wide at `zb`."""
    return [(x - front / 2, zf), (x + front / 2, zf), (x + back / 2, zb), (x - back / 2, zb)]


def side_point(x, k, t, n):
    """↗️ A plan point on the slanted side of a cabinet (k = -1 the side towards -x, +1 towards +x): the fraction `t` from front to back and `n` metres outwards."""
    ax, bx = x + k * SPK_W / 2, x + k * SPK_WB / 2
    length = math.hypot(bx - ax, SPK_D)
    tx, tz = (bx - ax) / length, SPK_D / length
    nx, nz = k * tz, -k * tx
    return (ax + (bx - ax) * t + nx * n, ZF + SPK_D * t + nz * n)


def speaker_parts(s, side, k):
    """🔈️ One passive 12 inch two-way speaker on its pole at scale 1:s (world metres, cabinet bottom at YB in the stored pose)."""
    b, x = f"spk-{side}", k * SPK_X
    top = YB + SPK_H
    parts = []
    if s == 50:
        parts.append(P(prism_y(f"spk-{side}-cabinet", b, "painted-plywood", "body", 0.16, trapezoid(x, SPK_W, SPK_WB, ZF, ZB), YB, top), "cabinets"))
        arc = [(x - 0.1725 + 0.345 * i / 10, ZF - 0.015 * (1 - (2 * i / 10 - 1) ** 2)) for i in range(11)]
        parts.append(P(prism_y(f"spk-{side}-grille", b, "grille-steel", "body", 0.34, arc, YB + 0.025, YB + 0.590), "grilles", hatch="perforation"))
        for name, cx, cz in (("front-a", x - 0.1805, ZF + 0.012), ("front-b", x + 0.1805, ZF + 0.012), ("rear-a", x - 0.1125, ZB - 0.012), ("rear-b", x + 0.1125, ZB - 0.012)):
            parts.append(P(ball(f"spk-{side}-corner-{name}", b, "corner-plastic", "detail", 0.1, (cx, YB + 0.012, cz), (0.02, 0.02, 0.02)), "cabinets", along=(2, (0.0, SPK_H - 0.024, 0.0))))
        for name, kk in (("a", -1), ("b", 1)):
            plate = [side_point(x, kk, 0.30, -0.004), side_point(x, kk, 0.72, -0.004), side_point(x, kk, 0.72, 0.004), side_point(x, kk, 0.30, 0.004)]
            parts.append(P(prism_y(f"spk-{side}-handle-{name}", b, "black-steel", "detail", 0.22, plate, YB + 0.36, YB + 0.52), "cabinets"))
        parts.append(P(box(f"spk-{side}-connector-plate", b, "black-steel", "detail", 0.25, x - 0.05, x + 0.05, YB + 0.13, YB + 0.27, ZB, ZB + 0.008), "cabinets"))
        parts.append(P(turned(f"spk-{side}-plug", b, "plug-metal", "detail", 0.7, (x, JACK_Y, ZB + 0.008), (x, JACK_Y, ZJ), 0.0065), "cables"))
        parts.append(P(turned(f"spk-{side}-feet-front", b, "rubber", "detail", 0.08, (x - 0.13, YB - 0.010, ZF + 0.05), (x - 0.13, YB, ZF + 0.05), 0.019), "cabinets", along=(2, (0.26, 0.0, 0.0))))
        parts.append(P(turned(f"spk-{side}-feet-rear", b, "rubber", "detail", 0.08, (x - 0.085, YB - 0.010, ZB - 0.05), (x - 0.085, YB, ZB - 0.05), 0.019), "cabinets", along=(2, (0.17, 0.0, 0.0))))
        parts.append(P(turned(f"spk-{side}-socket-flange", b, "black-steel", "detail", 0.2, (x, YB - 0.008, 0.0), (x, YB, 0.0), 0.05), "cabinets"))
        parts.append(P(box(f"spk-{side}-tape", b, "gaffer-tape", "texture", 0.55, x - 0.02 + 0.05 * k, x + 0.08 + 0.05 * k, top, top + 0.0015, ZF + 0.03, ZF + 0.078, texture=True), "cabinets", views=""))
        parts.append(P(cord(f"spk-{side}-cable-end", b, "cable-rubber", "body", 0.1, (x, JACK_Y, ZJ), (x, JACK_Y - FEED_L, ZJ), CABLE_R, slender=True), "cables"))
        return parts
    if s == 100:
        parts.append(P(prism_y(f"spk-{side}-cabinet", b, "painted-plywood", "body", 0.16, trapezoid(x, SPK_W, SPK_WB, ZF, ZB), YB, top), "cabinets"))
        parts.append(P(prism_y(f"spk-{side}-grille", b, "grille-steel", "body", 0.34, trapezoid(x, 0.330, 0.345, ZF - 0.015, ZF), YB + 0.025, YB + 0.590), "grilles", hatch="perforation"))
        parts.append(P(cord(f"spk-{side}-cable-end", b, "cable-rubber", "body", 0.1, (x, JACK_Y, ZB), (x, JACK_Y - FEED_L, ZJ), CABLE_R, slender=True), "cables"))
        return parts
    parts.append(P(prism_y(f"spk-{side}-cabinet", b, "painted-plywood", "body", 0.16, trapezoid(x, SPK_W if s == 200 else 0.38, SPK_WB if s == 200 else 0.25, ZF - 0.015, ZB), YB, top), "cabinets"))
    inset = 0.02 if s == 200 else 0.0
    parts.append(P(box(f"spk-{side}-grille", b, "grille-steel", "body", 0.34, x - 0.1725 + inset / 2, x + 0.1725 - inset / 2, YB + 0.025 + inset, YB + 0.590 - inset, ZF - 0.0165, ZF - 0.015, sheet=True), "grilles", views="e"))
    parts.append(P(cord(f"spk-{side}-cable-end", b, "cable-rubber", "body", 0.1, (x, JACK_Y, ZB), (x, JACK_Y - (FEED_L if s == 200 else 0.70), ZJ), CABLE_R, slender=True), "cables"))
    return parts


def stand_parts(s, side, k):
    """🗼️ One steel tripod speaker stand with its telescopic pole at scale 1:s."""
    st, po, x = f"stand-{side}", f"pole-{side}", k * SPK_X
    parts = []
    slim = s >= 200
    leg_end = FOOT_Y if s <= 100 else 0.010
    parts.append(P(turned(f"stand-{side}-mast", st, "stand-steel", "body", 0.14, (x, MAST_Y0, 0.0), (x, MAST_Y1 if s <= 100 else STAND_L, 0.0), MAST_R, **({"slender": True} if slim else {})), "stands", struct=[(st, "member")]))
    parts.append(P(turned(f"stand-{side}-legs", st, "stand-steel", "body", 0.14, (x, HINGE_Y, -0.024), (x, leg_end, -FOOT_RAD - (0.013 if slim else 0.0)), LEG_R, **({"slender": True} if slim else {})), "stands", turn=(3, x, 0.0), struct=[(st, "member")]))
    parts.append(P(turned(f"pole-{side}-tube", po, "pole-steel", "body", 0.3, (x, POLE_Y0, 0.0), (x, POLE_Y0 + POLE_L, 0.0), POLE_R, **({"slender": True} if slim else {})), "stands", struct=[(po, "member")]))
    if s == 500:
        return parts
    if s == 200:
        parts.append(P(turned(f"stand-{side}-hinge", st, "collar-nylon", "detail", 0.2, (x, HINGE_Y - 0.03, 0.0), (x, HINGE_Y + 0.03, 0.0), 0.038), "stands", struct=[(st, "joint")]))
        return parts
    hinge = [(0, 0), (0, 0.030), (0.008, 0.036), (0.042, 0.036), (0.050, 0.030), (0.050, 0)] if s == 50 else 0.036
    parts.append(P(turned(f"stand-{side}-hinge", st, "collar-nylon", "detail", 0.2, (x, HINGE_Y - 0.025, 0.0), (x, HINGE_Y + 0.025, 0.0), hinge), "stands", struct=[(st, "joint")]))
    parts.append(P(turned(f"stand-{side}-slider", st, "collar-nylon", "detail", 0.2, (x, BRACE_Y - 0.02, 0.0), (x, BRACE_Y + 0.02, 0.0), 0.032), "stands"))
    parts.append(P(turned(f"stand-{side}-braces", st, "stand-steel", "body", 0.14, (x, BRACE_Y, -0.020), (x, HINGE_Y - (HINGE_Y - FOOT_Y) * 0.5, -0.287), 0.005, **({"slender": True} if s == 100 else {})), "stands", turn=(3, x, 0.0)))
    parts.append(P(ball(f"stand-{side}-foot-caps", st, "rubber", "detail", 0.08, (x, FOOT_Y, -FOOT_RAD), (CAP_R, CAP_R, CAP_R)), "stands", turn=(3, x, 0.0)))
    clamp = [(0, 0), (0, 0.024), (0.006, 0.027), (0.034, 0.027), (0.040, 0.024), (0.040, 0)] if s == 50 else 0.027
    parts.append(P(turned(f"stand-{side}-clamp", st, "collar-nylon", "detail", 0.2, (x, 1.00, 0.0), (x, STAND_L, 0.0), clamp), "stands"))
    if s == 50:
        parts.append(P(turned(f"stand-{side}-clamp-knob", st, "collar-nylon", "detail", 0.12, (x + 0.024 * k, 1.02, 0.0), (x + 0.068 * k, 1.02, 0.0), [(0, 0), (0, 0.005), (0.022, 0.005), (0.022, 0.014), (0.044, 0.012), (0.044, 0)]), "stands"))
    return parts


def cable_parts(s, side, k):
    """🔌️ One speaker cable at scale 1:s: the drop behind the stand, the spare coil, the run on the floor and the rise into the mixer output."""
    b, x = f"cable-{side}", k * SPK_X
    parts = []
    end_x = -k * TAIL_X
    parts.append(P(cord(f"cable-{side}-drop", b, "cable-rubber", "body", 0.1, (x, CABLE_R, ZJ), (x, JACK_Y - 0.05 if s < 500 else 0.95, ZJ), CABLE_R, slender=True), "cables", struct=[(b, "member")]))
    if s == 500:
        parts.append(P(cord(f"cable-{side}-run", b, "cable-rubber", "body", 0.1, (x, CABLE_R, ZJ), (-k * 0.21, CABLE_R, MZB + CABLE_R), CABLE_R, slender=True), "cables"))
        return parts
    parts.append(P(cord(f"cable-{side}-run", b, "cable-rubber", "body", 0.1, (x, CABLE_R, ZJ), (end_x, CABLE_R, ZJ), CABLE_R, slender=True), "cables"))
    rise_from = (-k * OUT_X, OUT_Y, MZB + (0.045 if s == 50 else 0.0))
    parts.append(P(cord(f"cable-{side}-rise", b, "cable-rubber", "body", 0.1, (end_x, CABLE_R, ZJ), rise_from, CABLE_R, slender=True), "cables"))
    if s <= 100:
        n = 16 if s == 50 else 8
        tube = 0.012 if s == 50 else 0.0125
        loop = [(0.012 + tube * math.cos(2 * math.pi * i / n), 0.12 + tube * math.sin(2 * math.pi * i / n)) for i in range(n)]
        loop.append(loop[0])
        parts.append(P(turned(f"cable-{side}-coil", b, "cable-rubber", "body", 0.1, (x - k * 0.12, 0.0, ZJ), (x - k * 0.12, 0.024, ZJ), loop), "cables",
                       custom={"plan": {"kind": "path", "d": " ".join("M " + " L ".join(f"{r5(px)} {r5(pz)}" for px, pz in ring) + " Z" for ring in (circle(x - k * 0.12, ZJ, 0.12 + tube, 32), list(reversed(circle(x - k * 0.12, ZJ, 0.12 - tube, 32)))))}}))
    if s == 50:
        parts.append(P(turned(f"cable-{side}-mixer-plug", b, "plug-metal", "detail", 0.7, (-k * OUT_X, OUT_Y, MZB), (-k * OUT_X, OUT_Y, MZB + 0.045), 0.0065), "cables"))
    return parts


def mixer_parts(s):
    """🎛️ The box-type powered mixer on the floor at scale 1:s."""
    m = "mixer"
    hw = MIX_W / 2
    parts = []
    bottom = MIX_FOOT if s == 50 else 0.0
    case = [(MZF + (bottom - MIX_FOOT) * PANEL_D[0] / PANEL_D[1], bottom), (MZB, bottom), (MZB, MIX_H), (MZT, MIX_H)]
    parts.append(P(prism_x("mixer-case", m, "case-vinyl", "body", 0.2, case, -hw, hw), "mixer-case"))
    a, c = panel(0.020 if s <= 100 else 0.030), panel(0.275 if s <= 100 else 0.265)
    a2, c2 = panel(0.020 if s <= 100 else 0.030, 0.002), panel(0.275 if s <= 100 else 0.265, 0.002)
    pw = 0.225 if s <= 100 else 0.215
    parts.append(P(box("mixer-panel", m, "panel-steel", "body", 0.42, -pw, pw, a[1], c[1], a2[0], a[0], sheet=True), "mixer-chassis", views="e" if s >= 200 else "efp"))
    if s >= 200:
        parts.append(P(cord("mixer-mains-cord", m, "cable-rubber", "body", 0.1, (0.17, 0.06 if s == 200 else 0.075, MZB), (0.52, CABLE_R, 0.419), CABLE_R, slender=True), "cables"))
        return parts
    parts.append(P(box("mixer-handle", m, "handle-rubber", "body", 0.1, -0.08, 0.08, MIX_H, MIX_H + (0.024 if s == 50 else 0.03), -0.015, 0.015, 0.008 if s == 50 else 0.0), "mixer-case"))
    parts.append(P(box("mixer-fan-grille", m, "panel-steel", "detail", 0.3, hw, hw + 0.0015, 0.10, 0.24, -0.05, 0.09, sheet=True), "mixer-chassis", views="f"))
    if s == 50:
        knob = [(0, 0), (0, 0.008), (0.003, 0.008), (0.004, 0.007), (0.013, 0.0065), (0.013, 0)]
        for j, row in enumerate(KNOB_ROWS):
            z0, y0 = panel(row, 0.002)
            z1, y1 = panel(row, 0.015)
            parts.append(P(turned(f"mixer-knobs-row-{j + 1}", m, "knob-plastic", "detail", 0.62 if j < 3 else 0.8, (KNOB_X0, y0, z0), (KNOB_X0, y1, z1), knob), "mixer-chassis", views="e", along=(8, (KNOB_DX, 0.0, 0.0))))
        z0, y0 = panel(0.100, 0.002)
        z1, y1 = panel(0.100, 0.017)
        parts.append(P(turned("mixer-master-knobs", m, "knob-plastic", "detail", 0.85, (0.125, y0, z0), (0.125, y1, z1), [(0, 0), (0, 0.011), (0.004, 0.011), (0.005, 0.0095), (0.015, 0.009), (0.015, 0)]), "mixer-chassis", views="e", along=(3, (0.036, 0.0, 0.0))))
        parts.append(P(turned("mixer-feet-front", m, "rubber", "detail", 0.08, (-0.19, 0.0, -0.10), (-0.19, MIX_FOOT, -0.10), 0.016), "mixer-case", along=(2, (0.38, 0.0, 0.0))))
        parts.append(P(turned("mixer-feet-rear", m, "rubber", "detail", 0.08, (-0.19, 0.0, 0.10), (-0.19, MIX_FOOT, 0.10), 0.016), "mixer-case", along=(2, (0.38, 0.0, 0.0))))
        parts.append(P(box("mixer-mains-inlet", m, "knob-plastic", "detail", 0.1, 0.150, 0.190, 0.042, 0.078, MZB, MZB + 0.010), "mixer-chassis"))
        parts.append(P(box("mixer-sticker", m, "gaffer-tape", "texture", 0.8, -0.20, -0.11, MIX_H, MIX_H + 0.001, 0.03, 0.09, texture=True), "mixer-case", views=""))
        parts.append(P(cord("mixer-mains-drop", m, "cable-rubber", "body", 0.1, (0.17, 0.06, MZB + 0.010), (0.17, CABLE_R, 0.33), CABLE_R, slender=True), "cables"))
        parts.append(P(cord("mixer-mains-run", m, "cable-rubber", "body", 0.1, (0.17, CABLE_R, 0.33), (0.52, CABLE_R, 0.40), CABLE_R, slender=True), "cables"))
        parts.append(P(box("mixer-mains-plug", m, "knob-plastic", "detail", 0.12, 0.515, 0.565, 0.0, 0.036, 0.383, 0.423, 0.006), "cables"))
        return parts
    for j, row in enumerate(KNOB_ROWS):
        bar = [panel(row - 0.008, 0.002), panel(row + 0.008, 0.002), panel(row + 0.008, 0.018), panel(row - 0.008, 0.018)]
        parts.append(P(prism_x(f"mixer-knob-bar-{j + 1}", m, "knob-plastic", "detail", 0.62 if j < 3 else 0.8, bar, KNOB_X0 - 0.008, KNOB_X0 + 7 * KNOB_DX + 0.008), "mixer-chassis", views="e", role2d="detail"))
    bar = [panel(0.090, 0.002), panel(0.110, 0.002), panel(0.110, 0.018), panel(0.090, 0.018)]
    parts.append(P(prism_x("mixer-master-bar", m, "knob-plastic", "detail", 0.85, bar, 0.115, 0.207), "mixer-chassis", views="e", role2d="detail"))
    parts.append(P(cord("mixer-mains-drop", m, "cable-rubber", "body", 0.1, (0.17, 0.06, MZB), (0.17, CABLE_R, 0.33), CABLE_R, slender=True), "cables"))
    parts.append(P(cord("mixer-mains-run", m, "cable-rubber", "body", 0.1, (0.17, CABLE_R, 0.33), (0.52, CABLE_R, 0.419), CABLE_R, slender=True), "cables"))
    return parts


PARTS = {}


def all_parts(s):
    """🗃️ Every part of the asset at scale 1:s."""
    if s not in PARTS:
        parts = mixer_parts(s)
        for side, k in (("l", -1), ("r", 1)):
            parts += stand_parts(s, side, k) + speaker_parts(s, side, k) + cable_parts(s, side, k)
        PARTS[s] = parts
    return PARTS[s]


VIEW_SCORE = {"elevation": lambda pts: -min(p[2] for p in pts), "front": lambda pts: max(p[0] for p in pts), "plan": lambda pts: max(p[1] for p in pts)}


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
            depth = round(3.0 + VIEW_SCORE[view](world) * (2.0 if view != "plan" else 1.0) + counters[view] * 1e-4, 4)
            shape = {"id": sid, "bone": bone, "role": role, "z": depth, "filled": True, "tone": tone, "material": s["material"], "region": part["region"]}
            if part["hatch"] and view == "elevation":
                shape["hatch"] = part["hatch"]
            if view == "elevation":
                ring = [list(p) for p in hull([tuple(q) for q in elev(bone, [(p[0], p[1]) for p in world])])]
            elif view == "front":
                ring = [[r5(p[0]), r5(p[1])] for p in hull([(p[2], p[1]) for p in world])]
            else:
                ring = [[r5(p[0]), r5(p[1])] for p in hull([(p[0], p[2]) for p in world])]
            shape.update(part["custom"].get(view) or {"kind": "poly", "points": ring, "closed": True})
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


def circle(cx, cy, r, n=20):
    """⭕️ A polygon around a circle."""
    return [(cx + r * math.cos(2 * math.pi * i / n), cy + r * math.sin(2 * math.pi * i / n)) for i in range(n)]


def detail_strokes(scale):
    """🖊️ The hand-drawn details of one scale: drivers behind the grilles, dents, scratches, scuffed corners, tape, the controls of the mixer and the chipped paint of the stands."""
    out = {"elevation": [], "front": [], "plan": []}
    e, f = out["elevation"], out["front"]
    if scale >= 200:
        return out
    for side, k in (("l", -1), ("r", 1)):
        b, x = f"spk-{side}", k * SPK_X
        E = lambda pts, b=b: elev(b, pts)
        e.append(stroke(f"spk-{side}-woofer-ring", b, "texture", 8.0, E(circle(x, YB + 0.215, 0.150, 28)), "grilles", "grille-steel", tone=0.2, closed=True))
        e.append(stroke(f"spk-{side}-horn-mouth", b, "texture", 8.01, E([(x - 0.13, YB + 0.445), (x + 0.13, YB + 0.445), (x + 0.13, YB + 0.555), (x - 0.13, YB + 0.555)]), "grilles", "grille-steel", tone=0.2, closed=True))
        if scale == 50:
            e.append(stroke(f"spk-{side}-dust-cap", b, "texture", 8.02, E(circle(x, YB + 0.215, 0.05, 16)), "grilles", "grille-steel", tone=0.2, closed=True))
            e.append(stroke(f"spk-{side}-horn-throat", b, "texture", 8.03, E([(x - 0.02, YB + 0.487), (x + 0.02, YB + 0.487), (x + 0.02, YB + 0.513), (x - 0.02, YB + 0.513)]), "grilles", "grille-steel", tone=0.2, closed=True))
            for i, (dx, dy, lx, ly) in enumerate([(-0.11, 0.33, 0.07, 0.04), (0.02, 0.38, 0.09, -0.03), (-0.06, 0.07, 0.11, 0.02), (0.08, 0.12, 0.03, 0.07)]):
                e.append(stroke(f"spk-{side}-scratch-{i + 1}", b, "texture", 8.1 + i * 0.001, E([(x + k * dx, YB + dy), (x + k * dx + lx * 0.5, YB + dy + ly * 0.6), (x + k * dx + lx, YB + dy + ly)]), "grilles", "grille-steel", tone=0.7))
            for i, (cx, cy) in enumerate([(-0.1805, 0.012), (0.1805, 0.012), (0.1805, SPK_H - 0.012)]):
                e.append(stroke(f"spk-{side}-corner-scuff-{i + 1}", b, "texture", 8.2 + i * 0.001, E(circle(x + cx, YB + cy, 0.009, 8)), "cabinets", "corner-plastic", tone=0.55, closed=True, filled=True))
        dent = [(-0.075, 0.300), (-0.030, 0.318), (0.004, 0.296), (0.010, 0.262), (-0.024, 0.240), (-0.066, 0.252)] if side == "l" else [(0.040, 0.098), (0.090, 0.110), (0.108, 0.082), (0.084, 0.056), (0.048, 0.064)]
        e.append(stroke(f"spk-{side}-grille-dent", b, "texture", 8.05, E([(x + dx, YB + dy) for dx, dy in dent]), "grilles", "grille-steel", tone=0.52, closed=True, filled=True))
        e.append(stroke(f"spk-{side}-tape-rest", b, "texture", 8.06, E([(x - 0.02 + 0.05 * k, YB + SPK_H - 0.022), (x + 0.08 + 0.05 * k, YB + SPK_H - 0.022), (x + 0.08 + 0.05 * k, YB + SPK_H), (x - 0.02 + 0.05 * k, YB + SPK_H)]), "cabinets", "gaffer-tape", tone=0.55, closed=True, filled=True))
        if scale == 50:
            st = f"stand-{side}"
            for i, (y0, h) in enumerate([(0.43, 0.035), (0.81, 0.022)]):
                e.append(stroke(f"stand-{side}-paint-chip-{i + 1}", st, "texture", 8.3 + i * 0.001, elev(st, [(x - 0.012, y0), (x + 0.006, y0 + 0.004), (x + 0.010, y0 + h), (x - 0.008, y0 + h - 0.005)]), "stands", "stand-steel", tone=0.6, closed=True, filled=True))
    if scale == 50:
        zs = lambda t: ZF + SPK_D * t
        f.append(stroke("spk-r-handle-recess", "spk-r", "detail", 9.0, [(zs(0.34), YB + 0.375), (zs(0.68), YB + 0.375), (zs(0.68), YB + 0.505), (zs(0.34), YB + 0.505)], "cabinets", "black-steel", tone=0.05, closed=True, filled=True))
        f.append(stroke("spk-r-handle-bar", "spk-r", "detail", 9.01, [(zs(0.36), YB + 0.44), (zs(0.66), YB + 0.44)], "cabinets", "black-steel", tone=0.5))
        f.append(stroke("spk-r-inventory-label", "spk-r", "texture", 9.02, [(zs(0.74), YB + 0.07), (zs(0.92), YB + 0.07), (zs(0.92), YB + 0.115), (zs(0.74), YB + 0.115)], "cabinets", "gaffer-tape", tone=0.85, closed=True, filled=True))
        f.append(stroke("spk-r-side-scrape", "spk-r", "texture", 9.03, [(zs(0.10), YB + 0.21), (zs(0.24), YB + 0.26), (zs(0.33), YB + 0.25)], "cabinets", "painted-plywood", tone=0.6))
        for i in range(6):
            f.append(stroke(f"mixer-fan-slot-{i + 1}", "mixer", "texture", 9.1 + i * 0.001, [(-0.04, 0.115 + 0.022 * i), (0.08, 0.115 + 0.022 * i)], "mixer-chassis", "panel-steel", tone=0.05))
    M = lambda pts: elev("mixer", pts)
    py = lambda sv: panel(sv)[1]
    e.append(stroke("mixer-scribble-strip", "mixer", "texture", 8.4, M([(-0.215, py(0.068)), (0.075, py(0.068)), (0.075, py(0.084)), (-0.215, py(0.084))]), "mixer-chassis", "gaffer-tape", tone=0.9, closed=True, filled=True))
    e.append(stroke("mixer-section-line", "mixer", "texture", 8.41, M([(0.095, py(0.03)), (0.095, py(0.265))]), "mixer-chassis", "panel-steel", tone=0.15))
    if scale == 50:
        for j, row in enumerate(KNOB_ROWS):
            for c in range(8):
                x = KNOB_X0 + KNOB_DX * c
                ang = math.radians(225 - 37 * ((c * 3 + j * 5) % 8))
                e.append(stroke(f"mixer-pointer-{j + 1}-{c + 1}", "mixer", "texture", 8.5 + (j * 8 + c) * 0.0001, M([(x, py(row)), (x + 0.0065 * math.cos(ang), py(row) + 0.0065 * math.sin(ang))]), "mixer-chassis", "knob-plastic", tone=0.05))
        for c in range(8):
            e.append(stroke(f"mixer-input-{c + 1}", "mixer", "detail", 8.6 + c * 0.001, M(circle(KNOB_X0 + KNOB_DX * c, py(0.045), 0.006, 10)), "mixer-chassis", "plug-metal", tone=0.75, closed=True))
        for c in range(7):
            x = 0.112 + 0.0155 * c
            e.append(stroke(f"mixer-eq-slot-{c + 1}", "mixer", "texture", 8.7 + c * 0.001, M([(x, py(0.150)), (x, py(0.250))]), "mixer-chassis", "panel-steel", tone=0.05))
            cap = py(0.200 + 0.03 * math.sin(c * 1.1))
            e.append(stroke(f"mixer-eq-cap-{c + 1}", "mixer", "texture", 8.72 + c * 0.001, M([(x - 0.004, cap - 0.006), (x + 0.004, cap - 0.006), (x + 0.004, cap + 0.006), (x - 0.004, cap + 0.006)]), "mixer-chassis", "knob-plastic", tone=0.85, closed=True, filled=True))
        e.append(stroke("mixer-level-meter", "mixer", "texture", 8.8, M([(0.217, py(0.15)), (0.217, py(0.25))]), "mixer-chassis", "panel-steel", tone=0.7))
        e.append(stroke("mixer-panel-wear", "mixer", "texture", 8.81, M([(0.110, py(0.118)), (0.150, py(0.126)), (0.205, py(0.120)), (0.212, py(0.082)), (0.170, py(0.074)), (0.118, py(0.080))]), "mixer-chassis", "panel-steel", tone=0.6, closed=True))
        e.append(stroke("mixer-case-scuff", "mixer", "texture", 8.82, M([(-0.238, 0.02), (-0.228, 0.06), (-0.236, 0.11)]), "mixer-case", "case-vinyl", tone=0.6))
    return out


HATCHES = {50: [{"id": "perforation", "title": T("Perforated steel grille", "Lochblechgitter"), "pattern": "dots", "angleDeg": 45, "spacingMm": 0.45, "penMm": 0.1}],
           100: [{"id": "perforation", "title": T("Perforated steel grille", "Lochblechgitter"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.45, "penMm": 0.1}],
           200: [], 500: []}
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.13, "glazing": 0.13, "ground": 0.35},
        100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.13, "ground": 0.35},
        200: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": 0.13, "ground": 0.25},
        500: {"body": 0.2, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def geometry_of(scale):
    """🗺️ The three views of one scale: the outline of every part and the hand-drawn details."""
    counters = {"elevation": 0, "front": 0, "plan": 0}
    views = {"elevation": [], "front": [], "plan": []}
    for part in all_parts(scale):
        shapes = shapes_of_part(part, scale, counters)
        for v in views:
            views[v].extend(shapes[v])
    details = detail_strokes(scale)
    for v in views:
        views[v].extend(details[v])
    return views


def body_solids(scale):
    """🧱️ The body list of one scale."""
    return [p["solid"] for p in all_parts(scale)]


def thermal_solids(scale):
    """🌡️ The thermal list of one scale: the body surfaces by reference, the drivers inside the closed cabinets, the fan grille and the exhaust outlet."""
    out = [{"id": "th-" + p["solid"]["id"], "of": p["solid"]["id"], "region": p["region"]} for p in all_parts(scale)]
    for side, k in (("l", -1), ("r", 1)):
        b, x = f"spk-{side}", k * SPK_X
        if scale == 50:
            woofer = [(0, 0), (0, 0.155), (0.010, 0.155), (0.014, 0.140), (0.075, 0.062), (0.080, 0.070), (0.120, 0.070), (0.124, 0.064), (0.124, 0)]
            horn = [(0, 0), (0, 0.055), (0.012, 0.055), (0.060, 0.018), (0.075, 0.018), (0.075, 0.045), (0.125, 0.045), (0.125, 0)]
        elif scale == 100:
            woofer = [(0, 0), (0, 0.155), (0.012, 0.150), (0.078, 0.066), (0.124, 0.066), (0.124, 0)]
            horn = [(0, 0), (0, 0.055), (0.068, 0.020), (0.075, 0.045), (0.125, 0.045), (0.125, 0)]
        else:
            woofer = [(0, 0), (0, 0.155), (0.08, 0.07), (0.12, 0.07), (0.12, 0)] if scale == 200 else [(0, 0), (0, 0.15), (0.12, 0.075), (0.12, 0)]
            horn = [(0, 0), (0, 0.05), (0.125, 0.05), (0.125, 0)] if scale == 200 else None
        s, _ = turned(f"th-spk-{side}-woofer", b, "driver", "body", 0.3, (x, YB + 0.215, ZF + 0.018), (x, YB + 0.215, ZF + 0.142), woofer)
        s["region"] = "drivers"
        out.append(s)
        if horn:
            s, _ = turned(f"th-spk-{side}-horn-driver", b, "driver", "body", 0.3, (x, YB + 0.50, ZF + 0.018), (x, YB + 0.50, ZF + 0.143), horn)
        else:
            s, _ = box(f"th-spk-{side}-horn-driver", b, "driver", "body", 0.3, x - 0.045, x + 0.045, YB + 0.455, YB + 0.545, ZF + 0.02, ZF + 0.14)
        s["region"] = "drivers"
        out.append(s)
    hw = MIX_W / 2
    if scale >= 200:
        s, _ = box("th-mixer-fan-grille", "mixer", "panel-steel", "detail", 0.3, hw, hw + 0.0015, 0.10, 0.24, -0.05 - (0.01 if scale == 500 else 0.0), 0.09, sheet=True)
        s["region"] = "mixer-chassis"
        out.append(s)
    d = {50: 0.08, 100: 0.085, 200: 0.09, 500: 0.10}[scale]
    s, _ = box("th-fan-exhaust", "mixer", "panel-steel", "body", 0.6, hw + 0.0015, hw + 0.003, 0.17 - d / 2, 0.17 + d / 2, 0.02 - d / 2, 0.02 + d / 2, sheet=True)
    s["region"], s["tags"] = "mixer-chassis", ["fan-exhaust"]
    out.append(s)
    return out


def structure_solids(scale):
    """🏗️ The structure list of one scale: tubes, cabinets and case as members, the leg hinges as joints, the supports under the feet and the masses."""
    out = []
    for p in all_parts(scale):
        for member, kind in p["struct"]:
            out.append({"id": "st-" + p["solid"]["id"], "of": p["solid"]["id"], "member": member, "part": kind})
    pad = max(FEATURE[scale], 0.012)
    wide = max(0.04, FEATURE[scale])
    ply = 0.012
    bottom = 0.0 if scale > 50 else MIX_FOOT
    s, _ = prism_x("st-mixer-shell", "mixer", "case-vinyl", "body", 0.2, [(MZF, bottom), (MZB, bottom), (MZB, MIX_H), (MZF, MIX_H)], -MIX_W / 2, MIX_W / 2, hole=[(MZF + ply, bottom + ply), (MZB - ply, bottom + ply), (MZB - ply, MIX_H - ply), (MZF + ply, MIX_H - ply)])
    s.update({"member": "mixer", "part": "member"})
    out.append(s)
    for side, k in (("l", -1), ("r", 1)):
        b, x = f"spk-{side}", k * SPK_X
        zf = ZF if scale <= 100 else ZF - 0.015
        s, _ = prism_y(f"st-spk-{side}-shell", b, "painted-plywood", "body", 0.16, trapezoid(x, SPK_W, SPK_WB, zf, ZB), YB, YB + SPK_H, hole=trapezoid(x, SPK_W - 2.05 * ply, SPK_WB - 2.05 * ply, zf + ply, ZB - ply))
        s.update({"member": b, "part": "member"})
        out.append(s)
        s, _ = prism_y(f"st-spk-{side}-bottom", b, "painted-plywood", "body", 0.16, trapezoid(x, SPK_W - 2.05 * ply, SPK_WB - 2.05 * ply, zf + ply, ZB - ply), YB, YB + max(ply, FEATURE[scale]))
        s.update({"member": b, "part": "member"})
        out.append(s)
    for side, k in (("l", -1), ("r", 1)):
        st, x = f"stand-{side}", k * SPK_X
        s, _ = box(f"support-stand-{side}", st, "rubber", "detail", 0.3, x - wide / 2, x + wide / 2, 0.0, pad, -FOOT_RAD - wide / 2, -FOOT_RAD + wide / 2)
        s["repeat"] = {"count": 3, "rotationAxis": [1, 0, 0], "rotationRad": round(2 * math.pi / 3, 6), "origin": [0.0, 0.0, 0.0]}
        s.update({"member": st, "part": "support", "anchor": f"stand-{side}-feet"})
        out.append(s)
        if scale == 500:
            s, _ = turned(f"joint-stand-{side}", st, "collar-nylon", "detail", 0.2, (x, HINGE_Y - 0.04, 0.0), (x, HINGE_Y + 0.04, 0.0), 0.04)
            s.update({"member": st, "part": "joint"})
            out.append(s)
        r = {50: 0.03, 100: 0.04, 200: 0.05, 500: 0.08}[scale]
        s, _ = ball(f"mass-spk-{side}", f"spk-{side}", "driver", "detail", 0.15, (x, YB + 0.29, -0.03), (r, r, r)) if scale < 500 else box(f"mass-spk-{side}", f"spk-{side}", "driver", "detail", 0.15, x - r, x + r, YB + 0.29 - r, YB + 0.29 + r, -0.03 - r, -0.03 + r)
        s.update({"member": f"spk-{side}", "part": "mass"})
        out.append(s)
        if scale <= 100:
            s, _ = ball(f"mass-stand-{side}", st, "stand-steel", "detail", 0.15, (x, 0.50, 0.0), (r * 0.6, r * 0.6, r * 0.6))
            s.update({"member": st, "part": "mass"})
            out.append(s)
    s, _ = box("support-mixer", "mixer", "rubber", "detail", 0.3, -0.19, 0.19, 0.0, pad, -0.10, 0.10)
    s.update({"member": "mixer", "part": "support", "anchor": "mixer-feet"})
    out.append(s)
    r = {50: 0.03, 100: 0.04, 200: 0.05, 500: 0.08}[scale]
    s, _ = ball("mass-mixer", "mixer", "panel-steel", "detail", 0.15, (0.03, 0.15, 0.02), (r, r, r)) if scale < 500 else box("mass-mixer", "mixer", "panel-steel", "detail", 0.15, 0.03 - r, 0.03 + r, 0.15 - r, 0.15 + r, 0.02 - r, 0.02 + r)
    s.update({"member": "mixer", "part": "mass"})
    out.append(s)
    return out


MATERIALS = [
    ("painted-plywood", "Birch plywood 12 mm under black textured paint, scuffed", "Birkensperrholz 12 mm unter schwarzem Strukturlack, abgeschabt", 0.92, 0.9, 680, 0.15, 1600, "literature", "iso-10456-2007"),
    ("grille-steel", "Perforated steel grille 1.2 mm, black powder coat, dented and scratched", "Lochblechgitter 1,2 mm Stahl, schwarz pulverbeschichtet, verbeult und zerkratzt", 0.85, 0.85, 7850, 50, 480, "literature", "incropera-2018"),
    ("corner-plastic", "Polypropylene ball corners, scuffed grey", "Kugelecken aus Polypropylen, grau gescheuert", 0.92, 0.85, 910, 0.22, 1800, "literature", "iso-10456-2007"),
    ("black-steel", "Black painted steel fittings (handle dishes, connector plate, flange)", "Schwarz lackierte Stahlbeschläge (Griffschalen, Anschlussplatte, Flansch)", 0.88, 0.9, 7850, 50, 480, "literature", "incropera-2018"),
    ("driver", "Loudspeaker drivers: paper cone, steel basket, ferrite magnet, copper voice coil", "Lautsprecherchassis: Papiermembran, Stahlkorb, Ferritmagnet, Kupferschwingspule", 0.90, 0.8, 4900, 4.0, 700, "authored-estimate", "aes2-2012"),
    ("stand-steel", "Steel tube 1.5 mm, black powder coat chipped to bare metal in places", "Stahlrohr 1,5 mm, schwarze Pulverbeschichtung stellenweise bis aufs Metall abgeplatzt", 0.88, 0.9, 7850, 50, 480, "literature", "incropera-2018"),
    ("pole-steel", "Zinc-plated steel tube 35 mm, dulled and scored by the clamp", "Verzinktes Stahlrohr 35 mm, matt und von der Klemmung gerieft", 0.28, 0.55, 7850, 50, 480, "literature", "incropera-2018"),
    ("collar-nylon", "Glass-filled nylon collars and clamp", "Muffen und Klemme aus glasfaserverstärktem Polyamid", 0.92, 0.9, 1350, 0.3, 1500, "authored-estimate", "iso-10456-2007"),
    ("rubber", "Rubber feet and end caps", "Gummifüße und Endkappen", 0.92, 0.9, 1100, 0.15, 1800, "authored-estimate", "iso-10456-2007"),
    ("case-vinyl", "Plywood case under black vinyl, worn at the edges", "Sperrholzgehäuse unter schwarzem Kunstleder, an den Kanten abgewetzt", 0.92, 0.9, 680, 0.15, 1600, "authored-estimate", "iso-10456-2007"),
    ("panel-steel", "Painted steel control panel and chassis, lettering worn off around the master", "Lackierte Stahl-Bedienplatte und Chassis, Beschriftung um den Master abgegriffen", 0.88, 0.75, 7850, 50, 480, "literature", "incropera-2018"),
    ("knob-plastic", "ABS knobs and connector bodies", "ABS-Knöpfe und Steckergehäuse", 0.92, 0.6, 1050, 0.17, 1400, "authored-estimate", "iso-10456-2007"),
    ("handle-rubber", "Rubber strap handle over a steel band", "Gummi-Tragegriff über Stahlband", 0.92, 0.9, 1500, 0.2, 1600, "authored-estimate", "iso-10456-2007"),
    ("cable-rubber", "Rubber-jacketed cable 2 x 1.5 mm2, 8 mm", "Gummischlauchleitung 2 x 1,5 mm2, 8 mm", 0.92, 0.9, 1400, 0.2, 1400, "authored-estimate", "cable-catalogue"),
    ("plug-metal", "Nickel-plated jack plug barrels, tarnished", "Vernickelte Klinkensteckerhülsen, angelaufen", 0.18, 0.5, 7850, 45, 470, "literature", "incropera-2018"),
    ("gaffer-tape", "Remains of cloth tape and paper labels", "Reste von Gewebeband und Papieretiketten", 0.90, 0.5, 900, 0.2, 1400, "authored-estimate", "iso-10456-2007"),
]


def materials():
    """🧱️ The material table with sources."""
    return [{"id": m[0], "title": T(m[1], m[2]), "emissivity": m[3], "solarAbsorptivity": m[4], "densityKgM3": m[5], "conductivityWmK": m[6], "specificHeatJKgK": m[7], "source": m[8], "reference": m[9]} for m in MATERIALS]


AREAS = {"cabinets": 2.16, "grilles": 0.82, "drivers": 0.50, "stands": 0.70, "mixer-case": 0.76, "mixer-chassis": 0.30, "cables": 0.285}
AREAS_FILE = os.path.join(HERE, "author-areas.json")
if os.path.exists(AREAS_FILE):
    with open(AREAS_FILE, encoding="utf8") as _f:
        AREAS.update(json.load(_f))
HEAT_MIXER_W, HEAT_DRIVERS_W, RATED_W = 450, 150, 600
REGION_DEFS = [
    ("cabinets", T("Speaker cabinets with corners, handle dishes, connector plates and feet", "Boxengehäuse mit Ecken, Griffschalen, Anschlussplatten und Füßen"), "passive", "painted-plywood", 0.6, "vertical-plate", 12000, "iso-10456-2007"),
    ("grilles", T("Steel grilles of both speakers", "Stahlgitter beider Boxen"), "passive", "grille-steel", 0.57, "vertical-plate", 4500, "incropera-2018"),
    ("drivers", T("Woofers and horn drivers inside the cabinets", "Tieftöner und Horntreiber in den Gehäusen"), "operating", "driver", 0.3, "vertical-plate", 9800, "aes2-2012"),
    ("stands", T("Stand tubes, legs, braces, collars and poles", "Stativrohre, Beine, Streben, Muffen und Auszugsrohre"), "passive", "stand-steel", 0.035, "cylinder", 5500, "incropera-2018"),
    ("mixer-case", T("Vinyl-covered case, handle and feet of the mixer", "Kunstlederbezogenes Gehäuse, Griff und Füße des Mixers"), "passive", "case-vinyl", 0.3, "vertical-plate", 14000, "iso-10456-2007"),
    ("mixer-chassis", T("Control panel, knobs, fan grille and chassis of the power amplifier", "Bedienplatte, Knöpfe, Lüftergitter und Chassis der Endstufe"), "operating", "panel-steel", 0.27, "vertical-plate", 9000, "powered-mixer-catalogue"),
    ("cables", T("Speaker cables, plugs and mains cord", "Lautsprecherkabel, Stecker und Netzkabel"), "passive", "cable-rubber", 0.008, "cylinder", 5600, "cable-catalogue"),
]


def regions():
    """🌡️ The thermal regions with their areas, models and the nameplates."""
    out = []
    for rid, title, model, material, char, geom, cap, ref in REGION_DEFS:
        r = {"id": rid, "title": title, "kind": "surface", "model": model, "material": material, "areaM2": round(AREAS[rid], 4), "characteristicLengthM": char, "geometry": geom, "skyViewFactor": 0.4, "layers": [],
             "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": ref}
        if rid == "mixer-chassis":
            r.update({"operating": {"key": "power", "heatW": HEAT_MIXER_W}, "ratedPowerW": RATED_W, "ratedPowerBasis": "electrical-input"})
        if rid == "drivers":
            r.update({"operating": {"key": "power", "heatW": HEAT_DRIVERS_W}, "ratedPowerW": 0, "ratedPowerBasis": "passive",
                      "hidden": T("The drivers sit on the baffle inside the closed cabinets behind the steel grilles; no view shows them, the grille only lets their outline through.", "Die Chassis sitzen auf der Schallwand in den geschlossenen Gehäusen hinter den Stahlgittern; keine Ansicht zeigt sie, das Gitter lässt nur ihren Umriss durchscheinen.")})
        out.append(r)
    return out


def anchors():
    """📍️ Contacts of the tripods and the mixer, the grips of the speaker that is lifted off, the hand on the master and the fan outlet."""
    out = []
    for side, en, de in (("l", "left", "links"), ("r", "right", "rechts")):
        out.append({"id": f"stand-{side}-feet", "bone": f"stand-{side}", "x": 0.0, "y": 0.0, "z": 0.0, "kind": "contact", "title": T(f"Three rubber caps of the {en} tripod on the floor", f"Drei Gummikappen des Dreibeins {de} auf dem Boden"), "support": "contact", "footprintLengthM": 0.95, "footprintWidthM": 0.83, "frictionCoefficient": 0.6})
    out += [
        {"id": "mixer-feet", "bone": "mixer", "x": MIX_W / 2, "y": 0.0, "z": 0.0, "kind": "contact", "title": T("Four rubber feet of the mixer on the floor", "Vier Gummifüße des Mixers auf dem Boden"), "support": "contact", "footprintLengthM": 0.38, "footprintWidthM": 0.20, "frictionCoefficient": 0.6},
        {"id": "spk-l-grips", "bone": "spk-l", "x": 0.44, "y": 0.0, "z": 0.0, "kind": "support", "title": T("Both hands in the side handle dishes of the left speaker", "Beide Hände in den seitlichen Griffschalen der linken Box"), "support": "pin", "footprintLengthM": 0.30, "footprintWidthM": 0.10},
        {"id": "master-hand", "bone": "mixer", "x": MIX_W / 2 + 0.16, "y": panel(0.10)[1], "z": panel(0.10, 0.017)[0], "kind": "load", "title": T("Hand on the master knobs", "Hand an den Master-Reglern")},
        {"id": "fan-vent", "bone": "mixer", "x": MIX_W + 0.003, "y": 0.17, "z": 0.02, "kind": "emitter", "title": T("Fan grille on the side of the mixer", "Lüftergitter an der Seite des Mixers")},
    ]
    return out


def binding(power, carried=False):
    """🌬️ The thermal binding of a pose: every region and the fan exhaust."""
    regs = {rid: {"exposedFraction": 1, "sunlitFraction": 0} for rid, *_ in REGION_DEFS}
    regs["drivers"] = {"exposedFraction": 0, "sunlitFraction": 0}
    regs["mixer-case"] = {"exposedFraction": 0.99, "sunlitFraction": 0, "contact": {"fraction": 0.01, "tempC": 20}}
    regs["stands"] = {"exposedFraction": 0.99, "sunlitFraction": 0, "contact": {"fraction": 0.01, "tempC": 20}}
    regs["cables"] = {"exposedFraction": 0.75, "sunlitFraction": 0, "contact": {"fraction": 0.25, "tempC": 20}}
    if carried:
        regs["cabinets"] = {"exposedFraction": 0.98, "sunlitFraction": 0, "contact": {"fraction": 0.02, "tempC": 33}}
    return {"operating": {"power": power}, "regions": regs, "emitters": {"fan-exhaust": power}}


def poses():
    """🧍️ The named poses: stored on lowered stands, one speaker lifted off, stands extended, and running."""
    up = {"pole-l": {"dx": EXTEND}, "pole-r": {"dx": EXTEND}}
    hand = [{"id": "master-press", "kind": "live", "title": T("Hand resting on the master knobs, 3 N", "Hand ruht auf den Master-Reglern, 3 N"), "anchor": "master-hand", "fxN": 0.0, "fyN": -3.0, "fzN": 0.0, "source": "authored-estimate", "reference": "handling-forces"}]
    feet = ["stand-l-feet", "stand-r-feet", "mixer-feet"]
    return [
        {"id": "stored", "title": T("Stored in the depot", "Im Depot abgestellt"), "description": T("Both speakers sit on their stands at the lowest height, cabinet bottoms 1.06 m above the floor, the powered mixer stands on the floor between them, both speaker cables plugged in with the spare length coiled at the foot of each stand, the mains cord unplugged on the floor.", "Beide Boxen sitzen auf ihren Stativen in der niedrigsten Stellung, Gehäuseunterkante 1,06 m über dem Boden, der Powermixer steht dazwischen am Boden, beide Lautsprecherkabel stecken, die Reserve liegt aufgeschossen am Fuß jedes Stativs, das Netzkabel liegt ausgesteckt am Boden."),
         "bones": {}, "ground": "auto", "contacts": feet, "thermal": binding(0.0), "loads": []},
        {"id": "carried", "title": T("Left speaker lifted off its stand", "Linke Box vom Stativ gehoben"), "description": T("Two hands in the side handle dishes lift the 16 kg left speaker 0.25 m, clear of the 80 mm the pole reaches into its socket; the cable rises with it, stand, right speaker and mixer stay.", "Zwei Hände in den seitlichen Griffschalen heben die 16 kg schwere linke Box um 0,25 m, frei von den 80 mm, die das Rohr in ihren Flansch reicht; das Kabel geht mit, Stativ, rechte Box und Mixer bleiben stehen."),
         "bones": {"spk-l": {"dx": LIFT}}, "ground": "auto", "contacts": feet + ["spk-l-grips"], "thermal": binding(0.0, True), "loads": []},
        {"id": "extended", "title": T("Stands extended, switched off", "Stative ausgezogen, ausgeschaltet"), "description": T("Both poles are drawn out by 0.45 m and clamped, the cabinet bottoms stand 1.51 m above the floor so that the horns clear the heads of a standing audience; the cables follow from their coils.", "Beide Rohre sind um 0,45 m ausgezogen und geklemmt, die Gehäuseunterkanten stehen 1,51 m über dem Boden, sodass die Hörner über die Köpfe eines stehenden Publikums strahlen; die Kabel laufen aus ihren Ringen nach."),
         "bones": up, "ground": "auto", "contacts": feet, "thermal": binding(0.0), "loads": []},
        {"id": "played", "title": T("Running at full rated input", "Betrieb mit voller Nennaufnahme"), "description": T("Stands extended, mixer on and driven to its rated mains input of 600 W: 450 W leave the power amplifier as heat through the panel and the fan grille, 150 W go down the cables and end as heat in the voice coils of the four drivers.", "Stative ausgezogen, Mixer an und bis zur Nennaufnahme von 600 W ausgesteuert: 450 W verlassen die Endstufe als Wärme über Bedienplatte und Lüftergitter, 150 W gehen durch die Kabel und enden als Wärme in den Schwingspulen der vier Chassis."),
         "bones": up, "ground": "auto", "contacts": feet, "thermal": binding(1.0), "loads": hand},
    ]


def clips():
    """🎞️ Lifting a speaker off, extending the stands one after the other, and the warm-up of the running system."""
    stay = [{"anchor": a, "fromS": 0} for a in ("stand-l-feet", "stand-r-feet", "mixer-feet")]
    span = lambda d: [dict(c, toS=d) for c in stay]
    off = [{"target": "operating:power", "ease": "step", "keys": [{"t": 0, "v": 0}]}, {"target": "emitter:fan-exhaust", "ease": "step", "keys": [{"t": 0, "v": 0}]}]
    return [
        {"id": "carry", "title": T("Lift the left speaker off its stand", "Linke Box vom Stativ heben"), "description": T("Both hands reach into the handle dishes, take the weight and lift the speaker straight up until the pole is out of the socket.", "Beide Hände greifen in die Griffschalen, nehmen das Gewicht auf und heben die Box senkrecht, bis das Rohr aus dem Flansch ist."),
         "durationS": 4, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.8, "pose": "stored", "ease": "smooth"}, {"t": 3.0, "pose": "carried", "ease": "smooth"}, {"t": 4, "pose": "carried", "ease": "step"}],
         "contacts": span(4) + [{"anchor": "spk-l-grips", "fromS": 0.6, "toS": 4}],
         "phases": [{"id": "grip", "fromS": 0, "toS": 0.8, "title": T("Taking hold", "Zugreifen")}, {"id": "lift", "fromS": 0.8, "toS": 3.0, "title": T("Lifting off the pole", "Vom Rohr heben")}, {"id": "hold", "fromS": 3.0, "toS": 4, "title": T("Holding", "Halten")}],
         "events": [{"t": 0.6, "kind": "contact-on", "title": T("Hands in the handle dishes", "Hände in den Griffschalen"), "target": "spk-l-grips"}, {"t": 0.8, "kind": "motion", "title": T("Speaker leaves the pole shoulder", "Box verlässt den Rohrsitz")}],
         "tracks": off},
        {"id": "stands-extend", "title": T("Extend both stands", "Beide Stative ausziehen"), "description": T("Clamp open, the left pole is pushed up by 0.45 m with the speaker on it and clamped, then the right one; the cables are drawn up from their coils.", "Klemme auf, das linke Rohr wird mit der Box darauf um 0,45 m hochgeschoben und geklemmt, dann das rechte; die Kabel werden aus ihren Ringen nachgezogen."),
         "durationS": 8, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.5, "pose": "stored", "ease": "smooth"}, {"t": 3.5, "pose": "stored", "ease": "smooth", "bones": {"pole-l": {"dx": EXTEND}}}, {"t": 4.5, "pose": "stored", "ease": "smooth", "bones": {"pole-l": {"dx": EXTEND}}}, {"t": 7.5, "pose": "extended", "ease": "smooth"}, {"t": 8, "pose": "extended", "ease": "step"}],
         "contacts": span(8),
         "phases": [{"id": "left", "fromS": 0, "toS": 4, "title": T("Left stand", "Linkes Stativ")}, {"id": "right", "fromS": 4, "toS": 8, "title": T("Right stand", "Rechtes Stativ")}],
         "events": [{"t": 0.5, "kind": "motion", "title": T("Left pole starts to rise", "Linkes Rohr beginnt zu steigen")}, {"t": 4.5, "kind": "motion", "title": T("Right pole starts to rise", "Rechtes Rohr beginnt zu steigen")}],
         "tracks": off},
        {"id": "running", "title": T("Switched on and warming up", "Eingeschaltet und warmlaufend"), "description": T("Power on at 5 s: the amplifier idles at about 48 W, from 30 s it is driven to its rated input, the fan pushes warm air out of the side grille and the chassis and voice coils heat up over ten minutes.", "Einschalten bei 5 s: die Endstufe läuft mit etwa 48 W im Leerlauf, ab 30 s wird sie bis zur Nennaufnahme ausgesteuert, der Lüfter drückt warme Luft aus dem Seitengitter, Chassis und Schwingspulen erwärmen sich über zehn Minuten."),
         "durationS": 600, "fps": 1, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "extended", "ease": "step"}, {"t": 30, "pose": "played", "ease": "step"}, {"t": 600, "pose": "played", "ease": "step"}],
         "contacts": span(600),
         "phases": [{"id": "off", "fromS": 0, "toS": 5, "title": T("Off", "Aus")}, {"id": "idle", "fromS": 5, "toS": 30, "title": T("Idle", "Leerlauf")}, {"id": "programme", "fromS": 30, "toS": 600, "title": T("Programme at rated input", "Programm mit Nennaufnahme")}],
         "events": [{"t": 5, "kind": "operating", "title": T("Mains switch on", "Netzschalter ein"), "target": "power"}, {"t": 30, "kind": "operating", "title": T("Master up", "Master auf"), "target": "power"}],
         "tracks": [{"target": "operating:power", "ease": "step", "keys": [{"t": 0, "v": 0}, {"t": 5, "v": 0.08}, {"t": 30, "v": 1}]}, {"target": "emitter:fan-exhaust", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 5, "v": 0.08}, {"t": 30, "v": 0.3}, {"t": 240, "v": 1}]}]},
    ]


REFERENCES = [
    ("hornbostel-sachs-1914", "von Hornbostel, E. M., Sachs, C. (1914). Systematik der Musikinstrumente. Zeitschrift für Ethnologie 46, 553-590; MIMO Consortium (2011) revision, class 5 electrophones: amplifier and loudspeaker as electro-acoustic accessories, no sound generator of their own."),
    ("pa-speaker-catalogue", "Catalogue-typical data of passive 12 inch / 1 inch two-way PA speakers of the 1990s to 2010s in trapezoidal plywood cabinets: 600 to 630 x 370 to 400 x 320 to 350 mm, 15 to 19 kg, 300 W continuous at 8 ohm, 35 mm pole socket 80 mm deep, two recessed side handles, steel grille."),
    ("speaker-stand-catalogue", "Catalogue-typical data of steel tripod speaker stands: 35 mm pole, 38 mm outer tube, height 1.1 to 1.8 m, base spread 1.0 to 1.2 m, legs 25 mm tube, 4.5 to 5.5 kg, load 30 to 50 kg; 35 mm pole diameter as in the common pole-mount practice (1 3/8 in)."),
    ("powered-mixer-catalogue", "Catalogue-typical data of box-type eight-channel powered mixers with 2 x 300 W into 4 ohm: about 480 x 300 x 280 mm, 12 to 15 kg, nameplate mains input 500 to 700 W, forced-air cooling by one 80 mm fan."),
    ("iec-60065-2014", "IEC 60065:2014 Audio, video and similar electronic apparatus - Safety requirements (marking of the rated power consumption, normal operating conditions of audio amplifiers)."),
    ("aes2-2012", "AES2-2012 AES standard for acoustics - Methods of measuring and specifying the performance of loudspeakers for professional applications (power handling; electro-acoustic efficiency of direct radiators of 1 to 3 percent, the rest of the input is heat in the voice coil)."),
    ("cable-catalogue", "Catalogue-typical data of 2 x 1.5 mm2 rubber speaker cables with 6.35 mm jack plugs (10 m, 8 mm jacket, about 0.09 kg/m) and IEC mains cords (2 m, 8 mm)."),
    ("handling-forces", "Authored estimates of handling forces: a resting hand 3 N; lifting a 16 kg cabinet with two hands at the handle dishes (DIN EN 1005-2 reference mass 25 kg not exceeded)."),
    ("incropera-2018", "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivities of painted, powder-coated and zinc-plated steel, convection)."),
    ("iso-10456-2007", "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (plywood, plastics, rubber)."),
]


def bbox(scale):
    """📦️ World bounding box of the body of a scale in the rest pose."""
    pts = [p for part in all_parts(scale) if not part["solid"].get("texture") for copy in part["copies"] for p in copy]
    return [min(p[i] for p in pts) for i in range(3)], [max(p[i] for p in pts) for i in range(3)]


SCALE_TEXT = {
    50: {
        "silhouette": T("At 1:50 the set is 34 mm high and 54 mm long. The side elevation looks at the fronts: two trapezoidal cabinets with bulged steel grilles and ball corners on tripod stands with hinge collar, sliding collar, braces, clamp and knob, the mixer between them with its panel of forty channel knobs and three master knobs, strap handle and feet, the cables dropping behind the stands into their coils and running along the floor.", "Bei 1:50 ist das Ensemble 34 mm hoch und 54 mm lang. Die Seitenansicht blickt auf die Fronten: zwei trapezförmige Gehäuse mit gewölbten Stahlgittern und Kugelecken auf Dreibeinstativen mit Gelenkmuffe, Schiebemuffe, Streben, Klemme und Knauf, dazwischen der Mixer mit Bedienplatte, vierzig Kanalknöpfen und drei Masterknöpfen, Tragegriff und Füßen, die Kabel fallen hinter den Stativen in ihre Ringe und laufen am Boden."),
        "retained": T("Every solid of the model is drawn as its own closed outline in the views where it is seen: cabinets, grilles, corners, handle dishes, connector plates, feet, flanges, tubes, legs, braces, collars, caps, poles, mixer case, panel, knobs, handle, fan grille, plugs, cables and coils.", "Jeder Körper des Modells ist in den Ansichten, in denen er zu sehen ist, als eigene geschlossene Kontur gezeichnet: Gehäuse, Gitter, Ecken, Griffschalen, Anschlussplatten, Füße, Flansche, Rohre, Beine, Streben, Muffen, Kappen, Auszugsrohre, Mixergehäuse, Platte, Knöpfe, Griff, Lüftergitter, Stecker, Kabel und Ringe."),
        "merged": T("Nothing is merged; the three turns of each spare coil are one ring of 24 mm.", "Nichts ist zusammengefasst; die drei Windungen jeder Kabelreserve sind ein Ring von 24 mm."),
        "omitted": T("The drivers, crossovers and the electronics of the mixer lie inside closed housings and are not drawn; screws, the safety pins of the stands and all lettering are left out (no type plates, no brand marks).", "Chassis, Frequenzweichen und die Elektronik des Mixers liegen in geschlossenen Gehäusen und sind nicht gezeichnet; Schrauben, Sicherungsstifte der Stative und jede Beschriftung fehlen (keine Typenschilder, keine Marken)."),
        "thinElements": T("Cables are 8 mm, braces 10 mm and are drawn at their true width as filled strips; the 2 mm control panel and the 1.5 mm fan grille are sheets; knob pointers, equaliser slots and scratches are texture strokes.", "Kabel haben 8 mm, Streben 10 mm und sind in wahrer Breite als gefüllte Streifen gezeichnet; die 2-mm-Bedienplatte und das 1,5-mm-Lüftergitter sind Bleche; Knopfzeiger, Equalizerschlitze und Kratzer sind Texturstriche."),
        "hatching": T("The grilles carry a 0.45 mm dot pattern for the perforation.", "Die Gitter tragen ein 0,45-mm-Punktraster für die Lochung."),
        "styles": T("Body 0.25 mm, details 0.18 mm, texture 0.13 mm; tones from the black cabinets, stands and case over the dark grey grilles and panel to the light knobs, the zinc-plated poles and the pale tape.", "Körper 0,25 mm, Details 0,18 mm, Textur 0,13 mm; Töne von den schwarzen Gehäusen, Stativen und dem Koffer über die dunkelgrauen Gitter und die Platte zu den hellen Knöpfen, den verzinkten Rohren und dem blassen Klebeband."),
        "overlays": T("Traces of use are their own shapes: a dent in each grille, four scratches per grille, scuffed ball corners, remains of cloth tape on the cabinet tops, an inventory label and a scrape on the cabinet side, chipped paint on the stand tubes, the scribble strip of tape under the channels, the worn lettering around the master and a scuffed case edge.", "Gebrauchsspuren sind eigene Formen: eine Delle in jedem Gitter, vier Kratzer je Gitter, abgescheuerte Kugelecken, Reste von Gewebeband auf den Gehäusen, ein Inventaretikett und eine Schramme an der Gehäuseseite, abgeplatzter Lack an den Stativrohren, der Beschriftungsstreifen aus Klebeband unter den Kanälen, die abgegriffene Beschriftung um den Master und eine abgewetzte Kofferkante."),
    },
    100: {
        "silhouette": T("At 1:100 the set is 17 mm high and 27 mm long: cabinets with a flat-faced grille panel, stands with tubes, legs, braces, both collars, clamp and foot caps, the mixer as a case down to the floor with panel, five knob bars and a master bar, the handle, the cables and coils.", "Bei 1:100 ist das Ensemble 17 mm hoch und 27 mm lang: Gehäuse mit ebenem Gitterfeld, Stative mit Rohren, Beinen, Streben, beiden Muffen, Klemme und Fußkappen, der Mixer als Koffer bis zum Boden mit Platte, fünf Knopfleisten und einer Masterleiste, der Griff, die Kabel und Ringe."),
        "retained": T("Cabinet, grille, tubes, legs, braces, collars, clamp, caps, pole, case, panel, knob bars, handle, fan grille, cables and coils.", "Gehäuse, Gitter, Rohre, Beine, Streben, Muffen, Klemme, Kappen, Auszugsrohr, Koffer, Platte, Knopfleisten, Griff, Lüftergitter, Kabel und Ringe."),
        "merged": T("Each row of eight knobs is one bar of 16 mm, the three master knobs one bar; the 12 mm feet are taken into the case; the bulge of the grille is a flat panel 15 mm proud; the plugs are part of the cable ends.", "Jede Reihe von acht Knöpfen ist eine Leiste von 16 mm, die drei Masterknöpfe eine Leiste; die 12-mm-Füße gehen im Koffer auf; die Wölbung des Gitters ist ein ebenes Feld mit 15 mm Überstand; die Stecker gehören zu den Kabelenden."),
        "omitted": T("Ball corners, handle dishes, connector plates, cabinet feet, socket flanges, clamp knobs, the mains inlet and plug are below the 15 mm feature of this scale.", "Kugelecken, Griffschalen, Anschlussplatten, Gehäusefüße, Flansche, Klemmknäufe, Netzbuchse und Netzstecker liegen unter den 15 mm dieses Maßstabs."),
        "thinElements": T("Cables and braces keep their true 8 and 10 mm as filled strips; panel and fan grille are sheets.", "Kabel und Streben behalten ihre wahren 8 und 10 mm als gefüllte Streifen; Platte und Lüftergitter sind Bleche."),
        "hatching": T("The grilles carry a 45 degree line hatch of 0.45 mm.", "Die Gitter tragen eine 45-Grad-Linienschraffur von 0,45 mm."),
        "styles": T("Body 0.25 mm, details 0.13 mm, texture 0.1 mm; the tones of 1:50.", "Körper 0,25 mm, Details 0,13 mm, Textur 0,1 mm; die Töne von 1:50."),
        "overlays": T("One dent per grille, the tape on the cabinet tops and the scribble strip of the mixer remain; the outline of woofer and horn shows through the grille.", "Eine Delle je Gitter, das Klebeband auf den Gehäusen und der Beschriftungsstreifen des Mixers bleiben; der Umriss von Tieftöner und Horn scheint durch das Gitter."),
    },
    200: {
        "silhouette": T("At 1:200 the set is 8.4 mm high and 13.4 mm long: two cabinets with the grille as a lighter field, each on a tube with three legs and a hinge collar, the mixer as a block with its panel, the cables as lines to the floor and along it.", "Bei 1:200 ist das Ensemble 8,4 mm hoch und 13,4 mm lang: zwei Gehäuse mit dem Gitter als hellerem Feld, je auf einem Rohr mit drei Beinen und Gelenkmuffe, der Mixer als Block mit seiner Platte, die Kabel als Linien zum Boden und am Boden entlang."),
        "retained": T("Cabinet, grille field, outer tube, pole, legs, hinge collar, mixer block, panel, cables, mains cord.", "Gehäuse, Gitterfeld, Außenrohr, Auszugsrohr, Beine, Gelenkmuffe, Mixerblock, Platte, Kabel, Netzkabel."),
        "merged": T("The grille is taken into the cabinet depth and shown as a sheet on its front; clamp and outer tube are one tube up to 1.04 m; drop and run of the mains cord are one line.", "Das Gitter geht in der Gehäusetiefe auf und erscheint als Blech auf der Front; Klemme und Außenrohr sind ein Rohr bis 1,04 m; Abgang und Lauf des Netzkabels sind eine Linie."),
        "omitted": T("Braces, sliding collar, foot caps, knobs, handle, coils and every detail under 30 mm.", "Streben, Schiebemuffe, Fußkappen, Knöpfe, Griff, Kabelringe und alles unter 30 mm."),
        "thinElements": T("Tubes of 38, 35 and 25 mm and the 8 mm cables are slender parts at their true section, drawn as filled strips of their true width.", "Rohre von 38, 35 und 25 mm und die 8-mm-Kabel sind schlanke Teile in wahrem Querschnitt, gezeichnet als gefüllte Streifen ihrer wahren Breite."),
        "hatching": T("No hatch at this scale; the grille is a tone.", "Keine Schraffur in diesem Maßstab; das Gitter ist ein Ton."),
        "styles": T("Body 0.25 mm; black cabinets and case, dark grey grille and panel.", "Körper 0,25 mm; schwarze Gehäuse und Koffer, dunkelgraues Gitter und Platte."),
        "overlays": T("No traces of use can be shown at this size.", "In dieser Größe lassen sich keine Gebrauchsspuren zeigen."),
    },
    500: {
        "silhouette": T("At 1:500 the set is 3.4 mm high and 5.3 mm long: two cabinet blocks, trapezoidal in plan, each on a thin tube over three splayed legs, and the mixer block between them.", "Bei 1:500 ist das Ensemble 3,4 mm hoch und 5,3 mm lang: zwei im Grundriss trapezförmige Gehäuseblöcke, je auf einem dünnen Rohr über drei gespreizten Beinen, und der Mixerblock dazwischen."),
        "retained": T("Cabinet blocks, grille field, tube, pole, legs, mixer block with panel, cable drop and run.", "Gehäuseblöcke, Gitterfeld, Rohr, Auszugsrohr, Beine, Mixerblock mit Platte, Kabelabgang und Kabellauf."),
        "merged": T("Cabinet and grille are one block generalised to 380 by 250 mm in plan; the cable runs straight from the foot of the stand to the back of the mixer.", "Gehäuse und Gitter sind ein Block, im Grundriss auf 380 mal 250 mm generalisiert; das Kabel läuft gerade vom Stativfuß zur Rückseite des Mixers."),
        "omitted": T("Collars, braces, caps, knobs, handle, coils.", "Muffen, Streben, Kappen, Knöpfe, Griff, Kabelringe."),
        "thinElements": T("Tubes, legs and cables are slender parts at their true section; nothing is widened, the blocks carry the picture and the tubes print as the body pen.", "Rohre, Beine und Kabel sind schlanke Teile in wahrem Querschnitt; nichts ist verbreitert, die Blöcke tragen das Bild und die Rohre drucken als Körperstrich."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body 0.2 mm; two tones, black housings and the dark grey fronts.", "Körper 0,2 mm; zwei Töne, schwarze Gehäuse und dunkelgraue Fronten."),
        "overlays": T("None.", "Keine."),
    },
}
VOLUME_TEXT = {
    50: [T("Own 1:50 model. Speakers: trapezoidal cabinet prisms 385 to 245 mm wide, 335 deep, 615 high, the grille as a prism of the 15 mm bulge, eight ball corners, two handle dishes as 8 mm plates along the slanted sides, connector plate, plug, four feet, the pole socket flange, a strip of cloth tape as texture, the cable end hanging 0.66 m from the jack.", "Eigenes 1:50-Modell. Boxen: trapezförmige Gehäuseprismen 385 bis 245 mm breit, 335 tief, 615 hoch, das Gitter als Prisma der 15-mm-Wölbung, acht Kugelecken, zwei Griffschalen als 8-mm-Platten entlang der schrägen Seiten, Anschlussplatte, Stecker, vier Füße, der Hochständerflansch, ein Streifen Gewebeband als Textur, das Kabelende hängt 0,66 m von der Buchse."),
         T("Stands: 38 mm outer tube, three 25 mm legs from the turned hinge collar to rubber caps on a 0.55 m radius, three 10 mm braces from the sliding collar, the turned clamp with its knob, the 35 mm pole 0.98 m long sliding inside. Mixer: the case on four feet, the 2 mm panel sheet, forty turned channel knobs in five rows, three master knobs, strap handle, fan grille sheet, mains inlet, a label as texture. Cables: drop, spare coil as a ring, floor run, rise and plug into the mixer output, mains cord with plug.", "Stative: 38-mm-Außenrohr, drei 25-mm-Beine von der gedrehten Gelenkmuffe zu Gummikappen auf 0,55 m Radius, drei 10-mm-Streben von der Schiebemuffe, die gedrehte Klemme mit Knauf, das 35-mm-Auszugsrohr von 0,98 m gleitet innen. Mixer: der Koffer auf vier Füßen, das 2-mm-Plattenblech, vierzig gedrehte Kanalknöpfe in fünf Reihen, drei Masterknöpfe, Tragegriff, Lüftergitterblech, Netzbuchse, ein Etikett als Textur. Kabel: Abgang, Reserve als Ring, Lauf am Boden, Aufstieg und Stecker im Mixerausgang, Netzkabel mit Stecker."),
         T("Thermal list: every body surface by reference, the woofer and the horn driver of each speaker as turned solids inside the closed cabinet, the exhaust outlet as a patch on the fan grille. Structure list: tubes, legs, poles and cable drops as members by reference, each cabinet as its own 12 mm plywood shell with the bottom panel that sits on the pole, the mixer case as its 12 mm shell, the hinge collars as joints, three pads per tripod and one under the mixer as supports, five masses (three from 1:200 on, where the stand masses are below the feature, and cubes at 1:500).", "Thermische Liste: jede Körperoberfläche als Verweis, Tieftöner und Horntreiber jeder Box als Drehkörper im geschlossenen Gehäuse, der Luftauslass als Feld auf dem Lüftergitter. Tragwerksliste: Rohre, Beine, Auszugsrohre und Kabelabgänge als Stäbe per Verweis, jedes Gehäuse als eigene 12-mm-Sperrholzschale mit der Bodenplatte, die auf dem Rohr sitzt, der Koffer als seine 12-mm-Schale, die Gelenkmuffen als Knoten, drei Auflager je Dreibein und eines unter dem Mixer, fünf Massen (drei ab 1:200, wo die Stativmassen unter der kleinsten Einzelheit liegen, und Würfel bei 1:500).")],
    100: [T("Own 1:100 model for a 15 mm feature: the cabinet prism with a flat grille panel 15 mm proud, no corners, dishes, plates, feet or flange; the stand with plain cylindrical collars and clamp, legs, slender braces and caps; the mixer case down to the floor, the panel sheet, each knob row typified as one bar of 16 by 16 mm, the master knobs as one bar, a block handle; cable ends start on the cabinet back and the case back without plugs, the coil is an octagonal ring of 25 mm.", "Eigenes 1:100-Modell für 15 mm kleinste Einzelheit: das Gehäuseprisma mit ebenem Gitterfeld und 15 mm Überstand, ohne Ecken, Schalen, Platten, Füße und Flansch; das Stativ mit schlichten zylindrischen Muffen und Klemme, Beinen, schlanken Streben und Kappen; der Koffer bis zum Boden, das Plattenblech, jede Knopfreihe typisiert als eine Leiste von 16 mal 16 mm, die Masterknöpfe als eine Leiste, ein Blockgriff; die Kabelenden beginnen ohne Stecker an der Gehäuse- und Kofferrückseite, der Ring ist ein achteckiger Ring von 25 mm.")],
    200: [T("Own 1:200 model for a 30 mm feature: the cabinet prism takes the grille depth in, the grille is a 1.5 mm sheet on its front; outer tube and clamp are one slender tube to 1.04 m, pole and legs are slender tubes at their true section, the legs run to the floor without caps, the hinge collar is one cylinder of 76 mm; the mixer is the case block with its panel sheet; the mains cord is one slender line.", "Eigenes 1:200-Modell für 30 mm kleinste Einzelheit: das Gehäuseprisma nimmt die Gittertiefe auf, das Gitter ist ein 1,5-mm-Blech auf der Front; Außenrohr und Klemme sind ein schlankes Rohr bis 1,04 m, Auszugsrohr und Beine sind schlanke Rohre in wahrem Querschnitt, die Beine laufen ohne Kappen bis zum Boden, die Gelenkmuffe ist ein Zylinder von 76 mm; der Mixer ist der Kofferblock mit Plattenblech; das Netzkabel ist eine schlanke Linie.")],
    500: [T("Own 1:500 model for a 75 mm feature: each speaker one block generalised to 380 by 250 mm in plan with the grille as a sheet, tube, pole and legs as slender tubes at their true section (nothing is widened: the blocks of 0.38 and 0.48 m carry the outline, the tubes are compared with their strokes), the mixer as one block with its panel sheet, each cable as a drop and one straight run to the mixer. Collars and coils are left out, the mains cord is one line; the hinge is a joint solid of the structure list only.", "Eigenes 1:500-Modell für 75 mm kleinste Einzelheit: jede Box ein im Grundriss auf 380 mal 250 mm generalisierter Block mit dem Gitter als Blech, Rohr, Auszugsrohr und Beine als schlanke Rohre in wahrem Querschnitt (nichts ist verbreitert: die Blöcke von 0,38 und 0,48 m tragen den Umriss, die Rohre werden mit ihren Strichen verglichen), der Mixer als ein Block mit Plattenblech, jedes Kabel als Abgang und ein gerader Lauf zum Mixer. Muffen und Ringe entfallen, das Netzkabel ist eine Linie; das Gelenk ist nur ein Knotenkörper der Tragwerksliste.")],
}
TAGS = ["used", "instrument", "music", "second-hand", "amplification", "stage", "electrical", "heat-source", "electronics", "fan", "tripod", "plywood", "steel", "concert", "band"]
NEW_TAGS = {"pa-system": T("PA system", "Beschallungsanlage"), "loudspeaker": T("loudspeaker", "Lautsprecher"), "powered-mixer": T("powered mixer", "Powermixer"), "speaker-stand": T("speaker stand", "Boxenstativ")}


def tags():
    """🏷️ The tags with their titles: existing ids from the shared table, new ids handwritten."""
    with open(TAGS_FILE, encoding="utf8") as f:
        table = json.load(f)
    return [{"id": t, "title": table[t]} for t in TAGS] + [{"id": t, "title": title} for t, title in NEW_TAGS.items()]


def asset():
    """🔊️ The whole asset."""
    lo, hi = bbox(50)
    mass = round(sum(b["mass"]["kg"] for b in RIG if "mass" in b), 3)
    return {
        "id": "used-pa-system", "category": "appliances",
        "title": T("Used PA System", "Gebrauchte Beschallungsanlage"),
        "summary": T(f"A second-hand small PA as a band or a club stores it: two passive 12 inch two-way speakers in trapezoidal plywood cabinets of 615 x 385 x 335 mm and 16 kg on steel tripod stands, an eight-channel powered mixer of 480 x 300 x 280 mm and 13.8 kg on the floor between them, speaker cables with their spare length coiled at the stands; dented and scratched grilles, scuffed corners, tape remains and chipped stand paint. The stands extend by up to 0.6 m; at its rated mains input of {RATED_W} W the mixer gives off {HEAT_MIXER_W} W and the drivers {HEAT_DRIVERS_W} W of heat.",
                     f"Eine gebrauchte kleine Beschallungsanlage, wie eine Band oder ein Verein sie lagert: zwei passive 12-Zoll-Zweiwegeboxen in trapezförmigen Sperrholzgehäusen von 615 x 385 x 335 mm und 16 kg auf Stahl-Dreibeinstativen, dazwischen am Boden ein achtkanaliger Powermixer von 480 x 300 x 280 mm und 13,8 kg, Lautsprecherkabel mit aufgeschossener Reserve an den Stativen; verbeulte und zerkratzte Gitter, abgescheuerte Ecken, Klebebandreste und abgeplatzter Stativlack. Die Stative lassen sich um bis zu 0,6 m ausziehen; bei der Nennaufnahme von {RATED_W} W gibt der Mixer {HEAT_MIXER_W} W und geben die Chassis {HEAT_DRIVERS_W} W Wärme ab."),
        "tags": tags(),
        "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion, row 49)", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": r[0], "citation": r[1]} for r in REFERENCES],
                       "notes": T("Types, not brands: passive 12 inch two-way boxes and a box-type powered mixer of the 1990s to 2010s as bands, clubs and schools hand them on. Every number is in the reference table of the report (K/reports/used-pa-system.md); dimensions are catalogue-typical, masses summed from section and density, the 600 W nameplate and the heat split are authored estimates within the catalogue range. Nothing is measured.",
                                  "Typen, keine Marken: passive 12-Zoll-Zweiwegeboxen und ein Powermixer in Kofferbauform der 1990er- bis 2010er-Jahre, wie Bands, Vereine und Schulen sie weitergeben. Jede Zahl steht in der Referenztabelle des Berichts (K/reports/used-pa-system.md); Maße katalogtypisch, Massen aus Querschnitt und Dichte summiert, die 600 W des Typenschilds und die Wärmeaufteilung sind Schätzwerte im Katalogbereich. Nichts ist gemessen.")}),
        "dimensions": {"heightM": round(hi[1] - lo[1], 4), "widthM": round(hi[0] - lo[0], 4), "depthM": round(hi[2] - lo[2], 4), "massKg": mass},
        "materials": materials(),
        "rig": {"kind": "mechanical", "root": "floor", "bones": RIG},
        "anchors": anchors(),
        "representations": {str(s): {"status": "authored", "denominator": s, "validRange": {"minDenominator": RANGES[s][0], "maxDenominator": RANGES[s][1]}, "pens": PENS[s], "hatches": HATCHES[s], "geometry": geometry_of(s), "decisions": SCALE_TEXT[s]} for s in SCALES},
        "symbols": [],
        "poses": poses(),
        "clips": clips(),
        "thermal": {"environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
                    "passengers": [],
                    "operating": [{"id": "power", "title": T("Mains power of the powered mixer", "Netzleistung des Powermixers"), "levels": [{"v": 0, "title": T("Off", "Aus")}, {"v": 0.08, "title": T("Idle (about 48 W)", "Leerlauf (etwa 48 W)")}, {"v": 0.5, "title": T("Speech and background music (about 300 W)", "Sprache und Hintergrundmusik (etwa 300 W)")}, {"v": 1, "title": T("Rated mains input (600 W)", "Nennaufnahme (600 W)")}]}],
                    "regions": regions(),
                    "emitters": [{"id": "fan-exhaust", "kind": "fan", "title": T("Warm air blown out of the side grille by the 80 mm fan", "Warme Luft, die der 80-mm-Lüfter aus dem Seitengitter bläst"), "anchor": "fan-vent", "directionDeg": 0, "diameterM": 0.08, "operatingKey": "power", "volumeFlowM3S": 0.012, "temperatureRiseK": 14, "source": "authored-estimate", "reference": "powered-mixer-catalogue"}],
                    "assumptions": [T("Every watt of the 600 W nameplate input ends as heat in the room: 450 W in the power amplifier, its transformer and heat sink (class AB at about 25 percent efficiency), 150 W delivered to the two speakers, of which 97 to 99 percent heat the voice coils (AES2-2012); the few watts of sound are neglected. The levels scale this split.", "Jedes Watt der 600 W Nennaufnahme endet als Wärme im Raum: 450 W in Endstufe, Transformator und Kühlkörper (Klasse AB mit etwa 25 Prozent Wirkungsgrad), 150 W an die beiden Boxen, wovon 97 bis 99 Prozent die Schwingspulen erwärmen (AES2-2012); die wenigen Watt Schall sind vernachlässigt. Die Stufen skalieren diese Aufteilung."),
                                    T("The speakers are passive: they are fed by the mixer and carry a nameplate of 0 W; the one electrical nameplate of the set is on the mixer chassis. The fan carries about 200 W of the amplifier heat out of the side grille at 14 K above room air.", "Die Boxen sind passiv: sie werden vom Mixer gespeist und tragen 0 W Nennleistung; das einzige elektrische Typenschild des Ensembles sitzt am Mixerchassis. Der Lüfter trägt etwa 200 W der Endstufenwärme mit 14 K über Raumluft aus dem Seitengitter."),
                                    T("Aged surfaces: scuffed textured paint and worn vinyl are matt (emissivity 0.92), the dulled zinc of the poles radiates more than new plating (0.28 against 0.05 to 0.1), tarnished plug barrels 0.18.", "Gealterte Oberflächen: abgeschabter Strukturlack und abgewetztes Kunstleder sind matt (Emissionsgrad 0,92), das matte Zink der Rohre strahlt mehr als neue Verzinkung (0,28 statt 0,05 bis 0,1), angelaufene Steckerhülsen 0,18.")]},
        "structure": {"gravityMS2": GRAVITY, "dynamics": "quasi-static", "supports": ["stand-l-feet", "stand-r-feet", "mixer-feet"],
                      "assumptions": [T("Each speaker of 16 kg stands on the shoulder of its 35 mm pole, which reaches 80 mm into the socket; the pole carries it as a column into the clamp of the 38 mm outer tube, the hinge collar spreads the load into three 25 mm legs on a 0.55 m radius. The mixer stands on its four feet. When the left speaker is lifted off, the two hands at its handle dishes are a pin support.", "Jede Box von 16 kg steht auf der Schulter ihres 35-mm-Rohrs, das 80 mm in den Flansch reicht; das Rohr trägt sie als Stütze in die Klemme des 38-mm-Außenrohrs, die Gelenkmuffe verteilt die Last auf drei 25-mm-Beine auf 0,55 m Radius. Der Mixer steht auf seinen vier Füßen. Wird die linke Box abgehoben, sind die zwei Hände an ihren Griffschalen ein Gelenklager."),
                                      T("Masses from section and density: speaker 16.0 kg (12 mm plywood 8.3, woofer 4.2, horn and driver 1.3, crossover 0.5, grille 0.9, fittings 0.8); stand 3.9 kg (outer tube 1.2, legs 2.0, braces 0.2, collars, clamp and caps 0.5) and pole 1.25 kg; mixer 13.8 kg with cords; each speaker cable 0.45 kg of 5 m.", "Massen aus Querschnitt und Dichte: Box 16,0 kg (12-mm-Sperrholz 8,3, Tieftöner 4,2, Horn und Treiber 1,3, Weiche 0,5, Gitter 0,9, Beschläge 0,8); Stativ 3,9 kg (Außenrohr 1,2, Beine 2,0, Streben 0,2, Muffen, Klemme und Kappen 0,5) und Auszugsrohr 1,25 kg; Mixer 13,8 kg mit Kabeln; jedes Lautsprecherkabel 0,45 kg für 5 m.")],
                      "clinical": False},
        "volumes": {str(s): {"status": "authored", "denominator": s, "body": body_solids(s), "thermal": thermal_solids(s), "structure": structure_solids(s), "decisions": VOLUME_TEXT[s]} for s in SCALES},
        "presentation": {"defaultPose": "stored", "defaultClip": "stands-extend", "defaultScale": 50},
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
