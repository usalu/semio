"""📐 Verifies the authored IFC4 wall, filled opening and sweep quantity relationships."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).resolve().parent
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
models = []
lanes = [
    (4243, 4543, 30, {"IfcWall", "IfcWallStandardCase"}),
    (4543, 4713, 34, {"IfcDoor", "IfcWindow"}),
    (4713, 4748, 7, {"IfcMember"}),
]
for artifact in vectors["captures"]:
    p = root / artifact["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == artifact["sha256"]
    model = ifcopenshell.open(str(p))
    result = []
    for lo, hi, count, admitted in lanes:
        rows = []
        for n in range(lo, hi):
            entry = model.by_id(n)
            if not entry.is_a("IfcRelDefinesByProperties"):
                continue
            assert len(entry.RelatedObjects) == 1
            related = entry.RelatedObjects[0]
            assert related.is_a() in admitted, (entry.id(), related.is_a())
            quantity_set = entry.RelatingPropertyDefinition
            assert quantity_set.is_a("IfcElementQuantity")
            quantities = [[q.Name, q.is_a(), q[3]] for q in quantity_set.Quantities]
            rows.append([n, related.id(), related.Name, quantity_set.Name, quantities])
        assert len(rows) == count, (lo, hi, count, len(rows))
        result.append(rows)
    models.append(result)
expected = json.loads((root / "house-wall-opening-sweep-quantities.vectors.json").read_text())
assert all(result == expected for result in models)
print(json.dumps({"captures": len(models), "relationships": [len(rows) for rows in expected]}))
