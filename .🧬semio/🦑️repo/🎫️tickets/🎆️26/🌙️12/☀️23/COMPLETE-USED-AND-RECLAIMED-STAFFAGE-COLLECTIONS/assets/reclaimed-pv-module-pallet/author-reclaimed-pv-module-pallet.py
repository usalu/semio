"""☀️ Authoritative generator of the staffage asset `reclaimed-pv-module-pallet`: every hand-chosen number of the twenty-five reclaimed
60-cell photovoltaic modules on their one-way pallet is stated here, and the asset document `🔣️.json` next to this script is written
from them (rig, anchors, the 2D drawings of four scales, the 3D volumes of four scales, poses, clips, thermal and structure).

Run: `python3 author-reclaimed-pv-module-pallet.py` (writes `🔣️.json` in this folder).

@see ../../brief.md — the binding brief of this completion
@see ../../../../../🌙️11/☀️22/RECLAIMED-BUILDING-COMPONENTS-STAFFAGE-COLLECTION/brief.md — the content brief of the collection
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
SLUG = "reclaimed-pv-module-pallet"

PL = 1.70
PH = 0.505
DECK = 0.144
ROW_X = [(0.0, 0.145), (0.7775, 0.9225), (1.555, 1.70)]
SKID_Z = [(-0.505, -0.405), (-0.05, 0.05), (0.405, 0.505)]
ROW = ["rear", "middle", "front"]
SIDE = ["right", "centre", "left"]
DECK_PITCH = (1.01 - 0.1) / 6
ML = 1.65
MH = 0.495
MT = 0.04
LIP = 0.011
FLANGE = 0.03
N_STOCK = 24
MX0 = 0.025
STACK_H = N_STOCK * MT
TOP_Y = DECK + STACK_H + 0.001
STRAP_X = [0.375, 1.325]
STRAP_W = 0.016
STRAP_T = 0.001
GIRTH_Y = (0.642, 0.658)
RAIL_U = [0.33, 1.28]
RAIL_ID = ["rail-upper", "rail-lower"]
TILT = 30.0
STAND_DX = 0.475
STAND_Y = 1.02
STAND_DY = STAND_Y - TOP_Y
LEG_W = 0.40
LEG_PIVOT = (0.062, -0.02)
LEG_ID = ["leg-upper", "leg-lower"]
LEG_L = [STAND_Y - (u + LEG_PIVOT[0]) * math.sin(math.radians(TILT)) + (LEG_PIVOT[1] - MT) * math.cos(math.radians(TILT)) for u in RAIL_U]
LEG_KG = [2 * (0.605 * (length + 0.015) + 0.1) for length in LEG_L]
LIFT = 0.40
RHO_TIMBER = 500.0
RHO_PET = 1380.0
RHO_BOARD = 700.0
MODULE_KG = 18.6
RAIL_KG = 0.98
PEAK_W = 250.0
YIELD_W = 165.0

PALLET_VOLUME = 3 * PL * 0.022 * 0.1 + 9 * 0.145 * 0.078 * 0.1 + 3 * 0.145 * 0.022 * 1.01 + 7 * PL * 0.022 * 0.1
PALLET_KG = PALLET_VOLUME * RHO_TIMBER
PROTECTOR_KG = (0.06 + 0.052) * 0.008 * STACK_H * RHO_BOARD
LOOP_M = 2 * 1.012 + 2 * 0.982
GIRTH_M = 2 * 1.668 + 2 * 1.006
STRAP_KG = (2 * LOOP_M + GIRTH_M) * STRAP_W * STRAP_T * RHO_PET
TOTAL_KG = PALLET_KG + N_STOCK * MODULE_KG + MODULE_KG + 2 * RAIL_KG + sum(LEG_KG) + 4 * PROTECTOR_KG + STRAP_KG

O_PALLET = (0.0, DECK)
O_STOCK = (MX0, DECK)


def T(en, de):
    """🗣️ A bilingual text, English first, German second."""
    return {"en": en, "de": de}


def r6(value):
    """🎯 A number rounded to the micrometre so the document stays readable and deterministic."""
    return round(value + 0.0, 6)


def pt(points):
    """📍 A rounded point list."""
    return [[r6(a), r6(b)] for a, b in points]


def solid(sid, bone, material, tone, geometry, **extra):
    """🧊 One volume solid."""
    out = {"id": sid, "bone": bone, "material": material, "role": "body", "tone": tone}
    out.update(geometry)
    out.update(extra)
    return out


def lbox(sid, bone, material, tone, u, v, w, **extra):
    """📦 A box solid from its three bone-local ranges."""
    return solid(sid, bone, material, tone, {"kind": "box", "size": [r6(u[1] - u[0]), r6(v[1] - v[0]), r6(w[1] - w[0])], "transform": {"translation": [r6((u[0] + u[1]) / 2), r6((v[0] + v[1]) / 2), r6((w[0] + w[1]) / 2)]}}, **extra)


def wbox(sid, bone, origin, material, tone, x, y, z, **extra):
    """🌍 A box solid from its three world ranges on a bone whose axes are the world's and whose origin is `origin`."""
    return lbox(sid, bone, material, tone, (x[0] - origin[0], x[1] - origin[0]), (y[0] - origin[1], y[1] - origin[1]), z, **extra)


def ring(u0, u1, w0, w1):
    """🔲 A rectangle of the (w, u) profile plane, counter-clockwise."""
    return pt([(w0, u0), (w0, u1), (w1, u1), (w1, u0)])


def frame_ring(sid, bone, tone, v0, v1, inset, **extra):
    """🖼️ A module frame as one extrusion with a hole: outer 1650 x 990 mm, the opening inset by `inset`, extruded through v."""
    return solid(sid, bone, "aluminium-anodised", tone, {"kind": "extrude", "profile": ring(0.0, ML, -MH, MH), "holes": [ring(inset, ML - inset, -MH + inset, MH - inset)], "plane": "zx", "from": r6(v0), "to": r6(v1)}, **extra)


def frame_rings(prefix, bone, tone, inset):
    """🥞 The stacked module frames, each a solid of its own on its 40 mm pitch, so that every ring is a closed body and frames that lie on each other share no edge inside one mesh."""
    return [frame_ring(f"{prefix}-{k + 1:02d}", bone, tone, k * MT, (k + 1) * MT, inset) for k in range(N_STOCK)]


def ref(sid, of, **extra):
    """🔗 A reference to a body solid of the same scale."""
    out = {"id": sid, "of": of}
    out.update(extra)
    return out


def shape(sid, bone, role, z, filled, tone, geometry, **extra):
    """✏️ One 2D shape."""
    out = {"id": sid, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone}
    out.update(geometry)
    out.update(extra)
    return out


def poly(points, closed=True):
    """📐 A poly geometry."""
    return {"kind": "poly", "points": pt(points), "closed": closed}


def rect(a0, a1, b0, b1):
    """▭ A rectangle as a closed poly."""
    return poly([(a0, b0), (a1, b0), (a1, b1), (a0, b1)])


def line(a0, b0, a1, b1):
    """➖ An open stroke between two points."""
    return poly([(a0, b0), (a1, b1)], closed=False)


def sweep(v0, v1):
    """🧱 The placement of a (u, w) profile swept along the bone normal, so front and plan read right lying on the stack and tilted on its legs."""
    return {"kind": "extruded", "sweep": "v", "z0": r6(v0), "z1": r6(v1)}


TIMBER = {"region": "pallet-timber", "material": "pallet-softwood"}
FRAMES = {"region": "stack-frames", "material": "aluminium-anodised"}
MFRAME = {"region": "module-frame", "material": "aluminium-anodised"}
GLASS = {"region": "module-glass", "material": "solar-glass"}
BACK = {"region": "module-backsheet", "material": "backsheet-yellowed"}
PACK = {"region": "packaging", "material": "solid-board"}
STRAP = {"region": "packaging", "material": "pet-strap"}
RAIL_PROFILE = [(0.0, -0.04), (0.04, -0.04), (0.04, 0.0), (0.025, 0.0), (0.025, -0.01), (0.015, -0.01), (0.015, 0.0), (0.0, 0.0)]
CELL_U = [ML / 2 + (k - 4) * 0.159 for k in range(9)]
CELL_ENDS = (ML / 2 - 5 * 0.159 + 0.0015, ML / 2 + 5 * 0.159 - 0.0015)
CLAMP_U = [0.39, 1.19]
CELL_W = [-0.159 * 2 + k * 0.159 for k in range(5)]
CABLE = [((0.235, 0.03), (0.70, 0.03)), ((0.70, 0.03), (0.70, 0.20)), ((0.70, 0.20), (0.365, 0.20))]
CORNERS = [("rear-right", 0.017, -0.503, 1, 1), ("rear-left", 0.017, 0.503, 1, -1), ("front-right", 1.683, -0.503, -1, 1), ("front-left", 1.683, 0.503, -1, -1)]


def ccw(points):
    """🔄 The ring in counter-clockwise order (positive shoelace area)."""
    area = sum(points[i][0] * points[(i + 1) % len(points)][1] - points[(i + 1) % len(points)][0] * points[i][1] for i in range(len(points)))
    return points if area > 0 else list(reversed(points))


def corner_plan(x0, z0, sx, sz):
    """📐 The plan outline of one edge protector 60 x 60 x 8 mm as (x, z) points from its outer corner."""
    return [(x0, z0), (x0 + sx * 0.06, z0), (x0 + sx * 0.06, z0 + sz * 0.008), (x0 + sx * 0.008, z0 + sz * 0.008), (x0 + sx * 0.008, z0 + sz * 0.06), (x0, z0 + sz * 0.06)]


def strap_loops(sides_only=False):
    """🎗️ The two vertical PET loops 16 x 1 mm as slender world boxes on the strap bone: over the strapped stack, down both sides and under the deck boards."""
    out = []
    for name, xc in zip(("rear", "front"), STRAP_X):
        x = (xc - STRAP_W / 2, xc + STRAP_W / 2)
        if not sides_only:
            out.append(wbox(f"strap-{name}-top", "straps", O_PALLET, "pet-strap", 0.22, x, (DECK + STACK_H, TOP_Y), (-0.506, 0.506), slender=True))
            out.append(wbox(f"strap-{name}-bottom", "straps", O_PALLET, "pet-strap", 0.22, x, (0.121, 0.122), (-0.506, 0.506), slender=True))
        out.append(wbox(f"strap-{name}-right", "straps", O_PALLET, "pet-strap", 0.22, x, (0.122, DECK + STACK_H), (-0.506, -0.505), slender=True))
        out.append(wbox(f"strap-{name}-left", "straps", O_PALLET, "pet-strap", 0.22, x, (0.122, DECK + STACK_H), (0.505, 0.506), slender=True))
    return out


def strap_girth():
    """🎀 The horizontal PET loop that holds the four edge protectors, as four slender world boxes on the strap bone."""
    return [
        wbox("girth-right", "straps", O_PALLET, "pet-strap", 0.22, (0.016, 1.684), GIRTH_Y, (-0.504, -0.503), slender=True),
        wbox("girth-left", "straps", O_PALLET, "pet-strap", 0.22, (0.016, 1.684), GIRTH_Y, (0.503, 0.504), slender=True),
        wbox("girth-rear", "straps", O_PALLET, "pet-strap", 0.22, (0.016, 0.017), GIRTH_Y, (-0.503, 0.503), slender=True),
        wbox("girth-front", "straps", O_PALLET, "pet-strap", 0.22, (1.683, 1.684), GIRTH_Y, (-0.503, 0.503), slender=True),
    ]


def stack_laminates(sid, thickness=0.0045, inset=LIP):
    """🪟 The twenty-four hidden laminates of the strapped modules, each a sheet under the glass line 38 mm above its frame's back: 4.5 mm thick and 11 mm inside the frame at 1:50, generalised by the coarser scales."""
    return lbox(sid, "stock", "solar-glass", 0.2, (inset, ML - inset), (0.038 - thickness, 0.038), (-MH + inset, MH - inset), sheet=True, repeat={"count": N_STOCK, "translation": [0, MT, 0]})


def legs(b, top, v0, v1, foot=0.0, prefix="", **extra):
    """🦵 The two pairs of folding legs as bars `2 b` wide on their own bones, from `top` before the pivot to `foot` short of the ground, between `v0` and `v1` across."""
    return [lbox(f"{prefix}{bone}-{side}", bone, "aluminium-anodised", 0.62, (top, LEG_L[k] - foot), (v0, v1), (w - b, w + b), **extra) for k, bone in enumerate(LEG_ID) for side, w in (("right", -LEG_W), ("left", LEG_W))]


def leg_feet():
    """👣 The cast feet 80 x 40 x 15 mm of the four legs."""
    return [lbox(f"{bone}-foot-{side}", bone, "aluminium-anodised", 0.5, (LEG_L[k] - 0.015, LEG_L[k]), (-0.02, 0.02), (w - 0.04, w + 0.04)) for k, bone in enumerate(LEG_ID) for side, w in (("right", -LEG_W), ("left", LEG_W))]


def leg_brackets():
    """🔩 The four hinge brackets on the rails, two 8 mm cheeks each with the leg between them."""
    return [lbox(f"{bone}-bracket-{side}", bone, "aluminium-anodised", 0.6, (0.04, 0.082), (-0.036, -0.002), (w - 0.023, w - 0.015), repeat={"count": 2, "translation": [0, 0, 0.038]}) for bone in RAIL_ID for side, w in (("right", -LEG_W), ("left", LEG_W))]


LEG_PARTS = [f"{bone}-{side}" for bone in LEG_ID for side in ("right", "left")]
FOOT_PARTS = [f"{bone}-foot-{side}" for bone in LEG_ID for side in ("right", "left")]
BRACKET_PARTS = [f"{bone}-bracket-{side}" for bone in RAIL_ID for side in ("right", "left")]


