"""♨️ Authoritative generator of the staffage asset `reclaimed-cast-iron-radiator`: every hand-chosen number of the reclaimed
fifteen-section cast-iron column radiator on its EUR pallet is stated here, and the asset document `🔣️.json` next to this script is
written from them (rig, anchors, the 2D drawings of four scales, the 3D volumes of four scales, poses, clips, thermal and structure).

Run: `python3 author-reclaimed-cast-iron-radiator.py` (writes `🔣️.json` in this folder).

@see ../../brief.md — the binding brief of the completion ticket
@see ../../../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/r3-tools.md — the tools that prove it
"""
import importlib.util
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("texts", os.path.join(HERE, "author-reclaimed-cast-iron-radiator-texts.py"))
_texts = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_texts)
TEXTS = _texts.TEXTS
SLUG = "reclaimed-cast-iron-radiator"
TAGS = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8"))

SCALES = [50, 100, 200, 500]
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
    200: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25},
    500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18},
}

PALLET_L = 1.2
PALLET_W = 0.8
DECK_TOP = 0.144
ROW_X = [(0.0, 0.145), (0.5275, 0.6725), (1.055, 1.2)]
ROW_Z = [(-0.4, -0.3), (-0.0725, 0.0725), (0.3, 0.4)]
PLANK_Z_100 = [(-0.4, -0.2), (-0.1, 0.1), (0.2, 0.4)]
PLANK_Z_200 = [(-0.4, -0.22), (-0.1, 0.1), (0.22, 0.4)]
BOARD_Z = [(-0.4, -0.255), (-0.21375, -0.11375), (-0.0725, 0.0725), (0.11375, 0.21375), (0.255, 0.4)]
RHO_TIMBER = 520.0

RX = 0.15
RY = DECK_TOP
SECTIONS = 15
PITCH = 0.06
SEC_T = 0.046
LENGTH = SECTIONS * PITCH
HALF_D = 0.09
V_BOT = 0.11
V_TOP = 0.90
HEAD_H = 0.09
HUB_LO = 0.155
HUB_HI = 0.855
HUB_R = 0.033
COL_R = 0.023
COL_Z = [-0.066, 0.0, 0.066]
COL_V = (0.19, 0.82)
SLOT_V = (0.20, 0.81)
SLOT_Z = (0.023, 0.043)
REPLACED = 9
TONE_IRON = 0.82
TONE_REPLACED = 0.6
HEAD_R = 0.02
HEAD_R_REPLACED = 0.01
GROUPS = [("a", 0, 9, TONE_IRON), ("b", 9, 1, TONE_REPLACED), ("c", 10, 5, TONE_IRON)]
MASS_SECTION = 7.9
MASS_LEG_SECTION = 8.9
MASS_FITTINGS = 2.1
WATER_L_SECTION = 1.1
SURFACE_SECTION = 0.27
POWER_SECTION_90_70 = 128.0
EXPONENT = 1.3
POWER_SECTION_70_55 = POWER_SECTION_90_70 * (42.5 / 60.0) ** EXPONENT
RATED_W = round(SECTIONS * POWER_SECTION_70_55)
MASS_RADIATOR = (SECTIONS - 2) * MASS_SECTION + 2 * MASS_LEG_SECTION + MASS_FITTINGS
WATER_N = SECTIONS * WATER_L_SECTION * 0.998 * 9.81

STRAP_X = RX + 4 * PITCH
STRAP_W = 0.05
STRAP_T = 0.002
STRAP_IN_W = COL_Z[2] + COL_R
STRAP_OUT_W = STRAP_IN_W + STRAP_T
STRAP_IN_Y = (0.122, RY + V_TOP)
STRAP_OUT_Y = (STRAP_IN_Y[0] - STRAP_T, STRAP_IN_Y[1] + STRAP_T)
STRAP_HC = STRAP_IN_W + STRAP_T / 2
STRAP_Y0C = STRAP_IN_Y[0] - STRAP_T / 2
STRAP_Y1C = STRAP_IN_Y[1] + STRAP_T / 2
FOLD_X0 = 0.045
PY = DECK_TOP - (STRAP_IN_W - STRAP_T)
PX = FOLD_X0 - (STRAP_Y0C - STRAP_HC) + PY
STRAP_SWAY = STRAP_X - PX
RATCHET = {"x": (STRAP_X - 0.029, STRAP_X + 0.029), "y": (0.565, 0.675), "z": (-STRAP_OUT_W - 0.028, -STRAP_OUT_W)}
STRAP_LEN = 2 * ((STRAP_OUT_Y[1] - STRAP_OUT_Y[0]) + 2 * STRAP_OUT_W)
MASS_STRAP = STRAP_LEN * STRAP_W * STRAP_T * 1380.0 + 0.6
TAIL = {"x": (STRAP_X - 0.02, STRAP_X + 0.005), "y": (0.40, 0.565), "z": (-STRAP_OUT_W - STRAP_T, -STRAP_OUT_W)}
LEVER = {"x": (STRAP_X - 0.02, STRAP_X + 0.02), "y": (0.60, 0.67), "z": (RATCHET["z"][0] - 0.008, RATCHET["z"][0])}
SILL_X = (0.0, 1.2)
SILL_Z = (0.13, 0.38)
SILL_T = 0.03
SILL_T_AT = {50: SILL_T, 100: SILL_T, 200: 0.05, 500: 0.075}
SILL_Z_AT = {50: SILL_Z, 100: SILL_Z, 200: (0.15, 0.4), 500: SILL_Z}
SILL_NOSE = [(0.0, 0.38), (SILL_T, 0.38), (SILL_T, 0.14), (0.024, 0.132), (0.015, 0.13), (0.006, 0.132), (0.0, 0.14)]
SILL_UNDER = 1.0
SILL_DZ = -0.25
RHO_SILL = 520.0
MASS_SILL = (SILL_X[1] - SILL_X[0]) * (SILL_Z[1] - SILL_Z[0]) * SILL_T * RHO_SILL
SILL_BEARINGS = [0.04, 1.16]
LIFT = 0.4
TRAVEL = 1.45
CARRIER_Y = 0.5


def T(key):
    """🗣️ The bilingual text of a key of `texts.py`, English first, German second."""
    en, de = TEXTS[key]
    return {"en": en, "de": de}


def r6(value):
    """🎯 A number rounded to the micrometre so the document stays readable and deterministic."""
    return round(value + 0.0, 6)


def pt(points):
    """📍 A rounded point list."""
    return [[r6(a), r6(b)] for a, b in points]


def ccw(ring):
    """🔄 The ring in counter-clockwise order (positive shoelace area)."""
    area = sum(ring[i][0] * ring[(i + 1) % len(ring)][1] - ring[(i + 1) % len(ring)][0] * ring[i][1] for i in range(len(ring)))
    return list(ring) if area > 0 else list(reversed(ring))


ORIGIN = {"pallet": (0.0, 0.0), "radiator": (RX, RY), "strap": (PX, PY), "sill": (SILL_X[0], DECK_TOP)}
FRAMES = {
    "strap": ((PX, PY, 0.0), ((0, 1), (1, 1), (2, 1))),
    "strap-top-a": ((STRAP_X, STRAP_Y1C, -STRAP_HC), ((2, 1), (1, 1), (0, -1))),
    "strap-top-b": ((STRAP_X, STRAP_Y1C - STRAP_T / 2, 0.0), ((2, 1), (1, 1), (0, -1))),
    "strap-far": ((STRAP_X, STRAP_Y1C, STRAP_HC), ((1, -1), (2, 1), (0, -1))),
    "strap-bottom-b": ((STRAP_X, STRAP_Y0C, STRAP_HC), ((2, -1), (1, -1), (0, -1))),
    "strap-bottom-a": ((STRAP_X, STRAP_Y0C, -STRAP_HC), ((2, 1), (1, 1), (0, -1))),
}

PALLET_PARTS = []
for k, (z0, z1) in enumerate(ROW_Z):
    PALLET_PARTS.append({"id": f"bottom-board-{k}", "kind": "bottom", "x": (0.0, PALLET_L), "y": (0.0, 0.022), "z": (z0, z1)})
for i, (x0, x1) in enumerate(ROW_X):
    for k, (z0, z1) in enumerate(ROW_Z):
        PALLET_PARTS.append({"id": f"block-{i}{k}", "kind": "block", "x": (x0, x1), "y": (0.022, 0.1), "z": (z0, z1)})
for i, (x0, x1) in enumerate(ROW_X):
    PALLET_PARTS.append({"id": f"cross-board-{i}", "kind": "cross", "x": (x0, x1), "y": (0.1, 0.122), "z": (-0.4, 0.4)})
for k, (z0, z1) in enumerate(BOARD_Z):
    PALLET_PARTS.append({"id": f"deck-board-{k}", "kind": "deck", "x": (0.0, PALLET_L), "y": (0.122, DECK_TOP), "z": (z0, z1)})
PALLET_TONE = {"bottom": 0.52, "block": 0.46, "cross": 0.56, "deck": 0.62}


def vol(part):
    """📦 Volume of a world box part."""
    return (part["x"][1] - part["x"][0]) * (part["y"][1] - part["y"][0]) * (part["z"][1] - part["z"][0])


PALLET_VOLUME = sum(vol(p) for p in PALLET_PARTS)
MASS_PALLET = PALLET_VOLUME * RHO_TIMBER
PALLET_COM_Y = sum(vol(p) * (p["y"][0] + p["y"][1]) / 2 for p in PALLET_PARTS) / PALLET_VOLUME
TOTAL_MASS = MASS_PALLET + MASS_RADIATOR + MASS_STRAP + MASS_SILL


