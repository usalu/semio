from pathlib import Path
import json, math
from shapely.geometry import LineString, Point, Polygon
ticket=Path(__file__).parent
source=json.loads((ticket/"house-zone-and-wall-frontier.vectors.json").read_text())["source"]
model=json.loads(Path(source).read_text())
keys=sorted(model["walls"])[:4]
ring=[(0.17,7.83),(0.17,0.17),(9.83,0.17),(9.83,7.83)]
room=Polygon(ring)
earlier=[]
for ordinal,key in enumerate(keys):
    wall=model["walls"][key]
    layers=model["wall_types"][wall["wall_type"]]["layers"]
    thickness=sum(layer["thickness"] for layer in layers)
    assert wall["phase"]=="New" and all(layer["thickness"]>0 and model["materials"][layer["material"]]["conductivity"]>0 for layer in layers)
    axis=wall["axis"]["Line"]
    line=LineString([(axis["start"]["x"],axis["start"]["y"]),(axis["end"]["x"],axis["end"]["y"])])
    band=line.buffer(thickness/2,cap_style=2)
    found=[]
    for i,a in enumerate(ring):
        b=ring[(i+1)%4]
        dx,dy=b[0]-a[0],b[1]-a[1]
        length=math.hypot(dx,dy)
        n=math.ceil(length/0.5)
        t=(n//2+0.5)/n
        nx,ny=dy/length,-dx/length
        p=(a[0]+dx*t,a[1]+dy*t)
        near=Point(p[0]+nx*0.002,p[1]+ny*0.002)
        far=Point(p[0]+nx*(thickness+0.002),p[1]+ny*(thickness+0.002))
        if band.contains(near) and not room.covers(far): found.append((near,far))
    assert len(found)==1,(key,found)
    near,far=found[0]
    assert all(not other.contains(near) for other in earlier)
    earlier.append(band)
    print(ordinal,key,tuple(near.coords)[0],tuple(far.coords)[0])
