"""🧪️ Cross-check swept wall row order and reject plausible graph mutations."""

import json
import pathlib
import sys

import ifcopenshell

import runpy

verifiers = runpy.run_path(
    str(pathlib.Path(__file__).with_name("verify-ifc-house-window-inventory.py"))
)
check_roof_wall_extrusions = verifiers["check_roof_wall_extrusions"]
check_welded_roof_wall = verifiers["check_welded_roof_wall"]
check_basement_bay = verifiers["check_basement_bay"]


def refuse(document, snapshot, entity, attribute, replacement, verify=check_roof_wall_extrusions):
    """🔎️ Require rejection after precisely one IFC attribute changes."""
    original = getattr(entity, attribute)
    setattr(entity, attribute, replacement)
    try:
        try:
            verify(document, snapshot)
        except AssertionError:
            return
        raise AssertionError(f"accepted altered {entity.is_a()}.{attribute}")
    finally:
        setattr(entity, attribute, original)


def main():
    """🏠️ Verify each captured House and check both swept walls independently."""
    snapshot_path, *captures = map(pathlib.Path, sys.argv[1:])
    if not captures or ifcopenshell.version != "0.8.4.post1":
        raise RuntimeError("expected captured IFC files and pinned IfcOpenShell")
    snapshot = json.loads(snapshot_path.read_text(encoding="utf-8"))
    west_vector_path = pathlib.Path(__file__).with_name("ifc-house-west-wall-vectors.json")
    west_vector = json.loads(west_vector_path.read_text(encoding="utf-8"))
    results = []
    for path in captures:
        document = ifcopenshell.open(str(path))
        observed = check_roof_wall_extrusions(document, snapshot)
        north = document.by_guid(observed[0]["guid"])
        definition = north.Representation
        axis, body = definition.Representations
        outline, = axis.Items
        refuse(document, snapshot, definition, "Representations", (body, axis))
        refuse(document, snapshot, body, "ContextOfItems", axis.ContextOfItems)
        refuse(document, snapshot, outline, "Points", tuple(reversed(outline.Points)))
        refuse(document, snapshot, north, "Tag", observed[1]["key"])
        material = document.by_id(north.id() + 1)
        assert material.is_a("IfcMaterialLayerSetUsage") and material.ForLayerSet.id() == 253
        refuse(document, snapshot, material, "OffsetFromReferenceLine", 0.18)

        south = document.by_guid(observed[1]["guid"])
        south_axis, south_body = south.Representation.Representations
        south_outline, = south_axis.Items
        extrusion, = south_body.Items
        predecessor = document.by_id(540)
        assert predecessor.RelatedObjects == (north,)
        refuse(document, snapshot, predecessor, "RelatedObjects", (south,))
        direction = document.create_entity("IfcDirection", extrusion.ExtrudedDirection.DirectionRatios)
        refuse(document, snapshot, extrusion, "ExtrudedDirection", direction)
        document.remove(direction)
        existing, end = south_outline.Points
        duplicate = document.create_entity("IfcCartesianPoint", existing.Coordinates)
        refuse(document, snapshot, south_outline, "Points", (duplicate, end))
        document.remove(duplicate)

        assert check_welded_roof_wall(document, snapshot, west_vector)["rows"] == [565, 572]
        west = document.by_guid(west_vector["guid"])
        west_axis, west_body = west.Representation.Representations
        west_outline, = west_axis.Items
        assert [point.id() for point in west_outline.Points] == [524, 468]
        assert document.by_id(564).RelatedObjects == (south,)
        assert west_body.Items[0].Coordinates.id() == 565
        def verify_west(document, snapshot):
            assert document.by_id(564).RelatedObjects == (south,)
            return check_welded_roof_wall(document, snapshot, west_vector)
        refuse(document, snapshot, document.by_id(564), "RelatedObjects", (north,), verify_west)
        face_set, = west_body.Items
        refuse(document, snapshot, face_set, "CoordIndex", tuple(reversed(face_set.CoordIndex)), verify_west)

        bay = check_basement_bay(document, snapshot)
        assert bay["first"] == 584
        contour = document.by_id(600)
        segments = contour.Segments
        refuse(document, snapshot, contour, "Segments", segments[1:] + segments[:1], check_basement_bay)
        refuse(document, snapshot, contour, "SelfIntersect", True, check_basement_bay)
        first_trim = document.by_id(584)
        second_trim = document.by_id(585)
        refuse(document, snapshot, first_trim, "Coordinates", second_trim.Coordinates, check_basement_bay)
        west_attachment = document.by_id(583)
        refuse(document, snapshot, west_attachment, "RelatedObjects", (south,), check_basement_bay)
        placement = document.by_id(587)
        center = document.create_entity("IfcCartesianPoint", placement.Location.Coordinates)
        refuse(document, snapshot, placement, "Location", center, check_basement_bay)
        document.remove(center)
        trim = document.by_id(589)
        basis = trim.BasisCurve
        duplicate_circle = document.create_entity("IfcCircle", basis.Position, basis.Radius)
        refuse(document, snapshot, trim, "BasisCurve", duplicate_circle, check_basement_bay)
        document.remove(duplicate_circle)
        inner_circle = document.by_id(595)
        shared_axis = inner_circle.Position
        duplicate_axis = document.create_entity("IfcAxis2Placement2D", shared_axis.Location)
        refuse(document, snapshot, inner_circle, "Position", duplicate_axis, check_basement_bay)
        document.remove(duplicate_axis)
        axis_circle = document.by_id(606)
        refuse(document, snapshot, axis_circle, "Radius", inner_circle.Radius, check_basement_bay)
        extrusion = document.by_id(603)
        up = document.create_entity("IfcDirection", extrusion.ExtrudedDirection.DirectionRatios)
        refuse(document, snapshot, extrusion, "ExtrudedDirection", up, check_basement_bay)
        document.remove(up)
        usage = document.by_id(612)
        refuse(document, snapshot, usage, "LayerSetDirection", "AXIS1", check_basement_bay)
        refuse(document, snapshot, usage, "OffsetFromReferenceLine", 0.18, check_basement_bay)
        connector = document.by_id(592)
        refuse(document, snapshot, connector, "Points", tuple(reversed(connector.Points)), check_basement_bay)
        inside_end = document.by_id(591)
        inside_start = document.by_id(594)
        refuse(document, snapshot, inside_end, "Coordinates", inside_start.Coordinates, check_basement_bay)
        assert check_roof_wall_extrusions(document, snapshot) == observed
        results.append({"wall": north.id(), "axis": axis.id(), "body": body.id(), "definition": definition.id(), "west_definition": west.Representation.id(), "basement_bay_first": bay["first"]})
    print(json.dumps({"captures": results, "negative_cases": 23 * len(results)}))


if __name__ == "__main__":
    main()
