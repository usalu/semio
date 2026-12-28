"""📚 The drawing set of `street-court-house`: every plan, section and elevation is the projection of the solids of its scale, lettered and dimensioned from the tables of the plan.
"""
import copy
import math

from kernel import CAP, PL, FIGURE_AT_MM, FIGURE_GAP_MM, LINE_GAP_MM, PENS, R, T, arc, centred, chain, dashed, label, metres, render, square_metres, stacked, stroke
from plan import *

NAME_MM = 2.5
AREA_MM = 1.8
OUTDOOR_MM = 2.2
NORTH_MM = 8.0
CHAIN_FIRST_MM = 10.0
CHAIN_PITCH_MM = 7.0
LEGEND_PITCH_MM = 2.8
STOREY_NUMBER = {GF: 0, FF: 1, SF: 2}
CUTS_X = (SECTION_B_X, SECTION_C_X)
WINDOW = (X_VERANDA - 1.0, PATH_Z0 - 1.0, X_TIP + 1.0, ZH + 3.0)
LEVEL_AT = {GF: (4.4, 0.75), FF: (0.4, -0.3), SF: (3.4, -0.3)}
BED_HEAD = {"bed-1": 0, "bed-2": 0, "bed-3": 1, "bed-4": 1, "guest-bed": 1, "main-bed": 0}
KAPPA = 0.5523


def height(v):
    """🔺 A level in metres above the finished ground floor with its sign."""
    if abs(v) < 5e-3:
        return "±0.00", "±0,00"
    en, de = metres(v)
    sign = "+" if v > 0 else "−"
    return sign + en, sign + de


def level(id, s, x, y, towards=1):
    """🔻 A level mark with its height above the finished ground floor; the mark runs from `x` towards +x or -x of the forward view and carries its figure above its line behind the triangle."""
    k = towards * s / 50
    en, de = height(y - F0)
    return [stroke(f"{id}-mark", [(x, y), (x + 1.1 * k, y)], s, pen=0.13), stroke(f"{id}-tri", [(x + 0.15 * k, y + 0.18 * abs(k)), (x + 0.3 * k, y), (x + 0.45 * k, y + 0.18 * abs(k))], s, closed=True, pen=0.13), label(f"{id}-text", x + 0.525 * k, y + FIGURE_GAP_MM * s / 1000, en, de, FIGURE_AT_MM[s], "start" if towards > 0 else "end")]


def plan_level(id, s, x, z, y):
    """🔻 The level mark of a plan: a small triangle standing on its tip with the height above the finished ground floor beside it."""
    u = s / 1000
    en, de = height(y - F0)
    return [stroke(f"{id}-tri", [(x - 1.2 * u, z + 1.8 * u), (x, z), (x + 1.2 * u, z + 1.8 * u)], s, closed=True, pen=0.13), label(f"{id}-text", x + 2.0 * u, z, en, de, FIGURE_AT_MM[s], "start")]


def north_arrow(s, x, z):
    """🧭 The north arrow, the same on every sheet: a circle of 8 mm about (`x`, `z`), one dart-shaped needle through its centre with one half filled, and the letter N outside the circle at the tip; north is +x, the street side."""
    u = s / 1000
    r = NORTH_MM / 2 * u
    ring = [(x + r * math.cos(2 * math.pi * i / 32), z + r * math.sin(2 * math.pi * i / 32)) for i in range(32)]
    tip, notch, w = (x + r, z), (x - 0.55 * r, z), 0.5 * r
    barb = x - 0.85 * r
    half = {"id": "north-arrow-half", "bone": "site", "role": "detail", "filled": True, "tone": 0.1, "z": 9001, "penMm": 0.13, "kind": "poly", "closed": True, "points": [[R(a), R(b)] for a, b in (tip, (barb, z + w), notch)]}
    return [stroke("north-arrow-ring", ring, s, closed=True, pen=0.18), stroke("north-arrow-needle", [tip, (barb, z + w), notch, (barb, z - w)], s, closed=True, pen=0.13), half, label("north-arrow-text", x + r + 1.0 * u, z - CAP * 2.5 * u / 2, "N", size=2.5, anchor="start")]


def margins(s, storey=None):
    """📐 Where the outer annotations of a plan stand: z of the three chains along the house (openings, partitions, overall) and x of the three chains across it, the first 10 mm from the outermost drawn element and 7 mm apart, and the centre of the north arrow at the top right of the sheet."""
    u = s / 1000
    ground = storey in (GF, None)
    z0 = (WINDOW[1] if ground else -ZH) - CHAIN_FIRST_MM * u
    x0 = (WINDOW[0] if ground else X_REAR) - CHAIN_FIRST_MM * u
    return [z0 - n * CHAIN_PITCH_MM * u for n in range(3)], [x0 - n * CHAIN_PITCH_MM * u for n in range(3)], (X_TIP - NORTH_MM * u, WINDOW[3] + NORTH_MM * u)


