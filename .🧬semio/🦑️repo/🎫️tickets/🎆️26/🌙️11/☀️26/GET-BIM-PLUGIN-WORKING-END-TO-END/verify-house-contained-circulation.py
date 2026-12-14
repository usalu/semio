#!/usr/bin/env python3
"""🔗 Verify spatially contained stairs, railings and ramps in retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rows=[]
 for n in (4131,4132,4133,4134,4135):
  rel=f.by_id(n)
  assert rel.is_a("IfcRelContainedInSpatialStructure")
  rows.extend({"id":e.id(),"class":e.is_a(),"name":e.Name,"relation":n} for e in rel.RelatedElements if e.is_a("IfcStair") or e.is_a("IfcRailing") or e.is_a("IfcRamp"))
 assert sum(r["class"]=="IfcStair" for r in rows)==2
 assert sum(r["class"]=="IfcRailing" for r in rows)==4
 assert sum(r["class"]=="IfcRamp" for r in rows)==1
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-contained-circulation-v1","captures":[str(p.relative_to(root)) for p in paths],"occurrences":results[0]}
(root/"house-contained-circulation.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
