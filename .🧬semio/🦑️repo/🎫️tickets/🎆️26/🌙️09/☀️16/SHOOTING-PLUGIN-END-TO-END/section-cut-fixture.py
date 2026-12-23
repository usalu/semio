"""🧫️ Writes the shared section cut fixture with values derived analytically, independent of both kernels."""
import json, math
from pathlib import Path

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "AGENTS.md").is_file())
element = next(root.glob("🧰️framework/🛍️products/💻️os/🔨️modules/*renderer/*engine/*elements/*IconRenderHost"))
target = element / "🧪️tests" / "🧫️fixtures" / "🔪️section-cut" / "🔣️.json"

def box(low, high, body=0, flip=False, omit=()):
    return {"box": [low, high], "body": body, **({"flip": True} if flip else {}), **({"omit": list(omit)} if omit else {})}

def triangles(rows, body=0):
    return {"triangles": rows, "body": body}

def cap(body, loops, area, perimeter, lines=None):
    return {"body": body, "loops": loops, "area": round(area, 6), "perimeter": round(perimeter, 6), "lines": round(perimeter if lines is None else lines, 6)}

def case(name, mesh, origin, normal, kept, caps):
    return {"name": name, "mesh": mesh, "origin": origin, "normal": normal, "keptArea": round(kept, 6), "bodies": caps}

unit = [box([-1, -1, -1], [1, 1, 1])]
up = [0, 0, 1]
zero = [0, 0, 0]
corners = [[1, 0, 0], [0, 1, 0], [-1, 0, 0], [0, -1, 0]]
octahedron = []
for index in range(4):
    a, b = corners[index], corners[(index + 1) % 4]
    octahedron += [[a, b, [0, 0, 1]], [b, a, [0, 0, -1]]]
m = [1, 1, 0.25]
tee = [box([-1, -1, -1], [1, 1, 1], omit=["+x"]), triangles([
    [[1, -1, -1], [1, 1, -1], m], [[1, -1, -1], m, [1, -1, 1]], [[1, -1, 1], m, [1, 1, 1]]])]
segments, radius = 48, 1.0
ring = 0.5 * segments * radius ** 2 * math.sin(2 * math.pi / segments)
ring_length = 2 * segments * radius * math.sin(math.pi / segments)
cases = [
    case("box-middle", unit, zero, up, 12, [cap(0, 1, 4, 8)]),
    case("box-top-face-on-plane", unit, [0, 0, 1], up, 24, []),
    case("box-standing-on-plane", unit, [0, 0, -1], up, 4, [cap(0, 1, 4, 8)]),
    case("box-removed", unit, [0, 0, -2], up, 0, []),
    case("box-untouched", unit, [0, 0, 2], up, 24, []),
    case("box-downwards", unit, [0, 0, 0.5], [0, 0, -3], 4 + 4 * 2 * 0.5, [cap(0, 1, 4, 8)]),
    case("octahedron-through-vertices", [triangles(octahedron)], zero, up, 2 * math.sqrt(3), [cap(0, 1, 2, 4 * math.sqrt(2))]),
    case("cube-hexagon", unit, zero, [1, 1, 1], 12, [cap(0, 1, 3 * math.sqrt(3), 6 * math.sqrt(2))]),
    case("cube-through-edges", unit, zero, [1, -1, 0], 12, [cap(0, 1, 4 * math.sqrt(2), 4 * math.sqrt(2) + 4)]),
    case("shell-nested-contours", [box([-2, -2, -2], [2, 2, 2]), box([-1, -1, -1], [1, 1, 1], flip=True)], zero, up, 16 + 32 + 4 + 8, [cap(0, 2, 12, 24)]),
    case("touching-bodies", [box([-2, -1, -1], [0, 1, 1], 0), box([0, -1, -1], [2, 1, 1], 1)], zero, up, 24, [cap(0, 1, 4, 8), cap(1, 1, 4, 8)]),
    case("touching-boxes-one-body", [box([-2, -1, -1], [0, 1, 1]), box([0, -1, -1], [2, 1, 1])], zero, up, 24, [cap(0, 1, 8, 12)]),
    case("crossing-contours-one-body", [triangles(octahedron), box([-0.6, -0.6, -1], [0.6, 0.6, 1])], zero, up, 2 * math.sqrt(3) + 1.44 + 4.8, [cap(0, 2, 2 + 1.44 - 2 * 1.36, 4 * math.sqrt(2) + 4.8)]),
    case("ledge-on-plane", [box([-2, -1, -1], [2, 1, 0]), box([-1, -1, 0], [1, 1, 1], 0)], zero, up, 8 + 8 + 2 * 4 + 2 * 2 + 4, [cap(0, 1, 4, 8)]),
    case("open-box", [box([-1, -1, -1], [1, 1, 1], omit=["+x"])], zero, up, 10, [cap(0, 0, 0, 0, 6)]),
    case("sheet", [triangles([[[0, -1, -1], [0, 1, -1], [0, 1, 1]], [[0, -1, -1], [0, 1, 1], [0, -1, 1]]])], zero, up, 2, [cap(0, 0, 0, 0, 2)]),
    case("t-junction", tee, zero, up, 12, [cap(0, 1, 4, 8)]),
    case("t-junction-through-vertex", tee, [0, 0, 0.25], up, 4 + 4 * 2 * 1.25, [cap(0, 1, 4, 8)]),
    case("translated", [box([9999, -5001, 2999], [10001, -4999, 3001])], [10000, -5000, 3000], up, 12, [cap(0, 1, 4, 8)]),
    case("sphere-equator", [{"sphere": [segments, 24, radius], "body": 0}], zero, up, None or 0, [cap(0, 1, ring, ring_length)]),
]
cases[-1]["keptArea"] = None

