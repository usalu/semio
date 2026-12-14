"""🧱️ Check paired historical ground and upper slab IFC geometry."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
vectors = json.loads((root / "ground-upper-slab-vectors.json").read_text())
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]

def check(m, case, reverse=False):
    get = m.by_id
    place = get(case["placement"])
    assert place.is_a("IfcLocalPlacement") and place.PlacementRelTo.id() == case["parent"] and place.RelativePlacement.id() == case["axis"]
    outer = get(case["outer"])
    assert outer.is_a("IfcCompositeCurve") and [x.id() for x in outer.Segments] == case["segments"] and outer.SelfIntersect is False
    paths = [(468,497),(497,604),(604,605),(605,498),(498,524),(524,468)]
    for i, (segment, (a,b)) in enumerate(zip(outer.Segments, paths)):
        assert segment.is_a("IfcCompositeCurveSegment") and segment.SameSense is True and segment.Transition == "CONTINUOUS"
        curve = segment.ParentCurve
        if i == 2:
            assert curve.is_a("IfcTrimmedCurve") and curve.BasisCurve.is_a("IfcCircle") and curve.BasisCurve.Position.id() == 587 and abs(curve.BasisCurve.Radius - 1.875) < 1e-9
            assert curve.SenseAgreement is True and curve.Trim1[0].id() == a and curve.Trim2[0].id() == b
        else:
            assert curve.is_a("IfcPolyline") and [p.id() for p in curve.Points] == [a,b]
    hole = get(case["hole"])
    actual = [p.id() for p in hole.Points]
    if reverse: actual = list(reversed(actual))
    assert hole.is_a("IfcPolyline") and actual == case["points"] + case["points"][:1]
    for pid, xy in zip(case["points"], case["coordinates"]):
        assert all(abs(a-b) < 1e-9 for a,b in zip(get(pid).Coordinates, xy))
    profile = get(case["profile"])
    assert profile.is_a("IfcArbitraryProfileDefWithVoids") and profile.OuterCurve.id() == case["outer"] and [x.id() for x in profile.InnerCurves] == [case["hole"]]
    solid = get(case["solid"])
    assert solid.is_a("IfcExtrudedAreaSolid") and solid.SweptArea.id() == case["profile"] and solid.Position.id() == vectors["origin"] and solid.ExtrudedDirection.id() == vectors["up"] and abs(solid.Depth-vectors["depth"]) < 1e-9
    shape = get(case["shape"])
    assert shape.is_a("IfcShapeRepresentation") and shape.RepresentationIdentifier == "Body" and shape.RepresentationType == "SweptSolid" and [x.id() for x in shape.Items] == [case["solid"]]
    definition = get(case["definition"])
    assert [x.id() for x in definition.Representations] == [case["shape"]]
    product = get(case["product"])
    assert product.is_a("IfcSlab") and product.Tag == case["id"] and product.ObjectPlacement.id() == case["placement"] and product.Representation.id() == case["definition"] and product.PredefinedType == "FLOOR"
    usage = get(case["usage"])
    assert usage.is_a("IfcMaterialLayerSetUsage") and usage.ForLayerSet.id() == vectors["layerSet"] and usage.LayerSetDirection == "AXIS3" and usage.DirectionSense == "NEGATIVE" and abs(usage.OffsetFromReferenceLine-vectors["depth"]) < 1e-9

for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    for case in vectors["cases"]:
        check(model, case)
        try: check(model, case, reverse=True)
        except AssertionError: pass
        else: raise AssertionError("reversed hole accepted")
    print(capture["path"], "ground/upper slabs passed; reversed holes rejected")
