"""📐️ The architectural drawing set of the house per scale: floor plans, roof plan, sections, elevations and site plan (python3, stdlib only).

Every drawing is derived from the solids of its scale and the layout tables of `model.py`: what the plane cuts is one poché per material without seams, what lies beyond is painted far to near, and the annotations (stairs, door swings, furniture, room names with areas, levels, dimension chains, north arrow, contours) come from the same numbers; the cut-line markers of the sections and floor plans are drawn by the product from the section planes of the set.
"""
import copy
import math
import model as M
from kernel import VIEW, NEAR, Field, Prism, clip, cut, project, rect, rectilinear, rings_shape, rnd, tidy, union

LEVEL = {50: 0, 100: 1, 200: 2, 500: 3}
LETTER = {50: 2.25, 100: 2.25, 200: 2.25, 500: 2.25}
"""🔠️ The module of the annotations per scale, paper millimetres: dimension figures and levels are 0.8 of it (1.8 mm)."""

NAME_MM, AREA_MM, SITE_MM = 2.5, 1.8, 2.2
"""🔡️ Lettering of room names, room areas and of terrace and garden names, paper millimetres."""

DEPTH_PEN = {50: (0.35, 0.25, 0.18), 100: (0.25, 0.18, 0.13), 200: (0.18, 0.13, 0.1), 500: (0.13, 0.1, 0.1)}
"""🖋️ The pens of an elevation by depth: near outline, middle ground, far."""

SECTION_PEN = {50: 0.5, 100: 0.35, 200: 0.25, 500: 0.18}
"""🖋️ The heavy pen of cut elements per scale, paper millimetres."""

SECTION_A, SECTION_B, SECTION_C = -2.1, -2.0, 5.0
"""✂️ The cut planes: A-A lengthwise at z through both flights of the stair and the cantilever, B-B across at x through the stair, the entrance hall, the dining room and a child's room, C-C across at x through the main bedroom in the cantilever, the forecourt and the pool."""

ZERO = M.Y_GROUND
"""🎚️ The level the drawings call ±0.00: the finished ground floor."""

WINDOW = {"cellar": (M.X_BOX[0] - 0.4, 0.4, M.Z_BOX[0] - 0.4, M.Z_BOX[1] + 0.4), "ground-floor": (M.X_PLOT[0], 13.5, -6.0, 15.0), "upper-floor": (M.X_BOX[0], M.X_BOX[1], M.Z_BOX[0], M.Z_BAR[1])}
"""🪟️ What a floor plan shows (x0, x1, z0, z1): the cellar with its strip of ground, the ground floor with about 3 m around house, cantilever and pipe foot, the upper floor with the roof of the bar."""

CHAINS = {
    "cellar": ([[M.X_BOX[0], M.IX0, -3.85, M.IX1, 0.0], [M.X_BOX[0], 0.0]], [[M.Z_BOX[0], M.IZ0, -1.45, M.IZ1, M.Z_BOX[1]], [M.Z_BOX[0], M.Z_BOX[1]]]),
    "ground-floor": ([[M.X_BOX[0], M.IX0, -5.35, -3.65, M.IX1, 0.0], [M.X_BOX[0], 0.0, M.X_BOX[1]]], [[M.Z_BOX[0], -1.2, -0.1, 0.2, 1.3, 3.25, 5.025, 6.8, 7.2, 9.2, 11.2, M.Z_BAR[1]], [M.Z_BOX[0], M.IZ0, -0.3, M.IZ1, M.Z_SPINE, M.IZ_BAR, M.Z_BAR[1]], [M.Z_BOX[0], M.Z_BAR[1]]]),
    "upper-floor": ([[M.X_BOX[0], M.IX0, -3.45, 0.75, 3.25, M.X_GLASS, M.X_BOX[1]], [M.X_BOX[0], 0.0, M.X_BOX[1]]], [[M.Z_BOX[0], -1.9, -1.1, M.Z_BOX[1]], [M.Z_BOX[0], M.IZ0, -0.4, M.IZ1, M.Z_BOX[1]], [M.Z_BOX[0], M.Z_BOX[1]]]),
}
"""📏️ The dimension chains of each floor plan along x (below the plan) and along z (left of it), from the plan outwards: openings, walls and partition axes, overall."""

FRONT_CHAIN = [M.Z_BOX[0], M.IZ0, -1.3, 0.0, 1.3, M.IZ1, M.Z_BOX[1]]
"""📏️ The division of the glazed front, dimensioned beyond the loggia on the upper floor plan."""

LEVEL_AT = {"cellar": (-5.4, 1.75), "ground-floor": (-6.6, 11.0), "upper-floor": (5.6, -1.3)}
"""🎚️ Where the level mark of each floor plan stands."""

"""🏷️ Where the name of a room stands at 1:100 when its place at 1:50 is too tight for the larger lettering."""

FAR_WALLS = {("front", "forward"): ("north",), ("front", "reverse"): ("south", "front"), ("elevation", "forward"): ("east",), ("elevation", "reverse"): ("west",)}
"""🙈️ The walls whose openings an elevation cannot see: they face away from the viewer."""

RANGE_END = {50: 75, 100: 150, 200: 350, 500: 1000}
"""🔭️ The largest denominator each drawing band is printed at: what is thinner than 0.2 mm there is generalised away."""

TEXTS = []
"""🔤️ The `text` shapes of the drawing being lettered, collected by `letter` and taken by `render`."""

PAPER = [50]
"""📄️ The scale of the drawing being lettered, which turns a lettering height in metres into paper millimetres."""

REVERSE = [False]
"""🪞️ Whether the drawing being lettered is a reverse view, which the product mirrors: upright figures are then set on the far side of their chain so they stay clear of it on paper."""

HATCH_OF = {"ceramic": "screed", "concrete": "concrete", "eps": "insulation", "soil": "soil", "lawn": "soil", "paving": "screed", "screed": "screed", "roof-gravel": "screed", "gravel": "screed", "oak": "timber"}
"""▤️ The hatch of a cut material."""

PLAN_SKIP = ("stair-up", "stair-down", "door-", "entrance-door", "sliding-dressing", "pipe-head-plate", "soffit-skin")
"""🚫️ Solids a floor plan draws by symbol (stair with break line, door leaves with their swing) instead of by projection."""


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


def strokes_shape(id, strokes, role="detail", pen=None, bone="house"):
    """〰️ Open strokes as one unfilled path shape."""
    d = " ".join("M " + " L ".join(f"{rnd(px)} {rnd(py)}" for px, py in stroke) for stroke in strokes if len(stroke) > 1)
    shape = {"id": id, "bone": bone, "role": role, "z": 0, "filled": False, "tone": 0.15, "kind": "path", "d": d}
    if pen:
        shape["penMm"] = pen
    return shape


def fill_shape(id, rings, role, tone, material, bone="house", **extra):
    """🟫️ A filled shape of a ring list."""
    return {"id": id, "bone": bone, "role": role, "z": 0, "filled": True, "tone": tone, "material": material, **extra, **rings_shape(rings)}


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


def circle(centre, radius, steps=16):
    """⭕️ A closed circle as a stroke."""
    return [(centre[0] + radius * math.cos(2 * math.pi * n / steps), centre[1] + radius * math.sin(2 * math.pi * n / steps)) for n in range(steps + 1)]


def dashed(a, b, dash, gap):
    """➖️ A straight line as dashes."""
    length = math.dist(a, b)
    count = max(1, round((length + gap) / (dash + gap)))
    step = (length + gap) / count
    out = []
    for n in range(count):
        t0, t1 = n * step / length, min(1.0, (n * step + step - gap) / length)
        out.append([(a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0), (a[0] + (b[0] - a[0]) * t1, a[1] + (b[1] - a[1]) * t1)])
    return out


