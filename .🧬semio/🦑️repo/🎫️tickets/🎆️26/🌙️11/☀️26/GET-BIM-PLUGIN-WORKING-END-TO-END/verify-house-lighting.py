#!/usr/bin/env python3
"""💡 Validate both Lighting occurrences in retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell, ifcopenshell.util.element as element
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
rows=[]
for path in paths:
 f=ifcopenshell.open(str(path)); result=[]
 for n in (2266,2274):
  e=f.by_id(n); t=element.get_type(e)
  mesh=[x for x in f.traverse(e.Representation) if x.is_a("IfcTriangulatedFaceSet")]
  assert t and t.id()==2258 and len(mesh)==1
  assert (len(mesh[0].Coordinates.CoordList),len(mesh[0].CoordIndex))==(16,24)
  result.append({"id":n,"class":e.is_a(),"name":e.Name,"type_id":t.id(),"mesh_id":mesh[0].id(),"vertices":16,"triangles":24})
 rel=f.by_id(2277)
 assert rel.is_a("IfcRelDefinesByProperties") and [x.id() for x in rel.RelatedObjects]==[2274]
 result.append({"id":2277,"set":rel.RelatingPropertyDefinition.Name,"properties":[[x.Name,str(x.NominalValue.wrappedValue)] for x in rel.RelatingPropertyDefinition.HasProperties]})
 rows.append(result)
assert rows[0]==rows[1]
out={"schema":"house-lighting-v1","captures":[str(p.relative_to(root)) for p in paths],"rows":rows[0]}
(root/"house-lighting.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
