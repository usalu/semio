"""🔲️ Verify the next horizontal ceilings and final raked ceiling from authored records."""
import hashlib
import json
import math
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
fixture = json.loads((ticket / "remaining-ceiling-vectors.json").read_text())
model = json.loads(Path(fixture["source"]).read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]

def source(case):
    ceiling = model["ceilings"][case["key"]]
    own = model["storeys"][ceiling["storey"]]
    depth = sum(layer["thickness"] for layer in model["ceiling_types"][ceiling["ceiling_type"]]["layers"])
    points = [(p["point"]["x"], p["point"]["y"]) for p in ceiling["boundary"]]
    assert len(points) == 4 and not ceiling.get("holes")
    area = sum(x*v - y*u for (x,y),(u,v) in zip(points, points[1:] + points[:1]))
    if area < 0:
        points = points[:1] + points[:0:-1]
    return ceiling, own["height"] - ceiling["offset"], depth, points

def common(ifc, case, ceiling, depth, local_z):
    point, axis, placement = map(ifc.by_id, case["datum"])
    assert point.Coordinates[:2] == (0.0, 0.0) and abs(point.Coordinates[2] - local_z) < 1e-12
    assert axis.Location == point and placement.RelativePlacement == axis
    assert placement.PlacementRelTo.id() == case["parent"]
    covering = ifc.by_id(case["covering"])
    assert covering.is_a("IfcCovering") and covering.PredefinedType == "CEILING"
    assert covering.Tag == case["key"] and covering.Name == ceiling["name"] and covering.ObjectPlacement == placement
    usage = ifc.by_id(case["usage"])
    assert usage.ForLayerSet.id() == case["set"] and abs(usage.OffsetFromReferenceLine - depth) < 1e-12
    assert (usage.LayerSetDirection, usage.DirectionSense) == ("AXIS3", "NEGATIVE")
    return covering.Representation.Representations[0].Items[0]

def check_flat(ifc, case):
    ceiling, top, depth, polygon = source(case)
    solid = common(ifc, case, ceiling, depth, top - depth)
    assert solid.id() == case["solid"] and abs(solid.Depth - depth) < 1e-12
    assert solid.SweptArea.id() == case["profile"] and solid.SweptArea.OuterCurve.id() == case["outline"]
    points = solid.SweptArea.OuterCurve.Points
    assert [p.id() for p in points] == case["points"] + case["points"][:1]
    assert [p.Coordinates for p in points] == polygon + polygon[:1]

def check_raked(ifc, case):
    ceiling, top, depth, polygon = source(case)
    slope = ceiling["slope"]
    direction = (math.cos(slope["direction"]), math.sin(slope["direction"]))
    distances = [x*direction[0] + y*direction[1] for x,y in polygon]
    anchor = min(distances)
    upper = [(x,y,top - (dist-anchor)*math.tan(slope["angle"])) for (x,y),dist in zip(polygon, distances)]
    lower = [(x,y,z-depth) for x,y,z in upper]
    candidates = []
    for a,b,c in [(3,0,1),(3,1,2)]:
        candidates.extend([(lower[a],lower[c],lower[b]), (upper[a],upper[b],upper[c])])
    for a in range(4):
        b = (a+1)%4
        candidates.extend([(lower[a],lower[b],upper[b]),(lower[a],upper[b],upper[a])])
    points, indices, seen = [], [], {}
    for triangle in candidates:
        face = []
        for point in triangle:
            serialized = tuple(round(value, 9) for value in point)
            if serialized not in seen:
                seen[serialized] = len(points)+1
                points.append(serialized)
            face.append(seen[serialized])
        indices.append(tuple(face))
    assert len(points) == 8 and len(indices) == 12
    mesh = common(ifc, case, ceiling, depth, 0.0)
    assert mesh.is_a("IfcTriangulatedFaceSet") and mesh.id() == case["faces"]
    assert mesh.Coordinates.id() == case["points"] and list(mesh.Coordinates.CoordList) == points
    assert list(mesh.CoordIndex) == indices

for capture in captures:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    ifc = ifcopenshell.open(str(path))
    for case in fixture["flat"]:
        check_flat(ifc, case)
    check_raked(ifc, fixture["raked"])
    print(capture["path"], "horizontal reuse, raked ordered mesh, and all covering material rows passed")
