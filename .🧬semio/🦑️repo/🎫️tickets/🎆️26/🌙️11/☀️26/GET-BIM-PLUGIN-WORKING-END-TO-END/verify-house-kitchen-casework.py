#!/usr/bin/env python3
"""🍽 Verify Kitchen casework across the retained IFC4 captures."""
import json
from pathlib import Path
import ifcopenshell, ifcopenshell.util.element as element
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
rows=[]
for path in paths:
 f=ifcopenshell.open(str(path)); e=f.by_id(2250); t=element.get_type(e)
 mesh=[x for x in f.traverse(e.Representation) if x.is_a("IfcTriangulatedFaceSet")]
 assert e.is_a("IfcBuildingElementProxy") and t and t.id()==2242 and len(mesh)==1
 assert (len(mesh[0].Coordinates.CoordList),len(mesh[0].CoordIndex))==(14,24)
 rel=f.by_id(2253)
 assert rel.is_a("IfcRelDefinesByProperties") and [x.id() for x in rel.RelatedObjects]==[2250]
 rows.append({"id":e.id(),"class":e.is_a(),"name":e.Name,"type_id":t.id(),"mesh_id":mesh[0].id(),"vertices":14,"triangles":24,"override_relation":rel.id(),"property_set":rel.RelatingPropertyDefinition.Name,"properties":[[x.Name,str(x.NominalValue.wrappedValue)] for x in rel.RelatingPropertyDefinition.HasProperties]})
assert rows[0]==rows[1]
out={"schema":"house-kitchen-casework-v1","captures":[str(p.relative_to(root)) for p in paths],"row":rows[0]}
(root/"house-kitchen-casework.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
