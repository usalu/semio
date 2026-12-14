#!/usr/bin/env python3
"""🧪 Inspect raw retained IFC component meshes and engine results."""
import collections, json, math
from pathlib import Path
import ifcopenshell, ifcopenshell.geom
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
settings=ifcopenshell.geom.settings()
settings.set(settings.USE_WORLD_COORDS, False)
out=[]
for path in paths:
 f=ifcopenshell.open(str(path)); records=[]
 for row in (2169,2182,2194):
  product=f.by_id(row); reps=product.Representation.Representations
  sets=[x for x in f.traverse(product.Representation) if x.is_a("IfcTriangulatedFaceSet")]
  mesh=sets[0]; p=[tuple(map(float,x)) for x in mesh.Coordinates.CoordList]; tri=[tuple(int(i)-1 for i in x) for x in mesh.CoordIndex]
  edges=collections.Counter(); orient=collections.Counter(); degenerate=0; volume=0.0
  for a,b,c in tri:
   for x,y in ((a,b),(b,c),(c,a)): edges[tuple(sorted((x,y)))]+=1;orient[(x,y)]+=1
   u=[p[b][k]-p[a][k] for k in range(3)];v=[p[c][k]-p[a][k] for k in range(3)]
   cross=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]);degenerate+=sum(z*z for z in cross)<1e-20
   volume+=(p[a][0]*(p[b][1]*p[c][2]-p[b][2]*p[c][1])+p[a][1]*(p[b][2]*p[c][0]-p[b][0]*p[c][2])+p[a][2]*(p[b][0]*p[c][1]-p[b][1]*p[c][0]))/6
  bad=sum(1 for (a,b),n in edges.items() if n==2 and (orient[(a,b)]!=1 or orient[(b,a)]!=1))
  try: owner=ifcopenshell.geom.create_shape(settings,product); engine=owner.geometry; nv=len(engine.verts)//3; error=None
  except Exception as exc: nv=None;error=str(exc)
  records.append({"id":row,"name":product.Name,"shape":[[r.RepresentationIdentifier,r.RepresentationType] for r in reps],"set":mesh.id(),"closed":mesh.Closed,"vertices":len(p),"faces":len(tri),"boundary_edges":sum(n==1 for n in edges.values()),"nonmanifold_edges":sum(n>2 for n in edges.values()),"winding_conflicts":bad,"degenerate_faces":degenerate,"signed_volume":volume,"engine_vertices":nv,"engine_error":error})
 out.append(records)
(root/"house-bed-mesh-diagnostic.vectors.json").write_text(json.dumps({"captures":[str(p.relative_to(root)) for p in paths],"results":out},indent=2)+"\n")
print(json.dumps(out))
