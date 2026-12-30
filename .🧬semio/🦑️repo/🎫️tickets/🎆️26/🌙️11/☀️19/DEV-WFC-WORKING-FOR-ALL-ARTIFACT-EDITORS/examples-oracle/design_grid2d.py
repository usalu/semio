"""Authoring model of the three grid2d examples: inks, base drawings per quarter turn and sockets in north, east, south, west order."""

F, L, D = "fill", "line", "disc"


def rect(ink, x0, y0, x1, y1):
    return (F, ink, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)])


def line(ink, width, *points):
    return (L, ink, width, list(points))


def disc(ink, x, y, r):
    return (D, ink, x, y, r)


def turned(sockets, turns):
    for _ in range(turns):
        sockets = sockets[3] + sockets[:3]
    return sockets


def build(bases, tiles):
    out = []
    for tile_id, label, weight, base, turns in tiles:
        sockets, marks = bases[base]
        out.append(dict(id=tile_id, label=label, weight=float(weight), base=base, turns=turns, sockets=turned(sockets, turns), marks=marks))
    return sorted(out, key=lambda t: t["id"])


def family(name, label, weight, base, turns):
    names = ("north", "east", "south", "west")
    return [(f"{name}-{names[t]}", f"{label} {names[t].title()}", weight, base, t) for t in turns]


#region circuit
BOARD, COPPER, SOLDER, BODY, SILK, AMBER, HOLE = "BOARD", "COPPER", "SOLDER", "BODY", "SILK", "AMBER", "HOLE"
CIRCUIT_INKS = dict(BOARD=(16, 92, 66), COPPER=(233, 180, 76), SOLDER=(214, 222, 230), BODY=(28, 30, 38), SILK=(220, 238, 228), AMBER=(240, 101, 67), HOLE=(8, 46, 33))
bg = rect(BOARD, 0, 0, 1, 1)


def chip(x0, y0, x1, y1, mark_x, mark_y):
    return [rect(BODY, x0, y0, x1, y1), disc(SILK, mark_x, mark_y, 0.05)]


def chip_pins(side_x=None, side_y=None):
    out = []
    for offset in (0.3, 0.5, 0.7):
        if side_x is not None:
            out.append(line(SOLDER, 0.06, (side_x, offset), (0.25 if side_x == 0 else 0.75, offset)))
        if side_y is not None:
            out.append(line(SOLDER, 0.06, (offset, side_y), (offset, 0.25 if side_y == 0 else 0.75)))
    return out


