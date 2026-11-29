"""🌿️ Oracle of the body shape: numpy places the triangles of the named solids by the hand-written basis of the bone and shapely unites them one by one in each view, with no knowledge of the connectivity of the meshes.

Input: the path of a JSON document with `meshes` (per solid id its `copies`, each `positions` (x, y, z per vertex, in the frame of the bone) and `indices`), `shapes` (per shape the solid ids it names) and `cases` (each with `pose` and the hand-written `basis` of the bone). Output: JSON `{pose: {shape: {view: {"minX", "maxX", "minY", "maxY", "area"}}}}`, relative to the bone origin.
"""
import json
import sys

import numpy as np
from shapely.geometry import Polygon
from shapely.ops import unary_union

VIEWS = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}

data = json.load(open(sys.argv[1], encoding="utf8"))
out = {}
for case in data["cases"]:
    basis = np.array([case["basis"]["u"], case["basis"]["v"], case["basis"]["w"]], float)
    out[case["pose"]] = {}
    for name, solids in data["shapes"].items():
        out[case["pose"]][name] = {}
        for view, (a, b) in VIEWS.items():
            triangles = []
            for solid in solids:
                for copy in data["meshes"][solid]["copies"]:
                    world = np.array(copy["positions"], float).reshape(-1, 3) @ basis
                    for t in np.array(copy["indices"]).reshape(-1, 3):
                        triangle = Polygon([(world[i][a], world[i][b]) for i in t])
                        if triangle.area > 0:
                            triangles.append(triangle)
            body = unary_union(triangles)
            minx, miny, maxx, maxy = body.bounds
            out[case["pose"]][name][view] = {"minX": minx, "maxX": maxx, "minY": miny, "maxY": maxy, "area": body.area}
print(json.dumps(out))
