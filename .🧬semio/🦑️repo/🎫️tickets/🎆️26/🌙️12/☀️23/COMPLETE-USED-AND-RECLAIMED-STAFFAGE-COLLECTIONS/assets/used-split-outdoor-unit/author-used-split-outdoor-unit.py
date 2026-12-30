"""❄️ Authoritative generator of the staffage asset `used-split-outdoor-unit`.

A used outdoor unit of a 3.5 kW split air conditioner, 0.80 x 0.55 x 0.29 m: a sun-bleached sheet-steel casing with one axial fan
behind a wire guard, a finned coil round the back and the right side with flattened fins, two capped flare valves, and its two
wall brackets with the cut anchors beside it on a small one-way pallet. Stored, carried, and reinstalled on its brackets
running with a warm jet. Every hand-chosen number is stated here; running the script rewrites `🔣️.json` next to it.

@see ../../brief.md
@see ../../../../../🌙️11/☀️22/USED-HVAC-COMPONENTS-STAFFAGE-COLLECTION/brief.md
"""

import importlib.util
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
SLUG = "used-split-outdoor-unit"
TAGS = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
_SPEC = importlib.util.spec_from_file_location("texts", HERE / "author-texts.py")
TX = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(TX)

PAL_H = 0.10
UX, UY = 0.03, PAL_H
FAN_U, FAN_V, FAN_W = 0.17, 0.30, -0.03
BX, BY = 0.55, PAL_H
NEAR_W, FAR_W = -0.45, -0.38
WALL_X, SILL_Y, WALL_GAP = 1.20, 0.80, 0.10
LIFT_DY = 0.40
UNIT_DX, UNIT_DY = WALL_X + WALL_GAP - UX, SILL_Y - UY
BR_DX, BR_DY = WALL_X - BX, SILL_Y - BY
FOOT_W = (-0.19, 0.35)
NEAR_DZ, FAR_DZ = FOOT_W[0] - NEAR_W, (FOOT_W[1] - FAR_W) - (FOOT_W[0] - NEAR_W)
RHO_SPRUCE = 450.0
G = 9.81
UNIT_KG, FAN_KG, BRACKET_KG = 29.1, 0.5, 1.7
PALLET_KG = round((5 * 0.10 * 0.02 * 1.0 + 3 * 0.08 * 0.08 * 0.6) * RHO_SPRUCE, 2)
MASS = round(UNIT_KG + FAN_KG + 2 * BRACKET_KG + PALLET_KG, 2)
CHARGE_KG = 0.95
CHARGE_N = round(CHARGE_KG * G, 1)

BONE_AT = {"pallet": (0.0, 0.0, 0.0), "unit": (UX, UY, 0.0), "fan": (UX + FAN_U, UY + FAN_V, FAN_W), "bracket-near": (BX, BY, NEAR_W), "bracket-far": (BX, BY, FAR_W)}
FLIPPED = {"bracket-near", "bracket-far"}


def t(en, de):
    """📝 One bilingual text."""
    return {"en": en, "de": de}


def dez(x):
    """🇩🇪 A number with a decimal comma."""
    return str(x).replace(".", ",")


def r6(x):
    """🎯 Round to micrometres."""
    return round(x, 6)


def pts(points):
    """📍 Rounded point list."""
    return [[r6(a), r6(b)] for a, b in points]


def ring(c1, c2, radius, n=32):
    """⭕ A regular polygon about a centre."""
    return [(c1 + radius * math.cos(2 * math.pi * k / n), c2 + radius * math.sin(2 * math.pi * k / n)) for k in range(n)]


def box(id_, bone, material, tone, region, u, v, w, part="none", hide="", **extra):
    """📦 A box in the rest frame of its bone: u along the bone, v up, w to the left."""
    solid = {"kind": "box", "size": [r6(u[1] - u[0]), r6(v[1] - v[0]), r6(w[1] - w[0])], "transform": {"translation": [r6((u[0] + u[1]) / 2), r6((v[0] + v[1]) / 2), r6((w[0] + w[1]) / 2)]}}
    return {"id": id_, "bone": bone, "material": material, "tone": tone, "region": region, "u": u, "v": v, "w": w, "part": part, "hide": hide, "solid": solid, "round": None, "extra": extra}


def cyl(id_, bone, material, tone, region, axis, a, c, radius, part="none", hide="", **extra):
    """🥫 A turned part along the axis `u`, `v` or `w` of its bone between `a`, centred at `c` in the two other axes."""
    if axis == "u":
        solid = {"kind": "revolve", "profile": pts([(a[0], radius), (a[1], radius)]), "axis": [1, 0, 0], "origin": [0, r6(c[0]), r6(c[1])]}
        u, v, w = a, (c[0] - radius, c[0] + radius), (c[1] - radius, c[1] + radius)
    elif axis == "v":
        solid = {"kind": "revolve", "profile": pts([(a[0], radius), (a[1], radius)]), "axis": [0, 1, 0], "origin": [r6(c[0]), 0, r6(c[1])]}
        u, v, w = (c[0] - radius, c[0] + radius), a, (c[1] - radius, c[1] + radius)
    else:
        solid = {"kind": "revolve", "profile": pts([(a[0], radius), (a[1], radius)]), "axis": [0, 0, 1], "origin": [r6(c[0]), r6(c[1]), 0]}
        u, v, w = (c[0] - radius, c[0] + radius), (c[1] - radius, c[1] + radius), a
    return {"id": id_, "bone": bone, "material": material, "tone": tone, "region": region, "u": u, "v": v, "w": w, "part": part, "hide": hide, "solid": solid, "round": axis, "extra": extra}


def raw(id_, bone, material, tone, region, solid, u, v, w, part="none", hide="", **extra):
    """🗿 A part with a solid of its own and the box it fills."""
    return {"id": id_, "bone": bone, "material": material, "tone": tone, "region": region, "u": u, "v": v, "w": w, "part": part, "hide": hide, "solid": solid, "round": None, "extra": extra}


def hoop(id_, at_u, radius, wire, hide=""):
    """➰ A guard wire ring about the fan axis: a closed octagon section revolved about u."""
    loop = [(at_u + wire * math.cos(math.pi / 4 * k + math.pi / 8), radius + wire * math.sin(math.pi / 4 * k + math.pi / 8)) for k in range(8)]
    solid = {"kind": "revolve", "profile": pts(loop + loop[:1]), "axis": [1, 0, 0], "origin": [0, FAN_V, FAN_W], "slender": True}
    return raw(id_, "unit", "guard-wire", 0.3, "fan-guard", solid, (at_u - wire, at_u + wire), (FAN_V - radius - wire, FAN_V + radius + wire), (FAN_W - radius - wire, FAN_W + radius + wire), hide=hide, hoop=radius)


def spokes(id_, count, u0, r0, u1, r1, wire):
    """🕸️ The radial wires of the guard from the centre cap to the rim."""
    solid = {"kind": "capsule", "p0": [u0, r6(FAN_V + r0), FAN_W], "p1": [u1, r6(FAN_V + r1), FAN_W], "r0": wire, "r1": wire, "slender": True, "repeat": {"count": count, "rotationRad": r6(2 * math.pi / count), "rotationAxis": [1, 0, 0], "origin": [0, FAN_V, FAN_W]}}
    return raw(id_, "unit", "guard-wire", 0.3, "fan-guard", solid, (u1, u0), (FAN_V - r1, FAN_V + r1), (FAN_W - r1, FAN_W + r1), hide="efp")


def panel_with_opening(id_, u0, u1, v0, v1, w0, w1, radius, cv=FAN_V):
    """🚪 The front panel: a plate across the casing with the round fan opening."""
    solid = {"kind": "extrude", "profile": pts([(v0, w0), (v1, w0), (v1, w1), (v0, w1)]), "holes": [pts(ring(cv, FAN_W, radius))], "plane": "yz", "from": u0, "to": u1}
    return raw(id_, "unit", "bleached-paint", 0.72, "casing", solid, (u0, u1), (v0, v1), (w0, w1))


def coil_l(id_, back, side, v0, v1, u_end, w_end=0.22, inset=0.0):
    """🧱 The finned coil as an L round the back and the right side, pushed up from the base pan."""
    w0, u0 = -0.30 + inset, inset
    profile = [(w0, u0), (w_end, u0), (w_end, back), (-0.30 + side, back), (-0.30 + side, u_end), (w0, u_end)]
    solid = {"kind": "extrude", "profile": pts(profile), "plane": "zx", "from": v0, "to": v1}
    return raw(id_, "unit", "fins-aluminium", 0.35, "coil", solid, (u0, u_end), (v0, v1), (w0, w_end), part="joint")


