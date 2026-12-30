"""Authoring model of the wfc2d island and the wfc3d walled keep."""

import math

import meshes as m

#region island
HEX = [(0.5, 0.0), (1.0, 0.25), (1.0, 0.75), (0.5, 1.0), (0.0, 0.75), (0.0, 0.25)]


def disc(ink, x, y, r):
    return ("disc", ink, x, y, r)


def poly(ink, *points):
    return ("fill", ink, list(points))


def line(ink, width, *points):
    return ("line", ink, width, list(points))


ISLAND_INKS = dict(DEEP=(30, 84, 138), FOAM=(214, 240, 244), SHALLOW=(74, 164, 196), CORAL=(238, 134, 112), SAND=(236, 214, 158), GRASS=(126, 180, 84), LEAF=(46, 108, 66), BARK=(112, 82, 54), WALL=(244, 234, 214), ROOF=(186, 70, 54), ROCK=(132, 124, 118), SNOW=(246, 248, 250))


def base(ink):
    return [poly(ink, *HEX)]


def wave(x, y):
    return line("FOAM", 0.025, (x, y), (x + 0.07, y - 0.04), (x + 0.14, y), (x + 0.21, y - 0.04))


def palm(x, y):
    return [line("BARK", 0.045, (x, y + 0.22), (x + 0.03, y)), disc("LEAF", x - 0.06, y, 0.08), disc("LEAF", x + 0.1, y - 0.02, 0.08), disc("LEAF", x + 0.02, y - 0.07, 0.08)]


def fir(x, y, s=0.14):
    return [poly("LEAF", (x, y - s), (x + s * 0.8, y + s * 0.7), (x - s * 0.8, y + s * 0.7))]


def house(x, y):
    return [poly("WALL", (x - 0.11, y), (x + 0.11, y), (x + 0.11, y + 0.14), (x - 0.11, y + 0.14)), poly("ROOF", (x - 0.15, y), (x, y - 0.13), (x + 0.15, y))]


#: id, label, weight, height level, drawing
ISLAND_TILES = sorted([
    ("deep", "Open Sea", 5.0, 0, base("DEEP") + [wave(0.25, 0.4), wave(0.5, 0.68)]),
    ("sail", "Sailing Boat", 0.5, 0, base("DEEP") + [poly("BARK", (0.24, 0.66), (0.76, 0.66), (0.66, 0.78), (0.34, 0.78)), poly("WALL", (0.52, 0.2), (0.52, 0.62), (0.76, 0.62)), poly("ROOF", (0.47, 0.3), (0.47, 0.62), (0.28, 0.62))]),
    ("shallows", "Shallows", 4.0, 1, base("SHALLOW") + [wave(0.4, 0.55)]),
    ("reef", "Coral Reef", 1.0, 1, base("SHALLOW") + [disc("CORAL", 0.36, 0.46, 0.09), disc("CORAL", 0.6, 0.62, 0.12), disc("CORAL", 0.66, 0.36, 0.06)]),
    ("beach", "Beach", 3.0, 2, base("SAND") + [disc("BARK", 0.35, 0.45, 0.025), disc("BARK", 0.64, 0.66, 0.025), disc("CORAL", 0.58, 0.36, 0.04)]),
    ("palms", "Palm Beach", 1.0, 2, base("SAND") + palm(0.36, 0.42) + palm(0.62, 0.55)),
    ("meadow", "Meadow", 3.0, 3, base("GRASS") + [disc("SAND", 0.34, 0.4, 0.025), disc("WALL", 0.62, 0.34, 0.025), disc("CORAL", 0.56, 0.66, 0.025)]),
    ("village", "Village", 1.2, 3, base("GRASS") + house(0.36, 0.34) + house(0.64, 0.56)),
    ("forest", "Forest", 2.2, 3, base("GRASS") + fir(0.33, 0.38) + fir(0.66, 0.4) + fir(0.5, 0.64)),
    ("hill", "Rocky Hill", 2.0, 4, base("GRASS") + [poly("ROCK", (0.12, 0.72), (0.38, 0.34), (0.56, 0.58), (0.66, 0.46), (0.9, 0.72))] + fir(0.7, 0.3, 0.1)),
    ("peak", "Snow Peak", 1.0, 4, base("ROCK") + [poly("BARK", (0.16, 0.76), (0.5, 0.2), (0.84, 0.76)), poly("SNOW", (0.38, 0.4), (0.5, 0.2), (0.62, 0.4), (0.54, 0.36), (0.48, 0.44), (0.44, 0.36))]),
])
DENIED = (("sail", "sail"), ("village", "village"), ("peak", "peak"))
RADIUS = 4
SIZE = (2.0, 2.3094)


