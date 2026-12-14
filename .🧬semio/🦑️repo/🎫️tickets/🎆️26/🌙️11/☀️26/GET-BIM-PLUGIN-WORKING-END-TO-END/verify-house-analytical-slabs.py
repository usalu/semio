#!/usr/bin/env python3
"""🦴 Verify the four analytical slab members in retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rows=[]
 for n in (3620,3630,3640,3650):
  e=f.by_id(n);assert e.is_a("IfcStructuralSurfaceMember")
  curves=[x for x in f.traverse(e.Representation) if x.is_a("IfcPolyline")]
  assert len(curves)==1
  rows.append({"id":n,"name":e.Name,"polyline":curves[0].id(),"points":len(curves[0].Points)})
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-analytical-slabs-v1","captures":[str(p.relative_to(root)) for p in paths],"members":results[0]}
(root/"house-analytical-slabs.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
