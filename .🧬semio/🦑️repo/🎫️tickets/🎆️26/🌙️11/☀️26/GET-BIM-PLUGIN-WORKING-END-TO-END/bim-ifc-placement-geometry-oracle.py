import json
import math
from pathlib import Path

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.validate
from ifcopenshell.util.placement import get_axis2placement

TICKET = Path(__file__).parent
SECTION = TICKET / "🗑️generated" / "section-pagination"
GEOMETRY = ifcopenshell.geom.settings()
GEOMETRY.set("use-world-coords", True)


def open_ifc(path):
    model = ifcopenshell.open(str(path))
    assert model.schema == "IFC4", model.schema
    issues = ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(model, issues)
    assert not issues.statements, issues.statements
    return model


def vertices(element):
    shape = ifcopenshell.geom.create_shape(GEOMETRY, element)
    coordinates = shape.geometry.verts
    return tuple(zip(coordinates[::3], coordinates[1::3], coordinates[2::3]))


def bounds(points):
    return tuple((min(dimension), max(dimension)) for dimension in zip(*points))


def spans(expected, measured):
    for (low, high), (actual_low, actual_high) in zip(expected, measured, strict=True):
        assert math.isclose(low, actual_low, abs_tol=0.000001), (low, actual_low)
        assert math.isclose(high, actual_high, abs_tol=0.000001), (high, actual_high)


def column_placement():
    manifest = json.loads((TICKET / "ifc-column-placement.json").read_text(encoding="utf-8"))
    model = open_ifc(TICKET / "ifc-column-placement.ifc")
    columns = {column.GlobalId: column for column in model.by_type("IfcColumn")}
    assert set(columns) == {row["guid"] for row in manifest["accepted"] + manifest["skipped"]}
    for row in manifest["accepted"]:
        column = columns[row["guid"]]
        assert column.Name == row["name"], column.Name
        if "worldPlacementDepth" in row:
            placement = column.ObjectPlacement
            visited = set()
            while placement is not None:
                assert placement.is_a("IfcLocalPlacement") and placement.id() not in visited
                visited.add(placement.id())
                placement = placement.PlacementRelTo
            assert len(visited) == row["worldPlacementDepth"], row["guid"]
        relations = column.IsTypedBy
        if "ifcTypeGuid" in row:
            assert len(relations) == 1, row["guid"]
            kind = relations[0].RelatingType
            assert kind.is_a("IfcColumnType") and kind.GlobalId == row["ifcTypeGuid"], row["guid"]
            assert kind.Name == row["ifcTypeName"] and not kind.HasPropertySets, row["guid"]
        else:
            assert not relations, row["guid"]
        theta = row["rotation"]
        a, b = row["width"] / 2, row["depth"] / 2
        hx = a * abs(math.cos(theta)) + b * abs(math.sin(theta))
        hy = a * abs(math.sin(theta)) + b * abs(math.cos(theta))
        x, y = row["position"]
        z = row["baseOffset"]
        spans(((x - hx, x + hx), (y - hy, y + hy), (z, z + row["height"])), bounds(vertices(column)))
    for skipped in manifest["skipped"]:
        column = columns[skipped["guid"]]
        points = vertices(column)
        if skipped["reason"] == "tilted-extrusion":
            low, high = bounds(points)[2]
            at = lambda level: [point[1] for point in points if math.isclose(point[2], level)]
            base, top = at(low), at(high)
            assert base and top and min(top) > min(base), skipped
        else:
            assert skipped["reason"] == "nonidentity-mapping-origin", skipped
            body = column.Representation.Representations[0].Items
            assert len(body) == 1 and body[0].is_a("IfcMappedItem"), skipped
            origin = body[0].MappingSource.MappingOrigin
            assert tuple(origin.Location.Coordinates) == tuple(skipped["origin"]), skipped
            matrix = get_axis2placement(origin)
            assert any(matrix[i][j] != (i == j) for i in range(4) for j in range(4)), skipped
    print(f"IfcOpenShell validated {len(columns)} IFC column solids, placement bounds, and type associations")


def section_pagination():
    manifest = json.loads((SECTION / "authored.json").read_text(encoding="utf-8"))
    model = open_ifc(SECTION / "model.ifc")
    items = model.by_type("IfcWall") + model.by_type("IfcColumn")
    element = {row.GlobalId: row for row in items}
    assert set(element) == {row["guid"] for row in manifest["products"]}
    start, end = manifest["marker"]["start"], manifest["marker"]["end"]
    assert start[1] == end[1]
    for row in manifest["products"]:
        x, y = row["centre"]
        hx, hy = (width / 2 for width in row["size"])
        measured = bounds(vertices(element[row["guid"]]))
        spans(((x - hx, x + hx), (y - hy, y + hy), (0, row["height"])), measured)
        (left, right), (near, far), _ = measured
        assert start[0] < left < right < end[0] and near < start[1] < far, row["guid"]
    print(f"IfcOpenShell validated {len(items)} IFC solids and strict intersections with the authored cut")


def mapped_origin_readback():
    model = open_ifc(TICKET / "ifc-mapped-column-origin.ifc")
    column, = model.by_type("IfcColumn")
    spans(((12.6, 13.4), (7.3, 7.7), (0.0, 2.0)), bounds(vertices(column)))
    print("IfcOpenShell reproduced the nonidentity source-origin comparison fixture")


def slab_placement():
    manifest = json.loads((TICKET / "ifc-slab-placement.json").read_text(encoding="utf-8"))
    model = open_ifc(TICKET / "ifc-slab-placement.ifc")
    slabs = {item.GlobalId: item for item in model.by_type("IfcSlab")}
    assert set(slabs) == {row["guid"] for row in manifest["slabs"]}
    for row in manifest["slabs"]:
        slab = slabs[row["guid"]]
        assert slab.Name == row["name"]
        if "ifcTypeGuid" in row:
            relation, = slab.IsTypedBy
            kind = relation.RelatingType
            assert kind.is_a("IfcSlabType") and kind.GlobalId == row["ifcTypeGuid"]
            assert kind.Name == row["ifcTypeName"] and not kind.HasPropertySets
        else:
            assert not slab.IsTypedBy
        assert slab.ContainedInStructure[0].RelatingStructure.Elevation == manifest["storeyElevation"]
        spans(row["bounds"], bounds(vertices(slab)))
    print("IfcOpenShell validated the upward and downward slab solids, rotations and storey datum")


if __name__ == "__main__":
    column_placement()
    section_pagination()
    mapped_origin_readback()
    slab_placement()