def island_slots():
    out, at = [], {}
    for r in range(-RADIUS, RADIUS + 1):
        for q in range(max(-RADIUS, -RADIUS - r), min(RADIUS, RADIUS - r) + 1):
            slot_id = f"hex-{r + RADIUS}-{q + RADIUS}"
            ring = max(abs(q), abs(r), abs(q + r))
            out.append(dict(id=slot_id, x=round(SIZE[0] * (q + r / 2), 4), y=round(SIZE[1] * 0.75 * r, 4), width=SIZE[0], height=SIZE[1], pinned="peak" if ring == 0 else None, restricted=["deep", "reef", "sail", "shallows"] if ring == RADIUS else []))
            at[(q, r)] = slot_id
    return sorted(out, key=lambda s: s["id"]), at


def island_edges(at):
    out = []
    for (q, r), a in at.items():
        for dq, dr in ((1, 0), (0, 1), (-1, 1)):
            b = at.get((q + dq, r + dr))
            if b:
                out.append((f"edge-{a}-{b}", a, b, "coast"))
    return sorted(out)


def island_rules():
    out = []
    levels = {t[0]: t[3] for t in ISLAND_TILES}
    names = [t[0] for t in ISLAND_TILES]
    for i, a in enumerate(names):
        for b in names[i:]:
            if abs(levels[a] - levels[b]) <= 1 and (a, b) not in DENIED:
                out.append((f"rule-{a}-{b}", a, b, None, True))
    return sorted(out)


SLOTS_2D, AT = island_slots()
ISLAND = dict(id="hex-island", label=("Hex Island", "Sechseck-Insel"), icon="hexagon", seed=17, slots=SLOTS_2D, edges=island_edges(AT), tiles=[dict(id=t[0], label=t[1], weight=t[2], level=t[3], marks=t[4]) for t in ISLAND_TILES], rules=island_rules())
#endregion island


#region keep
def zup(*solids):
    """The solid helpers are y-up; the wfc3d document is z-up."""
    return [([(x, z, y) for x, y, z in points], faces) for points, faces in solids]


def solid_tile(tile_id, label, weight, color, solids):
    positions, indices = m.triangles(solids)
    return dict(id=tile_id, label=label, weight=weight, color=color, positions=positions, indices=indices)


BLOCK = m.box(0, 0, 0, 1, 1, 1)


def crown(inset=0.0):
    out = [m.box(inset, 0, inset, 1 - inset, 0.35, 1 - inset)]
    for x in (0.0, 0.4, 0.8):
        for z in (0.0, 0.4, 0.8):
            if x != 0.4 or z != 0.4:
                out.append(m.box(x, 0.35, z, x + 0.2, 0.65, z + 0.2))
    return out


def openings(y0, y1, half):
    return [m.box(0.5 - half, y0, -0.04, 0.5 + half, y1, 1.04), m.box(-0.04, y0, 0.5 - half, 1.04, y1, 0.5 + half)]


