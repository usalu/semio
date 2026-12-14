"""🪜 Checks authored circulation relationships with IfcOpenShell."""
import hashlib
import json
from pathlib import Path
import ifcopenshell
root = Path(__file__).resolve().parent
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
seen = []
for artifact in vectors["captures"]:
    p = root / artifact["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == artifact["sha256"]
    model = ifcopenshell.open(str(p))
    rows = []
    for i in range(4126, 4131):
        row = model.by_id(i)
        assert row.is_a("IfcRelAggregates")
        parent = row.RelatingObject
        parts = row.RelatedObjects
        rows.append([i, parent.id(), parent.is_a(), [[part.id(), part.is_a()] for part in parts]])
    seen.append(rows)
expected = json.loads((root / "house-circulation-relationships.vectors.json").read_text())
assert all(rows == expected for rows in seen)
print(json.dumps({"captures": len(seen), "relationships": len(expected)}))
