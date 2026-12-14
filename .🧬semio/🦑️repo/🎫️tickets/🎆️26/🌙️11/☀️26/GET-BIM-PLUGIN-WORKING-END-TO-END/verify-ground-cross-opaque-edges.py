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
wall=model["walls"]["w-g-cross"]
line=wall["axis"]["Line"]
a=np.array([line["start"]["x"],line["start"]["y"]])
b=np.array([line["end"]["x"],line["end"]["y"]])
t=(b-a)/np.linalg.norm(b-a)
thickness=sum(layer["thickness"] for layer in model["wall_types"][wall["wall_type"]]["layers"])
opening_rows=[]
for key, item in model["openings"].items():
    if item["host"]!="w-g-cross": continue
    kind=item["kind"]
    width=model["door_types"][kind["Door"]["door_type"]]["width"] if "Door" in kind else kind["Void"]["width"]
    center=a+t*item["offset"]
    opening_rows.append((key,center,width))
assert len(opening_rows)==3
band=LineString([a,b]).buffer(thickness/2,cap_style=2)
observations=[]
for capture in manifest["captures"]:
    captured=[]
    path=ticket/capture["path"]
    assert sha256(path.read_bytes()).hexdigest()==capture["sha256"]
    source=ifcopenshell.open(str(path))
    product=next(w for w in source.by_type("IfcWall") if w.Tag=="w-g-cross")
    assert product.id()==722
    relation=next(r for r in source.by_type("IfcRelDefinesByProperties") if product in r.RelatedObjects and getattr(r.RelatingPropertyDefinition,"Name",None)=="Semio_Authoring")
    props=relation.RelatingPropertyDefinition.HasProperties
    assert relation.id()==5179 and relation.RelatingPropertyDefinition.id()==5178 and [p.id() for p in props]==[5177]
    assert props[0].Name=="DerivedRows" and props[0].NominalValue.wrappedValue=="Pset_WallCommon.ThermalTransmittance"
    openings={r.RelatedOpeningElement.Tag:r.RelatedOpeningElement for r in source.by_type("IfcRelVoidsElement") if r.RelatingBuildingElement.Tag=="w-g-cross"}
    assert set(openings)=={x[0] for x in opening_rows}
    for room in source.by_type("IfcSpace"):
        if not (room.ObjectType or "").startswith("sp-g"):continue
        pl=np.linalg.inv(get_local_placement(room.ObjectPlacement))
        for key,center,width in opening_rows:
            point=(pl @ get_local_placement(openings[key].ObjectPlacement))[:2,3]
            assert np.allclose(point,center,atol=1e-8,rtol=0),(key,point,center)
        try:
            ring=[np.array(p.Coordinates[:2]) for p in room.Representation.Representations[0].Items[0].SweptArea.OuterCurve.Points][:-1]
        except (AttributeError,IndexError,TypeError):continue
        if room.ObjectType=="sp-g1":
            depth=room.Representation.Representations[0].Items[0].Depth
            assert abs(depth-2.5)<1e-9
            gross=3.3125*depth
            total=sum(width*(model["door_types"][model["openings"][key]["kind"]["Door"]["door_type"]]["height"] if "Door" in model["openings"][key]["kind"] else model["openings"][key]["kind"]["Void"]["height"]) for key,_,width in opening_rows)
            assert abs(gross-8.28125)<1e-9 and abs(total-7.35)<1e-9 and gross>total
            print(capture["path"],"gross",gross,"all-host-cuts",total,"lower bound",gross-total)
        poly=Polygon(ring)
        if not poly.exterior.is_ccw:continue
        for i,(first,last) in enumerate(zip(ring,ring[1:]+ring[:1])):
            delta=last-first; length=np.linalg.norm(delta)
            if length<1e-4:continue
            tangent=delta/length; normal=np.array([tangent[1],-tangent[0]])
            count=max(1,math.ceil(length/.5))
            near_inside=[]
            for sample in range(count):
                point=first+delta*((sample+.5)/count)
                near=point+.002*normal; far=point+(thickness+.002)*normal
                if band.contains(Point(near)) and not poly.covers(Point(far)):
                    distances={tag: max(-np.dot(center-first,tangent)-width/2,np.dot(center-first,tangent)-width/2-length) for tag,center,width in opening_rows}
                    isolated=min(distances.values())
                    sample_clear=min(abs(np.dot(center-point,tangent))-width/2 for tag,center,width in opening_rows)
                    near_inside.append((sample,round(float(point[0]),6),round(float(sample_clear),6)))
            if near_inside:
                before=(first-ring[(i-1)%len(ring)]);after=(ring[(i+2)%len(ring)]-last)
                before/=np.linalg.norm(before);after/=np.linalg.norm(after)
                corners=min(np.linalg.norm(tangent-before),np.linalg.norm(tangent-after))
                captured.append((room.ObjectType,i,tuple(first),tuple(last),round(float(length),6),tuple(near_inside)))
                print(capture["path"],room.ObjectType,"edge",i,"endpoints",tuple(first),tuple(last),"length",round(float(length),6),"corner",round(float(corners),9),"whole-interval-clearance",round(float(isolated),6),"sample-clear",near_inside)

    observations.append(captured)
assert len(observations)==2 and observations[0]==observations[1]
selected=next(row for row in observations[0] if row[0]=="sp-g1" and row[1]==2)
assert selected[4]==3.3125 and (3,1.84125,0.40875) in selected[5] and len(selected[5])==7
