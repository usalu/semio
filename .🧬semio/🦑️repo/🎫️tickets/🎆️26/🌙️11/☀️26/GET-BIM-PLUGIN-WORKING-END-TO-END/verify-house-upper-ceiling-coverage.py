import json
import math
import sys
import ifcopenshell
from shapely.geometry import Polygon

snapshot=json.load(open(sys.argv[1]))
for path in sys.argv[2:]:
    model=ifcopenshell.open(path)
    for key,ceiling_key in [("sp-u3","ce-u-master"),("sp-u4","ce-u-child")]:
        room=next(s for s in model.by_type("IfcSpace") if s.ObjectType==key)
        solid=room.Representation.Representations[0].Items[0]
        points=[p.Coordinates[:2] for p in solid.SweptArea.OuterCurve.Points][:-1]
        room_shape=Polygon(points)
        ceiling=snapshot["ceilings"][ceiling_key]
        vertices=ceiling["boundary"]
        assert len(vertices)==4 and not ceiling["holes"] and all(v["bulge"]==0 for v in vertices)
        ring=[(v["point"]["x"],v["point"]["y"]) for v in vertices]
        polygon=Polygon(ring)
        assert polygon.is_valid and polygon.exterior.is_ccw
        overlap=room_shape.intersection(polygon)
        assert overlap.geom_type=="Polygon" and not overlap.interiors
        qset=next(r.RelatingPropertyDefinition for r in room.IsDefinedBy if r.is_a("IfcRelDefinesByProperties") and r.RelatingPropertyDefinition.is_a("IfcElementQuantity") and r.RelatingPropertyDefinition.Name=="Qto_SpaceBaseQuantities")
        values={q.Name:q[3] for q in qset.Quantities}
        net=values["NetFloorArea"]
        tilt=abs(math.cos(ceiling.get("slope",{}).get("angle",0)))
        coverage=min(overlap.area,net)
        predicted=coverage/tilt+(net-coverage)
        assert math.isclose(predicted,values["NetCeilingArea"],abs_tol=1e-8,rel_tol=0),(predicted,values)
        print(path,key,ceiling_key,"points",len(points),"polygon",ring,"coverage",overlap.area,"net_ceiling",values["NetCeilingArea"],"predicted",predicted)
