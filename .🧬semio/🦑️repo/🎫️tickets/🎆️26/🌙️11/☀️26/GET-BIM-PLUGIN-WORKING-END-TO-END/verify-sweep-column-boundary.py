"""🏛️ Verify the sweep-to-column boundary against both retained IFC graphs."""
import json
from pathlib import Path
import runpy

root = Path(__file__).parent
frame = runpy.run_path(str(root / "verify-wall-sweep-run-frame.py"))
fixture = json.loads((root / "ifc-sweep-column-boundary-vectors.json").read_text())

def check_column(model):
    link = model.by_id(fixture["sweepLink"])
    profile_id, profile_axis, profile_point, radius = fixture["profile"]
    axis_id, anchor_id, anchor = fixture["position"]
    place_id, storey_id = fixture["placement"]
    solid_id, solid_axis, direction_id, depth = fixture["solid"]
    shape_id, definition_id, context_id = fixture["shape"]
    member = model.by_id(fixture["member"])
    assert link.is_a("IfcRelDefinesByProperties") and link.RelatedObjects[0].Tag == "ws-living-south"
    profile = model.by_id(profile_id)
    assert profile.is_a("IfcCircleProfileDef") and profile.id() == link.id() + 1
    assert profile.ProfileType == "AREA" and profile.Radius == radius
    assert profile.Position.id() == profile_axis and profile.Position.Location.id() == profile_point
    assert profile.Position.RefDirection is None and profile.Position.Location.Coordinates == (0.0, 0.0)
    axis = model.by_id(axis_id)
    assert axis.Location.id() == anchor_id and list(axis.Location.Coordinates) == anchor
    place = model.by_id(place_id)
    assert place.RelativePlacement == axis and place.PlacementRelTo.id() == storey_id
    solid = model.by_id(solid_id)
    assert solid.SweptArea == profile and solid.Position.id() == solid_axis
    assert solid.ExtrudedDirection.id() == direction_id and solid.Depth == depth
    shape = model.by_id(shape_id)
    definition = model.by_id(definition_id)
    assert definition.Representations == (shape,) and shape.Items == (solid,)
    assert shape.ContextOfItems.id() == context_id and shape.RepresentationType == "SweptSolid"
    assert member.is_a("IfcColumn") and member.GlobalId == fixture["guid"] and member.Tag == fixture["tag"]
    assert member.Representation == definition and member.ObjectPlacement == place
    assert model.by_id(fixture["next"]).is_a("IfcIShapeProfileDef")

for capture in frame["fixture"]["captures"]:
    model = frame["ifcopenshell"].open(str(root / capture["path"]))
    check_column(model)
    profile = model.by_id(fixture["profile"][0])
    original = profile.Radius
    profile.Radius = original * 2
    try:
        try:
            check_column(model)
        except AssertionError:
            pass
        else:
            raise AssertionError("diameter used as circular profile radius")
    finally:
        profile.Radius = original
    print(capture["path"], "sweep-to-column boundary and wrong-radius rejection passed")
