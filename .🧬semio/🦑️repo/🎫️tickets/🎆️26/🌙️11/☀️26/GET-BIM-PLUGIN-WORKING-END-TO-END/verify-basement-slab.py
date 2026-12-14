"""⬜️ Verify the basement slab's ordered line and arc contour."""
import json
from pathlib import Path
import runpy

root = Path(__file__).parent
frame = runpy.run_path(str(root / "verify-wall-sweep-run-frame.py"))
fixture = json.loads((root / "ifc-basement-slab-vectors.json").read_text())

def check_basement(model):
    point_id, axis_id, placement_id, storey_id, coordinates = fixture["datum"]
    point, axis, placement = (model.by_id(i) for i in [point_id, axis_id, placement_id])
    assert model.by_id(fixture["prior"]).is_a("IfcMaterialLayerSetUsage")
    assert point.id() == fixture["prior"] + 1 and list(point.Coordinates) == coordinates
    assert axis.Location == point and placement.RelativePlacement == axis
    assert placement.PlacementRelTo.id() == storey_id
    contour = model.by_id(fixture["composite"])
    assert contour.is_a("IfcCompositeCurve") and not contour.SelfIntersect
    assert [segment.id() for segment in contour.Segments] == fixture["segments"]
    arc, circle, center, radius = fixture["arc"]
    for index, (segment, expected) in enumerate(zip(contour.Segments, fixture["points"])):
        assert segment.Transition == "CONTINUOUS" and segment.SameSense
        curve = segment.ParentCurve
        if index == 2:
            assert curve.is_a("IfcTrimmedCurve") and curve.id() == arc
            assert curve.SenseAgreement and curve.MasterRepresentation == "CARTESIAN"
            assert [curve.Trim1[0].id(), curve.Trim2[0].id()] == expected
            assert curve.BasisCurve.id() == circle and curve.BasisCurve.Radius == radius
            assert curve.BasisCurve.Position.id() == center
        else:
            assert curve.is_a("IfcPolyline") and [point.id() for point in curve.Points] == expected
    profile = model.by_id(fixture["profile"])
    assert profile.OuterCurve == contour
    solid, datum, up, depth = fixture["solid"]
    extrusion = model.by_id(solid)
    assert extrusion.SweptArea == profile and extrusion.Position.id() == datum
    assert extrusion.ExtrudedDirection.id() == up and extrusion.Depth == depth
    member_id, tag, guid, definition = fixture["product"]
    member = model.by_id(member_id)
    assert member.is_a("IfcSlab") and (member.Tag, member.GlobalId) == (tag, guid)
    assert member.ObjectPlacement == placement and member.Representation.id() == definition
    assert member.Representation.Representations[0].Items == (extrusion,)
    usage_id, set_id, offset = fixture["usage"]
    usage = model.by_id(usage_id)
    assert usage.ForLayerSet.id() == set_id and usage.OffsetFromReferenceLine == offset
    assert model.by_id(fixture["next"]).is_a("IfcLocalPlacement")

for capture in frame["fixture"]["captures"]:
    model = frame["ifcopenshell"].open(str(root / capture["path"]))
    check_basement(model)
    trim = model.by_id(fixture["arc"][0])
    original = trim.SenseAgreement
    trim.SenseAgreement = not original
    try:
        try:
            check_basement(model)
        except AssertionError:
            pass
        else:
            raise AssertionError("basement contour accepted a reversed arc")
    finally:
        trim.SenseAgreement = original
    print(capture["path"], "basement slab datum, ordered contour and reversed-arc rejection passed")
