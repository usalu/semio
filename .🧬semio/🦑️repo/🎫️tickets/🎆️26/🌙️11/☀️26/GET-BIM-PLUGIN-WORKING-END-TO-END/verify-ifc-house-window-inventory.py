"""🪟️ Check the authored House window type and property inventory against two pinned STEP captures."""
import hashlib
import importlib.metadata
import json
import math
import pathlib
import sys

import ifcopenshell


def pinned(path, digest):
    """🔐️ Require the exact evidence cut before reading its records."""
    value = pathlib.Path(path).read_bytes()
    assert hashlib.sha256(value).hexdigest() == digest, path
    return value


def check(path, digest, snapshot):
    """📐️ Compare source window and first door values with an independent IFC reader."""
    pinned(path, digest)
    document = ifcopenshell.open(path)
    assert document.schema == "IFC4"
    source = snapshot["window_types"]
    assert len(source) == len(document.by_type("IfcWindowType")) == 5
    types = []
    for index, tag in enumerate(sorted(source)):
        window = source[tag]
        first = 351 + 13 * index
        typed = document.by_id(first + 12)
        assert typed.is_a() == "IfcWindowType"
        assert (typed.Tag, typed.Name, typed.PredefinedType, typed.ParameterTakesPrecedence) == (
            tag, window["name"], "WINDOW", False)
        assert typed.PartitioningType == {
            1: "SINGLE_PANEL", 2: "DOUBLE_PANEL_VERTICAL", 3: "TRIPLE_PANEL_VERTICAL"
        }[window["panes"]]
        props, = typed.HasPropertySets
        assert (props.id(), props.Name) == (first + 11, "Semio_Authoring")
        field_names = [
            ("Width", "width"), ("Height", "height"), ("Sill", "sill"),
            ("FrameWidth", "frame_width"), ("FrameDepth", "frame_depth"),
        ]
        expected = [(name, "IfcReal", window[key]) for name, key in field_names]
        material = window["material"]
        expected.extend([
            ("Panes", "IfcInteger", window["panes"]),
            ("Material", "IfcLabel", material),
            ("MaterialName", "IfcLabel", snapshot["materials"][material]["name"]),
            ("UValue", "IfcReal", window["u_value"]),
            ("GValue", "IfcReal", window["g_value"]),
            ("FrameFraction", "IfcReal", window["frame_fraction"]),
        ])
        actual = []
        for offset, prop in enumerate(props.HasProperties):
            assert prop.id() == first + offset and prop.is_a() == "IfcPropertySingleValue"
            actual.append((prop.Name, prop.NominalValue.is_a(), prop.NominalValue.wrappedValue))
        assert actual == expected, tag
        types.append({"key": tag, "first": first, "type": typed.id(), "guid": typed.GlobalId})
    doors = snapshot["door_types"]
    assert len(doors) == len(document.by_type("IfcDoorType")) == 5
    door_fields = [
        ("Width", "IfcReal", "width"), ("Height", "IfcReal", "height"),
        ("FrameWidth", "IfcReal", "frame_width"), ("FrameDepth", "IfcReal", "frame_depth"),
        ("Leaves", "IfcLabel", "leaves"), ("Swing", "IfcLabel", "swing"),
        ("Material", "IfcLabel", "material"), ("UValue", "IfcReal", "u_value"),
    ]
    door_types = []
    for index, key in enumerate(sorted(doors)):
        door = doors[key]
        first = 416 + 10 * index
        typed = document.by_id(first + 9)
        assert typed.is_a() == "IfcDoorType"
        assert (typed.Tag, typed.Name, typed.PredefinedType, typed.ParameterTakesPrecedence) == (
            key, door["name"], "DOOR", False)
        operation = "DOUBLE_DOOR_SINGLE_SWING" if door["leaves"] == "Double" else "SINGLE_SWING_" + door["swing"].upper()
        assert typed.OperationType == operation, key
        props, = typed.HasPropertySets
        assert (props.id(), props.Name) == (first + 8, "Semio_Authoring")
        assert len(props.HasProperties) == len(door_fields)
        for row_id, (row, (label, nominal, property_key)) in enumerate(zip(props.HasProperties, door_fields), start=first):
            assert row.id() == row_id and row.is_a() == "IfcPropertySingleValue"
            assert (row.Name, row.NominalValue.is_a(), row.NominalValue.wrappedValue) == (label, nominal, door[property_key])
        door_types.append({"key": key, "guid": typed.GlobalId, "operation": operation, "rows": [first, typed.id()]})
    project = document.by_id(466)
    assert project.is_a() == "IfcProject"
    authored = snapshot["project"]
    assert (project.Name, project.Description, project.Phase) == (
        authored["name"], authored["description"], ";".join(authored["phase_names"]))
    assert [context.id() for context in project.RepresentationContexts] == [4]
    assert project.UnitsInContext.id() == 12
    return {"windows": types, "doors": door_types, "project": {"row": 466, "guid": project.GlobalId}}


