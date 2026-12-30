"""🧯 Authoritative generator of the staffage asset `used-refrigerant-cylinders`.

Six used refrigerant recovery cylinders (three of 27.2 l, three of 12.5 l) with welded valve guards, twin valves, grey bodies
and yellow shoulders, chained in a galvanised steel cylinder pallet; a recovery scale and two charging hoses belong to the lot.
Stored chained with the two lowered fork arms of the forklift between the runners, lifted with the pallet on these forks, one cylinder carried by its guard, the same cylinder on the scale with both
hoses run to a recovery machine. Every hand-chosen number is stated here; running the script rewrites `🔣️.json` next to it.

@see ../../brief.md
@see ../../../../../🌙️11/☀️22/USED-HVAC-COMPONENTS-STAFFAGE-COLLECTION/brief.md
"""

import importlib.util
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
SLUG = "used-refrigerant-cylinders"
TAGS = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
_spec = importlib.util.spec_from_file_location("texts", HERE / "author-used-refrigerant-cylinders-texts.py")
TX = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(TX)
t, dez = TX.t, TX.dez

G = 9.81
WALL = 0.003
RUNNER_WALL_100 = 0.0075
PAL_X, PAL_HZ, PAL_H = 0.68, 0.50, 0.84
DECK_Y0, DECK_Y1 = 0.10, 0.14
TUBE = 0.04
RAIL_MID, RAIL_TOP = 0.44, 0.80
CHAIN_X, CHAIN_Y, CHAIN_R = 0.66, 0.42, 0.008
ROW_Z = (-0.31, 0.0, 0.31)
X27, X12 = 0.239, 0.509
SCALE_X0, SCALE_Z, SCALE_A, SCALE_H = 0.82, -0.31, 0.24, 0.045
HOSE_X, HOSE_GAP, HOSE_LEG, HOSE_TOP, HOSE_R, HOSE_W = -0.015, 0.07, 0.40, 0.846, 0.006, 0.03
LIFT_DY = 0.30
CARRY = (0.21, 0.40)
ON_SCALE = (round(SCALE_X0 + SCALE_A / 2 - X12, 6), round(SCALE_H - DECK_Y1, 6))
SAG_DEG = 42.0
PORT_M_Y = 0.27
PORT_VX, PORT_VY = round(SCALE_X0 + SCALE_A / 2 + 0.055, 6), round(SCALE_H + (0.420 + 0.470) / 2, 6)
LOW_Y = PORT_VY - HOSE_LEG * math.sin(math.radians(SAG_DEG))
CLIMB_DEG = round(math.degrees(math.asin((PORT_M_Y - LOW_Y) / HOSE_LEG)), 2)
HOSE_END_X = round(PORT_VX + HOSE_LEG * math.cos(math.radians(SAG_DEG)) + HOSE_GAP + HOSE_LEG * math.cos(math.radians(CLIMB_DEG)), 3)
SPAN = round(HOSE_END_X - PORT_VX, 3)
MX0, M_L, M_W, M_H, M_FOOT = round(HOSE_END_X + 0.016, 3), 0.42, 0.24, 0.33, 0.02
M_GRIP = (0.372, 0.396)
MACHINE_KG, MACHINE_W = 13.0, 370
FILL_KG = 10.0
FORK_X0, FORK_T, FORK_TIP, FORK_H, FORK_W, FORK_Z = -0.12, 0.04, 0.72, 0.462, 0.10, 0.18
FORK_TOUCH = round(DECK_Y0 - FORK_T, 6)

SIZES = {
    "27": {"R": 0.149, "H": 0.613, "foot_r": 0.125, "foot_h": 0.045, "y_bot": 0.012, "y_k": 0.075, "y_s": 0.425, "y_a": 0.500, "neck_r": 0.025, "boss": (0.490, 0.520), "valve_top": 0.570, "wheel_top": 0.585, "g_r": 0.095, "g_y0": 0.476, "band_top": 0.515, "cheek_top": 0.600, "kg": 15.7, "litres": 27.2},
    "12": {"R": 0.114, "H": 0.516, "foot_r": 0.100, "foot_h": 0.040, "y_bot": 0.012, "y_k": 0.060, "y_s": 0.345, "y_a": 0.405, "neck_r": 0.025, "boss": (0.395, 0.420), "valve_top": 0.470, "wheel_top": 0.485, "g_r": 0.085, "g_y0": 0.378, "band_top": 0.410, "cheek_top": 0.503, "kg": 8.0, "litres": 12.5},
}
CYLINDERS = [
    ("cylinder-27-right", "27", X27, ROW_Z[0], "stored"), ("cylinder-27-mid", "27", X27, ROW_Z[1], "stored"), ("cylinder-27-left", "27", X27, ROW_Z[2], "stored"),
    ("cylinder-12-service", "12", X12, ROW_Z[0], "service"), ("cylinder-12-mid", "12", X12, ROW_Z[1], "stored"), ("cylinder-12-left", "12", X12, ROW_Z[2], "stored"),
]
SERVICE = "cylinder-12-service"
S12 = SIZES["12"]
PORT_Y = (S12["boss"][1] + S12["valve_top"]) / 2
PORT_X1 = 0.055


def r6(x):
    """🎯 Round to micrometres."""
    return round(x, 6)


BONE_AT = {"yard": (0, 0, 0), "lift": (0, 0, 0), "pallet": (0, 0, 0), "scale": (SCALE_X0, 0, SCALE_Z), "machine": (MX0, 0, ROW_Z[0]), "forks": (FORK_X0, 0, 0), "service-run": (X12 - S12["R"], DECK_Y1, ROW_Z[0]), "service-rise": (X12 - S12["R"], DECK_Y1, ROW_Z[0])}
for _b, _s, _cx, _cz, _ in CYLINDERS:
    BONE_AT[_b] = (r6(_cx - SIZES[_s]["R"]), DECK_Y1, _cz)


def box(id_, bone, material, tone, region, x, y, z, part="member", **kw):
    """📦 A box in world rest coordinates."""
    return {"id": id_, "shape": "box", "bone": bone, "material": material, "tone": tone, "region": region, "x": x, "y": y, "z": z, "part": part, **kw}


def rev(id_, bone, material, tone, region, cx, cz, prof, part="member", loop=False, outline=None, **kw):
    """🏺 A turned part about a vertical axis: `prof` is (height, radius); a loop is a wall, anything else is closed through the axis."""
    line = outline or prof
    rmax = max(r for _, r in line)
    return {"id": id_, "shape": "rev", "bone": bone, "material": material, "tone": tone, "region": region, "cx": cx, "cz": cz, "prof": prof, "loop": loop, "outline": line, "x": (cx - rmax, cx + rmax), "y": (min(y for y, _ in line), max(y for y, _ in line)), "z": (cz - rmax, cz + rmax), "rmax": rmax, "part": part, **kw}


def rodx(id_, bone, material, tone, region, x, cy, cz, radius, part="joint", **kw):
    """🥫 A rod along x."""
    return {"id": id_, "shape": "rodx", "bone": bone, "material": material, "tone": tone, "region": region, "x": x, "y": (cy - radius, cy + radius), "z": (cz - radius, cz + radius), "c": (cy, cz), "radius": radius, "part": part, **kw}


def rodz(id_, bone, material, tone, region, z, cx, cy, radius, part="joint", **kw):
    """🪈 A rod along z."""
    return {"id": id_, "shape": "rodz", "bone": bone, "material": material, "tone": tone, "region": region, "x": (cx - radius, cx + radius), "y": (cy - radius, cy + radius), "z": z, "c": (cx, cy), "radius": radius, "part": part, **kw}


def cheek(id_, bone, material, tone, region, cx, cz, r0, r1, a0, a1, y, steps, part="joint", **kw):
    """🛡️ A rolled plate: an annular sector in plan between two angles (degrees from ahead towards the left), pushed up."""
    angles = [math.radians(a0 + (a1 - a0) * k / steps) for k in range(steps + 1)]
    ring = [(cx + r1 * math.cos(a), cz + r1 * math.sin(a)) for a in angles] + [(cx + r0 * math.cos(a), cz + r0 * math.sin(a)) for a in reversed(angles)]
    xs, zs = [p[0] for p in ring], [p[1] for p in ring]
    return {"id": id_, "shape": "cheek", "bone": bone, "material": material, "tone": tone, "region": region, "ring": ring, "x": (min(xs), max(xs)), "y": y, "z": (min(zs), max(zs)), "part": part, **kw}


def arm(id_, bone, material, tone, region, line, z, part="member", **kw):
    """🍴 A bent bar: its side profile in world x and y, pushed across."""
    xs, ys = [a for a, _ in line], [b for _, b in line]
    return {"id": id_, "shape": "arm", "bone": bone, "material": material, "tone": tone, "region": region, "line": line, "x": (min(xs), max(xs)), "y": (min(ys), max(ys)), "z": z, "part": part, **kw}


def tube(id_, bone, material, tone, region, x, y, z, wall, part="member", **kw):
    """🧱 A rectangular hollow section along x with open ends and the wall of its scale."""
    return {"id": id_, "shape": "tube", "bone": bone, "material": material, "tone": tone, "region": region, "x": x, "y": y, "z": z, "wall": wall, "part": part, **kw}


def frame(id_, bone, material, tone, region, x, y, z, rim, part="member", **kw):
    """🖼️ A flat frame: a rectangle in plan with a rectangular opening, pushed up."""
    return {"id": id_, "shape": "frame", "bone": bone, "material": material, "tone": tone, "region": region, "x": x, "y": y, "z": z, "rim": rim, "part": part, **kw}


def hose(id_, bone, u, w, radius, part="member", **kw):
    """🪢 A hose piece along its own bone, `w` beside it."""
    return {"id": id_, "shape": "hose", "bone": bone, "material": "hose-rubber", "tone": 0.3, "region": "hoses", "u": u, "w": w, "radius": radius, "part": part, **kw}


def hose_block(id_, bone, u, v, w, **kw):
    """🧶 Both hoses over the rail as one block on the hose bone."""
    return {"id": id_, "shape": "hoseblock", "bone": bone, "material": "hose-rubber", "tone": 0.3, "region": "hoses", "u": u, "v": v, "w": w, "part": "member", **kw}


def head_top(s, facets, inset=0.0):
    """🎩 The upper head from the shoulder tangent to the neck: (height, radius), an ellipse cut at the neck radius."""
    rr, hh = s["R"] - inset, s["y_a"] - s["y_s"] - inset
    end = math.acos(s["neck_r"] / rr)
    return [(r6(s["y_s"] + hh * math.sin(end * k / facets)), r6(rr * math.cos(end * k / facets))) for k in range(facets + 1)]


def head_bottom(s, facets, inset=0.0, y_bot=None):
    """🥣 The lower head from the axis to the knuckle: (height, radius)."""
    yb = s["y_bot"] if y_bot is None else y_bot
    rr, hh = s["R"] - inset, s["y_k"] - yb - inset
    return [(r6(s["y_k"] - hh * math.cos(math.pi / 2 * k / facets)), r6(rr * math.sin(math.pi / 2 * k / facets))) for k in range(facets + 1)]