def hatches(scale):
    """▤️ The hatches of one scale: material hatches for cut elements at 1:50 and 1:100, none where the cut is a solid poché."""
    def hatch(id, en, de, pattern, angle, spacing, pen=0.1):
        return {"id": id, "title": {"en": en, "de": de}, "pattern": pattern, "angleDeg": angle, "spacingMm": spacing, "penMm": pen}
    if scale == 50:
        return [hatch("concrete", "Reinforced concrete, cut", "Stahlbeton, geschnitten", "stipple", 0, 1.0), hatch("insulation", "Insulation, cut", "Dämmung, geschnitten", "cross", 45, 1.2), hatch("soil", "Ground, cut", "Erdreich, geschnitten", "lines", 45, 2.4), hatch("screed", "Floor and roof build-up, cut", "Boden- und Dachaufbau, geschnitten", "dots", 0, 0.9), hatch("timber", "Timber, cut", "Holz, geschnitten", "lines", 20, 0.8)]
    if scale == 100:
        return [hatch("concrete", "Reinforced concrete, cut", "Stahlbeton, geschnitten", "lines", 45, 0.9), hatch("insulation", "Insulation, cut", "Dämmung, geschnitten", "lines", 135, 0.8), hatch("soil", "Ground, cut", "Erdreich, geschnitten", "lines", 45, 2.0)]
    return []


def moving_stand_ins():
    """🎠️ Rest-pose stand-ins of the moving parts (swing, sliding panels): prisms used for paint order; the document draws them as body shapes that follow their bones."""
    seat = M.SWING_SEAT_Y
    panel = M.X_GLASS - 0.025 - 0.075
    return [
        ("swing", "swing-seat", Prism("swing", "y", rect(M.SWING_Z - 0.1, M.SWING_Z + 0.1, M.SWING_X - 0.25, M.SWING_X + 0.25), seat - 0.015, M.Y_UNDER, "oak"), "body", None),
        ("glazing-panel-east", "glazing-panel-east", Prism("glazing-panel-east", "x", rect(M.Y_UPPER, M.Y_CEILING, 0, 1.3), panel - 0.035, panel + 0.035, "glass"), "glazing", "glazing"),
        ("glazing-panel-west", "glazing-panel-west", Prism("glazing-panel-west", "x", rect(M.Y_UPPER, M.Y_CEILING, -1.3, 0), panel - 0.035, panel + 0.035, "glass"), "glazing", "glazing"),
    ]


def drum(points, radius, viewpoint):
    """🥁️ The outline of a short straight cylinder in a view: the convex hull of its two end discs, so that an end that leans out of the paper shows its ellipse."""
    px, py, _ = VIEW[viewpoint]
    a, b = points
    axis = [(b[k] - a[k]) / math.dist(a, b) for k in range(3)]
    side = (0, 1, 0) if abs(axis[1]) < 0.9 else (1, 0, 0)
    u = [axis[1] * side[2] - axis[2] * side[1], axis[2] * side[0] - axis[0] * side[2], axis[0] * side[1] - axis[1] * side[0]]
    u = [c / math.hypot(*u) for c in u]
    w = [axis[1] * u[2] - axis[2] * u[1], axis[2] * u[0] - axis[0] * u[2], axis[0] * u[1] - axis[1] * u[0]]
    spots = sorted({(rnd(c[px] + radius * (math.cos(t) * u[px] + math.sin(t) * w[px])), rnd(c[py] + radius * (math.cos(t) * u[py] + math.sin(t) * w[py]))) for c in (a, b) for t in (k * math.pi / 18 for k in range(36))})
    turn = lambda o, p, q: (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0])
    chains = []
    for row in (spots, spots[::-1]):
        chain = []
        for p in row:
            while len(chain) >= 2 and turn(chain[-2], chain[-1], p) <= 0:
                chain.pop()
            chain.append(p)
        chains.append(chain[:-1])
    return chains[0] + chains[1]


def tube(points, radius, viewpoint, lo=-1e9, hi=1e9):
    """🔴️ The outline of a round bar in a view: its projected centre line between the view coordinates lo and hi, widened to the diameter; a straight piece that lies whole in the view is a {@link drum}."""
    px, py, v = VIEW[viewpoint]
    line = [(p[px], p[py]) for p in points if lo - 1e-9 <= p[v] <= hi + 1e-9]
    if len(points) == 2 and len(line) == 2:
        return drum(points, radius, viewpoint)
    if len(line) < 2 or math.dist(line[0], line[-1]) < 1e-6:
        return None
    left, right = [], []
    for n, p in enumerate(line):
        a, b = line[max(n - 1, 0)], line[min(n + 1, len(line) - 1)]
        length = math.dist(a, b)
        if length < 1e-9:
            continue
        nx, ny = -(b[1] - a[1]) / length, (b[0] - a[0]) / length
        left.append((p[0] + nx * radius, p[1] + ny * radius))
        right.append((p[0] - nx * radius, p[1] - ny * radius))
    return left + right[::-1]


def tube_cut(points, radius, plane):
    """⭕️ The ellipse a horizontal plane cuts out of a round bar, in plan (x, z), or None."""
    for a, b in zip(points, points[1:]):
        if (a[1] - plane) * (b[1] - plane) <= 0 and a[1] != b[1]:
            t = (plane - a[1]) / (b[1] - a[1])
            c = [a[i] + t * (b[i] - a[i]) for i in range(3)]
            d = [b[i] - a[i] for i in range(3)]
            length = math.sqrt(sum(v * v for v in d))
            d = [v / length for v in d]
            flat = math.hypot(d[0], d[2])
            major = radius / abs(d[1])
            ux, uz = (d[0] / flat, d[2] / flat) if flat > 1e-9 else (1, 0)
            return [(c[0] + major * math.cos(k * math.pi / 12) * ux - radius * math.sin(k * math.pi / 12) * uz, c[2] + major * math.cos(k * math.pi / 12) * uz + radius * math.sin(k * math.pi / 12) * ux) for k in range(24)]
    return None


def pipe_parts():
    """🔴️ The pipe as a centre line with radius, material and tone."""
    return [("red-pipe", M.pipe_axis(M.PIPE_SECTIONS[PAPER[0]])[0], M.PIPE_D / 2, "red-steel", 0.38)]


def terrain_bands(field, facing, hi, sliver=0.0, base=None):
    """⛰️ The terrain in a view along x as (nearness, rings): per row of the field the faces and surfaces of its ground line from far to near, each a rectangle from `base` (the datum of a section, the ground line of an elevation) to its top, joined across the rows that share a depth so that only real edges draw a line. Seen from the south the uphill ground behind the bar shows over its coping by a hairline only: where that hairline is thinner than `sliver` (what the scale can print) the band ends at the coping."""
    coping = M.Y_BAR_PARAPET + M.COPING
    sign = NEAR[("front", facing)]
    base = field.datum if base is None else base
    groups = {}
    for j in range(len(field.zs) - 1):
        line = [(sign * x, y) for x, y in field.profile_x((field.zs[j] + field.zs[j + 1]) / 2) if x <= hi + 1e-9]
        if sign < 0:
            line.reverse()
        line = line + [(line[-1][0], field.datum)]
        for a, b in zip(line, line[1:]):
            top = max(a[1], b[1])
            if sign > 0 and b[0] <= M.X_BAR[0] + 1e-9 and field.zs[j] >= M.Z_BOX[1] - 1e-9 and field.zs[j + 1] <= M.Z_BAR[1] + 1e-9 and coping < top < coping + sliver:
                top = coping
            if top <= base + 1e-9:
                continue
            key = (round(b[0], 4), abs(a[0] - b[0]) < 1e-9)
            groups.setdefault(key, []).append([rect(field.zs[j], field.zs[j + 1], base, top)])
    out = []
    for (near, face), rects in groups.items():
        for part in union(rects):
            out.append((near - (0 if face else 2e-3), part))
    return out


