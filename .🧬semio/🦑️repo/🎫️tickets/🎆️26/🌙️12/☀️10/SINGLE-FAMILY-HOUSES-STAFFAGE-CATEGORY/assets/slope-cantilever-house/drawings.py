"""📐️ The architectural drawing set of the house per scale: floor plans, roof plan, sections, elevations and site plan (python3, stdlib only).

Every drawing is derived from the prisms of its scale: what the plane cuts is a cut shape with the hatch of its material, what lies beyond is painted far to near, and the annotations (door swings, stair arrows, fittings, dimension chains, north arrow, contours) are strokes on top, the room names with areas, the levels and the dimension figures are text shapes in both languages; the cut-line markers of the sections and floor plans are drawn by the product from the section planes of the set.
"""
import math
import model as M
from kernel import VIEW, NEAR, Prism, cut, nearest, project, rect, rings_shape, rnd

LEVEL = {50: 0, 100: 1, 200: 2, 500: 3}
LETTER = {50: 2.5, 100: 2.5, 200: 2.2, 500: 1.8}
"""🔠️ Cap height of the lettering per scale, paper millimetres."""

SECTION_PEN = {50: 0.5, 100: 0.35, 200: 0.25, 500: 0.18}
"""🖋️ The heavy pen of cut elements per scale, paper millimetres."""

SECTION_A, SECTION_B, SECTION_C = -2.0, -1.3, 5.0
"""✂️ The cut planes: A-A lengthwise at z through the stair and the cantilever, B-B across at x through the head of the stair, the hall and the cellar, C-C across at x through the cantilever, the swing terrace and the pool."""

ZERO = M.Y_GROUND
"""🎚️ The level the drawings call ±0.00: the finished ground floor."""

ROOMS = {
    "cellar": [(1, "Technical room", "Technikraum", (-5.2, 1.0), 17.6, False), (2, "Storeroom", "Abstellraum", (-5.2, -0.55), 18.7, False)],
    "ground-floor": [(3, "Entrance hall", "Eingangshalle", (-5.2, 0.9), 37.4, False), (4, "Bedroom", "Schlafzimmer", (-3.5, 3.75), 14.4, False), (5, "Shower room", "Duschbad", (-5.03, 5.3), 5.9, True), (6, "Master bedroom", "Elternzimmer", (-2.6, 7.6), 16.4, False), (7, "Bath", "Bad", (-5.05, 8.35), 4.6, False), (8, "Corridor", "Flur", (-7.0, 6.9), 9.3, False)],
    "upper-floor": [(9, "Living, dining, kitchen", "Wohnen, Essen, Kochen", (2.4, -0.9), 47.5, False), (10, "Study", "Arbeitszimmer", (-5.6, 0.9), 13.6, False), (11, "Shower room", "Duschbad", (-3.62, 1.25), 4.5, True), (12, "Landing", "Flur", (-2.6, -0.4), 4.7, False), (13, "Loggia", "Loggia", (8.75, 0.3), 12.5, False)],
}
"""🚪️ Room number, name in English and German, label anchor (x, z), net area in m2 and whether the label of a narrow room stands upright, per storey."""

DOORS = {
    "cellar": [((-3.0, 0.15), (-2.1, 0.15), (-3.0, 1.05))],
    "ground-floor": [((-0.4, 0.3), (-0.4, 1.3), (-1.4, 0.3)), ((-7.45, 2.85), (-6.55, 2.85), (-7.45, 3.75)), ((-1.6, 2.85), (-2.5, 2.85), (-1.6, 3.75)), ((-4.6, 3.2), (-4.6, 4.1), (-5.5, 3.2)), ((-4.6, 7.0), (-4.6, 7.9), (-5.5, 7.0))],
    "upper-floor": [((-4.15, -0.3), (-4.15, -1.2), (-5.05, -0.3)), ((-3.0, 0.6), (-2.1, 0.6), (-3.0, 1.5))],
}
"""🚪️ Door swings per storey in plan (x, z): hinge, closed end of the leaf, open end of the leaf."""