BACK_DENT = [(0.17, -0.21), (0.20, -0.24), (0.27, -0.235), (0.31, -0.19), (0.30, -0.09), (0.25, -0.04), (0.19, -0.07), (0.16, -0.14)]
SIDE_DENT = [(0.045, 0.31), (0.07, 0.285), (0.115, 0.295), (0.135, 0.34), (0.125, 0.40), (0.085, 0.425), (0.05, 0.395)]
BLADE = [(0.04, -0.03), (0.10, -0.065), (0.17, -0.075), (0.20, -0.05), (0.20, 0.02), (0.185, 0.06), (0.14, 0.055), (0.09, 0.04), (0.04, 0.03)]
PITCH = math.radians(25)


def blades(id_, thickness, outline=BLADE, pitch=PITCH):
    """🌀 Three pitched blades: a sickle outline in the plane across the shaft, turned about its radius and repeated about the shaft."""
    solid = {"kind": "extrude", "profile": pts(outline), "plane": "yz", "from": r6(-thickness / 2), "to": r6(thickness / 2), "transform": {"rotation": [0, r6(math.sin(pitch / 2)), 0, r6(math.cos(pitch / 2))], "translation": [0.03, 0, 0]}, "repeat": {"count": 3, "rotationRad": r6(2 * math.pi / 3), "rotationAxis": [1, 0, 0], "origin": [0, 0, 0]}}
    return raw(id_, "fan", "fan-plastic", 0.45, "fan", solid, (0.0, 0.06), (-0.21, 0.21), (-0.21, 0.21), hide="efp", outline=outline, pitch=pitch)


def channel_arm(id_, bone, wc, wall):
    """🔧 The bracket arm: a pressed channel open downwards, pushed along the arm."""
    profile = [(0, wc - 0.02), (0, wc + 0.02), (-0.03, wc + 0.02), (-0.03, wc + 0.02 - wall), (-wall, wc + 0.02 - wall), (-wall, wc - 0.02 + wall), (-0.03, wc - 0.02 + wall), (-0.03, wc - 0.02)]
    solid = {"kind": "extrude", "profile": pts(profile), "plane": "yz", "from": 0, "to": 0.42}
    return raw(id_, bone, "bracket-steel", 0.45, "brackets", solid, (0, 0.42), (-0.03, 0), (wc - 0.02, wc + 0.02), part="member")


def channel_leg(id_, bone, wc, wall):
    """🔧 The bracket wall leg: a pressed channel open to the room, pushed down the wall."""
    profile = [(wc - 0.02, 0), (wc + 0.02, 0), (wc + 0.02, 0.03), (wc + 0.02 - wall, 0.03), (wc + 0.02 - wall, wall), (wc - 0.02 + wall, wall), (wc - 0.02 + wall, 0.03), (wc - 0.02, 0.03)]
    solid = {"kind": "extrude", "profile": pts(profile), "plane": "zx", "from": -0.30, "to": -0.03}
    return raw(id_, bone, "bracket-steel", 0.45, "brackets", solid, (0, 0.03), (-0.30, -0.03), (wc - 0.02, wc + 0.02), part="member")


STRUT = [(0.0294, -0.2817), (0.3394, -0.0317), (0.3206, -0.0083), (0.0106, -0.2583)]


def strut(id_, bone, wc, half):
    """📐 The diagonal flat bar of a bracket, welded into both channels."""
    solid = {"kind": "extrude", "profile": pts(STRUT), "plane": "xy", "from": r6(wc - half), "to": r6(wc + half)}
    return raw(id_, bone, "bracket-steel", 0.4, "brackets", solid, (0.0106, 0.3394), (-0.2817, -0.0083), (wc - half, wc + half), part="member", outline=STRUT)


def pallet_50():
    """🪵 The one-way pallet 1000 x 600 x 100 mm as built: three bearers 80 x 80 mm and five deck boards 100 x 20 mm."""
    out = [box(f"bearer-{n}", "pallet", "spruce-weathered", 0.5, "pallet", (0, 0.6), (0, 0.08), w, part="member") for n, w in (("near", (-0.5, -0.42)), ("mid", (-0.04, 0.04)), ("far", (0.42, 0.5)))]
    out += [box(f"deck-board-{k + 1}", "pallet", "spruce-weathered", 0.58, "pallet", (u0, u0 + 0.10), (0.08, 0.10), (-0.5, 0.5), part="joint") for k, u0 in enumerate((0.0, 0.125, 0.25, 0.375, 0.5))]
    return out


def parts_50():
    """🔩 1:50, smallest feature 7.5 mm: every panel as an 8 mm plate round the hollow casing, the coil with its flattened patches, the guard wire by wire, both valves with their caps, the brackets as channels with their cut anchors."""
    out = pallet_50()
    out.append(box("foot-near", "unit", "galvanised-steel", 0.4, "base", (0, 0.28), (0, 0.02), (-0.215, -0.165), part="joint"))
    out.append(box("foot-far", "unit", "galvanised-steel", 0.4, "base", (0, 0.28), (0, 0.02), (0.325, 0.375), part="joint"))
    out.append(box("base-pan", "unit", "galvanised-steel", 0.45, "base", (0, 0.265), (0.02, 0.05), (-0.30, 0.46), part="member"))
    out.append(coil_l("coil-core", 0.025, 0.025, 0.05, 0.542, 0.205, inset=0.008))
    out.append(raw("coil-back-fins", "unit", "fins-aluminium", 0.3, "coil", {"kind": "extrude", "profile": pts([(0.05, -0.30), (0.542, -0.30), (0.542, 0.22), (0.05, 0.22)]), "holes": [pts(BACK_DENT)], "plane": "yz", "from": 0, "to": 0.008}, (0, 0.008), (0.05, 0.542), (-0.30, 0.22)))
    out.append(raw("coil-side-fins", "unit", "fins-aluminium", 0.3, "coil", {"kind": "extrude", "profile": pts([(0.008, 0.05), (0.205, 0.05), (0.205, 0.542), (0.008, 0.542)]), "holes": [pts(SIDE_DENT)], "plane": "xy", "from": -0.30, "to": -0.292}, (0.008, 0.205), (0.05, 0.542), (-0.30, -0.292)))
    out.append(box("back-panel", "unit", "bleached-paint", 0.6, "casing", (0, 0.008), (0.05, 0.542), (0.22, 0.46)))
    out.append(box("partition", "unit", "galvanised-steel", 0.45, "casing", (0.008, 0.257), (0.05, 0.542), (0.22, 0.228), hide="efp"))
    out.append(box("side-panel", "unit", "bleached-paint", 0.66, "casing", (0.008, 0.257), (0.05, 0.542), (0.452, 0.46)))
    out.append(box("side-strip", "unit", "bleached-paint", 0.7, "casing", (0.205, 0.257), (0.05, 0.542), (-0.30, -0.292)))
    out.append(panel_with_opening("front-panel", 0.257, 0.265, 0.05, 0.542, -0.30, 0.46, 0.215))
    out.append(box("top-panel", "unit", "bleached-paint", 0.8, "casing", (0, 0.265), (0.542, 0.55), (-0.30, 0.46)))
    out.append(box("side-cover", "unit", "cover-plastic", 0.6, "casing", (0.06, 0.21), (0.21, 0.45), (0.46, 0.48)))
    for name, v, body, nut in (("liquid", 0.10, 0.010, 0.011), ("gas", 0.155, 0.012, 0.0135)):
        out.append(cyl(f"{name}-valve", "unit", "brass", 0.5, "valves", "w", (0.46, 0.488), (0.16, v), body))
        out.append(cyl(f"{name}-flare-cap", "unit", "brass", 0.55, "valves", "w", (0.488, 0.50), (0.16, v), nut))
        out.append(cyl(f"{name}-stem-cap", "unit", "brass", 0.55, "valves", "u", (0.165, 0.19), (v, 0.474), 0.008))
    out.append(cyl("fan-motor", "unit", "galvanised-steel", 0.3, "fan", "u", (0.085, 0.17), (FAN_V, FAN_W), 0.045, part="joint", hide="efp"))
    out.append(box("motor-rail-near", "unit", "galvanised-steel", 0.35, "fan", (0.10, 0.115), (0.05, 0.542), (-0.075, -0.055), part="joint", hide="efp"))
    out.append(box("motor-rail-far", "unit", "galvanised-steel", 0.35, "fan", (0.10, 0.115), (0.05, 0.542), (-0.005, 0.015), part="joint", hide="efp"))
    out.append(raw("compressor", "unit", "compressor-steel", 0.15, "compressor", {"kind": "revolve", "profile": pts([(0.05, 0.055), (0.30, 0.055), (0.322, 0.042), (0.335, 0.015)]), "axis": [0, 1, 0], "origin": [0.13, 0, 0.34]}, (0.075, 0.185), (0.05, 0.335), (0.285, 0.395), hide="efp"))
    out.append(cyl("accumulator", "unit", "compressor-steel", 0.15, "compressor", "v", (0.10, 0.27), (0.185, 0.396), 0.024, hide="efp"))
    out.append(box("control-box", "unit", "galvanised-steel", 0.4, "electrics", (0.03, 0.23), (0.43, 0.542), (0.24, 0.44), hide="efp"))
    out.append(hoop("guard-rim", 0.269, 0.225, 0.004, hide="ep"))
    out.append(hoop("guard-ring-1", 0.27323, 0.17, 0.003, hide="ep"))
    out.append(hoop("guard-ring-2", 0.27746, 0.115, 0.003, hide="ep"))
    out.append(hoop("guard-ring-3", 0.28169, 0.06, 0.003, hide="ep"))
    out.append(spokes("guard-spokes", 8, 0.284, 0.03, 0.269, 0.225, 0.0025))
    out.append(cyl("guard-cap", "unit", "guard-wire", 0.35, "fan-guard", "u", (0.280, 0.288), (FAN_V, FAN_W), 0.032, hide="ep"))
    out.append(cyl("fan-hub", "fan", "fan-plastic", 0.3, "fan", "u", (0, 0.055), (0, 0), 0.05, part="member", hide="efp"))
    out.append(blades("fan-blades", 0.008))
    for bone, wc in (("bracket-near", 0.0), ("bracket-far", 0.0)):
        name = bone.split("-")[1]
        out.append(channel_arm(f"arm-{name}", bone, wc, 0.008))
        out.append(channel_leg(f"leg-{name}", bone, wc, 0.008))
        out.append(strut(f"strut-{name}", bone, wc, 0.004))
        for k, v in (("upper", -0.06), ("lower", -0.20)):
            out.append(cyl(f"anchor-{name}-{k}", bone, "anchor-steel", 0.3, "brackets", "u", (0, 0.032), (v, wc), 0.006, part="joint"))
            out.append(cyl(f"anchor-nut-{name}-{k}", bone, "anchor-steel", 0.35, "brackets", "u", (0.008, 0.018), (v, wc), 0.0095))
    return out


