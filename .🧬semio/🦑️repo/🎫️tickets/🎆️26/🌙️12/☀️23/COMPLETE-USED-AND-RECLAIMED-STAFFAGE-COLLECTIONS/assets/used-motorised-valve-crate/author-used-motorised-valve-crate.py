"""🎛️ Authoritative generator of the staffage asset `used-motorised-valve-crate`.

Ten used motorised control valves bedded upright in wood wool in a slatted timber crate on a EUR pallet: eight threaded
three-way mixing valves DN 25 to DN 50 and two flanged two-way valves DN 50, each with its linear actuator, hand lever
and cut signal cable. One DN 32 valve is lifted out by two hands and reinstalled between three insulated pipe offcuts
that lie in the same crate, mixing 70 degC flow and 40 degC return water.
Every hand-chosen number is stated here; running the script rewrites `🔣️.json` next to it.

@see ../../brief.md
@see ../../../../../🌙️11/☀️22/USED-HVAC-COMPONENTS-STAFFAGE-COLLECTION/brief.md
"""

import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
SLUG = "used-motorised-valve-crate"
TAGS = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))

G = 9.81
PALLET_H = 0.144
FLOOR_T = 0.02
WOOL_TOP = 0.214
RIM = 0.444
SINK = 0.03
THREAD = 0.018
YOKE = 0.05
SPEC = {
    25: {"L": 0.105, "G": 0.0478, "OD": 0.054, "H1": 0.0525, "Hb": 0.070, "kg": 1.7, "big": False},
    32: {"L": 0.120, "G": 0.0596, "OD": 0.066, "H1": 0.060, "Hb": 0.078, "kg": 2.2, "big": False},
    40: {"L": 0.130, "G": 0.0657, "OD": 0.072, "H1": 0.065, "Hb": 0.084, "kg": 3.5, "big": True},
    50: {"L": 0.150, "G": 0.0815, "OD": 0.088, "H1": 0.075, "Hb": 0.096, "kg": 4.8, "big": True},
}
SMALL = (0.100, 0.095, 0.080, 0.9)
LARGE = (0.124, 0.120, 0.100, 1.6)
ROW_A, ROW_C = 0.24, -0.24
THREADED = [("a1", 25, 0.14, ROW_A), ("a2", 25, 0.34, ROW_A), ("a3", 32, 0.54, ROW_A), ("c1", 40, 0.15, ROW_C), ("c2", 40, 0.38, ROW_C), ("c3", 50, 0.62, ROW_C), ("c4", 50, 0.87, ROW_C)]
HERO = ("hero", 32, 0.74, ROW_A)
FLANGED = [("f1", 0.16), ("f2", 0.46)]
FL = {"L": 0.230, "R": 0.0825, "T": 0.020, "OD": 0.076, "Hb": 0.110, "kg": 14.5}
FL_CY = WOOL_TOP - 0.010 + FL["R"]
STROKE = 0.015
PIPE_R, PIPE_BORE, INS_R, STUB_L, INS_L = 0.0212, 0.01795, 0.0512, 0.30, 0.24
STUB_Y = WOOL_TOP + INS_R
STUBS = {"hot": ("x", 0.66, STUB_Y, 0.06), "mixed": ("x", 0.66, STUB_Y, -0.06), "cool": ("y", 1.06, 0.194, 0.0)}
HERO_CY = WOOL_TOP - SINK + SPEC[32]["H1"]
LOOP_X, LOOP_Y = 1.90, 1.20
LIFT_DY = 0.45
RHO_PALLET, RHO_CRATE, RHO_WOOL, RHO_STEEL, RHO_INS = 550.0, 450.0, 60.0, 7850.0, 90.0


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


BONE_AT = {
    "yard": (0.0, 0.0, 0.0), "pallet": (0.0, 0.0, 0.0), "crate": (0.0, PALLET_H, 0.0), "valves-threaded": (0.0, PALLET_H, 0.0), "valves-flanged": (0.0, PALLET_H, 0.0),
    "hero-shift": (HERO[2], WOOL_TOP, HERO[3]), "hero": (HERO[2], WOOL_TOP, HERO[3]), "hero-stem": (HERO[2], HERO_CY + SPEC[32]["Hb"], HERO[3]),
}
for name, (axis, sx, sy, sz) in STUBS.items():
    BONE_AT[f"stub-{name}-shift"] = (sx, sy, sz)
    BONE_AT[f"stub-{name}"] = (sx, sy, sz)


def box(id_, bone, material, tone, region, x0, x1, y0, y1, z0, z1, part="member", **kw):
    """📦 A box part in world rest coordinates: x ahead along the pallet, y up, z to the left."""
    return {"id": id_, "shape": "box", "bone": bone, "material": material, "tone": tone, "region": region, "x": (x0, x1), "y": (y0, y1), "z": (z0, z1), "part": part, "extra": kw}


def cyl(id_, bone, material, tone, region, axis, c, outer, bore=None, blind=None, part="member", **kw):
    """🥫 A turned part about a world axis (`x`, `y` or `z`) through `c` (the two other coordinates in x, y, z order): `outer` is its [axial, radius] contour, `bore` a through bore, `blind` a blind bore (depth, radius) at the start."""
    rmax = max(r for _, r in outer)
    a0, a1 = outer[0][0], outer[-1][0]
    spans = {"x": None, "y": None, "z": None}
    others = [k for k in "xyz" if k != axis]
    spans[axis] = (a0, a1)
    spans[others[0]] = (c[0] - rmax, c[0] + rmax)
    spans[others[1]] = (c[1] - rmax, c[1] + rmax)
    return {"id": id_, "shape": "cyl", "bone": bone, "material": material, "tone": tone, "region": region, "axis": axis, "c": c, "outer": outer, "bore": bore, "blind": blind, "rmax": rmax, "x": spans["x"], "y": spans["y"], "z": spans["z"], "part": part, "extra": kw}


def cap(id_, bone, material, tone, region, p0, p1, radius, part="none", **kw):
    """💊 A capsule part between two world points (a cable stub)."""
    lo = [min(a, b) - radius for a, b in zip(p0, p1)]
    hi = [max(a, b) + radius for a, b in zip(p0, p1)]
    return {"id": id_, "shape": "cap", "bone": bone, "material": material, "tone": tone, "region": region, "p0": p0, "p1": p1, "radius": radius, "x": (lo[0], hi[0]), "y": (lo[1], hi[1]), "z": (lo[2], hi[2]), "part": part, "extra": kw}


def ring(id_, bone, material, tone, region, x0, x1, z0, z1, wall, y0, y1, part="member", **kw):
    """🔲 A rectangular frame of walls in plan, pushed up from y0 to y1 (the crate walls of a coarse scale)."""
    return {"id": id_, "shape": "ring", "bone": bone, "material": material, "tone": tone, "region": region, "x": (x0, x1), "y": (y0, y1), "z": (z0, z1), "wall": wall, "part": part, "extra": kw}


def pallet_50():
    """🪵 EUR pallet at 1:50: three bottom boards, nine blocks, three cross boards, five deck boards."""
    out = []
    for name, z0, z1 in (("right", -0.4, -0.3), ("centre", -0.0725, 0.0725), ("left", 0.3, 0.4)):
        out.append(box(f"bottom-board-{name}", "pallet", "pallet-timber", 0.48, "pallet", 0.0, 1.2, 0.0, 0.022, z0, z1))
        for row, x0 in (("rear", 0.0), ("mid", 0.5275), ("front", 1.055)):
            out.append(box(f"block-{row}-{name}", "pallet", "pallet-timber", 0.44, "pallet", x0, x0 + 0.145, 0.022, 0.100, z0, z1, part="joint"))
    for row, x0 in (("rear", 0.0), ("mid", 0.5275), ("front", 1.055)):
        out.append(box(f"cross-board-{row}", "pallet", "pallet-timber", 0.5, "pallet", x0, x0 + 0.145, 0.100, 0.122, -0.4, 0.4))
    for k, (z0, z1) in enumerate(((-0.4, -0.255), (-0.21375, -0.11375), (-0.0725, 0.0725), (0.11375, 0.21375), (0.255, 0.4)), 1):
        out.append(box(f"deck-board-{k}", "pallet", "pallet-timber", 0.52, "pallet", 0.0, 1.2, 0.122, PALLET_H, z0, z1))
    return out


def crate_50():
    """🧺 Slatted crate at 1:50: a floor of 20 mm boards, four corner posts 45 x 45 mm, three slats 70 x 20 mm per side with 45 mm gaps, and the wood-wool bed."""
    out = [box("crate-floor", "crate", "crate-timber", 0.6, "crate", 0.02, 1.18, PALLET_H, PALLET_H + FLOOR_T, -0.38, 0.38)]
    for name, x0, z0 in (("rear-right", 0.02, -0.38), ("rear-left", 0.02, 0.335), ("front-right", 1.135, -0.38), ("front-left", 1.135, 0.335)):
        out.append(box(f"post-{name}", "crate", "crate-timber", 0.56, "crate", x0, x0 + 0.045, PALLET_H + FLOOR_T, RIM, z0, z0 + 0.045))
    for k, y0 in enumerate((0.144, 0.259, 0.374), 1):
        out.append(box(f"slat-right-{k}", "crate", "crate-timber", 0.64, "crate", 0.0, 1.2, y0, y0 + 0.07, -0.40, -0.38))
        out.append(box(f"slat-left-{k}", "crate", "crate-timber", 0.64, "crate", 0.0, 1.2, y0, y0 + 0.07, 0.38, 0.40))
        out.append(box(f"slat-rear-{k}", "crate", "crate-timber", 0.62, "crate", 0.0, 0.02, y0, y0 + 0.07, -0.38, 0.38))
        out.append(box(f"slat-front-{k}", "crate", "crate-timber", 0.62, "crate", 1.18, 1.2, y0, y0 + 0.07, -0.38, 0.38))
    out.append(box("wood-wool", "crate", "wood-wool", 0.82, "bedding", 0.02, 1.18, PALLET_H + FLOOR_T, WOOL_TOP, -0.38, 0.38))
    return out