def loop_of(outer, inner):
    """➰ A closed wall profile from its outer and its inner line."""
    return outer + list(reversed(inner)) + [outer[0]]


def ring_wall(y0, y1, r0, r1):
    """⭕ The closed profile of a plain rolled ring."""
    return [(y0, r0), (y1, r0), (y1, r1), (y0, r1), (y0, r0)]


def torus(yc, rc, rt, sides=8):
    """🍩 The closed profile of a rolled rod hoop."""
    pts = [(r6(yc + rt * math.sin(2 * math.pi * k / sides)), r6(rc + rt * math.cos(2 * math.pi * k / sides))) for k in range(sides)]
    return pts + [pts[0]]


def mats(kind):
    """🎨 Regions of a stored or the service cylinder."""
    return ("shells", "shoulders", "shoulders") if kind == "stored" else ("service-shell", "service-shoulder", "service-shoulder")


def cylinder_50(bone, size, cx, cz, kind):
    """🧯 1:50, feature 7.5 mm: foot ring, lower shell, yellow shoulder, neck boss, two valves with handwheels and capped ports, guard band, two cheeks and the rolled hoop."""
    s, (shell, shoulder, valves) = SIZES[size], mats(kind)
    y0 = DECK_Y1
    up = lambda pts: [(r6(y + y0), r) for y, r in pts]
    out = [rev(f"{bone}-foot-ring", bone, "grey-enamel", 0.4, shell, cx, cz, up(ring_wall(0.0, s["foot_h"], s["foot_r"] - WALL, s["foot_r"])), "joint", loop=True, outline=up([(0.0, s["foot_r"]), (s["foot_h"], s["foot_r"])]), noplan=True)]
    lower_out = head_bottom(s, 6) + [(s["y_s"], s["R"])]
    lower_in = [(r6(s["y_bot"] + WALL), 0.0)] + head_bottom(s, 6, WALL)[1:] + [(s["y_s"], r6(s["R"] - WALL))]
    out.append(rev(f"{bone}-shell", bone, "grey-enamel", 0.5, shell, cx, cz, up(loop_of(lower_out, lower_in)), loop=True, outline=up(lower_out)))
    top_out, top_in = head_top(s, 6), head_top(s, 6, WALL)
    out.append(rev(f"{bone}-shoulder", bone, "yellow-enamel", 0.85, shoulder, cx, cz, up(loop_of(top_out, top_in)), loop=True, outline=up(top_out)))
    out.append(rev(f"{bone}-boss", bone, "brass", 0.6, valves, cx, cz, up([(s["boss"][0], 0.028), (s["boss"][1], 0.028)]), "joint"))
    for name, side, tone in (("liquid", -1, 0.45), ("vapour", 1, 0.3)):
        zc = cz + side * HOSE_W
        out.append(box(f"{bone}-valve-{name}", bone, "brass", 0.6, valves, (cx - 0.013, cx + 0.013), (y0 + s["boss"][1], y0 + s["valve_top"]), (zc - 0.013, zc + 0.013), "none"))
        out.append(rev(f"{bone}-wheel-{name}", bone, "handwheel-plastic", tone, valves, cx, zc, up([(s["valve_top"], 0.022), (s["wheel_top"], 0.022)]), "none"))
        out.append(rodx(f"{bone}-port-{name}", bone, "brass", 0.65, valves, (cx + 0.013, cx + PORT_X1), y0 + (s["boss"][1] + s["valve_top"]) / 2, zc, 0.008, "none"))
    out.append(rev(f"{bone}-guard-band", bone, "yellow-enamel", 0.8, shoulder, cx, cz, up(ring_wall(s["g_y0"], s["band_top"], s["g_r"] - WALL, s["g_r"])), "joint", loop=True, outline=up([(s["g_y0"], s["g_r"]), (s["band_top"], s["g_r"])]), noplan=True))
    for name, a0, a1 in (("left", 40, 140), ("right", 220, 320)):
        out.append(cheek(f"{bone}-guard-cheek-{name}", bone, "yellow-enamel", 0.8, shoulder, cx, cz, s["g_r"] - WALL, s["g_r"], a0, a1, (y0 + s["band_top"], y0 + s["cheek_top"]), 8, side=name))
    out.append(rev(f"{bone}-guard-hoop", bone, "yellow-enamel", 0.75, shoulder, cx, cz, up(torus(s["H"] - 0.008, s["g_r"] - 0.008, 0.008)), "joint", loop=True, outline=up([(s["H"] - 0.016, s["g_r"]), (s["H"], s["g_r"])]), ring=s["g_r"] - 0.008))
    return out


def cylinder_100(bone, size, cx, cz, kind):
    """🧯 1:100, feature 15 mm: foot ring, shell, shoulder, the guard as one rolled tube and both valves with their handwheels as one block inside it."""
    s, (shell, shoulder, valves) = SIZES[size], mats(kind)
    y0 = DECK_Y1
    up = lambda pts: [(r6(y + y0), r) for y, r in pts]
    out = [rev(f"{bone}-foot-ring", bone, "grey-enamel", 0.4, shell, cx, cz, up(ring_wall(0.0, s["foot_h"], s["foot_r"] - WALL, s["foot_r"])), "joint", loop=True, outline=up([(0.0, s["foot_r"]), (s["foot_h"], s["foot_r"])]), noplan=True)]
    lower_out = head_bottom(s, 4) + [(s["y_s"], s["R"])]
    lower_in = [(r6(s["y_bot"] + WALL), 0.0)] + head_bottom(s, 4, WALL)[1:] + [(s["y_s"], r6(s["R"] - WALL))]
    out.append(rev(f"{bone}-shell", bone, "grey-enamel", 0.5, shell, cx, cz, up(loop_of(lower_out, lower_in)), loop=True, outline=up(lower_out)))
    out.append(rev(f"{bone}-shoulder", bone, "yellow-enamel", 0.85, shoulder, cx, cz, up(loop_of(head_top(s, 4), head_top(s, 4, WALL))), loop=True, outline=up(head_top(s, 4))))
    out.append(rev(f"{bone}-boss", bone, "brass", 0.6, valves, cx, cz, up([(s["boss"][0], 0.028), (s["boss"][1], 0.028)]), "joint"))
    out.append(box(f"{bone}-valves", bone, "brass", 0.55, valves, (cx - 0.015, cx + 0.015), (y0 + s["boss"][1], y0 + s["wheel_top"]), (cz - 0.052, cz + 0.052), "joint"))
    out.append(rev(f"{bone}-guard", bone, "yellow-enamel", 0.8, shoulder, cx, cz, up(ring_wall(s["g_y0"], s["H"], s["g_r"] - WALL, s["g_r"])), "joint", loop=True, outline=up([(s["g_y0"], s["g_r"]), (s["H"], s["g_r"])]), ring=s["g_r"]))
    return out


def cylinder_200(bone, size, cx, cz, kind):
    """🧯 1:200, feature 30 mm: a foot disc, the shell with a flat lower head, the shoulder, the guard as an open rolled collar and both valves as one block inside it."""
    s, (shell, shoulder, valves) = SIZES[size], mats(kind)
    y0, fh = DECK_Y1, SIZES[size]["foot_h"]
    up = lambda pts: [(r6(y + y0), r) for y, r in pts]
    out = [rev(f"{bone}-foot-ring", bone, "grey-enamel", 0.4, shell, cx, cz, up([(0.0, s["foot_r"]), (fh, s["foot_r"])]), "joint", noplan=True)]
    lower_out = [(fh, 0.0), (fh, r6(s["foot_r"])), (s["y_k"], s["R"]), (s["y_s"], s["R"])]
    lower_in = [(r6(fh + WALL), 0.0), (r6(fh + WALL), r6(s["foot_r"] - WALL)), (s["y_k"], r6(s["R"] - WALL)), (s["y_s"], r6(s["R"] - WALL))]
    out.append(rev(f"{bone}-shell", bone, "grey-enamel", 0.5, shell, cx, cz, up(loop_of(lower_out, lower_in)), loop=True, outline=up(lower_out)))
    top_out = [(s["y_s"], s["R"]), (r6(s["y_s"] + 0.035), r6(s["R"] * 0.86)), (r6(s["y_a"] - 0.012), r6(s["R"] * 0.5)), (s["y_a"], s["neck_r"])]
    top_in = [(s["y_s"], r6(s["R"] - WALL)), (r6(s["y_s"] + 0.035 - WALL), r6(s["R"] * 0.86 - WALL)), (r6(s["y_a"] - 0.012 - WALL), r6(s["R"] * 0.5 - WALL)), (r6(s["y_a"] - WALL), s["neck_r"])]
    out.append(rev(f"{bone}-shoulder", bone, "yellow-enamel", 0.85, shoulder, cx, cz, up(loop_of(top_out, top_in)), loop=True, outline=up(top_out)))
    out.append(box(f"{bone}-valves", bone, "brass", 0.55, valves, (cx - 0.015, cx + 0.015), (y0 + s["y_a"], y0 + s["wheel_top"]), (cz - 0.052, cz + 0.052), "joint"))
    out.append(rev(f"{bone}-guard", bone, "yellow-enamel", 0.8, shoulder, cx, cz, up(ring_wall(s["g_y0"], s["H"], s["g_r"] - WALL, s["g_r"])), "joint", loop=True, outline=up([(s["g_y0"], s["g_r"]), (s["H"], s["g_r"])]), ring=s["g_r"]))
    return out


def cylinder_500(bone, size, cx, cz, kind):
    """🧯 1:500, feature 75 mm: the shell as one wall down to the deck and shoulder with guard as one yellow cap."""
    s, (shell, shoulder, _) = SIZES[size], mats(kind)
    y0 = DECK_Y1
    up = lambda pts: [(r6(y + y0), r) for y, r in pts]
    lower_out = [(0.0, 0.0), (0.0, s["R"]), (s["y_s"], s["R"])]
    lower_in = [(WALL, 0.0), (WALL, r6(s["R"] - WALL)), (s["y_s"], r6(s["R"] - WALL))]
    out = [rev(f"{bone}-shell", bone, "grey-enamel", 0.5, shell, cx, cz, up(loop_of(lower_out, lower_in)), loop=True, outline=up(lower_out))]
    cap = [(s["y_s"], s["R"]), (r6(s["y_s"] + 0.04), r6((s["R"] + s["g_r"]) / 2)), (r6(s["g_y0"] + 0.01), s["g_r"]), (s["H"], s["g_r"])]
    out.append(rev(f"{bone}-shoulder", bone, "yellow-enamel", 0.85, shoulder, cx, cz, up(cap)))
    return out


