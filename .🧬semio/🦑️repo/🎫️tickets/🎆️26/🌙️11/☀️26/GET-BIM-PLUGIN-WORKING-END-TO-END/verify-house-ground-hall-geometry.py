import math
import sys
import ifcopenshell
import ifcopenshell.util.placement
from shapely.geometry import Polygon

expected=[2.5,15.61015625,15.61015625,39.025390625,16.05,40.125,31.165,15.61015625]
def shape(element):
    m=ifcopenshell.util.placement.get_local_placement(element.ObjectPlacement)
    solid=element.Representation.Representations[0].Items[0]
    points=[p.Coordinates[:2] for p in solid.SweptArea.OuterCurve.Points][:-1]
    return Polygon([(m[0,0]*p[0]+m[0,1]*p[1]+m[0,3],m[1,0]*p[0]+m[1,1]*p[1]+m[1,3]) for p in points]),solid.Depth
for path in sys.argv[1:]:
    model=ifcopenshell.open(path)
    room=next(s for s in model.by_type("IfcSpace") if s.ObjectType=="sp-g1")
    polygon,height=shape(room)
    qset=next(r.RelatingPropertyDefinition for r in room.IsDefinedBy if r.is_a("IfcRelDefinesByProperties") and r.RelatingPropertyDefinition.is_a("IfcElementQuantity") and r.RelatingPropertyDefinition.Name=="Qto_SpaceBaseQuantities")
    values=[q[3] for q in qset.Quantities]
    for a,b in zip(values,expected): assert math.isclose(a,b,abs_tol=1e-8,rel_tol=0)
    for a,b in [(polygon.area,values[1]),(polygon.length,values[4]),(height,values[0]),(polygon.area*height,values[3])]: assert math.isclose(a,b,abs_tol=1e-8,rel_tol=0)
    ceilings=[x for x in model.by_type("IfcCovering") if (x.Tag or "").startswith("ce-g-")]
    distances=[(x.Tag,polygon.distance(shape(x)[0])) for x in ceilings]
    assert len(distances)==2 and all(d>0 for _,d in distances)
    print(path,"values",values,"geometry",[polygon.area,polygon.length,height],"ceiling_clearance",distances)
