"""🎚️ Authors `used-mixing-console` from nothing: every hand-chosen number of the rig, the four scale models, the 2D drawings, thermal, structure, poses and clips, written to `🔣️.json` next to this file.

Run: `python3 author-used-mixing-console.py` (regenerates the whole document).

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


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r5(x):
    """🔢️ A number rounded to 10 micrometres."""
    return round(x, 5) + 0.0


X0, X1 = -0.47, 0.47
Z0, Z1 = -0.53, 0.53
WALL = 0.01
YB, YF, YP = 0.012, 0.022, 0.142
LID_H = 0.15
YT = YP + LID_H
OPEN_DEG = 100.0
XR, XF, Y0 = -0.17, 0.45, 0.062
CZ, CHEEK = 0.45, 0.03
SLOPE_A, SLOPE_B = (XR, Y0 + 0.165), (0.40, Y0 + 0.075)
SLOPE_L = math.hypot(SLOPE_B[0] - SLOPE_A[0], SLOPE_B[1] - SLOPE_A[1])
SLOPE_D = ((SLOPE_B[0] - SLOPE_A[0]) / SLOPE_L, (SLOPE_B[1] - SLOPE_A[1]) / SLOPE_L)
SLOPE_N = (-SLOPE_D[1], SLOPE_D[0])
SLOPE_UP_DEG = math.degrees(math.atan2(-SLOPE_D[1], -SLOPE_D[0]))
PITCH, CHANNELS = 0.03, 24
ZC0 = -CZ + PITCH / 2
MASTER_Z0 = -CZ + PITCH * CHANNELS
KNOB_ROWS = [0.035, 0.075, 0.108, 0.141, 0.174, 0.215, 0.248, 0.281, 0.314, 0.355]
MUTE_S = 0.392
SLOT_S0, SLOT_S1 = 0.425, 0.545
FADER_DOWN = 0.535
FADER_S = [0.462, 0.470, 0.455, 0.488, 0.474, 0.500, 0.535, 0.468, 0.452, 0.460, 0.478, 0.466, 0.535, 0.492, 0.471, 0.535, 0.458, 0.483, 0.535, 0.535, 0.476, 0.469, 0.535, 0.535]
MISSING_CAP, REPLACED_CAP, MISSING_KNOB = 6, 14, (7, 18)
MASTER_PITCH = 0.028
MZ = [MASTER_Z0 + 0.015 + MASTER_PITCH * j for j in range(6)]
GROUP_S = [0.470, 0.470, 0.482, 0.535]
MASTER_BONE_Z = (MZ[4] + MZ[5]) / 2
PSU_X0, PSU_X1, PSU_Y1, PSU_Z0, PSU_Z1 = -0.44, -0.22, 0.110, -0.50, -0.18
LINK_R, MAINS_R = 0.006, 0.005
COIL_X, LINK_COIL_Z, MAINS_COIL_Z = -0.33, 0.10, 0.34
LIFT, TABLE = 0.30, 0.74
FADER_UP = 0.075
RATED_W, HEAT_CONSOLE_W, HEAT_PSU_W = 200, 140, 60
_c, _s = math.cos(math.radians(OPEN_DEG)), math.sin(math.radians(OPEN_DEG))


def panel(s, n=0.0):
    """📐️ A point (x, y) on the sloped control surface, `s` metres down the slope from its rear edge and `n` metres proud of it."""
    return (SLOPE_A[0] + SLOPE_D[0] * s + SLOPE_N[0] * n, SLOPE_A[1] + SLOPE_D[1] * s + SLOPE_N[1] * n)


def opened(p):
    """🚪️ A point of the lid, given where it lies with the lid shut, where the lid stands open at rest."""
    dx, dy = p[0] - X0, p[1] - YP
    return (X0 + dx * _c - dy * _s, YP + dx * _s + dy * _c, p[2])


MASTER_O = panel(FADER_DOWN) + (MASTER_BONE_Z,)
ORIGIN = {"case": (0.0, 0.0, 0.0), "lid": (X0, YP, 0.0), "console": (XR, Y0, 0.0), "psu": (PSU_X0, YF, -0.34), "master-faders": MASTER_O}
RIG = [
    {"id": "case", "parent": None, "title": T("Base tray of the flight case with foam, handles, latches and cables", "Bodenwanne des Flightcase mit Schaumstoff, Griffen, Verschlüssen und Kabeln"), "x": 0.0, "y": 0.0, "angleDeg": 0, "lengthM": 0.47, "joint": {"type": "fixed"},
     "mass": {"kg": 16.0, "comX": 0.0, "comY": 0.06, "distribution": "point", "source": "authored-estimate", "reference": "flight-case-catalogue"}},
    {"id": "lid", "parent": "case", "title": T("Hinged lid of the flight case, standing open on its stop hinges at rest", "Klappdeckel des Flightcase, in Ruhe offen an den Anschlagscharnieren stehend"), "x": X0, "y": YP, "angleDeg": OPEN_DEG, "lengthM": X1 - X0,
     "joint": {"type": "revolute", "minDeg": -OPEN_DEG, "maxDeg": 5}, "mass": {"kg": 13.0, "comX": 0.47, "comY": 0.095, "distribution": "point", "source": "authored-estimate", "reference": "flight-case-catalogue"}},
    {"id": "console", "parent": "case", "title": T("24-channel analogue mixing desk, from its rear panel to the armrest", "24-Kanal-Analogmischpult, von der Rückwand bis zur Handauflage"), "x": XR, "y": Y0, "angleDeg": 0, "lengthM": XF - XR, "joint": {"type": "fixed"},
     "mass": {"kg": 26.0, "comX": 0.28, "comY": 0.07, "distribution": "point", "source": "authored-estimate", "reference": "console-catalogue"}},
    {"id": "master-faders", "parent": "console", "title": T("Caps of the two master faders, sliding 100 mm up the panel", "Kappen der beiden Summenfader, 100 mm die Platte hinauf verschiebbar"), "x": r5(MASTER_O[0] - XR), "y": r5(MASTER_O[1] - Y0), "z": r5(MASTER_BONE_Z), "angleDeg": 0, "lengthM": 0.012,
     "joint": {"type": "prismatic", "axisDeg": round(SLOPE_UP_DEG, 3), "minM": 0.0, "maxM": 0.1}},
    {"id": "psu", "parent": "case", "title": T("External power supply in the rear compartment", "Externes Netzteil im hinteren Kabelfach"), "x": PSU_X0, "y": YF, "z": -0.34, "angleDeg": 0, "lengthM": PSU_X1 - PSU_X0, "joint": {"type": "fixed"},
     "mass": {"kg": 6.5, "comX": 0.11, "comY": 0.04, "distribution": "point", "source": "authored-estimate", "reference": "console-catalogue"}},
]


def loc(bone, p):
    """🏠️ A point in the frame of a bone; lid points are given where they lie with the lid shut, which is the frame of the lid."""
    o = ORIGIN[bone]
    return [r5(p[0] - o[0]), r5(p[1] - o[1]), r5(p[2] - o[2])]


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
    """🧭️ Two unit vectors perpendicular to an axis."""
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
    """📦️ A box between two corners."""
    s = base(sid, bone, "box", material, role, tone, extra)
    s["size"] = [r5(x1 - x0), r5(y1 - y0), r5(z1 - z0)]
    if r > 0:
        s["cornerRadius"] = r
    s["transform"] = {"translation": loc(bone, ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2))}
    return s, [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]


def turned(sid, bone, material, role, tone, p0, p1, profile, **extra):
    """⚙️ A turned part: the [axial, radial] profile about the axis from `p0` towards `p1`; a number is a plain cylinder of that radius."""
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
        for j in range(16):
            t = 2 * math.pi * j / 16
            pts.append(tuple(c[i] + rad * (math.cos(t) * e1[i] + math.sin(t) * e2[i]) for i in range(3)))
    return s, pts


def ball(sid, bone, material, role, tone, c, r, **extra):
    """🔮️ A sphere about a point."""
    s = base(sid, bone, "ellipsoid", material, role, tone, extra)
    s["radii"] = [r, r, r]
    s["transform"] = {"translation": loc(bone, c)}
    pts = []
    for i in range(-4, 5):
        la = math.pi * i / 8
        for j in range(16):
            lo = 2 * math.pi * j / 16
            pts.append((c[0] + r * math.cos(la) * math.cos(lo), c[1] + r * math.sin(la), c[2] + r * math.cos(la) * math.sin(lo)))
    return s, pts


def corner_cap(sid, bone, material, role, tone, c, out, r, cut, **extra):
    """🪖️ A pressed ball corner: the part of a sphere of radius `r` about `c` that lies more than `cut` out along the body diagonal `out` (signs of x, y, z), so that it wraps the outer corner and never reaches the inside of the shell."""
    axis = unit(out)
    n = 8
    a0 = math.acos(cut / r)
    profile = [(0.0, 0.0)] + [(r * math.cos(a0 * (1 - i / n)) - cut, r * math.sin(a0 * (1 - i / n))) for i in range(n)] + [(r - cut, 0.0)]
    p0 = tuple(c[i] + axis[i] * cut for i in range(3))
    return turned(sid, bone, material, role, tone, p0, tuple(c[i] + axis[i] * r for i in range(3)), profile, **extra)


def cord(sid, bone, material, role, tone, p0, p1, r, **extra):
    """〰️ A cable run: the capsule between two points."""
    s = base(sid, bone, "capsule", material, role, tone, extra)
    s["p0"], s["p1"], s["r0"], s["r1"] = loc(bone, p0), loc(bone, p1), r, r
    pts = []
    for c in (p0, p1):
        pts += ball("", "case", "", "", 0, c, r)[1]
    return s, pts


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


def prism_z(sid, bone, material, role, tone, side, z0, z1, hole=None, **extra):
    """🧇️ A prism along the length of the desk: the side polygon (x, y) pushed from `z0` to `z1`."""
    o = ORIGIN[bone]
    s = base(sid, bone, "extrude", material, role, tone, extra)
    s["plane"] = "xy"
    to = lambda q: [(x - o[0], y - o[1]) for x, y in q]
    s["profile"] = [[r5(a), r5(b)] for a, b in ccw(to(side))]
    if hole:
        s["holes"] = [[[r5(a), r5(b)] for a, b in reversed(ccw(to(hole)))]]
    s["from"], s["to"] = r5(z0 - o[2]), r5(z1 - o[2])
    return s, [(x, y, z) for x, y in side for z in (z0, z1)]


def on_slope(sid, bone, material, role, tone, s0, s1, n0, n1, z0, z1, **extra):
    """🎛️ A block standing on the sloped panel: from `s0` to `s1` down the slope, `n0` to `n1` proud of it, `z0` to `z1` along the desk."""
    return prism_z(sid, bone, material, role, tone, [panel(s0, n0), panel(s1, n0), panel(s1, n1), panel(s0, n1)], z0, z1, **extra)


def rect(x0, x1, z0, z1):
    """⬛️ A rectangle as a ring."""
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def circle(cx, cy, r, n=20):
    """⭕️ A polygon around a circle."""
    return [(cx + r * math.cos(2 * math.pi * i / n), cy + r * math.sin(2 * math.pi * i / n)) for i in range(n)]


def P(made, region, views="efp", along=None, hatch=None, struct=None, role2d=None, tone2d=None, custom=None, over=None, nearest=False, pen=None):
    """🧩️ One part: its body solid, the sample points of every copy at rest, its thermal region, the views it is drawn in and its structural labels. `along` = (count, step) repeats it; `over` lifts its paint order in a view; `nearest` draws only the nearest copy in the side elevation; `pen` is the outline pen in mm where the pen of the role would hide the fill."""
    solid, pts = made
    bone = solid["bone"]
    shut = [pts]
    if along:
        count, step = along
        solid["repeat"] = {"count": count, "translation": [r5(c) for c in step]}
        shut = [[(p[0] + step[0] * k, p[1] + step[1] * k, p[2] + step[2] * k) for p in pts] for k in range(count)]
    copies = [[opened(p) for p in c] for c in shut] if bone == "lid" else shut
    return {"solid": solid, "copies": copies, "shut": shut, "region": region, "views": views, "hatch": hatch, "struct": struct or [], "role2d": role2d, "tone2d": tone2d, "custom": custom or {}, "over": over or {}, "nearest": nearest, "pen": pen}


KNOB = [(0, 0), (0, 0.0075), (0.003, 0.0075), (0.004, 0.0065), (0.015, 0.006), (0.015, 0)]
BIG_KNOB = [(0, 0), (0, 0.012), (0.004, 0.012), (0.005, 0.0105), (0.017, 0.010), (0.017, 0)]
CONTROLS_OVER = {"front": 2.2, "plan": 2.0}
CHASSIS_SIDE = [(XR, Y0), (XF, Y0), (XF, 0.125), (0.40, 0.125), SLOPE_B, SLOPE_A]
CHEEK_SIDE = [(XR - 0.008, Y0), (XF + 0.008, Y0), (XF + 0.008, 0.143), (0.40, 0.149), (XR - 0.008, 0.2405)]


def knob(sid, s, z, profile=KNOB, tone=0.62, n=None):
    """🔘️ A turned knob standing on the panel at `s` down the slope."""
    a, b = panel(s), panel(s, profile[-1][0])
    return turned(sid, "console", "knob-abs", "detail", tone, (a[0], a[1], z), (b[0], b[1], z), profile)


def case_parts(s):
    """🧳️ The flight case at scale 1:s: tray, lid, foam and fittings."""
    parts = []
    lam, tone = "case-laminate", 0.18
    if s == 50:
        parts.append(P(box("tray-floor", "case", lam, "body", tone, X0, X1, YB, YF, Z0, Z1), "case", struct=[("case", "member")]))
        for name, x0, x1, z0, z1 in (("front", X1 - WALL, X1, Z0, Z1), ("rear", X0, X0 + WALL, Z0, Z1), ("end-r", X0 + WALL, X1 - WALL, Z0, Z0 + WALL), ("end-l", X0 + WALL, X1 - WALL, Z1 - WALL, Z1)):
            parts.append(P(box(f"tray-wall-{name}", "case", lam, "body", tone, x0, x1, YF, YP, z0, z1), "case", struct=[("case", "member")]))
        parts.append(P(box("lid-top", "lid", lam, "body", tone, X0, X1, YT - WALL, YT, Z0, Z1), "case", struct=[("lid", "member")]))
        for name, x0, x1, z0, z1 in (("front", X1 - WALL, X1, Z0, Z1), ("rear", X0, X0 + WALL, Z0, Z1), ("end-r", X0 + WALL, X1 - WALL, Z0, Z0 + WALL), ("end-l", X0 + WALL, X1 - WALL, Z1 - WALL, Z1)):
            parts.append(P(box(f"lid-wall-{name}", "lid", lam, "body", tone, x0, x1, YP, YT - WALL, z0, z1), "case", struct=[("lid", "member")]))
        parts.append(P(turned("tray-feet-r", "case", "rubber", "detail", 0.08, (-0.38, 0.0, -0.44), (-0.38, YB, -0.44), 0.02), "case", along=(2, (0.76, 0.0, 0.0))))
        parts.append(P(turned("tray-feet-l", "case", "rubber", "detail", 0.08, (-0.38, 0.0, 0.44), (-0.38, YB, 0.44), 0.02), "case", along=(2, (0.76, 0.0, 0.0))))
        inset, rad, cut = 0.010, 0.018, 0.0004
        for name, bone, x, out_x, y, out_y, ends in (("tray-corner-rear", "case", X0 + inset, -1, YB + inset, -1, "rl"), ("tray-corner-front", "case", X1 - inset, 1, YB + inset, -1, "rl"), ("lid-corner-rear", "lid", X0 + inset, -1, YT - inset, 1, "rl"), ("lid-corner-front", "lid", X1 - inset, 1, YT - inset, 1, "l")):
            for end in ends:
                z, out_z = (Z0 + inset, -1) if end == "r" else (Z1 - inset, 1)
                parts.append(P(corner_cap(f"{name}-{end}", bone, "zinc-steel", "detail", 0.7, (x, y, z), (out_x, out_y, out_z), rad, cut), "case", over={"plan": -1.0} if bone == "case" else None))
        parts.append(P(turned("hinge-r", "case", "zinc-steel", "detail", 0.6, (X0, YP, -0.36), (X0, YP, -0.24), 0.009), "case", struct=[("lid", "joint")]))
        parts.append(P(turned("hinge-l", "case", "zinc-steel", "detail", 0.6, (X0, YP, 0.24), (X0, YP, 0.36), 0.009), "case", struct=[("lid", "joint")]))
        for name, z, t in (("r", -0.30, 0.82), ("l", 0.30, 0.6)):
            parts.append(P(box(f"latch-front-{name}", "case", "zinc-steel", "detail", t, X1, X1 + 0.008, 0.062, YP, z - 0.05, z + 0.05), "case"))
            parts.append(P(box(f"catch-front-{name}", "lid", "zinc-steel", "detail", t, X1, X1 + 0.008, YP, 0.170, z - 0.05, z + 0.05), "case"))
        for name, z0, z1 in (("r", Z0 - 0.008, Z0), ("l", Z1, Z1 + 0.008)):
            parts.append(P(box(f"latch-end-{name}", "case", "zinc-steel", "detail", 0.6, 0.25, 0.35, 0.062, YP, z0, z1), "case"))
            parts.append(P(box(f"catch-end-{name}", "lid", "zinc-steel", "detail", 0.6, 0.25, 0.35, YP, 0.170, z0, z1), "case"))
            parts.append(P(box(f"handle-{name}", "case", "zinc-steel", "detail", 0.55, -0.08, 0.08, 0.032, 0.132, z0, z1), "case"))
        parts.append(P(box("foam-plinth", "case", "pe-foam", "body", 0.42, XR, X1 - WALL, YF, Y0, -0.48, 0.48), "foam", hatch="foam", struct=[("case", "member")]))
        for name, z0, z1 in (("r", -0.52, -0.48), ("l", 0.48, 0.52)):
            parts.append(P(box(f"foam-end-{name}", "case", "pe-foam", "body", 0.42, XR - 0.008, X1 - WALL, YF, 0.132, z0, z1), "foam", hatch="foam"))
        parts.append(P(box("lid-foam", "lid", "pe-foam", "body", 0.42, X0 + WALL, X1 - WALL, YT - WALL - 0.03, YT - WALL, Z0 + WALL, Z1 - WALL), "foam", hatch="foam"))
        parts.append(P(box("lid-pocket", "lid", "tape", "texture", 0.85, 0.13, 0.33, YT - WALL - 0.032, YT - WALL - 0.03, -0.20, 0.10, texture=True), "foam", views=""))
        parts.append(P(box("tray-tape", "case", "tape", "texture", 0.85, X1, X1 + 0.001, 0.07, 0.10, -0.12, 0.10, texture=True), "case", views=""))
        return parts
    ring_out, ring_in = rect(X0, X1, Z0, Z1), rect(X0 + WALL, X1 - WALL, Z0 + WALL, Z1 - WALL)
    plan_ring = {"plan": [{"kind": "path", "d": " ".join("M " + " L ".join(f"{r5(a)} {r5(b)}" for a, b in ring) + " Z" for ring in (ring_out, list(reversed(ring_in))))}]}
    thin = {} if s == 100 else {"sheet": True}
    parts.append(P(box("tray-floor", "case", lam, "body", tone, X0, X1, 0.0, YF, Z0, Z1, **thin), "case", struct=[("case", "member")]))
    parts.append(P(prism_y("tray-walls", "case", lam, "body", tone, ring_out, YF, YP, hole=ring_in), "case", custom=plan_ring, struct=[("case", "member")]))
    parts.append(P(box("lid-top", "lid", lam, "body", tone, X0, X1, YT - WALL, YT, Z0, Z1, sheet=True), "case", struct=[("lid", "member")]))
    strips = [("rear", 0.0, WALL, Z0, Z1), ("front", X1 - X0 - WALL, X1 - X0, Z0, Z1), ("end-r", 0.0, X1 - X0, Z0, Z0 + max(WALL, FEATURE[s] / 3)), ("end-l", 0.0, X1 - X0, Z1 - max(WALL, FEATURE[s] / 3), Z1)]
    lid_front = {"front": [{"sfx": name, "kind": "poly", "points": [[r5(u0), 0.0], [r5(u1), 0.0], [r5(u1), r5(LID_H - WALL)], [r5(u0), r5(LID_H - WALL)]], "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": r5(z0), "z1": r5(z1)}} for name, u0, u1, z0, z1 in strips]}
    parts.append(P(prism_y("lid-walls", "lid", lam, "body", tone, ring_out, YP, YT - WALL, hole=ring_in), "case", custom=lid_front, struct=[("lid", "member")]))
    parts.append(P(box("lid-foam", "lid", "pe-foam", "body", 0.42, X0 + WALL, X1 - WALL, YT - WALL - 0.03, YT - WALL, Z0 + WALL, Z1 - WALL, **({} if s == 100 else {"sheet": True})), "foam", hatch="foam" if s == 100 else None))
    if s == 500:
        return parts
    parts.append(P(box("foam-plinth", "case", "pe-foam", "body", 0.42, XR, X1 - WALL, YF, Y0, -0.48 if s == 100 else -0.52, 0.48 if s == 100 else 0.52), "foam", struct=[("case", "member")]))
    if s == 100:
        for name, z0, z1 in (("r", -0.52, -0.48), ("l", 0.48, 0.52)):
            parts.append(P(box(f"foam-end-{name}", "case", "pe-foam", "body", 0.42, XR, X1 - WALL, YF, 0.132, z0, z1), "foam", hatch="foam"))
    return parts


def console_parts(s):
    """🎚️ The mixing desk at scale 1:s."""
    c = "console"
    parts = []
    if s == 500:
        side = [(XR, YF), (X1 - WALL, YF), (X1 - WALL, 0.137), (XR, 0.227)]
        parts.append(P(prism_z("console-chassis", c, "panel-steel", "body", 0.3, side, -0.52, 0.52), "console"))
        return parts
    if s == 200:
        side = [(XR, Y0), (XF, Y0), (XF, 0.137), SLOPE_A]
        parts.append(P(prism_z("console-chassis", c, "panel-steel", "body", 0.3, side, -0.48, 0.48), "console"))
        return parts
    side = CHASSIS_SIDE if s == 50 else [(XR, Y0), (XF, Y0), (XF, 0.137), SLOPE_B, SLOPE_A]
    parts.append(P(prism_z("console-chassis", c, "panel-steel", "body", 0.3, side, -CZ, CZ), "console"))
    for name, z0, z1 in (("r", -CZ - CHEEK, -CZ), ("l", CZ, CZ + CHEEK)):
        parts.append(P(prism_z(f"console-cheek-{name}", c, "cheek-abs", "body", 0.12, CHEEK_SIDE, z0, z1), "console"))
    if s == 100:
        for j, row in enumerate(KNOB_ROWS):
            parts.append(P(on_slope(f"knob-bar-{j + 1}", c, "knob-abs", "detail", 0.62, row - 0.008, row + 0.008, 0.0, 0.016, -CZ + 0.007, MASTER_Z0 - 0.007), "console", views="p", over=CONTROLS_OVER, role2d="detail"))
        for j, row in enumerate((0.075, 0.141, 0.215)):
            parts.append(P(on_slope(f"master-knob-bar-{j + 1}", c, "knob-abs", "detail", 0.7, row - 0.008, row + 0.008, 0.0, 0.016, MZ[0] - 0.008, MZ[5] + 0.008), "console", views="p", over=CONTROLS_OVER, role2d="detail"))
        parts.append(P(on_slope("fader-bar", c, "knob-abs", "detail", 0.2, 0.468, 0.490, 0.0, 0.015, -CZ + 0.009, MASTER_Z0 - 0.009), "console", views="fp", over=CONTROLS_OVER, role2d="detail"))
        parts.append(P(on_slope("group-fader-bar", c, "knob-abs", "detail", 0.2, 0.468, 0.490, 0.0, 0.015, MZ[0] - 0.008, MZ[3] + 0.008), "console", views="fp", over=CONTROLS_OVER, role2d="detail"))
        parts.append(P(on_slope("master-fader-bar", "master-faders", "knob-abs", "detail", 0.85, FADER_DOWN - 0.011, FADER_DOWN + 0.011, 0.0, 0.015, MZ[4] - 0.008, MZ[5] + 0.008), "console", views="fp", over=CONTROLS_OVER, role2d="detail"))
        return parts
    parts.append(P(box("console-armrest", c, "armrest-vinyl", "body", 0.1, 0.40, 0.452, 0.125, 0.139, -CZ, CZ, 0.005), "console"))
    for j, row in enumerate(KNOB_ROWS):
        tone = 0.62 if j in (0, 9) else (0.5 if j < 5 else 0.75)
        if j == MISSING_KNOB[0]:
            k = MISSING_KNOB[1]
            parts.append(P(knob(f"knobs-row-{j + 1}-a", row, ZC0, tone=tone), "console", views="efp", along=(k, (0.0, 0.0, PITCH)), over=CONTROLS_OVER, nearest=True))
            parts.append(P(knob(f"knobs-row-{j + 1}-b", row, ZC0 + PITCH * (k + 1), tone=tone), "console", views="fp", along=(CHANNELS - k - 1, (0.0, 0.0, PITCH)), over=CONTROLS_OVER))
            a, b = panel(row), panel(row, 0.010)
            parts.append(P(turned("bare-shaft", c, "zinc-steel", "detail", 0.8, (a[0], a[1], ZC0 + PITCH * k), (b[0], b[1], ZC0 + PITCH * k), 0.004), "console", views="fp", over=CONTROLS_OVER))
        else:
            parts.append(P(knob(f"knobs-row-{j + 1}", row, ZC0, tone=tone), "console", views="efp", along=(CHANNELS, (0.0, 0.0, PITCH)), over=CONTROLS_OVER, nearest=True))
    parts.append(P(on_slope("mute-buttons", c, "knob-abs", "detail", 0.8, MUTE_S - 0.006, MUTE_S + 0.006, 0.0, 0.008, ZC0 - 0.007, ZC0 + 0.007), "console", views="fp", along=(CHANNELS, (0.0, 0.0, PITCH)), over=CONTROLS_OVER))
    for i, fs in enumerate(FADER_S):
        z = ZC0 + PITCH * i
        if i == MISSING_CAP:
            parts.append(P(on_slope(f"fader-stem-{i + 1}", c, "zinc-steel", "detail", 0.8, fs - 0.004, fs + 0.004, 0.0, 0.009, z - 0.004, z + 0.004), "console", views="fp", over=CONTROLS_OVER))
            continue
        parts.append(P(on_slope(f"fader-cap-{i + 1}", c, "knob-abs", "detail", 0.92 if i == REPLACED_CAP else 0.2, fs - 0.011, fs + 0.011, 0.0, 0.011, z - 0.006, z + 0.006), "console", views="efp" if i == 0 else "fp", over=CONTROLS_OVER, pen=0.1 if i == REPLACED_CAP else None))
    for j, row in enumerate((0.075, 0.141, 0.215)):
        parts.append(P(knob(f"master-knobs-row-{j + 1}", row, MZ[0], tone=0.7), "console", views="fp", along=(6, (0.0, 0.0, MASTER_PITCH)), over=CONTROLS_OVER))
    parts.append(P(knob("master-big-knobs", 0.305, MZ[1], BIG_KNOB, tone=0.8), "console", views="fp", along=(2, (0.0, 0.0, 0.07)), over=CONTROLS_OVER))
    for j in range(4):
        parts.append(P(on_slope(f"group-fader-cap-{j + 1}", c, "knob-abs", "detail", 0.2, GROUP_S[j] - 0.011, GROUP_S[j] + 0.011, 0.0, 0.011, MZ[j] - 0.006, MZ[j] + 0.006), "console", views="fp", over=CONTROLS_OVER))
    parts.append(P(on_slope("master-fader-caps", "master-faders", "knob-abs", "detail", 0.85, FADER_DOWN - 0.011, FADER_DOWN + 0.011, 0.0, 0.011, MZ[4] - 0.006, MZ[4] + 0.006), "console", views="fp", along=(2, (0.0, 0.0, MASTER_PITCH)), over=CONTROLS_OVER))
    a, b = panel(0.552, 0.0), panel(0.572, 0.001)
    parts.append(P(on_slope("scribble-tape", c, "tape", "texture", 0.9, 0.552, 0.572, 0.0, 0.001, -CZ + 0.004, 0.15, texture=True), "console", views=""))
    return parts


def psu_parts(s):
    """🔌️ The external power supply and the cables in the rear compartment at scale 1:s."""
    parts = []
    y_run = YF + LINK_R
    if s == 500:
        parts.append(P(box("psu-body", "psu", "psu-steel", "body", 0.25, -0.45, -0.20, YF, 0.112, -0.50, -0.20), "psu", struct=[]))
        parts.append(P(cord("link-run", "case", "cable-rubber", "body", 0.1, (-0.30, y_run, -0.20), (XR, y_run, 0.38), LINK_R, slender=True), "cables"))
        return parts
    if s == 200:
        parts.append(P(box("psu-body", "psu", "psu-steel", "body", 0.25, PSU_X0, PSU_X1, YF, PSU_Y1, PSU_Z0, PSU_Z1), "psu"))
        parts.append(P(cord("link-run", "case", "cable-rubber", "body", 0.1, (-0.24, y_run, PSU_Z1), (XR, y_run, 0.40), LINK_R, slender=True), "cables"))
        return parts
    parts.append(P(box("psu-body", "psu", "psu-steel", "body", 0.25, PSU_X0, PSU_X1, YF, PSU_Y1, PSU_Z0, PSU_Z1 - (0.004 if s == 50 else 0.0)), "psu"))
    n = 16 if s == 50 else 8
    for name, cz, big, tube in (("link", LINK_COIL_Z, 0.085, 0.012), ("mains", MAINS_COIL_Z, 0.07, 0.010)):
        tube_s = tube if s == 50 else tube + 0.0005
        loop = [(tube_s + tube_s * math.cos(2 * math.pi * i / n), big + tube_s * math.sin(2 * math.pi * i / n)) for i in range(n)]
        loop.append(loop[0])
        ring = {"plan": [{"kind": "path", "d": " ".join("M " + " L ".join(f"{r5(px)} {r5(pz)}" for px, pz in r_) + " Z" for r_ in (circle(COIL_X, cz, big + tube_s, 28), list(reversed(circle(COIL_X, cz, big - tube_s, 28)))))}]}
        parts.append(P(turned(f"{name}-coil", "case", "cable-rubber", "body", 0.1, (COIL_X, YF, cz), (COIL_X, YF + 2 * tube_s, cz), loop), "cables", custom=ring))
    if s == 100:
        parts.append(P(cord("link-run", "case", "cable-rubber", "body", 0.1, (-0.24, y_run, PSU_Z1), (XR, y_run + 0.03, 0.40), LINK_R, slender=True), "cables"))
        return parts
    parts.append(P(box("psu-panel", "psu", "psu-alu", "detail", 0.55, PSU_X0, PSU_X1, YF, PSU_Y1, PSU_Z1 - 0.004, PSU_Z1, sheet=True), "psu", views="p"))
    parts.append(P(cord("link-run", "case", "cable-rubber", "body", 0.1, (-0.24, y_run, PSU_Z1), (-0.20, y_run, 0.40), LINK_R, slender=True), "cables"))
    parts.append(P(cord("link-rise", "case", "cable-rubber", "body", 0.1, (-0.20, y_run, 0.40), (XR, 0.10, 0.40), LINK_R), "cables", views="p"))
    parts.append(P(box("mains-plug", "case", "knob-abs", "detail", 0.12, -0.42, -0.38, YF, YF + 0.036, 0.43, 0.48, 0.006), "cables", views="p"))
    return parts


PARTS = {}


def all_parts(s):
    """🗃️ Every part of the asset at scale 1:s."""
    if s not in PARTS:
        PARTS[s] = case_parts(s) + console_parts(s) + psu_parts(s)
    return PARTS[s]


VIEW_SCORE = {"elevation": lambda pts: -min(p[2] for p in pts), "front": lambda pts: max(p[0] for p in pts), "plan": lambda pts: max(p[1] for p in pts)}


def shapes_of_part(part, scale, counters):
    """✏️ The filled outline of every copy of one part in the side elevation, the front elevation and the plan; lid parts are solids of their profile so that they close with the lid."""
    s = part["solid"]
    bone = s["bone"]
    o = ORIGIN[bone]
    out = {"elevation": [], "front": [], "plan": []}
    role = part["role2d"] or ("detail" if s["role"] == "detail" and scale == 50 else "body")
    tone = part["tone2d"] if part["tone2d"] is not None else s["tone"]
    for view, key in (("elevation", "e"), ("front", "f"), ("plan", "p")):
        if key not in part["views"]:
            continue
        order = list(range(len(part["copies"])))
        if view == "elevation" and part["nearest"]:
            order = [min(order, key=lambda k: min(p[2] for p in part["copies"][k]))]
        for index in order:
            world, shut = part["copies"][index], part["shut"][index]
            sid = s["id"] if len(part["copies"]) == 1 else f"{s['id']}-{index + 1}"
            counters[view] += 1
            depth = round(3.0 + VIEW_SCORE[view](world) * (2.0 if view != "plan" else 1.0) + part["over"].get(view, 0.0) + (5.0 if bone == "lid" and view == "plan" else 0.0) + counters[view] * 1e-4, 4)
            shape = {"id": sid, "bone": bone, "role": role, "z": depth, "filled": True, "tone": tone, "material": s["material"], "region": part["region"]}
            if part["pen"] is not None:
                shape["penMm"] = part["pen"]
            if part["hatch"] and view != "elevation":
                shape["hatch"] = part["hatch"]
            local = [[r5(a), r5(b)] for a, b in hull([(p[0] - o[0], p[1] - o[1]) for p in shut])]
            if part["custom"].get(view):
                for extra in part["custom"][view]:
                    one = dict(shape)
                    one.update({k: v for k, v in extra.items() if k != "sfx"})
                    if "sfx" in extra:
                        one["id"] = f"{sid}-{extra['sfx']}"
                    out[view].append(one)
                continue
            if view == "elevation":
                ring = local
            elif bone == "lid":
                ring = local
                shape["solid"] = {"kind": "extruded", "sweep": "w", "z0": r5(min(p[2] for p in shut)), "z1": r5(max(p[2] for p in shut))}
            elif view == "front":
                ring = [[r5(a), r5(b)] for a, b in hull([(p[2], p[1]) for p in world])]
            else:
                ring = [[r5(a), r5(b)] for a, b in hull([(p[0], p[2]) for p in world])]
            shape.update({"kind": "poly", "points": ring, "closed": True})
            out[view].append(shape)
    return out


def stroke(sid, bone, role, z, pts, region, material, tone=0.3, closed=False, filled=False, pen=None, hatch=None, solid=None):
    """〰️ A hand-drawn stroke or patch; with `solid` (z0, z1) it is a profile of the lid that turns with it."""
    d = {"id": sid, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone, "region": region, "material": material, "kind": "poly", "points": [[r5(p[0]), r5(p[1])] for p in pts], "closed": closed}
    if pen is not None:
        d["penMm"] = pen
    if hatch:
        d["hatch"] = hatch
    if solid:
        d["solid"] = {"kind": "extruded", "sweep": "w", "z0": solid[0], "z1": solid[1]}
    return d


def detail_strokes(scale):
    """🖊️ The hand-drawn inner line work of one scale, view by view: edge profiles, latches, handles, the control surface, wear and tape."""
    out = {"elevation": [], "front": [], "plan": []}
    e, f, p = out["elevation"], out["front"], out["plan"]
    lam, alu, zn = "case-laminate", "aluminium", "zinc-steel"
    C = lambda pts: [(x - XR, y - Y0) for x, y in pts]
    if scale == 500:
        p.append(stroke("control-surface", "console", "body", 6.0, rect(-0.13, 0.38, -0.45, 0.45), "console", "panel-steel", tone=0.5, closed=True, filled=True))
        e.append(stroke("handle-recess", "case", "body", 8.0, rect(-0.08, 0.08, 0.035, 0.125), "case", zn, tone=0.05, closed=True, filled=True))
        f.append(stroke("control-surface", "console", "body", 5.0, rect(-0.45, 0.45, 0.150, 0.222), "console", "knob-abs", tone=0.5, closed=True, filled=True))
        return out
    if scale == 200:
        e.append(stroke("handle-recess", "case", "detail", 8.0, rect(-0.08, 0.08, 0.04, 0.125), "case", zn, tone=0.05, closed=True, filled=True))
        e.append(stroke("tray-end-edge", "case", "detail", 8.01, [(X0, 0.04), (X1, 0.04)], "case", alu, tone=0.6))
        e.append(stroke("lid-end-edge", "lid", "detail", 8.02, [(0.0, 0.03), (0.94, 0.03)], "case", alu, tone=0.6))
        e.append(stroke("lid-end-top-edge", "lid", "detail", 8.03, [(0.0, 0.12), (0.94, 0.12)], "case", alu, tone=0.6))
        for name, z in (("r", -0.30), ("l", 0.30)):
            f.append(stroke(f"latch-front-{name}", "case", "detail", 8.0, rect(z - 0.05, z + 0.05, 0.062, YP), "case", zn, tone=0.7, closed=True, filled=True))
        f.append(stroke("tray-front-edge", "case", "detail", 8.01, [(Z0, 0.04), (Z1, 0.04)], "case", alu, tone=0.6))
        f.append(stroke("knob-field", "console", "detail", 5.0, rect(-0.44, MASTER_Z0 - 0.01, 0.165, 0.222), "console", "knob-abs", tone=0.55, closed=True, filled=True))
        f.append(stroke("master-field", "console", "detail", 5.01, rect(MASTER_Z0 + 0.01, 0.44, 0.165, 0.222), "console", "knob-abs", tone=0.7, closed=True, filled=True))
        f.append(stroke("lid-foam-field", "lid", "detail", 2.3, [(0.06, 0.10), (0.88, 0.10), (0.88, 0.139), (0.06, 0.139)], "foam", "pe-foam", tone=0.5, closed=True, filled=True, solid=(-0.46, 0.46)))
        p.append(stroke("knob-field", "console", "detail", 6.0, rect(-0.14, 0.20, -0.44, MASTER_Z0 - 0.01), "console", "knob-abs", tone=0.55, closed=True, filled=True))
        p.append(stroke("fader-field", "console", "detail", 6.01, rect(0.245, 0.375, -0.44, MASTER_Z0 - 0.01), "console", "knob-abs", tone=0.15, closed=True, filled=True))
        p.append(stroke("master-field", "console", "detail", 6.02, rect(-0.14, 0.375, MASTER_Z0 + 0.01, 0.44), "console", "knob-abs", tone=0.7, closed=True, filled=True))
        p.append(stroke("armrest", "console", "detail", 6.03, rect(0.40, 0.45, -0.45, 0.45), "console", "armrest-vinyl", tone=0.1, closed=True, filled=True))
        return out
    fine = scale == 50
    e.append(stroke("handle-recess", "case", "detail", 8.0, rect(-0.065, 0.065, 0.047, 0.117), "case", zn, tone=0.05, closed=True, filled=True))
    e.append(stroke("handle-bar", "case", "detail", 8.01, [(-0.05, 0.085), (0.05, 0.085)], "case", zn, tone=0.7))
    e.append(stroke("tray-end-bottom-edge", "case", "detail", 8.02, [(X0, YB + 0.03), (X1, YB + 0.03)], "case", alu, tone=0.65))
    e.append(stroke("tray-end-closing-profile", "case", "detail", 8.03, [(X0, YP - 0.02), (X1, YP - 0.02)], "case", alu, tone=0.65))
    e.append(stroke("lid-end-closing-profile", "lid", "detail", 8.04, [(0.0, 0.02), (0.94, 0.02)], "case", alu, tone=0.65))
    e.append(stroke("lid-end-top-edge", "lid", "detail", 8.05, [(0.0, LID_H - 0.03), (0.94, LID_H - 0.03)], "case", alu, tone=0.65))
    e.append(stroke("latch-end-butterfly", "case", "detail", 8.06, circle(0.30, 0.105, 0.026, 16), "case", zn, tone=0.3, closed=True))
    e.append(stroke("lid-label", "lid", "texture", 8.07, [(0.50, 0.05), (0.63, 0.05), (0.63, 0.095), (0.50, 0.095)], "case", "tape", tone=0.85, closed=True, filled=True))
    e.append(stroke("cheek-seam", "console", "detail", 8.08, C([(XR, 0.2315), (0.40, 0.1415), (XF, 0.136)]), "console", "cheek-abs", tone=0.45))
    for name, z in (("r", -0.30), ("l", 0.30)):
        f.append(stroke(f"latch-front-{name}-butterfly", "case", "detail", 8.0 + (0.001 if z > 0 else 0), circle(z, 0.105, 0.026, 16), "case", zn, tone=0.3, closed=True))
    f.append(stroke("tray-front-bottom-edge", "case", "detail", 8.01, [(Z0, YB + 0.03), (Z1, YB + 0.03)], "case", alu, tone=0.65))
    f.append(stroke("tray-front-closing-profile", "case", "detail", 8.02, [(Z0, YP - 0.02), (Z1, YP - 0.02)], "case", alu, tone=0.65))
    f.append(stroke("tray-front-tape", "case", "texture", 8.03, [(-0.12, 0.07), (0.085, 0.07), (0.10, 0.082), (0.088, 0.10), (-0.12, 0.10)], "case", "tape", tone=0.85, closed=True, filled=True))
    f.append(stroke("lid-pocket", "lid", "texture", 2.4, [(0.13, 0.086), (0.33, 0.086), (0.33, 0.108), (0.13, 0.108)], "foam", "tape", tone=0.85, closed=True, filled=True, solid=(-0.20, 0.10)))
    f.append(stroke("lid-inner-rim", "lid", "detail", 2.41, [(0.03, 0.10), (0.91, 0.10), (0.91, 0.109), (0.03, 0.109)], "case", alu, tone=0.6, closed=True, solid=(-0.50, 0.50)))
    p.append(stroke("master-boundary", "console", "detail", 6.0, [(XR + 0.004, MASTER_Z0), (0.398, MASTER_Z0)], "console", "panel-steel", tone=0.6))
    p.append(stroke("scribble-strip", "console", "texture", 6.01, [(panel(0.552)[0], -CZ + 0.004), (panel(0.572)[0], -CZ + 0.004), (panel(0.572)[0], 0.142), (panel(0.562)[0], 0.153), (panel(0.552)[0], 0.146)], "console", "tape", tone=0.9, closed=True, filled=True))
    for k, z in enumerate((MZ[1] - 0.012, MZ[3])):
        p.append(stroke(f"level-meter-{k + 1}", "console", "detail", 6.02 + k * 0.001, rect(panel(0.015)[0], panel(0.055)[0], z, z + 0.012), "console", "panel-steel", tone=0.05, closed=True, filled=True))
    p.append(stroke("tray-inner-rim", "case", "detail", 6.03, rect(X0 + 0.005, X1 - 0.005, Z0 + 0.005, Z1 - 0.005), "case", alu, tone=0.65, closed=True))
    for k in range(3 if not fine else 6):
        x = -0.42 + (0.03 if fine else 0.06) * k
        p.append(stroke(f"psu-vent-slot-{k + 1}", "psu", "texture", 6.04 + k * 0.001, [(x, -0.46), (x, -0.30)], "psu", "psu-steel", tone=0.05))
    if not fine:
        top = panel(0.027, 0.016)[1]
        f.append(stroke("knob-field", "console", "detail", 7.0, rect(-CZ + 0.007, MASTER_Z0 - 0.007, 0.176, top), "console", "knob-abs", tone=0.62, closed=True, filled=True))
        f.append(stroke("master-knob-field", "console", "detail", 7.01, rect(MZ[0] - 0.008, MZ[5] + 0.008, 0.195, panel(0.067, 0.016)[1]), "console", "knob-abs", tone=0.7, closed=True, filled=True))
        for k in range(1, 6):
            z = -CZ + PITCH * 4 * k
            p.append(stroke(f"channel-block-{k}", "console", "texture", 6.1 + k * 0.001, [(XR + 0.004, z), (0.398, z)], "console", "panel-steel", tone=0.45))
        f.append(stroke("lid-edge-front", "lid", "detail", 2.42, [(0.90, 0.0), (0.94, 0.0), (0.94, 0.14), (0.90, 0.14)], "case", alu, tone=0.6, closed=True, solid=(-0.53, 0.53)))
        return out
    for k, (x, y) in enumerate(((X0 + 0.010, YB + 0.010), (X1 - 0.010, YB + 0.010))):
        e.append(stroke(f"corner-scuff-{k + 1}", "case", "texture", 8.2 + k * 0.001, circle(x, y, 0.007, 8), "case", zn, tone=0.45, closed=True, filled=True))
    e.append(stroke("lid-missing-corner-holes", "lid", "texture", 8.21, circle(0.918, 0.128, 0.006, 8), "case", lam, tone=0.6, closed=True))
    e.append(stroke("lid-missing-corner-rust", "lid", "texture", 8.22, [(0.94, 0.108), (0.925, 0.112), (0.905, 0.126), (0.898, 0.15), (0.94, 0.15)], "case", lam, tone=0.4, closed=True, filled=True))
    for k, pts in enumerate(([(-0.36, 0.05), (-0.30, 0.075), (-0.20, 0.07)], [(0.10, 0.035), (0.17, 0.05), (0.19, 0.085)], [(-0.42, 0.10), (-0.33, 0.118)], [(0.36, 0.03), (0.43, 0.045)])):
        e.append(stroke(f"tray-end-scratch-{k + 1}", "case", "texture", 8.3 + k * 0.001, pts, "case", lam, tone=0.6))
    e.append(stroke("tray-end-sticker-ghost", "case", "texture", 8.31, rect(-0.30, -0.18, 0.085, 0.128), "case", lam, tone=0.5, closed=True))
    e.append(stroke("tray-end-sticker-rest", "case", "texture", 8.32, [(-0.30, 0.128), (-0.262, 0.128), (-0.27, 0.112), (-0.30, 0.106)], "case", "tape", tone=0.85, closed=True, filled=True))
    for k, pts in enumerate(([(0.12, 0.04), (0.24, 0.07), (0.33, 0.062)], [(0.66, 0.035), (0.80, 0.06)], [(0.70, 0.10), (0.78, 0.125), (0.86, 0.118)])):
        e.append(stroke(f"lid-end-scratch-{k + 1}", "lid", "texture", 8.33 + k * 0.001, pts, "case", lam, tone=0.6))
    e.append(stroke("handle-rivets", "case", "texture", 8.34, circle(-0.072, 0.124, 0.004, 6), "case", zn, tone=0.2, closed=True))
    e.append(stroke("cheek-scuff", "console", "texture", 8.35, C([(0.43, 0.075), (0.452, 0.09), (0.455, 0.125)]), "console", "cheek-abs", tone=0.5))
    e.append(stroke("latch-end-wing", "case", "detail", 8.36, [(0.276, 0.105), (0.30, 0.118), (0.324, 0.105), (0.30, 0.092), (0.276, 0.105)], "case", zn, tone=0.3))
    e.append(stroke("catch-end-hook", "lid", "detail", 8.37, [(0.77, 0.004), (0.77, 0.022), (0.83, 0.022), (0.83, 0.004)], "case", zn, tone=0.3))
    for name, z in (("r", -0.30), ("l", 0.30)):
        f.append(stroke(f"latch-front-{name}-wing", "case", "detail", 8.1 + (0.001 if z > 0 else 0), [(z - 0.024, 0.105), (z, 0.118), (z + 0.024, 0.105), (z, 0.092), (z - 0.024, 0.105)], "case", zn, tone=0.3))
    f.append(stroke("latch-front-r-new-screws", "case", "texture", 8.11, circle(-0.34, 0.132, 0.004, 6), "case", zn, tone=0.2, closed=True))
    f.append(stroke("latch-front-l-rust", "case", "texture", 8.12, [(0.258, 0.066), (0.30, 0.07), (0.345, 0.064), (0.345, 0.082), (0.31, 0.078), (0.258, 0.084)], "case", zn, tone=0.4, closed=True, filled=True))
    f.append(stroke("tray-front-edge-dent", "case", "texture", 8.13, [(0.16, YB + 0.03), (0.185, YB + 0.022), (0.20, YB + 0.012), (0.225, YB + 0.024), (0.24, YB + 0.03)], "case", alu, tone=0.3))
    f.append(stroke("tray-front-sticker-ghost", "case", "texture", 8.14, rect(-0.45, -0.37, 0.05, 0.09), "case", lam, tone=0.5, closed=True))
    for k, pts in enumerate(([(0.12, 0.05), (0.20, 0.085), (0.22, 0.11)], [(-0.24, 0.045), (-0.16, 0.052)], [(0.38, 0.09), (0.47, 0.115)], [(-0.50, 0.105), (-0.46, 0.118), (-0.41, 0.112)])):
        f.append(stroke(f"tray-front-scratch-{k + 1}", "case", "texture", 8.15 + k * 0.001, pts, "case", lam, tone=0.6))
    for i in range(1, CHANNELS):
        z = -CZ + PITCH * i
        p.append(stroke(f"channel-line-{i}", "console", "texture", 6.1 + i * 0.0001, [(XR + 0.004, z), (0.398, z)], "console", "panel-steel", tone=0.45))
    x0, x1 = panel(SLOT_S0)[0], panel(SLOT_S1)[0]
    for i in range(CHANNELS):
        z = ZC0 + PITCH * i
        p.append(stroke(f"fader-slot-{i + 1}", "console", "texture", 4.2 + i * 0.0001, [(x0, z), (x1, z)], "console", "panel-steel", tone=0.05))
    for j in range(6):
        p.append(stroke(f"master-slot-{j + 1}", "console", "texture", 4.25 + j * 0.0001, [(x0, MZ[j]), (x1, MZ[j])], "console", "panel-steel", tone=0.05))
    for k, i in enumerate((0, 1, 2, 8, 9, 10, 11)):
        z = ZC0 + PITCH * i
        p.append(stroke(f"fader-wear-{k + 1}", "console", "texture", 4.15 + k * 0.0001, rect(x0 + 0.004, x1 - 0.008, z + 0.006, z + 0.013), "console", "panel-steel", tone=0.62, closed=True, filled=True))
    p.append(stroke("master-wear", "console", "texture", 4.16, [(x0 - 0.01, MZ[4] - 0.016), (x0 + 0.05, MZ[4] - 0.02), (x1 + 0.004, MZ[4] - 0.014), (x1 + 0.004, MZ[5] + 0.014), (x0 + 0.04, MZ[5] + 0.02), (x0 - 0.01, MZ[5] + 0.015)], "console", "panel-steel", tone=0.62, closed=True))
    for k in range(9):
        z = -CZ + 0.02 + 0.062 * k
        xa, xb = panel(0.556)[0], panel(0.568)[0]
        p.append(stroke(f"scribble-{k + 1}", "console", "texture", 6.3 + k * 0.0001, [(xa, z), (xb, z + 0.006), (xa + 0.002, z + 0.012), (xb, z + 0.02)], "console", "tape", tone=0.15))
    p.append(stroke("armrest-wear", "console", "texture", 6.31, [(0.412, -0.02), (0.44, 0.0), (0.444, 0.16), (0.414, 0.20)], "console", "armrest-vinyl", tone=0.5, closed=True))
    p.append(stroke("missing-cap-slot", "console", "texture", 6.32, circle(panel(FADER_S[MISSING_CAP])[0], ZC0 + PITCH * MISSING_CAP, 0.011, 8), "console", "panel-steel", tone=0.6, closed=True))
    p.append(stroke("psu-switch", "psu", "detail", 6.33, rect(-0.40, -0.37, PSU_Z1 - 0.03, PSU_Z1 - 0.012), "psu", "knob-abs", tone=0.05, closed=True, filled=True))
    p.append(stroke("psu-label-ghost", "psu", "texture", 6.34, rect(-0.32, -0.25, -0.27, -0.21), "psu", "psu-steel", tone=0.5, closed=True))
    for name, cz, big in (("link", LINK_COIL_Z, 0.085), ("mains", MAINS_COIL_Z, 0.07)):
        p.append(stroke(f"{name}-coil-turn", "case", "texture", 6.35 + (0.001 if name == "mains" else 0), circle(COIL_X, cz, big, 24), "cables", "cable-rubber", tone=0.4, closed=True))
    return out


HATCHES = {50: [{"id": "foam", "title": T("Polyethylene foam lining", "Polyethylen-Schaumstoffauskleidung"), "pattern": "dots", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1}],
           100: [{"id": "foam", "title": T("Polyethylene foam lining", "Polyethylen-Schaumstoffauskleidung"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1}],
           200: [], 500: []}
PENS = {50: {"body": 0.25, "detail": 0.18, "texture": 0.13, "glazing": 0.13, "ground": 0.35},
        100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.13, "ground": 0.35},
        200: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": 0.13, "ground": 0.25},
        500: {"body": 0.2, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def geometry_of(scale):
    """🗺️ The three views of one scale: the outline of every part and the hand-drawn inner line work."""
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
    """🌡️ The thermal list of one scale: every body surface by reference and the outlet patch of the fan on the power supply."""
    out = [{"id": "th-" + p["solid"]["id"], "of": p["solid"]["id"], "region": p["region"]} for p in all_parts(scale)]
    d = {50: 0.06, 100: 0.065, 200: 0.07, 500: 0.08}[scale]
    top = PSU_Y1 if scale < 500 else 0.112
    s, _ = box("th-psu-exhaust", "psu", "psu-steel", "body", 0.6, -0.33 - d / 2, -0.33 + d / 2, top, top + 0.0015, -0.40 - d / 2, -0.40 + d / 2, sheet=True)
    s["region"], s["tags"] = "psu", ["psu-exhaust"]
    out.append(s)
    return out


def structure_solids(scale):
    """🏗️ The structure list of one scale: the plywood shells of tray and lid and the foam plinth by reference, the steel shells of desk and power supply, the hinges, the support under the tray and the masses."""
    out = []
    for p in all_parts(scale):
        for member, kind in p["struct"]:
            out.append({"id": "st-" + p["solid"]["id"], "of": p["solid"]["id"], "member": member, "part": kind})
    f = FEATURE[scale]
    t = 0.008
    if scale == 50:
        side = CHASSIS_SIDE
        hole = [(XR + t, Y0 + t), (XF - t, Y0 + t), (XF - t, 0.125 - t), (0.40 - t * 0.4, 0.125 - t), (0.40 - t * 0.4, 0.137 - t), (XR + t, 0.227 - t * 1.2)]
        zc = CZ
    elif scale == 100:
        side = [(XR, Y0), (XF, Y0), (XF, 0.137), SLOPE_B, SLOPE_A]
        hole = [(XR + t, Y0 + t), (XF - t, Y0 + t), (XF - t, 0.137 - t), (XR + t, 0.227 - t * 1.2)]
        zc = CZ
    elif scale == 200:
        side = [(XR, Y0), (XF, Y0), (XF, 0.137), SLOPE_A]
        hole = [(XR + t, Y0 + t), (XF - t, Y0 + t), (XF - t, 0.137 - t), (XR + t, 0.227 - t * 1.2)]
        zc = 0.48
    else:
        side = [(XR, YF), (X1 - WALL, YF), (X1 - WALL, 0.137), (XR, 0.227)]
        hole = [(XR + t, YF + t), (X1 - WALL - t, YF + t), (X1 - WALL - t, 0.137 - t), (XR + t, 0.227 - t * 1.2)]
        zc = 0.52
    s, _ = prism_z("st-console-shell", "console", "panel-steel", "body", 0.3, side, -zc, zc, hole=hole)
    s.update({"member": "console", "part": "member"})
    out.append(s)
    px0, px1, py1, pz0, pz1 = (PSU_X0, PSU_X1, PSU_Y1, PSU_Z0, PSU_Z1) if scale < 500 else (-0.45, -0.20, 0.112, -0.50, -0.20)
    s, _ = prism_z("st-psu-shell", "psu", "psu-steel", "body", 0.25, [(px0, YF), (px1, YF), (px1, py1), (px0, py1)], pz0, pz1 - (0.004 if scale == 50 else 0.0), hole=[(px0 + t, YF + t), (px1 - t, YF + t), (px1 - t, py1 - t), (px0 + t, py1 - t)])
    s.update({"member": "psu", "part": "member"})
    out.append(s)
    if scale > 50:
        r = max(0.007, f / 2)
        half = max(0.06, f)
        for name, z in (("r", -0.30), ("l", 0.30)):
            s, _ = turned(f"joint-hinge-{name}", "case", "zinc-steel", "detail", 0.6, (X0 + (r if scale > 100 else 0.0), YP - (r if scale > 100 else 0.0), z - half), (X0 + (r if scale > 100 else 0.0), YP - (r if scale > 100 else 0.0), z + half), r)
            s.update({"member": "lid", "part": "joint"})
            out.append(s)
    r = {50: 0.025, 100: 0.03, 200: 0.035, 500: 0.04}[scale]
    for name, bone, c in (("case", "case", (0.0, 0.085, 0.0)), ("lid", "lid", (0.0, YP + 0.095, 0.0)), ("console", "console", (0.11, 0.13, 0.0)), ("psu", "psu", (-0.33, 0.066, -0.34))):
        s, _ = ball(f"mass-{name}", bone, "panel-steel", "detail", 0.15, c, r) if scale < 500 else box(f"mass-{name}", bone, "panel-steel", "detail", 0.15, c[0] - r, c[0] + r, c[1] - r, c[1] + r, c[2] - r, c[2] + r)
        s.update({"member": bone, "part": "mass"})
        out.append(s)
    return out


MATERIALS = [
    ("case-laminate", "Birch plywood 9 mm under black phenolic laminate, scratched, with ghosts of old stickers", "Birkensperrholz 9 mm unter schwarzem Phenolharzlaminat, zerkratzt, mit Schatten alter Aufkleber", 0.90, 0.9, 700, 0.15, 1600, "literature", "iso-10456-2007"),
    ("aluminium", "Aluminium edge and closing extrusions, dulled and dented", "Kanten- und Schließprofile aus Aluminium, stumpf und verbeult", 0.20, 0.4, 2700, 160, 900, "literature", "incropera-2018"),
    ("zinc-steel", "Zinc-plated steel fittings (ball corners, butterfly latches, handle dishes, hinges), dulled, one latch replaced", "Verzinkte Stahlbeschläge (Kugelecken, Butterfly-Verschlüsse, Griffschalen, Scharniere), matt, ein Verschluss ersetzt", 0.28, 0.55, 7850, 50, 480, "literature", "incropera-2018"),
    ("rubber", "Rubber feet", "Gummifüße", 0.92, 0.9, 1100, 0.15, 1800, "authored-estimate", "iso-10456-2007"),
    ("pe-foam", "Polyethylene foam lining 30 to 40 mm, compressed where the desk sits", "Polyethylen-Schaumstoff 30 bis 40 mm, unter dem Pult zusammengedrückt", 0.90, 0.85, 35, 0.04, 2300, "literature", "iso-10456-2007"),
    ("panel-steel", "Painted steel chassis and control panel 1.2 mm, lettering worn off along the faders", "Lackiertes Stahlchassis und Bedienplatte 1,2 mm, Beschriftung entlang der Fader abgegriffen", 0.88, 0.8, 7850, 50, 480, "literature", "incropera-2018"),
    ("cheek-abs", "Moulded ABS end cheeks, scuffed", "Seitenwangen aus ABS-Formteilen, verschrammt", 0.92, 0.85, 1050, 0.17, 1400, "authored-estimate", "iso-10456-2007"),
    ("knob-abs", "ABS knobs, buttons and fader caps, one cap replaced by a white one", "ABS-Knöpfe, Tasten und Faderkappen, eine Kappe durch eine weiße ersetzt", 0.92, 0.6, 1050, 0.17, 1400, "authored-estimate", "iso-10456-2007"),
    ("armrest-vinyl", "Padded vinyl armrest, polished by forearms", "Gepolsterte Kunstleder-Handauflage, von Unterarmen blank gerieben", 0.92, 0.9, 600, 0.12, 1500, "authored-estimate", "iso-10456-2007"),
    ("psu-steel", "Painted steel housing of the linear power supply", "Lackiertes Stahlgehäuse des Linearnetzteils", 0.88, 0.85, 7850, 50, 480, "literature", "incropera-2018"),
    ("psu-alu", "Brushed aluminium front panel 4 mm", "Gebürstete Aluminium-Frontplatte 4 mm", 0.25, 0.4, 2700, 160, 900, "literature", "incropera-2018"),
    ("cable-rubber", "Rubber-jacketed multicore link cable 12 mm and mains cord 10 mm", "Gummiummantelte Mehrader-Verbindungsleitung 12 mm und Netzkabel 10 mm", 0.92, 0.9, 1400, 0.2, 1400, "authored-estimate", "cable-catalogue"),
    ("tape", "Remains of cloth tape, paper labels and the scribble strip", "Reste von Gewebeband, Papieretiketten und Beschriftungsstreifen", 0.90, 0.5, 900, 0.2, 1400, "authored-estimate", "iso-10456-2007"),
]


def materials():
    """🧱️ The material table with sources."""
    return [{"id": m[0], "title": T(m[1], m[2]), "emissivity": m[3], "solarAbsorptivity": m[4], "densityKgM3": m[5], "conductivityWmK": m[6], "specificHeatJKgK": m[7], "source": m[8], "reference": m[9]} for m in MATERIALS]


AREAS = {"case": 6.3, "foam": 3.77, "console": 1.75, "psu": 0.236, "cables": 0.10}
AREAS_FILE = os.path.join(HERE, "author-areas.json")
if os.path.exists(AREAS_FILE):
    with open(AREAS_FILE, encoding="utf8") as _f:
        AREAS.update(json.load(_f))
REGION_DEFS = [
    ("case", T("Plywood shells of tray and lid, inside and outside, with corners, latches, handles, hinges and feet", "Sperrholzschalen von Wanne und Deckel, innen und außen, mit Ecken, Verschlüssen, Griffen, Scharnieren und Füßen"), "passive", "case-laminate", 0.5, "vertical-plate", 6300, "iso-10456-2007"),
    ("foam", T("Foam lining of tray and lid", "Schaumstoffauskleidung von Wanne und Deckel"), "passive", "pe-foam", 0.5, "horizontal-plate-up", 2800, "iso-10456-2007"),
    ("console", T("Chassis, control panel, cheeks, armrest, knobs and faders of the desk", "Chassis, Bedienplatte, Wangen, Handauflage, Knöpfe und Fader des Pults"), "operating", "panel-steel", 0.6, "horizontal-plate-up", 9000, "console-catalogue"),
    ("psu", T("Housing of the external power supply", "Gehäuse des externen Netzteils"), "operating", "psu-steel", 0.2, "vertical-plate", 12000, "console-catalogue"),
    ("cables", T("Link cable, mains cord and plug", "Verbindungsleitung, Netzkabel und Stecker"), "passive", "cable-rubber", 0.012, "cylinder", 8400, "cable-catalogue"),
]


def regions():
    """🌡️ The thermal regions with their areas, models and the nameplate."""
    out = []
    for rid, title, model, material, char, geom, cap, ref in REGION_DEFS:
        r = {"id": rid, "title": title, "kind": "surface", "model": model, "material": material, "areaM2": round(AREAS[rid], 4), "characteristicLengthM": char, "geometry": geom, "skyViewFactor": 0.4, "layers": [],
             "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": ref}
        if rid == "psu":
            r.update({"operating": {"key": "power", "heatW": HEAT_PSU_W}, "ratedPowerW": RATED_W, "ratedPowerBasis": "electrical-input"})
        if rid == "console":
            r.update({"operating": {"key": "power", "heatW": HEAT_CONSOLE_W}, "ratedPowerW": 0, "ratedPowerBasis": "passive"})
        out.append(r)
    return out


def anchors():
    """📍️ The feet on the floor, the table under the tray, the handles, the hands of the operator and the fan outlet."""
    return [
        {"id": "case-feet", "bone": "case", "x": 0.0, "y": 0.0, "z": 0.0, "kind": "contact", "title": T("Four rubber feet of the tray on the floor", "Vier Gummifüße der Wanne auf dem Boden"), "support": "contact", "footprintLengthM": 0.80, "footprintWidthM": 0.92, "frictionCoefficient": 0.6},
        {"id": "table-rest", "bone": "case", "x": 0.0, "y": 0.0, "z": 0.0, "kind": "support", "title": T("Table or case stack under the tray at mixing height", "Tisch oder Kistenstapel unter der Wanne in Mischhöhe"), "support": "fixed", "footprintLengthM": 0.80, "footprintWidthM": 0.92},
        {"id": "end-grips", "bone": "case", "x": 0.0, "y": 0.105, "z": 0.0, "kind": "support", "title": T("Two carriers, one hand each in the recessed handles of both ends", "Zwei Träger, je eine Hand in den Klappgriffen beider Stirnseiten"), "support": "pin", "footprintLengthM": 0.12, "footprintWidthM": 1.08},
        {"id": "armrest-hand", "bone": "console", "x": 0.596, "y": 0.077, "z": 0.10, "kind": "load", "title": T("Forearm of the operator on the armrest", "Unterarm der Person am Pult auf der Handauflage")},
        {"id": "master-hand", "bone": "master-faders", "x": 0.0, "y": 0.012, "z": 0.0, "kind": "load", "title": T("Fingers on the master faders", "Finger an den Summenfadern")},
        {"id": "psu-vent", "bone": "psu", "x": 0.11, "y": r5(PSU_Y1 - YF + 0.0015), "z": -0.06, "kind": "emitter", "title": T("Fan outlet on top of the power supply", "Lüfterauslass auf der Oberseite des Netzteils")},
    ]


def binding(power, shut=False, hands=False):
    """🌬️ The thermal binding of a pose: every region and the fan exhaust."""
    regs = {
        "case": {"exposedFraction": 0.5 if shut else 0.67, "sunlitFraction": 0, "contact": {"fraction": 0.01, "tempC": 33 if hands else 20}},
        "foam": {"exposedFraction": 0 if shut else 0.5, "sunlitFraction": 0},
        "console": {"exposedFraction": 0 if shut else 0.68, "sunlitFraction": 0},
        "psu": {"exposedFraction": 0 if shut else 0.7, "sunlitFraction": 0},
        "cables": {"exposedFraction": 0 if shut else 0.8, "sunlitFraction": 0, "contact": {"fraction": 0.2, "tempC": 20}},
    }
    return {"operating": {"power": power}, "regions": regs, "emitters": {"psu-exhaust": power}}


def fader(t):
    """🎚️ The offset of the master faders `t` metres up the slope."""
    a = math.radians(round(SLOPE_UP_DEG, 3))
    return {"dx": t * math.cos(a), "dy": t * math.sin(a)}


def poses():
    """🧍️ The named poses: on show with the lid open, shut, carried by two, and in use on a table."""
    shut = {"lid": {"angleDeg": -OPEN_DEG}}
    loads = [{"id": "forearm-rest", "kind": "live", "title": T("Forearm resting on the armrest, 15 N", "Unterarm ruht auf der Handauflage, 15 N"), "anchor": "armrest-hand", "fxN": 0.0, "fyN": -15.0, "fzN": 0.0, "source": "authored-estimate", "reference": "handling-forces"},
             {"id": "fader-touch", "kind": "live", "title": T("Two fingers on the master faders, 2 N", "Zwei Finger auf den Summenfadern, 2 N"), "anchor": "master-hand", "fxN": 0.0, "fyN": -2.0, "fzN": 0.0, "source": "authored-estimate", "reference": "handling-forces"}]
    return [
        {"id": "stored", "title": T("On show at the dealer, lid open", "Beim Händler ausgestellt, Deckel offen"), "description": T("The flight case lies on its four feet with the lid swung back to the 100 degree stop of its hinges, so that a buyer sees and tries the desk: the console sits on its foam plinth in the tray, the power supply and the two coiled cables lie in the compartment behind it, every fader where the last engineer left it, the master faders down, power off.", "Das Flightcase liegt auf seinen vier Füßen, der Deckel ist bis zum 100-Grad-Anschlag der Scharniere zurückgeklappt, damit eine Käuferin das Pult sieht und ausprobiert: das Pult sitzt auf seinem Schaumstoffsockel in der Wanne, Netzteil und die beiden aufgeschossenen Kabel liegen im Fach dahinter, jeder Fader dort, wo ihn der letzte Techniker stehen ließ, die Summenfader unten, Strom aus."),
         "bones": {}, "ground": "auto", "contacts": ["case-feet"], "thermal": binding(0.0), "loads": []},
        {"id": "closed", "title": T("Lid shut and latched", "Deckel geschlossen und verriegelt"), "description": T("The lid is down on the closing profile and the four butterfly latches are turned shut: a box of 0.94 by 1.06 by 0.29 m, the foam in the lid 10 mm above the knobs.", "Der Deckel liegt auf dem Schließprofil, die vier Butterfly-Verschlüsse sind zugedreht: eine Kiste von 0,94 mal 1,06 mal 0,29 m, der Schaumstoff im Deckel 10 mm über den Knöpfen."),
         "bones": shut, "ground": "auto", "contacts": ["case-feet"], "thermal": binding(0.0, True), "loads": []},
        {"id": "carried", "title": T("Carried by two at the end handles", "Zu zweit an den Stirngriffen getragen"), "description": T("Shut and latched, the 61.5 kg case hangs level 0.30 m above the floor between two carriers, one hand each in the recessed handles of the ends, about 300 N per carrier.", "Geschlossen und verriegelt hängt das 61,5 kg schwere Case waagerecht 0,30 m über dem Boden zwischen zwei Trägern, je eine Hand in den Klappgriffen der Stirnseiten, etwa 300 N je Träger."),
         "bones": shut, "root": {"y": LIFT}, "ground": "authored", "contacts": ["end-grips"], "thermal": binding(0.0, True, True), "loads": []},
        {"id": "played", "title": T("In use on a table, operator at the faders", "Im Einsatz auf einem Tisch, Person an den Fadern"), "description": T("The tray stands on a table or a stack of cases 0.74 m above the floor (not part of the asset), the lid open behind the desk, power on at the 200 W nameplate input; the operator stands at the armrest, a forearm resting on it and two fingers on the master faders, which are pushed 75 mm up to the 0 dB mark.", "Die Wanne steht auf einem Tisch oder Kistenstapel 0,74 m über dem Boden (nicht Teil des Assets), der Deckel offen hinter dem Pult, Strom an mit 200 W Nennaufnahme; die Person steht an der Handauflage, ein Unterarm liegt darauf, zwei Finger auf den Summenfadern, die 75 mm bis zur 0-dB-Marke hochgeschoben sind."),
         "bones": {"master-faders": fader(FADER_UP)}, "root": {"y": TABLE}, "ground": "authored", "contacts": ["table-rest"], "thermal": binding(1.0), "loads": loads},
    ]


def clips():
    """🎞️ Shutting and lifting the case, opening it, and a fade on the master faders."""
    off = [{"target": "operating:power", "ease": "step", "keys": [{"t": 0, "v": 0}]}, {"target": "emitter:psu-exhaust", "ease": "step", "keys": [{"t": 0, "v": 0}]}]
    return [
        {"id": "carry", "title": T("Shut the lid and carry the case away", "Deckel schließen und das Case wegtragen"), "description": T("The lid is swung down and latched, two carriers take the end handles and lift the case 0.30 m.", "Der Deckel wird heruntergeklappt und verriegelt, zwei Träger fassen die Stirngriffe und heben das Case 0,30 m an."),
         "durationS": 7, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.5, "pose": "stored", "ease": "smooth"}, {"t": 3.0, "pose": "closed", "ease": "smooth"}, {"t": 4.2, "pose": "closed", "ease": "smooth"}, {"t": 6.4, "pose": "carried", "ease": "smooth"}, {"t": 7, "pose": "carried", "ease": "step"}],
         "contacts": [{"anchor": "case-feet", "fromS": 0, "toS": 4.2}, {"anchor": "end-grips", "fromS": 4.0, "toS": 7}],
         "phases": [{"id": "shut", "fromS": 0, "toS": 3.0, "title": T("Shutting the lid", "Deckel schließen")}, {"id": "latch", "fromS": 3.0, "toS": 4.2, "title": T("Latching and taking hold", "Verriegeln und Zugreifen")}, {"id": "lift", "fromS": 4.2, "toS": 7, "title": T("Lifting", "Anheben")}],
         "events": [{"t": 3.0, "kind": "motion", "title": T("Lid meets the closing profile", "Deckel trifft das Schließprofil")}, {"t": 4.0, "kind": "contact-on", "title": T("Hands in the end handles", "Hände in den Stirngriffen"), "target": "end-grips"}, {"t": 4.2, "kind": "contact-off", "title": T("Feet leave the floor", "Füße verlassen den Boden"), "target": "case-feet"}],
         "tracks": off},
        {"id": "case-opening", "title": T("Open the case", "Das Case öffnen"), "description": T("The butterfly latches are turned open, then the lid swings up and back until the hinge stops hold it at 100 degrees.", "Die Butterfly-Verschlüsse werden aufgedreht, dann schwingt der Deckel hoch und zurück, bis ihn die Scharnieranschläge bei 100 Grad halten."),
         "durationS": 5, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "closed", "ease": "smooth"}, {"t": 1.0, "pose": "closed", "ease": "smooth"}, {"t": 4.2, "pose": "stored", "ease": "smooth"}, {"t": 5, "pose": "stored", "ease": "step"}],
         "contacts": [{"anchor": "case-feet", "fromS": 0, "toS": 5}],
         "phases": [{"id": "unlatch", "fromS": 0, "toS": 1.0, "title": T("Unlatching", "Entriegeln")}, {"id": "swing", "fromS": 1.0, "toS": 4.2, "title": T("Swinging the lid up", "Deckel aufschwenken")}, {"id": "rest", "fromS": 4.2, "toS": 5, "title": T("Lid on its stops", "Deckel am Anschlag")}],
         "events": [{"t": 1.0, "kind": "motion", "title": T("Lid leaves the closing profile", "Deckel verlässt das Schließprofil")}, {"t": 4.2, "kind": "motion", "title": T("Hinge stops reached", "Scharnieranschlag erreicht")}],
         "tracks": off},
        {"id": "mixing", "title": T("Power on and a fade on the master faders", "Einschalten und eine Blende an den Summenfadern"), "description": T("On the table: power on at 3 s, the fan of the supply starts, the master faders are pushed up to 0 dB, ridden a little during the piece and pulled down at the end.", "Auf dem Tisch: Einschalten bei 3 s, der Lüfter des Netzteils läuft an, die Summenfader werden auf 0 dB geschoben, während des Stücks leicht nachgeführt und am Ende heruntergezogen."),
         "durationS": 60, "fps": 10, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "played", "ease": "smooth", "bones": {"master-faders": fader(0.0)}}, {"t": 6, "pose": "played", "ease": "smooth", "bones": {"master-faders": fader(0.0)}}, {"t": 10, "pose": "played", "ease": "smooth"}, {"t": 28, "pose": "played", "ease": "smooth", "bones": {"master-faders": fader(0.062)}}, {"t": 44, "pose": "played", "ease": "smooth", "bones": {"master-faders": fader(0.082)}}, {"t": 52, "pose": "played", "ease": "smooth"}, {"t": 58, "pose": "played", "ease": "smooth", "bones": {"master-faders": fader(0.0)}}, {"t": 60, "pose": "played", "ease": "step", "bones": {"master-faders": fader(0.0)}}],
         "contacts": [{"anchor": "table-rest", "fromS": 0, "toS": 60}],
         "phases": [{"id": "power-on", "fromS": 0, "toS": 6, "title": T("Power on", "Einschalten")}, {"id": "fade-in", "fromS": 6, "toS": 10, "title": T("Fade in", "Aufblenden")}, {"id": "ride", "fromS": 10, "toS": 52, "title": T("Riding the level", "Pegel nachführen")}, {"id": "fade-out", "fromS": 52, "toS": 60, "title": T("Fade out", "Ausblenden")}],
         "events": [{"t": 3, "kind": "operating", "title": T("Mains switch of the supply on", "Netzschalter des Netzteils ein"), "target": "power"}, {"t": 6, "kind": "motion", "title": T("Master faders start to rise", "Summenfader beginnen zu steigen")}],
         "tracks": [{"target": "operating:power", "ease": "step", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 1}]}, {"target": "emitter:psu-exhaust", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 0.3}, {"t": 40, "v": 1}]}]},
    ]


REFERENCES = [
    ("hornbostel-sachs-1914", "von Hornbostel, E. M., Sachs, C. (1914). Systematik der Musikinstrumente. Zeitschrift für Ethnologie 46, 553-590; MIMO Consortium (2011) revision, class 5 electrophones: a mixing desk is an electro-acoustic accessory without a sound generator of its own."),
    ("console-catalogue", "Catalogue-typical data of 24-channel analogue live mixing desks with four subgroups of the 1990s and 2000s: 24 channel strips at 30 mm pitch, 100 mm faders, about 950 to 1000 x 600 to 650 x 150 to 170 mm, 22 to 30 kg, external linear power supply of about 0.22 x 0.09 x 0.32 m and 6 to 7 kg with a multicore link cable, nameplate mains input 150 to 250 W."),
    ("flight-case-catalogue", "Catalogue-typical data of mixer flight cases: 9 mm birch plywood under phenolic laminate, 30 mm aluminium edge and closing extrusions, steel ball corners, butterfly latches, recessed spring handles, 30 to 40 mm polyethylene foam, a cable compartment behind the desk, stop hinges on hinged lids; 25 to 30 kg empty at this size."),
    ("iec-60065-2014", "IEC 60065:2014 Audio, video and similar electronic apparatus - Safety requirements (marking of the rated power consumption)."),
    ("cable-catalogue", "Catalogue-typical data of multicore power link cables for mixing desks (12 mm, 3 m) and IEC mains cords (10 mm with plug, 2 m)."),
    ("handling-forces", "Authored estimates of handling forces: a resting forearm 15 N, fingers on a fader 2 N; two-person carry of 61.5 kg at two handles, about 300 N each (above the 25 kg reference mass per person of DIN EN 1005-2, as usual for touring cases, stated as such)."),
    ("incropera-2018", "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivities of painted and zinc-plated steel and of aluminium, convection)."),
    ("iso-10456-2007", "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (plywood, plastics, rubber, foams)."),
]


def bbox(scale):
    """📦️ Bounding box of the body of a scale at rest (lid open)."""
    pts = [p for part in all_parts(scale) if not part["solid"].get("texture") for copy in part["copies"] for p in copy]
    return [min(p[i] for p in pts) for i in range(3)], [max(p[i] for p in pts) for i in range(3)]


SCALE_TEXT = {
    50: {
        "silhouette": T("At 1:50 the open case is 22 mm high, 25 mm deep and 21 mm long. The side elevation looks at the right end: the tray end with handle dish, butterfly latch, ball corners and feet, the wedge of the desk with its cheek and the knobs rising above the rim, the lid standing behind on its hinges. The front elevation looks from the operator's side over the front wall with its two latches onto the knob rows and into the foam-lined lid. The plan shows the whole control surface: 24 channel strips with ten knobs, a mute button and a fader each, the master section, the armrest, the cheeks, and behind the desk the power supply and the two cable coils.", "Bei 1:50 ist das offene Case 22 mm hoch, 25 mm tief und 21 mm lang. Die Seitenansicht blickt auf die rechte Stirnseite: Wannenstirn mit Griffschale, Butterfly-Verschluss, Kugelecken und Füßen, der Keil des Pults mit seiner Wange und den über den Rand ragenden Knöpfen, dahinter der an den Scharnieren stehende Deckel. Die Vorderansicht blickt von der Bedienseite über die Vorderwand mit ihren zwei Verschlüssen auf die Knopfreihen und in den schaumstoffgefütterten Deckel. Der Grundriss zeigt die ganze Bedienfläche: 24 Kanalzüge mit je zehn Knöpfen, einer Mute-Taste und einem Fader, die Summensektion, die Handauflage, die Wangen und hinter dem Pult das Netzteil und die beiden Kabelringe."),
        "retained": T("Every solid is drawn as its own closed outline where it is seen: tray floor and four walls, lid top and four walls, foam plinth, end blocks and lid foam, feet, seven ball corners, hinges, latches and catches, handle plates, chassis, cheeks, armrest, 239 channel knobs, 20 master knobs, 24 mute buttons, 23 channel fader caps and one bare stem, four group and two master fader caps, power supply with front panel, link cable, coils and mains plug.", "Jeder Körper ist dort, wo er zu sehen ist, als eigene geschlossene Kontur gezeichnet: Wannenboden und vier Wände, Deckelplatte und vier Wände, Schaumstoffsockel, Stirnblöcke und Deckelschaum, Füße, sieben Kugelecken, Scharniere, Verschlüsse und Gegenstücke, Griffplatten, Chassis, Wangen, Handauflage, 239 Kanalknöpfe, 20 Summenknöpfe, 24 Mute-Tasten, 23 Kanalfaderkappen und ein blanker Schaft, vier Gruppen- und zwei Summenfaderkappen, Netzteil mit Frontplatte, Verbindungsleitung, Kabelringe und Netzstecker."),
        "merged": T("The turns of each cable coil are one ring; the aluminium edge and closing extrusions are lines on the shells, not bodies.", "Die Windungen jedes Kabelrings sind ein Ring; Kanten- und Schließprofile aus Aluminium sind Linien auf den Schalen, keine Körper."),
        "omitted": T("The connectors on the rear panel face the cable compartment and are not drawn; screws, rivets (but for one handle), lettering and scales are left out; there are no type plates and no brand marks.", "Die Buchsen der Rückwand liegen dem Kabelfach zugewandt und sind nicht gezeichnet; Schrauben, Nieten (bis auf einen Griff), Beschriftung und Skalen fehlen; es gibt keine Typenschilder und keine Marken."),
        "thinElements": T("The 12 mm link cable is a filled strip of its true width; the 4 mm front panel of the supply is a sheet; channel lines, fader slots, scribbles and scratches are texture strokes.", "Die 12-mm-Verbindungsleitung ist ein gefüllter Streifen in wahrer Breite; die 4-mm-Frontplatte des Netzteils ist ein Blech; Kanallinien, Faderschlitze, Beschriftung und Kratzer sind Texturstriche."),
        "hatching": T("The foam carries a 0.5 mm dot pattern in the front elevation and the plan.", "Der Schaumstoff trägt in Vorderansicht und Grundriss ein 0,5-mm-Punktraster."),
        "styles": T("Body 0.25 mm, details 0.18 mm, texture 0.13 mm; tones from the black laminate, cheeks and armrest over the dark grey panel and the mid-grey foam to the light knobs, the zinc fittings and the pale tape.", "Körper 0,25 mm, Details 0,18 mm, Textur 0,13 mm; Töne vom schwarzen Laminat, den Wangen und der Handauflage über die dunkelgraue Platte und den mittelgrauen Schaumstoff zu den hellen Knöpfen, den verzinkten Beschlägen und dem blassen Klebeband."),
        "overlays": T("Traces of use are their own shapes: the missing ball corner of the lid with its rust shadow and screw hole, the brighter replaced latch with new screws beside the rusty old one, the dent in the front bottom edge, scratches and sticker ghosts on the laminate, torn tape on the front wall, the missing aux knob with its bare shaft, the fader without a cap, the white replacement cap (outlined with a 0.1 mm pen so that its light fill shows at 0.24 mm width), worn tracks beside the most used faders, the worn field around the master faders, the scribble strip torn off over the last channels, and the polished patch of the armrest.", "Gebrauchsspuren sind eigene Formen: die fehlende Kugelecke des Deckels mit Rostschatten und Schraubloch, der hellere ersetzte Verschluss mit neuen Schrauben neben dem rostigen alten, die Delle in der vorderen Bodenkante, Kratzer und Aufkleberschatten auf dem Laminat, abgerissenes Klebeband an der Vorderwand, der fehlende Aux-Knopf mit blankem Schaft, der Fader ohne Kappe, die weiße Ersatzkappe (mit 0,1-mm-Stift umrandet, damit ihre helle Fläche bei 0,24 mm Breite sichtbar bleibt), abgegriffene Bahnen neben den meistbenutzten Fadern, das abgegriffene Feld um die Summenfader, der über den letzten Kanälen abgerissene Beschriftungsstreifen und die blanke Stelle der Handauflage."),
    },
    100: {
        "silhouette": T("At 1:100 the open case is 11 mm high and 12 mm deep: tray and lid as shells, the desk as wedge with cheeks, each knob row as one bar across the 24 channels, the faders as one bar, the power supply and the two coils behind the desk.", "Bei 1:100 ist das offene Case 11 mm hoch und 12 mm tief: Wanne und Deckel als Schalen, das Pult als Keil mit Wangen, jede Knopfreihe als eine Leiste über die 24 Kanäle, die Fader als eine Leiste, Netzteil und die beiden Kabelringe hinter dem Pult."),
        "retained": T("Tray floor and wall ring, lid top and wall ring, foam plinth, end blocks, lid foam, chassis, cheeks, ten knob bars, three master knob bars, fader bars, power supply, coils, link cable.", "Wannenboden und Wandring, Deckelplatte und Wandring, Schaumstoffsockel, Stirnblöcke, Deckelschaum, Chassis, Wangen, zehn Knopfleisten, drei Summenknopfleisten, Faderleisten, Netzteil, Kabelringe, Verbindungsleitung."),
        "merged": T("Each row of 24 knobs is one bar of 16 by 16 mm, the fader caps one bar of 22 by 15 mm, the two master caps one bar on their own bone; the feet go into the tray floor, which reaches the ground; the armrest goes into the chassis; the front panel into the supply.", "Jede Reihe von 24 Knöpfen ist eine Leiste von 16 mal 16 mm, die Faderkappen eine Leiste von 22 mal 15 mm, die beiden Summenkappen eine Leiste an ihrem eigenen Knochen; die Füße gehen im Wannenboden auf, der bis zum Boden reicht; die Handauflage geht im Chassis auf, die Frontplatte im Netzteil."),
        "omitted": T("Ball corners, hinges, latch and handle plates (8 mm proud), mute buttons, the mains plug and the rise of the link cable are below 15 mm; latches and handle are drawn as lines on the walls.", "Kugelecken, Scharniere, Verschluss- und Griffplatten (8 mm Überstand), Mute-Tasten, Netzstecker und der Anstieg der Verbindungsleitung liegen unter 15 mm; Verschlüsse und Griff sind als Linien auf den Wänden gezeichnet."),
        "thinElements": T("The 10 mm lid top is a declared sheet; the 12 mm link cable is a slender part at its true section.", "Die 10-mm-Deckelplatte ist ein deklariertes Blech; die 12-mm-Verbindungsleitung ist ein schlankes Teil in wahrem Querschnitt."),
        "hatching": T("The foam carries a 45 degree line hatch of 0.5 mm.", "Der Schaumstoff trägt eine 45-Grad-Linienschraffur von 0,5 mm."),
        "styles": T("Body 0.25 mm, details 0.13 mm, texture 0.1 mm; the tones of 1:50.", "Körper 0,25 mm, Details 0,13 mm, Textur 0,1 mm; die Töne von 1:50."),
        "overlays": T("The torn tape on the front wall, the label on the lid end and the scribble strip remain; the plan groups the channels in blocks of four.", "Das abgerissene Klebeband an der Vorderwand, das Etikett an der Deckelstirn und der Beschriftungsstreifen bleiben; der Grundriss gliedert die Kanäle in Viererblöcke."),
    },
    200: {
        "silhouette": T("At 1:200 the open case is 5.4 mm high and 6.2 mm deep: the tray, the wedge of the desk rising above its rim, the lid standing behind, the power supply as a block in the rear compartment.", "Bei 1:200 ist das offene Case 5,4 mm hoch und 6,2 mm tief: die Wanne, der über ihren Rand ragende Keil des Pults, der dahinter stehende Deckel, das Netzteil als Block im hinteren Fach."),
        "retained": T("Tray floor and wall ring, lid top and wall ring, lid foam, foam plinth, desk wedge, power supply, link cable.", "Wannenboden und Wandring, Deckelplatte und Wandring, Deckelschaum, Schaumstoffsockel, Pultkeil, Netzteil, Verbindungsleitung."),
        "merged": T("Chassis, cheeks and armrest are one wedge 0.96 m long; the foam plinth and the end blocks are one slab under the desk; knob and fader fields are tones on the wedge.", "Chassis, Wangen und Handauflage sind ein Keil von 0,96 m Länge; Schaumstoffsockel und Stirnblöcke sind eine Platte unter dem Pult; Knopf- und Faderfelder sind Töne auf dem Keil."),
        "omitted": T("Knobs, faders, fittings, coils and everything under 30 mm.", "Knöpfe, Fader, Beschläge, Kabelringe und alles unter 30 mm."),
        "thinElements": T("Tray floor, lid top and lid foam are declared sheets at their true 22, 10 and 30 mm; the link cable is a slender part.", "Wannenboden, Deckelplatte und Deckelschaum sind deklarierte Platten in wahren 22, 10 und 30 mm; die Verbindungsleitung ist ein schlankes Teil."),
        "hatching": T("No hatch at this scale; the foam is a tone.", "Keine Schraffur in diesem Maßstab; der Schaumstoff ist ein Ton."),
        "styles": T("Body 0.25 mm, details 0.13 mm; black case, dark grey desk, lighter knob field, dark fader field.", "Körper 0,25 mm, Details 0,13 mm; schwarzes Case, dunkelgraues Pult, helleres Knopffeld, dunkles Faderfeld."),
        "overlays": T("No traces of use can be shown at this size; the handle recess and the front latches remain as marks.", "In dieser Größe lassen sich keine Gebrauchsspuren zeigen; Griffmulde und vordere Verschlüsse bleiben als Zeichen."),
    },
    500: {
        "silhouette": T("At 1:500 the open case is 2.1 mm high and 2.5 mm deep: an L of the tray with the desk wedge in it and the lid standing behind.", "Bei 1:500 ist das offene Case 2,1 mm hoch und 2,5 mm tief: ein L aus der Wanne mit dem Pultkeil darin und dem dahinter stehenden Deckel."),
        "retained": T("Tray, lid, lid foam, desk wedge, power supply block, link cable.", "Wanne, Deckel, Deckelschaum, Pultkeil, Netzteilblock, Verbindungsleitung."),
        "merged": T("The desk wedge takes the foam plinth and the end blocks in and fills the tray from wall to wall down to its floor; the power supply is generalised to 250 by 300 mm.", "Der Pultkeil nimmt Schaumstoffsockel und Stirnblöcke auf und füllt die Wanne von Wand zu Wand bis zum Boden; das Netzteil ist auf 250 mal 300 mm generalisiert."),
        "omitted": T("Everything under 75 mm: knobs, faders, fittings, coils.", "Alles unter 75 mm: Knöpfe, Fader, Beschläge, Kabelringe."),
        "thinElements": T("Nothing is widened: tray (142 mm) and lid (150 mm) print 0.28 and 0.3 mm thick and carry the outline; floor, lid top and lid foam are declared sheets; the link cable is a slender part drawn in the plan only.", "Nichts ist verbreitert: Wanne (142 mm) und Deckel (150 mm) drucken 0,28 und 0,3 mm dick und tragen den Umriss; Boden, Deckelplatte und Deckelschaum sind deklarierte Platten; die Verbindungsleitung ist ein schlankes Teil, nur im Grundriss gezeichnet."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body 0.2 mm; black case, dark grey desk with the control surface as a lighter field in the plan.", "Körper 0,2 mm; schwarzes Case, dunkelgraues Pult mit der Bedienfläche als hellerem Feld im Grundriss."),
        "overlays": T("None.", "Keine."),
    },
}
VOLUME_TEXT = {
    50: [T("Own 1:50 model. Case: tray floor and four walls of 10 mm, lid top and four walls, each a box, so that the shells are hollow; four rubber feet, four ball corners on the tray and three on the lid (the fourth is missing), each the outer cap of a 36 mm sphere that wraps the corner and stays outside the shell, two hinge knuckles on the hinge axis, four latch plates on the tray with their catch plates on the lid, two handle plates, the foam plinth, two foam end blocks and the 30 mm lid foam. The lid rests open at 100 degrees; its solids are written in its own frame.", "Eigenes 1:50-Modell. Case: Wannenboden und vier Wände von 10 mm, Deckelplatte und vier Wände, je ein Quader, sodass die Schalen hohl sind; vier Gummifüße, vier Kugelecken an der Wanne und drei am Deckel (die vierte fehlt), jede die äußere Kappe einer 36-mm-Kugel, die die Ecke umfasst und außerhalb der Schale bleibt, zwei Scharnierrollen auf der Scharnierachse, vier Verschlussplatten an der Wanne mit ihren Gegenplatten am Deckel, zwei Griffplatten, der Schaumstoffsockel, zwei Stirnblöcke und der 30-mm-Deckelschaum. Der Deckel ruht bei 100 Grad offen; seine Körper stehen in seinem eigenen Koordinatensystem."),
         T("Desk: the chassis as the extrusion of its true side profile (rear 165 mm, front 75 mm, the panel sloping 9 degrees, the ledge of the armrest), two cheeks, the padded armrest, ten rows of turned knobs on the slope (one knob missing, its bare shaft stands instead), 24 mute buttons, every fader cap where it was left (one bare stem, one white replacement), the master section with 18 knobs, two large knobs, four group fader caps and the two master caps on their sliding bone, the scribble tape as texture. Rear compartment: the power supply with its 4 mm front panel, the link cable along the floor and up to the rear panel, two coils as rings, the mains plug.", "Pult: das Chassis als Extrusion seines wahren Seitenprofils (hinten 165 mm, vorn 75 mm, die Platte um 9 Grad geneigt, der Absatz der Handauflage), zwei Wangen, die gepolsterte Handauflage, zehn Reihen gedrehter Knöpfe auf der Schräge (ein Knopf fehlt, sein blanker Schaft steht dafür), 24 Mute-Tasten, jede Faderkappe dort, wo sie stehen blieb (ein blanker Schaft, eine weiße Ersatzkappe), die Summensektion mit 18 Knöpfen, zwei großen Knöpfen, vier Gruppenfaderkappen und den beiden Summenkappen an ihrem Schiebeknochen, der Beschriftungsstreifen als Textur. Hinteres Fach: das Netzteil mit seiner 4-mm-Frontplatte, die Verbindungsleitung am Boden entlang und hinauf zur Rückwand, zwei Kabelringe, der Netzstecker."),
         T("Thermal list: every body surface by reference and the outlet patch of the fan on top of the supply. Structure list: the plywood shells of tray and lid and the foam plinth by reference, the desk and the supply as their own 8 mm shells, the two hinge knuckles as joints, four masses; the tray has no permanent support solid because the case is lifted off the floor in two poses, its feet, the handles and the table are contacts of the poses.", "Thermische Liste: jede Körperoberfläche als Verweis und das Auslassfeld des Lüfters auf dem Netzteil. Tragwerksliste: die Sperrholzschalen von Wanne und Deckel und der Schaumstoffsockel als Verweis, Pult und Netzteil als eigene 8-mm-Schalen, die beiden Scharnierrollen als Gelenke, vier Massen; die Wanne hat keinen ständigen Auflagerkörper, weil das Case in zwei Posen vom Boden gehoben ist, Füße, Griffe und Tisch sind Kontakte der Posen.")],
    100: [T("Own 1:100 model for a 15 mm feature: the tray floor reaches the ground (feet merged), the walls are one ring, the lid a declared top sheet on a wall ring; no corners, hinges, latch or handle plates. The desk is chassis with the armrest merged, two cheeks, each knob row one bar of 16 by 16 mm, the faders bars of 22 by 15 mm with the master pair on its own bone; the supply is one block, the coils octagonal rings of 25 and 21 mm, the link cable one slender run.", "Eigenes 1:100-Modell für 15 mm kleinste Einzelheit: der Wannenboden reicht bis zum Boden (Füße aufgegangen), die Wände sind ein Ring, der Deckel eine deklarierte Platte auf einem Wandring; keine Ecken, Scharniere, Verschluss- und Griffplatten. Das Pult ist Chassis mit aufgegangener Handauflage, zwei Wangen, jede Knopfreihe eine Leiste von 16 mal 16 mm, die Fader Leisten von 22 mal 15 mm mit dem Summenpaar an seinem eigenen Knochen; das Netzteil ist ein Block, die Kabelringe sind achteckige Ringe von 25 und 21 mm, die Verbindungsleitung ein schlanker Lauf.")],
    200: [T("Own 1:200 model for a 30 mm feature: tray floor and lid top are declared sheets, the walls rings, the lid foam a declared sheet; the desk is one wedge 0.96 m long with cheeks and armrest merged, on a foam slab that fills the tray width; the supply is a block, the link cable one slender run. No controls, no coils; the master fader bone has no solid at this scale.", "Eigenes 1:200-Modell für 30 mm kleinste Einzelheit: Wannenboden und Deckelplatte sind deklarierte Platten, die Wände Ringe, der Deckelschaum eine deklarierte Platte; das Pult ist ein Keil von 0,96 m Länge mit aufgegangenen Wangen und Handauflage, auf einer Schaumstoffplatte in voller Wannenbreite; das Netzteil ist ein Block, die Verbindungsleitung ein schlanker Lauf. Keine Bedienelemente, keine Kabelringe; der Knochen der Summenfader hat in diesem Maßstab keinen Körper.")],
    500: [T("Own 1:500 model for a 75 mm feature and already minimal: tray floor sheet and wall ring, lid top sheet, wall ring and foam sheet, the desk as one wedge that takes the foam in and fills the tray from wall to wall down to the floor, the supply generalised to a block of 250 by 90 by 300 mm, the link cable one slender run. Nothing is widened: the 142 mm tray and the 150 mm lid carry the outline.", "Eigenes 1:500-Modell für 75 mm kleinste Einzelheit und bereits minimal: Wannenboden als Platte und Wandring, Deckelplatte, Wandring und Schaumplatte, das Pult als ein Keil, der den Schaumstoff aufnimmt und die Wanne von Wand zu Wand bis zum Boden füllt, das Netzteil generalisiert zu einem Block von 250 mal 90 mal 300 mm, die Verbindungsleitung ein schlanker Lauf. Nichts ist verbreitert: die 142-mm-Wanne und der 150-mm-Deckel tragen den Umriss.")],
}
TAGS = ["used", "instrument", "music", "second-hand", "amplification", "stage", "electrical", "heat-source", "electronics", "concert", "band", "plywood", "aluminium", "foam", "laminate", "lid", "case", "controls", "fan"]
NEW_TAGS = {"mixing-console": T("mixing console", "Mischpult"), "flight-case": T("flight case", "Flightcase"), "fader": T("fader", "Fader"), "power-supply": T("power supply", "Netzteil")}
SOURCE_EN = "Standards and literature are cited from general knowledge; the documents were not opened for this model."
SOURCE_DE = "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."


def tags():
    """🏷️ The tags with their titles: existing ids from the shared table, new ids handwritten."""
    with open(TAGS_FILE, encoding="utf8") as f:
        table = json.load(f)
    return [{"id": t, "title": table[t]} for t in TAGS] + [{"id": t, "title": table.get(t, title)} for t, title in NEW_TAGS.items()]


def asset():
    """🎚️ The whole asset."""
    lo, hi = bbox(50)
    mass = round(sum(b["mass"]["kg"] for b in RIG if "mass" in b), 3)
    return {
        "id": "used-mixing-console", "category": "appliances",
        "title": T("Used Mixing Console", "Gebrauchtes Mischpult"),
        "summary": T(f"A second-hand 24-channel analogue mixing desk of 0.96 x 0.62 x 0.165 m and 26 kg in its hinged flight case, as a dealer shows it with the lid open: shut, the case measures 0.94 x 1.06 x 0.29 m and weighs {mass} kg with the external power supply and the cables in the compartment behind the desk. Worn fader tracks, one fader without a cap and one with a white replacement cap, a missing aux knob, a torn scribble strip; on the case a missing ball corner, a replaced latch, a dented edge, scratches and sticker ghosts. At its nameplate mains input of {RATED_W} W the desk gives off {HEAT_CONSOLE_W} W and the supply {HEAT_PSU_W} W of heat.",
                     f"Ein gebrauchtes 24-Kanal-Analogmischpult von 0,96 x 0,62 x 0,165 m und 26 kg in seinem Flightcase mit Klappdeckel, wie ein Händler es mit offenem Deckel zeigt: geschlossen misst das Case 0,94 x 1,06 x 0,29 m und wiegt mit dem externen Netzteil und den Kabeln im Fach hinter dem Pult {str(mass).replace('.', ',')} kg. Abgegriffene Faderbahnen, ein Fader ohne Kappe und einer mit weißer Ersatzkappe, ein fehlender Aux-Knopf, ein abgerissener Beschriftungsstreifen; am Case eine fehlende Kugelecke, ein ersetzter Verschluss, eine verbeulte Kante, Kratzer und Aufkleberschatten. Bei der Nennaufnahme von {RATED_W} W gibt das Pult {HEAT_CONSOLE_W} W und das Netzteil {HEAT_PSU_W} W Wärme ab."),
        "tags": tags(),
        "provenance": {"author": "Semio staffage content (used and reclaimed completion, row 50)", "method": "handcrafted", "created": "2026-12-24", "references": [{"id": r[0], "citation": r[1]} for r in REFERENCES],
                       "notes": T("A type, not a brand: a 24-channel four-group analogue live desk of the 1990s and 2000s in a hinged plywood flight case, as rental companies, clubs and bands hand them on. Every number is in the reference table of the report (K/reports/used-mixing-console.md); dimensions are catalogue-typical values from general knowledge, masses are summed from section and density, the 200 W nameplate and the heat split are authored estimates within the catalogue range. Nothing is measured. " + SOURCE_EN,
                                  "Ein Typ, keine Marke: ein analoges 24-Kanal-Livepult mit vier Subgruppen der 1990er- und 2000er-Jahre in einem Sperrholz-Flightcase mit Klappdeckel, wie Verleiher, Vereine und Bands sie weitergeben. Jede Zahl steht in der Referenztabelle des Berichts (K/reports/used-mixing-console.md); Maße sind katalogtypische Werte aus allgemeiner Kenntnis, Massen aus Querschnitt und Dichte summiert, die 200 W des Typenschilds und die Wärmeaufteilung sind Schätzwerte im Katalogbereich. Nichts ist gemessen. " + SOURCE_DE)},
        "dimensions": {"heightM": round(hi[1] - lo[1], 4), "widthM": round(hi[0] - lo[0], 4), "depthM": round(hi[2] - lo[2], 4), "massKg": mass},
        "materials": materials(),
        "rig": {"kind": "mechanical", "root": "case", "bones": RIG},
        "anchors": anchors(),
        "representations": {str(s): {"status": "authored", "denominator": s, "validRange": {"minDenominator": RANGES[s][0], "maxDenominator": RANGES[s][1]}, "pens": PENS[s], "hatches": HATCHES[s], "geometry": geometry_of(s), "decisions": SCALE_TEXT[s]} for s in SCALES},
        "symbols": [],
        "poses": poses(),
        "clips": clips(),
        "thermal": {"environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
                    "passengers": [],
                    "operating": [{"id": "power", "title": T("Mains power of the desk through its external supply", "Netzleistung des Pults über sein externes Netzteil"), "levels": [{"v": 0, "title": T("Off", "Aus")}, {"v": 0.85, "title": T("On, typical draw (about 170 W)", "Ein, typische Aufnahme (etwa 170 W)")}, {"v": 1, "title": T("On at the nameplate input (200 W)", "Ein mit Nennaufnahme (200 W)")}]}],
                    "regions": regions(),
                    "emitters": [{"id": "psu-exhaust", "kind": "fan", "title": T("Warm air blown out of the top of the power supply by its 60 mm fan", "Warme Luft, die der 60-mm-Lüfter oben aus dem Netzteil bläst"), "anchor": "psu-vent", "directionDeg": 90, "diameterM": 0.06, "operatingKey": "power", "volumeFlowM3S": 0.004, "temperatureRiseK": 8, "source": "authored-estimate", "reference": "console-catalogue"}],
                    "assumptions": [T("An analogue desk draws nearly the same power whether or not signal passes: every watt of the 200 W nameplate input ends as heat in the room, 60 W in the transformer and the linear regulators of the external supply (70 percent efficiency), 140 W in the channel electronics under the control panel, which is the cooling surface of the desk.", "Ein Analogpult nimmt nahezu dieselbe Leistung auf, ob Signal anliegt oder nicht: jedes Watt der 200 W Nennaufnahme endet als Wärme im Raum, 60 W in Transformator und Linearreglern des externen Netzteils (70 Prozent Wirkungsgrad), 140 W in der Kanalelektronik unter der Bedienplatte, die die Kühlfläche des Pults ist."),
                                    T("The one electrical nameplate of the set is on the power supply; the desk is fed by it with direct current and carries 0 W. The fan carries about 39 W of the supply heat out of its top at 8 K above room air.", "Das einzige elektrische Typenschild des Ensembles sitzt am Netzteil; das Pult wird von ihm mit Gleichstrom gespeist und trägt 0 W. Der Lüfter trägt etwa 39 W der Netzteilwärme mit 8 K über Raumluft oben hinaus."),
                                    T("Aged surfaces: scratched phenolic laminate is matt (emissivity 0.90), dulled zinc plating radiates more than new (0.28 against 0.05 to 0.1), dulled aluminium extrusions 0.20. With the lid shut the desk, the supply, the foam and the cables are enclosed and exchange no heat with the room; the desk is never run in the shut case.", "Gealterte Oberflächen: zerkratztes Phenolharzlaminat ist matt (Emissionsgrad 0,90), matte Verzinkung strahlt mehr als neue (0,28 statt 0,05 bis 0,1), stumpfe Aluminiumprofile 0,20. Bei geschlossenem Deckel sind Pult, Netzteil, Schaumstoff und Kabel eingeschlossen und tauschen keine Wärme mit dem Raum; das Pult wird nie im geschlossenen Case betrieben.")]},
        "structure": {"gravityMS2": GRAVITY, "dynamics": "quasi-static", "supports": [],
                      "assumptions": [T("The desk of 26 kg lies on the 40 mm foam plinth, which spreads it over the 10 mm plywood floor of the tray; the supply of 6.5 kg lies on the floor behind it. The tray stands on four rubber feet. The open lid of 13 kg hangs on two stop hinges at the rear edge and leans 10 degrees back; its weight acts 0.12 m behind the hinge line, far inside the tipping edge of the rear feet. Carried, the two hands at the end handles are one pin support under the centre of mass; on a table the tray rests on its whole floor.", "Das Pult von 26 kg liegt auf dem 40-mm-Schaumstoffsockel, der es auf den 10-mm-Sperrholzboden der Wanne verteilt; das Netzteil von 6,5 kg liegt dahinter auf dem Boden. Die Wanne steht auf vier Gummifüßen. Der offene Deckel von 13 kg hängt an zwei Anschlagscharnieren an der Hinterkante und lehnt 10 Grad zurück; sein Gewicht greift 0,12 m hinter der Scharnierlinie an, weit innerhalb der Kippkante der hinteren Füße. Getragen sind die beiden Hände an den Stirngriffen ein gelenkiges Auflager unter dem Schwerpunkt; auf einem Tisch ruht die Wanne auf ihrem ganzen Boden."),
                                      T("Masses from section and density: tray 16.0 kg (9 mm plywood 1.48 m2 at 700 kg/m3 9.3, extrusions and fittings 3.5, foam 0.7, cables and plug 2.5); lid 13.0 kg (plywood 1.6 m2 10.1, extrusions and fittings 2.5, foam 0.4); desk 26.0 kg; supply 6.5 kg; together 61.5 kg.", "Massen aus Querschnitt und Dichte: Wanne 16,0 kg (9-mm-Sperrholz 1,48 m2 bei 700 kg/m3 9,3, Profile und Beschläge 3,5, Schaumstoff 0,7, Kabel und Stecker 2,5); Deckel 13,0 kg (Sperrholz 1,6 m2 10,1, Profile und Beschläge 2,5, Schaumstoff 0,4); Pult 26,0 kg; Netzteil 6,5 kg; zusammen 61,5 kg.")],
                      "clinical": False},
        "volumes": {str(s): {"status": "authored", "denominator": s, "body": body_solids(s), "thermal": thermal_solids(s), "structure": structure_solids(s), "decisions": VOLUME_TEXT[s]} for s in SCALES},
        "presentation": {"defaultPose": "stored", "defaultClip": "case-opening", "defaultScale": 50},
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
