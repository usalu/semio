"""🏠️ Independently check pinned Ground straight walls and opening relations."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
vector = root / "ifc-upper-straight-inventory.vectors.json"
assert hashlib.sha256(vector.read_bytes()).hexdigest() == "170287dc837bf5eb2ddd80c60546e75b36f5d0946cae8dc16bc7f7b17c5165d1"
v = json.loads(vector.read_text())
snapshot = json.loads(Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json").read_text())
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]

def check(m, case):
    h = case["historical"]; authored = snapshot["walls"][case["key"]]
    assert sorted(snapshot["walls"])[case["ordinal"]] == case["key"]
    assert authored["axis"]["Line"] == case["axis"] and authored["storey"] == case["storey"] and authored["top"] == case["top"] and authored["base_offset"] == case["baseOffset"]
    assert sorted(k for k, x in snapshot["openings"].items() if x["host"] == case["key"]) == case["openingKeys"]
    wall = m.by_id(h["product"]); assert wall.is_a("IfcWall") and wall.Tag == case["key"]
    assert wall.ObjectPlacement.id() == h["placement"] and wall.ObjectPlacement.PlacementRelTo.id() == h["placementParent"]
    reps = {r.RepresentationIdentifier: r for r in wall.Representation.Representations}
    solid, = reps["Body"].Items; assert solid.id() == h["body"] and solid.is_a("IfcExtrudedAreaSolid") and abs(solid.Depth - h["depth"]) < 1e-9
    axis, = reps["Axis"].Items; assert axis.is_a("IfcPolyline")
    expected = [[case["axis"][k]["x"], case["axis"][k]["y"]] for k in ("start", "end")]
    assert [list(p.Coordinates) for p in axis.Points] == expected
    usage = m.by_id(h["usage"]); assert usage.is_a("IfcMaterialLayerSetUsage") and usage.ForLayerSet.id() == h["layers"] and abs(usage.OffsetFromReferenceLine - h["offset"]) < 1e-9
    openings = {}
    for rel in wall.HasOpenings:
        assert rel.is_a("IfcRelVoidsElement") and rel.RelatingBuildingElement.id() == wall.id()
        op = rel.RelatedOpeningElement; assert op.is_a("IfcOpeningElement")
        openings[op.Tag] = op
        for fill in op.HasFillings:
            assert fill.is_a("IfcRelFillsElement") and fill.RelatingOpeningElement.id() == op.id() and fill.RelatedBuildingElement.is_a("IfcElement")
    assert sorted(openings) == case["openingKeys"]

def rejected(fn):
    try: fn()
    except AssertionError: return
    raise AssertionError("negative mutation was accepted")

for capture in captures:
    path = root / capture["path"]; assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    m = ifcopenshell.open(str(path))
    for case in v["walls"]: check(m, case)
    for case in v["walls"]:
        wall = m.by_id(case["historical"]["product"]); reps = {r.RepresentationIdentifier: r for r in wall.Representation.Representations}
        solid, = reps["Body"].Items; axis, = reps["Axis"].Items
        print(case["ordinal"], case["key"], "placement/body/profile/axis/points/product/material", wall.ObjectPlacement.id(), solid.id(), solid.SweptArea.id(), axis.id(), [p.id() for p in axis.Points], wall.id(), case["historical"]["usage"])
    case = v["walls"][0]; wall = m.by_id(case["historical"]["product"]); rel = wall.HasOpenings[0]; old = rel.RelatingBuildingElement
    rel.RelatingBuildingElement = m.by_id(v["walls"][1]["historical"]["product"]); rejected(lambda: check(m, case)); rel.RelatingBuildingElement = old
    placement = wall.ObjectPlacement; old = placement.PlacementRelTo
    placement.PlacementRelTo = m.by_id(486); rejected(lambda: check(m, case)); placement.PlacementRelTo = old
    axis = next(r for r in wall.Representation.Representations if r.RepresentationIdentifier == "Axis").Items[0]; old = axis.Points
    axis.Points = tuple(reversed(old)); rejected(lambda: check(m, case)); axis.Points = old
    check(m, case); print(capture["path"], "9 walls, 3 negative cases passed")