def square(x, y, size):
    return [[x, y], [x + size, y], [x + size, y + size], [x, y + size]]

def hatch(name, loops, spacing, degrees, bounds, count, length):
    return {"name": name, "loops": loops, "spacing": spacing, "degrees": degrees, "bounds": bounds, "count": count, "length": round(length, 6)}

wide = [-100, -100, 100, 100]
def diagonal(side, spacing):
    """45 degree chords of the square [0, side]: rising lines x + y = k * spacing * sqrt 2."""
    step = spacing * math.sqrt(2)
    values = [k * step for k in range(1, int(2 * side / step) + 1) if 0 < k * step < 2 * side]
    return len(values), sum(min(c, 2 * side - c) * math.sqrt(2) for c in values)

n, total = diagonal(10, 1.0)
hatches = [
    hatch("square", [square(0, 0, 10)], 1.0, 45, wide, n, total),
    hatch("square-level", [square(0, 0, 10)], 2.0, 0, wide, 5, 50),
    hatch("hole", [square(0, 0, 10), square(2, 2, 6)], 2.0, 0, wide, 2 + 3 * 2, 2 * 10 + 3 * 4),
    hatch("clipped-by-bounds", [square(-10, -10, 20)], 5.0, 0, [-4, -4, 4, 4], 1, 8),
    hatch("outside", [square(200, 200, 10)], 2.0, 45, wide, 0, 0),
]
def rect(x, y, width, height):
    return [[x, y], [x + width, y], [x + width, y + height], [x, y + height]]

def piece(loops, outline, holes=()):
    area = outline[0] * outline[1] - sum(width * height for width, height in holes)
    length = 2 * (outline[0] + outline[1]) + sum(2 * (width + height) for width, height in holes)
    rest = length ** 2 - 16 * area
    return {"loops": loops, "width": round((length - math.sqrt(rest)) / 4 if rest >= 0 else math.sqrt(area), 9)}

