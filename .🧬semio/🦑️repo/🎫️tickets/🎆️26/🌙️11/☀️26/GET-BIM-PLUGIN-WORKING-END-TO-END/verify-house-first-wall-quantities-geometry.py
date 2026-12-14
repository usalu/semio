from collections import Counter
import math
from pathlib import Path
import sys

import ifcopenshell


def volume(points, faces):
    origin = points[0]
    shifted = [tuple(x - o for x, o in zip(point, origin)) for point in points]
    terms = []
    edges = Counter()
    for face in faces:
        a, b, c = [shifted[index - 1] for index in face]
        cross = (b[1] * c[2] - b[2] * c[1], b[2] * c[0] - b[0] * c[2], b[0] * c[1] - b[1] * c[0])
        terms.append(math.fsum(x * y for x, y in zip(a, cross)))
        edges.update(tuple(sorted(pair)) for pair in zip(face, face[1:] + face[:1]))
    assert set(edges.values()) == {2}, "wall boundary is not closed"
    return abs(math.fsum(terms)) / 6


def polygon_area(points):
    center = tuple(math.fsum(p[i] for p in points) / len(points) for i in range(2))
    ordered = sorted(points, key=lambda p: math.atan2(p[1] - center[1], p[0] - center[0]))
    return abs(math.fsum(a[0] * b[1] - a[1] * b[0] for a, b in zip(ordered, ordered[1:] + ordered[:1]))) / 2


def quantity_values(model, wall, first):
    quantities = [model.by_id(i) for i in range(first, first + 8)]
    labels = ["Length", "Width", "Height", "GrossFootprintArea", "GrossSideArea", "NetSideArea", "GrossVolume", "NetVolume"]
    classes = ["IfcQuantityLength"] * 3 + ["IfcQuantityArea"] * 3 + ["IfcQuantityVolume"] * 2
    assert [(item.Name, item.is_a()) for item in quantities] == list(zip(labels, classes))
    qto, relation = model.by_id(first + 8), model.by_id(first + 9)
    assert qto.is_a("IfcElementQuantity") and qto.Name == "Qto_WallBaseQuantities"
    assert list(qto.Quantities) == quantities
    assert relation.is_a("IfcRelDefinesByProperties") and list(relation.RelatedObjects) == [wall]
    assert relation.RelatingPropertyDefinition == qto
    return tuple(quantity[3] for quantity in quantities)


def check(path, wall_id, first, tag):
    model = ifcopenshell.open(str(path))
    wall = model.by_id(wall_id)
    assert wall.Tag == tag and not wall.HasOpenings
    shapes = {rep.RepresentationIdentifier: rep.Items[0] for rep in wall.Representation.Representations}
    start, end = sorted([point.Coordinates for point in shapes["Axis"].Points], key=lambda point: point[1])
    length = math.dist(start, end)
    assert start[0] == end[0] and start[1] < end[1]
    mesh = shapes["Body"]
    points = mesh.Coordinates.CoordList
    base = min(p[2] for p in points)
    peak = max(p[2] for p in points)
    width = max(p[0] for p in points) - min(p[0] for p in points)
    area = polygon_area([p[:2] for p in points if p[2] == base])
    max_height = peak - base
    crest_positions = {p[1] for p in points if p[2] == peak}
    assert len(crest_positions) == 1
    crest = crest_positions.pop()
    lower = [p for p in points if p[2] > base and p[1] < crest]
    upper = [p for p in points if p[2] > base and p[1] > crest]
    assert len(lower) == len(upper) == 2

    def axis_height(samples, at):
        inferred = [peak + (p[2] - peak) * (at - crest) / (p[1] - crest) for p in samples]
        assert math.isclose(*inferred, abs_tol=1e-8)
        return math.fsum(inferred) / len(inferred) - base

    side = (
        (crest - start[1]) * (axis_height(lower, start[1]) + max_height)
        + (end[1] - crest) * (max_height + axis_height(upper, end[1]))
    ) / 2
    solid = volume(points, mesh.CoordIndex)
    derived = (length, width, max_height, area, side, side, solid, solid)
    actual = quantity_values(model, wall, first)
    assert all(math.isclose(a, b, rel_tol=0, abs_tol=1e-8) for a, b in zip(actual, derived)), (actual, derived)
    print(f"{Path(path).name}: measured eight QTO values from the axis and closed wall mesh for #{wall_id}")


def check_constant(path):
    model = ifcopenshell.open(str(path))
    for wall_id, first in [(529, 4253), (553, 4263)]:
        wall = model.by_id(wall_id)
        assert not wall.HasOpenings
        shapes = {rep.RepresentationIdentifier: rep.Items[0] for rep in wall.Representation.Representations}
        start, end = [point.Coordinates for point in shapes["Axis"].Points]
        length = math.dist(start, end)
        normal = ((start[1] - end[1]) / length, (end[0] - start[0]) / length)
        body = shapes["Body"]
        assert body.is_a("IfcExtrudedAreaSolid")
        points = [point.Coordinates for point in body.SweptArea.OuterCurve.Points][:-1]
        offsets = [math.fsum(x * n for x, n in zip(point, normal)) for point in points]
        width = max(offsets) - min(offsets)
        area, height = polygon_area(points), body.Depth
        side, solid = length * height, area * height
        measured = (length, width, height, area, side, side, solid, solid)
        reference = quantity_values(model, wall, first)
        assert all(math.isclose(a, b, rel_tol=0, abs_tol=1e-8) for a, b in zip(reference, measured)), (wall_id, reference, measured)
    print(f"{Path(path).name}: measured sixteen constant-profile QTO values from the axes and extrusion bodies")


for argument in sys.argv[1:]:
    check(argument, 503, 4243, "w-a-east")
    check_constant(argument)
    check(argument, 572, 4273, "w-a-west-1-0")