CIRCUIT_BASES = {
    "blank": ("....", [bg]),
    "holes": ("....", [bg, disc(COPPER, 0.25, 0.25, 0.08), disc(HOLE, 0.25, 0.25, 0.035), disc(COPPER, 0.75, 0.75, 0.08), disc(HOLE, 0.75, 0.75, 0.035)]),
    "label": ("....", [bg, line(SILK, 0.035, (0.22, 0.4), (0.78, 0.4)), line(SILK, 0.035, (0.22, 0.55), (0.6, 0.55)), disc(SILK, 0.72, 0.56, 0.04)]),
    "straight": ("t.t.", [bg, line(COPPER, 0.14, (0.5, 0), (0.5, 1))]),
    "resistor": ("t.t.", [bg, line(COPPER, 0.14, (0.5, 0), (0.5, 1)), rect(SOLDER, 0.34, 0.26, 0.66, 0.74), rect(AMBER, 0.34, 0.36, 0.66, 0.42), rect(BODY, 0.34, 0.47, 0.66, 0.53), rect(COPPER, 0.34, 0.58, 0.66, 0.64)]),
    "corner": ("tt..", [bg, line(COPPER, 0.14, (0.5, 0), (0.5, 0.25), (0.75, 0.5), (1, 0.5))]),
    "tee": ("ttt.", [bg, line(COPPER, 0.14, (0.5, 0), (0.5, 1)), line(COPPER, 0.14, (0.5, 0.5), (1, 0.5)), disc(COPPER, 0.5, 0.5, 0.13)]),
    "bridge": ("tttt", [bg, line(COPPER, 0.14, (0, 0.5), (1, 0.5)), line(BOARD, 0.3, (0.5, 0.3), (0.5, 0.7)), line(COPPER, 0.14, (0.5, 0), (0.5, 1))]),
    "pad": ("t...", [bg, line(COPPER, 0.14, (0.5, 0), (0.5, 0.45)), disc(COPPER, 0.5, 0.55, 0.2), disc(HOLE, 0.5, 0.55, 0.08)]),
    "lamp": ("t...", [bg, line(COPPER, 0.14, (0.5, 0), (0.5, 0.45)), disc(SILK, 0.5, 0.58, 0.24), disc(AMBER, 0.5, 0.58, 0.17), disc(SILK, 0.44, 0.52, 0.04)]),
    "chip-nw": ("t12.", [bg, line(COPPER, 0.14, (0.5, 0), (0.5, 0.3)), *chip(0.25, 0.25, 1, 1, 0.42, 0.42), *chip_pins(side_x=0)]),
    "chip-ne": ("tt31", [bg, line(COPPER, 0.14, (0.5, 0), (0.5, 0.3)), line(COPPER, 0.14, (0.7, 0.5), (1, 0.5)), rect(BODY, 0, 0.25, 0.75, 1), *chip_pins(side_x=1)]),
    "chip-sw": ("2.t4", [bg]),
    "chip-se": ("3tt4", [bg]),
}
CIRCUIT_BASES["chip-sw"] = ("24t.", [bg, line(COPPER, 0.14, (0.5, 0.7), (0.5, 1)), rect(BODY, 0.25, 0, 1, 0.75), *chip_pins(side_x=0)])
CIRCUIT_BASES["chip-se"] = ("3tt4", [bg, line(COPPER, 0.14, (0.5, 0.7), (0.5, 1)), line(COPPER, 0.14, (0.7, 0.5), (1, 0.5)), rect(BODY, 0, 0, 0.75, 0.75), *chip_pins(side_x=1)])
CIRCUIT_TILES = [
    ("blank", "Bare Board", 7, "blank", 0), ("holes", "Drill Holes", 1.2, "holes", 0), ("label", "Silkscreen", 0.8, "label", 0), ("bridge", "Trace Bridge", 0.8, "bridge", 0),
    ("straight-north", "Trace Vertical", 4, "straight", 0), ("straight-east", "Trace Horizontal", 4, "straight", 1),
    ("resistor-north", "Resistor Vertical", 0.6, "resistor", 0), ("resistor-east", "Resistor Horizontal", 0.6, "resistor", 1),
    *family("corner", "Bend", 1.6, "corner", range(4)), *family("tee", "Junction", 0.5, "tee", range(4)), *family("pad", "Solder Pad", 0.35, "pad", range(4)), *family("lamp", "Lamp", 0.15, "lamp", range(4)),
    ("chip-nw", "Chip North West", 0.35, "chip-nw", 0), ("chip-ne", "Chip North East", 0.35, "chip-ne", 0), ("chip-sw", "Chip South West", 0.35, "chip-sw", 0), ("chip-se", "Chip South East", 0.35, "chip-se", 0),
]
CIRCUIT = dict(id="circuit-board", label=("Circuit Board", "Leiterplatte"), icon="cpu", seed=11, width=14, height=10, periodic=True, inks=CIRCUIT_INKS, bases=CIRCUIT_BASES, tiles=build(CIRCUIT_BASES, CIRCUIT_TILES), pinned=[(2, 2, "chip-nw"), (9, 5, "chip-nw")], restricted=[])
#endregion circuit

#region castle
CASTLE_INKS = dict(GRASS=(123, 171, 88), LEAF=(58, 112, 62), BARK=(112, 82, 54), FLOOR=(214, 196, 160), RUG=(160, 56, 62), GOLD=(226, 182, 74), WALL=(86, 82, 92), STONE=(150, 146, 154), GLASS=(130, 196, 232), WOOD=(134, 92, 52), WATER=(84, 150, 196))
CORNERS = ((0, 0), (1, 0), (1, 1), (0, 1))
MID = ((0.5, 0), (1, 0.5), (0.5, 1), (0, 0.5))