def pallet_parts(scale):
    """🪵 The world boxes of the pallet of one scale: every board and block at 1:50, the five deck boards typified as three planks at 1:100, three planks over three cross beams on nine feet at 1:200."""
    if scale == 50:
        return PALLET_PARTS
    if scale == 100:
        return [p for p in PALLET_PARTS if p["kind"] != "deck"] + [{"id": f"deck-plank-{k}", "kind": "deck", "x": (0.0, PALLET_L), "y": (0.122, DECK_TOP), "z": (z0, z1)} for k, (z0, z1) in enumerate(PLANK_Z_100)]
    parts = [{"id": f"cross-beam-{i}", "kind": "cross", "x": (x0, x1), "y": (0.1, DECK_TOP), "z": (-0.4, 0.4)} for i, (x0, x1) in enumerate(ROW_X)]
    parts += [{"id": f"deck-plank-{k}", "kind": "deck", "x": (0.0, PALLET_L), "y": (0.1, DECK_TOP), "z": (z0, z1)} for k, (z0, z1) in enumerate(PLANK_Z_200)]
    for i, (x0, x1) in enumerate(ROW_X):
        for k, (z0, z1) in enumerate(ROW_Z):
            parts.append({"id": f"foot-{i}{k}", "kind": "block", "x": (x0, x1), "y": (0.0, 0.1), "z": (z0, z1)})
    return parts


def pallet_outline():
    """🔲 The front outline of the pallet with its two fork openings as (lateral z, height y)."""
    return [(-0.4, 0.0), (-0.3, 0.0), (-0.3, 0.1), (-0.0725, 0.1), (-0.0725, 0.0), (0.0725, 0.0), (0.0725, 0.1), (0.3, 0.1), (0.3, 0.0), (0.4, 0.0), (0.4, DECK_TOP), (-0.4, DECK_TOP)]


def solid(sid, bone, material, tone, geometry, **extra):
    """🧊 One volume solid."""
    out = {"id": sid, "bone": bone, "material": material, "role": "body", "tone": tone}
    out.update(geometry)
    out.update(extra)
    return out


def wbox(sid, bone, material, tone, x, y, z, **extra):
    """📦 A world box as a `box` solid in the rest frame of its bone."""
    ox, oy = ORIGIN[bone]
    geometry = {"kind": "box", "size": [r6(x[1] - x[0]), r6(y[1] - y[0]), r6(z[1] - z[0])], "transform": {"translation": [r6((x[0] + x[1]) / 2 - ox), r6((y[0] + y[1]) / 2 - oy), r6((z[0] + z[1]) / 2)]}}
    return solid(sid, bone, material, tone, geometry, **extra)


def fbox(sid, bone, material, tone, x, y, z, **extra):
    """🎗️ A world box as a `box` solid in the rest frame of a bone of `FRAMES`, whose axes u, v and w are signed world axes."""
    origin, axes = FRAMES[bone]
    world = (x, y, z)
    spans = [sorted(sign * (c - origin[axis]) for c in world[axis]) for axis, sign in axes]
    geometry = {"kind": "box", "size": [r6(b - a) for a, b in spans], "transform": {"translation": [r6((a + b) / 2) for a, b in spans]}}
    return solid(sid, bone, material, tone, geometry, **extra)


def lbox(sid, material, tone, u, v, w, **extra):
    """📦 A box on the radiator bone from its local ranges along u, v and w."""
    geometry = {"kind": "box", "size": [r6(u[1] - u[0]), r6(v[1] - v[0]), r6(w[1] - w[0])], "transform": {"translation": [r6((u[0] + u[1]) / 2), r6((v[0] + v[1]) / 2), r6((w[0] + w[1]) / 2)]}}
    return solid(sid, "radiator", material, tone, geometry, **extra)


def rev_u(sid, material, tone, profile, v, **extra):
    """🌀 A body of revolution on the radiator bone about the hub axis at height v: profile points are (u, radius)."""
    return solid(sid, "radiator", material, tone, {"kind": "revolve", "profile": pt(profile), "axis": [1, 0, 0], "origin": [0, r6(v), 0]}, **extra)


def rev_v(sid, material, tone, profile, u, **extra):
    """🌀 A body of revolution on the radiator bone about a vertical axis at u: profile points are (v, radius)."""
    return solid(sid, "radiator", material, tone, {"kind": "revolve", "profile": pt(profile), "axis": [0, 1, 0], "origin": [r6(u), 0, 0]}, **extra)


def disc(a, b, radius):
    """🥏 The (axial, radial) profile of a plain cylinder from a to b."""
    return [(a, 0.0), (a, radius), (b, radius), (b, 0.0)]


def tube(a, b, outer, inner):
    """🧻 The closed (axial, radial) profile loop of a pipe wall from a to b."""
    return [(a, inner), (a, outer), (b, outer), (b, inner), (a, inner)]


VALVE_BODY = [(0.912, 0.0), (0.912, 0.015), (0.918, 0.021), (0.952, 0.021), (0.960, 0.013), (0.985, 0.013), (0.985, 0.0)]
VALVE_U = 0.937
RETURN_U = -0.036
LEG_50 = [(0.0, 0.040), (0.0, 0.092), (0.012, 0.092), (0.05, 0.082), (0.125, 0.089), (0.125, 0.043), (0.05, 0.052), (0.012, 0.040)]
LEG_100 = [(0.0, 0.038), (0.0, 0.09), (0.125, 0.09), (0.125, 0.045)]
BLOCK_500 = [(0.0, 0.0), (0.2, 0.0), (0.2, V_BOT), (0.7, V_BOT), (0.7, 0.0), (0.9, 0.0), (0.9, V_TOP), (0.0, V_TOP)]
HALF_D_500 = 0.1
SLIT_100 = 0.015
STRAP_W_AT = {50: STRAP_W, 100: STRAP_W, 200: 0.07, 500: 0.075}
STRAP_T_AT = {50: STRAP_T, 100: STRAP_T, 200: 0.008, 500: STRAP_T}


def leg_solids(profile, t):
    """🦶 The four cast feet under the two end sections: the leg outline (v, w) extruded through the section thickness t, mirrored for the near side."""
    out = []
    for end, uc in (("rear", PITCH / 2), ("front", LENGTH - PITCH / 2)):
        for side, sign in (("left", 1), ("right", -1)):
            ring = ccw([(v, sign * w) for v, w in profile])
            out.append(solid(f"leg-{end}-{side}", "radiator", "cast-iron", 0.7, {"kind": "extrude", "profile": pt(ring), "plane": "yz", "from": r6(uc - t / 2), "to": r6(uc + t / 2)}))
    return out


def radiator_body(scale):
    """♨️ The radiator of one scale on the radiator bone (u along its length from the return end, v up from the feet, w lateral)."""
    out = []
    if scale == 50:
        for name, first, count, tone in GROUPS:
            uc = PITCH / 2 + first * PITCH
            rep = {"repeat": {"count": count, "translation": [PITCH, 0, 0]}} if count > 1 else {}
            for head, v in (("top", HUB_HI), ("bottom", HUB_LO)):
                out.append(solid(f"header-{head}-{name}", "radiator", "cast-iron", tone, {"kind": "box", "size": [SEC_T, HEAD_H, 2 * HALF_D], "cornerRadius": HEAD_R_REPLACED if first == REPLACED else HEAD_R, "transform": {"translation": [r6(uc), v, 0]}}, **rep))
            for c, zc in enumerate(COL_Z):
                out.append(solid(f"column-{c}-{name}", "radiator", "cast-iron", r6(tone - 0.04), {"kind": "capsule", "p0": [r6(uc), COL_V[0], zc], "p1": [r6(uc), COL_V[1], zc], "r0": COL_R, "r1": COL_R}, **rep))
        out.append(rev_u("hub-top", "cast-iron", 0.6, disc(0.0, LENGTH, HUB_R), HUB_HI))
        out.append(rev_u("hub-bottom", "cast-iron", 0.6, disc(0.0, LENGTH, HUB_R), HUB_LO))
        out += leg_solids(LEG_50, SEC_T)
        out.append(rev_u("plug-top", "cast-iron", 0.55, [(-0.024, 0.0), (-0.024, 0.009), (-0.012, 0.009), (-0.012, 0.028), (0.0, 0.028), (0.0, 0.0)], HUB_HI))
        out.append(rev_u("plug-bottom", "cast-iron", 0.55, [(0.9, 0.0), (0.9, 0.028), (0.912, 0.028), (0.912, 0.009), (0.924, 0.009), (0.924, 0.0)], HUB_LO))
        out.append(rev_u("valve-bushing", "cast-iron", 0.55, disc(0.9, 0.912, 0.03), HUB_HI))
        out.append(rev_u("valve-body", "brass", 0.4, VALVE_BODY, HUB_HI))
        out.append(rev_u("valve-wheel", "brass", 0.3, disc(0.985, 0.997, 0.032), HUB_HI))
        out.append(rev_v("valve-tail", "brass", 0.4, disc(0.80, 0.84, 0.013), VALVE_U))
        out.append(rev_v("valve-nut", "brass", 0.35, disc(0.782, 0.80, 0.018), VALVE_U))
        out.append(rev_v("valve-stub", "pipe-steel", 0.25, tube(0.72, 0.782, 0.0135, 0.0105), VALVE_U))
        out.append(rev_u("return-bushing", "cast-iron", 0.55, disc(-0.012, 0.0, 0.03), HUB_LO))
        out.append(rev_u("return-body", "brass", 0.4, disc(-0.052, -0.012, 0.016), HUB_LO))
        out.append(rev_v("return-tail", "brass", 0.4, disc(0.105, 0.16, 0.013), RETURN_U))
        out.append(rev_v("return-nut", "brass", 0.35, disc(0.087, 0.105, 0.018), RETURN_U))
        out.append(rev_v("return-stub", "pipe-steel", 0.25, tube(0.03, 0.087, 0.0135, 0.0105), RETURN_U))
    elif scale == 100:
        for name, first, count, tone in GROUPS:
            rep = {"repeat": {"count": count, "translation": [PITCH, 0, 0]}} if count > 1 else {}
            out.append(lbox(f"section-{name}", "cast-iron", tone, (first * PITCH + SLIT_100 / 2, (first + 1) * PITCH - SLIT_100 / 2), (V_BOT, V_TOP), (-HALF_D, HALF_D), **rep))
        out.append(lbox("hub-top", "cast-iron", 0.6, (0.0, LENGTH), (HUB_HI - 0.03, HUB_HI + 0.03), (-0.03, 0.03)))
        out.append(lbox("hub-bottom", "cast-iron", 0.6, (0.0, LENGTH), (HUB_LO - 0.03, HUB_LO + 0.03), (-0.03, 0.03)))
        out += leg_solids(LEG_100, PITCH - SLIT_100)
        out.append(rev_u("valve-body", "brass", 0.4, disc(0.9, 0.975, 0.02), HUB_HI))
        out.append(rev_u("valve-wheel", "brass", 0.3, disc(0.975, 0.99, 0.032), HUB_HI))
        out.append(rev_v("valve-tail", "brass", 0.35, disc(0.72, 0.84, 0.015), 0.9375))
        out.append(rev_u("return-body", "brass", 0.4, disc(-0.05, 0.0, 0.015), HUB_LO))
        out.append(rev_v("return-tail", "brass", 0.35, disc(0.03, 0.155, 0.015), -0.035))
    elif scale == 200:
        out.append(lbox("radiator-block", "cast-iron", TONE_IRON, (0.0, LENGTH), (V_BOT, V_TOP), (-HALF_D, HALF_D)))
        out.append(lbox("leg-block-rear", "cast-iron", 0.7, (0.0, 0.075), (0.0, V_BOT), (-HALF_D, HALF_D)))
        out.append(lbox("leg-block-front", "cast-iron", 0.7, (LENGTH - 0.075, LENGTH), (0.0, V_BOT), (-HALF_D, HALF_D)))
        out.append(rev_u("valve-lump", "brass", 0.4, disc(0.9, 0.997, 0.035), HUB_HI))
        out.append(rev_u("return-lump", "brass", 0.4, disc(-0.065, 0.0, 0.035), HUB_LO))
    else:
        out.append(solid("radiator-mass", "radiator", "cast-iron", TONE_IRON, {"kind": "extrude", "profile": pt(ccw(BLOCK_500)), "plane": "xy", "from": -HALF_D_500, "to": HALF_D_500}))
    return out


