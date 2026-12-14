"""🪑 Verify the first hosted component and authoring family from the authored House."""
import hashlib
import json
import math
from decimal import Decimal
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
manifest = json.loads((ticket / "ground-bay-history.vectors.json").read_text())
house_path = json.loads((ticket / "remaining-ceiling-vectors.json").read_text())["source"]
house = json.loads(Path(house_path).read_text())
component_key, family_key = "cmp-basin", "fam-basin"
component = house["components"][component_key]
assert component["family"] == family_key
family = house["families"][family_key]
parameters = {}
for key, row in sorted(house["family_parameters"].items()):
    if key.startswith(family_key + ".") and row["family"] == family_key:
        parameters[row["name"]] = row
parameters = dict(sorted(parameters.items()))
solids = {key: row for key, row in sorted(house["family_solids"].items()) if row["family"] == family_key}
assert len(solids) == 1
solid, = solids.values()
cuboid = solid["shape"]["Cuboid"]
assert cuboid == {"x": "0 m - width / 2", "y": "0 m", "z": "0 m", "width": "width", "depth": "depth", "height": "bowl_height"}
assert solid["offset"] == {"x": "0 m", "y": "0 m", "z": "0 m"} and solid["visible"] == "true"
width, depth, height = (float(Decimal(parameters[cuboid[key]]["value"].removesuffix(" m"))) for key in ("width", "depth", "height"))
ring = [(-width / 2, 0), (width / 2, 0), (width / 2, depth), (-width / 2, depth)]
bottom, top = [[(x, y, z) for x, y in ring] for z in (0, height)]
triangles = []
for a, b, c in ((3, 0, 1), (3, 1, 2)):
    triangles.extend([(bottom[a], bottom[c], bottom[b]), (top[a], top[b], top[c])])
for a, b in ((0, 1), (1, 2), (2, 3), (3, 0)):
    triangles.extend([(bottom[a], bottom[b], top[b]), (bottom[a], top[b], top[a])])
vertices, faces, indices = [], [], {}
for triangle in triangles:
    face = []
    for p in triangle:
        if p not in indices:
            vertices.append(p)
            indices[p] = len(vertices)
        face.append(indices[p])
    faces.append(tuple(face))

wall = house["walls"][component["host"]]
assert wall["location"] == "Center" and wall["storey"] == component["storey"]
axis = wall["axis"]["Line"]
start, end = [(axis[key]["x"], axis[key]["y"]) for key in ("start", "end")]
dx, dy = end[0] - start[0], end[1] - start[1]
length = math.hypot(dx, dy)
tangent = (dx / length, dy / length)
position = (component["position"]["x"], component["position"]["y"])
relative = [position[k] - start[k] for k in (0, 1)]
along = max(0, min(length, sum(v * d for v, d in zip(relative, tangent))))
side = 1 if tangent[0] * relative[1] - tangent[1] * relative[0] >= 0 else -1
normal = (-tangent[1] * side, tangent[0] * side)
offset = sum(r["thickness"] for r in house["wall_types"][wall["wall_type"]]["layers"]) / 2
placement = tuple(start[k] + tangent[k] * along + normal[k] * offset for k in (0, 1)) + (component["elevation"],)
yaw = math.atan2(-normal[0], normal[1]) + component["rotation"]


def near(actual, expected):
    return len(actual) == len(expected) and all(math.isclose(a, b, rel_tol=0, abs_tol=1e-9) for a, b in zip(actual, expected))


for capture in manifest["captures"]:
    p = ticket / capture["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == capture["sha256"]
    ifc = ifcopenshell.open(str(p))
    for row_id, name, data in zip((2157, 2158, 2159), ("Family", "Parameters", "Solids"), (family, parameters, solids)):
        value = ifc.by_id(row_id)
        assert value.is_a("IfcPropertySingleValue") and value.Name == name
        assert value.NominalValue.is_a("IfcLabel")
        assert value.NominalValue.wrappedValue == json.dumps(data, ensure_ascii=False, separators=(",", ":"))
    prop_set = ifc.by_id(2160)
    assert prop_set.Name == "Semio_Authoring" and [v.id() for v in prop_set.HasProperties] == [2157, 2158, 2159]
    style = ifc.by_id(2161)
    assert style.is_a("IfcSanitaryTerminalType") and style.Tag == family_key and style.HasPropertySets == (prop_set,)
    points, triangles = ifc.by_id(2162), ifc.by_id(2163)
    assert len(points.CoordList) == len(vertices) and all(near(a, b) for a, b in zip(points.CoordList, vertices))
    assert triangles.Coordinates == points and list(triangles.CoordIndex) == faces
    part = ifc.by_id(2169)
    assert part.is_a("IfcSanitaryTerminal") and part.Tag == component_key and part.Name == component["name"]
    assert part.ObjectPlacement.PlacementRelTo.id() == 488
    relative = part.ObjectPlacement.RelativePlacement
    assert near(relative.Location.Coordinates, placement)
    assert near(relative.RefDirection.DirectionRatios, (math.cos(yaw), math.sin(yaw), 0))
    assert part.Representation.Representations[0].Items == (triangles,)
    print(capture["path"], "exact family JSON, 8 ordered points, 12 ordered faces, and authored host placement passed")
