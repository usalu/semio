"""🧷️ Verify first-occurrence weld order independently of its Rust table."""
import hashlib
import json
import math
from pathlib import Path

import ifcopenshell

root = Path(__file__).parent
fixture = json.loads((root / "bay-roof-weld-vectors.json").read_text())
quantum = fixture["quantum"]

def key(point):
    def rounded(value):
        scaled = value / quantum
        return math.floor(scaled + 0.5) if scaled >= 0 else math.ceil(scaled - 0.5)
    return tuple(map(rounded, point))

def weld(triangles):
    positions, indices, known = [], [], {}
    for triangle in triangles:
        row = []
        for point in triangle:
            quantized = key(point)
            if quantized not in known:
                known[quantized] = len(positions)
                positions.append(tuple(point))
            row.append(known[quantized])
        if len(set(row)) == 3:
            indices.append(tuple(row))
    return positions, indices

small = fixture["small"]
points, faces = weld(small["input"])
assert points == [tuple(point) for point in small["points"]]
assert faces == [tuple(face) for face in small["faces"]]
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    positions = [tuple(point) for point in model.by_id(fixture["pointList"]).CoordList]
    indices = [tuple(value - 1 for value in face) for face in model.by_id(fixture["faceSet"]).CoordIndex]
    expanded = ([positions[index] for index in face] for face in indices)
    assert weld(expanded) == (positions, indices)
    print(capture["path"], len(positions), len(indices), "first-seen weld and coincident-key fixture passed")