def pallet_parts(scale):
    """🚧 The cylinder pallet of one scale, each list written for its smallest feature."""
    g, hz = "galvanised-steel", PAL_HZ
    out = []
    if scale == 50:
        for name, zc in (("right", -0.40), ("left", 0.40)):
            out.append(tube(f"runner-{name}", "pallet", g, 0.55, "pallet", (0.0, PAL_X), (0.0, DECK_Y0), (zc - 0.04, zc + 0.04), WALL))
    elif scale == 100:
        for name, zc in (("right", -0.40), ("left", 0.40)):
            out.append(tube(f"runner-{name}", "pallet", g, 0.55, "pallet", (0.0, PAL_X), (0.0, DECK_Y0), (zc - 0.04, zc + 0.04), RUNNER_WALL_100))
    elif scale == 200:
        for name, zc in (("right", -0.40), ("left", 0.40)):
            out.append(box(f"runner-{name}", "pallet", g, 0.55, "pallet", (0.0, PAL_X), (0.0, DECK_Y0), (zc - 0.04, zc + 0.04)))
    if scale == 50:
        out.append(frame("deck-frame", "pallet", g, 0.55, "pallet", (0.0, PAL_X), (DECK_Y0, 0.136), (-hz, hz), TUBE))
        out.append(box("deck-plate", "pallet", g, 0.6, "pallet", (0.0, PAL_X), (0.136, DECK_Y1), (-hz, hz), "member", sheet=True))
    elif scale in (100, 200):
        out.append(box("deck", "pallet", g, 0.6, "pallet", (0.0, PAL_X), (DECK_Y0, DECK_Y1), (-hz, hz)))
    else:
        out.append(box("deck", "pallet", g, 0.6, "pallet", (0.0, PAL_X), (0.0, DECK_Y1), (-hz, hz)))
    p = TUBE if scale != 500 else 0.075
    for name, x0, sign in (("rear-right", 0.0, -1), ("rear-left", 0.0, 1), ("front-right", PAL_X - p, -1), ("front-left", PAL_X - p, 1)):
        zz = (-hz, -hz + p) if sign < 0 else (hz - p, hz)
        out.append(box(f"post-{name}", "pallet", g, 0.55, "pallet", (x0, x0 + p), (DECK_Y1, PAL_H), zz))
    levels = (("mid", RAIL_MID, RAIL_MID + TUBE), ("top", RAIL_TOP, RAIL_TOP + TUBE)) if scale != 500 else (("top", PAL_H - 0.075, PAL_H),)
    for name, ya, yb in levels:
        out.append(box(f"rail-rear-{name}", "pallet", g, 0.55, "pallet", (0.0, p), (ya, yb), (-hz + p, hz - p)))
        out.append(box(f"rail-right-{name}", "pallet", g, 0.55, "pallet", (p, PAL_X - p), (ya, yb), (-hz, -hz + p)))
        out.append(box(f"rail-left-{name}", "pallet", g, 0.55, "pallet", (p, PAL_X - p), (ya, yb), (hz - p, hz)))
    if scale == 500:
        out.append(box("chain", "pallet", g, 0.35, "pallet", (PAL_X - p, PAL_X), (CHAIN_Y - 0.0375, CHAIN_Y + 0.0375), (-hz + p, hz - p), "joint"))
    else:
        out.append(rodz("chain", "pallet", g, 0.35, "pallet", (-hz + p, hz - p), CHAIN_X, CHAIN_Y, CHAIN_R, "joint", **({} if scale == 50 else {"slender": True})))
    return out


def scale_parts(scale):
    """⚖️ The recovery scale of one scale of drawing."""
    x0, x1, z0, z1 = SCALE_X0, SCALE_X0 + SCALE_A, SCALE_Z - SCALE_A / 2, SCALE_Z + SCALE_A / 2
    a, d = "platform-aluminium", "display-abs"
    if scale == 50:
        out = [box("platform", "scale", a, 0.4, "scale", (x0, x1), (0.012, SCALE_H), (z0, z1))]
        for name, fx, fz in (("rear-right", x0 + 0.03, z0 + 0.03), ("rear-left", x0 + 0.03, z1 - 0.03), ("front-right", x1 - 0.03, z0 + 0.03), ("front-left", x1 - 0.03, z1 - 0.03)):
            out.append(rev(f"platform-foot-{name}", "scale", "hose-rubber", 0.25, "scale", fx, fz, [(0.0, 0.02), (0.012, 0.02)], "joint", noplan=True))
        out.append(rodz("display-cable", "scale", "hose-rubber", 0.25, "scale", (z1, -0.13), 0.94, 0.02, 0.004, "none"))
        out.append(box("display", "scale", d, 0.3, "scale", (0.86, 1.02), (0.0, 0.03), (-0.13, -0.04), "none"))
        return out
    if scale in (100, 200):
        return [box("platform", "scale", a, 0.4, "scale", (x0, x1), (0.0, SCALE_H), (z0, z1)), box("display", "scale", d, 0.3, "scale", (0.86, 1.02), (0.0, 0.03), (-0.13, -0.04), "none")]
    return [box("platform", "scale", a, 0.4, "scale", (x0, x1), (0.0, 0.075), (z0, z1))]


def hose_parts(scale):
    """🪢 The two charging hoses on their three bones."""
    out = []
    for name, w in (("liquid", -HOSE_W), ("vapour", HOSE_W)):
        if scale == 50:
            out.append(hose(f"hose-{name}-fitting-valve", "hose-1", (-0.004, 0.03), w, 0.01))
            out.append(hose(f"hose-{name}-1", "hose-1", (0.0, HOSE_LEG + HOSE_R), w, HOSE_R))
            out.append(hose(f"hose-{name}-2", "hose-2", (-HOSE_R, HOSE_GAP + HOSE_R), w, HOSE_R))
            out.append(hose(f"hose-{name}-3", "hose-3", (-HOSE_R, HOSE_LEG), w, HOSE_R))
            out.append(hose(f"hose-{name}-fitting-machine", "hose-3", (HOSE_LEG - 0.03, HOSE_LEG + 0.004), w, 0.01))
        elif scale == 100:
            out.append(hose(f"hose-{name}-1", "hose-1", (0.0, HOSE_LEG + 0.0075), w, HOSE_R, slender=True))
            out.append(hose(f"hose-{name}-2", "hose-2", (-0.0075, HOSE_GAP + 0.0075), w, 0.0075))
            out.append(hose(f"hose-{name}-3", "hose-3", (-0.0075, HOSE_LEG), w, HOSE_R, slender=True))
        elif scale == 200:
            out.append(hose(f"hose-{name}-1", "hose-1", (0.0, HOSE_LEG + HOSE_R), w, HOSE_R, slender=True))
            out.append(hose(f"hose-{name}-3", "hose-3", (-HOSE_R, HOSE_LEG), w, HOSE_R, slender=True))
    if scale == 200:
        out.append(hose_block("hose-saddle", "hose-2", (-0.015, HOSE_GAP + 0.015), (-0.015, 0.015), (-0.045, 0.045)))
    if scale == 500:
        out.append(hose("hose-strand-1", "hose-1", (0.0, HOSE_LEG + 0.01), 0.0, 0.01, drawn_d=0.075, drawn_v=-0.0315, slender=True, members=["hose-2"]))
        out.append(hose("hose-strand-3", "hose-3", (-0.01, HOSE_LEG), 0.0, 0.01, drawn_d=0.075, drawn_v=-0.0075, slender=True))
    return out


def fork_line(scale):
    """🍴 The side profile of one fork arm, the shank behind the pallet: at 1:50 with heel, tapered blade and carriage hook, at 1:100 without the heel, at 1:200 a plain angle, at 1:500 an angle of 75 mm."""
    a, b, c, h, d = FORK_X0, FORK_X0 + FORK_T, FORK_TIP, FORK_H, FORK_T
    if scale == 50:
        return [(a + 0.025, 0.0), (c, 0.0), (c, 0.014), (c - 0.22, d), (b + 0.015, d), (b, d + 0.015), (b, h), (a - 0.02, h), (a - 0.02, h - 0.035), (a, h - 0.035), (a, 0.025)]
    if scale == 100:
        return [(a, 0.0), (c, 0.0), (c, 0.018), (c - 0.22, d), (b, d), (b, h), (a - 0.02, h), (a - 0.02, h - 0.035), (a, h - 0.035)]
    if scale == 200:
        return [(a, 0.0), (c, 0.0), (c, d), (b, d), (b, h), (a, h)]
    return [(a - 0.02, 0.0), (0.6, 0.0), (0.6, 0.075), (a + 0.055, 0.075), (a + 0.055, h), (a - 0.02, h)]


def fork_parts(scale):
    """🍴 The two fork arms of the forklift, lowered on the ground between the runners."""
    return [arm(f"fork-{name}", "forks", "fork-steel", 0.26, "forks", fork_line(scale), (r6(side * FORK_Z - FORK_W / 2), r6(side * FORK_Z + FORK_W / 2))) for name, side in (("right", -1), ("left", 1))]


def machine_parts(scale):
    """🧰 The portable recovery machine of one scale: the ports face the scale, the fan grille faces ahead."""
    h, b, r = "machine-housing", "brass", "machine"
    x0, x1, zc = MX0, MX0 + M_L, ROW_Z[0]
    z0, z1 = zc - M_W / 2, zc + M_W / 2
    if scale == 500:
        return [box("machine-housing", "machine", h, 0.45, r, (x0, x1), (0.0, M_GRIP[1]), (z0, z1))]
    out = [box("machine-housing", "machine", h, 0.45, r, (x0, x1), (M_FOOT if scale == 50 else 0.0, M_H), (z0, z1))]
    if scale == 50:
        for name, fx, fz in (("rear-right", x0 + 0.04, z0 + 0.04), ("rear-left", x0 + 0.04, z1 - 0.04), ("front-right", x1 - 0.04, z0 + 0.04), ("front-left", x1 - 0.04, z1 - 0.04)):
            out.append(rev(f"machine-foot-{name}", "machine", "hose-rubber", 0.25, r, fx, fz, [(0.0, 0.02), (M_FOOT, 0.02)], "joint", noplan=True))
    post = {50: 0.02, 100: 0.02, 200: 0.03}[scale]
    grip = M_GRIP if scale != 200 else (0.37, 0.40)
    half = 0.012 if scale != 200 else 0.015
    for name, xa in (("rear", x0 + 0.09), ("front", x1 - 0.09 - post)):
        out.append(box(f"machine-handle-post-{name}", "machine", h, 0.4, r, (xa, xa + post), (M_H, grip[0]), (zc - half, zc + half), "none"))
    out.append(box("machine-handle", "machine", h, 0.35, r, (x0 + 0.09, x1 - 0.09), grip, (zc - half, zc + half), "none"))
    if scale == 50:
        for name, side in (("liquid", -1), ("vapour", 1)):
            out.append(rodx(f"machine-port-{name}", "machine", b, 0.65, r, (x0 - 0.02, x0), PORT_M_Y, zc + side * HOSE_W, 0.008, "none"))
            out.append(rodx(f"machine-gauge-{name}", "machine", "display-abs", 0.75, r, (x0 - 0.012, x0), PORT_M_Y, zc + side * 0.085, 0.03, "none"))
    else:
        d = 0.02 if scale == 100 else 0.03
        out.append(box("machine-ports", "machine", b, 0.6, r, (x0 - d, x0), (PORT_M_Y - 0.015, PORT_M_Y + 0.015), (zc - 0.045, zc + 0.045), "none"))
    return out


