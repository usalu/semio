"""Authoring model of the two grid3d examples."""

import meshes as m


def tile(tile_id, label, weight, color, solids):
    positions, indices = m.triangles(solids) if solids else m.NOTHING
    return dict(id=tile_id, label=label, weight=float(weight), color=color, solids=solids, positions=positions, indices=indices)


def rules_from(tiles, admits):
    """One row per admitted (direction, a, b), directions right, back and top, sorted by id."""
    out = []
    for direction in ("right", "back", "top"):
        for a in tiles:
            for b in tiles:
                if admits(direction, a["id"], b["id"]):
                    out.append((f"r-{direction}-{a['id']}-{b['id']}", a["id"], b["id"], direction))
    return sorted(out)


def cells(width, height, depth, allowed):
    out = []
    for z in range(depth):
        for y in range(height):
            for x in range(width):
                names = allowed(x, y, z)
                if names is not None:
                    out.append((x, y, z, names))
    return out


AIR = tile("air", "Air", 6, (255, 255, 255, 0), [])

#region town
WALLS = ("wall-brick", "wall-cream", "wall-sky")
ROOFS = ("roof-red", "roof-slate")
TOWN_TILES = sorted([
    AIR,
    tile("lamp", "Street Lamp", 0.5, (250, 204, 82, 255), [m.box(0.46, 0, 0.46, 0.54, 0.62, 0.54), m.box(0.36, 0.62, 0.36, 0.64, 0.82, 0.64)]),
    tile("lawn", "Lawn", 4, (106, 160, 78, 255), [m.box(0, 0, 0, 1, 1, 1)]),
    tile("roof-red", "Red Gable Roof", 2.5, (178, 66, 50, 255), [m.gable(0, 0, 0, 1, 0.8, 1, "x")]),
    tile("roof-slate", "Slate Gable Roof", 1.8, (84, 96, 118, 255), [m.gable(0, 0, 0, 1, 0.8, 1, "z"), m.box(0.68, 0.2, 0.44, 0.8, 0.95, 0.56)]),
    tile("street", "Cobbled Street", 1, (122, 118, 116, 255), [m.box(0, 0, 0, 1, 0.7, 1)]),
    tile("tree", "Tree", 3, (52, 116, 66, 255), [m.box(0.44, 0, 0.44, 0.56, 0.3, 0.56), m.pyramid(0.18, 0.22, 0.18, 0.82, 0.75, 0.82), m.pyramid(0.25, 0.52, 0.25, 0.75, 1, 0.75)]),
    tile("wall-brick", "Brick Storey", 1.6, (190, 108, 80, 255), [m.box(0.06, 0, 0.06, 0.94, 1, 0.94), m.box(0.02, 0.92, 0.02, 0.98, 1, 0.98)]),
    tile("wall-cream", "Cream Storey", 1.6, (232, 214, 172, 255), [m.box(0.06, 0, 0.06, 0.94, 1, 0.94), m.box(0.3, 0, 0, 0.7, 0.62, 0.06)]),
    tile("wall-sky", "Blue Storey", 1.2, (128, 170, 196, 255), [m.box(0.06, 0, 0.06, 0.94, 1, 0.94), m.box(0.18, 0.3, 0.94, 0.82, 0.7, 1)]),
], key=lambda t: t["id"])
GROUND = ("lawn", "street")


def town_admits(direction, a, b):
    if direction != "top":
        return True
    if a == "lawn":
        return b in WALLS or b in ("air", "tree")
    if a == "street":
        return b in ("air", "lamp")
    if a in WALLS:
        return b == a or b in ROOFS
    return b == "air"


def town_cell(x, y, z):
    if y == 0:
        return ["street"] if x == 4 or z in (2, 6) else ["lawn"]
    if y == 4:
        return ["air", *ROOFS]
    return None


