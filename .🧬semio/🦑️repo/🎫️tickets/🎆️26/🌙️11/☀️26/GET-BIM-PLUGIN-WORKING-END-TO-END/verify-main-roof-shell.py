"""🏠️ Reconstruct the rectangular gable shell independently and compare both IFCs."""
import hashlib
import json
import math
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
fixture = json.loads((ticket / "main-roof-shell-vectors.json").read_text())
model = json.loads(Path(fixture["source"]).read_text())
roof = model["roofs"][fixture["roof"]]
storey = model["storeys"][roof["storey"]]
elevation = sum(level["height"] for level in model["storeys"].values()
                if level["building"] == storey["building"] and 0 <= level["level"] < storey["level"])
overhang = roof["overhang"]
x = sorted({vertex["point"]["x"] for vertex in roof["footprint"]})
y = sorted({vertex["point"]["y"] for vertex in roof["footprint"]})
assert len(x) == len(y) == 2 and len(roof["footprint"]) == 4
left, right = x[0] - overhang, x[1] + overhang
low, high = y[0] - overhang, y[1] + overhang
pitch = roof["shape"]["Gable"]
assert pitch["ridge_direction"] == 0
height = (high - low) / (2 * (1 / math.tan(pitch["pitch"])))
inset = fixture["verticalSpeed"] * height
ridge_left = (left + inset, (low + high) / 2, height)
ridge_right = (right - inset, (low + high) / 2, height)
faces = [
    [(left, low, 0), (right, low, 0), ridge_right, ridge_left],
    [(right, high, 0), (left, high, 0), ridge_left, ridge_right],
]

def key(point):
    def part(value):
        scaled = value / fixture["quantum"]
        return math.floor(scaled + 0.5) if scaled >= 0 else math.ceil(scaled - 0.5)
    return tuple(map(part, point))

def shell(thickness, lift):
    def down(p):
        return p[0], p[1], p[2] - thickness
    edges, corners = {}, []
    for face in faces:
        for i, j, k in [(3, 0, 1), (3, 1, 2)]:
            p, q, r = face[i], face[j], face[k]
            corners.extend([(p, q, r), (down(r), down(q), down(p))])
        for p, q in zip(face, face[1:] + face[:1]):
            edges[key(p), key(q)] = p, q
    for (a, b), (p, q) in sorted(edges.items()):
        if (b, a) not in edges:
            corners.extend([(p, down(p), down(q)), (p, down(q), q)])
    seen, points, triangles = {}, [], []
    for triangle in corners:
        face = []
        for x, y, z in triangle:
            point = (x, y, (z + lift) - elevation)
            code = key(point)
            if code not in seen:
                seen[code] = len(points) + 1
                points.append(tuple(round(value, fixture["precision"]) for value in point))
            face.append(seen[code])
        assert len(set(face)) == 3
        triangles.append(tuple(face))
    assert len(points) == fixture["points"] and len(triangles) == fixture["faces"]
    return points, triangles

layers = model["roof_types"][roof["roof_type"]]["layers"]
assert len(layers) == fixture["layerCount"]
total = sum(layer["thickness"] for layer in layers)
z0 = elevation + storey["height"] + roof["base_offset"]
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    ifc = ifcopenshell.open(str(path))
    depth = 0.0
    for index, layer in enumerate(layers):
        point_id = fixture["firstPointList"] + 6 * index
        points, triangles = shell(layer["thickness"], z0 + total - depth)
        actual = ifc.by_id(point_id)
        assert [tuple(p) for p in actual.CoordList] == points, (capture["path"], index, "positions")
        actual_faces = ifc.by_id(point_id + 1)
        assert actual_faces.Coordinates == actual and [tuple(t) for t in actual_faces.CoordIndex] == triangles
        part = ifc.by_id(point_id + 5)
        assert part.Tag == f'{fixture["roof"]}:layer{index}' and part.PredefinedType == "ROOF"
        assert part.Representation.Representations[0].Items[0] == actual_faces
        depth += layer["thickness"]
    print(capture["path"], len(layers), "source-derived gable shells matched every ordered point and face")