def cell_art(code):
    """code holds the corner kinds north-west, north-east, south-east, south-west: `h` hall or `g` grounds."""
    marks = [rect("GRASS", 0, 0, 1, 1)]
    if code == "hhhh":
        return [rect("FLOOR", 0, 0, 1, 1)]
    walls = []
    hall = [i for i in range(4) if code[i] == "h"]
    if len(hall) == 1:
        i = hall[0]
        a, b = MID[(i + 3) % 4], MID[i]
        marks.append((F, "FLOOR", [a, CORNERS[i], b, (0.5, 0.5)]))
        walls = [[a, (0.5, 0.5), b]]
    elif len(hall) == 3:
        i = code.index("g")
        a, b = MID[(i + 3) % 4], MID[i]
        marks = [rect("FLOOR", 0, 0, 1, 1), (F, "GRASS", [a, CORNERS[i], b, (0.5, 0.5)])]
        walls = [[a, (0.5, 0.5), b]]
    elif len(hall) == 2:
        sides = [i for i in range(4) if code[i] != code[(i + 1) % 4]]
        if len(sides) == 2:
            i = next(i for i in range(4) if code[i] == "h" and code[(i + 1) % 4] == "h")
            a, b = MID[(i + 3) % 4], MID[(i + 1) % 4]
            marks.append((F, "FLOOR", [a, CORNERS[i], CORNERS[(i + 1) % 4], b]))
            walls = [[a, b]]
    return marks + [line("WALL", 0.2, *wall) for wall in walls]


def side_sockets(code):
    nw, ne, se, sw = code
    edge = lambda a, b: {"gg": ".", "gh": "a", "hg": "b", "hh": "h"}[a + b]
    return edge(nw, ne) + edge(ne, se) + edge(sw, se) + edge(nw, sw)


def tower(x, y, r):
    return [disc("WALL", x, y, r), disc("STONE", x, y, r * 0.7), disc("WALL", x, y, r * 0.25)]


CASTLE_BASES, CASTLE_TILES = {}, []


def castle(tile_id, label, weight, code, extra=()):
    CASTLE_BASES[tile_id] = (side_sockets(code), cell_art(code) + list(extra))
    CASTLE_TILES.append((tile_id, label, weight, tile_id, 0))


castle("lawn", "Lawn", 9, "gggg")
castle("oak", "Oak", 0.9, "gggg", [disc("BARK", 0.5, 0.62, 0.09), disc("LEAF", 0.5, 0.45, 0.28)])
castle("shrubs", "Shrubs", 0.9, "gggg", [disc("LEAF", 0.3, 0.35, 0.13), disc("LEAF", 0.68, 0.66, 0.16)])
castle("pond", "Pond", 0.3, "gggg", [disc("STONE", 0.5, 0.5, 0.34), disc("WATER", 0.5, 0.5, 0.27)])
castle("hall", "Hall", 6, "hhhh")
castle("pillars", "Pillars", 0.8, "hhhh", [disc("STONE", 0.25, 0.25, 0.09), disc("STONE", 0.75, 0.25, 0.09), disc("STONE", 0.25, 0.75, 0.09), disc("STONE", 0.75, 0.75, 0.09)])
castle("table", "Banquet Table", 0.5, "hhhh", [rect("RUG", 0.12, 0.2, 0.88, 0.8), rect("WOOD", 0.24, 0.36, 0.76, 0.64), disc("GOLD", 0.5, 0.5, 0.06)])
castle("hearth", "Hearth", 0.2, "hhhh", [rect("WALL", 0.2, 0.2, 0.8, 0.8), disc("RUG", 0.5, 0.52, 0.2), disc("GOLD", 0.5, 0.56, 0.1)])
for index, name in enumerate(("north-west", "north-east", "south-east", "south-west")):
    one = "".join("h" if i == index else "g" for i in range(4))
    three = "".join("g" if i == index else "h" for i in range(4))
    x, y = CORNERS[index]
    castle(f"turret-{name}", f"Turret {name}", 0.5, one, tower(0.5, 0.5, 0.3))
    castle(f"nook-{name}", f"Inner Corner {name}", 0.5, three)
for name, label, code in (("north", "North Hall", "hhgg"), ("east", "East Hall", "ghhg"), ("south", "South Hall", "gghh"), ("west", "West Hall", "hggh")):
    across = name in ("north", "south")
    castle(f"wall-{name}", f"Wall {label}", 2.4, code)
    castle(f"window-{name}", f"Window {label}", 0.8, code, [line("GLASS", 0.09, (0.3, 0.5), (0.7, 0.5)) if across else line("GLASS", 0.09, (0.5, 0.3), (0.5, 0.7))])
    castle(f"gate-{name}", f"Gate {label}", 0.25, code, [rect("WOOD", 0.3, 0.38, 0.7, 0.62) if across else rect("WOOD", 0.38, 0.3, 0.62, 0.7), disc("GOLD", 0.5, 0.5, 0.05)])