CYL = {50: cylinder_50, 100: cylinder_100, 200: cylinder_200, 500: cylinder_500}


def parts_of(scale):
    """🗃️ Every part of one scale in painting order of authorship."""
    out = pallet_parts(scale)
    for bone, size, cx, cz, kind in CYLINDERS:
        out += CYL[scale](bone, size, cx, cz, kind)
    return out + fork_parts(scale) + scale_parts(scale) + machine_parts(scale) + hose_parts(scale)


PARTS = {s: parts_of(s) for s in (50, 100, 200, 500)}
FLAGS = ("slender", "sheet")


def body_solid(p):
    """🧊 The body solid of one part in the rest frame of its bone."""
    s = {"id": p["id"], "bone": p["bone"], "material": p["material"], "role": "body", "tone": p["tone"]}
    if p["shape"] in ("hose", "hoseblock"):
        if p["shape"] == "hose":
            s.update(kind="revolve", profile=[[r6(p["u"][0]), p["radius"]], [r6(p["u"][1]), p["radius"]]], axis=[1, 0, 0], origin=[0, 0, p["w"]])
        else:
            s.update(kind="box", size=[r6(p["u"][1] - p["u"][0]), r6(p["v"][1] - p["v"][0]), r6(p["w"][1] - p["w"][0])], transform={"translation": [r6((p["u"][0] + p["u"][1]) / 2), r6((p["v"][0] + p["v"][1]) / 2), r6((p["w"][0] + p["w"][1]) / 2)]})
    else:
        ox, oy, oz = BONE_AT[p["bone"]]
        (x0, x1), (y0, y1), (z0, z1) = p["x"], p["y"], p["z"]
        if p["shape"] == "box":
            s.update(kind="box", size=[r6(x1 - x0), r6(y1 - y0), r6(z1 - z0)], transform={"translation": [r6((x0 + x1) / 2 - ox), r6((y0 + y1) / 2 - oy), r6((z0 + z1) / 2 - oz)]})
        elif p["shape"] == "rev":
            s.update(kind="revolve", profile=[[r6(y - oy), r6(r)] for y, r in p["prof"]], axis=[0, 1, 0], origin=[r6(p["cx"] - ox), 0, r6(p["cz"] - oz)])
        elif p["shape"] == "rodx":
            s.update(kind="revolve", profile=[[r6(x0 - ox), p["radius"]], [r6(x1 - ox), p["radius"]]], axis=[1, 0, 0], origin=[0, r6(p["c"][0] - oy), r6(p["c"][1] - oz)])
        elif p["shape"] == "rodz":
            s.update(kind="revolve", profile=[[r6(z0 - oz), p["radius"]], [r6(z1 - oz), p["radius"]]], axis=[0, 0, 1], origin=[r6(p["c"][0] - ox), r6(p["c"][1] - oy), 0])
        elif p["shape"] == "cheek":
            s.update(kind="extrude", profile=[[r6(z - oz), r6(x - ox)] for x, z in p["ring"]], plane="zx", **{"from": r6(y0 - oy), "to": r6(y1 - oy)})
        elif p["shape"] == "arm":
            s.update(kind="extrude", profile=[[r6(x - ox), r6(y - oy)] for x, y in p["line"]], plane="xy", **{"from": r6(z0 - oz), "to": r6(z1 - oz)})
        elif p["shape"] == "tube":
            s.update(kind="extrude", profile=[[r6(y0 - oy), r6(z0 - oz)], [r6(y1 - oy), r6(z0 - oz)], [r6(y1 - oy), r6(z1 - oz)], [r6(y0 - oy), r6(z1 - oz)]], holes=[[[r6(y0 + p["wall"] - oy), r6(z0 + p["wall"] - oz)], [r6(y1 - p["wall"] - oy), r6(z0 + p["wall"] - oz)], [r6(y1 - p["wall"] - oy), r6(z1 - p["wall"] - oz)], [r6(y0 + p["wall"] - oy), r6(z1 - p["wall"] - oz)]]], plane="yz", **{"from": r6(x0 - ox), "to": r6(x1 - ox)})
        elif p["shape"] == "frame":
            m = p["rim"]
            s.update(kind="extrude", profile=[[r6(z0 - oz), r6(x0 - ox)], [r6(z1 - oz), r6(x0 - ox)], [r6(z1 - oz), r6(x1 - ox)], [r6(z0 - oz), r6(x1 - ox)]], holes=[[[r6(z0 + m - oz), r6(x0 + m - ox)], [r6(z1 - m - oz), r6(x0 + m - ox)], [r6(z1 - m - oz), r6(x1 - m - ox)], [r6(z0 + m - oz), r6(x1 - m - ox)]]], plane="zx", **{"from": r6(y0 - oy), "to": r6(y1 - oy)})
    for flag in FLAGS:
        if p.get(flag):
            s[flag] = True
    return s


def thermal_solids(scale):
    """🌡️ The thermal list of one scale: every body solid is the surface of its region."""
    return [{"id": f"th-{p['id']}", "of": p["id"], "region": p["region"]} for p in PARTS[scale]]


def structure_solids(scale):
    """🏗️ The structure list of one scale: every load-bearing part as member or joint of its bone."""
    out = []
    for p in PARTS[scale]:
        if p["part"] == "none":
            continue
        s = {"id": f"st-{p['id']}", "of": p["id"], "member": p["bone"], "part": p["part"]}
        if p.get("members"):
            s["members"] = p["members"]
        out.append(s)
    return out


def shape(id_, bone, role, z, filled, tone, geom, region=None, material=None, pen=None):
    """✏️ One 2D shape."""
    s = {"id": id_, "bone": bone, "role": role, "z": r6(z), "filled": filled, "tone": tone}
    if region:
        s["region"] = region
    if material:
        s["material"] = material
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


def member(p):
    """🦯 The member geometry of a hose piece, the same in the three views."""
    if p["shape"] == "hose":
        return {"kind": "member", "from": {"x": r6(p["u"][0]), "y": p.get("drawn_v", 0), "z": p["w"]}, "to": {"x": r6(p["u"][1]), "y": p.get("drawn_v", 0), "z": p["w"]}, "section": {"kind": "circle", "d": p.get("drawn_d", r6(2 * p["radius"]))}}
    vc, wc = r6((p["v"][0] + p["v"][1]) / 2), r6((p["w"][0] + p["w"][1]) / 2)
    return {"kind": "member", "from": {"x": r6(p["u"][0]), "y": vc, "z": wc}, "to": {"x": r6(p["u"][1]), "y": vc, "z": wc}, "section": {"kind": "rect", "w": r6(p["v"][1] - p["v"][0]), "h": r6(p["w"][1] - p["w"][0])}}


GROUP = {b: (cz - SIZES[s]["R"], cx + SIZES[s]["R"]) for b, s, cx, cz, _ in CYLINDERS}


FINE_PEN = {50: 0.18, 100: 0.13}
SMALL = ("-valve-", "-wheel-", "-port-", "-boss", "-valves", "display-cable", "platform-foot", "machine-gauge", "machine-foot", "machine-ports")


def drawn(p, view, k, scale):
    """📐 A part in one view. Elevation: in the frame of its bone, nearer parts on top. Front and plan: rest coordinates, parts further ahead or higher on top. A hollow runner seen from ahead is its open end: the wall on its centre line, the bore left open as in the body."""
    if p["shape"] in ("hose", "hoseblock"):
        return shape(p["id"], p["bone"], "body", {"elevation": 2.34, "front": 0.97 if p["bone"] == "hose-1" else 1.06, "plan": 1.9}[view] + k * 1e-4, True, p["tone"], member(p), p["region"], p["material"], pen=FINE_PEN.get(scale))
    ox, oy, _ = BONE_AT[p["bone"]]
    (x0, x1), (y0, y1), (z0, z1) = p["x"], p["y"], p["z"]
    near, ahead = GROUP.get(p["bone"], (z0, x1))
    tone = p["tone"]
    if view == "elevation":
        z = 2 - near + k * 1e-4
        if p["shape"] == "rev":
            c = p["cx"] - ox
            geom = poly([(c - r, y - oy) for y, r in p["outline"]] + [(c + r, y - oy) for y, r in reversed(p["outline"])], True)
        elif p["shape"] == "rodz":
            geom = circ(p["c"][0] - ox, p["c"][1] - oy, p["radius"])
        elif p["shape"] == "arm":
            geom = poly(el(p["bone"], p["line"]), True)
        else:
            geom = rect(x0 - ox, y0 - oy, x1 - x0, y1 - y0)
    elif view == "front":
        z = 1 + ahead + k * 1e-4
        if p["shape"] == "rev":
            geom = poly([(p["cz"] - r, y) for y, r in p["outline"]] + [(p["cz"] + r, y) for y, r in reversed(p["outline"])], True)
        elif p["shape"] == "rodx":
            geom = circ(p["c"][1], p["c"][0], p["radius"])
        elif p["shape"] == "tube":
            return shape(p["id"], p["bone"], "body", z, False, tone, rect(z0 + p["wall"] / 2, y0 + p["wall"] / 2, z1 - z0 - p["wall"], y1 - y0 - p["wall"]), p["region"], p["material"], pen=FINE_PEN[scale])
        else:
            geom = rect(z0, y0, z1 - z0, y1 - y0)
    else:
        z = 1 + y1 + k * 1e-4
        if p["shape"] == "rev":
            if p.get("noplan"):
                return None
            if p.get("ring"):
                return shape(p["id"], p["bone"], "body", z, False, tone, circ(p["cx"], p["cz"], p["ring"]), p["region"], p["material"])
            geom = circ(p["cx"], p["cz"], p["rmax"])
        elif p["shape"] == "cheek":
            return None
        else:
            geom = rect(x0, z0, x1 - x0, z1 - z0)
    return shape(p["id"], p["bone"], "detail" if scale in FINE_PEN and any(m in p["id"] for m in SMALL) else "body", z, True, tone, geom, p["region"], p["material"])


def drawn_arm(p, view, k, scale):
    """🍴 A fork arm from ahead and from above: the shank behind the pallet and the blade under the deck are two shapes, because the pallet stands between them."""
    (z0, z1), heel = p["z"], FORK_X0 + FORK_T
    thick, w = 0.075 if scale == 500 else FORK_T, z1 - z0
    x0, x1 = p["x"]
    if view == "front":
        two = (("", 1.7, rect(z0, 0.0, w, thick)), ("-shank", 0.9, rect(z0, 0.0, w, FORK_H)))
    elif scale == 500:
        two = (("", 1.05, rect(x0, z0, x1 - x0, w)),)
    else:
        two = (("", 1.05, rect(heel, z0, x1 - heel, w)), ("-shank", 1.46, rect(x0, z0, heel - x0, w)))
    return [shape(p["id"] + tail, p["bone"], "body", z + k * 1e-4, True, p["tone"], geom, p["region"], p["material"]) for tail, z, geom in two]