LAWN = (M.EDGE_X + 0.01, M.terrain_y(M.EDGE_X))
"""🌱️ Where the lawn in front of the terrace begins, seen from the south (nearness, height): what stands behind it ends at this height, since a buried face would hide the edges of the steps and the pool trough before it."""


def above_lawn(id, rings, near):
    """🌱️ The rings of a face seen from the south without what the lawn buries: behind the terrace edge the lawn in front of it, downhill of it the slope at the face itself; the garden stair, cut into the slope, ends at the underside of the path it leads to."""
    ground = M.LOWER_Y - M.PAVING_T if id == "garden-steps" else LAWN[1] if near <= LAWN[0] else M.terrain_y(min(near, M.X_PLOT[1]))
    return [ring for ring in (clip(ring, 1, ground, 1e9) for ring in rings) if len(ring) >= 3]


def hill_bands(base):
    """⛰️ The slope seen from the south as (nearness, rings, tone step): the whole hill behind, and in front of the terrace the lawn that rises to the foot of its wall. Both are one ground and show no line between each other: the wall draws its foot itself, see `LAWN`."""
    (z0, z1), (t0, t1) = M.Z_PLOT, M.TERRACE_Z
    return [(M.X_PLOT[0], [rect(z0, z1, base, M.terrain_y(M.X_PLOT[0]))], 0.0), (LAWN[0], [rect(t0, t1, base, LAWN[1])], -0.04)]


def skyline(field):
    """🏔️ The upper outline of the terrain seen from the side: along x the highest ground of all rows."""
    line = []
    for i in range(len(field.xs) - 1):
        line += [(field.xs[i], max(top[0] for top in field.tops[i])), (field.xs[i + 1], max(top[1] for top in field.tops[i]))]
    return tidy(line)


def ground_line(z):
    """🌱️ The finished ground along x at a z of the plan, as a polyline (x, y) with its steps."""
    stops = sorted({M.X_PLOT[0], M.X_PLOT[1], *[x for x in (0.0, M.PATH_X[0], M.PATH_X[1], M.EDGE_X) if M.X_PLOT[0] < x < M.X_PLOT[1]]})
    line = []
    for a, b in zip(stops, stops[1:]):
        line += [(a, M.ground_y(a + 1e-6, z)), (b, M.ground_y(b - 1e-6, z))]
    return tidy(line)


def mm(v):
    """📏️ Paper millimetres of the drawing being lettered as metres of the model."""
    return v * PAPER[0] / 1000


def advance(text, height):
    """🔡️ The set width of a lettering of the given height, from Helvetica-like advance widths."""
    return sum(0.28 if c in "iljtfr.,:;'|· ()" else 0.86 if c in "mwMW" else 0.34 if c == "²" else 0.68 if c.isupper() else 0.57 for c in text) * height


def spot(a, b, half, h, clear):
    """🎯️ Where a dimension figure of half width `half` stands in its field a..b: centred, or beside a `clear` line that crosses the field; None when the field is too short."""
    pad = 0.3 * h
    for mid in [(a + b) / 2] + [line + side * (half + 0.5 * h) for line in clear if a < line < b for side in (1, -1)]:
        if a + half + pad <= mid <= b - half - pad and all(abs(mid - line) > half + 0.25 * h for line in clear):
            return mid
    return None


def chain(points, at, h, clear, along_x):
    """📏️ A dimension chain through `points` on the line `at` with ticks and the lengths in metres; a figure stands over its field, one too wide for it alternately on the far and the near side; along z the figures stand upright, readable from the right."""
    turn = (lambda p: p) if along_x else (lambda p: (p[1], p[0]))
    strokes = [[turn((points[0], at)), turn((points[-1], at))]]
    for p in points:
        strokes += [[turn((p - mm(0.53), at - mm(0.53))), turn((p + mm(0.53), at + mm(0.53)))], [turn((p, at - 0.5 * h)), turn((p, at + 0.5 * h))]]
    far = False
    for a, b in zip(points, points[1:]):
        label = figure(b - a)
        half = max(advance(label, 0.8 * h), advance(label.replace(".", ","), 0.8 * h)) / 2
        mid = spot(a, b, half, h, clear)
        far = mid is None and not far
        mid = (a + b) / 2 if mid is None else mid
        if along_x:
            letter("dimension", label, mid, at + (-1.5 if far else 0.7) * h, 0.8 * h, anchor="middle")
        else:
            side = (-0.7 if REVERSE[0] else -1.5) if far else (1.5 if REVERSE[0] else 0.7)
            letter("dimension", label, at - side * h, mid, 0.8 * h, anchor="middle", rotation=90)
    return strokes


def chain_x(xs, z, h, clear=()):
    """📏️ A dimension chain along x at paper height z."""
    return chain(xs, z, h, clear, True)


def chain_z(zs, x, h, clear=()):
    """📐️ A dimension chain along z (or along the height of a section or elevation) at paper x."""
    return chain(zs, x, h, clear, False)


def label_boxes():
    """⬜️ The boxes (x0, x1, y0, y1) of the upright letterings set so far, with a margin: furniture and other light lines are interrupted there."""
    out = []
    for t in TEXTS:
        if t.get("rotationDeg"):
            continue
        size = t["sizeMm"] * PAPER[0] / 1000
        w = max(advance(t["text"]["en"], size), advance(t["text"]["de"], size))
        x0 = t["x"] + {"start": 0.0, "middle": -w / 2, "end": -w}[t.get("anchor", "start")]
        out.append((x0 - 0.3 * size, x0 + w + 0.3 * size, t["y"] - 0.5 * size, t["y"] + 1.1 * size))
    return out


def masked(strokes, boxes):
    """✂️ Strokes without the parts that run through one of the boxes."""
    out = []
    for stroke in strokes:
        for a, b in zip(stroke, stroke[1:]):
            kept = [(0.0, 1.0)]
            for x0, x1, y0, y1 in boxes:
                t0, t1 = 0.0, 1.0
                for p, q in ((a[0] - b[0], a[0] - x0), (b[0] - a[0], x1 - a[0]), (a[1] - b[1], a[1] - y0), (b[1] - a[1], y1 - a[1])):
                    if abs(p) < 1e-12:
                        if q < 0:
                            t0, t1 = 1.0, 0.0
                    elif p < 0:
                        t0 = max(t0, q / p)
                    else:
                        t1 = min(t1, q / p)
                if t0 < t1:
                    kept = [part for u, v in kept for part in ((u, min(v, t0)), (max(u, t1), v)) if part[1] - part[0] > 1e-6]
            out += [[(a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u), (a[0] + (b[0] - a[0]) * v, a[1] + (b[1] - a[1]) * v)] for u, v in kept]
    return out


def level_marks(scale, x, levels):
    """🎚️ Level marks of a section or elevation at paper x: a triangle on a short line and the height against ±0.00."""
    h = LETTER[scale] * scale / 1000
    strokes = []
    for y in levels:
        label = level_figure(y)
        strokes.append([(x, y), (x + text_width(label, 0.8 * h) + 1.6 * h, y)])
        strokes.append([(x + 0.1 * h, y + 0.8 * h), (x + 0.6 * h, y), (x + 1.1 * h, y + 0.8 * h), (x + 0.1 * h, y + 0.8 * h)])
        letter("level", label, x + 1.4 * h, y + 0.3 * h, 0.8 * h)
    return strokes


def north_arrow(x, z):
    """🧭️ The north arrow about (x, z): a circle of 8 mm, one needle through its centre with its western half filled, the letter N outside the circle at the tip; north is uphill, towards -x. Returns its strokes and the filled half."""
    r, w = mm(4.0), mm(0.9)
    letter("north", "N", x - r - mm(1.0), z - mm(1.25), mm(2.5), anchor="end", de="N")
    return [circle((x, z), r, 32), [(x - r, z), (x, z + w), (x + r, z), (x, z - w), (x - r, z)]], [(x - r, z), (x, z - w), (x + r, z)]


