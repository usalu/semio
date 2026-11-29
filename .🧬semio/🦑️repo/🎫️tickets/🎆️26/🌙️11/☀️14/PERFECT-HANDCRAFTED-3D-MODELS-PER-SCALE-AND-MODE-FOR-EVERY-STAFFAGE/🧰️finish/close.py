"""🩹️ The closing of flat outlines as real geometry: reads `{"jobs": [{"id", "rings", "r", "h"}]}` on stdin, writes `{"results": {id: {"rings", "dropped", "kept_holes", "bridges", "bridge_area", "area"}}}`.

Per job the rings are one even-odd shape. A ring that is not a hole, is at most a square of side `h` large and lies outside the shape of the other rings is a square a raster fit added (`seal.ts` of batch R4-P) and is dropped. The shape is then joined with its morphological closing of radius `r` (dilated by `r`, eroded by `r`, mitred joins up to five radii, so that a corner comes back as the corner it was): every gap narrower than `2 r` between two parts is filled along its whole length (a piece of the closing counts from a hundredth of `r²`, below that it is the rounding of the offset), nothing else moves, and no vertex of the outline is lost because the result is the union of the shape and those pieces.
"""
import json
import sys

import shapely
from shapely.geometry import Polygon

def rings_of(geometry):
    out = []
    for polygon in getattr(geometry, "geoms", [geometry]):
        if polygon.geom_type != "Polygon" or polygon.is_empty:
            continue
        out.append(list(polygon.exterior.coords)[:-1])
        out.extend(list(interior.coords)[:-1] for interior in polygon.interiors)
    return out

results = {}
for job in json.load(sys.stdin)["jobs"]:
    r, h = job["r"], job["h"]
    polygons = [shapely.make_valid(Polygon(ring)) for ring in job["rings"] if len(ring) >= 3]
    small = [p for p in polygons if p.area <= 1.01 * h * h and max(p.bounds[2] - p.bounds[0], p.bounds[3] - p.bounds[1]) <= 1.5 * h]
    large = [p for p in polygons if not any(p is q for q in small)]
    base = shapely.symmetric_difference_all(large) if large else Polygon()
    holes = [p for p in small if base.contains(p.representative_point())]
    shape = shapely.symmetric_difference_all([base, *holes]) if holes else base
    closing = shapely.make_valid(shapely.make_valid(shape.buffer(r, join_style="mitre", mitre_limit=5)).buffer(-r, join_style="mitre", mitre_limit=5))
    pieces = shapely.difference(closing, shape)
    added = shapely.union_all([piece for piece in getattr(pieces, "geoms", [pieces]) if piece.geom_type == "Polygon" and piece.area > 0.01 * r * r])
    joined = shapely.union(shape, added)
    results[job["id"]] = {"rings": rings_of(joined), "dropped": len(small) - len(holes), "kept_holes": len(holes), "bridges": len(getattr(added, "geoms", [added])) if not added.is_empty else 0, "bridge_area": added.area, "area": joined.area, "area_before": shape.area}
json.dump({"results": results}, sys.stdout)
