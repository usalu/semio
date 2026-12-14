"""🌀️ Verify the first curved opening placement and actual host in retained IFCs."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]
snapshot = json.loads(Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json").read_text())
assert sorted(snapshot["openings"])[6] == "o-g-bay-1"
assert sorted(snapshot["walls"])[11] == snapshot["openings"]["o-g-bay-1"]["host"]

def check(model):
    point, direction, axis, placement = (model.by_id(i) for i in (1078, 1079, 1080, 1081))
    opening, void, previous = (model.by_id(i) for i in (1086, 1087, 1077))
    assert tuple(point.Coordinates) == (10.495321132, 1.556504144, 0.6)
    assert tuple(direction.DirectionRatios) == (0.50319779, 0.86417127, 0.0)
    assert axis.Location.id() == 1078 and axis.Axis.id() == 522 and axis.RefDirection.id() == 1079
    assert placement.PlacementRelTo.id() == 699 and placement.RelativePlacement.id() == 1080
    assert opening.Tag == "o-g-bay-1" and opening.ObjectPlacement.id() == 1081
    assert void.RelatingBuildingElement.id() == 706 and void.RelatedOpeningElement.id() == 1086
    assert previous.RelatedBuildingElement.Tag == "o-b-light-w"

for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    check(model)
    point = model.by_id(1078)
    old = point.Coordinates
    point.Coordinates = (10.0, 1.556504144, 0.6)
    try:
        try:
            check(model)
        except AssertionError:
            pass
        else:
            raise AssertionError("foreign anchor accepted")
    finally:
        point.Coordinates = old
    check(model)
    print(capture["path"], "curved host, placement and negative anchor passed")