def ring_measures(ring):
    """🧮️ Integrate circular-segment area and edge length from authored bulges."""
    area = perimeter = 0.0
    for i, vertex in enumerate(ring):
        start, end = vertex["point"], ring[(i + 1) % len(ring)]["point"]
        x, y = start["x"], start["y"]
        u, v = end["x"], end["y"]
        chord = math.hypot(u - x, v - y)
        area += (x * v - y * u) / 2
        bulge = vertex["bulge"]
        if bulge:
            sweep = 4 * math.atan(bulge)
            radius = chord * (1 + bulge * bulge) / (4 * abs(bulge))
            area += radius * radius * (sweep - math.sin(sweep)) / 2
            perimeter += radius * abs(sweep)
        else:
            perimeter += chord
    return abs(area), perimeter


def check_slab_quantities(slab, source, layers, usage):
    """📏️ Check material usage orientation and the six authored slab quantities."""
    width = sum(layer["thickness"] for layer in layers)
    assert (usage.id(), usage.LayerSetDirection, usage.DirectionSense) == (slab.id() + 1, "AXIS3", "NEGATIVE")
    assert math.isclose(usage.OffsetFromReferenceLine, width, abs_tol=1e-10)
    gross, perimeter = ring_measures(source["boundary"])
    holes = [ring_measures(ring) for ring in source["holes"]]
    net = gross - sum(area for area, _ in holes)
    perimeter += sum(length for _, length in holes)
    expected = [
        ("Width", "IfcQuantityLength", width), ("Perimeter", "IfcQuantityLength", perimeter),
        ("GrossArea", "IfcQuantityArea", gross), ("NetArea", "IfcQuantityArea", net),
        ("GrossVolume", "IfcQuantityVolume", gross * width), ("NetVolume", "IfcQuantityVolume", net * width),
    ]
    quantities, = [relation.RelatingPropertyDefinition for relation in slab.IsDefinedBy
                   if relation.RelatingPropertyDefinition.is_a("IfcElementQuantity")]
    assert quantities.Name == "Qto_SlabBaseQuantities"
    assert len(quantities.Quantities) == len(expected)
    for row, (label, kind, value) in zip(quantities.Quantities, expected, strict=True):
        assert (row.Name, row.is_a()) == (label, kind)
        assert math.isclose(row[3], value, rel_tol=0, abs_tol=1e-8), (slab.Tag, label, row[3], value)
    return quantities.id()


def check_slab_placement(document, snapshot):
    """🧱️ Check the placement, voided profile, and extrusion order for both holed slabs."""
    import math
    slabs = {row.Tag: row for row in document.by_type("IfcSlab")}
    measured = []
    for key in ["sl-g", "sl-u"]:
        slab = slabs[key]
        source_slab = snapshot["slabs"][key]
        assert (slab.Tag, slab.Name, slab.PredefinedType) == (key, source_slab["name"], "FLOOR")
        local = slab.ObjectPlacement
        axis = local.RelativePlacement
        relation, = slab.ContainedInStructure
        assert relation.RelatingStructure.ObjectType == source_slab["storey"], key
        assert local.PlacementRelTo == relation.RelatingStructure.ObjectPlacement, key
        typed, = slab.IsTypedBy
        assert typed.RelatingType.Tag == source_slab["slab_type"]
        materials = [link.RelatingMaterial for link in slab.HasAssociations if link.is_a("IfcRelAssociatesMaterial")]
        usage, = materials
        assert usage.is_a() == "IfcMaterialLayerSetUsage"
        authored_layers = snapshot["slab_types"][source_slab["slab_type"]]["layers"]
        quantities = check_slab_quantities(slab, source_slab, authored_layers, usage)
        emitted_layers = usage.ForLayerSet.MaterialLayers
        assert [(row.Material.Name, row.LayerThickness) for row in emitted_layers] == [
            (snapshot["materials"][row["material"]]["name"], row["thickness"]) for row in authored_layers]
        assert axis.is_a() == "IfcAxis2Placement3D"
        assert axis.Axis is None and axis.RefDirection is None, key
        x, y, z = axis.Location.Coordinates
        assert (x, y) == (0.0, 0.0) and math.isclose(z, -0.3, abs_tol=1e-12), key
        shape, = slab.Representation.Representations
        body, = shape.Items
        profile = body.SweptArea
        inner, = profile.InnerCurves
        outer = profile.OuterCurve
        assert shape.RepresentationType == "SweptSolid" and body.is_a() == "IfcExtrudedAreaSolid"
        assert profile.is_a() == "IfcArbitraryProfileDefWithVoids"
        assert body.ExtrudedDirection.DirectionRatios == (0.0, 0.0, 1.0)
        assert math.isclose(body.Depth, 0.3, abs_tol=1e-12), key
        order = [axis.Location.id(), axis.id(), local.id(), outer.id(), inner.id(),
                 profile.id(), body.id(), shape.id(), slab.Representation.id(), slab.id()]
        assert sorted(set(order)) == order, (key, order)
        measured.append({"key": key, "guid": slab.GlobalId, "order": order, "localZ": z, "depth": body.Depth, "type": typed.RelatingType.Tag, "materialLayers": len(emitted_layers), "usage": usage.id(), "quantities": quantities})
    return measured


