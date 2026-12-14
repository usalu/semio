#!/usr/bin/env python3
"""📏️ Check exact historical material and point receipt work inputs."""
from pathlib import Path
import hashlib,json
import ifcopenshell
r=Path(__file__).parent
v=json.loads((r/"ifc-basement-receipt-work-vectors.json").read_text())
p=r/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc"
assert hashlib.sha256(p.read_bytes()).hexdigest()==v["sha256"]
d=ifcopenshell.open(str(p))
m=d.by_id(v["material"])
assert m.is_a("IfcMaterialLayerSetUsage") and m.OffsetFromReferenceLine==v["materialOffset"]
assert 5+16+len(str(m.OffsetFromReferenceLine).lstrip("-").replace(".",""))==v["baseWork"]
total=v["baseWork"]
for point,expected in zip(v["points"],v["cumulative"]):
 row=d.by_id(point["id"])
 assert row.is_a("IfcCartesianPoint") and list(row.Coordinates)==point["coords"]
 work=3+sum(len(str(x).lstrip("-").replace(".","")) for x in row.Coordinates)
 assert work==point["work"]
 total+=work
 assert total==expected
assert v["cumulative"][1] < v["turnCap"] < v["cumulative"][2]
print("verified historical coefficient extents and two-point threshold")
