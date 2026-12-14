from math import hypot, isclose
from pathlib import Path
import json
import sys

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.shape
from shapely.geometry import Polygon, box
from shapely.ops import unary_union


def item(element, identifier):
    return next(rep.Items[0] for rep in element.Representation.Representations
                if rep.RepresentationIdentifier == identifier)


def compare(actual, expected, context, tolerance=1e-8):
    assert isclose(actual, expected, rel_tol=0, abs_tol=tolerance), (context, actual, expected)


def check_model(filename, vectors):
    model = ifcopenshell.open(filename)
    settings = ifcopenshell.geom.settings()
    for case in vectors:
        wall = model.by_id(case["wall"])
        first = 4243 + 10 * case["ordinal"]
        assert wall.Tag == case["tag"]
        qto, relation = model.by_id(first + 8), model.by_id(first + 9)
        assert qto.Name == "Qto_WallBaseQuantities"
        assert tuple(q.id() for q in qto.Quantities) == tuple(range(first, first + 8))
        assert relation.RelatingPropertyDefinition == qto and list(relation.RelatedObjects) == [wall]
        names = ["Length", "Width", "Height", "GrossFootprintArea", "GrossSideArea",
                 "NetSideArea", "GrossVolume", "NetVolume"]
        assert [q.Name for q in qto.Quantities] == names
        recorded = [q[3] for q in qto.Quantities]
        for name, actual, expected in zip(names, recorded, case["values"], strict=True):
            compare(actual, expected, (wall.Tag, name))

        a, b = [v.Coordinates for v in item(wall, "Axis").Points]
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = hypot(dx, dy)
        solid = item(wall, "Body")
        height = solid.Depth
        footprint = Polygon([point.Coordinates for point in solid.SweptArea.OuterCurve.Points]).area
        usage, = [r.RelatingMaterial for r in wall.HasAssociations
                  if r.is_a("IfcRelAssociatesMaterial")]
        width = sum(layer.LayerThickness for layer in usage.ForLayerSet.MaterialLayers)
        rectangles = []
        openings = sorted([void.RelatedOpeningElement for void in wall.HasOpenings],
                          key=lambda opening: opening.id())
        assert [opening.id() for opening in openings] == case["openings"]
        for opening in openings:
            prism = item(opening, "Body")
            half_width = prism.SweptArea.XDim / 2
            x, y, z = opening.ObjectPlacement.RelativePlacement.Location.Coordinates
            center = ((x - a[0]) * dx + (y - a[1]) * dy) / length
            rectangles.append(box(center - half_width, z, center + half_width, z + prism.Depth))
        cut_area = unary_union(rectangles).area
        gross_side, gross_volume = length * height, footprint * height
        measured = [length, width, height, footprint, gross_side, gross_side - cut_area,
                    gross_volume, gross_volume - cut_area * width]
        for name, actual, expected in zip(names, measured, case["values"], strict=True):
            compare(actual, expected, (wall.Tag, name))
        shape = ifcopenshell.geom.create_shape(settings, wall)
        brep_volume = ifcopenshell.util.shape.get_volume(shape.geometry)
        compare(brep_volume, measured[-1], (wall.Tag, "IFC breach volume"), tolerance=1e-7)
        print(f"{Path(filename).name}: {wall.Tag} {len(openings)} cuts, "
              f"{cut_area:.3f} m² union, {brep_volume:.9f} m³ net")


vectors = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
assert [case["ordinal"] for case in vectors] == [*range(12, 22), *range(23, 30)]
for model_path in sys.argv[2:]:
    check_model(model_path, vectors)