KEEP_TILES = sorted([
    solid_tile("banner", "Crown With Banner", 0.6, (170, 52, 60, 255), zup(*crown(0.08), m.box(0.46, 0.35, 0.46, 0.54, 1.4, 0.54), m.box(0.54, 1.0, 0.48, 1.0, 1.35, 0.52))),
    solid_tile("cone-red", "Red Spire", 1.0, (184, 68, 52, 255), zup(m.pyramid(-0.08, 0, -0.08, 1.08, 1.3, 1.08))),
    solid_tile("cone-slate", "Slate Spire", 1.0, (80, 94, 120, 255), zup(m.pyramid(-0.08, 0, -0.08, 1.08, 1.3, 1.08))),
    solid_tile("crown", "Battlement", 3.0, (158, 152, 144, 255), zup(*crown())),
    solid_tile("door", "Oak Door", 1.0, (124, 84, 50, 255), zup(m.box(0.03, 0, 0.03, 0.97, 1, 0.97), *openings(0, 0.7, 0.2))),
    solid_tile("footing", "Footing", 1.0, (112, 106, 100, 255), zup(m.box(-0.04, 0, -0.04, 1.04, 0.3, 1.04), m.box(0, 0.3, 0, 1, 1, 1))),
    solid_tile("gable-red", "Red Gable", 2.0, (184, 68, 52, 255), zup(m.gable(0, 0, 0, 1, 0.7, 1, "x"))),
    solid_tile("gable-slate", "Slate Gable", 2.0, (80, 94, 120, 255), zup(m.gable(0, 0, 0, 1, 0.7, 1, "x"))),
    solid_tile("ivy", "Ivy Stone", 0.8, (104, 138, 82, 255), zup(BLOCK, m.box(0.1, 0.2, -0.05, 0.45, 0.9, 1.05), m.box(-0.05, 0.05, 0.55, 1.05, 0.55, 0.85))),
    solid_tile("plaster", "Plaster Wall", 3.0, (230, 214, 178, 255), zup(m.box(0.03, 0, 0.03, 0.97, 1, 0.97))),
    solid_tile("slit", "Arrow Slit Stone", 1.2, (140, 134, 128, 255), zup(BLOCK, *openings(0.3, 0.75, 0.07))),
    solid_tile("stone", "Stone Wall", 4.0, (166, 158, 148, 255), zup(BLOCK)),
    solid_tile("timber", "Timber Frame", 1.0, (150, 108, 70, 255), zup(m.box(0.03, 0, 0.03, 0.97, 1, 0.97), m.box(0, 0, 0, 1, 0.1, 1), m.box(0, 0.45, 0, 1, 0.55, 1))),
    solid_tile("window", "Lit Window", 1.4, (246, 196, 82, 255), zup(m.box(0.03, 0, 0.03, 0.97, 1, 0.97), *openings(0.3, 0.72, 0.22))),
], key=lambda t: t["id"])

TOWER = [["footing"], ["stone", "slit", "ivy"], ["stone", "slit"], ["cone-red", "cone-slate"]]
WALL = [["stone", "footing", "ivy"], ["crown", "crown", "banner"]]
HOUSE = [["footing", "stone"], ["plaster", "timber", "window"], ["plaster", "timber", "window"], ["gable-red", "gable-slate"]]
SIDE = 7


def keep_slots():
    out = []
    for x in range(SIDE):
        for y in range(SIDE):
            border = x in (0, SIDE - 1) or y in (0, SIDE - 1)
            corner = x in (0, SIDE - 1) and y in (0, SIDE - 1)
            column = TOWER if corner else WALL if border else HOUSE if 2 <= x <= 4 and 2 <= y <= 4 else []
            for z, names in enumerate(column):
                pinned = None
                if (x, y, z) == (3, 0, 0) or (x, y, z) == (3, 2, 0):
                    pinned, names = "door", []
                out.append(dict(id=f"slot-{x}-{y}-{z}", x=float(x), y=float(y), z=float(z), width=1.0, height=1.0, depth=1.0, pinned=pinned, restricted=sorted(set(names)), at=(x, y, z)))
    return sorted(out, key=lambda s: s["id"])


def keep_edges(slots):
    at = {s["at"]: s["id"] for s in slots}
    out = []
    for (x, y, z), a in at.items():
        for dx, dy, dz, relation in ((0, 0, 1, "above"), (1, 0, 0, "beside"), (0, 1, 0, "beside")):
            b = at.get((x + dx, y + dy, z + dz))
            if b:
                out.append((f"edge-{a}-{b}", a, b, relation))
    return sorted(out)


def keep_rules():
    """Every pair may meet, except the named refusals."""
    refused = {
        ("banner", "banner", "beside"), ("ivy", "ivy", "above"), ("slit", "slit", "above"), ("window", "window", "above"), ("timber", "timber", "above"),
        ("gable-red", "gable-slate", "beside"), ("ivy", "ivy", "beside"), ("slit", "slit", "beside"), ("timber", "window", "above"),
    }
    names = [t["id"] for t in KEEP_TILES]
    out = [(f"rule-{a}-{b}", a, b, None, True) for i, a in enumerate(names) for b in names[i:]]
    out += [(f"rule-{a}-{b}-{relation}", a, b, relation, False) for a, b, relation in refused]
    return sorted(out, key=lambda r: r[0])


SLOTS_3D = keep_slots()
KEEP = dict(id="walled-keep", label=("Walled Keep", "Ummauerte Burg"), icon="building", seed=23, slots=SLOTS_3D, edges=keep_edges(SLOTS_3D), tiles=KEEP_TILES, rules=keep_rules())
#endregion keep


def document(e):
    return dict(seed=e["seed"], tiles=e["tiles"], slots=e["slots"], edges=[{"from": a, "to": b, "relation": r} for _, a, b, r in e["edges"]], rules=[dict(tile_a=a, tile_b=b, relation=r, allowed=ok) for _, a, b, r, ok in e["rules"]])
