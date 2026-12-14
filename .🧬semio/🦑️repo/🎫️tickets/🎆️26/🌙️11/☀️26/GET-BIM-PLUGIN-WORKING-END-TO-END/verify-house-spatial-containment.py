"""🧭 Verifies authored containment host membership using IfcOpenShell."""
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
    hosts = []
    for i in range(4131, 4136):
        rel = model.by_id(i)
        assert rel.is_a("IfcRelContainedInSpatialStructure")
        host = rel.RelatingStructure
        members = [product.id() for product in rel.RelatedElements]
        assert members == sorted(members) and len(members) == len(set(members))
        hosts.append({"row": i, "host": host.id(), "name": host.Name, "members": members})
    members = [member for host in hosts for member in host["members"]]
    assert len(members) == 115 and len(set(members)) == 115
    models.append(hosts)
expected = json.loads((root / "house-spatial-containment.vectors.json").read_text())
assert all(hosts == expected for hosts in models)
print(json.dumps({"captures": len(models), "hosts": len(expected), "members": sum(len(host["members"]) for host in expected)}))
