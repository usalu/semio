"""🌀️ Independently verify pinned Ground Bay IFC identity and ordered reuse."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
v = json.loads((root / "ground-bay-history.vectors.json").read_text())
snapshot = json.loads(Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json").read_text())
assert sorted(k for k, x in snapshot["openings"].items() if x["host"] == v["wall"]) == v["openings"]

def check(m):
    expected = ["IfcCircle", "IfcTrimmedCurve", "IfcCompositeCurveSegment", "IfcPolyline", "IfcCompositeCurveSegment", "IfcCircle", "IfcTrimmedCurve", "IfcCompositeCurveSegment", "IfcPolyline", "IfcCompositeCurveSegment", "IfcCompositeCurve", "IfcArbitraryClosedProfileDef", "IfcLocalPlacement", "IfcExtrudedAreaSolid", "IfcCircle", "IfcTrimmedCurve", "IfcShapeRepresentation", "IfcShapeRepresentation", "IfcProductDefinitionShape", "IfcWall", "IfcMaterialLayerSetUsage"]
    assert [m.by_id(i).is_a() for i in range(687, 708)] == expected
    wall = m.by_id(v["wall_id"])
    assert wall.is_a("IfcWall") and wall.Tag == v["wall"]
    assert wall.ObjectPlacement.PlacementRelTo.id() == v["storey_placement"]
    body, axis = wall.Representation.Representations[1], wall.Representation.Representations[0]
    assert [axis.id(), body.id(), wall.Representation.id(), wall.ObjectPlacement.id()] == [704, 703, 705, 699]
    solid, = body.Items
    assert solid.id() == 700 and solid.Position.id() == 2 and solid.ExtrudedDirection.id() == 522
    profile = solid.SweptArea
    segments = profile.OuterCurve.Segments
    assert [s.id() for s in segments] == v["segments"]
    outer, link, inner, close = [s.ParentCurve for s in segments]
    assert outer.BasisCurve.Position.id() == inner.BasisCurve.Position.id() == v["center_placement"]
    assert [outer.Trim1[0].id(), outer.Trim2[0].id()] == v["outer_points"]
    assert [inner.Trim1[0].id(), inner.Trim2[0].id()] == v["inner_points"]
    assert [p.id() for p in link.Points] == [585, 591]
    assert [p.id() for p in close.Points] == [594, 584]
    assert outer.SenseAgreement and not inner.SenseAgreement and abs(solid.Depth - 2.8) < 1e-9
    curve, = axis.Items
    assert curve.BasisCurve.Position.id() == v["center_placement"]
    assert [curve.Trim1[0].id(), curve.Trim2[0].id()] == v["axis_points"]
    usage = m.by_id(v["material_id"])
    assert usage.is_a("IfcMaterialLayerSetUsage") and usage.ForLayerSet.id() == 277

def rejected(fn):
    try: fn()
    except AssertionError: return
    raise AssertionError("negative mutation was accepted")

for capture in v["captures"]:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    m = ifcopenshell.open(str(path)); check(m)
    trim = m.by_id(688); old = trim.Trim1
    foreign = m.createIfcCartesianPoint(tuple(old[0].Coordinates))
    trim.Trim1 = (foreign,); rejected(lambda: check(m)); trim.Trim1 = old
    placement = m.by_id(699); old = placement.PlacementRelTo
    placement.PlacementRelTo = m.by_id(486); rejected(lambda: check(m)); placement.PlacementRelTo = old
    contour = m.by_id(697); old = contour.Segments
    contour.Segments = (old[1], old[0], old[2], old[3]); rejected(lambda: check(m)); contour.Segments = old
    check(m)
    print(capture["path"], "passed 3 negative cases")