def body_50():
    """🧊 1:50: every board and block of the pallet, twenty-four frames with their laminates, four edge protectors, three strap loops and the loose top module bar by bar with backsheet, junction box, cables and its two slotted rails."""
    out = []
    for k, z in enumerate(SKID_Z):
        out.append(wbox(f"skid-{SIDE[k]}", "pallet", O_PALLET, "pallet-softwood", 0.4, (0, PL), (0, 0.022), z))
    for i, x in enumerate(ROW_X):
        for k, z in enumerate(SKID_Z):
            out.append(wbox(f"block-{ROW[i]}-{SIDE[k]}", "pallet", O_PALLET, "pallet-softwood", 0.36, x, (0.022, 0.1), z))
    for i, x in enumerate(ROW_X):
        out.append(wbox(f"cross-board-{ROW[i]}", "pallet", O_PALLET, "pallet-softwood", 0.44, x, (0.1, 0.122), (-PH, PH)))
    out.append(wbox("deck-boards", "pallet", O_PALLET, "pallet-softwood", 0.48, (0, PL), (0.122, DECK), (-PH, -PH + 0.1), repeat={"count": 7, "translation": [0, 0, r6(DECK_PITCH)]}))
    out += frame_rings("stock-frame", "stock", 0.7, LIP)
    out.append(stack_laminates("stock-laminates"))
    for name, x0, z0, sx, sz in CORNERS:
        out.append(solid(f"protector-{name}", "protectors", "solid-board", 0.52, {"kind": "extrude", "profile": pt(ccw([(z, x) for x, z in corner_plan(x0, z0, sx, sz)])), "plane": "zx", "from": 0.0, "to": STACK_H}))
    out += strap_loops() + strap_girth()
    bar = [(0.0, -MH), (-MT, -MH), (-MT, -MH + FLANGE), (-0.0385, -MH + FLANGE), (-0.0385, -MH + LIP), (0.0, -MH + LIP)]
    out.append(solid("frame-bar-right", "module", "aluminium-anodised", 0.72, {"kind": "extrude", "profile": pt(ccw(bar)), "plane": "yz", "from": 0.0, "to": ML}))
    out.append(solid("frame-bar-left", "module", "aluminium-anodised", 0.72, {"kind": "extrude", "profile": pt(ccw([(v, -w) for v, w in bar])), "plane": "yz", "from": 0.0, "to": ML}))
    end = [(0.0, 0.0), (0.0, -MT), (FLANGE, -MT), (FLANGE, -0.0385), (LIP, -0.0385), (LIP, 0.0)]
    out.append(solid("frame-bar-ridge", "module", "aluminium-anodised", 0.72, {"kind": "extrude", "profile": pt(ccw(end)), "plane": "xy", "from": -MH + LIP, "to": MH - LIP}))
    out.append(solid("frame-bar-eave", "module", "aluminium-anodised", 0.72, {"kind": "extrude", "profile": pt(ccw([(ML - u, v) for u, v in end])), "plane": "xy", "from": -MH + LIP, "to": MH - LIP}))
    out.append(lbox("glass-pane", "module", "solar-glass", 0.24, (LIP, ML - LIP), (-0.0052, -0.002), (-MH + LIP, MH - LIP), sheet=True))
    out.append(lbox("cell-layer", "module", "cell-encapsulant", 0.14, (LIP, ML - LIP), (-0.0062, -0.0052), (-MH + LIP, MH - LIP), sheet=True))
    out.append(lbox("backsheet", "module-back", "backsheet-yellowed", 0.84, (LIP, ML - LIP), (-0.0065, -0.0062), (-MH + LIP, MH - LIP), sheet=True))
    out.append(lbox("junction-box", "module-back", "box-polymer", 0.12, (0.12, 0.235), (-0.0285, -0.0065), (-0.055, 0.055)))
    for sign, name in ((1, "plus"), (-1, "minus")):
        for k, ((u0, w0), (u1, w1)) in enumerate(CABLE):
            out.append(solid(f"cable-{name}-{k}", "module-back", "box-polymer", 0.1, {"kind": "capsule", "p0": [u0, -0.0095, sign * w0], "p1": [u1, -0.0095, sign * w1], "r0": 0.003, "r1": 0.003}, slender=True))
        out.append(solid(f"connector-{name}", "module-back", "box-polymer", 0.1, {"kind": "capsule", "p0": [0.365, -0.0155, sign * 0.20], "p1": [0.315, -0.0155, sign * 0.20], "r0": 0.009, "r1": 0.009}))
    for bone in RAIL_ID:
        out.append(solid(bone, bone, "aluminium-anodised", 0.66, {"kind": "extrude", "profile": pt(RAIL_PROFILE), "plane": "xy", "from": -PH, "to": PH}))
    return out + leg_brackets() + legs(0.015, -0.015, -0.015, 0.015, 0.015) + leg_feet()


def thermal_50():
    """🌡️ 1:50: every surface by reference, the laminate of the top module as its glass and cell shells."""
    out = [ref(f"th-{s}", s, region="pallet-timber") for s in ["skid-right", "skid-centre", "skid-left", "deck-boards"] + [f"cross-board-{r}" for r in ROW] + [f"block-{r}-{s}" for r in ROW for s in SIDE]]
    out += [ref(f"th-stock-frame-{k + 1:02d}", f"stock-frame-{k + 1:02d}", region="stack-frames") for k in range(N_STOCK)]
    out.append({**stack_laminates("th-stock-laminates"), "region": "stack-laminates"})
    out += [ref(f"th-protector-{c[0]}", f"protector-{c[0]}", region="packaging") for c in CORNERS]
    out += [ref(f"th-{s['id']}", s["id"], region="packaging") for s in strap_loops() + strap_girth()]
    out += [ref(f"th-frame-bar-{n}", f"frame-bar-{n}", region="module-frame") for n in ("right", "left", "ridge", "eave")]
    out += [ref(f"th-{b}", b, region="module-frame") for b in RAIL_ID + BRACKET_PARTS + LEG_PARTS + FOOT_PARTS]
    out.append(ref("th-glass-pane", "glass-pane", region="module-glass", layer="glass", sectionFaces=["-v"]))
    out.append(ref("th-cell-layer", "cell-layer", region="module-glass", layer="cells"))
    out.append(ref("th-backsheet", "backsheet", region="module-backsheet", sectionFaces=["+v"]))
    out.append(ref("th-junction-box", "junction-box", region="module-backsheet"))
    for name in ("plus", "minus"):
        out += [ref(f"th-cable-{name}-{k}", f"cable-{name}-{k}", region="module-backsheet") for k in range(3)]
        out.append(ref(f"th-connector-{name}", f"connector-{name}", region="module-backsheet"))
    return out


def mass_marker(sid, bone, member, size, centre):
    """⚖️ A cube at a centre of mass."""
    return lbox(sid, bone, "aluminium-anodised", 0.3, (centre[0] - size / 2, centre[0] + size / 2), (centre[1] - size / 2, centre[1] + size / 2), (-size / 2, size / 2), member=member, part="mass")


def structure_50():
    """🏗️ 1:50: deck boards on cross boards on blocks down to the yard, the frame stack, the four frame bars of the top module and its rails."""
    out = [ref("st-deck-boards", "deck-boards", member="pallet", part="member")]
    out += [ref(f"st-cross-board-{r}", f"cross-board-{r}", member="pallet", part="member") for r in ROW]
    out += [ref(f"st-skid-{s}", f"skid-{s}", member="pallet", part="member") for s in SIDE]
    out += [ref(f"st-block-{r}-{s}", f"block-{r}-{s}", member="pallet", part="joint") for r in ROW for s in SIDE]
    out += [ref(f"st-stock-frame-{k + 1:02d}", f"stock-frame-{k + 1:02d}", member="stock", part="member") for k in range(N_STOCK)]
    out += [ref(f"st-frame-bar-{n}", f"frame-bar-{n}", member="module", part="member") for n in ("right", "left", "ridge", "eave")]
    out += [ref(f"st-{b}", b, member=b, part="member") for b in RAIL_ID]
    out += [ref(f"st-{p}", p, member=p.rsplit("-", 1)[0], part="member") for p in LEG_PARTS]
    out += [ref(f"st-{p}", p, member=p[:9], part="member") for p in FOOT_PARTS]
    out += [ref(f"st-{p}", p, member=p.split("-bracket")[0], part="joint") for p in BRACKET_PARTS]
    out.append(mass_marker("st-stock-mass", "stock", "stock", 0.1, (ML / 2, STACK_H / 2)))
    out.append(mass_marker("st-module-mass", "module", "module", 0.03, (ML / 2, -0.022)))
    return out


def cell_grid(bone, prefix, plan_world, v0, v1, region, z):
    """🔳 The gaps between the 6 x 10 cells 156 mm as texture strokes: in world plan coordinates for the stack; for the top module as swept (u, w) strokes lying on the glass, the gaps along the module as their true 3 mm outline so that they keep a width when the module stands tilted."""
    out = []
    for k, u in enumerate(CELL_U):
        g = line(MX0 + u, -0.4755, MX0 + u, 0.4755) if plan_world else line(u, -0.4755, u, 0.4755)
        out.append(shape(f"{prefix}-row-{k}", bone, "texture", z, False, 0.5, g, region=region, **({} if plan_world else {"solid": sweep(v0, v1)})))
    for k, w in enumerate(CELL_W):
        g = line(MX0 + CELL_ENDS[0], w, MX0 + CELL_ENDS[1], w) if plan_world else rect(CELL_ENDS[0], CELL_ENDS[1], w - 0.0015, w + 0.0015)
        out.append(shape(f"{prefix}-column-{k}", bone, "texture", z, False, 0.5, g, region=region, **({} if plan_world else {"solid": sweep(v0, v1)})))
    return out


def glass_marks():
    """🧽 What fifteen years on a roof left on the glass side: the band of baked-on dirt above the eave bar, where the water stood behind the frame lip, and the four bright bites 70 x 16 mm that the clamps of the old rails scraped blank on the long frame bars."""
    out = [shape("dirt-band", "module", "texture", 5.25, True, 0.34, poly([(ML - LIP, -MH + LIP), (ML - LIP, MH - LIP), (ML - 0.048, MH - LIP), (ML - 0.062, 0.31), (ML - 0.05, 0.12), (ML - 0.068, -0.06), (ML - 0.054, -0.27), (ML - 0.066, -0.42), (ML - 0.05, -MH + LIP)]), solid=sweep(-0.0062, -0.001), **GLASS)]
    for k, u in enumerate(CLAMP_U):
        for side, w in (("right", -MH), ("left", MH - 0.016)):
            out.append(shape(f"clamp-mark-{k}-{side}", "module", "texture", 5.35, True, 1.0, rect(u, u + 0.07, w, w + 0.016), solid=sweep(-0.001, 0.0), **MFRAME))
    return out


def back_marks():
    """🟤 What the years left on the rear: two browned patches of the backsheet behind cells that ran hot, and the paler rectangle where the type label has come off."""
    return [
        shape("browning-a", "module-back", "texture", 6.15, True, 0.7, poly([(0.50, 0.17), (0.56, 0.155), (0.635, 0.165), (0.655, 0.23), (0.62, 0.30), (0.54, 0.31), (0.495, 0.25)]), solid=sweep(-0.0385, -0.0065), **BACK),
        shape("browning-b", "module-back", "texture", 6.15, True, 0.7, poly([(1.13, -0.33), (1.20, -0.345), (1.27, -0.32), (1.285, -0.24), (1.23, -0.175), (1.15, -0.185), (1.115, -0.26)]), solid=sweep(-0.0385, -0.0065), **BACK),
        shape("label-ghost", "module-back", "texture", 6.15, True, 0.92, rect(0.82, 0.96, -0.05, 0.05), solid=sweep(-0.0385, -0.0065), **BACK),
    ]


def protector_scuffs(prefix, a0, a1, base):
    """🩹 The scuffs of an edge protector seen broadside: three short torn strokes where straps and neighbours rubbed."""
    marks = [((0.012, 0.18), (0.034, 0.215)), ((0.02, 0.52), (0.05, 0.545)), ((0.008, 0.80), (0.03, 0.84))]
    return [shape(f"{prefix}-scuff-{k}", "protectors", "texture", 3.1, False, 0.3, line(a0 + p[0] * (a1 - a0) / 0.06, base + p[1], a0 + q[0] * (a1 - a0) / 0.06, base + q[1]), region="packaging") for k, (p, q) in enumerate(marks)]


def module_front(grid, marks=False):
    """🌞 The top module seen from ahead: the eave bar, the two side bars and the glass with its cells on the module bone, the ridge bar on the rear bone so that it hides the edge-on glass on the stack and the glass hides it when the module stands."""
    out = [
        shape("frame-eave", "module", "body", 5, True, 0.72, rect(ML - LIP, ML, -MH, MH), solid=sweep(-MT, 0), **MFRAME),
        shape("frame-side-right", "module", "body", 5, True, 0.72, rect(0, ML, -MH, -MH + LIP), solid=sweep(-MT, -0.0005), **MFRAME),
        shape("frame-side-left", "module", "body", 5, True, 0.72, rect(0, ML, MH - LIP, MH), solid=sweep(-MT, -0.0005), **MFRAME),
        shape("glass-face", "module", "body", 5.2, True, 0.2, rect(LIP, ML - LIP, -MH + LIP, MH - LIP), solid=sweep(-0.0062, -0.002), **GLASS),
    ]
    if grid:
        out += cell_grid("module", "cell", False, -0.0015, -0.0005, "module-glass", 5.3)
    if marks:
        out += glass_marks()
    out.append(shape("frame-ridge", "module-back", "body", 5.5, True, 0.72, rect(0, LIP, -MH, MH), solid=sweep(-MT, 0), **MFRAME))
    return out


def module_plan(grid, cables, marks=False):
    """🔆 The top module seen from above: frame, glass and cells on the module bone, then the rear with flange, yellowed backsheet, junction box and cables on the rear bone, which lies on top on the stack and underneath when the module stands."""
    out = [
        shape("frame-ridge", "module", "body", 5, True, 0.72, rect(0, LIP, -MH, MH), solid=sweep(-MT, 0), **MFRAME),
        shape("frame-eave", "module", "body", 5, True, 0.72, rect(ML - LIP, ML, -MH, MH), solid=sweep(-MT, 0), **MFRAME),
        shape("frame-side-right", "module", "body", 5, True, 0.72, rect(LIP, ML - LIP, -MH, -MH + LIP), solid=sweep(-MT, -0.0005), **MFRAME),
        shape("frame-side-left", "module", "body", 5, True, 0.72, rect(LIP, ML - LIP, MH - LIP, MH), solid=sweep(-MT, -0.0005), **MFRAME),
        shape("glass-face", "module", "body", 5.2, True, 0.2, rect(LIP, ML - LIP, -MH + LIP, MH - LIP), solid=sweep(-0.0062, -0.002), **GLASS),
    ]
    if grid:
        out += cell_grid("module", "cell", False, -0.0015, -0.0005, "module-glass", 5.3)
    if marks:
        out += glass_marks()
    out.append(shape("back-flange", "module-back", "body", 6, True, 0.72, rect(0, ML, -MH, MH), solid=sweep(-MT, -0.0385), **MFRAME))
    out.append(shape("backsheet", "module-back", "body", 6.1, True, 0.84, rect(FLANGE, ML - FLANGE, -MH + FLANGE, MH - FLANGE), solid=sweep(-0.0385, -0.0065), **BACK))
    out.append(shape("junction-box", "module-back", "body", 6.3, True, 0.12, rect(0.12, 0.235, -0.055, 0.055), solid=sweep(-0.0285, -0.0065), region="module-backsheet", material="box-polymer"))
    if marks:
        out += back_marks()
    if cables == "full":
        for sign, name in ((1, "plus"), (-1, "minus")):
            pts = [(0.235, sign * 0.027), (0.703, sign * 0.027), (0.703, sign * 0.203), (0.365, sign * 0.203), (0.365, sign * 0.197), (0.697, sign * 0.197), (0.697, sign * 0.033), (0.235, sign * 0.033)]
            out.append(shape(f"cable-{name}", "module-back", "detail", 6.2, False, 0.1, poly(pts), solid=sweep(-0.0125, -0.0065), region="module-backsheet"))
            out.append(shape(f"connector-{name}", "module-back", "detail", 6.25, True, 0.1, rect(0.306, 0.374, sign * 0.20 - 0.009, sign * 0.20 + 0.009), solid=sweep(-0.0245, -0.0065), region="module-backsheet", material="box-polymer"))
    if cables == "straight":
        for sign, name in ((1, "plus"), (-1, "minus")):
            out.append(shape(f"cable-{name}", "module-back", "detail", 6.2, False, 0.1, rect(0.235, 0.70, sign * 0.03 - 0.003, sign * 0.03 + 0.003), solid=sweep(-0.0125, -0.0065), region="module-backsheet"))
    return out


def rails_swept(z):
    """🛤️ The two rails as swept (u, w) rectangles on their own bones for front and plan."""
    return [shape(bone, bone, "body", z, True, 0.66, rect(0, 0.04, -PH, PH), solid=sweep(-0.04, 0), **MFRAME) for bone in RAIL_ID]


def legs_side(top, v0, v1, foot=0.0):
    """🦵 The right leg of each pair in the side elevation."""
    return [shape(bone, bone, "body", 5.4, True, 0.62, rect(top, LEG_L[k] - foot, v0, v1), **MFRAME) for k, bone in enumerate(LEG_ID)]


def legs_swept(z, b, top, v0, v1, foot=0.0):
    """🦿 The four legs as swept (u, w) rectangles on their own bones for front and plan: bars across the rear when folded, posts under the module when it stands."""
    return [shape(f"{bone}-{side}", bone, "body", z, True, 0.62, rect(top, LEG_L[k] - foot, w - b, w + b), solid=sweep(v0, v1), **MFRAME) for k, bone in enumerate(LEG_ID) for side, w in (("right", -LEG_W), ("left", LEG_W))]


def feet_swept(z):
    """👣 The four cast feet for front and plan."""
    return [shape(f"{bone}-foot-{side}", bone, "detail", z, True, 0.5, rect(LEG_L[k] - 0.015, LEG_L[k], w - 0.04, w + 0.04), solid=sweep(-0.02, 0.02), **MFRAME) for k, bone in enumerate(LEG_ID) for side, w in (("right", -LEG_W), ("left", LEG_W))]