FITTINGS = {
    "cellar": [("heat-pump", (-7.3, -6.5, 1.6, 2.4)), ("buffer-tank", (-6.2, -5.5, 1.7, 2.4)), ("pool-filter", (-4.9, -4.1, 1.8, 2.5)), ("shelf", (-7.5, -7.0, -1.4, -0.1))],
    "ground-floor": [("bed", (-3.3, -1.7, 4.4, 6.4)), ("wardrobe", (-4.45, -3.85, 4.3, 6.4)), ("master-bed", (-3.3, -1.5, 8.6, 10.6)), ("master-wardrobe", (-4.45, -3.85, 8.1, 9.35)), ("shower", (-6.25, -5.35, 5.0, 6.4)), ("basin", (-6.25, -5.8, 4.2, 4.8)), ("toilet", (-6.25, -5.7, 2.95, 3.35)), ("bathtub", (-6.25, -5.5, 7.6, 9.3)), ("master-basin", (-6.25, -5.8, 6.7, 7.3)), ("master-toilet", (-5.2, -4.65, 8.75, 9.15)), ("hall-bench", (-7.5, -7.05, 0.2, 2.2))],
    "upper-floor": [("sink", (1.0, 1.6, 2.1, 2.5)), ("hob", (2.4, 3.2, 2.05, 2.5)), ("dining-table", (-1.0, -0.1, -0.4, 1.6)), ("sofa", (5.0, 7.2, -2.5, -1.6)), ("sofa-end", (6.3, 7.2, -1.6, -0.5)), ("coffee-table", (5.2, 6.0, -0.9, -0.3)), ("desk", (-7.5, -6.8, -0.2, 1.4)), ("day-bed", (-6.4, -4.4, 1.7, 2.6)), ("shower", (-2.65, -1.75, 1.7, 2.6)), ("toilet", (-4.0, -3.45, 2.05, 2.45)), ("basin", (-2.35, -1.75, 0.8, 1.3))],
}
"""🛁️ Fittings and furniture per storey as plan rectangles (x0, x1, z0, z1), drawn at 1:50 and 1:100."""

TEXTS = []
"""🔤️ The `text` shapes of the drawing being lettered, collected by `letter` and taken by `render`."""

PAPER = [50]
"""📄️ The scale of the drawing being lettered, which turns a lettering height in metres into paper millimetres."""

REVERSE = [False]
"""🪞️ Whether the drawing being lettered is a reverse view, which the product mirrors: upright figures are then set on the far side of their chain so they stay clear of it on paper."""


def letter(name, en, x, y, height, anchor="start", de=None, weight=None, rotation=None):
    """🔡️ One `text` shape with its baseline anchor at (x, y) of the forward view, the given height in metres and an optional counter-clockwise rotation in degrees; German figures take the decimal comma unless `de` is given."""
    item = {"kind": "text", "id": f"{name}-{len(TEXTS) + 1}", "x": rnd(x), "y": rnd(y), "text": {"en": en, "de": en.replace(".", ",") if de is None else de}, "sizeMm": round(height * 1000 / PAPER[0], 2)}
    if anchor != "start":
        item["anchor"] = anchor
    if weight:
        item["weight"] = weight
    if rotation:
        item["rotationDeg"] = rotation
    TEXTS.append(item)


def text_width(text, height):
    """📏️ The estimated width of a lettering of the given height."""
    return len(text) * 0.58 * height


def figure(length):
    """🔢️ A dimension figure in metres: two decimals at 1:50 and 1:100, plain metres without trailing zeros from 1:200."""
    return f"{length:.2f}" if PAPER[0] <= 100 else f"{length:.2f}".rstrip("0").rstrip(".")


def level_figure(y):
    """🎚️ A level against ±0.00 in metres with sign and two decimals."""
    return ("±" if abs(y - ZERO) < 1e-9 else ("+" if y > ZERO else "−")) + f"{abs(y - ZERO):.2f}"


def strokes_shape(id, strokes, z, role="detail", pen=None, bone="house"):
    """〰️ Open strokes as one unfilled path shape."""
    d = " ".join("M " + " L ".join(f"{rnd(px)} {rnd(py)}" for px, py in stroke) for stroke in strokes if len(stroke) > 1)
    shape = {"id": id, "bone": bone, "role": role, "z": z, "filled": False, "tone": 0.15, "kind": "path", "d": d}
    if pen:
        shape["penMm"] = pen
    return shape


def arc(centre, start, end, steps=12):
    """🌙️ A circular arc about `centre` from `start` to `end` the short way."""
    a0 = math.atan2(start[1] - centre[1], start[0] - centre[0])
    a1 = math.atan2(end[1] - centre[1], end[0] - centre[0])
    while a1 - a0 > math.pi:
        a1 -= 2 * math.pi
    while a1 - a0 < -math.pi:
        a1 += 2 * math.pi
    radius = math.dist(centre, start)
    return [(centre[0] + radius * math.cos(a0 + (a1 - a0) * n / steps), centre[1] + radius * math.sin(a0 + (a1 - a0) * n / steps)) for n in range(steps + 1)]


