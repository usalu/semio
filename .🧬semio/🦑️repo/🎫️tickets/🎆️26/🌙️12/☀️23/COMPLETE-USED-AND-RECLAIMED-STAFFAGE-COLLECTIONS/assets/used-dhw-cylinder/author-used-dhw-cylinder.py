"""🛢️ Authoritative generator of the staffage asset `used-dhw-cylinder`.

A used enamelled 300 l hot water storage cylinder, 0.60 m across and 1.75 m tall: foam jacket under a sheet casing, a
standing ring, a domed top cover with the capped hot water outlet, four capped connections in one line on the right, an
inspection flange DN 110 at the front whose cover is swung aside on one bolt, a dial thermometer, and the spent magnesium
anode lying beside it. It stands on a Euro pallet, held by one ratchet strap that runs from the front left pallet edge once
round the girth to the rear right edge. The hand truck that carries it waits behind the pallet: it is set under the standing
ring, the cylinder is tipped onto it, rolled off, reinstalled cold and charged.
Every hand-chosen number is stated here; running the script rewrites `🔣️.json` next to it.

@see ../../brief.md
@see ../../../../../🌙️11/☀️22/USED-HVAC-COMPONENTS-STAFFAGE-COLLECTION/brief.md
"""

import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
SLUG = "used-dhw-cylinder"
TAGS = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))

D = 0.144
R = 0.30
SK = 0.05
CAS_TOP = 1.66
HEIGHT = 1.75
FLANGE_H, FLANGE_X0, FLANGE_X1 = 0.30, 0.27, 0.36
BORE_R, NECK_IN, NECK_R, RIM_R, BOLT_CIRCLE = 0.055, 0.061, 0.07, 0.09, 0.075
LID_T = 0.012
DIAL_H, DIAL_R = 1.20, 0.04
STUBS = (("cold-inlet", 0.12), ("coil-return", 0.30), ("coil-flow", 0.80), ("circulation", 1.10))
HOOP_H, HOOP_W, HOOP_R = 0.90, 0.05, 0.304
LEG_Z = 0.329
LEG_DEG = math.degrees(math.atan2(HOOP_H, -0.6))
LEG_LEN = math.hypot(0.6, HOOP_H)
FOLD_DEG = 180 - LEG_DEG
PIVOT_X, PIVOT_H = -0.34, 0.10
TILT_DEG, TOE_T, WHEEL_R = 24, 0.008, 0.108
TRUCK_X = -1.02
TRUCK_SET = PIVOT_X - TRUCK_X
HOOP_PULL = 0.10
BORE_X = 0.25
ROLL_DX, SITE_DX, SITE_TRUCK_DX, EDGE_DX = -1.3, -1.9, -1.64, -0.26
ANODE_X, ANODE_R = 0.47, 0.02
ZONES = (("zone-4", 0.05, 0.45), ("zone-3", 0.45, 0.85), ("zone-2", 0.85, 1.25), ("zone-1", 1.25, 1.66))
RHO_WOOD = 450.0
WATER_L = 300.0
G = 9.81

DECK_Z = ((-0.4, -0.255), (-0.21375, -0.11375), (-0.0725, 0.0725), (0.11375, 0.21375), (0.255, 0.4))
BLOCK_X = ((-0.6, -0.455), (-0.0725, 0.0725), (0.455, 0.6))
BLOCK_Z = ((-0.4, -0.3), (-0.0725, 0.0725), (0.3, 0.4))

BW = {
    "pallet": (-0.6, 0.0, 0.0, 0),
    "strap-hoop": (0.0, D, 0.0, 90),
    "strap-leg-l": (0.6, D, LEG_Z, LEG_DEG),
    "strap-leg-r": (-0.6, D, -LEG_Z, 180 - LEG_DEG),
    "anode": (ANODE_X, D, 0.0, 0),
    "tank": (0.0, D, 0.0, 90),
    "flange": (FLANGE_X0, D + FLANGE_H, 0.0, 0),
    "cover": (FLANGE_X1, D + FLANGE_H, BOLT_CIRCLE, 0),
    "dial": (0.295, D + DIAL_H, 0.0, 0),
    "truck": (TRUCK_X, WHEEL_R, 0.0, 90),
}


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance["notes"]
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def t(en, de):
    """📝 One bilingual text."""
    return {"en": en, "de": de}


def dez(x):
    """🇩🇪 A number with a decimal comma."""
    return str(x).replace(".", ",")


def r6(x):
    """🎯 Round to micrometres."""
    return round(x, 6)


def loc(bone, x, y):
    """🧭 A rest point of the world (ahead, up) in the (u, v) frame of a bone."""
    ox, oy, _, deg = BW[bone]
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return (r6(c * (x - ox) + s * (y - oy)), r6(-s * (x - ox) + c * (y - oy)))


def part(id_, kind, bone, material, tone, region, role="member", **kw):
    """🧩 One part of a scale with its bone, material, tone, thermal region and structure role."""
    return {"id": id_, "kind": kind, "bone": bone, "material": material, "tone": tone, "region": region, "part": role, **kw}


def box(id_, bone, material, tone, region, x, y, z, role="member", **kw):
    """📦 A box in rest coordinates of the world on a bone that rests along x or along y."""
    return part(id_, "box", bone, material, tone, region, role, x=x, y=y, z=z, **kw)


def lbox(id_, bone, material, tone, region, u, v, w, role="member", **kw):
    """🎗️ A box in the frame of an inclined bone (a strap leg): along, across, lateral from the bone origin."""
    return part(id_, "lbox", bone, material, tone, region, role, u=u, v=v, w=w, **kw)


def vrev(id_, bone, material, tone, region, profile, role="member", sil=None, **kw):
    """🏺 A turned part about the upright axis of its bone: profile (height above the pallet deck, radius)."""
    return part(id_, "vrev", bone, material, tone, region, role, profile=profile, sil=sil or profile, **kw)


def xrev(id_, bone, material, tone, region, profile, role="joint", sil=None, **kw):
    """🔩 A turned part about the forward axis of its bone: profile (world x, radius)."""
    return part(id_, "xrev", bone, material, tone, region, role, profile=profile, sil=sil or profile, **kw)


def zrev(id_, bone, material, tone, region, cx, cy, steps, role="joint", **kw):
    """🥢 A turned part about a lateral axis through (cx, cy): steps (z0, z1, radius) from right to left."""
    return part(id_, "zrev", bone, material, tone, region, role, cx=cx, cy=cy, steps=steps, **kw)


def ring(h0, h1, r0, r1):
    """⭕ A closed wall loop (height, radius) of a hollow turned part."""
    return [(h0, r1), (h1, r1), (h1, r0), (h0, r0), (h0, r1)]


def strap(scale):
    """🎗️ The lashing strap: girth hoop and the two legs to the pallet edges, at their true 50 x 3 mm at every scale."""
    out = [vrev("strap-hoop", "strap-hoop", "webbing", 0.3, "pallet", ring(HOOP_H, HOOP_H + HOOP_W, R, HOOP_R), sil=[(HOOP_H, 0), (HOOP_H, HOOP_R), (HOOP_H + HOOP_W, HOOP_R), (HOOP_H + HOOP_W, 0)], slender=True)]
    out.append(lbox("strap-leg-l", "strap-leg-l", "webbing", 0.3, "pallet", (0, LEG_LEN), (-0.003, 0), (-0.025, 0.025), slender=True))
    out.append(lbox("strap-leg-r", "strap-leg-r", "webbing", 0.3, "pallet", (0, LEG_LEN), (0, 0.003), (-0.025, 0.025), slender=True))
    if scale <= 100:
        out.append(lbox("ratchet", "strap-leg-r", "zinc-steel", 0.55, "pallet", (0.30, 0.42), (0.003, 0.033), (-0.03, 0.03), role="joint", posed=True))
    if scale == 50:
        out.append(lbox("ratchet-lever", "strap-leg-r", "zinc-steel", 0.4, "pallet", (0.32, 0.41), (0.033, 0.045), (-0.02, 0.02), role="joint", posed=True))
    return out


def tbox(id_, material, tone, x, h, z, role="joint", **kw):
    """🛒 A box of the hand truck, stated where it stands when set under the cylinder (ahead of the cylinder axis, above its base) and placed at its parking place behind the pallet."""
    return box(id_, "truck", material, tone, "truck", tuple(r6(a - PIVOT_X + TRUCK_X) for a in x), tuple(r6(a - PIVOT_H + WHEEL_R) for a in h), z, role=role, plan=1.2 + h[1] / 10, **kw)


def wheels(steps):
    """🛞 The two wheels of the hand truck outside its frame, steps (lateral from, to, radius) of the left one."""
    left = zrev("wheel-l", "truck", "tyre-rubber", 0.15, "truck", TRUCK_X, WHEEL_R, steps, plan=1.21)
    right = zrev("wheel-r", "truck", "tyre-rubber", 0.15, "truck", TRUCK_X, WHEEL_R, [(-b, -a, rad) for a, b, rad in reversed(steps)], plan=1.21, side=2.45)
    return [left, right]


def truck_50():
    """🛒 1:50 hand truck: two square tubes 30 x 30 mm with rubber grips bent back, three cross bars that carry the casing, toe plate 8 mm, axle and two wheels 216 mm with their hubs."""
    out = [tbox(f"truck-rail-{n}", "truck-steel", 0.4, (-0.345, -0.315), (-TOE_T, 1.15), z, role="member") for n, z in (("l", (0.155, 0.185)), ("r", (-0.185, -0.155)))]
    out += [tbox(f"truck-grip-{n}", "tyre-rubber", 0.15, (-0.47, -0.315), (1.15, 1.18), z) for n, z in (("l", (0.155, 0.185)), ("r", (-0.185, -0.155)))]
    out += [tbox(f"truck-bar-{k + 1}", "truck-steel", 0.4, (-0.315, -0.30), (h, h + 0.04), (-0.185, 0.185)) for k, h in enumerate((0.25, 0.62, 1.0))]
    out.append(tbox("truck-toe", "truck-steel", 0.35, (-0.315, 0.0), (-TOE_T, 0.0), (-0.185, 0.185)))
    out.append(zrev("truck-axle", "truck", "zinc-steel", 0.5, "truck", TRUCK_X, WHEEL_R, [(-0.205, 0.205, 0.012)], plan=1.2))
    return out + wheels([(0.205, 0.215, 0.03), (0.215, 0.265, WHEEL_R)])


def truck_100():
    """🛒 1:100 hand truck: tubes and grips as they are, two cross bars, the toe plate thickened upwards to 15 mm, wheels as plain discs."""
    out = [tbox(f"truck-rail-{n}", "truck-steel", 0.4, (-0.345, -0.315), (-TOE_T, 1.15), z, role="member") for n, z in (("l", (0.155, 0.185)), ("r", (-0.185, -0.155)))]
    out += [tbox(f"truck-grip-{n}", "tyre-rubber", 0.15, (-0.47, -0.315), (1.15, 1.18), z) for n, z in (("l", (0.155, 0.185)), ("r", (-0.185, -0.155)))]
    out += [tbox(f"truck-bar-{k + 1}", "truck-steel", 0.4, (-0.315, -0.30), (h, h + 0.05), (-0.185, 0.185)) for k, h in enumerate((0.25, 0.98))]
    out.append(tbox("truck-toe", "truck-steel", 0.35, (-0.315, 0.0), (-TOE_T, 0.007), (-0.185, 0.185)))
    out.append(zrev("truck-axle", "truck", "zinc-steel", 0.5, "truck", TRUCK_X, WHEEL_R, [(-0.21, 0.21, 0.015)], plan=1.2))
    return out + wheels([(0.21, 0.265, WHEEL_R)])


def truck_200():
    """🛒 1:200 hand truck: tubes widened to 40 mm that run up to the grips, one cross bar 80 mm high at the top, toe plate 30 mm, wheels against the tubes."""
    out = [tbox(f"truck-rail-{n}", "truck-steel", 0.4, (-0.345, -0.30), (-TOE_T, 1.18), z, role="member") for n, z in (("l", (0.165, 0.21)), ("r", (-0.21, -0.165)))]
    out += [tbox(f"truck-grip-{n}", "tyre-rubber", 0.15, (-0.47, -0.345), (1.14, 1.18), z) for n, z in (("l", (0.165, 0.21)), ("r", (-0.21, -0.165)))]
    out.append(tbox("truck-bar", "truck-steel", 0.4, (-0.34, -0.305), (0.95, 1.03), (-0.165, 0.165)))
    out.append(tbox("truck-toe", "truck-steel", 0.35, (-0.30, 0.0), (-TOE_T, 0.022), (-0.21, 0.21)))
    return out + wheels([(0.21, 0.265, WHEEL_R)])


def truck_500():
    """🛒 1:500 hand truck: one upright plate 75 mm thick between two wheel blocks 75 mm wide. The plate reaches 35 mm behind the axle, so its foot ends 4 mm above the floor: tilted 24 degrees on its wheels its rear edge then dips 1 mm instead of 5 mm."""
    return [tbox("truck-frame", "truck-steel", 0.4, (-0.375, -0.30), (-TOE_T / 2, 1.18), (-0.205, 0.205), role="member")] + wheels([(0.205, 0.28, WHEEL_R)])


def casing(hole, segments, side):
    """🛢️ The sheet casing with the round opening of the inspection flange cut through sheet and foam down to the tank wall."""
    return vrev("casing", "tank", "casing-sheet", 0.85, "casing", [(SK, 0), (SK, R), (CAS_TOP, R), (CAS_TOP, 0)], hole=(hole, segments, side))


def tank_mouth():
    """🕳️ What one sees through the open flange: the dark inside of the tank, a lining of the neck and a face 38 mm behind its rim. The solid views cast no shadow, a neck left open to the tank would show its lit far wall instead of a dark opening."""
    return xrev("tank-mouth", "flange", "tank-inside", 0.04, "flange", [(BORE_X, 0), (BORE_X, NECK_IN), (0.352, NECK_IN), (0.352, BORE_R), (0.322, BORE_R), (0.322, 0)], draw=())


