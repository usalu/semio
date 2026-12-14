import hashlib
import json
import sys
from pathlib import Path
import ifcopenshell

root = Path(sys.argv[1])
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
rows = []
for artifact in vectors["captures"]:
    p = root / artifact["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == artifact["sha256"]
    model = ifcopenshell.open(str(p))
    result = []
    for n in (5372,5375,5378,5381,5384,5387,5390):
        rel = model.by_id(n)
        assert rel.is_a("IfcRelDefinesByProperties")
        assert len(rel.RelatedObjects) == 1
        wall = rel.RelatedObjects[0]
        assert wall.is_a() in ("IfcStair", "IfcRailing", "IfcRamp")
        ps = rel.RelatingPropertyDefinition
        assert ps.is_a("IfcPropertySet")
        result.append([n,wall.id(),wall.GlobalId,wall.Name,ps.Name,[[x.Name,x.NominalValue.is_a(),x.NominalValue.wrappedValue] for x in ps.HasProperties]])
    rows.append(result)
assert len(rows) == 2 and rows[0] == rows[1]
print(json.dumps(rows[0],ensure_ascii=False))
