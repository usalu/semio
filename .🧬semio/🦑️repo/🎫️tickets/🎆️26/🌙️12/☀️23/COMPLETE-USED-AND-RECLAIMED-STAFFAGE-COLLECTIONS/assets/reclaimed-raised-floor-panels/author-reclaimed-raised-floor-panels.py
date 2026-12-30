"""🧰 Authoritative generator of the staffage asset `reclaimed-raised-floor-panels`: every hand-chosen number of the twenty
reclaimed raised access floor panels 600 x 600 x 38 mm with their worn carpet tiles, strapped on battens on a EUR pallet beside a
timber crate of twelve adjustable steel pedestals, is stated here, and the asset document `🔣️.json` next to this script is written
from them (rig, anchors, the 2D drawings of four scales, the 3D volumes of four scales, poses, clips, thermal and structure).

Run: `python3 author-reclaimed-raised-floor-panels.py` (writes `🔣️.json` in this folder).

@see ../../brief.md — the binding brief of this ticket
@see ../../../../../🌙️11/☀️22/RECLAIMED-BUILDING-COMPONENTS-STAFFAGE-COLLECTION/brief.md — the content brief of the collection
@see ../../../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/r3-tools.md — the tools that prove it
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
SLUG = "reclaimed-raised-floor-panels"
SCALES = [50, 100, 200, 500]
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}

RHO_TIMBER = 520.0
RHO_CHIP = 700.0
RHO_STEEL = 7850.0
RHO_CARPET = 700.0
RHO_PET = 1380.0

PALLET_L = 1.2
PALLET_W = 0.8
DECK_TOP = 0.144
BOARD_Z = [(-0.4, -0.255), (-0.21375, -0.11375), (-0.0725, 0.0725), (0.11375, 0.21375), (0.255, 0.4)]
ROW_X = [(0.0, 0.145), (0.5275, 0.6725), (1.055, 1.2)]
ROW_Z = [(-0.4, -0.3), (-0.0725, 0.0725), (0.3, 0.4)]
ROW_NAME = ["rear", "middle", "front"]
ROW_DE = ["hinten", "mitte", "vorn"]
SIDE_NAME = ["right", "centre", "left"]
SIDE_DE = ["rechts", "mitte", "links"]

BATTEN_X = [(0.05, 0.11), (0.32, 0.38), (0.59, 0.65)]
BATTEN_H = 0.04
STACK_X0 = 0.05
STACK_Y0 = DECK_TOP + BATTEN_H
EDGE = 0.6
CORE = 0.038
TRAY = 0.0005
CARPET = 0.006
PANEL = CORE + CARPET
N_PANELS = 20
N_STOCK = 14
JITTER = [0.0, 0.003, -0.002, 0.004, 0.0, -0.004, 0.002, 0.005, -0.001, 0.0, 0.003, -0.003, 0.001, -0.005, 0.002, 0.0, 0.004, -0.002, 0.003, 0.0]
STACK_TOP = STACK_Y0 + N_PANELS * PANEL
STOCK_TOP = STACK_Y0 + N_STOCK * PANEL
HOLE_R = 0.04
HOLES = {19: (0.42, 0.12), 16: (0.15, -0.1)}
CUTS = {18: (0.09, 0.07), 15: (0.06, 0.1)}
CARPET_TONE = [0.3, 0.34, 0.31, 0.36, 0.3, 0.33, 0.37, 0.31, 0.35, 0.3, 0.34, 0.32, 0.36, 0.31, 0.38, 0.33, 0.4, 0.35, 0.37, 0.42]
TRAY_TONE = [0.7, 0.66, 0.72, 0.68, 0.71, 0.65, 0.7, 0.73, 0.67, 0.7, 0.66, 0.72, 0.69, 0.64, 0.71, 0.67, 0.73, 0.69, 0.66, 0.72]

CRATE_X0 = 0.75
CRATE_L = 0.4
CRATE_H = 0.18
BOARD = 0.018
CRATE_FLOOR = DECK_TOP + BOARD
CRATE_RIM = DECK_TOP + CRATE_H
PED_H = 0.2
PED_X = [0.825, 0.95, 1.075]
PED_Z = [-0.21, -0.07, 0.07, 0.21]
PED_TONE = [0.52, 0.47, 0.55, 0.5, 0.45, 0.53, 0.49, 0.56, 0.51, 0.46, 0.54, 0.48]

STRAP_X = {"rear": 0.215, "front": 0.485}
STRAP_W = 0.016
STRAP_T = 0.0009
STRAP_Z = EDGE / 2 + STRAP_T / 2
STRAP_SPLIT = STACK_Y0 + 0.44
STRAP_DROP = (N_PANELS - N_STOCK) * PANEL

FIELD_X0 = 1.5
FFH_UNDERSIDE = PED_H
FIELD = {}
for k, (idx, cx, cz) in enumerate([(14, 2, 0.3), (15, 2, -0.3), (16, 1, 0.3), (17, 1, -0.3), (18, 0, 0.3), (19, 0, -0.3)]):
    FIELD[f"panel-{k + 1}"] = {"index": idx, "x": FIELD_X0 + cx * EDGE, "z": cz}
FIELD_ORDER = list(FIELD.keys())
LIFT = 0.4
LOAD_N = 3000.0
LOAD_Z = 0.3


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🗣️ A bilingual text, English first, German second."""
    return {"en": en, "de": de}


def r6(value):
    """🎯 A number rounded to the micrometre so the document stays readable and deterministic."""
    return round(value + 0.0, 6)


def pt(points):
    """📍 A rounded point list."""
    return [[r6(a), r6(b)] for a, b in points]


def mm(metres, denominator):
    """📏 Paper millimetres of a real length at a scale, as English text."""
    return f"{metres * 1000 / denominator:.2f}".rstrip("0").rstrip(".")


def mmde(metres, denominator):
    """📐 Paper millimetres of a real length at a scale, as German text (decimal comma)."""
    return mm(metres, denominator).replace(".", ",")


def ccw(ring):
    """🔄 The ring in counter-clockwise order (positive shoelace area)."""
    area = sum(ring[i][0] * ring[(i + 1) % len(ring)][1] - ring[(i + 1) % len(ring)][0] * ring[i][1] for i in range(len(ring)))
    return ring if area > 0 else list(reversed(ring))


def panel_y(index):
    """↕️ The underside height of panel `index` in the stored stack."""
    return STACK_Y0 + index * PANEL


def ped_id(r, c):
    """🔩 The bone id of the pedestal in crate row r (ahead) and column c (lateral)."""
    return f"pedestal-{r * 4 + c + 1:02d}"


PEDS = {}
for r in range(3):
    for c in range(4):
        PEDS[ped_id(r, c)] = {"x": PED_X[r], "z": PED_Z[c], "tx": FIELD_X0 + c * EDGE, "tz": -EDGE + r * EDGE, "n": r * 4 + c}
PED_ORDER = list(PEDS.keys())

BONE = {"yard": (0.0, 0.0, 0.0, 0), "pallet": (0.0, DECK_TOP, 0.0, 0), "stack": (STACK_X0 + EDGE, STACK_Y0, 0.0, 90), "crate": (CRATE_X0, DECK_TOP, 0.0, 0),
        "strap-rear-top": (STRAP_X["rear"], STRAP_SPLIT, 0.0, 0), "strap-front-top": (STRAP_X["front"], STRAP_SPLIT, 0.0, 0), "load-carrier": (FIELD_X0, FFH_UNDERSIDE + PANEL, LOAD_Z, 0)}
for bone, f in FIELD.items():
    BONE[bone] = (STACK_X0 + JITTER[f["index"]], panel_y(f["index"]), 0.0, 0)
for bone, p in PEDS.items():
    BONE[bone] = (p["x"], CRATE_FLOOR, p["z"], 90)


def part(pid, bone, x, y, z, material, tone, region, static=True, role="body", **extra):
    """🧱 One world-aligned box part: the number source of its solid and of its three drawings."""
    out = {"id": pid, "bone": bone, "x": x, "y": y, "z": z, "material": material, "tone": tone, "region": region, "static": static, "role": role}
    out.update(extra)
    return out


def local_box(p):
    """📦 The box geometry of a world part in the rest frame of its bone (u along the bone, v its normal, w lateral)."""
    ox, oy, oz, angle = BONE[p["bone"]]
    dx, dy, dz = p["x"][1] - p["x"][0], p["y"][1] - p["y"][0], p["z"][1] - p["z"][0]
    cx, cy, cz = (p["x"][0] + p["x"][1]) / 2 - ox, (p["y"][0] + p["y"][1]) / 2 - oy, (p["z"][0] + p["z"][1]) / 2 - oz
    if angle == 0:
        return {"kind": "box", "size": [r6(dx), r6(dy), r6(dz)], "transform": {"translation": [r6(cx), r6(cy), r6(cz)]}}
    return {"kind": "box", "size": [r6(dy), r6(dx), r6(dz)], "transform": {"translation": [r6(cy), r6(-cx), r6(cz)]}}


def local_rect(p):
    """▭ The side-elevation rectangle of a world part in the frame of its bone."""
    ox, oy, _, angle = BONE[p["bone"]]
    if angle == 0:
        return p["x"][0] - ox, p["x"][1] - ox, p["y"][0] - oy, p["y"][1] - oy
    return p["y"][0] - oy, p["y"][1] - oy, ox - p["x"][1], ox - p["x"][0]


def solid_of(p):
    """🧊 The volume solid of a part: its own geometry where it has one, else its box."""
    out = {"id": p["id"], "bone": p["bone"], "material": p["material"], "role": "body", "tone": p["tone"]}
    out.update(p["geom"] if "geom" in p else local_box(p))
    for flag in ("sheet", "slender"):
        if p.get(flag):
            out[flag] = True
    return out


def circle(cx, cy, r, n=24):
    """⭕ A polygon ring for a round hole."""
    return [(cx + r * math.cos(2 * math.pi * i / n), cy + r * math.sin(2 * math.pi * i / n)) for i in range(n)]


def panel_ring(cut=None):
    """🔲 The face of a panel as a ring of (u ahead, w lateral) on its own bone, optionally with the front left corner of the carpet cut off."""
    if cut is None:
        return [(0.0, -0.3), (EDGE, -0.3), (EDGE, 0.3), (0.0, 0.3)]
    a, b = cut
    return [(0.0, -0.3), (EDGE, -0.3), (EDGE, 0.3 - b), (EDGE - a, 0.3), (0.0, 0.3)]


def panel_extrude(index, v0, v1, cut=None):
    """🧩 A field panel layer: its face with grommet hole and cut corner pushed along the bone normal (plane zx: profile (w, u))."""
    geom = {"kind": "extrude", "profile": pt(ccw([(w, u) for u, w in panel_ring(cut)])), "plane": "zx", "from": r6(v0), "to": r6(v1)}
    if index in HOLES:
        hu, hw = HOLES[index]
        geom["holes"] = [pt(ccw(circle(hw, hu, HOLE_R)))]
    return geom


def panel_face_area(index, carpet):
    """📐 The face area of a panel layer without its hole and cut corner."""
    area = EDGE * EDGE
    if index in HOLES:
        area -= 12 * HOLE_R * HOLE_R * math.sin(math.pi / 12)
    if carpet and index in CUTS:
        area -= CUTS[index][0] * CUTS[index][1] / 2
    return area


def panel_mass(index):
    """⚖️ The mass of one panel: chipboard core, steel tray (bottom and four upturned edges) and carpet tile."""
    core = panel_face_area(index, False) * (CORE - TRAY) * RHO_CHIP
    tray = (panel_face_area(index, False) + 4 * EDGE * CORE) * TRAY * RHO_STEEL
    carpet = panel_face_area(index, True) * CARPET * RHO_CARPET
    return core + tray + carpet


def pallet_parts(scale):
    """🪵 The EUR pallet and the three battens of one scale as world boxes."""
    reg = dict(material="pallet-timber", region="timber")
    out = []
    if scale in (50, 100):
        for k, (z0, z1) in enumerate(ROW_Z):
            out.append(part(f"bottom-board-{SIDE_NAME[k]}", "pallet", (0.0, PALLET_L), (0.0, 0.022), (z0, z1), tone=0.4, kind="bottom", **reg))
        for i, (x0, x1) in enumerate(ROW_X):
            for k, (z0, z1) in enumerate(ROW_Z):
                out.append(part(f"block-{ROW_NAME[i]}-{SIDE_NAME[k]}", "pallet", (x0, x1), (0.022, 0.1), (z0, z1), tone=0.36, kind="block", **reg))
        for i, (x0, x1) in enumerate(ROW_X):
            out.append(part(f"cross-board-{ROW_NAME[i]}", "pallet", (x0, x1), (0.1, 0.122), (-0.4, 0.4), tone=0.44, kind="cross", **reg))
        if scale == 50:
            for k, (z0, z1) in enumerate(BOARD_Z):
                out.append(part(f"deck-board-{k + 1}", "pallet", (0.0, PALLET_L), (0.122, DECK_TOP), (z0, z1), tone=0.48, kind="deck", **reg))
        else:
            out.append(part("deck-plate", "pallet", (0.0, PALLET_L), (0.122, DECK_TOP), (-0.4, 0.4), tone=0.48, kind="deck", **reg))
    elif scale == 200:
        out.append(part("upper-plate", "pallet", (0.0, PALLET_L), (0.1, DECK_TOP), (-0.4, 0.4), tone=0.46, kind="deck", **reg))
        for i, (x0, x1) in enumerate(ROW_X):
            for k, (z0, z1) in enumerate(ROW_Z):
                out.append(part(f"foot-{ROW_NAME[i]}-{SIDE_NAME[k]}", "pallet", (x0, x1), (0.0, 0.1), (z0, z1), tone=0.38, kind="block", **reg))
    else:
        out.append(part("pallet-mass", "pallet", (0.0, PALLET_L), (0.0, DECK_TOP), (-0.4, 0.4), tone=0.42, kind="mass", front_ring=pallet_front_ring(), **reg,
                        geom={"kind": "extrude", "profile": pt(ccw([(y - DECK_TOP, z) for z, y in pallet_front_ring()])), "plane": "yz", "from": 0.0, "to": PALLET_L}))
    if scale < 500:
        for i, (x0, x1) in enumerate(BATTEN_X):
            out.append(part(f"batten-{ROW_NAME[i]}", "pallet", (x0, x1), (DECK_TOP, STACK_Y0), (-0.3, 0.3), tone=0.52, kind="batten", **reg))
    return out


