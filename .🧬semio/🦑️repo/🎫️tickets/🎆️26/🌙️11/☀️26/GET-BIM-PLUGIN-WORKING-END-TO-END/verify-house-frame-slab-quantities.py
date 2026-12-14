"""🏛 Verifies IFC4 frame and slab quantities with IfcOpenShell."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).resolve().parent
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
models = []
lanes = [
    (4748, 4760, 2, {"IfcColumn", "IfcBeam"}),
    (4760, 4792, 4, {"IfcSlab"}),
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
expected = json.loads((root / "house-frame-slab-quantities.vectors.json").read_text())
assert all(result == expected for result in models)
print(json.dumps({"captures": len(models), "relationships": [len(rows) for rows in expected]}))