def stubs(radius_stub, radius_cap):
    """🚰 The four capped connections in one line on the right side."""
    steps = [(-0.36, -0.335, radius_cap), (-0.335, -0.29, radius_stub)] if radius_cap != radius_stub else [(-0.36, -0.29, radius_stub)]
    return [zrev(f"stub-{name}", "tank", "zinc-steel", 0.5, "zone-4" if h < 0.45 else "zone-3" if h < 0.85 else "zone-2", 0.0, D + h, steps) for name, h in STUBS]


def parts_50():
    """🔩 1:50, smallest feature 7.5 mm: every board and block of the pallet, standing ring, casing, cover with the capped outlet, flange neck with rim, lid with its pivot bolt, dial, capped stubs, strap with ratchet, the stepped spent anode."""
    out = [box(f"deck-board-{k + 1}", "pallet", "pallet-pine", 0.6, "pallet", (-0.6, 0.6), (0.122, D), z) for k, z in enumerate(DECK_Z)]
    out += [box(f"cross-board-{k + 1}", "pallet", "pallet-pine", 0.55, "pallet", x, (0.1, 0.122), (-0.4, 0.4)) for k, x in enumerate(BLOCK_X)]
    out += [box(f"block-{i + 1}{j + 1}", "pallet", "pallet-pine", 0.5, "pallet", x, (0.022, 0.1), z, role="joint", dy=(0.022, 0.122)) for i, x in enumerate(BLOCK_X) for j, z in enumerate(BLOCK_Z)]
    out += [box(f"bottom-board-{k + 1}", "pallet", "pallet-pine", 0.55, "pallet", (-0.6, 0.6), (0.0, 0.022), z) for k, z in enumerate(BLOCK_Z)]
    out.append(vrev("standing-ring", "tank", "cover-plastic", 0.25, "zone-4", ring(0, SK, 0.215, 0.22), role="joint", sil=[(0, 0), (0, 0.22), (SK, 0.22), (SK, 0)]))
    out.append(casing(NECK_R, 64, 8))
    out.append(tank_mouth())
    out.append(vrev("top-cover", "tank", "cover-plastic", 0.3, "zone-1", [(CAS_TOP, 0), (CAS_TOP, R), (1.69, 0.295), (1.71, 0.275), (1.72, 0.24), (1.72, 0.017), (1.728, 0.017), (1.728, 0.024), (HEIGHT, 0.024), (HEIGHT, 0)], role="joint"))
    out.append(xrev("flange-neck", "flange", "flange-steel", 0.4, "flange", [(0.25, NECK_R), (0.345, NECK_R), (0.345, RIM_R), (0.36, RIM_R), (0.36, NECK_IN), (0.25, NECK_IN), (0.25, NECK_R)], sil=[(0.27, 0), (0.27, NECK_R), (0.345, NECK_R), (0.345, RIM_R), (0.36, RIM_R), (0.36, 0)]))
    out.append(xrev("flange-lid", "cover", "flange-steel", 0.45, "flange", [(0.36, 0), (0.36, RIM_R), (0.372, RIM_R), (0.372, 0)], cz=2 * BOLT_CIRCLE))
    out.append(xrev("lid-pivot-bolt", "cover", "zinc-steel", 0.6, "flange", [(0.372, 0), (0.372, 0.009), (0.38, 0.009), (0.38, 0)], cz=BOLT_CIRCLE))
    out.append(xrev("thermometer", "dial", "zinc-steel", 0.7, "zone-2", [(0.295, 0), (0.295, DIAL_R), (0.315, DIAL_R), (0.315, 0)]))
    out += stubs(0.017, 0.024)
    out += strap(50)
    out.append(zrev("anode", "anode", "magnesium", 0.65, "pallet", ANODE_X, D + ANODE_R, [(-0.20, -0.18, 0.02), (-0.18, -0.16, 0.014), (-0.16, 0.05, 0.012), (0.05, 0.18, 0.009), (0.18, 0.30, 0.004)], role="member"))
    return out + truck_50()


def parts_100():
    """🔩 1:100, smallest feature 15 mm: the pallet keeps its boards and blocks, the flange neck a plain tube, the lid 15 mm, stubs and caps one cylinder, the anode a head and one rod."""
    out = [box(f"deck-board-{k + 1}", "pallet", "pallet-pine", 0.6, "pallet", (-0.6, 0.6), (0.122, D), z, draw=("plan",), pen=0.1) for k, z in enumerate(DECK_Z)]
    out += [box(f"cross-board-{k + 1}", "pallet", "pallet-pine", 0.55, "pallet", x, (0.1, 0.122), (-0.4, 0.4), draw=("plan",), pen=0.1) for k, x in enumerate(BLOCK_X)]
    out += [box(f"block-{i + 1}{j + 1}", "pallet", "pallet-pine", 0.5, "pallet", x, (0.022, 0.1), z, role="joint") for i, x in enumerate(BLOCK_X) for j, z in enumerate(BLOCK_Z)]
    out += [box(f"bottom-board-{k + 1}", "pallet", "pallet-pine", 0.55, "pallet", (-0.6, 0.6), (0.0, 0.022), z) for k, z in enumerate(BLOCK_Z)]
    out.append(vrev("standing-ring", "tank", "cover-plastic", 0.25, "zone-4", [(0, 0), (0, 0.22), (SK, 0.22), (SK, 0)], role="joint"))
    out.append(casing(RIM_R, 48, 6))
    out.append(tank_mouth())
    out.append(vrev("top-cover", "tank", "cover-plastic", 0.3, "zone-1", [(CAS_TOP, 0), (CAS_TOP, R), (1.70, 0.285), (1.72, 0.24), (1.72, 0.022), (HEIGHT, 0.022), (HEIGHT, 0)], role="joint"))
    out.append(xrev("flange-neck", "flange", "flange-steel", 0.4, "flange", [(0.25, RIM_R), (0.36, RIM_R), (0.36, NECK_IN), (0.25, NECK_IN), (0.25, RIM_R)], sil=[(0.27, 0), (0.27, RIM_R), (0.36, RIM_R), (0.36, 0)]))
    out.append(xrev("flange-lid", "cover", "flange-steel", 0.45, "flange", [(0.36, 0), (0.36, RIM_R), (0.375, RIM_R), (0.375, 0)], cz=2 * BOLT_CIRCLE))
    out.append(xrev("thermometer", "dial", "zinc-steel", 0.7, "zone-2", [(0.295, 0), (0.295, DIAL_R), (0.315, DIAL_R), (0.315, 0)]))
    out += stubs(0.022, 0.022)
    out += strap(100)
    out.append(zrev("anode", "anode", "magnesium", 0.65, "pallet", ANODE_X, D + ANODE_R, [(-0.20, -0.17, 0.02), (-0.17, 0.30, 0.011)], role="member"))
    return out + truck_100()


def parts_200():
    """🔩 1:200, smallest feature 30 mm: the pallet is a slab on three runners, the standing ring a plinth, cover and outlet one dome, the lid 30 mm; strap, anode and dial are left out."""
    out = [box("deck", "pallet", "pallet-pine", 0.6, "pallet", (-0.6, 0.6), (0.1, D), (-0.4, 0.4), members=["strap-pull", "strap-hoop", "strap-leg-l", "strap-leg-r", "anode"])]
    out += [box(f"runner-{k + 1}", "pallet", "pallet-pine", 0.5, "pallet", (-0.6, 0.6), (0.0, 0.1), z) for k, z in enumerate(BLOCK_Z)]
    out.append(vrev("standing-ring", "tank", "cover-plastic", 0.25, "zone-4", [(0, 0), (0, 0.22), (SK, 0.22), (SK, 0)], role="joint"))
    out.append(casing(RIM_R, 40, 6))
    out.append(tank_mouth())
    out.append(vrev("top-cover", "tank", "cover-plastic", 0.3, "zone-1", [(CAS_TOP, 0), (CAS_TOP, R), (1.72, 0.25), (1.72, 0.025), (HEIGHT, 0.025), (HEIGHT, 0)], role="joint"))
    out.append(xrev("flange-neck", "flange", "flange-steel", 0.4, "flange", [(0.25, RIM_R), (0.36, RIM_R), (0.36, NECK_IN), (0.25, NECK_IN), (0.25, RIM_R)], sil=[(0.27, 0), (0.27, RIM_R), (0.36, RIM_R), (0.36, 0)]))
    out.append(xrev("flange-lid", "cover", "flange-steel", 0.45, "flange", [(0.36, 0), (0.36, RIM_R), (0.39, RIM_R), (0.39, 0)], cz=2 * BOLT_CIRCLE))
    out += stubs(0.023, 0.023)
    return out + truck_200()


def parts_500():
    """🔩 1:500, smallest feature 75 mm: one pallet block, one cylinder with a chamfered head, the flange as a 75 mm stub."""
    out = [box("deck", "pallet", "pallet-pine", 0.55, "pallet", (-0.6, 0.6), (0.0, D), (-0.4, 0.4), members=["strap-pull", "strap-hoop", "strap-leg-l", "strap-leg-r", "anode"])]
    out.append(vrev("casing", "tank", "casing-sheet", 0.85, "casing", [(0, 0), (0, R), (1.69, R), (HEIGHT, 0.24), (HEIGHT, 0)], members=["dial"]))
    out.append(xrev("flange-neck", "flange", "flange-steel", 0.4, "flange", [(0.285, 0), (0.285, RIM_R), (0.36, RIM_R), (0.36, 0)], members=["cover"], role="member"))
    return out + truck_500()


PARTS = {50: parts_50(), 100: parts_100(), 200: parts_200(), 500: parts_500()}
DRAWN_ONLY = {50: [], 100: [box("deck", "pallet", "pallet-pine", 0.6, "pallet", (-0.6, 0.6), (0.1, D), (-0.4, 0.4), draw=("elevation", "front"))], 200: [], 500: []}
ZONE_PROFILES = {s: {zid: [(h0, 0), (h0, R), (h1, R), (h1, 0)] for zid, h0, h1 in ZONES} for s in (50, 100, 200)}
ZONE_PROFILES[500] = {"zone-4": [(0, 0), (0, R), (0.45, R), (0.45, 0)], "zone-3": ZONE_PROFILES[50]["zone-3"], "zone-2": ZONE_PROFILES[50]["zone-2"], "zone-1": [(1.25, 0), (1.25, R), (1.69, R), (HEIGHT, 0.24), (HEIGHT, 0)]}


def extent(p):
    """📏 The rest box of a part in world coordinates: (x0, x1), (y0, y1), (z0, z1)."""
    ox, oy, oz, deg = BW[p["bone"]]
    k = p["kind"]
    if k == "box":
        return p["x"], p["y"], p["z"]
    if k == "lbox":
        c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
        pts = [(ox + c * u - s * v, oy + s * u + c * v) for u in p["u"] for v in p["v"]]
        return (min(a for a, _ in pts), max(a for a, _ in pts)), (min(b for _, b in pts), max(b for _, b in pts)), (oz + p["w"][0], oz + p["w"][1])
    if k == "vrev":
        rad = max(r for _, r in p["profile"])
        hs = [h for h, _ in p["profile"]]
        return (ox - rad, ox + rad), (D + min(hs), D + max(hs)), (oz - rad, oz + rad)
    if k == "xrev":
        rad = max(r for _, r in p["profile"])
        xs = [x for x, _ in p["profile"]]
        cz = p.get("cz", 0.0)
        return (min(xs), max(xs)), (oy - rad, oy + rad), (cz - rad, cz + rad)
    rad = max(r for _, _, r in p["steps"])
    return (p["cx"] - rad, p["cx"] + rad), (p["cy"] - rad, p["cy"] + rad), (min(a for a, _, _ in p["steps"]), max(b for _, b, _ in p["steps"]))


def cut_casing(hole, segments, side):
    """✂️ The casing in the frame of the tank bone as one closed mesh: a cylinder of as many segments as the turned parts of the scale have, whose front patch leads over to the round opening, the opening running back to the tank wall."""
    vertices, index, triangles = [], {}, []

    def at(h, x, z):
        key = (r6(h), r6(-x), r6(z))
        if key not in index:
            index[key] = len(vertices)
            vertices.append(list(key))
        return index[key]

    def face(*corners):
        for k in range(1, len(corners) - 1):
            triangles.append([corners[0], corners[k + 1], corners[k]])

    half_deg, half_h, count = 180.0 * side / segments, 0.13, 4 * side
    around = [-half_deg + 360 * k / segments for k in range(segments)]
    heights = [SK] + [FLANGE_H - half_h + 2 * half_h * k / side for k in range(side + 1)] + [CAS_TOP]

    def wall(deg, h):
        return at(h, R * math.cos(math.radians(deg)), R * math.sin(math.radians(deg)))

    for i, deg in enumerate(around):
        after = around[(i + 1) % len(around)]
        for j in range(len(heights) - 1):
            if i < side and 1 <= j <= side:
                continue
            face(wall(deg, heights[j]), wall(after, heights[j]), wall(after, heights[j + 1]), wall(deg, heights[j + 1]))
        face(at(SK, 0, 0), wall(after, SK), wall(deg, SK))
        face(at(CAS_TOP, 0, 0), wall(deg, CAS_TOP), wall(after, CAS_TOP))
    frame = [(1, -1 + 2 * k / side) for k in range(side)] + [(1 - 2 * k / side, 1) for k in range(side)] + [(-1, 1 - 2 * k / side) for k in range(side)] + [(-1 + 2 * k / side, -1) for k in range(side)]
    outer = [wall(half_deg * a, FLANGE_H + half_h * b) for a, b in frame]
    turns = [math.radians(-45 + 360 * k / count) for k in range(count)]
    rim = [(hole * math.cos(a), FLANGE_H + hole * math.sin(a)) for a in turns]
    edge = [at(h, math.sqrt(R * R - z * z), z) for z, h in rim]
    back = [at(h, BORE_X, z) for z, h in rim]
    for k in range(count):
        n = (k + 1) % count
        face(outer[k], outer[n], edge[n], edge[k])
        face(edge[k], edge[n], back[n], back[k])
        face(at(FLANGE_H, BORE_X, 0), back[k], back[n])
    return vertices, triangles