def pallet_front_ring():
    """🔲 The front outline of the pallet with its two fork openings (lateral z, height y)."""
    return [(-0.4, 0.0), (-0.3, 0.0), (-0.3, 0.1), (-0.0725, 0.1), (-0.0725, 0.0), (0.0725, 0.0), (0.0725, 0.1), (0.3, 0.1), (0.3, 0.0), (0.4, 0.0), (0.4, DECK_TOP), (-0.4, DECK_TOP)]


def stock_parts(scale):
    """📚 The fourteen stock panels of one scale on the stack bone."""
    out = []
    if scale == 50:
        for i in range(N_STOCK):
            x = (STACK_X0 + JITTER[i], STACK_X0 + JITTER[i] + EDGE)
            y = panel_y(i)
            out.append(part(f"stock-{i + 1:02d}-tray", "stack", x, (y, y + CORE), (-0.3, 0.3), "tray-steel", TRAY_TONE[i], "panel-stock"))
            out.append(part(f"stock-{i + 1:02d}-carpet", "stack", x, (y + CORE, y + PANEL), (-0.3, 0.3), "carpet-worn", CARPET_TONE[i], "panel-stock", role="detail", sheet=True))
    elif scale == 100:
        for i in range(0, N_STOCK, 2):
            y = panel_y(i)
            out.append(part(f"stock-pair-{i // 2 + 1}", "stack", (STACK_X0, STACK_X0 + EDGE), (y, y + 2 * PANEL), (-0.3, 0.3), "tray-steel", TRAY_TONE[i], "panel-stock"))
    elif scale == 200:
        out.append(part("stock-block", "stack", (STACK_X0, STACK_X0 + EDGE), (STACK_Y0, STOCK_TOP), (-0.3, 0.3), "tray-steel", 0.68, "panel-stock"))
    else:
        out.append(part("stock-block", "stack", (STACK_X0, STACK_X0 + EDGE), (DECK_TOP, STOCK_TOP), (-0.3, 0.3), "tray-steel", 0.68, "panel-stock"))
    return out


def field_parts(scale):
    """🟫 The six field panels of one scale, each on its own travelling bone."""
    out = []
    for k, bone in enumerate(FIELD_ORDER):
        i = FIELD[bone]["index"]
        x0 = BONE[bone][0]
        x = (x0, x0 + EDGE)
        y = panel_y(i)
        region = f"floor-{bone}"
        if scale == 50:
            out.append(part(f"{bone}-tray", bone, x, (y, y + CORE), (-0.3, 0.3), "tray-steel", TRAY_TONE[i], region, static=False, index=i, geom=panel_extrude(i, 0.0, CORE)))
            out.append(part(f"{bone}-carpet", bone, x, (y + CORE, y + PANEL), (-0.3, 0.3), "carpet-worn", CARPET_TONE[i], region, static=False, role="detail", sheet=True, index=i, carpet=True,
                            geom=panel_extrude(i, CORE, PANEL, CUTS.get(i))))
        elif scale == 100:
            extra = {"geom": panel_extrude(i, 0.0, PANEL)} if i in HOLES else {}
            out.append(part(f"{bone}-plate", bone, x, (y, y + PANEL), (-0.3, 0.3), "carpet-worn", CARPET_TONE[i], region, static=False, index=i, carpet=True, **extra))
        elif scale == 200:
            out.append(part(f"{bone}-plate", bone, x, (y, y + PANEL), (-0.3, 0.3), "carpet-worn", 0.36, region, static=False, index=i))
        else:
            out.append(part(f"{bone}-plate", bone, (STACK_X0, STACK_X0 + EDGE), (y + PANEL - FEATURE[500], y + PANEL), (-0.3, 0.3), "carpet-worn", 0.36, region, static=False, index=i))
    return out


def crate_parts(scale):
    """📦 The timber crate of one scale: five 18 mm boards and two grip cleats at 1:50, five boards at 1:100, one mass at the coarse scales."""
    reg = dict(material="pallet-timber", region="timber")
    x0, x1 = CRATE_X0, CRATE_X0 + CRATE_L
    if scale >= 200:
        return [part("crate-mass", "crate", (x0, x1), (DECK_TOP, CRATE_RIM), (-0.3, 0.3), tone=0.5, **reg)]
    out = [
        part("crate-bottom", "crate", (x0, x1), (DECK_TOP, CRATE_FLOOR), (-0.3, 0.3), tone=0.46, **reg),
        part("crate-wall-rear", "crate", (x0, x0 + BOARD), (CRATE_FLOOR, CRATE_RIM), (-0.3, 0.3), tone=0.5, **reg),
        part("crate-wall-front", "crate", (x1 - BOARD, x1), (CRATE_FLOOR, CRATE_RIM), (-0.3, 0.3), tone=0.5, **reg),
        part("crate-end-right", "crate", (x0 + BOARD, x1 - BOARD), (CRATE_FLOOR, CRATE_RIM), (-0.3, -0.3 + BOARD), tone=0.54, **reg),
        part("crate-end-left", "crate", (x0 + BOARD, x1 - BOARD), (CRATE_FLOOR, CRATE_RIM), (0.3 - BOARD, 0.3), tone=0.54, **reg),
    ]
    if scale == 50:
        out.append(part("crate-cleat-right", "crate", (x0 + 0.1, x1 - 0.1), (CRATE_RIM - 0.064, CRATE_RIM - 0.024), (-0.3 - BOARD, -0.3), tone=0.42, **reg))
        out.append(part("crate-cleat-left", "crate", (x0 + 0.1, x1 - 0.1), (CRATE_RIM - 0.064, CRATE_RIM - 0.024), (0.3, 0.3 + BOARD), tone=0.42, **reg))
    return out


def ped_profile(scale):
    """🔩 The half profile [axial, radial] of a pedestal of one scale, from the base plate to the head."""
    if scale == 50:
        return [(0.0, 0.05), (0.004, 0.05), (0.004, 0.0125), (0.11, 0.0125), (0.11, 0.016), (0.124, 0.016), (0.124, 0.008), (0.192, 0.008)]
    if scale == 100:
        return [(0.0, 0.05), (0.004, 0.05), (0.004, 0.0125), (0.11, 0.0125), (0.11, 0.008), (0.184, 0.008), (0.184, 0.045), (PED_H, 0.045)]
    if scale == 200:
        return [(0.0, 0.05), (0.03, 0.05), (0.03, 0.015), (0.17, 0.015), (0.17, 0.045), (PED_H, 0.045)]
    return [(0.0, 0.045), (PED_H, 0.045)]


HEAD = {"u": (0.192, PED_H), "half": 0.045}


def ped_solids(scale):
    """🔩 The twelve pedestals of one scale: a turned stem (base plate, tube, nut, threaded stud) and at 1:50 the square head plate with its gasket."""
    out = []
    for bone in PED_ORDER:
        tone = PED_TONE[PEDS[bone]["n"]]
        out.append({"id": f"{bone}-stem" if scale == 50 else f"{bone}-body", "bone": bone, "material": "pedestal-steel", "role": "body", "tone": tone, "kind": "revolve", "profile": pt(ped_profile(scale)), "axis": [1, 0, 0], "origin": [0, 0, 0]})
        if scale == 50:
            out.append({"id": f"{bone}-head", "bone": bone, "material": "pedestal-steel", "role": "body", "tone": round(tone - 0.08, 3), "kind": "box", "size": [0.008, 0.09, 0.09], "transform": {"translation": [0.196, 0, 0]}})
    return out


def ped_outline(scale):
    """🔩 The closed outline of a pedestal (axial, lateral) mirrored about its axis, head included."""
    half = ped_profile(scale) + ([(0.192, 0.045), (PED_H, 0.045)] if scale == 50 else [])
    return half + [(a, -r) for a, r in reversed(half)]


def strap_solids(prefix=""):
    """🎗️ The two PET straps around the stack as slender 16 x 0.9 mm strips: a lower U (bottom run under the lowest panel and two legs) on the pallet and an upper U (two legs and the top run) on its own sliding bone."""
    out = []
    span = EDGE + 2 * STRAP_T
    for name, xs in STRAP_X.items():
        top = f"strap-{name}-top"
        py = BONE["pallet"][1]
        ty = BONE[top][1]
        base = {"material": "pet-strap", "role": "body", "tone": 0.22, "kind": "box", "slender": True}
        out.append({"id": f"{prefix}strap-{name}-under", "bone": "pallet", **base, "size": [STRAP_W, STRAP_T, r6(span)], "transform": {"translation": [r6(xs), r6(STACK_Y0 - STRAP_T / 2 - py), 0]}})
        for side, zc in (("right", -STRAP_Z), ("left", STRAP_Z)):
            out.append({"id": f"{prefix}strap-{name}-lower-{side}", "bone": "pallet", **base, "size": [STRAP_W, r6(STRAP_SPLIT - STACK_Y0), STRAP_T], "transform": {"translation": [r6(xs), r6((STRAP_SPLIT + STACK_Y0) / 2 - py), r6(zc)]}})
            out.append({"id": f"{prefix}strap-{name}-upper-{side}", "bone": top, **base, "size": [STRAP_W, r6(STACK_TOP - STRAP_SPLIT), STRAP_T], "transform": {"translation": [0, r6((STACK_TOP - STRAP_SPLIT) / 2), r6(zc)]}})
        out.append({"id": f"{prefix}strap-{name}-over", "bone": top, **base, "size": [STRAP_W, STRAP_T, r6(span)], "transform": {"translation": [0, r6(STACK_TOP + STRAP_T / 2 - ty), 0]}})
    return out


def box_parts(scale):
    """🧱 Every box part of one scale in drawing order of the groups."""
    return pallet_parts(scale) + stock_parts(scale) + field_parts(scale) + crate_parts(scale)


FIELD_SECTION = ["-v", "-u", "+u", "-w", "+w"]


def volume(scale):
    """🧊 The body, thermal and structure lists of one scale."""
    parts = box_parts(scale)
    body = [solid_of(p) for p in parts]
    thermal = []
    for p in parts:
        if p["region"].startswith("floor-"):
            i = p["index"]
            if scale == 50 and not p.get("carpet"):
                common = {"bone": p["bone"], "role": "body", "region": p["region"]}
                thermal.append({"id": f"th-{p['bone']}-tray", **common, "material": "tray-steel", "tone": p["tone"], "layer": "tray", **panel_extrude(i, 0.0, TRAY)})
                thermal.append({"id": f"th-{p['bone']}-core", **common, "material": "chipboard", "tone": 0.6, "layer": "core", **panel_extrude(i, TRAY, CORE)})
            elif scale == 50:
                thermal.append({"id": f"th-{p['id']}", "of": p["id"], "region": p["region"], "layer": "carpet", "sectionFaces": FIELD_SECTION})
            else:
                thermal.append({"id": f"th-{p['id']}", "of": p["id"], "region": p["region"], "sectionFaces": FIELD_SECTION})
        else:
            thermal.append({"id": f"th-{p['id']}", "of": p["id"], "region": p["region"]})
    peds = ped_solids(scale)
    body += peds
    thermal += [{"id": f"th-{s['id']}", "of": s["id"], "region": "pedestal-steel"} for s in peds]
    if scale < 500:
        straps = strap_solids()
        body += straps
        thermal += [{"id": f"th-{s['id']}", "of": s["id"], "region": "strapping"} for s in straps]
    else:
        for s in strap_solids("th-"):
            s["region"] = "strapping"
            thermal.append(s)
    return {"status": "authored", "denominator": scale, "body": body, "thermal": thermal, "structure": structure_list(scale), "decisions": volume_decisions(scale)}


def st(pid, bone, x, y, z, material, member, kind, tone=0.5, **extra):
    """🏗️ One structural box from world numbers."""
    p = part(pid, bone, x, y, z, material, tone, None)
    out = {"id": pid, "bone": bone, "material": material, "role": "body", "tone": tone, **local_box(p), "member": member, "part": kind}
    out.update(extra)
    return out