pieces = [
    {"name": "strip", "loops": [rect(0, 0, 100, 4)], "pieces": [piece([0], (100, 4))]},
    {"name": "ring", "loops": [rect(2, 2, 6, 6), rect(0, 0, 10, 10)], "pieces": [piece([0, 1], (10, 10), [(6, 6)])]},
    {"name": "apart", "loops": [rect(0, 0, 40, 30), rect(50, 0, 3, 60)], "pieces": [piece([0], (40, 30)), piece([1], (3, 60))]},
    {"name": "island", "loops": [rect(0, 0, 30, 30), rect(5, 5, 20, 20), rect(10, 10, 10, 10)], "pieces": [piece([0, 1], (30, 30), [(20, 20)]), piece([2], (10, 10))]},
    {"name": "compact", "loops": [[[0, 0], [8, 0], [12, 7], [8, 14], [0, 14], [-4, 7]]], "pieces": [{"loops": [0], "width": round(math.sqrt(168), 9)}]},
    {"name": "empty", "loops": [[[0, 0], [1, 0]]], "pieces": []},
]
scale = 50
spacing = 1.5 / 25.4 * 96
room = [
    {"layer": "floor", "color": "#d0b090", "box": [[-2.85, -1.85, -0.2], [2.85, 1.85, 0]]},
    {"layer": "walls", "color": "#e0e0e0", "box": [[-3, -2, 0], [3, -1.7, 2.5]]},
    {"layer": "walls", "color": "#e0e0e0", "box": [[-3, 1.7, 0], [3, 2, 2.5]]},
    {"layer": "walls", "color": "#e0e0e0", "box": [[-3, -1.7, 0], [-2.7, 1.7, 2.5]]},
    {"layer": "walls", "color": "#e0e0e0", "box": [[2.7, -1.7, 0], [3, 1.7, 2.5]]},
    {"layer": "roof", "color": "#c03030", "box": [[-3, -2, 2.5], [3, 2, 2.7]]},
]
top = {"position": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0]}
front = {"position": [0, -20, 1], "target": [0, 0, 1], "up": [0, 0, 1]}
plan = {"origin": [0, 0, 1], "normal": [0, 0, 1]}
elevation = {"origin": [0, 0, 0], "normal": [0, -1, 0]}
drawings = {"width": 400, "height": 300, "zoom": scale, "room": room, "cases": [
    {"name": "plan", "camera": top, "section": {**plan, "hatch": "solid"}, "capArea": (24 - 5.4 * 3.4) * scale ** 2, "capLayers": ["walls"], "sectionLength": (20 + 17.6) * scale, "hatchLength": 0},
    {"name": "plan-hatched", "camera": top, "section": {**plan, "hatch": "lines", "fill": "#204080"}, "capArea": (24 - 5.4 * 3.4) * scale ** 2, "capLayers": ["walls"], "sectionLength": (20 + 17.6) * scale, "hatchLength": (24 - 5.4 * 3.4) * scale ** 2 / spacing},
    {"name": "plan-crossed", "camera": top, "section": {**plan, "hatch": "cross"}, "capArea": (24 - 5.4 * 3.4) * scale ** 2, "capLayers": ["walls"], "sectionLength": (20 + 17.6) * scale, "hatchLength": 2 * (24 - 5.4 * 3.4) * scale ** 2 / spacing},
    {"name": "vertical", "camera": front, "section": {**elevation, "hatch": "solid"}, "capArea": (2 * 0.3 * 2.5 + 5.7 * 0.2 + 6 * 0.2) * scale ** 2, "capLayers": ["floor", "walls", "roof"], "sectionLength": (2 * (2 * 0.3 + 2 * 2.5) + 2 * (5.7 + 0.2) + 2 * (6 + 0.2) - 2 * 0.15 - 2 * 0.3) * scale, "hatchLength": 0},
    {"name": "from-the-kept-side", "camera": top, "section": {**plan, "normal": [0, 0, -1], "hatch": "solid"}, "capArea": 0, "capLayers": [], "sectionLength": (20 + 17.6) * scale, "hatchLength": 0},
]}

agreement = [
    {"name": "plan", "position": [0, 0, 100], "up": [0, 1, 0], "section": {"origin": [0, 0, 409.45], "normal": [0, 0, 1], "hatch": "solid"}},
    {"name": "vertical", "position": [0, -100, 0], "up": [0, 0, 1], "section": {"origin": [6.9, 6.4, 0], "normal": [0, -1, 0], "hatch": "lines"}},
    {"name": "isometric", "position": [60, -60, 50], "up": [0, 0, 1], "section": {"origin": [0, 0, 409.45], "normal": [0, 0, 1], "hatch": "cross"}},
]

def member(low, high, look="wall"):
    return {"box": [low, high], "look": look}

def union(name, members, areas, groups=None, origin=zero, normal=up):
    """Areas are [loops, even-odd area, summed length of all loops], largest area first; groups list members that share an area."""
    return {"name": name, "members": members, "origin": origin, "normal": normal, "groups": groups or [list(range(len(members)))], "areas": [[loops, round(area, 6), round(length, 6)] for loops, area, length in areas]}

def merged(union):
    """All members as one body."""
    return {**union, "name": union["name"] + "-in-one-body", "members": [{**each, "body": 0} for each in union["members"]], "groups": [[0]]}

