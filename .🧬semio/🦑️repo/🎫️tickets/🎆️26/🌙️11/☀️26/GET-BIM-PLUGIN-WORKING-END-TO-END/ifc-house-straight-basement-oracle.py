#!/usr/bin/env python3
"""🏠 Verify the five pinned straight basement wall cohorts with IfcOpenShell."""
from pathlib import Path
import hashlib
import json
import math
import sys
import ifcopenshell

root = Path(__file__).parent
vectors = json.loads((root / "ifc-house-straight-basement-vectors.json").read_text())
case = next(row for row in vectors["walls"] if row["wall"] == sys.argv[1])
fixture = {**vectors["common"], **case}
source_path = Path(fixture["source"])
source_bytes = source_path.read_bytes()
assert hashlib.sha256(source_bytes).hexdigest() == fixture["source_sha256"]
source = json.loads(source_bytes)
keys = sorted(source["walls"], key=lambda value: value.encode("utf-8"))
assert keys.index(fixture["wall"]) == fixture["ordinal"]
authored = source["walls"][fixture["wall"]]
assert authored["storey"] == "st-basement" and authored["wall_type"] == fixture["wall_type"]
assert authored["name"] == fixture["name"] and authored["location"] == "Center"
assert authored["top"] == {"StoreyTop": {"offset": 0.0}} and authored["base_offset"] == 0.0
axis = authored["axis"]["Line"]
assert [[axis[key]["x"], axis[key]["y"]] for key in ("start", "end")] == fixture["axis_coordinates"]
assert source["storeys"][authored["storey"]]["height"] == fixture["depth"]
thicknesses = [layer["thickness"] for layer in source["wall_types"][authored["wall_type"]]["layers"]]
assert thicknesses == fixture["layer_thicknesses"] and math.isclose(math.fsum(thicknesses) / 2, fixture["offset"], rel_tol=0.0, abs_tol=1e-12)
ids = fixture["ids"]

def check(model):
    row = lambda name: model.by_id(ids[name])
    curve, profile, placement, extrusion = (row(name) for name in ("curve", "profile", "placement", "extrusion"))
    axis, body_shape, axis_shape, definition, wall, usage = (row(name) for name in ("axis", "body_shape", "axis_shape", "definition", "wall", "usage"))
    assert [curve.is_a(), profile.is_a(), placement.is_a(), extrusion.is_a(), axis.is_a(), wall.is_a(), usage.is_a()] == ["IfcPolyline", "IfcArbitraryClosedProfileDef", "IfcLocalPlacement", "IfcExtrudedAreaSolid", "IfcPolyline", "IfcWall", "IfcMaterialLayerSetUsage"]
    assert [point.id() for point in curve.Points] == fixture["contour_ids"]
    assert [list(point.Coordinates) for point in curve.Points] == fixture["contour_coordinates"]
    assert profile.ProfileType == "AREA" and profile.ProfileName is None and profile.OuterCurve.id() == curve.id()
    assert placement.PlacementRelTo.id() == ids["storey_placement"] and placement.RelativePlacement.id() == ids["axis_placement"]
    assert extrusion.SweptArea.id() == profile.id() and extrusion.Position.id() == ids["axis_placement"] and extrusion.ExtrudedDirection.id() == ids["direction"] and extrusion.Depth == fixture["depth"]
    assert [point.id() for point in axis.Points] == fixture["axis_ids"]
    assert [list(point.Coordinates) for point in axis.Points] == fixture["axis_coordinates"]
    assert body_shape.ContextOfItems.id() == 5 and body_shape.RepresentationIdentifier == "Body" and body_shape.RepresentationType == "SweptSolid" and [item.id() for item in body_shape.Items] == [extrusion.id()]
    assert axis_shape.ContextOfItems.id() == 6 and axis_shape.RepresentationIdentifier == "Axis" and axis_shape.RepresentationType == "Curve2D" and [item.id() for item in axis_shape.Items] == [axis.id()]
    assert [item.id() for item in definition.Representations] == [axis_shape.id(), body_shape.id()]
    assert wall.GlobalId == fixture["guid"] and wall.Name == fixture["name"] and wall.Tag == fixture["wall"] and wall.ObjectPlacement.id() == placement.id() and wall.Representation.id() == definition.id() and wall.PredefinedType == "STANDARD"
    assert usage.ForLayerSet.id() == ids["layers"] and usage.LayerSetDirection == "AXIS2" and usage.DirectionSense == "NEGATIVE" and usage.OffsetFromReferenceLine == fixture["offset"]
    assert model.by_id(ids["previous_usage"]).is_a("IfcMaterialLayerSetUsage")
    first_new_point = min(point for point in fixture["contour_ids"] if point > ids["previous_usage"])
    assert first_new_point == ids["previous_usage"] + 1

def mutate(model, case):
    curve, axis, extrusion = model.by_id(ids["curve"]), model.by_id(ids["axis"]), model.by_id(ids["extrusion"])
    if case == "profile_reordered":
        points = list(curve.Points); points[1], points[2] = points[2], points[1]; curve.Points = points
    elif case == "profile_equal_coordinate_foreign_id":
        points = list(curve.Points); points[1] = model.createIfcCartesianPoint(tuple(points[1].Coordinates)); curve.Points = points
    elif case == "contour_coordinate_changed":
        point = model.by_id(fixture["contour_ids"][0])
        x, y = point.Coordinates
        point.Coordinates = (x, y + 0.001)
    elif case == "axis_reordered":
        axis.Points = list(reversed(axis.Points))
    elif case == "axis_equal_coordinate_foreign_id":
        points = list(axis.Points); points[0] = model.createIfcCartesianPoint(tuple(points[0].Coordinates)); axis.Points = points
    elif case == "direction_changed":
        extrusion.ExtrudedDirection = model.createIfcDirection((0.0, 1.0, 0.0))
    elif case == "placement_changed":
        model.by_id(ids["placement"]).PlacementRelTo = model.by_id(478)
    elif case == "material_layer_changed":
        model.by_id(ids["usage"]).ForLayerSet = model.by_id(258 if ids["layers"] == 265 else 265)
    elif case == "material_offset_changed":
        model.by_id(ids["usage"]).OffsetFromReferenceLine = 0.0
    else:
        raise ValueError(case)

results = []
for capture in fixture["captures"]:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    check(ifcopenshell.open(str(path)))
    for case in fixture["reject"]:
        model = ifcopenshell.open(str(path))
        mutate(model, case)
        try:
            check(model)
        except AssertionError:
            continue
        raise AssertionError("negative mutation accepted: " + case)
    results.append({"capture": capture["path"], "sha256": capture["sha256"], "positive": "passed", "rejected": fixture["reject"]})
print(json.dumps({"ifcopenshell": ifcopenshell.version, "source_sha256": fixture["source_sha256"], "wall": fixture["wall"], "bytewise_ordinal": fixture["ordinal"], "captures": results}, indent=2))