def structure_list(scale):
    """🏗️ The load path of one scale: pallet deck on cross boards and blocks, battens, the stock column, six panel plates, the crate bottom and twelve pedestal tubes."""
    out = []
    t = "pallet-timber"
    if scale == 50:
        for k, (z0, z1) in enumerate(BOARD_Z):
            out.append(st(f"st-deck-board-{k + 1}", "pallet", (0.0, PALLET_L), (0.122, DECK_TOP), (z0, z1), t, "pallet", "member"))
    elif scale == 100:
        out.append(st("st-deck", "pallet", (0.0, PALLET_L), (0.122, DECK_TOP), (-0.4, 0.4), t, "pallet", "member"))
    elif scale == 200:
        out.append(st("st-deck", "pallet", (0.0, PALLET_L), (0.1, DECK_TOP), (-0.4, 0.4), t, "pallet", "member"))
    else:
        out.append(st("st-pallet", "pallet", (0.0, PALLET_L), (0.0, DECK_TOP), (-0.4, 0.4), t, "pallet", "member"))
    if scale <= 100:
        for i, (x0, x1) in enumerate(ROW_X):
            out.append(st(f"st-cross-board-{ROW_NAME[i]}", "pallet", (x0, x1), (0.1, 0.122), (-0.4, 0.4), t, "pallet", "member", 0.45))
    if scale < 500:
        for i, (x0, x1) in enumerate(ROW_X):
            for k, (z0, z1) in enumerate(ROW_Z):
                out.append(st(f"st-block-{ROW_NAME[i]}-{SIDE_NAME[k]}", "pallet", (x0, x1), (0.0, 0.1), (z0, z1), t, "pallet", "joint", 0.4))
        for i, (x0, x1) in enumerate(BATTEN_X):
            out.append(st(f"st-batten-{ROW_NAME[i]}", "pallet", (x0, x1), (DECK_TOP, STACK_Y0), (-0.3, 0.3), t, "pallet", "joint", 0.52))
    y0 = STACK_Y0 if scale < 500 else DECK_TOP
    out.append(st("st-stack", "stack", (STACK_X0, STACK_X0 + EDGE), (y0, STOCK_TOP), (-0.3, 0.3), "chipboard", "stack", "member", 0.6))
    for bone in FIELD_ORDER:
        i = FIELD[bone]["index"]
        y = panel_y(i)
        x0 = BONE[bone][0] if scale == 50 else STACK_X0
        lo = y if scale < 500 else y + PANEL - FEATURE[500]
        out.append(st(f"st-{bone}", bone, (x0, x0 + EDGE), (lo, y + PANEL), (-0.3, 0.3), "chipboard", bone, "member", 0.62))
    bottom = {50: BOARD, 100: BOARD, 200: 0.03, 500: 0.075}[scale]
    out.append(st("st-crate-bottom", "crate", (CRATE_X0, CRATE_X0 + CRATE_L), (DECK_TOP, DECK_TOP + bottom), (-0.3 + BOARD, 0.3 - BOARD), t, "crate", "member", 0.46))
    for bone in PED_ORDER:
        tube = {"id": f"st-{bone}", "bone": bone, "material": "pedestal-steel", "role": "body", "tone": 0.5, "kind": "revolve", "profile": pt([(0.0, 0.0125), (PED_H, 0.0125)]), "axis": [1, 0, 0], "origin": [0, 0, 0], "member": bone, "part": "member"}
        if scale >= 200:
            tube["slender"] = True
        out.append(tube)
    return out


def shape(sid, bone, role, z, filled, tone, geometry, **extra):
    """✏️ One 2D shape."""
    out = {"id": sid, "bone": bone, "role": role, "z": round(z, 4), "filled": filled, "tone": tone}
    out.update(geometry)
    out.update(extra)
    return out


def poly(points, closed=True):
    """📐 A poly geometry."""
    return {"kind": "poly", "points": pt(points), "closed": closed}


def holed_path(ring, hole):
    """🕳️ A path geometry of an outer ring with one hole as its second subpath (even-odd), so the drawing is open where the solid is."""
    sub = lambda points: "M " + " L ".join(f"{r6(x)} {r6(y)}" for x, y in points) + " Z"
    return {"kind": "path", "d": f"{sub(ring)} {sub(hole)}"}


def rect_poly(x0, x1, y0, y1):
    """▭ A rectangle as a closed poly."""
    return poly([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])


def hidden(p, parts, view):
    """🙈 Whether a static part is wholly covered in a view by one nearer static part (moving parts are always drawn and never hide)."""
    if not p["static"]:
        return False
    for n, q in enumerate(parts):
        if q is p or not q["static"]:
            continue
        if view == "elevation":
            a, b, near = ("x", "y", q["z"][0] < p["z"][0] - 1e-9 or (abs(q["z"][0] - p["z"][0]) < 1e-9 and n < parts.index(p)))
        elif view == "front":
            a, b, near = ("z", "y", q["x"][1] > p["x"][1] + 1e-9 or (abs(q["x"][1] - p["x"][1]) < 1e-9 and n < parts.index(p)))
        else:
            a, b, near = ("x", "z", q["y"][1] > p["y"][1] + 1e-9 or (abs(q["y"][1] - p["y"][1]) < 1e-9 and n < parts.index(p)))
        if near and q[a][0] <= p[a][0] + 1e-9 and q[a][1] >= p[a][1] - 1e-9 and q[b][0] <= p[b][0] + 1e-9 and q[b][1] >= p[b][1] - 1e-9:
            return True
    return False


CARPET_PEN = 0.12
WEAR = {
    "panel-1": [(0.08, -0.2), (0.3, -0.24), (0.52, -0.1), (0.5, 0.12), (0.26, 0.2), (0.1, 0.05)],
    "panel-2": [(0.1, -0.05), (0.34, -0.2), (0.5, -0.02), (0.44, 0.2), (0.2, 0.22)],
    "panel-3": [(0.28, -0.24), (0.52, -0.2), (0.54, 0.1), (0.36, 0.22), (0.24, 0.02)],
    "panel-4": [(0.06, -0.22), (0.3, -0.16), (0.42, 0.04), (0.3, 0.24), (0.08, 0.16)],
    "panel-5": [(0.12, -0.18), (0.4, -0.22), (0.46, 0.0), (0.28, 0.14), (0.1, 0.08)],
    "panel-6": [(0.06, -0.24), (0.24, -0.26), (0.34, -0.06), (0.22, 0.2), (0.07, 0.22)],
}


def box_shapes(scale):
    """✏️ The three drawings of the box parts of one scale: each visible part a closed filled shape from the numbers of its solid, with the traces of use as detail and texture shapes."""
    elev, front, plan = [], [], []
    parts = box_parts(scale)
    for p in parts:
        reg = {"region": p["region"], "material": p["material"]}
        if scale == 500 and p["id"] == "stock-block":
            reg = {"regions": ["panel-stock", "strapping"], "material": p["material"]}
        role = p["role"]
        pen = {"penMm": 0.1} if role == "detail" else {}
        bias = {"bottom": -0.02, "block": -0.01, "cross": 0.01, "deck": 0.02}.get(p.get("kind"), 0.0)
        strip = role == "detail" and p["material"] == "carpet-worn"
        if not hidden(p, parts, "elevation"):
            a, b, c, d = local_rect(p)
            if strip and BONE[p["bone"]][3] == 0:
                elev.append(shape(p["id"], p["bone"], role, 5 - 5 * p["z"][0] + 0.03, False, p["tone"], poly([(a, (c + d) / 2), (b, (c + d) / 2)], closed=False), region=p["region"], penMm=CARPET_PEN))
            elif strip:
                elev.append(shape(p["id"], p["bone"], role, 5 - 5 * p["z"][0] + 0.03, False, p["tone"], poly([((a + b) / 2, c), ((a + b) / 2, d)], closed=False), region=p["region"], penMm=CARPET_PEN))
            else:
                elev.append(shape(p["id"], p["bone"], role, 5 - 5 * p["z"][0] + bias, True, p["tone"], rect_poly(a, b, c, d), **reg, **pen))
        if not hidden(p, parts, "front"):
            ring = p["front_ring"] if "front_ring" in p else [(p["z"][0], p["y"][0]), (p["z"][1], p["y"][0]), (p["z"][1], p["y"][1]), (p["z"][0], p["y"][1])]
            if strip:
                ym = (p["y"][0] + p["y"][1]) / 2
                front.append(shape(p["id"], p["bone"], role, 5 * p["x"][1] + 0.03, False, p["tone"], poly([(p["z"][0], ym), (p["z"][1], ym)], closed=False), region=p["region"], penMm=CARPET_PEN))
            else:
                front.append(shape(p["id"], p["bone"], role, 5 * p["x"][1] + bias, True, p["tone"], poly(ring), **reg, **pen))
        if not hidden(p, parts, "plan") and not (scale == 50 and p["bone"] == "stack" and not p["id"].startswith(f"stock-{N_STOCK:02d}")):
            ring = [(p["x"][0], p["z"][0]), (p["x"][1], p["z"][0]), (p["x"][1], p["z"][1]), (p["x"][0], p["z"][1])]
            extra = {}
            if p.get("carpet"):
                i = p["index"]
                if scale == 50 and i in CUTS:
                    ring = [(p["x"][0] + u, w) for u, w in panel_ring(CUTS[i])]
                if scale <= 100:
                    extra["hatch"] = "carpet"
            through = "geom" in p and p.get("index") in HOLES
            face = holed_path(ring, circle(p["x"][0] + HOLES[p["index"]][0], HOLES[p["index"]][1], HOLE_R)) if through else poly(ring)
            plan.append(shape(p["id"], p["bone"], role, 5 * p["y"][1], True, p["tone"], face, **reg, **pen, **extra))
            if p.get("carpet") and scale <= 100:
                i = p["index"]
                if scale == 50:
                    plan.append(shape(f"{p['bone']}-wear", p["bone"], "texture", 5 * p["y"][1] + 0.01, True, round(p["tone"] + 0.14, 3), poly([(p["x"][0] + u, w) for u, w in WEAR[p["bone"]]]), region=p["region"]))
                if i in HOLES:
                    hu, hw = HOLES[i]
                    plan.append(shape(f"{p['bone']}-grommet", p["bone"], "detail", 5 * p["y"][1] + 0.02, False, 0.12, {"kind": "ellipse", "cx": r6(p["x"][0] + hu), "cy": r6(hw), "rx": HOLE_R, "ry": HOLE_R}, region=p["region"]))
    if scale == 50:
        mid = (CRATE_FLOOR + CRATE_RIM) / 2 - DECK_TOP
        elev.append(shape("crate-board-joint", "crate", "detail", 6.6, False, 0.3, poly([(0.0, mid), (CRATE_L, mid)], closed=False), region="timber"))
        front.append(shape("crate-board-joint", "crate", "detail", 5 * (CRATE_X0 + CRATE_L) + 0.01, False, 0.3, poly([(-0.3, mid + DECK_TOP), (0.3, mid + DECK_TOP)], closed=False), region="timber"))
    return elev, front, plan


def ped_shapes(scale):
    """🔩 The drawings of the twelve pedestals: the turned outline in both elevations, base circle and head plate in plan."""
    elev, front, plan = [], [], []
    reg = {"region": "pedestal-steel", "material": "pedestal-steel"}
    for bone in PED_ORDER:
        p = PEDS[bone]
        tone = PED_TONE[p["n"]]
        ring = ped_outline(scale)
        elev.append(shape(f"{bone}-outline", bone, "body", 5 - 5 * p["z"], True, tone, poly(ring), **reg))
        front.append(shape(f"{bone}-outline", bone, "body", 5 * p["x"], True, tone, poly([(p["z"] + r, CRATE_FLOOR + a) for a, r in ring]), **reg))
        if scale == 500:
            plan.append(shape(f"{bone}-head", bone, "body", 5 * (CRATE_FLOOR + PED_H), True, tone, {"kind": "ellipse", "cx": p["x"], "cy": p["z"], "rx": 0.045, "ry": 0.045}, **reg))
            continue
        plan.append(shape(f"{bone}-base", bone, "body", 5 * (CRATE_FLOOR + 0.004), True, tone, {"kind": "ellipse", "cx": p["x"], "cy": p["z"], "rx": 0.05, "ry": 0.05}, **reg))
        if scale == 50:
            plan.append(shape(f"{bone}-head", bone, "body", 5 * (CRATE_FLOOR + PED_H), True, round(tone - 0.08, 3), rect_poly(p["x"] - 0.045, p["x"] + 0.045, p["z"] - 0.045, p["z"] + 0.045), **reg))
        else:
            plan.append(shape(f"{bone}-head", bone, "body", 5 * (CRATE_FLOOR + PED_H), True, round(tone - 0.08, 3), {"kind": "ellipse", "cx": p["x"], "cy": p["z"], "rx": 0.045, "ry": 0.045}, **reg))
    return elev, front, plan