def frame_masks(s):
    """⬜ Four paper masks over the edge of the cropped ground, so that the surroundings of a plan end without a frame line."""
    w = 0.3 * s / 50
    x0, z0, x1, z1 = WINDOW
    bands = {"south": (x0 - w, x0 + w / 3, z0 - w, z1 + w), "north": (x1 - w / 3, x1 + w, z0 - w, z1 + w), "east": (x0 - w, x1 + w, z0 - w, z0 + w / 3), "west": (x0 - w, x1 + w, z1 - w / 3, z1 + w)}
    return [{"id": f"ground-edge-mask-{name}", "bone": "site", "role": "detail", "filled": True, "tone": 1.0, "z": 8980, "mask": True, "kind": "poly", "closed": True, "points": [[R(x), R(z)] for x, z in rect(*b)]} for name, b in bands.items()]


LETTERING_AT = {
    (FF, "family", 100): ((8.2, -0.6), False),
    (FF, "store", 100): ((3.4, 2.9), True),
    (SF, "shower", 50): ((1.17, -2.2), False),
    (SF, "shower", 100): ((1.17, -2.35), True),
    (SF, "dressing", 100): ((6.12, 2.95), True),
    (SF, "terrace", 200): ((-8.0, 1.0), False),
    (SF, "terrace", 500): ((-8.0, 1.0), False),
}


def room_notes(s, storey):
    """🏷️ The lettering of the rooms of a storey: at 1:50 and 1:100 the name with the area of its outline below, at 1:200 and 1:500 the room number with a legend of numbers, names and areas below the plan."""
    out = []
    u = s / 1000
    foot = margins(s, storey)[0][2]
    for n, r in enumerate(ROOMS[storey]):
        id, number = f"room-{r['id']}", f"{STOREY_NUMBER[storey]}{n + 1:02d}"
        (cx, cz), turn = LETTERING_AT.get((storey, r["id"], s), (r["at"], r["turn"]))
        if s >= 200:
            mx, mz = centre(r["outline"]) if s == 500 and len(r["outline"]) == 4 and r["use"] != "terrace" else (cx, cz)
            out.append(centred(f"{id}-number", s, mx, mz, number, turn=s == 500 and r["turn"]))
            aen, ade = square_metres(r["area"])
            out.append(label(f"{id}-legend", X_VERANDA, foot - (3.0 + (n + 2) * LEGEND_PITCH_MM) * u, f"{number} {r['en']} {aen}", f"{number} {r['de']} {ade}", anchor="start"))
            continue
        outdoor = r["use"] in ("terrace", "loggia")
        out += stacked(id, s, cx, cz, (r["en"], r["de"]), square_metres(r["area"]), OUTDOOR_MM if outdoor else NAME_MM, AREA_MM, turn)
    if s >= 200:
        out.append(label("room-legend-title", X_VERANDA, foot - (3.0 + LEGEND_PITCH_MM) * u, "Rooms", "Räume", anchor="start", bold=True))
    return out


def room_of(storey, id):
    """🔎 A room of a storey by its id."""
    return next(r for r in ROOMS[storey] if r["id"] == id)


def centre(ring):
    """🎯 The centre of the bounding box of a ring."""
    xs, zs = [p[0] for p in ring], [p[1] for p in ring]
    return ((min(xs) + max(xs)) / 2, (min(zs) + max(zs)) / 2)


def swing(id, s, p, q, hinge, towards, thick):
    """🚪 The symbol of a hinged door: the leaf opened by 90 degrees and its exact quarter circle, drawn from the wall face of the room it opens into."""
    h, e = (p, q) if hinge == "start" else (q, p)
    w = math.hypot(e[0] - h[0], e[1] - h[1])
    ux, uz = (e[0] - h[0]) / w, (e[1] - h[1]) / w
    nx, nz = -uz, ux
    if (towards[0] - h[0]) * nx + (towards[1] - h[1]) * nz < 0:
        nx, nz = -nx, -nz
    hx, hz = h[0] + nx * thick / 2, h[1] + nz * thick / 2
    tip, shut = (hx + nx * w, hz + nz * w), (hx + ux * w, hz + uz * w)
    c1 = (tip[0] + ux * w * KAPPA, tip[1] + uz * w * KAPPA)
    c2 = (shut[0] + nx * w * KAPPA, shut[1] + nz * w * KAPPA)
    f = lambda v: f"{R(v[0])} {R(v[1])}"
    return [stroke(f"swing-{id}-leaf", [(hx, hz), tip], s, pen=PENS[s]["detail"]), {"id": f"swing-{id}-arc", "bone": "site", "role": "detail", "filled": False, "tone": 0.1, "z": 9000, "penMm": 0.1, "kind": "path", "d": f"M {f(tip)} C {f(c1)} {f(c2)} {f(shut)}"}]


