import math
import sys
import ifcopenshell
import ifcopenshell.util.placement


def distance(p, a, b):
    dx,dy=b[0]-a[0],b[1]-a[1]
    length=dx*dx+dy*dy
    t=0 if length<=0 else max(0,min(1,((p[0]-a[0])*dx+(p[1]-a[1])*dy)/length))
    return math.hypot(p[0]-(a[0]+t*dx),p[1]-(a[1]+t*dy))

for path in sys.argv[1:]:
    model=ifcopenshell.open(path)
    room=next(s for s in model.by_type("IfcSpace") if s.ObjectType=="sp-g2")
    m=ifcopenshell.util.placement.get_local_placement(room.ObjectPlacement)
    body=room.Representation.Representations[0].Items[0]
    p=[v.Coordinates[:2] for v in body.SweptArea.OuterCurve.Points][:-1]
    ring=[(m[0,0]*v[0]+m[0,1]*v[1]+m[0,3],m[1,0]*v[0]+m[1,1]*v[1]+m[1,3]) for v in p]
    floor=m[2,3]; ceiling=floor+body.Depth
    total=0.0; rows=[]
    for link in model.by_type("IfcRelVoidsElement"):
        wall=link.RelatingBuildingElement
        if not (wall.Tag or "").startswith("w-g-"): continue
        op=link.RelatedOpeningElement
        solid=op.Representation.Representations[0].Items[0]
        if not solid.is_a("IfcExtrudedAreaSolid"): continue
        if not solid.SweptArea.is_a("IfcRectangleProfileDef"): continue
        profile=solid.SweptArea
        w=ifcopenshell.util.placement.get_local_placement(op.ObjectPlacement)
        center=(w[0,3],w[1,3]); normal=(w[0,1],w[1,1])
        pts=[(center[0]+sign*normal[0]*profile.YDim/2,center[1]+sign*normal[1]*profile.YDim/2) for sign in [1,-1]]
        hits=sum(any(distance(q,ring[i],ring[(i+1)%len(ring)])<=1e-4 for i in range(len(ring))) for q in pts)
        z=w[2,3]; h=max(0,min(z+solid.Depth,ceiling)-max(z,floor))
        contribution=hits*profile.XDim*h
        rows.append((wall.Tag,op.Name,hits,round(contribution,9)))
        total+=contribution
    quantities=next(r.RelatingPropertyDefinition for r in room.IsDefinedBy if r.is_a("IfcRelDefinesByProperties") and r.RelatingPropertyDefinition.is_a("IfcElementQuantity") and r.RelatingPropertyDefinition.Name=="Qto_SpaceBaseQuantities")
    q={x.Name:x[3] for x in quantities.Quantities}
    assert math.isclose(total,2.04,abs_tol=1e-8),rows
    assert math.isclose(q["GrossWallArea"]-total,q["NetWallArea"],abs_tol=1e-8)
    print(path, "deduction",total,"frames",rows)