def body_solid(p):
    """🧊 The body solid of one part in the rest frame of its bone."""
    ox, oy, oz, deg = BW[p["bone"]]
    s = {"id": p["id"], "bone": p["bone"], "material": p["material"], "role": "body", "tone": p["tone"]}
    k = p["kind"]
    if k == "box":
        (x0, x1), (y0, y1), (z0, z1) = p["x"], p["y"], p["z"]
        cu, cv = loc(p["bone"], (x0 + x1) / 2, (y0 + y1) / 2)
        size = [x1 - x0, y1 - y0] if deg == 0 else [y1 - y0, x1 - x0]
        s.update(kind="box", size=[r6(size[0]), r6(size[1]), r6(z1 - z0)], transform={"translation": [cu, cv, r6((z0 + z1) / 2 - oz)]})
    elif k == "lbox":
        s.update(kind="box", size=[r6(p[a][1] - p[a][0]) for a in "uvw"], transform={"translation": [r6((p[a][0] + p[a][1]) / 2) for a in "uvw"]})
    elif p.get("hole"):
        vertices, triangles = cut_casing(*p["hole"])
        s.update(kind="polyhedron", vertices=vertices, triangles=triangles)
    elif k == "vrev":
        s.update(kind="revolve", profile=[[r6(D + h - oy), r6(r)] for h, r in p["profile"]], axis=[1, 0, 0], origin=[0, 0, 0])
    elif k == "xrev":
        s.update(kind="revolve", profile=[[r6(x - ox), r6(r)] for x, r in p["profile"]], axis=[1, 0, 0], origin=[0, 0, r6(p.get("cz", 0.0) - oz)])
    else:
        cu, cv = loc(p["bone"], p["cx"], p["cy"])
        profile = [[r6(p["steps"][0][0] - oz), 0]]
        for z0, z1, r in p["steps"]:
            profile += [[r6(z0 - oz), r], [r6(z1 - oz), r]]
        profile.append([r6(p["steps"][-1][1] - oz), 0])
        s.update(kind="revolve", profile=profile, axis=[0, 0, 1], origin=[cu, cv, 0])
    if p.get("slender"):
        s["slender"] = True
    return s


def zone_solids(scale, zid):
    """🌡️ One quarter of the casing as the thermal solids of its zone: nested shells of its layers at 1:50, jacket and tank at 1:100, one body at the coarser scales."""
    pts = ZONE_PROFILES[scale][zid]
    h0, h1 = pts[0][0], pts[-1][0]
    base = {"bone": "tank", "material": "casing-sheet", "role": "body", "tone": 0.85, "kind": "revolve", "axis": [1, 0, 0], "origin": [0, 0, 0], "region": zid}
    core = {**base, "id": f"th-{zid}-tank", "material": "enamelled-steel", "profile": [[h0, 0], [h0, 0.25], [h1, 0.25], [h1, 0]], "layer": "tank-wall"}
    if scale == 50:
        return [core, {**base, "id": f"th-{zid}-foam", "material": "pu-foam", "profile": [list(q) for q in ring(h0, h1, 0.25, 0.2994)], "layer": "foam-jacket"}, {**base, "id": f"th-{zid}", "profile": [list(q) for q in ring(h0, h1, 0.2994, R)], "layer": "casing-skin"}]
    if scale == 100:
        return [core, {**base, "id": f"th-{zid}-foam", "material": "pu-foam", "profile": [list(q) for q in ring(h0, h1, 0.25, 0.299)], "layer": "foam-jacket"}, {**base, "id": f"th-{zid}", "profile": [list(q) for q in ring(h0, h1, 0.299, R)], "layer": "casing-skin"}]
    return [{**base, "id": f"th-{zid}", "profile": [[r6(h), r6(r)] for h, r in pts]}]


def thermal_solids(scale):
    """🌡️ The thermal list of one scale: the casing is cut into its four zones, every other part reuses its body solid."""
    out = [s for zid, _, _ in ZONES for s in zone_solids(scale, zid)]
    return out + [{"id": f"th-{p['id']}", "of": p["id"], "region": p["region"], **({"layer": "casing-skin"} if scale <= 100 and p["region"].startswith("zone") else {})} for p in PARTS[scale] if p["id"] not in ("casing", "tank-mouth")]


def structure_solids(scale):
    """🏗️ The structure list of one scale: every part as member or joint of its bone."""
    out = []
    for p in PARTS[scale]:
        s = {"id": f"st-{p['id']}", "of": p["id"], "member": p["bone"], "part": p["part"]}
        if p.get("members"):
            s["members"] = p["members"]
        out.append(s)
    return out


def shape(id_, bone, role, z, filled, tone, geom, region, material=None, pen=None, solid=None):
    """✏️ One 2D shape."""
    s = {"id": id_, "bone": bone, "role": role, "z": r6(z), "filled": filled, "tone": tone, "region": region}
    if material:
        s["material"] = material
    s.update(geom)
    if pen is not None:
        s["penMm"] = pen
    if solid:
        s["solid"] = solid
    return s


def rect(x, y, w, h):
    """▭ A rect geometry."""
    return {"kind": "rect", "x": r6(x), "y": r6(y), "w": r6(w), "h": r6(h)}


def poly(points, closed=False):
    """〰️ A polyline geometry."""
    return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in points], "closed": closed}


def disc(cx, cy, rad, n=20):
    """⚪ A circle as a closed polygon."""
    return poly([(cx + rad * math.cos(2 * math.pi * k / n), cy + rad * math.sin(2 * math.pi * k / n)) for k in range(n)], True)


def region_of(p):
    """🎨 The thermal region a drawn part is painted with."""
    return "zone-2" if p["region"] == "casing" else p["region"]


def local_rect(p):
    """📐 The side-elevation rectangle of a box part in the frame of its bone."""
    if p["kind"] == "lbox":
        return rect(p["u"][0], p["v"][0], p["u"][1] - p["u"][0], p["v"][1] - p["v"][0])
    corners = [loc(p["bone"], x, y) for x in p["x"] for y in p.get("dy", p["y"])]
    us, vs = [c[0] for c in corners], [c[1] for c in corners]
    return rect(min(us), min(vs), max(us) - min(us), max(vs) - min(vs))


def half(p, key="sil"):
    """🌓 The half profile (along the axis, radius) of a turned part in the frame of its bone, closed on the axis."""
    ox, oy, _, _ = BW[p["bone"]]
    return [(D + a - oy if p["kind"] == "vrev" else a - ox, r) for a, r in p[key]]


def revolved(p):
    """🌀 The solid placement of a turned part about the axis of its bone."""
    return {"kind": "revolved", "axisBone": p["bone"], "axis": "u", "axisX": 0, "axisZ": r6(p.get("cz", 0.0) - BW[p["bone"]][2]) if p["kind"] == "xrev" else 0, "mirror": True}


def drawn(p, view):
    """🖊️ The filled shapes of one part in one view: side elevation in the frame of its bone, front and plan as solid placements of the same profile."""
    (x0, x1), (y0, y1), (z0, z1) = extent(p)
    order = {"elevation": p.get("side", 2 - z0), "front": 1 + x1, "plan": p.get("plan", 1 + y1)}[view]
    common = (p["bone"], "body", order, True, p["tone"])
    k = p["kind"]
    if p.get("slender") or p.get("posed"):
        return [shape(p["id"], *common, {"kind": "body", "of": [p["id"]]}, region_of(p), p["material"])]
    if k in ("box", "lbox"):
        solid = None if view == "elevation" else {"kind": "extruded", "sweep": "w", "z0": r6(z0), "z1": r6(z1)}
        return [shape(p["id"], *common, local_rect(p), region_of(p), p["material"], pen=p.get("pen"), solid=solid)]
    if k in ("vrev", "xrev"):
        pts = half(p)
        if view == "elevation":
            return [shape(p["id"], *common, poly(pts + [(a, -r) for a, r in reversed(pts)], True), region_of(p), p["material"])]
        return [shape(p["id"], *common, poly(pts, True), region_of(p), p["material"], solid=revolved(p))]
    out = []
    cu, cv = loc(p["bone"], p["cx"], p["cy"])
    for n, (a, b, r) in enumerate(p["steps"]):
        sid = p["id"] if n == 0 else f"{p['id']}-{n + 1}"
        if view == "elevation":
            out.append(shape(sid, p["bone"], "body", (p["side"] - 0.0001 * n) if "side" in p else 2 - a, True, p["tone"], disc(cu, cv, r), region_of(p), p["material"]))
        else:
            out.append(shape(sid, p["bone"], "body", order - 0.0001 * n, True, p["tone"], disc(cu, cv, r, 32 if r > 0.05 else 16), region_of(p), p["material"], solid={"kind": "extruded", "sweep": "w", "z0": r6(a), "z1": r6(b)}))
    return out


