import math
import sys
import ifcopenshell
import ifcopenshell.util.placement
from shapely.geometry import Polygon

expected=[2.3,47.948269112,47.926102386,110.281018958,27.946778552,64.277590668,61.677590668,47.926102386]
for path in sys.argv[1:]:
    model=ifcopenshell.open(path)
    room=next(s for s in model.by_type("IfcSpace") if s.ObjectType=="sp-b2")
    solid=room.Representation.Representations[0].Items[0]
    points=[p.Coordinates[:2] for p in solid.SweptArea.OuterCurve.Points][:-1]
    room_shape=Polygon(points)
    assert room_shape.is_valid and not room_shape.interiors
    qset=next(r.RelatingPropertyDefinition for r in room.IsDefinedBy if r.is_a("IfcRelDefinesByProperties") and r.RelatingPropertyDefinition.is_a("IfcElementQuantity") and r.RelatingPropertyDefinition.Name=="Qto_SpaceBaseQuantities")
    values=[q[3] for q in qset.Quantities]
    for a,b in zip(values,expected): assert math.isclose(a,b,abs_tol=1e-8,rel_tol=0)
    for a,b in [(room_shape.area,values[1]),(room_shape.length,values[4]),(solid.Depth,values[0]),(room_shape.area*solid.Depth,values[3])]: assert math.isclose(a,b,abs_tol=1e-6,rel_tol=0),(a,b)
    column=next(c for c in model.by_type("IfcColumn") if c.Tag=="c-b-support")
    profile=column.Representation.Representations[0].Items[0].SweptArea
    assert profile.is_a("IfcCircleProfileDef")
    m=ifcopenshell.util.placement.get_local_placement(room.ObjectPlacement)
    cm=ifcopenshell.util.placement.get_local_placement(column.ObjectPlacement)
    dx=cm[0,3]-m[0,3];dy=cm[1,3]-m[1,3]
    det=m[0,0]*m[1,1]-m[0,1]*m[1,0]
    x=(m[1,1]*dx-m[0,1]*dy)/det;y=(-m[1,0]*dx+m[0,0]*dy)/det
    radius=profile.Radius;n=math.ceil(math.pi/(2*math.acos(1-1e-6/radius)))
    column_shape=Polygon([(x+radius*math.cos(2*math.pi*i/(2*n)),y+radius*math.sin(2*math.pi*i/(2*n))) for i in range(2*n)])
    assert room_shape.contains(column_shape)
    assert math.isclose(column_shape.area,values[1]-values[2],abs_tol=1e-8,rel_tol=0)
    assert math.isclose(room_shape.difference(column_shape).area,values[2],abs_tol=1e-6,rel_tol=0)
    print(path,"points",len(points),"gross",room_shape.area,"perimeter",room_shape.length,"column_vertices",2*n,"column_area",column_shape.area,"clearance",column_shape.distance(room_shape.boundary))
