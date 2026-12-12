import json
from pathlib import Path
from math import isclose
from shapely.geometry import LineString, Polygon, box

fixture = json.loads(Path(__file__).with_name("ifc-owned-attachment-fixture.json").read_text())
surface = fixture["surface"]
axis_start, axis_end = fixture["axis"]
axis = LineString([(axis_start, 0), (axis_end, 0)])
pieces = box(*surface["outer"]).difference(box(*surface["hole"])).intersection(axis)
expected = fixture["expected"]
assert isclose(pieces.length / axis.length, expected["covered"], abs_tol=1e-12)
assert sorted((part.bounds[0], part.bounds[2]) for part in pieces.geoms) == [(1, 4), (6, 9)]

first, _, last, _ = pieces.bounds
lo, hi = fixture["restriction"]
stations = sorted({axis_start, axis_end, lo, hi, first, last})
assert stations == expected["stations"]
base = fixture["base"]

def top_at(s):
    extended = min(max(s, first), last)
    thickness = surface["thickness"]
    return max(base + fixture["minimumHeight"], surface["reference"] + surface["gradient"] * extended + thickness + fixture["offset"])

side = Polygon([(axis_start, base), (axis_end, base), *[(s, top_at(s)) for s in reversed(stations)]])
assert isclose(side.area, expected["sideArea"], abs_tol=1e-12)
assert isclose(side.area * fixture["stripThickness"], expected["volume"], abs_tol=1e-12)
print(f"Coverage 0.6, six stations, {side.area:.6f} m² side and {side.area * fixture['stripThickness']:.7f} m³ strip volume agree")
