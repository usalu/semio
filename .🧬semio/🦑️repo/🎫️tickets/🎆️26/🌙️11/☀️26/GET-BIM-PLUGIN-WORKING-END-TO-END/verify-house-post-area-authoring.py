import hashlib
import json
import sys
from pathlib import Path
import ifcopenshell

root = Path(sys.argv[1])
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
from collections import Counter

history = []
for artifact in vectors["captures"]:
    p = root / artifact["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == artifact["sha256"]
    model = ifcopenshell.open(str(p))
    classes = Counter()
    groups = []
    for n in range(5556, 6041):
        row = model.by_id(n)
        classes[row.is_a()] += 1
        if row.is_a("IfcRelDefinesByProperties"):
            group = row.RelatingPropertyDefinition
            groups.append([n, group.Name, [(item.id(), item.is_a(), getattr(item, "Name", None)) for item in row.RelatedObjects]])
        elif row.is_a("IfcRelDefinesByTemplate"):
            group = row.RelatingTemplate
            groups.append([n, group.Name, [(item.id(), item.is_a(), getattr(item, "Name", None)) for item in row.RelatedPropertySets]])
    history.append({"classes": classes, "groups": groups})
assert len(history) == 2 and history[0] == history[1]
print(json.dumps(history[0], ensure_ascii=False))