def drawn_parts(scale, view):
    """🖼️ All parts of a scale in one view."""
    out = []
    for k, p in enumerate(PARTS[scale]):
        if view == "elevation" and p["shape"] == "cheek" and p.get("side") == "left":
            continue
        if p["shape"] == "arm" and view != "elevation":
            out += drawn_arm(p, view, k, scale)
            continue
        s = drawn(p, view, k, scale)
        if s:
            out.append(s)
    return out


def el(bone, pts):
    """📍 World points of the side elevation in the frame of a bone."""
    ox, oy, _ = BONE_AT[bone]
    return [(x - ox, y - oy) for x, y in pts]


def stroke(id_, bone, role, z, tone, pts, region, closed=False):
    """🖊️ A stroke of inner line work."""
    return shape(id_, bone, role, z, False, tone, poly(pts, closed), region)


def cylinder_lines_elevation(scale, bone, size, cx, cz, kind, marks):
    """🖋️ Inner lines of one cylinder in the side elevation: girth weld, paint edge, label, scuffs, rust, stamps."""
    s, (shell, shoulder, _) = SIZES[size], mats(kind)
    y0, rr = DECK_Y1, SIZES[size]["R"]
    z = 2 - (cz - rr) + 0.02
    lab = LABEL_DROP[size]
    out = [stroke(f"{bone}-girth-weld", bone, "detail", z, 0.25, el(bone, [(cx - rr, y0 + (s["y_k"] + s["y_s"]) / 2), (cx + rr, y0 + (s["y_k"] + s["y_s"]) / 2)]), shell)]
    if scale == 100:
        out.append(shape(f"{bone}-label", bone, "detail", z, True, 0.78, rect(cx - 0.05 - BONE_AT[bone][0], s["y_s"] - lab, 0.10, 0.07), shell))
        return out
    ys = y0 + s["y_s"]
    out.append(stroke(f"{bone}-paint-edge", bone, "texture", z, 0.3, el(bone, [(cx - rr, ys - 0.004), (cx - rr * 0.55, ys - 0.012), (cx - rr * 0.1, ys - 0.005), (cx + rr * 0.4, ys - 0.014), (cx + rr, ys - 0.006)]), shell))
    out.append(shape(f"{bone}-label", bone, "detail", z, True, 0.78, rect(cx - 0.05 - BONE_AT[bone][0], s["y_s"] - lab, 0.10, 0.07), shell))
    out.append(stroke(f"{bone}-label-torn", bone, "texture", z + 0.001, 0.3, el(bone, [(cx + 0.05, ys - lab + 0.055), (cx + 0.032, ys - lab + 0.042), (cx + 0.038, ys - lab + 0.022), (cx + 0.018, ys - lab)]), shell))
    for n, (dx, dy, length) in enumerate(marks):
        out.append(stroke(f"{bone}-scuff-{n + 1}", bone, "texture", z, 0.75, el(bone, [(cx + dx, y0 + dy), (cx + dx + length * 0.5, y0 + dy + length * 0.35), (cx + dx + length, y0 + dy + length * 0.5)]), shell))
    out.append(stroke(f"{bone}-foot-rust", bone, "texture", z, 0.2, el(bone, [(cx - s["foot_r"] + 0.01, y0 + 0.004), (cx - s["foot_r"] + 0.04, y0 + 0.012), (cx - 0.02, y0 + 0.005), (cx + 0.03, y0 + 0.014), (cx + s["foot_r"] - 0.012, y0 + 0.006)]), shell))
    for n in range(5):
        xs = cx - 0.04 + n * 0.02
        out.append(stroke(f"{bone}-stamp-{n + 1}", bone, "texture", z, 0.35, el(bone, [(xs, ys + 0.018), (xs + 0.006, ys + 0.03)]), shoulder))
    out.append(stroke(f"{bone}-cheek-chip", bone, "texture", z, 0.3, el(bone, [(cx - 0.03, y0 + s["band_top"] + 0.02), (cx - 0.012, y0 + s["band_top"] + 0.034), (cx + 0.004, y0 + s["band_top"] + 0.024)]), shoulder))
    return out


def cylinder_lines_front(scale, bone, size, cx, cz, kind, label_dy, marks):
    """🖋️ Inner lines of one cylinder in the front elevation, each cylinder with its own label height and scuffs."""
    s, (shell, shoulder, valves) = SIZES[size], mats(kind)
    y0, rr = DECK_Y1, SIZES[size]["R"]
    z = 1 + cx + rr + 0.02
    out = []
    if size == "12":
        out.append(stroke(f"{bone}-girth-weld", bone, "detail", z, 0.25, [(cz - rr, y0 + (s["y_k"] + s["y_s"]) / 2), (cz + rr, y0 + (s["y_k"] + s["y_s"]) / 2)], shell))
        out.append(shape(f"{bone}-label", bone, "detail", z, True, 0.78, rect(cz - 0.045, y0 + s["y_s"] - label_dy, 0.09, 0.06), shell))
    if scale == 100:
        return out
    ys = y0 + s["y_s"]
    if size == "12":
        out.append(stroke(f"{bone}-paint-edge", bone, "texture", z, 0.3, [(cz - rr, ys - 0.008), (cz - rr * 0.4, ys - 0.003), (cz + rr * 0.2, ys - 0.013), (cz + rr, ys - 0.004)], shell))
        for n, (dz, dy, length) in enumerate(marks):
            out.append(stroke(f"{bone}-scuff-{n + 1}", bone, "texture", z, 0.75, [(cz + dz, y0 + dy), (cz + dz + length, y0 + dy + length * 0.3)], shell))
        out.append(stroke(f"{bone}-chain-rub", bone, "texture", z, 0.8, [(cz - rr * 0.8, CHAIN_Y + 0.012), (cz - rr * 0.2, CHAIN_Y + 0.016), (cz + rr * 0.7, CHAIN_Y + 0.011)], shell))
    for n in range(4):
        zs = cz - 0.03 + n * 0.02
        out.append(stroke(f"{bone}-stamp-{n + 1}", bone, "texture", z, 0.35, [(zs, ys + 0.02), (zs + 0.006, ys + 0.032)], shoulder))
    for name, side in (("liquid", -1), ("vapour", 1)):
        zc = cz + side * HOSE_W
        out.append(stroke(f"{bone}-wheel-rim-{name}", bone, "texture", z + 0.63, 0.15, [(zc - 0.022, y0 + s["valve_top"] + 0.007), (zc + 0.022, y0 + s["valve_top"] + 0.007)], valves))
    return out


def cylinder_lines_plan(scale, bone, size, cx, cz, kind, turn):
    """🖋️ Inner lines of one cylinder in the plan: the paint edge of the shoulder, handwheel spokes, test stamps round the neck."""
    s, (shell, shoulder, valves) = SIZES[size], mats(kind)
    z = 1 + DECK_Y1 + s["H"] + 0.05
    out = []
    if scale == 100:
        return out
    for name, side in (("liquid", -1), ("vapour", 1)):
        zc = cz + side * HOSE_W
        out.append(stroke(f"{bone}-spokes-{name}-a", bone, "texture", z, 0.15, [(cx - 0.016, zc - 0.016), (cx + 0.016, zc + 0.016)], valves))
        out.append(stroke(f"{bone}-spokes-{name}-b", bone, "texture", z, 0.15, [(cx - 0.016, zc + 0.016), (cx + 0.016, zc - 0.016)], valves))
    for n in range(5):
        a = math.radians(turn + n * 11)
        out.append(stroke(f"{bone}-stamp-{n + 1}", bone, "texture", z, 0.35, [(cx + (s["g_r"] + 0.006) * math.cos(a), cz + (s["g_r"] + 0.006) * math.sin(a)), (cx + (s["g_r"] + 0.018) * math.cos(a), cz + (s["g_r"] + 0.018) * math.sin(a))], shoulder))
    return out


LABEL_DROP = {"27": 0.26, "12": 0.22}
SCUFFS_E = {"cylinder-27-right": [(-0.11, 0.12, 0.05), (0.03, 0.2, 0.07), (-0.06, 0.31, 0.04)], "cylinder-12-service": [(-0.08, 0.1, 0.05), (0.02, 0.24, 0.05)]}
FRONT_MARKS = {"cylinder-12-service": (0.14, [(-0.08, 0.09, 0.06), (0.02, 0.16, 0.05)]), "cylinder-12-mid": (0.17, [(-0.05, 0.11, 0.07), (0.04, 0.08, 0.04)]), "cylinder-12-left": (0.19, [(-0.09, 0.14, 0.05), (0.03, 0.1, 0.06)]), "cylinder-27-right": (0.0, []), "cylinder-27-mid": (0.0, []), "cylinder-27-left": (0.0, [])}
PLAN_TURN = {"cylinder-27-right": 20, "cylinder-27-mid": 130, "cylinder-27-left": 250, "cylinder-12-service": 75, "cylinder-12-mid": 200, "cylinder-12-left": 310}


def machine_lines(scale, view):
    """🖋️ Inner lines of the recovery machine, each view its own: louvres and case seam on the side, the fan grille on the face ahead, the handle recess and seam from above."""
    zc, r = ROW_Z[0], "machine"
    x0, x1, z0, z1 = MX0, MX0 + M_L, ROW_Z[0] - M_W / 2, ROW_Z[0] + M_W / 2
    out = []
    if view == "elevation":
        z = 2 - z0 + 0.02
        out.append(stroke("machine-seam", "machine", "detail", z, 0.25, [(0.0, 0.19), (M_L, 0.19)], r))
        if scale == 50:
            for n in range(5):
                out.append(stroke(f"machine-louvre-{n + 1}", "machine", "texture", z, 0.2, [(0.22, 0.06 + n * 0.022), (0.37, 0.06 + n * 0.022)], r))
            out.append(stroke("machine-scuff-1", "machine", "texture", z, 0.75, [(0.03, 0.05), (0.07, 0.075), (0.1, 0.07)], r))
            out.append(stroke("machine-scuff-2", "machine", "texture", z, 0.75, [(0.33, 0.25), (0.37, 0.285), (0.4, 0.29)], r))
            out.append(stroke("machine-corner-chip", "machine", "texture", z, 0.2, [(0.385, 0.33), (0.4, 0.318), (0.42, 0.312)], r))
            out.append(shape("machine-switch", "machine", "detail", z, True, 0.25, rect(0.05, 0.235, 0.05, 0.03), r))
    elif view == "front":
        z = 1 + x1 + 0.02
        out.append(shape("machine-grille", "machine", "detail", z, False, 0.25, circ(zc, 0.17, 0.085), r))
        if scale == 50:
            out.append(shape("machine-grille-hub", "machine", "detail", z, True, 0.3, circ(zc, 0.17, 0.02), r))
            for n, dy in enumerate((-0.055, -0.028, 0.028, 0.055)):
                half = math.sqrt(0.085 ** 2 - dy ** 2)
                out.append(stroke(f"machine-grille-bar-{n + 1}", "machine", "texture", z, 0.2, [(zc - half, 0.17 + dy), (zc + half, 0.17 + dy)], r))
            out.append(stroke("machine-scratch", "machine", "texture", z, 0.75, [(z0 + 0.02, 0.04), (z0 + 0.05, 0.065), (z0 + 0.06, 0.1)], r))
            out.append(stroke("machine-cord", "machine", "texture", z, 0.2, [(z1 - 0.03, 0.05), (z1 - 0.03, 0.02), (z1 - 0.015, 0.008)], r))
    else:
        z = 1 + M_H + 0.005
        out.append(stroke("machine-seam", "machine", "detail", z, 0.25, [(x0, zc - 0.07), (x1, zc - 0.07)], r))
        if scale == 50:
            out.append(stroke("machine-handle-recess", "machine", "detail", z, 0.25, [(x0 + 0.07, zc - 0.035), (x1 - 0.07, zc - 0.035), (x1 - 0.07, zc + 0.035), (x0 + 0.07, zc + 0.035)], r, closed=True))
            for n in range(4):
                out.append(stroke(f"machine-vent-{n + 1}", "machine", "texture", z, 0.2, [(x1 - 0.06 + n * 0.012, zc + 0.06), (x1 - 0.06 + n * 0.012, zc + 0.105)], r))
            out.append(stroke("machine-top-scuff", "machine", "texture", z, 0.75, [(x0 + 0.03, zc + 0.07), (x0 + 0.06, zc + 0.095), (x0 + 0.1, zc + 0.1)], r))
    return out


