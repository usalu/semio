import math
import sys
import ifcopenshell

expected = [2.4, 73.9956, 73.9956, 177.58944, 34.64, 83.136, 83.136, 73.9956]
names = ["Height", "GrossFloorArea", "NetFloorArea", "GrossVolume", "GrossPerimeter", "GrossWallArea", "NetWallArea", "NetCeilingArea"]
for path in sys.argv[1:]:
    model = ifcopenshell.open(path)
    space = next(x for x in model.by_type("IfcSpace") if x.ObjectType == "sp-a1")
    rel = next(x for x in space.IsDefinedBy if x.is_a("IfcRelDefinesByProperties") and x.RelatingPropertyDefinition.is_a("IfcElementQuantity") and x.RelatingPropertyDefinition.Name == "Qto_SpaceBaseQuantities")
    rows = rel.RelatingPropertyDefinition.Quantities
    assert [row.Name for row in rows] == names
    values = [row[3] for row in rows]
    for value, reference in zip(values, expected):
        assert math.isclose(value, reference, rel_tol=0.0, abs_tol=1e-8), (path, values)
    solid = space.Representation.Representations[0].Items[0]
    points = [tuple(p.Coordinates[:2]) for p in solid.SweptArea.OuterCurve.Points][:-1]
    pairs = list(zip(points, points[1:] + points[:1]))
    area = abs(sum(a[0]*b[1]-b[0]*a[1] for a,b in pairs)/2)
    perimeter = sum(math.hypot(b[0]-a[0], b[1]-a[1]) for a,b in pairs)
    for a,b in [(area, values[1]),(perimeter, values[4]),(solid.Depth,values[0]),(area*solid.Depth,values[3])]:
        assert math.isclose(a,b,rel_tol=0.0,abs_tol=1e-8), (path,a,b)
    print(path, "space", space.id(), "values", values, "geometry", [area, perimeter, solid.Depth])