def canonical_dms(value):
    """🧭️ Compute signed IFC geographic parts with carry in integer microseconds."""
    from decimal import Decimal, ROUND_HALF_UP

    scaled = int((Decimal(str(abs(value))) * 3_600_000_000).to_integral_value(rounding=ROUND_HALF_UP))
    degrees, remainder = divmod(scaled, 3_600_000_000)
    minutes, remainder = divmod(remainder, 60_000_000)
    seconds, microseconds = divmod(remainder, 1_000_000)
    sign = -1 if value < 0 else 1
    return tuple(sign * part for part in (degrees, minutes, seconds, microseconds))


def check_spatial_order(document, snapshot):
    """🗺️ Check authored site shape and the building/storey placement chain."""
    import math
    project, = document.by_type("IfcProject")
    site, = document.by_type("IfcSite")
    building, = document.by_type("IfcBuilding")
    source_site = snapshot["sites"][site.ObjectType]
    source_building = snapshot["buildings"][building.ObjectType]
    assert (project.id(), site.id(), building.id()) == (466, 475, 479)
    assert (site.Name, site.RefElevation, building.Name) == (
        source_site["name"], source_site["elevation"], source_building["name"])
    building_placement = building.ObjectPlacement
    building_axis = building_placement.RelativePlacement
    assert (building_axis.Location.id(), building_axis.id(), building_placement.id(), building.id()) == (476, 477, 478, 479)
    assert source_building["rotation"] == 0 and building_axis.Axis is None and building_axis.RefDirection is None
    assert building_placement.PlacementRelTo == site.ObjectPlacement
    assert building.ObjectPlacement.RelativePlacement.Location.Coordinates == (
        source_building["origin"]["x"], source_building["origin"]["y"], source_building["elevation"])
    for actual, expected in [(site.RefLatitude, source_site["latitude"]), (site.RefLongitude, source_site["longitude"])]:
        assert actual == canonical_dms(expected)
        degree, minute, second, millionth = actual
        assert math.isclose(degree + minute / 60 + (second + millionth / 1e6) / 3600, expected, abs_tol=1e-10)
    footprint, = site.Representation.Representations
    outline, = footprint.Items
    assert (site.ObjectPlacement.id(), outline.id(), footprint.id(), site.Representation.id()) == (467, 472, 473, 474)
    assert (footprint.ContextOfItems.id(), footprint.RepresentationIdentifier, footprint.RepresentationType) == (
        7, "FootPrint", "Curve2D")
    boundary = [(point["x"], point["y"]) for point in source_site["boundary"]]
    assert [point.Coordinates for point in outline.Points] == boundary + [boundary[0]]
    assert [point.id() for point in outline.Points] == [468, 469, 470, 471, 468]
    assert site.ObjectPlacement.PlacementRelTo is None and site.ObjectPlacement.RelativePlacement.id() == 2

    levels = sorted(snapshot["storeys"].items())
    assert len(document.by_type("IfcBuildingStorey")) == len(levels) == 4
    vectors_path = pathlib.Path(__file__).with_name("ifc-house-storey-placement-vectors.json")
    expected_storeys = json.loads(vectors_path.read_text(encoding="utf-8"))
    storeys = []
    for expected, (key, level) in zip(expected_storeys, levels, strict=True):
        assert key == expected["key"]
        row = document.by_id(expected["row"])
        position = level["level"]
        siblings = [entry for _, entry in levels if entry["building"] == level["building"]]
        elevation = sum(entry["height"] for entry in siblings if 0 <= entry["level"] < position)
        if position < 0:
            elevation = -sum(entry["height"] for entry in siblings if position <= entry["level"] < 0)
        assert row.is_a() == "IfcBuildingStorey" and (row.Name, row.ObjectType) == (level["name"], key)
        assert math.isclose(row.Elevation, elevation, abs_tol=1e-10)
        placement = row.ObjectPlacement
        axis = placement.RelativePlacement
        point = axis.Location
        assert placement.PlacementRelTo == building.ObjectPlacement
        assert axis.Axis is None and axis.RefDirection is None
        assert point.Coordinates == (0.0, 0.0, elevation)
        observed = {
            "key": key, "guid": row.GlobalId, "row": row.id(), "placement": placement.id(),
            "axis": axis.id(), "point": point.id(), "elevation": row.Elevation,
        }
        assert observed == expected, observed
        assert document.by_guid(expected["guid"]) == row
        storeys.append(observed)
    first_level = next(row["elevation"] for row in storeys
                       if snapshot["storeys"][row["key"]]["building"] == building.ObjectType)
    absolute_base = source_site["elevation"] + source_building["elevation"]
    assert building.ElevationOfRefHeight == round((absolute_base + first_level) - first_level, 9)
    assert building in [child for link in site.IsDecomposedBy for child in link.RelatedObjects]
    assert {row["row"] for row in storeys} == {
        child.id() for link in building.IsDecomposedBy for child in link.RelatedObjects}
    return {"site": site.id(), "latitude": site.RefLatitude, "longitude": site.RefLongitude, "building": building.id(), "buildingPlacement": building_placement.id(), "storeys": storeys}


