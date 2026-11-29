"""🌓️ Writes the language-agnostic vectors of the mesh outline (`🧫️fixtures/🌓️outline/🔣️.json` of the framework model kernel): outline-fixture.py <file>. Every case is a triangle mesh, an affine map onto the plane and what the union of its projected triangles is; the areas and boxes are hand-computed (stated per case), the meshes are built here so that a ramp of 36 steps need not be typed."""
import json
import math
import sys


def box(x0, y0, z0, x1, y1, z1, offset=0):
    p = [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]]
    t = [[0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7], [0, 1, 5], [0, 5, 4], [1, 2, 6], [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7]]
    return p, [[a + offset, b + offset, c + offset] for a, b, c in t]


def flat(points, triangles):
    return {"positions": [v for p in points for v in p], "indices": [i for t in triangles for i in t]}


def frame():
    """A square frame of outer side 1 and inner side 0.5, 0.2 thick: a closed body with a hole through it (genus 1)."""
    outer = [[0, 0], [1, 0], [1, 1], [0, 1]]
    inner = [[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]]
    points = [[x, y, z] for z in (0, 0.2) for x, y in outer + inner]
    triangles = []
    for k in range(4):
        n = (k + 1) % 4
        o0, o1, i0, i1 = k, n, 4 + k, 4 + n
        triangles += [[8 + o0, 8 + o1, 8 + i1], [8 + o0, 8 + i1, 8 + i0]]
        triangles += [[o0, i1, o1], [o0, i0, i1]]
        triangles += [[o0, o1, 8 + o1], [o0, 8 + o1, 8 + o0]]
        triangles += [[i0, 8 + i1, i1], [i0, 8 + i0, 8 + i1]]
    return points, triangles


def ramp(steps, turns, r0, r1, rise):
    """An open spiral ramp about z: `steps` quads over `turns` turns between the radii r0 and r1, rising by `rise`; seen along z it winds over itself."""
    points, triangles = [], []
    for k in range(steps + 1):
        a = 2 * math.pi * turns * k / steps
        z = rise * k / steps
        points += [[r0 * math.cos(a), r0 * math.sin(a), z], [r1 * math.cos(a), r1 * math.sin(a), z]]
    for k in range(steps):
        a, b, c, d = 2 * k, 2 * k + 1, 2 * k + 2, 2 * k + 3
        triangles += [[a, b, d], [a, d, c]]
    return points, triangles