def elevation_fine(scale):
    """📐 Side elevation at 1:50 and 1:100: the parts, then the lines only this view has."""
    out = drawn_parts(scale, "elevation")
    for bone, size, cx, cz, kind in CYLINDERS:
        if bone in SCUFFS_E:
            out += cylinder_lines_elevation(scale, bone, size, cx, cz, kind, SCUFFS_E[bone])
    out.append(stroke("deck-plate-edge", "pallet", "detail", 3.3, 0.25, [(0.0, 0.136), (PAL_X, 0.136)], "pallet"))
    if scale == 50:
        out.append(stroke("runner-rust", "pallet", "texture", 3.3, 0.2, [(0.03, 0.006), (0.12, 0.014), (0.2, 0.005), (0.33, 0.012), (0.47, 0.004), (0.61, 0.013)], "pallet"))
        for n, (x, y) in enumerate(((0.04, RAIL_MID + 0.02), (0.04, RAIL_TOP + 0.02), (0.64, RAIL_MID + 0.02), (0.64, RAIL_TOP + 0.02))):
            out.append(stroke(f"rail-weld-{n + 1}", "pallet", "texture", 3.3, 0.2, [(x, y - 0.02), (x, y + 0.02)], "pallet"))
        out.append(stroke("post-zinc-run", "pallet", "texture", 3.3, 0.85, [(0.655, 0.2), (0.662, 0.27), (0.657, 0.33)], "pallet"))
        out.append(stroke("fork-wear", "forks", "texture", 2.25, 0.75, [(0.018, 0.09), (0.026, 0.16), (0.02, 0.21), (0.028, 0.3)], "forks"))
        out.append(stroke("platform-mat", "scale", "detail", 3.3, 0.2, [(0.008, 0.039), (SCALE_A - 0.008, 0.039)], "scale"))
    return out + machine_lines(scale, "elevation")


def front_fine(scale):
    """🎯 Front elevation at 1:50 and 1:100: the open chained side with the three small cylinders before the three large ones."""
    out = drawn_parts(scale, "front")
    for bone, size, cx, cz, kind in CYLINDERS:
        out += cylinder_lines_front(scale, bone, size, cx, cz, kind, *FRONT_MARKS[bone])
    links = 23 if scale == 50 else 11
    for n in range(links):
        zc = -0.44 + 0.88 * n / (links - 1)
        out.append(stroke(f"chain-link-{n + 1}", "pallet", "texture" if scale == 50 else "detail", 1.75, 0.15, [(zc, CHAIN_Y - CHAIN_R), (zc, CHAIN_Y + CHAIN_R)], "pallet"))
    if scale == 50:
        out.append(shape("display-window", "scale", "detail", 2.1, True, 0.7, rect(-0.115, 0.008, 0.045, 0.016), "scale"))
        out.append(stroke("platform-mat", "scale", "detail", 2.1, 0.2, [(SCALE_Z - 0.112, 0.039), (SCALE_Z + 0.112, 0.039)], "scale"))
        out.append(stroke("deck-edge-dent", "pallet", "texture", 1.75, 0.2, [(0.12, 0.137), (0.16, 0.128), (0.21, 0.137)], "pallet"))
    return out + machine_lines(scale, "front")


def plan_fine(scale):
    """🗺️ Plan at 1:50 and 1:100: six cylinder tops in two rows inside the frame, the chain in front, the scale before it."""
    out = drawn_parts(scale, "plan")
    for bone, size, cx, cz, kind in CYLINDERS:
        out += cylinder_lines_plan(scale, bone, size, cx, cz, kind, PLAN_TURN[bone])
    if scale == 50:
        for n, (x, z) in enumerate(((0.42, -0.17), (0.44, 0.14), (0.6, -0.16), (0.61, 0.15), (0.06, -0.15), (0.06, 0.16), (0.4, 0.45), (0.41, -0.45))):
            out.append(stroke(f"chequer-{n + 1}-a", "pallet", "texture", 1.141, 0.3, [(x - 0.012, z - 0.006), (x + 0.012, z + 0.006)], "pallet"))
            out.append(stroke(f"chequer-{n + 1}-b", "pallet", "texture", 1.141, 0.3, [(x - 0.006, z + 0.016), (x + 0.006, z + 0.004)], "pallet"))
        for n in range(5):
            x = SCALE_X0 + 0.04 + n * 0.04
            out.append(stroke(f"platform-rib-{n + 1}", "scale", "texture", 1.05, 0.2, [(x, SCALE_Z - 0.1), (x, SCALE_Z + 0.1)], "scale"))
        out.append(shape("display-window", "scale", "detail", 1.04, True, 0.7, rect(0.875, -0.115, 0.07, 0.045), "scale"))
        out.append(stroke("display-keys", "scale", "texture", 1.04, 0.15, [(0.96, -0.11), (0.96, -0.06), (0.985, -0.06), (0.985, -0.11), (1.005, -0.11), (1.005, -0.06)], "scale"))
    else:
        out.append(stroke("platform-rib", "scale", "detail", 1.05, 0.2, [(SCALE_X0 + 0.12, SCALE_Z - 0.1), (SCALE_X0 + 0.12, SCALE_Z + 0.1)], "scale"))
    return out + machine_lines(scale, "plan")


def view_200(view):
    """🔭 1:200: the parts and one girth line on each cylinder that shows its shell."""
    out = drawn_parts(200, view)
    for bone, size, cx, cz, kind in CYLINDERS:
        s, rr = SIZES[size], SIZES[size]["R"]
        ym = DECK_Y1 + (s["y_k"] + s["y_s"]) / 2
        if view == "elevation" and bone in SCUFFS_E:
            out.append(stroke(f"{bone}-girth-weld", bone, "detail", 2 - (cz - rr) + 0.02, 0.25, el(bone, [(cx - rr, ym), (cx + rr, ym)]), mats(kind)[0]))
        if view == "front" and size == "12":
            out.append(stroke(f"{bone}-girth-weld", bone, "detail", 1 + cx + rr + 0.02, 0.25, [(cz - rr, ym), (cz + rr, ym)], mats(kind)[0]))
    if view == "elevation":
        out.append(stroke("machine-seam", "machine", "detail", 2 - (ROW_Z[0] - M_W / 2) + 0.02, 0.25, [(0.0, 0.19), (M_L, 0.19)], "machine"))
    return out


VIEWS = {
    50: (lambda: elevation_fine(50), lambda: front_fine(50), lambda: plan_fine(50)),
    100: (lambda: elevation_fine(100), lambda: front_fine(100), lambda: plan_fine(100)),
    200: (lambda: view_200("elevation"), lambda: view_200("front"), lambda: view_200("plan")),
    500: (lambda: drawn_parts(500, "elevation"), lambda: drawn_parts(500, "front"), lambda: drawn_parts(500, "plan")),
}
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

RHS40_KGM, RHS_RUNNER_KGM, CHAIN_KGM = 3.3, 8.0, 0.8
PALLET_KG = round(2 * PAL_X * RHS_RUNNER_KGM + (2 * PAL_X + 3 * 1.0) * RHS40_KGM + PAL_X * 1.0 * 0.004 * 7850 + 4 * (PAL_H - DECK_Y1) * RHS40_KGM + (2 * 0.92 + 4 * 0.60) * RHS40_KGM + 0.92 * CHAIN_KGM, 1)
SCALE_KG, HOSE_KG = 3.2, 0.25
MASS = round(PALLET_KG + 3 * 15.7 + 3 * 8.0 + SCALE_KG + 2 * HOSE_KG + MACHINE_KG, 1)
FILL_N = round(FILL_KG * G, 1)
STAND_N = round((S12["kg"] + FILL_KG) * G, 1)

MATERIALS = TX.materials()
REFERENCES = TX.references()


def mass(kg, cx, cy, reference):
    """⚖️ A point mass of a bone."""
    return {"kg": kg, "comX": r6(cx), "comY": r6(cy), "distribution": "point", "source": "authored-estimate", "reference": reference}


