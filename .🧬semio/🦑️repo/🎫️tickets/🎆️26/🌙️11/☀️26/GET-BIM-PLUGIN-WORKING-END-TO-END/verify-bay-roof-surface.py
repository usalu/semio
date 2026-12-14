import sys,json,os,math,ifcopenshell,ifcopenshell.geom
from shapely.geometry import Polygon, box, LineString
from shapely.ops import unary_union
t=sys.argv[1]
snapshot=json.load(open(os.path.join(os.getcwd(),"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")))
roof=snapshot["roofs"]["rf-bay"]["footprint"]
assert len(roof)==3 and roof[0]["bulge"]==roof[1]["bulge"]==0 and roof[2]["bulge"]>0
a=roof[2]["point"]; z=roof[0]["point"]; b=roof[2]["bulge"]; dx=z["x"]-a["x"]; dy=z["y"]-a["y"]
assert abs(dx)<1e-12 and dy>0
factor=(1-b*b)/(4*b); center=((a["x"]+z["x"])/2-dy*factor,(a["y"]+z["y"])/2+dx*factor)
radius=math.hypot(dx,dy)*(1+b*b)/(4*b)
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
 own=data["1.03"][1]; other=data["2.01"][1]
 diff=own.difference(other); print("parts",diff.geom_type,diff.area,diff.bounds)
 parts=list(diff.geoms) if diff.geom_type=="MultiPolygon" else [diff]
 for part in parts:
  if part.area<=1e-4:continue
  x0,y0,x1,y1=part.bounds; y=(y0+y1)/2
  spans=part.intersection(LineString([(x0-1,y),(x1+1,y)]))
  lines=list(spans.geoms) if spans.geom_type=="MultiLineString" else [spans]
  lines=[line for line in lines if line.geom_type=="LineString"]
  line=max(lines,key=lambda s:s.length); at=line.interpolate(0.5,normalized=True)
  local=(at.x-6,at.y-9)
  radial=radius-math.hypot(local[0]-center[0],local[1]-center[1])
  assert local[0]>a["x"]+1e-7 and radial>1e-7
  assert not data["sl-a"][1].covers(at) and data["rf-bay:layer0"][1].covers(at)
  print("part",round(part.area,9),"local sample",tuple(round(v,9) for v in local),"authored arc radial margin",round(radial,9))
