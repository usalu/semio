import math
import sys
import ifcopenshell
import ifcopenshell.util.placement
from shapely.geometry import Polygon

def distance(p,a,b):
    dx,dy=b[0]-a[0],b[1]-a[1]
    length=dx*dx+dy*dy
    t=0 if length<=0 else max(0,min(1,((p[0]-a[0])*dx+(p[1]-a[1])*dy)/length))
    return math.hypot(p[0]-(a[0]+t*dx),p[1]-(a[1]+t*dy))
def close(a,b,tol=1e-6):return math.isclose(a,b,abs_tol=tol,rel_tol=0)
spaces=["sp-g4","sp-g5","sp-u1","sp-u2","sp-u3","sp-u4"]
for path in sys.argv[1:]:
    model=ifcopenshell.open(path)
    for key in spaces:
        room=next(s for s in model.by_type("IfcSpace") if s.ObjectType==key)
        qset=next(r.RelatingPropertyDefinition for r in room.IsDefinedBy if r.is_a("IfcRelDefinesByProperties") and r.RelatingPropertyDefinition.is_a("IfcElementQuantity") and r.RelatingPropertyDefinition.Name=="Qto_SpaceBaseQuantities")
        q={row.Name:row[3] for row in qset.Quantities}
        m=ifcopenshell.util.placement.get_local_placement(room.ObjectPlacement)
        body=room.Representation.Representations[0].Items[0]
        pts=[v.Coordinates[:2] for v in body.SweptArea.OuterCurve.Points][:-1]
        ring=[(m[0,0]*v[0]+m[0,1]*v[1]+m[0,3],m[1,0]*v[0]+m[1,1]*v[1]+m[1,3]) for v in pts]
        shape=Polygon(ring);floor=m[2,3];ceiling=floor+body.Depth
        assert shape.is_valid and close(shape.area,q["GrossFloorArea"]) and close(shape.length,q["GrossPerimeter"]) and close(body.Depth,q["Height"])
        total=0.;contributors=[];prefix="w-"+key[3]+"-"
        for link in model.by_type("IfcRelVoidsElement"):
            wall=link.RelatingBuildingElement
            if not (wall.Tag or "").startswith(prefix):continue
            op=link.RelatedOpeningElement
            if not op.Representation:continue
            solid=op.Representation.Representations[0].Items[0]
            if not solid.is_a("IfcExtrudedAreaSolid") or not solid.SweptArea.is_a("IfcRectangleProfileDef"):continue
            profile=solid.SweptArea;w=ifcopenshell.util.placement.get_local_placement(op.ObjectPlacement)
            center=(w[0,3],w[1,3]); normal=(w[0,1],w[1,1])
            points=[(center[0]+sign*normal[0]*profile.YDim/2,center[1]+sign*normal[1]*profile.YDim/2) for sign in [1,-1]]
            faces=sum(any(distance(p,ring[i],ring[(i+1)%len(ring)])<=1e-4 for i in range(len(ring))) for p in points)
            z=w[2,3];clipped=max(0,min(z+solid.Depth,ceiling)-max(z,floor));area=faces*profile.XDim*clipped
            total+=area
            if area:contributors.append((op.Tag,round(area,9)))
        delta=q["GrossWallArea"]-q["NetWallArea"]
        assert close(total,delta), (key,total,delta)
        print(path,key,"room",room.id(),"count",len(pts),"area",q["GrossFloorArea"],"perimeter",q["GrossPerimeter"],"height",q["Height"],"deduction",delta,"geometry",shape.area,shape.length,"ifc_frame_sum",total,"contributors",contributors,"match",close(total,delta))