def door_notes(s, storey):
    """🚪 The swings of all hinged doors of a storey, and the outline of every window whose sill lies above the cut as a dashed mark in its wall."""
    out = []
    walls = partitions(storey)
    for o in of(INNER, storey):
        if o["kind"] != "door":
            continue
        p, q = o["line"]
        mx, mz = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
        thick = next(min(x1 - x0, z1 - z0) for x0, x1, z0, z1, _ in walls if x0 - 1e-9 <= mx <= x1 + 1e-9 and z0 - 1e-9 <= mz <= z1 + 1e-9)
        out += swing(o["id"], s, p, q, o["hinge"], centre(room_of(storey, o["into"])["outline"]), thick)
    if storey == GF:
        a, b = CUPBOARD_DOOR
        out += swing("stair-cupboard", s, (a, STAIR_Z0), (b, STAIR_Z0), "start", (a, STAIR_Z0 - 1.0), 0.0)
    cut = LEVEL[storey] + PLAN_CUT
    for o in of(FACADE, storey):
        p, q = door_line(o) if o["kind"] == "entry" else facade_line(o)
        if o["kind"] in ("door", "french", "entry"):
            out += swing(o["id"], s, p, q, o["hinge"], centre(room_of(storey, o["into"])["outline"]), T_WALL)
        elif o["y0"] > cut and o["wall"] != "front":
            along_x = WALL_AT[o["wall"]][0] == "x"
            at = WALL_AT[o["wall"]][1]
            a, b, h = o["a"], o["b"], T_WALL / 2
            ring = [(a, at - h), (b, at - h), (b, at + h), (a, at + h)] if along_x else [(at - h, a), (at + h, a), (at + h, b), (at - h, b)]
            out.append(dashed(f"{o['id']}-above", ring, s, 0.12, 0.08, closed=True, pen=0.1))
    return out


def ellipse(cx, cz, rx, rz, n=16):
    """⭕ Points of an ellipse."""
    return [(cx + rx * math.cos(2 * math.pi * i / n), cz + rz * math.sin(2 * math.pi * i / n)) for i in range(n)]


def near_side(box_, ring, sides):
    """🧲 The side of a box (0: low x, 1: high x, 2: low z, 3: high z) that lies nearest to the bounding box of its room."""
    xs, zs = [p[0] for p in ring], [p[1] for p in ring]
    gap = [box_[0] - min(xs), max(xs) - box_[1], box_[2] - min(zs), max(zs) - box_[3]]
    return min(sides, key=lambda i: gap[i])


def inset(box_, d, side=None, depth=None):
    """📥 A box shrunk by `d` on every side, or the strip of the given depth along one of its sides."""
    x0, x1, z0, z1 = box_
    if side is None:
        return [(x0 + d, z0 + d), (x1 - d, z0 + d), (x1 - d, z1 - d), (x0 + d, z1 - d)]
    if side == 0:
        return [(x0 + d, z0 + d), (x0 + d + depth, z0 + d), (x0 + d + depth, z1 - d), (x0 + d, z1 - d)]
    if side == 1:
        return [(x1 - d - depth, z0 + d), (x1 - d, z0 + d), (x1 - d, z1 - d), (x1 - d - depth, z1 - d)]
    if side == 2:
        return [(x0 + d, z0 + d), (x1 - d, z0 + d), (x1 - d, z0 + d + depth), (x0 + d, z0 + d + depth)]
    return [(x0 + d, z1 - d - depth), (x1 - d, z1 - d - depth), (x1 - d, z1 - d), (x0 + d, z1 - d)]