def check_first_wall(document, snapshot):
    """🧱️ Check ordered Attic East tessellation, welded topology and authored roof parity."""
    vector = pathlib.Path(__file__).with_name("ifc-house-first-wall-vectors.json")
    expected = json.loads(vector.read_text(encoding="utf-8"))
    assert expected["key"] == min(snapshot["walls"])
    return check_welded_roof_wall(document, snapshot, expected)


def check_welded_roof_wall(document, snapshot, expected):
    """🧩️ Verify a source-derived joined wall tessellation in original IFC ordering."""
    from collections import Counter
    key = expected["key"]
    wall = snapshot["walls"][key]
    assert wall["location"] == "Center"
    start, end = (wall["axis"]["Line"][side] for side in ("start", "end"))
    assert start["x"] == end["x"]
    thickness = math.fsum(layer["thickness"] for layer in snapshot["wall_types"][wall["wall_type"]]["layers"])
    half = thickness / 2
    roof_link = wall["top"]["Roof"]
    roof = snapshot["roofs"][roof_link["roof"]]
    pitch = math.tan(roof["shape"]["Gable"]["pitch"])
    assert roof["shape"]["Gable"]["ridge_direction"] == 0
    y0, y1 = min(v["point"]["y"] for v in roof["footprint"]), max(v["point"]["y"] for v in roof["footprint"])
    center = (y0 + y1) / 2
    roof_span = (y1 - y0) / 2 + roof["overhang"]
    base = wall["base_offset"]
    ridge = snapshot["storeys"][wall["storey"]]["height"] + roof["base_offset"] + roof_link["offset"] + roof_span * pitch
    mesh = document.by_id(expected["mesh"])
    coordinates = mesh.Coordinates.CoordList
    assert mesh.is_a("IfcTriangulatedFaceSet") and mesh.Coordinates.id() == expected["pointList"]
    assert [list(pt[:2]) for pt in coordinates] == expected["plan"]
    assert len(set(coordinates)) == 10
    assert {pt[0] for pt in coordinates} == {start["x"] - half, start["x"] + half}
    for i, (_, y, z) in enumerate(coordinates, 1):
        wanted = ridge - abs(y - center) * pitch if i in expected["roofVertices"] else base
        assert math.isclose(z, wanted, abs_tol=1e-9, rel_tol=0)
    faces = mesh.CoordIndex
    assert [list(face) for face in faces] == expected["faces"]
    directed = Counter((a, b) for i, j, k in faces for a, b in ((i, j), (j, k), (k, i)))
    assert all(count == directed[(b, a)] == 1 for (a, b), count in directed.items())
    assert len(coordinates) - len(directed) // 2 + len(faces) == 2

    def tetrahedron(face):
        a, b, c = (coordinates[i - 1] for i in face)
        return (a[0] * (b[1] * c[2] - b[2] * c[1]) +
                a[1] * (b[2] * c[0] - b[0] * c[2]) +
                a[2] * (b[0] * c[1] - b[1] * c[0])) / 6

    span = abs(end["y"] - start["y"]) / 2
    volume = math.fsum(tetrahedron(face) for face in faces)
    analytic_volume = thickness * (2 * (ridge - base) * span - pitch * (span**2 + half**2 / 3))
    assert math.isclose(volume, analytic_volume, abs_tol=1e-8, rel_tol=0)
    product = document.by_guid(expected["guid"])
    assert product.is_a("IfcWall") and (product.id(), product.Tag, product.Name) == (expected["wall"], key, wall["name"])
    assert (product.ObjectPlacement.id(), product.Representation.id()) == (expected["placement"], expected["shape"])
    assert product.ObjectPlacement.PlacementRelTo.id() == 482
    assert product.ObjectPlacement.RelativePlacement.id() == 2
    axis, body = product.Representation.Representations
    assert (axis.RepresentationIdentifier, axis.RepresentationType, axis.ContextOfItems.id()) == ("Axis", "Curve2D", 6)
    assert (body.RepresentationIdentifier, body.RepresentationType, body.ContextOfItems.id()) == ("Body", "Tessellation", 5)
    outline, = axis.Items
    assert (axis.id(), outline.id(), body.id(), body.Items) == (expected["axis"], expected["outline"], expected["body"], (mesh,))
    assert [point.Coordinates for point in outline.Points] == [(start["x"], start["y"]), (end["x"], end["y"])]
    if "axisPoints" in expected:
        assert [point.id() for point in outline.Points] == expected["axisPoints"]
    usage = document.by_id(expected["usage"])
    layers = snapshot["wall_types"][wall["wall_type"]]["layers"]
    assert (usage.LayerSetDirection, usage.DirectionSense, usage.OffsetFromReferenceLine) == ("AXIS2", "NEGATIVE", half)
    assert [layer.LayerThickness for layer in usage.ForLayerSet.MaterialLayers] == [layer["thickness"] for layer in layers]
    relation = document.by_id(expected["relation"])
    props = relation.RelatingPropertyDefinition
    assert (relation.RelatedObjects, props.id(), props.Name) == ((product,), expected["properties"], "Semio_WallAttach")
    assert (props.GlobalId, relation.GlobalId) == (expected["propertyGuid"], expected["propertyRelationGuid"])
    fields = [
        ("TopKind", "IfcLabel", "Roof"), ("TopTarget", "IfcLabel", roof_link["roof"]),
        ("TopOffset", "IfcReal", roof_link["offset"]), ("TopHeight", "IfcReal", 0.0),
        ("BaseSlab", "IfcLabel", wall.get("base_slab") or ""), ("BaseOffset", "IfcReal", base),
        ("Height", "IfcReal", ridge - base), ("BaseLevel", "IfcReal", base),
    ]
    assert len(props.HasProperties) == len(fields)
    for position, (prop, (name, kind, value)) in enumerate(zip(props.HasProperties, fields), expected["properties"] - len(fields)):
        assert prop.is_a("IfcPropertySingleValue") and (prop.id(), prop.Name) == (position, name)
        assert prop.Description is None and prop.Unit is None and prop.NominalValue.is_a(kind)
        actual = prop.NominalValue.wrappedValue
        assert actual == value if isinstance(value, str) else math.isclose(actual, value, abs_tol=1e-9, rel_tol=0)
    return {"key": key, "guid": expected["guid"], "rows": [mesh.Coordinates.id(), product.id()], "vertices": len(coordinates), "triangles": len(faces), "volume": volume}


