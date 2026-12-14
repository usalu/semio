"""▭️ Verify both source-derived loops and their voided IFC profile."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "first-door-fill-vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]

def matches(curve, coordinates):
    if not curve.is_a("IfcPolyline") or len(curve.Points) != 5:
        return False
    points = curve.Points
    return points[0].id() == points[4].id() and all(
        len(p.Coordinates) == 2 and
        all(abs(a - b) <= 1e-9 for a, b in zip(p.Coordinates, xy))
        for p, xy in zip(points[:4], coordinates)
    )

for capture in captures:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    profile = model.by_id(949)
    assert profile.is_a("IfcArbitraryProfileDefWithVoids") and profile.ProfileType == "AREA"
    assert profile.ProfileName is None and len(profile.InnerCurves) == 1
    outer, inner = profile.OuterCurve, profile.InnerCurves[0]
    assert [outer.id(), inner.id()] == [943, 948]
    assert all(matches(loop, vectors[key]) for loop, key in [(outer, "frameOuter"), (inner, "frameInner")])
    assert not matches(inner, vectors["frameOuter"])
    original = outer.Points
    outer.Points = (*original[:4], original[1])
    assert not matches(outer, vectors["frameOuter"])
    outer.Points = original
    assert matches(outer, vectors["frameOuter"])
    print(capture["path"], "matches both frame loops and rejects a wrong ring and an open loop")