def strap_out(t):
    """🎗️ The outer height range and the outer half depth of the strap drawn with web thickness t."""
    return (STRAP_IN_Y[0] - t, STRAP_IN_Y[1] + t), STRAP_IN_W + t


def strap_bands(prefix, width, t, **extra):
    """🎗️ The lashing strap as six bands on its six bones, hinged at the four corners and at the middle of the top and of the bottom run. The near half keeps its inner faces and grows outwards with the web thickness t; the far half, which lies undermost when the strap is folded, grows outwards by the true web only and inwards by the rest, so the folded strap rests on the deck at every scale."""
    x = (STRAP_X - width / 2, STRAP_X + width / 2)
    (y0, y1), half = strap_out(t)
    inward = t - STRAP_T
    runs = [
        ("near", "strap", (y0, y1), (-half, -STRAP_IN_W)),
        ("top-a", "strap-top-a", (STRAP_IN_Y[1], y1), (-STRAP_IN_W, 0.0)),
        ("top-b", "strap-top-b", (STRAP_IN_Y[1] - inward, STRAP_OUT_Y[1]), (0.0, STRAP_IN_W)),
        ("far", "strap-far", (STRAP_OUT_Y[0], STRAP_OUT_Y[1]), (STRAP_IN_W - inward, STRAP_OUT_W)),
        ("bottom-b", "strap-bottom-b", (STRAP_OUT_Y[0], STRAP_IN_Y[0] + inward), (0.0, STRAP_IN_W)),
        ("bottom-a", "strap-bottom-a", (y0, STRAP_IN_Y[0]), (-STRAP_IN_W, 0.0)),
    ]
    return [fbox(f"{prefix}{name}", bone, "polyester", 0.3, x, y, z, **extra) for name, bone, y, z in runs]


def strap_body(scale):
    """🎗️ The strap of one scale: its six bands, at 1:50 and 1:100 the ratchet, at 1:50 its lever and the loose tail of the web."""
    out = strap_bands("strap-", STRAP_W_AT[scale], STRAP_T_AT[scale])
    if scale in (50, 100):
        out.append(wbox("ratchet", "strap", "ratchet-steel", 0.35, RATCHET["x"], RATCHET["y"], RATCHET["z"]))
    if scale == 50:
        out.append(wbox("ratchet-lever", "strap", "ratchet-steel", 0.3, LEVER["x"], LEVER["y"], LEVER["z"]))
        out.append(wbox("strap-tail", "strap", "polyester", 0.25, TAIL["x"], TAIL["y"], TAIL["z"]))
    return out


def sill_box(sid, scale, **extra):
    """🪟 The sill board as a plain box of the thickness of its scale."""
    return wbox(sid, "sill", "softwood", 0.66, SILL_X, (DECK_TOP, DECK_TOP + SILL_T_AT[scale]), SILL_Z_AT[scale], **extra)


def sill_body(scale):
    """🪟 The sill board of one scale: at 1:50 the extrusion of its cross-section with the rounded nose, coarser a box."""
    if scale == 50:
        return [solid("sill-board", "sill", "softwood", 0.66, {"kind": "extrude", "profile": pt(ccw(SILL_NOSE)), "plane": "yz", "from": 0.0, "to": r6(SILL_X[1] - SILL_X[0])})]
    return [sill_box("sill-board", scale)]


def pallet_body(scale):
    """🪵 The pallet of one scale as body solids on the pallet bone."""
    if scale == 500:
        return [solid("pallet-mass", "pallet", "softwood", 0.56, {"kind": "extrude", "profile": pt(ccw([(y, z) for z, y in pallet_outline()])), "plane": "yz", "from": 0.0, "to": PALLET_L})]
    return [wbox(p["id"], "pallet", "softwood", PALLET_TONE[p["kind"]], p["x"], p["y"], p["z"]) for p in pallet_parts(scale)]


def body_list(scale):
    """🧊 The whole body list of one scale."""
    out = pallet_body(scale) + radiator_body(scale) + sill_body(scale)
    if scale < 500:
        out += strap_body(scale)
    return out


def region_of(s):
    """🌡️ The thermal region of a body solid."""
    if s["bone"] == "pallet":
        return "pallet"
    if s["bone"].startswith("strap"):
        return "strap"
    if s["bone"] == "sill":
        return "sill"
    return "radiator" if s["material"] == "cast-iron" else "fittings"


def thermal_list(scale, body):
    """🌡️ The thermal list of one scale: every body solid by reference in its region, the warm-air outlet over the top hubs, and at 1:500 the fittings and the strap as solids of their own."""
    out = [{"id": f"th-{s['id']}", "of": s["id"], "region": region_of(s)} for s in body]
    if scale == 500:
        lump = rev_u("th-fittings", "brass", 0.4, disc(0.9, 0.975, 0.0375), HUB_HI)
        lump.update({"region": "fittings", "layer": "wall"})
        out.append(lump)
        out += strap_bands("th-strap-", STRAP_W, STRAP_T, region="strap", layer="web")
    f = FEATURE[scale]
    half = HALF_D_500 if scale == 500 else HALF_D
    outlet = lbox("th-convection-outlet", "cast-iron", 0.8, (0.0, LENGTH), (V_TOP, V_TOP + f), (-half, half))
    outlet.update({"role": "detail", "region": "radiator", "tags": ["convection-outlet"]})
    out.append(outlet)
    return out


def mass_marker(sid, bone, material, centre, scale):
    """⚖️ A mass marker at a centre of mass (bone-local): a ball of 60, 80 or 100 mm, a 75 mm cube at 1:500."""
    place = {"transform": {"translation": [r6(c) for c in centre]}}
    radius = {50: 0.03, 100: 0.04, 200: 0.05, 500: 0.0375}[scale]
    geometry = {"kind": "box", "size": [0.075, 0.075, 0.075], **place} if scale == 500 else {"kind": "ellipsoid", "radii": [radius, radius, radius], **place}
    return solid(sid, bone, material, 0.5, geometry, role="detail", member=bone, part="mass")


def structure_list(scale, body):
    """🏗️ The structural idealisation of one scale: the pallet parts as members, the radiator as one beam on its cast feet, the strap as a tie, and the centres of mass."""
    out = [{"id": f"member-{s['id']}", "of": s["id"], "member": "pallet", "part": "member"} for s in body if s["bone"] == "pallet"]
    ids = {s["id"] for s in body}
    if scale in (50, 100):
        v = (0.125, V_TOP - 0.015) if scale == 50 else (V_BOT, V_TOP)
        beam = lbox("member-radiator", "cast-iron", 0.4, (0.0, LENGTH), v, (-HALF_D, HALF_D))
        beam.update({"member": "radiator", "members": ["carrier"], "part": "member"})
        out.append(beam)
    else:
        out.append({"id": "member-radiator", "of": "radiator-block" if scale == 200 else "radiator-mass", "member": "radiator", "members": ["carrier"], "part": "member"})
    for sid in sorted(i for i in ids if i.startswith("leg-")):
        out.append({"id": f"joint-{sid}", "of": sid, "member": "radiator", "part": "joint"})
    if scale < 500:
        out += [{"id": f"member-{s['id']}", "of": s["id"], "member": s["bone"], "part": "member"} for s in body if s["id"].startswith("strap-") and s["id"] != "strap-tail"]
    else:
        out += [dict(band, member=band["bone"], part="member") for band in strap_bands("member-strap-", STRAP_W_AT[500], STRAP_T)]
    out.append({"id": "member-sill", "of": "sill-board", "member": "sill", "part": "member"})
    out.append(mass_marker("mass-pallet", "pallet", "softwood", (0.6, PALLET_COM_Y, 0.0), scale))
    out.append(mass_marker("mass-radiator", "radiator", "cast-iron", (0.455, 0.5, 0.0), scale))
    return out


