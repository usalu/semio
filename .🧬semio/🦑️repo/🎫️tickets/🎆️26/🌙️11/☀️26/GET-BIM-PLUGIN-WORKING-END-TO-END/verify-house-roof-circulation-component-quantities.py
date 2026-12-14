"""🏠 Verifies IFC4 roof through tray quantities using IfcOpenShell."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).resolve().parent
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
lanes = [
    ("roofs", 4792, 4822, 10),
    ("ceilings", 4822, 4842, 4),
    ("stair flights", 4842, 4854, 3),
    ("railings", 4854, 4870, 4),
    ("ramp", 4870, 4897, 6),
    ("components", 4897, 4957, 12),
    ("tray", 4957, 4963, 1),
]
models = []
for artifact in vectors["captures"]:
    p = root / artifact["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == artifact["sha256"]
    model = ifcopenshell.open(str(p))
    result = {}
    for family, start, end, count in lanes:
        rows = []
        for n in range(start, end):
            entry = model.by_id(n)
            if not entry.is_a("IfcRelDefinesByProperties"):
                continue
            assert len(entry.RelatedObjects) == 1
            related = entry.RelatedObjects[0]
            quantity_set = entry.RelatingPropertyDefinition
            assert quantity_set.is_a("IfcElementQuantity")
            quantities = [[q.Name, q.is_a(), q[3]] for q in quantity_set.Quantities]
            rows.append([n, related.id(), related.is_a(), related.Name, quantity_set.Name, quantities])
        assert len(rows) == count, (family, count, len(rows))
        result[family] = rows
    models.append(result)
expected = json.loads((root / "house-roof-circulation-component-quantities.vectors.json").read_text())
assert all(result == expected for result in models)
print(json.dumps({"captures": len(models), "relationships": {key: len(rows) for key, rows in expected.items()}}))
