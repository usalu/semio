"""🎧️ Authors `used-turntable-dj-setup` from nothing: every hand-chosen number of the rig, the four scale models, the 2D drawings, thermal, structure, poses and clips, written to `🔣️.json` next to this file.

Run: `python3 author-used-turntable-dj-setup.py` (regenerates the whole document).

@see ../../brief.md — the binding brief of this ticket
@see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts — typed twin of the contract
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
TAGS_FILE = os.path.join(HERE, "..", "..", "tags.json")
AREAS_FILE = os.path.join(HERE, "author-areas.json")
SCALES = [50, 100, 200, 500]
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
GRAVITY = 9.80665


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r5(x):
    """🔢️ A number rounded to 10 micrometres."""
    return round(x, 5) + 0.0


CL, CD = 1.29, 0.46
XH, ZF, ZB = CL / 2, -CD / 2, CD / 2
WALL, FOOT, RIM = 0.010, 0.008, 0.133
BOARD = FOOT + WALL
DECK_Y = BOARD + 0.010
BAY = 0.175
DIV_Z = 0.14
CHANNEL_Z = 0.135
LID_H = 0.115
LID_MARK_Z = 3.135
ZL = ZB + 0.10 + CD / 2
ZS = -ZL / 2
DECK_W, DECK_D = 0.453, 0.353
ZDF = -0.2165
ZDR = ZDF + DECK_D
DECK_X = {"l": -0.6315, "r": 0.1785}
PLAT = (0.186, 0.186)
PLAT_R = 0.166
PIV = (0.386, 0.287)
MIX_HW, MZF, MZB = 0.16, -0.2165, 0.1535
MIX_TOP = DECK_Y + 0.104
KX = [-0.095, -0.035, 0.025]
KZ = [0.03, -0.005, -0.04, -0.075]
FADER_Z = [-0.118, -0.142, -0.126]
PH_X, PH_Z, CUP_R = 0.075, 0.105, 0.043
LA = 0.48
TH0, TH1 = 6.0, 50.0
BAR_R, CAP_R, SLEEVE_R, BAR_HL = 0.0125, 0.017, 0.016, 0.18
ARM_W = 0.0175
PIV0 = LID_H + CAP_R + LA * math.sin(math.radians(TH0))
PIV1 = CAP_R + LA * math.sin(math.radians(TH1))
STAND_TOP1 = PIV1 + LA * math.sin(math.radians(TH1)) + SLEEVE_R
CASE_UP = STAND_TOP1 - FOOT
STAND_DY, STAND_BACK = PIV1 - PIV0, 0.5
LIFT = 0.25
ARM_PLAY = {"l": -31.0, "r": -27.0}
MASS = {"case": 9.5, "lid": 6.5, "deck": 9.8, "platter": 2.0, "arm": 0.2, "mixer": 6.0, "phones": 0.3, "stand": 0.6, "x": 2.1}
CLOSED_KG = MASS["case"] + MASS["lid"] + 2 * (MASS["deck"] + MASS["platter"] + MASS["arm"]) + MASS["mixer"] + MASS["phones"]
OPEN_KG = CLOSED_KG - MASS["lid"]
DECK_W_EL, MIXER_W_EL = 12, 30

FRAME = {"floor": (0.0, 0.0, 0.0, 0.0), "case": (-XH, 0.0, 0.0, 0.0), "mixer": (-MIX_HW, DECK_Y, 0.0, 0.0), "phones": (-0.12, MIX_TOP, PH_Z, 0.0),
         "lid": (-XH, 0.0, ZL, 0.0), "stand": (0.0, PIV0, ZL, 0.0), "x-a": (0.0, PIV0, ZL - ARM_W, TH0), "x-b": (0.0, PIV0, ZL + ARM_W, 180.0 - TH0)}
for _s in ("l", "r"):
    FRAME[f"deck-{_s}"] = (DECK_X[_s], DECK_Y, 0.0, 0.0)
    FRAME[f"platter-{_s}"] = (DECK_X[_s] + PLAT[0], RIM, ZDF + PLAT[1], 90.0)
    FRAME[f"arm-{_s}"] = (DECK_X[_s] + PIV[0], RIM, ZDF + PIV[1], 90.0)
PARENT = {"case": "floor", "mixer": "case", "phones": "case", "lid": "floor", "stand": "floor", "x-a": "stand", "x-b": "stand",
          "deck-l": "case", "deck-r": "case", "platter-l": "deck-l", "platter-r": "deck-r", "arm-l": "deck-l", "arm-r": "deck-r"}


def bones():
    """🦴️ The rig: the floor, the coffin base with decks, platters, tonearms, mixer and headphones, the loose lid and the X stand with its two arms."""
    def rel(b):
        o, p = FRAME[b], FRAME[PARENT[b]]
        return {"x": r5(o[0] - p[0]), "y": r5(o[1] - p[1]), "z": r5(o[2] - p[2] + (ZS if PARENT[b] == "floor" else 0.0)), "angleDeg": o[3] - p[3]}

    def mass(kg, cx, cy, ref, dist="point"):
        return {"kg": kg, "comX": cx, "comY": cy, "distribution": dist, "source": "authored-estimate", "reference": ref}

    out = [
        {"id": "floor", "parent": None, "title": T("Floor of the depot", "Boden des Depots"), "x": 0.0, "y": 0.0, "angleDeg": 0, "lengthM": 0.0, "joint": {"type": "fixed"}},
        {"id": "case", "parent": "floor", "title": T("Base of the coffin case, lifted by its end handles", "Unterteil des Coffin-Cases, an den Stirngriffen gehoben"), **rel("case"), "lengthM": CL,
         "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0.0, "maxM": 1.0}, "mass": mass(MASS["case"], XH, 0.06, "flight-case-catalogue")},
    ]
    for s, en, de in (("l", "left", "links"), ("r", "right", "rechts")):
        out += [
            {"id": f"deck-{s}", "parent": "case", "title": T(f"Cabinet of the {en} direct-drive turntable", f"Gehäuse des Plattenspielers {de}"), **rel(f"deck-{s}"), "lengthM": DECK_W, "joint": {"type": "fixed"},
             "mass": mass(MASS["deck"], 0.23, 0.06, "dj-turntable-catalogue")},
            {"id": f"platter-{s}", "parent": f"deck-{s}", "title": T(f"Platter of the {en} turntable on its spindle", f"Plattenteller {de} auf seiner Achse"), **rel(f"platter-{s}"), "lengthM": 0.031,
             "joint": {"type": "revolute", "continuousTwist": True}, "mass": mass(MASS["platter"], 0.008, 0.0, "dj-turntable-catalogue")},
            {"id": f"arm-{s}", "parent": f"deck-{s}", "title": T(f"Tonearm of the {en} turntable on its vertical pivot", f"Tonarm {de} auf seinem senkrechten Lager"), **rel(f"arm-{s}"), "lengthM": 0.066,
             "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -48, "twistMaxDeg": 4}, "mass": mass(MASS["arm"], 0.055, 0.0, "dj-turntable-catalogue")},
        ]
    out += [
        {"id": "mixer", "parent": "case", "title": T("Three-channel DJ mixer in the middle bay", "Dreikanal-DJ-Mischpult im mittleren Fach"), **rel("mixer"), "lengthM": 2 * MIX_HW, "joint": {"type": "fixed"},
         "mass": mass(MASS["mixer"], MIX_HW, 0.05, "dj-mixer-catalogue")},
        {"id": "phones", "parent": "case", "title": T("Headphones lying on the back of the mixer", "Kopfhörer, hinten auf dem Mischpult liegend"), **rel("phones"), "lengthM": 0.24,
         "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0.0, "maxM": 0.9}, "mass": mass(MASS["phones"], 0.12, 0.02, "headphone-catalogue")},
        {"id": "lid", "parent": "floor", "title": T("Loose lid of the coffin case", "Loser Deckel des Coffin-Cases"), **rel("lid"), "lengthM": CL,
         "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0.0, "maxM": 1.2, "swayMinM": -0.6, "swayMaxM": 0.0}, "mass": mass(MASS["lid"], XH, 0.08, "flight-case-catalogue")},
        {"id": "stand", "parent": "floor", "title": T("Pivot of the X stand with its locking disc", "Drehpunkt des X-Ständers mit Rastscheibe"), **rel("stand"), "lengthM": 0.05,
         "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 0.6, "swayMinM": -0.6, "swayMaxM": 0.6}, "mass": mass(MASS["stand"], 0.0, 0.0, "keyboard-stand-catalogue")},
        {"id": "x-a", "parent": "stand", "title": T("Arm of the X stand that rises ahead, with its two cross bars", "Arm des X-Ständers, der nach vorn steigt, mit seinen zwei Querrohren"), **rel("x-a"), "lengthM": LA,
         "joint": {"type": "revolute", "minDeg": -2, "maxDeg": 60}, "mass": mass(MASS["x"], 0.0, 0.0, "keyboard-stand-catalogue")},
        {"id": "x-b", "parent": "stand", "title": T("Arm of the X stand that rises backwards, with its two cross bars", "Arm des X-Ständers, der nach hinten steigt, mit seinen zwei Querrohren"), **rel("x-b"), "lengthM": LA,
         "joint": {"type": "revolute", "minDeg": -60, "maxDeg": 2}, "mass": mass(MASS["x"], 0.0, 0.0, "keyboard-stand-catalogue")},
    ]
    return out


RIG = bones()


def _cs(bone):
    a = math.radians(FRAME[bone][3])
    return math.cos(a), math.sin(a)


def loc(bone, p):
    """🏠️ A world rest point in the frame of a bone (u along the bone, v its normal, w lateral)."""
    o = FRAME[bone]
    c, s = _cs(bone)
    dx, dy = p[0] - o[0], p[1] - o[1]
    return [r5(dx * c + dy * s), r5(-dx * s + dy * c), r5(p[2] - o[2])]


def locv(bone, v):
    """🧭️ A world vector in the frame of a bone."""
    c, s = _cs(bone)
    return [r5(v[0] * c + v[1] * s), r5(-v[0] * s + v[1] * c), r5(v[2])]


def world(bone, q):
    """🌍️ A bone-local point in the world of the rest pose."""
    o = FRAME[bone]
    c, s = _cs(bone)
    return (o[0] + q[0] * c - q[1] * s, o[1] + q[0] * s + q[1] * c, o[2] + q[2])


def upright(bone):
    """⬆️ Whether a bone points straight up."""
    return FRAME[bone][3] == 90.0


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
    """📦️ A world-aligned box between two corners on a level or upright bone."""
    size = (x1 - x0, y1 - y0, z1 - z0)
    s = base(sid, bone, "box", material, role, tone, extra)
    s["size"] = [r5(size[1]), r5(size[0]), r5(size[2])] if upright(bone) else [r5(c) for c in size]
    if r > 0:
        s["cornerRadius"] = r
    s["transform"] = {"translation": loc(bone, ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2))}
    return s, [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]


def lbox(sid, bone, material, role, tone, u0, u1, v0, v1, w0, w1, **extra):
    """📏️ A box along the axes of its own bone, for the inclined arms of the stand."""
    s = base(sid, bone, "box", material, role, tone, extra)
    s["size"] = [r5(u1 - u0), r5(v1 - v0), r5(w1 - w0)]
    s["transform"] = {"translation": [r5((u0 + u1) / 2), r5((v0 + v1) / 2), r5((w0 + w1) / 2)]}
    return s, [world(bone, (u, v, w)) for u in (u0, u1) for v in (v0, v1) for w in (w0, w1)]


def turned(sid, bone, material, role, tone, p0, p1, profile, **extra):
    """⚙️ A turned part: the [axial, radial] profile about the axis from the world point `p0` towards `p1`; a number is a plain cylinder of that radius."""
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
        for j in range(32):
            t = 2 * math.pi * j / 32
            pts.append(tuple(c[i] + rad * (math.cos(t) * e1[i] + math.sin(t) * e2[i]) for i in range(3)))
    return s, pts


def ball(sid, bone, material, role, tone, c, rad, **extra):
    """🔮️ A sphere about a world point."""
    s = base(sid, bone, "ellipsoid", material, role, tone, extra)
    s["radii"] = [rad, rad, rad]
    s["transform"] = {"translation": loc(bone, c)}
    pts = []
    for i in range(-6, 7):
        la = math.pi * i / 12
        for j in range(24):
            lo = 2 * math.pi * j / 24
            pts.append((c[0] + rad * math.cos(la) * math.cos(lo), c[1] + rad * math.sin(la), c[2] + rad * math.cos(la) * math.sin(lo)))
    return s, pts


def cord(sid, bone, material, role, tone, p0, p1, r, **extra):
    """〰️ A cable run: the capsule between two world points."""
    s = base(sid, bone, "capsule", material, role, tone, extra)
    s["p0"], s["p1"], s["r0"], s["r1"] = loc(bone, p0), loc(bone, p1), r, r
    pts = []
    for c in (p0, p1):
        pts += ball("", "floor", "", "", 0, c, r)[1]
    return s, pts


def prism_y(sid, bone, material, role, tone, plan, y0, y1, hole=None, **extra):
    """🏛️ An upright prism on a level bone: the plan polygon (x, z) pushed from the height `y0` to `y1`."""
    o = FRAME[bone]
    s = base(sid, bone, "extrude", material, role, tone, extra)
    s["plane"] = "zx"
    s["profile"] = [[r5(a), r5(b)] for a, b in ccw([(z - o[2], x - o[0]) for x, z in plan])]
    if hole:
        s["holes"] = [[[r5(a), r5(b)] for a, b in reversed(ccw([(z - o[2], x - o[0]) for x, z in hole]))]]
    s["from"], s["to"] = r5(y0 - o[1]), r5(y1 - o[1])
    return s, [(x, y, z) for x, z in plan for y in (y0, y1)]


def prism_x(sid, bone, material, role, tone, side, x0, x1, **extra):
    """🧇️ A prism along x on a level bone: the side polygon (z, y) pushed from `x0` to `x1`."""
    o = FRAME[bone]
    s = base(sid, bone, "extrude", material, role, tone, extra)
    s["plane"] = "yz"
    s["profile"] = [[r5(a), r5(b)] for a, b in ccw([(y - o[1], z - o[2]) for z, y in side])]
    s["from"], s["to"] = r5(x0 - o[0]), r5(x1 - o[0])
    return s, [(x, y, z) for z, y in side for x in (x0, x1)]


def rect(x0, x1, z0, z1):
    """⬛️ A plan rectangle."""
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def P(made, region, views="efp", along=None, hatch=None, struct=None, role2d=None, tone2d=None, custom=None, solid2d=None):
    """🧩️ One part: its body solid, the world sample points of every copy, its thermal region, the views it is drawn in and its structural labels. `along` = (count, world step) repeats it by translation; `solid2d` draws it as a placed solid (`w` a prism across the paper, `rev` a turned part about its bone)."""
    solid, pts = made
    copies = [pts]
    if along:
        count, step = along
        solid["repeat"] = {"count": count, "translation": locv(solid["bone"], step)}
        copies = [[(p[0] + step[0] * k, p[1] + step[1] * k, p[2] + step[2] * k) for p in pts] for k in range(count)]
    return {"solid": solid, "copies": copies, "region": region, "views": views, "hatch": hatch or {}, "struct": struct or [], "role2d": role2d, "tone2d": tone2d, "custom": custom or {}, "solid2d": solid2d}


def arc_band(cx, cz, a0, b0, a1, b1, n):
    """🌈️ The plan of a half ring opening towards -z: outer half axes (a0, b0), inner (a1, b1)."""
    outer = [(cx + a0 * math.cos(math.pi * i / n), cz + b0 * math.sin(math.pi * i / n)) for i in range(n + 1)]
    inner = [(cx + a1 * math.cos(math.pi * i / n), cz + b1 * math.sin(math.pi * i / n)) for i in range(n, -1, -1)]
    return outer + inner


def case_parts(s):
    """⚰️ The base of the coffin case at scale 1:s: tray, dividers, foam, fittings and the leads in the cable channel."""
    b = "case"
    parts = []
    lam, alu, zinc = "case-laminate", "alu-profile", "zinc-steel"
    y0 = FOOT if s == 50 else 0.0
    grow = 0.008 if s == 500 else 0.0
    wall = WALL if s < 500 else 0.02
    outer = rect(-XH - grow, XH + grow, ZF - grow, ZB + grow)
    inner = rect(-XH + wall, XH - wall, ZF + wall, ZB - wall)
    parts.append(P(prism_y("case-walls", b, lam, "body", 0.12, outer, y0, RIM, hole=inner), "case", struct=[("case", "member")] if s == 500 else []))
    lead_y = {50: DECK_Y, 100: DECK_Y, 200: 0.03, 500: 0.075}[s] + 0.004
    for name, k in (("l", -1), ("r", 1)):
        parts.append(P(cord(f"case-lead-{name}", b, "cable-pvc", "body", 0.1, (k * (0.46 if s <= 100 else 0.44), lead_y, 0.185), (k * (0.04 if s <= 100 else 0.03), lead_y, 0.195 if s <= 100 else 0.185), 0.004, slender=True), "cables"))
    if s == 500:
        parts.append(P(box("case-channel-floor", b, lam, "body", 0.12, -XH + wall, XH - wall, y0, 0.075, CHANNEL_Z, ZB - wall), "case"))
        return parts
    parts.append(P(box("case-floor", b, lam, "body", 0.12, -XH + wall, XH - wall, y0, y0 + (WALL if s == 50 else BOARD if s == 100 else 0.03), ZF + wall, ZB - wall), "case"))
    if s <= 100:
        for name, k in (("l", -1), ("r", 1)):
            x0, x1 = sorted((k * (BAY - (WALL if s == 50 else 0.015)), k * BAY))
            parts.append(P(box(f"case-divider-{name}", b, lam, "body", 0.14, x0, x1, BOARD, RIM - 0.008, ZF + WALL, DIV_Z), "case"))
    if s <= 100:
        for name, x0, x1 in (("l", -XH + WALL, -BAY), ("m", -BAY + (WALL if s == 50 else 0.015), BAY - (WALL if s == 50 else 0.015)), ("r", BAY, XH - WALL)):
            parts.append(P(box(f"case-pad-{name}", b, "case-foam", "body", 0.45, x0, x1, BOARD, DECK_Y, ZF + WALL, ZB - WALL, **({} if s == 50 else {"sheet": True})), "foam", hatch={"plan": "foam"}, struct=[("case", "member")]))
    if s == 50:
        parts.append(P(prism_y("case-rim", b, alu, "detail", 0.72, rect(-XH - 0.002, XH + 0.002, ZF - 0.002, ZB + 0.002), RIM - 0.012, RIM, hole=rect(-XH + 0.012, XH - 0.012, ZF + 0.012, ZB - 0.012)), "case"))
        for name, cx in (("l", -XH + 0.012), ("r", XH - 0.012)):
            parts.append(P(ball(f"case-corner-{name}", b, zinc, "detail", 0.6, (cx, 0.02, ZF + 0.012), 0.02), "case", along=(2, (0.0, 0.0, CD - 0.024))))
        for name, k in (("l", -1), ("r", 1)):
            x0, x1 = sorted((k * XH, k * (XH + 0.008)))
            parts.append(P(box(f"case-handle-{name}", b, zinc, "detail", 0.3, x0, x1, 0.022, 0.122, -0.075, 0.075), "case"))
        for name, z0, z1 in (("front", ZF - 0.008, ZF), ("rear", ZB, ZB + 0.008)):
            parts.append(P(box(f"case-latch-{name}", b, zinc, "detail", 0.55, -0.45, -0.35, RIM - 0.055, RIM - 0.003, z0, z1), "case", along=(2, (0.8, 0.0, 0.0))))
    return parts


def deck_parts(s, side):
    """💿️ One direct-drive turntable at scale 1:s: cabinet, platter with slipmat, tonearm on its pivot and the controls."""
    d, pl, ar = f"deck-{side}", f"platter-{side}", f"arm-{side}"
    x0 = DECK_X[side]
    X, Z = (lambda dx: x0 + dx), (lambda dz: ZDF + dz)
    cx, cz, ax, az = X(PLAT[0]), Z(PLAT[1]), X(PIV[0]), Z(PIV[1])
    top = RIM
    parts = []
    if s == 50:
        for name, dz in (("front", 0.045), ("rear", 0.308)):
            parts.append(P(turned(f"{d}-feet-{name}", d, "rubber", "detail", 0.08, (X(0.045), DECK_Y, Z(dz)), (X(0.045), DECK_Y + 0.022, Z(dz)), 0.03), "decks", along=(2, (0.363, 0.0, 0.0)), struct=[(d, "member")]))
        parts.append(P(box(f"{d}-base", d, "deck-rubber", "body", 0.1, X(0), X(DECK_W), DECK_Y + 0.022, DECK_Y + 0.067, Z(0), Z(DECK_D)), "decks", struct=[(d, "member")]))
        parts.append(P(box(f"{d}-cabinet", d, "deck-alu", "body", 0.6, X(0), X(DECK_W), DECK_Y + 0.067, top, Z(0), Z(DECK_D)), "decks", struct=[(d, "member")]))
        platter = [(0, 0), (0, PLAT_R), (0.005, PLAT_R), (0.013, 0.1615), (0.016, 0.1615), (0.016, 0)]
        parts.append(P(turned(f"{pl}-disc", pl, "platter-alu", "body", 0.7, (cx, top, cz), (cx, top + 0.016, cz), platter), "platters", solid2d="rev", struct=[(pl, "member")]))
        parts.append(P(turned(f"{pl}-mat", pl, "felt", "body", 0.1, (cx, top + 0.016, cz), (cx, top + 0.019, cz), 0.148, sheet=True), "slipmats", solid2d="rev"))
        parts.append(P(turned(f"{pl}-spindle", pl, "platter-alu", "detail", 0.8, (cx, top + 0.016, cz), (cx, top + 0.031, cz), 0.004), "platters", solid2d="rev"))
        parts.append(P(turned(f"{d}-arm-base", d, "deck-alu", "detail", 0.5, (ax, top, az), (ax, top + 0.008, az), 0.036), "tonearms", struct=[(d, "member")]))
        parts.append(P(turned(f"{d}-arm-tower", d, "tonearm-alu", "detail", 0.4, (ax, top + 0.008, az), (ax, top + 0.044, az), [(0, 0), (0, 0.022), (0.030, 0.022), (0.036, 0.016), (0.036, 0)]), "tonearms", struct=[(d, "member")]))
        parts.append(P(turned(f"{d}-arm-rest", d, "tonearm-alu", "detail", 0.3, (ax, top, az - 0.10), (ax, top + 0.05, az - 0.10), 0.005), "tonearms"))
        parts.append(P(turned(f"{ar}-housing", ar, "tonearm-alu", "detail", 0.75, (ax, top + 0.044, az), (ax, top + 0.066, az), 0.012), "tonearms", solid2d="rev", struct=[(ar, "member")]))
        parts.append(P(turned(f"{ar}-tube", ar, "tonearm-alu", "body", 0.8, (ax, top + 0.055, az + 0.075), (ax, top + 0.055, az - 0.215), 0.005, slender=True), "tonearms", solid2d="w", struct=[(ar, "member")]))
        parts.append(P(turned(f"{ar}-counterweight", ar, "tonearm-alu", "detail", 0.35, (ax, top + 0.055, az + 0.03), (ax, top + 0.055, az + 0.07), 0.0155), "tonearms", solid2d="w"))
        parts.append(P(box(f"{ar}-headshell", ar, "tonearm-alu", "detail", 0.25, ax - 0.009, ax + 0.009, top + 0.049, top + 0.058, az - 0.26, az - 0.205), "tonearms", solid2d="w"))
        parts.append(P(box(f"{ar}-cartridge", ar, "knob-plastic", "detail", 0.15, ax - 0.008, ax + 0.008, top + 0.024, top + 0.049, az - 0.252, az - 0.23), "tonearms", solid2d="w"))
        parts.append(P(turned(f"{d}-dial", d, "deck-alu", "detail", 0.75, (X(0.038), top, Z(0.062)), (X(0.038), top + 0.016, Z(0.062)), [(0, 0), (0, 0.02), (0.012, 0.02), (0.016, 0.017), (0.016, 0)]), "decks"))
        parts.append(P(turned(f"{d}-target-light", d, "deck-alu", "detail", 0.75, (X(0.365), top, Z(0.035)), (X(0.365), top + 0.03, Z(0.035)), 0.008), "decks"))
        pz = 0.10 if side == "l" else 0.136
        parts.append(P(box(f"{d}-pitch-cap", d, "knob-plastic", "detail", 0.12, X(0.413), X(0.435), top, top + 0.010, Z(pz), Z(pz + 0.012)), "decks"))
        if side == "l":
            parts.append(P(turned(f"{d}-adapter", d, "platter-alu", "detail", 0.78, (X(0.036), top, Z(0.318)), (X(0.036), top + 0.008, Z(0.318)), 0.019), "decks"))
        return parts
    y0 = DECK_Y if s == 100 else 0.03 if s == 200 else 0.0
    fill = 0.0035 if s == 500 else 0.0
    parts.append(P(box(f"{d}-cabinet", d, "deck-alu", "body", 0.6, X(0) - fill, X(DECK_W) + fill, y0, top, ZF + 0.02 if s == 500 else Z(0), CHANNEL_Z if s == 500 else Z(DECK_D)), "decks", struct=[(d, "member")]))
    h = {100: 0.016, 200: 0.019, 500: 0.03}[s]
    parts.append(P(turned(f"{pl}-disc", pl, "platter-alu", "body", 0.7, (cx, top, cz), (cx, top + h, cz), PLAT_R), "platters", solid2d="rev", struct=[(pl, "member")]))
    parts.append(P(turned(f"{pl}-mat", pl, "felt", "body", 0.1, (cx, top + h, cz), (cx, top + h + 0.003, cz), {100: 0.148, 200: 0.15, 500: 0.155}[s], sheet=True), "slipmats", solid2d="rev"))
    tower_r = {100: 0.022, 200: 0.024, 500: 0.0375}[s]
    parts.append(P(turned(f"{d}-arm-tower", d, "tonearm-alu", "detail", 0.4, (ax, top, az), (ax, top + 0.05, az), tower_r), "tonearms", struct=[(d, "member")]))
    reach = {100: 0.215, 200: 0.21, 500: 0.20}[s]
    parts.append(P(turned(f"{ar}-tube", ar, "tonearm-alu", "body", 0.8, (ax, top + 0.055, az + 0.075), (ax, top + 0.055, az - reach), 0.005, slender=True), "tonearms", solid2d="w", struct=[(ar, "member")]))
    if s == 500:
        return parts
    parts.append(P(turned(f"{ar}-counterweight", ar, "tonearm-alu", "detail", 0.35, (ax, top + 0.055, az + 0.03), (ax, top + 0.055, az + (0.07 if s == 100 else 0.075)), 0.0155), "tonearms", solid2d="w"))
    parts.append(P(box(f"{ar}-headshell", ar, "tonearm-alu", "detail", 0.25, ax - 0.01, ax + 0.01, top + (0.027 if s == 100 else 0.025), top + 0.06, az - 0.26, az - 0.205), "tonearms", solid2d="w"))
    if s == 100:
        parts.append(P(turned(f"{d}-dial", d, "deck-alu", "detail", 0.75, (X(0.038), top, Z(0.062)), (X(0.038), top + 0.016, Z(0.062)), 0.02), "decks"))
    return parts


def mixer_parts(s):
    """🎚️ The three-channel DJ mixer at scale 1:s: chassis, faceplate, rotary controls, faders and the replaced crossfader knob."""
    m = "mixer"
    top = MIX_TOP
    parts = []
    y0 = {50: DECK_Y, 100: DECK_Y, 200: 0.03, 500: 0.0}[s]
    fill = BAY - MIX_HW if s == 500 else 0.0
    parts.append(P(box("mixer-chassis", m, "mixer-steel", "body", 0.16, -MIX_HW - fill, MIX_HW + fill, y0, top - (0.002 if s < 500 else 0.0), ZF + 0.02 if s == 500 else MZF, CHANNEL_Z if s == 500 else MZB), "mixer", struct=[(m, "member")]))
    if s == 500:
        return parts
    inset = {50: 0.0, 100: 0.004, 200: 0.008}[s]
    parts.append(P(box("mixer-faceplate", m, "mixer-steel", "body", 0.22, -MIX_HW + inset, MIX_HW - inset, top - 0.002, top, MZF + inset, MZB - inset, sheet=True), "mixer", struct=[(m, "member")]))
    if s == 200:
        return parts
    if s == 50:
        knob = [(0, 0), (0, 0.008), (0.003, 0.008), (0.004, 0.007), (0.015, 0.0065), (0.015, 0)]
        for j, z in enumerate(KZ):
            parts.append(P(turned(f"mixer-knobs-row-{j + 1}", m, "knob-plastic", "detail", 0.7 if j else 0.82, (KX[0], top, z), (KX[0], top + 0.015, z), knob), "mixer", along=(2 if j == 2 else 3, (0.06, 0.0, 0.0))))
        parts.append(P(turned("mixer-master-knobs", m, "knob-plastic", "detail", 0.85, (0.11, top, KZ[0]), (0.11, top + 0.016, KZ[0]), [(0, 0), (0, 0.009), (0.004, 0.009), (0.005, 0.008), (0.016, 0.0075), (0.016, 0)]), "mixer", along=(3, (0.0, 0.0, -0.035))))
        for i, z in enumerate(FADER_Z):
            parts.append(P(box(f"mixer-fader-{i + 1}", m, "knob-plastic", "detail", 0.75, KX[i] - 0.007, KX[i] + 0.007, top, top + 0.012, z - 0.011, z + 0.011), "mixer"))
        parts.append(P(turned("mixer-crossfader-knob", m, "knob-plastic", "detail", 0.92, (0.012, top, -0.19), (0.012, top + 0.016, -0.19), [(0, 0), (0, 0.009), (0.016, 0.0075), (0.016, 0)]), "mixer"))
        return parts
    for j, z in enumerate(KZ):
        parts.append(P(box(f"mixer-knob-bar-{j + 1}", m, "knob-plastic", "detail", 0.7 if j else 0.82, KX[0] - 0.008, KX[1 if j == 2 else 2] + 0.01, top, top + 0.022, z - 0.01, z + 0.01), "mixer", views="p", role2d="detail"))
    parts.append(P(box("mixer-master-bar", m, "knob-plastic", "detail", 0.85, 0.10, 0.12, top, top + 0.022, KZ[2] - 0.01, KZ[0] + 0.01), "mixer", views="p", role2d="detail"))
    return parts


def phones_parts(s):
    """🎧️ The closed headphones lying flat on the back of the mixer at scale 1:s."""
    h = "phones"
    y = MIX_TOP
    parts = []
    if s == 500:
        parts.append(P(box("phones-block", h, "phones-plastic", "body", 0.2, -0.118, 0.118, y, y + 0.04, PH_Z - CUP_R, PH_Z + CUP_R), "phones", struct=[(h, "member")]))
        return parts
    if s == 50:
        parts.append(P(turned("phones-pads", h, "leatherette", "detail", 0.1, (-PH_X, y, PH_Z), (-PH_X, y + 0.018, PH_Z), [(0, 0), (0, 0.038), (0.004, CUP_R), (0.014, CUP_R), (0.018, 0.039), (0.018, 0)]), "phones", along=(2, (2 * PH_X, 0.0, 0.0)), struct=[(h, "member")]))
        parts.append(P(turned("phones-shells", h, "phones-plastic", "body", 0.24, (-PH_X, y + 0.018, PH_Z), (-PH_X, y + 0.04, PH_Z), [(0, 0), (0, 0.041), (0.012, 0.041), (0.022, 0.03), (0.022, 0)]), "phones", along=(2, (2 * PH_X, 0.0, 0.0)), struct=[(h, "member")]))
    else:
        parts.append(P(turned("phones-shells", h, "phones-plastic", "body", 0.24, (-PH_X, y, PH_Z), (-PH_X, y + 0.04, PH_Z), CUP_R if s == 100 else 0.045), "phones", along=(2, (2 * PH_X, 0.0, 0.0)), struct=[(h, "member")]))
    thick = {50: 0.008, 100: 0.015, 200: 0.02}[s]
    band = arc_band(0.0, PH_Z, 0.083, 0.112, 0.083 - thick, 0.112 - thick, {50: 14, 100: 10, 200: 6}[s])
    parts.append(P(prism_y("phones-band", h, "leatherette", "body", 0.18, band, y + (0.016 if s == 50 else 0.012), y + (0.041 if s == 50 else 0.042), ), "phones", struct=[(h, "member")],
                   custom={"plan": {"kind": "poly", "points": [[r5(a), r5(c)] for a, c in band], "closed": True}}))
    if s <= 100:
        parts.append(P(cord("phones-lead", h, "cable-pvc", "body", 0.1, (-0.118, y + 0.0025, PH_Z), (-0.148, y + 0.0025, -0.19), 0.0025, slender=True), "cables"))
    return parts


def lid_parts(s):
    """🧰️ The loose lid of the coffin at scale 1:s, standing on its rim behind the base."""
    b = "lid"
    lam, alu, zinc = "case-laminate", "alu-profile", "zinc-steel"
    parts = []
    grow = 0.008 if s == 500 else 0.0
    wall = WALL if s < 500 else 0.02
    zf, zb = ZL - CD / 2, ZL + CD / 2
    top = LID_H
    board = {50: WALL, 100: 0.015, 200: 0.03, 500: 0.075}[s]
    parts.append(P(prism_y("lid-walls", b, lam, "body", 0.12, rect(-XH - grow, XH + grow, zf - grow, zb + grow), 0.0, top - board, hole=rect(-XH + wall, XH - wall, zf + wall, zb - wall)), "case"))
    parts.append(P(box("lid-top", b, lam, "body", 0.14, -XH - grow, XH + grow, top - board, top, zf - grow, zb + grow), "case", struct=[("lid", "member")] if s == 500 else []))
    parts.append(P(box("lid-lining", b, "case-foam", "body", 0.45, -XH + wall, XH - wall, top - board - 0.02, top - board, zf + wall, zb - wall, **({"sheet": True} if s >= 200 else {})), "foam"))
    if s == 50:
        parts.append(P(prism_y("lid-rim", b, alu, "detail", 0.72, rect(-XH - 0.002, XH + 0.002, zf - 0.002, zb + 0.002), 0.0, 0.012, hole=rect(-XH + 0.012, XH - 0.012, zf + 0.012, zb - 0.012)), "case"))
        for name, cx in (("l", -XH + 0.012), ("r", XH - 0.012)):
            parts.append(P(ball(f"lid-corner-{name}", b, zinc, "detail", 0.6, (cx, top - 0.012, zf + 0.012), 0.02), "case", along=(2, (0.0, 0.0, CD - 0.024))))
        for name, z0, z1 in (("front", zf - 0.008, zf), ("rear", zb, zb + 0.008)):
            parts.append(P(box(f"lid-latch-{name}", b, zinc, "detail", 0.55, -0.45, -0.35, 0.003, 0.05, z0, z1), "case", along=(2, (0.8, 0.0, 0.0))))
        parts.append(P(box("lid-tape", b, "gaffer-tape", "texture", 0.6, 0.30, 0.52, top, top + 0.0015, zf + 0.05, zf + 0.098, texture=True), "case", views=""))
    return parts


def stand_parts(s):
    """❌️ The X stand at scale 1:s, folded to its lowest notch on the lid: two square-tube arms with their cross bars, axle, locking disc and pull knob."""
    st = "stand"
    steel = "stand-steel"
    parts = []
    slim = s >= 200
    pale, hub = (0.5, 0.32) if slim else (None, None)
    if s <= 100:
        parts.append(P(turned("stand-axle", st, steel, "detail", 0.3, (0.0, PIV0, ZL - 0.045), (0.0, PIV0, ZL + 0.045), 0.006 if s == 50 else 0.0075), "stand", solid2d="w", struct=[(st, "member")]))
        parts.append(P(turned("stand-disc", st, steel, "detail", 0.2, (0.0, PIV0, ZL + 0.03), (0.0, PIV0, ZL + (0.042 if s == 50 else 0.045)), 0.05), "stand", solid2d="w", struct=[(st, "joint")]))
    else:
        parts.append(P(turned("stand-hub", st, steel, "detail", 0.2, (0.0, PIV0, ZL - 0.045), (0.0, PIV0, ZL + 0.045), 0.03 if s == 200 else 0.0375), "stand", solid2d="w", tone2d=hub, struct=[(st, "member")]))
    if s == 50:
        parts.append(P(turned("stand-knob", st, "knob-plastic", "detail", 0.12, (0.0, PIV0, ZL - 0.055), (0.0, PIV0, ZL - 0.03), [(0, 0), (0, 0.014), (0.015, 0.014), (0.025, 0.009), (0.025, 0)]), "stand", solid2d="w"))
    for arm in ("x-a", "x-b"):
        half = 0.0125
        parts.append(P(lbox(f"{arm}-tube", arm, steel, "body", 0.14, -LA, LA, -half, half, -half, half, **({"slender": True} if slim else {})), "stand", solid2d="w", tone2d=pale, struct=[(arm, "member")]))
        for end, u, r in (("foot", -LA, BAR_R if s == 50 else CAP_R), ("rest", LA, BAR_R if s == 50 else SLEEVE_R)):
            c = world(arm, (u, 0.0, 0.0))
            parts.append(P(turned(f"{arm}-bar-{end}", arm, steel, "body", 0.14, (c[0], c[1], ZL - BAR_HL), (c[0], c[1], ZL + BAR_HL), r), "stand", solid2d="w", tone2d=pale, struct=[(arm, "member")]))
            if s == 50 and end == "foot":
                parts.append(P(turned(f"{arm}-caps", arm, "rubber", "detail", 0.08, (c[0], c[1], ZL - BAR_HL - 0.005), (c[0], c[1], ZL - BAR_HL + 0.03), CAP_R), "stand", solid2d="w", along=(2, (0.0, 0.0, 2 * BAR_HL - 0.025)), struct=[(arm, "member")]))
            if s == 50 and end == "rest":
                parts.append(P(turned(f"{arm}-sleeves", arm, "rubber", "detail", 0.08, (c[0], c[1], ZL - 0.16), (c[0], c[1], ZL - 0.06), SLEEVE_R), "stand", solid2d="w", along=(2, (0.0, 0.0, 0.22))))
    return parts


PARTS = {}


def all_parts(s):
    """🗃️ Every part of the asset at scale 1:s."""
    if s not in PARTS:
        parts = case_parts(s)
        for side in ("l", "r"):
            parts += deck_parts(s, side)
        parts += mixer_parts(s) + phones_parts(s) + lid_parts(s) + stand_parts(s)
        PARTS[s] = parts
    return PARTS[s]


VIEW_SCORE = {"elevation": lambda pts: -min(p[2] for p in pts), "front": lambda pts: max(p[0] for p in pts), "plan": lambda pts: max(p[1] for p in pts)}


def shapes_of_part(part, scale, counters):
    """✏️ The filled outline of every copy of one part in the side elevation, the front elevation and the plan; a placed solid is the same shape in all three."""
    s = part["solid"]
    bone = s["bone"]
    out = {"elevation": [], "front": [], "plan": []}
    role = part["role2d"] or ("detail" if s["role"] == "detail" and scale == 50 else "body")
    tone = part["tone2d"] if part["tone2d"] is not None else s["tone"]
    for view, key in (("elevation", "e"), ("front", "f"), ("plan", "p")):
        if key not in part["views"]:
            continue
        for index, pts in enumerate(part["copies"]):
            sid = s["id"] if len(part["copies"]) == 1 else f"{s['id']}-{index + 1}"
            counters[view] += 1
            depth = round(3.0 + VIEW_SCORE[view](pts) * (2.0 if view != "plan" else 1.0) + counters[view] * 1e-4, 4)
            shape = {"id": sid, "bone": bone, "role": role, "z": depth, "filled": True, "tone": tone, "material": s["material"], "region": part["region"]}
            if part["hatch"].get(view):
                shape["hatch"] = part["hatch"][view]
            if part["solid2d"] == "w":
                local = [loc(bone, p) for p in pts]
                shape.update({"kind": "poly", "points": [list(p) for p in hull([(q[0], q[1]) for q in local])], "closed": True,
                              "solid": {"kind": "extruded", "sweep": "w", "z0": r5(min(p[2] for p in pts)), "z1": r5(max(p[2] for p in pts))}})
            elif part["solid2d"] == "rev":
                a0 = s["origin"][0]
                shape.update({"kind": "poly", "points": [[r5(a0 + a), r5(-rad)] for a, rad in s["profile"]], "closed": True,
                              "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}})
            elif part["custom"].get(view):
                shape.update(part["custom"][view])
            elif view == "elevation":
                shape.update({"kind": "poly", "points": [list(p) for p in hull([tuple(loc(bone, p)[:2]) for p in pts])], "closed": True})
            elif view == "front":
                shape.update({"kind": "poly", "points": [[r5(p[0]), r5(p[1])] for p in hull([(p[2], p[1]) for p in pts])], "closed": True})
            else:
                shape.update({"kind": "poly", "points": [[r5(p[0]), r5(p[1])] for p in hull([(p[0], p[2]) for p in pts])], "closed": True})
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


def circle(cx, cy, r, n=20, a0=0.0, a1=2 * math.pi):
    """⭕️ Points on a circle or an arc of it."""
    full = abs(a1 - a0 - 2 * math.pi) < 1e-9
    return [(cx + r * math.cos(a0 + (a1 - a0) * i / (n if full else n - 1)), cy + r * math.sin(a0 + (a1 - a0) * i / (n if full else n - 1))) for i in range(n)]


def quad(x0, x1, y0, y1):
    """▭️ The four corners of a rectangle."""
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def detail_strokes(scale):
    """🖊️ The line work each view gets by hand: edge bands, latches and handles of the case, strobe rims, controls and fader slots, and the traces of use (scuffs, scratches, sticker ghosts, tape, the empty adapter seat, the bare shaft of the lost knob)."""
    out = {"elevation": [], "front": [], "plan": []}
    e, f, p = out["elevation"], out["front"], out["plan"]
    if scale == 500:
        return out
    lam, alu, zinc = "case-laminate", "alu-profile", "zinc-steel"
    E = lambda pts: [tuple(loc("case", (x, y, 0.0))[:2]) for x, y in pts]
    zf, zb = ZL - CD / 2, ZL + CD / 2
    if scale == 200:
        e.append(stroke("case-band-low", "case", "detail", 8.0, E([(-XH, 0.03), (XH, 0.03)]), "case", alu, tone=0.6))
        f.append(stroke("case-end-band", "case", "detail", 8.0, [(ZF, 0.03), (ZB, 0.03)], "case", alu, tone=0.6))
        f.append(stroke("lid-end-band", "lid", "detail", 8.01, [(zf, 0.03), (zb, 0.03)], "case", alu, tone=0.6))
        p.append(stroke("lid-band", "lid", "detail", 8.0, quad(-XH + 0.03, XH - 0.03, zf + 0.03, zb - 0.03), "case", alu, tone=0.6, closed=True))
        return out
    y0 = FOOT if scale == 50 else 0.0
    e.append(stroke("case-band-low", "case", "detail", 8.0, E([(-XH, y0 + 0.025), (XH, y0 + 0.025)]), "case", alu, tone=0.65))
    e.append(stroke("case-band-high", "case", "detail", 8.01, E([(-XH, RIM - 0.025), (XH, RIM - 0.025)]), "case", alu, tone=0.65))
    for i, x in enumerate((-XH + 0.025, XH - 0.025)):
        e.append(stroke(f"case-band-end-{i + 1}", "case", "detail", 8.02 + i * 0.001, E([(x, y0 + 0.025), (x, RIM - 0.025)]), "case", alu, tone=0.65))
        f.append(stroke(f"case-end-band-{i + 1}", "case", "detail", 8.0 + i * 0.001, [(ZF + 0.025 if i == 0 else ZB - 0.025, y0), (ZF + 0.025 if i == 0 else ZB - 0.025, RIM)], "case", alu, tone=0.65))
        f.append(stroke(f"lid-end-band-{i + 1}", "lid", "detail", 8.01 + i * 0.001, [(zf + 0.025 if i == 0 else zb - 0.025, 0.0), (zf + 0.025 if i == 0 else zb - 0.025, LID_H)], "case", alu, tone=0.65))
    f.append(stroke("case-end-band-low", "case", "detail", 8.02, [(ZF, y0 + 0.025), (ZB, y0 + 0.025)], "case", alu, tone=0.65))
    f.append(stroke("lid-end-band-high", "lid", "detail", 8.03, [(zf, LID_H - 0.025), (zb, LID_H - 0.025)], "case", alu, tone=0.65))
    f.append(stroke("case-handle-recess", "case", "detail", 9.0, quad(-0.06, 0.06, 0.036, 0.108), "case", zinc, tone=0.05, closed=True, filled=True))
    f.append(stroke("case-handle-bar", "case", "detail", 9.01, [(-0.052, 0.06), (0.052, 0.06)], "case", zinc, tone=0.7, pen=0.25 if scale == 50 else 0.18))
    p.append(stroke("lid-band", "lid", "detail", 8.0, quad(-XH + 0.025, XH - 0.025, zf + 0.025, zb - 0.025), "case", alu, tone=0.65, closed=True))
    p.append(stroke("lid-tape", "lid", "texture", 8.1, quad(0.30, 0.52, zf + 0.05, zf + 0.098), "case", "gaffer-tape", tone=0.6, closed=True, filled=True))
    p.append(stroke("lid-sticker-ghost-1", "lid", "texture", 8.11, quad(-0.50, -0.32, zf + 0.25, zf + 0.37), "case", "gaffer-tape", tone=0.3, closed=True))
    for side in ("l", "r"):
        d, pl = f"deck-{side}", f"platter-{side}"
        x0 = DECK_X[side]
        cx, cz = x0 + PLAT[0], ZDF + PLAT[1]
        p.append(stroke(f"{pl}-strobe-ring", pl, "texture", 8.2, circle(cx, cz, 0.1615, 40), "platters", "platter-alu", tone=0.35, closed=True))
        p.append(stroke(f"{d}-pitch-slot", d, "texture", 8.21, [(x0 + 0.424, ZDF + 0.06), (x0 + 0.424, ZDF + 0.17)], "decks", "deck-alu", tone=0.05))
        p.append(stroke(f"{d}-start-stop", d, "detail", 8.22, quad(x0 + 0.012, x0 + 0.058, ZDF + 0.008, ZDF + 0.04), "decks", "deck-alu", tone=0.8, closed=True))
    for i, x in enumerate(KX):
        p.append(stroke(f"mixer-fader-slot-{i + 1}", "mixer", "texture", 8.3 + i * 0.001, [(x, -0.155), (x, -0.105)], "mixer", "mixer-steel", tone=0.02))
    p.append(stroke("mixer-crossfader-slot", "mixer", "texture", 8.31, [(-0.0225, -0.19), (0.0225, -0.19)], "mixer", "mixer-steel", tone=0.02))
    if scale == 50:
        p.append(stroke("mixer-label-tape", "mixer", "texture", 8.32, quad(-0.125, 0.055, -0.098, -0.086), "mixer", "gaffer-tape", tone=0.9, closed=True, filled=True))
    if scale == 100:
        for i, x in enumerate((-0.4, 0.4)):
            e.append(stroke(f"case-latch-{i + 1}", "case", "detail", 8.1 + i * 0.001, E(quad(x - 0.05, x + 0.05, RIM - 0.055, RIM - 0.003)), "case", zinc, tone=0.55, closed=True))
        return out
    for i, x in enumerate((-0.4, 0.4)):
        wing = [(x - 0.03, RIM - 0.029), (x - 0.012, RIM - 0.016), (x + 0.012, RIM - 0.016), (x + 0.03, RIM - 0.029), (x + 0.012, RIM - 0.042), (x - 0.012, RIM - 0.042)]
        e.append(stroke(f"case-latch-wing-{i + 1}", "case", "detail", 9.0 + i * 0.001, E(wing), "case", zinc, tone=0.8, closed=True, filled=True))
        e.append(stroke(f"case-latch-hub-{i + 1}", "case", "texture", 9.01 + i * 0.001, E(circle(x, RIM - 0.029, 0.006, 10)), "case", zinc, tone=0.2, closed=True))
    for i, (cx_, cy_) in enumerate([(-XH + 0.012, 0.014), (XH - 0.012, 0.014)]):
        e.append(stroke(f"case-corner-scuff-{i + 1}", "case", "texture", 9.1 + i * 0.001, E(circle(cx_, cy_, 0.008, 8)), "case", zinc, tone=0.85, closed=True, filled=True))
    for i, (xa, ya, xb, yb, xc, yc) in enumerate([(-0.58, 0.05, -0.50, 0.062, -0.44, 0.058), (0.08, 0.04, 0.16, 0.07, 0.19, 0.066), (0.47, 0.085, 0.55, 0.078, 0.60, 0.09), (-0.22, 0.036, -0.16, 0.044, -0.05, 0.04)]):
        e.append(stroke(f"case-scratch-{i + 1}", "case", "texture", 9.2 + i * 0.001, E([(xa, ya), (xb, yb), (xc, yc)]), "case", lam, tone=0.6))
    e.append(stroke("case-sticker-ghost", "case", "texture", 9.3, E(quad(-0.30, -0.17, 0.045, 0.1)), "case", "gaffer-tape", tone=0.4, closed=True))
    e.append(stroke("case-inventory-label", "case", "texture", 9.31, E(quad(0.22, 0.30, 0.05, 0.085)), "case", "gaffer-tape", tone=0.88, closed=True, filled=True))
    e.append(stroke("case-rim-dent", "case", "texture", 9.32, E([(0.555, RIM), (0.565, RIM - 0.006), (0.578, RIM - 0.007), (0.59, RIM)]), "case", alu, tone=0.15, closed=True, filled=True))
    e.append(stroke("case-edge-scuff", "case", "texture", 9.33, E([(-0.62, FOOT), (-0.52, FOOT), (-0.55, FOOT + 0.012), (-0.60, FOOT + 0.016)]), "case", lam, tone=0.5, closed=True, filled=True))
    for side in ("l", "r"):
        d, pl = f"deck-{side}", f"platter-{side}"
        x0 = DECK_X[side]
        cx, cz = x0 + PLAT[0], ZDF + PLAT[1]
        for i in range(11):
            a = math.radians(-75 + 15 * i)
            u = 0.0015 + 0.0035 * (i % 2)
            xx = cx + PLAT_R * math.sin(a) * 0.985
            e.append(stroke(f"{pl}-strobe-{i + 1}", pl, "texture", 9.4 + i * 0.001, [tuple(loc(pl, (xx, RIM + u, 0.0))[:2]), tuple(loc(pl, (xx, RIM + u + 0.006, 0.0))[:2])], "platters", "platter-alu", tone=0.2))
        p.append(stroke(f"{pl}-mat-ring", pl, "texture", 9.0, circle(cx, cz, 0.05, 20), "slipmats", "felt", tone=0.45, closed=True))
        for i, (rad, a0, a1) in enumerate([(0.075, 0.3, 2.2), (0.105, 3.4, 5.3), (0.13, 1.2, 2.6), (0.118, 5.6, 6.9)]):
            p.append(stroke(f"{pl}-mat-wear-{i + 1}", pl, "texture", 9.01 + i * 0.001, circle(cx, cz, rad, 12, a0 if side == "l" else a0 + 1.3, a1 if side == "l" else a1 + 1.3), "slipmats", "felt", tone=0.5))
        p.append(stroke(f"{pl}-rim-polish", pl, "texture", 9.02, circle(cx, cz, 0.164, 14, 3.5 if side == "l" else 4.2, 4.9 if side == "l" else 5.4), "platters", "platter-alu", tone=0.95, pen=0.18))
        p.append(stroke(f"{d}-speed-33", d, "detail", 9.1, quad(x0 + 0.066, x0 + 0.086, ZDF + 0.01, ZDF + 0.024), "decks", "deck-alu", tone=0.8, closed=True))
        p.append(stroke(f"{d}-speed-45", d, "detail", 9.11, quad(x0 + 0.092, x0 + 0.112, ZDF + 0.01, ZDF + 0.024), "decks", "deck-alu", tone=0.8, closed=True))
        p.append(stroke(f"{d}-pitch-plate", d, "texture", 9.12, quad(x0 + 0.405, x0 + 0.443, ZDF + 0.05, ZDF + 0.18), "decks", "deck-alu", tone=0.3, closed=True))
        p.append(stroke(f"{d}-pitch-zero", d, "texture", 9.13, [(x0 + 0.409, ZDF + 0.115), (x0 + 0.439, ZDF + 0.115)], "decks", "deck-alu", tone=0.9))
        p.append(stroke(f"{d}-cue-lever", d, "detail", 9.14, quad(x0 + 0.423, x0 + 0.441, ZDF + 0.215, ZDF + 0.235), "tonearms", "tonearm-alu", tone=0.35, closed=True, filled=True))
        for i, dx in enumerate((0.075, 0.345)):
            p.append(stroke(f"{d}-hinge-socket-{i + 1}", d, "texture", 9.15 + i * 0.001, quad(x0 + dx, x0 + dx + 0.03, ZDF + 0.338, ZDF + 0.35), "decks", "deck-alu", tone=0.05, closed=True, filled=True))
        p.append(stroke(f"{d}-start-wear", d, "texture", 9.16, quad(x0 + 0.022, x0 + 0.048, ZDF + 0.015, ZDF + 0.033), "decks", "deck-alu", tone=0.95, closed=True, filled=True))
        if side == "r":
            p.append(stroke(f"{d}-adapter-seat", d, "texture", 9.17, circle(x0 + 0.036, ZDF + 0.318, 0.019, 16), "decks", "deck-alu", tone=0.15, closed=True, filled=True))
            p.append(stroke(f"{d}-cabinet-scratch", d, "texture", 9.18, [(x0 + 0.37, ZDF + 0.3), (x0 + 0.40, ZDF + 0.335), (x0 + 0.44, ZDF + 0.342)], "decks", "deck-alu", tone=0.2))
    for j, z in enumerate(KZ):
        for i, x in enumerate(KX):
            if j == 2 and i == 2:
                p.append(stroke("mixer-bare-shaft", "mixer", "texture", 9.3, circle(x, z, 0.003, 8), "mixer", "mixer-steel", tone=0.85, closed=True, filled=True))
                continue
            ang = math.radians(225 - 41 * ((i * 3 + j * 5) % 7))
            p.append(stroke(f"mixer-pointer-{j + 1}-{i + 1}", "mixer", "texture", 9.31 + (j * 3 + i) * 0.0001, [(x, z), (x + 0.007 * math.cos(ang), z + 0.007 * math.sin(ang))], "mixer", "knob-plastic", tone=0.05))
    for i, x in enumerate((0.064, 0.074)):
        p.append(stroke(f"mixer-meter-{i + 1}", "mixer", "texture", 9.4 + i * 0.001, [(x, -0.07), (x, 0.03)], "mixer", "mixer-steel", tone=0.75, pen=0.18))
    p.append(stroke("mixer-plate-wear", "mixer", "texture", 9.41, [(-0.05, -0.172), (0.0, -0.165), (0.05, -0.172), (0.055, -0.205), (0.0, -0.212), (-0.055, -0.205)], "mixer", "mixer-steel", tone=0.5, closed=True))
    p.append(stroke("lid-sticker-ghost-2", "lid", "texture", 9.5, circle(-0.15, zf + 0.14, 0.05, 20), "case", "gaffer-tape", tone=0.3, closed=True))
    p.append(stroke("lid-sticker-rest", "lid", "texture", 9.51, [(0.02, zf + 0.30), (0.13, zf + 0.31), (0.12, zf + 0.37), (0.06, zf + 0.385), (0.03, zf + 0.35)], "case", "gaffer-tape", tone=0.8, closed=True, filled=True))
    for i, (xa, za, xb, zb_, xc, zc) in enumerate([(-0.6, 0.06, -0.45, 0.10, -0.36, 0.09), (0.18, 0.18, 0.3, 0.22, 0.42, 0.20), (-0.1, 0.38, 0.0, 0.41, 0.16, 0.405), (0.5, 0.30, 0.56, 0.36, 0.6, 0.40)]):
        p.append(stroke(f"lid-scratch-{i + 1}", "lid", "texture", 9.6 + i * 0.001, [(xa, zf + za), (xb, zf + zb_), (xc, zf + zc)], "case", lam, tone=0.6))
    f.append(stroke("case-end-scuff", "case", "texture", 9.2, [(ZF + 0.03, FOOT), (ZF + 0.12, FOOT), (ZF + 0.09, FOOT + 0.014), (ZF + 0.05, FOOT + 0.01)], "case", lam, tone=0.5, closed=True, filled=True))
    f.append(stroke("case-end-scratch", "case", "texture", 9.21, [(0.09, 0.03), (0.15, 0.05), (0.2, 0.046)], "case", lam, tone=0.6))
    f.append(stroke("lid-end-label", "lid", "texture", 9.22, quad(zf + 0.14, zf + 0.25, 0.04, 0.08), "case", "gaffer-tape", tone=0.88, closed=True, filled=True))
    for i, (cz_, cy_) in enumerate([(ZF + 0.012, 0.014), (ZB - 0.012, 0.014)]):
        f.append(stroke(f"case-end-corner-scuff-{i + 1}", "case", "texture", 9.23 + i * 0.001, circle(cz_, cy_, 0.008, 8), "case", zinc, tone=0.85, closed=True, filled=True))
    return out


HATCHES = {50: [{"id": "foam", "title": T("Foam lining", "Schaumstoffpolster"), "pattern": "dots", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1}], 100: [], 200: [], 500: []}
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.13, "glazing": 0.13, "ground": 0.35},
        100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.13, "ground": 0.35},
        200: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": 0.13, "ground": 0.25},
        500: {"body": 0.2, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def geometry_of(scale):
    """🗺️ The three views of one scale: the outline of every part and the hand-drawn line work; the marks on the lid lie under the stand that rests on it; the lateral span of every swept part is a rest position of the asset in all three views, so a twisted tonearm swings about its own pivot."""
    counters = {"elevation": 0, "front": 0, "plan": 0}
    views = {"elevation": [], "front": [], "plan": []}
    for part in all_parts(scale):
        if scale > 50 and part["hatch"]:
            part = {**part, "hatch": {}}
        shapes = shapes_of_part(part, scale, counters)
        for v in views:
            views[v].extend(shapes[v])
    details = detail_strokes(scale)
    for mark in details["plan"]:
        if mark["bone"] == "lid":
            mark["z"] = r5(LID_MARK_Z + (mark["z"] - 8.0) * 0.005)
    for v in views:
        views[v].extend(details[v])
    for v, axis in (("elevation", None), ("front", 0), ("plan", 1)):
        for shape in views[v]:
            solid = shape.get("solid")
            if solid is None:
                for point in shape["points"] if axis is not None else []:
                    point[axis] = r5(point[axis] + ZS)
            elif solid["kind"] == "extruded":
                solid["z0"], solid["z1"] = r5(solid["z0"] + ZS), r5(solid["z1"] + ZS)
    return views


def body_solids(scale):
    """🧱️ The body list of one scale."""
    return [p["solid"] for p in all_parts(scale)]


def thermal_solids(scale):
    """🌡️ The thermal list of one scale: every body surface by reference with its region."""
    return [{"id": "th-" + p["solid"]["id"], "of": p["solid"]["id"], "region": p["region"]} for p in all_parts(scale)]


def structure_solids(scale):
    """🏗️ The structure list of one scale: the trays of base and lid as folded-plate members, cabinet and chassis shells, platters, tonearm tubes, the tubes of the stand, its pivot as a joint, the supports and the masses."""
    out = []
    for p in all_parts(scale):
        for member, kind in p["struct"]:
            out.append({"id": "st-" + p["solid"]["id"], "of": p["solid"]["id"], "member": member, "part": kind})
    feature = FEATURE[scale]
    t = {50: WALL, 100: BOARD, 200: 0.03, 500: 0.02}[scale]
    y0 = FOOT if scale == 50 else 0.0
    if scale < 500:
        tray = [(ZF, y0), (ZB, y0), (ZB, RIM), (ZB - t, RIM), (ZB - t, y0 + t), (ZF + t, y0 + t), (ZF + t, RIM), (ZF, RIM)]
        s, _ = prism_x("st-case-tray", "case", "case-laminate", "body", 0.12, tray, -XH, XH)
        s.update({"member": "case", "part": "member"})
        out.append(s)
        zf, zb = ZL - CD / 2, ZL + CD / 2
        hood = [(zf, 0.0), (zf + t, 0.0), (zf + t, LID_H - t), (zb - t, LID_H - t), (zb - t, 0.0), (zb, 0.0), (zb, LID_H), (zf, LID_H)]
        s, _ = prism_x("st-lid-hood", "lid", "case-laminate", "body", 0.12, hood, -XH, XH)
        s.update({"member": "lid", "part": "member"})
        out.append(s)
    if scale >= 200:
        s, _ = turned("joint-stand", "stand", "stand-steel", "detail", 0.2, (0.0, PIV0, ZL - max(0.02, feature / 2)), (0.0, PIV0, ZL + max(0.02, feature / 2)), max(0.04, feature / 2))
        s.update({"member": "stand", "part": "joint"})
        out.append(s)
    r = {50: 0.02, 100: 0.025, 200: 0.03, 500: 0.04}[scale]
    marks = [("case", (0.0, 0.06, 0.0)), ("deck-l", (DECK_X["l"] + 0.23, 0.09, -0.04)), ("deck-r", (DECK_X["r"] + 0.23, 0.09, -0.04)), ("mixer", (0.0, 0.08, -0.03)), ("lid", (0.0, 0.08, ZL)), ("stand", (0.0, PIV0, ZL))]
    for bone, c in marks if scale < 500 else marks[:5]:
        s, _ = ball(f"mass-{bone}", bone, "case-laminate", "detail", 0.15, c, r) if scale < 500 else box(f"mass-{bone}", bone, "case-laminate", "detail", 0.15, c[0] - r, c[0] + r, c[1] - r, c[1] + r, c[2] - r, c[2] + r)
        s.update({"member": bone, "part": "mass"})
        out.append(s)
    return out


MATERIALS = [
    ("case-laminate", "Birch plywood 9 mm under black phenolic laminate, scuffed grey at the edges", "Birkensperrholz 9 mm unter schwarzem Phenolharzlaminat, an den Kanten grau gescheuert", 0.90, 0.9, 700, 0.15, 1600, "literature", "iso-10456-2007"),
    ("alu-profile", "Anodised aluminium edge extrusions, dulled and nicked", "Eloxierte Aluminium-Kantenprofile, matt und angeschlagen", 0.77, 0.4, 2700, 160, 900, "literature", "incropera-2018"),
    ("zinc-steel", "Zinc-plated steel fittings: ball corners, butterfly latches, recessed handles, dulled", "Verzinkte Stahlbeschläge: Kugelecken, Butterfly-Verschlüsse, Einbaugriffe, matt angelaufen", 0.28, 0.55, 7850, 50, 480, "literature", "incropera-2018"),
    ("case-foam", "Polyurethane foam lining, grey, compressed where the feet stood", "Polyurethan-Schaumstoffpolster, grau, unter den Füßen zusammengedrückt", 0.90, 0.8, 30, 0.04, 1400, "literature", "iso-10456-2007"),
    ("deck-alu", "Die-cast aluminium cabinet under silver paint, worn bare around the start button", "Aluminium-Druckgussgehäuse unter Silberlack, um die Starttaste blank gegriffen", 0.85, 0.5, 2700, 160, 900, "literature", "incropera-2018"),
    ("deck-rubber", "Heavy rubber compound base of the turntable", "Schwere Gummimasse des Plattenspielerbodens", 0.93, 0.9, 1900, 0.3, 1300, "authored-estimate", "dj-turntable-catalogue"),
    ("platter-alu", "Die-cast aluminium platter, strobe rim polished by the hands that braked it", "Aluminium-Druckgussteller, Stroboskoprand von bremsenden Händen blank poliert", 0.15, 0.3, 2700, 160, 900, "literature", "incropera-2018"),
    ("felt", "Black felt slipmat, fluffed and printed pattern worn off", "Schwarze Filz-Slipmat, aufgeraut, Aufdruck abgerieben", 0.90, 0.9, 300, 0.05, 1300, "authored-estimate", "iso-10456-2007"),
    ("tonearm-alu", "Aluminium tonearm tube with chromed fittings, tarnished", "Aluminium-Tonarmrohr mit verchromten Teilen, angelaufen", 0.20, 0.3, 2700, 160, 900, "literature", "incropera-2018"),
    ("mixer-steel", "Painted steel chassis and faceplate, lettering rubbed off around the crossfader", "Lackiertes Stahlchassis mit Frontplatte, Beschriftung um den Crossfader abgerieben", 0.88, 0.85, 7850, 50, 480, "literature", "incropera-2018"),
    ("knob-plastic", "ABS knobs, fader caps and cartridge bodies", "ABS-Knöpfe, Faderkappen und Systemgehäuse", 0.92, 0.6, 1050, 0.17, 1400, "authored-estimate", "iso-10456-2007"),
    ("phones-plastic", "ABS ear cups of the headphones, scratched", "ABS-Hörmuscheln des Kopfhörers, zerkratzt", 0.92, 0.85, 1050, 0.17, 1400, "authored-estimate", "iso-10456-2007"),
    ("leatherette", "Cracked PVC leatherette over foam: ear pads and headband", "Rissiges PVC-Kunstleder über Schaum: Ohrpolster und Kopfbügel", 0.92, 0.9, 400, 0.08, 1500, "authored-estimate", "iso-10456-2007"),
    ("cable-pvc", "PVC-jacketed signal and mains leads", "PVC-ummantelte Signal- und Netzleitungen", 0.92, 0.9, 1400, 0.2, 1400, "authored-estimate", "iso-10456-2007"),
    ("stand-steel", "Square steel tube 25 x 25 x 1.5 mm, black powder coat chipped at the notches", "Stahl-Vierkantrohr 25 x 25 x 1,5 mm, schwarze Pulverbeschichtung an den Rasten abgeplatzt", 0.88, 0.9, 7850, 50, 480, "literature", "incropera-2018"),
    ("rubber", "Rubber feet, end caps and sleeves", "Gummifüße, Endkappen und Auflagehülsen", 0.92, 0.9, 1100, 0.15, 1800, "authored-estimate", "iso-10456-2007"),
    ("gaffer-tape", "Remains of cloth tape, sticker paper and labels", "Reste von Gewebeband, Aufkleberpapier und Etiketten", 0.90, 0.5, 900, 0.2, 1400, "authored-estimate", "iso-10456-2007"),
]


def materials():
    """🧱️ The material table with sources."""
    return [{"id": m[0], "title": T(m[1], m[2]), "emissivity": m[3], "solarAbsorptivity": m[4], "densityKgM3": m[5], "conductivityWmK": m[6], "specificHeatJKgK": m[7], "source": m[8], "reference": m[9]} for m in MATERIALS]


AREAS = {"case": 5.6, "foam": 1.2, "decks": 1.0, "platters": 0.2, "slipmats": 0.14, "tonearms": 0.06, "mixer": 0.4, "phones": 0.06, "cables": 0.02, "stand": 0.3}
if os.path.exists(AREAS_FILE):
    with open(AREAS_FILE, encoding="utf8") as _f:
        AREAS.update(json.load(_f))
REGION_DEFS = [
    ("case", T("Laminated plywood of base and lid with edge profiles, corners, latches and handles", "Laminiertes Sperrholz von Unterteil und Deckel mit Kantenprofilen, Ecken, Verschlüssen und Griffen"), "passive", "case-laminate", 0.46, "vertical-plate", 11000, "iso-10456-2007"),
    ("foam", T("Foam pads on the case floor and lining of the lid", "Schaumstoffpolster auf dem Kofferboden und Futter des Deckels"), "passive", "case-foam", 0.46, "horizontal-plate-up", 500, "iso-10456-2007"),
    ("decks", T("Cabinets, bases, feet and controls of both turntables", "Gehäuse, Böden, Füße und Bedienteile beider Plattenspieler"), "operating", "deck-alu", 0.35, "horizontal-plate-up", 16000, "dj-turntable-catalogue"),
    ("platters", T("Aluminium platters with spindles", "Aluminium-Plattenteller mit Achsen"), "passive", "platter-alu", 0.33, "horizontal-plate-up", 14000, "dj-turntable-catalogue"),
    ("slipmats", T("Felt slipmats on the platters", "Filz-Slipmats auf den Tellern"), "passive", "felt", 0.3, "horizontal-plate-up", 1200, "iso-10456-2007"),
    ("tonearms", T("Tonearms with bases, counterweights, headshells and cartridges", "Tonarme mit Sockeln, Gegengewichten, Headshells und Systemen"), "passive", "tonearm-alu", 0.01, "cylinder", 3000, "incropera-2018"),
    ("mixer", T("Chassis, faceplate, knobs and faders of the mixer", "Chassis, Frontplatte, Knöpfe und Fader des Mischpults"), "operating", "mixer-steel", 0.32, "horizontal-plate-up", 9000, "dj-mixer-catalogue"),
    ("phones", T("Ear cups, pads and headband of the headphones", "Hörmuscheln, Polster und Bügel des Kopfhörers"), "passive", "phones-plastic", 0.09, "cylinder", 2500, "headphone-catalogue"),
    ("cables", T("Leads in the cable channel and the headphone lead", "Leitungen im Kabelkanal und Kopfhörerkabel"), "passive", "cable-pvc", 0.008, "cylinder", 5600, "iso-10456-2007"),
    ("stand", T("Tubes, bars, caps and pivot of the X stand", "Rohre, Querrohre, Kappen und Drehpunkt des X-Ständers"), "passive", "stand-steel", 0.025, "cylinder", 5500, "keyboard-stand-catalogue"),
]
INSIDE = ("foam", "decks", "platters", "slipmats", "tonearms", "mixer", "phones", "cables")


def regions():
    """🌡️ The thermal regions with their areas, models and the two nameplates."""
    out = []
    for rid, title, model, material, char, geom, cap, ref in REGION_DEFS:
        r = {"id": rid, "title": title, "kind": "surface", "model": model, "material": material, "areaM2": round(AREAS[rid], 4), "characteristicLengthM": char, "geometry": geom, "skyViewFactor": 0.4, "layers": [],
             "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": ref}
        if rid == "decks":
            r.update({"operating": {"key": "power", "heatW": 2 * DECK_W_EL}, "ratedPowerW": 2 * DECK_W_EL, "ratedPowerBasis": "electrical-input"})
        if rid == "mixer":
            r.update({"operating": {"key": "power", "heatW": MIXER_W_EL}, "ratedPowerW": MIXER_W_EL, "ratedPowerBasis": "electrical-input"})
        out.append(r)
    return out


def anchors():
    """📍️ Contacts of base, lid and stand, the grips for carrying, the seats of base on stand and lid on base, and the hands of the DJ."""
    foot = lambda arm, en, de: {"id": f"stand-foot-{arm[-1]}", "bone": arm, "x": -LA, "y": -CAP_R, "z": ARM_W if arm == "x-a" else -ARM_W, "kind": "contact", "title": T(f"Rubber caps of the {en} foot bar of the stand", f"Gummikappen des {de} Fußrohrs des Ständers"), "support": "contact", "footprintLengthM": 0.034, "footprintWidthM": 0.36, "frictionCoefficient": 0.7}
    rest = lambda arm, en, de: {"id": f"stand-rest-{arm[-1]}", "bone": arm, "x": LA, "y": SLEEVE_R, "z": ARM_W if arm == "x-a" else -ARM_W, "kind": "load", "title": T(f"Rubber sleeves of the {en} top bar, where the case sits", f"Gummihülsen des {de} Auflagerohrs, auf dem der Koffer sitzt")}
    return [
        {"id": "case-feet", "bone": "case", "x": XH, "y": 0.0, "z": 0.0, "kind": "contact", "title": T("Four ball corners of the base on the floor", "Vier Kugelecken des Unterteils auf dem Boden"), "support": "contact", "footprintLengthM": CL, "footprintWidthM": CD, "frictionCoefficient": 0.4},
        {"id": "lid-rim", "bone": "lid", "x": XH, "y": 0.0, "z": 0.0, "kind": "contact", "title": T("Rim of the lid on the floor", "Rand des Deckels auf dem Boden"), "support": "contact", "footprintLengthM": CL, "footprintWidthM": CD, "frictionCoefficient": 0.4},
        foot("x-a", "rear", "hinteren"), foot("x-b", "front", "vorderen"),
        {"id": "grip-l", "bone": "case", "x": -0.008, "y": 0.06, "z": 0.0, "kind": "support", "title": T("Hand of the first carrier in the left end handle", "Hand des ersten Trägers im linken Stirngriff"), "support": "pin", "footprintLengthM": 0.02, "footprintWidthM": 0.10},
        {"id": "grip-r", "bone": "case", "x": CL + 0.008, "y": 0.06, "z": 0.0, "kind": "support", "title": T("Hand of the second carrier in the right end handle", "Hand des zweiten Trägers im rechten Stirngriff"), "support": "pin", "footprintLengthM": 0.02, "footprintWidthM": 0.10},
        {"id": "case-seat", "bone": "case", "x": XH, "y": FOOT, "z": 0.0, "kind": "support", "title": T("Underside of the base on the two top bars of the stand", "Unterseite des Unterteils auf den zwei Auflagerohren des Ständers"), "support": "contact", "footprintLengthM": 2 * LA * math.cos(math.radians(TH1)), "footprintWidthM": 0.36, "frictionCoefficient": 0.7},
        {"id": "lid-seat", "bone": "lid", "x": XH, "y": 0.0, "z": 0.0, "kind": "support", "title": T("Rim of the lid in the tongue-and-groove rim of the base", "Rand des Deckels im Nut-Feder-Rand des Unterteils"), "support": "contact", "footprintLengthM": CL, "footprintWidthM": CD, "frictionCoefficient": 0.5},
        {"id": "lid-hands", "bone": "lid", "x": XH, "y": 0.05, "z": 0.0, "kind": "support", "title": T("Two hands under the long edges of the lid", "Zwei Hände unter den Längskanten des Deckels"), "support": "pin", "footprintLengthM": 0.8, "footprintWidthM": 0.10},
        {"id": "stand-hand", "bone": "stand", "x": 0.0, "y": 0.0, "z": 0.0, "kind": "support", "title": T("Hand at the pivot of the folded stand", "Hand am Drehpunkt des gefalteten Ständers"), "support": "pin", "footprintLengthM": 0.10, "footprintWidthM": 0.06},
        {"id": "case-rim", "bone": "case", "x": XH, "y": RIM, "z": 0.0, "kind": "load", "title": T("Rim of the base, where the lid sits", "Rand des Unterteils, auf dem der Deckel sitzt")},
        rest("x-a", "front", "vorderen"), rest("x-b", "rear", "hinteren"),
        {"id": "record-hand", "bone": "platter-l", "x": 0.019, "y": -0.09, "z": -0.06, "kind": "load", "title": T("Fingertips on the record of the left platter", "Fingerspitzen auf der Platte des linken Tellers")},
        {"id": "fader-hand", "bone": "mixer", "x": MIX_HW + 0.012, "y": MIX_TOP - DECK_Y + 0.016, "z": -0.19, "kind": "load", "title": T("Fingers on the crossfader", "Finger am Crossfader")},
    ]


def binding(power, closed=False):
    """🌬️ The thermal binding of a pose: every region, the inner ones shut in when the lid is on."""
    regs = {rid: {"exposedFraction": 1, "sunlitFraction": 0} for rid, *_ in REGION_DEFS}
    if closed:
        for rid in INSIDE:
            regs[rid] = {"exposedFraction": 0, "sunlitFraction": 0}
        regs["case"] = {"exposedFraction": 0.5, "sunlitFraction": 0}
    else:
        regs["case"] = {"exposedFraction": 0.97, "sunlitFraction": 0, "contact": {"fraction": 0.03, "tempC": 20}}
    return {"operating": {"power": power}, "regions": regs, "emitters": {}}


def poses():
    """🧍️ The named poses: stored open in the depot, closed, carried by two, and set up on the stand with both arms on the records."""
    closed = {"lid": {"dy": RIM, "dz": -ZL}, "stand": {"dy": -LID_H, "dz": STAND_BACK}}
    carried = {"case": {"dy": LIFT}, "lid": {"dy": RIM + LIFT, "dz": -ZL}, "stand": {"dy": -LID_H, "dz": STAND_BACK}}
    played = {"case": {"dy": r5(CASE_UP)}, "stand": {"dy": r5(STAND_DY), "dz": -ZL}, "x-a": {"angleDeg": TH1 - TH0}, "x-b": {"angleDeg": -(TH1 - TH0)}, "arm-l": {"twistDeg": ARM_PLAY["l"]}, "arm-r": {"twistDeg": ARM_PLAY["r"]}}
    feet = ["stand-foot-a", "stand-foot-b"]
    ref = lambda r: {"source": "authored-estimate", "reference": r}
    lid_load = {"id": "lid-weight", "kind": "equipment", "title": T(f"Weight of the lid on the rim of the base, {MASS['lid']} kg", f"Gewicht des Deckels auf dem Rand des Unterteils, {MASS['lid']} kg"), "anchor": "case-rim", "fxN": 0.0, "fyN": round(-MASS["lid"] * GRAVITY, 1), "fzN": 0.0, **ref("flight-case-catalogue")}
    half = round(-OPEN_KG * GRAVITY / 2, 1)
    seat = [{"id": f"case-weight-{k}", "kind": "equipment", "title": T(f"Half the weight of the loaded base on this top bar, {OPEN_KG / 2:.1f} kg", f"Halbes Gewicht des bestückten Unterteils auf diesem Auflagerohr, {OPEN_KG / 2:.1f} kg".replace(".", ",")), "anchor": f"stand-rest-{k}", "fxN": 0.0, "fyN": half, "fzN": 0.0, **ref("flight-case-catalogue")} for k in ("a", "b")]
    hands = [{"id": "record-touch", "kind": "live", "title": T("Fingertips braking and cueing the record, 2 N", "Fingerspitzen bremsen und cuen die Platte, 2 N"), "anchor": "record-hand", "fxN": 0.0, "fyN": -2.0, "fzN": 0.0, **ref("handling-forces")},
             {"id": "fader-touch", "kind": "live", "title": T("Fingers resting on the crossfader, 2 N", "Finger ruhen auf dem Crossfader, 2 N"), "anchor": "fader-hand", "fxN": 0.0, "fyN": -2.0, "fzN": 0.0, **ref("handling-forces")}]
    return [
        {"id": "stored", "title": T("Stored open in the depot", "Offen im Depot abgestellt"), "description": T("The base of the coffin stands on its ball corners on the floor with both turntables and the mixer in their bays, tonearms on their rests, the headphones lying on the back of the mixer; the lid stands on its rim 100 mm behind it, and the X stand lies folded to its lowest notch on the lid.", "Das Unterteil des Coffin-Cases steht auf seinen Kugelecken am Boden, beide Plattenspieler und das Mischpult in ihren Fächern, die Tonarme auf ihren Stützen, der Kopfhörer liegt hinten auf dem Mischpult; der Deckel steht 100 mm dahinter auf seinem Rand, der X-Ständer liegt auf der untersten Raste zusammengelegt auf dem Deckel."),
         "bones": {}, "ground": "auto", "contacts": ["case-feet", "lid-rim"] + feet, "thermal": binding(0.0), "loads": []},
        {"id": "closed", "title": T("Closed for transport", "Für den Transport geschlossen"), "description": T("The lid sits in the rim of the base and the four butterfly latches meet; the case is 0.26 m high over its ball corners. The stand lies on the floor behind it.", "Der Deckel sitzt im Rand des Unterteils, die vier Butterfly-Verschlüsse treffen sich; das Case ist über die Kugelecken 0,26 m hoch. Der Ständer liegt dahinter am Boden."),
         "bones": closed, "ground": "auto", "contacts": ["case-feet", "lid-seat"] + feet, "thermal": binding(0.0, True), "loads": [lid_load]},
        {"id": "carried", "title": T("Carried by two", "Zu zweit getragen"), "description": T(f"Two carriers lift the closed case of {CLOSED_KG:.1f} kg by the recessed handles at its ends, 0.25 m off the floor, {CLOSED_KG * GRAVITY / 2:.0f} N in each hand; the stand stays on the floor.", f"Zwei Träger heben das geschlossene Case von {CLOSED_KG:.1f} kg an den Einbaugriffen der Stirnseiten 0,25 m vom Boden, {CLOSED_KG * GRAVITY / 2:.0f} N in jeder Hand; der Ständer bleibt am Boden.".replace(".", ",", 1)),
         "bones": carried, "ground": "auto", "contacts": ["grip-l", "grip-r", "lid-seat"] + feet, "thermal": binding(0.0, True), "loads": [lid_load]},
        {"id": "played", "title": T("Set up and playing", "Aufgebaut und in Betrieb"), "description": T(f"The stand is opened to 50 degrees and carries the open base on its two top bars; the cabinet tops stand {CASE_UP + RIM:.2f} m and the platters {CASE_UP + RIM + 0.019:.2f} m above the floor for a standing DJ. Both tonearms are swung onto the records, the left hand touches the left record, the right hand rests on the crossfader; the lid stays on the floor behind.", f"Der Ständer ist auf 50 Grad geöffnet und trägt das offene Unterteil auf seinen zwei Auflagerohren; die Gehäuseoberseiten stehen {CASE_UP + RIM:.2f} m und die Teller {CASE_UP + RIM + 0.019:.2f} m über dem Boden für einen stehenden DJ. Beide Tonarme sind auf die Platten geschwenkt, die linke Hand berührt die linke Platte, die rechte ruht auf dem Crossfader; der Deckel bleibt dahinter am Boden.".replace(".", ",", 2)),
         "bones": played, "ground": "auto", "contacts": ["case-seat", "lid-rim"] + feet, "thermal": binding(1.0), "loads": seat + hands},
    ]


def clips():
    """🎞️ Closing and lifting the case, and the platters turning at 33 1/3 revolutions per minute."""
    off = [{"target": "operating:power", "ease": "step", "keys": [{"t": 0, "v": 0}]}]
    up, back, down = {"stand": {"dy": 0.10}}, {"stand": {"dy": 0.10, "dz": STAND_BACK}}, {"stand": {"dy": -LID_H, "dz": STAND_BACK}}
    spin = lambda deg: {"platter-l": {"twistDeg": deg}, "platter-r": {"twistDeg": deg}}
    return [
        {"id": "carry", "title": T("Close the case and lift it", "Case schließen und anheben"), "description": T("The stand is taken off the lid and laid on the floor behind, the lid is lifted over the decks and lowered into the rim, the latches are closed, and two carriers lift the case by its end handles.", "Der Ständer wird vom Deckel genommen und dahinter auf den Boden gelegt, der Deckel über die Plattenspieler gehoben und in den Rand gesenkt, die Verschlüsse werden geschlossen, zwei Träger heben das Case an den Stirngriffen."),
         "durationS": 14, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 2.5, "pose": "stored", "ease": "smooth", "bones": up}, {"t": 4, "pose": "stored", "ease": "smooth", "bones": back}, {"t": 5, "pose": "stored", "ease": "smooth", "bones": down},
                  {"t": 6.5, "pose": "stored", "ease": "smooth", "bones": {**down, "lid": {"dy": 0.29}}}, {"t": 8.5, "pose": "stored", "ease": "smooth", "bones": {**down, "lid": {"dy": 0.29, "dz": -ZL}}}, {"t": 10, "pose": "closed", "ease": "smooth"}, {"t": 11.5, "pose": "closed", "ease": "smooth"}, {"t": 13.5, "pose": "carried", "ease": "smooth"}, {"t": 14, "pose": "carried", "ease": "step"}],
         "contacts": [{"anchor": "case-feet", "fromS": 0, "toS": 11.6}, {"anchor": "lid-rim", "fromS": 0, "toS": 5.1}, {"anchor": "lid-hands", "fromS": 5, "toS": 10}, {"anchor": "lid-seat", "fromS": 10, "toS": 14},
                      {"anchor": "stand-foot-a", "fromS": 0, "toS": 1.1}, {"anchor": "stand-foot-b", "fromS": 0, "toS": 1.1}, {"anchor": "stand-hand", "fromS": 1, "toS": 5}, {"anchor": "stand-foot-a", "fromS": 5, "toS": 14}, {"anchor": "stand-foot-b", "fromS": 5, "toS": 14},
                      {"anchor": "grip-l", "fromS": 11.5, "toS": 14}, {"anchor": "grip-r", "fromS": 11.5, "toS": 14}],
         "phases": [{"id": "stand", "fromS": 0, "toS": 5, "title": T("Stand off the lid", "Ständer vom Deckel")}, {"id": "lid", "fromS": 5, "toS": 10, "title": T("Lid on", "Deckel auf")}, {"id": "latch", "fromS": 10, "toS": 11.5, "title": T("Latching", "Verschließen")}, {"id": "lift", "fromS": 11.5, "toS": 14, "title": T("Lifting", "Anheben")}],
         "events": [{"t": 1, "kind": "contact-on", "title": T("Hand takes the stand", "Hand greift den Ständer"), "target": "stand-hand"}, {"t": 5, "kind": "contact-on", "title": T("Hands under the lid", "Hände unter dem Deckel"), "target": "lid-hands"}, {"t": 10, "kind": "motion", "title": T("Lid sits in the rim", "Deckel sitzt im Rand")}, {"t": 11.5, "kind": "contact-on", "title": T("Hands in the end handles", "Hände in den Stirngriffen"), "target": "grip-l"}],
         "tracks": off},
        {"id": "platter-spin", "title": T("Platters turning at 33 1/3 rpm", "Teller drehen mit 33 1/3 U/min"), "description": T("Both direct-drive platters turn clockwise seen from above, one revolution in 1.8 s; the tonearms rest on the records and the set draws its full power.", "Beide direkt angetriebenen Teller drehen von oben gesehen im Uhrzeigersinn, eine Umdrehung in 1,8 s; die Tonarme liegen auf den Platten, die Anlage nimmt ihre volle Leistung auf."),
         "durationS": 3.6, "fps": 25, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "played", "ease": "linear", "bones": spin(0)}, {"t": 1.8, "pose": "played", "ease": "linear", "bones": spin(-360)}, {"t": 3.6, "pose": "played", "ease": "linear", "bones": spin(-720)}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 3.6} for a in ("case-seat", "lid-rim", "stand-foot-a", "stand-foot-b")],
         "phases": [{"id": "first", "fromS": 0, "toS": 1.8, "title": T("First revolution", "Erste Umdrehung")}, {"id": "second", "fromS": 1.8, "toS": 3.6, "title": T("Second revolution", "Zweite Umdrehung")}],
         "events": [{"t": 1.8, "kind": "motion", "title": T("One revolution done", "Eine Umdrehung vollendet")}],
         "tracks": [{"target": "operating:power", "ease": "step", "keys": [{"t": 0, "v": 1}]}]},
    ]


REFERENCES = [
    ("hornbostel-sachs-1914", "von Hornbostel, E. M., Sachs, C. (1914). Systematik der Musikinstrumente. Zeitschrift für Ethnologie 46, 553-590; MIMO Consortium (2011) revision, class 5 electrophones: the record player used as an instrument reproduces a mechanically stored signal electro-mechanically."),
    ("dj-turntable-catalogue", "Manufacturer specification pages of current quartz-locked direct-drive DJ turntables as summarised by a web search on 2026-12-24: 453 x 353 mm footprint, 159 to 169 mm high, 9.6 to 14.6 kg, die-cast aluminium platter of 332 mm, 8 to 14 W mains input. Platter mass, tonearm geometry (effective length 230 mm) and the layout of the controls are catalogue-typical values from general knowledge."),
    ("dj-mixer-catalogue", "Catalogue-typical data of 12 inch three- and four-channel club mixers: about 320 x 370 x 105 mm, 5 to 8 kg, 25 to 40 W mains input, three-band equaliser per channel, 45 mm channel faders and crossfader."),
    ("flight-case-catalogue", "Catalogue-typical data of DJ coffin cases for two turntables in standard position and a 12 inch mixer: 9 mm laminated plywood, aluminium tongue-and-groove rim and edge profiles, steel ball corners, four butterfly latches, two recessed spring handles, about 1.3 x 0.46 x 0.25 m, 15 to 17 kg empty."),
    ("keyboard-stand-catalogue", "Catalogue-typical data of single-braced steel X stands: 25 mm square tube arms of about 1 m, cross bars of 0.36 m, locking disc with five notches, height 0.1 to 0.98 m, 4 to 6 kg, load 40 to 60 kg."),
    ("headphone-catalogue", "Catalogue-typical data of closed circumaural DJ headphones: ear cups of 85 to 90 mm, 0.25 to 0.32 kg, coiled lead."),
    ("iec-60098-1987", "IEC 60098:1987 Analogue audio disk records and reproducing equipment (rated speeds 33 1/3 and 45 revolutions per minute, 302 mm record)."),
    ("iec-62368-1-2018", "IEC 62368-1:2018 Audio/video, information and communication technology equipment - Safety requirements (marking of the rated power input)."),
    ("handling-forces", "Authored estimates of handling forces: fingertips on a record or fader 2 N; two carriers lifting 46.3 kg by two handles, 23 kg each (DIN EN 1005-2 reference mass 25 kg not exceeded)."),
    ("incropera-2018", "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivities of painted, anodised, polished and zinc-plated metal, convection)."),
    ("iso-10456-2007", "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (plywood, plastics, rubber, foams, felt)."),
]


def bbox(scale):
    """📦️ World bounding box of the body of a scale in the rest pose."""
    pts = [p for part in all_parts(scale) if not part["solid"].get("texture") for copy in part["copies"] for p in copy]
    return [min(p[i] for p in pts) for i in range(3)], [max(p[i] for p in pts) for i in range(3)]


SCALE_TEXT = {
    50: {
        "silhouette": T("At 1:50 the set is 26 mm long, 20 mm deep and 5 mm high. The side elevation looks at the DJ's long side of the coffin: the laminated wall with its edge bands and two butterfly latches, above its rim the two platters edge-on with their strobe rims, the tonearms, the knobs of the mixer and the headphones, behind them the folded X stand on the lid. The plan shows the two decks with platter, slipmat, tonearm and controls, the mixer between them and the lid with the stand behind.", "Bei 1:50 ist das Set 26 mm lang, 20 mm tief und 5 mm hoch. Die Seitenansicht blickt auf die DJ-Längsseite des Coffins: die laminierte Wand mit Kantenbändern und zwei Butterfly-Verschlüssen, über dem Rand die zwei Teller von der Kante mit ihren Stroboskoprändern, die Tonarme, die Knöpfe des Mischpults und der Kopfhörer, dahinter der zusammengelegte X-Ständer auf dem Deckel. Der Grundriss zeigt die zwei Plattenspieler mit Teller, Slipmat, Tonarm und Bedienteilen, dazwischen das Mischpult und dahinter den Deckel mit dem Ständer."),
        "retained": T("Every solid of the model is its own closed outline in the views where it is seen: tray walls, rim profile, ball corners, handles, latches, dividers, foam pads, cabinets, platters, slipmats, spindles, tonearm bases, towers, rests, tubes, counterweights, headshells, cartridges, dials, target lights, pitch caps, the one remaining adapter, mixer chassis, faceplate, knobs, fader caps, the replaced crossfader knob, ear cups, pads, headband, leads, lid, its lining and fittings, the arms, bars, caps, sleeves, axle, disc and knob of the stand.", "Jeder Körper des Modells ist in den Ansichten, in denen er zu sehen ist, eine eigene geschlossene Kontur: Wannenwände, Randprofil, Kugelecken, Griffe, Verschlüsse, Trennwände, Schaumpolster, Gehäuse, Teller, Slipmats, Achsen, Tonarmsockel, Türme, Stützen, Rohre, Gegengewichte, Headshells, Systeme, Drehknöpfe, Nadelleuchten, Pitch-Kappen, der eine verbliebene Adapter, Mischpultchassis, Frontplatte, Knöpfe, Faderkappen, der ersetzte Crossfaderknopf, Hörmuscheln, Polster, Bügel, Leitungen, Deckel mit Futter und Beschlägen, die Arme, Querrohre, Kappen, Hülsen, Achse, Rastscheibe und Knauf des Ständers."),
        "merged": T("Nothing is merged. The S-bend of the tonearm tube is drawn straight.", "Nichts ist zusammengefasst. Der S-Bogen des Tonarmrohrs ist gerade gezeichnet."),
        "omitted": T("The motors, transformers and boards inside cabinets and chassis, screws and rivets, the sockets on the backs and all lettering are left out (no type plates, no brand marks). No records lie on the platters; the dust covers and their hinges were taken off long ago, the empty hinge sockets are drawn.", "Motoren, Transformatoren und Platinen in Gehäusen und Chassis, Schrauben und Nieten, die Buchsen auf den Rückseiten und jede Beschriftung fehlen (keine Typenschilder, keine Marken). Auf den Tellern liegen keine Platten; die Staubschutzhauben und ihre Scharniere sind längst abgenommen, die leeren Scharnieraufnahmen sind gezeichnet."),
        "thinElements": T("Tonearm tubes are 10 mm, leads 5 and 8 mm and are drawn at their true width as filled strips; the 3 mm slipmats and the 2 mm faceplate are sheets; fader slots, knob pointers and scratches are texture strokes.", "Tonarmrohre haben 10 mm, Leitungen 5 und 8 mm und sind in wahrer Breite als gefüllte Streifen gezeichnet; die 3-mm-Slipmats und die 2-mm-Frontplatte sind Bleche; Faderschlitze, Knopfzeiger und Kratzer sind Texturstriche."),
        "hatching": T("The foam pads on the case floor carry a 0.5 mm dot pattern in the plan, where they show in the cable channel.", "Die Schaumpolster auf dem Kofferboden tragen im Grundriss ein 0,5-mm-Punktraster, wo sie im Kabelkanal sichtbar sind."),
        "styles": T("Body 0.25 mm, details 0.18 mm, texture 0.13 mm; tones from the black laminate, slipmats and mixer over the dark stand to the silver cabinets, the bright platter rims, the aluminium profiles and the pale labels.", "Körper 0,25 mm, Details 0,18 mm, Textur 0,13 mm; Töne vom schwarzen Laminat, den Slipmats und dem Mischpult über den dunklen Ständer zu den silbernen Gehäusen, den hellen Tellerrändern, den Aluminiumprofilen und den blassen Etiketten."),
        "overlays": T("Traces of use are their own shapes. In the form: the mismatched round knob on the crossfader, the missing mid knob of channel three with its bare shaft, the missing 45 adapter of the right deck with its empty seat, the tape strip on the lid. As surface marks: worn rings and a rubbed-off print on the slipmats, the hand-polished stretch of each strobe rim, the paint worn bare around the start buttons, a scratch on the right cabinet, the worn lettering around the crossfader, a label tape under the faders, scratches, a scuffed lower edge, a dent in the rim profile, scuffed ball corners, sticker ghosts, a torn sticker and an inventory label on the case.", "Gebrauchsspuren sind eigene Formen. In der Form: der unpassende runde Knopf am Crossfader, der fehlende Mittenknopf von Kanal drei mit blanker Achse, der fehlende 45er-Adapter des rechten Plattenspielers mit leerer Mulde, der Klebebandstreifen auf dem Deckel. Als Oberflächenspuren: Laufringe und abgeriebener Aufdruck auf den Slipmats, das von Händen polierte Stück jedes Stroboskoprands, der um die Starttasten blank gegriffene Lack, ein Kratzer auf dem rechten Gehäuse, die abgeriebene Beschriftung um den Crossfader, ein Beschriftungsband unter den Fadern, Kratzer, eine abgescheuerte Unterkante, eine Delle im Randprofil, gescheuerte Kugelecken, Aufkleberschatten, ein zerrissener Aufkleber und ein Inventaretikett am Case."),
    },
    100: {
        "silhouette": T("At 1:100 the set is 13 mm long, 10 mm deep and 2.5 mm high: the tray of the base with the two cabinets and the mixer, platters with slipmats, tonearms with tower, counterweight and headshell, the knob rows of the mixer as bars, the headphones, the lid with the stand on it.", "Bei 1:100 ist das Set 13 mm lang, 10 mm tief und 2,5 mm hoch: die Wanne des Unterteils mit den zwei Gehäusen und dem Mischpult, Teller mit Slipmats, Tonarme mit Turm, Gegengewicht und Headshell, die Knopfreihen des Mischpults als Leisten, der Kopfhörer, der Deckel mit dem Ständer darauf."),
        "retained": T("Tray, dividers, cabinets, platters, slipmats, towers, tubes, counterweights, headshells, dials, chassis, faceplate, knob bars, ear cups, headband, leads, lid with lining, arms, bars, axle and disc of the stand.", "Wanne, Trennwände, Gehäuse, Teller, Slipmats, Türme, Rohre, Gegengewichte, Headshells, Drehknöpfe, Chassis, Frontplatte, Knopfleisten, Hörmuscheln, Bügel, Leitungen, Deckel mit Futter, Arme, Querrohre, Achse und Rastscheibe des Ständers."),
        "merged": T("Feet and rubber base go into the cabinet blocks, which stand on the foam pads; headshell and cartridge are one block; each row of knobs is one bar of 20 by 22 mm (the row with the lost knob is shorter), drawn in the plan only because 22 mm above the rim do not print at the end of the band; pads and shells of the ear cups are one cylinder, the headband is 15 mm thick; caps and sleeves go into the cross bars of 34 and 32 mm; the tray reaches the floor without ball corners.", "Füße und Gummiboden gehen in den Gehäuseblöcken auf, die auf den Schaumpolstern stehen; Headshell und System sind ein Block; jede Knopfreihe ist eine Leiste von 20 mal 22 mm (die Reihe mit dem verlorenen Knopf ist kürzer), nur im Grundriss gezeichnet, weil 22 mm über dem Rand am Ende des Bands nicht drucken; Polster und Schalen der Hörmuscheln sind ein Zylinder, der Bügel ist 15 mm dick; Kappen und Hülsen gehen in den Querrohren von 34 und 32 mm auf; die Wanne reicht ohne Kugelecken bis zum Boden."),
        "omitted": T("Rim profile, ball corners, handles and latches as bodies (latches and handle recess are drawn as lines), spindles, tonearm rests, target lights, pitch caps, the adapter, the fader caps (their slots are drawn), the crossfader knob and the knob of the stand are below the 15 mm of this scale.", "Randprofil, Kugelecken, Griffe und Verschlüsse als Körper (Verschlüsse und Griffmulde sind als Linien gezeichnet), Achsen, Tonarmstützen, Nadelleuchten, Pitch-Kappen, der Adapter, die Faderkappen (ihre Schlitze sind gezeichnet), der Crossfaderknopf und der Knauf des Ständers liegen unter den 15 mm dieses Maßstabs."),
        "thinElements": T("Tonearm tubes and leads keep their true 10, 8 and 5 mm as filled strips; slipmats, faceplate and the 10 mm foam pads are sheets; the dividers are 15 mm.", "Tonarmrohre und Leitungen behalten ihre wahren 10, 8 und 5 mm als gefüllte Streifen; Slipmats, Frontplatte und die 10-mm-Schaumpolster sind Platten; die Trennwände haben 15 mm."),
        "hatching": T("No hatch at this scale; the foam is a tone.", "Keine Schraffur in diesem Maßstab; der Schaum ist ein Ton."),
        "styles": T("Body 0.25 mm, details 0.13 mm, texture 0.1 mm; the tones of 1:50.", "Körper 0,25 mm, Details 0,13 mm, Textur 0,1 mm; die Töne von 1:50."),
        "overlays": T("The tape strip and one sticker ghost on the lid, the shorter knob bar of the lost knob and the strobe ring of the platters remain.", "Der Klebebandstreifen und ein Aufkleberschatten auf dem Deckel, die kürzere Knopfleiste des verlorenen Knopfs und der Stroboskopring der Teller bleiben."),
    },
    200: {
        "silhouette": T("At 1:200 the set is 6.5 mm long, 5 mm deep and 1.2 mm high: the tray with two cabinet blocks and the mixer block, platter discs with their mats, tonearms, the headphones as two cups and a band, the lid, the stand as two crossed tubes with four bars.", "Bei 1:200 ist das Set 6,5 mm lang, 5 mm tief und 1,2 mm hoch: die Wanne mit zwei Gehäuseblöcken und dem Mischpultblock, Tellerscheiben mit ihren Matten, Tonarme, der Kopfhörer als zwei Muscheln und ein Bügel, der Deckel, der Ständer als zwei gekreuzte Rohre mit vier Querrohren."),
        "retained": T("Tray, cabinet blocks, platters, mats, towers, tubes, counterweights, headshells, mixer block with faceplate, ear cups, band, lid with lining, arms, bars and hub of the stand.", "Wanne, Gehäuseblöcke, Teller, Matten, Türme, Rohre, Gegengewichte, Headshells, Mischpultblock mit Frontplatte, Hörmuscheln, Bügel, Deckel mit Futter, Arme, Querrohre und Nabe des Ständers."),
        "merged": T("The case floor is 30 mm, the blocks stand on it; platter and its relief are one disc of 19 mm; axle and locking disc are one hub of 60 mm; the headband is 20 mm thick.", "Der Kofferboden hat 30 mm, die Blöcke stehen darauf; Teller und sein Relief sind eine Scheibe von 19 mm; Achse und Rastscheibe sind eine Nabe von 60 mm; der Bügel ist 20 mm dick."),
        "omitted": T("Dividers, dials, all knobs and faders and every fitting of the case.", "Trennwände, Drehknöpfe, alle Knöpfe und Fader und jeder Beschlag des Case."),
        "thinElements": T("Tonearm tubes of 10 mm and the 25 mm arms of the stand are slender parts at their true section, drawn as filled strips of their true width; mats and faceplate are sheets.", "Tonarmrohre von 10 mm und die 25-mm-Arme des Ständers sind schlanke Teile in wahrem Querschnitt, gezeichnet als gefüllte Streifen ihrer wahren Breite; Matten und Frontplatte sind Platten."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body 0.25 mm, details 0.13 mm for the one band line of the case; black case, silver cabinets, black mats, the stand in a mid grey so that it reads on the black lid.", "Körper 0,25 mm, Details 0,13 mm für die eine Bandlinie des Case; schwarzes Case, silberne Gehäuse, schwarze Matten, der Ständer in mittlerem Grau, damit er sich vom schwarzen Deckel abhebt."),
        "overlays": T("No traces of use can be shown at this size.", "In dieser Größe lassen sich keine Gebrauchsspuren zeigen."),
    },
    500: {
        "silhouette": T("At 1:500 the set is 2.6 mm long, 2 mm deep and 0.5 mm high: the base as a tray with three blocks and two platter discs in it, the lid as a second block behind it with the crossed stand on top.", "Bei 1:500 ist das Set 2,6 mm lang, 2 mm tief und 0,5 mm hoch: das Unterteil als Wanne mit drei Blöcken und zwei Tellerscheiben darin, der Deckel als zweiter Block dahinter mit dem gekreuzten Ständer darauf."),
        "retained": T("Tray with its open cable channel and the two leads in it, two cabinet blocks, two platter discs, tonearm towers and tubes, mixer block, headphones as one block, lid, arms, bars and hub of the stand.", "Wanne mit offenem Kabelkanal und den zwei Leitungen darin, zwei Gehäuseblöcke, zwei Tellerscheiben, Tonarmtürme und -rohre, Mischpultblock, Kopfhörer als ein Block, Deckel, Arme, Querrohre und Nabe des Ständers."),
        "merged": T("Widened for this scale: the tray and the lid take the latches and handles in and are 8 mm larger all round with walls of 20 mm, the cabinet and mixer blocks take the dividers in and stand side by side from wall to wall and down to the floor, the cable channel behind them is 75 mm wide on a bottom of 75 mm, platter and slipmat are one dark disc of 30 mm, the tonearm tower is 75 mm, the headphones are one block of 236 by 86 by 40 mm, the lid is closed by a top of 75 mm and the hub of the stand is 75 mm.", "Für diesen Maßstab verbreitert: Wanne und Deckel nehmen Verschlüsse und Griffe auf und sind ringsum 8 mm größer mit 20-mm-Wänden, Gehäuse- und Mischpultblöcke nehmen die Trennwände auf und stehen lückenlos nebeneinander von Wand zu Wand und bis zum Boden, der Kabelkanal dahinter ist 75 mm breit auf einem 75-mm-Boden, Teller und Slipmat sind eine dunkle Scheibe von 30 mm, der Tonarmturm hat 75 mm, der Kopfhörer ist ein Block von 236 mal 86 mal 40 mm, der Deckel ist von einer 75-mm-Platte geschlossen, die Nabe des Ständers hat 75 mm."),
        "omitted": T("Counterweights, headshells, faceplate, lining, dividers and everything smaller.", "Gegengewichte, Headshells, Frontplatte, Futter, Trennwände und alles Kleinere."),
        "thinElements": T("Tonearm tubes and the arms of the stand are slender parts at their true section; the cross bars keep their 34 and 32 mm as drawn strips.", "Tonarmrohre und die Arme des Ständers sind schlanke Teile in wahrem Querschnitt; die Querrohre behalten ihre 34 und 32 mm als gezeichnete Streifen."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body 0.2 mm; three tones: black case and mats, silver cabinets, the stand in a mid grey so that it reads on the black lid.", "Körper 0,2 mm; drei Töne: schwarzes Case und Matten, silberne Gehäuse, der Ständer in mittlerem Grau, damit er sich vom schwarzen Deckel abhebt."),
        "overlays": T("None.", "Keine."),
    },
}
VOLUME_TEXT = {
    50: [T("Own 1:50 model. Coffin base: a hollow tray of 10 mm laminated plywood, 1.29 by 0.46 m and 125 mm high on four ball corners, with the aluminium rim profile as a ring, two dividers that leave the cable channel open, three foam pads, two handle plates and four latch halves. Each turntable: four turned feet, the rubber base and the die-cast cabinet of 453 by 353 mm, the platter turned with its slanted strobe rim, the 3 mm slipmat as a sheet, the spindle, the tonearm base, tower and rest on the cabinet, and on the tonearm bone the pivot housing, the straight tube with the counterweight behind and headshell and cartridge in front; dial, target light and pitch cap, and on the left deck the one 45 adapter.", "Eigenes 1:50-Modell. Coffin-Unterteil: eine hohle Wanne aus 10 mm laminiertem Sperrholz, 1,29 mal 0,46 m und 125 mm hoch auf vier Kugelecken, mit dem Aluminium-Randprofil als Ring, zwei Trennwänden, die den Kabelkanal offen lassen, drei Schaumpolstern, zwei Griffplatten und vier Verschlusshälften. Jeder Plattenspieler: vier gedrehte Füße, der Gummiboden und das Druckgussgehäuse von 453 mal 353 mm, der Teller gedreht mit schrägem Stroboskoprand, die 3-mm-Slipmat als Platte, die Achse, Tonarmsockel, Turm und Stütze auf dem Gehäuse, und am Tonarmknochen das Lagergehäuse, das gerade Rohr mit dem Gegengewicht hinten und Headshell und System vorn; Drehknopf, Nadelleuchte und Pitch-Kappe, am linken Gerät der eine 45er-Adapter."),
         T("Mixer: chassis, 2 mm faceplate, eleven turned channel knobs in four rows (the mid knob of channel three is lost), three master knobs, three fader caps and the replaced round crossfader knob. Headphones: two pads and two shells turned, the headband as a half ring lying flat, the lead. Lid: the same tray turned over, standing on its rim, with rim profile, corners, latch halves, 20 mm lining and a tape strip as texture. Stand: two square tubes of 25 mm and 0.96 m on their own bones, four cross bars of 25 mm with rubber caps and sleeves, the axle, the locking disc and the pull knob.", "Mischpult: Chassis, 2-mm-Frontplatte, elf gedrehte Kanalknöpfe in vier Reihen (der Mittenknopf von Kanal drei fehlt), drei Masterknöpfe, drei Faderkappen und der ersetzte runde Crossfaderknopf. Kopfhörer: zwei Polster und zwei Schalen gedreht, der Bügel als flach liegender Halbring, das Kabel. Deckel: dieselbe Wanne umgedreht, auf ihrem Rand stehend, mit Randprofil, Ecken, Verschlusshälften, 20-mm-Futter und einem Klebebandstreifen als Textur. Ständer: zwei Vierkantrohre von 25 mm und 0,96 m auf eigenen Knochen, vier Querrohre von 25 mm mit Gummikappen und Hülsen, die Achse, die Rastscheibe und der Zugknauf."),
         T("Thermal list: every body surface by reference; nothing is hidden while the lid is off. Structure list: the base and the lid as folded-plate trays of their own, the die-cast cabinets with base and feet and the steel chassis of the mixer by reference because they are the load-bearing parts themselves, the foam pads between them and the tray, platters, tonearm towers and tubes, the ear cups and band, the tubes and bars of the stand and its axle by reference, the locking disc as the joint, six masses. No support is permanent (base, lid and stand each leave the floor in one pose), so the list has no support solids: the trays stand at their contact anchors.", "Thermische Liste: jede Körperoberfläche als Verweis; solange der Deckel ab ist, ist nichts verborgen. Tragwerksliste: Unterteil und Deckel als eigene Faltwerkwannen, die Druckgussgehäuse mit Boden und Füßen und das Stahlchassis des Mischpults per Verweis, weil sie selbst die tragenden Teile sind, die Schaumpolster zwischen ihnen und der Wanne, Teller, Tonarmtürme und -rohre, Hörmuscheln und Bügel, die Rohre und Querrohre des Ständers und seine Achse per Verweis, die Rastscheibe als Knoten, sechs Massen. Kein Auflager ist dauerhaft (Unterteil, Deckel und Ständer verlassen je in einer Pose den Boden), darum hat die Liste keine Auflagerkörper: die Wannen stehen an ihren Kontaktankern.")],
    100: [T("Own 1:100 model for a 15 mm feature: the tray down to the floor with an 18 mm floor, the foam pads as sheets and two dividers of 15 mm; each turntable one cabinet block on its pad with a plain platter disc of 16 mm, the slipmat, a cylindrical tower, the tube, the counterweight, a headshell block and the dial; the mixer as chassis and faceplate with four knob bars and a master bar; the headphones as two cylinders and a 15 mm band; the lid with a 15 mm top and its lining; the stand with bars of 34 and 32 mm that take caps and sleeves in, the axle of 15 mm and the disc.", "Eigenes 1:100-Modell für 15 mm kleinste Einzelheit: die Wanne bis zum Boden mit 18-mm-Boden, den Schaumpolstern als Platten und zwei Trennwänden von 15 mm; jeder Plattenspieler ein Gehäuseblock auf seinem Polster mit schlichter Tellerscheibe von 16 mm, der Slipmat, einem zylindrischen Turm, dem Rohr, dem Gegengewicht, einem Headshell-Block und dem Drehknopf; das Mischpult als Chassis und Frontplatte mit vier Knopfleisten und einer Masterleiste; der Kopfhörer als zwei Zylinder und ein 15-mm-Bügel; der Deckel mit 15-mm-Platte und Futter; der Ständer mit Querrohren von 34 und 32 mm, die Kappen und Hülsen aufnehmen, der Achse von 15 mm und der Rastscheibe.")],
    200: [T("Own 1:200 model for a 30 mm feature: the tray with a 30 mm floor, cabinet and mixer blocks standing on it, platter discs of 19 mm with their mats, towers of 48 mm, slender tonearm tubes with counterweight and headshell, the faceplate as a sheet, the headphones as two cups of 90 mm and a 20 mm band, the lid with a 30 mm top and lining, the stand as two slender square tubes with four bars and a hub of 60 mm.", "Eigenes 1:200-Modell für 30 mm kleinste Einzelheit: die Wanne mit 30-mm-Boden, darauf Gehäuse- und Mischpultblock, Tellerscheiben von 19 mm mit ihren Matten, Türme von 48 mm, schlanke Tonarmrohre mit Gegengewicht und Headshell, die Frontplatte als Platte, der Kopfhörer als zwei Muscheln von 90 mm und ein 20-mm-Bügel, der Deckel mit 30-mm-Platte und Futter, der Ständer als zwei schlanke Vierkantrohre mit vier Querrohren und einer Nabe von 60 mm.")],
    500: [T("Own 1:500 model for a 75 mm feature: tray and lid 8 mm larger all round with 20 mm walls, the lid with a 75 mm top, the cabinet and mixer blocks standing side by side without a gap down to the floor, the cable channel behind them 75 mm wide with a 75 mm bottom and the two leads lying on it, platter and mat as one disc of 30 mm, tonearm towers of 75 mm with the slender tubes at their true section, the headphones as one block, the stand as two slender tubes with four bars and a hub of 75 mm. Platter discs, bars and tubes stay thinner than 75 mm because the drawing of this scale draws them that thin; everything else is widened as stated in the decisions of the drawing.", "Eigenes 1:500-Modell für 75 mm kleinste Einzelheit: Wanne und Deckel ringsum 8 mm größer mit 20-mm-Wänden, der Deckel mit 75-mm-Platte, die Gehäuse- und Mischpultblöcke stehen lückenlos nebeneinander bis zum Boden, dahinter der Kabelkanal, 75 mm breit mit 75-mm-Boden, auf dem die zwei Leitungen liegen, Teller und Matte als eine Scheibe von 30 mm, Tonarmtürme von 75 mm mit den schlanken Rohren in wahrem Querschnitt, der Kopfhörer als ein Block, der Ständer als zwei schlanke Rohre mit vier Querrohren und einer Nabe von 75 mm. Tellerscheiben, Querrohre und Rohre bleiben dünner als 75 mm, weil die Zeichnung dieses Maßstabs sie so dünn zeichnet; alles andere ist verbreitert, wie die Entscheidungen der Zeichnung angeben.")],
}
TAGS = ["used", "instrument", "music", "second-hand", "stage", "electrophone", "electrical", "heat-source", "electronics", "turntable", "headphones", "x-stand", "hard-case", "plywood", "aluminium", "die-cast-aluminium", "steel", "foam", "stickered", "rotating"]
NEW_TAGS = {"dj-setup": T("DJ setup", "DJ-Setup"), "dj-mixer": T("DJ mixer", "DJ-Mischpult"), "flight-case": T("flight case", "Flightcase"), "direct-drive": T("direct drive", "Direktantrieb")}
SOURCE_NOTE = T("Standards and literature are cited from general knowledge; the documents were not opened for this model.", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")


def tags():
    """🏷️ The tags with their titles: existing ids from the shared table, new ids handwritten."""
    with open(TAGS_FILE, encoding="utf8") as f:
        table = json.load(f)
    return [{"id": t, "title": table[t]} for t in TAGS] + [{"id": t, "title": title} for t, title in NEW_TAGS.items()]


def asset():
    """🎧️ The whole asset."""
    lo, hi = bbox(50)
    mass = round(sum(b["mass"]["kg"] for b in RIG if "mass" in b), 3)
    power = 2 * DECK_W_EL + MIXER_W_EL
    notes = T("Types, not brands: two quartz-locked direct-drive DJ turntables of the classic 453 x 353 mm form, a 12 inch three-channel club mixer, a plywood coffin case and a single-braced X stand as clubs, mobile DJs and youth centres hand them on. The footprint, height range, mass range, platter diameter and power range of the turntables were read from the result summary of one web search on manufacturer specification pages; every other dimension is catalogue-typical from general knowledge, masses are authored estimates within the catalogue ranges. Nothing is measured.",
              "Typen, keine Marken: zwei quarzgeregelte direkt angetriebene DJ-Plattenspieler der klassischen Bauform 453 x 353 mm, ein 12-Zoll-Dreikanal-Clubmixer, ein Sperrholz-Coffin-Case und ein einfach verstrebter X-Ständer, wie Clubs, mobile DJs und Jugendzentren sie weitergeben. Grundfläche, Höhenbereich, Massenbereich, Tellerdurchmesser und Leistungsbereich der Plattenspieler stammen aus der Ergebniszusammenfassung einer Websuche auf Herstellerseiten; alle anderen Maße sind katalogtypisch aus allgemeiner Kenntnis, Massen sind Schätzwerte im Katalogbereich. Nichts ist gemessen.")
    return {
        "id": "used-turntable-dj-setup", "category": "appliances",
        "title": T("Used DJ Turntable Setup", "Gebrauchtes DJ-Setup"),
        "summary": T(f"A second-hand DJ set as a club or a mobile DJ hands it on: two direct-drive turntables of 453 x 353 mm and 12 kg each and a three-channel mixer of 320 x 370 mm in a plywood coffin case of 1.29 x 0.46 m, the headphones on the mixer, the loose lid behind it and a folding X stand on the lid, {mass:.1f} kg in all. The slipmats are worn, the strobe rims hand-polished, one 45 adapter and one mixer knob are lost, the crossfader knob is replaced, the case is scratched and stickered. On its stand the platters turn {CASE_UP + RIM + 0.019:.2f} m above the floor at 33 1/3 rpm; the set draws {power} W.",
                     f"Ein gebrauchtes DJ-Set, wie ein Club oder ein mobiler DJ es weitergibt: zwei direkt angetriebene Plattenspieler von 453 x 353 mm und je 12 kg und ein Dreikanal-Mischpult von 320 x 370 mm in einem Sperrholz-Coffin-Case von 1,29 x 0,46 m, der Kopfhörer auf dem Mischpult, der lose Deckel dahinter und ein klappbarer X-Ständer auf dem Deckel, zusammen {mass:.1f} kg. Die Slipmats sind abgenutzt, die Stroboskopränder blank gegriffen, ein 45er-Adapter und ein Mischpultknopf fehlen, der Crossfaderknopf ist ersetzt, das Case zerkratzt und beklebt. Auf dem Ständer drehen die Teller {CASE_UP + RIM + 0.019:.2f} m über dem Boden mit 33 1/3 U/min; das Set nimmt {power} W auf.".replace(".", ",", 2)),
        "tags": tags(),
        "provenance": {"author": "Semio staffage content (used and reclaimed completion, row 51)", "method": "handcrafted", "created": "2026-12-24", "references": [{"id": r[0], "citation": r[1]} for r in REFERENCES],
                       "notes": {k: f"{notes[k]} {SOURCE_NOTE[k]}" for k in ("en", "de")}},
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
                    "operating": [{"id": "power", "title": T("Mains power of both turntables and the mixer", "Netzleistung beider Plattenspieler und des Mischpults"), "levels": [{"v": 0, "title": T("Off", "Aus")}, {"v": 0.5, "title": T("Mixer on, platters stopped (about 27 W)", "Mischpult an, Teller stehen (etwa 27 W)")}, {"v": 1, "title": T(f"Both platters turning ({power} W)", f"Beide Teller drehen ({power} W)")}]}],
                    "regions": regions(),
                    "emitters": [],
                    "assumptions": [T(f"Every watt of the mains input ends as heat in the room: {DECK_W_EL} W in the motor, transformer and regulator of each turntable, given off by its cabinet, and {MIXER_W_EL} W in the power supply and amplifier stages of the mixer, given off by its chassis and faceplate. The line-level signal that leaves the mixer carries milliwatts and is neglected. None of the three devices has a fan.", f"Jedes Watt der Netzaufnahme endet als Wärme im Raum: {DECK_W_EL} W in Motor, Transformator und Regler jedes Plattenspielers, abgegeben über sein Gehäuse, und {MIXER_W_EL} W in Netzteil und Verstärkerstufen des Mischpults, abgegeben über Chassis und Frontplatte. Das Line-Signal, das das Mischpult verlässt, trägt Milliwatt und ist vernachlässigt. Keines der drei Geräte hat einen Lüfter."),
                                    T("With the lid on, the devices, the foam and the leads are shut in and exchange no heat with the room; the case then shows only its outer faces, half of its total surface.", "Mit aufgesetztem Deckel sind Geräte, Schaum und Leitungen eingeschlossen und tauschen keine Wärme mit dem Raum; das Case zeigt dann nur seine Außenflächen, die Hälfte seiner Gesamtoberfläche."),
                                    T("Aged surfaces: scuffed laminate and worn paint are matt (emissivity 0.90 and 0.85), the hand-polished aluminium of the platter rims radiates little (0.15), dulled zinc plating 0.28 against 0.05 to 0.1 when new, anodised profiles 0.77.", "Gealterte Oberflächen: gescheuertes Laminat und abgegriffener Lack sind matt (Emissionsgrad 0,90 und 0,85), das von Händen polierte Aluminium der Tellerränder strahlt wenig (0,15), mattes Zink 0,28 statt 0,05 bis 0,1 im Neuzustand, eloxierte Profile 0,77.")]},
        "structure": {"gravityMS2": GRAVITY, "dynamics": "quasi-static", "supports": [],
                      "assumptions": [T(f"Stored, the base stands on its four ball corners and carries the two turntables and the mixer on their feet through the foam on its floor; the lid stands on its rim and carries the folded stand of {MASS['stand'] + 2 * MASS['x']:.1f} kg on its top. Set up, the loaded base of {OPEN_KG:.1f} kg sits on the two top bars of the stand, {OPEN_KG * GRAVITY / 2:.0f} N on each; each arm is a beam on its foot bar and the pivot, and the locking disc holds the opening angle of 50 degrees against the spreading moment. Carried, the closed case of {CLOSED_KG:.1f} kg hangs in two hands at the end handles.", f"Abgestellt steht das Unterteil auf seinen vier Kugelecken und trägt die zwei Plattenspieler und das Mischpult auf ihren Füßen über den Schaum auf seinem Boden; der Deckel steht auf seinem Rand und trägt den zusammengelegten Ständer von {MASS['stand'] + 2 * MASS['x']:.1f} kg. Aufgebaut sitzt das bestückte Unterteil von {OPEN_KG:.1f} kg auf den zwei Auflagerohren des Ständers, {OPEN_KG * GRAVITY / 2:.0f} N auf jedem; jeder Arm ist ein Balken auf seinem Fußrohr und dem Drehpunkt, die Rastscheibe hält den Öffnungswinkel von 50 Grad gegen das Spreizmoment. Getragen hängt das geschlossene Case von {CLOSED_KG:.1f} kg in zwei Händen an den Stirngriffen."),
                                      T("The seat of the base on the stand and of the lid on the base are modelled as supports of the carried part and as equal loads on the carrying part, because lid and stand hang on the floor bone of the rig, not on the base. Masses: base 9.5 kg and lid 6.5 kg (9 mm plywood at 700 kg/m3 6.3 and 4.4 kg, profiles and fittings 3.2 and 2.1 kg), each turntable 12.0 kg (cabinet and base 9.8, platter with mat 2.0, tonearm 0.2), mixer 6.0 kg, headphones 0.3 kg, stand 4.8 kg (two arms with bars 2.1 kg each from 25 x 25 x 1.5 mm tube, pivot 0.6 kg).", "Der Sitz des Unterteils auf dem Ständer und des Deckels auf dem Unterteil ist als Auflager des getragenen Teils und als gleich große Last auf dem tragenden Teil modelliert, weil Deckel und Ständer am Bodenknochen des Rigs hängen, nicht am Unterteil. Massen: Unterteil 9,5 kg und Deckel 6,5 kg (9-mm-Sperrholz mit 700 kg/m3 6,3 und 4,4 kg, Profile und Beschläge 3,2 und 2,1 kg), jeder Plattenspieler 12,0 kg (Gehäuse und Boden 9,8, Teller mit Matte 2,0, Tonarm 0,2), Mischpult 6,0 kg, Kopfhörer 0,3 kg, Ständer 4,8 kg (zwei Arme mit Querrohren je 2,1 kg aus Rohr 25 x 25 x 1,5 mm, Drehpunkt 0,6 kg).")],
                      "clinical": False},
        "volumes": {str(s): {"status": "authored", "denominator": s, "body": body_solids(s), "thermal": thermal_solids(s), "structure": structure_solids(s), "decisions": VOLUME_TEXT[s]} for s in SCALES},
        "presentation": {"defaultPose": "stored", "defaultClip": "platter-spin", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }


def main():
    """💾️ Writes the asset document."""
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset()}
    with open(OUT, "w", encoding="utf8") as f:
        json.dump(doc, f, ensure_ascii=False)
    a = doc["asset"]
    print("[DEBUG] dimensions", a["dimensions"], "bones", len(a["rig"]["bones"]), "case up", round(CASE_UP, 4))
    for s in SCALES:
        v = a["volumes"][str(s)]
        g = a["representations"][str(s)]["geometry"]
        lo, hi = bbox(s)
        print(f"[DEBUG] 1:{s} body {len(v['body'])} thermal {len(v['thermal'])} structure {len(v['structure'])} shapes e {len(g['elevation'])} f {len(g['front'])} p {len(g['plan'])} box {[round(hi[i] - lo[i], 3) for i in range(3)]}")


if __name__ == "__main__":
    main()
