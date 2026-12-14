#!/usr/bin/env python3
"""🏷️ Verify wall and standard type assignments in retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rows=[]
 for n in range(4136,4161):
  rel=f.by_id(n)
  assert rel.is_a("IfcRelDefinesByType")
  rows.append({"id":n,"type_id":rel.RelatingType.id(),"type_class":rel.RelatingType.is_a(),"type_name":rel.RelatingType.Name,"products":[x.id() for x in rel.RelatedObjects]})
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-standard-type-assignments-v1","captures":[str(p.relative_to(root)) for p in paths],"rows":results[0]}
(root/"house-standard-type-assignments.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps({"wall":len(results[0][:6]),"standard":len(results[0][6:]),"last":results[0][-1]}))
