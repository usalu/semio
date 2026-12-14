from pathlib import Path
import hashlib
import json
import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "house-space-profiles.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]

def validate_ring(ids, points, count):
    assert len(ids) == len(points) == count
    assert ids[0] == ids[-1]
    assert all(len(point) == 2 for point in points)
    assert all(a != b for a, b in zip(ids, ids[1:]))
    twice_area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(points, points[1:]))
    assert twice_area > 0

def check_rejected(ids, points, count):
    try:
        validate_ring(ids, points, count)
    except AssertionError:
        return
    raise AssertionError("invalid loop accepted")

for capture in captures:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    graph = ifcopenshell.open(str(path))
    assert [(space.ObjectType, space.id()) for space in graph.by_type("IfcSpace")] == [(case["key"], case["space"]) for case in vectors]
    for case in vectors:
        space = graph[case["space"]]
        shape, = space.Representation.Representations
        solid, = shape.Items
        assert solid.is_a("IfcExtrudedAreaSolid")
        profile = solid.SweptArea
        assert profile.is_a() == "IfcArbitraryClosedProfileDef"
        curve = profile.OuterCurve
        assert curve.is_a("IfcPolyline")
        ring = list(curve.Points)
        ids = [point.id() for point in ring]
        points = [point.Coordinates for point in ring]
        validate_ring(ids, points, case["references"])
        if case["key"] == "sp-b1":
            assert curve.id() == 2330
            assert ids == [650, 664, 663, 638, 650]
            assert abs(solid.Depth - 2.3) < 1e-10
        if case["key"] == "sp-b2":
            check_rejected(ids[:-1], points[:-1], case["references"])
            check_rejected(ids[::-1], points[::-1], case["references"])
            check_rejected(ids[:-1] + [ids[1]], points, case["references"])
    print(capture["path"], len(vectors), "Space profiles, ordered CCW closures and three mutations passed")