def fixture_notes(s, storey):
    """🛋️ The plan symbols of furniture and fittings on top of their boxes: pillows, basins, bowls, tubs, hobs, wardrobe diagonals, backrests and the dashed car; loose furniture that is no solid at the scale is drawn with its outline."""
    out = []
    pen = 0.1

    def draw(id, pts, closed=True):
        out.append(stroke(id, pts, s, closed=closed, pen=pen, tone=0.25))

    for f in of(FIXTURES, storey):
        b = x0, x1, z0, z1 = f["box"]
        id, kind = "symbol-" + f["id"], f["kind"]
        ring = room_of(storey, f["room"])["outline"]
        along_x = x1 - x0 >= z1 - z0
        cx, cz = (x0 + x1) / 2, (z0 + z1) / 2
        if s > 50 and f["solid"] and kind not in FIXED:
            draw(id + "-outline", rect(*b))
        if kind == "bed":
            head = BED_HEAD[f["id"]] if along_x else 2 + BED_HEAD[f["id"]]
            wide = (z1 - z0) if along_x else (x1 - x0)
            pillow = inset(b, 0.08, head, 0.4)
            if wide > 1.3:
                (ax, az), _, (bx, bz), _ = pillow
                mid = ((az + bz) / 2 if along_x else (ax + bx) / 2)
                draw(id + "-pillow-1", [(ax, az), (bx, az), (bx, mid - 0.04), (ax, mid - 0.04)] if along_x else [(ax, az), (mid - 0.04, az), (mid - 0.04, bz), (ax, bz)])
                draw(id + "-pillow-2", [(ax, mid + 0.04), (bx, mid + 0.04), (bx, bz), (ax, bz)] if along_x else [(mid + 0.04, az), (bx, az), (bx, bz), (mid + 0.04, bz)])
            else:
                draw(id + "-pillow", pillow)
            fold = inset(b, 0.0, head, 0.65)
            draw(id + "-fold", [fold[1], fold[2]] if head in (0,) else [fold[0], fold[3]] if head == 1 else [fold[3], fold[2]] if head == 2 else [fold[0], fold[1]], False)
        elif kind in ("wardrobe", "shaft") or f["id"] == "kitchen-tall":
            draw(id + "-diagonal-1", [(x0, z0), (x1, z1)], False)
            draw(id + "-diagonal-2", [(x0, z1), (x1, z0)], False)
        elif kind in ("shelf", "heat-pump"):
            draw(id + "-diagonal", [(x0, z0), (x1, z1)], False)
        elif kind == "kitchen-run":
            draw(id + "-sink", [(x0 + 1.0, z0 + 0.1), (x0 + 1.5, z0 + 0.1), (x0 + 1.5, z1 - 0.1), (x0 + 1.0, z1 - 0.1)])
            draw(id + "-drainer", [(x0 + 1.55, z0 + 0.1), (x0 + 1.95, z0 + 0.1), (x0 + 1.95, z1 - 0.1), (x0 + 1.55, z1 - 0.1)])
            for n, (dx, dz) in enumerate(((0.15, 0.15), (0.45, 0.15), (0.15, 0.45), (0.45, 0.45))):
                draw(f"{id}-hob-{n + 1}", ellipse(x1 - 1.4 + dx, z0 + dz, 0.09, 0.09, 12))
        elif kind == "toilet":
            side = near_side(b, ring, (0, 1) if along_x else (2, 3))
            draw(id + "-cistern", inset(b, 0.0, side, 0.18))
            off = 0.09 * (1 if side in (0, 2) else -1)
            draw(id + "-bowl", ellipse(cx + (off if along_x else 0), cz + (0 if along_x else off), (x1 - x0) / 2 - (0.11 if along_x else 0.04), (z1 - z0) / 2 - (0.04 if along_x else 0.11)))
        elif kind == "basin":
            n = 2 if max(x1 - x0, z1 - z0) > 1.1 else 1
            for i in range(n):
                t = (i + 0.5) / n
                draw(f"{id}-bowl-{i + 1}", ellipse(x0 + (x1 - x0) * (t if along_x else 0.5), z0 + (z1 - z0) * (0.5 if along_x else t), 0.2 if along_x else 0.15, 0.15 if along_x else 0.2, 12))
        elif kind == "bath":
            draw(id + "-tub", inset(b, 0.08))
            draw(id + "-drain", ellipse(x0 + 0.3 if along_x else cx, cz if along_x else z0 + 0.3, 0.04, 0.04, 8))
        elif kind == "shower":
            draw(id + "-diagonal-1", [(x0, z0), (x1, z1)], False)
            draw(id + "-diagonal-2", [(x0, z1), (x1, z0)], False)
        elif kind in ("washer", "tank"):
            draw(id + "-drum", ellipse(cx, cz, (x1 - x0) / 2 - 0.08, (z1 - z0) / 2 - 0.08))
        elif kind in ("sofa", "armchair"):
            side = near_side(b, ring, ((2, 3) if along_x else (0, 1)) if kind == "sofa" else (0, 1, 2, 3))
            draw(id + "-back", inset(b, 0.0, side, 0.2))
        elif kind == "car":
            out.append(dashed(id + "-outline", [(x0 + 0.3, z0), (x1 - 0.4, z0), (x1, z0 + 0.3), (x1, z1 - 0.3), (x1 - 0.4, z1), (x0 + 0.3, z1), (x0, z1 - 0.25), (x0, z0 + 0.25)], s, 0.2, 0.1, closed=True, pen=pen))
            out.append(dashed(id + "-cabin", [(x0 + 1.0, z0 + 0.15), (x1 - 1.5, z0 + 0.15), (x1 - 1.5, z1 - 0.15), (x0 + 1.0, z1 - 0.15)], s, 0.2, 0.1, closed=True, pen=pen))
    return out


def walking_line(id, s, pts, text=None):
    """🚶 The walking line of a stair: a dot at the lowest riser, the line along the flights and an arrow at the highest riser, so it always points up; `text` puts the word `up` at the dot."""
    (ax, az), (bx, bz) = pts[-2], pts[-1]
    length = math.hypot(bx - ax, bz - az)
    ux, uz = (bx - ax) / length, (bz - az) / length
    k = s / 50
    head = [(bx - 0.2 * k * ux - 0.1 * k * uz, bz - 0.2 * k * uz + 0.1 * k * ux), (bx, bz), (bx - 0.2 * k * ux + 0.1 * k * uz, bz - 0.2 * k * uz - 0.1 * k * ux)]
    out = [stroke(f"{id}-start", ellipse(*pts[0], 0.05 * k, 0.05 * k, 10), s, closed=True, pen=0.13), stroke(f"{id}-line", pts, s, pen=0.13), stroke(f"{id}-head", head, s, pen=0.13)]
    if text and s <= 100:
        out.append(label(f"{id}-text", text[0], text[1], "up", "auf", FIGURE_AT_MM[s]))
    return out


