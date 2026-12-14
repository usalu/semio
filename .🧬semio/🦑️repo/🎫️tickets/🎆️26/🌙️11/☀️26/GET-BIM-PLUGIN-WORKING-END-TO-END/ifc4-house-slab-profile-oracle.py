from pathlib import Path
import argparse
import hashlib
import json
import math

import ifcopenshell

parser = argparse.ArgumentParser()
parser.add_argument("snapshot", type=Path)
parser.add_argument("ifc", type=Path)
parser.add_argument("--expected-sha256")
args = parser.parse_args()
spec = json.loads(Path(__file__).with_name("ifc4-house-slab-profile-vectors.json").read_text())
source = args.snapshot.read_bytes()
assert hashlib.sha256(source).hexdigest() == spec["sourceSha256"]
authored = json.loads(source)["slabs"]
ifc_sha = hashlib.sha256(args.ifc.read_bytes()).hexdigest()
if args.expected_sha256:
    assert ifc_sha == args.expected_sha256
model = ifcopenshell.open(str(args.ifc))
assert model.schema == spec["schema"]

def coordinates(vertex):
    x, y = vertex["point"]["x"], vertex["point"]["y"]
    return (x, y)

def point_list(polyline):
    assert polyline.is_a("IfcPolyline")
    return [point.Coordinates for point in polyline.Points]

def normalized_straight_ring(ring, ordered_ccw):
    points = [coordinates(vertex) for vertex in ring]
    assert all(vertex.get("bulge", 0) == 0 for vertex in ring)
    area_twice = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(points, points[1:] + points[:1]))
    assert area_twice != 0
    if (area_twice > 0) != ordered_ccw:
        points = points[:1] + points[:0:-1]
    return points + points[:1]

for entry in spec["profiles"]:
    slab = authored[entry["source"]]
    [product] = [item for item in model.by_type("IfcSlab") if item.Tag == entry["source"]]
    assert product.Name == slab["name"]
    [solid] = [
        item for representation in product.Representation.Representations
        for item in representation.Items if item.is_a("IfcExtrudedAreaSolid")
    ]
    assert solid.Depth == entry["thickness"]
    profile = solid.SweptArea
    assert profile.is_a() == entry["profile"]
    outer = profile.OuterCurve
    assert outer.is_a() == entry["outer"]
    boundary = slab["boundary"]
    if outer.is_a("IfcPolyline"):
        assert point_list(outer) == normalized_straight_ring(boundary, ordered_ccw=True)
    else:
        assert len(outer.Segments) == len(boundary)
        for i, segment in enumerate(outer.Segments):
            a, b = coordinates(boundary[i]), coordinates(boundary[(i + 1) % len(boundary)])
            bulge = boundary[i].get("bulge", 0)
            curve = segment.ParentCurve
            assert segment.is_a("IfcCompositeCurveSegment")
            assert segment.Transition == "CONTINUOUS"
            assert segment.SameSense
            if bulge == 0:
                assert point_list(curve) == [a, b]
            else:
                assert curve.is_a("IfcTrimmedCurve")
                assert curve.Trim1[0].Coordinates == a and curve.Trim2[0].Coordinates == b
                assert curve.MasterRepresentation == "CARTESIAN"
                assert curve.SenseAgreement == (bulge > 0)
                assert curve.BasisCurve.is_a("IfcCircle")
                radius = math.dist(a, b) * (1 + bulge * bulge) / (4 * abs(bulge))
                assert math.isclose(curve.BasisCurve.Radius, radius, abs_tol=1e-9)
                midpoint = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
                offset = (1 - bulge * bulge) / (4 * bulge)
                center = (
                    midpoint[0] - (b[1] - a[1]) * offset,
                    midpoint[1] + (b[0] - a[0]) * offset,
                )
                assert all(
                    math.isclose(actual, expected, rel_tol=0, abs_tol=1e-9)
                    for actual, expected in zip(curve.BasisCurve.Position.Location.Coordinates, center, strict=True)
                )
    holes = getattr(profile, "InnerCurves", None) or []
    assert len(holes) == len(slab["holes"])
    for hole, ring in zip(holes, slab["holes"]):
        assert point_list(hole) == normalized_straight_ring(ring, ordered_ccw=False)
print(ifcopenshell.version, model.schema, ifc_sha, "verified 4 authored slab profiles")
