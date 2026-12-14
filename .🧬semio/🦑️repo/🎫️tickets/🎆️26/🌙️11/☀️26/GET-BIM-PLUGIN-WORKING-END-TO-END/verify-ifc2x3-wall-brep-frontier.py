"""Inspect historical wall topology and validate any IFC2X3 faceted BREP."""
import collections
import math
import sys
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).resolve().parent
workspace = Path.cwd()
default2 = workspace / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🏠️house/🏠️house.ifc"
default4 = ticket / "🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc"
path2 = Path(sys.argv[1]) if len(sys.argv) > 1 else default2
path4 = Path(sys.argv[2]) if len(sys.argv) > 2 else default4

def items(wall):
    if wall.Representation is None:
        return []
    return [i for rep in wall.Representation.Representations if rep.RepresentationIdentifier == "Body" for i in rep.Items]

def check_closed_faces(faces):
    edges = collections.Counter()
    for points in faces:
        assert len(points) >= 3 and len(set(points)) == len(points)
        for a,b in zip(points, points[1:] + points[:1]):
            assert a != b
            edges[tuple(sorted((a,b)))] += 1
    assert edges and all(n == 2 for n in edges.values()), "shell has open or non-manifold edge"
    return len(edges)

f2 = ifcopenshell.open(str(path2))
assert f2.schema == "IFC2X3"
walls2 = f2.by_type("IfcWall")
breps = [(w, i) for w in walls2 for i in items(w) if i.is_a("IfcFacetedBrep")]
for wall, brep in breps:
    faces = []
    for face in brep.Outer.CfsFaces:
        assert len(face.Bounds) == 1 and face.Bounds[0].Bound.is_a("IfcPolyLoop")
        faces.append([tuple(float(v) for v in point.Coordinates) for point in face.Bounds[0].Bound.Polygon])
    print("IFC2X3 BREP", wall.Tag, len(faces), "faces", check_closed_faces(faces), "closed edges")
print("IFC2X3 walls", len(walls2), "faceted BREP walls", len(breps))
if not breps:
    assert len(walls2) == 7
    assert all(any(i.is_a("IfcExtrudedAreaSolid") for i in items(w)) for w in walls2)

# Positive generic BREP reference: the legacy beam b-2 owns exactly one body.
beams = [e for e in f2.by_type("IfcBeam") if e.Tag == "b-2"]
assert len(beams) == 1
positive = [i for i in items(beams[0]) if i.is_a("IfcFacetedBrep")]
assert len(positive) == 1 and positive[0].Outer.is_a("IfcClosedShell")
faces = []
for face in positive[0].Outer.CfsFaces:
    assert face.is_a("IfcFace") and len(face.Bounds) == 1
    bound = face.Bounds[0]
    assert bound.is_a("IfcFaceOuterBound") and bound.Bound.is_a("IfcPolyLoop")
    coords = [tuple(float(v) for v in point.Coordinates) for point in bound.Bound.Polygon]
    assert len(coords) == 3 and all(len(point) == 3 and all(math.isfinite(x) for x in point) for point in coords)
    a,b,c = coords
    u = tuple(b[i] - a[i] for i in range(3))
    v = tuple(c[i] - a[i] for i in range(3))
    cross = (u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0])
    assert sum(x*x for x in cross) > 1e-24
    faces.append(coords)
assert len(faces) == 12 and check_closed_faces(faces) == 18
print("IFC2X3 beam b-2 owns one faceted BREP: 12 nondegenerate faces, 18 closed edges")

f4 = ifcopenshell.open(str(path4))
assert f4.schema == "IFC4"
matches = [w for w in f4.by_type("IfcWall") if w.Tag == "w-a-east"]
assert len(matches) == 1
triangles = [i for i in items(matches[0]) if i.is_a("IfcTriangulatedFaceSet")]
assert len(triangles) == 1
mesh = triangles[0]
vertices = [tuple(float(x) for x in p) for p in mesh.Coordinates.CoordList]
faces = [tuple(i-1 for i in face) for face in mesh.CoordIndex]
assert len(vertices) == 10 and len(set(vertices)) == 10 and len(faces) == 16
assert all(len(face) == 3 and all(0 <= i < len(vertices) for i in face) for face in faces)
assert len({i for face in faces for i in face}) == 10
edges = check_closed_faces([list(face) for face in faces])
assert edges == 24
print("IFC4 w-a-east: 10 vertices, 16 triangles, 24 closed edges")
