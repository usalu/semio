from pathlib import Path
import json, math
from shapely import affinity
from shapely.geometry import LineString, Polygon

cases=json.loads(Path(__file__).with_name("ifc-flat-wall-boundary-vectors.json").read_text())
for v in cases:
    (x0,y0),(x1,y1)=v["start"],v["end"]
    length=math.hypot(x1-x0,y1-y0)
    distance=v["offset"]
    sx,sy=-(y1-y0)/length*distance,(x1-x0)/length*distance
    cosine,sine=math.cos(v["rotation"]),math.sin(v["rotation"])
    tx,ty,tz=v["origin"]
    world=lambda x,y:(tx+cosine*x-sine*y,ty+sine*x+cosine*y)
    a=world(x0+sx,y0+sy); b=world(x1+sx,y1+sy)
    line=LineString([v["start"],v["end"]])
    shifted=line.offset_curve(distance) if distance else line
    observed=affinity.translate(affinity.rotate(shifted,v["rotation"],origin=(0,0),use_radians=True),xoff=tx,yoff=ty)
    for left,right in zip((a,b),observed.coords):
        assert math.dist(left,right)<1e-10,(v["id"],left,right)
    z0,z1=v["base"]+tz,v["top"]+tz
    boundary=((a[0],a[1],z0),(b[0],b[1],z0),(b[0],b[1],z1),(a[0],a[1],z1))
    assert len(boundary)==4 and all(math.isfinite(x) for pt in boundary for x in pt)
    planar=Polygon([(0,z0),(length,z0),(length,z1),(0,z1)])
    assert abs(planar.area-length*abs(z1-z0))<1e-10
print(f"{len(cases)} vectors agree with Shapely offsets and transforms")
