from collections import Counter
from hashlib import sha256
from pathlib import Path
import json

import ifcopenshell

ticket = Path(__file__).parent
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
prior_points = {(0.0, 0.0, z) for z in (0.0, 5.5, -2.6, 2.8)} | {(6.0, 9.0, 0.3)}
expected_triangles = (
    (1, 2, 3), (4, 5, 6), (1, 7, 2), (4, 6, 8), (1, 9, 7), (4, 8, 10), (3, 2, 6), (3, 6, 5),
    (2, 7, 8), (2, 8, 6), (7, 9, 10), (7, 10, 8), (9, 1, 4), (9, 4, 10), (1, 3, 5), (1, 5, 4),
)

for capture in captures:
    artifact = ticket / capture["path"]
    assert sha256(artifact.read_bytes()).hexdigest() == capture["sha256"]
    source = ifcopenshell.open(str(artifact))
    wall = source.by_id(503)
    assert (wall.is_a(), wall.Tag, wall.Name) == ("IfcWall", "w-a-east", "Attic East")
    geometry = next(representation for representation in wall.Representation.Representations if representation.RepresentationIdentifier == "Body")
    tessellation, = geometry.Items
    assert tessellation.is_a("IfcTriangulatedFaceSet")
    coordinates = tessellation.Coordinates.CoordList
    triangles = tessellation.CoordIndex
    assert len(set(coordinates)) == 10 and set(coordinates).isdisjoint(prior_points)
    assert triangles == expected_triangles
    edges = Counter((a, b) for i, j, k in triangles for a, b in ((i, j), (j, k), (k, i)))
    assert len(edges) == 48 and all(count == edges[b, a] == 1 for (a, b), count in edges.items())

    target = ifcopenshell.file(schema="IFC2X3")
    points = [target.create_entity("IfcCartesianPoint", Coordinates=point) for point in coordinates]
    faces = []
    for triangle in triangles:
        loop = target.create_entity("IfcPolyLoop", Polygon=[points[number - 1] for number in triangle])
        bound = target.create_entity("IfcFaceOuterBound", Bound=loop, Orientation=True)
        faces.append(target.create_entity("IfcFace", Bounds=[bound]))
    shell = target.create_entity("IfcClosedShell", CfsFaces=faces)
    body = target.create_entity("IfcFacetedBrep", Outer=shell)

    reopened = ifcopenshell.file.from_string(target.to_string())
    body = reopened.by_type("IfcFacetedBrep")[0]
    assert body.Outer.is_a("IfcClosedShell")
    recovered = tuple(tuple(point.Coordinates for point in face.Bounds[0].Bound.Polygon) for face in body.Outer.CfsFaces)
    assert recovered == tuple(tuple(coordinates[i - 1] for i in triangle) for triangle in triangles)
    relative_ids = [face.id() for face in body.Outer.CfsFaces]
    assert relative_ids == list(range(13, 59, 3))
    assert body.Outer.id() == 59 and body.id() == 60
    print(f"{artifact.relative_to(ticket)}: 10 points, 16 oriented faces, and IFC2X3 BREP round-trip agree")
