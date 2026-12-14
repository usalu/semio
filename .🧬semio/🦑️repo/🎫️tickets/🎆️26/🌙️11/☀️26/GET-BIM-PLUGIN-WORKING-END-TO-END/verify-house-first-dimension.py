#!/usr/bin/env python3
"""📏 Verify the first Dimension annotation in retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); a=f.by_id(3434)
 assert a.is_a("IfcAnnotation")
 entities=list(f.traverse(a.Representation))
 lines=sorted(e.id() for e in entities if e.is_a("IfcPolyline"))
 texts=sorted(e.id() for e in entities if e.is_a("IfcTextLiteralWithExtent"))
 assert lines==[3403,3406,3409,3412,3415,3418,3421] and texts==[3426,3430]
 results.append({"id":a.id(),"class":a.is_a(),"name":a.Name,"lines":lines,"texts":[{"id":i,"literal":f.by_id(i).Literal} for i in texts]})
assert results[0]==results[1]
out={"schema":"house-first-dimension-v1","captures":[str(p.relative_to(root)) for p in paths],"annotation":results[0]}
(root/"house-first-dimension.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
