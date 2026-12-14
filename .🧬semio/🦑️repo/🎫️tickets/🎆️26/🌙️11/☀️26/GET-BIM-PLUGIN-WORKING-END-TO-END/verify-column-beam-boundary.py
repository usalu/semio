"""🦴️ Verify the first beam and the column-to-beam boundary in both IFC captures."""
import json
from pathlib import Path
import runpy

root = Path(__file__).parent
frame = runpy.run_path(str(root / "verify-wall-sweep-run-frame.py"))
fixture = json.loads((root / "ifc-column-beam-boundary-vectors.json").read_text())

def check_beam(model):
    column = model.by_id(fixture["column"])
    profile_id, profile_axis, width, depth, web, flange = fixture["profile"]
    point_id, axis_id, origin, direction, reference = fixture["position"]
    place_id, storey = fixture["placement"]
    solid_id, default_axis, up, length = fixture["solid"]
    shape_id, definition_id, body_context = fixture["shape"]
    profile = model.by_id(profile_id)
    assert column.is_a("IfcColumn") and profile.id() == column.id() + 1
    assert profile.is_a("IfcIShapeProfileDef") and profile.Position.id() == profile_axis
    assert profile.ProfileType == "AREA"
    assert (profile.OverallWidth, profile.OverallDepth, profile.WebThickness, profile.FlangeThickness) == (width, depth, web, flange)
    axis = model.by_id(axis_id)
    assert axis.Location.id() == point_id and list(axis.Location.Coordinates) == origin
    assert axis.Axis.id() == direction and axis.RefDirection.id() == reference
    assert axis.Axis.DirectionRatios == (1, 0, 0) and axis.RefDirection.DirectionRatios == (0, 1, 0)
    placement = model.by_id(place_id)
    assert placement.RelativePlacement == axis and placement.PlacementRelTo.id() == storey
    solid = model.by_id(solid_id)
    assert solid.SweptArea == profile and solid.Position.id() == default_axis
    assert solid.ExtrudedDirection.id() == up and solid.Depth == length
    shape = model.by_id(shape_id)
    definition = model.by_id(definition_id)
    assert shape.Items == (solid,) and shape.ContextOfItems.id() == body_context
    assert shape.RepresentationIdentifier == "Body" and shape.RepresentationType == "SweptSolid"
    assert definition.Representations == (shape,)
    member = model.by_id(fixture["member"])
    assert member.is_a("IfcBeam") and member.Tag == fixture["tag"] and member.GlobalId == fixture["guid"]
    assert member.Representation == definition and member.ObjectPlacement == placement
    assert model.by_id(fixture["next"]).is_a("IfcCartesianPoint")

for capture in frame["fixture"]["captures"]:
    model = frame["ifcopenshell"].open(str(root / capture["path"]))
    check_beam(model)
    profile = model.by_id(fixture["profile"][0])
    original = profile.WebThickness
    profile.WebThickness = profile.FlangeThickness
    try:
        try:
            check_beam(model)
        except AssertionError:
            pass
        else:
            raise AssertionError("beam profile accepted flange thickness as web thickness")
    finally:
        profile.WebThickness = original
    print(capture["path"], "column-to-beam boundary and wrong-web rejection passed")
