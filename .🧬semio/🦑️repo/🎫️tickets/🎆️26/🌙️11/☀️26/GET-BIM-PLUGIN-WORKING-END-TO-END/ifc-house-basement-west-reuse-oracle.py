#!/usr/bin/env python3
"""🏠 Check historical Basement West point reuse without changing captures."""
from pathlib import Path
import hashlib
import json
import ifcopenshell
root = Path(__file__).parent
source = json.loads((root / "bim-bay-arc-fixture.json").read_text())["source"]
raw = Path(source).read_bytes()
assert hashlib.sha256(raw).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
snapshot = json.loads(raw)
assert sorted(snapshot["walls"], key=lambda value: value.encode()).index("w-b-west") == 10
captures = json.loads((root / "ifc-house-body-order-vectors.json").read_text())["captures"]
def check(model):
    previous, outline, profile, body, axis, wall, usage = (model.by_id(i) for i in [676, 677, 678, 680, 681, 685, 686])
    assert previous.is_a("IfcMaterialLayerSetUsage")
    assert [point.id() for point in outline.Points] == [637, 649, 650, 638, 637]
    assert all(point.id() < previous.id() for point in outline.Points)
    assert profile.OuterCurve.id() == outline.id() and body.SweptArea.id() == profile.id()
    assert body.ExtrudedDirection.id() == 522 and body.Depth == 2.6
    assert [point.id() for point in axis.Points] == [524, 468] and all(point.id() < previous.id() for point in axis.Points)
    assert wall.Tag == "w-b-west" and wall.Name == "Basement West" and wall.GlobalId == "2xeWM_YZnJsDWV3mr5NYi_"
    assert usage.ForLayerSet.id() == 265 and usage.OffsetFromReferenceLine == 0.185
for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    check(ifcopenshell.open(str(path)))
    for kind in ("reordered", "equal_coordinate_new_id"):
        model = ifcopenshell.open(str(path)); line = model.by_id(677); points = list(line.Points)
        if kind == "reordered": points[1], points[2] = points[2], points[1]
        else: points[1] = model.createIfcCartesianPoint(tuple(points[1].Coordinates))
        line.Points = points
        try: check(model)
        except AssertionError: continue
        raise AssertionError("accepted " + kind)
print(json.dumps({"ifcopenshell": ifcopenshell.version, "wall": "w-b-west", "ordinal": 10, "captures": len(captures), "negative_cases_per_capture": 2}))
