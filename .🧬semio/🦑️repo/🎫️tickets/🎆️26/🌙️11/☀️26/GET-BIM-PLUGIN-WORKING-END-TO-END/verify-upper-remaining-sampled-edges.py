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
    for wall_key, expected_rows in [("w-u-east-1",(5211,5212,5213)),("w-u-east-2",(5214,5215,5216)),("w-u-north",(5217,5218,5219)),("w-u-south",(5220,5221,5222)),("w-u-spine",(5223,5224,5225)),("w-u-west",(5226,5227,5228))]:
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
        if wall_key=="w-g-wc":
            props=rel.RelatingPropertyDefinition.HasProperties
            assert len(props)==2 and props[0].Name=="Phase" and props[0].NominalValue.wrappedValue=="Demolished"
            assert props[1].id()==5193 and props[1].Name=="DerivedRows"
            assert not [r for r in source.by_type("IfcRelVoidsElement") if r.RelatingBuildingElement==product]
        for room_name in ("sp-u1","sp-u2","sp-u3","sp-u4"):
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
            area=0.0
            for v in openings:
                if "Window" in v["kind"]:
                    kind=model["window_types"][v["kind"]["Window"]["window_type"]]
                elif "Door" in v["kind"]:
                    kind=model["door_types"][v["kind"]["Door"]["door_type"]]
                else:
                    kind=v["kind"]["Void"]
                area+=v.get("width",kind["width"])*v.get("height",kind["height"])
            result=(wall_key,room_name,i,tuple(start),tuple(end),round(float(length),8),round(float(corner),8),n,tuple(status),depth,area,round(float(length*depth-area),8))
            print(cap["path"],result)
            results.append(result)
    seen.append(results)
assert len(seen)==2 and seen[0]==seen[1]




for key,room,count,min_margin in [("w-u-east-1","sp-u3",2,2.0),("w-u-east-2","sp-u4",7,5.7),("w-u-north","sp-u4",13,9.1),("w-u-south","sp-u1",7,4.0),("w-u-spine","sp-u3",9,5.8),("w-u-west","sp-u2",6,5.2)]:
    row=next(row for row in seen[0] if row[0]==key and row[1]==room)
    assert row[7]==count and all(a and b for a,b in row[8]) and row[6]>1e-5 and row[11]>min_margin