def hatches(scale):
    """▤️ The hatches of one scale: material hatches for cut elements at 1:50 and 1:100, none where the cut is a solid poché."""
    def hatch(id, en, de, pattern, angle, spacing, pen=0.1):
        return {"id": id, "title": {"en": en, "de": de}, "pattern": pattern, "angleDeg": angle, "spacingMm": spacing, "penMm": pen}
    if scale == 50:
        return [hatch("concrete", "Reinforced concrete, cut", "Stahlbeton, geschnitten", "stipple", 0, 1.0), hatch("insulation", "Insulation, cut", "Dämmung, geschnitten", "cross", 45, 1.2), hatch("soil", "Ground, cut", "Erdreich, geschnitten", "lines", 45, 2.4), hatch("screed", "Floor and roof build-up, cut", "Boden- und Dachaufbau, geschnitten", "dots", 0, 0.9), hatch("timber", "Timber, cut", "Holz, geschnitten", "lines", 20, 0.8)]
    if scale == 100:
        return [hatch("concrete", "Reinforced concrete, cut", "Stahlbeton, geschnitten", "lines", 45, 0.9), hatch("insulation", "Insulation, cut", "Dämmung, geschnitten", "lines", 135, 0.8), hatch("soil", "Ground, cut", "Erdreich, geschnitten", "lines", 45, 2.0)]
    return []


HATCH_OF = {"concrete": "concrete", "insulation": "insulation", "soil": "soil", "lawn": "soil", "paving": "screed", "screed": "screed", "gravel": "screed", "oak": "timber", "drywall": None, "glass": None, "aluminium": None, "water": None, "steel": None}


def moving_stand_ins(scale):
    """🎠️ Rest-pose stand-ins of the moving parts (swing, sliding panels): prisms used for paint order and previews; the document draws them as body shapes that follow their bones."""
    seat_y = M.SWING_SEAT_Y
    panel_x = M.X_GLASS - 0.035 - 0.075
    out = [
        ("swing", "swing-seat", Prism("swing", "y", rect(M.SWING_Z - 0.25, M.SWING_Z + 0.25, M.SWING_X - 0.1, M.SWING_X + 0.1), seat_y - 0.015, seat_y + 0.015, "oak"), "body", None),
        ("swing-ropes", "swing-seat", Prism("swing-ropes", "x", rect(seat_y, M.Y_SOFFIT, M.SWING_Z - 0.226, M.SWING_Z + 0.226), M.SWING_X - 0.006, M.SWING_X + 0.006, "steel"), "body", None),
        ("glazing-panel-east", "glazing-panel-east", Prism("glazing-panel-east", "x", rect(M.Y_UPPER, M.Y_CEILING, 0, 1.3), panel_x - 0.035, panel_x + 0.035, "glass"), "glazing", "glazing"),
        ("glazing-panel-west", "glazing-panel-west", Prism("glazing-panel-west", "x", rect(M.Y_UPPER, M.Y_CEILING, -1.3, 0), panel_x - 0.035, panel_x + 0.035, "glass"), "glazing", "glazing"),
    ]
    return out


def pipe_outline(points, viewpoint, lo=-1e9, hi=1e9):
    """🔴️ The outline of the pipe in a view: its projected centre line between the view coordinates lo and hi, widened to the diameter."""
    px, py, v = VIEW[viewpoint]
    line = [(p[px], p[py]) for p in points if lo - 1e-9 <= p[v] <= hi + 1e-9]
    if len(line) < 2:
        return None
    r = M.PIPE_D / 2
    left, right = [], []
    for n, p in enumerate(line):
        a, b = line[max(n - 1, 0)], line[min(n + 1, len(line) - 1)]
        length = math.dist(a, b)
        if length < 1e-9:
            return None
        nx, ny = -(b[1] - a[1]) / length, (b[0] - a[0]) / length
        left.append((p[0] + nx * r, p[1] + ny * r))
        right.append((p[0] - nx * r, p[1] - ny * r))
    return left + right[::-1]


def pipe_cut(points, plane):
    """⭕️ The ellipse a horizontal plane cuts out of the pipe, in plan (x, z), or None."""
    r = M.PIPE_D / 2
    for a, b in zip(points, points[1:]):
        if (a[1] - plane) * (b[1] - plane) <= 0 and a[1] != b[1]:
            t = (plane - a[1]) / (b[1] - a[1])
            c = [a[i] + t * (b[i] - a[i]) for i in range(3)]
            d = [b[i] - a[i] for i in range(3)]
            length = math.sqrt(sum(v * v for v in d))
            d = [v / length for v in d]
            horizontal = math.hypot(d[0], d[2])
            major = r / abs(d[1])
            ux, uz = (d[0] / horizontal, d[2] / horizontal) if horizontal > 1e-9 else (1, 0)
            return [(c[0] + major * math.cos(k * math.pi / 12) * ux - r * math.sin(k * math.pi / 12) * uz, c[2] + major * math.cos(k * math.pi / 12) * uz + r * math.sin(k * math.pi / 12) * ux) for k in range(24)]
    return None


