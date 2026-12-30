"""🚲️ Authoritative chisel of the staffage asset `used-kids-bicycle`: a second-hand 16-inch children's bicycle of painted steel with stabiliser wheels, a bell, a full chain case with a broken-out corner and a replaced left grip.

Every number of the real object is stated here once in world metres of the rest pose `stored` (x ahead, y up, z left, origin on the floor below the bottom bracket). Each scale has its own hand-written parts list; a part is written once as a 3D solid and as the 2D shape of the same body, so the three drawings and the three volume lists of a scale come from the same numbers. Run `python3 author-used-kids-bicycle.py` to rewrite `🔣️.json` next to this file.

@see ../../brief.md — the author brief of this ticket
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md — the asset contract
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
G = 9.80665

RW = 0.2025
RA = (-0.30, RW)
FA = (0.43, RW)
BB = (0.0, 0.215)
HEAD = math.radians(69.0)
SEAT = math.radians(71.0)
DU = (-math.cos(HEAD), math.sin(HEAD))
DN = (math.sin(HEAD), math.cos(HEAD))
RAKE = 0.035
CROWN = 0.24
CR = (FA[0] - RAKE * DN[0] + CROWN * DU[0], FA[1] - RAKE * DN[1] + CROWN * DU[1])
SE = (-math.cos(SEAT), math.sin(SEAT))
POST = 0.045
STAB_Y = 0.06
STAB_Z0, STAB_Z1 = 0.064, 0.205
STAB_L = math.hypot(STAB_Z1 - STAB_Z0, RW - STAB_Y)
STAB_PHI = math.degrees(math.atan2(STAB_Z1 - STAB_Z0, RW - STAB_Y))
GEAR = 2.0
ROLL = 2 * math.pi * RW


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def SW(u, f=0.0):
    """🧭️ A world point of the steering assembly: u along the steering axis above the fork crown, f ahead of it."""
    return (CR[0] + u * DU[0] + f * DN[0], CR[1] + u * DU[1] + f * DN[1])


def ST(t):
    """📐️ A world point on the seat tube axis, t metres above the bottom bracket."""
    return (BB[0] + t * SE[0], BB[1] + t * SE[1])


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def rnd(v):
    """🎯️ A coordinate rounded to a hundredth of a millimetre, never negative zero."""
    return round(float(v), 5) + 0.0


def mul(a, b):
    """✖️ The product of two 3 x 3 matrices."""
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def rest(angle, abduction):
    """🧲️ The rest rotation of a bone in its parent: about w by `angle`, then about its own v by `abduction` (columns u, v, w)."""
    c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    k, n = math.cos(math.radians(abduction)), math.sin(math.radians(abduction))
    return mul([[c, -s, 0], [s, c, 0], [0, 0, 1]], [[k, 0, -n], [0, 1, 0], [n, 0, k]])


BONES = {}
ORDER = []


def bone(id, parent, at, angle, length, joint, title, abduction=0.0):
    """🦴️ A rig bone given by its world rest origin and its angles in the parent; the world rest frame is kept for the geometry."""
    if parent is None:
        r, local = rest(angle, abduction), at
    else:
        p = BONES[parent]
        d = [at[i] - p["o"][i] for i in range(3)]
        local = [sum(p["r"][i][j] * d[i] for i in range(3)) for j in range(3)]
        r = mul(p["r"], rest(angle, abduction))
    BONES[id] = {"id": id, "parent": parent, "o": list(at), "r": r, "local": local, "angleDeg": angle, "abductionDeg": abduction, "lengthM": length, "joint": joint, "title": title}
    ORDER.append(id)


def loc(b, p):
    """📍️ A world rest point (x, y, z) in the frame (u, v, w) of bone b."""
    f = BONES[b]
    d = [p[i] - f["o"][i] for i in range(3)]
    return [sum(f["r"][i][j] * d[i] for i in range(3)) for j in range(3)]


def P3(p, z=0.0):
    """➕️ A world point from a sagittal point and its lateral position."""
    return (p[0], p[1], z)


bone("frame", None, (0, 0, 0), 0, 0.43, {"type": "fixed"}, T("Frame with head tube, chain case and the two stabiliser wheels (origin on the floor below the bottom bracket)", "Rahmen mit Steuerrohr, Kettenkasten und den zwei Stützrädern (Ursprung am Boden unter dem Tretlager)"))
bone("steer", "frame", P3(CR), 111, 0.35, {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -80, "twistMaxDeg": 80}, T("Steering assembly from the fork crown up the steering axis: fork, stem, handlebar, grips, bell and front brake", "Lenkeinheit ab dem Gabelkopf entlang der Lenkachse: Gabel, Vorbau, Lenker, Griffe, Klingel und Vorderbremse"))
bone("wheel-f", "steer", P3(FA), -111, RW, {"type": "revolute"}, T("Front wheel 47-305 on its axle", "Vorderrad 47-305 auf seiner Achse"))
bone("wheel-r", "frame", P3(RA), 0, RW, {"type": "revolute"}, T("Rear wheel 47-305 with the coaster brake hub", "Hinterrad 47-305 mit der Rücktrittnabe"))
bone("crank", "frame", P3(BB), 0, 0.1, {"type": "revolute"}, T("Crank set on the bottom bracket spindle, right arm ahead at rest", "Kurbelgarnitur auf der Tretlagerwelle, rechter Arm in Ruhe nach vorn"))
bone("pedal-r", "crank", (BB[0] + 0.1, BB[1], -0.105), 0, 0.01, {"type": "revolute"}, T("Right pedal", "Rechtes Pedal"))
bone("pedal-l", "crank", (BB[0] - 0.1, BB[1], 0.09), 0, 0.01, {"type": "revolute"}, T("Left pedal", "Linkes Pedal"))
bone("seatpost", "frame", P3(ST(0.24)), 109, POST, {"type": "prismatic", "axisDeg": 109, "minM": 0, "maxM": 0.08}, T("Seat post sliding in the seat tube", "Sattelstütze, im Sitzrohr verschiebbar"))
bone("saddle", "seatpost", P3(ST(0.24 + POST)), -109, 0.11, {"type": "fixed"}, T("Saddle on its clamp", "Sattel auf seiner Klemme"))
bone("stab-r", "frame", P3(RA, -STAB_Z0), -90, STAB_L, {"type": "fixed"}, T("Right stabiliser strut from the rear axle down and outwards", "Rechte Stützradstrebe von der Hinterachse nach unten außen"), abduction=-STAB_PHI)
bone("stab-l", "frame", P3(RA, STAB_Z0), -90, STAB_L, {"type": "fixed"}, T("Left stabiliser strut from the rear axle down and outwards", "Linke Stützradstrebe von der Hinterachse nach unten außen"), abduction=STAB_PHI)

REGION = {"painted-steel": "frame", "chromed-steel": "chrome", "spoke-wire": "chrome", "rubber": "tyres", "polypropylene": "plastics", "soft-pvc": "plastics", "saddle-vinyl": "saddle", "cloth-tape": "saddle", "bare-steel": "frame"}
TONE = {"painted-steel": 0.42, "chromed-steel": 0.8, "spoke-wire": 0.7, "rubber": 0.12, "polypropylene": 0.86, "soft-pvc": 0.22, "saddle-vinyl": 0.2, "cloth-tape": 0.6, "bare-steel": 0.75}
LIMB = [0.5, 0.5, 0.5, 0.5]


class Part:
    """🧱️ One physical part of a scale: its 3D solid, the 2D shape of the same body, its world box, outer surface and structural role."""

    def __init__(self, id, bone, material, solid, shape, box, area, role="body", flags=(), part=None, views=("elevation", "front", "plan"), pen=None, tone=None, filled=True):
        self.id, self.bone, self.material, self.role, self.flags, self.part, self.views, self.box, self.area = id, bone, material, role, flags, part, views, box, area
        tone = TONE[material] if tone is None else tone
        self.solid = dict({"id": id, "kind": solid["kind"], "bone": bone, "material": material, "role": role, "tone": tone}, **{k: v for k, v in solid.items() if k != "kind"})
        for flag in flags:
            self.solid[flag] = True
        self.shape = None if shape is None else dict({"id": id, "bone": bone, "role": role, "z": 0, "filled": filled, "tone": tone, "region": REGION[material], "material": material}, **shape)
        if pen and self.shape is not None:
            self.shape["penMm"] = pen


def tube(id, b, p0, p1, d, material, **kw):
    """🥢️ A round bar between two world points: a cylinder as solid, a member as shape."""
    a, e = loc(b, p0), loc(b, p1)
    length = math.dist(p0, p1)
    axis = [(e[i] - a[i]) / length for i in range(3)]
    world = [(p1[i] - p0[i]) / length for i in range(3)]
    r = d / 2
    box = [f(p0[i] + s * r * math.sqrt(max(0.0, 1 - world[i] ** 2)), p1[i] + s * r * math.sqrt(max(0.0, 1 - world[i] ** 2))) for i in range(3) for f, s in ((min, -1), (max, 1))]
    solid = {"kind": "revolve", "profile": [[0, rnd(r)], [rnd(length), rnd(r)]], "axis": [rnd(v) for v in axis], "origin": [rnd(v) for v in a]}
    shape = {"kind": "member", "from": {"x": rnd(a[0]), "y": rnd(a[1]), "z": rnd(a[2])}, "to": {"x": rnd(e[0]), "y": rnd(e[1]), "z": rnd(e[2])}, "section": {"kind": "circle", "d": rnd(d)}}
    return Part(id, b, material, solid, shape, box, math.pi * d * length + 2 * math.pi * r * r, part=kw.pop("part", "member"), **kw)


def flat(b, pts):
    """🗺️ Sagittal world points in the (u, v) plane of a bone that rests in the sagittal plane."""
    return [[rnd(q[0]), rnd(q[1])] for q in (loc(b, (x, y, BONES[b]["o"][2])) for x, y in pts)]


def prism(id, b, profile, z0, z1, material, **kw):
    """🧀️ A sagittal world profile pushed from z0 to z1: an extrusion as solid, the profile with a lateral sweep as shape."""
    pts = flat(b, profile)
    oz = BONES[b]["o"][2]
    xs, ys = [p[0] for p in profile], [p[1] for p in profile]
    area = abs(sum(profile[i][0] * profile[(i + 1) % len(profile)][1] - profile[(i + 1) % len(profile)][0] * profile[i][1] for i in range(len(profile)))) / 2
    per = sum(math.dist(profile[i], profile[(i + 1) % len(profile)]) for i in range(len(profile)))
    solid = {"kind": "extrude", "profile": pts, "plane": "xy", "from": rnd(z0 - oz), "to": rnd(z1 - oz)}
    shape = {"kind": "poly", "points": pts, "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": rnd(z0), "z1": rnd(z1)}}
    return Part(id, b, material, solid, shape, [min(xs), max(xs), min(ys), max(ys), z0, z1], 2 * area + per * (z1 - z0), **kw)


def disc(id, b, c, r, z0, z1, material, **kw):
    """🥏️ A lateral cylinder about a sagittal world centre: a revolve as solid, a circle with a lateral sweep as shape."""
    u, v, _ = loc(b, (c[0], c[1], BONES[b]["o"][2]))
    oz = BONES[b]["o"][2]
    solid = {"kind": "revolve", "profile": [[0, rnd(r)], [rnd(z1 - z0), rnd(r)]], "axis": [0, 0, 1], "origin": [rnd(u), rnd(v), rnd(z0 - oz)]}
    shape = {"kind": "ellipse", "cx": rnd(u), "cy": rnd(v), "rx": rnd(r), "ry": rnd(r), "solid": {"kind": "extruded", "sweep": "w", "z0": rnd(z0), "z1": rnd(z1)}}
    return Part(id, b, material, solid, shape, [c[0] - r, c[0] + r, c[1] - r, c[1] + r, z0, z1], 2 * math.pi * r * r + 2 * math.pi * r * (z1 - z0), **kw)


def ring(id, b, c, ri, ro, half, material, corner=0.0, **kw):
    """🍩️ A lateral ring about a sagittal world centre, its outer corners rounded by `corner`: a closed revolve as solid, an annulus with a lateral sweep as shape."""
    u, v, w = loc(b, (c[0], c[1], 0.0))
    prof = [(-half, ri), (half, ri)]
    if corner:
        prof += [(half, ro - corner)] + [(half - corner + corner * math.cos(math.radians(a)), ro - corner + corner * math.sin(math.radians(a))) for a in (30, 60)] + [(half - corner, ro), (-half + corner, ro)]
        prof += [(-half + corner + corner * math.cos(math.radians(a)), ro - corner + corner * math.sin(math.radians(a))) for a in (120, 150)] + [(-half, ro - corner)]
    else:
        prof += [(half, ro), (-half, ro)]
    prof.append(prof[0])
    solid = {"kind": "revolve", "profile": [[rnd(a), rnd(q)] for a, q in prof], "axis": [0, 0, 1], "origin": [rnd(u), rnd(v), rnd(w)]}
    circle = lambda r: "M " + " L ".join(f"{rnd(u + r * math.cos(2 * math.pi * k / 64))} {rnd(v + r * math.sin(2 * math.pi * k / 64))}" for k in range(64)) + " Z"
    shape = {"kind": "path", "d": circle(ro) + " " + circle(ri), "solid": {"kind": "extruded", "sweep": "w", "z0": rnd(-half), "z1": rnd(half)}}
    q = Part(id, b, material, solid, shape, [c[0] - ro, c[0] + ro, c[1] - ro, c[1] + ro, -half, half], 2 * math.pi * (ro * ro - ri * ri) + 2 * math.pi * (ro + ri) * 2 * half, **kw)
    half = lambda a0: [[rnd(u + r * math.cos(a0 + math.pi * k / 32)), rnd(v + r * math.sin(a0 + math.pi * k / 32))] for r, ks in ((ro, range(33)), (ri, range(32, -1, -1))) for k in ks]
    q.across = [dict({k: x for k, x in q.shape.items() if k != "d"}, id=f"{id}-{n}", kind="poly", points=half(a0), closed=True) for n, a0 in (("upper", 0.0), ("lower", math.pi))]
    return q


def loft(id, b, sections, material, limb=False, exponent=None, **kw):
    """🧵️ A body lofted through world sections (x, y, z, rx, ry): the same sections are the solid and the shape."""
    out, box, area = [], [1e9, -1e9, 1e9, -1e9, 1e9, -1e9], 0.0
    for k, (x, y, z, rx, ry) in enumerate(sections):
        s = {"at": [rnd(v) for v in loc(b, (x, y, z))], "rx": rnd(rx), "ry": rnd(ry)}
        if exponent:
            s["exponent"] = exponent
        if limb:
            s["rotation"] = LIMB
        out.append(s)
        f = BONES[b]["r"]
        ext = [math.hypot(rx * f[i][1], ry * f[i][2]) for i in range(3)] if limb else (max(rx, ry),) * 3
        for i, (c, e) in enumerate(zip((x, y, z), ext)):
            box[2 * i], box[2 * i + 1] = min(box[2 * i], c - e), max(box[2 * i + 1], c + e)
        if k:
            q = sections[k - 1]
            area += math.pi * ((q[3] + q[4]) / 2 + (rx + ry) / 2) * math.dist(q[:3], (x, y, z))
    area += math.pi * (sections[0][3] * sections[0][4] + sections[-1][3] * sections[-1][4])
    return Part(id, b, material, {"kind": "loft", "sections": out, "capStart": True, "capEnd": True}, {"kind": "loft", "sections": out}, box, area, **kw)


def hull(c0, r0, c1, r1, n=14):
    """🥚️ The outline of the convex hull of two circles whose centres lie on a horizontal line (c0 ahead of c1), counter-clockwise."""
    a = math.asin((r0 - r1) / (c0[0] - c1[0]))
    front = [(c0[0] + r0 * math.cos(t), c0[1] + r0 * math.sin(t)) for t in (-(math.pi / 2 + a) + (math.pi + 2 * a) * k / n for k in range(n + 1))]
    rear = [(c1[0] + r1 * math.cos(t), c1[1] + r1 * math.sin(t)) for t in ((math.pi / 2 + a) + (math.pi - 2 * a) * k / (n // 2) for k in range(n // 2 + 1))]
    return front + rear


def spokes(side, count, r0, r1, wire=0.002, pen=0.13):
    """🕸️ The radial spokes of one wheel: one slender texture wire repeated about the axle in 3D, thin outlines in the side elevation."""
    b = f"wheel-{side}"
    step = 2 * math.pi / count
    solid = {"kind": "capsule", "p0": [rnd(r0), 0, 0.02], "p1": [rnd(r1), 0, 0.004], "r0": wire / 2, "r1": wire / 2, "repeat": {"count": count, "rotationAxis": [0, 0, 1], "rotationRad": rnd(step), "origin": [0, 0, 0]}}
    out = [Part(f"spoke-{side}", b, "spoke-wire", solid, None, None, 0.0, role="texture", flags=("slender", "texture"), part="member")]
    for k in range(count):
        c, s = math.cos(step * k), math.sin(step * k)
        pts = [[rnd(r0 * c + wire / 2 * s), rnd(r0 * s - wire / 2 * c)], [rnd(r1 * c + wire / 2 * s), rnd(r1 * s - wire / 2 * c)], [rnd(r1 * c - wire / 2 * s), rnd(r1 * s + wire / 2 * c)], [rnd(r0 * c - wire / 2 * s), rnd(r0 * s + wire / 2 * c)]]
        shape = {"kind": "poly", "points": pts, "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": -0.001, "z1": 0.001}}
        out.append(Part(f"spoke-{side}-{k + 1}", b, "spoke-wire", {"kind": "none"}, shape, None, 0.0, role="texture", views=("elevation",), pen=pen, filled=False))
    return out


def chip(id, c, r, z, face):
    """🩹️ A paint chip on the right flank of a frame tube: a flake-thin disc of bare steel as texture solid, its outline in the side elevation."""
    solid = {"kind": "ellipsoid", "radii": [rnd(r), rnd(r * 0.7), 0.0008], "transform": {"translation": [rnd(c[0]), rnd(c[1]), rnd(z)]}}
    shape = {"kind": "ellipse", "cx": rnd(c[0]), "cy": rnd(c[1]), "rx": rnd(r), "ry": rnd(r * 0.7), "solid": {"kind": "extruded", "sweep": "w", "z0": rnd(z - 0.0008), "z1": rnd(z + 0.0008)}}
    return Part(id, "frame", face, solid, shape, [c[0] - r, c[0] + r, c[1] - r, c[1] + r, z - 0.0008, z + 0.0008], 0.0, role="texture", flags=("texture",), views=("elevation",), pen=0.13, filled=False)


def scuff(id, c, length):
    """〰️ A scuff on the outer face of the chain case: a raised burr of whitened plastic as texture solid, its outline in the side elevation."""
    solid = {"kind": "box", "size": [rnd(length), 0.004, 0.0008], "transform": {"translation": [rnd(c[0]), rnd(c[1]), -0.0504]}}
    pts = [[rnd(c[0] + a * length / 2), rnd(c[1] + b * 0.002)] for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    shape = {"kind": "poly", "points": pts, "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": -0.0508, "z1": -0.05}}
    return Part(id, "frame", "polypropylene", solid, shape, [c[0] - length / 2, c[0] + length / 2, c[1] - 0.002, c[1] + 0.002, -0.0508, -0.05], 0.0, role="texture", flags=("texture",), views=("elevation",), pen=0.13, filled=False, tone=0.95)


def guard(notch):
    """🛡️ The side outline of the full chain case: the hull of the chainring housing and the sprocket housing, at 1:50 with the corner that broke out at the rear lower edge."""
    pts = hull(BB, 0.088, (RA[0] + 0.02, BB[1]), 0.052)
    if not notch:
        return pts
    out = []
    for x, y in pts:
        if x < RA[0] + 0.02 and y < BB[1] - 0.02:
            continue
        out.append((x, y))
    k = max(i for i, (x, y) in enumerate(out) if x < RA[0] + 0.03) + 1
    return out[:k] + [(RA[0] - 0.018, BB[1] - 0.02), (RA[0] + 0.004, BB[1] - 0.031), (RA[0] + 0.012, BB[1] - 0.046), (RA[0] + 0.036, BB[1] - 0.054)] + out[k:]


def steer_poly(pts):
    """🧷️ Points (u along the steering axis, f ahead) of the steering assembly as sagittal world points."""
    return [SW(u, f) for u, f in pts]


def scale50():
    """🔬️ The 1:50 model for the 7.5 mm feature: every tube, both wheels with tyre, rim, hub, axle and spokes, cranks, pedals, chain case, saddle, stabilisers, bell and front brake."""
    p = [
        tube("head-tube", "frame", P3(SW(0.012)), P3(SW(0.125)), 0.034, "painted-steel"),
        tube("top-tube", "frame", P3(SW(0.1)), P3(ST(0.17)), 0.028, "painted-steel"),
        tube("down-tube", "frame", P3(SW(0.035)), P3(BB), 0.032, "painted-steel"),
        tube("seat-tube", "frame", P3(BB), P3(ST(0.24)), 0.028, "painted-steel"),
        tube("bb-shell", "frame", P3(BB, -0.034), P3(BB, 0.034), 0.04, "painted-steel"),
        tube("chainstay-r", "frame", (-0.012, BB[1], -0.026), P3(RA, -0.058), 0.016, "painted-steel"),
        tube("chainstay-l", "frame", (-0.012, BB[1], 0.026), P3(RA, 0.058), 0.016, "painted-steel"),
        tube("seatstay-r", "frame", P3(ST(0.19), -0.016), P3(RA, -0.058), 0.014, "painted-steel"),
        tube("seatstay-l", "frame", P3(ST(0.19), 0.016), P3(RA, 0.058), 0.014, "painted-steel"),
        prism("chain-case", "frame", guard(True), -0.05, -0.034, "polypropylene"),
        disc("stab-wheel-r", "frame", (RA[0], STAB_Y), STAB_Y, -0.218, -0.19, "soft-pvc"),
        disc("stab-wheel-l", "frame", (RA[0], STAB_Y), STAB_Y, 0.19, 0.218, "soft-pvc"),
        tube("stab-strut-r", "stab-r", P3(RA, -STAB_Z0), (RA[0], STAB_Y, -STAB_Z1), 0.018, "chromed-steel"),
        tube("stab-strut-l", "stab-l", P3(RA, STAB_Z0), (RA[0], STAB_Y, STAB_Z1), 0.018, "chromed-steel"),
        tube("steerer", "steer", P3(SW(0)), P3(SW(0.235)), 0.022, "chromed-steel"),
        tube("fork-crown", "steer", P3(CR, -0.05), P3(CR, 0.05), 0.026, "painted-steel"),
        tube("fork-blade-r", "steer", P3(CR, -0.05), P3(FA, -0.05), 0.02, "painted-steel"),
        tube("fork-blade-l", "steer", P3(CR, 0.05), P3(FA, 0.05), 0.02, "painted-steel"),
        tube("stem", "steer", P3(SW(0.23)), P3(SW(0.23, 0.051)), 0.022, "chromed-steel"),
        tube("bar-centre", "steer", P3(SW(0.23, 0.04), -0.055), P3(SW(0.23, 0.04), 0.055), 0.022, "chromed-steel"),
        tube("bar-riser-r", "steer", P3(SW(0.23, 0.04), -0.05), P3(SW(0.35, 0.04), -0.13), 0.022, "chromed-steel"),
        tube("bar-riser-l", "steer", P3(SW(0.23, 0.04), 0.05), P3(SW(0.35, 0.04), 0.13), 0.022, "chromed-steel"),
        tube("bar-top-r", "steer", P3(SW(0.35, 0.04), -0.12), P3(SW(0.35, 0.04), -0.25), 0.022, "chromed-steel"),
        tube("bar-top-l", "steer", P3(SW(0.35, 0.04), 0.12), P3(SW(0.35, 0.04), 0.245), 0.022, "chromed-steel"),
        disc("grip-r", "steer", SW(0.35, 0.04), 0.016, -0.25, -0.155, "soft-pvc"),
        disc("grip-l", "steer", SW(0.35, 0.04), 0.019, 0.165, 0.25, "soft-pvc", tone=0.5),
        loft("bell", "steer", [P3(SW(u, 0.04), 0.122) + (r, r) for u, r in ((0.36, 0.024), (0.374, 0.026), (0.385, 0.019), (0.391, 0.008))], "chromed-steel", limb=True, role="detail"),
        loft("brake-lever", "steer", [P3(SW(0.345, 0.062), -0.148) + (0.005, 0.005), P3(SW(0.336, 0.085), -0.236) + (0.005, 0.005)], "chromed-steel", role="detail"),
        loft("brake-clamp", "steer", [P3(SW(0.35, 0.04), -0.152) + (0.006, 0.006), P3(SW(0.343, 0.066), -0.146) + (0.006, 0.006)], "chromed-steel", role="detail"),
        prism("caliper-bridge", "steer", steer_poly([(-0.006, 0.01), (-0.006, 0.03), (0.014, 0.03), (0.014, 0.01)]), -0.034, 0.034, "chromed-steel", role="detail"),
        prism("caliper-arm-r", "steer", steer_poly([(-0.078, 0.014), (-0.078, 0.028), (-0.006, 0.03), (-0.006, 0.014)]), -0.034, -0.024, "chromed-steel", role="detail"),
        prism("caliper-arm-l", "steer", steer_poly([(-0.078, 0.014), (-0.078, 0.028), (-0.006, 0.03), (-0.006, 0.014)]), 0.024, 0.034, "chromed-steel", role="detail"),
        loft("brake-cable", "steer", [P3(SW(0.343, 0.066), -0.146) + (0.0025, 0.0025), P3(SW(0.29, 0.085), -0.1) + (0.0025, 0.0025), P3(SW(0.15, 0.06), -0.045) + (0.0025, 0.0025), P3(SW(0.016, 0.034), -0.03) + (0.0025, 0.0025)], "soft-pvc", role="texture", flags=("slender", "texture"), pen=0.13, filled=False),
        ring("tyre-f", "wheel-f", FA, 0.17, RW, 0.0235, "rubber", corner=0.014),
        ring("rim-f", "wheel-f", FA, 0.152, 0.172, 0.0125, "chromed-steel"),
        disc("hub-f", "wheel-f", FA, 0.02, -0.045, 0.045, "chromed-steel", role="detail", part="joint"),
        disc("axle-f", "wheel-f", FA, 0.006, -0.062, 0.062, "chromed-steel", role="detail"),
        ring("tyre-r", "wheel-r", RA, 0.17, RW, 0.0235, "rubber", corner=0.014),
        ring("rim-r", "wheel-r", RA, 0.152, 0.172, 0.0125, "chromed-steel"),
        disc("hub-r", "wheel-r", RA, 0.027, -0.034, 0.048, "chromed-steel", role="detail", part="joint"),
        disc("axle-r", "wheel-r", RA, 0.006, -0.088, 0.088, "chromed-steel", role="detail"),
        disc("spindle", "crank", BB, 0.008, -0.07, 0.052, "chromed-steel", role="detail", part="joint"),
        prism("crank-arm-r", "crank", [(-0.012, BB[1] - 0.011), (0.112, BB[1] - 0.009), (0.112, BB[1] + 0.009), (-0.012, BB[1] + 0.011)], -0.07, -0.058, "chromed-steel", part="member"),
        prism("crank-arm-l", "crank", [(-0.112, BB[1] - 0.009), (0.012, BB[1] - 0.011), (0.012, BB[1] + 0.011), (-0.112, BB[1] + 0.009)], 0.04, 0.052, "chromed-steel", part="member"),
        prism("pedal-body-r", "pedal-r", [(0.058, BB[1] - 0.011), (0.142, BB[1] - 0.011), (0.142, BB[1] + 0.011), (0.058, BB[1] + 0.011)], -0.145, -0.07, "polypropylene", tone=0.25, part="member"),
        prism("pedal-body-l", "pedal-l", [(-0.142, BB[1] - 0.011), (-0.058, BB[1] - 0.011), (-0.058, BB[1] + 0.011), (-0.142, BB[1] + 0.011)], 0.052, 0.127, "polypropylene", tone=0.25, part="member"),
        tube("seat-post", "seatpost", P3(ST(0.2)), P3(ST(0.24 + POST)), 0.022, "chromed-steel"),
    ]
    sx, sy = ST(0.24 + POST)
    p += [
        prism("saddle-clamp", "saddle", [(sx - 0.025, sy - 0.006), (sx + 0.025, sy - 0.006), (sx + 0.025, sy + 0.012), (sx - 0.025, sy + 0.012)], -0.015, 0.015, "chromed-steel", role="detail", part="joint"),
        loft("saddle-body", "saddle", [(sx - 0.11, sy + 0.03, 0, 0.016, 0.06), (sx - 0.05, sy + 0.03, 0, 0.022, 0.07), (sx + 0.04, sy + 0.028, 0, 0.019, 0.036), (sx + 0.11, sy + 0.026, 0, 0.014, 0.018)], "saddle-vinyl", limb=True, exponent=2.6, part="member"),
    ]
    p += [
        loft("saddle-tape", "saddle", [(sx - 0.088, sy + 0.03, 0, 0.0205, 0.0665), (sx - 0.06, sy + 0.03, 0, 0.0225, 0.0705)], "cloth-tape", limb=True, exponent=2.6, role="detail"),
        chip("paint-chip-1", (0.118, 0.3065), 0.009, -0.0162, "bare-steel"),
        chip("paint-chip-2", (0.176, 0.3515), 0.006, -0.0162, "bare-steel"),
        chip("paint-chip-3", (0.072, 0.2708), 0.005, -0.0162, "bare-steel"),
        chip("paint-chip-4", (0.12, 0.4485), 0.007, -0.0142, "bare-steel"),
        scuff("case-scuff-1", (-0.135, 0.268), 0.12),
        scuff("case-scuff-2", (-0.135, 0.2545), 0.07),
        scuff("case-scuff-3", (0.045, 0.172), 0.05),
    ]
    return p + spokes("f", 20, 0.02, 0.153) + spokes("r", 20, 0.027, 0.153)


def scale100():
    """🔎️ The 1:100 model for the 15 mm feature: the tubes at their true sections, seat stays at 15 mm, hubs with their axles merged, a plain chain case, cranks 15 mm thick, the caliper as its bridge, ten spokes per wheel."""
    sx, sy = ST(0.24 + POST)
    p = [
        tube("head-tube", "frame", P3(SW(0.012)), P3(SW(0.125)), 0.034, "painted-steel"),
        tube("top-tube", "frame", P3(SW(0.1)), P3(ST(0.17)), 0.028, "painted-steel"),
        tube("down-tube", "frame", P3(SW(0.035)), P3(BB), 0.032, "painted-steel"),
        tube("seat-tube", "frame", P3(BB), P3(ST(0.24)), 0.028, "painted-steel"),
        tube("bb-shell", "frame", P3(BB, -0.034), P3(BB, 0.034), 0.04, "painted-steel"),
        tube("chainstay-r", "frame", (-0.012, BB[1], -0.026), P3(RA, -0.058), 0.016, "painted-steel"),
        tube("chainstay-l", "frame", (-0.012, BB[1], 0.026), P3(RA, 0.058), 0.016, "painted-steel"),
        tube("seatstay-r", "frame", P3(ST(0.19), -0.016), P3(RA, -0.058), 0.015, "painted-steel"),
        tube("seatstay-l", "frame", P3(ST(0.19), 0.016), P3(RA, 0.058), 0.015, "painted-steel"),
        prism("chain-case", "frame", guard(False), -0.05, -0.034, "polypropylene"),
        disc("stab-wheel-r", "frame", (RA[0], STAB_Y), STAB_Y, -0.218, -0.19, "soft-pvc"),
        disc("stab-wheel-l", "frame", (RA[0], STAB_Y), STAB_Y, 0.19, 0.218, "soft-pvc"),
        tube("stab-strut-r", "stab-r", P3(RA, -STAB_Z0), (RA[0], STAB_Y, -STAB_Z1), 0.018, "chromed-steel"),
        tube("stab-strut-l", "stab-l", P3(RA, STAB_Z0), (RA[0], STAB_Y, STAB_Z1), 0.018, "chromed-steel"),
        tube("steerer", "steer", P3(SW(0)), P3(SW(0.235)), 0.022, "chromed-steel"),
        tube("fork-crown", "steer", P3(CR, -0.05), P3(CR, 0.05), 0.026, "painted-steel"),
        tube("fork-blade-r", "steer", P3(CR, -0.05), P3(FA, -0.05), 0.02, "painted-steel"),
        tube("fork-blade-l", "steer", P3(CR, 0.05), P3(FA, 0.05), 0.02, "painted-steel"),
        tube("stem", "steer", P3(SW(0.23)), P3(SW(0.23, 0.051)), 0.022, "chromed-steel"),
        tube("bar-centre", "steer", P3(SW(0.23, 0.04), -0.055), P3(SW(0.23, 0.04), 0.055), 0.022, "chromed-steel"),
        tube("bar-riser-r", "steer", P3(SW(0.23, 0.04), -0.05), P3(SW(0.35, 0.04), -0.13), 0.022, "chromed-steel"),
        tube("bar-riser-l", "steer", P3(SW(0.23, 0.04), 0.05), P3(SW(0.35, 0.04), 0.13), 0.022, "chromed-steel"),
        tube("bar-top-r", "steer", P3(SW(0.35, 0.04), -0.12), P3(SW(0.35, 0.04), -0.25), 0.022, "chromed-steel"),
        tube("bar-top-l", "steer", P3(SW(0.35, 0.04), 0.12), P3(SW(0.35, 0.04), 0.245), 0.022, "chromed-steel"),
        disc("grip-r", "steer", SW(0.35, 0.04), 0.017, -0.25, -0.155, "soft-pvc"),
        disc("grip-l", "steer", SW(0.35, 0.04), 0.019, 0.165, 0.25, "soft-pvc", tone=0.5),
        loft("bell", "steer", [P3(SW(u, 0.04), 0.122) + (r, r) for u, r in ((0.36, 0.025), (0.377, 0.025), (0.39, 0.01))], "chromed-steel", limb=True, role="detail"),
        prism("caliper-bridge", "steer", steer_poly([(-0.008, 0.01), (-0.008, 0.03), (0.014, 0.03), (0.014, 0.01)]), -0.034, 0.034, "chromed-steel", role="detail"),
        ring("tyre-f", "wheel-f", FA, 0.17, RW, 0.0235, "rubber", corner=0.012),
        ring("rim-f", "wheel-f", FA, 0.152, 0.172, 0.0125, "chromed-steel"),
        disc("hub-f", "wheel-f", FA, 0.02, -0.06, 0.06, "chromed-steel", role="detail", part="joint"),
        ring("tyre-r", "wheel-r", RA, 0.17, RW, 0.0235, "rubber", corner=0.012),
        ring("rim-r", "wheel-r", RA, 0.152, 0.172, 0.0125, "chromed-steel"),
        disc("hub-r", "wheel-r", RA, 0.027, -0.034, 0.066, "chromed-steel", role="detail", part="joint"),
        disc("spindle", "crank", BB, 0.0085, -0.073, 0.055, "chromed-steel", role="detail", part="joint"),
        prism("crank-arm-r", "crank", [(-0.012, BB[1] - 0.011), (0.112, BB[1] - 0.011), (0.112, BB[1] + 0.011), (-0.012, BB[1] + 0.011)], -0.073, -0.058, "chromed-steel", part="member"),
        prism("crank-arm-l", "crank", [(-0.112, BB[1] - 0.011), (0.012, BB[1] - 0.011), (0.012, BB[1] + 0.011), (-0.112, BB[1] + 0.011)], 0.04, 0.055, "chromed-steel", part="member"),
        prism("pedal-body-r", "pedal-r", [(0.058, BB[1] - 0.011), (0.142, BB[1] - 0.011), (0.142, BB[1] + 0.011), (0.058, BB[1] + 0.011)], -0.145, -0.073, "polypropylene", tone=0.25, part="member"),
        prism("pedal-body-l", "pedal-l", [(-0.142, BB[1] - 0.011), (-0.058, BB[1] - 0.011), (-0.058, BB[1] + 0.011), (-0.142, BB[1] + 0.011)], 0.055, 0.127, "polypropylene", tone=0.25, part="member"),
        tube("seat-post", "seatpost", P3(ST(0.2)), P3(ST(0.24 + POST + 0.012)), 0.022, "chromed-steel"),
        loft("saddle-body", "saddle", [(sx - 0.11, sy + 0.03, 0, 0.017, 0.062), (sx - 0.04, sy + 0.03, 0, 0.022, 0.068), (sx + 0.11, sy + 0.026, 0, 0.014, 0.018)], "saddle-vinyl", limb=True, exponent=2.6, part="member"),
        loft("saddle-tape", "saddle", [(sx - 0.088, sy + 0.03, 0, 0.0205, 0.0658), (sx - 0.06, sy + 0.03, 0, 0.0222, 0.068)], "cloth-tape", limb=True, exponent=2.6, role="detail"),
    ]
    return p + spokes("f", 10, 0.02, 0.153) + spokes("r", 10, 0.027, 0.153)


def scale200():
    """🔭️ The 1:200 model for the 30 mm feature: frame tubes, stays, fork and handlebar at 30 mm, each wheel one ring with its hub, cranks and pedals as 30 mm bars, a 30 mm chain case, six spokes per wheel."""
    sx, sy = ST(0.24 + POST)
    p = [
        tube("head-tube", "frame", P3(SW(0.012)), P3(SW(0.125)), 0.036, "painted-steel"),
        tube("top-tube", "frame", P3(SW(0.1)), P3(ST(0.17)), 0.03, "painted-steel"),
        tube("down-tube", "frame", P3(SW(0.035)), P3(BB), 0.032, "painted-steel"),
        tube("seat-tube", "frame", P3(BB), P3(ST(0.24)), 0.03, "painted-steel"),
        tube("chainstay-r", "frame", (-0.012, BB[1], -0.03), P3(RA, -0.05), 0.03, "painted-steel"),
        tube("chainstay-l", "frame", (-0.012, BB[1], 0.03), P3(RA, 0.05), 0.03, "painted-steel"),
        tube("seatstay-r", "frame", P3(ST(0.19), -0.02), P3(RA, -0.05), 0.03, "painted-steel"),
        tube("seatstay-l", "frame", P3(ST(0.19), 0.02), P3(RA, 0.05), 0.03, "painted-steel"),
        prism("chain-case", "frame", hull(BB, 0.09, (RA[0] + 0.02, BB[1]), 0.054, 10), -0.064, -0.034, "polypropylene"),
        disc("stab-wheel-r", "frame", (RA[0], STAB_Y), STAB_Y, -0.218, -0.188, "soft-pvc"),
        disc("stab-wheel-l", "frame", (RA[0], STAB_Y), STAB_Y, 0.188, 0.218, "soft-pvc"),
        tube("stab-strut-r", "stab-r", P3(RA, -STAB_Z0), (RA[0], STAB_Y, -STAB_Z1), 0.03, "chromed-steel"),
        tube("stab-strut-l", "stab-l", P3(RA, STAB_Z0), (RA[0], STAB_Y, STAB_Z1), 0.03, "chromed-steel"),
        tube("steerer", "steer", P3(SW(0)), P3(SW(0.245)), 0.03, "chromed-steel"),
        tube("fork-crown", "steer", P3(CR, -0.06), P3(CR, 0.06), 0.03, "painted-steel"),
        tube("fork-blade-r", "steer", P3(CR, -0.045), P3(FA, -0.045), 0.03, "painted-steel"),
        tube("fork-blade-l", "steer", P3(CR, 0.045), P3(FA, 0.045), 0.03, "painted-steel"),
        tube("bar-centre", "steer", P3(SW(0.23, 0.035), -0.065), P3(SW(0.23, 0.035), 0.065), 0.03, "chromed-steel"),
        tube("bar-riser-r", "steer", P3(SW(0.23, 0.035), -0.05), P3(SW(0.35, 0.04), -0.13), 0.03, "chromed-steel"),
        tube("bar-riser-l", "steer", P3(SW(0.23, 0.035), 0.05), P3(SW(0.35, 0.04), 0.13), 0.03, "chromed-steel"),
        tube("bar-top-r", "steer", P3(SW(0.35, 0.04), -0.115), P3(SW(0.35, 0.04), -0.25), 0.032, "chromed-steel"),
        tube("bar-top-l", "steer", P3(SW(0.35, 0.04), 0.115), P3(SW(0.35, 0.04), 0.25), 0.032, "chromed-steel"),
        loft("bell", "steer", [P3(SW(u, 0.04), 0.122) + (r, r) for u, r in ((0.362, 0.026), (0.39, 0.016))], "chromed-steel", limb=True),
        ring("wheel-ring-f", "wheel-f", FA, 0.152, RW, 0.0235, "rubber", corner=0.01),
        disc("hub-f", "wheel-f", FA, 0.022, -0.06, 0.06, "chromed-steel", part="joint"),
        ring("wheel-ring-r", "wheel-r", RA, 0.152, RW, 0.0235, "rubber", corner=0.01),
        disc("hub-r", "wheel-r", RA, 0.027, -0.034, 0.065, "chromed-steel", part="joint"),
        disc("spindle", "crank", BB, 0.015, -0.094, 0.065, "chromed-steel", part="joint"),
        prism("crank-arm-r", "crank", [(-0.015, BB[1] - 0.015), (0.115, BB[1] - 0.015), (0.115, BB[1] + 0.015), (-0.015, BB[1] + 0.015)], -0.094, -0.064, "chromed-steel", part="member"),
        prism("crank-arm-l", "crank", [(-0.115, BB[1] - 0.015), (0.015, BB[1] - 0.015), (0.015, BB[1] + 0.015), (-0.115, BB[1] + 0.015)], 0.035, 0.065, "chromed-steel", part="member"),
        prism("pedal-body-r", "pedal-r", [(0.055, BB[1] - 0.015), (0.145, BB[1] - 0.015), (0.145, BB[1] + 0.015), (0.055, BB[1] + 0.015)], -0.145, -0.094, "polypropylene", tone=0.25, part="member"),
        prism("pedal-body-l", "pedal-l", [(-0.145, BB[1] - 0.015), (-0.055, BB[1] - 0.015), (-0.055, BB[1] + 0.015), (-0.145, BB[1] + 0.015)], 0.065, 0.127, "polypropylene", tone=0.25, part="member"),
        tube("seat-post", "seatpost", P3(ST(0.2)), P3(ST(0.24 + POST + 0.012)), 0.03, "chromed-steel"),
        loft("saddle-body", "saddle", [(sx - 0.11, sy + 0.03, 0, 0.02, 0.064), (sx + 0.11, sy + 0.027, 0, 0.016, 0.02)], "saddle-vinyl", limb=True, exponent=2.6, part="member"),
    ]
    return p + spokes("f", 6, 0.022, 0.153, pen=0.13) + spokes("r", 6, 0.027, 0.153, pen=0.13)


def scale500():
    """🛰️ The 1:500 model for the 75 mm feature: both wheels as rings widened to 75 mm, the frame as one plate, fork and stem as one plate, a straight handlebar, the saddle block, the pedal cross bar and the two stabilisers."""
    sx, sy = ST(0.24 + POST)
    frame = [SW(0.12, 0.0), SW(0.03, 0.0), (BB[0] + 0.02, BB[1] - 0.0375), (RA[0], RA[1] - 0.0375), (RA[0], RA[1] + 0.0375), (ST(0.265)[0] - 0.0375, ST(0.265)[1]), (ST(0.265)[0] + 0.0375, ST(0.265)[1]), (ST(0.17)[0] + 0.04, ST(0.17)[1])]
    fork = steer_poly([(-0.235, -0.0025), (-0.235, 0.0725), (0.0, 0.0375), (0.29, 0.0775), (0.29, 0.0025), (0.0, -0.0375)])
    return [
        prism("frame-plate", "frame", frame, -0.0375, 0.0375, "painted-steel", part="member"),
        disc("stab-wheel-r", "frame", (RA[0], STAB_Y), STAB_Y, -0.22, -0.145, "soft-pvc"),
        disc("stab-wheel-l", "frame", (RA[0], STAB_Y), STAB_Y, 0.145, 0.22, "soft-pvc"),
        tube("stab-strut-r", "stab-r", P3(RA, -0.06), (RA[0], STAB_Y + 0.03, -0.15), 0.075, "chromed-steel"),
        tube("stab-strut-l", "stab-l", P3(RA, 0.06), (RA[0], STAB_Y + 0.03, 0.15), 0.075, "chromed-steel"),
        prism("fork-plate", "steer", fork, -0.0375, 0.0375, "painted-steel", part="member"),
        tube("handlebar", "steer", P3(SW(0.342, 0.04), -0.25), P3(SW(0.342, 0.04), 0.25), 0.075, "chromed-steel"),
        ring("wheel-ring-f", "wheel-f", FA, 0.1275, RW, 0.0375, "rubber"),
        ring("wheel-ring-r", "wheel-r", RA, 0.1275, RW, 0.0375, "rubber"),
        disc("pedal-bar", "crank", BB, 0.0375, -0.145, 0.127, "chromed-steel", part="member"),
        prism("saddle-block", "saddle", [(sx - 0.095, sy - 0.027), (sx + 0.095, sy - 0.027), (sx + 0.095, sy + 0.048), (sx - 0.095, sy + 0.048)], -0.04, 0.04, "saddle-vinyl", part="member"),
    ]


SCALES = {50: scale50, 100: scale100, 200: scale200, 500: scale500}
PARTS = {s: f() for s, f in SCALES.items()}
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.13, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.13, "glazing": 0.13, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.13, "texture": 0.13, "glazing": 0.13, "ground": 0.25}, 500: {"body": 0.15, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
MEMBER_SPAN = {500: {"pedal-bar": ["pedal-r", "pedal-l"], "saddle-block": ["seatpost"]}}


def geometry(scale):
    """🗺️ The three views of one scale: the same bodies ranked by their nearest face in each view, and the hand-placed traces of use."""
    views = {}
    for view, key in (("elevation", lambda q: -q.box[4]), ("front", lambda q: q.box[1]), ("plan", lambda q: q.box[3])):
        drawn = [q for q in PARTS[scale] if q.shape is not None and view in q.views]
        boxed = sorted([q for q in drawn if q.box is not None], key=key)
        ranked = [q for q in drawn if q.box is None] + boxed
        shapes = [x for q in ranked for x in ([q.shape] if view == "elevation" or not hasattr(q, "across") else q.across)]
        views[view] = [dict(x, z=k + 1) for k, x in enumerate(shapes)]
    if scale == 50:
        views["elevation"] += traces()
    return views


def traces():
    """🩹️ The trace of use that is a stroke only at 1:50: the crack running from the broken corner of the chain case."""
    def stroke(id, b, pts, region, material):
        return {"id": id, "bone": b, "role": "texture", "z": 900, "filled": False, "tone": 0.3, "region": region, "material": material, "kind": "poly", "points": flat(b, pts), "closed": False, "solid": {"kind": "extruded", "sweep": "w", "z0": -0.0505, "z1": -0.05}}
    sx, sy = ST(0.24 + POST)
    out = [
        stroke("case-crack", "frame", [(RA[0] + 0.004, BB[1] - 0.031), (RA[0] + 0.02, BB[1] - 0.012), (RA[0] + 0.05, BB[1] - 0.006)], "plastics", "polypropylene"),
    ]
    for k, s in enumerate(out):
        s["z"] = 900 + k
    return out


def decisions(scale):
    """📝️ The authored drawing decisions of one scale."""
    return {
        50: {
            "silhouette": T("The true views of the 1:50 model, 22.7 mm long and 15.9 mm high: two 16-inch wheels with tyre, rim, hub and twenty spokes, the low frame of four tubes with chain and seat stays, the full chain case on the right, fork, stem and the high riser handlebar with bell and brake lever, the low saddle, cranks with block pedals and the two small stabiliser wheels on their struts beside the rear wheel. The front shows the wheels on edge between the stabilisers under the wide handlebar, the plan the line of wheels and frame crossed by handlebar, pedals and the stabiliser axle.", "Die wahren Ansichten des 1:50-Modells, 22,7 mm lang und 15,9 mm hoch: zwei 16-Zoll-Räder mit Reifen, Felge, Nabe und zwanzig Speichen, der tiefe Rahmen aus vier Rohren mit Ketten- und Sitzstreben, der geschlossene Kettenkasten rechts, Gabel, Vorbau und der hohe Bügellenker mit Klingel und Bremshebel, der tief gestellte Sattel, Kurbeln mit Blockpedalen und die zwei kleinen Stützräder an ihren Streben neben dem Hinterrad. Die Vorderansicht zeigt die Räder hochkant zwischen den Stützrädern unter dem breiten Lenker, die Draufsicht die Linie aus Rädern und Rahmen, gekreuzt von Lenker, Pedalen und der Stützradachse."),
            "retained": T("Every part above 7.5 mm, and the traces of use that are geometry: the corner broken out of the chain case at its rear lower edge, the thicker, shorter grey grip that replaced the lost left one, the band of cloth tape round the rear of the saddle, four paint chips on down tube and top tube and three scuffs on the chain case.", "Jedes Teil über 7,5 mm und die Gebrauchsspuren, die Geometrie sind: die am hinteren unteren Rand aus dem Kettenkasten gebrochene Ecke, der dickere, kürzere graue Griff, der den verlorenen linken ersetzt, das Gewebeband um das hintere Sattelende, vier Lackabplatzer an Unter- und Oberrohr und drei Schrammen am Kettenkasten."),
            "merged": T("Chainring, sprocket and chain lie inside the closed chain case and are not drawn; the headset cups are part of the head tube.", "Kettenblatt, Ritzel und Kette liegen im geschlossenen Kettenkasten und sind nicht gezeichnet; die Steuersatzschalen gehören zum Steuerrohr."),
            "omitted": T("Valves, spoke nipples, axle nuts, saddle rails and the tread of the tyres (all below 7.5 mm).", "Ventile, Speichennippel, Achsmuttern, Sattelgestell und das Profil der Reifen (alle unter 7,5 mm)."),
            "thinElements": T("The 2 mm spokes are texture outlines in the side elevation; the 5 mm brake cable is one texture line from the lever to the caliper.", "Die 2-mm-Speichen sind Texturumrisse in der Seitenansicht; der 5-mm-Bremszug ist eine Texturlinie vom Hebel zur Zange."),
            "hatching": T("No hatch.", "Keine Schraffur."),
            "styles": T("Body pen 0.35 mm, detail 0.18 mm for hubs, axles, bell and brake, texture 0.13 mm for spokes, cable, paint chips, the scuffs and the crack on the chain case; dark tyres and saddle, a mid-grey painted frame, light chrome and a light chain case.", "Körperstift 0,35 mm, Detail 0,18 mm für Naben, Achsen, Klingel und Bremse, Textur 0,13 mm für Speichen, Zug, Lackabplatzer, die Schrammen und den Riss am Kettenkasten; dunkle Reifen und Sattel, ein mittelgrau lackierter Rahmen, helles Chrom und ein heller Kettenkasten."),
            "overlays": T("Thermal and structural overlays bind to the regions frame, chrome, tyres, plastics and saddle; the loads of the riding child sit on the anchors of saddle, pedals and grips.", "Thermische und statische Überlagerungen binden an die Regionen Rahmen, Chrom, Reifen, Kunststoff und Sattel; die Lasten des fahrenden Kindes sitzen an den Ankern von Sattel, Pedalen und Griffen."),
        },
        100: {
            "silhouette": T("The bicycle at 11.4 by 8.0 mm, drawn anew for 15 mm: wheels with tyre and rim rings, hubs and ten spokes, every frame tube and stay, the plain chain case, fork, stem, riser handlebar with grips and bell, saddle, cranks, pedals and both stabilisers.", "Das Fahrrad mit 11,4 mal 8,0 mm, neu gezeichnet für 15 mm: Räder mit Reifen- und Felgenring, Naben und zehn Speichen, jedes Rahmenrohr und jede Strebe, der glatte Kettenkasten, Gabel, Vorbau, Bügellenker mit Griffen und Klingel, Sattel, Kurbeln, Pedale und beide Stützräder."),
            "retained": T("All tubes at their true diameters, the two different grips, the bell and the 28 mm tape band on the saddle.", "Alle Rohre in ihren wahren Durchmessern, die zwei verschiedenen Griffe, die Klingel und das 28 mm breite Band am Sattel."),
            "merged": T("Axles into the hubs, the saddle clamp into the seat post, the caliper arms into its bridge.", "Achsen in die Naben, die Sattelklemme in die Sattelstütze, die Zangenarme in ihre Brücke."),
            "omitted": T("Brake lever and cable, the broken corner and the scuffs of the chain case and the paint chips (below 15 mm).", "Bremshebel und Zug, die ausgebrochene Ecke und die Schrammen des Kettenkastens und die Lackabplatzer (unter 15 mm)."),
            "thinElements": T("Seat stays widened from 14 to 15 mm, crank arms from 12 to 15 mm; ten spokes stand for twenty.", "Sitzstreben von 14 auf 15 mm verbreitert, Kurbelarme von 12 auf 15 mm; zehn Speichen stehen für zwanzig."),
            "hatching": T("No hatch.", "Keine Schraffur."),
            "styles": T("Body pen 0.25 mm, detail 0.13 mm, texture 0.13 mm for the spokes.", "Körperstift 0,25 mm, Detail 0,13 mm, Textur 0,13 mm für die Speichen."),
            "overlays": T("As at 1:50.", "Wie bei 1:50."),
        },
        200: {
            "silhouette": T("The bicycle at 5.7 by 4.0 mm, drawn anew for 30 mm: each wheel one ring with its hub and six spokes, the frame tubes, stays and fork blades as 30 mm bars, the chain case, a simplified riser handlebar, saddle, crank bars with pedals and the stabilisers.", "Das Fahrrad mit 5,7 mal 4,0 mm, neu gezeichnet für 30 mm: jedes Rad ein Ring mit Nabe und sechs Speichen, Rahmenrohre, Streben und Gabelscheiden als 30-mm-Stäbe, der Kettenkasten, ein vereinfachter Bügellenker, Sattel, Kurbelstäbe mit Pedalen und die Stützräder."),
            "retained": T("The frame triangle, the rear triangle, the riser shape of the handlebar and the stabilisers beside the rear wheel.", "Das Rahmendreieck, der Hinterbau, die Bügelform des Lenkers und die Stützräder neben dem Hinterrad."),
            "merged": T("Tyre and rim into one wheel ring, grips into the handlebar ends, stem into the steerer.", "Reifen und Felge zu einem Radring, Griffe in die Lenkerenden, Vorbau in den Gabelschaft."),
            "omitted": T("Brake, saddle clamp and every trace of use; the bell stays as a small dome.", "Bremse, Sattelklemme und jede Gebrauchsspur; die Klingel bleibt als kleine Kuppel."),
            "thinElements": T("Stays, fork blades, steerer, seat post, handlebar and stabiliser struts are widened to 30 mm, the chain case from 16 to 30 mm.", "Streben, Gabelscheiden, Gabelschaft, Sattelstütze, Lenker und Stützradstreben sind auf 30 mm verbreitert, der Kettenkasten von 16 auf 30 mm."),
            "hatching": T("No hatch.", "Keine Schraffur."),
            "styles": T("Body pen 0.18 mm, texture 0.13 mm for six spokes per wheel.", "Körperstift 0,18 mm, Textur 0,13 mm für sechs Speichen je Rad."),
            "overlays": T("As at 1:50, on the generalised parts.", "Wie bei 1:50, an den verallgemeinerten Teilen."),
        },
        500: {
            "silhouette": T("The bicycle at 2.3 by 1.6 mm as a few filled shapes that keep its outline: two wheel rings, the frame as one plate between head tube, bottom bracket, rear axle and seat, fork and stem as one inclined plate, the handlebar as a straight bar, the saddle block, the pedal bar and the stabilisers beside the rear wheel.", "Das Fahrrad mit 2,3 mal 1,6 mm als wenige gefüllte Formen, die seinen Umriss halten: zwei Radringe, der Rahmen als eine Platte zwischen Steuerrohr, Tretlager, Hinterachse und Sitz, Gabel und Vorbau als eine geneigte Platte, der Lenker als gerader Stab, der Sattelblock, der Pedalstab und die Stützräder neben dem Hinterrad."),
            "retained": T("Wheel diameter, wheelbase, handlebar width and height, saddle height and the stabiliser track.", "Raddurchmesser, Radstand, Lenkerbreite und -höhe, Sattelhöhe und die Spur der Stützräder."),
            "merged": T("All frame tubes and stays into the frame plate; fork, steerer and stem into the fork plate; cranks and pedals into the pedal bar; seat post into the saddle block.", "Alle Rahmenrohre und Streben in die Rahmenplatte; Gabel, Schaft und Vorbau in die Gabelplatte; Kurbeln und Pedale in den Pedalstab; Sattelstütze in den Sattelblock."),
            "omitted": T("Hubs, spokes, chain case, grips, bell and brake.", "Naben, Speichen, Kettenkasten, Griffe, Klingel und Bremse."),
            "thinElements": T("Widened to the 75 mm feature: the 47 mm wheels (ring width and tread), the 28 mm stabiliser wheels, the 22 mm handlebar, the 18 mm struts and the plates that stand for 14 to 34 mm tubes.", "Auf das Merkmal von 75 mm verbreitert: die 47-mm-Räder (Ringbreite und Lauffläche), die 28-mm-Stützräder, der 22-mm-Lenker, die 18-mm-Streben und die Platten, die für Rohre von 14 bis 34 mm stehen."),
            "hatching": T("No hatch.", "Keine Schraffur."),
            "styles": T("Body pen 0.15 mm only.", "Nur Körperstift 0,15 mm."),
            "overlays": T("The five regions bind to the merged shapes.", "Die fünf Regionen binden an die zusammengefassten Formen."),
        },
    }[scale]


def representation(scale):
    """🖼️ The authored representation of one scale."""
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale], "hatches": [], "geometry": geometry(scale), "decisions": decisions(scale)}


MASS = {"frame": (3.4, (-0.07, 0.29)), "steer": (1.9, SW(0.12, 0.01)), "wheel-f": (1.1, FA), "wheel-r": (1.5, RA), "crank": (0.75, BB), "pedal-r": (0.15, (BB[0] + 0.1, BB[1])), "pedal-l": (0.15, (BB[0] - 0.1, BB[1])), "seatpost": (0.25, ST(0.25)), "saddle": (0.35, (ST(0.285)[0] - 0.01, ST(0.285)[1] + 0.03)), "stab-r": (0.2, (RA[0], (RW + STAB_Y) / 2)), "stab-l": (0.2, (RA[0], (RW + STAB_Y) / 2))}
MASS_Z = {"stab-r": -(STAB_Z0 + STAB_Z1) / 2, "stab-l": (STAB_Z0 + STAB_Z1) / 2, "pedal-r": -0.105, "pedal-l": 0.09}


def tube_section(d, t, material, en, de):
    """🎡️ A round tube section: area, second moment and extreme fibre."""
    di = d - 2 * t
    return {"areaM2": float(f"{math.pi / 4 * (d * d - di * di):.5g}"), "secondMomentM4": float(f"{math.pi / 64 * (d ** 4 - di ** 4):.5g}"), "extremeFibreM": rnd(d / 2), "material": material, "title": T(en, de)}


SECTIONS = {
    "frame": tube_section(0.032, 0.0015, "painted-steel", "Down tube 32 x 1.5 mm steel", "Unterrohr 32 x 1,5 mm Stahl"),
    "steer": tube_section(0.0254, 0.002, "chromed-steel", "Fork steerer 25.4 x 2 mm steel", "Gabelschaft 25,4 x 2 mm Stahl"),
    "wheel-f": {"areaM2": 6.2e-05, "secondMomentM4": 1.1e-09, "extremeFibreM": 0.007, "material": "chromed-steel", "title": T("Steel rim 305 x 25 mm, 1 mm wall", "Stahlfelge 305 x 25 mm, 1 mm Wand")},
    "wheel-r": {"areaM2": 6.2e-05, "secondMomentM4": 1.1e-09, "extremeFibreM": 0.007, "material": "chromed-steel", "title": T("Steel rim 305 x 25 mm, 1 mm wall", "Stahlfelge 305 x 25 mm, 1 mm Wand")},
    "crank": {"areaM2": 0.000264, "secondMomentM4": float(f"{0.012 * 0.022 ** 3 / 12:.5g}"), "extremeFibreM": 0.011, "material": "chromed-steel", "title": T("Crank arm 12 x 22 mm steel", "Kurbelarm 12 x 22 mm Stahl")},
    "seatpost": tube_section(0.022, 0.0015, "chromed-steel", "Seat post 22 x 1.5 mm steel", "Sattelstütze 22 x 1,5 mm Stahl"),
    "stab-r": tube_section(0.018, 0.0015, "chromed-steel", "Stabiliser strut 18 x 1.5 mm steel", "Stützradstrebe 18 x 1,5 mm Stahl"),
    "stab-l": tube_section(0.018, 0.0015, "chromed-steel", "Stabiliser strut 18 x 1.5 mm steel", "Stützradstrebe 18 x 1,5 mm Stahl"),
}


def rig():
    """🌳️ The rig with the masses and the member sections."""
    bones = []
    for id in ORDER:
        b = BONES[id]
        out = {"id": id, "parent": b["parent"], "title": b["title"], "x": rnd(b["local"][0]), "y": rnd(b["local"][1])}
        if abs(b["local"][2]) > 1e-9:
            out["z"] = rnd(b["local"][2])
        out["angleDeg"] = b["angleDeg"]
        if b["abductionDeg"]:
            out["abductionDeg"] = rnd(b["abductionDeg"])
        out.update({"lengthM": rnd(b["lengthM"]), "joint": b["joint"]})
        kg, c = MASS[id]
        u, v, _ = loc(id, (c[0], c[1], MASS_Z.get(id, 0.0)))
        out["mass"] = {"kg": kg, "comX": rnd(u), "comY": rnd(v), "distribution": "point", "source": "authored-estimate", "reference": "kids-bicycle-16"}
        if id in SECTIONS:
            out["section"] = SECTIONS[id]
        bones.append(out)
    return {"kind": "mechanical", "root": "frame", "bones": bones}


def anchor(id, b, p, kind, en, de, **extra):
    """📍️ An anchor at a world rest point on a bone."""
    u, v, w = loc(b, p)
    a = {"id": id, "bone": b, "x": rnd(u), "y": rnd(v)}
    if abs(w) > 1e-9:
        a["z"] = rnd(w)
    a.update({"kind": kind, "title": T(en, de)})
    a.update(extra)
    return a


SX, SY = ST(0.24 + POST)
WHEELS = ["contact-r", "contact-f", "contact-stab-r", "contact-stab-l"]
HANDS = ["grip-stem", "grip-saddle"]


def anchors():
    """🪝️ Floor contacts of the four wheels on the ground, the two carrying grips and the load points of the child and of the pushing hand."""
    tyre = dict(support="contact", normalDeg=90, footprintLengthM=0.05, footprintWidthM=0.035, frictionCoefficient=0.7)
    small = dict(support="contact", normalDeg=90, footprintLengthM=0.02, footprintWidthM=0.028, frictionCoefficient=0.5)
    return [
        anchor("contact-r", "frame", (RA[0], 0, 0), "contact", "Rear tyre patch", "Aufstandsfläche des Hinterreifens", **tyre),
        anchor("contact-f", "steer", (FA[0], 0, 0), "contact", "Front tyre patch", "Aufstandsfläche des Vorderreifens", **tyre),
        anchor("contact-stab-r", "frame", (RA[0], 0, -0.204), "contact", "Right stabiliser wheel on the floor", "Rechtes Stützrad am Boden", **small),
        anchor("contact-stab-l", "frame", (RA[0], 0, 0.204), "contact", "Left stabiliser wheel on the floor", "Linkes Stützrad am Boden", **small),
        anchor("grip-stem", "steer", P3(SW(0.23, 0.02)), "support", "Carrying hand around the stem", "Tragende Hand um den Vorbau", support="pin"),
        anchor("grip-saddle", "saddle", (SX - 0.09, SY + 0.012, 0), "support", "Carrying hand under the rear of the saddle", "Tragende Hand unter dem hinteren Sattelende", support="pin"),
        anchor("saddle-top", "saddle", (SX - 0.04, SY + 0.052, 0), "load", "Sitting point of the child on the saddle", "Sitzpunkt des Kindes auf dem Sattel"),
        anchor("pedal-r-top", "pedal-r", (BB[0] + 0.1, BB[1] + 0.011, -0.105), "load", "Right foot on the pedal", "Rechter Fuß auf dem Pedal"),
        anchor("pedal-l-top", "pedal-l", (BB[0] - 0.1, BB[1] + 0.011, 0.09), "load", "Left foot on the pedal", "Linker Fuß auf dem Pedal"),
        anchor("hand-r", "steer", P3(SW(0.35, 0.04), -0.2), "load", "Right hand on the grip", "Rechte Hand am Griff"),
        anchor("hand-l", "steer", P3(SW(0.35, 0.04), 0.2), "load", "Left hand on the grip", "Linke Hand am Griff"),
        anchor("push-hand", "saddle", (SX - 0.11, SY + 0.03, 0), "load", "Pushing hand of the adult at the rear of the saddle", "Schiebende Hand des Erwachsenen am hinteren Sattelende"),
    ]


REGIONS = ["frame", "chrome", "tyres", "plastics", "saddle"]
CHILD = 20.0


def binding(rider=False, hands=False, sun=0.0):
    """🌡️ The thermal binding of a pose: every region with its exposure and conductive contact."""
    r = {k: {"exposedFraction": 1, "sunlitFraction": sun} for k in REGIONS}
    r["tyres"] = {"exposedFraction": 0.99, "sunlitFraction": sun, "contact": {"fraction": 0.01, "tempC": 16}}
    if rider:
        r["saddle"] = {"exposedFraction": 0.45, "sunlitFraction": 0, "contact": {"fraction": 0.55, "tempC": 32}}
        r["plastics"] = {"exposedFraction": 0.9, "sunlitFraction": sun, "contact": {"fraction": 0.1, "tempC": 30}}
    if hands:
        r["chrome"] = {"exposedFraction": 0.97, "sunlitFraction": sun, "contact": {"fraction": 0.03, "tempC": 32}}
        r["saddle"] = {"exposedFraction": 0.9, "sunlitFraction": sun, "contact": {"fraction": 0.1, "tempC": 32}}
    return {"regions": r, "emitters": {}}


def child_loads():
    """🧒️ The weight of the riding child shared between saddle, pedals and grips."""
    def load(id, share, a, en, de):
        return {"id": id, "kind": "occupant", "title": T(en, de), "anchor": a, "fxN": 0, "fyN": rnd(-share * CHILD * G), "source": "authored-estimate", "reference": "who-growth-2007"}
    return [
        load("child-saddle", 0.6, "saddle-top", "Child on the saddle (60 % of 20 kg)", "Kind auf dem Sattel (60 % von 20 kg)"),
        load("child-foot-r", 0.125, "pedal-r-top", "Right foot on the pedal (12.5 %)", "Rechter Fuß auf dem Pedal (12,5 %)"),
        load("child-foot-l", 0.125, "pedal-l-top", "Left foot on the pedal (12.5 %)", "Linker Fuß auf dem Pedal (12,5 %)"),
        load("child-hand-r", 0.075, "hand-r", "Right hand on the grip (7.5 %)", "Rechte Hand am Griff (7,5 %)"),
        load("child-hand-l", 0.075, "hand-l", "Left hand on the grip (7.5 %)", "Linke Hand am Griff (7,5 %)"),
    ]


PUSH = [{"id": "push", "kind": "imposed", "title": T("Adult's hand pushing at the saddle (12 N ahead, 6 N down)", "Hand des Erwachsenen schiebt am Sattel (12 N nach vorn, 6 N nach unten)"), "anchor": "push-hand", "fxN": 12, "fyN": -6, "source": "authored-estimate", "reference": "kids-bicycle-16"}]
RAISE = 0.04
UP = {"seatpost": {"dx": RAISE * math.cos(math.radians(109)), "dy": RAISE * math.sin(math.radians(109))}}


def pose(id, en_t, de_t, en_d, de_d, bones, root, contacts, thermal, loads, key=False):
    """🧍️ A pose of the bicycle with an authored root placement."""
    p = {"id": id, "title": T(en_t, de_t), "description": T(en_d, de_d)}
    if key:
        p["key"] = True
    p.update({"bones": bones, "root": {"x": rnd(root[0]), "y": rnd(root[1]), "angleDeg": root[2]}, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": loads})
    return p


def turn(wheel, crank, extra=None):
    """🎡️ Bone offsets of rolling wheels and turning cranks with level pedals."""
    b = {"wheel-f": {"angleDeg": wheel}, "wheel-r": {"angleDeg": wheel}}
    if crank is not None:
        b.update({"crank": {"angleDeg": crank}, "pedal-r": {"angleDeg": -crank}, "pedal-l": {"angleDeg": -crank}})
    b.update(extra or {})
    return b


def poses():
    """🎭️ The named poses stored, carried, pushed and in use, and the key poses of the clips."""
    ride = "Ridden by a child of about five years and 20 kg with the saddle raised by 40 mm: 60 % of the weight on the saddle, a quarter on the pedals and the rest on the grips; the stabiliser wheels still run along."
    ride_de = "Gefahren von einem etwa fünfjährigen Kind von 20 kg, der Sattel um 40 mm höher gestellt: 60 % des Gewichts auf dem Sattel, ein Viertel auf den Pedalen und der Rest an den Griffen; die Stützräder laufen noch mit."
    push = "An adult walks behind and pushes the empty bicycle with one hand at the rear of the saddle; the wheels roll, the cranks stand still."
    push_de = "Ein Erwachsener geht dahinter und schiebt das leere Fahrrad mit einer Hand am hinteren Sattelende; die Räder rollen, die Kurbeln stehen still."
    return [
        pose("stored", "Stored at the reuse depot", "Gelagert im Gebrauchtwarenlager", "Standing on its own on both wheels and the two stabiliser wheels in the bicycle corner of the depot, handlebar straight, saddle pushed down, right crank ahead.", "Steht von selbst auf beiden Rädern und den zwei Stützrädern in der Fahrradecke des Lagers, Lenker gerade, Sattel ganz unten, rechte Kurbel vorn.", {}, (0, 0, 0), WHEELS, binding(), []),
        pose("carried", "Carried by one person", "Von einer Person getragen", "Lifted 0.3 m and tipped nose-up by 10 degrees, one hand around the stem and one under the rear of the saddle; the handlebar has flopped 20 degrees to the left.", "0,3 m angehoben und um 10 Grad mit der Nase nach oben gekippt, eine Hand um den Vorbau, eine unter dem hinteren Sattelende; der Lenker ist um 20 Grad nach links eingeschlagen.", {"steer": {"twistDeg": 20}}, (0, 0.3, 10), HANDS, binding(hands=True), []),
        pose("pushed", "Pushed by an adult", "Von einem Erwachsenen geschoben", push, push_de, {}, (0, 0, 0), WHEELS, binding(hands=True), PUSH),
        pose("in-use", "Ridden by a child", "Von einem Kind gefahren", ride, ride_de, dict(UP), (0, 0, 0), WHEELS, binding(rider=True), child_loads()),
        pose("lifting-key", "Leaving the floor (key)", "Abheben vom Boden (Schlüssel)", "Both hands grip; the wheels have just left the floor.", "Beide Hände greifen; die Räder haben den Boden gerade verlassen.", {"steer": {"twistDeg": 6}}, (0, 0.05, 3), HANDS, binding(hands=True), [], key=True),
        pose("push-end-key", "Pushed one wheel turn on (key)", "Eine Radumdrehung weiter geschoben (Schlüssel)", push, push_de, turn(-360, None), (ROLL, 0, 0), WHEELS, binding(hands=True), PUSH, key=True),
        pose("push-mid-key", "Pushed half a wheel turn on (key)", "Eine halbe Radumdrehung weiter geschoben (Schlüssel)", push, push_de, turn(-180, None), (ROLL / 2, 0, 0), WHEELS, binding(hands=True), PUSH, key=True),
        pose("ride-mid-key", "Half a crank turn (key)", "Halbe Kurbelumdrehung (Schlüssel)", ride, ride_de, turn(-180 * GEAR, -180, UP), (ROLL * GEAR / 2, 0, 0), WHEELS, binding(rider=True), child_loads(), key=True),
        pose("ride-end-key", "One crank turn (key)", "Eine Kurbelumdrehung (Schlüssel)", ride, ride_de, turn(-360 * GEAR, -360, UP), (ROLL * GEAR, 0, 0), WHEELS, binding(rider=True), child_loads(), key=True),
    ]


def clips():
    """🎞️ The clips: carrying it away, pushing it along and riding it."""
    on = lambda ids, a, b: [{"anchor": i, "fromS": a, "toS": b} for i in ids]
    return [
        {"id": "carry", "title": T("Carry away", "Wegtragen"), "description": T("One person grips the stem and the rear of the saddle, lifts the bicycle off the floor, tips it nose-up and holds it 0.3 m high while the handlebar flops to the left.", "Eine Person greift Vorbau und hinteres Sattelende, hebt das Fahrrad vom Boden, kippt es mit der Nase nach oben und hält es 0,3 m hoch, während der Lenker nach links einschlägt."), "durationS": 4, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 0.8, "pose": "stored", "ease": "smooth"}, {"t": 1.4, "pose": "lifting-key", "ease": "smooth"}, {"t": 2.8, "pose": "carried", "ease": "linear"}, {"t": 4, "pose": "carried", "ease": "linear"}],
         "contacts": on(WHEELS, 0, 1.2) + on(HANDS, 0.6, 4),
         "phases": [{"id": "grip", "fromS": 0, "toS": 0.8, "title": T("Grip", "Greifen")}, {"id": "lift", "fromS": 0.8, "toS": 2.8, "title": T("Lift and tip", "Heben und Kippen")}, {"id": "hold", "fromS": 2.8, "toS": 4, "title": T("Carry", "Tragen")}],
         "events": [{"t": 0.6, "kind": "contact-on", "title": T("Hands take the weight", "Hände übernehmen das Gewicht"), "target": "grip-stem"}, {"t": 1.2, "kind": "contact-off", "title": T("Wheels leave the floor", "Räder verlassen den Boden"), "target": "contact-r"}],
         "tracks": []},
        {"id": "push", "title": T("Pushed along", "Geschoben"), "description": T("An adult pushes the empty bicycle at walking pace with one hand at the saddle: one wheel turn of 1.27 m in 1.4 s, the cranks standing still on the coaster hub.", "Ein Erwachsener schiebt das leere Fahrrad im Schritttempo mit einer Hand am Sattel: eine Radumdrehung von 1,27 m in 1,4 s, die Kurbeln stehen an der Rücktrittnabe still."), "durationS": 1.4, "fps": 30, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "pushed", "ease": "linear"}, {"t": 0.7, "pose": "push-mid-key", "ease": "linear"}, {"t": 1.4, "pose": "push-end-key", "ease": "linear"}],
         "contacts": on(WHEELS, 0, 1.4),
         "phases": [{"id": "rolling", "fromS": 0, "toS": 1.4, "title": T("Rolling at walking pace", "Rollen im Schritttempo")}],
         "events": [{"t": 0, "kind": "motion", "title": T("Wheel turn starts", "Radumdrehung beginnt")}],
         "tracks": []},
        {"id": "ride", "title": T("Ridden", "Gefahren"), "description": T("A child pedals one crank turn in 1.1 s; with 36 to 18 teeth both wheels turn twice and the bicycle advances 2.54 m (2.3 m/s), the pedals staying level.", "Ein Kind tritt eine Kurbelumdrehung in 1,1 s; mit 36 zu 18 Zähnen drehen beide Räder zweimal und das Fahrrad kommt 2,54 m voran (2,3 m/s), die Pedale bleiben waagrecht."), "durationS": 1.1, "fps": 30, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "in-use", "ease": "linear"}, {"t": 0.55, "pose": "ride-mid-key", "ease": "linear"}, {"t": 1.1, "pose": "ride-end-key", "ease": "linear"}],
         "contacts": on(WHEELS, 0, 1.1),
         "phases": [{"id": "pedalling", "fromS": 0, "toS": 1.1, "title": T("Pedalling at steady speed", "Treten mit gleichmäßiger Geschwindigkeit")}],
         "events": [{"t": 0, "kind": "motion", "title": T("Right pedal ahead", "Rechtes Pedal vorn")}, {"t": 0.55, "kind": "motion", "title": T("Left pedal ahead", "Linkes Pedal vorn")}],
         "tracks": []},
    ]


REFERENCES = [
    {"id": "en-iso-8098", "citation": "EN ISO 8098:2023 Cycles - Safety requirements for bicycles for young children (maximum saddle height 435 mm to 635 mm, two independent brakes above 560 mm saddle height, stabilisers, static load tests of saddle, handlebar and stabilisers)."},
    {"id": "iso-5775-1", "citation": "ISO 5775-1:2023 Bicycle tyres and rims - Part 1: Tyre designations and dimensions (47-305: section width 47 mm on a 305 mm bead seat, overall diameter about 400 mm; the 16 x 1.75 size of children's bicycles)."},
    {"id": "etrto-2023", "citation": "European Tyre and Rim Technical Organisation (2023). Standards Manual, cycle tyres section (47-305 design overall diameter 399 mm, maximum in service 407 mm)."},
    {"id": "en-10305-3", "citation": "EN 10305-3:2016 Steel tubes for precision applications - Part 3: Welded cold sized tubes (E235: yield 235 MPa, tensile 340 MPa; wall 1.5 mm for the frame tubes)."},
    {"id": "iso-10456-2007", "citation": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (steel 7800 kg/m3, 50 W/mK, 450 J/kgK; rubber 1200 kg/m3, 0.17 W/mK, 1400 J/kgK; polypropylene 910 kg/m3, 0.22 W/mK, 1800 J/kgK; flexible PVC 1200 kg/m3, 0.14 W/mK, 1000 J/kgK)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley, Table A.11 (polished chromium 0.05-0.1, oxidised steel 0.6-0.8, paints 0.9, rubber 0.93)."},
    {"id": "who-growth-2007", "citation": "de Onis, M. et al. (2007). Development of a WHO growth reference for school-aged children and adolescents. Bulletin of the WHO 85(9), 660-667 (median weight at 5.5 years about 19-20 kg, height about 113 cm)."},
    {"id": "kids-bicycle-16", "citation": "Catalogue-typical data of 16-inch children's bicycles with steel frame, coaster brake and stabilisers (for body heights of about 105-120 cm): length 1.10-1.17 m, handlebar height 0.75-0.82 m, handlebar width 0.48-0.52 m, saddle height 0.50-0.60 m, crank 100 mm, 36/18 or 28/16 teeth, 9-10.5 kg with stabilisers; no brand is modelled."},
    {"id": "semio-used-household", "citation": "Semio staffage content, completion of the used household objects collection 2026-12-23: dimensions, masses and traces of use are authored from typical second-hand products of the type; parameters tagged authored-estimate are not taken from a datasheet."},
]


def materials():
    """🧱️ The materials with their thermal and structural properties, aged where the surface has aged."""
    def m(id, en, de, e, a, rho, k, c, source, reference, E=None, f=None):
        out = {"id": id, "title": T(en, de), "emissivity": e, "solarAbsorptivity": a, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": c}
        if E:
            out.update({"elasticModulusPa": E, "strengthPa": f})
        out.update({"source": source, "reference": reference})
        return out
    return [
        m("painted-steel", "Steel tube with faded red enamel, chipped at the down tube and the top tube", "Stahlrohr mit verblasstem rotem Lack, am Unterrohr und am Oberrohr abgeplatzt", 0.9, 0.62, 7850, 50, 450, "literature", "iso-10456-2007", 210e9, 235e6),
        m("chromed-steel", "Chromium-plated steel, dulled and speckled with rust", "Verchromter Stahl, matt geworden und mit Rostpunkten", 0.2, 0.45, 7850, 50, 450, "authored-estimate", "incropera-2018", 210e9, 235e6),
        m("spoke-wire", "Zinc-plated spoke wire 2 mm", "Verzinkter Speichendraht 2 mm", 0.25, 0.55, 7850, 50, 450, "literature", "incropera-2018"),
        m("rubber", "Black tyre rubber, tread worn in the middle, side walls crazed", "Schwarzer Reifengummi, Profil in der Mitte abgefahren, Flanken rissig", 0.93, 0.9, 1200, 0.17, 1400, "literature", "iso-10456-2007"),
        m("polypropylene", "Polypropylene of chain case and pedals, sun-bleached and scuffed", "Polypropylen von Kettenkasten und Pedalen, ausgeblichen und verschrammt", 0.92, 0.5, 910, 0.22, 1800, "literature", "iso-10456-2007"),
        m("soft-pvc", "Soft PVC of grips, stabiliser wheels and cable sheath", "Weich-PVC von Griffen, Stützrädern und Zughülle", 0.92, 0.8, 1200, 0.14, 1000, "literature", "iso-10456-2007"),
        m("cloth-tape", "Grey cloth tape wound round the torn rear of the saddle", "Graues Gewebeband um das eingerissene hintere Sattelende", 0.9, 0.7, 950, 0.2, 1500, "authored-estimate", "kids-bicycle-16"),
        m("bare-steel", "Bare steel where the enamel chipped off, lightly rusted", "Blanker Stahl an abgeplatzten Lackstellen, leicht angerostet", 0.6, 0.7, 7850, 50, 450, "authored-estimate", "incropera-2018"),
        m("saddle-vinyl", "Vinyl skin over polyurethane foam, cracked and taped at the rear edge", "Vinylbezug über Polyurethanschaum, rissig und am hinteren Rand geklebt", 0.9, 0.85, 250, 0.05, 1400, "authored-estimate", "kids-bicycle-16"),
    ]


def layer(id, en, de, kind, material, t, k, rho, c, source="literature", reference="iso-10456-2007"):
    """🧶️ One thermal layer with resistance and areal heat capacity from its thickness."""
    return {"id": id, "title": T(en, de), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": float(f"{t / k:.4g}"), "heatCapacityJM2K": float(f"{t * rho * c:.5g}"), "source": source, "reference": reference}


AREA = {"frame": 0.21, "chrome": 0.36, "tyres": 0.34, "plastics": 0.254, "saddle": 0.055}


def regions():
    """🔥️ The five thermal regions with their outer areas."""
    def reg(id, kind, en, de, mat, L, geom, svf, lay, extra=None):
        r = {"id": id, "title": T(en, de), "kind": kind, "model": "passive", "material": mat, "areaM2": AREA[id], "characteristicLengthM": L, "geometry": geom, "skyViewFactor": svf, "layers": [lay], "heatCapacityJM2K": lay["heatCapacityJM2K"], "source": "authored-estimate", "reference": "kids-bicycle-16"}
        r.update(extra or {})
        return r
    return [
        reg("frame", "surface", "Painted frame tubes, stays and fork", "Lackierte Rahmenrohre, Streben und Gabel", "painted-steel", 0.03, "cylinder", 0.5, layer("frame-wall", "Steel wall 1.5 mm", "Stahlwand 1,5 mm", "metal", "painted-steel", 0.0015, 50, 7850, 450), {"ratedPowerW": 0, "ratedPowerBasis": "passive"}),
        reg("chrome", "surface", "Chromium-plated parts: handlebar, stem, seat post, rims, hubs, cranks, bell, brake and stabiliser struts", "Verchromte Teile: Lenker, Vorbau, Sattelstütze, Felgen, Naben, Kurbeln, Klingel, Bremse und Stützradstreben", "chromed-steel", 0.022, "cylinder", 0.5, layer("chrome-wall", "Steel wall 1.5 mm", "Stahlwand 1,5 mm", "metal", "chromed-steel", 0.0015, 50, 7850, 450)),
        reg("tyres", "tyre", "Tyres 47-305", "Reifen 47-305", "rubber", 0.047, "cylinder", 0.4, layer("tyre-carcass", "Tyre carcass 3 mm", "Reifenkarkasse 3 mm", "polymer", "rubber", 0.003, 0.17, 1200, 1400)),
        reg("plastics", "surface", "Plastic parts: chain case, pedals, grips and stabiliser wheels", "Kunststoffteile: Kettenkasten, Pedale, Griffe und Stützräder", "polypropylene", 0.1, "vertical-plate", 0.5, layer("case-wall", "Polypropylene wall 2.5 mm", "Polypropylenwand 2,5 mm", "polymer", "polypropylene", 0.0025, 0.22, 910, 1800)),
        reg("saddle", "surface", "Saddle, vinyl over foam", "Sattel, Vinyl über Schaum", "saddle-vinyl", 0.14, "horizontal-plate-up", 0.7, layer("saddle-pad", "Vinyl and foam 20 mm", "Vinyl und Schaum 20 mm", "insulation", "saddle-vinyl", 0.02, 0.05, 250, 1400, source="authored-estimate", reference="kids-bicycle-16")),
    ]


def volume_lists(scale):
    """🧊️ Body, thermal and structure lists of one scale from its parts."""
    parts = [q for q in PARTS[scale] if q.solid["kind"] != "none"]
    body = [q.solid for q in parts]
    thermal = [{"id": f"th-{q.id}", "of": q.id, "region": REGION[q.material]} for q in parts if "texture" not in q.flags]
    structure = []
    for q in parts:
        if q.part in ("member", "joint"):
            s = {"id": f"{'m' if q.part == 'member' else 'j'}-{q.id}", "of": q.id, "member": q.bone, "part": q.part}
            if q.id in MEMBER_SPAN.get(scale, {}):
                s["members"] = MEMBER_SPAN[scale][q.id]
            structure.append(s)
    for q in parts:
        if q.id.startswith(("rim-", "wheel-ring-")):
            structure.append({"id": f"m-{q.id}", "of": q.id, "member": q.bone, "part": "member"})
    rr = {50: 0.012, 100: 0.016, 200: 0.022, 500: 0.04}[scale]
    marked = {50: ORDER, 100: ORDER, 200: ["frame", "steer", "wheel-f", "wheel-r", "crank", "saddle"], 500: ["frame", "steer", "wheel-f", "wheel-r"]}[scale]
    for b, (kg, c) in MASS.items():
        if b in marked:
            u, v, w = loc(b, (c[0], c[1], MASS_Z.get(b, 0.0)))
            structure.append({"id": f"mass-{b}", "kind": "ellipsoid", "bone": b, "material": "chromed-steel", "role": "detail", "tone": 0.4, "radii": [rr, rr, rr], "transform": {"translation": [rnd(u), rnd(v), rnd(w)]}, "member": b, "part": "mass"})
    return body, thermal, structure


def volume_decisions(scale):
    """📝️ What each volume scale models and generalises."""
    return {
        50: [
            T("Body for the 7.5 mm feature: every tube as a cylinder of its true diameter (head tube 34, down tube 32, top and seat tube 28, chain stays 16, seat stays 14, fork blades 20, steerer, stem, handlebar and seat post 22, stabiliser struts 18 mm), tyres 47-305 with rounded shoulders, 25 mm steel rims, hubs, axles and twenty 2 mm spokes per wheel as slender texture wires, the 16 mm chain case with the corner broken out, 12 mm crank arms, block pedals, the saddle lofted through four sections on its clamp, the stabiliser wheels of 120 x 28 mm, the bell, the brake lever with its clamp, the side-pull caliper as bridge and two arms, the brake cable as a texture wire, and the traces of use: a 28 mm band of cloth tape wound round the rear of the saddle, four flake-thin paint chips of bare steel on the right flank of down tube and top tube and three scuff burrs on the outer face of the chain case as texture solids.", "Körper für das Merkmal von 7,5 mm: jedes Rohr als Zylinder seines wahren Durchmessers (Steuerrohr 34, Unterrohr 32, Ober- und Sitzrohr 28, Kettenstreben 16, Sitzstreben 14, Gabelscheiden 20, Schaft, Vorbau, Lenker und Sattelstütze 22, Stützradstreben 18 mm), Reifen 47-305 mit gerundeten Schultern, 25-mm-Stahlfelgen, Naben, Achsen und zwanzig 2-mm-Speichen je Rad als schlanke Texturdrähte, der 16-mm-Kettenkasten mit der ausgebrochenen Ecke, 12-mm-Kurbelarme, Blockpedale, der durch vier Querschnitte geformte Sattel auf seiner Klemme, die Stützräder von 120 x 28 mm, die Klingel, der Bremshebel mit Schelle, die Seitenzugzange als Brücke und zwei Arme, der Bremszug als Texturdraht und die Gebrauchsspuren: ein 28 mm breites Gewebeband um das hintere Sattelende, vier hauchdünne Lackabplatzer aus blankem Stahl an der rechten Flanke von Unter- und Oberrohr und drei Schrammengrate auf der Außenseite des Kettenkastens als Texturkörper."),
            T("Thermal: every body solid except spokes and cable names its region (frame, chrome, tyres, plastics, saddle). Structure: tubes, crank arms, pedals, rims and saddle are the members of their bones, hubs, spindle and saddle clamp the joints, a mass marker sits at the centre of mass of every bone; supports are the contacts of the pose.", "Thermik: jeder Körper außer Speichen und Zug nennt seine Region (Rahmen, Chrom, Reifen, Kunststoff, Sattel). Tragwerk: Rohre, Kurbelarme, Pedale, Felgen und Sattel sind die Glieder ihrer Knochen, Naben, Welle und Sattelklemme die Knoten, eine Massenmarke sitzt im Schwerpunkt jedes Knochens; Auflager sind die Kontakte der Pose."),
        ],
        100: [
            T("Body, a new model for the 15 mm feature: the tubes keep their true diameters, the seat stays are 15 mm, the hubs take their axles in, the chain case is plain, the crank arms are 15 mm thick, the saddle is lofted through three sections and sits directly on the longer seat post and keeps its tape band, the bell is a three-section dome, the caliper only its bridge; brake lever, clamp, cable and saddle clamp are left out and ten spokes per wheel stand for twenty.", "Körper, ein neues Modell für das Merkmal von 15 mm: die Rohre behalten ihre wahren Durchmesser, die Sitzstreben sind 15 mm, die Naben nehmen ihre Achsen auf, der Kettenkasten ist glatt, die Kurbelarme sind 15 mm dick, der Sattel ist durch drei Querschnitte geformt und sitzt direkt auf der längeren Sattelstütze und behält sein Gewebeband, die Klingel ist eine Kuppel aus drei Querschnitten, die Zange nur ihre Brücke; Bremshebel, Schelle, Zug und Sattelklemme entfallen und zehn Speichen je Rad stehen für zwanzig."),
            T("Thermal and structure follow the body.", "Thermik und Tragwerk folgen dem Körper."),
        ],
        200: [
            T("Body, a new model for the 30 mm feature: frame tubes 30 to 36 mm, stays, fork blades, steerer, handlebar, seat post and stabiliser struts widened to 30 mm, tyre and rim merged into one wheel ring of 50 mm, hubs 44 and 54 mm, the chain case 30 mm thick, crank arms and pedals as 30 mm bars, the saddle lofted through two sections, the bell a two-section dome; brake and stem extension are left out and six spokes per wheel remain as texture wires.", "Körper, ein neues Modell für das Merkmal von 30 mm: Rahmenrohre 30 bis 36 mm, Streben, Gabelscheiden, Schaft, Lenker, Sattelstütze und Stützradstreben auf 30 mm verbreitert, Reifen und Felge zu einem Radring von 50 mm zusammengefasst, Naben 44 und 54 mm, der Kettenkasten 30 mm dick, Kurbelarme und Pedale als 30-mm-Stäbe, der Sattel durch zwei Querschnitte geformt, die Klingel eine Kuppel aus zwei Querschnitten; Bremse und Vorbauausleger entfallen und sechs Speichen je Rad bleiben als Texturdrähte."),
            T("Thermal and structure follow the generalised body.", "Thermik und Tragwerk folgen dem verallgemeinerten Körper."),
        ],
        500: [
            T("Body, a new model for the 75 mm feature, eleven solids: both wheels as rings 75 mm wide and 75 mm deep (true tyre 47 mm), the frame as one 75 mm plate between head tube, bottom bracket, rear axle and seat, fork, steerer and stem as one inclined 75 mm plate, the handlebar as a straight 75 mm bar of the true 0.50 m width, the saddle with its post as one block, cranks and pedals as one 75 mm cross bar through the bottom bracket, and the stabiliser wheels 75 mm wide on 75 mm struts. The widening stays inside the true envelope except 2 mm at the stabiliser wheels.", "Körper, ein neues Modell für das Merkmal von 75 mm, elf Körper: beide Räder als Ringe von 75 mm Breite und 75 mm Tiefe (wahrer Reifen 47 mm), der Rahmen als eine 75-mm-Platte zwischen Steuerrohr, Tretlager, Hinterachse und Sitz, Gabel, Schaft und Vorbau als eine geneigte 75-mm-Platte, der Lenker als gerader 75-mm-Stab der wahren Breite von 0,50 m, der Sattel mit seiner Stütze als ein Block, Kurbeln und Pedale als ein 75-mm-Querstab durch das Tretlager und die Stützräder 75 mm breit an 75-mm-Streben. Die Verbreiterung bleibt bis auf 2 mm an den Stützrädern innerhalb der wahren Hülle."),
            T("Thermal: the eleven solids name the five regions. Structure: the plates, rings, bar and struts are the members of their bones; the pedal bar also stands for both pedal bones and the saddle block for the seat post. The model is already minimal.", "Thermik: die elf Körper nennen die fünf Regionen. Tragwerk: Platten, Ringe, Stab und Streben sind die Glieder ihrer Knochen; der Pedalstab steht auch für beide Pedalknochen und der Sattelblock für die Sattelstütze. Das Modell ist bereits minimal."),
        ],
    }[scale]


def volumes():
    """🗃️ The volumes of the four authored scales."""
    out = {}
    for scale in (50, 100, 200, 500):
        body, thermal, structure = volume_lists(scale)
        out[str(scale)] = {"status": "authored", "denominator": scale, "body": body, "thermal": thermal, "structure": structure, "decisions": volume_decisions(scale)}
    return out


def symbol():
    """🔣️ A true-extent symbol of the bicycle in all three views."""
    pen = {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35}
    def poly(id, z, pts, tone):
        return {"id": id, "bone": "frame", "role": "body", "z": z, "filled": True, "tone": tone, "kind": "poly", "points": [[rnd(a), rnd(b)] for a, b in pts], "closed": True}
    def wheel(id, z, c):
        return {"id": id, "bone": "frame", "role": "body", "z": z, "filled": True, "tone": 0.15, "kind": "ellipse", "cx": rnd(c[0]), "cy": rnd(c[1]), "rx": RW, "ry": RW}
    top = (SW(0.35, 0.04)[0], dims()[0]["heightM"] - 0.016)
    g = {
        "elevation": [wheel("sym-wheel-r", 1, RA), wheel("sym-wheel-f", 2, FA), poly("sym-frame", 3, [RA, BB, SW(0.03), FA, SW(0.0, 0.03), (top[0] + 0.02, top[1] + 0.016), (top[0] - 0.02, top[1] + 0.016), SW(0.12, -0.02), ST(0.19), (SX + 0.11, SY + 0.05), (SX - 0.11, SY + 0.05), ST(0.17)], 0.45)],
        "front": [poly("sym-wheel", 1, [(-0.0235, 0), (0.0235, 0), (0.0235, 2 * RW), (-0.0235, 2 * RW)], 0.15), poly("sym-stabilisers", 2, [(-0.218, 0), (0.218, 0), (0.218, 2 * STAB_Y), (0.06, RW + 0.01), (-0.06, RW + 0.01), (-0.218, 2 * STAB_Y)], 0.45), poly("sym-handlebar", 3, [(-0.25, top[1] - 0.016), (0.25, top[1] - 0.016), (0.25, top[1] + 0.016), (-0.25, top[1] + 0.016)], 0.8), poly("sym-stem", 4, [(-0.03, 2 * RW), (0.03, 2 * RW), (0.03, top[1] - 0.016), (-0.03, top[1] - 0.016)], 0.45)],
        "plan": [poly("sym-wheels", 1, [(RA[0] - RW, -0.0235), (FA[0] + RW, -0.0235), (FA[0] + RW, 0.0235), (RA[0] - RW, 0.0235)], 0.15), poly("sym-stabilisers", 2, [(RA[0] - STAB_Y, -0.218), (RA[0] + STAB_Y, -0.218), (RA[0] + STAB_Y, 0.218), (RA[0] - STAB_Y, 0.218)], 0.45), poly("sym-handlebar", 3, [(top[0] - 0.016, -0.25), (top[0] + 0.016, -0.25), (top[0] + 0.016, 0.25), (top[0] - 0.016, 0.25)], 0.8), poly("sym-pedals", 4, [(-0.142, -0.145), (0.142, -0.145), (0.142, 0.127), (-0.142, 0.127)], 0.6)],
    }
    return [{"id": "used-kids-bicycle-symbol", "title": T("Children's bicycle with stabilisers, true extent", "Kinderfahrrad mit Stützrädern, wahre Ausdehnung"), "description": T("The 16-inch bicycle as a pictogram in three views: both wheels with frame, saddle and handlebar from the side; wheel, stabilisers and handlebar from ahead; wheels, stabilisers, pedals and handlebar from above.", "Das 16-Zoll-Fahrrad als Piktogramm in drei Ansichten: beide Räder mit Rahmen, Sattel und Lenker von der Seite; Rad, Stützräder und Lenker von vorn; Räder, Stützräder, Pedale und Lenker von oben."), "semantics": "true-extent", "units": "model-m", "denominators": [500, 200], "pens": pen, "hatches": [], "geometry": g, "dimensionalNote": T("Model metres at real size in the frame of the asset (x ahead, lateral positive to the left, y up), stored pose: 1.14 m long, 0.50 m wide at the handlebar, 0.80 m high, wheels of 0.405 m.", "Modellmeter in wahrer Größe im Koordinatensystem des Objekts (x nach vorn, seitlich positiv nach links, y nach oben), Lagerpose: 1,14 m lang, 0,50 m breit am Lenker, 0,80 m hoch, Räder von 0,405 m.")}]


def thermal():
    """🌡️ The thermal model: a depot hall with still air, five passive regions, no emitters."""
    return {
        "environment": {"airTempC": 18, "meanRadiantTempC": 18, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0.2, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions(), "emitters": [],
        "assumptions": [
            T("Painted steel: emissivity 0.9 of an enamel (Incropera Table A.11); the red enamel has faded in about ten summers outdoors, taken as a solar absorptance of 0.62 against about 0.7 when new (authored-estimate).", "Lackierter Stahl: Emissionsgrad 0,9 eines Lacks (Incropera Tabelle A.11); der rote Lack ist in etwa zehn Sommern im Freien verblasst, angesetzt mit einer solaren Absorption von 0,62 gegenüber etwa 0,7 im Neuzustand (Schätzwert)."),
            T("Chromium plating is 0.05 to 0.1 when polished; dulled and rust-speckled after years in a cellar it is taken at 0.2 with a solar absorptance of 0.45 (authored-estimate).", "Verchromung hat poliert 0,05 bis 0,1; matt geworden und mit Rostpunkten nach Jahren im Keller wird sie mit 0,2 und einer solaren Absorption von 0,45 angesetzt (Schätzwert)."),
            T("The bicycle draws no power (passive, 0 W). Ridden, the child warms 55 % of the saddle to 32 degC and 10 % of the plastics (grips and pedals) to 30 degC; carried or pushed, the hands touch 3 % of the chrome and 10 % of the saddle; 1 % of the tyres rests on a floor of 16 degC.", "Das Fahrrad nimmt keine Leistung auf (passiv, 0 W). Gefahren erwärmt das Kind 55 % des Sattels auf 32 degC und 10 % der Kunststoffteile (Griffe und Pedale) auf 30 degC; getragen oder geschoben berühren die Hände 3 % des Chroms und 10 % des Sattels; 1 % der Reifen liegt auf einem Boden von 16 degC."),
            T("Reference case: an unheated depot hall at 18 degC with still air and no sun.", "Referenzfall: eine unbeheizte Lagerhalle mit 18 degC, ruhiger Luft und ohne Sonne."),
        ],
    }


def structure():
    """🏗️ The structural model: supports come from the pose, four wheel contacts or two carrying hands."""
    return {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
        T("Supports follow the pose: standing, pushed and ridden the bicycle rests on the two tyre patches and on both stabiliser wheels, which are set to touch the floor together with the rear wheel; carried, its 9.95 kg hang on two pins, one hand around the stem and one under the rear of the saddle.", "Die Auflager folgen der Pose: stehend, geschoben und gefahren ruht das Fahrrad auf den zwei Reifenaufstandsflächen und auf beiden Stützrädern, die so eingestellt sind, dass sie mit dem Hinterrad zugleich den Boden berühren; getragen hängen seine 9,95 kg an zwei Gelenken, einer Hand um den Vorbau und einer unter dem hinteren Sattelende."),
        T("Members: welded steel tubes E235 after EN 10305-3 with 1.5 mm wall (down tube 32 mm, steerer 25.4 x 2 mm, seat post 22 mm, stabiliser struts 18 mm), crank arms 12 x 22 mm, steel rims; the rear wheel and the stabiliser wheels lie on one line across the bicycle, so their shares of the rear load are statically indeterminate and follow the equal springs of the solver.", "Glieder: geschweißte Stahlrohre E235 nach EN 10305-3 mit 1,5 mm Wand (Unterrohr 32 mm, Schaft 25,4 x 2 mm, Sattelstütze 22 mm, Stützradstreben 18 mm), Kurbelarme 12 x 22 mm, Stahlfelgen; Hinterrad und Stützräder liegen auf einer Linie quer zum Fahrrad, ihre Anteile an der Hinterradlast sind daher statisch unbestimmt und folgen den gleichen Federn des Lösers."),
        T("The riding child of 20 kg (WHO reference median at about 5.5 years) puts 60 % on the saddle, 12.5 % on each pedal and 7.5 % on each grip; EN ISO 8098 sets the test loads for children's bicycles, which are several times these service loads and are not modelled.", "Das fahrende Kind von 20 kg (WHO-Referenzmedian mit etwa 5,5 Jahren) gibt 60 % auf den Sattel, je 12,5 % auf die Pedale und je 7,5 % auf die Griffe; EN ISO 8098 legt die Prüflasten für Kinderfahrräder fest, die ein Mehrfaches dieser Gebrauchslasten betragen und nicht modelliert sind."),
    ]}


def dims():
    """📏️ The real envelope of the rest pose from the 1:50 parts and the total mass."""
    boxes = [q.box for q in PARTS[50] if q.box is not None]
    lo = [min(b[2 * i] for b in boxes) for i in range(3)]
    hi = [max(b[2 * i + 1] for b in boxes) for i in range(3)]
    return {"heightM": rnd(hi[1]), "widthM": rnd(hi[0] - lo[0]), "depthM": rnd(hi[2] - lo[2]), "massKg": rnd(sum(kg for kg, _ in MASS.values()))}, lo, hi


TAGS = [("used", None), ("household", None), ("second-hand", None), ("children", None), ("hallway", None), ("cellar", None), ("bicycle", None), ("cycling", None), ("wheels", None), ("steel", None), ("play", None), ("stabilisers", T("stabilisers", "Stützräder")), ("16-inch", T("16 inch", "16 Zoll")), ("coaster-brake", T("coaster brake", "Rücktrittbremse"))]


def tags():
    """🏷️ The tags with the titles of the registry of this ticket, new ids with their own handwritten titles."""
    with open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8") as f:
        known = json.load(f)
    return [{"id": id, "title": title or known[id]} for id, title in TAGS]


def asset():
    """🏺️ The whole asset document."""
    d, lo, hi = dims()
    a = {
        "id": "used-kids-bicycle",
        "category": "objects",
        "title": T("Used Children's Bicycle", "Gebrauchtes Kinderfahrrad"),
        "summary": T("A second-hand 16-inch children's bicycle with a low steel frame in faded red, a coaster brake hub, a front side-pull brake, a high riser handlebar with bell and two stabiliser wheels: the chain case is scuffed and has a corner broken out, the lost left grip was replaced by a thicker grey one and the chrome is speckled with rust; stored standing on its stabilisers at the reuse depot, carried by one person, pushed by an adult and ridden by a child.", "Ein gebrauchtes 16-Zoll-Kinderfahrrad mit tiefem Stahlrahmen in verblasstem Rot, Rücktrittnabe, Seitenzugbremse vorn, hohem Bügellenker mit Klingel und zwei Stützrädern: der Kettenkasten ist verschrammt und hat eine ausgebrochene Ecke, der verlorene linke Griff wurde durch einen dickeren grauen ersetzt und das Chrom trägt Rostpunkte; gelagert auf seinen Stützrädern stehend im Gebrauchtwarenlager, von einer Person getragen, von einem Erwachsenen geschoben und von einem Kind gefahren."),
        "tags": tags(),
        "provenance": with_source_statement({"author": "Semio staffage content (completion of the used household objects collection)", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": T(
            f"Children's bicycle of the common 16-inch type with stabilisers (no brand): tyres 47-305 of 0.405 m, wheelbase 0.73 m, {d['widthM']:.2f} m long, handlebar 0.50 m wide with the grips at 0.76 m, {d['heightM']:.2f} m high at the bell, saddle top at 0.53 m when pushed down, cranks 100 mm, bottom bracket 0.215 m high, head angle 69 and seat angle 71 degrees, stabiliser wheels of 120 mm at a track of 0.41 m. Mass {d['massKg']:.2f} kg from catalogue-typical component masses. Traces of use: faded and chipped enamel, rust-speckled chrome, a scuffed chain case with a broken-out corner, a replaced left grip, worn tyres and a taped saddle.",
            f"Kinderfahrrad des verbreiteten 16-Zoll-Typs mit Stützrädern (keine Marke): Reifen 47-305 mit 0,405 m, Radstand 0,73 m, {d['widthM']:.2f} m lang, Lenker 0,50 m breit mit den Griffen auf 0,76 m, {d['heightM']:.2f} m hoch an der Klingel, Satteloberkante 0,53 m in tiefster Stellung, Kurbeln 100 mm, Tretlagerhöhe 0,215 m, Lenkwinkel 69 und Sitzwinkel 71 Grad, Stützräder von 120 mm bei 0,41 m Spur. Masse {d['massKg']:.2f} kg aus katalogtypischen Bauteilmassen. Gebrauchsspuren: verblasster und abgeplatzter Lack, Chrom mit Rostpunkten, ein verschrammter Kettenkasten mit ausgebrochener Ecke, ein ersetzter linker Griff, abgefahrene Reifen und ein geklebter Sattel.")}),
        "dimensions": d,
        "materials": materials(),
        "rig": rig(),
        "anchors": anchors(),
        "representations": {str(s): representation(s) for s in (50, 100, 200, 500)},
        "symbols": symbol(),
        "poses": poses(),
        "clips": clips(),
        "thermal": thermal(),
        "structure": structure(),
        "volumes": volumes(),
        "presentation": {"defaultPose": "stored", "defaultClip": "carry", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": a}, lo, hi


if __name__ == "__main__":
    doc, lo, hi = asset()
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
    print("[DEBUG] dims", doc["asset"]["dimensions"], "lo", [round(v, 4) for v in lo], "hi", [round(v, 4) for v in hi])
    for s in (50, 100, 200, 500):
        sums = {}
        for q in PARTS[s]:
            if q.solid["kind"] != "none" and "texture" not in q.flags:
                sums[REGION[q.material]] = sums.get(REGION[q.material], 0.0) + q.area
        print("[DEBUG] scale", s, "solids", len([q for q in PARTS[s] if q.solid["kind"] != "none"]), "prism surfaces", {k: round(v, 3) for k, v in sums.items()})