def body_material(dn):
    """🥉 Bronze up to DN 32, grey cast iron above."""
    return ("valve-bronze", 0.45) if dn <= 32 else ("grey-cast-iron", 0.3)


def valve3_50(tag, dn, cx, cz, bone, body, act, hero=False):
    """🔧 A threaded three-way valve at 1:50, upright with port B in the wool: hollow run with thread ends, chest with the blind B port, bonnet and yoke flange, two yoke posts, stem with coupling, actuator housing, hand lever and cut cable."""
    s = SPEC[dn]
    material, tone = body_material(dn)
    cy = WOOL_TOP - SINK + s["H1"]
    rt, ro, rb = s["G"] / 2, s["OD"] / 2, dn / 2000
    rc = ro + 0.004
    x0, x1, yb, top = cx - s["L"] / 2, cx + s["L"] / 2, cy - s["H1"], cy + s["Hb"]
    hx, hy, hz, _ = LARGE if s["big"] else SMALL
    side = 1 if cz > 0 else -1
    out = [cyl(f"{tag}-run", bone, material, tone, body, "x", (cy, cz), [(x0, rt), (x0 + THREAD, rt), (x0 + THREAD, ro), (x1 - THREAD, ro), (x1 - THREAD, rt), (x1, rt)], bore=rb)]
    out.append(cyl(f"{tag}-chest", bone, material, tone - 0.03, body, "y", (cx, cz), [(yb, rt), (yb + THREAD, rt), (yb + THREAD, ro), (cy - ro - 0.002, ro), (cy - ro - 0.002, rc), (cy + ro + 0.006, rc), (cy + ro + 0.006, 0.022), (top - 0.012, 0.022), (top - 0.012, 0.04), (top, 0.04)], blind=(0.025, rb)))
    for name, sign in (("rear", -1), ("front", 1)):
        out.append(box(f"{tag}-post-{name}", bone, "plated-steel", 0.6, body, cx + sign * 0.032 - 0.006, cx + sign * 0.032 + 0.006, top, top + YOKE, cz - 0.006, cz + 0.006, part="joint"))
    s0 = top - 0.02 if hero else top
    out.append(cyl(f"{tag}-stem", "hero-stem" if hero else bone, "plated-steel", 0.7, body, "y", (cx, cz), [(s0, 0.005), (top + 0.016, 0.005), (top + 0.016, 0.012), (top + 0.034, 0.012), (top + 0.034, 0.005), (top + YOKE, 0.005)], part="none"))
    out.append(box(f"{tag}-housing", bone, "actuator-abs", 0.74, act, cx - hx / 2, cx + hx / 2, top + YOKE, top + YOKE + hy, cz - hz / 2, cz + hz / 2, part="joint", corner=0.008))
    out.append(box(f"{tag}-lever", bone, "plated-steel", 0.22, act, cx - 0.012, cx + 0.058, top + YOKE + hy, top + YOKE + hy + 0.012, cz + 0.012, cz + 0.028, part="none"))
    ym = top + YOKE + hy / 2
    out.append(cap(f"{tag}-cable", bone, "pvc-cable", 0.18, act, (cx + 0.02, ym - 0.02, cz + side * (hz / 2 - 0.004)), (cx + 0.03, ym - 0.062, cz + side * (hz / 2 + 0.085)), 0.004))
    return out


def flanged_50(tag, cx):
    """🔩 A flanged two-way valve DN 50 at 1:50, standing on its two flange rims: hollow run with both flanges, globe chest with bonnet, yoke, stem, housing, lever and cut cable."""
    cy, top = FL_CY, FL_CY + FL["Hb"]
    x0, x1 = cx - FL["L"] / 2, cx + FL["L"] / 2
    hx, hy, hz, _ = LARGE
    out = [cyl(f"{tag}-run", "valves-flanged", "grey-cast-iron", 0.3, "valve-bodies", "x", (cy, 0.0), [(x0, FL["R"]), (x0 + FL["T"], FL["R"]), (x0 + FL["T"], 0.038), (x1 - FL["T"], 0.038), (x1 - FL["T"], FL["R"]), (x1, FL["R"])], bore=0.025)]
    out.append(cyl(f"{tag}-chest", "valves-flanged", "grey-cast-iron", 0.27, "valve-bodies", "y", (cx, 0.0), [(cy - 0.07, 0.03), (cy - 0.05, 0.056), (cy + 0.045, 0.056), (cy + 0.058, 0.05), (cy + 0.058, 0.058), (cy + 0.074, 0.058), (cy + 0.074, 0.024), (top - 0.012, 0.024), (top - 0.012, 0.04), (top, 0.04)]))
    for name, sign in (("rear", -1), ("front", 1)):
        out.append(box(f"{tag}-post-{name}", "valves-flanged", "plated-steel", 0.6, "valve-bodies", cx + sign * 0.032 - 0.006, cx + sign * 0.032 + 0.006, top, top + YOKE, -0.006, 0.006, part="joint"))
    out.append(cyl(f"{tag}-stem", "valves-flanged", "plated-steel", 0.7, "valve-bodies", "y", (cx, 0.0), [(top, 0.006), (top + 0.016, 0.006), (top + 0.016, 0.013), (top + 0.034, 0.013), (top + 0.034, 0.006), (top + YOKE, 0.006)], part="none"))
    out.append(box(f"{tag}-housing", "valves-flanged", "actuator-abs", 0.74, "actuators", cx - hx / 2, cx + hx / 2, top + YOKE, top + YOKE + hy, -hz / 2, hz / 2, part="joint", corner=0.008))
    out.append(box(f"{tag}-lever", "valves-flanged", "plated-steel", 0.22, "actuators", cx - 0.012, cx + 0.058, top + YOKE + hy, top + YOKE + hy + 0.012, 0.012, 0.028, part="none"))
    ym = top + YOKE + hy / 2
    out.append(cap(f"{tag}-cable", "valves-flanged", "pvc-cable", 0.18, "actuators", (cx + hx / 2 - 0.004, ym - 0.02, -0.02), (cx + hx / 2 + 0.085, ym - 0.062, -0.03), 0.004))
    return out


def stub_parts(name, scale):
    """🧣 One insulated pipe offcut DN 32: steel tube 42.4 x 3.25 mm, 300 mm long, in a 30 mm mineral-wool shell 240 mm long; the cool one stands upright, the others lie along the crate."""
    axis, sx, sy, sz = STUBS[name]
    bone, region = f"stub-{name}", f"stub-{name}"
    c = (sy, sz) if axis == "x" else (sx, sz)
    a0 = sx if axis == "x" else sy
    if scale in (200, 500):
        return [cyl(f"stub-{name}-shell", bone, "mineral-wool-shell", 0.86, region, axis, c, [(a0, INS_R), (a0 + STUB_L, INS_R)])]
    gap = (STUB_L - INS_L) / 2
    return [
        cyl(f"stub-{name}-pipe", bone, "pipe-steel", 0.35, region, axis, c, [(a0, PIPE_R), (a0 + STUB_L, PIPE_R)], bore=PIPE_BORE, layer="pipe-wall"),
        cyl(f"stub-{name}-shell", bone, "mineral-wool-shell", 0.86, region, axis, c, [(a0 + gap, INS_R), (a0 + STUB_L - gap, INS_R)], bore=PIPE_R, part="none", layer="wool"),
    ]


def parts_50():
    """🔩 1:50, smallest feature 7.5 mm: every board of pallet and crate, every valve with thread ends, bores, yoke posts, stem, lever and cut cable."""
    out = pallet_50() + crate_50()
    for tag, dn, cx, cz in THREADED:
        out += valve3_50(tag, dn, cx, cz, "valves-threaded", "valve-bodies", "actuators")
    out += valve3_50(HERO[0], HERO[1], HERO[2], HERO[3], "hero", "hero-body", "hero-actuator", hero=True)
    for tag, cx in FLANGED:
        out += flanged_50(tag, cx)
    for name in STUBS:
        out += stub_parts(name, 50)
    return out


def valve3_100(tag, dn, cx, cz, bone, body, act):
    """🔧 A threaded three-way valve at 1:100: plain hollow run, chest without thread steps, the yoke as one plate, housing and a lever of 15 mm."""
    s = SPEC[dn]
    material, tone = body_material(dn)
    cy = WOOL_TOP - SINK + s["H1"]
    ro = s["OD"] / 2
    top = cy + s["Hb"]
    hx, hy, hz, _ = LARGE if s["big"] else SMALL
    return [
        cyl(f"{tag}-run", bone, material, tone, body, "x", (cy, cz), [(cx - s["L"] / 2, ro), (cx + s["L"] / 2, ro)], bore=dn / 2000),
        cyl(f"{tag}-chest", bone, material, tone - 0.03, body, "y", (cx, cz), [(cy - s["H1"], ro), (cy - ro, ro), (cy - ro, ro + 0.004), (cy + ro + 0.006, ro + 0.004), (cy + ro + 0.006, 0.03), (top, 0.03)]),
        box(f"{tag}-yoke", bone, "plated-steel", 0.6, body, cx - 0.038, cx + 0.038, top, top + YOKE, cz - 0.01, cz + 0.01, part="joint"),
        box(f"{tag}-housing", bone, "actuator-abs", 0.74, act, cx - hx / 2, cx + hx / 2, top + YOKE, top + YOKE + hy, cz - hz / 2, cz + hz / 2, part="joint"),
        box(f"{tag}-lever", bone, "plated-steel", 0.22, act, cx - 0.012, cx + 0.058, top + YOKE + hy, top + YOKE + hy + 0.015, cz + 0.01, cz + 0.03, part="none"),
    ]