def stair_notes(s, storey):
    """🪜 The stair symbols of a storey. The dog-leg stair: the walking line from the dot at its lowest riser over the half landing to the arrow at its highest riser, one diagonal break line where the plan cuts the flight that leaves upwards, and on the ground floor the treads above the cut dashed (on the upper floors the stair from below shows there). The court stair on the second floor in the same way."""
    out = []
    u = s / 1000
    up = (CORE_X1 + SPINE_X1) / 2
    down = (CORE_X0 + SPINE_X0) / 2
    turn = STAIR_ZL + 0.3
    text = None if storey == SF else (up - 0.35, STAIR_Z0 - 0.3 - CAP * FIGURE_AT_MM[s] * u)
    out += walking_line("stair", s, [(up, STAIR_Z0), (up, turn), (down, turn), (down, STAIR_Z0 + 0.12)], text)
    if storey != SF:
        cut = STAIR_Z0 + (PLAN_CUT / RISE - 1) * GOING + GOING / 2
        out.append(stroke("stair-break", [(SPINE_X1, cut - 0.2), (CORE_X1, cut + 0.2)], s, pen=0.13))
        if storey == GF and s <= 200:
            for i in range(int(PLAN_CUT / RISE), RISERS // 2):
                z = STAIR_Z0 + GOING * i
                out.append(dashed(f"stair-above-{i + 1}", [(SPINE_X1, z), (CORE_X1, z)], s, 0.12, 0.08, pen=0.1))
            out.append(dashed("stair-above-landing", [(CORE_X1, STAIR_ZL), (CORE_X0, STAIR_ZL)], s, 0.12, 0.08, pen=0.1))
            for i in range(RISERS // 2 - 1):
                z = STAIR_ZL - GOING * (i + 1)
                out.append(dashed(f"stair-above-upper-{i + 1}", [(CORE_X0, z), (SPINE_X0, z)], s, 0.12, 0.08, pen=0.1))
    if storey == SF:
        out += court_stair_notes(s, True)
    return out


def court_stair_notes(s, cut):
    """🪜 The symbol of the outer stair to the court: walking line from the terrace to the roof; in the plan of the second floor with its break line and the treads above the cut dashed."""
    out = []
    xo, xi = (OUT_X0 + OUT_XM0) / 2, (OUT_XM1 + OUT_X1) / 2
    turn = OUT_Z_LAND - 0.55
    out += walking_line("court-stair", s, [(xo, OUT_Z_FOOT), (xo, turn), (xi, turn), (xi, OUT_Z_FOOT - 0.12)], (xo, OUT_Z_FOOT + 0.25) if cut else None)
    if not cut:
        for name, x0, x1, foot, way in (("lower", OUT_X0, OUT_XM0, OUT_Z_FOOT, -1), ("upper", OUT_XM1, OUT_X1, OUT_Z_LAND, 1)):
            out += [stroke(f"court-stair-{name}-{i + 1}", [(x0, foot + way * GOING * i), (x1, foot + way * GOING * i)], s, pen=0.1) for i in range(RISERS // 2 if s <= 200 else 0)]
        return out
    first = int((PLAN_CUT - (TERRACE - F2)) / RISE)
    at = OUT_Z_FOOT - (first - 1) * GOING - GOING / 2
    out.append(stroke("court-stair-break", [(OUT_X0, at + 0.2), (OUT_XM0, at - 0.2)], s, pen=0.13))
    if s <= 200:
        for i in range(first, RISERS // 2):
            z = OUT_Z_FOOT - GOING * i
            out.append(dashed(f"court-stair-above-{i + 1}", [(OUT_X0, z), (OUT_XM0, z)], s, 0.12, 0.08, pen=0.1))
        out.append(dashed("court-stair-above", [(OUT_X0, OUT_Z_LAND), (OUT_X0, -ZI), (OUT_X1, -ZI), (OUT_X1, OUT_Z_FOOT), (X_TOP_REAR, OUT_Z_FOOT), (X_TOP_REAR, OUT_Z_HEAD), (OUT_XM1, OUT_Z_HEAD), (OUT_XM1, OUT_Z_LAND)], s, 0.12, 0.08, pen=0.1))
        for i in range(RISERS // 2):
            z = OUT_Z_LAND + GOING * i
            out.append(dashed(f"court-stair-above-upper-{i + 1}", [(OUT_XM1, z), (OUT_X1, z)], s, 0.12, 0.08, pen=0.1))
    return out


def wall_stops(storey, along, probe):
    """📏 The faces of the partitions that a line across them meets: the stops of the partition chain."""
    out = set()
    for x0, x1, z0, z1, way in partitions(storey):
        if way == "z" and along == "x" and z0 - 1e-9 <= probe <= z1 + 1e-9:
            out |= {x0, x1}
        if way == "x" and along == "z" and x0 - 1e-9 <= probe <= x1 + 1e-9:
            out |= {z0, z1}
    return out


def plan_notes(s, storey):
    """🗒️ The annotations of a floor plan: rooms, door swings, furniture symbols, the stair, the outline of what hangs above, three dimension chains on two sides (openings, partitions, overall), the level and the north arrow."""
    f = LEVEL[storey]
    out = room_notes(s, storey)
    if s <= 100:
        out += door_notes(s, storey) + fixture_notes(s, storey)
    out += stair_notes(s, storey)
    k = s / 50
    if storey == GF:
        out += frame_masks(s)
        if s <= 100:
            for id, x, z, en, de in (("veranda", -11.5, 2.6, "Veranda", "Veranda"), ("forecourt", 12.0, -1.0, "Forecourt", "Vorplatz"), ("path", 5.0, (PATH_Z0 + PATH_Z1) / 2, "Path", "Weg"), ("lawn", 2.0, ZH + 1.7, "Lawn", "Rasen")):
                if id == "veranda":
                    out.append({"id": "site-veranda-mask", "bone": "site", "role": "detail", "filled": True, "tone": 1.0, "z": 8990, "mask": True, "kind": "poly", "closed": True, "points": [[R(a), R(b)] for a, b in rect(x - 0.5 * k, x + 0.5 * k, z - 0.16 * k, z + 0.16 * k)]})
                out.append(centred(f"site-{id}", s, x, z, en, de, size=OUTDOOR_MM))
    if storey != SF:
        out.append(dashed("overhead-cantilever", [(X_FRONT, -ZH), (X_TIP, -ZH), (X_TIP, ZH), (X_FRONT, ZH)], s, 0.25, 0.15, pen=0.13))
    along_z, across_x, north_at = margins(s, storey)
    top = storey == SF
    ends_x = [X_REAR, X_TOP_REAR, X_FRONT, X_TIP] if top else [X_REAR, X_FRONT]
    out += chain("dim-length", s, ends_x, along_z[2], avoid=CUTS_X)
    out += chain("dim-width", s, [-ZH, ZH], across_x[2], False, avoid=(SECTION_A_Z,))
    if s <= 100:
        x0, x1 = FOOTPRINT[storey]
        east = {X_TOP_REAR if top else X_REAR, X_TIP if top else X_FRONT}
        for o in of(FACADE, storey):
            if o["wall"] == "east" and o["room"] != "loggia":
                east |= {o["a"], o["b"]}
        out += chain("dim-openings-length", s, sorted(east), along_z[0], avoid=CUTS_X)
        out += chain("dim-walls-length", s, sorted({min(ends_x), x0, x1, max(ends_x)} | wall_stops(storey, "x", -ZI + 0.5)), along_z[1], avoid=CUTS_X)
        south = {-ZH, ZH}
        for o in of(FACADE, storey):
            if o["wall"] in ("south", "top-south"):
                south |= {o["a"], o["b"]}
        out += chain("dim-openings-width", s, sorted(south), across_x[0], False, avoid=(SECTION_A_Z,))
        out += chain("dim-walls-width", s, sorted({-ZH, -ZI, ZI, ZH} | wall_stops(storey, "z", x0 + 0.5)), across_x[1], False, avoid=(SECTION_A_Z,))
    if s <= 200:
        out += plan_level("floor-level", s, *LEVEL_AT[storey], f)
    out += north_arrow(s, *north_at)
    return out


def court_lines(s):
    """🏀 The markings of the basketball half-court on the roof, the hoop at the street end."""
    out = []
    x0, x1, zc = COURT_X0 + 0.6, COURT_X1 - 0.6, ZI - 0.15
    ring = x1 - 1.575
    out.append(stroke("court-boundary", [(x0, -zc), (x1, -zc), (x1, zc), (x0, zc)], s, closed=True, pen=0.18))
    out.append(stroke("court-key", [(x1, -2.45), (x1 - 5.8, -2.45), (x1 - 5.8, 2.45), (x1, 2.45)], s, pen=0.18))
    out.append(stroke("court-free-throw-circle", arc(x1 - 5.8, 0, 1.8, 90, 270, 16), s, pen=0.18))
    out.append(stroke("court-arc", [(x1, -3.9)] + arc(ring, 0, 3.9, 270, 90, 20) + [(x1, 3.9)], s, pen=0.18))
    out.append(stroke("court-no-charge", arc(ring, 0, 1.25, 270, 90, 12), s, pen=0.18))
    return out


def roof_notes(s):
    """🗒️ The annotations of the roof plan: the court named beside the roof (its net fills the court itself), the roof terrace, the stair to the court, the levels, the chains and north."""
    out = court_lines(s) + frame_masks(s) + court_stair_notes(s, False)
    u = s / 1000
    along_z, across_x, north_at = margins(s)
    width, length = metres(2 * ZI), metres(COURT_X1 - COURT_X0)
    out += stacked("court", s, 6.5, ZH + 1.6, ("Sports court", "Sportplatz"), tuple(f"{l} × {w} m" for l, w in zip(length, width)), OUTDOOR_MM, AREA_MM)
    terrace = room_of(SF, "terrace")
    out += stacked("terrace", s, *terrace["at"], (terrace["en"], terrace["de"]), square_metres(terrace["area"]), OUTDOOR_MM, AREA_MM)
    if s <= 200:
        out += plan_level("terrace-level", s, -9.2, 0.6, TERRACE)
        out += plan_level("roof-level", s, -4.6, -2.4, RF)
    out += chain("dim-court", s, [X_REAR, X_TOP_REAR, COURT_X0, X_TIP], along_z[0], avoid=CUTS_X)
    out += chain("dim-length", s, [X_REAR, X_TIP], along_z[1], avoid=CUTS_X)
    out += chain("dim-court-width", s, [-ZH, -ZI, ZI, ZH], across_x[0], False, avoid=(SECTION_A_Z,))
    out += chain("dim-width", s, [-ZH, ZH], across_x[1], False, avoid=(SECTION_A_Z,))
    out += north_arrow(s, *north_at)
    return out


def site_notes(s):
    """🗒️ The annotations of the site plan: the name of the house, plot, street, garden, access, levels, chains and north."""
    out = [stroke("plot-boundary", [(PLOT_X0, -PLOT_ZH), (X_STREET, -PLOT_ZH), (X_STREET, PLOT_ZH), (PLOT_X0, PLOT_ZH)], s, closed=True, pen=0.25)]
    out.append(stroke("site-access", [(15.6, 0.95), (10.6, 0.95)], s, pen=0.25))
    out.append(stroke("site-access-head", [(11.6, 1.65), (10.6, 0.95), (11.6, 0.25)], s, pen=0.25))
    u = s / 1000
    out.append(label("site-name", PLOT_X0, PLOT_ZH + 1.5 * u, "Street House with Rooftop Court", "Stadthaus mit Dachsportfeld", size=2.5, anchor="start", bold=True))
    out.append(centred("site-garden", s, -17.5, 3.0, "Garden", "Garten"))
    out.append(centred("site-garden-level", s, -17.5, -3.0, *height(-F0)))
    out.append(centred("site-street", s, (X_KERB + PLOT_X1) / 2, -4.5, "Street", "Strasse", turn=True))
    out.append(centred("site-street-level", s, (X_KERB + PLOT_X1) / 2, 5.5, *height(-F0), turn=True))
    out.append(centred("site-terrace-level", s, -8.9, 2.0, *height(TERRACE - F0), turn=True))
    out.append(centred("site-roof-level", s, -3.4, -2.2, *height(RF - F0)))
    out += chain("dim-plot-length", s, [PLOT_X0, X_VERANDA, X_REAR, X_FRONT, X_STREET], -PLOT_ZH - 3.0)
    out += chain("dim-plot-width", s, [-PLOT_ZH, -ZH, ZH, PLOT_ZH], PLOT_X0 - 3.0, False)
    out += north_arrow(s, PLOT_X1 - NORTH_MM * s / 1000, PLOT_ZH + NORTH_MM * s / 1000)
    return out


def ground_notes(s, front):
    """🌱 The ground of an elevation: one heavy line that follows the terrain (the kerb and the carriageway in the side elevations) and a hatched strip of 0.4 m below it."""
    if front:
        line = [(-PLOT_ZH, 0.0), (PLOT_ZH, 0.0)]
    else:
        line = [(X_VERANDA - 4.0, 0.0), (X_KERB, 0.0), (X_KERB + 0.15, -0.12), (PLOT_X1, -0.12)]
    strip = {"id": "ground-strip", "bone": "site", "role": "ground", "filled": True, "tone": 0.7, "material": "soil", "hatch": "soil", "penMm": 0.1, "z": 8000, "kind": "poly", "closed": True, "points": [[R(x), R(y)] for x, y in line + [(x, y - 0.4) for x, y in reversed(line)]]}
    return ([strip] if s <= 100 else []) + [stroke("ground-line", line, s, pen=PENS[s]["ground"], tone=0.0)]


def height_notes(s, front, mirror=False, storeys=False):
    """🗒️ The heights of a section or an elevation: level marks of the floors, the court and the crown of the pipes on one side, on the other the chains of the heights above the ground at the entrance (the storey heights in a section, parapet and fence in an elevation, and the overall height)."""
    out = [] if storeys else ground_notes(s, front)
    k = s / 50
    top = RF + FENCE_H
    marks, towards, chains = (PLOT_ZH + 0.3 * k, 1, -PLOT_ZH) if front else (X_VERANDA - 1.0 - 0.2 * k, -1, X_TIP + 0.4)
    for n, y in enumerate((F0, F1, F2, RF, top) if s <= 200 else (F0, RF, top)):
        out += level(f"level-{n + 1}", s, marks, y, towards)
    if s <= 200:
        out += chain("dim-heights", s, [F0, F1, F2, RF, top] if storeys else [0.0, PARAPET, top], chains - towards * 0.35 * k, False, mirror)
    out += chain("dim-height", s, [0.0, top], chains - towards * (0.7 if s <= 200 else 0.35) * k, False, mirror)
    return out


def flush(parts, sides=("east", "west", "south", "north", "top-south", "front")):
    """🪞 The parts as an elevation shows them: one concrete face per side, without the layers behind it and the butt joints of the skins at the corners and over the soffit; `sides` limits this to the faces a section looks at."""
    out = []
    whole = len(sides) > 1
    for p in parts:
        name = p.id.removeprefix("wall-")
        side = next((v for v in sides if name in (f"{v}-outer-skin", f"{v}-wall", f"{v}-bottom")), None) if p.id.startswith("wall-") else None
        if whole and (p.id in ("cantilever-soffit-skin", "wall-front-top") or name != p.id and p.layer in ("eps", "inner-skin") and p.mat != "skin"):
            continue
        if side:
            p, half = copy.copy(p), ZH - (RELIEF if name.endswith("outer-skin") else 0.0)
            if name == "front-bottom":
                p.poly, p.holes = [(SOFFIT, -half), (PARAPET, -half), (PARAPET, half), (SOFFIT, half)], [[(F2, -ZI), (F2, ZI), (CEILING, ZI), (CEILING, -ZI)]]
            else:
                i = PL[p.axis].index("y")
                reach = max(abs(q[1 - i]) for q in p.poly)
                wide = lambda v: math.copysign(half, v) if p.axis == "x" and abs(v) == reach else v
                low = lambda v: SOFFIT if whole and abs(v - Y_BRIDGE) < 1e-9 else v
                p.poly = [tuple(low(v) if k == i else wide(v) for k, v in enumerate(q)) for q in p.poly]
        out.append(p)
    return out


def drawings_of(parts, s):
    """📚 The architectural drawing set of a scale, every drawing derived from the solids of that scale."""
    out = []

    def add(id, kind, en, de, view, facing="forward", plane=None, mark=None, storey=None, notes=(), keep=None, context="drawing", window=None, buried=()):
        d = {"id": id, "kind": kind, "title": T(en, de), "viewpoint": view, "facing": facing}
        if plane is not None:
            d["section"] = {"plane": plane, "label": T(*mark) if isinstance(mark, tuple) else T(mark, mark)}
        if storey:
            d["storey"] = storey
        d["geometry"] = render([p for p in (flush(parts) if context == "elevation" else flush(parts, ("north",)) if id == "section-c" else parts) if keep is None or keep(p)], view, s, facing, plane, context, window, buried) + list(notes)
        out.append(d)

    if s == 500:
        add("site-plan", "site-plan", "Site plan", "Lageplan", "plan", notes=site_notes(s))
    marks = {GF: ("GF", "EG"), FF: ("1F", "1.OG"), SF: ("2F", "2.OG")}
    names = {GF: ("Ground floor plan", "Grundriss Erdgeschoss"), FF: ("First floor plan", "Grundriss 1. Obergeschoss"), SF: ("Second floor plan", "Grundriss 2. Obergeschoss")}
    for storey, f in LEVEL.items():
        keep = (lambda p: True) if storey == GF else (lambda p, f=f: p.cls == "stair" or (p.cls not in ("terrain", "veranda", "footing") and p.rng("y")[1] >= f - 0.5))
        add(f"{storey}-plan", "floor-plan", *names[storey], "plan", plane=R(f + PLAN_CUT), mark=marks[storey], storey=storey, notes=plan_notes(s, storey), keep=keep, context="plan", window=WINDOW)
    if s <= 200:
        add("roof-plan", "roof-plan", "Roof plan", "Dachaufsicht", "plan", notes=roof_notes(s), keep=lambda p: p.cls not in ("terrain", "veranda", "footing") or p.rng("x")[1] > WINDOW[0], window=WINDOW)
    add("section-a", "section", "Section A-A", "Schnitt A-A", "elevation", plane=SECTION_A_Z, mark="A-A", notes=height_notes(s, False, storeys=True))
    if s <= 200:
        add("section-b", "section", "Section B-B (stair)", "Schnitt B-B (Treppe)", "front", plane=SECTION_B_X, mark="B-B", notes=height_notes(s, True, storeys=True))
        add("section-c", "section", "Section C-C (cantilever)", "Schnitt C-C (Auskragung)", "front", plane=SECTION_C_X, mark="C-C", notes=height_notes(s, True, storeys=True), keep=lambda p: p.cls != "footing", buried=((-1e6, 1e6, 0.0),))
    side = dict(context="elevation", buried=((-1e6, 1e6, 0.0),))
    add("east-elevation", "elevation", "East elevation", "Ansicht Ost", "elevation", notes=height_notes(s, False), **side)
    add("west-elevation", "elevation", "West elevation", "Ansicht West", "elevation", "reverse", notes=height_notes(s, False, True), **side)
    add("north-elevation", "elevation", "North elevation (street)", "Ansicht Nord (Strasse)", "front", notes=height_notes(s, True), context="elevation", buried=((-1e6, 1e6, 0.0),))
    add("south-elevation", "elevation", "South elevation (garden)", "Ansicht Süd (Garten)", "front", "reverse", notes=height_notes(s, True, True), context="elevation", buried=((-1e6, 1e6, 0.0),))
    return out
