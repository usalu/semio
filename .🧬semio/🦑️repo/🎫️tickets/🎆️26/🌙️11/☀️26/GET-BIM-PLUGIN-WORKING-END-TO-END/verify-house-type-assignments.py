"""🏷️ Verifies source-ordered wall, standard, component and tray type relationships."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).resolve().parent
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
models = []
for artifact in vectors["captures"]:
    p = root / artifact["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == artifact["sha256"]
    model = ifcopenshell.open(str(p))
    result = []
    for i in range(4136, 4169):
        rel = model.by_id(i)
        assert rel.is_a("IfcRelDefinesByType")
        kind = rel.RelatingType
        rows = [product.id() for product in rel.RelatedObjects]
        assert rows and len(set(rows)) == len(rows)
        result.append([i, kind.id(), kind.Name, rows])
    models.append(result)
expected = json.loads((root / "house-type-assignments.vectors.json").read_text())
assert all(result == expected for result in models)
print(json.dumps({"captures": len(models), "relationships": len(expected)}))