def check_roof_wall_extrusions(document, snapshot):
    """🪚️ Verify the two straight roof-constrained walls represented as swept solids."""
    vectors = pathlib.Path(__file__).with_name("ifc-house-roof-wall-extrusions.json")
    result = []
    for expected in json.loads(vectors.read_text(encoding="utf-8")):
        key = expected["key"]
        wall = snapshot["walls"][key]
        predecessor = document.by_id(expected["predecessor"])
        assert expected["predecessor"] + 1 == expected["points"][0]
        assert predecessor.is_a("IfcRelDefinesByProperties") and predecessor.RelatingPropertyDefinition.Name == "Semio_WallAttach"
        previous, = predecessor.RelatedObjects
        keys = sorted(snapshot["walls"])
        assert previous.is_a("IfcWall") and previous.Tag == keys[keys.index(key) - 1]
        roof_link = wall["top"]["Roof"]
        roof = snapshot["roofs"][roof_link["roof"]]
        start, end = (wall["axis"]["Line"][side] for side in ("start", "end"))
        assert start["y"] == end["y"] and roof["shape"]["Gable"]["ridge_direction"] == 0
        ys = [vertex["point"]["y"] for vertex in roof["footprint"]]
        y0, y1 = min(ys), max(ys)
        assert start["y"] in (y0, y1)
        pitch = math.tan(roof["shape"]["Gable"]["pitch"])
        expected_top = snapshot["storeys"][wall["storey"]]["height"] + roof["base_offset"] + roof_link["offset"] + roof["overhang"] * pitch
        expected_depth = expected_top - wall["base_offset"]

        product = document.by_guid(expected["guid"])
        assert product.is_a("IfcWall") and (product.id(), product.Tag, product.Name) == (expected["wall"], key, wall["name"])
        placement = product.ObjectPlacement
        assert (placement.id(), placement.PlacementRelTo.id(), placement.RelativePlacement.id()) == (expected["placement"], 482, 2)
        assert product.Representation.id() == expected["shape"]
        axis, body = product.Representation.Representations
        assert (axis.id(), axis.RepresentationIdentifier, axis.RepresentationType, axis.ContextOfItems.id()) == (expected["axis"], "Axis", "Curve2D", 6)
        assert (body.id(), body.RepresentationIdentifier, body.RepresentationType, body.ContextOfItems.id()) == (expected["body"], "Body", "SweptSolid", 5)
        outline, = axis.Items
        assert outline.id() == expected["outline"]
        assert [p.id() for p in outline.Points] == expected["axisPoints"]
        assert [p.Coordinates for p in outline.Points] == [(start["x"], start["y"]), (end["x"], end["y"])]
        extrusion, = body.Items
        assert extrusion.is_a("IfcExtrudedAreaSolid") and extrusion.id() == expected["extrusion"]
        assert math.isclose(extrusion.Depth, expected_depth, abs_tol=1e-9, rel_tol=0)
        assert extrusion.Position.id() == 2
        assert (extrusion.ExtrudedDirection.id(), extrusion.ExtrudedDirection.DirectionRatios) == (expected["direction"], (0.0, 0.0, 1.0))
        profile = extrusion.SweptArea
        assert profile.is_a("IfcArbitraryClosedProfileDef") and profile.id() == expected["profile"]
        assert (profile.ProfileType, profile.OuterCurve.id()) == ("AREA", expected["footprintCurve"])
        points = profile.OuterCurve.Points
        assert [p.id() for p in points] == expected["points"]
        assert [list(p.Coordinates) for p in points] == expected["footprint"]
        assert points[0] == points[-1] and len(set(points[:-1])) == 4
        layers = snapshot["wall_types"][wall["wall_type"]]["layers"]
        thickness = math.fsum(layer["thickness"] for layer in layers)
        assert math.isclose(max(p.Coordinates[1] for p in points) - min(p.Coordinates[1] for p in points), thickness, abs_tol=1e-12)
        usage = document.by_id(expected["usage"])
        assert (usage.LayerSetDirection, usage.DirectionSense, usage.OffsetFromReferenceLine) == ("AXIS2", "NEGATIVE", thickness / 2)
        result.append({"key": key, "guid": product.GlobalId, "rows": [points[0].id(), product.id()], "depth": extrusion.Depth})
    return result


