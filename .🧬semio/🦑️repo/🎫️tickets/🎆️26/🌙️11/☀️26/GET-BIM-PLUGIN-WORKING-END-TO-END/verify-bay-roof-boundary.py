"""🌗️ Derive the Bay roof boundary independently from authored geometry."""
import hashlib
import json
import math
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
fixture = json.loads((ticket / "bay-roof-boundary-vectors.json").read_text())
source = json.loads(Path(fixture["source"]).read_text())
roof = source["roofs"][fixture["roof"]]
first, middle, last = roof["footprint"]
x = first["point"]["x"]
assert x == middle["point"]["x"] == last["point"]["x"]
assert first["bulge"] == middle["bulge"] == 0
assert roof["shape"] == "Flat" and last["bulge"] > 0
top, midpoint, bottom = (vertex["point"]["y"] for vertex in (first, middle, last))
half = (top - bottom) / 2
assert midpoint == (top + bottom) / 2
bulge = last["bulge"]
radius = half * (1 + bulge * bulge) / (2 * bulge)
center_x = x - math.sqrt(radius * radius - half * half)
shift = roof["overhang"]
radius += shift
offset_x = x - shift
angle = math.acos((offset_x - center_x) / radius)
maximum_step = 2 * math.acos(1 - fixture["sagitta"] / radius)
segments = math.ceil(2 * angle / maximum_step)
samples = [(offset_x, midpoint)]
for index in range(segments + 1):
    theta = -angle + 2 * angle * index / segments
    samples.append((center_x + radius * math.cos(theta), midpoint + radius * math.sin(theta)))
precision = fixture["precision"]

def normalize(row):
    return tuple(round(value, precision) for value in row[:2])

expected = {normalize(row) for row in samples}
assert len(expected) == fixture["distinct"]
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    points = model.by_id(fixture["pointList"]).CoordList
    actual = {normalize(row) for row in points}
    assert expected == actual, (expected - actual, actual - expected)
    print(capture["path"], len(actual), "authored-derived boundary coordinates matched")
