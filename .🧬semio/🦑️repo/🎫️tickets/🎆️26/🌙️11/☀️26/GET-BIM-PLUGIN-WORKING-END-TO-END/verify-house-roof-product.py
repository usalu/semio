"""🏠️ Verify source identity and placement of retained IFC roof occurrences."""
import hashlib
import json
from pathlib import Path

import ifcopenshell

root = Path(__file__).parent
vectors = json.loads((root / "house-roof-product-vectors.json").read_text())
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]

def check(model, case):
    roof = model.by_id(case["id"])
    placement = model.by_id(case["placement"])
    assert roof.is_a("IfcRoof") and roof.ObjectPlacement == placement
    assert (roof.Name, roof.Tag, roof.GlobalId, roof.PredefinedType) == (
        case["name"], case["tag"], case["guid"], case["kind"]
    )
    assert roof.OwnerHistory is None and roof.Representation is None
    assert placement.PlacementRelTo.id() == case["storey"]
    assert placement.RelativePlacement.id() == case["axis"]

for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    for case in vectors["cases"]:
        check(model, case)
        roof = model.by_id(case["id"])
        roof.PredefinedType = "NOTDEFINED"
        try:
            check(model, case)
        except AssertionError:
            pass
        else:
            raise AssertionError("roof oracle accepted a substituted predefined type")
        roof.PredefinedType = case["kind"]
    print(capture["path"], "roof placement, shape-less product, GUID and wrong-kind rejection passed")