def flight(scale, x0, risers, going):
    """🪜️ The riser positions of a flight as its body of this scale has them."""
    level = LEVEL[scale]
    if level == 0:
        return [x0 + going * n for n in range(risers)]
    if level == 1:
        count = risers // 2 if risers == M.STAIR_UP[1] else risers // 2 + 1
        step = going * (risers - 1) / (count - 1)
        return [x0 + step * n for n in range(count)]
    return [x0, x0 + going * (risers - 1)]


def plan_annotations(scale, storey, floor):
    """🖊️ The strokes of a floor plan: stairs, door swings, fittings, room names with areas (as text shapes), level, dimension chains, north arrow and section marks."""
    level = LEVEL[scale]
    h = LETTER[scale] * scale / 1000
    out = []
    sz0, sz1 = M.STAIR_Z
    mid = (sz0 + sz1) / 2
    up_x, up_n, up_g = M.STAIR_UP
    dn_x, dn_n, dn_g = M.STAIR_DOWN
    up_end, dn_end = up_x + up_g * (up_n - 1), dn_x - dn_g * (dn_n - 1)
    treads, arrows = [], []
    def arrow(a, b):
        arrows.append([(a, mid), (b, mid)])
        arrows.append([(b - 0.25, mid - 0.12), (b, mid), (b - 0.25, mid + 0.12)])
        arrows.append(arc((a, mid), (a + 0.06, mid), (a - 0.06, mid), 6) + arc((a, mid), (a - 0.06, mid), (a + 0.06, mid), 6))
    if storey == "cellar":
        risers = flight(scale, dn_end, dn_n, dn_g)
        cut_x = dn_end + (dn_x - dn_end) * 1.0 / (M.Y_GROUND - M.Y_CELLAR)
        treads += [[(x, sz0), (x, sz1)] for x in risers if x <= cut_x]
        treads.append([(cut_x - 0.15, sz0), (cut_x + 0.15, sz1)])
        arrow(dn_end, cut_x)
    elif storey == "ground-floor":
        risers = flight(scale, up_x, up_n, up_g)
        cut_x = up_x + (up_end - up_x) * 1.0 / (M.Y_UPPER - M.Y_GROUND)
        treads += [[(x, sz0), (x, sz1)] for x in risers if x <= cut_x]
        treads.append([(cut_x - 0.15, sz0), (cut_x + 0.15, sz1)])
        treads += [[(x, sz0), (x, sz1)] for x in flight(scale, dn_end, dn_n, dn_g) if x > cut_x + 0.2]
        arrow(up_x, cut_x)
    else:
        treads += [[(x, sz0), (x, sz1)] for x in flight(scale, up_x, up_n, up_g)]
        arrow(up_x, up_end)
    if level <= 2:
        out.append(("stair-treads", treads, "detail"))
        out.append(("stair-arrow", arrows, "detail"))
    if level <= 1:
        swings = []
        for hinge, closed, opened in DOORS[storey]:
            swings.append([hinge, opened])
            swings.append(arc(hinge, closed, opened))
        out.append(("door-swings", swings, "detail"))
        strokes = []
        for name, (a, b, c, d) in FITTINGS[storey]:
            strokes.append([(a, c), (b, c), (b, d), (a, d), (a, c)])
            cx, cz = (a + b) / 2, (c + d) / 2
            if "toilet" in name or "basin" in name or "sink" in name or "tank" in name:
                radius = min(b - a, d - c) * 0.32
                strokes.append(arc((cx, cz), (cx + radius, cz), (cx - radius, cz), 8) + arc((cx, cz), (cx - radius, cz), (cx + radius, cz), 8)[1:])
            elif "shower" in name:
                strokes += [[(a, c), (b, d)], [(a, d), (b, c)]]
            elif "bed" in name:
                strokes.append([(a, d - 0.45), (b, d - 0.45)])
            elif "hob" in name:
                strokes += [[(a + 0.2, cz), (a + 0.35, cz)], [(b - 0.35, cz), (b - 0.2, cz)]]
            elif "bathtub" in name:
                strokes.append([(a + 0.08, c + 0.08), (b - 0.08, c + 0.08), (b - 0.08, d - 0.08), (a + 0.08, d - 0.08), (a + 0.08, c + 0.08)])
            elif "wardrobe" in name or "shelf" in name:
                strokes.append([(a, c), (b, d)])
        out.append(("fittings", strokes, "texture"))
    if storey == "upper-floor":
        slide = [[(M.X_GLASS - 0.35, 0.15), (M.X_GLASS - 0.35, 1.15)], [(M.X_GLASS - 0.43, 0.95), (M.X_GLASS - 0.35, 1.15), (M.X_GLASS - 0.27, 0.95)], [(M.X_GLASS - 0.35, -0.15), (M.X_GLASS - 0.35, -1.15)], [(M.X_GLASS - 0.43, -0.95), (M.X_GLASS - 0.35, -1.15), (M.X_GLASS - 0.27, -0.95)]]
        out.append(("sliding-arrows", slide, "detail"))
        high = []
        for c in M.tiny_centres(0, M.TINY_N - 1):
            for z0, z1 in ((M.Z_BOX[0], M.Z_BOX[0] + M.T_WALL), (M.Z_BOX[1] - M.T_WALL, M.Z_BOX[1])):
                high += [[(c - M.TINY / 2, z0), (c - M.TINY / 2, z1)], [(c + M.TINY / 2, z0), (c + M.TINY / 2, z1)]]
        out.append(("high-windows", high, "texture"))
    for row, (number, en, de, (x, z), size, upright) in enumerate(ROOMS[storey]):
        area = f"{size:.1f} m²"
        if level <= 1:
            letter("room-name", en, x, z, 0.8 * h, anchor="middle", de=de, rotation=90 if upright else None)
            letter("room-area", area, x + (1.1 * h if upright else 0), z - (0 if upright else 1.1 * h), 0.64 * h, anchor="middle", rotation=90 if upright else None)
        elif level == 2:
            letter("room-number", str(number), x + (0.4 * h if upright else 0), z - 0.3 * h, 0.8 * h, anchor="middle")
            lz = M.Z_PLOT[0] - 5.4 * h - 1.4 * h * row
            letter("legend-name", f"{number} {en}", M.X_PLOT[0], lz, 0.8 * h, de=f"{number} {de}")
            letter("legend-area", area, M.X_PLOT[0] + 17 * h, lz, 0.8 * h, anchor="end")
    lx, lz = {"cellar": (-3.0, 1.7), "ground-floor": (-5.5, -0.8), "upper-floor": (2.0, -1.75)}[storey]
    letter("level", level_figure(floor), lx, lz, 0.8 * h)
    out.append(("level-mark", [[(lx - 1.2 * h, lz), (lx - 0.2 * h, lz), (lx - 0.7 * h, lz + 0.8 * h), (lx - 1.2 * h, lz)]], "detail"))
    xs = {"cellar": [M.X_BAR[0], M.X_BAR[1]], "ground-floor": [M.X_BAR[0], M.X_BAR[1]], "upper-floor": [M.X_BOX[0], 0.0, M.X_GLASS, M.X_BOX[1]]}[storey]
    zs = {"cellar": [M.Z_BOX[0], M.Z_BOX[1]], "ground-floor": [M.Z_BAR[0], M.Z_BOX[1], M.Z_BAR[1]], "upper-floor": [M.Z_BOX[0], M.Z_BOX[1]]}[storey]
    out.append(("dimensions", chain_x(xs, M.Z_PLOT[0] - 3 * h, h, (SECTION_B, SECTION_C) if level <= 2 else ()) + chain_z(zs, M.X_PLOT[0] - 3 * h, h, (SECTION_A,) if level <= 2 else ()), "texture"))
    out.append(("north-arrow", north_arrow(h), "detail"))
    return out