def contours(step, x1=1e9):
    """🗻️ Contour lines of the natural slope in plan: across the plot uphill of the house and downhill of the terrace, beside the terrace between its side walls and the plot edges; as far as x1."""
    strokes = []
    n = math.ceil(M.terrain_y(M.X_PLOT[1]) / step)
    while n * step < M.terrain_y(M.X_PLOT[0]):
        x = 3.0 - n * step / M.SLOPE
        if x < x1 and (x < -0.2 or x > M.TROUGH_X + 0.2):
            strokes.append([(x, M.Z_PLOT[0]), (x, M.Z_PLOT[1])])
        elif x < x1 and not M.PATH_X[0] - 0.1 < x < M.PATH_X[1] + 0.1:
            strokes += [[(x, M.Z_PLOT[0]), (x, M.TERRACE_Z[0])], [(x, M.TERRACE_Z[1]), (x, M.Z_PLOT[1])]]
        n += 1
    return strokes


def stair_symbol(scale, storey, h):
    """🪜️ The stair of a floor plan: the treads below the cut, one diagonal break line, the flight above the cut dashed (on the ground floor the cellar flight shows below it), the handrail along the wall and the walking line from a dot at the lowest riser to an arrow at the highest, always pointing up, with `up` at the dot; the upper floor sees the arriving flight through its well."""
    level = LEVEL[scale]
    z0, z1 = M.STAIR_Z
    mid = (z0 + z1) / 2
    step = 1 if level <= 1 else 2
    risers = [M.STAIR_FOOT + M.GOING * n for n in range(0, M.RISERS, step)]
    cut_x = M.STAIR_FOOT + M.GOING * (1.0 / M.RISE - 0.5)
    tread = lambda x: [(x, z0), (x, z1)]
    foot = M.WELL[0] if storey == "upper-floor" else M.STAIR_FOOT
    solid, dash = [], []
    arrows = [[(M.STAIR_HEAD - 0.25, mid - 0.12), (M.STAIR_HEAD, mid), (M.STAIR_HEAD - 0.25, mid + 0.12)], circle((foot + 0.06, mid), 0.06, 8)]
    if storey == "upper-floor":
        solid += [tread(x) for x in risers if x >= M.WELL[0] - 1e-6] + [[(foot + 0.12, mid), (M.STAIR_HEAD, mid)]]
    else:
        solid += [tread(x) for x in risers if x < cut_x - 0.15] + [[(cut_x - 0.2, z0 - 0.08), (cut_x + 0.2, z1 + 0.08)], [(foot + 0.12, mid), (cut_x, mid)]]
        dash += dashed((cut_x, mid), (M.STAIR_HEAD, mid), 0.12, 0.08)
        for x in [x for x in risers if x > cut_x + 0.2]:
            if storey == "ground-floor":
                solid.append(tread(x))
            else:
                dash += dashed((x, z0), (x, z1), 0.12, 0.08)
    if level <= 1:
        solid.append([(foot if storey == "upper-floor" else M.STAIR_FOOT, z0 + 0.06), (M.STAIR_HEAD if storey == "upper-floor" else cut_x - 0.12, z0 + 0.06)])
        if storey == "upper-floor":
            letter("stair-up", "up", foot + 0.3, mid + 0.14, 0.8 * h, de="auf")
        else:
            letter("stair-up", "up", foot - 0.12, mid + 0.14, 0.8 * h, anchor="end", de="auf")
    return [("stair", solid, "detail"), ("stair-above", dash, "texture"), ("stair-arrow", arrows, "detail")]


def fixture_strokes(storey):
    """🛋️ The furniture and equipment of a storey as plan symbols."""
    strokes = []
    for id, kind, room, (a, b, c, d) in M.FIXTURES[storey]:
        box = [(a, c), (b, c), (b, d), (a, d), (a, c)]
        cx, cz = (a + b) / 2, (c + d) / 2
        long_x = b - a > d - c
        strokes.append(box)
        if kind in ("toilet", "tank"):
            strokes.append(circle((cx, cz), min(b - a, d - c) * (0.36 if kind == "toilet" else 0.46)))
        elif kind == "basin":
            strokes.append([(a + 0.07, c + 0.07), (b - 0.07, c + 0.07), (b - 0.07, d - 0.07), (a + 0.07, d - 0.07), (a + 0.07, c + 0.07)])
        elif kind == "shower":
            strokes += [[(a, c), (b, d)], [(a, d), (b, c)]]
        elif kind == "bath":
            strokes.append([(a + 0.08, c + 0.08), (b - 0.08, c + 0.08), (b - 0.08, d - 0.08), (a + 0.08, d - 0.08), (a + 0.08, c + 0.08)])
        elif kind == "bed":
            strokes.append([(a + 0.5, c), (a + 0.5, d)] if long_x else [(a, d - 0.5), (b, d - 0.5)])
            across = (c, d) if long_x else (a, b)
            count = 2 if across[1] - across[0] > 1.2 else 1
            for n in range(count):
                p0, p1 = across[0] + (across[1] - across[0]) * n / count + 0.1, across[0] + (across[1] - across[0]) * (n + 1) / count - 0.1
                strokes.append([(a + 0.08, p0), (a + 0.42, p0), (a + 0.42, p1), (a + 0.08, p1), (a + 0.08, p0)] if long_x else [(p0, d - 0.08), (p0, d - 0.42), (p1, d - 0.42), (p1, d - 0.08), (p0, d - 0.08)])
        elif kind in ("wardrobe", "shelf"):
            strokes.append([(a, c), (b, d)])
        elif kind == "washer":
            strokes.append(circle((cx, cz), 0.2))
        elif kind == "kitchen-run":
            strokes += [[(b - 0.05, c), (b - 0.05, d)], circle((cx, c + 1.3), 0.11, 8), circle((cx, c + 1.65), 0.11, 8), [(a + 0.1, c + 2.3), (b - 0.1, c + 2.3), (b - 0.1, c + 2.9), (a + 0.1, c + 2.9), (a + 0.1, c + 2.3)]]
        elif kind == "island":
            strokes.append([(a + 0.15, cz - 0.4), (b - 0.15, cz - 0.4), (b - 0.15, cz + 0.4), (a + 0.15, cz + 0.4), (a + 0.15, cz - 0.4)])
        elif kind in ("sofa", "armchair"):
            back = 0.2
            strokes.append([(a, d - back), (b, d - back)] if long_x or kind == "armchair" else [(a + back, c), (a + back, d)])
            strokes += [[(a + 0.15, c), (a + 0.15, d - back)], [(b - 0.15, c), (b - 0.15, d - back)]] if long_x or kind == "armchair" else [[(a + back, c + 0.15), (b, c + 0.15)], [(a + back, d - 0.15), (b, d - 0.15)]]
        elif kind == "heat-pump":
            strokes += [[(a, c), (b, d)], [(a, d), (b, c)]]
    return strokes


def opening_strokes(storey, level):
    """🚪️ Door leaves with their quarter-circle swing, sliding leaves with their arrow."""
    swings, slides = [], []
    for o in M.OPENINGS[storey]:
        if o["swing"]:
            hinge, closed, opened = M.swing_of(o)
            swings += [[hinge, opened], arc(hinge, closed, opened, 16)]
        elif o["kind"] == "sliding" and level <= 1:
            run, at, t = M.wall_of(o)
            inside = o["wall"] in ("south", "front") or o["id"] in ("sliding-dressing", "door-wc", "door-master-bath")
            c = at + (-0.22 if inside else t + 0.2) if o["wall"] != "spine" else at - 0.2
            a, b = o["lo"] + 0.15, o["hi"] - 0.15
            if o["id"] in ("glazing-panel-west", "sliding-living"):
                a, b = b, a
            head = 0.2 if b > a else -0.2
            line = [[(a, c), (b, c)], [(b - head, c - 0.08), (b, c), (b - head, c + 0.08)]]
            slides += line if run == "x" else [[(y, x) for x, y in stroke] for stroke in line]
    return [("door-swings", swings, "detail"), ("sliding-arrows", slides, "texture")]


