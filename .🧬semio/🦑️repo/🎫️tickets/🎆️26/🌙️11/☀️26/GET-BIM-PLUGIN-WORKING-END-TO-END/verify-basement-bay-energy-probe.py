from pathlib import Path
import math,json,ifcopenshell
from shapely.geometry import Polygon,Point
ticket=Path(__file__).parent
source=json.loads((ticket/"house-zone-and-wall-frontier.vectors.json").read_text())["source"]
m=json.loads(Path(source).read_text()); wall=m["walls"]["w-b-bay"]; a=wall["axis"]["Arc"]
dx=a["end"]["x"]-a["start"]["x"]; dy=a["end"]["y"]-a["start"]["y"]; k=(1-a["bulge"]**2)/(4*a["bulge"])
cx=(a["start"]["x"]+a["end"]["x"])/2-dy*k; cy=(a["start"]["y"]+a["end"]["y"])/2+dx*k
radius=math.hypot(a["start"]["x"]-cx,a["start"]["y"]-cy)
thickness=sum(layer["thickness"] for layer in m["wall_types"][wall["wall_type"]]["layers"])
ref=(cx+radius-thickness/2,cy)
assert not any(row["host"]=="w-b-bay" for row in m["openings"].values())
for capture in json.loads((ticket/"ground-bay-history.vectors.json").read_text())["captures"]:
 f=ifcopenshell.open(str(ticket/capture["path"]))
 room=next(s for s in f.by_type("IfcSpace") if s.ObjectType=="sp-b2")
 ring=[p.Coordinates[:2] for p in room.Representation.Representations[0].Items[0].SweptArea.OuterCurve.Points][:-1]
 poly=Polygon(ring); pairs=list(zip(ring,ring[1:]+ring[:1]))
 candidates=[(math.hypot((a[0]+b[0])/2-ref[0],(a[1]+b[1])/2-ref[1]),a,b) for a,b in pairs if math.dist(a,b)>=1e-6]
 dist,a,b=min(candidates,key=lambda x:x[0]); dx=b[0]-a[0];dy=b[1]-a[1];length=math.hypot(dx,dy)
 n=math.ceil(length/0.5); t=(n//2+0.5)/n; normal=(dy/length,-dx/length)
 p=(a[0]+dx*t,a[1]+dy*t)
 near=(p[0]+normal[0]*0.002,p[1]+normal[1]*0.002)
 far=(p[0]+normal[0]*(thickness+0.002),p[1]+normal[1]*(thickness+0.002))
 assert radius-thickness/2<math.dist(near,(cx,cy))<radius+thickness/2
 assert not poly.contains(Point(far))
 print(capture["path"],"candidate",dist,"near",near,"far",far)
