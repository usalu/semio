#!/usr/bin/env python3
"""🏷️ Verify the four original Tags in retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rows=[]
 for n in (3553,3561,3569,3577,3585):
  e=f.by_id(n)
  assert e.is_a("IfcAnnotation")
  elements=list(f.traverse(e.Representation))
  rows.append({"id":n,"name":e.Name,"object_type":e.ObjectType,"texts":[x.Literal for x in elements if x.is_a("IfcTextLiteralWithExtent")]})
 assert [e["object_type"] for e in rows]==["Tag"]*4+["TextNote"]
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-tag-cohort-v1","captures":[str(p.relative_to(root)) for p in paths],"annotations":results[0]}
(root/"house-tag-cohort.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