def within(point, outline):
    """📍️ Whether a point lies inside a closed outline (even-odd)."""
    x, y = point
    return sum(1 for (ax, ay), (bx, by) in zip(outline, outline[1:] + outline[:1]) if (ay > y) != (by > y) and x < ax + (y - ay) / (by - ay) * (bx - ax)) % 2 == 1


def free_spot(want, outline, half, below, above, strokes):
    """🧭️ The place nearest to `want` where a label field (half width, depth below and height above its anchor) lies whole inside the room outline and touches neither a stroke of furniture, fixtures, door swings or stair nor an earlier lettering; None when the room has no such floor."""
    xs, zs = [p[0] for p in outline], [p[1] for p in outline]
    taken = label_boxes()
    best = None
    for i in range(int((max(xs) - min(xs)) / 0.05) + 1):
        for j in range(int((max(zs) - min(zs)) / 0.05) + 1):
            x, z = min(xs) + 0.05 * i, min(zs) + 0.05 * j
            box = (x - half, x + half, z - below, z + above)
            rim = [(u, v) for u in (box[0], x, box[1]) for v in (box[2], z, box[3])]
            score = math.dist((x, z), want)
            if (best is not None and score >= best[0]) or not all(within(q, outline) for q in rim):
                continue
            if any(box[0] < t[1] and t[0] < box[1] and box[2] < t[3] and t[2] < box[3] for t in taken):
                continue
            if any(sum(math.dist(c, d) for c, d in masked([[a, b]], [box])) < math.dist(a, b) - 1e-6 for stroke in strokes for a, b in zip(stroke, stroke[1:])):
                continue
            best = (score, rnd(x), rnd(z))
    return best and best[1:]


def room_labels(storey, level, h, legend_at, strokes=()):
    """🏷️ Room names with their areas at 1:50 and 1:100, each on free floor nearest to its authored place ({@link free_spot}); room numbers with a legend at 1:200."""
    number = sum(len(M.ROOMS[s]) for s in M.STOREYS[:M.STOREYS.index(storey)])
    for row, (id, en, de, use, outline, (x, z), *_) in enumerate(M.ROOMS[storey]):
        area = f"{abs(M.area(outline)):.1f} m²"
        if level <= 1:
            name, small = mm(NAME_MM), mm(AREA_MM)
            found = free_spot((x, z), outline, max(advance(en, name), advance(de, name), advance(area, small)) / 2 + 0.2 * name, 1.5 * small + 0.3 * name, 1.2 * name, strokes)
            if found is None:
                raise SystemExit(f"no free floor for the label of {storey} {id} at level {level}")
            letter("room-name", en, found[0], found[1], name, anchor="middle", de=de)
            letter("room-area", area, found[0], found[1] - 1.5 * small, small, anchor="middle")
        elif level == 2:
            figure = str(number + row + 1)
            letter("room-number", figure, x, z - 0.3 * h, 0.8 * h, anchor="middle")
            lz = legend_at[1] - 1.4 * h * row
            letter("legend-name", f"{figure} {en}", legend_at[0], lz, 0.8 * h, de=f"{figure} {de}")
            letter("legend-area", area, legend_at[0] + 19 * h, lz, 0.8 * h, anchor="end")