def flanged_100(tag, cx):
    """🔩 A flanged two-way valve at 1:100: run with both flanges, a plain globe chest, yoke plate, housing and lever."""
    cy, top = FL_CY, FL_CY + 0.110
    hx, hy, hz, _ = LARGE
    return [
        cyl(f"{tag}-run", "valves-flanged", "grey-cast-iron", 0.3, "valve-bodies", "x", (cy, 0.0), [(cx - 0.115, 0.0825), (cx - 0.095, 0.0825), (cx - 0.095, 0.038), (cx + 0.095, 0.038), (cx + 0.095, 0.0825), (cx + 0.115, 0.0825)], bore=0.025),
        cyl(f"{tag}-chest", "valves-flanged", "grey-cast-iron", 0.27, "valve-bodies", "y", (cx, 0.0), [(cy - 0.07, 0.03), (cy - 0.05, 0.056), (cy + 0.058, 0.056), (cy + 0.058, 0.04), (top, 0.04)]),
        box(f"{tag}-yoke", "valves-flanged", "plated-steel", 0.6, "valve-bodies", cx - 0.038, cx + 0.038, top, top + YOKE, -0.01, 0.01, part="joint"),
        box(f"{tag}-housing", "valves-flanged", "actuator-abs", 0.74, "actuators", cx - hx / 2, cx + hx / 2, top + YOKE, top + YOKE + hy, -hz / 2, hz / 2, part="joint"),
        box(f"{tag}-lever", "valves-flanged", "plated-steel", 0.22, "actuators", cx - 0.012, cx + 0.058, top + YOKE + hy, top + YOKE + hy + 0.015, 0.01, 0.03, part="none"),
    ]


def parts_100():
    """🔩 1:100, smallest feature 15 mm: the pallet deck is one slab over its blocks, the crate has two typified slats per side, each valve is run, chest, yoke plate, housing and lever."""
    out = []
    for name, z0, z1 in (("right", -0.4, -0.3), ("centre", -0.0725, 0.0725), ("left", 0.3, 0.4)):
        out.append(box(f"bottom-board-{name}", "pallet", "pallet-timber", 0.48, "pallet", 0.0, 1.2, 0.0, 0.022, z0, z1))
        for row, x0 in (("rear", 0.0), ("mid", 0.5275), ("front", 1.055)):
            out.append(box(f"block-{row}-{name}", "pallet", "pallet-timber", 0.44, "pallet", x0, x0 + 0.145, 0.022, 0.100, z0, z1, part="joint"))
    out.append(box("deck", "pallet", "pallet-timber", 0.52, "pallet", 0.0, 1.2, 0.100, 0.144, -0.4, 0.4))
    out.append(box("crate-floor", "crate", "crate-timber", 0.6, "crate", 0.02, 1.18, 0.144, 0.164, -0.38, 0.38))
    for name, x0, z0 in (("rear-right", 0.02, -0.38), ("rear-left", 0.02, 0.335), ("front-right", 1.135, -0.38), ("front-left", 1.135, 0.335)):
        out.append(box(f"post-{name}", "crate", "crate-timber", 0.56, "crate", x0, x0 + 0.045, 0.164, 0.444, z0, z0 + 0.045))
    for k, y0 in enumerate((0.144, 0.334), 1):
        out.append(box(f"slat-right-{k}", "crate", "crate-timber", 0.64, "crate", 0.0, 1.2, y0, y0 + 0.11, -0.40, -0.38))
        out.append(box(f"slat-left-{k}", "crate", "crate-timber", 0.64, "crate", 0.0, 1.2, y0, y0 + 0.11, 0.38, 0.40))
        out.append(box(f"slat-rear-{k}", "crate", "crate-timber", 0.62, "crate", 0.0, 0.02, y0, y0 + 0.11, -0.38, 0.38))
        out.append(box(f"slat-front-{k}", "crate", "crate-timber", 0.62, "crate", 1.18, 1.2, y0, y0 + 0.11, -0.38, 0.38))
    out.append(box("wood-wool", "crate", "wood-wool", 0.82, "bedding", 0.02, 1.18, 0.164, 0.214, -0.38, 0.38))
    for tag, dn, cx, cz in THREADED:
        out += valve3_100(tag, dn, cx, cz, "valves-threaded", "valve-bodies", "actuators")
    out += valve3_100("hero", 32, 0.74, 0.24, "hero", "hero-body", "hero-actuator")
    for tag, cx in FLANGED:
        out += flanged_100(tag, cx)
    for name in STUBS:
        out += stub_parts(name, 100)
    return out


def valve_200(tag, cx, cz, bone, body, act, material, tone, length, radius, bottom, column, neck_top, big):
    """🔧 A valve at 1:200: a solid run, one column from the lower end to the actuator and the housing."""
    hx, hy, hz = (0.11, 0.12, 0.10) if big else (0.10, 0.095, 0.08)
    cy = bottom[0]
    return [
        cyl(f"{tag}-run", bone, material, tone, body, "x", (cy, cz), bottom[1]),
        cyl(f"{tag}-chest", bone, material, tone - 0.03, body, "y", (cx, cz), [(column[0], column[1]), (neck_top, column[1])]),
        box(f"{tag}-housing", bone, "actuator-abs", 0.74, act, cx - hx / 2, cx + hx / 2, neck_top, neck_top + hy, cz - hz / 2, cz + hz / 2, part="joint"),
    ]


def parts_200():
    """🔩 1:200, smallest feature 30 mm: nine pallet blocks 100 mm high under a 44 mm deck, the crate walls as one closed frame of 30 mm, floor and wool as one bed, each valve as run, column and housing, each pipe offcut as one cylinder."""
    out = []
    for name, z0, z1 in (("right", -0.4, -0.3), ("centre", -0.0725, 0.0725), ("left", 0.3, 0.4)):
        for row, x0 in (("rear", 0.0), ("mid", 0.5275), ("front", 1.055)):
            out.append(box(f"block-{row}-{name}", "pallet", "pallet-timber", 0.44, "pallet", x0, x0 + 0.145, 0.0, 0.100, z0, z1, part="joint"))
    out.append(box("deck", "pallet", "pallet-timber", 0.52, "pallet", 0.0, 1.2, 0.100, 0.144, -0.4, 0.4))
    out.append(ring("crate-walls", "crate", "crate-timber", 0.64, "crate", 0.0, 1.2, -0.4, 0.4, 0.03, 0.144, 0.444))
    out.append(box("wood-wool", "crate", "wood-wool", 0.82, "bedding", 0.03, 1.17, 0.144, 0.214, -0.37, 0.37))
    for tag, dn, cx, cz in THREADED + [HERO]:
        s = SPEC[dn]
        material, tone = body_material(dn)
        cy = 0.184 + s["H1"]
        hero = tag == "hero"
        out += valve_200(tag, cx, cz, "hero" if hero else "valves-threaded", "hero-body" if hero else "valve-bodies", "hero-actuator" if hero else "actuators", material, tone, s["L"], s["OD"] / 2, (cy, [(cx - s["L"] / 2, s["OD"] / 2), (cx + s["L"] / 2, s["OD"] / 2)]), (0.184, 0.03), cy + s["Hb"] + 0.05, s["big"])
    for tag, cx in FLANGED:
        out += valve_200(tag, cx, 0.0, "valves-flanged", "valve-bodies", "actuators", "grey-cast-iron", 0.3, 0.23, 0.038, (FL_CY, [(cx - 0.115, 0.0825), (cx - 0.085, 0.0825), (cx - 0.085, 0.038), (cx + 0.085, 0.038), (cx + 0.085, 0.0825), (cx + 0.115, 0.0825)]), (FL_CY - 0.07, 0.045), FL_CY + 0.16, True)
    for name in STUBS:
        out += stub_parts(name, 200)
    return out


def parts_500():
    """🔩 1:500, smallest feature 75 mm: the pallet as one block, the crate as a frame of 75 mm walls, the bed, and per row one mass of valve bodies with one mass of actuators above it; the lifted valve and the three pipe offcuts keep their own masses."""
    out = [box("pallet-block", "pallet", "pallet-timber", 0.5, "pallet", 0.0, 1.2, 0.0, 0.144, -0.4, 0.4)]
    out.append(ring("crate-walls", "crate", "crate-timber", 0.64, "crate", 0.0, 1.2, -0.4, 0.4, 0.075, 0.144, 0.444))
    out.append(box("wood-wool", "crate", "wood-wool", 0.82, "bedding", 0.075, 1.125, 0.144, 0.219, -0.325, 0.325))
    out.append(box("row-a-bodies", "valves-threaded", "valve-bronze", 0.45, "valve-bodies", 0.0875, 0.60, 0.184, 0.372, 0.2025, 0.2775))
    out.append(box("row-a-actuators", "valves-threaded", "actuator-abs", 0.74, "actuators", 0.09, 0.59, 0.372, 0.467, 0.20, 0.28, part="joint"))
    out.append(box("row-c-bodies", "valves-threaded", "grey-cast-iron", 0.3, "valve-bodies", 0.085, 0.945, 0.184, 0.4465, -0.284, -0.196))
    out.append(box("row-c-actuators", "valves-threaded", "actuator-abs", 0.74, "actuators", 0.088, 0.932, 0.4465, 0.5665, -0.29, -0.19, part="joint", above=RIM))
    out.append(box("flanged-bodies", "valves-flanged", "grey-cast-iron", 0.3, "valve-bodies", 0.085, 0.575, 0.204, 0.4465, -0.0825, 0.0825))
    out.append(box("flanged-actuators", "valves-flanged", "actuator-abs", 0.74, "actuators", 0.098, 0.522, 0.4465, 0.5665, -0.05, 0.05, part="joint", above=RIM))
    out.append(box("hero-body", "hero", "valve-bronze", 0.45, "hero-body", 0.68, 0.80, 0.184, 0.372, 0.2025, 0.2775))
    out.append(box("hero-housing", "hero", "actuator-abs", 0.74, "hero-actuator", 0.69, 0.79, 0.372, 0.467, 0.20, 0.28, part="joint"))
    for name in STUBS:
        out += stub_parts(name, 500)
    return out


