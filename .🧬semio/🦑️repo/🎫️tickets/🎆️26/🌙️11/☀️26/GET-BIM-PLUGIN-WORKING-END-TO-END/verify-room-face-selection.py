from pathlib import Path
import json
from shapely import Point, box, union_all
from shapely.geometry.polygon import orient

vectors = json.loads(Path(__file__).with_name("room-face-selection.vectors.json").read_text())
extent = box(*vectors["extent"])
walls = union_all([box(*bounds) for bounds in vectors["obstacles"]])
arrangement = extent.difference(walls)
rooms = [orient(face) for face in arrangement.geoms]

def select(seed):
    containing = [room for room in rooms if room.contains(Point(seed))]
    if not containing:
        return {"status": "seed-inside-wall"}
    room = min(containing, key=lambda face: face.area)
    if room.exterior.intersects(extent.boundary):
        return {"status": "open"}
    return {"status": "enclosed", "area": room.area, "points": len(room.exterior.coords) - 1, "holes": len(room.interiors)}

for case in vectors["cases"]:
    assert select(case["seed"]) == case["expected"], case["name"]
    print(case["name"], "agrees with GEOS")