def north_arrow(h):
    """🧭️ The north arrow above the uphill corner of the plot with its letter: north is uphill, towards -x."""
    nx, nz = M.X_PLOT[0] + 1.0, M.Z_PLOT[1] + 2.0 * h
    letter("north", "N", nx + 5.6 * h, nz - 0.4 * h, h)
    return [[(nx + 5 * h, nz), (nx, nz)], [(nx + 1.5 * h, nz - 0.7 * h), (nx, nz), (nx + 1.5 * h, nz + 0.7 * h)]]


def chain_x(xs, z, h, clear=()):
    """📏️ A dimension chain along x at paper height z with ticks and the lengths in metres; a figure that would lie on one of the `clear` lines moves beside it."""
    strokes = [[(xs[0], z), (xs[-1], z)]]
    for x in xs:
        strokes.append([(x - 0.3 * h, z - 0.3 * h), (x + 0.3 * h, z + 0.3 * h)])
        strokes.append([(x, z - 0.5 * h), (x, z + 0.5 * h)])
    for a, b in zip(xs, xs[1:]):
        label = figure(b - a)
        mid, half = (a + b) / 2, text_width(label, 0.8 * h) / 2
        for line in clear:
            if abs(mid - line) < half + 0.5 * h:
                mid = line - half - 0.7 * h
        letter("dimension", label, mid, z + 0.5 * h, 0.8 * h, anchor="middle")
    return strokes