PARTS = {50: parts_50(), 100: parts_100(), 200: parts_200(), 500: parts_500()}
AXIS_VECTOR = {"x": [1, 0, 0], "y": [0, 1, 0], "z": [0, 0, 1]}


def body_solid(p):
    """🧊 The body solid of one part in the rest frame of its bone."""
    bx, by, bz = BONE_AT[p["bone"]]
    s = {"id": p["id"], "bone": p["bone"], "material": p["material"], "role": "body", "tone": p["tone"]}
    if p["shape"] == "box":
        s.update(kind="box", size=[r6(p["x"][1] - p["x"][0]), r6(p["y"][1] - p["y"][0]), r6(p["z"][1] - p["z"][0])], transform={"translation": [r6((p["x"][0] + p["x"][1]) / 2 - bx), r6((p["y"][0] + p["y"][1]) / 2 - by), r6((p["z"][0] + p["z"][1]) / 2 - bz)]})
        if p["extra"].get("corner"):
            s["cornerRadius"] = p["extra"]["corner"]
    elif p["shape"] == "cyl":
        axis = p["axis"]
        offset = {"x": bx, "y": by, "z": bz}[axis]
        outer = [[r6(a - offset), r6(r)] for a, r in p["outer"]]
        if p["bore"]:
            profile = [[outer[0][0], r6(p["bore"])]] + outer + [[outer[-1][0], r6(p["bore"])], [outer[0][0], r6(p["bore"])]]
        elif p["blind"]:
            depth, radius = p["blind"]
            profile = [[r6(outer[0][0] + depth), 0], [r6(outer[0][0] + depth), r6(radius)], [outer[0][0], r6(radius)]] + outer
        else:
            profile = outer
        origin = {"x": [0, r6(p["c"][0] - by), r6(p["c"][1] - bz)], "y": [r6(p["c"][0] - bx), 0, r6(p["c"][1] - bz)], "z": [r6(p["c"][0] - bx), r6(p["c"][1] - by), 0]}[axis]
        s.update(kind="revolve", profile=profile, axis=AXIS_VECTOR[axis], origin=origin)
    elif p["shape"] == "cap":
        s.update(kind="capsule", p0=[r6(a - b) for a, b in zip(p["p0"], (bx, by, bz))], p1=[r6(a - b) for a, b in zip(p["p1"], (bx, by, bz))], r0=p["radius"], r1=p["radius"])
    else:
        w = p["wall"]
        z0, z1, x0, x1 = p["z"][0] - bz, p["z"][1] - bz, p["x"][0] - bx, p["x"][1] - bx
        s.update(kind="extrude", profile=[[r6(z0), r6(x0)], [r6(z1), r6(x0)], [r6(z1), r6(x1)], [r6(z0), r6(x1)]], holes=[[[r6(z0 + w), r6(x0 + w)], [r6(z1 - w), r6(x0 + w)], [r6(z1 - w), r6(x1 - w)], [r6(z0 + w), r6(x1 - w)]]], plane="zx", **{"from": r6(p["y"][0] - by), "to": r6(p["y"][1] - by)})
    return s


def thermal_solids(scale):
    """🌡️ The thermal list of one scale: every part is the solid of its region; pipe wall and wool shell of an offcut are its two layers."""
    out = []
    for p in PARTS[scale]:
        s = {"id": f"th-{p['id']}", "of": p["id"], "region": p["region"]}
        if p["extra"].get("layer"):
            s["layer"] = p["extra"]["layer"]
        out.append(s)
    return out


def structure_solids(scale):
    """🏗️ The structure list of one scale: boards, posts, bed and valve bodies as members, blocks, yokes and housings as joints."""
    return [{"id": f"st-{p['id']}", "of": p["id"], "member": "hero" if p["bone"] == "hero-stem" else p["bone"], "part": p["part"]} for p in PARTS[scale] if p["part"] != "none"]


def shape(id_, bone, role, z, filled, tone, geom, region=None, material=None, pen=None, hatch=None):
    """✏️ One 2D shape."""
    s = {"id": id_, "bone": bone, "role": role, "z": r6(z), "filled": filled, "tone": tone}
    if region:
        s["region"] = region
    if material:
        s["material"] = material
    if hatch:
        s["hatch"] = hatch
    s.update(geom)
    if pen is not None:
        s["penMm"] = pen
    return s


def rect(x, y, w, h):
    """▭ A rect geometry."""
    return {"kind": "rect", "x": r6(x), "y": r6(y), "w": r6(w), "h": r6(h)}