def shape(sid, bone, role, order, filled, tone, geometry, **extra):
    """✏️ One 2D shape."""
    out = {"id": sid, "bone": bone, "role": role, "z": r6(order), "filled": filled, "tone": tone}
    out.update(geometry)
    out.update(extra)
    return out


def poly(points, closed=True):
    """📐 A poly geometry."""
    return {"kind": "poly", "points": pt(points), "closed": closed}


def rect(x0, x1, y0, y1, r=None):
    """▭ A rect geometry from its ranges, optionally with rounded corners."""
    out = {"kind": "rect", "x": r6(x0), "y": r6(y0), "w": r6(x1 - x0), "h": r6(y1 - y0)}
    if r:
        out["r"] = r
    return out


def circle(cx, cy, radius):
    """⭕ A circle as an ellipse geometry."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": radius, "ry": radius}


class Views:
    """🗂️ The three shape lists of one representation."""

    def __init__(self):
        self.elevation, self.front, self.plan = [], [], []

    def ext(self, sid, bone, tone, ring, z0, z1, region, material, role="body", views="efp", **extra):
        """🧱 A prismatic part given by its world outline (x, y) and its lateral span: drawn in the side elevation as the outline and in front and plan as the lateral sweep of that outline, so it follows its bone in every pose."""
        ox, oy = ORIGIN[bone]
        local = [(x - ox, y - oy) for x, y in ring]
        tags = {"regions": region} if isinstance(region, list) else {"region": region}
        sweep = {"solid": {"kind": "extruded", "sweep": "w", "z0": r6(z0), "z1": r6(z1)}}
        hatch = extra.pop("hatch", {})
        lower = extra.pop("lower", 0.0)
        if "e" in views:
            self.elevation.append(shape(sid, bone, role, 5 - z0 - lower, True, tone, poly(local), material=material, **tags, **({"hatch": hatch["e"]} if "e" in hatch else {}), **extra))
        if "f" in views:
            self.front.append(shape(sid, bone, role, 5 + max(x for x, _ in ring) - lower, True, tone, poly(local), material=material, **tags, **sweep, **({"hatch": hatch["f"]} if "f" in hatch else {}), **extra))
        if "p" in views:
            self.plan.append(shape(sid, bone, role, 5 + max(y for _, y in ring) - lower, True, tone, poly(local), material=material, **tags, **sweep, **extra))

    def box(self, sid, bone, tone, x, y, z, region, material, **extra):
        """📦 A world box drawn in the three views."""
        self.ext(sid, bone, tone, [(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])], z[0], z[1], region, material, **extra)

    def e(self, sid, role, order, filled, tone, geometry, region="radiator", material="cast-iron", bone="radiator"):
        """➡️ A side elevation shape in bone-local metres."""
        extra = {"material": material} if filled else {}
        self.elevation.append(shape(sid, bone, role, order, filled, tone, geometry, region=region, **extra))

    def f(self, sid, role, order, filled, tone, geometry, region="radiator", material="cast-iron", bone="radiator"):
        """⬆️ A front elevation shape in rest metres (lateral z, height y)."""
        extra = {"material": material} if filled else {}
        self.front.append(shape(sid, bone, role, order, filled, tone, geometry, region=region, **extra))

    def p(self, sid, role, order, filled, tone, geometry, region="radiator", material="cast-iron", bone="radiator"):
        """⬇️ A plan shape in rest metres (ahead x, lateral z)."""
        extra = {"material": material} if filled else {}
        self.plan.append(shape(sid, bone, role, order, filled, tone, geometry, region=region, **extra))


def mirror(profile, axis_value):
    """🪞 The closed outline of an (axial, radial) profile mirrored about its axis at `axis_value`: points (axial, across)."""
    upper = [(a, axis_value + r) for a, r in profile]
    lower = [(a, axis_value - r) for a, r in reversed(profile)]
    return upper + lower[1:-1]


def draw_pallet(g, scale):
    """🪵 The pallet of one scale in the three views."""
    if scale == 500:
        g.ext("pallet-mass", "pallet", 0.56, [(0.0, 0.0), (PALLET_L, 0.0), (PALLET_L, DECK_TOP), (0.0, DECK_TOP)], -0.4, 0.4, "pallet", "softwood", views="ep")
        g.f("pallet-mass", "body", 5 + PALLET_L, True, 0.56, poly(pallet_outline()), "pallet", "softwood", "pallet")
        return
    for p in pallet_parts(scale):
        hatch = {}
        if scale == 50 and p["kind"] == "cross":
            hatch = {"hatch": {"e": "end-grain"}}
        if scale == 50 and p["kind"] in ("deck", "bottom"):
            hatch = {"hatch": {"f": "end-grain"}}
        if p["kind"] == "block" and scale in (50, 100):
            g.box(p["id"], "pallet", PALLET_TONE["block"], p["x"], (p["y"][0], 0.122), p["z"], "pallet", "softwood", views="ef", lower=0.0005)
            g.box(p["id"], "pallet", PALLET_TONE["block"], p["x"], p["y"], p["z"], "pallet", "softwood", views="p")
            continue
        lower = {"lower": 0.0005} if scale == 200 and p["kind"] == "cross" else {}
        g.box(p["id"], "pallet", PALLET_TONE[p["kind"]], p["x"], p["y"], p["z"], "pallet", "softwood", **hatch, **lower)


def draw_strap(g, scale):
    """🎗️ The strap of one scale: each band is drawn as the body it is, so the folded strap of the reinstalled poses is right in the three views; the ratchet with its lever and the tail likewise."""
    if scale == 500:
        return
    front = 5 + STRAP_X + STRAP_W_AT[scale] / 2
    top = 5 + STRAP_OUT_Y[1]
    rows = [
        ("strap-near", "strap", ["strap-near"], "polyester", 0.3, 5.0945, top),
        ("strap-top-a", "strap-top-a", ["strap-top-a"], "polyester", 0.3, 5.05, top),
        ("strap-top-b", "strap-top-b", ["strap-top-b"], "polyester", 0.3, 4.95, top),
        ("strap-far", "strap-far", ["strap-far"], "polyester", 0.3, 4.9, top),
        ("strap-bottom-b", "strap-bottom-b", ["strap-bottom-b"], "polyester", 0.3, 4.95, 5.15),
        ("strap-bottom-a", "strap-bottom-a", ["strap-bottom-a"], "polyester", 0.3, 5.05, 5.15),
    ]
    if scale == 50:
        rows.append(("strap-tail", "strap", ["strap-tail"], "polyester", 0.25, 5.12, 5 + TAIL["y"][1]))
    if scale in (50, 100):
        rows.append(("ratchet", "strap", ["ratchet", "ratchet-lever"] if scale == 50 else ["ratchet"], "ratchet-steel", 0.35, 5.13, 5 + RATCHET["y"][1]))
    for sid, bone, of, material, tone, side, plan in rows:
        for view, order in ((g.elevation, side), (g.front, front), (g.plan, plan)):
            view.append(shape(sid, bone, "body", order, True, tone, {"kind": "body", "of": of}, region="strap", material=material))


def draw_sill(g, scale):
    """🪟 The sill board of one scale in the three views: at 1:50 its cross-section with the rounded nose in the front elevation, the nose line along its length in elevation and plan and the sawn end grain; coarser a plain board."""
    y = (DECK_TOP, DECK_TOP + SILL_T_AT[scale])
    if scale != 50:
        g.box("sill-board", "sill", 0.66, SILL_X, y, SILL_Z_AT[scale], "sill", "softwood")
        return
    g.box("sill-board", "sill", 0.66, SILL_X, y, SILL_Z, "sill", "softwood", views="ep")
    nose = shape("sill-board", "sill", "body", 5 + SILL_X[1], True, 0.66, poly([(z, DECK_TOP + v) for v, z in SILL_NOSE]), region="sill", material="softwood", hatch="end-grain")
    g.front.append(nose)
    length = SILL_X[1] - SILL_X[0]
    g.e("sill-nose", "detail", 5 - SILL_Z[0] + 0.001, False, 0.3, poly([(0.0, SILL_T / 2), (length, SILL_T / 2)], False), "sill", bone="sill")
    g.p("sill-nose", "detail", 5 + y[1] + 0.001, False, 0.3, poly([(SILL_X[0], 0.14), (SILL_X[1], 0.14)], False), "sill", bone="sill")
    g.p("sill-bed", "texture", 5 + y[1] + 0.001, False, 0.4, poly([(SILL_X[0], 0.33), (SILL_X[1], 0.33)], False), "sill", bone="sill")


CHIPS = [
    [(0.094, 0.71), (0.101, 0.725), (0.097, 0.742), (0.088, 0.73), (0.094, 0.71)],
    [(0.386, 0.43), (0.394, 0.452), (0.389, 0.47), (0.381, 0.455), (0.386, 0.43)],
    [(0.506, 0.60), (0.515, 0.612), (0.511, 0.633), (0.503, 0.62), (0.506, 0.60)],
    [(0.744, 0.31), (0.752, 0.33), (0.749, 0.352), (0.741, 0.338), (0.744, 0.31)],
    [(0.866, 0.76), (0.874, 0.775), (0.869, 0.79), (0.862, 0.778), (0.866, 0.76)],
    [(0.266, 0.24), (0.275, 0.25), (0.27, 0.268), (0.263, 0.256), (0.266, 0.24)],
]
RUST = [[(0.012, 0.02), (0.02, 0.05), (0.014, 0.075)], [(0.04, 0.015), (0.046, 0.045)], [(0.852, 0.02), (0.86, 0.055), (0.855, 0.08)], [(0.884, 0.018), (0.889, 0.04)]]


def draw_radiator(g, scale):
    """♨️ The radiator of one scale in the three views: the side elevation in bone-local metres, front and plan in rest metres."""
    near = 5 + HALF_D
    front = 5 + RX + LENGTH
    top = 5 + RY + V_TOP
    fit = {"region": "fittings", "material": "brass"}
    if scale == 50:
        for hub, v in (("top", HUB_HI), ("bottom", HUB_LO)):
            g.e(f"hub-{hub}", "body", 5.0, True, 0.6, rect(0.0, LENGTH, v - HUB_R, v + HUB_R))
            g.p(f"hub-{hub}", "body", 5 + RY + v + HUB_R, True, 0.6, rect(RX, RX + LENGTH, -HUB_R, HUB_R))
        for k in range(SECTIONS):
            uc = PITCH / 2 + k * PITCH
            tone = TONE_REPLACED if k == REPLACED else TONE_IRON
            g.e(f"section-{k:02d}", "body", near, True, tone, rect(uc - SEC_T / 2, uc + SEC_T / 2, V_BOT, V_TOP, HEAD_R_REPLACED if k == REPLACED else HEAD_R))
            g.p(f"section-{k:02d}", "body", top, True, tone, rect(RX + uc - SEC_T / 2, RX + uc + SEC_T / 2, -HALF_D, HALF_D, HEAD_R_REPLACED if k == REPLACED else HEAD_R))
            g.e(f"relief-{k:02d}", "texture", near + 0.001, False, 0.55, poly([(uc, 0.225), (uc, 0.785)], False))
        for end, uc in (("rear", PITCH / 2), ("front", LENGTH - PITCH / 2)):
            g.e(f"leg-{end}", "body", near + 0.002, True, 0.7, rect(uc - SEC_T / 2, uc + SEC_T / 2, 0.0, 0.125))
            for side, sign in (("left", 1), ("right", -1)):
                g.p(f"leg-{end}-{side}", "body", 5 + RY + 0.125, True, 0.7, rect(RX + uc - SEC_T / 2, RX + uc + SEC_T / 2, min(sign * 0.040, sign * 0.092), max(sign * 0.040, sign * 0.092)))
        for side, sign in (("left", 1), ("right", -1)):
            g.f(f"leg-front-{side}", "body", front + 0.001, True, 0.7, poly([(sign * w, RY + v) for v, w in LEG_50]))
        for i, ring in enumerate(CHIPS):
            g.e(f"paint-chip-{i}", "texture", near + 0.003, False, 0.3, poly(ring, False))
        for i, line in enumerate(RUST):
            g.e(f"foot-rust-{i}", "texture", near + 0.004, False, 0.35, poly(line, False))
        y0, y1 = RY + V_BOT, RY + V_TOP
        r = 0.02
        outline = f"M {-HALF_D + r} {y0} L {HALF_D - r} {y0} Q {HALF_D} {y0} {HALF_D} {y0 + r} L {HALF_D} {y1 - r} Q {HALF_D} {y1} {HALF_D - r} {y1} L {-HALF_D + r} {y1} Q {-HALF_D} {y1} {-HALF_D} {y1 - r} L {-HALF_D} {y0 + r} Q {-HALF_D} {y0} {-HALF_D + r} {y0} Z"
        slots = "".join(f" M {r6(a)} {r6(RY + SLOT_V[0])} L {r6(b)} {r6(RY + SLOT_V[0])} L {r6(b)} {r6(RY + SLOT_V[1])} L {r6(a)} {r6(RY + SLOT_V[1])} Z" for a, b in ((SLOT_Z[0], SLOT_Z[1]), (-SLOT_Z[1], -SLOT_Z[0])))
        g.f("section-end", "body", front, True, TONE_IRON, {"kind": "path", "d": outline + slots})
        for name, v in (("upper", SLOT_V[1]), ("lower", SLOT_V[0])):
            g.f(f"header-line-{name}", "detail", front + 0.0005, False, 0.4, poly([(-HALF_D, RY + v), (HALF_D, RY + v)], False))
        g.e("plug-top", "body", 5.03, True, 0.55, rect(-0.012, 0.0, HUB_HI - 0.028, HUB_HI + 0.028))
        g.e("plug-top-square", "body", 5.03, True, 0.5, rect(-0.024, -0.012, HUB_HI - 0.009, HUB_HI + 0.009))
        g.e("plug-bottom", "body", 5.03, True, 0.55, rect(0.9, 0.912, HUB_LO - 0.028, HUB_LO + 0.028))
        g.e("plug-bottom-square", "body", 5.03, True, 0.5, rect(0.912, 0.924, HUB_LO - 0.009, HUB_LO + 0.009))
        g.e("air-vent", "detail", 5.031, False, 0.3, poly([(-0.018, HUB_HI + 0.009), (-0.018, HUB_HI + 0.02)], False))
        g.f("plug-bottom", "body", front + 0.012, True, 0.55, circle(0.0, RY + HUB_LO, 0.028))
        g.f("plug-bottom-square", "body", front + 0.024, True, 0.5, rect(-0.009, 0.009, RY + HUB_LO - 0.009, RY + HUB_LO + 0.009))
        g.p("plug-top", "body", top + 0.001, True, 0.55, rect(RX - 0.012, RX, -0.028, 0.028))
        g.p("plug-top-square", "body", top + 0.001, True, 0.5, rect(RX - 0.024, RX - 0.012, -0.009, 0.009))
        g.p("plug-bottom", "body", 5 + RY + HUB_LO + 0.028, True, 0.55, rect(RX + 0.9, RX + 0.912, -0.028, 0.028))
        g.p("plug-bottom-square", "body", 5 + RY + HUB_LO + 0.009, True, 0.5, rect(RX + 0.912, RX + 0.924, -0.009, 0.009))
        g.e("valve-bushing", "body", 5.03, True, 0.55, rect(0.9, 0.912, HUB_HI - 0.03, HUB_HI + 0.03))
        g.e("valve-stub", "body", 5.0135, True, 0.25, rect(VALVE_U - 0.0135, VALVE_U + 0.0135, 0.72, 0.782), "fittings", "pipe-steel")
        g.e("valve-nut", "body", 5.018, True, 0.35, rect(VALVE_U - 0.018, VALVE_U + 0.018, 0.782, 0.80), **fit)
        g.e("valve-tail", "body", 5.013, True, 0.4, rect(VALVE_U - 0.013, VALVE_U + 0.013, 0.80, 0.84), **fit)
        g.e("valve-body", "body", 5.021, True, 0.4, poly(mirror(VALVE_BODY, HUB_HI)), **fit)
        g.e("valve-wheel", "body", 5.032, True, 0.3, rect(0.985, 0.997, HUB_HI - 0.032, HUB_HI + 0.032), **fit)
        g.e("valve-seat-line", "detail", 5.022, False, 0.2, poly([(0.96, HUB_HI - 0.013), (0.96, HUB_HI + 0.013)], False), "fittings")
        g.f("valve-stub", "body", 5 + RX + VALVE_U + 0.0135, True, 0.25, rect(-0.0135, 0.0135, RY + 0.72, RY + 0.782), "fittings", "pipe-steel")
        g.f("valve-nut", "body", 5 + RX + VALVE_U + 0.018, True, 0.35, rect(-0.018, 0.018, RY + 0.782, RY + 0.80), **fit)
        g.f("valve-tail", "body", 5 + RX + VALVE_U + 0.013, True, 0.4, rect(-0.013, 0.013, RY + 0.80, RY + 0.84), **fit)
        g.f("valve-bushing", "body", front + 0.012, True, 0.55, circle(0.0, RY + HUB_HI, 0.03))
        g.f("valve-body", "body", 5 + RX + 0.96, True, 0.4, circle(0.0, RY + HUB_HI, 0.021), **fit)
        g.f("valve-wheel", "body", 5 + RX + 0.997, True, 0.3, circle(0.0, RY + HUB_HI, 0.032), **fit)
        g.f("valve-wheel-hub", "detail", 5 + RX + 0.998, False, 0.15, circle(0.0, RY + HUB_HI, 0.009), "fittings")
        g.f("valve-wheel-spoke-a", "detail", 5 + RX + 0.998, False, 0.15, poly([(-0.026, RY + HUB_HI), (0.026, RY + HUB_HI)], False), "fittings")
        g.f("valve-wheel-spoke-b", "detail", 5 + RX + 0.998, False, 0.15, poly([(0.0, RY + HUB_HI - 0.026), (0.0, RY + HUB_HI + 0.026)], False), "fittings")
        g.p("valve-bushing", "body", 5 + RY + HUB_HI + 0.03, True, 0.55, rect(RX + 0.9, RX + 0.912, -0.03, 0.03))
        g.p("valve-nut", "body", 5 + RY + 0.80, True, 0.35, circle(RX + VALVE_U, 0.0, 0.018), **fit)
        g.p("valve-body", "body", 5 + RY + HUB_HI + 0.021, True, 0.4, poly([(RX + a, b - HUB_HI) for a, b in mirror(VALVE_BODY, HUB_HI)]), **fit)
        g.p("valve-wheel", "body", 5 + RY + HUB_HI + 0.032, True, 0.3, rect(RX + 0.985, RX + 0.997, -0.032, 0.032), **fit)
        g.e("return-bushing", "body", 5.03, True, 0.55, rect(-0.012, 0.0, HUB_LO - 0.03, HUB_LO + 0.03))
        g.e("return-stub", "body", 5.0135, True, 0.25, rect(RETURN_U - 0.0135, RETURN_U + 0.0135, 0.03, 0.087), "fittings", "pipe-steel")
        g.e("return-nut", "body", 5.018, True, 0.35, rect(RETURN_U - 0.018, RETURN_U + 0.018, 0.087, 0.105), **fit)
        g.e("return-tail", "body", 5.013, True, 0.4, rect(RETURN_U - 0.013, RETURN_U + 0.013, 0.105, 0.16), **fit)
        g.e("return-body", "body", 5.016, True, 0.4, rect(-0.052, -0.012, HUB_LO - 0.016, HUB_LO + 0.016), **fit)
        g.f("return-stub", "body", 5 + RX + RETURN_U + 0.0135, True, 0.25, rect(-0.0135, 0.0135, RY + 0.03, RY + 0.087), "fittings", "pipe-steel")
        g.f("return-nut", "body", 5 + RX + RETURN_U + 0.018, True, 0.35, rect(-0.018, 0.018, RY + 0.087, RY + 0.105), **fit)
        g.f("return-tail", "body", 5 + RX + RETURN_U + 0.013, True, 0.4, rect(-0.013, 0.013, RY + 0.105, RY + 0.16), **fit)
        g.p("return-bushing", "body", 5 + RY + HUB_LO + 0.03, True, 0.55, rect(RX - 0.012, RX, -0.03, 0.03))
        g.p("return-nut", "body", 5 + RY + 0.105, True, 0.35, circle(RX + RETURN_U, 0.0, 0.018), **fit)
        g.p("return-body", "body", 5 + RY + HUB_LO + 0.016, True, 0.4, rect(RX - 0.052, RX - 0.012, -0.016, 0.016), **fit)
    elif scale == 100:
        for hub, v in (("top", HUB_HI), ("bottom", HUB_LO)):
            g.e(f"hub-{hub}", "body", 5.0, True, 0.6, rect(0.0, LENGTH, v - 0.03, v + 0.03))
            g.p(f"hub-{hub}", "body", 5 + RY + v + 0.03, True, 0.6, rect(RX, RX + LENGTH, -0.03, 0.03))
        for k in range(SECTIONS):
            u0, u1 = k * PITCH + SLIT_100 / 2, (k + 1) * PITCH - SLIT_100 / 2
            tone = TONE_REPLACED if k == REPLACED else TONE_IRON
            g.e(f"section-{k:02d}", "body", near, True, tone, rect(u0, u1, V_BOT, V_TOP))
            g.p(f"section-{k:02d}", "body", top, True, tone, rect(RX + u0, RX + u1, -HALF_D, HALF_D))
        g.f("radiator-body", "body", front, True, TONE_IRON, rect(-HALF_D, HALF_D, RY + V_BOT, RY + V_TOP))
        for name, z in (("left", 0.033), ("right", -0.033)):
            g.f(f"column-groove-{name}", "detail", front + 0.0005, False, 0.35, poly([(z, RY + SLOT_V[0]), (z, RY + SLOT_V[1])], False))
        for end, u in (("rear", (SLIT_100 / 2, PITCH - SLIT_100 / 2)), ("front", (LENGTH - PITCH + SLIT_100 / 2, LENGTH - SLIT_100 / 2))):
            g.e(f"leg-{end}", "body", near + 0.002, True, 0.7, rect(u[0], u[1], 0.0, 0.125))
            for side, sign in (("left", 1), ("right", -1)):
                g.p(f"leg-{end}-{side}", "body", 5 + RY + 0.125, True, 0.7, rect(RX + u[0], RX + u[1], min(sign * 0.038, sign * 0.09), max(sign * 0.038, sign * 0.09)))
        for side, sign in (("left", 1), ("right", -1)):
            g.f(f"leg-front-{side}", "body", front + 0.001, True, 0.7, poly([(sign * w, RY + v) for v, w in LEG_100]))
        g.e("valve-tail", "body", 5.015, True, 0.35, rect(0.9375 - 0.015, 0.9375 + 0.015, 0.72, 0.84), **fit)
        g.e("valve-body", "body", 5.02, True, 0.4, rect(0.9, 0.975, HUB_HI - 0.02, HUB_HI + 0.02), **fit)
        g.e("valve-wheel", "body", 5.032, True, 0.3, rect(0.975, 0.99, HUB_HI - 0.032, HUB_HI + 0.032), **fit)
        g.f("valve-tail", "body", 5 + RX + 0.9525, True, 0.35, rect(-0.015, 0.015, RY + 0.72, RY + 0.84), **fit)
        g.f("valve-wheel", "body", 5 + RX + 0.99, True, 0.3, circle(0.0, RY + HUB_HI, 0.032), **fit)
        g.p("valve-body", "body", 5 + RY + HUB_HI + 0.02, True, 0.4, rect(RX + 0.9, RX + 0.975, -0.02, 0.02), **fit)
        g.p("valve-wheel", "body", 5 + RY + HUB_HI + 0.032, True, 0.3, rect(RX + 0.975, RX + 0.99, -0.032, 0.032), **fit)
        g.e("return-tail", "body", 5.015, True, 0.35, rect(-0.05, -0.02, 0.03, 0.155), **fit)
        g.e("return-body", "body", 5.0151, True, 0.4, rect(-0.05, 0.0, HUB_LO - 0.015, HUB_LO + 0.015), **fit)
        g.f("return-tail", "body", 5 + RX - 0.02, True, 0.35, rect(-0.015, 0.015, RY + 0.03, RY + 0.155), **fit)
        g.p("return-body", "body", 5 + RY + HUB_LO + 0.015, True, 0.4, rect(RX - 0.05, RX, -0.015, 0.015), **fit)
    elif scale == 200:
        g.box("radiator-block", "radiator", TONE_IRON, (RX, RX + LENGTH), (RY + V_BOT, RY + V_TOP), (-HALF_D, HALF_D), "radiator", "cast-iron")
        g.box("leg-block-rear", "radiator", 0.7, (RX, RX + 0.075), (RY, RY + V_BOT), (-HALF_D, HALF_D), "radiator", "cast-iron")
        g.box("leg-block-front", "radiator", 0.7, (RX + LENGTH - 0.075, RX + LENGTH), (RY, RY + V_BOT), (-HALF_D, HALF_D), "radiator", "cast-iron")
        g.box("valve-lump", "radiator", 0.4, (RX + 0.9, RX + 0.997), (RY + HUB_HI - 0.035, RY + HUB_HI + 0.035), (-0.035, 0.035), "fittings", "brass", views="ep")
        g.f("valve-lump", "body", 5 + RX + 0.997, True, 0.4, circle(0.0, RY + HUB_HI, 0.035), **fit)
        g.box("return-lump", "radiator", 0.4, (RX - 0.065, RX), (RY + HUB_LO - 0.035, RY + HUB_LO + 0.035), (-0.035, 0.035), "fittings", "brass", views="ep")
        g.f("return-lump", "body", 5 + RX, True, 0.4, circle(0.0, RY + HUB_LO, 0.035), **fit)
    else:
        g.ext("radiator-mass", "radiator", TONE_IRON, [(RX + u, RY + v) for u, v in BLOCK_500], -HALF_D_500, HALF_D_500, ["radiator", "fittings", "strap"], "cast-iron")


def representation(scale):
    """🗺️ The authored representation of one scale."""
    g = Views()
    draw_pallet(g, scale)
    draw_radiator(g, scale)
    draw_strap(g, scale)
    draw_sill(g, scale)
    hatches = [{"id": "end-grain", "title": T("hatch-end-grain"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1}] if scale == 50 else []
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    return {
        "status": "authored",
        "denominator": scale,
        "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]},
        "pens": PENS[scale],
        "hatches": hatches,
        "geometry": {"elevation": g.elevation, "front": g.front, "plan": g.plan},
        "decisions": {key: T(f"rep-{scale}-{key}") for key in keys},
    }


def volumes():
    """🧊 The authored volumes of the four scales."""
    out = {}
    for scale in SCALES:
        body = body_list(scale)
        out[str(scale)] = {"status": "authored", "denominator": scale, "body": body, "thermal": thermal_list(scale, body), "structure": structure_list(scale, body), "decisions": [T(f"vol-{scale}-body"), T(f"vol-{scale}-thermal"), T(f"vol-{scale}-structure")]}
    return out


def rig():
    """🦴 The rig: the pallet lifted by the fork, the strap laid aside, and the radiator travelling from the pallet to its place."""
    hub_area = 2 * math.pi / 4 * (0.066 ** 2 - 0.054 ** 2)
    hub_inertia = hub_area * 0.35 ** 2
    return {
        "kind": "mechanical",
        "root": "floor",
        "bones": [
            {"id": "floor", "parent": None, "title": T("bone-floor"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.04, "joint": {"type": "fixed"}},
            {"id": "pallet", "parent": "floor", "title": T("bone-pallet"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": PALLET_L, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.0}, "mass": {"kg": r6(MASS_PALLET), "comX": 0.6, "comY": r6(PALLET_COM_Y), "distribution": "uniform", "source": "literature", "reference": "en-13698-1"}, "section": {"areaM2": 0.02156, "secondMomentM4": 8.695867e-07, "extremeFibreM": 0.011, "material": "softwood", "title": T("section-pallet")}},
            {"id": "strap", "parent": "pallet", "title": T("bone-strap"), "x": PX, "y": PY, "angleDeg": 0, "lengthM": 0.15, "joint": {"type": "revolute", "minDeg": -90, "maxDeg": 0, "swayMinM": 0, "swayMaxM": 0.4}, "mass": {"kg": r6(MASS_STRAP), "comX": r6(STRAP_X - PX), "comY": r6(0.6 - PY), "distribution": "point", "source": "authored-estimate", "reference": "en-12195-2"}},
            {"id": "strap-top-a", "parent": "strap", "title": T("bone-strap-top-a"), "x": r6(STRAP_X - PX), "y": r6(STRAP_Y1C - PY), "z": r6(-STRAP_HC), "angleDeg": 0, "abductionDeg": 90, "lengthM": r6(STRAP_HC), "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 90}},
            {"id": "strap-top-b", "parent": "strap-top-a", "title": T("bone-strap-top-b"), "x": r6(STRAP_HC), "y": r6(-STRAP_T / 2), "angleDeg": 0, "lengthM": r6(STRAP_HC), "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 180}},
            {"id": "strap-far", "parent": "strap-top-b", "title": T("bone-strap-far"), "x": r6(STRAP_HC), "y": r6(STRAP_T / 2), "angleDeg": -90, "lengthM": r6(STRAP_Y1C - STRAP_Y0C), "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 90}},
            {"id": "strap-bottom-b", "parent": "strap-far", "title": T("bone-strap-bottom-b"), "x": r6(STRAP_Y1C - STRAP_Y0C), "y": 0, "angleDeg": -90, "lengthM": r6(STRAP_HC), "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 90}},
            {"id": "strap-bottom-a", "parent": "strap", "title": T("bone-strap-bottom-a"), "x": r6(STRAP_X - PX), "y": r6(STRAP_Y0C - PY), "z": r6(-STRAP_HC), "angleDeg": 0, "abductionDeg": 90, "lengthM": r6(STRAP_HC), "joint": {"type": "revolute", "minDeg": -90, "maxDeg": 0}},
            {"id": "carrier", "parent": "pallet", "title": T("bone-carrier"), "x": RX, "y": RY + CARRIER_Y, "angleDeg": 0, "lengthM": 0.05, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 2.0}},
            {"id": "radiator", "parent": "carrier", "title": T("bone-radiator"), "x": 0, "y": -CARRIER_Y, "angleDeg": 0, "lengthM": LENGTH, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -DECK_TOP, "maxM": 0.2}, "mass": {"kg": r6(MASS_RADIATOR), "comX": 0.455, "comY": 0.5, "distribution": "uniform", "source": "authored-estimate", "reference": "din-4720"}, "section": {"areaM2": r6(hub_area), "secondMomentM4": float(f"{hub_inertia:.4g}"), "extremeFibreM": 0.383, "material": "cast-iron", "title": T("section-radiator")}},
            {"id": "sill", "parent": "carrier", "title": T("bone-sill"), "x": r6(SILL_X[0] - RX), "y": -CARRIER_Y, "angleDeg": 0, "lengthM": r6(SILL_X[1] - SILL_X[0]), "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.0, "swayMinM": -0.3, "swayMaxM": 0}, "mass": {"kg": r6(MASS_SILL), "comX": r6((SILL_X[1] - SILL_X[0]) / 2), "comY": r6(SILL_T / 2), "distribution": "uniform", "source": "authored-estimate", "reference": "en-338"}},
        ],
    }


GROUND = [(0.0725, -0.35), (0.0725, 0.35), (1.1275, -0.35), (1.1275, 0.35)]
FORKS = [(x, z) for x in (0.0725, 0.6, 1.1275) for z in (-0.18625, 0.18625)]
FEET = [(PITCH / 2, -0.066), (PITCH / 2, 0.066), (LENGTH - PITCH / 2, -0.066), (LENGTH - PITCH / 2, 0.066)]
GROUND_IDS = [f"pallet-ground-{i}" for i in range(4)]
FORK_IDS = [f"fork-{i}" for i in range(6)]
FOOT_IDS = [f"foot-{i}" for i in range(4)]
BEARING_IDS = [f"sill-bearing-{i}" for i in range(2)]


def anchors():
    """📍 The anchors: pallet on the floor, fork tines under the cross boards, the four cast feet, the two pipe connections and the warm-air outlet."""
    out = []
    for i, (x, z) in enumerate(GROUND):
        out.append({"id": GROUND_IDS[i], "bone": "pallet", "x": x, "y": 0, "z": z, "kind": "contact", "support": "contact", "normalDeg": 90, "footprintLengthM": 0.145, "footprintWidthM": 0.1, "frictionCoefficient": 0.5, "title": T(f"anchor-ground-{i}")})
    for i, (x, z) in enumerate(FORKS):
        out.append({"id": FORK_IDS[i], "bone": "pallet", "x": x, "y": 0.1, "z": z, "kind": "contact", "support": "contact", "normalDeg": 90, "footprintLengthM": 0.145, "footprintWidthM": 0.1, "frictionCoefficient": 0.3, "title": T(f"anchor-fork-{i}")})
    for i, (u, w) in enumerate(FEET):
        out.append({"id": FOOT_IDS[i], "bone": "radiator", "x": u, "y": 0, "z": w, "kind": "contact", "support": "contact", "normalDeg": 90, "footprintLengthM": SEC_T, "footprintWidthM": 0.052, "frictionCoefficient": 0.4, "title": T(f"anchor-foot-{i}")})
    for i, x in enumerate(SILL_BEARINGS):
        out.append({"id": BEARING_IDS[i], "bone": "sill", "x": x, "y": 0, "z": r6((SILL_Z[0] + SILL_Z[1]) / 2), "kind": "contact", "support": "contact", "normalDeg": 90, "footprintLengthM": 0.08, "footprintWidthM": 0.25, "frictionCoefficient": 0.5, "title": T(f"anchor-sill-bearing-{i}")})
    out.append({"id": "valve-inlet", "bone": "radiator", "x": VALVE_U, "y": 0.72, "z": 0, "kind": "load", "title": T("anchor-valve-inlet")})
    out.append({"id": "return-outlet", "bone": "radiator", "x": RETURN_U, "y": 0.03, "z": 0, "kind": "load", "title": T("anchor-return-outlet")})
    out.append({"id": "top-centre", "bone": "radiator", "x": LENGTH / 2, "y": V_TOP, "z": 0, "kind": "emitter", "title": T("anchor-top-centre")})
    return out


def binding(level, radiator, fittings, pallet, strap, sill):
    """🌬️ The thermal binding of a pose: operating level, the four regions and the outlet."""
    def region(exposed, contact):
        out = {"exposedFraction": exposed, "sunlitFraction": 0}
        if contact:
            out["contact"] = {"fraction": contact[0], "tempC": contact[1]}
        return out
    return {"operating": {"heating": level}, "regions": {"radiator": region(*radiator), "fittings": region(*fittings), "pallet": region(*pallet), "strap": region(*strap), "sill": region(*sill)}, "emitters": {"convection-outlet": level}}


REINSTALL = {
    "strap": {"angleDeg": -90, "abductionDeg": -90, "dz": r6(STRAP_SWAY)}, "strap-top-a": {"angleDeg": 90}, "strap-top-b": {"angleDeg": 180}, "strap-far": {"angleDeg": 90}, "strap-bottom-b": {"angleDeg": 90}, "strap-bottom-a": {"angleDeg": -90},
    "carrier": {"dx": TRAVEL}, "radiator": {"dy": -DECK_TOP}, "sill": {"dy": r6(SILL_UNDER - DECK_TOP), "dz": SILL_DZ},
}


def service_loads():
    """🧲 The service loads of the reinstalled radiator: its water and the two connection pipes."""
    return [
        {"id": "water", "kind": "carried", "title": T("load-water"), "bone": "radiator", "x": 0.45, "y": 0.5, "fxN": 0, "fyN": -r6(WATER_N), "source": "authored-estimate", "reference": "din-4720"},
        {"id": "flow-pipe", "kind": "imposed", "title": T("load-flow-pipe"), "anchor": "valve-inlet", "fxN": 0, "fyN": -20, "source": "authored-estimate"},
        {"id": "return-pipe", "kind": "imposed", "title": T("load-return-pipe"), "anchor": "return-outlet", "fxN": 0, "fyN": -20, "source": "authored-estimate"},
    ]


def poses():
    """🧍 The four poses."""
    stored = binding(0, (0.99, (0.01, 18)), (1, None), (0.9, (0.1, 16)), (0.8, (0.2, 18)), (0.6, (0.4, 16)))
    lifted = binding(0, (0.99, (0.01, 18)), (1, None), (0.97, (0.03, 18)), (0.8, (0.2, 18)), (0.6, (0.4, 18)))
    cold = binding(0, (0.995, (0.005, 18)), (1, None), (0.9, (0.1, 16)), (0.6, (0.4, 16)), (0.9, (0.1, 18)))
    warm = binding(1, (0.995, (0.005, 20)), (1, None), (0.9, (0.1, 16)), (0.6, (0.4, 16)), (0.9, (0.1, 18)))
    return [
        {"id": "stored", "title": T("pose-stored-title"), "description": T("pose-stored"), "bones": {}, "ground": "authored", "contacts": GROUND_IDS, "thermal": stored, "loads": []},
        {"id": "lifted", "title": T("pose-lifted-title"), "description": T("pose-lifted"), "bones": {"pallet": {"dy": LIFT}}, "ground": "authored", "contacts": FORK_IDS, "thermal": lifted, "loads": []},
        {"id": "reinstalled", "title": T("pose-reinstalled-title"), "description": T("pose-reinstalled"), "bones": REINSTALL, "ground": "authored", "contacts": GROUND_IDS + FOOT_IDS + BEARING_IDS, "thermal": cold, "loads": service_loads()},
        {"id": "reinstalled-operating", "title": T("pose-operating-title"), "description": T("pose-operating"), "bones": REINSTALL, "ground": "authored", "contacts": GROUND_IDS + FOOT_IDS + BEARING_IDS, "thermal": warm, "loads": service_loads()},
    ]


def clips():
    """🎞️ The two clips: the fork lift and the heating up."""
    def spans(ids, a, b):
        return [{"anchor": i, "fromS": a, "toS": b} for i in ids]
    lift = {
        "id": "lift", "title": T("clip-lift-title"), "description": T("clip-lift"), "durationS": 8, "fps": 25, "loop": False, "rootMotion": "none",
        "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 6, "pose": "lifted", "ease": "smooth"}, {"t": 8, "pose": "lifted", "ease": "smooth"}],
        "contacts": spans(GROUND_IDS, 0, 2) + spans(FORK_IDS, 2, 8),
        "phases": [{"id": "engage", "fromS": 0, "toS": 2, "title": T("phase-engage")}, {"id": "raise", "fromS": 2, "toS": 6, "title": T("phase-raise")}, {"id": "hold", "fromS": 6, "toS": 8, "title": T("phase-hold")}],
        "events": [{"t": 2, "kind": "contact-off", "title": T("event-leaves-floor"), "target": "pallet"}],
        "tracks": [],
    }
    track = [{"t": 0, "v": 0}, {"t": 60, "v": 0}, {"t": 1500, "v": 1}, {"t": 1800, "v": 1}]
    heat = {
        "id": "heat-up", "title": T("clip-heat-title"), "description": T("clip-heat"), "durationS": 1800, "fps": 1, "loop": False, "rootMotion": "none",
        "keys": [{"t": 0, "pose": "reinstalled", "ease": "step"}, {"t": 60, "pose": "reinstalled-operating", "ease": "step"}, {"t": 1800, "pose": "reinstalled-operating", "ease": "step"}],
        "contacts": spans(GROUND_IDS + FOOT_IDS + BEARING_IDS, 0, 1800),
        "phases": [{"id": "cold", "fromS": 0, "toS": 60, "title": T("phase-cold")}, {"id": "warm-up", "fromS": 60, "toS": 1500, "title": T("phase-warm-up")}, {"id": "steady", "fromS": 1500, "toS": 1800, "title": T("phase-steady")}],
        "events": [{"t": 60, "kind": "operating", "title": T("event-valve-opens"), "target": "heating"}, {"t": 1500, "kind": "operating", "title": T("event-steady"), "target": "heating"}],
        "tracks": [{"target": "operating:heating", "ease": "smooth", "keys": track}, {"target": "emitter:convection-outlet", "ease": "smooth", "keys": track}],
    }
    return [lift, heat]


MATERIALS = [
    {"id": "cast-iron", "title": T("material-cast-iron"), "emissivity": 0.92, "solarAbsorptivity": 0.45, "densityKgM3": 7200, "conductivityWmK": 50, "specificHeatJKgK": 540, "elasticModulusPa": 100e9, "strengthPa": 150e6, "source": "literature", "reference": "en-1561"},
    {"id": "brass", "title": T("material-brass"), "emissivity": 0.4, "solarAbsorptivity": 0.6, "densityKgM3": 8500, "conductivityWmK": 110, "specificHeatJKgK": 380, "elasticModulusPa": 100e9, "strengthPa": 200e6, "source": "literature", "reference": "incropera-2018"},
    {"id": "pipe-steel", "title": T("material-pipe-steel"), "emissivity": 0.8, "solarAbsorptivity": 0.75, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210e9, "strengthPa": 195e6, "source": "literature", "reference": "en-10255"},
    {"id": "softwood", "title": T("material-softwood"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_TIMBER, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 8e9, "strengthPa": 16e6, "source": "literature", "reference": "en-338"},
    {"id": "polyester", "title": T("material-polyester"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 1380, "conductivityWmK": 0.2, "specificHeatJKgK": 1200, "elasticModulusPa": 10e9, "strengthPa": 400e6, "source": "literature", "reference": "en-12195-2"},
    {"id": "ratchet-steel", "title": T("material-ratchet-steel"), "emissivity": 0.3, "solarAbsorptivity": 0.5, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "en-12195-2"},
]
for material in MATERIALS:
    for key in ("elasticModulusPa", "strengthPa"):
        material[key] = int(material[key])

REFERENCES = ["din-4720", "en-442-1", "recknagel-2019", "en-1561", "en-10255", "en-10242", "en-13698-1", "en-338", "en-12195-2", "en-iso-10456", "incropera-2018", "vdi-waermeatlas"]
AREAS = json.load(open(os.path.join(HERE, "areas.json"), encoding="utf-8"))


def thermal():
    """🌡️ The thermal model: a hydronic cast-iron radiator with its brass fittings, the pallet and the strap."""
    rows = [{"v": 0.6, "supplyTempC": 55, "returnTempC": 45}, {"v": 1, "supplyTempC": 70, "returnTempC": 55}]
    passive = {"ratedPowerW": 0, "ratedPowerBasis": "passive"}
    iron_c = r6(7200 * 540 * 0.004 + 1300 * 1500 * 0.0003)
    return {
        "environment": {"airTempC": 20, "meanRadiantTempC": 19, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
        "passengers": [],
        "operating": [{"id": "heating", "title": T("operating-heating"), "levels": [{"v": 0, "title": T("level-off")}, {"v": 0.6, "title": T("level-low")}, {"v": 1, "title": T("level-rated")}]}],
        "regions": [
            {"id": "radiator", "title": T("region-radiator"), "kind": "heater", "model": "hydronic", "material": "cast-iron", "areaM2": r6(SECTIONS * SURFACE_SECTION), "areaBasis": "exchange", "characteristicLengthM": V_TOP - V_BOT, "geometry": "vertical-plate", "skyViewFactor": 0.2,
             "layers": [{"id": "wall", "title": T("layer-iron"), "kind": "metal", "material": "cast-iron", "thicknessM": 0.004, "resistanceM2KW": 0.00128, "heatCapacityJM2K": iron_c, "source": "authored-estimate", "reference": "din-4720"}],
             "heatCapacityJM2K": iron_c, "source": "authored-estimate", "reference": "din-4720", **passive, "hydronic": {"key": "heating", "rows": rows, "flowPosition": 0.5, "filmM2KW": 0.002}},
            {"id": "fittings", "title": T("region-fittings"), "kind": "surface", "model": "hydronic", "material": "brass", "areaM2": AREAS["fittings"], "characteristicLengthM": 0.04, "geometry": "cylinder", "skyViewFactor": 0.2,
             "layers": [{"id": "wall", "title": T("layer-brass"), "kind": "metal", "material": "brass", "thicknessM": 0.003, "resistanceM2KW": 2.7e-05, "heatCapacityJM2K": 9690.0, "source": "literature", "reference": "incropera-2018"}],
             "heatCapacityJM2K": 9690.0, "source": "authored-estimate", "reference": "en-10242", **passive, "hydronic": {"key": "heating", "rows": rows, "flowPosition": 0.5, "filmM2KW": 0.01}},
            {"id": "pallet", "title": T("region-pallet"), "kind": "surface", "model": "passive", "material": "softwood", "areaM2": AREAS["pallet"], "characteristicLengthM": 0.1, "geometry": "horizontal-plate-up", "skyViewFactor": 0.2,
             "layers": [{"id": "timber", "title": T("layer-timber"), "kind": "timber", "material": "softwood", "thicknessM": 0.02, "resistanceM2KW": 0.153846, "heatCapacityJM2K": 16640.0, "source": "literature", "reference": "en-iso-10456"}],
             "heatCapacityJM2K": 16640.0, "source": "literature", "reference": "en-13698-1", **passive},
            {"id": "strap", "title": T("region-strap"), "kind": "surface", "model": "passive", "material": "polyester", "areaM2": AREAS["strap"], "characteristicLengthM": 0.05, "geometry": "vertical-plate", "skyViewFactor": 0.2,
             "layers": [{"id": "web", "title": T("layer-web"), "kind": "polymer", "material": "polyester", "thicknessM": STRAP_T, "resistanceM2KW": 0.01, "heatCapacityJM2K": 3312.0, "source": "literature", "reference": "en-12195-2"}],
             "heatCapacityJM2K": 3312.0, "source": "literature", "reference": "en-12195-2", **passive},
            {"id": "sill", "title": T("region-sill"), "kind": "surface", "model": "passive", "material": "softwood", "areaM2": AREAS["sill"], "characteristicLengthM": 0.25, "geometry": "horizontal-plate-up", "skyViewFactor": 0.2,
             "layers": [{"id": "board", "title": T("layer-board"), "kind": "timber", "material": "softwood", "thicknessM": SILL_T, "resistanceM2KW": 0.230769, "heatCapacityJM2K": 24960.0, "source": "literature", "reference": "en-iso-10456"}],
             "heatCapacityJM2K": 24960.0, "source": "literature", "reference": "en-338", **passive},
        ],
        "emitters": [{"id": "convection-outlet", "kind": "vent", "title": T("emitter-outlet"), "anchor": "top-centre", "directionDeg": 90, "diameterM": 0.18, "operatingKey": "heating", "volumeFlowM3S": 0.028, "temperatureRiseK": 25, "source": "authored-estimate", "reference": "recknagel-2019"}],
        "assumptions": [T("thermal-assumption-0"), T("thermal-assumption-1"), T("thermal-assumption-2"), T("thermal-assumption-3")],
    }


def tag(tid):
    """🏷️ A tag with its title from the ticket's tag table, or a handwritten one for a new id."""
    title = TAGS.get(tid)
    return {"id": tid, "title": title if title else T(f"tag-{tid}")}


