import hashlib
import json
from pathlib import Path
import sys

import ifcopenshell

snapshot_path, *capture_paths = map(Path, sys.argv[1:])
snapshot = json.loads(snapshot_path.read_bytes())
assert hashlib.sha256(snapshot_path.read_bytes()).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
target_fields = {"Roof": ("roofs", "roof", "IfcRoof"), "Slab": ("slabs", "slab", "IfcSlab"), "Ceiling": ("ceilings", "ceiling", "IfcCovering")}
expected = []
for key, wall in snapshot["walls"].items():
    for constraint, (inventory, field, entity) in target_fields.items():
        if constraint in wall["top"]:
            target = wall["top"][constraint][field]
            assert target in snapshot[inventory]
            expected.append(("TopAttach", key, target, entity))
    if target := wall.get("base_slab"):
        assert target in snapshot["slabs"]
        expected.append(("BaseAttach", key, target, "IfcSlab"))
assert expected
for path in capture_paths:
    model = ifcopenshell.open(path)
    rows = sorted(model.by_type("IfcRelConnectsElements"), key=lambda row: row.id())
    actual = [
        (r.Description, r.RelatingElement.Tag, r.RelatedElement.Tag, r.RelatedElement.is_a())
        for r in rows if r.Description in {"TopAttach", "BaseAttach"}
    ]
    assert sorted(actual) == sorted(expected), (path, actual, expected)
    print(json.dumps({"capture": path.name, "attachments": len(actual), "source_order_matches": actual == expected, "wall_order": [a[1] for a in actual]}))