def brackets_swept(z):
    """🔩 The four hinge brackets for front and plan, cheek to cheek."""
    return [shape(f"{bone}-bracket-{side}", bone, "detail", z, True, 0.6, rect(0.04, 0.082, w - 0.023, w + 0.023), solid=sweep(-0.036, -0.002), **MFRAME) for bone in RAIL_ID for side, w in (("right", -LEG_W), ("left", LEG_W))]


def rep_50():
    """🗺️ 1:50 drawings: board by board, frame by frame."""
    e, f, p = [], [], []
    e.append(shape("skid-right", "pallet", "body", 1, True, 0.4, rect(0, PL, -DECK, -0.122), **TIMBER))
    for i, (x0, x1) in enumerate(ROW_X):
        e.append(shape(f"block-{ROW[i]}-right", "pallet", "body", 1, True, 0.36, rect(x0, x1, -0.122, -0.044), **TIMBER))
        e.append(shape(f"cross-board-{ROW[i]}", "pallet", "body", 1.1, True, 0.44, rect(x0, x1, -0.044, -0.022), **TIMBER))
    e.append(shape("deck-board-right", "pallet", "body", 1.2, True, 0.48, rect(0, PL, -0.022, 0), **TIMBER))
    e.append(shape("stack", "stock", "body", 2, True, 0.7, rect(0, ML, 0, STACK_H), **FRAMES))
    for k in range(1, N_STOCK):
        e.append(shape(f"stack-joint-{k:02d}", "stock", "detail", 2.1, False, 0.3, line(0, k * MT, ML, k * MT), region="stack-frames"))
    e.append(shape("protector-rear-right", "protectors", "body", 3, True, 0.52, rect(0.017, 0.077, 0, STACK_H), **PACK))
    e.append(shape("protector-front-right", "protectors", "body", 3, True, 0.52, rect(1.623, 1.683, 0, STACK_H), **PACK))
    e += protector_scuffs("protector-rear-right", 0.017, 0.077, 0) + protector_scuffs("protector-front-right", 1.683, 1.623, 0)
    e.append(shape("girth-right", "straps", "detail", 4, True, 0.22, rect(0.016, 1.684, GIRTH_Y[0] - DECK, GIRTH_Y[1] - DECK), **STRAP))
    for name, xc in zip(("rear", "front"), STRAP_X):
        e.append(shape(f"strap-{name}-right", "straps", "detail", 4.1, True, 0.22, rect(xc - 0.008, xc + 0.008, 0.121 - DECK, STACK_H), **STRAP))
    e.append(shape("frame-side", "module", "body", 5, True, 0.72, rect(0, ML, -MT, 0), regions=["module-frame", "module-glass", "module-backsheet"], material="aluminium-anodised"))
    for bone in RAIL_ID:
        e.append(shape(bone, bone, "body", 5.5, True, 0.66, poly(RAIL_PROFILE), **MFRAME))
        e.append(shape(f"{bone}-bracket", bone, "detail", 5.45, True, 0.6, rect(0.04, 0.082, -0.036, -0.002), **MFRAME))
    e += legs_side(-0.015, -0.015, 0.015, 0.015)
    for k, bone in enumerate(LEG_ID):
        e.append(shape(f"{bone}-foot", bone, "detail", 5.42, True, 0.5, rect(LEG_L[k] - 0.015, LEG_L[k], -0.02, 0.02), **MFRAME))

    for k, (z0, z1) in enumerate(SKID_Z):
        f.append(shape(f"skid-{SIDE[k]}", "pallet", "body", 1, True, 0.4, rect(z0, z1, 0, 0.022), **TIMBER))
        f.append(shape(f"block-front-{SIDE[k]}", "pallet", "body", 1, True, 0.36, rect(z0, z1, 0.022, 0.1), **TIMBER))
    f.append(shape("cross-board-front", "pallet", "body", 1.1, True, 0.44, rect(-PH, PH, 0.1, 0.122), **TIMBER))
    for k in range(7):
        z0 = -PH + k * DECK_PITCH
        f.append(shape(f"deck-board-{k}", "pallet", "body", 1.2, True, 0.48, rect(z0, z0 + 0.1, 0.122, DECK), **TIMBER))
    f.append(shape("stack", "stock", "body", 2, True, 0.7, rect(-MH, MH, DECK, DECK + STACK_H), **FRAMES))
    for k in range(1, N_STOCK):
        f.append(shape(f"stack-joint-{k:02d}", "stock", "detail", 2.1, False, 0.3, line(-MH, DECK + k * MT, MH, DECK + k * MT), region="stack-frames"))
    f.append(shape("protector-front-right", "protectors", "body", 3, True, 0.52, rect(-0.503, -0.443, DECK, DECK + STACK_H), **PACK))
    f.append(shape("protector-front-left", "protectors", "body", 3, True, 0.52, rect(0.443, 0.503, DECK, DECK + STACK_H), **PACK))
    f += protector_scuffs("protector-front-right", -0.503, -0.443, DECK) + protector_scuffs("protector-front-left", 0.503, 0.443, DECK)
    f.append(shape("girth-front", "straps", "detail", 4, True, 0.22, rect(-0.504, 0.504, GIRTH_Y[0], GIRTH_Y[1]), **STRAP))
    for side, zc in (("right", -0.5055), ("left", 0.5055)):
        f.append(shape(f"strap-front-{side}", "straps", "detail", 4.1, False, 0.22, line(zc, 0.122, zc, DECK + STACK_H), region="packaging"))
    f += rails_swept(4.5) + brackets_swept(4.3) + legs_swept(4.2, 0.015, -0.015, -0.015, 0.015, 0.015) + feet_swept(4.25) + module_front(True, True)

    for k, (z0, z1) in enumerate(SKID_Z):
        p.append(shape(f"skid-{SIDE[k]}", "pallet", "body", 0.4, True, 0.4, rect(0, PL, z0, z1), **TIMBER))
    for i, (x0, x1) in enumerate(ROW_X):
        p.append(shape(f"cross-board-{ROW[i]}", "pallet", "body", 0.6, True, 0.44, rect(x0, x1, -PH, PH), **TIMBER))
    for k in range(7):
        z0 = -PH + k * DECK_PITCH
        p.append(shape(f"deck-board-{k}", "pallet", "body", 1, True, 0.48, rect(0, PL, z0, z0 + 0.1), **TIMBER))
    p.append(shape("stack", "stock", "body", 2, True, 0.7, rect(MX0, MX0 + ML, -MH, MH), **FRAMES))
    p.append(shape("stack-glass", "stock", "body", 2.1, True, 0.2, rect(MX0 + LIP, MX0 + ML - LIP, -MH + LIP, MH - LIP), region="stack-laminates", material="solar-glass"))
    p += cell_grid("stock", "stack-cell", True, 0, 0, "stack-laminates", 2.2)
    for name, x0, z0, sx, sz in CORNERS:
        p.append(shape(f"protector-{name}", "protectors", "body", 3, True, 0.52, poly(corner_plan(x0, z0, sx, sz)), **PACK))
    p.append(shape("girth", "straps", "detail", 4, False, 0.22, rect(0.0165, 1.6835, -0.5035, 0.5035), region="packaging"))
    for name, xc in zip(("rear", "front"), STRAP_X):
        p.append(shape(f"strap-{name}-top", "straps", "detail", 4.1, True, 0.22, rect(xc - 0.008, xc + 0.008, -MH, MH), **STRAP))
    p += module_plan(True, "full", True) + rails_swept(7) + brackets_swept(7.1) + legs_swept(7.2, 0.015, -0.015, -0.015, 0.015, 0.015) + feet_swept(7.3)
    return e, f, p


def body_100():
    """🧊 1:100: the pallet with its seven deck boards, each strapped module a hollow ring with a 15 mm wall and its laminate, the edge protectors as L sections at their true 60 x 60 x 8 mm; the top module a hollow frame with laminate, backsheet, junction box and two straight cable runs, the rails plain square bars."""
    out = []
    for k, z in enumerate(SKID_Z):
        out.append(wbox(f"skid-{SIDE[k]}", "pallet", O_PALLET, "pallet-softwood", 0.4, (0, PL), (0, 0.022), z))
    for i, x in enumerate(ROW_X):
        for k, z in enumerate(SKID_Z):
            out.append(wbox(f"block-{ROW[i]}-{SIDE[k]}", "pallet", O_PALLET, "pallet-softwood", 0.36, x, (0.022, 0.1), z))
    for i, x in enumerate(ROW_X):
        out.append(wbox(f"cross-board-{ROW[i]}", "pallet", O_PALLET, "pallet-softwood", 0.44, x, (0.1, 0.122), (-PH, PH)))
    for k in range(7):
        z0 = -PH + k * DECK_PITCH
        out.append(wbox(f"deck-board-{k}", "pallet", O_PALLET, "pallet-softwood", 0.48, (0, PL), (0.122, DECK), (z0, z0 + 0.1)))
    out += frame_rings("stock-module", "stock", 0.7, 0.015)
    out.append(stack_laminates("stock-laminates", 0.006, 0.012))
    for name, x0, z0, sx, sz in CORNERS:
        out.append(solid(f"protector-{name}", "protectors", "solid-board", 0.52, {"kind": "extrude", "profile": pt(ccw([(z, x) for x, z in corner_plan(x0, z0, sx, sz)])), "plane": "zx", "from": 0.0, "to": STACK_H}))
    out += strap_loops() + strap_girth()
    out.append(frame_ring("module-frame", "module", 0.72, -MT, 0.0, LIP))
    out.append(lbox("module-laminate", "module", "solar-glass", 0.2, (LIP, ML - LIP), (-0.0062, -0.002), (-MH + LIP, MH - LIP), sheet=True))
    out.append(lbox("backsheet", "module-back", "backsheet-yellowed", 0.84, (LIP, ML - LIP), (-0.0065, -0.0062), (-MH + LIP, MH - LIP), sheet=True))
    out.append(lbox("junction-box", "module-back", "box-polymer", 0.12, (0.12, 0.235), (-0.0285, -0.0065), (-0.055, 0.055)))
    for sign, name in ((1, "plus"), (-1, "minus")):
        out.append(solid(f"cable-{name}", "module-back", "box-polymer", 0.1, {"kind": "capsule", "p0": [0.235, -0.0095, sign * 0.03], "p1": [0.70, -0.0095, sign * 0.03], "r0": 0.003, "r1": 0.003}, slender=True))
    for bone in RAIL_ID:
        out.append(lbox(bone, bone, "aluminium-anodised", 0.66, (0, 0.04), (-0.04, 0), (-PH, PH)))
    return out + legs(0.015, -0.022, -0.015, 0.015)


def thermal_100():
    """🌡️ 1:100: the surfaces by reference and the twenty-four hidden laminates as sheets inside the rings."""
    out = [ref(f"th-{s}", s, region="pallet-timber") for s in ["skid-right", "skid-centre", "skid-left"] + [f"deck-board-{k}" for k in range(7)] + [f"cross-board-{r}" for r in ROW] + [f"block-{r}-{s}" for r in ROW for s in SIDE]]
    out += [ref(f"th-stock-module-{k + 1:02d}", f"stock-module-{k + 1:02d}", region="stack-frames") for k in range(N_STOCK)]
    out.append({**stack_laminates("th-stack-laminates", 0.006, 0.012), "region": "stack-laminates"})
    out += [ref(f"th-protector-{c[0]}", f"protector-{c[0]}", region="packaging") for c in CORNERS]
    out += [ref(f"th-{s['id']}", s["id"], region="packaging") for s in strap_loops() + strap_girth()]
    out.append(ref("th-module-frame", "module-frame", region="module-frame"))
    out += [ref(f"th-{b}", b, region="module-frame") for b in RAIL_ID + LEG_PARTS]
    out.append(ref("th-module-laminate", "module-laminate", region="module-glass", sectionFaces=["-v"]))
    out.append(ref("th-backsheet", "backsheet", region="module-backsheet", sectionFaces=["+v"]))
    out.append(ref("th-junction-box", "junction-box", region="module-backsheet"))
    out += [ref(f"th-cable-{n}", f"cable-{n}", region="module-backsheet") for n in ("plus", "minus")]
    return out


def structure_100():
    """🏗️ 1:100: the deck plate on cross boards and blocks, the stack as one column block, the hollow frame of the top module and its rails."""
    out = [ref(f"st-deck-board-{k}", f"deck-board-{k}", member="pallet", part="member") for k in range(7)]
    out += [ref(f"st-cross-board-{r}", f"cross-board-{r}", member="pallet", part="member") for r in ROW]
    out += [ref(f"st-skid-{s}", f"skid-{s}", member="pallet", part="member") for s in SIDE]
    out += [ref(f"st-block-{r}-{s}", f"block-{r}-{s}", member="pallet", part="joint") for r in ROW for s in SIDE]
    out.append(lbox("st-stack", "stock", "aluminium-anodised", 0.6, (0, ML), (0, STACK_H), (-MH, MH), member="stock", part="member"))
    out.append(ref("st-module-frame", "module-frame", member="module", part="member"))
    out += [ref(f"st-{b}", b, member=b, part="member") for b in RAIL_ID]
    out += [ref(f"st-{p}", p, member=p.rsplit("-", 1)[0], part="member") for p in LEG_PARTS]
    out.append(mass_marker("st-stock-mass", "stock", "stock", 0.1, (ML / 2, STACK_H / 2)))
    out.append(mass_marker("st-module-mass", "module", "module", 0.03, (ML / 2, -0.022)))
    return out