def parts_100():
    """🔩 1:100, smallest feature 15 mm: panels of 15 mm, the coil one L of 25 mm, rim, two rings and four spokes of the guard, valves as two stubs, brackets as bars with a strut."""
    out = [box(f"bearer-{n}", "pallet", "spruce-weathered", 0.5, "pallet", (0, 0.6), (0, 0.08), w, part="member") for n, w in (("near", (-0.5, -0.42)), ("mid", (-0.04, 0.04)), ("far", (0.42, 0.5)))]
    out += [box(f"deck-board-{k + 1}", "pallet", "spruce-weathered", 0.58, "pallet", (u0, u0 + 0.16), (0.08, 0.10), (-0.5, 0.5), part="joint") for k, u0 in enumerate((0.0, 0.22, 0.44))]
    out.append(box("foot-near", "unit", "galvanised-steel", 0.4, "base", (0, 0.28), (0, 0.02), (-0.215, -0.165), part="joint"))
    out.append(box("foot-far", "unit", "galvanised-steel", 0.4, "base", (0, 0.28), (0, 0.02), (0.325, 0.375), part="joint"))
    out.append(box("base-pan", "unit", "galvanised-steel", 0.45, "base", (0, 0.265), (0.02, 0.05), (-0.30, 0.46), part="member"))
    out.append(coil_l("coil-core", 0.025, 0.025, 0.05, 0.535, 0.25))
    out.append(box("back-panel", "unit", "bleached-paint", 0.6, "casing", (0, 0.015), (0.05, 0.535), (0.22, 0.46)))
    out.append(box("partition", "unit", "galvanised-steel", 0.45, "casing", (0.015, 0.25), (0.05, 0.535), (0.22, 0.235), hide="efp"))
    out.append(box("side-panel", "unit", "bleached-paint", 0.66, "casing", (0.015, 0.25), (0.05, 0.535), (0.445, 0.46)))
    out.append(panel_with_opening("front-panel", 0.25, 0.265, 0.05, 0.535, -0.30, 0.46, 0.215))
    out.append(box("top-panel", "unit", "bleached-paint", 0.8, "casing", (0, 0.265), (0.535, 0.55), (-0.30, 0.46)))
    out.append(box("side-cover", "unit", "cover-plastic", 0.6, "casing", (0.06, 0.21), (0.21, 0.45), (0.46, 0.48)))
    out.append(cyl("liquid-valve", "unit", "brass", 0.5, "valves", "w", (0.46, 0.50), (0.16, 0.10), 0.011))
    out.append(cyl("gas-valve", "unit", "brass", 0.5, "valves", "w", (0.46, 0.50), (0.16, 0.155), 0.0135))
    out.append(cyl("fan-motor", "unit", "galvanised-steel", 0.3, "fan", "u", (0.085, 0.17), (FAN_V, FAN_W), 0.045, part="joint", hide="efp"))
    out.append(box("motor-rail-near", "unit", "galvanised-steel", 0.35, "fan", (0.10, 0.115), (0.05, 0.535), (-0.08, -0.06), part="joint", hide="efp"))
    out.append(box("motor-rail-far", "unit", "galvanised-steel", 0.35, "fan", (0.10, 0.115), (0.05, 0.535), (0.0, 0.02), part="joint", hide="efp"))
    out.append(cyl("compressor", "unit", "compressor-steel", 0.15, "compressor", "v", (0.05, 0.33), (0.13, 0.34), 0.055, hide="efp"))
    out.append(box("control-box", "unit", "galvanised-steel", 0.4, "electrics", (0.03, 0.23), (0.43, 0.535), (0.24, 0.44), hide="efp"))
    out.append(hoop("guard-rim", 0.269, 0.225, 0.004, hide="ep"))
    out.append(hoop("guard-ring-1", 0.27323, 0.17, 0.003, hide="ep"))
    out.append(hoop("guard-ring-2", 0.27746, 0.115, 0.003, hide="ep"))
    out.append(spokes("guard-spokes", 4, 0.284, 0.03, 0.269, 0.225, 0.0025))
    out.append(cyl("guard-cap", "unit", "guard-wire", 0.35, "fan-guard", "u", (0.273, 0.288), (FAN_V, FAN_W), 0.035, hide="ep"))
    out.append(cyl("fan-hub", "fan", "fan-plastic", 0.3, "fan", "u", (0, 0.055), (0, 0), 0.05, part="member", hide="efp"))
    out.append(blades("fan-blades", 0.015, [(0.04, -0.03), (0.11, -0.07), (0.19, -0.07), (0.20, 0.0), (0.18, 0.06), (0.10, 0.045), (0.04, 0.03)]))
    for bone, wc in (("bracket-near", 0.0), ("bracket-far", 0.0)):
        name = bone.split("-")[1]
        out.append(box(f"arm-{name}", bone, "bracket-steel", 0.45, "brackets", (0, 0.42), (-0.03, 0), (wc - 0.02, wc + 0.02), part="member"))
        out.append(box(f"leg-{name}", bone, "bracket-steel", 0.45, "brackets", (0, 0.03), (-0.30, -0.03), (wc - 0.02, wc + 0.02), part="member"))
        out.append(strut(f"strut-{name}", bone, wc, 0.0075))
    return out


