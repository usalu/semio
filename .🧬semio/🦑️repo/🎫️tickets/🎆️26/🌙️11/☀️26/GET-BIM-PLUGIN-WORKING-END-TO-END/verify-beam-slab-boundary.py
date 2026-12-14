"""⬜️ Verify the first slab and the beam-to-slab boundary in both IFC captures."""
import json
from pathlib import Path
import runpy

root = Path(__file__).parent
frame = runpy.run_path(str(root / "verify-wall-sweep-run-frame.py"))
fixture = json.loads((root / "ifc-beam-slab-boundary-vectors.json").read_text())

def check_slab(model):
    beam = model.by_id(fixture["beam"])
    point_id, axis_id, origin = fixture["position"]
    place_id, storey = fixture["placement"]
    outline_id, points, coordinates = fixture["outline"]
    solid_id, default_axis, up, depth = fixture["solid"]
    shape_id, definition_id, body_context = fixture["shape"]
    layer_id, layers, axis_name, direction, offset = fixture["layer"]
    point = model.by_id(point_id)
    axis = model.by_id(axis_id)
    placement = model.by_id(place_id)
    assert beam.is_a("IfcBeam") and point.id() == beam.id() + 1
    assert axis.Location == point and list(point.Coordinates) == origin
    assert axis.Axis is None and axis.RefDirection is None
    assert placement.RelativePlacement == axis and placement.PlacementRelTo.id() == storey
    outline = model.by_id(outline_id)
    assert outline.is_a("IfcPolyline")
    assert [point.id() for point in outline.Points] == points
    assert [list(point.Coordinates) for point in outline.Points] == coordinates
    profile = model.by_id(fixture["profile"])
    assert profile.is_a("IfcArbitraryClosedProfileDef") and profile.OuterCurve == outline
    solid = model.by_id(solid_id)
    assert solid.SweptArea == profile and solid.Position.id() == default_axis
    assert solid.ExtrudedDirection.id() == up and solid.Depth == depth
    shape = model.by_id(shape_id)
    definition = model.by_id(definition_id)
    assert shape.Items == (solid,) and shape.ContextOfItems.id() == body_context
    assert shape.RepresentationIdentifier == "Body" and shape.RepresentationType == "SweptSolid"
    assert definition.Representations == (shape,)
    slab = model.by_id(fixture["member"])
    assert slab.is_a("IfcSlab") and slab.Tag == fixture["tag"] and slab.GlobalId == fixture["guid"]
    assert slab.Representation == definition and slab.ObjectPlacement == placement
    layer = model.by_id(layer_id)
    assert layer.is_a("IfcMaterialLayerSetUsage") and layer.ForLayerSet.id() == layers
    assert (layer.LayerSetDirection, layer.DirectionSense, layer.OffsetFromReferenceLine) == (axis_name, direction, offset)
    assert model.by_id(fixture["next"]).is_a("IfcCartesianPoint")

for capture in frame["fixture"]["captures"]:
    model = frame["ifcopenshell"].open(str(root / capture["path"]))
    check_slab(model)
    point = model.by_id(fixture["position"][0])
    original = point.Coordinates
    point.Coordinates = (original[0], original[1], -original[2])
    try:
        try:
            check_slab(model)
        except AssertionError:
            pass
        else:
            raise AssertionError("slab datum accepted the wrong vertical sign")
    finally:
        point.Coordinates = original
    print(capture["path"], "beam-to-slab boundary and wrong-datum rejection passed")