def strap_shapes(scale):
    """🎗️ The drawings of the two straps: filled 16 mm strips where a strap is seen broadside (side elevation, plan), its loop as two U strokes in the front elevation; single strokes at 1:200, not drawn at 1:500."""
    elev, front, plan = [], [], []
    if scale == 500:
        return elev, front, plan
    py = BONE["pallet"][1]
    for name, xs in STRAP_X.items():
        top = f"strap-{name}-top"
        tx, ty = BONE[top][0], BONE[top][1]
        if scale <= 100:
            reg = {"region": "strapping", "material": "pet-strap"}
            elev.append(shape(f"strap-{name}-lower-right", "pallet", "detail", 8.1, True, 0.22, rect_poly(xs - STRAP_W / 2, xs + STRAP_W / 2, STACK_Y0 - py, STRAP_SPLIT - py), **reg))
            elev.append(shape(f"strap-{name}-upper-right", top, "detail", 8.1, True, 0.22, rect_poly(xs - STRAP_W / 2 - tx, xs + STRAP_W / 2 - tx, 0.0, STACK_TOP - ty), **reg))
            plan.append(shape(f"strap-{name}-over", top, "detail", 5 * STACK_TOP + 0.05, True, 0.22, rect_poly(xs - STRAP_W / 2, xs + STRAP_W / 2, -STRAP_Z, STRAP_Z), **reg))
        else:
            elev.append(shape(f"strap-{name}-lower-right", "pallet", "detail", 8.1, False, 0.22, poly([(xs, STACK_Y0 - py), (xs, STRAP_SPLIT - py)], closed=False), region="strapping"))
            elev.append(shape(f"strap-{name}-upper-right", top, "detail", 8.1, False, 0.22, poly([(xs - tx, 0.0), (xs - tx, STACK_TOP - ty)], closed=False), region="strapping"))
            plan.append(shape(f"strap-{name}-over", top, "detail", 5 * STACK_TOP + 0.05, False, 0.22, poly([(xs, -STRAP_Z), (xs, STRAP_Z)], closed=False), region="strapping"))
        lo = STACK_Y0 - STRAP_T / 2
        hi = STACK_TOP + STRAP_T / 2
        front.append(shape(f"strap-{name}-lower-loop", "pallet", "detail", 5 * xs + 0.3, False, 0.22, poly([(-STRAP_Z, STRAP_SPLIT), (-STRAP_Z, lo), (STRAP_Z, lo), (STRAP_Z, STRAP_SPLIT)], closed=False), region="strapping"))
        front.append(shape(f"strap-{name}-upper-loop", top, "detail", 5 * xs + 0.3, False, 0.22, poly([(-STRAP_Z, STRAP_SPLIT), (-STRAP_Z, hi), (STRAP_Z, hi), (STRAP_Z, STRAP_SPLIT)], closed=False), region="strapping"))
    return elev, front, plan


PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.25},
    500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25},
}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES = {
    50: [{"id": "carpet", "title": T("Carpet pile, worn", "Teppichflor, abgetreten"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.6, "penMm": 0.1}],
    100: [{"id": "carpet", "title": T("Carpet pile, worn", "Teppichflor, abgetreten"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.8, "penMm": 0.1}],
    200: [],
    500: [],
}


def rep_decisions(scale):
    """📝 The design decisions of the representation of one scale."""
    d = scale
    if scale == 50:
        return {
            "silhouette": T(f"Side elevation: the EUR pallet (1200 x 144 mm, {mm(1.2, d)} x {mm(0.144, d)} mm on paper) with bottom board, blocks, cross-board ends and deck board; on it three 60 x 40 mm battens carrying the stack of twenty panels, each a 38 mm steel-clad edge ({mm(CORE, d)} mm) under its 6 mm carpet tile, hand-stacked up to 5 mm out of line, with two strap strips; beside it the board crate with its grip cleat and the heads of the pedestals standing above its rim. Front view: the crate front with the pedestal heads, behind it the stack with the strap loop. Plan: deck boards, the top carpet tile with its cable grommet hole and worn patch, the crate with twelve pedestals.", f"Seitenansicht: die EUR-Palette (1200 x 144 mm, auf Papier {mmde(1.2, d)} x {mmde(0.144, d)} mm) mit Bodenbrett, Klötzen, Querbrettenden und Deckbrett; darauf drei Kanthölzer 60 x 40 mm unter dem Stapel aus zwanzig Platten, jede eine 38 mm hohe Stahlblechkante ({mmde(CORE, d)} mm) unter ihrer 6-mm-Teppichfliese, von Hand bis 5 mm versetzt gestapelt, mit zwei Bandstreifen; daneben die Bretterkiste mit Griffleiste und den Köpfen der Stützen über ihrem Rand. Vorderansicht: die Kistenstirn mit den Stützenköpfen, dahinter der Stapel mit der Bandschlaufe. Draufsicht: Deckbretter, die oberste Teppichfliese mit Kabelauslass und Laufspur, die Kiste mit zwölf Stützen."),
            "retained": T("Every panel with its tray edge and its carpet tile, the 5 mm stacking offsets, the battens, every board and block of the pallet, the crate boards with board joint and cleats, each pedestal with base plate, tube, lock nut, threaded stud and head plate, both straps, the grommet hole of 80 mm and the cut carpet corner.", "Jede Platte mit Wannenkante und Teppichfliese, der Stapelversatz bis 5 mm, die Kanthölzer, jedes Brett und jeder Klotz der Palette, die Kistenbretter mit Brettfuge und Griffleisten, jede Stütze mit Fußplatte, Rohr, Kontermutter, Gewindestab und Kopfplatte, beide Bänder, der 80-mm-Kabelauslass und die abgeschnittene Teppichecke."),
            "merged": T("Chipboard core and its 0.5 mm steel tray are one 38 mm shape; the lock nut is drawn round.", "Spanplattenkern und seine 0,5-mm-Stahlwanne sind eine 38-mm-Form; die Kontermutter ist rund gezeichnet."),
            "omitted": T("Nails and brand marks of the pallet, the thread of the studs, the gasket crosses of the heads, strap seals and the adhesive residue under the tiles.", "Nägel und Brandzeichen der Palette, das Gewinde der Stäbe, die Dichtungskreuze der Köpfe, Bandverschlüsse und die Kleberreste unter den Fliesen."),
            "thinElements": T(f"The 6 mm carpet tile is a filled strip of {mm(CARPET, d)} mm in a 0.1 mm pen; the 0.9 mm PET strap is a filled 16 mm strip (0.32 mm) seen broadside and a stroke on its centre line in the front view; the 4 mm base plates belong to the pedestal outline.", f"Die 6-mm-Teppichfliese ist ein gefüllter Streifen von {mmde(CARPET, d)} mm in 0,1-mm-Feder; das 0,9-mm-PET-Band ist breit gesehen ein gefüllter 16-mm-Streifen (0,32 mm) und in der Vorderansicht ein Strich auf seiner Mittellinie; die 4-mm-Fußplatten gehören zur Stützenkontur."),
            "hatching": T("Stipple on the carpet tiles in plan, a lighter worn patch on each field tile; timber and steel in view are not hatched.", "Punktierung auf den Teppichfliesen in der Draufsicht, eine hellere Laufspur auf jeder Feldfliese; Holz und Stahl in Ansicht sind nicht schraffiert."),
            "styles": T("Outline 0.35 mm, straps and board joint 0.18 mm, carpet strips 0.1 mm; tray edges tone 0.64 to 0.73 (dulled zinc), carpet 0.3 to 0.42 (the more worn the lighter), pedestals 0.45 to 0.56 (zinc with rust film), timber 0.36 to 0.54.", "Kontur 0,35 mm, Bänder und Brettfuge 0,18 mm, Teppichstreifen 0,1 mm; Wannenkanten Ton 0,64 bis 0,73 (stumpfes Zink), Teppich 0,3 bis 0,42 (je abgetretener, desto heller), Stützen 0,45 bis 0,56 (Zink mit Rostfilm), Holz 0,36 bis 0,54."),
            "overlays": T("Pallet with battens, stock stack, each field panel, crate, each pedestal and the strap tops are separate cells; every field panel carries its own thermal region so the reinstalled floor reads panel by panel.", "Palette mit Kanthölzern, Lagerstapel, jede Feldplatte, Kiste, jede Stütze und die Bandoberteile sind eigene Zellen; jede Feldplatte trägt ihre eigene thermische Region, damit der wieder eingebaute Boden Platte für Platte lesbar ist."),
        }
    if scale == 100:
        return {
            "silhouette": T(f"As 1:50 at half size: pallet {mm(1.2, d)} x {mm(0.144, d)} mm with blocks, cross boards and bottom boards under one deck plate; three battens; twenty panels as plain 44 mm plates ({mm(PANEL, d)} mm) stacked flush; the crate of five boards with the pedestal heads above the rim; straps as strips.", f"Wie 1:50 in halber Größe: Palette {mmde(1.2, d)} x {mmde(0.144, d)} mm mit Klötzen, Querbrettern und Bodenbrettern unter einer Deckplatte; drei Kanthölzer; zwanzig Platten als einfache 44-mm-Scheiben ({mmde(PANEL, d)} mm) bündig gestapelt; die Kiste aus fünf Brettern mit den Stützenköpfen über dem Rand; Bänder als Streifen."),
            "retained": T("Every panel and its joint, the battens and the gap they leave under the stack, blocks and fork openings, the open crate, each pedestal with base, tube, stud and head, the grommet holes.", "Jede Platte und ihre Fuge, die Kanthölzer und der Spalt unter dem Stapel, Klötze und Gabelöffnungen, die offene Kiste, jede Stütze mit Fuß, Rohr, Stab und Kopf, die Kabelauslässe."),
            "merged": T("Panel and carpet tile are one 44 mm plate (the tile alone is 0.06 mm); the five deck boards are one plate; the head plate is round and one with the stem; the stacking offsets (0.05 mm) are straightened.", "Platte und Teppichfliese sind eine 44-mm-Scheibe (die Fliese allein misst 0,06 mm); die fünf Deckbretter sind eine Platte; die Kopfplatte ist rund und eins mit dem Schaft; der Stapelversatz (0,05 mm) ist begradigt."),
            "omitted": T("Grip cleats, the board joint of the crate, the lock nut, the cut carpet corners and the worn patches.", "Griffleisten, die Brettfuge der Kiste, die Kontermutter, die abgeschnittenen Teppichecken und die Laufspuren."),
            "thinElements": T("Straps as filled 16 mm strips (0.16 mm) in the 0.13 mm detail pen, strokes in the front view.", "Bänder als gefüllte 16-mm-Streifen (0,16 mm) in der 0,13-mm-Detailfeder, Striche in der Vorderansicht."),
            "hatching": T("Stipple on the carpet tiles in plan.", "Punktierung auf den Teppichfliesen in der Draufsicht."),
            "styles": T("Outline 0.25 mm, straps 0.13 mm; panels 0.64 to 0.73 in the stack and 0.33 to 0.42 for the field tiles, pedestals 0.45 to 0.56, timber 0.36 to 0.54.", "Kontur 0,25 mm, Bänder 0,13 mm; Platten 0,64 bis 0,73 im Stapel und 0,33 bis 0,42 für die Feldfliesen, Stützen 0,45 bis 0,56, Holz 0,36 bis 0,54."),
            "overlays": T("Cells as at 1:50.", "Zellen wie bei 1:50."),
        }
    if scale == 200:
        return {
            "silhouette": T(f"Pallet {mm(1.2, d)} x {mm(0.144, d)} mm as an upper plate on nine feet; three battens; the fourteen stock panels one block of 616 mm ({mm(0.616, d)} mm), the six field panels single 44 mm plates on top; the crate one mass with the pedestal heads above it; straps as single strokes.", f"Palette {mmde(1.2, d)} x {mmde(0.144, d)} mm als obere Platte auf neun Füßen; drei Kanthölzer; die vierzehn Lagerplatten ein Block von 616 mm ({mmde(0.616, d)} mm), die sechs Feldplatten einzelne 44-mm-Scheiben darauf; die Kiste eine Masse mit den Stützenköpfen darüber; Bänder als einzelne Striche."),
            "retained": T("Overall size, fork openings, the gap under the stack, six field panels that can leave, twelve pedestals with base, shaft and head.", "Gesamtgröße, Gabelöffnungen, der Spalt unter dem Stapel, sechs Feldplatten, die den Stapel verlassen können, zwölf Stützen mit Fuß, Schaft und Kopf."),
            "merged": T("Deck and cross boards are one 44 mm plate, block and bottom board one foot; the stock panels are one block; the open crate is a filled mass (its 18 mm boards are 0.09 mm); tube, nut and stud of a pedestal are one 30 mm shaft, base and head 30 mm thick.", "Deck- und Querbretter sind eine 44-mm-Platte, Klotz und Bodenbrett ein Fuß; die Lagerplatten sind ein Block; die offene Kiste ist eine gefüllte Masse (ihre 18-mm-Bretter messen 0,09 mm); Rohr, Mutter und Stab einer Stütze sind ein 30-mm-Schaft, Fuß und Kopf 30 mm dick."),
            "omitted": T("Panel joints inside the stock block, carpet tiles as separate layers, grommet holes, cleats.", "Plattenfugen im Lagerblock, Teppichfliesen als eigene Schichten, Kabelauslässe, Griffleisten."),
            "thinElements": T("The 16 mm straps (0.08 mm) are single strokes in the 0.1 mm detail pen.", "Die 16-mm-Bänder (0,08 mm) sind einzelne Striche in der 0,1-mm-Detailfeder."),
            "hatching": T("None.", "Keine."),
            "styles": T("Outline 0.18 mm, straps 0.1 mm; stock 0.68, field panels 0.36, pedestals 0.45 to 0.56, timber 0.38 to 0.52.", "Kontur 0,18 mm, Bänder 0,1 mm; Lager 0,68, Feldplatten 0,36, Stützen 0,45 bis 0,56, Holz 0,38 bis 0,52."),
            "overlays": T("Pallet, stock block, field panels, crate, pedestals and strap tops are separate cells.", "Palette, Lagerblock, Feldplatten, Kiste, Stützen und Bandoberteile sind eigene Zellen."),
        }
    return {
        "silhouette": T(f"The loaded pallet {mm(1.2, d)} x {mm(1.064, d)} mm: the pallet a strip of 144 mm (0.29 mm), in the front view with its two fork openings; the stock one block down to the deck; each field panel a 75 mm strip (0.15 mm); the crate one block; each pedestal a 90 mm cylinder of 200 mm.", f"Die beladene Palette {mmde(1.2, d)} x {mmde(1.064, d)} mm: die Palette ein Streifen von 144 mm (0,29 mm), in der Vorderansicht mit ihren zwei Gabelöffnungen; das Lager ein Block bis auf das Deck; jede Feldplatte ein 75-mm-Streifen (0,15 mm); die Kiste ein Block; jede Stütze ein 90-mm-Zylinder von 200 mm."),
        "retained": T("Pallet height, the stack beside the lower crate, the fork openings in the front view, six field panels and twelve pedestals that can leave for the field.", "Palettenhöhe, der Stapel neben der niedrigeren Kiste, die Gabelöffnungen in der Vorderansicht, sechs Feldplatten und zwölf Stützen, die ins Feld gehen können."),
        "merged": T("The whole pallet is one body; battens and stock panels are one block; the crate is a filled block; a pedestal is one cylinder.", "Die ganze Palette ist ein Körper; Kanthölzer und Lagerplatten sind ein Block; die Kiste ist ein gefüllter Block; eine Stütze ist ein Zylinder."),
        "omitted": T("Joints, tiles, holes, boards and blocks; the straps are merged into the outline of the stock block, which carries both regions.", "Fugen, Fliesen, Auslässe, Bretter und Klötze; die Bänder gehen in der Kontur des Lagerblocks auf, die beide Regionen trägt."),
        "thinElements": T("Widened for print: the 44 mm panels are drawn 75 mm thick (0.15 mm), each reaching 31 mm down into the panel below so that the stack keeps its height; the pedestal tube of 25 mm and its 100 mm base are one 90 mm cylinder (0.18 mm); the straps (16 mm) are not drawn.", "Für den Druck verbreitert: die 44-mm-Platten sind 75 mm dick gezeichnet (0,15 mm) und greifen je 31 mm nach unten in die Platte darunter, sodass der Stapel seine Höhe behält; das 25-mm-Stützenrohr und sein 100-mm-Fuß sind ein 90-mm-Zylinder (0,18 mm); die Bänder (16 mm) werden nicht gezeichnet."),
        "hatching": T("None.", "Keine."),
        "styles": T("Outline 0.18 mm; stock 0.68, field panels 0.36, pedestals 0.45 to 0.56, timber 0.42 to 0.5.", "Kontur 0,18 mm; Lager 0,68, Feldplatten 0,36, Stützen 0,45 bis 0,56, Holz 0,42 bis 0,5."),
        "overlays": T("Pallet, stock block, field panels, crate and pedestals are separate cells.", "Palette, Lagerblock, Feldplatten, Kiste und Stützen sind eigene Zellen."),
    }


def representation(scale):
    """🗺️ The authored representation of one scale."""
    e, f, p = [], [], []
    for group in (box_shapes(scale), ped_shapes(scale), strap_shapes(scale)):
        e += group[0]
        f += group[1]
        p += group[2]
    lo, hi = RANGES[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": HATCHES[scale], "geometry": {"elevation": e, "front": f, "plan": p}, "decisions": rep_decisions(scale)}


def volume_decisions(scale):
    """📝 What the 3D model of each scale keeps, merges and why."""
    if scale == 50:
        return [
            T("Body: the EUR pallet board by board, three 60 x 40 mm battens, twenty panels one by one, each a 38 mm steel-clad plate under its own 6 mm carpet tile (a declared sheet), hand-stacked up to 5 mm out of line; the six top panels are extrusions with their traces of use (two 80 mm cable grommet holes, two cut carpet corners); the crate of five 18 mm boards with two grip cleats; twelve pedestals, each a turned stem (4 mm base plate of 100 mm, 25 mm tube, lock nut, 16 mm stud) under a 90 x 90 x 8 mm head plate with gasket; two PET straps of 16 x 0.9 mm, each a lower and an upper U of slender strips.", "Körper: die EUR-Palette Brett für Brett, drei Kanthölzer 60 x 40 mm, zwanzig Platten einzeln, jede eine 38 mm dicke stahlummantelte Scheibe unter ihrer eigenen 6-mm-Teppichfliese (als dünne Schicht deklariert), von Hand bis 5 mm versetzt gestapelt; die sechs obersten Platten sind Extrusionen mit ihren Gebrauchsspuren (zwei 80-mm-Kabelauslässe, zwei abgeschnittene Teppichecken); die Kiste aus fünf 18-mm-Brettern mit zwei Griffleisten; zwölf Stützen, jede ein gedrehter Schaft (4-mm-Fußplatte von 100 mm, 25-mm-Rohr, Kontermutter, 16-mm-Gewindestab) unter einer Kopfplatte 90 x 90 x 8 mm mit Dichtung; zwei PET-Bänder 16 x 0,9 mm, je ein unteres und ein oberes U aus schlanken Streifen."),
            T("Thermal: every body solid by reference; each field panel is its own region of three nested layers at their real thickness (0.5 mm steel tray, 37.5 mm chipboard core, 6 mm carpet tile), the carpet face being the surface of the region; the stock stack is one region.", "Thermisch: jeder Körper als Verweis; jede Feldplatte ist eine eigene Region aus drei Schichten in wahrer Dicke (0,5 mm Stahlwanne, 37,5 mm Spanplattenkern, 6 mm Teppichfliese), die Teppichfläche ist die Oberfläche der Region; der Lagerstapel ist eine Region."),
            T("Structure: deck boards and cross boards as pallet members, the nine blocks with their bottom boards and the three battens as joints down to the ground, the stock stack as a column of 600 x 600 mm, each field panel a plate of 600 x 44 mm, the crate bottom as a plate and each pedestal a tube of 25 mm; the supports are the contacts of each pose.", "Tragwerk: Deckbretter und Querbretter als Palettenglieder, die neun Klötze mit ihren Bodenbrettern und die drei Kanthölzer als Knoten bis zum Boden, der Lagerstapel als Stütze 600 x 600 mm, jede Feldplatte eine Scheibe 600 x 44 mm, der Kistenboden als Platte und jede Stütze ein 25-mm-Rohr; die Auflager sind die Kontakte jeder Pose."),
        ]
    if scale == 100:
        return [
            T("Body: the deck is one 22 mm plate; panel and carpet tile are one 44 mm plate (the 6 mm tile is below the 15 mm feature), stacked flush; only the grommet holes stay as traces of use; the crate keeps its five boards without cleats; each pedestal is one turned body with a round 16 mm head; straps as at 1:50.", "Körper: das Deck ist eine 22-mm-Platte; Platte und Teppichfliese sind eine 44-mm-Scheibe (die 6-mm-Fliese liegt unter der 15-mm-Einzelheit), bündig gestapelt; als Gebrauchsspur bleiben nur die Kabelauslässe; die Kiste behält ihre fünf Bretter ohne Griffleisten; jede Stütze ist ein Drehkörper mit rundem 16-mm-Kopf; Bänder wie bei 1:50."),
            T("Thermal: every body solid by reference; the layers of a field panel are merged into its plate, whose carpet face stays the surface of the region.", "Thermisch: jeder Körper als Verweis; die Schichten einer Feldplatte sind in ihrer Scheibe aufgegangen, deren Teppichfläche die Oberfläche der Region bleibt."),
            T("Structure: the deck as one plate member on the three cross boards, nine block joints, three batten joints, the stock column, six panel plates, the crate bottom and twelve pedestal tubes.", "Tragwerk: das Deck als ein Plattenglied auf den drei Querbrettern, neun Klotzknoten, drei Kantholzknoten, die Lagerstütze, sechs Plattenscheiben, der Kistenboden und zwölf Stützenrohre."),
        ]
    if scale == 200:
        return [
            T("Body: the pallet as a 44 mm upper plate on nine 100 mm feet, three battens, the fourteen stock panels as one 616 mm block, the six field panels single 44 mm plates, the crate a filled 180 mm mass (its 18 mm boards are below the 30 mm feature), each pedestal a turned body with 30 mm base, 30 mm shaft and 30 mm head, the straps slender strips.", "Körper: die Palette als obere 44-mm-Platte auf neun 100-mm-Füßen, drei Kanthölzer, die vierzehn Lagerplatten als ein 616-mm-Block, die sechs Feldplatten einzelne 44-mm-Scheiben, die Kiste eine gefüllte 180-mm-Masse (ihre 18-mm-Bretter liegen unter der 30-mm-Einzelheit), jede Stütze ein Drehkörper mit 30-mm-Fuß, 30-mm-Schaft und 30-mm-Kopf, die Bänder schlanke Streifen."),
            T("Thermal: every body solid by reference in the same regions.", "Thermisch: jeder Körper als Verweis in denselben Regionen."),
            T("Structure: the upper plate as the pallet member on nine feet, three battens, the stock column, six panel plates, the crate bottom as a 30 mm plate and the pedestal tubes at their true 25 mm section (slender).", "Tragwerk: die obere Platte als Palettenglied auf neun Füßen, drei Kanthölzer, die Lagerstütze, sechs Plattenscheiben, der Kistenboden als 30-mm-Platte und die Stützenrohre mit ihrem wahren 25-mm-Querschnitt (schlank)."),
        ]
    return [
        T("Body, widened for print: the pallet is one extrusion of its front outline with the two fork openings; battens and stock panels are one block from the deck to 0.80 m; each 44 mm field panel is 75 mm thick (the smallest feature), reaching 31 mm down into the panel below so the stack keeps its height of 1.064 m; the crate is one block; each pedestal is one 90 mm cylinder of 200 mm; the straps (16 mm) are not in the body.", "Körper, für den Druck verbreitert: die Palette ist eine Extrusion ihrer Stirnkontur mit den zwei Gabelöffnungen; Kanthölzer und Lagerplatten sind ein Block vom Deck bis 0,80 m; jede 44-mm-Feldplatte ist 75 mm dick (die kleinste Einzelheit) und greift 31 mm nach unten in die Platte darunter, sodass der Stapel seine Höhe von 1,064 m behält; die Kiste ist ein Block; jede Stütze ist ein 90-mm-Zylinder von 200 mm; die Bänder (16 mm) gehören nicht zum Körper."),
        T("Thermal: the body solids by reference; the straps stay as their own slender 16 x 0.9 mm strips so that every region has a solid.", "Thermisch: die Körper als Verweise; die Bänder bleiben eigene schlanke Streifen 16 x 0,9 mm, damit jede Region einen Körper hat."),
        T("Structure: the pallet as one 144 mm plate on the ground, the stock column, six panel plates of 75 mm, the crate bottom as a 75 mm plate and the pedestal tubes at their true 25 mm section (slender); the model is minimal for this rig.", "Tragwerk: die Palette als eine 144-mm-Platte auf dem Boden, die Lagerstütze, sechs Plattenscheiben von 75 mm, der Kistenboden als 75-mm-Platte und die Stützenrohre mit ihrem wahren 25-mm-Querschnitt (schlank); das Modell ist für dieses Rig minimal."),
    ]


def vol(p):
    """📦 Volume of a world box part."""
    return (p["x"][1] - p["x"][0]) * (p["y"][1] - p["y"][0]) * (p["z"][1] - p["z"][0])


def union_area(parts):
    """📐 The outer area of touching world boxes of one region: the sum of their faces less twice every face-to-face contact."""
    total = sum(2 * ((p["x"][1] - p["x"][0]) * (p["y"][1] - p["y"][0]) + (p["y"][1] - p["y"][0]) * (p["z"][1] - p["z"][0]) + (p["x"][1] - p["x"][0]) * (p["z"][1] - p["z"][0])) for p in parts)
    for i, p in enumerate(parts):
        for q in parts[i + 1:]:
            for a, b, c in (("x", "y", "z"), ("y", "x", "z"), ("z", "x", "y")):
                if abs(p[a][1] - q[a][0]) < 1e-9 or abs(q[a][1] - p[a][0]) < 1e-9:
                    ob = min(p[b][1], q[b][1]) - max(p[b][0], q[b][0])
                    oc = min(p[c][1], q[c][1]) - max(p[c][0], q[c][0])
                    if ob > 0 and oc > 0:
                        total -= 2 * ob * oc
    return total


P50 = pallet_parts(50)
PALLET_ONLY = [p for p in P50 if p["kind"] != "batten"]
BATTENS = [p for p in P50 if p["kind"] == "batten"]
C50 = crate_parts(50)
PALLET_VOL = sum(vol(p) for p in PALLET_ONLY)
STRAP_HALF_LEN = EDGE + 2 * STRAP_T + 2 * 0.44
STRAP_HALF_MASS = STRAP_HALF_LEN * STRAP_W * STRAP_T * RHO_PET
PALLET_MASS = (PALLET_VOL + sum(vol(p) for p in BATTENS)) * RHO_TIMBER + 2 * STRAP_HALF_MASS
PALLET_COM_Y = (sum(vol(p) * (p["y"][0] + p["y"][1]) / 2 for p in PALLET_ONLY + BATTENS)) / (PALLET_VOL + sum(vol(p) for p in BATTENS))
PALLET_COM_X = (sum(vol(p) * (p["x"][0] + p["x"][1]) / 2 for p in PALLET_ONLY + BATTENS)) / (PALLET_VOL + sum(vol(p) for p in BATTENS))
CRATE_MASS = sum(vol(p) for p in C50) * RHO_TIMBER
CRATE_COM_Y = sum(vol(p) * (p["y"][0] + p["y"][1]) / 2 for p in C50) / sum(vol(p) for p in C50)
STOCK_MASS = sum(panel_mass(i) for i in range(N_STOCK))
PED_PARTS_KG = {"base": math.pi * 0.05 ** 2 * 0.004 * RHO_STEEL, "tube": math.pi * (0.0125 ** 2 - 0.0105 ** 2) * 0.106 * RHO_STEEL, "nut": math.pi * (0.016 ** 2 - 0.008 ** 2) * 0.014 * RHO_STEEL, "stud": math.pi * 0.008 ** 2 * 0.09 * RHO_STEEL, "head": 0.09 * 0.09 * 0.003 * RHO_STEEL + 0.09 * 0.09 * 0.005 * 950.0}
PED_MASS = sum(PED_PARTS_KG.values())
BONE_MASS = {"pallet": r6(PALLET_MASS), "stack": r6(STOCK_MASS), "crate": r6(CRATE_MASS), "strap-rear-top": r6(STRAP_HALF_MASS), "strap-front-top": r6(STRAP_HALF_MASS)}
for _bone in FIELD_ORDER:
    BONE_MASS[_bone] = r6(panel_mass(FIELD[_bone]["index"]))
for _bone in PED_ORDER:
    BONE_MASS[_bone] = r6(PED_MASS)
TOTAL_MASS = sum(BONE_MASS.values())

TIMBER_AREA = union_area(P50 + C50)
STOCK_AREA = union_area(stock_parts(50))
PED_AREA = 12 * (math.pi * 0.05 ** 2 + 2 * math.pi * 0.05 * 0.004 + math.pi * (0.05 ** 2 - 0.0125 ** 2) + 2 * math.pi * 0.0125 * 0.106 + math.pi * (0.016 ** 2 - 0.0125 ** 2) + 2 * math.pi * 0.016 * 0.014 + math.pi * (0.016 ** 2 - 0.008 ** 2) + 2 * math.pi * 0.008 * 0.068 + 2 * 0.09 * 0.09 + 4 * 0.09 * 0.008 - math.pi * 0.008 ** 2)
STRAP_AREA = 2 * 2 * STRAP_HALF_LEN * 2 * (STRAP_W + STRAP_T)


def section(area, inertia, fibre, material, en, de):
    """📏 A member section."""
    return {"areaM2": r6(area), "secondMomentM4": float(f"{inertia:.6e}"), "extremeFibreM": r6(fibre), "material": material, "title": T(en, de)}


def travel(dx, dy):
    """🛤️ A prismatic joint axis and limit for a rounded travel (dx, dy) in the parent frame."""
    dx, dy = r6(dx), r6(dy)
    return dx, dy, math.degrees(math.atan2(dy, dx)), r6(math.hypot(dx, dy) + 0.001)


def field_travel(bone):
    """🛤️ The travel of a field panel from its place in the stack to its cell of the field."""
    f = FIELD[bone]
    ox, oy, _, _ = BONE[bone]
    return travel(f["x"] - ox, FFH_UNDERSIDE - oy) + (f["z"],)


def ped_travel(bone):
    """🛤️ The travel of a pedestal from the crate to its node of the field grid."""
    p = PEDS[bone]
    return travel(p["tx"] - p["x"], -CRATE_FLOOR) + (r6(p["tz"] - p["z"]),)


def rig():
    """🦴 The rig: yard datum, the pallet on its lifting joint, the stock stack and the crate fixed on it, six field panels and twelve pedestals each on a travelling joint to its place in the 3 x 2 field, two strap tops that slide down to the shortened stack, and the carrier of the point load."""
    deck_area = (0.635 + 0.345) * 0.022
    deck_i = (0.635 + 0.345) * 0.022 ** 3 / 12
    py = BONE["pallet"][1]
    bones = [
        {"id": "yard", "parent": None, "title": T("Yard datum (floor of the component exchange)", "Hofbezug (Boden der Bauteilbörse)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
        {"id": "pallet", "parent": "yard", "title": T("EUR pallet with battens (lifted by the fork tines)", "EUR-Palette mit Kanthölzern (von den Gabelzinken gehoben)"), "x": 0, "y": py, "angleDeg": 0, "lengthM": PALLET_L, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.6},
         "mass": {"kg": BONE_MASS["pallet"], "comX": r6(PALLET_COM_X), "comY": r6(PALLET_COM_Y - py), "distribution": "uniform", "source": "authored-estimate", "reference": "en-13698-1"},
         "section": section(deck_area, deck_i, 0.011, "pallet-timber", "Deck boards and bottom boards 980 x 22 mm (not composite)", "Deck- und Bodenbretter 980 x 22 mm (nicht verbunden)")},
        {"id": "stack", "parent": "pallet", "title": T("Stock stack (fourteen panels that stay)", "Lagerstapel (vierzehn Platten, die bleiben)"), "x": r6(BONE["stack"][0]), "y": r6(BONE["stack"][1] - py), "angleDeg": 90, "lengthM": r6(N_STOCK * PANEL), "joint": {"type": "fixed"},
         "mass": {"kg": BONE_MASS["stack"], "comX": r6(N_STOCK * PANEL / 2), "comY": EDGE / 2, "distribution": "uniform", "source": "authored-estimate", "reference": "en-12825"},
         "section": section(EDGE * EDGE, EDGE ** 4 / 12, EDGE / 2, "chipboard", "Stack of panels 600 x 600 mm", "Plattenstapel 600 x 600 mm")},
        {"id": "crate", "parent": "pallet", "title": T("Board crate of the pedestals", "Bretterkiste der Stützen"), "x": CRATE_X0, "y": 0, "angleDeg": 0, "lengthM": CRATE_L, "joint": {"type": "fixed"},
         "mass": {"kg": BONE_MASS["crate"], "comX": CRATE_L / 2, "comY": r6(CRATE_COM_Y - py), "distribution": "uniform", "source": "authored-estimate", "reference": "en-338"},
         "section": section(0.564 * BOARD, 0.564 * BOARD ** 3 / 12, BOARD / 2, "pallet-timber", "Crate bottom board 564 x 18 mm", "Kistenboden 564 x 18 mm")},
    ]
    for n, bone in enumerate(FIELD_ORDER):
        ox, oy, _, _ = BONE[bone]
        dx, dy, axis, limit, dz = field_travel(bone)
        i = FIELD[bone]["index"]
        bones.append({"id": bone, "parent": "pallet", "title": T(f"Field panel {n + 1} (panel {i + 1} of the stack, travels to its cell of the field)", f"Feldplatte {n + 1} (Platte {i + 1} des Stapels, wandert in ihr Feld)"), "x": r6(ox), "y": r6(oy - py), "angleDeg": 0, "lengthM": EDGE,
                      "joint": {"type": "prismatic", "axisDeg": axis, "minM": 0, "maxM": limit, "swayMinM": -0.31, "swayMaxM": 0.31},
                      "mass": {"kg": BONE_MASS[bone], "comX": EDGE / 2, "comY": r6(PANEL / 2), "distribution": "uniform", "source": "authored-estimate", "reference": "en-12825"},
                      "section": section(EDGE * (CORE - TRAY), EDGE * (CORE - TRAY) ** 3 / 12, CORE / 2, "chipboard", "Panel 600 x 38 mm, chipboard core alone (steel tray not counted)", "Platte 600 x 38 mm, nur Spanplattenkern (Stahlwanne nicht angesetzt)")})
    for bone in PED_ORDER:
        p = PEDS[bone]
        dx, dy, axis, limit, dz = ped_travel(bone)
        bones.append({"id": bone, "parent": "pallet", "title": T(f"Pedestal {p['n'] + 1} (travels from the crate to its node of the field)", f"Stütze {p['n'] + 1} (wandert aus der Kiste an ihren Knoten im Feld)"), "x": p["x"], "y": r6(CRATE_FLOOR - py), "z": p["z"], "angleDeg": 90, "lengthM": PED_H,
                      "joint": {"type": "prismatic", "axisDeg": axis, "minM": 0, "maxM": limit, "swayMinM": -0.9, "swayMaxM": 0.9},
                      "mass": {"kg": BONE_MASS[bone], "comX": 0.085, "comY": 0, "distribution": "uniform", "source": "authored-estimate", "reference": "en-12825"},
                      "section": section(math.pi * (0.0125 ** 2 - 0.0105 ** 2), math.pi / 4 * (0.0125 ** 4 - 0.0105 ** 4), 0.0125, "pedestal-steel", "Pedestal tube 25 x 2 mm", "Stützenrohr 25 x 2 mm")})
    for name, de in (("rear", "hinteren"), ("front", "vorderen")):
        top = f"strap-{name}-top"
        bones.append({"id": top, "parent": "pallet", "title": T(f"Upper half of the {name} strap (slides down when the stack is shortened and strapped again)", f"Obere Hälfte des {de} Bands (gleitet nach unten, wenn der gekürzte Stapel neu umreift wird)"), "x": BONE[top][0], "y": r6(BONE[top][1] - py), "angleDeg": 0, "lengthM": 0,
                      "joint": {"type": "prismatic", "axisDeg": 90, "minM": r6(-STRAP_DROP), "maxM": 0},
                      "mass": {"kg": BONE_MASS[top], "comX": 0, "comY": 0.3, "distribution": "point", "source": "authored-estimate", "reference": "en-13394"}})
    bones.append({"id": "load-carrier", "parent": "yard", "title": T("Load carrier (massless, moves the point load across the field)", "Lastträger (masselos, bewegt die Punktlast über das Feld)"), "x": FIELD_X0, "y": r6(FFH_UNDERSIDE + PANEL), "z": LOAD_Z, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.81}})
    return {"kind": "mechanical", "root": "yard", "bones": bones}


def anchors():
    """📍 Pallet feet, fork tine contacts, the base of each pedestal on the structural slab and the point of the load."""
    out = []
    for i, x in enumerate([0.0725, 0.6, 1.1275]):
        for k, z in enumerate([-0.35, 0.0, 0.35]):
            out.append({"id": f"foot-{ROW_NAME[i]}-{SIDE_NAME[k]}", "bone": "pallet", "x": x, "y": r6(-DECK_TOP), "z": z, "kind": "contact", "title": T(f"Pallet foot {ROW_NAME[i]} {SIDE_NAME[k]} on the yard", f"Palettenfuß {ROW_DE[i]} {SIDE_DE[k]} auf dem Hof"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.145, "footprintWidthM": 0.145 if k == 1 else 0.1, "frictionCoefficient": 0.5})
    for i, x in enumerate([0.0725, 0.6, 1.1275]):
        for k, z in enumerate([-0.18625, 0.18625]):
            out.append({"id": f"fork-{ROW_NAME[i]}-{['right', 'left'][k]}", "bone": "pallet", "x": x, "y": r6(0.1 - DECK_TOP), "z": z, "kind": "contact", "title": T(f"Fork tine {['right', 'left'][k]} under the {ROW_NAME[i]} cross board", f"Gabelzinke {['rechts', 'links'][k]} unter dem Querbrett {ROW_DE[i]}"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.145, "footprintWidthM": 0.1, "frictionCoefficient": 0.3})
    for bone in PED_ORDER:
        n = PEDS[bone]["n"] + 1
        out.append({"id": f"base-{n:02d}", "bone": bone, "x": 0, "y": 0, "kind": "contact", "title": T(f"Base plate of pedestal {n} on the structural slab", f"Fußplatte der Stütze {n} auf der Rohdecke"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.1, "footprintWidthM": 0.1, "frictionCoefficient": 0.5})
    out.append({"id": "load-point", "bone": "load-carrier", "x": 0, "y": 0, "kind": "load", "title": T("Point of the concentrated load on the carpet", "Angriffspunkt der Einzellast auf dem Teppich")})
    return out


FEET = [f"foot-{r}-{s}" for r in ROW_NAME for s in SIDE_NAME]
FORKS = [f"fork-{r}-{s}" for r in ROW_NAME for s in ("right", "left")]
BASES = [f"base-{PEDS[b]['n'] + 1:02d}" for b in PED_ORDER]
FLOOR_REGIONS = [f"floor-{b}" for b in FIELD_ORDER]


def binding(top, others, stock, timber, peds, strap):
    """🌬️ A thermal binding of every region: the top field panel, the five below it, the stock stack, the timber, the pedestals and the straps."""
    regions = {}
    for bone in FIELD_ORDER:
        regions[f"floor-{bone}"] = dict(top if bone == FIELD_ORDER[-1] else others)
    regions.update({"panel-stock": stock, "timber": timber, "pedestal-steel": peds, "strapping": strap})
    return {"regions": regions, "emitters": {}}


def reinstall_bones():
    """🧩 The offsets that take the six panels and the twelve pedestals into the 3 x 2 field and slide the strap tops down to the fourteen panels that stay."""
    out = {}
    for bone in FIELD_ORDER:
        dx, dy, _, _, dz = field_travel(bone)
        out[bone] = {"dx": dx, "dy": dy, "dz": dz}
    for bone in PED_ORDER:
        dx, dy, _, _, dz = ped_travel(bone)
        out[bone] = {"dx": dx, "dy": dy, "dz": dz}
    out["strap-rear-top"] = {"dy": r6(-STRAP_DROP)}
    out["strap-front-top"] = {"dy": r6(-STRAP_DROP)}
    return out


def poses():
    """🧍 Stored, lifted, reinstalled and reinstalled under the point load."""
    stored_t = binding({"exposedFraction": 1, "sunlitFraction": 0.2}, {"exposedFraction": 0.02, "sunlitFraction": 0}, {"exposedFraction": 0.75, "sunlitFraction": 0.1}, {"exposedFraction": 0.9, "sunlitFraction": 0.1, "contact": {"fraction": 0.03, "tempC": 16}}, {"exposedFraction": 0.6, "sunlitFraction": 0.05}, {"exposedFraction": 1, "sunlitFraction": 0.1})
    lifted_t = binding({"exposedFraction": 1, "sunlitFraction": 0.2}, {"exposedFraction": 0.02, "sunlitFraction": 0}, {"exposedFraction": 0.75, "sunlitFraction": 0.1}, {"exposedFraction": 0.95, "sunlitFraction": 0.1, "contact": {"fraction": 0.02, "tempC": 20}}, {"exposedFraction": 0.6, "sunlitFraction": 0.05}, {"exposedFraction": 1, "sunlitFraction": 0.1})
    floor = {"exposedFraction": 1, "sunlitFraction": 0.3}
    laid_t = binding(floor, floor, {"exposedFraction": 0.95, "sunlitFraction": 0.15}, {"exposedFraction": 0.9, "sunlitFraction": 0.1, "contact": {"fraction": 0.03, "tempC": 16}}, {"exposedFraction": 0.75, "sunlitFraction": 0, "contact": {"fraction": 0.2, "tempC": 17}}, {"exposedFraction": 1, "sunlitFraction": 0.1})
    load = {"id": "point-load", "kind": "imposed", "title": T("Concentrated load 3 kN (working load of an element of class 2)", "Einzellast 3 kN (Nennlast eines Elements der Klasse 2)"), "anchor": "load-point", "fxN": 0, "fyN": -LOAD_N, "source": "literature", "reference": "en-12825"}
    return [
        {"id": "stored", "title": T("Stored on the pallet", "Auf der Palette gelagert"), "description": T("Twenty reclaimed raised floor panels with their worn carpet tiles lie strapped on three battens on a EUR pallet in the hall of the component exchange, beside them a board crate with the twelve adjustable pedestals standing upright; the pallet stands on its nine feet.", "Zwanzig gebrauchte Doppelbodenplatten mit ihren abgetretenen Teppichfliesen liegen umreift auf drei Kanthölzern auf einer EUR-Palette in der Halle der Bauteilbörse, daneben eine Bretterkiste mit den zwölf aufrecht stehenden höhenverstellbaren Stützen; die Palette steht auf ihren neun Füßen."), "bones": {}, "ground": "authored", "contacts": FEET, "thermal": stored_t, "loads": []},
        {"id": "lifted", "title": T("Lifted on the fork tines", "Auf den Gabelzinken gehoben"), "description": T("A forklift has driven its tines under the three cross boards and lifts the loaded pallet 400 mm off the floor; the six tine contacts carry stack, crate and pallet.", "Ein Gabelstapler hat seine Zinken unter die drei Querbretter gefahren und hebt die beladene Palette 400 mm vom Boden; die sechs Zinkenkontakte tragen Stapel, Kiste und Palette."), "bones": {"pallet": {"dy": LIFT}}, "ground": "authored", "contacts": FORKS, "thermal": lifted_t, "loads": []},
        {"id": "reinstalled", "title": T("Reinstalled as a 3 x 2 field", "Als Feld 3 x 2 wieder eingebaut"), "description": T("The six top panels lie as a field of 1.8 x 1.2 m on the twelve pedestals, which stand on the structural slab on a 600 mm grid in front of the pallet and carry every panel at its four corners, the walking surface 244 mm above the slab; the fourteen remaining panels stay strapped on the pallet beside the empty crate.", "Die sechs obersten Platten liegen als Feld von 1,8 x 1,2 m auf den zwölf Stützen, die im 600-mm-Raster vor der Palette auf der Rohdecke stehen und jede Platte an ihren vier Ecken tragen, die Lauffläche 244 mm über der Decke; die vierzehn übrigen Platten bleiben umreift auf der Palette neben der leeren Kiste."), "bones": reinstall_bones(), "ground": "authored", "contacts": FEET + BASES, "thermal": laid_t, "loads": []},
        {"id": "reinstalled-point-load", "title": T("Reinstalled under a point load", "Wieder eingebaut unter Einzellast"), "description": T("The field carries a concentrated load of 3 kN in the centre of a panel of its left row, the weakest point of a panel that rests on its four corners.", "Das Feld trägt eine Einzellast von 3 kN in der Mitte einer Platte seiner linken Reihe, dem schwächsten Punkt einer an vier Ecken gelagerten Platte."), "bones": {**reinstall_bones(), "load-carrier": {"dx": 0.3}}, "ground": "authored", "contacts": FEET + BASES, "thermal": laid_t, "loads": [load]},
    ]


def clips():
    """🎞️ The lift of the loaded pallet and the point load crossing the reinstalled field."""
    return [
        {"id": "lift", "title": T("Lift on the fork tines", "Anheben auf den Gabelzinken"), "description": T("The tines take the load under the cross boards and lift the pallet with stack and crate 400 mm off the floor.", "Die Zinken übernehmen die Last unter den Querbrettern und heben die Palette mit Stapel und Kiste 400 mm vom Boden."),
         "durationS": 4, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "step"}, {"t": 0.5, "pose": "lifted", "ease": "smooth", "bones": {"pallet": {"dy": 0}}}, {"t": 4, "pose": "lifted", "ease": "smooth"}],
         "contacts": [*[{"anchor": a, "fromS": 0, "toS": 0.5} for a in FEET], *[{"anchor": a, "fromS": 0.5, "toS": 4} for a in FORKS]],
         "phases": [{"id": "engage", "fromS": 0, "toS": 0.5, "title": T("Tines take the load", "Zinken übernehmen die Last")}, {"id": "raise", "fromS": 0.5, "toS": 4, "title": T("Raise", "Heben")}],
         "events": [{"t": 0.5, "kind": "contact-off", "title": T("Pallet leaves the floor", "Palette verlässt den Boden")}, {"t": 0.5, "kind": "contact-on", "title": T("Tines carry the pallet", "Zinken tragen die Palette")}], "tracks": []},
        {"id": "load-crossing", "title": T("Point load crossing the field", "Einzellast überquert das Feld"), "description": T("A castor loaded with 3 kN rolls along the left row of the reinstalled field, from panel centre over the joints on the pedestal line to the next panel centre.", "Eine mit 3 kN belastete Rolle fährt die linke Reihe des wieder eingebauten Felds entlang, von Plattenmitte über die Fugen auf der Stützenlinie zur nächsten Plattenmitte."),
         "durationS": 6, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-point-load", "ease": "linear", "bones": {"load-carrier": {"dx": 0.05}}}, {"t": 6, "pose": "reinstalled-point-load", "ease": "linear", "bones": {"load-carrier": {"dx": 1.75}}}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 6} for a in FEET + BASES],
         "phases": [{"id": "roll", "fromS": 0, "toS": 6, "title": T("Roll", "Rollen")}],
         "events": [{"t": 0, "kind": "load-on", "title": T("Castor enters the field", "Rolle fährt auf das Feld")}, {"t": 6, "kind": "load-off", "title": T("Castor leaves the field", "Rolle verlässt das Feld")}], "tracks": []},
    ]


MATERIALS = [
    {"id": "tray-steel", "title": T("Galvanised sheet steel of the panel tray, dulled", "Verzinktes Stahlblech der Plattenwanne, stumpf"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210000000000, "strengthPa": 270000000, "source": "literature", "reference": "en-10346"},
    {"id": "chipboard", "title": T("High-density chipboard core", "Hochverdichteter Spanplattenkern"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_CHIP, "conductivityWmK": 0.15, "specificHeatJKgK": 1700, "elasticModulusPa": 3000000000, "strengthPa": 15000000, "source": "authored-estimate", "reference": "en-312"},
    {"id": "carpet-worn", "title": T("Carpet tile, needle felt, worn and soiled", "Teppichfliese, Nadelvlies, abgetreten und verschmutzt"), "emissivity": 0.92, "solarAbsorptivity": 0.75, "densityKgM3": RHO_CARPET, "conductivityWmK": 0.06, "specificHeatJKgK": 1300, "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": "pallet-timber", "title": T("Softwood of pallet, battens and crate, dry and greyed", "Nadelholz von Palette, Kanthölzern und Kiste, trocken und vergraut"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_TIMBER, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 8000000000, "strengthPa": 16000000, "source": "authored-estimate", "reference": "en-338"},
    {"id": "pedestal-steel", "title": T("Zinc-plated steel of the pedestals with a rust film", "Galvanisch verzinkter Stahl der Stützen mit Rostfilm"), "emissivity": 0.45, "solarAbsorptivity": 0.7, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210000000000, "strengthPa": 235000000, "source": "authored-estimate", "reference": "emissivity-literature"},
    {"id": "pet-strap", "title": T("PET strapping band, green", "PET-Umreifungsband, grün"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_PET, "conductivityWmK": 0.24, "specificHeatJKgK": 1300, "elasticModulusPa": 10000000000, "strengthPa": 400000000, "source": "authored-estimate", "reference": "en-13394"},
]

REFERENCES = [
    {"id": "en-12825", "citation": "EN 12825:2001 Raised access floors: modular panels (600 x 600 mm module) on adjustable pedestals; classification by ultimate load (class 1 at least 4 kN, class 2 at least 6 kN, class 3 at least 8 kN, class 4 at least 9 kN, class 5 at least 10 kN, class 6 at least 12 kN), safety factor 2.0 or 3.0 (working load 3 kN for class 2 with factor 2.0), deflection classes A 2.5 mm, B 3.0 mm, C 4.0 mm under the working load; the load is applied through a 25 x 25 mm indentor at the centre of the panel, the centre of an edge and on the diagonal."},
    {"id": "en-312", "citation": "EN 312:2010 Particleboards, specifications: heavy-duty load-bearing boards P6 for dry conditions; the 38 mm high-density core of about 700 kg/m3 with a bending modulus of about 3 GPa and a bending strength of about 15 MPa is an authored estimate of the period product."},
    {"id": "en-10346", "citation": "EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming: DX51D+Z sheet, tensile strength 270 to 500 MPa; 0.5 mm sheet for the bottom tray, density 7850 kg/m3."},
    {"id": "en-1307", "citation": "EN 1307:2014 Textile floor coverings, classification: carpet tiles for commercial use; total thickness 6 mm and 4.2 kg/m2 are authored estimates of a needle-felt tile bonded to the panel."},
    {"id": "en-13698-1", "citation": "EN 13698-1:2003 Pallet production specification, part 1: flat wooden pallets 800 x 1200 mm: 5 deck boards 22 mm (145, 100, 145, 100, 145 mm), 3 cross boards 145 x 22 mm, 9 blocks 78 mm high, 3 bottom boards 22 mm; height 144 mm, fork openings 227.5 mm wide."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes: C16 E0,mean 8 GPa, fm,k 16 MPa; 520 kg/m3 is taken for pallet, batten and crate softwood at the moisture of hall storage (authored estimate)."},
    {"id": "en-13394", "citation": "EN 13394:2001 Packaging, non-metallic strapping (PET strapping 16 x 0.9 mm, tensile strength of the order of 400 MPa, density 1380 kg/m3)."},
    {"id": "en-1991-1-1", "citation": "EN 1991-1-1:2002 Eurocode 1, imposed loads on buildings, Table 6.2: office areas (category B) qk 2.0 to 3.0 kN/m2 and Qk 1.5 to 4.5 kN."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, tabulated design values: steel 50 W/mK and 450 J/kgK; particleboard 600 kg/m3 0.14 W/mK and 900 kg/m3 0.18 W/mK, 1700 J/kgK; textile floor covering 0.06 W/mK, 1300 J/kgK; softwood 0.13 W/mK, 1600 J/kgK."},
    {"id": "emissivity-literature", "citation": "ASHRAE Handbook Fundamentals (2021), chapter 4, radiation properties: galvanised steel, weathered or dull, emissivity about 0.28 and solar absorptance 0.65 to 0.8; rusted steel higher (0.45 is taken for zinc plating with a rust film); textiles and wood about 0.9 (typical rounded values guided by this chapter)."},
]


def thermal():
    """🌡️ Ten passive regions: one layered floor region per field panel, the stock stack, the timber, the pedestals and the straps."""
    layers = [
        {"id": "tray", "title": T("Galvanised steel tray 0.5 mm", "Verzinkte Stahlwanne 0,5 mm"), "kind": "metal", "material": "tray-steel", "thicknessM": TRAY, "resistanceM2KW": r6(TRAY / 50), "heatCapacityJM2K": round(TRAY * RHO_STEEL * 450), "source": "literature", "reference": "en-iso-10456"},
        {"id": "core", "title": T("Chipboard core 37.5 mm", "Spanplattenkern 37,5 mm"), "kind": "timber", "material": "chipboard", "thicknessM": CORE - TRAY, "resistanceM2KW": r6((CORE - TRAY) / 0.15), "heatCapacityJM2K": round((CORE - TRAY) * RHO_CHIP * 1700), "source": "authored-estimate", "reference": "en-iso-10456"},
        {"id": "carpet", "title": T("Carpet tile 6 mm", "Teppichfliese 6 mm"), "kind": "polymer", "material": "carpet-worn", "thicknessM": CARPET, "resistanceM2KW": r6(CARPET / 0.06), "heatCapacityJM2K": round(CARPET * RHO_CARPET * 1300), "source": "authored-estimate", "reference": "en-iso-10456"},
    ]
    capacity = sum(layer["heatCapacityJM2K"] for layer in layers)
    regions = []
    for n, bone in enumerate(FIELD_ORDER):
        i = FIELD[bone]["index"]
        regions.append({"id": f"floor-{bone}", "title": T(f"Walking surface of field panel {n + 1}, three layers", f"Lauffläche der Feldplatte {n + 1}, drei Schichten"), "kind": "surface", "model": "passive", "material": "carpet-worn", "areaM2": round(panel_face_area(i, True), 4), "characteristicLengthM": EDGE, "geometry": "horizontal-plate-up", "skyViewFactor": 0.9,
                        "layers": [dict(layer) for layer in layers], "heatCapacityJM2K": capacity, "ratedPowerW": 0, "ratedPowerBasis": "passive", "source": "authored-estimate", "reference": "en-iso-10456"})
    regions += [
        {"id": "panel-stock", "title": T("Stock stack (fourteen panels as one mass, tray edges outside)", "Lagerstapel (vierzehn Platten als eine Masse, Wannenkanten außen)"), "kind": "surface", "model": "passive", "material": "tray-steel", "areaM2": round(STOCK_AREA, 3), "characteristicLengthM": EDGE, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": round(0.05 * RHO_CHIP * 1700), "source": "authored-estimate", "reference": "en-iso-10456"},
        {"id": "timber", "title": T("Timber of pallet, battens and crate", "Holz von Palette, Kanthölzern und Kiste"), "kind": "surface", "model": "passive", "material": "pallet-timber", "areaM2": round(TIMBER_AREA, 3), "characteristicLengthM": 0.145, "geometry": "horizontal-plate-up", "skyViewFactor": 0.3, "layers": [], "heatCapacityJM2K": round(0.011 * RHO_TIMBER * 1600), "source": "authored-estimate", "reference": "en-iso-10456"},
        {"id": "pedestal-steel", "title": T("Twelve steel pedestals", "Zwölf Stahlstützen"), "kind": "surface", "model": "passive", "material": "pedestal-steel", "areaM2": round(PED_AREA, 3), "characteristicLengthM": 0.025, "geometry": "cylinder", "skyViewFactor": 0.3, "layers": [], "heatCapacityJM2K": round(0.002 * RHO_STEEL * 450), "source": "authored-estimate", "reference": "en-iso-10456"},
        {"id": "strapping", "title": T("PET strapping bands", "PET-Umreifungsbänder"), "kind": "surface", "model": "passive", "material": "pet-strap", "areaM2": round(STRAP_AREA, 4), "characteristicLengthM": STRAP_W, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": round(STRAP_T / 2 * RHO_PET * 1300), "source": "authored-estimate", "reference": "en-iso-10456"},
    ]
    return {
        "environment": {"airTempC": 18, "meanRadiantTempC": 18, "skyTempC": 12, "groundTempC": 16, "relativeHumidity": 0.5, "windMS": 0.3, "windDirectionDeg": 0, "solarWM2": 150, "diffuseFraction": 0.6, "pressurePa": 101325},
        "operating": [], "regions": regions, "emitters": [], "passengers": [],
        "assumptions": [
            T("A raised floor panel is a passive layered plate between the room and the floor void: 0.5 mm steel tray, 37.5 mm chipboard, 6 mm carpet tile, together about 0.35 m2K/W; it has no device and no rated power (0 W, passive).", "Eine Doppelbodenplatte ist eine passive Schichtplatte zwischen Raum und Bodenhohlraum: 0,5 mm Stahlwanne, 37,5 mm Spanplatte, 6 mm Teppichfliese, zusammen etwa 0,35 m²K/W; sie ist kein Gerät und hat keine Nennleistung (0 W, passiv)."),
            T("The area of a field panel region is its walking surface (0.36 m2 less grommet hole and cut carpet corner); edges that butt against the neighbouring panels and the tray side towards the floor void are not surface of the region.", "Die Fläche einer Feldplattenregion ist ihre Lauffläche (0,36 m² abzüglich Kabelauslass und abgeschnittener Teppichecke); Kanten, die an die Nachbarplatten stoßen, und die Wannenseite zum Bodenhohlraum sind keine Oberfläche der Region."),
            T("The stock stack exchanges heat as one mass through its tray edges; in the stored pose five of the six field panels are covered (exposed fraction 0.02) and only the top carpet tile sees the hall.", "Der Lagerstapel tauscht Wärme als eine Masse über seine Wannenkanten; in der Lagerpose sind fünf der sechs Feldplatten bedeckt (freier Anteil 0,02), nur die oberste Teppichfliese sieht die Halle."),
            T("Dulled zinc keeps a low emissivity (0.28), zinc plating with a rust film is taken at 0.45; a worn, soiled carpet absorbs more light (0.75) than a new one. Reference case: an unheated storage hall with daylight through roof lights; all values are authored estimates.", "Stumpfes Zink behält einen niedrigen Emissionsgrad (0,28), galvanische Verzinkung mit Rostfilm ist mit 0,45 angesetzt; ein abgetretener, verschmutzter Teppich nimmt mehr Licht auf (0,75) als ein neuer. Referenzfall: eine unbeheizte Lagerhalle mit Tageslicht durch Oberlichter; alle Werte sind Schätzungen."),
        ],
    }


def structure():
    """🏗️ Quasi-static rigid body on the contacts of each pose; no permanent supports."""
    return {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
        T("The asset is one rigid body on the contacts of its pose: nine pallet feet when stored, six fork tine contacts under the cross boards when lifted, the feet and the twelve pedestal bases when reinstalled; contacts that would pull drop out.", "Das Objekt ist ein starrer Körper auf den Kontakten seiner Pose: neun Palettenfüße im Lager, sechs Zinkenkontakte unter den Querbrettern beim Heben, die Füße und die zwölf Stützenfüße nach dem Wiedereinbau; ziehende Kontakte entfallen."),
        T("In the field every panel rests loosely on four pedestal heads (stringerless system); a pedestal inside the field carries the corners of up to four panels. Panels and pedestals are one rigid group of the rig with the pallet, so the reactions under the point load are those of the equal-stiffness solution over all contacts and the member forces at the travelling joints are those of the rig tree, not of a physical connection to the pallet.", "Im Feld liegt jede Platte lose auf vier Stützenköpfen (System ohne Rasterstäbe); eine Stütze im Feld trägt die Ecken von bis zu vier Platten. Platten und Stützen bilden mit der Palette eine starre Gruppe des Rigs, daher sind die Auflagerkräfte unter der Einzellast die der Lösung gleicher Steifigkeit über alle Kontakte und die Stabkräfte an den Wandergelenken die des Rig-Baums, nicht die einer physischen Verbindung zur Palette."),
        T("The reclaimed panels are assumed to still meet class 2 of EN 12825 (ultimate load at least 6 kN, working load 3 kN with safety factor 2.0, deflection class A 2.5 mm); the section of a panel counts the chipboard core alone (E about 3 GPa), the bonded steel tray that acts as tension flange is on the safe side not counted.", "Für die gebrauchten Platten wird weiterhin Klasse 2 nach EN 12825 angenommen (Bruchlast mindestens 6 kN, Nennlast 3 kN bei Sicherheitsbeiwert 2,0, Durchbiegungsklasse A 2,5 mm); der Querschnitt einer Platte setzt nur den Spanplattenkern an (E etwa 3 GPa), die verklebte Stahlwanne als Zuggurt bleibt auf der sicheren Seite unberücksichtigt."),
        T("A pedestal is a steel tube 25 x 2 mm with an M16 stud, 200 mm high; with 3 kN on one pedestal the stress in the tube is about 21 MPa. Pallet softwood C16 (EN 338).", "Eine Stütze ist ein Stahlrohr 25 x 2 mm mit Gewindestab M16, 200 mm hoch; bei 3 kN auf einer Stütze beträgt die Spannung im Rohr etwa 21 MPa. Palettennadelholz C16 (EN 338)."),
    ]}


TAGS = [("component", "component", "Bauteil"), ("reclaimed", "reclaimed", "wiederverwendet"), ("raised-floor", "raised floor", "Doppelboden"), ("floor", "floor", "Boden"), ("chipboard", "chipboard", "Spanplatte"), ("sheet-steel", "sheet steel", "Stahlblech"),
        ("carpet-tile", "carpet tile", "Teppichfliese"), ("pedestal", "pedestal", "Sockel"), ("pallet", "pallet", "Palette"), ("crate", "crate", "Kiste"), ("stack", "stack", "Stapel"), ("office", "office", "Büro"), ("interior", "interior", "Innenausbau")]


def asset():
    """🏺 The whole asset."""
    return {
        "id": SLUG, "category": "components",
        "title": T("Reclaimed Raised Floor Panels", "Gebrauchte Doppelbodenplatten"),
        "summary": T("Twenty reclaimed raised access floor panels 600 x 600 x 38 mm (chipboard core in a galvanised steel tray, worn carpet tile, two with cable grommet holes) strapped on battens on a EUR pallet beside a board crate of twelve adjustable steel pedestals; lifted on fork tines, and six of them reinstalled as a 3 x 2 field on the pedestals under a moving point load of 3 kN.", "Zwanzig gebrauchte Doppelbodenplatten 600 x 600 x 38 mm (Spanplattenkern in verzinkter Stahlwanne, abgetretene Teppichfliese, zwei mit Kabelauslass) umreift auf Kanthölzern auf einer EUR-Palette neben einer Bretterkiste mit zwölf höhenverstellbaren Stahlstützen; auf Gabelzinken gehoben, sechs davon als Feld 3 x 2 auf den Stützen unter einer wandernden Einzellast von 3 kN wieder eingebaut."),
        "tags": [{"id": tid, "title": T(en, de)} for tid, en, de in TAGS],
        "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES,
                       "notes": T(f"Panel 600 x 600 x 38 mm with 6 mm carpet tile, {panel_mass(0):.2f} kg; pedestal 200 mm, {PED_MASS:.2f} kg; EUR pallet 1200 x 800 x 144 mm; total {TOTAL_MASS:.1f} kg. Finished floor 244 mm above the slab.", f"Platte 600 x 600 x 38 mm mit 6-mm-Teppichfliese, {panel_mass(0):.2f} kg; Stütze 200 mm, {PED_MASS:.2f} kg; EUR-Palette 1200 x 800 x 144 mm; gesamt {TOTAL_MASS:.1f} kg; Oberkante Fertigfußboden 244 mm über der Rohdecke".replace(".", ",") + ".")}),
        "dimensions": {"heightM": r6(STACK_TOP + STRAP_T), "widthM": PALLET_L, "depthM": PALLET_W, "massKg": round(TOTAL_MASS, 3)},
        "materials": MATERIALS, "rig": rig(), "volumes": {str(s): volume(s) for s in SCALES}, "anchors": anchors(),
        "representations": {str(s): representation(s) for s in SCALES},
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
    a = doc["asset"]
    print(f"[DEBUG] pallet {PALLET_MASS:.2f} kg, stock {STOCK_MASS:.2f} kg, panel {panel_mass(0):.3f} kg, crate {CRATE_MASS:.2f} kg, pedestal {PED_MASS:.3f} kg, total {TOTAL_MASS:.2f} kg")
    print(f"[DEBUG] areas: timber {TIMBER_AREA:.3f}, stock {STOCK_AREA:.3f}, pedestals {PED_AREA:.3f}, straps {STRAP_AREA:.4f}")
    for s in SCALES:
        v = a["volumes"][str(s)]
        g = a["representations"][str(s)]["geometry"]
        print(f"[DEBUG] 1:{s} body {len(v['body'])} thermal {len(v['thermal'])} structure {len(v['structure'])} 2D {len(g['elevation'])}/{len(g['front'])}/{len(g['plan'])}")


if __name__ == "__main__":
    main()