def rep_100():
    """🗺️ 1:100 drawings: the seven deck boards one band with a stroke in each of the six gaps in front and plan, every module joint still a line, the edge protectors filled legs."""
    e, f, p = [], [], []
    e.append(shape("skid-right", "pallet", "body", 1, True, 0.4, rect(0, PL, -DECK, -0.122), **TIMBER))
    for i, (x0, x1) in enumerate(ROW_X):
        e.append(shape(f"block-{ROW[i]}-right", "pallet", "body", 1, True, 0.36, rect(x0, x1, -0.122, -0.044), **TIMBER))
        e.append(shape(f"cross-board-{ROW[i]}", "pallet", "body", 1.1, True, 0.44, rect(x0, x1, -0.044, -0.022), **TIMBER))
    e.append(shape("deck-board-right", "pallet", "body", 1.2, True, 0.48, rect(0, PL, -0.022, 0), **TIMBER))
    e.append(shape("stack", "stock", "body", 2, True, 0.7, rect(0, ML, 0, STACK_H), **FRAMES))
    for k in range(1, N_STOCK):
        e.append(shape(f"stack-joint-{k:02d}", "stock", "detail", 2.1, False, 0.3, line(0, k * MT, ML, k * MT), region="stack-frames"))
    e.append(shape("protector-rear-right", "protectors", "body", 3, True, 0.52, rect(0.017, 0.077, 0, STACK_H), **PACK))
    e.append(shape("protector-front-right", "protectors", "body", 3, True, 0.52, rect(1.623, 1.683, 0, STACK_H), **PACK))
    e.append(shape("girth-right", "straps", "detail", 4, True, 0.22, rect(0.016, 1.684, GIRTH_Y[0] - DECK, GIRTH_Y[1] - DECK), **STRAP))
    for name, xc in zip(("rear", "front"), STRAP_X):
        e.append(shape(f"strap-{name}-right", "straps", "detail", 4.1, True, 0.22, rect(xc - 0.008, xc + 0.008, 0.121 - DECK, STACK_H), **STRAP))
    e.append(shape("frame-side", "module", "body", 5, True, 0.72, rect(0, ML, -MT, 0), regions=["module-frame", "module-glass", "module-backsheet"], material="aluminium-anodised"))
    for bone in RAIL_ID:
        e.append(shape(bone, bone, "body", 5.5, True, 0.66, rect(0, 0.04, -0.04, 0), **MFRAME))
    e += legs_side(-0.022, -0.015, 0.015)

    for k, (z0, z1) in enumerate(SKID_Z):
        f.append(shape(f"skid-{SIDE[k]}", "pallet", "body", 1, True, 0.4, rect(z0, z1, 0, 0.022), **TIMBER))
        f.append(shape(f"block-front-{SIDE[k]}", "pallet", "body", 1, True, 0.36, rect(z0, z1, 0.022, 0.1), **TIMBER))
    f.append(shape("cross-board-front", "pallet", "body", 1.1, True, 0.44, rect(-PH, PH, 0.1, 0.122), **TIMBER))
    f.append(shape("deck-ends", "pallet", "body", 1.2, True, 0.48, rect(-PH, PH, 0.122, DECK), **TIMBER))
    for k in range(1, 7):
        zc = -PH + k * DECK_PITCH - 0.026
        f.append(shape(f"deck-gap-{k}", "pallet", "detail", 1.3, False, 0.2, line(zc, 0.122, zc, DECK), region="pallet-timber"))
    f.append(shape("stack", "stock", "body", 2, True, 0.7, rect(-MH, MH, DECK, DECK + STACK_H), **FRAMES))
    for k in range(1, N_STOCK):
        f.append(shape(f"stack-joint-{k:02d}", "stock", "detail", 2.1, False, 0.3, line(-MH, DECK + k * MT, MH, DECK + k * MT), region="stack-frames"))
    f.append(shape("protector-front-right", "protectors", "body", 3, True, 0.52, rect(-0.503, -0.443, DECK, DECK + STACK_H), **PACK))
    f.append(shape("protector-front-left", "protectors", "body", 3, True, 0.52, rect(0.443, 0.503, DECK, DECK + STACK_H), **PACK))
    f.append(shape("girth-front", "straps", "detail", 4, True, 0.22, rect(-0.504, 0.504, GIRTH_Y[0], GIRTH_Y[1]), **STRAP))
    for side, zc in (("right", -0.5055), ("left", 0.5055)):
        f.append(shape(f"strap-front-{side}", "straps", "detail", 4.1, False, 0.22, line(zc, 0.122, zc, DECK + STACK_H), region="packaging"))
    f += rails_swept(4.5) + legs_swept(4.2, 0.015, -0.022, -0.015, 0.015) + module_front(True)

    p.append(shape("deck", "pallet", "body", 1, True, 0.48, rect(0, PL, -PH, PH), **TIMBER))
    for k in range(1, 7):
        zc = -PH + k * DECK_PITCH - 0.026
        p.append(shape(f"deck-gap-{k}", "pallet", "detail", 1.3, False, 0.2, line(0, zc, PL, zc), region="pallet-timber"))
    p.append(shape("stack", "stock", "body", 2, True, 0.7, rect(MX0, MX0 + ML, -MH, MH), **FRAMES))
    p.append(shape("stack-glass", "stock", "body", 2.1, True, 0.2, rect(MX0 + LIP, MX0 + ML - LIP, -MH + LIP, MH - LIP), region="stack-laminates", material="solar-glass"))
    p += cell_grid("stock", "stack-cell", True, 0, 0, "stack-laminates", 2.2)
    for name, x0, z0, sx, sz in CORNERS:
        p.append(shape(f"protector-{name}", "protectors", "body", 3, True, 0.52, poly(corner_plan(x0, z0, sx, sz)), **PACK))
    p.append(shape("girth", "straps", "detail", 4, False, 0.22, rect(0.0165, 1.6835, -0.5035, 0.5035), region="packaging"))
    for name, xc in zip(("rear", "front"), STRAP_X):
        p.append(shape(f"strap-{name}-top", "straps", "detail", 4.1, True, 0.22, rect(xc - 0.008, xc + 0.008, -MH, MH), **STRAP))
    p += module_plan(True, "straight") + rails_swept(7) + legs_swept(7.2, 0.015, -0.022, -0.015, 0.015)
    return e, f, p


def body_200():
    """🧊 1:200: an upper plate on nine feet, the strapped stack one block, the top module a front and a rear half, the rails square bars, the straps their visible runs."""
    out = [wbox("upper-plate", "pallet", O_PALLET, "pallet-softwood", 0.46, (0, PL), (0.1, DECK), (-PH, PH))]
    for i, x in enumerate(ROW_X):
        for k, z in enumerate(SKID_Z):
            out.append(wbox(f"foot-{ROW[i]}-{SIDE[k]}", "pallet", O_PALLET, "pallet-softwood", 0.38, x, (0, 0.1), z))
    out.append(lbox("stock-block", "stock", "aluminium-anodised", 0.7, (0, ML), (0, STACK_H), (-MH, MH)))
    out += strap_loops(sides_only=True) + strap_girth()
    out.append(lbox("module-front", "module", "solar-glass", 0.22, (0, ML), (-0.02, 0), (-MH, MH), sheet=True))
    out.append(lbox("module-rear", "module-back", "backsheet-yellowed", 0.8, (0, ML), (-MT, -0.02), (-MH, MH), sheet=True))
    for bone in RAIL_ID:
        out.append(lbox(bone, bone, "aluminium-anodised", 0.66, (0, 0.04), (-0.04, 0), (-PH, PH)))
    return out + legs(0.02, -0.022, -0.02, 0.02)


def thermal_200():
    """🌡️ 1:200: the masses by reference, the hidden laminates as sheets in the block, the frame of the top module as a hollow ring around its two halves."""
    out = [ref("th-upper-plate", "upper-plate", region="pallet-timber")]
    out += [ref(f"th-foot-{r}-{s}", f"foot-{r}-{s}", region="pallet-timber") for r in ROW for s in SIDE]
    out.append(ref("th-stock-block", "stock-block", region="stack-frames"))
    out.append({**stack_laminates("th-stack-laminates", 0.008, 0.015), "region": "stack-laminates"})
    out += [ref(f"th-{s['id']}", s["id"], region="packaging") for s in strap_loops(sides_only=True) + strap_girth()]
    out.append(ref("th-module-front", "module-front", region="module-glass", sectionFaces=["-v"]))
    out.append(ref("th-module-rear", "module-rear", region="module-backsheet", sectionFaces=["+v"]))
    out += [ref(f"th-{b}", b, region="module-frame") for b in RAIL_ID + LEG_PARTS]
    return out


def structure_200():
    """🏗️ 1:200: plate on feet, the stack block, the top module as one 40 mm panel and its rails."""
    out = [ref("st-upper-plate", "upper-plate", member="pallet", part="member")]
    out += [ref(f"st-foot-{r}-{s}", f"foot-{r}-{s}", member="pallet", part="joint") for r in ROW for s in SIDE]
    out.append(ref("st-stock-block", "stock-block", member="stock", part="member"))
    out.append(lbox("st-module", "module", "aluminium-anodised", 0.6, (0, ML), (-MT, 0), (-MH, MH), sheet=True, member="module", part="member"))
    out += [ref(f"st-{b}", b, member=b, part="member") for b in RAIL_ID]
    out += [ref(f"st-{p}", p, member=p.rsplit("-", 1)[0], part="member") for p in LEG_PARTS]
    out.append(mass_marker("st-stock-mass", "stock", "stock", 0.1, (ML / 2, STACK_H / 2)))
    out.append(mass_marker("st-module-mass", "module", "module", 0.03, (ML / 2, -0.02)))
    return out


def rep_200():
    """🗺️ 1:200 drawings: plate on feet, the stack with a line every fourth module, strokes for the straps."""
    e, f, p = [], [], []
    e.append(shape("upper-plate", "pallet", "body", 1.2, True, 0.46, rect(0, PL, -0.044, 0), **TIMBER))
    for i, (x0, x1) in enumerate(ROW_X):
        e.append(shape(f"foot-{ROW[i]}-right", "pallet", "body", 1, True, 0.38, rect(x0, x1, -DECK, -0.044), **TIMBER))
    e.append(shape("stack", "stock", "body", 2, True, 0.7, rect(0, ML, 0, STACK_H), **FRAMES))
    for k in range(1, 6):
        e.append(shape(f"stack-joint-{k}", "stock", "detail", 2.1, False, 0.3, line(0, k * 0.16, ML, k * 0.16), region="stack-frames"))
    e.append(shape("girth-right", "straps", "detail", 4, False, 0.22, line(0.016, 0.65 - DECK, 1.684, 0.65 - DECK), region="packaging"))
    for name, xc in zip(("rear", "front"), STRAP_X):
        e.append(shape(f"strap-{name}-right", "straps", "detail", 4.1, False, 0.22, line(xc, 0.122 - DECK, xc, STACK_H), region="packaging"))
    e.append(shape("module-side", "module", "body", 5, True, 0.72, rect(0, ML, -MT, 0), regions=["module-frame", "module-glass", "module-backsheet"], material="aluminium-anodised"))
    for bone in RAIL_ID:
        e.append(shape(bone, bone, "body", 5.5, True, 0.66, rect(0, 0.04, -0.04, 0), **MFRAME))
    e += legs_side(-0.022, -0.02, 0.02)

    f.append(shape("upper-plate", "pallet", "body", 1.2, True, 0.46, rect(-PH, PH, 0.1, DECK), **TIMBER))
    for k, (z0, z1) in enumerate(SKID_Z):
        f.append(shape(f"foot-front-{SIDE[k]}", "pallet", "body", 1, True, 0.38, rect(z0, z1, 0, 0.1), **TIMBER))
    f.append(shape("stack", "stock", "body", 2, True, 0.7, rect(-MH, MH, DECK, DECK + STACK_H), **FRAMES))
    for k in range(1, 6):
        f.append(shape(f"stack-joint-{k}", "stock", "detail", 2.1, False, 0.3, line(-MH, DECK + k * 0.16, MH, DECK + k * 0.16), region="stack-frames"))
    f.append(shape("girth-front", "straps", "detail", 4, False, 0.22, line(-0.504, 0.65, 0.504, 0.65), region="packaging"))
    for side, zc in (("right", -0.5055), ("left", 0.5055)):
        f.append(shape(f"strap-front-{side}", "straps", "detail", 4.1, False, 0.22, line(zc, 0.122, zc, DECK + STACK_H), region="packaging"))
    f += rails_swept(4.5) + legs_swept(4.2, 0.02, -0.022, -0.02, 0.02)
    f.append(shape("glass-face", "module", "body", 5.2, True, 0.22, rect(0, ML, -MH, MH), solid=sweep(-0.02, 0), **GLASS))
    f.append(shape("ridge-end", "module-back", "body", 5.5, True, 0.72, rect(0, 0.03, -MH, MH), solid=sweep(-MT, 0), **MFRAME))

    p.append(shape("upper-plate", "pallet", "body", 1, True, 0.46, rect(0, PL, -PH, PH), **TIMBER))
    p.append(shape("stack-top", "stock", "body", 2, True, 0.3, rect(MX0, MX0 + ML, -MH, MH), regions=["stack-frames", "stack-laminates"], material="solar-glass"))
    p.append(shape("girth", "straps", "detail", 4, False, 0.22, rect(0.0165, 1.6835, -0.5035, 0.5035), region="packaging"))
    for name, xc in zip(("rear", "front"), STRAP_X):
        p.append(shape(f"strap-{name}-top", "straps", "detail", 4.1, False, 0.22, line(xc, -MH, xc, MH), region="packaging"))
    p.append(shape("glass-face", "module", "body", 5.2, True, 0.22, rect(0, ML, -MH, MH), solid=sweep(-0.02, 0), **GLASS))
    p.append(shape("back-face", "module-back", "body", 6, True, 0.8, rect(0, ML, -MH, MH), solid=sweep(-MT, -0.02), **BACK))
    p.append(shape("junction-box", "module-back", "body", 6.3, True, 0.12, rect(0.12, 0.235, -0.055, 0.055), solid=sweep(-MT, -0.02), region="module-backsheet", material="box-polymer"))
    p += rails_swept(7) + legs_swept(7.2, 0.02, -0.022, -0.02, 0.02)
    return e, f, p


PALLET_SIDE_500 = [(0, -DECK), (0.145, -DECK), (0.145, -0.044), (0.7775, -0.044), (0.7775, -DECK), (0.9225, -DECK), (0.9225, -0.044), (1.555, -0.044), (1.555, -DECK), (PL, -DECK), (PL, 0), (0, 0)]
WIDE = 0.075


def body_500():
    """🧊 1:500: the pallet one body with its two side openings, the stack one block, the top module widened from 40 to 75 mm as a front and a rear half that take the rails in."""
    return [
        solid("pallet-mass", "pallet", "pallet-softwood", 0.42, {"kind": "extrude", "profile": pt(PALLET_SIDE_500), "plane": "xy", "from": -PH, "to": PH}),
        lbox("stack-mass", "stock", "aluminium-anodised", 0.7, (0, ML), (0, STACK_H), (-MH, MH)),
        lbox("module-front", "module", "solar-glass", 0.22, (0, ML), (-WIDE / 2, 0), (-MH, MH), sheet=True),
        lbox("module-rear", "module-back", "backsheet-yellowed", 0.8, (0, ML), (-WIDE, -WIDE / 2), (-MH, MH), sheet=True),
        *legs(WIDE / 2, -0.015, -0.015, WIDE - 0.015),
    ]


def thermal_500():
    """🌡️ 1:500: the four masses by reference, the hidden laminates, the true frame ring of the top module and the four visible strap runs at their true section."""
    out = [ref("th-pallet-mass", "pallet-mass", region="pallet-timber"), ref("th-stack-mass", "stack-mass", region="stack-frames")]
    out.append({**stack_laminates("th-stack-laminates", 0.01, 0.02), "region": "stack-laminates"})
    for s in strap_loops(sides_only=True):
        out.append({**s, "id": f"th-{s['id']}", "region": "packaging"})
    out.append(ref("th-module-front", "module-front", region="module-glass", sectionFaces=["-v"]))
    out.append(ref("th-module-rear", "module-rear", region="module-backsheet", sectionFaces=["+v"]))
    out.append({**frame_ring("th-module-frame", "module", 0.72, -MT, 0.0, LIP), "region": "module-frame"})
    out += [{**s, "region": "module-frame"} for s in legs(0.015, 0.0, -0.015, 0.015, prefix="th-", slender=True) if s["bone"] == "leg-upper"]
    out += [ref(f"th-{p}", p, region="module-frame") for p in LEG_PARTS[2:]]
    return out


def structure_500():
    """🏗️ 1:500: pallet, stack and the widened module as three members, the rails as slender bars at their true section."""
    out = [ref("st-pallet-mass", "pallet-mass", member="pallet", part="member"), ref("st-stack-mass", "stack-mass", member="stock", part="member")]
    out.append(lbox("st-module", "module", "aluminium-anodised", 0.6, (0, ML), (-WIDE, 0), (-MH, MH), member="module", part="member"))
    for bone in RAIL_ID:
        out.append(lbox(f"st-{bone}", bone, "aluminium-anodised", 0.66, (0, 0.04), (-0.04, 0), (-PH, PH), slender=True, member=bone, part="member"))
    out += [{**s, "member": s["bone"], "part": "member"} for s in legs(0.015, 0.0, -0.015, 0.015, prefix="st-", slender=True)]
    out.append(mass_marker("st-stock-mass", "stock", "stock", 0.1, (ML / 2, STACK_H / 2)))
    return out