class Set:
    """🗂️ The drawings of one scale, made from its solids."""

    def __init__(self, scale, things, moving):
        self.scale, self.level, self.h = scale, LEVEL[scale], LETTER[scale] * scale / 1000
        self.field = M.site(self.level, True)
        self.prisms = [t for t in things if isinstance(t, Prism)]
        self.moving = moving

    def beyond(self, viewpoint, facing, lo, hi, plain, keep, extras=True, blind=lambda p: False, lawn=False):
        """🖼️ What lies beyond the cut (or the whole exterior), as (nearness, shape) in paint order material: every prism, the moving parts and the pipe; a `blind` prism is drawn without its holes and, inside the house, without its doorways (a wall that faces away shows no openings through the glass in front of it, an inner wall beyond a section shows no doorways from 1:200); at 1:500 a sliding panel seen on edge in a floor plan or section is left out; with `lawn` the faces end at the lawn in front of the terrace and every garden step is a trace darker than the one above, so that its tread draws a line."""
        items = []
        for p in self.prisms:
            if not keep(p):
                continue
            source = p
            if blind(p) and (p.holes or p.inside):
                source = copy.copy(p)
                source.holes = []
                if p.inside:
                    us, vs = [q[0] for q in p.poly], [q[1] for q in p.poly]
                    source.poly = [(min(us), min(vs)), (max(us), min(vs)), (max(us), max(vs)), (min(us), max(vs))]
            faces = project(source, viewpoint, facing, lo, hi)
            if lawn:
                faces = [(rings, near) for rings, near in ((above_lawn(p.id, rings, near), near) for rings, near in faces) if rings]
            for n, (rings, near) in enumerate(faces):
                role = "body" if p.role == "ground" and p.mat != "water" else ("glazing" if p.role == "glazing" else (p.role if plain and p.role in ("body", "detail") else "detail"))
                shape = fill_shape(p.id if n == 0 else f"{p.id}-{n + 1}", rings, role, p.tone if p.role != "glazing" else 0.55, p.mat, p.bone)
                if lawn and p.id == "garden-steps":
                    shape["tone"] -= 0.002 * n
                if p.region:
                    shape["region"] = p.region
                items.append((near, shape))
        for name, bone, stand_in, role, region in moving_stand_ins() if extras else ():
            found = project(stand_in, viewpoint, facing, lo, hi)
            if not found or (self.level == 3 and not plain and role == "glazing" and stand_in.ax == "x" and viewpoint != "front"):
                continue
            shape = {"id": name, "bone": bone, "role": role, "z": 0, "filled": True, "tone": 0.55 if role == "glazing" else 0.62, "material": stand_in.mat, "kind": "body", "of": self.moving[bone]}
            if region:
                shape["region"] = region
            items.append((found[0][1] + 0.001, shape))
        v = VIEW[viewpoint][2]
        sign = NEAR[(viewpoint, facing)]
        for id, points, radius, mat, tone in pipe_parts() if extras else ():
            outline = tube(points, radius, viewpoint, lo, hi)
            if outline and (self.level < 3 or id != "pipe-base-plate") and (self.level < 2 or id != "pipe-head-plate"):
                items.append((max(sign * p[v] for p in points if lo <= p[v] <= hi) + radius, fill_shape(id, [outline], "body" if plain else "detail", tone, mat, "site")))
        return items

    def cuts(self, viewpoint, plane, keep, window=None):
        """🔪️ What the plane cuts: one poché per material without seams between its solids, shapes that are not rectilinear on their own; furniture is never poché, a section shows what of it lies beyond the plane."""
        by_material, single = {}, []
        for p in self.prisms:
            if not keep(p) or p.flags.get("furniture"):
                continue
            for face in cut(p, viewpoint, plane):
                if window:
                    face = [clip(clip(ring, 0, window[0], window[1]), 1, window[2], window[3]) for ring in face]
                    if len(face[0]) < 3:
                        continue
                (by_material.setdefault(p.mat, []) if rectilinear(face) else single).append(face if rectilinear(face) else (p, face))
        shapes = []
        def cut_shape(id, rings, mat, terrain=False):
            tone = (0.8 if terrain else 0.5 if mat in ("glass", "water") else 0.88) if self.level <= 1 else (0.6 if terrain else 0.22)
            shape = fill_shape(id, rings, "body", tone, mat, "site" if terrain else "house", penMm=SECTION_PEN[self.scale], cut=True)
            name = HATCH_OF.get(mat)
            if self.level <= 1 and name and not (self.scale == 100 and name in ("screed", "timber")):
                shape["hatch"] = name
            return shape
        for mat in sorted(by_material):
            for n, part in enumerate(union(by_material[mat])):
                shapes.append(cut_shape(f"cut-{mat}-{n + 1}", part, mat))
        for p, face in single:
            shapes.append(cut_shape(f"cut-{p.id}", face, p.mat))
        return shapes, cut_shape

    def assemble(self, id, kind, title, viewpoint, facing, layers, plane=None, label=None, storey=None):
        """📄️ One drawing from its layers of shapes in paint order."""
        shapes = [shape for layer in layers for shape in layer]
        for n, shape in enumerate(shapes):
            shape["z"] = n + 1
        drawing = {"id": id, "kind": kind, "title": title, "viewpoint": viewpoint, "facing": facing}
        if plane is not None:
            drawing["section"] = {"plane": plane, "label": {"en": label[0], "de": label[1]}}
        if storey:
            drawing["storey"] = storey
        drawing["geometry"] = shapes + list(TEXTS)
        return drawing

    def begin(self, facing="forward"):
        """🧽️ Starts the lettering of a drawing."""
        PAPER[0] = self.scale
        REVERSE[0] = facing == "reverse"
        del TEXTS[:]

    def notes(self, groups):
        """🖊️ Stroke groups as shapes."""
        return [strokes_shape(name, strokes, role) for name, strokes, role in groups if strokes]

    def earth(self, storey, plane):
        """🟫️ The ground a floor plan cuts: a hatched strip of 0.4 m behind the line where the cut plane meets the slope and along the buried walls, and that line in the heavy pen."""
        k, (bx0, _), (bz0, bz1), rz1 = M.STRIP, M.X_BOX, M.Z_BOX, M.Z_BAR[1]
        edge = []
        if storey == "cellar":
            parts = union([[rect(bx0 - k, k, bz0 - k, bz1 + k)]], [[rect(bx0, 0.0, bz0, bz1)]])
        elif storey == "ground-floor":
            xe = 3.0 - plane / M.SLOPE
            z0, z1 = M.Z_PLOT
            parts = union([[r] for r in (rect(xe - k, xe, z0, bz0), rect(xe - k, xe, rz1, z1), rect(bx0 - k, xe, bz0 - k, bz0), rect(bx0 - k, bx0, bz0 - k, rz1 + k), rect(bx0 - k, xe, rz1, rz1 + k))])
            edge = [[(xe, z0), (xe, bz0)], [(xe, rz1), (xe, z1)]]
        else:
            return []
        shapes = [{**fill_shape(f"earth-{n + 1}", part, "texture", 0.9, "soil", "site"), "hatch": "soil"} for n, part in enumerate(parts)] if self.level <= 1 else []
        return shapes + ([strokes_shape("earth-line", edge, "body", SECTION_PEN[self.scale], "site")] if edge else [])

    def north(self, x, z):
        """🧭️ The shapes of the north arrow about (x, z)."""
        strokes, half = north_arrow(x, z)
        return [strokes_shape("north-arrow", strokes, "detail"), fill_shape("north-needle", [half], "detail", 0.1, "frame", "site")]

    def floor_plan(self, id, title, storey, label):
        """🗺️ A floor plan: what lies below the cut, stair, furniture and door symbols, the cut walls as poché, the cut ground as a strip, what hangs above dashed, names, level, dimensions and north arrow; the garden is cropped without a frame."""
        self.begin()
        level, h = self.level, self.h
        floor = M.FLOOR[storey]
        plane = rnd(floor + 1.0)
        x0, x1, z0, z1 = WINDOW[storey]
        fixtures = {id for id, *_ in M.FIXTURES[storey]}
        symbol = lambda p: p.id.startswith(PLAN_SKIP) or p.id.endswith("-handrail") or p.id in fixtures
        lines = contours(0.5, x1) if storey == "ground-floor" and level <= 2 else []
        keep = lambda p: not symbol(p) and ((p.bone in ("site", "pool-water")) == (storey == "ground-floor") or p.bone == "house")
        items = self.beyond("plan", "forward", floor - 0.6, plane, False, lambda p: keep(p) and p.bone == "house" and not p.id.startswith("wall-"), storey != "ground-floor") + (self.beyond("plan", "forward", -1e9, plane, False, lambda p: keep(p) and p.bone != "house") if storey == "ground-floor" else [])
        items = [item for item in items if item[1]["id"] != "red-pipe" or storey == "ground-floor"]
        lower = [shape for _, shape in sorted(items, key=lambda item: item[0])]
        symbols = []
        if level <= 2:
            symbols += stair_symbol(self.scale, storey, h)
        if level <= 1:
            symbols += [("furniture", fixture_strokes(storey), "texture")] + opening_strokes(storey, level)
        shapes, cut_shape = self.cuts("plan", plane, lambda p: not symbol(p) and (p.bone == "house" or storey == "ground-floor"))
        ellipse = tube_cut(M.pipe_axis(41)[0], M.PIPE_D / 2, plane) if storey == "ground-floor" else None
        if ellipse:
            shapes.append(fill_shape("cut-red-pipe", [ellipse], "body", 0.38, "red-steel", "site", penMm=SECTION_PEN[self.scale], cut=True))
        above, high = [], []
        for o in M.OPENINGS[storey] if level <= 1 else ():
            if o["kind"] == "window" and o["sill"] >= 1.0:
                run, at, t = M.wall_of(o)
                for a, b in [((o["lo"], c), (o["hi"], c)) for c in (at, at + t)] + [((e, at), (e, at + t)) for e in (o["lo"], o["hi"])]:
                    high += dashed(a, b, 0.1, 0.06) if run == "x" else dashed(a[::-1], b[::-1], 0.1, 0.06)
        masks, lawn = [], []
        if storey == "ground-floor":
            if level <= 2:
                bx1, (bz0, bz1) = M.X_BOX[1], M.Z_BOX
                above = dashed((0, bz0), (bx1, bz0), 0.3, 0.15) + dashed((bx1, bz0), (bx1, bz1), 0.3, 0.15) + dashed((bx1, bz1), (0, bz1), 0.3, 0.15)
                (lx0, lx1), (lz0, lz1) = M.ROOFLIGHT
                for a, b in (((lx0, lz0), (lx1, lz0)), ((lx1, lz0), (lx1, lz1)), ((lx1, lz1), (lx0, lz1)), ((lx0, lz1), (lx0, lz0))):
                    above += dashed(a, b, 0.2, 0.1)
                axis = [(p[0], p[2]) for p in M.pipe_axis(41)[0] if p[1] > plane]
                for side in (-1, 1):
                    above += dashed((axis[0][0], axis[0][1] + side * M.PIPE_D / 2), (axis[-1][0], axis[-1][1] + side * M.PIPE_D / 2), 0.2, 0.1)
            if level <= 1:
                mid = (M.STEPS_Z[0] + M.STEPS_Z[1]) / 2
                symbols.append(("garden-steps-treads", [[(M.EDGE_X + M.STEPS_GOING * n, M.STEPS_Z[0]), (M.EDGE_X + M.STEPS_GOING * n, M.STEPS_Z[1])] for n in range(1, M.STEPS_N)] + [[(M.STEPS_FOOT + 0.3, mid), (M.EDGE_X + 0.05, mid)], [(M.EDGE_X + 0.3, mid - 0.12), (M.EDGE_X + 0.05, mid), (M.EDGE_X + 0.3, mid + 0.12)], circle((M.STEPS_FOOT + 0.3, mid), 0.06, 8)], "detail"))
                symbols.append(("pool-steps-treads", [[(M.POOL_X[0], M.POOL_Z[0] + 0.3 * n), (M.POOL_X[0] + 1.2, M.POOL_Z[0] + 0.3 * n)] for n in range(1, 5)] + [[(M.POOL_X[0] + 1.2, M.POOL_Z[0]), (M.POOL_X[0] + 1.2, M.POOL_Z[0] + 1.2)]], "texture"))
            (px0, px1), (pz0, pz1), e = M.X_PLOT, M.Z_PLOT, 0.2
            masks = [fill_shape(f"crop-{n + 1}", [ring], "detail", 1.0, "lawn", "site", mask=True) for n, ring in enumerate((rect(px0 - e, px1 + e, pz0 - e, z0), rect(px0 - e, px1 + e, z1, pz1 + e), rect(x1, px1 + e, z0, z1), rect(px0 - e, px0 + 0.03, z0, z1)))]
            lawn = [fill_shape("terrain", [rect(px0, px1, pz0, pz1)], "texture", self.field.tone, "lawn", "site")]
        marks = []
        if level <= 2:
            lx, lz = LEVEL_AT[storey]
            letter("level", level_figure(floor), lx, lz, 0.8 * h)
            marks.append(("level-mark", [[(lx - 1.2 * h, lz), (lx - 0.2 * h, lz), (lx - 0.7 * h, lz + 0.8 * h), (lx - 1.2 * h, lz)]], "detail"))
        room_labels(storey, level, h, (x0, z0 - mm(34)), [stroke for _, strokes, _ in symbols + marks for stroke in strokes] + (above if storey == "ground-floor" else []))
        site, small = mm(SITE_MM), mm(AREA_MM)
        if storey == "upper-floor" and level <= 1:
            letter("site-label", "Flat roof", -4.0, 8.6, site, anchor="middle", de="Flachdach")
            letter("site-label", "gravel, 1.5 % fall to the outlet", -4.0, 8.6 - 1.5 * small, small, anchor="middle", de="Kies, 1,5 % Gefälle zum Ablauf")
            letter("site-label", "Rooflight", -5.45, 5.2, small, anchor="middle", de="Oberlicht")
            marks.append(("roof-drains", [circle((-4.0, 11.0), 0.08, 12)], "texture"))
            marks.append(("roof-fall", [[(-4.0, 9.2), (-4.0, 10.6)], [(-4.12, 10.35), (-4.0, 10.6), (-3.88, 10.35)]], "texture"))
        if storey == "ground-floor" and level <= 1:
            for en, de, x, z in (("Terrace", "Terrasse", 1.25, 8.4), ("Pool", "Pool", 4.25, 7.6), ("Forecourt", "Vorplatz", 1.8, 2.2), ("Access", "Zugang", 3.0, -5.5), ("Gravel", "Kies", 4.7, 1.6), ("Lawn", "Rasen", 8.2, 9.6), ("Sun deck", "Sonnendeck", 3.0, 12.8), ("Lower seat", "Sitzplatz", 10.02, 5.5), ("Landing", "Podest", 10.02, -4.05)):
                letter("site-label", en, x, z, site, anchor="middle", de=de)
            letter("site-label", "Drop 0.75 m", 7.4, 13.0, small, anchor="middle", de="Absturzhöhe 0,75 m")
        boxes = label_boxes()
        symbols = [(name, masked(strokes, boxes) if role == "texture" else strokes, role) for name, strokes, role in symbols]
        ground = lawn + self.notes([("contours", masked(lines, boxes), "texture")])
        floors = [fill_shape(f"floor-{id}", [list(outline)], "texture", M.TONE["paving" if use == "loggia" else "screed"], "paving" if use == "loggia" else "screed") for id, en, de, use, outline, *_ in M.ROOMS[storey]]
        floors.append(fill_shape("floor-stair", [rect(M.STAIR_FOOT, M.STAIR_HEAD, *M.STAIR_Z)], "texture", M.TONE["concrete"], "concrete"))
        furniture = [fill_shape(f"fixture-{id}", [rect(a, b, c, d)], "texture", M.TONE[M.FURNITURE[kind][2]], M.FURNITURE[kind][2]) for id, kind, room, (a, b, c, d) in M.FIXTURES[storey]] if level <= 1 else []
        rows_x, rows_z = CHAINS[storey]
        rows_x, rows_z = (rows_x, rows_z) if level <= 1 else (rows_x[-1:], rows_z[-1:])
        if storey == "upper-floor" and level == 0:
            rows_x = [[M.X_BOX[0]] + [v for _, c, w, _, _ in M.BEAM_WINDOWS["west"] for v in (round(c - w / 2, 4), round(c + w / 2, 4))] + [M.X_BOX[1]]] + rows_x
        chain = []
        for n, row in enumerate(rows_x):
            chain += chain_x(row, z0 - mm(10 + 7 * n), h, (SECTION_B, SECTION_C) if level <= 2 else ())
        for n, row in enumerate(rows_z):
            chain += chain_z(row, x0 - mm(10 + 7 * n), h, (SECTION_A,) if level <= 2 else ())
        if storey == "upper-floor" and level <= 1:
            chain += chain_z(FRONT_CHAIN, x1 + mm(10), h, (SECTION_A,))
        marks += [("dimensions", chain, "texture")]
        earth = self.earth(storey, plane)
        layers = [ground, earth if storey == "cellar" else [], lower, floors, furniture, self.notes(symbols), earth if storey != "cellar" else [], shapes, masks, self.notes([("above", above, "texture"), ("high-windows", high, "texture")] + marks), self.north(x1 + mm(4 if storey == "cellar" and self.scale == 200 else -6), z1 + mm(10))]
        return self.assemble(id, "floor-plan", title, "plan", "forward", layers, plane, label, storey)

    def top_plan(self, id, kind, title):
        """🛰️ Roof plan or site plan: the plot with its contours, the house and the garden from above, levels, dimensions, north arrow."""
        self.begin()
        h = self.h
        (x0, x1), (z0, z1) = M.X_PLOT, M.Z_PLOT
        ground = [fill_shape("terrain", [rect(x0, x1, z0, z1)], "body", self.field.tone, "lawn", "site")] + self.notes([("contours", contours(0.5 if self.level <= 2 else 1.0), "texture")])
        items = self.beyond("plan", "forward", -1e9, 1e9, True, lambda p: not p.inside)
        marks = [("dimensions", chain_x([x0, M.X_BOX[0], 0.0, M.X_BOX[1], x1], z0 - mm(10), h, (SECTION_B, SECTION_C)) + chain_z([z0, M.Z_BOX[0], M.Z_BOX[1], M.Z_BAR[1], z1], x0 - mm(10), h, (SECTION_A,)), "texture")]
        if kind == "roof-plan" and self.level <= 1:
            marks.append(("roof-drains", [circle(at, 0.08, 12) for at in ((-7.0, 0.0), (8.9, 0.0), (-4.0, 11.0))], "texture"))
        for y, mx, mz in ((M.Y_ROOF, 1.0, 1.2), (M.Y_BAR_ROOF, -5.5, 8.4), (0.0, 1.0, 9.0)):
            letter("level", level_figure(y), mx, mz, 0.8 * h)
        if kind == "site-plan":
            letter("house-name", "Slope Cantilever House", 4.0, -1.2, 0.8 * h, anchor="middle", de="Hanghaus mit Auskragung")
        return self.assemble(id, kind, title, "plan", "forward", [ground, [s for _, s in sorted(items, key=lambda item: item[0])], self.notes(marks), self.north(x1 - mm(6), z1 + mm(10))])

    def upright(self, id, kind, title, viewpoint, facing, plane=None, label=None, standard=False):
        """🏛️ A section or an elevation. A section: the terrain and what lies beyond far to near, the cut as poché. An elevation of the set: what one sees in pens that thin with depth, over one heavy ground line with a hatched strip of 0.4 m, nothing below it; the standard views keep the whole site block."""
        self.begin(facing)
        h, field = self.h, self.field
        px, py, v = VIEW[viewpoint]
        sign = NEAR[(viewpoint, facing)]
        drawn = plane is None and not standard
        uphill = M.X_BOX[0] - M.STRIP - 0.05
        lo, hi = -1e9, 1e9
        if plane is not None:
            lo, hi = (plane, 1e9) if viewpoint == "elevation" else (-1e9, plane)
        elif drawn and viewpoint == "front" and sign < 0:
            lo = uphill
        far = [o["id"] for storey in M.STOREYS for o in M.OPENINGS[storey] if o["wall"] in FAR_WALLS[(viewpoint, facing)]]
        sideways = ("east-end-wall-lining-", *(("west-wall-lining-", "east-wall-lining-") if drawn else ())) if viewpoint == "front" else ("north-wall-lining-",)
        seen = lambda p: not p.inside and not p.id.startswith(sideways) and not (self.level == 3 and p.mat == "paving") and not any(p.id == id or p.id.startswith(id + "-") for id in far) and not (("-rib-" in p.id or "-lining-" in p.id) and p.id.startswith(tuple(f"{w}-" for w in FAR_WALLS[(viewpoint, facing)])))
        items = self.beyond(viewpoint, facing, lo, hi, plane is None, lambda p: seen(p) if plane is None else not (self.level == 3 and p.id.startswith("roof-guard")), blind=lambda p: p.id.startswith(tuple(f"{w}-" for w in FAR_WALLS[(viewpoint, facing)])) if plane is None else self.level >= 2 and p.inside, lawn=viewpoint == "front" and sign > 0)
        close = lambda line, base: [line + [(line[-1][0], base), (line[0][0], base)]]
        pens = DEPTH_PEN[self.scale]
        below = []
        if drawn:
            front = max(near for near, shape in items if shape["bone"] == "house")
            for near, shape in items:
                if shape["role"] == "body":
                    shape["penMm"] = pens[0] if near >= front - 1.5 else pens[1] if near >= front - 11 else pens[2]
            if viewpoint == "elevation":
                line = ground_line(M.Z_PLOT[0] + 0.01 if sign < 0 else M.Z_PLOT[1] - 0.01)
            else:
                y = M.terrain_y(M.X_PLOT[1] if sign > 0 else uphill)
                line = [(M.Z_PLOT[0] - 0.2, y), (M.Z_PLOT[1] + 0.2, y)]
                if sign > 0:
                    foot = M.terrain_y(M.EDGE_X)
                    items.append((M.EDGE_X + 0.01, {**fill_shape("lawn-slope", [rect(M.Z_PLOT[0], M.Z_PLOT[1], y, foot)], "body", field.tone, "lawn", "site", penMm=pens[2]), "region": "terrain"}))
            below = [fill_shape("ground-mask", close(line, field.datum - 0.2), "detail", 1.0, "lawn", "site", mask=True)]
            below.append(fill_shape("ground-lawn", [line + [(x, y - 0.4) for x, y in reversed(line)]], "texture", field.tone, "lawn", "site"))
            if self.level <= 1:
                below.append({**fill_shape("ground-strip", [[(x, y - 0.08) for x, y in line] + [(x, y - 0.4) for x, y in reversed(line)]], "texture", 0.7, "soil", "site"), "hatch": "soil"})
            below.append(strokes_shape("ground-line", [line], "body", SECTION_PEN[self.scale], "site"))
        elif viewpoint == "elevation":
            edge = M.Z_PLOT[0] + 0.01 if sign < 0 else M.Z_PLOT[1] - 0.01
            row = M.Z_PLOT[1] - 0.01 if plane is not None else edge
            items.append((-1e6 if plane is not None else 1e6, {**fill_shape("terrain", close(field.profile_x(row) if plane is not None else skyline(field), field.datum), "body", field.tone, "lawn", "site"), "region": "terrain"}))
        elif plane is None:
            for n, (near, part, shade) in enumerate(hill_bands(field.datum)):
                items.append((near, {**fill_shape(f"terrain-{n + 1}", part, "body", field.tone + shade, "lawn", "site"), "region": "terrain"}))
        else:
            for n, (near, part) in enumerate(terrain_bands(field, facing, hi, 2e-4 * RANGE_END[self.scale])):
                items.append((near, {**fill_shape(f"terrain-{n + 1}", part, "body", field.tone, "lawn", "site"), "region": "terrain"}))
        shapes = []
        if plane is not None:
            shapes, cut_shape = self.cuts(viewpoint, plane, lambda p: True)
            profile = field.profile_x(plane) if viewpoint == "elevation" else field.profile_z(plane)
            shapes.insert(0, cut_shape("cut-terrain", close(profile, field.datum), "soil", True))
        (a0, a1), along = (M.X_PLOT, [M.X_BOX[0], 0.0, M.X_BOX[1]]) if viewpoint == "elevation" else (M.Z_PLOT, [M.Z_BOX[0], M.Z_BOX[1], M.Z_BAR[1]])
        storeys = ([M.Y_CELLAR] if plane is not None else []) + [ZERO, M.Y_UPPER, M.Y_PARAPET + M.COPING]
        top = M.Y_PARAPET + M.COPING
        marks = [("dimensions", chain_x(along, top + mm(10), h) + chain_z(storeys, a0 - mm(10), h) + chain_z([storeys[0], storeys[-1]], a0 - mm(17), h), "texture"), ("levels", level_marks(self.scale, a1 + h, storeys), "detail")]
        return self.assemble(id, kind, title, viewpoint, facing, [[s for _, s in sorted(items, key=lambda item: item[0])], shapes, below, self.notes(marks)], plane, label)

    def all(self):
        """🗂️ Three floor plans, roof plan, three sections and four elevations; at 1:500 the site plan, the floor plans, one section through the cantilever and the elevations."""
        T = lambda en, de: {"en": en, "de": de}
        plans = [
            self.floor_plan("cellar-plan", T("Cellar plan", "Grundriss Keller"), "cellar", ("LG", "UG")),
            self.floor_plan("ground-floor-plan", T("Ground floor plan", "Grundriss Erdgeschoss"), "ground-floor", ("GF", "EG")),
            self.floor_plan("upper-floor-plan", T("Upper floor plan", "Grundriss Obergeschoss"), "upper-floor", ("UF", "OG")),
        ]
        section_a = lambda: self.upright("section-a", "section", T("Section A-A", "Schnitt A-A"), "elevation", "forward", SECTION_A, ("A-A", "A-A"))
        if self.scale != 500:
            out = plans + [
                self.top_plan("roof-plan", "roof-plan", T("Roof plan", "Dachaufsicht")),
                section_a(),
                self.upright("section-b", "section", T("Section B-B", "Schnitt B-B"), "front", "forward", SECTION_B, ("B-B", "B-B")),
                self.upright("section-c", "section", T("Section C-C", "Schnitt C-C"), "front", "forward", SECTION_C, ("C-C", "C-C")),
            ]
        else:
            out = [self.top_plan("site-plan", "site-plan", T("Site plan", "Lageplan"))] + plans + [section_a()]
        return out + [
            self.upright("west-elevation", "elevation", T("West elevation", "Ansicht West"), "elevation", "forward"),
            self.upright("east-elevation", "elevation", T("East elevation", "Ansicht Ost"), "elevation", "reverse"),
            self.upright("south-elevation", "elevation", T("South elevation (valley)", "Ansicht Süd (Tal)"), "front", "forward"),
            self.upright("north-elevation", "elevation", T("North elevation (hill)", "Ansicht Nord (Hang)"), "front", "reverse"),
        ]

    def standard(self, viewpoint):
        """🖼️ One of the three standard views: the exterior without lettering."""
        if viewpoint == "plan":
            drawing = self.top_plan("plan", "roof-plan", {})
        else:
            drawing = self.upright(viewpoint, "elevation", {}, viewpoint, "forward", standard=True)
        return [s for s in drawing["geometry"] if s.get("kind") != "text" and s["id"] not in ("dimensions", "levels", "north-arrow", "north-needle", "contours", "roof-drains")]
