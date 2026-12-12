import json
from pathlib import Path
from math import isclose
from shapely.geometry import box
from shapely.ops import unary_union

fixture = json.loads(Path(__file__).with_name("ifc-wall-net-volume-fixture.json").read_text())
wall, expected = fixture["wall"], fixture["expected"]
footprint = box(0.0, 0.0, wall["length"], wall["thickness"])
side = box(0.0, 0.0, wall["length"], wall["height"])
cuts = unary_union([box(start, sill, end, top) for start, end, sill, top in fixture["cuts"]])
remaining = side.difference(cuts)
values = {
    "grossArea": footprint.area,
    "openingArea": side.intersection(cuts).area,
    "grossVolume": footprint.area * wall["height"],
    "netVolume": sum(remaining.area * width for width in wall["layers"]),
}
for name, actual in values.items():
    assert isclose(actual, expected[name], abs_tol=1e-12), (name, actual)
print("Pinned planar wall with two layers, a door and a window has net volume 2.823 m³")
