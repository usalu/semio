import sys
import ifcopenshell
import ifcopenshell.util.placement
from shapely.geometry import Polygon

def poly(element):
    m=ifcopenshell.util.placement.get_local_placement(element.ObjectPlacement)
    solid=element.Representation.Representations[0].Items[0]
    points=[p.Coordinates[:2] for p in solid.SweptArea.OuterCurve.Points][:-1]
    return Polygon([(m[0,0]*p[0]+m[0,1]*p[1]+m[0,3],m[1,0]*p[0]+m[1,1]*p[1]+m[1,3]) for p in points])
for path in sys.argv[1:]:
    model=ifcopenshell.open(path)
    for key,tag in [("sp-g4","ce-g-living"),("sp-g5","ce-g-kitchen")]:
        room=next(s for s in model.by_type("IfcSpace") if s.ObjectType==key)
        ceiling=next(c for c in model.by_type("IfcCovering") if c.Tag==tag)
        r=poly(room);c=poly(ceiling);inter=r.intersection(c)
        assert inter.geom_type=="Polygon" and not inter.interiors and inter.area>0
        print(path,key,tag,"room",r.area,"ceiling",c.area,"intersection",inter.area,"uncovered",r.area-inter.area)