CASTLE_BY_ID = build(CASTLE_BASES, CASTLE_TILES)


def castle_border(width, height):
    out = []
    for y in range(height):
        for x in range(width):
            need = []
            if y == 0:
                need.append(0)
            if x == width - 1:
                need.append(1)
            if y == height - 1:
                need.append(2)
            if x == 0:
                need.append(3)
            if need:
                out.append((x, y, [t["id"] for t in CASTLE_BY_ID if all(t["sockets"][s] == "." for s in need)]))
    return out


CASTLE = dict(id="castle-plan", label=("Castle Floor Plan", "Burggrundriss"), icon="castle", seed=5, width=14, height=11, periodic=False, inks=CASTLE_INKS, bases=CASTLE_BASES, tiles=CASTLE_BY_ID, pinned=[(3, 3, "hall"), (10, 3, "hall"), (6, 7, "table")], restricted=castle_border(14, 11))
#endregion castle

#region rails
RAIL_INKS = dict(MEADOW=(150, 186, 108), BALLAST=(168, 152, 128), SLEEPER=(98, 68, 46), STEEL=(62, 66, 76), LEAF=(64, 118, 66), BARK=(112, 82, 54), WALL=(236, 226, 204), ROOF=(176, 70, 56), WATER=(84, 150, 196), PLATFORM=(204, 204, 198), RED=(206, 52, 48))
meadow = rect("MEADOW", 0, 0, 1, 1)


def track(points, ties):
    bed = [line("BALLAST", 0.36, *points)]
    sleepers = [line("SLEEPER", 0.07, a, b) for a, b in ties]
    return bed, sleepers


def rails(points, offset=0.1):
    out = []
    for side in (-offset, offset):
        shifted = []
        for i, (x, y) in enumerate(points):
            ax, ay = points[max(i - 1, 0)]
            bx, by = points[min(i + 1, len(points) - 1)]
            dx, dy = bx - ax, by - ay
            if i == 0 and x in (0, 1):
                dx, dy = 1, 0
            if i == 0 and y in (0, 1):
                dx, dy = 0, 1
            if i == len(points) - 1 and x in (0, 1):
                dx, dy = 1, 0
            if i == len(points) - 1 and y in (0, 1):
                dx, dy = 0, 1
            length = (dx * dx + dy * dy) ** 0.5
            shifted.append((round(x - dy / length * side, 4), round(y + dx / length * side, 4)))
        out.append(line("STEEL", 0.045, *shifted))
    return out


STRAIGHT = [(0.5, 0), (0.5, 1)]
CURVE = [(0.5, 0), (0.54, 0.22), (0.65, 0.35), (0.78, 0.46), (1, 0.5)]
ties_straight = [((0.3, y), (0.7, y)) for y in (0.1, 0.3, 0.5, 0.7, 0.9)]
ties_curve = [((0.31, 0.12), (0.71, 0.1)), ((0.42, 0.42), (0.74, 0.18)), ((0.6, 0.62), (0.84, 0.3)), ((0.9, 0.69), (0.88, 0.29))]


def layout(*kinds):
    beds, sleepers, steel = [], [], []
    for points, ties in kinds:
        bed, tie = track(points, ties)
        beds += bed
        sleepers += tie
        steel += rails(points)
    return [meadow, *beds, *sleepers, *steel]