TOP = [1, 0, 0, 0, 0, 1, 0, 0]
S2, S6 = math.sqrt(2), math.sqrt(6)
DIAGONAL = [1 / S2, -1 / S2, 0, 0, 1 / S6, 1 / S6, -2 / S6, 0]
cases = []
cube = box(0, 0, 0, 1, 1, 1)
cases.append({"name": "a unit cube seen along an edge direction is its unit face, one ring", "mesh": flat(*cube), "map": TOP, "area": 1, "box": [0, 0, 1, 1], "rings": 1})
cases.append({"name": "a unit cube seen along its body diagonal is the regular hexagon of area sqrt 3, one ring of the three faces about the near corner", "mesh": flat(*cube), "map": DIAGONAL, "area": math.sqrt(3), "box": [-1 / S2, -2 / S6, 1 / S2, 2 / S6], "rings": 1})
inside_out = (cube[0], [[a, c, b] for a, b, c in cube[1]])
cases.append({"name": "a cube wound inside out casts the same face: a closed body is covered by the triangles of either facing", "mesh": flat(*inside_out), "map": TOP, "area": 1, "box": [0, 0, 1, 1], "rings": 1})
cases.append({"name": "a cube moved and scaled by the map: x = 2 px + 3, y = 0.5 py - 1", "mesh": flat(*cube), "map": [2, 0, 0, 3, 0, 0.5, 0, -1], "area": 1, "box": [3, -1, 5, -0.5], "rings": 1})
a, b = box(0, 0, 0, 2, 1, 1), box(0, 1, 0, 1, 2, 1, 8)
cases.append({"name": "two boxes that share part of a face (an L of area 3) share two edges, so the mesh is not closed and both facings of each box are cast: four rings", "mesh": flat(a[0] + b[0], a[1] + b[1]), "map": TOP, "area": 3, "box": [0, 0, 2, 2], "rings": 4})
cases.append({"name": "a square frame seen along its hole keeps the hole: 1 - 0.25", "mesh": flat(*frame()), "map": TOP, "area": 0.75, "box": [0, 0, 1, 1], "rings": None})
cases.append({"name": "a square frame seen along a side is its 1 by 0.2 section", "mesh": flat(*frame()), "map": [1, 0, 0, 0, 0, 0, 1, 0], "area": 0.2, "box": [0, 0, 1, 0.2], "rings": None})
sheet = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]]
cases.append({"name": "an open sheet of two triangles wound against each other is its square", "mesh": flat(sheet, [[0, 1, 2], [0, 3, 2]]), "map": TOP, "area": 1, "box": [0, 0, 1, 1], "rings": 2})
fold = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0.5, 0, 0.3], [0.5, 1, 0.3]]
cases.append({"name": "an open sheet folded back over itself along an edge (the upper leaf reaches back to x = 0.5) casts the lower square alone: 1", "mesh": flat(fold, [[0, 1, 2], [0, 2, 3], [1, 4, 5], [1, 5, 2]]), "map": TOP, "area": 1, "box": [0, 0, 1, 1], "rings": 2})
steps = 36
cases.append({"name": "an open ramp of one and a half turns winds over itself: seen along its axis it is the whole ring of 24 chords per turn, 12 sin(15 deg)(r1^2 - r0^2)", "mesh": flat(*ramp(steps, 1.5, 0.5, 1, 0.6)), "map": TOP, "area": 12 * math.sin(math.radians(15)) * (1 - 0.25), "box": [-1, -1, 1, 1], "rings": None})
cases.append({"name": "a triangle seen edge-on casts nothing", "mesh": flat([[0, 0, 0], [1, 0, 0], [0, 0, 1]], [[0, 1, 2]]), "map": TOP, "area": 0, "box": None, "rings": 0})
document = {
    "description": "Language-agnostic vectors of the outline a triangle mesh casts on a plane (`meshTopology`, `projectedOutline`). A mesh is `positions` (x, y, z per vertex) and `indices` (three per triangle); `map` = [xx, xy, xz, x0, yx, yy, yz, y0] takes a vertex p to x = xx px + xy py + xz pz + x0, y = yx px + yy py + yz pz + y0. `area` and `box` = [minX, minY, maxX, maxY] are those of the union of the projected triangles, hand-computed as the name of the case says; `rings` is the number of polygons the outline is made of where the case fixes it (null: any number). Every ring is a simple counter-clockwise polygon and the union of the rings is the union of the triangles.",
    "areaTolerance": 1e-9,
    "boxTolerance": 1e-12,
    "cases": cases,
    "crossing": [
        {"name": "a square does not cross itself", "ring": [0, 0, 1, 0, 1, 1, 0, 1], "crosses": False},
        {"name": "a bow tie crosses itself", "ring": [0, 0, 1, 1, 1, 0, 0, 1], "crosses": True},
        {"name": "a ring that touches itself at a vertex does not cross", "ring": [0, 0, 2, 0, 1, 1, 2, 2, 0, 2, 1, 1], "crosses": False},
        {"name": "a spiral arm laid over its own start crosses itself", "ring": [0, 0, 4, 0, 4, 3, 1, 3, 1, -1, 2, -1, 2, 2, 3, 2, 3, 1, 0, 1], "crosses": True},
    ],
}
with open(sys.argv[1], "w", encoding="utf8") as out:
    json.dump(document, out, ensure_ascii=False, indent=1)
    out.write("\n")
