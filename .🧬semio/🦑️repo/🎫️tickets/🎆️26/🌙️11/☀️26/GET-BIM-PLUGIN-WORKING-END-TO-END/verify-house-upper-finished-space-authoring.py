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
    for n in range(5461, 5517):
        rel = model.by_id(n)
        if not rel.is_a("IfcRelDefinesByProperties"):
            continue
        assert len(rel.RelatedObjects) == 1
        wall = rel.RelatedObjects[0]
        assert wall.is_a("IfcSpace")
        ps = rel.RelatingPropertyDefinition
        assert ps.is_a("IfcPropertySet")
        result.append([n,wall.id(),wall.GlobalId,wall.Name,ps.Name,[[x.Name,x.NominalValue.is_a(),x.NominalValue.wrappedValue] for x in ps.HasProperties]])
    assert len({record[1] for record in result}) == 7 and result[-1][0] == 5516, result
    rows.append(result)
assert len(rows) == 2 and rows[0] == rows[1]
print(json.dumps(rows[0],ensure_ascii=False))
