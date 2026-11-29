"""🌓️ Oracle of the mesh outline: shapely unites the projected triangles of a mesh one by one, with no knowledge of its connectivity.

Input: the path of a JSON document `{"cases": [{"name", "mesh": {"positions", "indices"}, "map", "rings"}]}`; `map` = [xx, xy, xz, x0, yx, yy, yz, y0] takes a vertex to the plane, `rings` are the polygons the kernel cast (x, y pairs each).
Output: JSON `{name: {"area", "box": [minX, minY, maxX, maxY] | null, "rings": {"area", "box"}}}`: the union of the triangles that have area, and the union of the given rings.
"""
import json
import sys

from shapely.geometry import Polygon
from shapely.ops import unary_union

data = json.load(open(sys.argv[1], encoding="utf8"))
out = {}
for case in data["cases"]:
    p, m = case["mesh"]["positions"], case["map"]
    flat = [(m[0] * p[i] + m[1] * p[i + 1] + m[2] * p[i + 2] + m[3], m[4] * p[i] + m[5] * p[i + 1] + m[6] * p[i + 2] + m[7]) for i in range(0, len(p), 3)]
    index = case["mesh"]["indices"]
    triangles = [Polygon([flat[index[t]], flat[index[t + 1]], flat[index[t + 2]]]) for t in range(0, len(index), 3)]
    body = unary_union([t for t in triangles if t.area > 0])
    cast = unary_union([Polygon(list(zip(ring[0::2], ring[1::2]))) for ring in case.get("rings", [])])
    out[case["name"]] = {"area": body.area, "box": None if body.is_empty else list(body.bounds), "rings": {"area": cast.area, "box": None if cast.is_empty else list(cast.bounds)}}
print(json.dumps(out))