def asset():
    """📄 The whole asset."""
    return {
        "id": SLUG,
        "category": "components",
        "title": T("title"),
        "summary": T("summary"),
        "tags": [tag(t) for t in ["component", "reclaimed", "used", "hvac", "heating", "radiator", "column-radiator", "cast-iron", "brass", "valve", "historic", "pallet", "timber", "strapped", "operating", "thermal"]],
        "provenance": {"author": "Semio staffage component authors (used and reclaimed completion, author 13)", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": r, "citation": TEXTS[f"ref-{r}"]} for r in REFERENCES], "notes": T("provenance-notes")},
        "dimensions": {"heightM": r6(STRAP_OUT_Y[1]), "widthM": PALLET_L, "depthM": PALLET_W, "massKg": r6(TOTAL_MASS)},
        "materials": MATERIALS,
        "rig": rig(),
        "volumes": volumes(),
        "anchors": anchors(),
        "representations": {str(scale): representation(scale) for scale in SCALES},
        "symbols": [],
        "poses": poses(),
        "clips": clips(),
        "thermal": thermal(),
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "assumptions": [T("structure-assumption-0"), T("structure-assumption-1"), T("structure-assumption-2")], "clinical": False},
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }


def main():
    """💾 Writes the asset document next to this script."""
    document = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset()}
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as handle:
        json.dump(document, handle, ensure_ascii=False, indent=1)
        handle.write("\n")
    print(f"[DEBUG] wrote {SLUG}: mass {TOTAL_MASS:.3f} kg (pallet {MASS_PALLET:.3f}, radiator {MASS_RADIATOR:.3f}, strap {MASS_STRAP:.3f}, sill {MASS_SILL:.3f}), rated {RATED_W} W, water {WATER_N:.1f} N")


if __name__ == "__main__":
    main()
