"""🔄 Verify a captured IFC-frame quarter-revolve mesh against independent analytic and WebIFC observations."""
import json, math, sys
from pathlib import Path
mesh_path=Path(sys.argv[1])
m=json.loads(mesh_path.read_text(encoding="utf-8"))
positions=m["positions"]; indices=m["indices"]
assert positions and len(indices)%3==0
assert all(len(p)==3 and all(isinstance(v,(int,float)) and math.isfinite(v) for v in p) for p in positions)
assert all(isinstance(i,int) and 0<=i<len(positions) for i in indices)
low=[min(p[k] for p in positions) for k in range(3)]
high=[max(p[k] for p in positions) for k in range(3)]
for actual,expected in zip(low+high,[9,18,0.5,11,20.5,3]): assert abs(actual-expected)<1e-5,(low,high)
ids={};remap=[]
for p in positions:
 key=tuple(round(x/1e-6) for x in p)
 if key not in ids: ids[key]=len(ids)
 remap.append(ids[key])
edges={};volume=0.;start_cap=0.;end_cap=0.
for at in range(0,len(indices),3):
 tri=indices[at:at+3];a,b,c=[positions[i] for i in tri]
 for i in range(3):
  u,v=remap[tri[i]],remap[tri[(i+1)%3]]
  assert u!=v
  key=(min(u,v),max(u,v));count,direction=edges.get(key,(0,0));edges[key]=(count+1,direction+(1 if u<v else -1))
 normal=((b[1]-a[1])*(c[2]-a[2])-(b[2]-a[2])*(c[1]-a[1]),(b[2]-a[2])*(c[0]-a[0])-(b[0]-a[0])*(c[2]-a[2]),(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]))
 volume+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6
 if all(abs(p[2]-3)<1e-6 for p in (a,b,c)): start_cap+=normal[2]/2
 if all(abs(p[1]-18)<1e-6 for p in (a,b,c)): end_cap-=normal[1]/2
assert all(count==2 and direction==0 for count,direction in edges.values()),"open or inconsistently wound mesh"
assert abs(start_cap-2)<1e-5 and abs(end_cap-2)<1e-5,(start_cap,end_cap)
ideal=2*math.pi
assert volume>0 and abs(volume-ideal)<=ideal*0.002,(volume,ideal)
assert abs(volume-6)<=ideal-6+ideal*0.002,(volume,"WebIFC coarse")
print(json.dumps({"mesh":str(mesh_path),"bounds":[low,high],"signedVolume":volume,"idealVolume":ideal,"webIfcVolume":6,"caps":[start_cap,end_cap],"uniqueEdges":len(edges),"status":"pass"}))
