"""🔲️ Compare the first ceiling's authored profile, body, and material use."""
import hashlib
import json
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
fixture = json.loads((ticket / "first-ceiling-vectors.json").read_text())
model = json.loads(Path(fixture["source"]).read_text())
ceiling = model["ceilings"][fixture["ceiling"]]
level = model["storeys"][ceiling["storey"]]
assert level["level"] == 0 and not ceiling.get("holes") and not ceiling.get("slope")
layer_type = model["ceiling_types"][ceiling["ceiling_type"]]
depth = sum(layer["thickness"] for layer in layer_type["layers"])
bottom = level["height"] - ceiling["offset"] - depth
outer = [(vertex["point"]["x"], vertex["point"]["y"]) for vertex in ceiling["boundary"]]
area = sum(x * v - y * u for (x, y), (u, v) in zip(outer, outer[1:] + outer[:1]))
if area < 0:
    outer = outer[:1] + outer[:0:-1]
outer.append(outer[0])

def near(actual, expected):
    return abs(actual - expected) < 1e-12

def check(ifc, points=outer):
    row = lambda field: ifc.by_id(fixture[field])
    point, axis, placement = map(ifc.by_id, fixture["datum"])
    assert point.Coordinates[:2] == (0.0, 0.0) and near(point.Coordinates[2], bottom)
    assert axis.Location == point and placement.RelativePlacement == axis
    assert placement.PlacementRelTo.id() == fixture["storeyPlacement"]
    outline = row("outline")
    assert [vertex.Coordinates for vertex in outline.Points] == points
    profile = row("profile")
    assert profile.OuterCurve == outline
    solid = row("solid")
    assert solid.SweptArea == profile and near(solid.Depth, depth)
    assert row("body").Items == (solid,) and row("definition").Representations == (row("body"),)
    product = row("product")
    assert product.is_a("IfcCovering") and product.PredefinedType == "CEILING"
    assert (product.Name, product.Tag, product.GlobalId) == (ceiling["name"], fixture["ceiling"], fixture["guid"])
    assert product.ObjectPlacement == placement and product.Representation == row("definition")
    layers = row("usage")
    assert layers.ForLayerSet == row("layerSet")
    assert (layers.LayerSetDirection, layers.DirectionSense) == ("AXIS3", "NEGATIVE")
    assert near(layers.OffsetFromReferenceLine, depth)

captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    ifc = ifcopenshell.open(str(path))
    check(ifc)
    try:
        check(ifc, list(reversed(outer)))
    except AssertionError:
        pass
    else:
        raise AssertionError("reversed ceiling winding accepted")
    print(capture["path"], "authored ceiling placement, outline, product and material use passed")