def check_roof_wall_links(document, snapshot):
    """🪢️ Verify that each attic wall links to its authored storey, type and layer usage."""
    vectors = pathlib.Path(__file__).with_name("ifc-house-roof-wall-links.json")
    indexed = json.loads(vectors.read_text(encoding="utf-8"))
    for expected in indexed:
        key = expected["key"]
        authored = snapshot["walls"][key]
        wall = document.by_id(expected["wall"])
        assert wall.is_a("IfcWall") and (wall.Tag, wall.Name) == (key, authored["name"])
        type_relation, = wall.IsTypedBy
        material_relation, = [association for association in wall.HasAssociations if association.is_a("IfcRelAssociatesMaterial")]
        containment, = wall.ContainedInStructure
        assert type_relation.is_a("IfcRelDefinesByType")
        assert containment.is_a("IfcRelContainedInSpatialStructure")
        assert wall in type_relation.RelatedObjects and wall in material_relation.RelatedObjects and wall in containment.RelatedElements
        wall_type = type_relation.RelatingType
        storey = containment.RelatingStructure
        usage = material_relation.RelatingMaterial
        assert wall_type.is_a("IfcWallType") and wall_type.Tag == authored["wall_type"]
        assert storey.is_a("IfcBuildingStorey") and storey.ObjectType == authored["storey"]
        assert usage.is_a("IfcMaterialLayerSetUsage")
        observed = {
            "key": key, "wall": wall.id(), "type": wall_type.id(), "typeRelation": type_relation.id(),
            "material": usage.id(), "materialRelation": material_relation.id(), "container": storey.id(),
            "containerRelation": containment.id(), "layerSet": usage.ForLayerSet.id(),
        }
        assert observed == expected, observed
        assert not wall.HasOpenings
    return indexed