def rep_500():
    """🗺️ 1:500 drawings: three filled shapes per view."""
    e, f, p = [], [], []
    every = ["module-frame", "module-glass", "module-backsheet"]
    e.append(shape("pallet-side", "pallet", "body", 1, True, 0.42, poly(PALLET_SIDE_500), **TIMBER))
    e.append(shape("stack", "stock", "body", 2, True, 0.7, rect(0, ML, 0, STACK_H), regions=["stack-frames", "packaging"], material="aluminium-anodised"))
    e.append(shape("module-side", "module", "body", 5, True, 0.5, rect(0, ML, -WIDE, 0), regions=every, material="aluminium-anodised"))
    e += [{**leg, "z": 4.5} for leg in legs_side(-0.015, -0.015, WIDE - 0.015)]
    f += legs_swept(4.5, WIDE / 2, -0.015, -0.015, WIDE - 0.015)
    f.append(shape("pallet-front", "pallet", "body", 1, True, 0.42, rect(-PH, PH, 0, DECK), **TIMBER))
    f.append(shape("stack", "stock", "body", 2, True, 0.7, rect(-MH, MH, DECK, DECK + STACK_H), regions=["stack-frames", "packaging"], material="aluminium-anodised"))
    f.append(shape("glass-face", "module", "body", 5.2, True, 0.22, rect(0, ML, -MH, MH), solid=sweep(-WIDE / 2, 0), **GLASS))
    f.append(shape("ridge-end", "module-back", "body", 5.5, True, 0.5, rect(0, WIDE, -MH, MH), solid=sweep(-WIDE, 0), **MFRAME))
    p.append(shape("pallet-top", "pallet", "body", 1, True, 0.46, rect(0, PL, -PH, PH), **TIMBER))
    p.append(shape("stack-top", "stock", "body", 2, True, 0.3, rect(MX0, MX0 + ML, -MH, MH), regions=["stack-frames", "stack-laminates", "packaging"], material="solar-glass"))
    p.append(shape("glass-face", "module", "body", 5.2, True, 0.22, rect(0, ML, -MH, MH), solid=sweep(-WIDE / 2, 0), **GLASS))
    p.append(shape("back-face", "module-back", "body", 6, True, 0.8, rect(0, ML, -MH, MH), solid=sweep(-WIDE, -WIDE / 2), regions=["module-backsheet", "module-frame"], material="backsheet-yellowed"))
    p += legs_swept(4.5, WIDE / 2, -0.015, -0.015, WIDE - 0.015)
    return e, f, p


PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.25},
    500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25},
}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

REP_DECISIONS = {
    50: {
        "silhouette": T("Side elevation: the one-way pallet 1700 x 144 mm (34 x 2.9 mm on paper) with skid, three blocks, cross-board ends and the outer deck board, the two fork openings open; on it twenty-four frames of 40 mm (0.8 mm each) between two edge protectors, the girth strap and two vertical straps, and on top the loose twenty-fifth module lying face down with its two slotted rails. Front: the pallet end with seven deck-board ends, the 990 mm frame ends and the rails. Plan: the rear of the top module with flange, yellowed backsheet, junction box and both cables under the two rails.", "Seitenansicht: die Einwegpalette 1700 x 144 mm (auf Papier 34 x 2,9 mm) mit Kufe, drei Klötzen, Querbrettenden und äußerem Deckbrett, die zwei Gabelöffnungen offen; darauf vierundzwanzig Rahmen von 40 mm (je 0,8 mm) zwischen zwei Kantenschutzwinkeln, das Gurtband und zwei senkrechte Bänder, obenauf das lose fünfundzwanzigste Modul mit der Glasseite nach unten und seinen zwei Nutschienen. Vorderansicht: das Palettenende mit sieben Deckbrettenden, die 990 mm breiten Rahmenenden und die Schienen. Draufsicht: die Rückseite des obersten Moduls mit Flansch, vergilbter Rückseitenfolie, Anschlussdose und beiden Kabeln unter den zwei Schienen."),
        "retained": T("Every frame joint, every board and block, the folding legs with hinge bracket and cast foot, the edge protectors 60 x 60 x 8 mm, the 16 mm straps, the rail slot, the 6 x 10 cell grid of the glass side (seen when the module stands on its legs and on the uncovered stack), junction box 115 x 110 mm and the two 1 m cables with their connectors. The traces of use: the band of baked-on dirt above the eave bar of the glass, four bright bites 70 mm long on the long frame bars where the clamps of the old roof rails sat, two browned patches and the pale ghost of the lost type label on the yellowed backsheet, three scuffs on every edge protector.", "Jede Rahmenfuge, jedes Brett und jeder Klotz, die Klappbeine mit Gelenkwinkel und Gussfuß, die Kantenschutzwinkel 60 x 60 x 8 mm, die 16-mm-Bänder, die Schienennut, das Zellraster 6 x 10 der Glasseite (sichtbar, wenn das Modul auf seinen Beinen steht, und auf dem freigelegten Stapel), Anschlussdose 115 x 110 mm und die zwei 1 m langen Kabel mit ihren Steckern. Die Gebrauchsspuren: das eingebrannte Schmutzband über dem Traufstab des Glases, vier blanke, 70 mm lange Klemmenabdrücke auf den langen Rahmenstäben, wo die Klemmen der alten Dachschienen saßen, zwei gebräunte Flecken und der helle Schatten des verlorenen Typenschilds auf der vergilbten Rückseitenfolie, drei Scheuerstellen an jedem Kantenschutzwinkel."),
        "merged": T("The twenty-four strapped frames are one closed shape with twenty-three joint lines in each elevation.", "Die vierundzwanzig umreiften Rahmen sind in jeder Ansicht eine geschlossene Form mit dreiundzwanzig Fugenlinien."),
        "omitted": T("Busbars and cell corners, frame screws and drain holes, the rail bolts, nails of the pallet and strap seals.", "Sammelschienen und Zellecken, Rahmenschrauben und Entwässerungslöcher, die Schienenschrauben, Palettennägel und Bandverschlüsse."),
        "thinElements": T("The 1 mm straps are filled 16 mm strips (0.32 mm) seen broadside, single strokes seen edge-on and an outline at the centre line in plan; cables are the outline of their 6 mm sheath in the 0.18 mm pen, which closes to one 0.3 mm line; cell gaps of 3 mm are 0.1 mm texture strokes; the clamp bites cover the 11 mm frame lip and 5 mm of the glass edge so that they stay white between their outlines.", "Die 1-mm-Bänder sind breit gesehen gefüllte 16-mm-Streifen (0,32 mm), hochkant einzelne Striche und in der Draufsicht eine Kontur auf der Mittellinie; Kabel sind die Kontur ihres 6-mm-Mantels in der 0,18-mm-Feder, die sich zu einer 0,3-mm-Linie schließt; die 3-mm-Zellfugen sind 0,1-mm-Texturstriche; die Klemmenabdrücke bedecken die 11-mm-Rahmenlippe und 5 mm des Glasrands, damit sie zwischen ihren Konturen weiß bleiben."),
        "hatching": T("None; glass and backsheet are told apart by tone. The laminate is opaque and drawn as a body, not as glazing.", "Keine; Glas und Rückseitenfolie unterscheiden sich im Ton. Das Laminat ist undurchsichtig und als Körper gezeichnet, nicht als Verglasung."),
        "styles": T("Outline 0.35 mm, joints, straps and cables 0.18 mm, cell grid 0.1 mm; anodised aluminium 0.66 to 0.72, glass 0.2, yellowed backsheet 0.84, timber 0.36 to 0.48, solid board 0.52, straps and junction box 0.1 to 0.22.", "Kontur 0,35 mm, Fugen, Bänder und Kabel 0,18 mm, Zellraster 0,1 mm; eloxiertes Aluminium 0,66 bis 0,72, Glas 0,2, vergilbte Rückseitenfolie 0,84, Holz 0,36 bis 0,48, Vollpappe 0,52, Bänder und Anschlussdose 0,1 bis 0,22."),
        "overlays": T("Pallet, strapped stack, packaging, the glass side of the top module, its rear and each rail are separate cells; front and plan of the top module are swept profiles of its own frame, so they turn with it; the two leg pairs unfold on their own bones.", "Palette, umreifter Stapel, Verpackung, die Glasseite des obersten Moduls, seine Rückseite und jede Schiene sind eigene Zellen; Vorderansicht und Draufsicht des obersten Moduls sind gezogene Profile in seinem eigenen Achsenkreuz und drehen daher mit ihm; die zwei Beinpaare klappen auf eigenen Knochen aus."),
    },
    100: {
        "silhouette": T("Pallet 17 x 1.4 mm with skid, blocks, cross boards and seven deck boards (in front and plan one band with a stroke in each 52 mm gap, which between two 0.25 mm outlines would leave 0.09 mm at 1:150), the stack of twenty-four frames 16.5 x 9.6 mm with every joint (0.4 mm apart), girth strap and two vertical straps, the top module a 0.4 mm bar under two 0.4 mm rail squares.", "Palette 17 x 1,4 mm mit Kufe, Klötzen, Querbrettern und sieben Deckbrettern (in Vorderansicht und Draufsicht ein Band mit einem Strich in jeder 52-mm-Fuge, die zwischen zwei 0,25-mm-Konturen bei 1:150 nur 0,09 mm ließe), der Stapel aus vierundzwanzig Rahmen 16,5 x 9,6 mm mit jeder Fuge (Abstand 0,4 mm), Gurtband und zwei senkrechte Bänder, das oberste Modul ein 0,4-mm-Balken unter zwei 0,4-mm-Schienenquadraten."),
        "retained": T("Fork openings, every module joint, the straps, the cell grid, junction box, one straight run of each cable and the four folding legs as plain bars.", "Gabelöffnungen, jede Modulfuge, die Bänder, das Zellraster, Anschlussdose, je ein gerader Kabelstrang und die vier Klappbeine als glatte Stäbe."),
        "merged": T("The strapped frames are one closed shape with every joint; the rail slot is closed; the laminate of the top module is one sheet.", "Die umreiften Rahmen sind eine geschlossene Form mit jeder Fuge; die Schienennut ist geschlossen; das Laminat des obersten Moduls ist eine Scheibe."),
        "omitted": T("Connectors, the back flange, hinge brackets and feet of the legs, the second and third run of each cable, and every trace of use drawn at 1:50 (dirt band, clamp bites, browned patches, label ghost, scuffs).", "Stecker, der hintere Flansch, Gelenkwinkel und Füße der Beine, der zweite und dritte Strang jedes Kabels und alle bei 1:50 gezeichneten Gebrauchsspuren (Schmutzband, Klemmenabdrücke, gebräunte Flecken, Etikettenschatten, Scheuerstellen)."),
        "thinElements": T("Straps as filled 16 mm strips (0.16 mm) in the 0.13 mm detail pen, strokes where seen edge-on; the 6 mm cables are their own outline in the same pen, which closes to one 0.19 mm line.", "Bänder als gefüllte 16-mm-Streifen (0,16 mm) in der 0,13-mm-Detailfeder, hochkant als Striche; die 6-mm-Kabel ihre eigene Kontur in derselben Feder, die sich zu einer 0,19-mm-Linie schließt."),
        "hatching": T("None.", "Keine."),
        "styles": T("Outline 0.25 mm, joints and straps 0.13 mm, cell grid 0.1 mm; tones as at 1:50.", "Kontur 0,25 mm, Fugen und Bänder 0,13 mm, Zellraster 0,1 mm; Töne wie bei 1:50."),
        "overlays": T("Cells as at 1:50; the four edge protectors are filled 60 mm legs (0.6 mm) on their own bone.", "Zellen wie bei 1:50; die vier Kantenschutzwinkel sind gefüllte 60-mm-Schenkel (0,6 mm) auf ihrem eigenen Knochen."),
    },
    200: {
        "silhouette": T("Pallet 8.5 x 0.7 mm as an upper plate on feet with both fork openings, the stack 8.25 x 4.8 mm with a line every fourth module, the top module a 0.2 mm bar with two 0.2 mm rail squares on it.", "Palette 8,5 x 0,7 mm als obere Platte auf Füßen mit beiden Gabelöffnungen, der Stapel 8,25 x 4,8 mm mit einer Linie nach jedem vierten Modul, das oberste Modul ein 0,2-mm-Balken mit zwei 0,2-mm-Schienenquadraten darauf."),
        "retained": T("Overall size, fork openings, the loose top module with its rails and folding legs, the dark glass side and the pale rear in plan and front, the junction box as a 0.55 mm square.", "Gesamtgröße, Gabelöffnungen, das lose oberste Modul mit seinen Schienen und Klappbeinen, die dunkle Glasseite und die helle Rückseite in Draufsicht und Vorderansicht, die Anschlussdose als 0,55-mm-Quadrat."),
        "merged": T("Deck and cross boards are one 44 mm plate, block and skid one foot; the twenty-four modules are one block with five lines for six groups of four; frame and laminate of the top module are one panel.", "Deck- und Querbretter sind eine 44-mm-Platte, Klotz und Kufe ein Fuß; die vierundzwanzig Module sind ein Block mit fünf Linien für sechs Vierergruppen; Rahmen und Laminat des obersten Moduls sind eine Tafel."),
        "omitted": T("Edge protectors, cables, cell grid, single module joints.", "Kantenschutzwinkel, Kabel, Zellraster, einzelne Modulfugen."),
        "thinElements": T("The 16 mm straps (0.08 mm) are single strokes in the 0.1 mm detail pen; the 30 mm legs are widened to 40 mm (0.2 mm).", "Die 16-mm-Bänder (0,08 mm) sind einzelne Striche in der 0,1-mm-Detailfeder; die 30-mm-Beine sind auf 40 mm (0,2 mm) verbreitert."),
        "hatching": T("None.", "Keine."),
        "styles": T("Outline 0.18 mm, straps and group lines 0.1 mm; glass 0.22, rear 0.8, aluminium 0.7.", "Kontur 0,18 mm, Bänder und Gruppenlinien 0,1 mm; Glas 0,22, Rückseite 0,8, Aluminium 0,7."),
        "overlays": T("Pallet, stack, straps, glass side, rear and rails are separate cells.", "Palette, Stapel, Bänder, Glasseite, Rückseite und Schienen sind eigene Zellen."),
    },
    500: {
        "silhouette": T("Three filled shapes per view: the pallet 3.4 x 0.29 mm with its two side openings, the stack 3.3 x 1.92 mm and the top module as a 0.15 mm bar.", "Drei gefüllte Formen je Ansicht: die Palette 3,4 x 0,29 mm mit ihren zwei seitlichen Öffnungen, der Stapel 3,3 x 1,92 mm und das oberste Modul als 0,15-mm-Balken."),
        "retained": T("Pallet, stack and the single module that can leave the stack and stand on its four legs, dark on its glass side and pale on its rear.", "Palette, Stapel und das einzelne Modul, das den Stapel verlassen und auf seinen vier Beinen stehen kann, dunkel auf der Glasseite und hell auf der Rückseite."),
        "merged": T("The whole pallet is one body; the stack is one block that carries the packaging; the rails are taken into the module bar.", "Die ganze Palette ist ein Körper; der Stapel ist ein Block, der die Verpackung mitträgt; die Schienen gehen im Modulbalken auf."),
        "omitted": T("Joints, straps, edge protectors, junction box, cables and cells.", "Fugen, Bänder, Kantenschutzwinkel, Anschlussdose, Kabel und Zellen."),
        "thinElements": T("The 40 mm module is widened to 75 mm (0.15 mm), the smallest printable feature, which is also the true depth of module and rails together (80 mm) within 5 mm; the 30 mm legs are widened to the same 75 mm and vanish in the module bar while folded.", "Das 40-mm-Modul ist auf 75 mm (0,15 mm) verbreitert, die kleinste druckbare Einzelheit, zugleich bis auf 5 mm die wahre Tiefe von Modul und Schienen zusammen (80 mm); die 30-mm-Beine sind auf dieselben 75 mm verbreitert und verschwinden eingeklappt im Modulbalken."),
        "hatching": T("None.", "Keine."),
        "styles": T("Outline 0.18 mm; aluminium 0.7, glass 0.22, rear 0.8, timber 0.42.", "Kontur 0,18 mm; Aluminium 0,7, Glas 0,22, Rückseite 0,8, Holz 0,42."),
        "overlays": T("Pallet, stack, glass side and rear are separate cells.", "Palette, Stapel, Glasseite und Rückseite sind eigene Zellen."),
    },
}

