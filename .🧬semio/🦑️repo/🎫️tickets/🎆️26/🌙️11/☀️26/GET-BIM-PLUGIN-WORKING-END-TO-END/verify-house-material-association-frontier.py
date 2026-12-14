#!/usr/bin/env python3
"""🧱 Compare material association frontier in retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rows=[]
 for n in range(4169,4227):
  rel=f.by_id(n)
  assert rel.is_a("IfcRelAssociatesMaterial")
  rows.append({"id":n,"material_id":rel.RelatingMaterial.id(),"material_class":rel.RelatingMaterial.is_a(),"products":[x.id() for x in rel.RelatedObjects]})
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-material-association-frontier-v1","captures":[str(p.relative_to(root)) for p in paths],"rows":results[0]}
(root/"house-material-association-frontier.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps({"count":len(results[0]),"first":results[0][0],"last":results[0][-1]}))
