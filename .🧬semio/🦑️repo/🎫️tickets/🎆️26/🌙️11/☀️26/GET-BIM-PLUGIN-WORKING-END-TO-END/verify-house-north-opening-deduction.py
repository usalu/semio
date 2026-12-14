from math import hypot, isclose
from pathlib import Path
import sys

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.shape
from shapely.geometry import box
from shapely.ops import unary_union


def check(path):
    model = ifcopenshell.open(str(path))
    wall = model.by_id(647)
    assert wall.Tag == "w-b-north"
    axis = next(rep.Items[0] for rep in wall.Representation.Representations if rep.RepresentationIdentifier == "Axis")
    a, b = [point.Coordinates for point in axis.Points]
    dx, dy = b[0] - a[0], b[1] - a[1]
    length = hypot(dx, dy)
    rectangles = []
    for void in wall.HasOpenings:
        element = void.RelatedOpeningElement
        prism = element.Representation.Representations[0].Items[0]
        assert prism.is_a("IfcExtrudedAreaSolid") and prism.SweptArea.is_a("IfcRectangleProfileDef")
        half_width = prism.SweptArea.XDim / 2
        x, y, z = element.ObjectPlacement.RelativePlacement.Location.Coordinates
        projection = ((x - a[0]) * dx + (y - a[1]) * dy) / length
        rectangles.append(box(projection - half_width, z, projection + half_width, z + prism.Depth))
    assert len(rectangles) == 2
    area = unary_union(rectangles).area
    assert isclose(area, 0.8, rel_tol=0, abs_tol=1e-12)
    values = tuple(model.by_id(i)[3] for i in range(4313, 4321))
    length, thickness, height, footprint, gross_side, net_side, gross_volume, net_volume = values
    assert isclose(gross_side - net_side, area, rel_tol=0, abs_tol=1e-9)
    assert isclose(gross_volume - net_volume, area * thickness, rel_tol=0, abs_tol=1e-9)
    settings = ifcopenshell.geom.settings()
    shape = ifcopenshell.geom.create_shape(settings, wall)
    assert isclose(ifcopenshell.util.shape.get_volume(shape.geometry), net_volume, rel_tol=0, abs_tol=1e-7)
    qto, relation = model.by_id(4321), model.by_id(4322)
    assert tuple(q.id() for q in qto.Quantities) == tuple(range(4313, 4321))
    assert relation.RelatingPropertyDefinition == qto and list(relation.RelatedObjects) == [wall]
    print(f"{Path(path).name}: two opening rectangles union {area:.3f} m²; net wall volume {net_volume:.3f} m³")


for argument in sys.argv[1:]:
    check(argument)