RUNNER_SECTION = {"areaM2": 0.00204, "secondMomentM4": 2.79e-06, "extremeFibreM": 0.05, "material": "galvanised-steel", "title": t("Two runners, hollow section 100 x 80 x 3 mm upright", "Zwei Kufen, Hohlprofil 100 x 80 x 3 mm hochkant")}
BONES = [
    {"id": "yard", "parent": None, "title": t("Yard ground", "Lagerplatz"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
    {"id": "scale", "parent": "yard", "title": t("Recovery scale: platform, feet, display on its cable", "Kältemittelwaage: Plattform, Füße, Anzeige am Kabel"), "x": SCALE_X0, "y": 0, "z": SCALE_Z, "angleDeg": 0, "lengthM": SCALE_A, "joint": {"type": "fixed"}, "mass": mass(SCALE_KG, SCALE_A / 2, 0.025, "recovery-scale")},
    {"id": "machine", "parent": "yard", "title": t("Recovery machine: housing, feet, handle, gauges and the two hose ports facing the scale", "Absauggerät: Gehäuse, Füße, Griff, Manometer und die zwei Schlauchanschlüsse zur Waage hin"), "x": MX0, "y": 0, "z": ROW_Z[0], "angleDeg": 0, "lengthM": M_L, "joint": {"type": "fixed"}, "mass": mass(MACHINE_KG, M_L / 2, 0.16, "recovery-machine")},
    {"id": "forks", "parent": "yard", "title": t("Fork arms of the forklift, lowered between the runners (carried by the truck, massless here)", "Gabelzinken des Staplers, zwischen den Kufen abgesenkt (vom Stapler getragen, hier masselos)"), "x": FORK_X0, "y": 0, "angleDeg": 0, "lengthM": r6(FORK_TIP - FORK_X0), "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.56}, "section": {"areaM2": 0.008, "secondMomentM4": 1.0667e-06, "extremeFibreM": 0.02, "material": "fork-steel", "title": t("Two blades 100 x 40 mm", "Zwei Zinken 100 x 40 mm")}},
    {"id": "lift", "parent": "yard", "title": t("Lift carrier (massless, the forks raising the pallet)", "Hubträger (masselos, die Gabel, die die Palette hebt)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.5}},
    {"id": "pallet", "parent": "lift", "title": t("Cylinder pallet: runners, deck, posts, rails and chain (axis from the closed rear to the chained front)", "Flaschenpalette: Kufen, Boden, Pfosten, Riegel und Kette (Achse von der geschlossenen Rückseite zur Kettenseite)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": PAL_X, "joint": {"type": "fixed"}, "mass": mass(PALLET_KG, PAL_X / 2, 0.30, "en-10219-2"), "section": RUNNER_SECTION},
]
for _b, _s, _cx, _cz, _kind in CYLINDERS:
    _S = SIZES[_s]
    _side = {ROW_Z[0]: ("right", "rechts"), ROW_Z[1]: ("middle", "Mitte"), ROW_Z[2]: ("left", "links")}[_cz]
    if _b == SERVICE:
        BONES.append({"id": "service-run", "parent": "pallet", "title": t("Way of the service cylinder out of the pallet (massless)", "Weg der Arbeitsflasche aus der Palette (masselos)"), "x": BONE_AT[_b][0], "y": DECK_Y1, "z": _cz, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.0}})
        BONES.append({"id": "service-rise", "parent": "service-run", "title": t("Rise of the service cylinder (massless, the carrying hand)", "Hub der Arbeitsflasche (masselos, die tragende Hand)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 0.8}})
        BONES.append({"id": _b, "parent": "service-rise", "title": t("Service cylinder 12.5 l, front row right: carried by the guard and set on the scale", "Arbeitsflasche 12,5 l, vordere Reihe rechts: am Schutzkragen getragen und auf die Waage gestellt"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": r6(2 * _S["R"]), "joint": {"type": "fixed"}, "mass": mass(_S["kg"], _S["R"], _S["H"] * 0.45, "recovery-cylinder-data")})
    else:
        BONES.append({"id": _b, "parent": "pallet", "title": t(f"Cylinder {_S['litres']} l, {'rear' if _s == '27' else 'front'} row {_side[0]}", f"Flasche {dez(_S['litres'])} l, {'hintere' if _s == '27' else 'vordere'} Reihe {_side[1]}"), "x": BONE_AT[_b][0], "y": DECK_Y1, "z": _cz, "angleDeg": 0, "lengthM": r6(2 * _S["R"]), "joint": {"type": "fixed"}, "mass": mass(_S["kg"], _S["R"], _S["H"] * 0.45, "recovery-cylinder-data")})
BONES += [
    {"id": "hose-run", "parent": "pallet", "title": t("Way of the hoses from the rear rail to the scale (massless)", "Weg der Schläuche vom hinteren Riegel zur Waage (masselos)"), "x": HOSE_X, "y": r6(HOSE_TOP - HOSE_LEG), "z": ROW_Z[0], "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -0.2, "maxM": 1.6}},
    {"id": "hose-rise", "parent": "hose-run", "title": t("Rise of the hoses (massless)", "Hub der Schläuche (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.5, "maxM": 0.8}},
    {"id": "hose-1", "parent": "hose-rise", "title": t("Hoses, first run from the valve ends (both hoses side by side)", "Schläuche, erster Strang ab den Ventilenden (beide Schläuche nebeneinander)"), "x": 0, "y": 0, "angleDeg": 90, "lengthM": HOSE_LEG, "joint": {"type": "revolute", "minDeg": -180, "maxDeg": 180}, "mass": mass(0.23, HOSE_LEG / 2, 0, "sae-j2196")},
    {"id": "hose-2", "parent": "hose-1", "title": t("Hoses, short middle run (over the rail or at the low point of the sag)", "Schläuche, kurzes Mittelstück (über dem Riegel oder im Tiefpunkt des Durchhangs)"), "x": HOSE_LEG, "y": 0, "angleDeg": -90, "lengthM": HOSE_GAP, "joint": {"type": "revolute", "minDeg": -180, "maxDeg": 180}, "mass": mass(0.04, HOSE_GAP / 2, 0, "sae-j2196")},
    {"id": "hose-3", "parent": "hose-2", "title": t("Hoses, last run to the machine ends", "Schläuche, letzter Strang zu den Maschinenenden"), "x": HOSE_GAP, "y": 0, "angleDeg": -90, "lengthM": HOSE_LEG, "joint": {"type": "revolute", "minDeg": -180, "maxDeg": 180}, "mass": mass(0.23, HOSE_LEG / 2, 0, "sae-j2196")},
]


def anchor(id_, bone, x, y, z, kind, en, de, **kw):
    """📍 One anchor."""
    a = {"id": id_, "bone": bone, "x": r6(x), "y": r6(y), "z": r6(z), "kind": kind, "title": t(en, de)}
    a.update(kw)
    return a


SUP = {"support": "contact", "normalDeg": 90, "frictionCoefficient": 0.5}
ANCHORS = []
for _n, _x, _z, _en, _de in (("rear-right", 0.05, -0.40, "rear end of the right runner", "hinteren Ende der rechten Kufe"), ("rear-left", 0.05, 0.40, "rear end of the left runner", "hinteren Ende der linken Kufe"), ("front-right", 0.63, -0.40, "front end of the right runner", "vorderen Ende der rechten Kufe"), ("front-left", 0.63, 0.40, "front end of the left runner", "vorderen Ende der linken Kufe")):
    ANCHORS.append(anchor(f"runner-{_n}", "pallet", _x, 0, _z, "support", f"Ground under the {_en}", f"Boden unter dem {_de}", footprintLengthM=0.1, footprintWidthM=0.08, **SUP))
ANCHORS.append(anchor("fork-right", "pallet", PAL_X / 2, DECK_Y0, -0.18, "support", "Right fork under the deck", "Rechte Gabelzinke unter dem Boden", footprintLengthM=0.6, footprintWidthM=0.1, **SUP))
ANCHORS.append(anchor("fork-left", "pallet", PAL_X / 2, DECK_Y0, 0.18, "support", "Left fork under the deck", "Linke Gabelzinke unter dem Boden", footprintLengthM=0.6, footprintWidthM=0.1, **SUP))
ANCHORS.append(anchor("scale-ground", "scale", SCALE_A / 2, 0, 0, "support", "Ground under the scale", "Boden unter der Waage", footprintLengthM=0.2, footprintWidthM=0.2, **SUP))
ANCHORS.append(anchor("machine-ground", "machine", M_L / 2, 0, 0, "support", "Ground under the recovery machine", "Boden unter dem Absauggerät", footprintLengthM=0.34, footprintWidthM=0.16, **SUP))
ANCHORS.append(anchor("hose-grip", "hose-2", HOSE_GAP / 2, 0, 0, "support", "Hand round both hoses at their middle", "Hand um beide Schläuche in ihrer Mitte", footprintLengthM=0.07, footprintWidthM=0.07, **SUP))
ANCHORS.append(anchor("hand-grip", SERVICE, S12["R"], S12["H"], 0, "support", "Hand in the guard hoop", "Hand im Bügel des Schutzkragens", footprintLengthM=0.09, footprintWidthM=0.016, **SUP))
ANCHORS.append(anchor("service-base", SERVICE, S12["R"], 0, 0, "support", "Foot ring of the service cylinder on the scale platform", "Fußring der Arbeitsflasche auf der Waagenplattform", footprintLengthM=0.2, footprintWidthM=0.2, **SUP))
ANCHORS.append(anchor("contents-centre", SERVICE, S12["R"], 0.17, 0, "load", "Centre of the recovered refrigerant", "Schwerpunkt des rückgewonnenen Kältemittels"))
ANCHORS.append(anchor("platform-centre", "scale", SCALE_A / 2, SCALE_H, 0, "load", "Centre of the scale platform", "Mitte der Waagenplattform"))
ANCHORS.append(anchor("valve-ports", SERVICE, S12["R"] + PORT_X1, PORT_Y, 0, "attachment", "Flare ports of the two valves", "Bördelanschlüsse der beiden Ventile"))
ANCHORS.append(anchor("machine-ports", "hose-3", HOSE_LEG, 0, 0, "attachment", "Hose ends at the recovery machine", "Schlauchenden an der Absauggeräteseite"))
ANCHORS.append(anchor("machine-inlets", "machine", -0.02, PORT_M_Y, 0, "attachment", "Hose ports of the recovery machine", "Schlauchanschlüsse des Absauggeräts"))

REGIONS = TX.regions()
REGION_IDS = [r["id"] for r in REGIONS]


def bind(level, sun=0.1):
    """🌬️ The thermal binding of one pose."""
    regions = {rid: {"exposedFraction": 1, "sunlitFraction": sun} for rid in REGION_IDS}
    regions["shells"] = {"exposedFraction": 0.75, "sunlitFraction": sun}
    regions["pallet"] = {"exposedFraction": 0.9, "sunlitFraction": sun, "contact": {"fraction": 0.05, "tempC": 10}}
    regions["scale"] = {"exposedFraction": 0.6, "sunlitFraction": sun, "contact": {"fraction": 0.1, "tempC": 10}}
    return {"operating": {"recovery": level}, "regions": regions, "emitters": {}}


GROUND = [a["id"] for a in ANCHORS if a["id"].startswith("runner-")] + ["scale-ground", "machine-ground"]
STAYS = ("scale-ground", "machine-ground")
PLACED = {"service-run": {"dx": ON_SCALE[0]}, "service-rise": {"dy": ON_SCALE[1]}}
HOSE_DX, HOSE_DY = r6(X12 - S12["R"] + ON_SCALE[0] + S12["R"] + PORT_X1 - HOSE_X), r6(SCALE_H + PORT_Y - (HOSE_TOP - HOSE_LEG))
HANGING = {"hose-1": {"angleDeg": r6(-90 - SAG_DEG)}, "hose-2": {"angleDeg": r6(90 + SAG_DEG)}, "hose-3": {"angleDeg": 180}}
HOSE_ON = {"hose-run": {"dx": HOSE_DX}, "hose-rise": {"dy": HOSE_DY}, "hose-1": {"angleDeg": r6(-90 - SAG_DEG)}, "hose-2": {"angleDeg": r6(90 + SAG_DEG)}, "hose-3": {"angleDeg": r6(90 + CLIMB_DEG)}}
HOSE_UP = {"hose-rise": {"dy": 0.5}}
HOSE_CARRIED = {"hose-run": {"dx": r6(HOSE_DX + 0.255)}, "hose-rise": {"dy": r6(HOSE_DY + 0.26)}, **HANGING}
HOSE_OFFERED = {"hose-run": {"dx": r6(HOSE_DX + 0.1)}, "hose-rise": {"dy": HOSE_DY}, **HANGING}
HOSE_ON_VALVES = {"hose-run": {"dx": HOSE_DX}, "hose-rise": {"dy": HOSE_DY}, **HANGING}


def load(id_, kind, en, de, anchor_id, newton, reference):
    """🧲 One vertical load."""
    return {"id": id_, "kind": kind, "title": t(en, de), "anchor": anchor_id, "fxN": 0, "fyN": -newton, "source": "authored-estimate", "reference": reference}


def pose(id_, bones, contacts, thermal, loads, key=False):
    """🧍 One named pose with its texts."""
    title, description = TX.POSE_TEXT[id_]
    p = {"id": id_, "title": title, "description": description, "bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": loads}
    if key:
        p["key"] = True
    return p


EMPTY_ON_SCALE = [load("cylinder-on-platform", "equipment", f"Empty cylinder on the platform, {S12['kg'] * G:.0f} N", f"Leere Flasche auf der Plattform, {S12['kg'] * G:.0f} N", "platform-centre", round(S12["kg"] * G, 1), "recovery-cylinder-data")]
FULL_ON_SCALE = [load("refrigerant", "carried", f"Recovered refrigerant, {FILL_KG:.0f} kg, {FILL_N:.0f} N", f"Rückgewonnenes Kältemittel, {FILL_KG:.0f} kg, {FILL_N:.0f} N", "contents-centre", FILL_N, "adr-p200"), load("cylinder-on-platform", "equipment", f"Filled cylinder on the platform, {STAND_N:.0f} N", f"Gefüllte Flasche auf der Plattform, {STAND_N:.0f} N", "platform-centre", STAND_N, "recovery-cylinder-data")]
POSES = [
    pose("stored", {}, GROUND, bind(0), []),
    pose("forks-contact", {"forks": {"dy": FORK_TOUCH}}, GROUND, bind(0), [], key=True),
    pose("lifted", {"lift": {"dy": LIFT_DY}, "forks": {"dy": r6(LIFT_DY + FORK_TOUCH)}}, ["fork-right", "fork-left", *STAYS], bind(0), []),
    pose("carried", {"service-run": {"dx": CARRY[0]}, "service-rise": {"dy": CARRY[1]}}, GROUND + ["hand-grip"], bind(0), []),
    pose("placed", PLACED, GROUND + ["service-base"], bind(0), EMPTY_ON_SCALE, key=True),
    pose("hoses-lifted", {**PLACED, **HOSE_UP}, GROUND + ["service-base", "hose-grip"], bind(0), EMPTY_ON_SCALE, key=True),
    pose("hoses-carried", {**PLACED, **HOSE_CARRIED}, GROUND + ["service-base", "hose-grip"], bind(0), EMPTY_ON_SCALE, key=True),
    pose("hoses-offered", {**PLACED, **HOSE_OFFERED}, GROUND + ["service-base", "hose-grip"], bind(0), EMPTY_ON_SCALE, key=True),
    pose("hoses-on-valves", {**PLACED, **HOSE_ON_VALVES}, GROUND + ["service-base", "hose-grip"], bind(0), EMPTY_ON_SCALE, key=True),
    pose("connected", {**PLACED, **HOSE_ON}, GROUND + ["service-base"], bind(0, 0), EMPTY_ON_SCALE),
    pose("reinstalled", {**PLACED, **HOSE_ON}, GROUND + ["service-base"], bind(1, 0), FULL_ON_SCALE),
]


def clip(id_, duration, keys, contacts, phases, events, tracks):
    """🎬 One clip with its texts."""
    title, description = TX.CLIP_TEXT[id_]
    return {"id": id_, "title": title, "description": description, "durationS": duration, "fps": 30, "loop": False, "rootMotion": "none", "keys": keys, "contacts": contacts, "phases": [{"id": i, "fromS": a, "toS": b, "title": TX.PHASE_TEXT[i]} for i, a, b in phases], "events": [{"t": at, "kind": kind, "title": TX.EVENT_TEXT[i], **({"target": target} if target else {})} for i, at, kind, target in events], "tracks": tracks}


CLIPS = [
    clip("lift", 6, [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "forks-contact", "ease": "in"}, {"t": 3, "pose": "lifted", "ease": "out", "bones": {"lift": {"dy": r6(LIFT_DY / 2)}, "forks": {"dy": r6(LIFT_DY / 2 + FORK_TOUCH)}}}, {"t": 5, "pose": "lifted", "ease": "linear"}, {"t": 6, "pose": "lifted", "ease": "smooth"}],
         [{"anchor": a, "fromS": 0, "toS": 1} for a in GROUND if a not in STAYS] + [{"anchor": a, "fromS": 0, "toS": 6} for a in STAYS] + [{"anchor": a, "fromS": 1, "toS": 6} for a in ("fork-right", "fork-left")],
         [("forks-in", 0, 1), ("raise", 1, 5), ("hold", 5, 6)], [("leaves-ground", 1, "contact-off", None)], []),
    clip("carry-to-scale", 18, [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 4, "pose": "carried", "ease": "smooth"}, {"t": 7, "pose": "placed", "ease": "linear"}, {"t": 8, "pose": "placed", "ease": "smooth"}, {"t": 10, "pose": "hoses-lifted", "ease": "linear"}, {"t": 10.3, "pose": "hoses-lifted", "ease": "smooth"}, {"t": 12.5, "pose": "hoses-carried", "ease": "smooth"}, {"t": 13.5, "pose": "hoses-offered", "ease": "smooth"}, {"t": 14.5, "pose": "hoses-on-valves", "ease": "linear"}, {"t": 14.8, "pose": "hoses-on-valves", "ease": "smooth"}, {"t": 17, "pose": "connected", "ease": "linear"}, {"t": 18, "pose": "connected", "ease": "smooth"}],
         [{"anchor": a, "fromS": 0, "toS": 18} for a in GROUND] + [{"anchor": "hand-grip", "fromS": 1, "toS": 7}, {"anchor": "service-base", "fromS": 7, "toS": 18}, {"anchor": "hose-grip", "fromS": 8, "toS": 17}],
         [("grip", 0, 1), ("carry", 1, 7), ("fetch-hoses", 7, 13.5), ("connect", 13.5, 18)], [("lifted-out", 1, "contact-off", None), ("set-down", 7, "contact-on", None), ("hoses-off-rail", 8, "contact-on", None), ("hoses-tight", 17, "contact-off", None)], []),
    clip("recovery", 30, [{"t": 0, "pose": "connected", "ease": "linear"}, {"t": 30, "pose": "reinstalled", "ease": "linear"}],
         [{"anchor": a, "fromS": 0, "toS": 30} for a in GROUND + ["service-base"]],
         [("valves-open", 0, 6), ("filling", 6, 26), ("eighty-percent", 26, 30)], [("machine-starts", 0, "operating", "recovery"), ("fill-limit", 26, "operating", "recovery")],
         [{"target": "operating:recovery", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 6, "v": 0.5}, {"t": 26, "v": 1}, {"t": 30, "v": 1}]}]),
]

THERMAL = {
    "environment": {"airTempC": 12, "meanRadiantTempC": 11, "skyTempC": 2, "groundTempC": 10, "relativeHumidity": 0.7, "windMS": 0.5, "windDirectionDeg": 0, "solarWM2": 150, "diffuseFraction": 0.8, "pressurePa": 101325},
    "passengers": [],
    "operating": [{"id": "recovery", "title": t("Refrigerant recovery", "Kältemittelrückgewinnung"), "levels": [{"v": 0, "title": t("Valves closed, cylinder at ambient temperature", "Ventile geschlossen, Flasche auf Umgebungstemperatur")}, {"v": 0.5, "title": t("Vapour recovery, cylinder lukewarm", "Dampfabsaugung, Flasche lauwarm")}, {"v": 1, "title": t("Liquid at about 38 degC condensing pressure runs in", "Flüssigkeit mit etwa 38 °C Verflüssigungsdruck läuft ein")}]}],
    "regions": REGIONS,
    "emitters": [],
    "assumptions": TX.THERMAL_ASSUMPTIONS,
}

STRUCTURE = {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": TX.structure_assumptions(PALLET_KG, SCALE_KG, HOSE_KG, MACHINE_KG, MASS, FILL_KG, FILL_N, STAND_N), "clinical": False}

TAG_IDS = ["component", "reclaimed", "used", "hvac", "cooling", "refrigeration", "pressure-vessel", "steel", "valve", "brass", "galvanised-steel", "pallet", "measuring", "carrying", "gas-cylinder", "refrigerant-recovery", "cylinder-pallet", "recovery-machine"]
NEW_TAGS = {"gas-cylinder": t("Gas cylinder", "Gasflasche"), "refrigerant-recovery": t("Refrigerant recovery", "Kältemittelrückgewinnung"), "cylinder-pallet": t("Cylinder pallet", "Flaschenpalette"), "recovery-machine": t("Recovery machine", "Absauggerät")}


def representation(scale):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[scale]
    elevation, front, plan = VIEWS[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": [], "geometry": {"elevation": elevation(), "front": front(), "plan": plan()}, "decisions": TX.DECISIONS[scale]}


def volume(scale):
    """🧊 The authored volume of one scale."""
    return {"status": "authored", "denominator": scale, "body": [body_solid(p) for p in PARTS[scale]], "thermal": thermal_solids(scale), "structure": structure_solids(scale), "decisions": TX.VOLUME_DECISIONS[scale]}


XS = [v for p in PARTS[50] if "x" in p for v in p["x"]]
ASSET = {
    "id": SLUG,
    "category": "components",
    "title": t("Used Refrigerant Recovery Cylinders", "Gebrauchte Kältemittel-Recyclingflaschen"),
    "summary": TX.summary(MASS, PALLET_KG),
    "tags": [{"id": i, "title": TAGS.get(i) or NEW_TAGS[i]} for i in TAG_IDS],
    "provenance": {"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES, "notes": TX.notes(MASS, PALLET_KG)},
    "dimensions": {"heightM": r6(HOSE_TOP + HOSE_R), "widthM": r6(MX0 + M_L - (FORK_X0 - 0.02)), "depthM": r6(2 * PAL_HZ), "massKg": MASS},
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
    print(f"[DEBUG] wrote {SLUG}: mass {MASS} kg, pallet {PALLET_KG} kg, sag {SAG_DEG} deg, climb {CLIMB_DEG} deg, hose end {HOSE_END_X}, machine from {MX0}, solids {[(s, len(PARTS[s])) for s in PARTS]}")