def check_basement_bay(document, snapshot):
    """🌀️ Verify the next source-ordered wall uses its authored arc and exact reused references."""
    vector = pathlib.Path(__file__).with_name("ifc-house-basement-bay-vectors.json")
    expected = json.loads(vector.read_text(encoding="utf-8"))
    key = expected["key"]
    assert sorted(snapshot["walls"])[4] == key
    authored = snapshot["walls"][key]
    arc = authored["axis"]["Arc"]
    start, end = [[arc[vertex][axis] for axis in ("x", "y")] for vertex in ("start", "end")]
    assert start[0] == end[0] and start[1] < end[1] and arc["bulge"] > 0 and authored["location"] == "Center"
    length = end[1] - start[1]
    bulge = arc["bulge"]
    radius = length * (1 + bulge * bulge) / (4 * bulge)
    center = (start[0] - length * (1 - bulge * bulge) / (4 * bulge), (start[1] + end[1]) / 2)
    layers = snapshot["wall_types"][authored["wall_type"]]["layers"]
    half = math.fsum(layer["thickness"] for layer in layers) / 2
    wall = document.by_guid(expected["guid"])
    assert wall.is_a("IfcWall") and (wall.id(), wall.Tag, wall.Name) == (expected["wall"], key, authored["name"])
    assert (wall.ObjectPlacement.id(), wall.ObjectPlacement.PlacementRelTo.id(), wall.ObjectPlacement.RelativePlacement.id()) == tuple(expected["placement"])
    axis, body = wall.Representation.Representations
    outline, = axis.Items
    solid, = body.Items
    assert (axis.id(), outline.id(), body.id(), solid.id(), wall.Representation.id()) == tuple(expected["shape"])
    assert (axis.RepresentationIdentifier, axis.RepresentationType, body.RepresentationIdentifier, body.RepresentationType) == ("Axis", "Curve2D", "Body", "SweptSolid")
    storey = snapshot["storeys"][authored["storey"]]
    depth = storey["height"] + authored["top"]["StoreyTop"]["offset"] - authored["base_offset"]
    assert solid.is_a("IfcExtrudedAreaSolid") and math.isclose(solid.Depth, depth, abs_tol=1e-9, rel_tol=0)
    assert (solid.Position.id(), solid.ExtrudedDirection.id()) == tuple(expected["sweepRefs"])
    assert solid.ExtrudedDirection.DirectionRatios == (0.0, 0.0, 1.0)
    profile = solid.SweptArea
    contour = profile.OuterCurve
    assert (profile.id(), profile.ProfileType, contour.id(), contour.SelfIntersect) == (expected["profile"], "AREA", expected["contour"], False)
    assert [segment.id() for segment in contour.Segments] == expected["segments"]
    assert all(segment.Transition == "CONTINUOUS" and segment.SameSense for segment in contour.Segments)
    exterior, end_join, interior, start_join = [segment.ParentCurve for segment in contour.Segments]
    assert (exterior.id(), end_join.id(), interior.id(), start_join.id()) == tuple(expected["curves"])
    for curve, wanted_radius, sense, trims in ((exterior, radius + half, True, expected["trimIds"][0]), (interior, radius - half, False, expected["trimIds"][1]), (outline, radius, True, expected["trimIds"][2])):
        assert curve.is_a("IfcTrimmedCurve") and curve.SenseAgreement == sense and curve.MasterRepresentation == "CARTESIAN"
        assert curve.BasisCurve.is_a("IfcCircle") and math.isclose(curve.BasisCurve.Radius, wanted_radius, abs_tol=1e-9, rel_tol=0)
        assert curve.BasisCurve.Position.id() == expected["circlePlacement"] and curve.BasisCurve.Position.Location.Coordinates == center
        endpoints = (curve.Trim1[0], curve.Trim2[0])
        assert [point.id() for point in endpoints] == trims
        for point in endpoints:
            assert math.isclose(math.dist(center, point.Coordinates), wanted_radius, abs_tol=1e-9, rel_tol=0)
    assert end_join.Points == (exterior.Trim2[0], interior.Trim1[0]) and start_join.Points == (interior.Trim2[0], exterior.Trim1[0])
    assert [list(point.Coordinates) for point in (outline.Trim1[0], outline.Trim2[0])] == [start, end]
    predecessor = document.by_id(expected["priorWallAttachment"])
    previous, = predecessor.RelatedObjects
    assert previous.is_a("IfcWall") and previous.Tag == sorted(snapshot["walls"])[3]
    assert predecessor.RelatingPropertyDefinition.Name == "Semio_WallAttach"
    assert exterior.BasisCurve.Position.Location.id() == expected["circleCenter"]
    assert exterior.BasisCurve.id() == expected["exteriorCircle"]
    assert interior.BasisCurve.id() == expected["innerCircle"]
    assert outline.BasisCurve.id() == expected["axisCircle"]
    assert [list(point.Coordinates) for point in (exterior.Trim1[0], exterior.Trim2[0])] == expected["outerTrimCoordinates"]
    assert [list(point.Coordinates) for point in (interior.Trim1[0], interior.Trim2[0])] == expected["innerTrimCoordinates"]
    assert exterior.Trim1[0].id() == expected["priorWallAttachment"] + 1
    assert wall.ContainedInStructure[0].RelatingStructure.ObjectType == authored["storey"] and not wall.HasOpenings
    usage = document.by_id(expected["materialUsage"])
    assert usage.ForLayerSet.id() == expected["layerSet"] and math.isclose(usage.OffsetFromReferenceLine, half, abs_tol=1e-9, rel_tol=0)
    assert (usage.LayerSetDirection, usage.DirectionSense) == ("AXIS2", "NEGATIVE")
    relation, = [item for item in wall.HasAssociations if item.is_a("IfcRelAssociatesMaterial")]
    assert relation.RelatingMaterial == usage
    return {"key": key, "first": exterior.Trim1[0].id(), "wall": wall.id(), "depth": depth, "radius": radius}


