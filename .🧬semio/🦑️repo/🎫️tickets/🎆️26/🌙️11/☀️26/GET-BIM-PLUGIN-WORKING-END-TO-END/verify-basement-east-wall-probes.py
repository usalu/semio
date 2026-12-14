from pathlib import Path
import math,json,ifcopenshell
from shapely.geometry import Polygon, Point, LineString
ticket=Path(__file__).parent
source=json.loads((ticket/"house-zone-and-wall-frontier.vectors.json").read_text())["source"]
m=json.loads(Path(source).read_text()); keys=sorted(m["walls"])
for capture in json.loads((ticket/"ground-bay-history.vectors.json").read_text())["captures"]:
 f=ifcopenshell.open(str(ticket/capture["path"]))
 room=next(s for s in f.by_type("IfcSpace") if s.ObjectType=="sp-b2")
 ring=[p.Coordinates[:2] for p in room.Representation.Representations[0].Items[0].SweptArea.OuterCurve.Points][:-1]
 poly=Polygon(ring); pairs=list(zip(ring,ring[1:]+ring[:1]))
 for ordinal in (5,6):
  key=keys[ordinal];wall=m["walls"][key];axis=wall["axis"]["Line"]
  assert wall["phase"]=="Existing" and not any(o["host"]==key for o in m["openings"].values())
  thick=sum(x["thickness"] for x in m["wall_types"][wall["wall_type"]]["layers"])
  a,b=axis["start"],axis["end"];dx=b["x"]-a["x"];dy=b["y"]-a["y"];ln=math.hypot(dx,dy)
  ref=((a["x"]+b["x"])/2-dy/ln*thick/2,(a["y"]+b["y"])/2+dx/ln*thick/2)
  candidates=[(math.hypot((u[0]+v[0])/2-ref[0],(u[1]+v[1])/2-ref[1]),u,v) for u,v in pairs if math.dist(u,v)>=1e-6]
  dist,u,v=min(candidates,key=lambda x:x[0]); dx=v[0]-u[0];dy=v[1]-u[1];ln=math.hypot(dx,dy)
  count=math.ceil(ln/0.5);t=(count//2+0.5)/count; normal=(dy/ln,-dx/ln)
  p=(u[0]+dx*t,u[1]+dy*t); near=(p[0]+normal[0]*0.002,p[1]+normal[1]*0.002);far=(p[0]+normal[0]*(thick+0.002),p[1]+normal[1]*(thick+0.002))
  band=LineString([(a["x"],a["y"]),(b["x"],b["y"])]).buffer(thick/2,cap_style=2)
  assert band.contains(Point(near)) and not poly.contains(Point(far)),(key,near,far)
  print(capture["path"],ordinal,key,"candidate distance",dist,"near",near,"far",far)
