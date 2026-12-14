#!/usr/bin/env python3
"""🏘️ Validate Zone assignment rows in two retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
expected=[(3356,3360,[3251,3276,3289,3302]),(3361,3365,[3314,3326,3338,3350]),(3366,3370,[2328,2335,3243,3263])]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rows=[]
 for zid,rid,members in expected:
  zone=f.by_id(zid); rel=f.by_id(rid)
  assert zone.is_a("IfcZone") and rel.is_a("IfcRelAssignsToGroup")
  assert rel.RelatingGroup.id()==zid and [e.id() for e in rel.RelatedObjects]==members
  rows.append({"id":zid,"name":zone.Name,"relation":rid,"members":members})
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-zone-occurrences-v1","captures":[str(p.relative_to(root)) for p in paths],"zones":results[0]}
(root/"house-zone-occurrences.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