def chain_z(zs, x, h, clear=()):
    """📐️ A dimension chain along z (or along the height of a section or elevation) at paper x with ticks and the lengths in metres, the figures standing upright along the chain and readable from the right."""
    strokes = [[(x, zs[0]), (x, zs[-1])]]
    for z in zs:
        strokes.append([(x - 0.3 * h, z - 0.3 * h), (x + 0.3 * h, z + 0.3 * h)])
        strokes.append([(x - 0.5 * h, z), (x + 0.5 * h, z)])
    for a, b in zip(zs, zs[1:]):
        label = figure(b - a)
        mid, half = (a + b) / 2, text_width(label, 0.8 * h) / 2
        for line in clear:
            if abs(mid - line) < half + 0.5 * h:
                mid = line + half + 0.7 * h
        letter("dimension", label, x - (1.3 if REVERSE[0] else 0.5) * h, mid, 0.8 * h, anchor="middle", rotation=90)
    return strokes


def level_marks(scale, x, levels):
    """🎚️ Level marks of a section or elevation at paper x: a triangle on a short line and the height against ±0.00."""
    h = LETTER[scale] * scale / 1000
    strokes = []
    for y in levels:
        label = level_figure(y)
        strokes.append([(x, y), (x + text_width(label, h) + 1.4 * h, y)])
        strokes.append([(x + 0.1 * h, y + 0.8 * h), (x + 0.6 * h, y), (x + 1.1 * h, y + 0.8 * h), (x + 0.1 * h, y + 0.8 * h)])
        letter("level", label, x + 1.4 * h, y + 0.4 * h, h)
    return strokes


def contours(interrupted):
    """🗻️ Contour lines of the slope every 0.5 m in plan; lines across the house are interrupted where `interrupted`."""
    strokes = []
    z0, z1 = M.Z_PLOT
    n = 1
    while True:
        y = 0.5 * n + 0.5
        x = 3.0 - y / M.SLOPE
        if x < M.X_PLOT[0]:
            break
        if interrupted and M.X_BAR[0] < x < M.X_BAR[1]:
            strokes += [[(x, z0), (x, M.Z_BAR[0])], [(x, M.Z_BAR[1]), (x, z1)]]
        elif x < M.X_TERRACE[0]:
            strokes.append([(x, z0), (x, z1)])
        n += 1
    n = 2
    while True:
        y = -0.5 * n
        x = 3.0 - y / M.SLOPE
        if x > M.X_PLOT[1]:
            break
        strokes.append([(x, z0), (x, z1)])
        n += 1
    return strokes


