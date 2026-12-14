#!/usr/bin/env python3
"""🦴 Verify the thirty ordered analytical walls in retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rel=f.by_id(4115)
 members=sorted((e for e in rel.RelatedObjects),key=lambda e:e.id())[6:]
 assert len(members)==30
 rows=[]
 for e in members:
  assert e.is_a("IfcStructuralSurfaceMember")
  curves=[x for x in f.traverse(e.Representation) if x.is_a("IfcPolyline")]
  assert len(curves)==1
  rows.append({"id":e.id(),"name":e.Name,"vertices":len(curves[0].Points)})
 assert [x["vertices"] for x in rows].count(130)==3
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-analytical-walls-v1","captures":[str(p.relative_to(root)) for p in paths],"members":results[0]}
(root/"house-analytical-walls.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