mirrored_curve = [(1 - x, y) for x, y in CURVE]
mirrored_ties = [((1 - a[0], a[1]), (1 - b[0], b[1])) for a, b in ties_curve]
RAIL_BASES = {
    "meadow": ("....", [meadow]),
    "grove": ("....", [meadow, disc("LEAF", 0.3, 0.3, 0.18), disc("LEAF", 0.68, 0.42, 0.22), disc("LEAF", 0.4, 0.72, 0.17)]),
    "house": ("....", [meadow, rect("WALL", 0.22, 0.46, 0.78, 0.8), (F, "ROOF", [(0.14, 0.5), (0.5, 0.18), (0.86, 0.5)]), rect("BARK", 0.44, 0.6, 0.56, 0.8)]),
    "pond": ("....", [meadow, disc("WATER", 0.45, 0.45, 0.28), disc("WATER", 0.62, 0.62, 0.2)]),
    "straight": ("r.r.", layout((STRAIGHT, ties_straight))),
    "station": ("r.r.", layout((STRAIGHT, ties_straight)) + [rect("PLATFORM", 0.04, 0.12, 0.26, 0.88), rect("ROOF", 0.02, 0.32, 0.18, 0.68)]),
    "curve": ("rr..", layout((CURVE, ties_curve))),
    "switch": ("rrr.", layout((STRAIGHT, ties_straight), (CURVE, []))),
    "wye": ("rr.r", layout((CURVE, ties_curve), (mirrored_curve, mirrored_ties))),
    "crossing": ("rrrr", [meadow, line("BALLAST", 0.36, (0, 0.5), (1, 0.5)), line("BALLAST", 0.36, (0.5, 0), (0.5, 1)), *[line("SLEEPER", 0.07, (y, 0.3), (y, 0.7)) for y in (0.1, 0.9)], *[line("SLEEPER", 0.07, a, b) for a, b in (ties_straight[0], ties_straight[4])], *rails([(0, 0.5), (1, 0.5)]), *rails(STRAIGHT)]),
    "buffer": ("r...", [meadow, line("BALLAST", 0.36, (0.5, 0), (0.5, 0.62)), *[line("SLEEPER", 0.07, a, b) for a, b in ties_straight[:3]], *rails([(0.5, 0), (0.5, 0.62)]), rect("RED", 0.3, 0.6, 0.7, 0.72)]),
}
RAIL_TILES = [
    ("meadow", "Meadow", 9, "meadow", 0), ("grove", "Grove", 2, "grove", 0), ("house", "House", 0.9, "house", 0), ("pond", "Pond", 0.5, "pond", 0), ("crossing", "Level Crossing", 0.4, "crossing", 0),
    ("straight-north", "Track North South", 5, "straight", 0), ("straight-east", "Track East West", 5, "straight", 1),
    ("station-north", "Station North South", 0.3, "station", 0), ("station-east", "Station East West", 0.3, "station", 1), ("station-south", "Station South North", 0.3, "station", 2), ("station-west", "Station West East", 0.3, "station", 3),
    *family("curve", "Curve", 2.6, "curve", range(4)), *family("switch", "Switch", 0.18, "switch", range(4)), *family("wye", "Wye", 0.08, "wye", range(4)), *family("buffer", "Buffer Stop", 0.06, "buffer", range(4)),
]
RAILS = dict(id="rail-tracks", label=("Rail Tracks", "Gleisnetz"), icon="train-front", seed=3, width=14, height=10, periodic=False, inks=RAIL_INKS, bases=RAIL_BASES, tiles=build(RAIL_BASES, RAIL_TILES), pinned=[(0, 4, "straight-east"), (13, 5, "straight-east"), (6, 1, "station-east")], restricted=[])
#endregion rails

ALL = [CIRCUIT, CASTLE, RAILS]


def rules(example):
    out = []
    for a in example["tiles"]:
        for b in example["tiles"]:
            if a["sockets"][1] == b["sockets"][3]:
                out.append((f"rule-right-{a['id']}-{b['id']}", a["id"], b["id"], "right"))
            if a["sockets"][2] == b["sockets"][0]:
                out.append((f"rule-bottom-{a['id']}-{b['id']}", a["id"], b["id"], "bottom"))
    return sorted(out)


def document(example):
    return dict(tiles=example["tiles"], rules=[dict(tile_a=a, tile_b=b, direction=d, allowed=True) for _, a, b, d in rules(example)], width=example["width"], height=example["height"], periodic_x=example["periodic"], periodic_y=example["periodic"], pinned=example["pinned"], restricted=example["restricted"])


def shapes(example, tile):
    """Unit-space polygons of one tile after its quarter turns, for the rasteriser."""
    import math

    def turn(p):
        x, y = p
        for _ in range(tile["turns"]):
            x, y = 1 - y, x
        return (x, y)

    out = []
    for mark in tile["marks"]:
        color = example["inks"][mark[1]]
        if mark[0] == F:
            out.append(([turn(p) for p in mark[2]], color, None, 0, True))
        elif mark[0] == L:
            out.append(([turn(p) for p in mark[3]], None, color, mark[2], False))
        else:
            cx, cy = turn((mark[2], mark[3]))
            out.append(([(cx + mark[4] * math.cos(k / 16 * math.tau), cy + mark[4] * math.sin(k / 16 * math.tau)) for k in range(16)], color, None, 0, True))
    return out
