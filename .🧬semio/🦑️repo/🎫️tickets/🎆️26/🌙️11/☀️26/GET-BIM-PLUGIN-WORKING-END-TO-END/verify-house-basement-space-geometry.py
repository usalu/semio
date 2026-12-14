import math
import sys
import ifcopenshell
import ifcopenshell.util.placement

expected=[2.3,25.1027,25.1027,57.73621,21.84,50.232,47.232,25.1027]
for path in sys.argv[1:]:
    model=ifcopenshell.open(path)
    room=next(s for s in model.by_type("IfcSpace") if s.ObjectType=="sp-b1")
    body=room.Representation.Representations[0].Items[0]
    points=[p.Coordinates[:2] for p in body.SweptArea.OuterCurve.Points][:-1]
    pairs=list(zip(points,points[1:]+points[:1]))
    area=abs(sum(a[0]*b[1]-b[0]*a[1] for a,b in pairs)/2)
    perimeter=sum(math.hypot(b[0]-a[0],b[1]-a[1]) for a,b in pairs)
    qset=next(r.RelatingPropertyDefinition for r in room.IsDefinedBy if r.is_a("IfcRelDefinesByProperties") and r.RelatingPropertyDefinition.is_a("IfcElementQuantity") and r.RelatingPropertyDefinition.Name=="Qto_SpaceBaseQuantities")
    values=[q[3] for q in qset.Quantities]
    for a,b in zip(values,expected): assert math.isclose(a,b,abs_tol=1e-8,rel_tol=0)
    for a,b in [(area,values[1]),(perimeter,values[4]),(body.Depth,values[0]),(area*body.Depth,values[3])]: assert math.isclose(a,b,abs_tol=1e-8,rel_tol=0)
    m=ifcopenshell.util.placement.get_local_placement(room.ObjectPlacement)
    ring=[(m[0,0]*p[0]+m[0,1]*p[1]+m[0,3],m[1,0]*p[0]+m[1,1]*p[1]+m[1,3]) for p in points]
    col=next(c for c in model.by_type("IfcColumn") if c.Tag=="c-b-support")
    matrix=ifcopenshell.util.placement.get_local_placement(col.ObjectPlacement)
    profile=col.Representation.Representations[0].Items[0].SweptArea
    assert profile.is_a("IfcCircleProfileDef")
    radius=profile.Radius;x=matrix[0,3];y=matrix[1,3]
    assert x-radius>max(p[0] for p in ring) or x+radius<min(p[0] for p in ring) or y-radius>max(p[1] for p in ring) or y+radius<min(p[1] for p in ring)
    print(path, "values",values,"geometry",[area,perimeter,body.Depth],"column",[x,y,radius])
