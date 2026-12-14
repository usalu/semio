import json
import math
import sys
import ifcopenshell
import ifcopenshell.util.placement
import numpy as np

snapshot=json.load(open(sys.argv[1]))
wall=snapshot["walls"]["w-g-bay"]
arc=wall["axis"]["Arc"]
a=arc["start"];b=arc["end"];bulge=arc["bulge"]
dx=b["x"]-a["x"];dy=b["y"]-a["y"]
factor=(1-bulge*bulge)/(4*bulge)
cx=(a["x"]+b["x"])/2-dy*factor;cy=(a["y"]+b["y"])/2+dx*factor
r=math.hypot(a["x"]-cx,a["y"]-cy);start=math.atan2(a["y"]-cy,a["x"]-cx);sweep=4*math.atan(bulge)
for path in sys.argv[2:]:
    model=ifcopenshell.open(path)
    room=next(s for s in model.by_type("IfcSpace") if s.ObjectType=="sp-g1")
    base=np.linalg.inv(ifcopenshell.util.placement.get_local_placement(room.ObjectPlacement))
    found=[]
    for link in model.by_type("IfcRelVoidsElement"):
        if link.RelatingBuildingElement.Tag!="w-g-bay":continue
        opening=link.RelatedOpeningElement
        authored=snapshot["openings"][opening.Tag]
        angle=start+authored["offset"]/r
        x=cx+r*math.cos(angle);y=cy+r*math.sin(angle)
        point=base@ifcopenshell.util.placement.get_local_placement(opening.ObjectPlacement)
        assert math.isclose(x,point[0,3],abs_tol=1e-8) and math.isclose(y,point[1,3],abs_tol=1e-8),(opening.Tag,x,y,point)
        assert math.isclose(-math.sin(angle),point[0,0],abs_tol=1e-8) and math.isclose(math.cos(angle),point[1,0],abs_tol=1e-8)
        found.append((opening.Tag,round(x,9),round(y,9)))
    assert len(found)==3
    print(path,found)
