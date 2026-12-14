#!/usr/bin/env python3
"""🪑 Verify Table and WC in both retained IFC exports."""
import json
from pathlib import Path
import ifcopenshell, ifcopenshell.util.element as element
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rows=[]
 for n,tid in ((2290,2282),(2307,2299)):
  e=f.by_id(n); t=element.get_type(e)
  assert t and t.id()==tid
  mesh=[x for x in f.traverse(e.Representation) if x.is_a("IfcTriangulatedFaceSet")]
  assert len(mesh)==1
  overrides=[r for r in e.IsDefinedBy if r.is_a("IfcRelDefinesByProperties") and r.RelatingPropertyDefinition.Name=="Semio_ComponentOverrides"]
  rows.append({"id":n,"class":e.is_a(),"name":e.Name,"type_id":tid,"mesh_id":mesh[0].id(),"vertices":len(mesh[0].Coordinates.CoordList),"triangles":len(mesh[0].CoordIndex),"overrides":[{"id":r.id(),"properties":[[x.Name,str(x.NominalValue.wrappedValue)] for x in r.RelatingPropertyDefinition.HasProperties]} for r in overrides]})
 assert [x["id"] for x in rows[0]["overrides"]]==[2294] and not rows[1]["overrides"]
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-table-wc-v1","captures":[str(p.relative_to(root)) for p in paths],"rows":results[0]}
(root/"house-table-wc.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
