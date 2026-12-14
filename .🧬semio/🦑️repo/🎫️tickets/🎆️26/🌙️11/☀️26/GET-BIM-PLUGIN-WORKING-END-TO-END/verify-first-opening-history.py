"""🚪️ Independently verify the first House opening and fill."""
import hashlib
import json
from math import hypot
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
v = json.loads((root / "first-opening-history.vectors.json").read_text())
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]
snapshot = json.loads(Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json").read_text())
source = snapshot["openings"][v["opening"]]; door = snapshot["door_types"][v["doorType"]]
assert sorted(snapshot["openings"])[v["openingOrdinal"]] == v["opening"]
assert sorted(snapshot["walls"])[v["hostOrdinal"]] == v["host"]
assert source["host"] == v["host"] and source["kind"]["Door"]["door_type"] == v["doorType"] and source["offset"] == v["offset"] and source["flip_facing"] == v["flipFacing"] and source["flip_hand"] == v["flipHand"]
assert door["width"] == v["width"] and door["height"] == v["height"]

def check(m):
    host = m.by_id(v["hostId"]); opening = m.by_id(v["openingId"]); relation = m.by_id(v["voidId"]); fill = m.by_id(v["fillId"]); fills = m.by_id(v["fillRelation"])
    assert host.is_a("IfcWall") and host.Tag == v["host"] and host.ObjectPlacement.id() == v["hostPlacement"]
    assert opening.is_a("IfcOpeningElement") and opening.Tag == v["opening"] and opening.ObjectPlacement.id() == v["openingPlacement"] and opening.ObjectPlacement.PlacementRelTo.id() == v["hostPlacement"]
    assert relation.is_a("IfcRelVoidsElement") and relation.RelatingBuildingElement.id() == host.id() and relation.RelatedOpeningElement.id() == opening.id()
    transform = opening.ObjectPlacement.RelativePlacement
    assert list(transform.Location.Coordinates) == [3.6, 2.0, 0.0] and list(transform.Axis.DirectionRatios) == [0.0, 0.0, 1.0] and list(transform.RefDirection.DirectionRatios) == [0.0, 1.0, 0.0]
    rep, = opening.Representation.Representations; solid, = rep.Items; profile = solid.SweptArea
    assert solid.id() == 931 and solid.is_a("IfcExtrudedAreaSolid") and solid.Depth == v["height"] and profile.id() == 930 and profile.is_a("IfcRectangleProfileDef") and profile.XDim == v["width"] and profile.YDim == v["thickness"]
    assert fill.is_a("IfcDoor") and fill.Tag == v["opening"] and fill.OverallHeight == v["height"] and fill.OverallWidth == v["width"] and fill.ObjectPlacement.PlacementRelTo.id() == opening.ObjectPlacement.id()
    fill_placement = fill.ObjectPlacement
    fill_transform = fill_placement.RelativePlacement
    assert fill_placement.id() == 938 and fill_transform.id() == 937
    assert fill_transform.Location.id() == 1 and tuple(fill_transform.Location.Coordinates) == (0.0, 0.0, 0.0)
    assert fill_transform.Axis == transform.RefDirection and fill_transform.Axis.id() == 926
    opening_direction = fill_transform.Axis.DirectionRatios
    assert fill_transform.RefDirection.id() == 936
    assert tuple(fill_transform.RefDirection.DirectionRatios) == (-opening_direction[1], opening_direction[0], 0.0)
    x = v["width"] / 2
    for point, expected in zip(range(939, 943), [(-x, 0.0), (x, 0.0), (x, v["height"]), (-x, v["height"])]):
        assert tuple(m.by_id(point).Coordinates) == expected
    frame_width = min(max(door["frame_width"], 0), min(v["width"], v["height"]) / 2 - 1e-6)
    inner = max(x - frame_width, 0)
    top = max(v["height"] - frame_width, frame_width)
    corners = [(-inner, frame_width), (inner, frame_width), (inner, top), (-inner, top)]
    for point, expected in zip(range(944, 948), corners):
        assert all(abs(actual - value) < 1e-12 for actual, value in zip(m.by_id(point).Coordinates, expected))
    for curve_id, refs in [(943, (939, 940, 941, 942, 939)), (948, (944, 945, 946, 947, 944))]:
        curve = m.by_id(curve_id)
        assert curve.is_a("IfcPolyline") and tuple(point.id() for point in curve.Points) == refs
    frame = m.by_id(949)
    assert frame.is_a("IfcArbitraryProfileDefWithVoids") and frame.OuterCurve.id() == 943 and tuple(curve.id() for curve in frame.InnerCurves) == (948,)
    frame_depth = max(door["frame_depth"], 0.01)
    datum = m.by_id(950)
    axis = m.by_id(951)
    body = m.by_id(952)
    assert datum.is_a("IfcCartesianPoint") and tuple(datum.Coordinates) == (0.0, 0.0, -frame_depth / 2)
    assert axis.is_a("IfcAxis2Placement3D") and axis.Location == datum and axis.Axis is None and axis.RefDirection is None
    assert body.is_a("IfcExtrudedAreaSolid") and body.SweptArea == frame and body.Position == axis and body.Depth == frame_depth
    assert tuple(body.ExtrudedDirection.DirectionRatios) == (0.0, 0.0, 1.0)
    leaf_center = m.by_id(953)
    leaf_axis = m.by_id(954)
    leaf_profile = m.by_id(955)
    assert leaf_center.is_a("IfcCartesianPoint") and tuple(leaf_center.Coordinates) == (0.0, v["height"] / 2)
    assert leaf_axis.is_a("IfcAxis2Placement2D") and leaf_axis.Location == leaf_center and leaf_axis.RefDirection is None
    assert leaf_profile.is_a("IfcRectangleProfileDef") and leaf_profile.Position == leaf_axis
    assert abs(leaf_profile.XDim - max(v["width"] - 2 * frame_width, 1e-3)) < 1e-12
    assert abs(leaf_profile.YDim - max(v["height"] - 2 * frame_width, 1e-3)) < 1e-12
    leaf_datum = m.by_id(956)
    leaf_datum_axis = m.by_id(957)
    leaf_body = m.by_id(958)
    assert leaf_datum.is_a("IfcCartesianPoint") and tuple(leaf_datum.Coordinates) == (0.0, 0.0, -0.02)
    assert leaf_datum_axis.is_a("IfcAxis2Placement3D") and leaf_datum_axis.Location == leaf_datum and leaf_datum_axis.Axis is None and leaf_datum_axis.RefDirection is None
    assert leaf_body.is_a("IfcExtrudedAreaSolid") and leaf_body.SweptArea == leaf_profile and leaf_body.Position == leaf_datum_axis and leaf_body.Depth == 0.04
    assert leaf_body.ExtrudedDirection == body.ExtrudedDirection
    assert fill.Representation.id() == 960
    fill_body, = fill.Representation.Representations
    assert fill_body.id() == 959 and fill_body.RepresentationIdentifier == "Body" and fill_body.RepresentationType == "SweptSolid"
    assert list(fill_body.Items) == [body, leaf_body]
    assert fills.is_a("IfcRelFillsElement") and fills.RelatingOpeningElement.id() == opening.id() and fills.RelatedBuildingElement.id() == fill.id()
    assert any(r.is_a("IfcRelDefinesByType") and r.RelatingType.id() == 425 and fill in r.RelatedObjects for r in m.by_type("IfcRelDefinesByType"))

def check_next_opening(model):
    key = sorted(snapshot["openings"])[1]
    authored = snapshot["openings"][key]
    assert key == "o-b-light-n1" and authored["host"] == "w-b-north"
    wall = snapshot["walls"][authored["host"]]
    line = wall["axis"]["Line"]
    start, end = line["start"], line["end"]
    vector = (end["x"] - start["x"], end["y"] - start["y"])
    length = hypot(*vector)
    unit = tuple(component / length for component in vector)
    window = snapshot["window_types"][authored["kind"]["Window"]["window_type"]]
    anchor = (start["x"] + unit[0] * authored["offset"], start["y"] + unit[1] * authored["offset"], window["sill"])
    point = model.by_id(963)
    axis = model.by_id(964)
    placement = model.by_id(965)
    opening = model.by_id(970)
    host = model.by_id(647)
    void = model.by_id(971)
    assert point.is_a("IfcCartesianPoint") and tuple(point.Coordinates) == anchor
    assert axis.Location == point and tuple(axis.Axis.DirectionRatios) == (0.0, 0.0, 1.0)
    assert axis.RefDirection.id() == 936 and tuple(axis.RefDirection.DirectionRatios) == (*unit, 0.0)
    assert placement.RelativePlacement == axis and placement.PlacementRelTo == host.ObjectPlacement and host.Tag == authored["host"]
    assert opening.Tag == key and opening.ObjectPlacement == placement
    rep, = opening.Representation.Representations
    solid, = rep.Items
    profile = solid.SweptArea
    thickness = sum(layer["thickness"] for layer in snapshot["wall_types"][wall["wall_type"]]["layers"])
    assert profile.id() == 966 and profile.Position.id() == 929 and profile.XDim == window["width"]
    assert abs(profile.YDim - thickness) < 1e-12 and solid.id() == 967 and solid.Depth == window["height"]
    assert rep.id() == 968 and opening.Representation.id() == 969
    assert void.RelatingBuildingElement == host and void.RelatedOpeningElement == opening

def rejected(fn):
    try: fn()
    except AssertionError: return
    raise AssertionError("negative mutation was accepted")

for capture in captures:
    path = root / capture["path"]; assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    m = ifcopenshell.open(str(path)); check(m)
    rel = m.by_id(935); old = rel.RelatingBuildingElement; rel.RelatingBuildingElement = m.by_id(647); rejected(lambda: check(m)); rel.RelatingBuildingElement = old
    profile = m.by_id(930); old = profile.XDim; profile.XDim = 1.0; rejected(lambda: check(m)); profile.XDim = old
    fill = m.by_id(962); old = fill.RelatingOpeningElement; fill.RelatingOpeningElement = m.by_id(970); rejected(lambda: check(m)); fill.RelatingOpeningElement = old
    fill_axis = m.by_id(937); old = fill_axis.RefDirection; fill_axis.RefDirection = m.by_id(926); rejected(lambda: check(m)); fill_axis.RefDirection = old
    curve = m.by_id(948); old = curve.Points; curve.Points = old[::-1]; rejected(lambda: check(m)); curve.Points = old
    axis = m.by_id(951); old = axis.Location; axis.Location = m.by_id(1); rejected(lambda: check(m)); axis.Location = old
    representation = m.by_id(959); old = representation.Items; representation.Items = old[::-1]; rejected(lambda: check(m)); representation.Items = old
    check_next_opening(m)
    next_void = m.by_id(971); old = next_void.RelatedOpeningElement; next_void.RelatedOpeningElement = m.by_id(934); rejected(lambda: check_next_opening(m)); next_void.RelatedOpeningElement = old
    check(m); print(capture["path"], "first Door and successor Window through its void, and 8 negative cases passed")