TOWN = dict(id="town-houses", label=("Town Houses", "Stadthäuser"), icon="house", seed=12, width=9, height=5, depth=9, sizes_x=[1.0] * 9, sizes_y=[0.25, 1.0, 1.0, 1.0, 0.9], sizes_z=[1.0] * 9, tiles=TOWN_TILES, admits=town_admits, rules=rules_from(TOWN_TILES, town_admits), pinned=[], restricted=cells(9, 5, 9, town_cell))
#endregion town

#region terraces
LOW = (3, 3, 3, 2, 2, 1, 1, 1, 0, 0)
SOIL = ("earth", "stone")
TERRACE_TILES = sorted([
    AIR,
    tile("bund", "Stone Bund", 1.5, (158, 148, 132, 255), [m.box(0, 0, 0, 1, 0.35, 1), m.box(0.72, 0.35, 0, 1, 0.75, 1)]),
    tile("crop", "Green Crop", 2, (104, 158, 64, 255), [m.box(0, 0, 0, 1, 0.2, 1), m.box(0.08, 0.2, 0.08, 0.3, 0.55, 0.92), m.box(0.39, 0.2, 0.08, 0.61, 0.55, 0.92), m.box(0.7, 0.2, 0.08, 0.92, 0.55, 0.92)]),
    tile("earth", "Earth", 5, (134, 96, 62, 255), [m.box(0, 0, 0, 1, 1, 1)]),
    tile("hut", "Stilt Hut", 0.25, (214, 160, 84, 255), [m.box(0, 0, 0, 1, 0.2, 1), m.box(0.2, 0.2, 0.2, 0.8, 0.62, 0.8), m.pyramid(0.08, 0.62, 0.08, 0.92, 1, 0.92)]),
    tile("paddy", "Rice Paddy", 3, (96, 168, 196, 255), [m.box(0, 0, 0, 1, 0.3, 1)]),
    tile("palm", "Palm", 0.5, (44, 112, 70, 255), [m.box(0, 0, 0, 1, 0.2, 1), m.box(0.45, 0.2, 0.45, 0.55, 0.85, 0.55), m.pyramid(0.12, 0.7, 0.12, 0.88, 1, 0.88)]),
    tile("stone", "Stone Wall", 1.5, (128, 122, 112, 255), [m.box(0, 0, 0, 1, 1, 1)]),
    tile("wheat", "Ripe Grain", 1.5, (222, 184, 78, 255), [m.box(0, 0, 0, 1, 0.2, 1), m.box(0.1, 0.2, 0.1, 0.9, 0.5, 0.9)]),
], key=lambda t: t["id"])


def terrace_admits(direction, a, b):
    if direction == "top":
        return a in SOIL and b != "air" or a not in SOIL and b == "air"
    if direction == "right":
        if a == "air":
            return b == "air"
        return not (a == "paddy" and b == "air")
    return True


def terrace_cell(x, y, z):
    low = LOW[x]
    names = [t["id"] for t in TERRACE_TILES]
    if y < low:
        return list(SOIL)
    if y == low:
        return [n for n in names if n != "air"]
    if y == low + 1:
        return [n for n in names if n not in SOIL]
    return ["air"]


TERRACES = dict(id="rice-terraces", label=("Rice Terraces", "Reisterrassen"), icon="mountain", seed=21, width=10, height=5, depth=8, sizes_x=[1.0] * 10, sizes_y=[0.55] * 5, sizes_z=[1.0] * 8, tiles=TERRACE_TILES, admits=terrace_admits, rules=rules_from(TERRACE_TILES, terrace_admits), pinned=[], restricted=cells(10, 5, 8, terrace_cell))
#endregion terraces

ALL = [TOWN, TERRACES]


def document(e):
    return dict(tiles=e["tiles"], rules=[dict(tile_a=a, tile_b=b, direction=d, allowed=True) for _, a, b, d in e["rules"]], width=e["width"], height=e["height"], depth=e["depth"], pinned=e["pinned"], restricted=e["restricted"])
