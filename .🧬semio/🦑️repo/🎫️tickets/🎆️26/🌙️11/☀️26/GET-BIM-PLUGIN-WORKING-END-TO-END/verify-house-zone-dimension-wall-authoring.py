"""🏠 Verifies IFC4 Zone and Dimension quantities and subsequent authoring using IfcOpenShell."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).resolve().parent
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
lanes = [
    ("zones", 5083, 5107, 3),
    ("dimensions", 5107, 5122, 5),
    ("storey authoring", 5122, 5134, 4),
    ("attic walls", 5134, 5146, 4),
    ("Bay and east walls", 5146, 5158, 3),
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
            definition = entry.RelatingPropertyDefinition
            if definition.is_a("IfcElementQuantity"):
                values = [[q.Name, q.is_a(), q[3]] for q in definition.Quantities]
            else:
                assert definition.is_a("IfcPropertySet")
                values = [[p.Name, p.NominalValue.is_a(), p.NominalValue.wrappedValue] for p in definition.HasProperties]
            rows.append([n, related.id(), related.is_a(), related.Name, definition.Name, values])
        assert len(rows) == count, (family, count, len(rows))
        result[family] = rows
    models.append(result)
expected = json.loads((root / "house-zone-dimension-wall-authoring.vectors.json").read_text())
assert all(result == expected for result in models)
print(json.dumps({"captures": len(models), "relationships": {key: len(rows) for key, rows in expected.items()}}))
