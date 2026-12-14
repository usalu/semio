#!/usr/bin/env python3
"""🧭️ Verify original first-opening direction, axis and placement."""
from pathlib import Path
import hashlib,json
import ifcopenshell
r=Path(__file__).parent
v=json.loads((r/"ifc-first-opening-axis-vectors.json").read_text())
p=r/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc"
assert hashlib.sha256(p.read_bytes()).hexdigest()==v["sha256"]
d=ifcopenshell.open(str(p))
direction=d.by_id(v["direction"])
assert direction.is_a("IfcDirection") and list(direction.DirectionRatios)==v["vector"]
assert not any(row.id()<direction.id() and list(row.DirectionRatios)==v["vector"] for row in d.by_type("IfcDirection"))
a=d.by_id(v["axis"])
assert a.is_a("IfcAxis2Placement3D") and [a.Location.id(),a.Axis.id(),a.RefDirection.id()]==[v["point"],v["up"],v["direction"]]
pl=d.by_id(v["placement"])
assert pl.is_a("IfcLocalPlacement") and [pl.PlacementRelTo.id(),pl.RelativePlacement.id()]==[v["host"],v["axis"]]
print("verified first opening direction, axis and host placement")
