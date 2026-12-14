#!/usr/bin/env python3
"""🏠 Verify roof aggregation and layer materials in two retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell, ifcopenshell.util.element as element
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rows=[]
 for n in (4124,4125):
  rel=f.by_id(n)
  assert rel.is_a("IfcRelAggregates") and rel.RelatingObject.is_a("IfcRoof")
  layers=[]
  for e in rel.RelatedObjects:
   m=element.get_material(e)
   assert m and m.is_a("IfcMaterial")
   layers.append({"id":e.id(),"name":e.Name,"material_id":m.id(),"material":m.Name})
  rows.append({"id":n,"roof":rel.RelatingObject.id(),"name":rel.RelatingObject.Name,"layers":layers})
 assert [len(x["layers"]) for x in rows]==[3,5]
 assert [[e["material_id"] for e in x["layers"]] for x in rows]==[[150,138,234],[222,234,150,138,186]]
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-roof-aggregates-v1","captures":[str(p.relative_to(root)) for p in paths],"aggregates":results[0]}
(root/"house-roof-aggregates.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