def circ(cx, cy, rad):
    """⚪ An ellipse geometry of equal radii."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(rad), "ry": r6(rad)}


def poly(points, closed=False):
    """〰️ A polyline geometry."""
    return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in points], "closed": closed}


def capsule(a, b, radius):
    """💊 A stadium geometry."""
    return {"kind": "capsule", "x0": r6(a[0]), "y0": r6(a[1]), "x1": r6(b[0]), "y1": r6(b[1]), "r0": radius, "r1": radius}


def frame_path(x0, x1, y0, y1, wall):
    """🔲 A rectangular frame as a path of two rings (even-odd: the inner ring is the opening)."""
    return {"kind": "path", "d": f"M {r6(x0)} {r6(y0)} L {r6(x1)} {r6(y0)} L {r6(x1)} {r6(y1)} L {r6(x0)} {r6(y1)} Z M {r6(x0 + wall)} {r6(y0 + wall)} L {r6(x1 - wall)} {r6(y0 + wall)} L {r6(x1 - wall)} {r6(y1 - wall)} L {r6(x0 + wall)} {r6(y1 - wall)} Z"}


def mirrored(outer, centre, axial_first, da=0.0, dc=0.0):
    """🪞 The closed outline of a turned contour: the contour on one side of the axis and its mirror image on the other."""
    one = [(a - da, centre - dc + r) for a, r in outer]
    two = [(a - da, centre - dc - r) for a, r in reversed(outer)]
    pts = one + two
    return pts if axial_first else [(b, a) for a, b in pts]


VIEW_AXES = {"elevation": ("x", "y", "z"), "front": ("z", "y", "x"), "plan": ("x", "z", "y")}


def drawn(p, view):
    """📐 The filled outline of one part in one view: the side elevation in the frame of its bone, front and plan in rest coordinates; nearer parts lie on top."""
    h, v, d = VIEW_AXES[view]
    bx, by, bz = BONE_AT[p["bone"]] if view == "elevation" else (0.0, 0.0, 0.0)
    off = {"x": bx, "y": by, "z": bz}
    z = 3 - p["z"][0] if view == "elevation" else 2 + p["x"][1] if view == "front" else 2 + p["y"][1]
    if p["id"].startswith("block-") and view != "plan":
        z -= 0.0002
    if p["shape"] == "box" and p["extra"].get("above") and view != "plan":
        z += 1
        geom = rect(p[h][0] - off[h], p["extra"]["above"] - off[v], p[h][1] - p[h][0], p[v][1] - p["extra"]["above"])
    elif p["shape"] == "box":
        geom = rect(p[h][0] - off[h], p[v][0] - off[v], p[h][1] - p[h][0], p[v][1] - p[v][0])
    elif p["shape"] == "ring":
        geom = frame_path(p[h][0] - off[h], p[h][1] - off[h], p[v][0] - off[v], p[v][1] - off[v], p["wall"]) if view == "plan" else rect(p[h][0] - off[h], p[v][0] - off[v], p[h][1] - p[h][0], p[v][1] - p[v][0])
    elif p["shape"] == "cap":
        index = {"x": 0, "y": 1, "z": 2}
        geom = capsule((p["p0"][index[h]] - off[h], p["p0"][index[v]] - off[v]), (p["p1"][index[h]] - off[h], p["p1"][index[v]] - off[v]), p["radius"])
    else:
        centre = dict(zip([k for k in "xyz" if k != p["axis"]], p["c"]))
        if p["axis"] == d:
            geom = circ(centre[h] - off[h], centre[v] - off[v], p["rmax"])
        elif p["axis"] == h:
            geom = poly(mirrored(p["outer"], centre[v], True, off[h], off[v]), True)
        else:
            geom = poly(mirrored(p["outer"], centre[h], False, off[v], off[h]), True)
    return shape(p["id"], p["bone"], "body", z, True, p["tone"], geom, p["region"], p["material"])


def bores(scale, view):
    """🕳️ The open bore of every hollow run and pipe seen end-on: a dark disc inside its outline."""
    out = []
    h, v, d = VIEW_AXES[view]
    for p in PARTS[scale]:
        if p["shape"] != "cyl" or not p["bore"] or p["axis"] != d or p["id"].endswith("-shell"):
            continue
        bx, by, bz = BONE_AT[p["bone"]] if view == "elevation" else (0.0, 0.0, 0.0)
        off = {"x": bx, "y": by, "z": bz}
        centre = dict(zip([k for k in "xyz" if k != p["axis"]], p["c"]))
        z = (2 + p["x"][1] if view == "front" else 2 + p["y"][1]) + 0.0005
        out.append(shape(f"{p['id']}-bore", p["bone"], "detail", z, True, 0.12, circ(centre[h] - off[h], centre[v] - off[v], p["bore"]), p["region"], p["material"]))
    return out


def stroke(id_, bone, region, z, tone, points, role="texture"):
    """🖊️ An open hand-drawn stroke."""
    return shape(id_, bone, role, z, False, tone, poly(points), region)


def local(bone, points):
    """🧭 World points of a side elevation moved into the frame of their bone."""
    bx, by, _ = BONE_AT[bone]
    return [(x - bx, y - by) for x, y in points]


def all_valves():
    """📋 Every valve with its bone, regions, centre, top of the bonnet and housing size."""
    out = []
    for tag, dn, cx, cz in THREADED + [HERO]:
        s = SPEC[dn]
        hero = tag == "hero"
        cy = WOOL_TOP - SINK + s["H1"]
        out.append({"tag": tag, "dn": dn, "cx": cx, "cz": cz, "cy": cy, "top": cy + s["Hb"], "L": s["L"], "ro": s["OD"] / 2, "housing": LARGE if s["big"] else SMALL, "bone": "hero" if hero else "valves-threaded", "body": "hero-body" if hero else "valve-bodies", "act": "hero-actuator" if hero else "actuators", "threaded": True})
    for tag, cx in FLANGED:
        out.append({"tag": tag, "dn": 50, "cx": cx, "cz": 0.0, "cy": FL_CY, "top": FL_CY + FL["Hb"], "L": FL["L"], "ro": 0.038, "housing": LARGE, "bone": "valves-flanged", "body": "valve-bodies", "act": "actuators", "threaded": False})
    return out


VALVES = all_valves()
WISP = {"a1": (0.004, -0.006), "a2": (-0.003, 0.007), "a3": (0.005, 0.005), "hero": (-0.004, -0.007), "c1": (0.006, 0.004), "c2": (-0.005, -0.004), "c3": (0.003, 0.008), "c4": (-0.006, 0.005)}


def elevation_50():
    """📐 1:50 side elevation from the right: pallet end grain, three slats with nail heads and grain, the chalk lot number, the valves behind the slats, housing seams and indicator windows above the rim."""
    out = [drawn(p, "elevation") for p in PARTS[50]]
    for k, y in enumerate((0.179, 0.294, 0.409), 1):
        out.append(stroke(f"slat-right-{k}-grain", "crate", "crate", 3.45, 0.4, local("crate", [(0.09 + 0.05 * k, y - 0.012), (0.34, y - 0.006 + 0.004 * k), (0.62, y - 0.014), (0.88 + 0.03 * k, y - 0.004)])))
        for n, x in enumerate((0.0425, 1.1575), 1):
            out.append(shape(f"slat-right-{k}-nail-{n}", "crate", "texture", 3.45, True, 0.2, circ(x, y - PALLET_H, 0.004), "crate"))
    out.append(stroke("chalk-lot-number", "crate", "crate", 3.46, 0.95, local("crate", [(0.44, 0.275), (0.455, 0.31), (0.47, 0.275), (0.485, 0.31), (0.50, 0.275), (0.52, 0.31), (0.52, 0.275), (0.545, 0.275), (0.545, 0.31), (0.565, 0.31)])))
    out.append(stroke("slat-split", "crate", "crate", 3.46, 0.3, local("crate", [(1.2, 0.41), (1.13, 0.405), (1.07, 0.412), (1.02, 0.404)])))
    for row, x0 in (("rear", 0.0), ("mid", 0.5275), ("front", 1.055)):
        out.append(stroke(f"block-{row}-right-grain", "pallet", "pallet", 3.45, 0.3, [(x0 + 0.02, 0.03), (x0 + 0.05, 0.055), (x0 + 0.045, 0.08), (x0 + 0.09, 0.095)]))
    out.append(stroke("bottom-board-right-wear", "pallet", "pallet", 3.45, 0.3, [(0.2, 0.004), (0.36, 0.008), (0.5, 0.003)]))
    for v in VALVES:
        hx, hy, hz, _ = v["housing"]
        b = v["bone"]
        base = v["top"] + YOKE
        out.append(stroke(f"{v['tag']}-housing-seam", b, v["act"], 3.001 - v["cz"] + hz / 2, 0.35, local(b, [(v["cx"] - hx / 2, base + hy * 0.62), (v["cx"] + hx / 2, base + hy * 0.62)]), role="detail"))
        out.append(shape(f"{v['tag']}-indicator", b, "detail", 3.001 - v["cz"] + hz / 2, True, 0.3, rect(v["cx"] - 0.012 - BONE_AT[b][0], base + 0.014 - BONE_AT[b][1], 0.024, 0.03), v["act"]))
    for tag, cx in FLANGED:
        out.append(stroke(f"{tag}-flange-rust", "valves-flanged", "valve-bodies", 3.1, 0.15, local("valves-flanged", [(cx - 0.115, FL_CY + 0.05), (cx - 0.108, FL_CY + 0.02), (cx - 0.114, FL_CY - 0.02), (cx - 0.107, FL_CY - 0.05)])))
    out.append(stroke("stub-hot-jacket-seam", "stub-hot", "stub-hot", 3.0, 0.45, [(0.03, 0.02), (0.27, 0.02)], role="detail"))
    out.append(stroke("stub-mixed-jacket-seam", "stub-mixed", "stub-mixed", 3.1, 0.45, [(0.03, 0.02), (0.27, 0.02)], role="detail"))
    out.append(stroke("stub-cool-jacket-seam", "stub-cool", "stub-cool", 3.05, 0.45, [(0.02, 0.03), (0.02, 0.27)], role="detail"))
    return out


def front_50():
    """🎯 1:50 front elevation from ahead: the front end slats with nail heads and grain, cross board and block ends, the upright pipe offcut, the nearest housings with their cover screws and the levers."""
    out = [drawn(p, "front") for p in PARTS[50]] + bores(50, "front")
    for k, y in enumerate((0.179, 0.294, 0.409), 1):
        out.append(stroke(f"slat-front-{k}-grain", "crate", "crate", 3.25, 0.4, [(-0.3 + 0.04 * k, y + 0.01), (-0.08, y - 0.006), (0.12, y + 0.012 - 0.004 * k), (0.31, y - 0.002)]))
        for n, zz in enumerate((-0.3575, 0.3575), 1):
            out.append(shape(f"slat-front-{k}-nail-{n}", "crate", "texture", 3.25, True, 0.2, circ(zz, y, 0.004), "crate"))
    for name, zc in (("right", -0.35), ("centre", 0.0), ("left", 0.35)):
        out.append(shape(f"block-front-{name}-rings", "pallet", "texture", 3.21, False, 0.3, circ(zc + 0.008, 0.058, 0.022), "pallet"))
        out.append(shape(f"block-front-{name}-pith", "pallet", "texture", 3.21, False, 0.3, circ(zc + 0.008, 0.058, 0.009), "pallet"))
    out.append(stroke("cross-board-front-grain", "pallet", "pallet", 3.21, 0.3, [(-0.33, 0.108), (-0.1, 0.114), (0.14, 0.107), (0.36, 0.113)]))
    for v in VALVES:
        hx, hy, hz, _ = v["housing"]
        base = v["top"] + YOKE
        zz = 2.0006 + v["cx"] + hx / 2
        for n, (dz, dy) in enumerate(((-hz / 2 + 0.012, 0.012), (hz / 2 - 0.012, 0.012), (-hz / 2 + 0.012, hy - 0.012), (hz / 2 - 0.012, hy - 0.012)), 1):
            out.append(shape(f"{v['tag']}-cover-screw-{n}", v["bone"], "texture", zz, True, 0.3, circ(v["cz"] + dz, base + dy, 0.004), v["act"]))
        out.append(stroke(f"{v['tag']}-type-plate", v["bone"], v["act"], zz, 0.4, [(v["cz"] - 0.018, base + hy * 0.42), (v["cz"] + 0.018, base + hy * 0.42), (v["cz"] + 0.018, base + hy * 0.62), (v["cz"] - 0.018, base + hy * 0.62), (v["cz"] - 0.018, base + hy * 0.42)], role="detail"))
    out.append(stroke("stub-cool-jacket-lap", "stub-cool", "stub-cool", 3.07, 0.45, [(0.018, 0.226), (0.018, 0.462)], role="detail"))
    return out


def plan_50():
    """🗺️ 1:50 plan: deck boards under the crate, slat tops, the wood-wool bed, every valve from above with housing cover, lever, cable end and the hemp on its threads, the three pipe offcuts with their bare ends."""
    out = [drawn(p, "plan") for p in PARTS[50]] + bores(50, "plan")
    for p in out:
        if p["id"] == "wood-wool":
            p["hatch"] = "wood-wool"
        if p["id"].endswith("-shell"):
            p["hatch"] = "mineral-wool"
    for v in VALVES:
        hx, hy, hz, _ = v["housing"]
        zz = 2.001 + v["top"] + YOKE + hy
        out.append(stroke(f"{v['tag']}-cover-seam", v["bone"], v["act"], zz, 0.4, [(v["cx"] - hx / 2 + 0.008, v["cz"] - hz / 2 + 0.008), (v["cx"] + hx / 2 - 0.008, v["cz"] - hz / 2 + 0.008), (v["cx"] + hx / 2 - 0.008, v["cz"] + hz / 2 - 0.008), (v["cx"] - hx / 2 + 0.008, v["cz"] + hz / 2 - 0.008), (v["cx"] - hx / 2 + 0.008, v["cz"] - hz / 2 + 0.008)], role="detail"))
        out.append(shape(f"{v['tag']}-lever-pivot", v["bone"], "detail", zz + 0.02, True, 0.6, circ(v["cx"], v["cz"] + 0.02, 0.005), v["act"]))
        if v["threaded"]:
            wx, wz = WISP[v["tag"]]
            for end, sign in (("rear", -1), ("front", 1)):
                xe = v["cx"] + sign * v["L"] / 2
                out.append(stroke(f"{v['tag']}-hemp-{end}-1", v["bone"], v["body"], 2.0005 + v["cy"] + v["ro"], 0.9, [(xe - sign * 0.016, v["cz"] - v["ro"] + 0.006), (xe - sign * 0.01 + wx, v["cz"] + wz), (xe - sign * 0.015, v["cz"] + v["ro"] - 0.008), (xe - sign * 0.004, v["cz"] + v["ro"] + 0.006 + wz)]))
                out.append(stroke(f"{v['tag']}-hemp-{end}-2", v["bone"], v["body"], 2.0005 + v["cy"] + v["ro"], 0.9, [(xe - sign * 0.006, v["cz"] - v["ro"] - 0.004 + wz), (xe - sign * 0.008 - wx, v["cz"] - 0.006), (xe + sign * 0.006, v["cz"] + 0.004 + wx)]))
        else:
            for end, sign in (("rear", -1), ("front", 1)):
                xe = v["cx"] + sign * (v["L"] / 2 - 0.01)
                out.append(stroke(f"{v['tag']}-flange-rust-{end}", v["bone"], v["body"], 2.0 + v["cy"] + 0.083, 0.15, [(xe, -0.07), (xe + 0.004, -0.03), (xe - 0.003, 0.02), (xe + 0.003, 0.066)]))
    out.append(stroke("stub-hot-jacket-seam", "stub-hot", "stub-hot", 2.4, 0.45, [(0.69, 0.06), (0.93, 0.06)], role="detail"))
    out.append(stroke("stub-mixed-jacket-seam", "stub-mixed", "stub-mixed", 2.4, 0.45, [(0.69, -0.05), (0.93, -0.05)], role="detail"))
    for k, zz in enumerate((-0.3275, 0.3275), 1):
        out.append(stroke(f"deck-board-grain-{k}", "pallet", "pallet", 2.15, 0.35, [(0.0, zz), (1.2, zz + 0.004)]))
    for name, x0, z0 in (("rear-right", 0.02, -0.38), ("rear-left", 0.02, 0.335), ("front-right", 1.135, -0.38), ("front-left", 1.135, 0.335)):
        out.append(stroke(f"post-{name}-end-grain", "crate", "crate", 2.45, 0.35, [(x0 + 0.008, z0 + 0.008), (x0 + 0.037, z0 + 0.037)]))
    return out


def elevation_100():
    """📐 1:100 side elevation: two typified slats per side, the chalk number, housing seams."""
    out = [drawn(p, "elevation") for p in PARTS[100]]
    out.append(stroke("chalk-lot-number", "crate", "crate", 3.46, 0.95, local("crate", [(0.44, 0.365), (0.47, 0.415), (0.50, 0.365), (0.53, 0.415), (0.56, 0.365)])))
    for v in VALVES:
        hx, hy, hz, _ = v["housing"]
        out.append(stroke(f"{v['tag']}-housing-seam", v["bone"], v["act"], 3.001 - v["cz"] + hz / 2, 0.35, local(v["bone"], [(v["cx"] - hx / 2, v["top"] + YOKE + hy * 0.62), (v["cx"] + hx / 2, v["top"] + YOKE + hy * 0.62)]), role="detail"))
    return out


def front_100():
    """🎯 1:100 front elevation: end slats, pallet, the housings with their type plates."""
    out = [drawn(p, "front") for p in PARTS[100]] + bores(100, "front")
    for v in VALVES:
        hx, hy, hz, _ = v["housing"]
        base = v["top"] + YOKE
        out.append(shape(f"{v['tag']}-type-plate", v["bone"], "detail", 2.0006 + v["cx"] + hx / 2, True, 0.5, rect(v["cz"] - 0.02, base + hy * 0.4, 0.04, hy * 0.25), v["act"]))
    return out


def plan_100():
    """🗺️ 1:100 plan: the bed hatched, housings with their cover seam, pipe offcuts hatched."""
    out = [drawn(p, "plan") for p in PARTS[100]] + bores(100, "plan")
    for p in out:
        if p["id"] == "wood-wool":
            p["hatch"] = "wood-wool"
        if p["id"].endswith("-shell"):
            p["hatch"] = "mineral-wool"
    for v in VALVES:
        hx, hy, hz, _ = v["housing"]
        out.append(stroke(f"{v['tag']}-cover-seam", v["bone"], v["act"], 2.001 + v["top"] + YOKE + hy, 0.4, [(v["cx"] - hx / 2 + 0.015, v["cz"] - hz / 2 + 0.015), (v["cx"] + hx / 2 - 0.015, v["cz"] - hz / 2 + 0.015), (v["cx"] + hx / 2 - 0.015, v["cz"] + hz / 2 - 0.015)], role="detail"))
    return out


def elevation_200():
    """📐 1:200 side elevation: pallet blocks and deck, the closed crate wall with one stroke for the slat joint, housings above the rim."""
    out = [drawn(p, "elevation") for p in PARTS[200]]
    out.append(stroke("slat-joint", "crate", "crate", 3.45, 0.35, local("crate", [(0.0, 0.294), (1.2, 0.294)]), role="detail"))
    return out


def front_200():
    """🎯 1:200 front elevation: the closed end wall with its slat joint, housings above the rim."""
    out = [drawn(p, "front") for p in PARTS[200]]
    out.append(stroke("slat-joint-front", "crate", "crate", 3.25, 0.35, [(-0.4, 0.294), (0.4, 0.294)], role="detail"))
    return out


def plan_200():
    """🗺️ 1:200 plan: the wall frame, the bed and on it runs, housings and pipe offcuts."""
    return [drawn(p, "plan") for p in PARTS[200]]


def elevation_500():
    """📐 1:500 side elevation: pallet block, crate wall and the actuator masses above the rim."""
    return [drawn(p, "elevation") for p in PARTS[500]]


def front_500():
    """🎯 1:500 front elevation: pallet block, end wall and three actuator masses."""
    return [drawn(p, "front") for p in PARTS[500]]


def plan_500():
    """🗺️ 1:500 plan: the wall frame around the bed with the three rows of valves."""
    return [drawn(p, "plan") for p in PARTS[500]]


VIEWS = {50: (elevation_50, front_50, plan_50), 100: (elevation_100, front_100, plan_100), 200: (elevation_200, front_200, plan_200), 500: (elevation_500, front_500, plan_500)}
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES = [
    {"id": "wood-wool", "title": t("Wood wool", "Holzwolle"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.9, "penMm": 0.1},
    {"id": "mineral-wool", "title": t("Mineral-wool pipe shell", "Mineralwoll-Rohrschale"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.7, "penMm": 0.1},
]

from author_texts import DECISIONS, VOLUME_DECISIONS, MATERIALS, REFERENCES, REGION_TEXT, POSE_TEXT, CLIP_TEXT, THERMAL_ASSUMPTIONS, structure_assumptions, summary_text, notes_text, BONE_TEXT, ANCHOR_TEXT, OPERATING_LEVELS  # noqa: E402


def box_volume(p):
    """📦 Volume of a box part."""
    return (p["x"][1] - p["x"][0]) * (p["y"][1] - p["y"][0]) * (p["z"][1] - p["z"][0])


def timber(ids, density):
    """⚖️ Mass and centre (x, y) of the box parts of 1:50 with these id prefixes."""
    ps = [p for p in PARTS[50] if p["shape"] == "box" and p["id"].startswith(ids)]
    m = sum(box_volume(p) * density for p in ps)
    cx = sum(box_volume(p) * density * (p["x"][0] + p["x"][1]) / 2 for p in ps) / m
    cy = sum(box_volume(p) * density * (p["y"][0] + p["y"][1]) / 2 for p in ps) / m
    return m, cx, cy


PALLET_KG, PALLET_CX, PALLET_CY = timber(("bottom-board", "block", "cross-board", "deck-board"), RHO_PALLET)
CRATE_TIMBER_KG, _, CRATE_CY = timber(("crate-floor", "post", "slat"), RHO_CRATE)
WOOL_KG, _, _ = timber(("wood-wool",), RHO_WOOL)
CRATE_KG = round(CRATE_TIMBER_KG + WOOL_KG, 2)
PALLET_KG = round(PALLET_KG, 2)


def valve_mass(v):
    """⚖️ Mass of one valve with its actuator and the height of its centre of mass."""
    body = SPEC[v["dn"]]["kg"] if v["threaded"] else FL["kg"]
    act = v["housing"][3]
    return body + act, (body * v["cy"] + act * (v["top"] + YOKE + v["housing"][1] / 2)) / (body + act)


THREADED_KG = round(sum(valve_mass(v)[0] for v in VALVES if v["bone"] == "valves-threaded"), 2)
THREADED_CX = sum(valve_mass(v)[0] * v["cx"] for v in VALVES if v["bone"] == "valves-threaded") / THREADED_KG
THREADED_CY = sum(valve_mass(v)[0] * valve_mass(v)[1] for v in VALVES if v["bone"] == "valves-threaded") / THREADED_KG
FLANGED_KG = round(sum(valve_mass(v)[0] for v in VALVES if v["bone"] == "valves-flanged"), 2)
FLANGED_CY = valve_mass(VALVES[-1])[1]
STEM_KG = 0.12
HERO_KG = round(valve_mass(VALVES[7])[0] - STEM_KG, 2)
HERO_COM_Y = valve_mass(VALVES[7])[1]
STUB_KG = round(math.pi * (PIPE_R**2 - PIPE_BORE**2) * STUB_L * RHO_STEEL + math.pi * (INS_R**2 - PIPE_R**2) * INS_L * RHO_INS, 2)
MASS = round(PALLET_KG + CRATE_KG + THREADED_KG + FLANGED_KG + HERO_KG + STEM_KG + 3 * STUB_KG, 2)
WATER_VALVE_N = round(0.18 * 0.985 * G, 2)
WATER_STUB_N = round(math.pi * PIPE_BORE**2 * STUB_L * 985 * G, 2)

DECK_SECTION = {"areaM2": 0.01397, "secondMomentM4": 5.634567e-07, "extremeFibreM": 0.011, "material": "pallet-timber", "title": t("Five deck boards 22 mm across the cross boards", "Fünf Deckbretter 22 mm über den Querbrettern")}
FLOOR_SECTION = {"areaM2": 0.0152, "secondMomentM4": 5.066667e-07, "extremeFibreM": 0.01, "material": "crate-timber", "title": t("Crate floor boards 20 mm, 760 mm wide", "Kistenbodenbretter 20 mm, 760 mm breit")}
PIPE_SECTION = {"areaM2": 0.0004, "secondMomentM4": 7.71e-08, "extremeFibreM": 0.0212, "material": "pipe-steel", "title": t("Steel tube 42.4 x 3.25 mm", "Stahlrohr 42,4 x 3,25 mm")}


def mass(kg, cx, cy, source="authored-estimate", reference="valve-data"):
    """⚖️ A point mass of a bone."""
    return {"kg": kg, "comX": r6(cx), "comY": r6(cy), "distribution": "point", "source": source, "reference": reference}


def bone(id_, parent, length, joint, **kw):
    """🦴 One bone at its rest origin, stated relative to its parent."""
    px, py, pz = BONE_AT[parent] if parent else (0.0, 0.0, 0.0)
    x, y, z = BONE_AT[id_]
    b = {"id": id_, "parent": parent, "title": BONE_TEXT[id_], "x": r6(x - px), "y": r6(y - py), "angleDeg": 0, "lengthM": length, "joint": joint}
    if abs(z - pz) > 1e-9:
        b["z"] = r6(z - pz)
    b.update(kw)
    return b


SHIFT = {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.5, "swayMinM": -0.1, "swayMaxM": 0.4}
RAISE = {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.2}
BONES = [
    bone("yard", None, 0, {"type": "fixed"}),
    bone("pallet", "yard", 1.2, {"type": "fixed"}, mass=mass(PALLET_KG, PALLET_CX, PALLET_CY, "literature", "en-13698-1"), section=DECK_SECTION),
    bone("crate", "pallet", 1.2, {"type": "fixed"}, mass=mass(CRATE_KG, 0.6, 0.12, "authored-estimate", "en-338"), section=FLOOR_SECTION),
    bone("valves-threaded", "crate", 0, {"type": "fixed"}, mass=mass(THREADED_KG, THREADED_CX, THREADED_CY - PALLET_H)),
    bone("valves-flanged", "crate", 0, {"type": "fixed"}, mass=mass(FLANGED_KG, 0.31, FLANGED_CY - PALLET_H)),
    bone("hero-shift", "crate", 0, SHIFT),
    bone("hero", "hero-shift", 0, RAISE, mass=mass(HERO_KG, 0.0, HERO_COM_Y - WOOL_TOP)),
    bone("hero-stem", "hero", 0.02, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": STROKE}, mass=mass(STEM_KG, 0.0, 0.02)),
]
for name in STUBS:
    axis = STUBS[name][0]
    BONES.append(bone(f"stub-{name}-shift", "crate", 0, SHIFT))
    BONES.append(bone(f"stub-{name}", f"stub-{name}-shift", STUB_L if axis == "x" else 0, RAISE, mass=mass(STUB_KG, STUB_L / 2 if axis == "x" else 0.0, 0.0 if axis == "x" else STUB_L / 2, "literature", "en-10255"), **({"section": PIPE_SECTION} if axis == "x" else {})))


def anchor(id_, bone_, x, y, z, kind, **kw):
    """📍 One anchor in the frame of its bone."""
    a = {"id": id_, "bone": bone_, "x": r6(x), "y": r6(y), "z": r6(z), "kind": kind, "title": ANCHOR_TEXT[id_]}
    a.update(kw)
    return a


GROUND = {"support": "contact", "normalDeg": 90, "frictionCoefficient": 0.5, "footprintLengthM": 0.145, "footprintWidthM": 0.8}
PIN = {"support": "pin", "normalDeg": 90, "footprintLengthM": 0.04, "footprintWidthM": 0.04}
HERO_LOCAL_CY = HERO_CY - WOOL_TOP
ANCHORS = [
    anchor("pallet-ground-rear", "pallet", 0.0725, 0, 0, "contact", **GROUND),
    anchor("pallet-ground-mid", "pallet", 0.6, 0, 0, "contact", **GROUND),
    anchor("pallet-ground-front", "pallet", 1.1275, 0, 0, "contact", **GROUND),
    anchor("hand-rear", "hero", -0.045, HERO_LOCAL_CY - 0.033, 0, "support", **PIN),
    anchor("hand-front", "hero", 0.045, HERO_LOCAL_CY - 0.033, 0, "support", **PIN),
    anchor("union-hot", "hero", -0.06, HERO_LOCAL_CY, 0, "support", **PIN),
    anchor("union-mixed", "hero", 0.06, HERO_LOCAL_CY, 0, "support", **PIN),
    anchor("clamp-hot", "stub-hot", 0.03, 0, 0, "support", **PIN),
    anchor("clamp-mixed", "stub-mixed", 0.27, 0, 0, "support", **PIN),
    anchor("clamp-cool", "stub-cool", 0, 0.03, 0, "support", **PIN),
    anchor("water-valve", "hero", 0, HERO_LOCAL_CY, 0, "load"),
    anchor("water-hot", "stub-hot", 0.15, 0, 0, "load"),
    anchor("water-mixed", "stub-mixed", 0.15, 0, 0, "load"),
    anchor("water-cool", "stub-cool", 0, 0.15, 0, "load"),
]

HOT_C, COOL_C = 70, 40
ROWS_HOT = [{"v": 0.5, "supplyTempC": HOT_C, "returnTempC": COOL_C}, {"v": 1, "supplyTempC": HOT_C, "returnTempC": COOL_C}]
ROWS_MIXED = [{"v": 0.5, "supplyTempC": COOL_C, "returnTempC": COOL_C}, {"v": 1, "supplyTempC": HOT_C, "returnTempC": COOL_C}]
AREA = json.loads((HERE / "areas.json").read_text(encoding="utf-8")) if (HERE / "areas.json").exists() else {}


def area(region, first):
    """📐 The outer area of a region: the value measured on the 1:50 solids once it is known, a first estimate before."""
    return AREA.get(region, first)


def layer(id_, en, de, kind, material, thickness, conductivity, capacity, reference):
    """🧅 One thermal layer."""
    return {"id": id_, "title": t(en, de), "kind": kind, "material": material, "thicknessM": thickness, "resistanceM2KW": r6(thickness / conductivity), "heatCapacityJM2K": capacity, "source": "literature", "reference": reference}


def region(id_, model, material, first_area, length, geometry, capacity, reference, layers=(), **kw):
    """🌡️ One thermal region."""
    r = {"id": id_, "title": REGION_TEXT[id_], "kind": "surface", "model": model, "material": material, "areaM2": area(id_, first_area), "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.3, "layers": list(layers), "heatCapacityJM2K": capacity, "source": "authored-estimate", "reference": reference}
    r.update(kw)
    return r


def stub_region(name, rows, position):
    """🧣 The region of one insulated pipe offcut: water, 3.25 mm of steel, 30 mm of mineral wool under an aluminium-foil face."""
    return region(f"stub-{name}", "hydronic", "mineral-wool-shell", 0.1, 0.1024, "cylinder", 2500, "en-iso-12241", layers=[
        layer("pipe-wall", "Steel tube wall 3.25 mm", "Stahlrohrwand 3,25 mm", "metal", "pipe-steel", 0.00325, 50, 11480, "en-10255"),
        layer("wool", "Mineral-wool shell 30 mm, foil-faced", "Mineralwollschale 30 mm, alukaschiert", "insulation", "mineral-wool-shell", 0.03, 0.04, 2270, "en-iso-12241"),
    ], hydronic={"key": "mixing", "rows": rows, "flowPosition": position, "filmM2KW": 0.0005}, areaM2=0.103)


BODY_LAYER = layer("body-wall", "Bronze body wall 5 mm", "Rotgussgehäusewand 5 mm", "metal", "valve-bronze", 0.005, 60, 16500, "en-1982")
REGIONS = [
    region("pallet", "passive", "pallet-timber", 4.3, 0.144, "horizontal-plate-up", 17000, "en-iso-10456"),
    region("crate", "passive", "crate-timber", 3.4, 0.3, "vertical-plate", 14000, "en-iso-10456"),
    region("bedding", "passive", "wood-wool", 0.9, 0.76, "horizontal-plate-up", 4000, "en-iso-10456"),
    region("valve-bodies", "passive", "grey-cast-iron", 0.9, 0.1, "cylinder", 18000, "en-1561", ratedPowerW=0, ratedPowerBasis="passive"),
    region("actuators", "passive", "actuator-abs", 0.55, 0.1, "vertical-plate", 4500, "valve-data"),
    region("hero-body", "hydronic", "valve-bronze", 0.06, 0.066, "cylinder", 16500, "valve-data", layers=[BODY_LAYER], hydronic={"key": "mixing", "rows": ROWS_MIXED, "flowPosition": 0, "filmM2KW": 0.001}),
    region("hero-actuator", "operating", "actuator-abs", 0.05, 0.095, "vertical-plate", 4500, "valve-data", operating={"key": "mixing", "heatW": 2.5}, ratedPowerW=2.5, ratedPowerBasis="electrical-input"),
    stub_region("hot", ROWS_HOT, 0),
    stub_region("mixed", ROWS_MIXED, 0),
    stub_region("cool", ROWS_HOT, 1),
]
REGION_IDS = [r["id"] for r in REGIONS]


def bind(level, stored=True):
    """🌬️ The thermal binding of one pose."""
    regions = {rid: {"exposedFraction": 1, "sunlitFraction": 0} for rid in REGION_IDS}
    regions["pallet"] = {"exposedFraction": 0.85, "sunlitFraction": 0, "contact": {"fraction": 0.15, "tempC": 10}}
    regions["bedding"] = {"exposedFraction": 0.7, "sunlitFraction": 0}
    if stored:
        regions["hero-body"] = {"exposedFraction": 0.85, "sunlitFraction": 0}
    return {"operating": {"mixing": level}, "regions": regions, "emitters": {}}


GROUND_CONTACTS = ["pallet-ground-rear", "pallet-ground-mid", "pallet-ground-front"]
HANDS = ["hand-rear", "hand-front"]
LOOP = ["union-hot", "union-mixed", "clamp-hot", "clamp-mixed", "clamp-cool"]
HERO_DX, HERO_DY = r6(LOOP_X - HERO[2]), r6(LOOP_Y - HERO_CY)


def loop_bones(stem):
    """🔁 The bone offsets that build the mixing loop beside the crate: the valve at 1.20 m, the hot offcut behind it, the mixed one ahead, the cool one below."""
    half = SPEC[32]["L"] / 2
    out = {"hero-shift": {"dx": HERO_DX}, "hero": {"dy": HERO_DY}}
    if stem:
        out["hero-stem"] = {"dy": stem}
    targets = {"hot": (LOOP_X - half - STUB_L, LOOP_Y), "mixed": (LOOP_X + half, LOOP_Y), "cool": (LOOP_X, LOOP_Y - SPEC[32]["H1"] - STUB_L)}
    for name, (tx, ty) in targets.items():
        _, sx, sy, sz = STUBS[name]
        out[f"stub-{name}-shift"] = {"dx": r6(tx - sx), "dz": r6(HERO[3] - sz)}
        out[f"stub-{name}"] = {"dy": r6(ty - sy)}
    return out


def water_loads():
    """💧 The water filling of valve and offcuts when the loop is in service."""
    out = [{"id": "water-valve", "kind": "carried", "title": t(f"Water in the valve body, 0.18 l, {WATER_VALVE_N} N", f"Wasser im Ventilgehäuse, 0,18 l, {dez(WATER_VALVE_N)} N"), "anchor": "water-valve", "fxN": 0, "fyN": -WATER_VALVE_N, "source": "authored-estimate", "reference": "valve-data"}]
    for name, en, de in (("hot", "hot", "heißen"), ("mixed", "mixed", "gemischten"), ("cool", "cool", "kühlen")):
        out.append({"id": f"water-{name}", "kind": "carried", "title": t(f"Water in the {en} offcut, 0.30 l, {WATER_STUB_N} N", f"Wasser im {de} Rohrstück, 0,30 l, {dez(WATER_STUB_N)} N"), "anchor": f"water-{name}", "fxN": 0, "fyN": -WATER_STUB_N, "source": "literature", "reference": "en-10255"})
    return out


def pose(id_, bones, contacts, thermal, loads):
    """🧍 One named pose."""
    title, description = POSE_TEXT[id_]
    return {"id": id_, "title": title, "description": description, "bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": loads}


POSES = [
    pose("stored", {}, GROUND_CONTACTS, bind(0), []),
    pose("lifted", {"hero": {"dy": LIFT_DY}}, GROUND_CONTACTS + HANDS, bind(0, False), []),
    pose("reinstalled", loop_bones(STROKE / 2), GROUND_CONTACTS + LOOP, bind(0.75, False), water_loads()),
    pose("reinstalled-closed", loop_bones(0), GROUND_CONTACTS + LOOP, bind(0.5, False), water_loads()),
    pose("reinstalled-open", loop_bones(STROKE), GROUND_CONTACTS + LOOP, bind(1, False), water_loads()),
]

CLIPS = [
    {"id": "lift", **CLIP_TEXT["lift"], "durationS": 5, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 4, "pose": "lifted", "ease": "smooth"}, {"t": 5, "pose": "lifted", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 5} for a in GROUND_CONTACTS] + [{"anchor": a, "fromS": 0.8, "toS": 5} for a in HANDS],
     "phases": [{"id": "grip", "fromS": 0, "toS": 1, "title": t("Two hands take the run", "Zwei Hände fassen den Durchgang")}, {"id": "raise", "fromS": 1, "toS": 4, "title": t("Raise out of the wool", "Aus der Holzwolle heben")}, {"id": "hold", "fromS": 4, "toS": 5, "title": t("Hold", "Halten")}],
     "events": [{"t": 0.8, "kind": "contact-on", "title": t("Hands take the valve", "Hände fassen das Ventil"), "target": "hand-rear"}, {"t": 1, "kind": "motion", "title": t("Valve leaves the wool", "Ventil verlässt die Holzwolle")}], "tracks": []},
    {"id": "stem-stroke", **CLIP_TEXT["stem-stroke"], "durationS": 12, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "reinstalled-closed", "ease": "linear"}, {"t": 1, "pose": "reinstalled-closed", "ease": "linear"}, {"t": 11, "pose": "reinstalled-open", "ease": "linear"}, {"t": 12, "pose": "reinstalled-open", "ease": "linear"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 12} for a in GROUND_CONTACTS + LOOP],
     "phases": [{"id": "bypass", "fromS": 0, "toS": 1, "title": t("Port A shut: return water only", "Tor A zu: nur Rücklaufwasser")}, {"id": "stroke", "fromS": 1, "toS": 11, "title": t("Stem rises 15 mm", "Spindel hebt 15 mm")}, {"id": "through", "fromS": 11, "toS": 12, "title": t("Port A open: flow water only", "Tor A offen: nur Vorlaufwasser")}],
     "events": [{"t": 1, "kind": "operating", "title": t("Actuator starts", "Antrieb läuft an"), "target": "mixing"}, {"t": 11, "kind": "operating", "title": t("End of stroke", "Hubende"), "target": "mixing"}],
     "tracks": [{"target": "operating:mixing", "ease": "linear", "keys": [{"t": 0, "v": 0.5}, {"t": 1, "v": 0.5}, {"t": 11, "v": 1}, {"t": 12, "v": 1}]}]},
]

THERMAL = {
    "environment": {"airTempC": 12, "meanRadiantTempC": 11, "skyTempC": 2, "groundTempC": 10, "relativeHumidity": 0.7, "windMS": 0.3, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
    "passengers": [],
    "operating": [{"id": "mixing", "title": t("Mixing loop", "Mischkreis"), "levels": OPERATING_LEVELS}],
    "regions": REGIONS,
    "emitters": [],
    "assumptions": THERMAL_ASSUMPTIONS,
}

STRUCTURE = {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": structure_assumptions(PALLET_KG, CRATE_KG, THREADED_KG, FLANGED_KG, round(HERO_KG + STEM_KG, 2), STUB_KG, MASS), "clinical": False}

NEW_TAGS = {"mixing-valve": t("Mixing valve", "Mischventil"), "actuator": t("Actuator", "Stellantrieb"), "wood-wool": t("Wood wool", "Holzwolle")}
TAG_IDS = ["component", "reclaimed", "used", "hvac", "heating", "controls", "plumbing", "valve", "mixing-valve", "actuator", "hydronic", "bypass", "flange", "bronze", "cast-iron", "crate", "pallet", "softwood", "wood-wool", "mineral-wool", "stored"]


def representation(scale):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[scale]
    elevation, front, plan = VIEWS[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": HATCHES if scale in (50, 100) else [], "geometry": {"elevation": elevation(), "front": front(), "plan": plan()}, "decisions": DECISIONS[scale]}


def volume(scale):
    """🧊 The authored volume of one scale."""
    return {"status": "authored", "denominator": scale, "body": [body_solid(p) for p in PARTS[scale]], "thermal": thermal_solids(scale), "structure": structure_solids(scale), "decisions": VOLUME_DECISIONS[scale]}


HEIGHT = r6(FL_CY + FL["Hb"] + YOKE + LARGE[1] + 0.012)
ASSET = {
    "id": SLUG,
    "category": "components",
    "title": t("Used Motorised Valves in a Crate", "Gebrauchte Motorregelventile in der Kiste"),
    "summary": summary_text(MASS),
    "tags": [{"id": i, "title": TAGS.get(i) or NEW_TAGS[i]} for i in TAG_IDS],
    "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES, "notes": notes_text(MASS)}),
    "dimensions": {"heightM": HEIGHT, "widthM": 1.2, "depthM": 0.8, "massKg": MASS},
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
    print(f"[DEBUG] wrote {SLUG}: mass {MASS} kg (pallet {PALLET_KG}, crate {CRATE_KG}, threaded {THREADED_KG}, flanged {FLANGED_KG}, hero {HERO_KG}+{STEM_KG}, stub {STUB_KG}), height {HEIGHT}")
    print(f"[DEBUG] solids {[(s, len(PARTS[s])) for s in PARTS]}")