def zone_bands(scale, view):
    """🌈 The casing drawn as its four thermal zones with a hairline between them, under one casing outline."""
    out = []
    for n, (zid, _, _) in enumerate(ZONES):
        pts = ZONE_PROFILES[scale][zid]
        if view == "elevation":
            out.append(shape(f"casing-{zid}", "tank", "body", 2.3, True, 0.85, poly(pts + [(a, -r) for a, r in reversed(pts)], True), zid, "casing-sheet", pen=0.1))
        else:
            out.append(shape(f"casing-{zid}", "tank", "body", (1.3 if view == "front" else 1 + D + pts[-1][0]) + 0.0001 * n, True, 0.85, poly(pts, True), zid, "casing-sheet", pen=0.1, solid={"kind": "revolved", "axisBone": "tank", "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}))
    return out


def parts_drawn(scale, view):
    """🗂️ Every part of a scale in one view, the casing as zone bands."""
    out = []
    for p in PARTS[scale] + DRAWN_ONLY[scale]:
        if view not in p.get("draw", (view,)):
            continue
        if p["id"] == "casing":
            out += zone_bands(scale, view)
            pts = half(p)
            if view == "elevation":
                out.append(shape("casing", "tank", "body", 2.31, False, 0.85, poly(pts + [(a, -r) for a, r in reversed(pts)], True), "zone-2", "casing-sheet"))
            else:
                out.append(shape("casing", "tank", "body", (1.31 if view == "front" else 1 + D + pts[-1][0] + 0.001), False, 0.85, poly(pts, True), "zone-2", "casing-sheet", solid=revolved(p)))
        else:
            out += drawn(p, view)
    return out


def tl(x, h):
    """🧭 A point of the cylinder (ahead of the axis, above the deck) in the frame of the tank bone."""
    return (h, -x)


def line(id_, bone, role, z, tone, points, region, closed=False):
    """🖋️ An unfilled stroke."""
    return shape(id_, bone, role, z, False, tone, poly(points, closed), region)


def bore(scale):
    """🕳️ The open bore of the inspection flange in the front view: a dark disc at the face of the neck."""
    return shape("flange-bore", "flange", "detail", 1.3605, True, 0.12, poly([(0.088, 0), (0.088, BORE_R), (0.09, BORE_R), (0.09, 0)], True), "flange", "flange-steel", solid={"kind": "revolved", "axisBone": "flange", "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True})


def elevation_50():
    """📐 1:50 side elevation from the right: the connection line with its four caps faces the viewer, flange neck and dial stand in profile at the front, the near strap leg rises from the rear pallet edge."""
    out = parts_drawn(50, "elevation")
    out.append(line("casing-seam", "tank", "detail", 2.4, 0.4, [tl(-0.14, SK), tl(-0.14, CAS_TOP)], "zone-2"))
    out.append(line("casing-hem-bottom", "tank", "detail", 2.4, 0.4, [tl(-R, 0.075), tl(R, 0.075)], "zone-4"))
    out.append(line("casing-hem-top", "tank", "detail", 2.4, 0.4, [tl(-R, 1.635), tl(R, 1.635)], "zone-1"))
    out.append(shape("type-plate", "tank", "detail", 2.4, True, 0.7, poly([tl(0.07, 1.28), tl(0.21, 1.28), tl(0.21, 1.40), tl(0.07, 1.40)], True), "zone-1"))
    for k, h in enumerate((1.375, 1.35, 1.325, 1.30)):
        out.append(line(f"type-plate-line-{k + 1}", "tank", "texture", 2.41, 0.35, [tl(0.085, h), tl(0.195 - 0.03 * (k % 2), h)], "zone-1"))
    out.append(shape("sensor-pocket", "tank", "detail", 2.4, True, 0.3, disc(0.55, 0.0, 0.009, 12), "zone-3"))
    for name, h in STUBS:
        out.append(line(f"lime-run-{name}", "tank", "texture", 2.42, 0.5, [tl(0.006, h - 0.026), tl(0.012, h - 0.05), tl(0.004, h - 0.075), tl(0.01, h - 0.105)], "zone-3"))
        out.append(line(f"lime-crust-{name}", "tank", "texture", 2.42, 0.5, [tl(-0.03, h - 0.012), tl(-0.022, h - 0.027), tl(0.0, h - 0.034), tl(0.022, h - 0.027), tl(0.03, h - 0.012)], "zone-3"))
    for k, (a, b) in enumerate(((tl(-0.23, 0.96), tl(-0.17, 1.08)), (tl(0.14, 0.50), tl(0.21, 0.63)), (tl(-0.06, 1.46), tl(0.04, 1.51)), (tl(0.1, 0.2), tl(0.2, 0.24)))):
        out.append(line(f"scratch-{k + 1}", "tank", "texture", 2.42, 0.55, [a, b], "zone-2"))
    out.append(line("strap-rub", "tank", "texture", 2.42, 0.6, [tl(-0.28, 0.885), tl(-0.1, 0.89), tl(0.1, 0.884), tl(0.28, 0.889)], "zone-2"))
    out.append(line("hoop-stitch", "strap-hoop", "texture", 2.75, 0.6, [(HOOP_H + 0.025, -0.3), (HOOP_H + 0.025, 0.3)], "pallet"))
    for k, x in enumerate((0.03, 0.6, 1.1)):
        out.append(line(f"block-grain-{k + 1}", "pallet", "texture", 2.45, 0.3, [(x, 0.03), (x + 0.02, 0.05), (x + 0.012, 0.075), (x + 0.03, 0.095)], "pallet"))
    out.append(line("deck-wear", "pallet", "texture", 2.45, 0.3, [(0.2, 0.133), (0.42, 0.131), (0.75, 0.134), (1.0, 0.132)], "pallet"))
    return out


def front_50():
    """🎯 1:50 front elevation: the open flange with its dark bore and seven empty bolt holes, the lid swung to the right on the eighth bolt, the dial, lime below the flange, the connection line in profile on the left, the anode lying across the deck."""
    out = parts_drawn(50, "front")
    fy = D + FLANGE_H
    out.append(bore(50))
    for k in range(1, 8):
        a = 2 * math.pi * k / 8
        out.append(shape(f"flange-hole-{k}", "flange", "detail", 1.361, True, 0.15, disc(BOLT_CIRCLE * math.cos(a), fy + BOLT_CIRCLE * math.sin(a), 0.006, 8), "flange"))
        out.append(shape(f"lid-hole-{k}", "cover", "detail", 1.373, True, 0.15, disc(2 * BOLT_CIRCLE - BOLT_CIRCLE * math.cos(a), fy + BOLT_CIRCLE * math.sin(a), 0.006, 8), "flange"))
    out.append(line("bore-lime-crust", "flange", "texture", 1.362, 0.8, [(-0.045, fy - 0.03), (-0.03, fy - 0.04), (-0.01, fy - 0.046), (0.012, fy - 0.047), (0.032, fy - 0.04), (0.046, fy - 0.028)], "flange"))
    out.append(line("bore-lime-crust-2", "flange", "texture", 1.362, 0.8, [(-0.03, fy - 0.022), (-0.012, fy - 0.03), (0.01, fy - 0.031), (0.028, fy - 0.024)], "flange"))
    out.append(line("lime-run-flange-1", "tank", "texture", 1.32, 0.5, [(-0.02, fy - 0.092), (-0.012, fy - 0.13), (-0.022, fy - 0.17), (-0.014, fy - 0.215)], "zone-4"))
    out.append(line("lime-run-flange-2", "tank", "texture", 1.32, 0.5, [(0.03, fy - 0.09), (0.036, fy - 0.12), (0.028, fy - 0.15)], "zone-4"))
    dy = D + DIAL_H
    out.append(line("dial-face", "dial", "detail", 1.32, 0.3, [(0.031 * math.cos(2 * math.pi * k / 16), dy + 0.031 * math.sin(2 * math.pi * k / 16)) for k in range(16)], "zone-2", True))
    out.append(line("dial-needle", "dial", "detail", 1.321, 0.2, [(0.0, dy), (-0.022, dy - 0.016)], "zone-2"))
    for k in range(5):
        a = math.radians(210 - 60 * k)
        out.append(line(f"dial-tick-{k + 1}", "dial", "texture", 1.321, 0.3, [(0.025 * math.cos(a), dy + 0.025 * math.sin(a)), (0.031 * math.cos(a), dy + 0.031 * math.sin(a))], "zone-2"))
    out.append(line("casing-hem-bottom", "tank", "detail", 1.32, 0.4, [(-R, D + 0.075), (R, D + 0.075)], "zone-4"))
    out.append(line("casing-hem-top", "tank", "detail", 1.32, 0.4, [(-R, D + 1.635), (R, D + 1.635)], "zone-1"))
    out.append(line("cover-rim", "tank", "detail", 1.32, 0.5, [(-0.285, D + 1.70), (0.285, D + 1.70)], "zone-1"))
    for k, (a, b) in enumerate((((-0.2, D + 0.62), (-0.13, D + 0.74)), ((0.12, D + 1.42), (0.2, D + 1.47)), ((0.17, D + 0.55), (0.22, D + 0.7)))):
        out.append(line(f"scratch-{k + 1}", "tank", "texture", 1.32, 0.55, [a, b], "zone-2"))
    out.append(line("strap-rub", "tank", "texture", 1.32, 0.6, [(-0.28, D + 0.886), (-0.1, D + 0.89), (0.12, D + 0.885), (0.28, D + 0.889)], "zone-2"))
    for k, z in enumerate((-0.33, 0.0, 0.35)):
        out.append(line(f"block-rings-{k + 1}", "pallet", "texture", 1.62, 0.3, [(z - 0.03, 0.04), (z - 0.01, 0.06), (z + 0.012, 0.064), (z + 0.03, 0.045)], "pallet"))
    for k, z in enumerate((-0.1, -0.03, 0.02, 0.09, 0.14)):
        out.append(line(f"anode-pit-{k + 1}", "anode", "texture", 1.5, 0.3, [(z, D + ANODE_R + 0.008), (z + 0.012, D + ANODE_R - 0.006)], "pallet"))
    return out


def cover_flat():
    """⭕ The edge of the flat top of the cover in plan, turned with the cylinder."""
    return shape("cover-flat", "tank", "detail", 3.0, False, 0.5, poly([(1.719, 0), (1.719, 0.24), (1.72, 0.24), (1.72, 0)], True), "zone-1", solid={"kind": "revolved", "axisBone": "tank", "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True})


def plan_50():
    """🗺️ 1:50 plan: five deck boards with the cross boards in the gaps, the cover with its flat top and the capped outlet, the strap hoop as a rim, both strap legs, flange and lid ahead, the stubs to the right, the anode across the front of the deck."""
    out = parts_drawn(50, "plan")
    out.append(cover_flat())
    for k, (v0, v1, z0, z1) in enumerate(((0.06, 0.22, 0.0, 0.001), (-0.22, -0.06, 0.0, 0.001), (0.0, 0.001, 0.06, 0.22), (0.0, 0.001, -0.22, -0.06))):
        out.append(shape(f"cover-rib-{k + 1}", "tank", "texture", 3.0, False, 0.5, rect(1.719, v0, 0.001, v1 - v0), "zone-1", solid={"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}))
    out.append(shape("outlet-cap-flats", "tank", "texture", 3.0, False, 0.3, rect(HEIGHT - 0.001, -0.012, 0.001, 0.024), "zone-1", solid={"kind": "extruded", "sweep": "w", "z0": -0.012, "z1": 0.012}))
    for k, (z0, z1) in enumerate(DECK_Z):
        zm = (z0 + z1) / 2
        out.append(line(f"deck-grain-{k + 1}", "pallet", "texture", 1.15, 0.3, [(-0.58, zm - 0.02), (-0.45 + 0.02 * k, zm + 0.01), (-0.36, zm - 0.005)], "pallet"))
        out.append(line(f"deck-nails-{k + 1}", "pallet", "texture", 1.15, 0.3, [(0.52, zm - 0.02), (0.535, zm - 0.02)], "pallet"))
    return out


def elevation_100():
    """📐 1:100 side elevation: parts, the casing seam, the type plate and one lime run below each cap."""
    out = parts_drawn(100, "elevation")
    out.append(line("casing-seam", "tank", "detail", 2.4, 0.4, [tl(-0.14, SK), tl(-0.14, CAS_TOP)], "zone-2"))
    out.append(shape("type-plate", "tank", "detail", 2.4, True, 0.7, poly([tl(0.07, 1.28), tl(0.21, 1.28), tl(0.21, 1.40), tl(0.07, 1.40)], True), "zone-1"))
    for name, h in STUBS:
        out.append(line(f"lime-run-{name}", "tank", "texture", 2.42, 0.5, [tl(0.006, h - 0.026), tl(0.01, h - 0.1)], "zone-3"))
    return out


def front_100():
    """🎯 1:100 front elevation: the dark bore, the lid beside it, the dial face, the lime run below the flange."""
    out = parts_drawn(100, "front")
    fy = D + FLANGE_H
    out.append(bore(100))
    out.append(line("lime-run-flange-1", "tank", "texture", 1.32, 0.5, [(-0.02, fy - 0.092), (-0.014, fy - 0.215)], "zone-4"))
    out.append(line("dial-needle", "dial", "detail", 1.321, 0.2, [(0.0, D + DIAL_H), (-0.024, D + DIAL_H - 0.018)], "zone-2"))
    out.append(line("cover-rim", "tank", "detail", 1.32, 0.5, [(-0.285, D + 1.70), (0.285, D + 1.70)], "zone-1"))
    return out


def plan_100():
    """🗺️ 1:100 plan: parts and the flat of the cover."""
    out = parts_drawn(100, "plan")
    out.append(cover_flat())
    return out


def elevation_200():
    """📐 1:200 side elevation: cylinder on the pallet slab with its runners, the four stubs as dots, the flange in profile, the strap."""
    return parts_drawn(200, "elevation")


def front_200():
    """🎯 1:200 front elevation: the flange ring with its dark bore and the lid beside it."""
    return parts_drawn(200, "front") + [bore(200)]


def plan_200():
    """🗺️ 1:200 plan: circle on the pallet with flange, lid, stubs, strap and anode."""
    return parts_drawn(200, "plan")


def elevation_500():
    """📐 1:500 side elevation: pallet block, cylinder with chamfered head, flange stub."""
    return parts_drawn(500, "elevation")


def front_500():
    """🎯 1:500 front elevation: the cylinder on the pallet with the flange disc."""
    return parts_drawn(500, "front")


def plan_500():
    """🗺️ 1:500 plan: circle with flange stub on the pallet rectangle."""
    return parts_drawn(500, "plan")


VIEWS = {50: (elevation_50, front_50, plan_50), 100: (elevation_100, front_100, plan_100), 200: (elevation_200, front_200, plan_200), 500: (elevation_500, front_500, plan_500)}
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

DECISIONS = {
    50: {
        "silhouette": t("Side elevation from the right, 34 x 38 mm on paper: the cylinder 0.60 x 1.75 m on its standing ring on a Euro pallet, the domed cover with the capped outlet, the four capped connections facing the viewer, flange neck, swung lid and dial in profile at the front, the strap hoop at 0.90 m with one leg to each pallet end, the hand truck standing behind the pallet. Front view: the open flange with its dark bore, the lid beside it, the dial, the connections in profile on the left, the anode across the deck. Plan: circle on five deck boards.", "Seitenansicht von rechts, 34 x 38 mm auf Papier: der Speicher 0,60 x 1,75 m auf seinem Standring auf einer Europalette, die gewölbte Abdeckung mit dem verkappten Abgang, die vier verkappten Anschlüsse zum Betrachter, Flanschhals, weggeschwenkter Deckel und Thermometer vorn im Profil, der Gurtring auf 0,90 m mit je einem Strang zu den Palettenenden, die Sackkarre hinter der Palette. Vorderansicht: der offene Flansch mit dunkler Öffnung, der Deckel daneben, das Thermometer, die Anschlüsse links im Profil, die Anode quer auf dem Deck. Grundriss: Kreis auf fünf Deckbrettern."),
        "retained": t("Casing seam and hems, type plate, sensor pocket, seven empty bolt holes in flange and lid, lime crust in the bore and lime runs below flange and caps, scratches and the rub mark of the strap on the casing, dial face with needle and ticks, ratchet with lever, pits of the spent anode, grain and nails of the pallet.", "Mantelfalz und Mantelsäume, Typenschild, Fühlerhülse, sieben leere Schraubenlöcher in Flansch und Deckel, Kalkkruste in der Öffnung und Kalkläufer unter Flansch und Kappen, Kratzer und die Scheuerspur des Gurts auf dem Mantel, Zifferblatt mit Zeiger und Teilstrichen, Ratsche mit Hebel, Lochfraß der verbrauchten Anode, Maserung und Nägel der Palette."),
        "merged": t("The casing is drawn as four zone cells with a hairline between them under one outline; the pallet blocks are drawn up to the deck boards behind the cross boards, so that no 22 mm slit stands between two outlines; the spent anode is five turned steps from the hexagon head to the bare core wire.", "Der Mantel ist als vier Zonenzellen mit Haarlinie dazwischen unter einer Kontur gezeichnet; die Palettenklötze sind hinter den Querbrettern bis zu den Deckbrettern gezeichnet, damit kein 22-mm-Schlitz zwischen zwei Konturen steht; die verbrauchte Anode besteht aus fünf gedrehten Stufen vom Sechskantkopf bis zum blanken Kerndraht."),
        "omitted": t("The seven removed flange bolts, threads, the foam and the tank inside the casing (hidden), the printing of type plate and dial.", "Die sieben entfernten Flanschschrauben, Gewinde, Schaum und Behälter im Mantel (verdeckt), die Beschriftung von Typenschild und Zifferblatt."),
        "thinElements": t("The strap keeps its true 50 x 3 mm as a slender band (hoop 1.9 m round, legs 1.08 m); the core wire of the anode is 8 mm, the pivot bolt head 18 x 8 mm, the lid 12 mm: none below the 7.5 mm feature except the declared strap.", "Der Gurt behält als schlankes Band seine wahren 50 x 3 mm (Ring 1,9 m Umfang, Stränge 1,08 m); der Kerndraht der Anode hat 8 mm, der Kopf der Drehschraube 18 x 8 mm, der Deckel 12 mm: nichts unter der kleinsten Einzelheit von 7,5 mm außer dem erklärten Gurt."),
        "hatching": t("No hatch: a view; tone separates the light casing, dark plastic cover and ring, grey flange steel, bright caps, dark webbing and grey pine.", "Keine Schraffur: eine Ansicht; der Ton trennt hellen Mantel, dunkle Kunststoffabdeckung und Standring, grauen Flanschstahl, helle Kappen, dunkles Gurtband und graues Kiefernholz."),
        "styles": t("Outline 0.35 mm, seam, hems, type plate, bore and dial 0.18 mm, zone hairlines and traces of use 0.1 mm.", "Kontur 0,35 mm, Falz, Säume, Typenschild, Öffnung und Zifferblatt 0,18 mm, Zonenhaarlinien und Gebrauchsspuren 0,1 mm."),
        "overlays": t("The four quarters of the casing are cells of the four zone regions (standing ring and lower connections with the bottom zone, cover with the top zone, dial with the second), flange neck and lid are the flange region, pallet, strap and anode the pallet region, the hand truck its own region.", "Die vier Viertel des Mantels sind Zellen der vier Zonenregionen (Standring und untere Anschlüsse bei der untersten Zone, Abdeckung bei der obersten, Thermometer bei der zweiten), Flanschhals und Deckel sind die Flanschregion, Palette, Gurt und Anode die Palettenregion, die Sackkarre eine eigene Region."),
    },
    100: {
        "silhouette": t("The same cylinder at 17 x 19 mm: pallet with deck boards, cross boards, blocks and bottom boards, standing ring, casing, cover with outlet, flange tube with the lid beside it, dial, four connections, strap with ratchet, anode, hand truck with grips, toe plate and wheels.", "Derselbe Speicher mit 17 x 19 mm: Palette mit Deckbrettern, Querbrettern, Klötzen und Bodenbrettern, Standring, Mantel, Abdeckung mit Abgang, Flanschrohr mit dem Deckel daneben, Thermometer, vier Anschlüsse, Gurt mit Ratsche, Anode, Sackkarre mit Griffen, Schaufel und Rädern."),
        "retained": t("Casing seam, type plate, one lime run below each cap and below the flange, the dark bore, the dial needle, the flat of the cover.", "Mantelfalz, Typenschild, je ein Kalkläufer unter jeder Kappe und unter dem Flansch, die dunkle Öffnung, der Thermometerzeiger, die Abflachung der Abdeckung."),
        "merged": t("In the drawing deck and cross boards are one slab of 44 mm in both elevations (a 22 mm board between two outlines does not print up to 1:150); the plan keeps the five deck boards with a 0.1 mm outline so that their 41 mm gaps stay open; flange neck and rim are one tube of 180 mm; stub and cap of each connection are one cylinder of 44 mm; the anode is a head and one rod.", "In der Zeichnung sind Deck- und Querbretter in beiden Ansichten eine Platte von 44 mm (ein 22-mm-Brett zwischen zwei Konturen druckt bis 1:150 nicht); der Grundriss behält die fünf Deckbretter mit 0,1 mm Kontur, damit ihre Fugen von 41 mm offen bleiben; Flanschhals und Flanschrand sind ein Rohr von 180 mm; Stutzen und Kappe jedes Anschlusses sind ein Zylinder von 44 mm; die Anode ist ein Kopf und ein Stab."),
        "omitted": t("Bolt holes, pivot bolt, hems, sensor pocket, scratches, rub mark, dial ticks, grain.", "Schraubenlöcher, Drehschraube, Säume, Fühlerhülse, Kratzer, Scheuerspur, Teilstriche, Maserung."),
        "thinElements": t("The lid is thickened from 12 to 15 mm, the toe plate of the hand truck from 8 to 15 mm; the strap keeps its true 50 x 3 mm as a slender band; the standing ring (5 mm wall) is a solid plinth.", "Der Deckel ist von 12 auf 15 mm verdickt, die Schaufel der Sackkarre von 8 auf 15 mm; der Gurt behält als schlankes Band seine wahren 50 x 3 mm; der Standring (5 mm Wand) ist ein voller Sockel."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.25 mm, seam, type plate, bore and needle 0.13 mm, zone hairlines and lime 0.1 mm.", "Kontur 0,25 mm, Falz, Typenschild, Öffnung und Zeiger 0,13 mm, Zonenhaarlinien und Kalk 0,1 mm."),
        "overlays": t("As at 1:50.", "Wie 1:50."),
    },
    200: {
        "silhouette": t("8.5 x 9.5 mm: cylinder with a plain dome on a plinth, on a pallet slab over three runners; flange tube with the lid beside it and four connection stubs; the hand truck as frame, toe plate and wheels.", "8,5 x 9,5 mm: Speicher mit schlichter Wölbung auf einem Sockel, auf einer Palettenplatte über drei Kufen; Flanschrohr mit dem Deckel daneben und vier Anschlussstutzen; die Sackkarre als Rahmen, Schaufel und Räder."),
        "retained": t("The dark bore of the open flange in the front view and the lid beside it: the mark of this cylinder.", "Die dunkle Öffnung des offenen Flanschs in der Vorderansicht und der Deckel daneben: das Merkmal dieses Speichers."),
        "merged": t("Deck and cross boards are one slab of 44 mm, blocks and bottom boards three runners of 100 mm; the standing ring is a solid plinth; cover and outlet are one dome with a 50 mm stub.", "Deck- und Querbretter sind eine Platte von 44 mm, Klötze und Bodenbretter drei Kufen von 100 mm; der Standring ist ein voller Sockel; Abdeckung und Abgang sind eine Wölbung mit einem Stutzen von 50 mm."),
        "omitted": t("The strap (3 mm thick: 0.015 mm on paper), the anode (22 mm), the dial (20 mm deep), type plate, seam and every trace of use.", "Der Gurt (3 mm dick: 0,015 mm auf Papier), die Anode (22 mm), das Thermometer (20 mm tief), Typenschild, Falz und alle Gebrauchsspuren."),
        "thinElements": t("The lid is thickened from 12 to 30 mm, the stubs from 34 to 46 mm, the tubes of the hand truck from 30 to 45 mm, its toe plate from 8 to 30 mm.", "Der Deckel ist von 12 auf 30 mm verdickt, die Stutzen von 34 auf 46 mm, die Rohre der Sackkarre von 30 auf 45 mm, ihre Schaufel von 8 auf 30 mm."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.18 mm, bore 0.1 mm, zone hairlines 0.1 mm.", "Kontur 0,18 mm, Öffnung 0,1 mm, Zonenhaarlinien 0,1 mm."),
        "overlays": t("As at 1:50.", "Wie 1:50."),
    },
    500: {
        "silhouette": t("3.4 x 3.8 mm: one pallet block 1200 x 800 x 144 mm, one cylinder 0.60 x 1.75 m with a chamfered head, the flange as a stub at the front, the hand truck as an upright plate between two wheels behind.", "3,4 x 3,8 mm: ein Palettenblock 1200 x 800 x 144 mm, ein Zylinder 0,60 x 1,75 m mit gefastem Kopf, der Flansch als Stutzen vorn, die Sackkarre als stehende Platte zwischen zwei Rädern dahinter."),
        "retained": t("The outline of a tall cylinder on a pallet with one stub low at the front.", "Der Umriss eines hohen Zylinders auf einer Palette mit einem Stutzen unten vorn."),
        "merged": t("Standing ring, casing, cover and outlet are one body of revolution from the deck to 1.75 m; the pallet is one block.", "Standring, Mantel, Abdeckung und Abgang sind ein Rotationskörper vom Deck bis 1,75 m; die Palette ist ein Block."),
        "omitted": t("Lid, connections, dial, strap, anode, toe plate and grips of the hand truck and every trace of use.", "Deckel, Anschlüsse, Thermometer, Gurt, Anode, Schaufel und Griffe der Sackkarre und alle Gebrauchsspuren."),
        "thinElements": t("Widened to the 75 mm feature: the flange neck from a tube 60 mm long to a solid stub 180 mm across and 75 mm long, 15 mm deeper into the casing; the recess of the standing ring (50 mm) is filled, so the cylinder is 0.60 m wide down to the deck; the frame of the hand truck is a plate 75 mm thick, its wheels 75 mm wide.", "Auf die kleinste Einzelheit von 75 mm verbreitert: der Flanschhals vom 60 mm langen Rohr zum vollen Stutzen mit 180 mm Durchmesser und 75 mm Länge, 15 mm tiefer im Mantel; der Rücksprung des Standrings (50 mm) ist gefüllt, sodass der Zylinder bis zum Deck 0,60 m breit ist; der Rahmen der Sackkarre ist eine 75 mm dicke Platte, ihre Räder sind 75 mm breit."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.13 mm, zone hairlines 0.1 mm.", "Kontur 0,13 mm, Zonenhaarlinien 0,1 mm."),
        "overlays": t("As at 1:50; ring, cover and connections are part of the zone cells.", "Wie 1:50; Standring, Abdeckung und Anschlüsse sind Teil der Zonenzellen."),
    },
}

VOLUME_DECISIONS = {
    50: [
        t("Body: Euro pallet of five deck boards, three cross boards, nine blocks and three bottom boards; hollow standing ring 440 x 50 mm; casing 600 x 1610 mm; domed cover with the capped outlet to 1.75 m; hollow flange neck DN 110 with a rim of 180 mm standing 60 mm out of the casing, set in a round hole cut through casing and foam to the tank wall, lined dark, with a near-black face 38 mm behind its rim for the unlit inside of the tank; hand truck of two square tubes, grips, three cross bars, toe plate, axle and two wheels; lid 180 x 12 mm hanging beside it on one bolt; dial 80 x 20 mm; four capped stubs on the right; strap hoop and two legs of 50 x 3 mm with the ratchet; spent anode of five steps on the deck.", "Körper: Europalette aus fünf Deckbrettern, drei Querbrettern, neun Klötzen und drei Bodenbrettern; hohler Standring 440 x 50 mm; Mantel 600 x 1610 mm; gewölbte Abdeckung mit dem verkappten Abgang bis 1,75 m; hohler Flanschhals DN 110 mit einem Rand von 180 mm, 60 mm aus dem Mantel ragend, in einem runden Loch durch Mantel und Schaum bis zur Behälterwand, dunkel ausgekleidet, mit einer fast schwarzen Fläche 38 mm hinter dem Rand für das unbeleuchtete Behälterinnere; Sackkarre aus zwei Vierkantrohren, Griffen, drei Querstreben, Schaufel, Achse und zwei Rädern; Deckel 180 x 12 mm, an einer Schraube daneben hängend; Thermometer 80 x 20 mm; vier verkappte Stutzen rechts; Gurtring und zwei Stränge 50 x 3 mm mit der Ratsche; verbrauchte Anode aus fünf Stufen auf dem Deck."),
        t("Thermal: the casing is cut at 0.45, 0.85 and 1.25 m into the four zones of the stratified store, each as three nested shells of its layers (tank with its water, 50 mm foam, 0.6 mm casing); every other region reuses its body solids.", "Thermisch: der Mantel ist bei 0,45, 0,85 und 1,25 m in die vier Zonen des geschichteten Speichers geteilt, jede als drei ineinanderliegende Schalen ihrer Schichten (Behälter mit Wasser, 50 mm Schaum, 0,6 mm Mantel); alle anderen Regionen verwenden ihre Körper."),
        t("Structure: casing, boards, strap and anode are members of their bones; blocks, ring, cover, flange, lid, dial, stubs and ratchet are joints.", "Tragwerk: Mantel, Bretter, Gurt und Anode sind Stäbe ihrer Knochen; Klötze, Standring, Abdeckung, Flansch, Deckel, Thermometer, Stutzen und Ratsche sind Knoten."),
    ],
    100: [
        t("Body: its own list for the 15 mm feature: the pallet as at 1:50 (every board is above the feature), standing ring as a solid plinth, cover with a plain outlet of 44 mm, flange as a tube of 180 mm in the cut casing with the dark tank inside behind it, lid 15 mm, connections as cylinders of 44 mm, anode as head and rod, hand truck with two cross bars and plain wheels.", "Körper: eigene Liste für die kleinste Einzelheit von 15 mm: die Palette wie 1:50 (jedes Brett liegt über der kleinsten Einzelheit), Standring als voller Sockel, Abdeckung mit schlichtem Abgang von 44 mm, Flansch als Rohr von 180 mm im aufgeschnittenen Mantel mit dem dunklen Behälterinneren dahinter, Deckel 15 mm, Anschlüsse als Zylinder von 44 mm, Anode als Kopf und Stab, Sackkarre mit zwei Querstreben und schlichten Rädern."),
        t("Thermal: the three nested shells of each zone as at 1:50, the casing skin drawn 1 mm thick.", "Thermisch: die drei ineinanderliegenden Schalen jeder Zone wie 1:50, die Mantelhaut 1 mm dick gezeichnet."),
        t("Structure: as 1:50 without the pivot bolt.", "Tragwerk: wie 1:50 ohne die Drehschraube."),
    ],
    200: [
        t("Body: its own list for the 30 mm feature: pallet slab 44 mm on three runners, plinth, casing, dome with a 50 mm outlet, flange tube over the open dark bore, lid 30 mm, stubs 46 mm, hand truck of two tubes, grips, one cross bar, toe plate and wheels.", "Körper: eigene Liste für die kleinste Einzelheit von 30 mm: Palettenplatte 44 mm auf drei Kufen, Sockel, Mantel, Wölbung mit Abgang von 50 mm, Flanschrohr über der offenen dunklen Bohrung, Deckel 30 mm, Stutzen 46 mm, Sackkarre aus zwei Rohren, Griffen, einer Querstrebe, Schaufel und Rädern."),
        t("Thermal: each zone is one solid quarter of the casing; the other regions reuse their body solids.", "Thermisch: jede Zone ist ein volles Viertel des Mantels; die anderen Regionen verwenden ihre Körper."),
        t("Structure: the pallet slab is also the member of strap and anode, which are left out at this scale.", "Tragwerk: die Palettenplatte ist zugleich der Stab von Gurt und Anode, die in diesem Maßstab entfallen."),
    ],
    500: [
        t("Body: its own list for the 75 mm feature: pallet block, one body of revolution for ring, casing and cover, the flange as a solid stub 180 x 75 mm, the hand truck as plate and two wheels; overall size unchanged.", "Körper: eigene Liste für die kleinste Einzelheit von 75 mm: Palettenblock, ein Rotationskörper für Standring, Mantel und Abdeckung, der Flansch als voller Stutzen 180 x 75 mm, die Sackkarre als Platte mit zwei Rädern; Gesamtgröße unverändert."),
        t("Thermal: the body of revolution is cut into the four zones; flange and pallet reuse their body solids.", "Thermisch: der Rotationskörper ist in die vier Zonen geteilt; Flansch und Palette verwenden ihre Körper."),
        t("Structure: the pallet block is also the member of strap and anode, the cylinder that of the dial and the flange stub that of the lid, which the scale cannot show apart from them.", "Tragwerk: der Palettenblock ist zugleich der Stab von Gurt und Anode, der Zylinder der des Thermometers und der Flanschstutzen der des Deckels, die der Maßstab nicht von ihnen trennen kann."),
    ],
}

PALLET_KG = round(sum((p["x"][1] - p["x"][0]) * (p["y"][1] - p["y"][0]) * (p["z"][1] - p["z"][0]) for p in PARTS[50] if p["bone"] == "pallet") * RHO_WOOD, 2)
TANK_KG = 118.0
LID_KG = round(math.pi * RIM_R**2 * LID_T * 7850, 2)
HOOP_KG, LEG_L_KG, LEG_R_KG, ANODE_KG, TRUCK_KG = 0.25, 0.15, 0.95, 0.6, 14.0
UNIT_KG = round(TANK_KG + LID_KG, 2)
MASS = round(UNIT_KG + PALLET_KG + HOOP_KG + LEG_L_KG + LEG_R_KG + ANODE_KG + TRUCK_KG, 2)
WATER_N = round(WATER_L * 0.983 * G, 1)

MATERIALS = [
    {"id": "casing-sheet", "title": t("Sheet steel casing 0.6 mm, white powder coat, yellowed and scratched", "Stahlblechmantel 0,6 mm, weiß pulverbeschichtet, vergilbt und verkratzt"), "emissivity": 0.9, "solarAbsorptivity": 0.4, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 140e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "enamelled-steel", "title": t("Tank of S235JR, 3 mm, glass enamelled inside, with a film of limescale", "Behälter aus S235JR, 3 mm, innen emailliert, mit Kalkbelag"), "emissivity": 0.88, "solarAbsorptivity": 0.7, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "din-4753-3"},
    {"id": "pu-foam", "title": t("Rigid polyurethane foam 50 mm, aged", "Polyurethan-Hartschaum 50 mm, gealtert"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 40, "conductivityWmK": 0.03, "specificHeatJKgK": 1400, "source": "literature", "reference": "en-iso-10456"},
    {"id": "cover-plastic", "title": t("Black ABS cover and standing ring, scuffed", "Schwarze ABS-Abdeckung und Standring, verschrammt"), "emissivity": 0.92, "solarAbsorptivity": 0.9, "densityKgM3": 1050, "conductivityWmK": 0.18, "specificHeatJKgK": 1400, "elasticModulusPa": 2.2e9, "strengthPa": 40e6, "source": "literature", "reference": "en-iso-10456"},
    {"id": "flange-steel", "title": t("Flange neck and lid of bare steel, rusty with a lime crust", "Flanschhals und Deckel aus blankem Stahl, rostig mit Kalkkruste"), "emissivity": 0.8, "solarAbsorptivity": 0.75, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "zinc-steel", "title": t("Galvanised caps, stubs, dial case and ratchet, dull", "Verzinkte Kappen, Stutzen, Thermometergehäuse und Ratsche, matt"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "webbing", "title": t("Polyester lashing webbing 50 mm, faded blue", "Polyester-Zurrgurtband 50 mm, verblichen blau"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 950, "conductivityWmK": 0.2, "specificHeatJKgK": 1300, "elasticModulusPa": 3e9, "strengthPa": 400e6, "source": "literature", "reference": "en-12195-2"},
    {"id": "magnesium", "title": t("Magnesium anode, eaten away, with a white hydroxide crust on a steel core", "Magnesiumanode, abgezehrt, mit weißer Hydroxidkruste auf Stahlkern"), "emissivity": 0.7, "solarAbsorptivity": 0.5, "densityKgM3": 1740, "conductivityWmK": 75, "specificHeatJKgK": 1020, "elasticModulusPa": 45e9, "strengthPa": 100e6, "source": "literature", "reference": "din-4753-3"},
    {"id": "pallet-pine", "title": t("Pallet softwood, weathered grey", "Paletten-Nadelholz, vergraut"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_WOOD, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 9e9, "strengthPa": 18e6, "source": "literature", "reference": "en-13698-1"},
    {"id": "tank-inside", "title": t("Inside of the tank in shadow: dark enamel with a lime crust, seen through the open flange", "Behälterinneres im Schatten: dunkles Email mit Kalkkruste, durch den offenen Flansch gesehen"), "emissivity": 0.9, "solarAbsorptivity": 0.95, "densityKgM3": 2500, "conductivityWmK": 1.0, "specificHeatJKgK": 800, "source": "literature", "reference": "din-4753-3"},
    {"id": "truck-steel", "title": t("Hand truck of square steel tube, painted, chipped", "Sackkarre aus Vierkantstahlrohr, lackiert, abgestoßen"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "en-10025-2"},
    {"id": "tyre-rubber", "title": t("Solid rubber tyres and grips, worn grey", "Vollgummireifen und Griffe, grau abgefahren"), "emissivity": 0.93, "solarAbsorptivity": 0.9, "densityKgM3": 1200, "conductivityWmK": 0.2, "specificHeatJKgK": 1500, "source": "literature", "reference": "en-iso-10456"},
]

REFERENCES = [
    {"id": "cylinder-listings", "citation": "Dealer listings and data sheet summaries of enamelled indirect hot water cylinders of 300 l as returned by one web search on 2026-12-24 (search result summaries only, the pages were not opened): diameter with insulation 575 to 650 mm, height 1745 to 1795 mm, tilt height about 1870 mm, mass 63 to 120 kg, coil surface about 1.3 m2, inspection flange DN 110 with 180 mm outside diameter. The model is typical of the class, not of one product (authored-estimate)."},
    {"id": "din-4753-3", "citation": "DIN 4753-3:2017 Water heaters, water heating installations and storage water heaters for drinking water, part 3: corrosion protection on the water side by enamelling and cathodic protection (glass enamel and magnesium anode; the anode is replaced when it is eaten down to about a third)."},
    {"id": "en-12897", "citation": "EN 12897:2016+A1:2020 Water supply, specification for indirectly heated unvented (closed) storage water heaters (standing heat loss, connections, test pressure)."},
    {"id": "dvgw-w551", "citation": "DVGW W 551 (2004) Drinking water heating and drinking water piping systems, technical measures to reduce Legionella growth (60 degC at the outlet of the storage water heater)."},
    {"id": "en-13698-1", "citation": "EN 13698-1:2003 Pallet production specification, part 1: construction specification for 800 mm x 1200 mm flat wooden pallets (deck boards 145 and 100 x 22 mm, blocks 145 x 100 and 145 x 145 x 78 mm, height 144 mm, about 20 to 25 kg)."},
    {"id": "en-12195-2", "citation": "EN 12195-2:2000 Load restraint assemblies on road vehicles, safety, part 2: web lashing made from man-made fibres (50 mm polyester webbing with ratchet tensioner)."},
    {"id": "en-10025-2", "citation": "EN 10025-2:2019 Hot rolled products of structural steels, non-alloy structural steels (S235JR: yield strength 235 MPa)."},
    {"id": "iapws-if97", "citation": "IAPWS-IF97 (2007) Industrial formulation for the thermodynamic properties of water and steam (density of water at 60 degC 983 kg/m3)."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (design conductivity and heat capacity of steel, softwood, ABS and polyurethane foam)."},
    {"id": "ashrae-2021", "citation": "ASHRAE Handbook Fundamentals (2021), chapter 4, Table 5 emissivities and solar absorptances: white paints 0.9 and 0.2 to 0.4, more when yellowed; rusted steel 0.8; oxidised zinc coating about 0.28."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, types, contents and basic principles of presentation (scales, line groups)."},
]

TANK_SECTION = {"areaM2": 0.004712, "secondMomentM4": 1.473e-04, "extremeFibreM": 0.25, "material": "enamelled-steel", "title": t("Tank shell as thin-walled tube 500 x 3 mm", "Behältermantel als dünnwandiges Rohr 500 x 3 mm")}
TRUCK_SECTION = {"areaM2": 0.000448, "secondMomentM4": 5.9e-08, "extremeFibreM": 0.015, "material": "truck-steel", "title": t("Two square tubes 30 x 30 x 2 mm", "Zwei Vierkantrohre 30 x 30 x 2 mm")}
PALLET_SECTION = {"areaM2": 0.0432, "secondMomentM4": 7.465e-05, "extremeFibreM": 0.072, "material": "pallet-pine", "title": t("Three runners of boards and blocks, taken as 3 x 100 x 144 mm", "Drei Kufen aus Brettern und Klötzen, angesetzt als 3 x 100 x 144 mm")}


def mass(kg, cx, cy, reference="cylinder-listings"):
    """⚖️ A point mass of a bone."""
    return {"kg": kg, "comX": r6(cx), "comY": r6(cy), "distribution": "point", "source": "authored-estimate", "reference": reference}


BONES = [
    {"id": "yard", "parent": None, "title": t("Yard ground", "Lagerplatz"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
    {"id": "pallet", "parent": "yard", "title": t("Euro pallet 1200 x 800 x 144 mm", "Europalette 1200 x 800 x 144 mm"), "x": -0.6, "y": 0, "angleDeg": 0, "lengthM": 1.2, "joint": {"type": "fixed"}, "mass": mass(PALLET_KG, 0.6, 0.078, "en-13698-1"), "section": PALLET_SECTION},
    {"id": "strap-pull", "parent": "pallet", "title": t("Pulling the fallen hoop clear of the hand truck (massless)", "Vorziehen des gefallenen Gurtrings aus dem Weg der Sackkarre (masselos)"), "x": 0.6, "y": D, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 0.2}},
    {"id": "strap-hoop", "parent": "strap-pull", "title": t("Strap hoop round the girth (drops onto the deck when the ratchet is released)", "Gurtring um den Speicher (fällt beim Lösen der Ratsche auf das Deck)"), "x": 0, "y": 0, "angleDeg": 90, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -HOOP_H, "maxM": 0}, "mass": mass(HOOP_KG, HOOP_H + 0.025, 0, "en-12195-2")},
    {"id": "strap-leg-l", "parent": "pallet", "title": t("Left strap leg from the front pallet edge to the hoop (folds onto the deck)", "Linker Gurtstrang von der vorderen Palettenkante zum Ring (klappt auf das Deck)"), "x": 1.2, "y": D, "z": LEG_Z, "angleDeg": r6(LEG_DEG), "lengthM": 0, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 60}, "mass": mass(LEG_L_KG, LEG_LEN / 2, 0, "en-12195-2")},
    {"id": "strap-leg-r", "parent": "pallet", "title": t("Right strap leg with the ratchet from the rear pallet edge to the hoop (folds onto the deck)", "Rechter Gurtstrang mit der Ratsche von der hinteren Palettenkante zum Ring (klappt auf das Deck)"), "x": 0, "y": D, "z": -LEG_Z, "angleDeg": r6(180 - LEG_DEG), "lengthM": 0, "joint": {"type": "revolute", "minDeg": -60, "maxDeg": 0}, "mass": mass(LEG_R_KG, 0.38, 0.01, "en-12195-2")},
    {"id": "anode", "parent": "pallet", "title": t("Spent magnesium anode lying on the deck (stays behind as scrap)", "Verbrauchte Magnesiumanode auf dem Deck (bleibt als Schrott zurück)"), "x": 0.6 + ANODE_X, "y": D, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}, "mass": mass(ANODE_KG, 0, ANODE_R, "din-4753-3")},
    {"id": "haul", "parent": "yard", "title": t("Way of the hand truck from the pallet to the plant room (massless)", "Weg der Sackkarre von der Palette in den Heizraum (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -2.5, "maxM": 0}},
    {"id": "drop", "parent": "haul", "title": t("Step from the pallet deck to the floor (massless)", "Stufe vom Palettendeck auf den Boden (masselos)"), "x": 0, "y": D, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 0.1}},
    {"id": "tilt", "parent": "drop", "title": t("Axle of the hand truck behind the cylinder (massless pivot)", "Achse der Sackkarre hinter dem Speicher (masseloser Drehpunkt)"), "x": PIVOT_X, "y": PIVOT_H, "angleDeg": 0, "lengthM": 0, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 30}},
    {"id": "tank", "parent": "tilt", "title": t("Cylinder: standing ring, tank in foam and casing, cover, connections (axis from the base to the outlet)", "Speicher: Standring, Behälter in Schaum und Mantel, Abdeckung, Anschlüsse (Achse vom Fuß zum Abgang)"), "x": -PIVOT_X, "y": -PIVOT_H, "angleDeg": 90, "lengthM": HEIGHT, "joint": {"type": "fixed"}, "mass": mass(TANK_KG, 0.82, 0), "section": TANK_SECTION},
    {"id": "flange", "parent": "tank", "title": t("Inspection flange DN 110 at the front (axis out of the casing)", "Revisionsflansch DN 110 vorn (Achse aus dem Mantel)"), "x": FLANGE_H, "y": -FLANGE_X0, "angleDeg": -90, "lengthM": 0.09, "joint": {"type": "fixed"}},
    {"id": "cover", "parent": "flange", "title": t("Flange lid on its one remaining bolt (swings shut by half a turn)", "Flanschdeckel an seiner einen verbliebenen Schraube (schwenkt mit einer halben Drehung zu)"), "x": 0.09, "y": 0, "z": BOLT_CIRCLE, "angleDeg": 0, "lengthM": LID_T, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -180, "twistMaxDeg": 180}, "mass": mass(LID_KG, LID_T / 2, 0, "din-4753-3")},
    {"id": "dial", "parent": "tank", "title": t("Dial thermometer in its pocket", "Zeigerthermometer in seiner Tauchhülse"), "x": DIAL_H, "y": -0.295, "angleDeg": -90, "lengthM": 0.02, "joint": {"type": "fixed"}},
    {"id": "truck-way", "parent": "yard", "title": t("Way of the hand truck from its parking place under the cylinder and off the pallet (massless)", "Weg der Sackkarre vom Abstellplatz unter den Speicher und von der Palette (masselos)"), "x": TRUCK_X, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -1.8, "maxM": 0.7}},
    {"id": "truck-step", "parent": "truck-way", "title": t("Step of the hand truck between floor and pallet deck (massless)", "Stufe der Sackkarre zwischen Boden und Palettendeck (masselos)"), "x": 0, "y": WHEEL_R, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.3}},
    {"id": "truck", "parent": "truck-step", "title": t("Hand truck, tilting about its axle (axis from the axle to the grips)", "Sackkarre, um ihre Achse kippbar (Achse von der Radachse zu den Griffen)"), "x": 0, "y": 0, "angleDeg": 90, "lengthM": 1.05, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 30}, "mass": mass(TRUCK_KG, 0.3, 0, "en-10025-2"), "section": TRUCK_SECTION},
]


def anchor(id_, bone, x, y, z, kind, en, de, **kw):
    """📍 One anchor."""
    a = {"id": id_, "bone": bone, "x": r6(x), "y": r6(y), "z": r6(z), "kind": kind, "title": t(en, de)}
    a.update(kw)
    return a


SUP = {"support": "contact", "frictionCoefficient": 0.5}
ANCHORS = []
for end, x, en, de in (("rear", 0.0725, "rear", "hinteren"), ("front", 1.1275, "front", "vorderen")):
    for side, z in (("l", 0.35), ("r", -0.35)):
        ANCHORS.append(anchor(f"pallet-ground-{end}-{side}", "pallet", x, 0, z, "support", f"Ground under the {en} {'left' if side == 'l' else 'right'} block", f"Boden unter dem {de} {'linken' if side == 'l' else 'rechten'} Klotz", footprintLengthM=0.145, footprintWidthM=0.1, normalDeg=90, **SUP))
for side, z, en, de in (("l", 0.24, "left", "linken"), ("r", -0.24, "right", "rechten")):
    ANCHORS.append(anchor(f"truck-wheel-{side}", "truck-step", 0, -WHEEL_R, z, "support", f"Ground under the {en} wheel of the hand truck", f"Boden unter dem {de} Rad der Sackkarre", footprintLengthM=0.03, footprintWidthM=0.05, normalDeg=90, **SUP))
ANCHORS.append(anchor("truck-toe", "truck", -WHEEL_R, -0.18, 0, "support", "Ground under the toe plate of the parked hand truck", "Boden unter der Schaufel der abgestellten Sackkarre", footprintLengthM=0.3, footprintWidthM=0.37, normalDeg=90, **SUP))
ANCHORS.append(anchor("ring-front", "tank", 0, -0.2175, 0, "support", "Standing ring on the floor, front", "Standring auf dem Boden, vorn", footprintLengthM=0.1, footprintWidthM=0.3, normalDeg=90, **SUP))
ANCHORS.append(anchor("ring-rear", "tank", 0, 0.2175, 0, "support", "Standing ring on the floor, rear", "Standring auf dem Boden, hinten", footprintLengthM=0.1, footprintWidthM=0.3, normalDeg=90, **SUP))
ANCHORS.append(anchor("water-centre", "tank", 0.86, 0, 0, "load", "Centre of the 300 l of water", "Schwerpunkt der 300 l Wasser"))

ROWS = [{"v": 0.5, "supplyTempC": 60, "returnTempC": 15}, {"v": 1, "supplyTempC": 60, "returnTempC": 50}]


def layer(id_, en, de, kind, material, thickness, conductivity, capacity, reference):
    """🧅 One thermal layer."""
    return {"id": id_, "title": t(en, de), "kind": kind, "material": material, "thicknessM": thickness, "resistanceM2KW": r6(thickness / conductivity), "heatCapacityJM2K": capacity, "source": "literature", "reference": reference}


WALL = layer("tank-wall", "Enamelled steel tank wall 3 mm", "Emaillierte Behälterwand aus Stahl 3 mm", "metal", "enamelled-steel", 0.003, 50, 10598, "din-4753-3")
FOAM = layer("foam-jacket", "Rigid polyurethane foam 50 mm, aged", "Polyurethan-Hartschaum 50 mm, gealtert", "insulation", "pu-foam", 0.05, 0.03, 2800, "en-iso-10456")
SKIN = layer("casing-skin", "Sheet steel casing 0.6 mm", "Stahlblechmantel 0,6 mm", "metal", "casing-sheet", 0.0006, 50, 2120, "en-iso-10456")
LID_LAYER = layer("lid-steel", "Bare flange lid 12 mm (its foam cap is lost)", "Blanker Flanschdeckel 12 mm (seine Schaumkappe fehlt)", "metal", "flange-steel", 0.012, 50, 42390, "din-4753-3")
AREA = {"zone-1": 1.09, "zone-2": 0.78, "zone-3": 0.77, "zone-4": 0.88, "flange": 0.16, "pallet": 3.6, "truck": 1.0}


def zone(id_, en, de, position, **kw):
    """🚰 One quarter of the stratified store behind foam and casing."""
    r = {"id": id_, "title": t(en, de), "kind": "surface", "model": "hydronic", "material": "casing-sheet", "areaM2": AREA[id_], "characteristicLengthM": 0.4, "geometry": "cylinder", "skyViewFactor": 0.3, "layers": [WALL, FOAM, SKIN], "heatCapacityJM2K": 15518, "hydronic": {"key": "charge", "rows": ROWS, "flowPosition": position, "filmM2KW": 0.002}, "source": "authored-estimate", "reference": "en-12897"}
    r.update(kw)
    return r


REGIONS = [
    zone("zone-1", "Top quarter with the cover and the hot water outlet", "Oberstes Viertel mit Abdeckung und Warmwasserabgang", 0.0, ratedPowerW=0, ratedPowerBasis="passive"),
    zone("zone-2", "Second quarter from the top with thermometer and circulation connection", "Zweites Viertel von oben mit Thermometer und Zirkulationsanschluss", 0.33),
    zone("zone-3", "Third quarter from the top with the coil flow", "Drittes Viertel von oben mit dem Wendelvorlauf", 0.67),
    zone("zone-4", "Bottom quarter with coil return, cold inlet and standing ring", "Unterstes Viertel mit Wendelrücklauf, Kaltwasserzulauf und Standring", 1.0),
    {"id": "flange", "title": t("Inspection flange and lid, uninsulated", "Revisionsflansch und Deckel, ungedämmt"), "kind": "surface", "model": "hydronic", "material": "flange-steel", "areaM2": AREA["flange"], "characteristicLengthM": 0.18, "geometry": "vertical-plate", "skyViewFactor": 0.3, "layers": [LID_LAYER], "heatCapacityJM2K": 42390, "hydronic": {"key": "charge", "rows": ROWS, "flowPosition": 0.9, "filmM2KW": 0.002}, "source": "authored-estimate", "reference": "en-12897"},
    {"id": "pallet", "title": t("Pallet with the lashing strap and the spent anode", "Palette mit Zurrgurt und verbrauchter Anode"), "kind": "surface", "model": "passive", "material": "pallet-pine", "areaM2": AREA["pallet"], "characteristicLengthM": 0.1, "geometry": "horizontal-plate-up", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": 15840, "source": "authored-estimate", "reference": "en-13698-1"},
    {"id": "truck", "title": t("Hand truck", "Sackkarre"), "kind": "surface", "model": "passive", "material": "truck-steel", "areaM2": AREA["truck"], "characteristicLengthM": 0.03, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": 7000, "source": "authored-estimate", "reference": "en-10025-2"},
]
REGION_IDS = [r["id"] for r in REGIONS]


def bind(level, on_pallet):
    """🌬️ The thermal binding of one pose."""
    regions = {rid: {"exposedFraction": 1, "sunlitFraction": 0.1} for rid in REGION_IDS}
    regions["zone-4"] = {"exposedFraction": 0.85, "sunlitFraction": 0.1}
    regions["pallet"] = {"exposedFraction": 0.75 if on_pallet else 0.8, "sunlitFraction": 0.1, "contact": {"fraction": 0.06, "tempC": 10}}
    return {"operating": {"charge": level}, "regions": regions, "emitters": {}}


GROUND = [a["id"] for a in ANCHORS if a["id"].startswith("pallet-ground")]
PARKED = ["truck-wheel-l", "truck-wheel-r", "truck-toe"]
ROLLING = ["truck-wheel-l", "truck-wheel-r"]
RING = ["ring-front", "ring-rear"]
LOOSE = {"strap-hoop": {"dy": -HOOP_H}, "strap-leg-l": {"angleDeg": r6(FOLD_DEG)}, "strap-leg-r": {"angleDeg": r6(-FOLD_DEG)}}
PULLED = {**LOOSE, "strap-pull": {"dx": HOOP_PULL}}


def on_truck(way, step, tilt=0):
    """🛒 The cylinder on the hand truck: both share the way from the place on the pallet, the height of the wheels above the floor and the tilt about the axle."""
    return {**PULLED, "haul": {"dx": r6(way)}, "drop": {"dy": r6(step - D + TOE_T)}, "tilt": {"angleDeg": tilt}, "truck-way": {"dx": r6(TRUCK_SET + way)}, "truck-step": {"dy": r6(step)}, "truck": {"angleDeg": tilt}}


TIPPED = on_truck(0, D, TILT_DEG)
ROLLED = on_truck(ROLL_DX, 0, TILT_DEG)
ON_SITE = {**PULLED, "drop": {"dy": -D}, "haul": {"dx": SITE_DX}, "cover": {"twistDeg": 180}, "truck-way": {"dx": SITE_TRUCK_DX}}
WATER = [{"id": "water", "kind": "carried", "title": t(f"Drinking water, {WATER_L:.0f} l, {WATER_N / 1000:.2f} kN", f"Trinkwasser, {WATER_L:.0f} l, {dez(f'{WATER_N / 1000:.2f}')} kN"), "anchor": "water-centre", "fxN": 0, "fyN": -WATER_N, "source": "literature", "reference": "iapws-if97"}]


def pose(id_, en, de, den, dde, bones, contacts, thermal, loads):
    """🧍 One named pose."""
    return {"id": id_, "title": t(en, de), "description": t(den, dde), "bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": loads}


POSES = [
    pose("stored", "Stored upright, strapped on a pallet", "Aufrecht gelagert, auf einer Palette verzurrt", "Drained and with its connections capped, the cylinder stands on a Euro pallet in the hall of the component exchange. One ratchet strap runs from the front left pallet edge once round the girth to the rear right edge. The hand truck that will carry it waits behind the pallet. The inspection flange is open, its lid swung aside on the one bolt left in it, and the spent magnesium anode lies on the deck in front.", "Entleert und mit verkappten Anschlüssen steht der Speicher auf einer Europalette in der Halle der Bauteilbörse. Ein Ratschengurt läuft von der vorderen linken Palettenkante einmal um den Speicher zur hinteren rechten Kante. Die Sackkarre, die ihn tragen wird, wartet hinter der Palette. Der Revisionsflansch ist offen, sein Deckel an der einen verbliebenen Schraube weggeschwenkt, und die verbrauchte Magnesiumanode liegt vorn auf dem Deck.", {}, GROUND + PARKED, bind(0, True), []),
    pose("unstrapped", "Strap released", "Gurt gelöst", "The ratchet is released: the hoop has dropped onto the deck round the standing ring and both strap legs lie folded on the deck beside the cylinder.", "Die Ratsche ist gelöst: der Ring ist um den Standring auf das Deck gefallen und beide Gurtstränge liegen umgeklappt neben dem Speicher auf dem Deck.", LOOSE, GROUND + PARKED, bind(0, True), []),
    pose("tipped", "Tipped onto the hand truck", "Auf die Sackkarre gekippt", "The hand truck stands with its wheels on the deck, its toe plate under the standing ring, and the cylinder is tipped 24 degrees back against its cross bars; the fallen strap hoop is pulled forward out of the way.", "Die Sackkarre steht mit den Rädern auf dem Deck, ihre Schaufel unter dem Standring, und der Speicher ist 24 Grad nach hinten an ihre Querstreben gekippt; der gefallene Gurtring ist nach vorn aus dem Weg gezogen.", TIPPED, GROUND, bind(0, True), []),
    pose("lifted", "Tilted on the hand truck, rolled off the pallet", "Auf der Sackkarre gekippt, von der Palette gerollt", "Tilted 24 degrees and nearly balanced over the wheels, the cylinder rides on the hand truck, rolled 1.3 m back off the pallet onto the floor; pallet, strap and anode stay behind.", "Um 24 Grad gekippt und über den Rädern fast ausgewogen fährt der Speicher auf der Sackkarre, 1,3 m nach hinten von der Palette auf den Boden gerollt; Palette, Gurt und Anode bleiben zurück.", ROLLED, GROUND + ROLLING, bind(0, False), []),
    pose("reinstalled", "Reinstalled, charged and stratified at 60 degC", "Wieder eingebaut, geladen und geschichtet bei 60 °C", "Back in a plant room the cylinder stands on its ring on the floor, the flange closed with its lid and a new anode inside, and holds 300 l: 60 degC at the outlet, still about 50 degC at the cold inlet. The caps stand for the pipe unions; the hand truck waits behind it.", "Wieder in einem Heizraum steht der Speicher auf seinem Standring auf dem Boden, der Flansch mit seinem Deckel verschlossen und eine neue Anode eingebaut, und fasst 300 l: 60 °C am Abgang, am Kaltwasserzulauf noch etwa 50 °C. Die Kappen stehen für die Rohrverschraubungen; die Sackkarre wartet dahinter.", ON_SITE, RING + GROUND + PARKED, bind(1, False), WATER),
    pose("reinstalled-cold", "Reinstalled, filled and cold", "Wieder eingebaut, gefüllt und kalt", "The same place after the pressure test and before the first charge: filled with cold water and vented.", "Derselbe Ort nach der Druckprobe und vor der ersten Ladung: mit kaltem Wasser gefüllt und entlüftet.", ON_SITE, RING + GROUND + PARKED, bind(0, False), WATER),
]

CLIPS = [
    {"id": "lift", "title": t("Unstrap, tip and roll off the pallet", "Entgurten, kippen und von der Palette rollen"), "description": t("The ratchet is released, the strap drops and is pulled clear; the hand truck is lifted onto the deck and pushed under the standing ring; the cylinder is tipped 24 degrees onto it, rolled to the rear edge, let down over it and rolled away on the floor.", "Die Ratsche wird gelöst, der Gurt fällt und wird zur Seite gezogen; die Sackkarre wird auf das Deck gehoben und unter den Standring geschoben; der Speicher wird 24 Grad auf sie gekippt, an die hintere Kante gerollt, über sie abgelassen und auf dem Boden weggerollt."), "durationS": 14, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [
         {"t": 0, "pose": "stored", "ease": "linear"}, {"t": 1, "pose": "stored", "ease": "linear"}, {"t": 3, "pose": "unstrapped", "ease": "linear"},
         {"t": 4, "pose": "unstrapped", "ease": "linear", "bones": {**PULLED, "truck-step": {"dy": D + TOE_T}}},
         {"t": 5.5, "pose": "unstrapped", "ease": "linear", "bones": {**on_truck(0, D)}},
         {"t": 7.5, "pose": "tipped", "ease": "linear"},
         {"t": 8.5, "pose": "tipped", "ease": "linear", "bones": on_truck(EDGE_DX, D, TILT_DEG)},
         {"t": 9.2, "pose": "tipped", "ease": "linear", "bones": on_truck(EDGE_DX - 0.11, 0.10, TILT_DEG)},
         {"t": 10.4, "pose": "lifted", "ease": "linear", "bones": on_truck(EDGE_DX - 0.34, 0, TILT_DEG)},
         {"t": 13, "pose": "lifted", "ease": "linear"}, {"t": 14, "pose": "lifted", "ease": "linear"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 14} for a in GROUND] + [{"anchor": a, "fromS": 0, "toS": 3} for a in PARKED] + [{"anchor": a, "fromS": 10.4, "toS": 14} for a in ROLLING],
     "phases": [{"id": "release", "fromS": 0, "toS": 3, "title": t("Strap released", "Gurt gelöst")}, {"id": "set", "fromS": 3, "toS": 5.5, "title": t("Truck set under the ring", "Karre unter den Standring gesetzt")}, {"id": "tip", "fromS": 5.5, "toS": 7.5, "title": t("Tip onto the truck", "Auf die Karre kippen")}, {"id": "roll", "fromS": 7.5, "toS": 13, "title": t("Roll off the pallet", "Von der Palette rollen")}, {"id": "hold", "fromS": 13, "toS": 14, "title": t("Hold", "Halten")}],
     "events": [{"t": 5.5, "kind": "contact-off", "title": t("Cylinder leaves the deck", "Speicher verlässt das Deck")}], "tracks": []},
    {"id": "charge", "title": t("First charge after reinstallation", "Erste Ladung nach dem Wiedereinbau"), "description": t("Time lapse of about forty minutes in 30 s: the coil heats the store from the top down until 60 degC stand at the outlet and the thermocline has sunk to the cold inlet.", "Zeitraffer von etwa vierzig Minuten in 30 s: die Wendel lädt den Speicher von oben nach unten, bis 60 °C am Abgang stehen und die Sprungschicht bis zum Kaltwasserzulauf gesunken ist."), "durationS": 30, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "reinstalled-cold", "ease": "linear"}, {"t": 30, "pose": "reinstalled", "ease": "linear"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 30} for a in RING + GROUND + PARKED],
     "phases": [{"id": "top-hot", "fromS": 0, "toS": 12, "title": t("Top heats first", "Oben wird zuerst warm")}, {"id": "thermocline", "fromS": 12, "toS": 26, "title": t("Thermocline sinks", "Sprungschicht sinkt")}, {"id": "charged", "fromS": 26, "toS": 30, "title": t("Charged", "Geladen")}],
     "events": [{"t": 0, "kind": "operating", "title": t("Charging pump starts", "Ladepumpe startet"), "target": "charge"}, {"t": 26, "kind": "operating", "title": t("Store charged to 60 degC", "Speicher auf 60 °C geladen"), "target": "charge"}],
     "tracks": [{"target": "operating:charge", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 12, "v": 0.5}, {"t": 26, "v": 1}, {"t": 30, "v": 1}]}]},
]

THERMAL = {
    "environment": {"airTempC": 12, "meanRadiantTempC": 11, "skyTempC": 2, "groundTempC": 10, "relativeHumidity": 0.7, "windMS": 0.3, "windDirectionDeg": 0, "solarWM2": 100, "diffuseFraction": 0.9, "pressurePa": 101325},
    "passengers": [],
    "operating": [{"id": "charge", "title": t("State of charge", "Ladezustand"), "levels": [{"v": 0, "title": t("Drained or cold", "Entleert oder kalt")}, {"v": 0.5, "title": t("Half charged: 60 degC at the top, 15 degC at the bottom", "Halb geladen: 60 °C oben, 15 °C unten")}, {"v": 1, "title": t("Charged: 60 degC at the top, 50 degC at the bottom", "Geladen: 60 °C oben, 50 °C unten")}]}],
    "regions": REGIONS,
    "emitters": [],
    "assumptions": [
        t("The cylinder draws no power: its coil is fed from a heat generator elsewhere (0 W passive, stated on the top zone).", "Der Speicher nimmt keine Leistung auf: seine Wendel wird von einem Wärmeerzeuger anderswo gespeist (0 W passiv, an der obersten Zone angegeben)."),
        t("Stratification: the four zones read the water temperature between the outlet (60 degC, DVGW W 551) and the cold inlet at their height; half charged the bottom is still at 15 degC, charged at about 50 degC.", "Schichtung: die vier Zonen lesen die Wassertemperatur zwischen Abgang (60 °C, DVGW W 551) und Kaltwasserzulauf auf ihrer Höhe; halb geladen ist der Boden noch bei 15 °C, geladen bei etwa 50 °C."),
        t("Each zone is three layers: 3 mm of enamelled steel, 50 mm of aged polyurethane foam (0.030 W/mK, 1.67 m2K/W) and the 0.6 mm sheet casing, so the casing stays a few kelvin above the room; the flange lid has lost its foam cap and is the one hot bare surface.", "Jede Zone hat drei Schichten: 3 mm emaillierter Stahl, 50 mm gealterter Polyurethanschaum (0,030 W/mK, 1,67 m2K/W) und der 0,6 mm dicke Blechmantel, sodass der Mantel wenige Kelvin über dem Raum bleibt; der Flanschdeckel hat seine Schaumkappe verloren und ist die eine heiße blanke Fläche."),
        t("Aged surfaces: yellowed white powder coat (emissivity 0.9, solar absorptance 0.4 instead of 0.25 when new), rusty flange steel with lime (0.8), dull zinc (0.28), grey pine (0.9).", "Gealterte Oberflächen: vergilbte weiße Pulverbeschichtung (Emissionsgrad 0,9, solare Absorption 0,4 statt 0,25 neu), rostiger Flanschstahl mit Kalk (0,8), mattes Zink (0,28), graues Kiefernholz (0,9)."),
        t("Reference case: an unheated hall or plant room at 12 degC; stored, unstrapped, tipped and lifted the cylinder is drained and at ambient temperature.", "Referenzfall: eine unbeheizte Halle oder ein Heizraum bei 12 °C; gelagert, entgurtet, gekippt und angehoben ist der Speicher entleert und auf Umgebungstemperatur."),
    ],
}

STRUCTURE = {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": [
    t("Supports per pose: in every pose four ground contacts under the corner blocks of the pallet; parked, the hand truck stands on its two wheels and its toe plate; tipped, cylinder and truck stand on the deck and pass their weight through the pallet; lifted, the two wheels carry the cylinder, whose centre of mass lies within a hand's breadth of the axle at 24 degrees; reinstalled, the standing ring stands on the floor.", "Lager je Pose: in jeder Pose vier Bodenkontakte unter den Eckklötzen der Palette; abgestellt steht die Sackkarre auf ihren zwei Rädern und ihrer Schaufel; gekippt stehen Speicher und Karre auf dem Deck und geben ihr Gewicht durch die Palette ab; angehoben tragen die zwei Räder den Speicher, dessen Schwerpunkt bei 24 Grad eine Handbreit um die Achse liegt; wieder eingebaut steht der Standring auf dem Boden."),
    t(f"Masses: cylinder {TANK_KG:.0f} kg as an estimate of its class (tank and heads about 66 kg, coil of 1.3 m2 about 26 kg, casing 15 kg, foam 6 kg, fittings 5 kg), flange lid {LID_KG} kg from its volume, pallet {PALLET_KG} kg from its boards and blocks at 450 kg/m3, strap {HOOP_KG + LEG_L_KG + LEG_R_KG:.2f} kg with the ratchet, spent anode {ANODE_KG} kg, hand truck {TRUCK_KG:.0f} kg; total {MASS} kg.", f"Massen: Speicher {TANK_KG:.0f} kg als Schätzwert seiner Klasse (Behälter und Böden etwa 66 kg, Wendel mit 1,3 m2 etwa 26 kg, Mantel 15 kg, Schaum 6 kg, Armaturen 5 kg), Flanschdeckel {dez(LID_KG)} kg aus seinem Volumen, Palette {dez(PALLET_KG)} kg aus ihren Brettern und Klötzen bei 450 kg/m3, Gurt {dez(f'{HOOP_KG + LEG_L_KG + LEG_R_KG:.2f}')} kg mit der Ratsche, verbrauchte Anode {dez(ANODE_KG)} kg, Sackkarre {TRUCK_KG:.0f} kg; gesamt {dez(MASS)} kg."),
    t("The tank shell 500 x 3 mm is the member of the cylinder bone; the strap is drawn untensioned (a lashing force of some hundred newtons is in equilibrium between cylinder and pallet and is not drawn as a load).", "Der Behältermantel 500 x 3 mm ist der Stab des Speicherknochens; der Gurt ist ungespannt gezeichnet (eine Zurrkraft von einigen hundert Newton steht zwischen Speicher und Palette im Gleichgewicht und ist nicht als Last gezeichnet)."),
    t(f"Reinstalled, the cylinder holds {WATER_L:.0f} l of water ({WATER_N / 1000:.2f} kN) at 0.86 m above the floor.", f"Wieder eingebaut fasst der Speicher {WATER_L:.0f} l Wasser ({dez(f'{WATER_N / 1000:.2f}')} kN) auf 0,86 m über dem Boden."),
], "clinical": False}

NEW_TAGS = {"magnesium-anode": t("magnesium anode", "Magnesiumanode"), "inspection-flange": t("inspection flange", "Revisionsflansch")}
TAG_IDS = ["component", "reclaimed", "used", "hvac", "heating", "plumbing", "sanitary", "dhw", "hot-water", "hot-water-cylinder", "storage-tank", "enamelled-steel", "sheet-steel", "pu-foam", "coil", "flange", "inspection-flange", "magnesium-anode", "limescale", "stratification", "pallet", "strapped", "ratchet-strap", "hand-truck", "upright"]


def representation(scale):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[scale]
    elevation, front, plan = VIEWS[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": [], "geometry": {"elevation": elevation(), "front": front(), "plan": plan()}, "decisions": DECISIONS[scale]}


def volume(scale):
    """🧊 The authored volume of one scale."""
    return {"status": "authored", "denominator": scale, "body": [body_solid(p) for p in PARTS[scale]], "thermal": thermal_solids(scale), "structure": structure_solids(scale), "decisions": VOLUME_DECISIONS[scale]}


ASSET = {
    "id": SLUG,
    "category": "components",
    "title": t("Used Hot Water Storage Cylinder", "Gebrauchter Trinkwasserspeicher"),
    "summary": t(f"A used enamelled 300 l hot water cylinder, 0.60 m across and 1.75 m tall, {UNIT_KG:.0f} kg: foam jacket under a yellowed, scratched sheet casing, four capped connections with lime runs, a dial thermometer and an inspection flange that stands open, its lid swung aside on one bolt, limescale in the bore and the spent magnesium anode lying beside it. It stands strapped upright on a Euro pallet with a hand truck waiting behind it, is tipped onto the truck and rolled off, and works again charged and stratified at 60 degC.", f"Ein gebrauchter emaillierter Trinkwasserspeicher mit 300 l, 0,60 m Durchmesser und 1,75 m Höhe, {UNIT_KG:.0f} kg: Schaummantel unter einem vergilbten, verkratzten Blechmantel, vier verkappte Anschlüsse mit Kalkläufern, ein Zeigerthermometer und ein Revisionsflansch, der offen steht, sein Deckel an einer Schraube weggeschwenkt, Kalk in der Öffnung und die verbrauchte Magnesiumanode daneben. Er steht aufrecht verzurrt auf einer Europalette, dahinter eine Sackkarre, wird auf sie gekippt und weggerollt und arbeitet wieder geladen und geschichtet bei 60 °C."),
    "tags": [{"id": i, "title": TAGS.get(i) or NEW_TAGS[i]} for i in TAG_IDS],
    "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES, "notes": t(
        f"Typical indirect enamelled hot water cylinder of 300 l with one coil: casing 600 mm across, 1750 mm tall with the outlet, tank 500 x 3 mm in 50 mm of foam, inspection flange DN 110 with a rim of 180 mm at 0.30 m, connections at 0.12, 0.30, 0.80 and 1.10 m, dial thermometer at 1.20 m. Cylinder {UNIT_KG} kg, with pallet, strap, anode and hand truck {MASS} kg. The overall size and the flange follow the range of one web search of dealer listings (search result summaries only); the positions of the connections, the masses of the parts and all material values are authored estimates typical of the class; nothing is measured, no product is reproduced.",
        f"Typischer indirekt beheizter emaillierter Trinkwasserspeicher mit 300 l und einer Wendel: Mantel 600 mm Durchmesser, 1750 mm hoch mit dem Abgang, Behälter 500 x 3 mm in 50 mm Schaum, Revisionsflansch DN 110 mit einem Rand von 180 mm auf 0,30 m, Anschlüsse auf 0,12, 0,30, 0,80 und 1,10 m, Zeigerthermometer auf 1,20 m. Speicher {dez(UNIT_KG)} kg, mit Palette, Gurt, Anode und Sackkarre {dez(MASS)} kg. Gesamtgröße und Flansch folgen der Spanne einer Websuche nach Händlerangeboten (nur Zusammenfassungen der Suchergebnisse); die Lage der Anschlüsse, die Massen der Teile und alle Stoffwerte sind klassentypische Schätzwerte; nichts ist gemessen, kein Produkt ist nachgebildet.")}),
    "dimensions": {"heightM": r6(D + HEIGHT), "widthM": r6(0.6 - TRUCK_X + max(WHEEL_R, 0.13)), "depthM": 0.8, "massKg": MASS},
    "materials": MATERIALS,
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
    print(f"[DEBUG] wrote {SLUG}: mass {MASS} kg (cylinder {UNIT_KG}, pallet {PALLET_KG}); solids {[(s, len(PARTS[s])) for s in PARTS]}")
