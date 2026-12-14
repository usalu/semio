#!/usr/bin/env python3
"""🔗️ Check the West opening relationship vectors with IfcOpenShell."""
from pathlib import Path
import hashlib, json
import ifcopenshell
root = Path(__file__).parent
v = json.loads((root / "ifc-west-opening-link-vectors.json").read_text())
p = root / "🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc"
assert hashlib.sha256(p.read_bytes()).hexdigest() == v["sha256"]
doc = ifcopenshell.open(str(p))
for case in v["relations"]:
    row = doc.by_id(case["id"])
    assert row.is_a().upper() == case["type"] and row.GlobalId == case["guid"]
    assert [row[4].id(), row[5].id()] == case["refs"]
print("verified", len(v["relations"]), "opening relationships")
