"""🚪️ Verify the first ground door product and fill through IfcOpenShell."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]
source = json.loads(Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json").read_text())
key = "o-g-cellar-door"
opening = source["openings"][key]
kind = source["door_types"][opening["kind"]["Door"]["door_type"]]
assert sorted(source["openings"])[9] == key
assert (kind["leaves"], kind["swing"]) == ("Single", "Left")
assert opening["flip_facing"] and not opening["flip_hand"]

def check(model):
    door, fill, cut = model.by_id(1171), model.by_id(1172), model.by_id(1154)
    assert door.is_a("IfcDoor") and door.Tag == key and door.Name == opening["name"]
    assert door.GlobalId == "1hhHH1h3n30ugmkaR$6YlB" and door.OperationType == "SINGLE_SWING_LEFT"
    assert (door.OverallWidth, door.OverallHeight) == (kind["width"], kind["height"])
    assert door.ObjectPlacement.id() == 1156 and door.Representation.id() == 1170
    assert fill.is_a("IfcRelFillsElement") and fill.GlobalId == "0YBN4bIu8t__Z60CEuu5aS"
    assert fill.RelatingOpeningElement.id() == cut.id() and fill.RelatedBuildingElement.id() == door.id()
    assert cut.VoidsElements[0].RelatingBuildingElement.id() == 722
    axis = door.ObjectPlacement.RelativePlacement
    assert tuple(axis.Axis.DirectionRatios) == (0.0, 1.0, 0.0)
    assert tuple(axis.RefDirection.DirectionRatios) == (-1.0, 0.0, 0.0)
    frame, leaf = door.Representation.Representations[0].Items
    assert frame.id() == 1164 and leaf.id() == 1168
    assert abs(frame.Depth-kind["frame_depth"]) < 1e-9 and abs(leaf.Depth-0.04) < 1e-9
    assert abs(leaf.SweptArea.XDim-(kind["width"]-2*kind["frame_width"])) < 1e-9
    assert abs(leaf.SweptArea.YDim-(kind["height"]-2*kind["frame_width"])) < 1e-9

def reject(model, item, attr, value):
    old = getattr(item, attr)
    setattr(item, attr, value)
    try:
        try: check(model)
        except AssertionError: return
        raise AssertionError("accepted foreign " + attr)
    finally: setattr(item, attr, old)

for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    check(model)
    door, fill = model.by_id(1171), model.by_id(1172)
    reject(model, door, "OperationType", "SINGLE_SWING_RIGHT")
    reject(model, door, "GlobalId", "0000000000000000000000")
    reject(model, door, "Tag", "foreign")
    reject(model, door, "OverallHeight", 2.2)
    reject(model, fill, "RelatedBuildingElement", model.by_id(1145))
    check(model)
    print(capture["path"], "ground door and five negative checks passed")
