"""📐️ Oracle of the dimension clearance: shapely measures the distance of every dimension line and tick to the bounding box of the drawn geometry.

The subject's raw output is a JSON document `[{"name": ..., "box": [minx, miny, maxx, maxy], "items": [[[x, y], ...], ...]}]`; the oracle builds the box and the line strings and answers per
drawing whether it has dimension items, whether any intersects the box and whether the nearest keeps the clear gap (1.5 mm, the extension line start of ISO 129-1).

@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.distance
@see ./🥒️.feature
"""
import json

from shapely.geometry import LineString, box

from semio_repo_test import Adapter, Outcome

CLEAR_GAP_MM = 1.5


def clearance(ctx):
    rows = []
    for entry in json.loads(ctx.subject_raw_bytes("typescript")):
        region = box(*entry["box"])
        lines = [LineString(points) for points in entry["items"] if len(points) >= 2]
        distance = min((line.distance(region) for line in lines), default=-1)
        rows.append({"name": entry["name"], "hasItems": len(entry["items"]) > 0, "intersects": any(line.intersects(region) for line in lines), "clear": distance >= CLEAR_GAP_MM - 1e-6})
    return Outcome(rows)


def adapter() -> Adapter:
    return Adapter("python").oracle("bollard-and-lamp", clearance).oracle("every-authored-scale", clearance)
