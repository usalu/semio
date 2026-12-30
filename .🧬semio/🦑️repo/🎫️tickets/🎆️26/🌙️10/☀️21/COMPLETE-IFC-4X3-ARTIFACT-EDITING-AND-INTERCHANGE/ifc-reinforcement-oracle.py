"""🧵 Probe the original reinforcement directrix and independent IFC solids."""
import hashlib, json, math, sys
from pathlib import Path
sys.path.insert(0,sys.argv[1])
import ifcopenshell, ifcopenshell.geom
from ifcopenshell.util.shape import get_volume
p=Path(sys.argv[2])
assert hashlib.sha256(p.read_bytes()).hexdigest()=="4ae0a9b011cd7b56d811afb49ff6aa469466c577ddb52f7ca2693183fa1c645a"
f=ifcopenshell.open(str(p)); curve=f.by_id(205); solid=f.by_id(206); pts=[tuple(map(float,x)) for x in curve.Points.CoordList]
def sub(a,b):return tuple(x-y for x,y in zip(a,b))
def add(a,b):return tuple(x+y for x,y in zip(a,b))
def mul(a,k):return tuple(x*k for x in a)
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def cross(a,b):return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def norm(a):return math.sqrt(dot(a,a))
def unit(a):return mul(a,1/norm(a))
records=[]
for seg in curve.Segments:
 ids=[int(x)-1 for x in seg.wrappedValue]; p0,pn=pts[ids[0]],pts[ids[-1]]
 if len(ids)==2:
  tangent=unit(sub(pn,p0)); records.append({"kind":"line","ids":[i+1 for i in ids],"start":tangent,"end":tangent,"length":norm(sub(pn,p0))})
 else:
  u,v=sub(pts[ids[1]],p0),sub(pn,p0);n=cross(u,v);n2=dot(n,n)
  offset=mul(add(mul(cross(v,n),dot(u,u)),mul(cross(n,u),dot(v,v))),1/(2*n2));center=add(p0,offset);axis=unit(n)
  t0=unit(cross(axis,sub(p0,center)));t1=unit(cross(axis,sub(pn,center)))
  records.append({"kind":"arc","ids":[i+1 for i in ids],"start":t0,"end":t1,"radius":norm(offset)})
joins=[]
for a,b in zip(records,records[1:]):
 joins.append({"from":a["ids"][-1],"to":b["ids"][0],"dot":dot(a["end"],b["start"]),"gap":norm(sub(pts[a["ids"][-1]-1],pts[b["ids"][0]-1]))})
# Nonadjacent lines 1→2 and 13→14 have overlapping z interval.
a,b=pts[0],pts[1];c,d=pts[12],pts[13]
z=-100.0
left=add(a,mul(sub(b,a),(z-a[2])/(b[2]-a[2])))
other=add(c,mul(sub(d,c),(z-c[2])/(d[2]-c[2])))
distance=norm(sub(left,other)); midpoint=mul(add(left,other),0.5)
def project(point,start,end):
 v=sub(end,start);t=dot(sub(point,start),v)/dot(v,v);return {"fraction":t,"distance":norm(sub(point,add(start,mul(v,t))))}
projections=[project(midpoint,a,b),project(midpoint,c,d)]
settings=ifcopenshell.geom.settings(); settings.set("mesher-linear-deflection",0.00002);settings.set("mesher-angular-deflection",0.06)
rows=[]
for id in [248,261,613]:
 try:
  result=ifcopenshell.geom.create_shape(settings,f.by_id(id));g=result.geometry
  rows.append({"id":id,"vertices":len(g.verts)//3,"triangles":len(g.faces)//3,"absoluteVolume":abs(get_volume(g))})
 except Exception as e:rows.append({"id":id,"error":str(e)})
print(json.dumps({"ifcopenshell":ifcopenshell.version,"radius":solid.Radius,"segments":records,"joins":joins,"crossSectionWitness":{"z":z,"lineA":left,"lineB":other,"centerDistance":distance,"diameter":2*solid.Radius,"midpointProjections":projections},"models":rows}))
