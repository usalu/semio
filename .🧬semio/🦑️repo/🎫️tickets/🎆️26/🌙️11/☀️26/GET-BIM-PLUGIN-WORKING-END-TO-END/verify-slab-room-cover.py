import sys,json,os,ifcopenshell,ifcopenshell.geom
from shapely.geometry import Polygon, box
from shapely.ops import unary_union
t=sys.argv[1]
caps=json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]
for c in caps:
 m=ifcopenshell.open(os.path.join(t,c["path"]))
 settings=ifcopenshell.geom.settings(); settings.set(settings.USE_WORLD_COORDS,True)
 print(c["path"])
 data={}
 for obj in [*m.by_type("IfcSpace"),*m.by_type("IfcSlab")]:
  if not obj.Representation: continue
  try:
   shape=ifcopenshell.geom.create_shape(settings,obj); g=shape.geometry
   pts=list(zip(*[iter(g.verts)]*3)); f=list(zip(*[iter(g.faces)]*3))
   z=min(p[2] for p in pts)
   tri=[Polygon([pts[i][:2] for i in face]) for face in f if all(abs(pts[i][2]-z)<1e-6 for i in face)]
   poly=unary_union([p for p in tri if p.area>1e-10])
   if not poly.is_empty: data[getattr(obj,"Tag",None) or obj.Name]=(obj.is_a(),poly)
  except Exception as e: print(obj.is_a(),getattr(obj,"Tag",None),repr(e))
 for slab,rooms in [("sl-a",["2.01"]),("sl-b",["B.01","B.02"]),("sl-g",["0.01","0.02","0.04","0.05"]),("sl-u",["1.02","1.03","1.04"])]:
  p=data[slab][1]
  print(slab,[(k,round(data[k][1].difference(p).area,6),round(box(*data[k][1].bounds).difference(p).area,6),tuple(round(i,3) for i in data[k][1].bounds)) for k in rooms])
 for slab,own,lower in [("sl-a","2.01","1.02"),("sl-b","B.01",None),("sl-g","0.01","B.01"),("sl-u","1.02","0.02")]:
  r=data[own][1]; part=r if lower is None else r.intersection(data[lower][1])
  assert part.geom_type=="Polygon" and not len(part.interiors) and part.area>1e-4
  assert box(*r.bounds).difference(data[slab][1]).area<1e-8
  print("candidate",slab,own,lower,round(part.area,8))