def render(scale, prisms, pipe_points, moving, id, kind, title, viewpoint, facing, plane=None, label=None, storey=None, floor=None, exterior=False):
    """🖼️ One drawing: beyond shapes far to near, cut shapes with their hatch, then the annotations."""
    level = LEVEL[scale]
    px, py, v = VIEW[viewpoint]
    PAPER[0] = scale
    REVERSE[0] = facing == "reverse"
    del TEXTS[:]
    plain = plane is None and viewpoint != "plan"
    lo, hi = -1e9, 1e9
    if plane is not None:
        if viewpoint == "elevation":
            lo = plane
        elif viewpoint == "front":
            hi = plane
        else:
            lo, hi = floor - 0.6, plane
    items, cuts = [], []
    for p in prisms:
        if exterior and p.inside:
            continue
        rings = project(p, viewpoint, lo, hi)
        if rings is not None:
            terrain = p.role == "ground"
            shape = {"id": p.id, "bone": "site" if p.bone in ("site", "pool-water") else "house", "role": "body" if terrain and p.mat != "water" else ("glazing" if p.role == "glazing" else (p.role if plain and p.role in ("body", "detail") else "detail")), "z": 0, "filled": True, "tone": p.tone if p.role != "glazing" else 0.55, "material": p.mat, **rings_shape(rings)}
            if p.region:
                shape["region"] = p.region
            items.append((nearest(p, viewpoint, facing, lo, hi), shape, rings, terrain))
        if plane is not None:
            for n, face in enumerate(cut(p, viewpoint, plane)):
                terrain = p.role == "ground" and p.mat != "water"
                shape = {"id": f"cut-{p.id}-{n + 1}", "bone": "site" if p.bone in ("site", "pool-water") else "house", "role": "body", "z": 0, "filled": True, "tone": (0.88 if p.mat not in ("glass", "water") else 0.5) if level <= 1 else (0.6 if terrain else 0.22), "material": p.mat, "penMm": SECTION_PEN[scale], "cut": True, **rings_shape(face)}
                name = HATCH_OF.get(p.mat)
                if level <= 1 and name and not (scale == 100 and name in ("screed", "timber")):
                    shape["hatch"] = name
                if terrain:
                    shape["tone"] = 0.8 if level <= 1 else 0.6
                cuts.append((0 if terrain else 1, shape, face))
    for name, bone, stand_in, role, region in moving_stand_ins(scale):
        if name == "swing-ropes":
            continue
        rings = project(stand_in, viewpoint, lo, hi)
        if rings is None:
            continue
        shape = {"id": name, "bone": bone, "role": role, "z": 0, "filled": True, "tone": 0.55 if role == "glazing" else 0.62, "material": stand_in.mat, "kind": "body", "of": moving[bone]}
        if region:
            shape["region"] = region
        if plane is not None and cut(stand_in, viewpoint, plane):
            shape["cut"] = True
            shape["penMm"] = SECTION_PEN[scale]
        preview = [rings] + ([project(moving_stand_ins(scale)[1][2], viewpoint, lo, hi)] if name == "swing" else [])
        items.append((nearest(stand_in, viewpoint, facing, lo, hi) + 0.001, shape, preview, False))
    outline = pipe_outline(pipe_points, viewpoint, lo, hi)
    if outline:
        visible = [p for p in pipe_points if lo <= p[v] <= hi]
        sign = NEAR[(viewpoint, facing)]
        items.append((1e6 if (viewpoint, facing) == ("front", "forward") else max(sign * p[v] for p in visible) + M.PIPE_D / 2, {"id": "red-pipe", "bone": "site", "role": "body" if plain else "detail", "z": 0, "filled": True, "tone": 0.38, "material": "red-steel", **rings_shape([outline])}, [outline], False))
    if plane is not None and viewpoint == "plan":
        ellipse = pipe_cut(pipe_points, plane)
        if ellipse:
            cuts.append((1, {"id": "cut-red-pipe", "bone": "site", "role": "body", "z": 0, "filled": True, "tone": 0.38, "material": "red-steel", "penMm": SECTION_PEN[scale], "cut": True, **rings_shape([ellipse])}, [ellipse]))
    items.sort(key=lambda item: item[0])
    cuts.sort(key=lambda item: item[0])
    shapes, preview = [], []
    under = []
    h = LETTER[scale] * scale / 1000
    if kind in ("roof-plan", "site-plan"):
        under.append(("contours", contours(True), "texture"))
    last = max((n for n, item in enumerate(items) if item[3]), default=-1)
    for n, (near, shape, rings, terrain) in enumerate(items):
        shapes.append(shape)
        preview.append(("fill", rings, shape["role"], shape))
        if n == last:
            for name, strokes, role in under:
                shapes.append(strokes_shape(name, strokes, 0, role))
                preview.append(("stroke", strokes, role, None))
    for _, shape, rings in cuts:
        shapes.append(shape)
        preview.append(("cut", [rings], shape["role"], shape))
    notes = []
    if kind == "floor-plan":
        notes = plan_annotations(scale, storey, floor)
    elif kind in ("roof-plan", "site-plan"):
        xs, zs = [M.X_PLOT[0], M.X_BOX[0], 0.0, M.X_BOX[1], M.X_PLOT[1]], [M.Z_PLOT[0], M.Z_BOX[0], M.Z_BOX[1], M.Z_BAR[1], M.Z_PLOT[1]]
        notes.append(("dimensions", chain_x(xs, M.Z_PLOT[0] - 3 * h, h, (SECTION_B, SECTION_C) if level <= 2 else ()) + chain_z(zs, M.X_PLOT[0] - 3 * h, h, (SECTION_A,) if level <= 2 else ()), "texture"))
        notes.append(("north-arrow", north_arrow(h), "detail"))
        for y, mx, mz in ((M.Y_ROOF, 0.6, -0.5 * h), (M.Y_BAR_ROOF, -5.5, 6.5), (0.0, 2.6, -5.6)):
            letter("level", level_figure(y), mx, mz, h)
        if level == 3:
            site = [[(0.6, M.Z_PLOT[0]), (0.6, M.Z_BOX[0])], [(2.1, M.Z_PLOT[0]), (2.1, M.Z_BOX[0])], [(0, M.Z_BOX[0]), (6, M.Z_BOX[0])], [(0, M.Z_BAR[1] + 0.3), (6, M.Z_BAR[1] + 0.3)]]
            notes.append(("access-path-and-deck", site, "detail"))
            letter("house-name", "Slope cantilever house", 5.0, 0.9, 0.8 * h, anchor="middle", de="Hanghaus mit Auskragung")
    else:
        along = [M.X_BOX[0], 0.0, M.X_BOX[1]] if viewpoint == "elevation" else [M.Z_BOX[0], M.Z_BOX[1], M.Z_BAR[1]]
        plot = M.X_PLOT if viewpoint == "elevation" else M.Z_PLOT
        storeys = ([M.Y_CELLAR] if plane is not None else []) + [ZERO, M.Y_UPPER, M.Y_PARAPET]
        notes.append(("dimensions", chain_x(along, M.Y_PARAPET + 2 * h, h) + chain_z(storeys, plot[0] - 3 * h, h) + chain_z([storeys[0], storeys[-1]], plot[0] - 6.5 * h, h), "texture"))
        notes.append(("levels", level_marks(scale, plot[1] + h, storeys), "detail"))
    for name, strokes, role in notes:
        if strokes:
            shapes.append(strokes_shape(name, strokes, 0, role))
            preview.append(("stroke", strokes, role, None))
    for n, shape in enumerate(shapes):
        shape["z"] = n + 1
    drawing = {"id": id, "kind": kind, "title": title, "viewpoint": viewpoint, "facing": facing}
    if plane is not None:
        drawing["section"] = {"plane": plane, "label": {"en": label[0], "de": label[1]}}
    if storey:
        drawing["storey"] = storey
    drawing["geometry"] = shapes + list(TEXTS)
    return drawing, preview