VOLUME_DECISIONS = {
    50: [
        T("Body: the pallet board by board (three skids, nine blocks, three cross boards, seven deck boards with 52 mm gaps); twenty-four frames as hollow rings 1650 x 990 x 40 mm with their 11 mm lip, each with its 4.5 mm laminate; four edge protectors as L sections 60 x 60 x 8 mm; three strap loops as slender 16 x 1 mm runs; the loose top module as four frame bars of their true L section with glass, cell layer and backsheet as sheets at their real 3.2, 1.0 and 0.3 mm, junction box, two cables of three runs with connectors, and two rails 40 x 40 mm with their slot, on which four legs 30 x 30 mm fold between bracket cheeks of 8 mm and end in cast feet 80 x 40 x 15 mm (the 2 mm wall of the capped tubes is not modelled).", "Körper: die Palette Brett für Brett (drei Kufen, neun Klötze, drei Querbretter, sieben Deckbretter mit 52-mm-Fugen); vierundzwanzig Rahmen als Hohlringe 1650 x 990 x 40 mm mit ihrer 11-mm-Lippe, jeder mit seinem 4,5-mm-Laminat; vier Kantenschutzwinkel als L-Profile 60 x 60 x 8 mm; drei Bandschlaufen als schlanke Stränge 16 x 1 mm; das lose oberste Modul als vier Rahmenstäbe mit wahrem L-Querschnitt, mit Glas, Zellschicht und Rückseitenfolie als Scheiben in ihren wahren 3,2, 1,0 und 0,3 mm, Anschlussdose, zwei Kabeln aus je drei Strängen mit Steckern und zwei Schienen 40 x 40 mm mit ihrer Nut, an denen vier Beine 30 x 30 mm zwischen 8-mm-Laschen klappen und in Gussfüßen 80 x 40 x 15 mm enden (die 2-mm-Wand der verschlossenen Rohre ist nicht modelliert)."),
        T("Thermal: every exposed body solid by reference in six regions, the twenty-four hidden laminates of the stack as sheets of their own; the glass side of the top module is the nested pair of glass and cell shell.", "Thermisch: jeder freiliegende Körper als Verweis in sechs Regionen, die vierundzwanzig verborgenen Laminate des Stapels als eigene Scheiben; die Glasseite des obersten Moduls ist das geschachtelte Paar aus Glas- und Zellschale."),
        T("Structure: deck boards, cross boards and skids as pallet members on nine block joints, the twenty-four frame rings as the stack, the four frame bars of the top module, its two rails and four legs; mass markers at the centres of stack and top module.", "Tragwerk: Deckbretter, Querbretter und Kufen als Palettenglieder auf neun Klotzgelenken, die vierundzwanzig Rahmenringe als Stapel, die vier Rahmenstäbe des obersten Moduls, seine zwei Schienen und vier Beine; Massenmarken in den Schwerpunkten von Stapel und oberstem Modul."),
    ],
    100: [
        T("Body: the pallet keeps its seven deck boards (100 mm with 52 mm gaps, both above 15 mm) but loses nothing else; each strapped module is a hollow frame ring whose wall is widened from 11 to 15 mm, the smallest feature, with its laminate as a 6 mm sheet; the edge protectors keep their true L section 60 x 60 x 8 mm as plain extrusions, compared with the drawing as they are; the top module is one hollow frame ring with a 4.2 mm laminate, backsheet, junction box and one straight run per cable; rails and legs are plain square bars.", "Körper: die Palette behält ihre sieben Deckbretter (100 mm mit 52-mm-Fugen, beides über 15 mm); jedes umreifte Modul ist ein hohler Rahmenring, dessen Wand von 11 auf 15 mm, die kleinste Einzelheit, verbreitert ist, mit seinem Laminat als 6-mm-Scheibe; die Kantenschutzwinkel behalten ihr wahres L-Profil 60 x 60 x 8 mm als einfache Strangkörper und werden so, wie sie sind, mit der Zeichnung verglichen; das oberste Modul ist ein hohler Rahmenring mit 4,2-mm-Laminat, Rückseitenfolie, Anschlussdose und je einem geraden Kabelstrang; Schienen und Beine sind einfache Vierkantstäbe."),
        T("Thermal: the exposed body solids by reference; the hidden laminates of the stack are twenty-four sheets of their own inside the rings; the laminate of the top module is one shell, its layers merged.", "Thermisch: die freiliegenden Körper als Verweise; die verborgenen Laminate des Stapels sind vierundzwanzig eigene Scheiben in den Ringen; das Laminat des obersten Moduls ist eine Schale, seine Schichten sind zusammengefasst."),
        T("Structure: deck boards, cross boards and skids on nine block joints, the stack as one column block 1650 x 960 x 990 mm, the frame ring of the top module, two rails and four legs.", "Tragwerk: Deckbretter, Querbretter und Kufen auf neun Klotzgelenken, der Stapel als ein Stützenblock 1650 x 960 x 990 mm, der Rahmenring des obersten Moduls, zwei Schienen und vier Beine."),
    ],
    200: [
        T("Body: deck and cross boards are one 44 mm plate on nine feet (block with skid); the stack is one block; the top module is a glass-side half and a rear half of 20 mm each, declared sheets; junction box and cables (22 and 6 mm) are left out; the legs are widened to 40 mm bars; of each vertical strap only the two visible side runs remain.", "Körper: Deck- und Querbretter sind eine 44-mm-Platte auf neun Füßen (Klotz mit Kufe); der Stapel ist ein Block; das oberste Modul ist eine Glashälfte und eine Rückhälfte von je 20 mm, als dünne Tafeln erklärt; Anschlussdose und Kabel (22 und 6 mm) entfallen; die Beine sind auf 40-mm-Stäbe verbreitert; von jedem senkrechten Band bleiben nur die zwei sichtbaren Seitenstränge."),
        T("Thermal: the masses by reference, the hidden laminates as sheets inside the block; the rails stand for the aluminium of frame and rails.", "Thermisch: die Massen als Verweise, die verborgenen Laminate als Scheiben im Block; die Schienen stehen für das Aluminium von Rahmen und Schienen."),
        T("Structure: plate on nine foot joints, the stack block, the top module as one 40 mm panel, its two rails and four legs.", "Tragwerk: Platte auf neun Fußgelenken, der Stapelblock, das oberste Modul als eine 40-mm-Tafel, seine zwei Schienen und vier Beine."),
    ],
    500: [
        T("Body: eight solids. The pallet is one extrusion of its side outline with the two fork openings; the stack one block; the top module is widened from 40 to 75 mm, the smallest feature, as a glass-side half and a rear half of 37.5 mm, and takes the two rails in (true depth of module and rails 80 mm); the four legs are 75 mm posts that lie inside this bar while folded. The model is minimal: fewer solids would lose the loose module, its stand or the pallet.", "Körper: acht Körper. Die Palette ist eine Extrusion ihres Seitenumrisses mit den zwei Gabelöffnungen; der Stapel ein Block; das oberste Modul ist von 40 auf 75 mm, die kleinste Einzelheit, verbreitert, als Glashälfte und Rückhälfte von je 37,5 mm, und nimmt die zwei Schienen auf (wahre Tiefe von Modul und Schienen 80 mm); die vier Beine sind 75-mm-Pfosten, die eingeklappt in diesem Balken liegen. Das Modell ist minimal: weniger Körper verlören das lose Modul, seinen Stand oder die Palette."),
        T("Thermal: the four masses by reference, the hidden laminates, the frame of the top module as its true ring, its legs and the four visible strap runs at their true 16 x 1 mm.", "Thermisch: die vier Massen als Verweise, die verborgenen Laminate, der Rahmen des obersten Moduls als wahrer Ring, seine Beine und die vier sichtbaren Bandstränge in ihren wahren 16 x 1 mm."),
        T("Structure: pallet, stack and the widened module as three members, rails and legs as slender bars at their true section.", "Tragwerk: Palette, Stapel und das verbreiterte Modul als drei Glieder, Schienen und Beine als schlanke Stäbe mit wahrem Querschnitt."),
    ],
}