def shifted(low, high, by):
    return member([a + b for a, b in zip(low, by)], [a + b for a, b in zip(high, by)])

far = [4000, -2500, 800]
unions = [
    union("touching", [member([-2, -1, -1], [0, 1, 1]), member([0, -1, -1], [2, 1, 1])], [(1, 8, 12)]),
    union("overlapping-cross", [member([-3, -1, -1], [3, 1, 1]), member([-1, -3, -1], [1, 3, 1])], [(1, 20, 24)]),
    union("ring-of-walls", [member([-3, -2, -1], [3, -1.7, 1]), member([-3, 1.7, -1], [3, 2, 1]), member([-3, -1.7, -1], [-2.7, 1.7, 1]), member([2.7, -1.7, -1], [3, 1.7, 1])], [(2, 24 - 5.4 * 3.4, 20 + 17.6)]),
    union("one-inside-the-other", [member([-2, -2, -1], [2, 2, 1]), member([-1, -1, -1], [1, 1, 1])], [(1, 16, 16)]),
    union("equal", [member([-1, -1, -1], [1, 1, 1])] * 3, [(1, 4, 8)]),
    union("partial-side", [member([0, 0, -1], [4, 1, 1]), member([1, 1, -1], [2, 5, 1]), member([2.5, 1, -1], [3, 2, 1])], [(1, 4 + 4 + 0.5, 10 + 8 + 2)]),
    union("corner-only", [member([-1, -1, -1], [0, 0, 1]), member([0, 0, -1], [1, 1, 1])], [(1, 1, 4), (1, 1, 4)]),
    union("apart", [member([-2, -1, -1], [-0.1, 1, 1]), member([0.1, -1, -1], [2, 1, 1])], [(1, 3.8, 7.8), (1, 3.8, 7.8)], [[0], [1]]),
    union("other-look-between", [member([-3, -1, -1], [-1, 1, 1]), member([-1, -1, -1], [1, 1, 1], "beam"), member([1, -1, -1], [3, 1, 1])], [(1, 4, 8)] * 3, [[0], [1], [2]]),
    union("rounding-gap", [member([-2, -1, -1], [0, 1, 1]), member([2e-7, -1 - 2e-7, -1], [2, 1 + 2e-7, 1])], [(1, 8, 12)]),
    union("far-away", [shifted([-2, -1, -1], [0, 1, 1], far), shifted([0, -1, -1], [2, 1, 1], far), shifted([1, 0.5, -1], [1.5, 3, 1], far)], [(1, 8 + 0.5 * 2, 12 + 4)], origin=far),
    union("oblique-halves", [member([-1, -1, -1], [0.25, 1, 1]), member([0.25, -1, -1], [1, 1, 1])], [(1, 3 * math.sqrt(3), 6 * math.sqrt(2))], normal=[1, 1, 1]),
]
unions += [merged(union) for union in unions if union["name"] in ("touching", "ring-of-walls", "partial-side", "corner-only")]
unions += [merged(union("elbow", [member([-4, 0, -1], [0, 1, 1]), member([0, 0, -1], [1, 3, 1])], [(1, 7, 16)]))]

notes = [
    "A mesh lists parts of bodies. box is [min, max] with faces -z, +z, -y, +y, -x, +x in that order, two triangles each, counter-clockwise from outside; flip reverses them and omit drops faces.",
    "sphere is [segments, rings, radius]: the UV sphere of the clean drawing fixture.",
    "keptArea is the surface area of the remaining triangles. Per body: closed loops, their even-odd area, their summed length and the summed length of the contour lines.",
    "Hatch lines are counter-clockwise by degrees on a y-down sheet, anchored at its origin, spacing apart; a line through a lower boundary of an area counts, through an upper one not.",
    "unions: each member is a box of one look and its own body, or of the given body. In one body coincident sides leave no contour line. groups list the members whose cut faces touch and look the same; areas are the united areas as [loops, even-odd area, summed length of all loops], largest area first.",
]
target.parent.mkdir(parents=True, exist_ok=True)
target.write_text(json.dumps({"notes": notes, "cases": cases, "hatches": hatches, "pieces": pieces, "unions": unions, "drawings": drawings, "agreement": agreement}, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
print(target, len(cases), len(hatches), len(unions))
