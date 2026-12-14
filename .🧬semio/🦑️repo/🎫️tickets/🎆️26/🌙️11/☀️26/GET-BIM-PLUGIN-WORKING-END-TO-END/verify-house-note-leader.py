#!/usr/bin/env python3
"""📝 Verify note and leader annotations before the structural model."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rows=[]
 for n in (3585,3598):
  e=f.by_id(n)
  assert e.is_a("IfcAnnotation")
  es=list(f.traverse(e.Representation))
  rows.append({"id":n,"name":e.Name,"object_type":e.ObjectType,"polylines":sorted(x.id() for x in es if x.is_a("IfcPolyline")),"texts":[x.Literal for x in es if x.is_a("IfcTextLiteralWithExtent")]})
 assert rows[0]["object_type"]=="TextNote" and rows[1]["object_type"]=="Leader"
 model=f.by_id(3600);assert model.is_a("IfcStructuralAnalysisModel")
 results.append({"annotations":rows,"next":{"id":model.id(),"class":model.is_a(),"name":model.Name}})
assert results[0]==results[1]
out={"schema":"house-note-leader-v1","captures":[str(p.relative_to(root)) for p in paths],**results[0]}
(root/"house-note-leader.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