def main():
    """🧪️ Verify capture parity with the pinned IfcOpenShell installation."""
    assert importlib.metadata.version("ifcopenshell") == "0.8.4.post1"
    authored, warm, modified = sys.argv[1:]
    snapshot = json.loads(pinned(authored, "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"))
    expected = check(warm, "86eb1eb50f2bc316b46bbb7779b0a4770e77cd947856ef5d0950ad914d1b2025", snapshot)
    assert check(modified, "086009f7b431d1599100a2f9360da21428ac8a69122a747503e6777c07043195", snapshot) == expected
    slab_placement = check_slab_placement(ifcopenshell.open(warm), snapshot)
    assert check_slab_placement(ifcopenshell.open(modified), snapshot) == slab_placement
    spatial = check_spatial_order(ifcopenshell.open(warm), snapshot)
    assert check_spatial_order(ifcopenshell.open(modified), snapshot) == spatial
    first_wall = check_first_wall(ifcopenshell.open(warm), snapshot)
    assert check_first_wall(ifcopenshell.open(modified), snapshot) == first_wall
    west_vector_path = pathlib.Path(__file__).with_name("ifc-house-west-wall-vectors.json")
    west_vector = json.loads(west_vector_path.read_text(encoding="utf-8"))
    west_wall = check_welded_roof_wall(ifcopenshell.open(warm), snapshot, west_vector)
    assert check_welded_roof_wall(ifcopenshell.open(modified), snapshot, west_vector) == west_wall
    roof_walls = check_roof_wall_extrusions(ifcopenshell.open(warm), snapshot)
    assert check_roof_wall_extrusions(ifcopenshell.open(modified), snapshot) == roof_walls
    roof_links = check_roof_wall_links(ifcopenshell.open(warm), snapshot)
    assert check_roof_wall_links(ifcopenshell.open(modified), snapshot) == roof_links
    bay = check_basement_bay(ifcopenshell.open(warm), snapshot)
    assert check_basement_bay(ifcopenshell.open(modified), snapshot) == bay
    print(json.dumps({"basementBay": bay, "firstWall": first_wall, "westWall": west_wall, "roofWallExtrusions": roof_walls, "roofWallLinks": roof_links, "spatial": spatial, "slabPlacement": slab_placement, "reader": "IfcOpenShell 0.8.4.post1", "windows": expected["windows"], "windowRows": [351, 415], "doors": expected["doors"], "project": expected["project"], "captures": 2}))


if __name__ == "__main__":
    main()
