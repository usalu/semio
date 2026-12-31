import json, sys
import numpy as np, shapely
from shapely.geometry import Polygon

def outline(mesh, convex):
    points = np.array(mesh["points"], float).reshape(-1, 2)
    if convex:
        return shapely.convex_hull(shapely.multipoints(points)).exterior
    union = shapely.union_all(shapely.polygons(points[np.array(mesh["indices"], int).reshape(-1, 3)]), grid_size=1e-6)
    rings = [ring for part in getattr(union, "geoms", [union]) for ring in [part.exterior, *(h for h in part.interiors if Polygon(h).area > 1e-4)]]
    return shapely.multilinestrings([shapely.linestrings(np.array(ring.coords)) for ring in rings])

for line in sys.stdin:
    row = json.loads(line)
    worst = max(shapely.hausdorff_distance(outline(v["made"], row["convex"]), outline(v["fine"], row["convex"]), densify=0.05) for v in row["views"])
    print(f'{row["id"]:16} triangles {row["triangles"]:6} ceiling {row["ceiling"]:6} measured {worst:.4f} mm', flush=True)