def parts_200():
    """🔩 1:200, smallest feature 30 mm: walls of 30 mm, feet and pan one plinth, the deck one slab, the guard its rim and a cross of four spokes that end at a hub ring, the valves one block, the brackets two plain angles."""
    out = [box(f"bearer-{n}", "pallet", "spruce-weathered", 0.5, "pallet", (0, 0.6), (0, 0.07), w, part="member") for n, w in (("near", (-0.5, -0.42)), ("mid", (-0.04, 0.04)), ("far", (0.42, 0.5)))]
    out.append(box("deck", "pallet", "spruce-weathered", 0.58, "pallet", (0, 0.6), (0.07, 0.10), (-0.5, 0.5), part="joint"))
    out.append(box("base-pan", "unit", "galvanised-steel", 0.45, "base", (0, 0.265), (0, 0.05), (-0.30, 0.46), part="member"))
    out.append(coil_l("coil-core", 0.03, 0.03, 0.05, 0.52, 0.235))
    out.append(box("back-panel", "unit", "bleached-paint", 0.6, "casing", (0, 0.03), (0.05, 0.52), (0.22, 0.46)))
    out.append(box("partition", "unit", "galvanised-steel", 0.45, "casing", (0.03, 0.235), (0.05, 0.52), (0.22, 0.25), hide="efp"))
    out.append(box("side-panel", "unit", "bleached-paint", 0.66, "casing", (0.03, 0.235), (0.05, 0.52), (0.43, 0.46)))
    out.append(panel_with_opening("front-panel", 0.235, 0.265, 0.05, 0.52, -0.30, 0.46, 0.21))
    out.append(box("top-panel", "unit", "bleached-paint", 0.8, "casing", (0, 0.265), (0.52, 0.55), (-0.30, 0.46)))
    out.append(box("valve-block", "unit", "brass", 0.5, "valves", (0.14, 0.18), (0.08, 0.18), (0.46, 0.50)))
    out.append(cyl("fan-motor", "unit", "galvanised-steel", 0.3, "fan", "u", (0.085, 0.17), (FAN_V, FAN_W), 0.045, part="joint", hide="efp"))
    out.append(box("motor-post", "unit", "galvanised-steel", 0.35, "fan", (0.09, 0.12), (0.05, 0.52), (-0.045, -0.015), part="joint", hide="efp"))
    out.append(cyl("compressor", "unit", "compressor-steel", 0.15, "compressor", "v", (0.05, 0.33), (0.13, 0.34), 0.055, hide="efp"))
    out.append(box("control-box", "unit", "galvanised-steel", 0.4, "electrics", (0.04, 0.22), (0.42, 0.52), (0.26, 0.42), hide="efp"))
    out.append(hoop("guard-rim", 0.269, 0.225, 0.004))
    out.append(hoop("guard-hub", 0.269, 0.03, 0.004, hide="efp"))
    out.append(spokes("guard-spokes", 4, 0.269, 0.03, 0.269, 0.225, 0.0025))
    out.append(cyl("fan-hub", "fan", "fan-plastic", 0.3, "fan", "u", (0, 0.055), (0, 0), 0.05, part="member", hide="efp"))
    out.append(blades("fan-blades", 0.03, [(0.04, -0.035), (0.12, -0.075), (0.20, -0.06), (0.20, 0.04), (0.12, 0.06), (0.04, 0.035)], 0.0))
    for bone, wc in (("bracket-near", 0.0), ("bracket-far", 0.0)):
        name = bone.split("-")[1]
        out.append(box(f"arm-{name}", bone, "bracket-steel", 0.45, "brackets", (0, 0.42), (-0.03, 0), (wc - 0.02, wc + 0.02), part="member"))
        out.append(box(f"leg-{name}", bone, "bracket-steel", 0.45, "brackets", (0, 0.03), (-0.30, -0.03), (wc - 0.02, wc + 0.02), part="member"))
    return out


def parts_500():
    """🔩 1:500, smallest feature 75 mm: one pallet slab, a casing of 75 mm walls with the fan as one disc in its opening, a valve block, both brackets as one widened angle."""
    out = [box("deck", "pallet", "spruce-weathered", 0.55, "pallet", (0, 0.6), (0, 0.10), (-0.5, 0.5), part="member")]
    out.append(box("base-pan", "unit", "galvanised-steel", 0.45, "base", (0, 0.265), (0, 0.14), (-0.30, 0.46), part="member"))
    out.append(coil_l("coil-core", 0.075, 0.075, 0.14, 0.475, 0.19))
    out.append(box("back-panel", "unit", "bleached-paint", 0.6, "casing", (0, 0.075), (0.14, 0.475), (0.22, 0.46)))
    out.append(box("partition", "unit", "galvanised-steel", 0.45, "casing", (0.075, 0.19), (0.14, 0.475), (0.22, 0.295), hide="efp"))
    out.append(box("side-panel", "unit", "bleached-paint", 0.66, "casing", (0.075, 0.19), (0.14, 0.475), (0.385, 0.46)))
    out.append(panel_with_opening("front-panel", 0.19, 0.265, 0.14, 0.475, -0.30, 0.46, 0.15))
    out.append(box("top-panel", "unit", "bleached-paint", 0.8, "casing", (0, 0.265), (0.475, 0.55), (-0.30, 0.46)))
    out.append(box("valve-block", "unit", "brass", 0.5, "valves", (0.09, 0.19), (0.14, 0.24), (0.40, 0.50), hide="fp"))
    out.append(cyl("compressor", "unit", "compressor-steel", 0.15, "compressor", "v", (0.14, 0.33), (0.1325, 0.34), 0.04, hide="efp"))
    out.append(box("control-box", "unit", "galvanised-steel", 0.4, "electrics", (0.075, 0.19), (0.40, 0.475), (0.295, 0.385), hide="efp"))
    out.append(cyl("guard-disc", "unit", "guard-wire", 0.3, "fan-guard", "u", (0.215, 0.29), (FAN_V, FAN_W), 0.18))
    out.append(cyl("fan-disc", "fan", "fan-plastic", 0.35, "fan", "u", (-0.095, 0.02), (0, 0), 0.14, part="member", hide="efp"))
    profile = [(0, 0), (0.42, 0), (0.42, -0.075), (0.075, -0.075), (0.075, -0.30), (0, -0.30)]
    out.append(raw("angle-pair", "bracket-near", "bracket-steel", 0.45, "brackets", {"kind": "extrude", "profile": pts(profile), "plane": "xy", "from": -0.0225, "to": 0.0925}, (0, 0.42), (-0.30, 0), (-0.0225, 0.0925), part="member", outline=profile, members=["bracket-far"]))
    return out


PARTS = {50: parts_50(), 100: parts_100(), 200: parts_200(), 500: parts_500()}


def body_solid(p):
    """🧊 The body solid of one part."""
    s = {"id": p["id"], "bone": p["bone"], "material": p["material"], "role": "body", "tone": p["tone"]}
    s.update(p["solid"])
    return s


HIDDEN = ("compressor", "electrics", "fan")
JET_AT = {50: "guard-cap", 100: "guard-cap", 200: "guard-rim", 500: "guard-disc"}


def thermal_solids(scale):
    """🌡️ The thermal list of one scale: visible regions reuse their body solids, hidden regions state their own, the guard carries the jet."""
    out = []
    for p in PARTS[scale]:
        s = dict(body_solid(p), id=f"th-{p['id']}", region=p["region"]) if p["region"] in HIDDEN else {"id": f"th-{p['id']}", "of": p["id"], "region": p["region"]}
        out.append(s)
        if p["id"] == JET_AT[scale]:
            out.append(dict(body_solid(p), id="th-warm-jet", region=p["region"], tags=["warm-jet"]))
    return out


def structure_solids(scale):
    """🏗️ The structure list of one scale: every load-bearing part as member or joint of its bone."""
    out = []
    for p in PARTS[scale]:
        if p["part"] == "none":
            continue
        s = {"id": f"st-{p['id']}", "of": p["id"], "member": p["bone"], "part": p["part"]}
        if p["extra"].get("members"):
            s["members"] = p["extra"]["members"]
        out.append(s)
    return out


def shape(id_, bone, role, z, filled, tone, geom, region=None, material=None, solid=None):
    """✏️ One 2D shape."""
    s = {"id": id_, "bone": bone, "role": role, "z": r6(z), "filled": filled, "tone": tone}
    if region:
        s["region"] = region
    if material:
        s["material"] = material
    s.update(geom)
    if solid:
        s["solid"] = solid
    return s


def rect(x, y, w, h):
    """▭ A rect geometry."""
    return {"kind": "rect", "x": r6(x), "y": r6(y), "w": r6(w), "h": r6(h)}


