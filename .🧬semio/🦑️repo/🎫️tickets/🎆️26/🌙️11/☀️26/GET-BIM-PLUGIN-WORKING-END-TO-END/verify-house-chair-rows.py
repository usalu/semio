#!/usr/bin/env python3
"""🪑 Verify retained Chair products and override relationship."""
import json
from pathlib import Path
import ifcopenshell, ifcopenshell.util.element as element
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
all_rows=[]
for path in paths:
 f=ifcopenshell.open(str(path)); result=[]
 for i in (2207,2218):
  e=f.by_id(i); t=element.get_type(e)
  mesh=[x for x in f.traverse(e.Representation) if x.is_a("IfcTriangulatedFaceSet")]
  assert e.is_a("IfcFurniture") and t and t.id()==2199 and len(mesh)==1
  assert (len(mesh[0].Coordinates.CoordList),len(mesh[0].CoordIndex))==(42,72)
  result.append({"id":i,"name":e.Name,"type_id":t.id(),"mesh_id":mesh[0].id(),"vertices":42,"triangles":72})
 rel=f.by_id(2210)
 assert rel.is_a("IfcRelDefinesByProperties") and [x.id() for x in rel.RelatedObjects]==[2207]
 result.append({"id":2210,"class":rel.is_a(),"related":[x.id() for x in rel.RelatedObjects],"property_set_id":rel.RelatingPropertyDefinition.id(),"property_set_name":rel.RelatingPropertyDefinition.Name,"properties":[[x.Name,str(x.NominalValue.wrappedValue)] for x in rel.RelatingPropertyDefinition.HasProperties]})
 all_rows.append(result)
assert all_rows[0]==all_rows[1]
out={"schema":"house-chair-rows-v1","captures":[str(p.relative_to(root)) for p in paths],"rows":all_rows[0]}
(root/"house-chair-rows.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
