from collections import Counter
from math import hypot
from pathlib import Path
import json

root = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
fixture = json.loads((root / "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🏗️ifc4x3/🔣️.json").read_text())
lower, upper = fixture["bounds"]
corners = [tuple((upper if index & (1 << axis) else lower)[axis] for axis in range(3)) for index in range(8)]
faces = [(0, 2, 3), (0, 3, 1), (4, 5, 7), (4, 7, 6), (0, 1, 5), (0, 5, 4), (2, 6, 7), (2, 7, 3), (0, 4, 6), (0, 6, 2), (1, 3, 7), (1, 7, 5)]

def wall(points, triangles):
    directed = Counter()
    areas = [0.0] * 6
    tolerance = fixture["tolerance"]
    for triangle in triangles:
        a, b, c = (points[index] for index in triangle)
        u = [b[i] - a[i] for i in range(3)]
        v = [c[i] - a[i] for i in range(3)]
        area = hypot(u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]) / 2
        if area == 0 or any(not lower[i]-tolerance <= point[i] <= upper[i]+tolerance for point in (a, b, c) for i in range(3)):
            return False
        sides = [side for side in range(6) if all(abs(point[side//2] - (upper if side % 2 else lower)[side//2]) <= tolerance for point in (a, b, c))]
        if not sides:
            return False
        areas[sides[0]] += area
        directed.update(((a, b), (b, c), (c, a)))
    if len(triangles) < fixture["minimumTriangles"] or any(count != 1 or directed[(b, a)] != 1 for (a, b), count in list(directed.items())):
        return False
    reached = {next(iter(directed))[0]}
    while True:
        expanded = reached | {b for a, b in directed if a in reached}
        if expanded == reached:
            break
        reached = expanded
    if reached != {point for edge in directed for point in edge}:
        return False
    dimensions = [upper[i] - lower[i] for i in range(3)]
    return all(abs(area - dimensions[(side//2+1)%3] * dimensions[(side//2+2)%3]) <= tolerance * (sum(dimensions) + tolerance) for side, area in enumerate(areas))

for row in fixture["cases"]:
    kind = row["mesh"]
    if kind not in {"wall", "split", "degenerate", "repeated", "missing-face", "diagonal", "placeholder", "reversed", "flipped"}:
        continue
    points = corners.copy()
    triangles = faces.copy()
    if kind == "degenerate": triangles = [(0, 0, 0)] * 12
    if kind == "repeated": triangles = [faces[0]] * 12
    if kind == "missing-face": triangles = faces[2:] + faces[2:4]
    if kind == "diagonal": points.append((0, 0, 1.5)); triangles[0] = (8, 2, 3)
    if kind == "reversed": triangles = [(a, c, b) for a, b, c in triangles]
    if kind == "flipped": a, b, c = triangles[0]; triangles[0] = (a, c, b)
    if kind == "split": points = [points[index] for triangle in triangles for index in triangle]; triangles = [(i, i+1, i+2) for i in range(0, len(points), 3)]
    if kind == "placeholder": points = [tuple(float(bool(index & (1 << axis))) for axis in range(3)) for index in range(8)]
    expected = kind in {"wall", "split", "reversed"}
    assert wall(points, triangles) == expected, row["name"]
    print(row["name"], expected)