def representations():
    """🗺️ The four authored representations."""
    out = {}
    for scale, build in ((50, rep_50), (100, rep_100), (200, rep_200), (500, rep_500)):
        e, f, p = build()
        lo, hi = RANGES[scale]
        out[str(scale)] = {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": [], "geometry": {"elevation": e, "front": f, "plan": p}, "decisions": REP_DECISIONS[scale]}
    return out


def volumes():
    """🧊 The four authored volumes."""
    lists = {50: (body_50, thermal_50, structure_50), 100: (body_100, thermal_100, structure_100), 200: (body_200, thermal_200, structure_200), 500: (body_500, thermal_500, structure_500)}
    return {str(scale): {"status": "authored", "denominator": scale, "body": b(), "thermal": t(), "structure": s(), "decisions": VOLUME_DECISIONS[scale]} for scale, (b, t, s) in lists.items()}


def section(area, inertia, fibre, material, en, de):
    """📏 A member section."""
    return {"areaM2": r6(area), "secondMomentM4": float(f"{inertia:.6e}"), "extremeFibreM": r6(fibre), "material": material, "title": T(en, de)}


def rig():
    """🦴 The rig: yard, the pallet on its lifting joint, the strapped stack, edge protectors and straps fixed on it, and the loose top module on a carrier that takes it to its place in the yard, with its rear and its two rails fixed to it and a pair of folding legs hinged on each rail."""
    return {"kind": "mechanical", "root": "yard", "bones": [
        {"id": "yard", "parent": None, "title": T("Yard datum (ground of the component exchange)", "Hofbezug (Boden der Bauteilbörse)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
        {"id": "pallet", "parent": "yard", "title": T("One-way pallet 1700 x 1010 mm (lifted by the fork tines)", "Einwegpalette 1700 x 1010 mm (von den Gabelzinken gehoben)"), "x": 0, "y": DECK, "angleDeg": 0, "lengthM": PL, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.6},
         "mass": {"kg": r6(PALLET_KG), "comX": PL / 2, "comY": -0.068, "distribution": "uniform", "source": "authored-estimate", "reference": "en-338"},
         "section": section(10 * 0.1 * 0.022, 10 * 0.1 * 0.022 ** 3 / 12, 0.011, "pallet-softwood", "Seven deck boards and three skids 100 x 22 mm (not composite)", "Sieben Deckbretter und drei Kufen 100 x 22 mm (nicht verbunden)")},
        {"id": "stock", "parent": "pallet", "title": T("Strapped stack of twenty-four modules", "Umreifter Stapel aus vierundzwanzig Modulen"), "x": MX0, "y": 0, "angleDeg": 0, "lengthM": ML, "joint": {"type": "fixed"},
         "mass": {"kg": r6(N_STOCK * MODULE_KG), "comX": ML / 2, "comY": STACK_H / 2, "distribution": "uniform", "source": "literature", "reference": "module-datasheet"},
         "section": section(N_STOCK * 2 * 2.0e-4, N_STOCK * 2 * 4.0e-8, 0.02, "aluminium-anodised", "Long frame bars of 24 modules, 2 x 200 mm² each (not composite)", "Lange Rahmenstäbe von 24 Modulen, je 2 x 200 mm² (nicht verbunden)")},
        {"id": "protectors", "parent": "pallet", "title": T("Four edge protectors at the stack corners", "Vier Kantenschutzwinkel an den Stapelecken"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"},
         "mass": {"kg": r6(4 * PROTECTOR_KG), "comX": PL / 2, "comY": STACK_H / 2, "distribution": "point", "source": "authored-estimate"}},
        {"id": "straps", "parent": "pallet", "title": T("Two vertical PET straps and the girth strap", "Zwei senkrechte PET-Bänder und das Gurtband"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"},
         "mass": {"kg": r6(STRAP_KG), "comX": PL / 2, "comY": STACK_H / 2, "distribution": "point", "source": "authored-estimate", "reference": "en-13394"}},
        {"id": "module-carrier", "parent": "pallet", "title": T("Carrier of the top module to its stand", "Träger des obersten Moduls zu seinem Standplatz"), "x": MX0 + ML, "y": r6(TOP_Y - DECK), "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": math.degrees(math.atan2(STAND_DY, STAND_DX)), "minM": 0, "maxM": r6(math.hypot(STAND_DX, STAND_DY) + 0.001)}},
        {"id": "module", "parent": "module-carrier", "title": T("Top module, glass side (turns about its ridge edge)", "Oberstes Modul, Glasseite (dreht um seine Firstkante)"), "x": 0, "y": 0, "angleDeg": 180, "lengthM": ML, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 180 - TILT},
         "mass": {"kg": MODULE_KG, "comX": ML / 2, "comY": -0.012, "distribution": "uniform", "source": "literature", "reference": "module-datasheet"},
         "section": section(2 * 2.0e-4, 2 * 4.0e-8, 0.02, "aluminium-anodised", "Two long frame bars 40 x 35 mm hollow, 200 mm² each", "Zwei lange Rahmenstäbe 40 x 35 mm hohl, je 200 mm²")},
        {"id": "module-back", "parent": "module", "title": T("Rear of the top module (backsheet, junction box, cables)", "Rückseite des obersten Moduls (Rückseitenfolie, Anschlussdose, Kabel)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
        *[{"id": bone, "parent": "module", "title": T(f"{'Upper' if k == 0 else 'Lower'} mounting rail 40 x 40 mm, bolted to the frame", f"{'Obere' if k == 0 else 'Untere'} Montageschiene 40 x 40 mm, am Rahmen verschraubt"), "x": RAIL_U[k], "y": -MT, "angleDeg": 0, "lengthM": 0.04, "joint": {"type": "fixed"},
           "mass": {"kg": RAIL_KG, "comX": 0.02, "comY": -0.02, "distribution": "point", "source": "authored-estimate", "reference": "en-755-2"},
           "section": section(3.6e-4, 5.5e-8, 0.02, "aluminium-anodised", "Slotted rail 40 x 40 mm, 360 mm²", "Nutschiene 40 x 40 mm, 360 mm²")} for k, bone in enumerate(RAIL_ID)],
        *[{"id": bone, "parent": RAIL_ID[k], "title": T(f"{'Upper' if k == 0 else 'Lower'} pair of folding legs 30 x 30 mm, {LEG_L[k] * 1000:.0f} mm long, hinged on the rail", f"{'Oberes' if k == 0 else 'Unteres'} Klappbeinpaar 30 x 30 mm, {LEG_L[k] * 1000:.0f} mm lang, an der Schiene angelenkt"), "x": LEG_PIVOT[0], "y": LEG_PIVOT[1], "angleDeg": 0, "lengthM": r6(LEG_L[k]), "joint": {"type": "revolute", "minDeg": TILT - 90, "maxDeg": 0},
           "mass": {"kg": r6(LEG_KG[k]), "comX": r6(LEG_L[k] / 2), "comY": 0, "distribution": "uniform", "source": "authored-estimate", "reference": "en-755-2"},
           "section": section(2 * 2.24e-4, 2 * 2.942e-8, 0.015, "aluminium-anodised", "Two tubes 30 x 30 x 2 mm, 224 mm² each", "Zwei Rohre 30 x 30 x 2 mm, je 224 mm²")} for k, bone in enumerate(LEG_ID)],
    ]}


FEET = [f"foot-{r}-{s}" for r in ROW for s in SIDE]
FORKS = [f"fork-{r}-{s}" for r in ("rear", "front") for s in SIDE]
LEG_FEET = [f"{b}-ground-{s}" for b in LEG_ID for s in ("right", "left")]
ROW_DE = ["hinten", "mitte", "vorn"]
SIDE_DE = ["rechts", "mitte", "links"]


def anchors():
    """📍 Nine pallet feet, six fork tine contacts under the deck boards and the four pegged feet of the folding legs."""
    out = []
    for i, x in enumerate([0.0725, 0.85, 1.6275]):
        for k, z in enumerate([-0.455, 0.0, 0.455]):
            out.append({"id": f"foot-{ROW[i]}-{SIDE[k]}", "bone": "pallet", "x": x, "y": -DECK, "z": z, "kind": "contact", "title": T(f"Pallet foot {ROW[i]} {SIDE[k]} on the yard", f"Palettenfuß {ROW_DE[i]} {SIDE_DE[k]} auf dem Hof"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.145, "footprintWidthM": 0.1, "frictionCoefficient": 0.5})
    for i, x in enumerate([0.55, 1.15]):
        for k, z in enumerate([-0.35, 0.0, 0.35]):
            out.append({"id": f"fork-{('rear', 'front')[i]}-{SIDE[k]}", "bone": "pallet", "x": x, "y": -0.022, "z": z, "kind": "contact", "title": T(f"{('Rear', 'Front')[i]} fork tine under the deck boards, {SIDE[k]}", f"{('Hintere', 'Vordere')[i]} Gabelzinke unter den Deckbrettern, {SIDE_DE[k]}"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.12, "footprintWidthM": 0.1, "frictionCoefficient": 0.3})
    for k, bone in enumerate(LEG_ID):
        for side, z in (("right", -LEG_W), ("left", LEG_W)):
            out.append({"id": f"{bone}-ground-{side}", "bone": bone, "x": r6(LEG_L[k]), "y": 0, "z": z, "kind": "support", "title": T(f"{'Upper' if k == 0 else 'Lower'} leg {side}, foot pegged to the yard", f"{'Oberes' if k == 0 else 'Unteres'} Bein {'rechts' if side == 'right' else 'links'}, Fuß am Hofboden verankert"), "support": "pin", "footprintLengthM": 0.04, "footprintWidthM": 0.08})
    return out


def binding(level, pallet, frames, laminates, pack, glass, back, mframe):
    """🌬️ A thermal binding of every region and of the generation level."""
    return {"operating": {"generation": level}, "regions": {"pallet-timber": pallet, "stack-frames": frames, "stack-laminates": laminates, "packaging": pack, "module-glass": glass, "module-backsheet": back, "module-frame": mframe}, "emitters": {}}


def fr(exposed, sunlit, contact=None):
    """☀️ One region binding."""
    out = {"exposedFraction": exposed, "sunlitFraction": sunlit}
    if contact:
        out["contact"] = {"fraction": contact[0], "tempC": contact[1]}
    return out


ON_LEGS = {"module-carrier": {"dx": STAND_DX, "dy": r6(STAND_DY)}, "module": {"angleDeg": 180 - TILT}, **{bone: {"angleDeg": TILT - 90} for bone in LEG_ID}}
SLOPE = math.radians(TILT)
SNOW_PER_M = 680.0 * 0.99 * math.cos(SLOPE)
WIND_PER_M = 455.0 * 0.99


def poses():
    """🧍 Stored, lifted, reinstalled and generating, reinstalled under snow and under wind."""
    stored_t = binding(0, fr(1, 0.2, (0.05, 18)), fr(0.85, 0.425), fr(0.02, 0), fr(1, 0.5), fr(0.05, 0), fr(1, 0.85), fr(1, 0.6))
    lifted_t = binding(0, fr(1, 0.2, (0.03, 25)), fr(0.85, 0.425), fr(0.02, 0), fr(1, 0.5), fr(0.05, 0), fr(1, 0.85), fr(1, 0.6))
    stand_t = binding(1, fr(1, 0.2, (0.05, 18)), fr(0.85, 0.425), fr(0.04, 0.02), fr(1, 0.5), fr(1, 1), fr(1, 0), fr(1, 0.5))
    snow_t = binding(0, fr(1, 0, (0.05, 2)), fr(0.85, 0), fr(0.04, 0), fr(1, 0), fr(1, 0, (0.95, 0)), fr(1, 0), fr(1, 0))
    wind_t = binding(0.4, fr(1, 0.1, (0.05, 18)), fr(0.85, 0.17), fr(0.04, 0.01), fr(1, 0.2), fr(1, 0.4), fr(1, 0), fr(1, 0.2))
    snow = {"id": "snow", "kind": "snow", "title": T("Snow 0.68 kN/m² on plan (0.8 x 0.85 kN/m²)", "Schnee 0,68 kN/m² im Grundriss (0,8 x 0,85 kN/m²)"), "fxN": 0, "fyN": 0, "distributed": {"bone": "module", "fromM": 0, "toM": ML, "wxNPerM": 0, "wyNPerM": r6(-SNOW_PER_M)}, "source": "literature", "reference": "en-1991-1-3"}
    wind = {"id": "wind", "kind": "wind", "title": T("Wind pressure 0.46 kN/m² normal to the glass (0.7 x 0.65 kN/m²)", "Winddruck 0,46 kN/m² senkrecht zum Glas (0,7 x 0,65 kN/m²)"), "fxN": 0, "fyN": 0, "distributed": {"bone": "module", "fromM": 0, "toM": ML, "wxNPerM": r6(-WIND_PER_M * math.sin(SLOPE)), "wyNPerM": r6(-WIND_PER_M * math.cos(SLOPE))}, "source": "literature", "reference": "en-1991-1-4"}
    return [
        {"id": "stored", "title": T("Stored on the pallet", "Auf der Palette gelagert"), "description": T("Twenty-four reclaimed modules lie flat, glass up, frame on frame between four edge protectors and are strapped to a one-way pallet in the yard of the component exchange; the twenty-fifth lies loose on top, glass down, with its two mounting rails already bolted on and their four legs folded flat between them, so that the yellowed backsheet, the junction box and the cables show.", "Vierundzwanzig gebrauchte Module liegen flach mit dem Glas nach oben Rahmen auf Rahmen zwischen vier Kantenschutzwinkeln und sind im Hof der Bauteilbörse auf eine Einwegpalette gebunden; das fünfundzwanzigste liegt lose obenauf, Glas nach unten, die zwei Montageschienen schon angeschraubt und ihre vier Beine flach dazwischen eingeklappt, sodass vergilbte Rückseitenfolie, Anschlussdose und Kabel zu sehen sind."), "bones": {}, "ground": "authored", "contacts": FEET, "thermal": stored_t, "loads": []},
        {"id": "lifted", "title": T("Lifted on the fork tines", "Auf den Gabelzinken gehoben"), "description": T("A forklift has driven its tines from the long side under the deck boards and lifts the loaded pallet 400 mm off the yard; the six tine contacts carry the half tonne.", "Ein Gabelstapler ist von der Längsseite mit den Zinken unter die Deckbretter gefahren und hebt die beladene Palette 400 mm vom Hof; die sechs Zinkenkontakte tragen die halbe Tonne."), "bones": {"pallet": {"dy": LIFT}}, "ground": "authored", "contacts": FORKS, "thermal": lifted_t, "loads": []},
        {"id": "reinstalled", "title": T("Reinstalled at 30° and generating", "Mit 30° wieder montiert und in Betrieb"), "description": T("The top module is turned over and stands upright at 30° in the yard ahead of the pallet on the four folding legs of its two rails, their feet pegged to the ground; in full sun it feeds about 165 W into the yard supply, the twenty-four others wait on the pallet.", "Das oberste Modul ist gewendet und steht hochkant mit 30° im Hof vor der Palette auf den vier Klappbeinen seiner zwei Schienen, die Füße am Boden verankert; in voller Sonne speist es etwa 165 W in die Hofversorgung, die vierundzwanzig anderen warten auf der Palette."), "bones": ON_LEGS, "ground": "authored", "contacts": FEET + LEG_FEET, "thermal": stand_t, "loads": []},
        {"id": "reinstalled-snow", "title": T("Reinstalled under snow", "Wieder montiert unter Schnee"), "description": T("The reinstalled module carries 0.68 kN/m² of snow on plan through its frame into the two rails and down the four legs; it generates nothing.", "Das wieder montierte Modul trägt 0,68 kN/m² Schnee im Grundriss über seinen Rahmen in die zwei Schienen und über die vier Beine in den Boden; es erzeugt nichts."), "bones": ON_LEGS, "ground": "authored", "contacts": FEET + LEG_FEET, "thermal": snow_t, "loads": [snow]},
        {"id": "reinstalled-wind", "title": T("Reinstalled under wind pressure", "Wieder montiert unter Winddruck"), "description": T("A gust presses 0.46 kN/m² normal to the glass of the reinstalled module under a broken sky.", "Eine Böe drückt bei aufgelockerter Bewölkung mit 0,46 kN/m² senkrecht auf das Glas des wieder montierten Moduls."), "bones": ON_LEGS, "ground": "authored", "contacts": FEET + LEG_FEET, "thermal": wind_t, "loads": [wind]},
    ]


def clips():
    """🎞️ The lift of the loaded pallet and a day of sun passing over the reinstalled module."""
    return [
        {"id": "lift", "title": T("Lift on the fork tines", "Anheben auf den Gabelzinken"), "description": T("The tines take the load under the deck boards and raise the pallet with its twenty-five modules 400 mm off the yard.", "Die Zinken übernehmen die Last unter den Deckbrettern und heben die Palette mit ihren fünfundzwanzig Modulen 400 mm vom Hof."),
         "durationS": 4, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "step"}, {"t": 0.5, "pose": "lifted", "ease": "smooth", "bones": {"pallet": {"dy": 0}}}, {"t": 4, "pose": "lifted", "ease": "smooth"}],
         "contacts": [*[{"anchor": a, "fromS": 0, "toS": 0.5} for a in FEET], *[{"anchor": a, "fromS": 0.5, "toS": 4} for a in FORKS]],
         "phases": [{"id": "engage", "fromS": 0, "toS": 0.5, "title": T("Tines take the load", "Zinken übernehmen die Last")}, {"id": "raise", "fromS": 0.5, "toS": 4, "title": T("Raise", "Heben")}],
         "events": [{"t": 0.5, "kind": "contact-off", "title": T("Pallet leaves the yard", "Palette verlässt den Hof")}, {"t": 0.5, "kind": "contact-on", "title": T("Tines carry the pallet", "Zinken tragen die Palette")}], "tracks": []},
        {"id": "sun-pass", "title": T("Sun passing over the module", "Sonne zieht über das Modul"), "description": T("From morning to evening the sun climbs onto the glass of the reinstalled module and leaves it again: the yield rises from 15 % to the full 165 W at noon and falls back.", "Vom Morgen bis zum Abend steigt die Sonne auf das Glas des wieder montierten Moduls und verlässt es wieder: der Ertrag steigt von 15 % auf die vollen 165 W am Mittag und fällt zurück."),
         "durationS": 12, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled", "ease": "linear"}, {"t": 12, "pose": "reinstalled", "ease": "linear"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 12} for a in FEET + LEG_FEET],
         "phases": [{"id": "morning", "fromS": 0, "toS": 6, "title": T("Morning", "Vormittag")}, {"id": "afternoon", "fromS": 6, "toS": 12, "title": T("Afternoon", "Nachmittag")}],
         "events": [{"t": 6, "kind": "operating", "title": T("Solar noon, full yield", "Sonnenhöchststand, voller Ertrag")}],
         "tracks": [{"target": "operating:generation", "ease": "smooth", "keys": [{"t": 0, "v": 0.15}, {"t": 6, "v": 1}, {"t": 12, "v": 0.15}]}, {"target": "region:module-glass:sunlitFraction", "ease": "smooth", "keys": [{"t": 0, "v": 0.2}, {"t": 6, "v": 1}, {"t": 12, "v": 0.2}]}]},
    ]


MATERIALS = [
    {"id": "aluminium-anodised", "title": T("Aluminium EN AW-6063 T5/T66, anodised, weathered", "Aluminium EN AW-6063 T5/T66, eloxiert, bewittert"), "emissivity": 0.8, "solarAbsorptivity": 0.4, "densityKgM3": 2700, "conductivityWmK": 200, "specificHeatJKgK": 900, "elasticModulusPa": 70000000000, "strengthPa": 130000000, "source": "literature", "reference": "en-755-2"},
    {"id": "solar-glass", "title": T("Tempered solar glass 3.2 mm over the cells, dulled by dust", "Solar-Einscheibensicherheitsglas 3,2 mm über den Zellen, von Staub stumpf"), "emissivity": 0.9, "solarAbsorptivity": 0.9, "densityKgM3": 2500, "conductivityWmK": 1.0, "specificHeatJKgK": 750, "elasticModulusPa": 70000000000, "strengthPa": 90000000, "source": "literature", "reference": "en-iso-10456"},
    {"id": "cell-encapsulant", "title": T("Silicon cells in EVA, slightly browned", "Siliziumzellen in EVA, leicht gebräunt"), "emissivity": 0.9, "solarAbsorptivity": 0.92, "densityKgM3": 1400, "conductivityWmK": 0.35, "specificHeatJKgK": 1700, "source": "authored-estimate", "reference": "iec-61215"},
    {"id": "backsheet-yellowed", "title": T("PET/PVF backsheet, yellowed and chalking", "PET/PVF-Rückseitenfolie, vergilbt und kreidend"), "emissivity": 0.88, "solarAbsorptivity": 0.45, "densityKgM3": 1400, "conductivityWmK": 0.2, "specificHeatJKgK": 1250, "source": "authored-estimate", "reference": "iec-61215"},
    {"id": "box-polymer", "title": T("Black PPO of junction box, cable sheath and connectors", "Schwarzes PPO von Anschlussdose, Kabelmantel und Steckern"), "emissivity": 0.92, "solarAbsorptivity": 0.92, "densityKgM3": 1100, "conductivityWmK": 0.22, "specificHeatJKgK": 1300, "source": "authored-estimate", "reference": "iec-61215"},
    {"id": "pallet-softwood", "title": T("Pallet softwood, weathered grey", "Palettennadelholz, grau bewittert"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_TIMBER, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 8000000000, "strengthPa": 16000000, "source": "authored-estimate", "reference": "en-338"},
    {"id": "solid-board", "title": T("Solid-board edge protector, grey and scuffed", "Kantenschutzwinkel aus Vollpappe, grau und abgestoßen"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_BOARD, "conductivityWmK": 0.15, "specificHeatJKgK": 1400, "source": "authored-estimate"},
    {"id": "pet-strap", "title": T("PET strapping band, green", "PET-Umreifungsband, grün"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_PET, "conductivityWmK": 0.24, "specificHeatJKgK": 1300, "elasticModulusPa": 10000000000, "strengthPa": 400000000, "source": "authored-estimate", "reference": "en-13394"},
]

REFERENCES = [
    {"id": "module-datasheet", "citation": "Typical data of framed 60-cell polycrystalline modules of 2010 to 2014 (several makers, values common to their data sheets): 1650 x 990 to 992 x 40 mm, 18.5 to 19 kg, 60 cells 156 x 156 mm in 6 x 10, 3.2 mm tempered glass, anodised aluminium frame, junction box IP65 with 2 x 1.0 m cable 4 mm², 250 Wp, NOCT 45 +/- 2 degC, power temperature coefficient about -0.43 %/K."},
    {"id": "iec-61215", "citation": "IEC 61215-1:2021 and IEC 61215-2:2021 Terrestrial photovoltaic modules, design qualification and type approval (standard test conditions 1000 W/m2, 25 degC, AM 1.5; mechanical load test 2400 Pa); IEC 61730-1:2016 for the construction of laminate, backsheet and junction box."},
    {"id": "jordan-kurtz-2013", "citation": "Jordan, D. C.; Kurtz, S. R.: Photovoltaic degradation rates, an analytical review. Progress in Photovoltaics 21 (2013), 12-29: median degradation 0.5 %/a for crystalline silicon; twelve to fifteen years of service leave about 92 % of the nameplate power."},
    {"id": "en-755-2", "citation": "EN 755-2:2016 Aluminium and aluminium alloys, extruded profiles, mechanical properties: EN AW-6063 T5 Rp0.2 130 MPa, T66 200 MPa; E 70 GPa, 2700 kg/m3 (EN 1999-1-1:2007, 3.2.5)."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes: C16 E0,mean 8 GPa, fm,k 16 MPa; 500 kg/m3 is taken for pallet softwood at the moisture of outdoor storage (authored estimate). Pallet construction after the board and block sizes of EN 13698-1:2003 (boards 22 mm, blocks 78 mm, height 144 mm), built to 1700 x 1010 mm as module makers ship."},
    {"id": "en-13394", "citation": "EN 13394:2001 Packaging, non-metallic strapping (PET strapping 16 x 1.0 mm, tensile strength of the order of 400 MPa, density 1380 kg/m3)."},
    {"id": "en-1991-1-3", "citation": "EN 1991-1-3:2003 Eurocode 1, snow loads: s = mu1 x sk with mu1 = 0.8 at 30 degrees and sk = 0.85 kN/m2 (zone 2 lowland, authored choice)."},
    {"id": "en-1991-1-4", "citation": "EN 1991-1-4:2005 Eurocode 1, wind actions: peak velocity pressure 0.65 kN/m2 (low building inland, authored choice), net pressure coefficient +0.7 of a 30 degree monopitch surface."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties: soda-lime glass 2500 kg/m3, 1.0 W/mK, 750 J/kgK; softwood 0.13 W/mK, 1600 J/kgK; aluminium alloys 160 to 200 W/mK."},
    {"id": "emissivity-literature", "citation": "ASHRAE Handbook Fundamentals (2021), chapter 4, radiation properties: glass 0.84 to 0.94, anodised aluminium 0.77 to 0.84, weathered softwood about 0.9; solar absorptance of a crystalline module front about 0.9 (Duffie, Beckman: Solar Engineering of Thermal Processes, 4th ed. 2013, chapter 23)."},
]


def thermal():
    """🌡️ Seven regions: pallet, strapped frames, the hidden laminates of the stack, packaging, and glass side, rear and aluminium of the top module, whose glass side gives up the electrical yield."""
    return {
        "environment": {"airTempC": 20, "meanRadiantTempC": 20, "skyTempC": 5, "groundTempC": 18, "relativeHumidity": 0.5, "windMS": 2, "windDirectionDeg": 0, "solarWM2": 800, "diffuseFraction": 0.2, "pressurePa": 101325},
        "operating": [{"id": "generation", "title": T("Electrical yield of the reinstalled module", "Elektrischer Ertrag des wieder montierten Moduls"), "levels": [{"v": 0, "title": T("Open circuit or dark", "Leerlauf oder dunkel")}, {"v": 0.4, "title": T("Broken sky (66 W)", "Aufgelockert bewölkt (66 W)")}, {"v": 1, "title": T("Full sun at 800 W/m² (165 W)", "Volle Sonne bei 800 W/m² (165 W)")}]}],
        "regions": [
            {"id": "pallet-timber", "title": T("Pallet timber", "Palettenholz"), "kind": "surface", "model": "passive", "material": "pallet-softwood", "areaM2": 4.6, "characteristicLengthM": 0.1, "geometry": "horizontal-plate-up", "skyViewFactor": 0.3, "layers": [], "heatCapacityJM2K": round(0.011 * RHO_TIMBER * 1600), "source": "authored-estimate", "reference": "en-iso-10456"},
            {"id": "stack-frames", "title": T("Frames of the twenty-four strapped modules", "Rahmen der vierundzwanzig umreiften Module"), "kind": "surface", "model": "passive", "material": "aluminium-anodised", "areaM2": 6.0, "characteristicLengthM": STACK_H, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": round(0.0064 * 2700 * 900), "source": "authored-estimate", "reference": "emissivity-literature"},
            {"id": "stack-laminates", "title": T("Laminates of the strapped modules (inside the stack)", "Laminate der umreiften Module (im Stapel)"), "kind": "glazing", "model": "passive", "material": "solar-glass", "areaM2": 76.2, "characteristicLengthM": 0.99, "geometry": "horizontal-plate-up", "skyViewFactor": 0.0, "layers": [], "heatCapacityJM2K": round(0.0045 * 2400 * 800 / 2), "ratedPowerW": N_STOCK * PEAK_W, "ratedPowerBasis": "rated-output", "hidden": T("The laminates lie inside the stack between the frames; only the top one shows once the loose module has left.", "Die Laminate liegen im Stapel zwischen den Rahmen; nur das oberste zeigt sich, wenn das lose Modul fort ist."), "source": "literature", "reference": "module-datasheet"},
            {"id": "packaging", "title": T("Edge protectors and PET straps", "Kantenschutzwinkel und PET-Bänder"), "kind": "surface", "model": "passive", "material": "solid-board", "areaM2": 0.9, "characteristicLengthM": 0.06, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": round(0.004 * RHO_BOARD * 1400), "source": "authored-estimate"},
            {"id": "module-glass", "title": T("Glass side of the top module (cells behind solar glass)", "Glasseite des obersten Moduls (Zellen hinter Solarglas)"), "kind": "glazing", "model": "operating", "material": "solar-glass", "areaM2": 1.6, "characteristicLengthM": 0.99, "geometry": "horizontal-plate-up", "skyViewFactor": 0.9,
             "layers": [
                 {"id": "cells", "title": T("Cells in EVA, 1.0 mm", "Zellen in EVA, 1,0 mm"), "kind": "polymer", "material": "cell-encapsulant", "thicknessM": 0.001, "resistanceM2KW": r6(0.001 / 0.35), "heatCapacityJM2K": round(0.001 * 1400 * 1700), "source": "authored-estimate", "reference": "iec-61215"},
                 {"id": "glass", "title": T("Tempered solar glass 3.2 mm", "Solar-ESG 3,2 mm"), "kind": "glass", "material": "solar-glass", "thicknessM": 0.0032, "resistanceM2KW": 0.0032, "heatCapacityJM2K": round(0.0032 * 2500 * 750), "source": "literature", "reference": "en-iso-10456"},
             ],
             "heatCapacityJM2K": round(0.0032 * 2500 * 750 + 0.001 * 1400 * 1700), "operating": {"key": "generation", "heatW": -YIELD_W}, "ratedPowerW": PEAK_W, "ratedPowerBasis": "rated-output", "source": "literature", "reference": "module-datasheet"},
            {"id": "module-backsheet", "title": T("Rear of the top module: yellowed backsheet, junction box, cables", "Rückseite des obersten Moduls: vergilbte Folie, Anschlussdose, Kabel"), "kind": "surface", "model": "passive", "material": "backsheet-yellowed", "areaM2": 1.68, "characteristicLengthM": 0.99, "geometry": "horizontal-plate-down", "skyViewFactor": 0.1, "layers": [], "heatCapacityJM2K": round(0.0003 * 1400 * 1250 + 0.00045 * 960 * 2100), "source": "authored-estimate", "reference": "iec-61215"},
            {"id": "module-frame", "title": T("Frame, rails and legs of the top module", "Rahmen, Schienen und Beine des obersten Moduls"), "kind": "surface", "model": "passive", "material": "aluminium-anodised", "areaM2": 1.45, "characteristicLengthM": 0.04, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": round(0.002 * 2700 * 900), "source": "authored-estimate", "reference": "emissivity-literature"},
        ],
        "emitters": [], "passengers": [],
        "assumptions": [
            T("The glass side of the reinstalled module absorbs about 90 % of the sun; the share it feeds into the string leaves as electricity and is taken from its heat balance: 250 Wp x 0.8 (800 W/m²) x 0.92 (fifteen years at 0.5 %/a) x 0.9 (cell at about 48 °C, -0.43 %/K) = 165 W at level 1.", "Die Glasseite des wieder montierten Moduls nimmt etwa 90 % der Sonne auf; der Anteil, den es in den Strang speist, geht als Strom fort und wird seiner Wärmebilanz entnommen: 250 Wp x 0,8 (800 W/m²) x 0,92 (fünfzehn Jahre bei 0,5 %/a) x 0,9 (Zelle bei etwa 48 °C, -0,43 %/K) = 165 W bei Stufe 1."),
            T("The nameplate power is the peak output under standard test conditions: 250 Wp per module, 6 kWp for the twenty-four in the stack and 250 Wp for the top module; nothing is generated in the stack.", "Die Nennleistung ist die Spitzenleistung unter Standard-Testbedingungen: 250 Wp je Modul, 6 kWp für die vierundzwanzig im Stapel und 250 Wp für das oberste Modul; im Stapel wird nichts erzeugt."),
            T("A yellowed backsheet absorbs more sun (0.45) than a new white one (about 0.25); dusty glass and weathered anodised aluminium are taken with rounded handbook values.", "Eine vergilbte Rückseitenfolie nimmt mehr Sonne auf (0,45) als eine neue weiße (etwa 0,25); staubiges Glas und bewittertes eloxiertes Aluminium sind mit gerundeten Handbuchwerten angesetzt."),
            T("The laminates in the stack face closed 35 mm air layers between the frames: 2 % of their area (the lowest backsheet over the deck gaps) is exposed when stored, 4 % once the top glass of the stack is uncovered. The 6.0 m² of the stack frames are the surface that the air reaches: the four sides of the stack and the rims of the lowest and the topmost frame, without the faces on which the frames lie on each other and without those towards the closed air layers; 85 % of it, the sides, meets the open air, and its heat capacity holds the whole section of the twenty-four frames (6.4 mm of aluminium per square metre of that surface).", "Die Laminate im Stapel liegen an geschlossenen 35-mm-Luftschichten zwischen den Rahmen: 2 % ihrer Fläche (die unterste Rückseite über den Deckfugen) liegen im Lager frei, 4 %, sobald das oberste Glas des Stapels aufgedeckt ist. Die 6,0 m² der Stapelrahmen sind die Fläche, die die Luft erreicht: die vier Seiten des Stapels und die Ränder des untersten und des obersten Rahmens, ohne die Flächen, mit denen die Rahmen aufeinanderliegen, und ohne jene zu den geschlossenen Luftschichten; 85 % davon, die Seiten, liegen an der freien Luft, und ihre Wärmekapazität fasst den ganzen Querschnitt der vierundzwanzig Rahmen (6,4 mm Aluminium je Quadratmeter dieser Fläche)."),
            T("Reference case: a clear mild day in an open yard; all values are literature or authored estimates, nothing is measured.", "Referenzfall: ein klarer milder Tag auf einem offenen Hof; alle Werte sind Literatur oder Schätzungen, nichts ist gemessen."),
        ],
    }


def structure():
    """🏗️ Quasi-static rigid body on the contacts of each pose; no permanent supports."""
    return {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
        T("The loaded pallet is one rigid body on the contacts of its pose: nine pallet feet when stored, six fork tine contacts under the deck boards when lifted, the feet and the four pegged legs of the rails when the top module is reinstalled; contacts that would pull drop out.", "Die beladene Palette ist ein starrer Körper auf den Kontakten ihrer Pose: neun Palettenfüße im Lager, sechs Zinkenkontakte unter den Deckbrettern beim Heben, die Füße und die vier verankerten Beine der Schienen, wenn das oberste Modul wieder montiert ist; ziehende Kontakte entfallen."),
        T("The modules carry each other frame on frame; the laminates carry nothing in the stack. On its legs the two long frame bars span 950 mm between the rails with 330 and 370 mm cantilevers, and each rail spans 800 mm between its legs, whose hinges are locked by a second bolt; the glass is not counted in the section.", "Die Module tragen einander Rahmen auf Rahmen; die Laminate tragen im Stapel nichts. Auf den Beinen spannen die zwei langen Rahmenstäbe 950 mm zwischen den Schienen mit Kragarmen von 330 und 370 mm, jede Schiene spannt 800 mm zwischen ihren Beinen, deren Gelenke ein zweiter Bolzen sperrt; das Glas zählt nicht zum Querschnitt."),
        T("The reinstalled module and the pallet are one rigid group of the rig, so loads are shared by every contact by the equal-stiffness solution; forces at the carrier are those of the rig tree, not of a physical connection to the pallet.", "Das wieder montierte Modul und die Palette sind eine starre Gruppe des Rigs, daher verteilen sich Lasten nach der Lösung gleicher Steifigkeit auf alle Kontakte; Kräfte am Träger sind die des Rig-Baums, nicht die einer physischen Verbindung zur Palette."),
        T("Aluminium EN AW-6063 T5 (Rp0.2 130 MPa), pallet softwood C16; snow and wind are characteristic values without partial factors.", "Aluminium EN AW-6063 T5 (Rp0,2 130 MPa), Palettennadelholz C16; Schnee und Wind sind charakteristische Werte ohne Teilsicherheitsbeiwerte."),
    ]}


TAGS = [("component", None), ("reclaimed", None), ("photovoltaic", T("photovoltaic", "Photovoltaik")), ("solar-module", T("solar module", "Solarmodul")), ("aluminium", None), ("glass", None), ("pallet", None), ("stacked-goods", None), ("strapped", None), ("softwood", None), ("electrical", None), ("weathered", None)]


def tags():
    """🏷️ The tags with their titles: known ids from the shared table of this ticket, new ids handwritten."""
    with open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8") as handle:
        known = json.load(handle)
    return [{"id": tid, "title": title or known[tid]} for tid, title in TAGS]


def asset():
    """🏺 The whole asset."""
    return {
        "id": SLUG, "category": "components",
        "title": T("Reclaimed Photovoltaic Module Pallet", "Palette gebrauchter Photovoltaikmodule"),
        "summary": T("Twenty-five reclaimed framed 60-cell photovoltaic modules 1.65 x 0.99 m, 250 Wp each: twenty-four lie flat frame on frame between edge protectors, strapped to a one-way pallet, the twenty-fifth lies loose on top, glass down, showing its yellowed backsheet, junction box and cables under two mounting rails with four folded legs. Lifted on fork tines, and the top module set up again at 30° on those legs in the yard, generating in the sun and carrying snow and wind.", "Fünfundzwanzig gebrauchte gerahmte 60-Zellen-Photovoltaikmodule 1,65 x 0,99 m mit je 250 Wp: vierundzwanzig liegen flach Rahmen auf Rahmen zwischen Kantenschutzwinkeln, auf eine Einwegpalette gebunden, das fünfundzwanzigste liegt lose obenauf, Glas nach unten, und zeigt vergilbte Rückseitenfolie, Anschlussdose und Kabel unter zwei Montageschienen mit vier eingeklappten Beinen. Auf Gabelzinken gehoben, das oberste Modul mit 30° auf diesen Beinen im Hof wieder aufgestellt, in der Sonne Strom erzeugend und unter Schnee und Wind."),
        "tags": tags(),
        "provenance": {"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES,
                       "notes": T(f"Module 1650 x 990 x 40 mm, {MODULE_KG} kg; pallet 1700 x 1010 x 144 mm, {PALLET_KG:.1f} kg; rails 40 x 40 x 1010 mm, {RAIL_KG} kg each; four folding legs 30 x 30 x 2 mm, {sum(LEG_KG):.2f} kg (authored estimate); total {TOTAL_KG:.1f} kg. Nameplate 25 x 250 Wp = 6.25 kWp. Standards and literature are cited from general knowledge; the documents were not opened for this model.", f"Modul 1650 x 990 x 40 mm, {MODULE_KG} kg; Palette 1700 x 1010 x 144 mm, {PALLET_KG:.1f} kg; Schienen 40 x 40 x 1010 mm, je {RAIL_KG} kg; vier Klappbeine 30 x 30 x 2 mm, {sum(LEG_KG):.2f} kg (eigene Schätzung); gesamt {TOTAL_KG:.1f} kg".replace(".", ",") + ". Nennleistung 25 x 250 Wp = 6,25 kWp. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")},
        "dimensions": {"heightM": r6(TOP_Y + 0.08), "widthM": PL, "depthM": 1.012, "massKg": round(TOTAL_KG, 3)},
        "materials": MATERIALS, "rig": rig(), "volumes": volumes(), "anchors": anchors(),
        "representations": representations(),
        "symbols": [], "poses": poses(), "clips": clips(), "thermal": thermal(), "structure": structure(),
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }


def main():
    """✍️ Writes the asset document."""
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset()}
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as handle:
        json.dump(doc, handle, ensure_ascii=False, indent=1)
        handle.write("\n")
    print(f"[DEBUG] pallet {PALLET_KG:.2f} kg, stack {N_STOCK * MODULE_KG:.1f} kg, module {MODULE_KG} kg, rails {2 * RAIL_KG:.2f} kg, protectors {4 * PROTECTOR_KG:.2f} kg, straps {STRAP_KG:.3f} kg, total {TOTAL_KG:.2f} kg")


if __name__ == "__main__":
    main()