def drawing_set(scale, prisms, pipe_points, moving, previews=None):
    """🗂️ The drawings of one scale: three floor plans, roof plan, three sections and four elevations, or the site plan, three schematic floor plans, one schematic section through the cantilever and the elevations at 1:500."""
    T = lambda en, de: {"en": en, "de": de}
    plans = [
        ("cellar-plan", "floor-plan", T("Cellar plan", "Grundriss Keller"), "plan", "forward", dict(plane=rnd(M.Y_CELLAR + 1.0), label=("LG", "UG"), storey="cellar", floor=M.Y_CELLAR)),
        ("ground-floor-plan", "floor-plan", T("Ground floor plan", "Grundriss Erdgeschoss"), "plan", "forward", dict(plane=rnd(M.Y_GROUND + 1.0), label=("GF", "EG"), storey="ground-floor", floor=M.Y_GROUND)),
        ("upper-floor-plan", "floor-plan", T("Upper floor plan", "Grundriss Obergeschoss"), "plan", "forward", dict(plane=rnd(M.Y_UPPER + 1.0), label=("UF", "OG"), storey="upper-floor", floor=M.Y_UPPER)),
    ]
    section_a = ("section-a", "section", T("Longitudinal section A-A through stair and cantilever", "Längsschnitt A-A durch Treppe und Auskragung"), "elevation", "forward", dict(plane=SECTION_A, label=("A-A", "A-A")))
    if scale != 500:
        specs = plans + [
            ("roof-plan", "roof-plan", T("Roof plan", "Dachaufsicht"), "plan", "forward", dict(exterior=True)),
            section_a,
            ("section-b", "section", T("Cross section B-B through hall, bedrooms and cellar", "Querschnitt B-B durch Eingangshalle, Schlafzimmer und Keller"), "front", "forward", dict(plane=SECTION_B, label=("B-B", "B-B"))),
            ("section-c", "section", T("Cross section C-C through cantilever, terrace and pool", "Querschnitt C-C durch Auskragung, Terrasse und Pool"), "front", "forward", dict(plane=SECTION_C, label=("C-C", "C-C"))),
        ]
    else:
        specs = [("site-plan", "site-plan", T("Site plan", "Lageplan"), "plan", "forward", dict(exterior=True))] + plans + [("section-a", "section", T("Schematic longitudinal section A-A through the cantilever", "Schematischer Längsschnitt A-A durch die Auskragung"), "elevation", "forward", dict(plane=SECTION_A, label=("A-A", "A-A")))]
    specs += [
        ("west-elevation", "elevation", T("West elevation", "Ansicht West"), "elevation", "forward", dict(exterior=True)),
        ("east-elevation", "elevation", T("East elevation", "Ansicht Ost"), "elevation", "reverse", dict(exterior=True)),
        ("south-elevation", "elevation", T("South elevation (downhill)", "Ansicht Süd (talseits)"), "front", "forward", dict(exterior=True)),
        ("north-elevation", "elevation", T("North elevation (uphill)", "Ansicht Nord (bergseits)"), "front", "reverse", dict(exterior=True)),
    ]
    out = []
    for id, kind, title, viewpoint, facing, options in specs:
        drawing, preview = render(scale, prisms, pipe_points, moving, id, kind, title, viewpoint, facing, **options)
        out.append(drawing)
        if previews is not None:
            previews[id] = (viewpoint, facing, preview)
    return out
