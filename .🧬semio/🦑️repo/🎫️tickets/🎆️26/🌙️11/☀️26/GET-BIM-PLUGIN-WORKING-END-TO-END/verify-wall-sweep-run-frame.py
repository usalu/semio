"""🧷️ Check the first two issued sweep frames against retained IFC graphs."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
fixture = json.loads((root / "ifc-wall-sweep-run-frame-vectors.json").read_text())

def check(model, row):
    point, axis, solid = (model.by_id(row[key]) for key in ("point", "axis", "solid"))
    assert point.Coordinates == tuple(row["origin"])
    assert axis.Location.id() == row["point"] and solid.Position.id() == row["axis"]
    assert axis.Axis.id() == 973 and axis.Axis.DirectionRatios == (1, 0, 0)
    assert axis.RefDirection.id() == 926 and axis.RefDirection.DirectionRatios == (0, 1, 0)
    assert solid.ExtrudedDirection.id() == 522 and solid.Depth == row["length"]

for capture in fixture["captures"]:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    report = model.by_id(1721)
    assert report.is_a("IfcRelFillsElement") and report.RelatedBuildingElement.Tag == "o-u-master-door"
    for row in fixture["runs"]:
        check(model, row)
    first = fixture["runs"][0]
    axis = model.by_id(first["axis"])
    original = axis.RefDirection
    axis.RefDirection = model.by_id(522)
    try:
        try:
            check(model, first)
        except AssertionError:
            pass
        else:
            raise AssertionError("foreign sweep reference direction accepted")
    finally:
        axis.RefDirection = original
    print(capture["path"], "opening boundary and both sweep frames passed")