def circ(cx, cy, rad):
    """⚪ An ellipse geometry of equal radii."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(rad), "ry": r6(rad)}


def poly(points, closed=False):
    """〰️ A polyline geometry."""
    return {"kind": "poly", "points": pts(points), "closed": closed}


def local_geom(p):
    """📐 The side view of a part in the frame of its bone."""
    if p["extra"].get("outline") and p["bone"] in FLIPPED:
        return poly(p["extra"]["outline"], True)
    if p["round"] == "w":
        return circ((p["u"][0] + p["u"][1]) / 2, (p["v"][0] + p["v"][1]) / 2, (p["u"][1] - p["u"][0]) / 2)
    return rect(p["u"][0], p["v"][0], p["u"][1] - p["u"][0], p["v"][1] - p["v"][0])


def drawn(p, view):
    """🖊️ A part in one view: bone-local in the side elevation, rest coordinates in front and plan, swept solids for the brackets that turn."""
    ox, oy, oz = BONE_AT[p["bone"]]
    flipped = p["bone"] in FLIPPED
    if view == "elevation":
        return shape(p["id"], p["bone"], "body", 2 - (oz + p["w"][0]), True, p["tone"], local_geom(p), p["region"], p["material"])
    if flipped:
        z = 1 + (ox - p["u"][0] if view == "front" else oy - p["v"][0])
        return shape(p["id"], p["bone"], "body", z, True, p["tone"], local_geom(p), p["region"], p["material"], {"kind": "extruded", "sweep": "w", "z0": r6(oz + p["w"][0]), "z1": r6(oz + p["w"][1])})
    x0, x1, y0, y1, z0, z1 = ox + p["u"][0], ox + p["u"][1], oy + p["v"][0], oy + p["v"][1], oz + p["w"][0], oz + p["w"][1]
    if view == "front":
        geom = circ((z0 + z1) / 2, (y0 + y1) / 2, (z1 - z0) / 2) if p["round"] == "u" else rect(z0, y0, z1 - z0, y1 - y0)
        if p["extra"].get("hoop"):
            return shape(p["id"], p["bone"], "detail", 1 + x1, False, 0.25, circ(oz + FAN_W, oy + FAN_V, p["extra"]["hoop"]), p["region"], p["material"])
        return shape(p["id"], p["bone"], "body", 1 + x1, True, p["tone"], geom, p["region"], p["material"])
    geom = circ((x0 + x1) / 2, (z0 + z1) / 2, (x1 - x0) / 2) if p["round"] == "v" else rect(x0, z0, x1 - x0, z1 - z0)
    return shape(p["id"], p["bone"], "body", 1 + y1, True, p["tone"], geom, p["region"], p["material"])


def projected(scale, view):
    """🗂️ Every part of a scale that shows in a view."""
    return [drawn(p, view) for p in PARTS[scale] if view[0] not in p["hide"]]


FY, FZ = UY + FAN_V, FAN_W


def line(id_, bone, role, z, tone, points, region):
    """➖ An open stroke."""
    return shape(id_, bone, role, z, False, tone, poly(points), region)


GUARD_50 = [(0.265, -0.229), (0.272, -0.229), (0.288, -0.032), (0.288, 0.032), (0.272, 0.229), (0.265, 0.229)]
GUARD_100 = [(0.265, -0.229), (0.27, -0.229), (0.288, -0.035), (0.288, 0.035), (0.27, 0.229), (0.265, 0.229)]


def guard_edge_on(view, outline, filled):
    """🕸️ The wire guard seen edge-on: its wires lie closer than a pen width, so the bulge is one fine outline behind the edge of the casing, light inside where the field still prints."""
    z, points = (2.259, [(u, FAN_V + r) for u, r in outline]) if view == "elevation" else (1.629, [(UX + u, FZ + r) for u, r in outline])
    return shape("guard-bulge", "unit", "detail", z, filled, 0.85 if filled else 0.25, poly(points, filled), "fan-guard", "guard-wire")


def fan_front(scale, outline, pitch, opening, hub=0.05):
    """🌀 The fan seen through its opening in the front view: the dark opening, three blades foreshortened by their pitch, the hub."""
    z = 1 + UX + 0.265
    out = [shape("fan-opening", "unit", "detail", z + 0.0001, True, 0.18, circ(FZ, FY, opening), "coil")]
    for k in range(3):
        a = 2 * math.pi / 3 * k
        ring_ = [(FZ + (v * math.sin(a) + w * math.cos(pitch) * math.cos(a)), FY + (v * math.cos(a) - w * math.cos(pitch) * math.sin(a))) for v, w in outline]
        out.append(shape(f"fan-blade-{k + 1}", "fan", "detail" if scale < 500 else "body", z + 0.0002, True, 0.5, poly(ring_, True), "fan", "fan-plastic"))
    out.append(shape("fan-hub", "fan", "detail" if scale < 500 else "body", z + 0.0003, True, 0.3, circ(FZ, FY, hub), "fan", "fan-plastic"))
    return out


def spokes_front(count, r0, r1, z):
    """🕸️ The radial guard wires in the front view."""
    return [line(f"guard-spoke-{k + 1}", "unit", "detail", z, 0.25, [(FZ + r0 * math.cos(2 * math.pi * k / count + math.pi / 2), FY + r0 * math.sin(2 * math.pi * k / count + math.pi / 2)), (FZ + r1 * math.cos(2 * math.pi * k / count + math.pi / 2), FY + r1 * math.sin(2 * math.pi * k / count + math.pi / 2))], "fan-guard") for k in range(count)]


def elevation_50():
    """📐 1:50 side elevation from the right: the fin face of the coil with its flattened patch, the corner strip, the guard edge-on as one light bulge, the near bracket with strut and anchors, the board ends of the pallet."""
    out = projected(50, "elevation")
    for k in range(15):
        u = 0.02 + 0.0125 * k
        out.append(line(f"fin-{k + 1}", "unit", "texture", 2.31, 0.2, [(u, 0.056), (u, 0.538)], "coil"))
    out.append(shape("flattened-fins-side", "unit", "detail", 2.32, True, 0.22, poly(SIDE_DENT, True), "coil", "fins-aluminium"))
    out.append(line("flattened-fins-crease-1", "unit", "texture", 2.33, 0.55, [(0.058, 0.32), (0.09, 0.345), (0.118, 0.33)], "coil"))
    out.append(line("flattened-fins-crease-2", "unit", "texture", 2.33, 0.55, [(0.06, 0.375), (0.088, 0.40), (0.115, 0.385)], "coil"))
    out.append(line("tube-bends", "unit", "detail", 2.33, 0.3, [(0.2, 0.07), (0.2, 0.53)], "coil"))
    out.append(line("strip-bleach-line", "unit", "texture", 2.33, 0.45, [(0.207, 0.43), (0.225, 0.415), (0.24, 0.425), (0.256, 0.405)], "casing"))
    out.append(line("strip-rust-run", "unit", "texture", 2.33, 0.25, [(0.232, 0.13), (0.236, 0.10), (0.23, 0.075), (0.235, 0.052)], "casing"))
    out.append(line("pan-seam", "unit", "detail", 2.33, 0.3, [(0.004, 0.035), (0.261, 0.035)], "base"))
    out.append(line("foot-rust", "unit", "texture", 2.33, 0.25, [(0.03, 0.02), (0.05, 0.012), (0.075, 0.016), (0.10, 0.006)], "base"))
    out.append(guard_edge_on("elevation", GUARD_50, True))
    out.append(line("near-leg-rust", "bracket-near", "texture", 2.5, 0.25, [(0.012, -0.29), (0.018, -0.255), (0.011, -0.22)], "brackets"))
    out.append(line("near-arm-slot-shadow", "bracket-near", "detail", 2.5, 0.25, [(0.12, -0.015), (0.16, -0.015)], "brackets"))
    out.append(line("near-arm-slot-shadow-2", "bracket-near", "detail", 2.5, 0.25, [(0.33, -0.015), (0.37, -0.015)], "brackets"))
    out.append(line("near-cut-mark-upper", "bracket-near", "detail", 2.5, 0.15, [(0.0, -0.068), (0.0, -0.052)], "brackets"))
    out.append(line("near-cut-mark-lower", "bracket-near", "detail", 2.5, 0.15, [(0.0, -0.208), (0.0, -0.192)], "brackets"))
    for k, u0 in enumerate((0.0, 0.125, 0.25, 0.375, 0.5)):
        out.append(line(f"board-end-grain-{k + 1}", "pallet", "texture", 2.6, 0.3, [(u0 + 0.015, 0.083), (u0 + 0.05, 0.094 if k % 2 else 0.091), (u0 + 0.085, 0.084)], "pallet"))
    out.append(line("bearer-grain", "pallet", "texture", 2.6, 0.3, [(0.03, 0.045), (0.2, 0.05), (0.38, 0.042), (0.57, 0.048)], "pallet"))
    out.append(line("bearer-split", "pallet", "texture", 2.6, 0.25, [(0.52, 0.02), (0.56, 0.028), (0.6, 0.026)], "pallet"))
    return out


def front_50():
    """🎯 1:50 front elevation: the bleached front panel with the fan behind rim, three rings and eight spokes, the ghost of the energy label, the service seam, valves and caps at the side, the bracket legs with their anchors, bearer ends."""
    out = projected(50, "front") + fan_front(50, BLADE, PITCH, 0.215)
    z = 1 + UX + 0.29
    out += spokes_front(8, 0.03, 0.225, z)
    out.append(shape("label-ghost", "unit", "detail", 1.2955, True, 0.6, rect(0.27, UY + 0.40, 0.13, 0.10), "casing", "bleached-paint"))
    out.append(line("label-ghost-edge", "unit", "texture", 1.2956, 0.4, [(0.27, UY + 0.40), (0.40, UY + 0.40), (0.40, UY + 0.50), (0.27, UY + 0.50), (0.27, UY + 0.40)], "casing"))
    out.append(line("service-seam", "unit", "detail", 1.2956, 0.35, [(0.224, UY + 0.055), (0.224, UY + 0.538)], "casing"))
    out.append(line("bleach-line", "unit", "texture", 1.2956, 0.5, [(-0.295, UY + 0.47), (-0.2, UY + 0.485), (-0.05, UY + 0.525), (0.1, UY + 0.53), (0.21, UY + 0.50)], "casing"))
    out.append(line("rust-run-under-guard", "unit", "texture", 1.2956, 0.25, [(-0.05, UY + 0.072), (-0.046, UY + 0.064), (-0.052, UY + 0.056)], "casing"))
    out.append(line("rust-run-corner", "unit", "texture", 1.2956, 0.25, [(0.43, UY + 0.16), (0.436, UY + 0.12), (0.428, UY + 0.085), (0.434, UY + 0.055)], "casing"))
    out.append(line("pan-edge", "unit", "detail", 1.2956, 0.3, [(-0.296, UY + 0.035), (0.456, UY + 0.035)], "base"))
    out.append(line("cover-rib", "unit", "detail", 1.25, 0.35, [(0.463, UY + 0.30), (0.477, UY + 0.30)], "casing"))
    for n, wc in (("near", NEAR_W), ("far", FAR_W)):
        out.append(line(f"leg-{n}-groove", f"bracket-{n}", "detail", 1.56, 0.25, [(wc, BY + 0.045), (wc, BY + 0.185)], "brackets"))
    out.append(line("front-board-grain", "pallet", "texture", 1.61, 0.3, [(-0.47, 0.088), (-0.2, 0.093), (0.1, 0.087), (0.46, 0.092)], "pallet"))
    for k, wc in enumerate((-0.46, 0.0, 0.46)):
        out.append(shape(f"bearer-ring-{k + 1}", "pallet", "texture", 1.61, False, 0.3, circ(wc + 0.006, 0.04, 0.02), "pallet"))
    return out


def plan_50():
    """🗺️ 1:50 plan: the clean top panel with its two pressed ribs and the chamber seam, the guard bulging at the front as one light field, valves and cover at the left end, the brackets lying open side up with their struts, the five deck boards."""
    out = projected(50, "plan")
    for k, x in enumerate((UX + 0.07, UX + 0.195)):
        out.append(line(f"top-rib-{k + 1}", "unit", "detail", 1.652, 0.55, [(x, -0.27), (x, 0.43)], "casing"))
    out.append(line("top-seam", "unit", "detail", 1.652, 0.4, [(UX + 0.004, 0.224), (UX + 0.261, 0.224)], "casing"))
    out.append(guard_edge_on("plan", GUARD_50, True))
    for n, wc in (("near", NEAR_W), ("far", FAR_W)):
        out.append(shape(f"arm-{n}-groove", f"bracket-{n}", "detail", 1.131, True, 0.25, rect(0.03, -0.03, 0.39, 0.022), "brackets", "bracket-steel", {"kind": "extruded", "sweep": "w", "z0": r6(wc - 0.012), "z1": r6(wc + 0.012)}))
    for k, u0 in enumerate((0.0, 0.125, 0.25, 0.375, 0.5)):
        out.append(line(f"board-grain-{k + 1}", "pallet", "texture", 1.101, 0.35, [(u0 + 0.05, 0.3), (u0 + (0.04 if k % 2 else 0.06), 0.38), (u0 + 0.05, 0.47)], "pallet"))
        for j, wc in enumerate((-0.46, 0.46)):
            out.append(line(f"nail-row-{k + 1}-{j + 1}", "pallet", "detail", 1.101, 0.25, [(u0 + 0.03, wc), (u0 + 0.07, wc)], "pallet"))
    return out


def elevation_100():
    """📐 1:100 side elevation: fin face with five strokes and the flattened patch as one mark, the guard edge-on as one bulged outline, the bracket with its strut, board ends."""
    out = projected(100, "elevation")
    for k in range(5):
        u = 0.04 + 0.035 * k
        out.append(line(f"fin-{k + 1}", "unit", "texture", 2.31, 0.2, [(u, 0.06), (u, 0.53)], "coil"))
    out.append(shape("flattened-fins-side", "unit", "detail", 2.32, True, 0.22, poly([(0.045, 0.31), (0.115, 0.29), (0.135, 0.37), (0.085, 0.425)], True), "coil", "fins-aluminium"))
    out.append(line("pan-seam", "unit", "detail", 2.33, 0.3, [(0.0, 0.05), (0.265, 0.05)], "base"))
    out.append(guard_edge_on("elevation", GUARD_100, False))
    out.append(line("bearer-grain", "pallet", "texture", 2.6, 0.3, [(0.04, 0.04), (0.3, 0.047), (0.56, 0.04)], "pallet"))
    return out


def front_100():
    """🎯 1:100 front elevation: panel, fan, rim, two rings and a cross of spokes, label ghost, service seam, two valve stubs, bracket legs, bearer ends."""
    out = projected(100, "front") + fan_front(100, [(0.04, -0.03), (0.11, -0.07), (0.19, -0.07), (0.20, 0.0), (0.18, 0.06), (0.10, 0.045), (0.04, 0.03)], PITCH, 0.215)
    out += spokes_front(4, 0.035, 0.225, 1 + UX + 0.29)
    out.append(shape("label-ghost", "unit", "detail", 1.2955, True, 0.6, rect(0.27, UY + 0.40, 0.13, 0.10), "casing", "bleached-paint"))
    out.append(line("service-seam", "unit", "detail", 1.2956, 0.35, [(0.228, UY + 0.06), (0.228, UY + 0.53)], "casing"))
    out.append(line("bleach-line", "unit", "texture", 1.2956, 0.5, [(-0.29, UY + 0.47), (-0.05, UY + 0.52), (0.21, UY + 0.50)], "casing"))
    return out


def plan_100():
    """🗺️ 1:100 plan: top panel with one rib and the chamber seam, guard bulge, valve stubs, brackets, deck boards with one grain stroke each second board."""
    out = projected(100, "plan")
    out.append(line("top-rib", "unit", "detail", 1.652, 0.55, [(UX + 0.13, -0.26), (UX + 0.13, 0.42)], "casing"))
    out.append(line("top-seam", "unit", "detail", 1.652, 0.4, [(UX + 0.01, 0.228), (UX + 0.255, 0.228)], "casing"))
    out.append(guard_edge_on("plan", GUARD_100, False))
    for k, u0 in enumerate((0.0, 0.44)):
        out.append(line(f"board-grain-{k + 1}", "pallet", "texture", 1.101, 0.35, [(u0 + 0.08, 0.31), (u0 + 0.075, 0.46)], "pallet"))
    return out


def elevation_200():
    """📐 1:200 side elevation: plinth, coil side with its flattened patch as one dark mark, front wall, guard rim, bracket angle, pallet."""
    out = projected(200, "elevation")
    out.append(shape("flattened-fins-side", "unit", "detail", 2.32, True, 0.22, poly([(0.05, 0.30), (0.13, 0.30), (0.13, 0.42), (0.05, 0.42)], True), "coil", "fins-aluminium"))
    out.append(line("coil-edge", "unit", "detail", 2.33, 0.25, [(0.235, 0.05), (0.235, 0.52)], "coil"))
    return out


def front_200():
    """🎯 1:200 front elevation: panel, opening with the three blades, rim and cross of the guard, the chamber seam, valve block, bracket legs."""
    out = projected(200, "front") + fan_front(200, [(0.04, -0.035), (0.12, -0.075), (0.20, -0.06), (0.20, 0.04), (0.12, 0.06), (0.04, 0.035)], 0.0, 0.21)
    out += spokes_front(4, 0.0, 0.225, 1 + UX + 0.29)
    out.append(line("service-seam", "unit", "detail", 1.2956, 0.35, [(0.25, UY + 0.05), (0.25, UY + 0.52)], "casing"))
    return out


def plan_200():
    """🗺️ 1:200 plan: top panel with the chamber seam, rim strip, valve block, two brackets, the deck slab."""
    out = projected(200, "plan")
    out.append(line("top-seam", "unit", "detail", 1.652, 0.4, [(UX, 0.25), (UX + 0.265, 0.25)], "casing"))
    out.append(line("guard-cross", "unit", "detail", 1.66, 0.25, [(UX + 0.269, FZ - 0.225), (UX + 0.269, FZ + 0.225)], "fan-guard"))
    return out


def elevation_500():
    """📐 1:500 side elevation: pallet slab, casing block, bracket angle."""
    return projected(500, "elevation")


def front_500():
    """🎯 1:500 front elevation: pallet slab, casing with the dark fan opening and the fan disc, valve block, bracket block."""
    return projected(500, "front")


def plan_500():
    """🗺️ 1:500 plan: pallet slab, casing top, valve block, bracket block."""
    return projected(500, "plan")


VIEWS = {50: (elevation_50, front_50, plan_50), 100: (elevation_100, front_100, plan_100), 200: (elevation_200, front_200, plan_200), 500: (elevation_500, front_500, plan_500)}
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

BEARER_SECTION = {"areaM2": 0.0064, "secondMomentM4": 3.413e-06, "extremeFibreM": 0.04, "material": "spruce-weathered", "title": t("Pallet bearer, spruce 80 x 80 mm", "Palettenkufe, Fichte 80 x 80 mm")}
CHANNEL_SECTION = {"areaM2": 2.375e-04, "secondMomentM4": 2.17e-08, "extremeFibreM": 0.0201, "material": "bracket-steel", "title": t("Bracket arm, pressed channel 40 x 30 x 2.5 mm open downwards", "Konsolenarm, gekantetes U-Profil 40 x 30 x 2,5 mm, nach unten offen")}
PAN_SECTION = {"areaM2": 7.0e-04, "secondMomentM4": 6.0e-08, "extremeFibreM": 0.02, "material": "galvanised-steel", "title": t("Base pan of 0.8 mm sheet with a 30 mm rim and two foot rails", "Bodenwanne aus 0,8 mm Blech mit 30 mm Rand und zwei Fußschienen")}


def mass(kg, cx, cy, reference="split-datasheets"):
    """⚖️ A point mass of a bone."""
    return {"kg": kg, "comX": r6(cx), "comY": r6(cy), "distribution": "point", "source": "authored-estimate", "reference": reference}


BONES = [
    {"id": "yard", "parent": None, "title": t("Yard ground", "Lagerplatz"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
    {"id": "pallet", "parent": "yard", "title": t("One-way pallet 1000 x 600 mm (axis from the back to the front edge)", "Einwegpalette 1000 x 600 mm (Achse von der Hinter- zur Vorderkante)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.6, "joint": {"type": "fixed"}, "mass": mass(PALLET_KG, 0.3, 0.062, "en-338"), "section": BEARER_SECTION},
    {"id": "travel", "parent": "yard", "title": t("Way of the unit from the pallet to the wall (massless)", "Weg des Geräts von der Palette zur Wand (masselos)"), "x": UX, "y": UY, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.5}},
    {"id": "carrier", "parent": "travel", "title": t("Lift of the unit (massless, the two carriers raising it)", "Hub des Geräts (masselos, die zwei Träger, die es heben)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.0}},
    {"id": "unit", "parent": "carrier", "title": t("Outdoor unit: base pan with feet, casing, coil, compressor, fan motor, guard and valves (axis from the back to the guard)", "Außengerät: Bodenwanne mit Füßen, Gehäuse, Register, Verdichter, Lüftermotor, Schutzgitter und Ventile (Achse von der Rückseite zum Gitter)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.29, "joint": {"type": "fixed"}, "mass": mass(UNIT_KG, 0.125, 0.24), "section": PAN_SECTION},
    {"id": "fan", "parent": "unit", "title": t("Axial fan impeller on the motor shaft", "Axiallüfterrad auf der Motorwelle"), "x": FAN_U, "y": FAN_V, "z": FAN_W, "angleDeg": 0, "lengthM": 0.055, "joint": {"type": "revolute", "continuousTwist": True}, "mass": mass(FAN_KG, 0.03, 0)},
    {"id": "bracket-travel", "parent": "yard", "title": t("Way of the brackets from the pallet to the wall (massless)", "Weg der Konsolen von der Palette zur Wand (masselos)"), "x": BX, "y": BY, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.0}},
    {"id": "bracket-rise", "parent": "bracket-travel", "title": t("Lift of the brackets to the fixing height (massless)", "Hub der Konsolen auf die Montagehöhe (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.0}},
    {"id": "bracket-near", "parent": "bracket-rise", "title": t("Right wall bracket: arm, wall leg, strut and two cut anchors; it lies upside down on the pallet (axis along the arm away from the wall)", "Rechte Wandkonsole: Arm, Wandschenkel, Strebe und zwei abgetrennte Anker; sie liegt kopfüber auf der Palette (Achse entlang des Arms von der Wand weg)"), "x": 0, "y": 0, "z": NEAR_W, "angleDeg": 180, "lengthM": 0.42, "joint": {"type": "revolute", "minDeg": -180, "maxDeg": 0, "swayMinM": 0, "swayMaxM": 0.4}, "mass": mass(BRACKET_KG, 0.15, -0.09, "en-10346"), "section": CHANNEL_SECTION},
    {"id": "bracket-far", "parent": "bracket-near", "title": t("Left wall bracket, moved apart from the right one to the foot spacing of 540 mm", "Linke Wandkonsole, von der rechten auf den Fußabstand von 540 mm auseinandergerückt"), "x": 0, "y": 0, "z": r6(FAR_W - NEAR_W), "angleDeg": 0, "lengthM": 0.42, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 0, "swayMinM": 0, "swayMaxM": 0.6}, "mass": mass(BRACKET_KG, 0.15, -0.09, "en-10346"), "section": CHANNEL_SECTION},
]


def anchor(id_, bone, x, y, z, kind, en, de, **kw):
    """📍 One anchor."""
    a = {"id": id_, "bone": bone, "x": r6(x), "y": r6(y), "z": r6(z), "kind": kind, "title": t(en, de)}
    a.update(kw)
    return a


SUP = {"support": "contact", "normalDeg": 90, "frictionCoefficient": 0.5}
ANCHORS = []
for name, z, en, de in (("near", -0.46, "right", "rechten"), ("mid", 0.0, "middle", "mittleren"), ("far", 0.46, "left", "linken")):
    for end, x, een, ede in (("back", 0.05, "back", "hinten"), ("front", 0.55, "front", "vorn")):
        ANCHORS.append(anchor(f"bearer-{name}-{end}", "pallet", x, 0, z, "support", f"Ground under the {en} bearer, {een}", f"Boden unter der {de} Kufe, {ede}", footprintLengthM=0.1, footprintWidthM=0.08, **SUP))
ANCHORS.append(anchor("grip-near", "unit", 0.1325, 0.05, -0.30, "support", "Hands under the base pan at the coil end", "Hände unter der Bodenwanne am Registerende", footprintLengthM=0.1, footprintWidthM=0.04, **SUP))
ANCHORS.append(anchor("grip-far", "unit", 0.1325, 0.05, 0.46, "support", "Hands under the base pan at the valve end", "Hände unter der Bodenwanne am Ventilende", footprintLengthM=0.1, footprintWidthM=0.04, **SUP))
for name, z, en, de in (("near", 0, "right", "rechten"), ("far", 0, "left", "linken")):
    ANCHORS.append(anchor(f"wall-{name}-upper", f"bracket-{name}", 0, -0.06, z, "support", f"Upper wall anchor of the {en} bracket", f"Oberer Wandanker der {de} Konsole", support="pin", normalDeg=90, footprintLengthM=0.03, footprintWidthM=0.04))
    ANCHORS.append(anchor(f"wall-{name}-lower", f"bracket-{name}", 0, -0.20, z, "support", f"Lower wall anchor of the {en} bracket, the leg pressing on the wall", f"Unterer Wandanker der {de} Konsole, der Schenkel drückt auf die Wand", support="roller", normalDeg=0, footprintLengthM=0.03, footprintWidthM=0.04))
ANCHORS.append(anchor("fan-outlet", "unit", 0.29, FAN_V, FAN_W, "emitter", "Centre of the fan discharge at the guard", "Mitte des Lüfterausblases am Schutzgitter"))
ANCHORS.append(anchor("charge-centre", "unit", 0.13, 0.19, 0.34, "load", "Centre of the refrigerant charge in compressor and coil", "Schwerpunkt der Kältemittelfüllung in Verdichter und Register"))

PALLET_CONTACTS = [a["id"] for a in ANCHORS if a["id"].startswith("bearer")]
GRIPS = ["grip-near", "grip-far"]
WALL = [a["id"] for a in ANCHORS if a["id"].startswith("wall")]
REGION_IDS = [r["id"] for r in TX.REGIONS]


def bind(compressor, fan, sun, on_pallet, wall=False):
    """🌬️ The thermal binding of one pose."""
    regions = {rid: {"exposedFraction": 1, "sunlitFraction": sun} for rid in REGION_IDS}
    regions["base"] = {"exposedFraction": 0.6 if on_pallet else 0.9, "sunlitFraction": 0}
    regions["compressor"] = {"exposedFraction": 1, "sunlitFraction": 0}
    regions["electrics"] = {"exposedFraction": 1, "sunlitFraction": 0}
    regions["fan"] = {"exposedFraction": 1, "sunlitFraction": 0}
    regions["brackets"] = {"exposedFraction": 0.8, "sunlitFraction": 0 if wall else sun, "contact": {"fraction": 0.15, "tempC": 26 if wall else 22}}
    regions["pallet"] = {"exposedFraction": 0.75, "sunlitFraction": sun, "contact": {"fraction": 0.1, "tempC": 20}}
    return {"operating": {"compressor": compressor, "fan-speed": fan}, "regions": regions, "emitters": {"warm-jet": 1 if fan > 0 else 0}}


ON_WALL = {"travel": {"dx": r6(UNIT_DX)}, "carrier": {"dy": r6(UNIT_DY)}, "bracket-travel": {"dx": r6(BR_DX)}, "bracket-rise": {"dy": r6(BR_DY)}, "bracket-near": {"angleDeg": -180, "dz": r6(NEAR_DZ)}, "bracket-far": {"dz": r6(FAR_DZ)}}
CHARGE = [{"id": "refrigerant-charge", "kind": "carried", "title": t(f"Refrigerant charge of {CHARGE_KG} kg, {CHARGE_N} N", f"Kältemittelfüllung von {dez(CHARGE_KG)} kg, {dez(CHARGE_N)} N"), "anchor": "charge-centre", "fxN": 0, "fyN": -CHARGE_N, "source": "authored-estimate", "reference": "split-datasheets"}]


def pose(id_, texts, bones, contacts, thermal, loads):
    """🧍 One named pose."""
    return {"id": id_, "title": texts[0], "description": texts[1], "bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": loads}


POSES = [
    pose("stored", TX.POSE["stored"], {}, PALLET_CONTACTS, bind(0, 0, 0.1, True), []),
    pose("lifted", TX.POSE["lifted"], {"carrier": {"dy": LIFT_DY}}, GRIPS, bind(0, 0, 0.1, False), []),
    pose("reinstalled", TX.POSE["reinstalled"], ON_WALL, WALL, bind(1, 1, 0.5, False, True), CHARGE),
    pose("reinstalled-off", TX.POSE["reinstalled-off"], ON_WALL, WALL, bind(0, 0, 0.5, False, True), CHARGE),
]


def fan_keys(pose_id, times, degrees, ease="linear"):
    """🎞️ Clip keys of one pose with the fan turning."""
    return [{"t": a, "pose": pose_id, "ease": ease, "bones": {"fan": {"twistDeg": d}}} for a, d in zip(times, degrees)]


CLIPS = [
    {"id": "lift", "title": TX.CLIP["lift"][0], "description": TX.CLIP["lift"][1], "durationS": 6, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 5, "pose": "lifted", "ease": "smooth"}, {"t": 6, "pose": "lifted", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 1} for a in PALLET_CONTACTS] + [{"anchor": a, "fromS": 1, "toS": 6} for a in GRIPS],
     "phases": [{"id": "grip", "fromS": 0, "toS": 1, "title": t("Two carriers take hold", "Zwei Träger fassen an")}, {"id": "raise", "fromS": 1, "toS": 5, "title": t("Raise", "Anheben")}, {"id": "hold", "fromS": 5, "toS": 6, "title": t("Hold", "Halten")}],
     "events": [{"t": 1, "kind": "contact-off", "title": t("Unit leaves the pallet", "Gerät verlässt die Palette")}], "tracks": []},
    {"id": "fan", "title": TX.CLIP["fan"][0], "description": TX.CLIP["fan"][1], "durationS": 4, "fps": 30, "loop": True, "rootMotion": "none",
     "keys": fan_keys("reinstalled", (0, 1, 2, 3, 4), (0, 360, 720, 1080, 1440)),
     "contacts": [{"anchor": a, "fromS": 0, "toS": 4} for a in WALL],
     "phases": [{"id": "run", "fromS": 0, "toS": 4, "title": t("Fan runs at full speed", "Lüfter läuft mit voller Drehzahl")}],
     "events": [{"t": 0, "kind": "operating", "title": t("Cooling at rated load", "Kühlen bei Nennlast"), "target": "fan-speed"}], "tracks": []},
    {"id": "start-up", "title": TX.CLIP["start-up"][0], "description": TX.CLIP["start-up"][1], "durationS": 12, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": fan_keys("reinstalled-off", (0, 1), (0, 0), "smooth") + fan_keys("reinstalled", (4, 8, 12), (540, 1980, 3420)),
     "contacts": [{"anchor": a, "fromS": 0, "toS": 12} for a in WALL],
     "phases": [{"id": "call", "fromS": 0, "toS": 1, "title": t("Indoor unit calls for cooling", "Innengerät fordert Kühlung an")}, {"id": "fan-up", "fromS": 1, "toS": 4, "title": t("Fan runs up", "Lüfter läuft hoch")}, {"id": "load", "fromS": 4, "toS": 12, "title": t("Compressor takes load, the jet warms", "Verdichter nimmt Last auf, der Strahl wird warm")}],
     "events": [{"t": 1, "kind": "operating", "title": t("Fan starts", "Lüfter startet"), "target": "fan-speed"}, {"t": 3, "kind": "operating", "title": t("Compressor starts", "Verdichter startet"), "target": "compressor"}],
     "tracks": [{"target": "operating:fan-speed", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 1, "v": 0}, {"t": 4, "v": 1}, {"t": 12, "v": 1}]}, {"target": "operating:compressor", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 0}, {"t": 9, "v": 1}, {"t": 12, "v": 1}]}]},
]

THERMAL = {
    "environment": {"airTempC": 30, "meanRadiantTempC": 31, "skyTempC": 14, "groundTempC": 30, "relativeHumidity": 0.45, "windMS": 0.5, "windDirectionDeg": 0, "solarWM2": 500, "diffuseFraction": 0.3, "pressurePa": 101325},
    "passengers": [],
    "operating": TX.OPERATING,
    "regions": TX.REGIONS,
    "emitters": [{"id": "warm-jet", "kind": "fan", "title": t("Warm condenser air leaving the guard", "Warme Verflüssigerluft am Schutzgitter"), "anchor": "fan-outlet", "directionDeg": 0, "diameterM": 0.42, "operatingKey": "fan-speed", "volumeFlowM3S": 0.5, "temperatureRiseK": 7.5, "source": "authored-estimate", "reference": "en-14511"}],
    "assumptions": TX.THERMAL_ASSUMPTIONS,
}

STRUCTURE = {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": TX.structure_assumptions(UNIT_KG + FAN_KG, BRACKET_KG, PALLET_KG, MASS, CHARGE_KG), "clinical": False}

TAG_IDS = ["component", "reclaimed", "used", "hvac", "cooling", "air-conditioning", "split-ac", "outdoor-unit", "condenser", "compressor", "axial-fan", "refrigeration", "sheet-steel", "galvanised-steel", "wall-mounted", "weathered", "pallet", "air-jet"]


def representation(scale):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[scale]
    elevation, front, plan = VIEWS[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": [], "geometry": {"elevation": elevation(), "front": front(), "plan": plan()}, "decisions": TX.DECISIONS[scale]}


def volume(scale):
    """🧊 The authored volume of one scale."""
    return {"status": "authored", "denominator": scale, "body": [body_solid(p) for p in PARTS[scale]], "thermal": thermal_solids(scale), "structure": structure_solids(scale), "decisions": TX.VOLUME_DECISIONS[scale]}


ASSET = {
    "id": SLUG,
    "category": "components",
    "title": t("Used Split Air Conditioner Outdoor Unit", "Gebrauchtes Split-Außengerät"),
    "summary": TX.summary(UNIT_KG + FAN_KG, MASS),
    "tags": [{"id": i, "title": TAGS[i]} for i in TAG_IDS],
    "provenance": {"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-24", "references": TX.REFERENCES, "notes": TX.notes(UNIT_KG + FAN_KG, MASS)},
    "dimensions": {"heightM": r6(PAL_H + 0.55), "widthM": 0.6, "depthM": 1.0, "massKg": MASS},
    "materials": TX.MATERIALS,
    "rig": {"kind": "mechanical", "root": "yard", "bones": BONES},
    "anchors": ANCHORS,
    "representations": {str(s): representation(s) for s in (50, 100, 200, 500)},
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": THERMAL,
    "structure": STRUCTURE,
    "volumes": {str(s): volume(s) for s in (50, 100, 200, 500)},
    "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}

DOC = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": ASSET}

if __name__ == "__main__":
    (HERE / "🔣️.json").write_text(json.dumps(DOC, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] wrote {SLUG}: mass {MASS} kg (unit {UNIT_KG + FAN_KG}, brackets 2 x {BRACKET_KG}, pallet {PALLET_KG})")
    print(f"[DEBUG] solids {[(s, len(PARTS[s])) for s in PARTS]}; shapes {[(s, [len(v()) for v in VIEWS[s]]) for s in VIEWS]}")
