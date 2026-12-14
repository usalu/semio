#!/usr/bin/env python3
"""📍️ Check original opening positions with IfcOpenShell."""
from pathlib import Path
import hashlib,json
import ifcopenshell
r = Path(__file__).parent
v = json.loads((r / "ifc-opening-point3-vectors.json").read_text())
p = r / "🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc"
assert hashlib.sha256(p.read_bytes()).hexdigest() == v["sha256"]
d = ifcopenshell.open(str(p))
for case in v["points"]:
    row = d.by_id(case["id"])
    assert row.is_a("IfcCartesianPoint") and list(row.Coordinates) == case["xyz"]
print("verified",len(v["points"]),"opening positions")
