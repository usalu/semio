from hashlib import sha256
from pathlib import Path
import json, math
import ifcopenshell
import numpy as np
from shapely.geometry import LineString, Point, Polygon
from ifcopenshell.util.placement import get_local_placement

ticket=Path(__file__).parent
manifest=json.loads((ticket/"ground-bay-history.vectors.json").read_text())
model=json.loads(Path(json.loads((ticket/"house-zone-and-wall-frontier.vectors.json").read_text())["source"]).read_text())
seen=[]
for cap in manifest["captures"]:
    path=ticket/cap["path"]
    assert sha256(path.read_bytes()).hexdigest()==cap["sha256"]
    source=ifcopenshell.open(str(path))
    results=[]
    for wall_key, expected_rows in [("w-g-east-1",(5180,5181,5182)),("w-g-east-2",(5183,5184,5185))]:
        wall=model["walls"][wall_key]
        axis=wall["axis"]["Line"]
        a=np.array([axis["start"]["x"],axis["start"]["y"]])
        b=np.array([axis["end"]["x"],axis["end"]["y"]])
        thickness=sum(x["thickness"] for x in model["wall_types"][wall["wall_type"]]["layers"])
        tangent=(b-a)/np.linalg.norm(b-a)
        normal=np.array([-tangent[1],tangent[0]])
        face=a+(b-a)*0.2+normal*thickness/2
        band=LineString([a,b]).buffer(thickness/2,cap_style=2)
        product=next(w for w in source.by_type("IfcWall") if w.Tag==wall_key)
        rel=next(r for r in source.by_type("IfcRelDefinesByProperties") if product in r.RelatedObjects and getattr(r.RelatingPropertyDefinition,"Name",None)=="Semio_Authoring")
        assert (rel.RelatingPropertyDefinition.HasProperties[0].id(),rel.RelatingPropertyDefinition.id(),rel.id())==expected_rows
        for room_name in ("sp-g4","sp-g5"):
            room=next(s for s in source.by_type("IfcSpace") if s.ObjectType==room_name)
            ring=[np.array(p.Coordinates[:2]) for p in room.Representation.Representations[0].Items[0].SweptArea.OuterCurve.Points][:-1]
            poly=Polygon(ring)
            edges=[(i,x,y,np.linalg.norm(y-x)) for i,(x,y) in enumerate(zip(ring,ring[1:]+ring[:1])) if np.linalg.norm(y-x)>=1e-4]
            i,start,end,length=min(edges,key=lambda v:np.linalg.norm((v[1]+v[2])/2-face))
            direction=(end-start)/length; outward=np.array([direction[1],-direction[0]])
            prev=(start-ring[(i-1)%len(ring)]);prev/=np.linalg.norm(prev)
            nxt=(ring[(i+2)%len(ring)]-end);nxt/=np.linalg.norm(nxt)
            corner=min(np.linalg.norm(direction-prev),np.linalg.norm(direction-nxt))
            n=max(1,math.ceil(length/.5))
            status=[]
            for j in range(n):
                p=start+(end-start)*(j+.5)/n
                status.append((bool(band.contains(Point(p+.002*outward))),bool(not poly.covers(Point(p+(thickness+.002)*outward)))))
            depth=room.Representation.Representations[0].Items[0].Depth
            openings=[v for v in model["openings"].values() if v["host"]==wall_key]
            area=sum(model["window_types"][v["kind"]["Window"]["window_type"]]["width"]*model["window_types"][v["kind"]["Window"]["window_type"]]["height"] for v in openings)
            result=(wall_key,room_name,i,tuple(start),tuple(end),round(float(length),8),round(float(corner),8),n,tuple(status),depth,area,round(float(length*depth-area),8))
            print(cap["path"],result)
            results.append(result)
    seen.append(results)
assert len(seen)==2 and seen[0]==seen[1]

for key,edge,expected_length in [("w-g-east-1",1,0.91054281),("w-g-east-2",904,0.99304281)]:
    result=next(row for row in seen[0] if row[0]==key and row[1]=="sp-g4")
    assert result[2]==edge and result[5]==expected_length and result[6]>1e-5
    assert result[7]==2 and all(a and b for a,b in result[8]) and result[11]>0.8
