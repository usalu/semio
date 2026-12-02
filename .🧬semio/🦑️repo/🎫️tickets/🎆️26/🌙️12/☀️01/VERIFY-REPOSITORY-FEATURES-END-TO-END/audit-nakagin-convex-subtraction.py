import hashlib
import importlib
from itertools import product
import json
from pathlib import Path
import sys
from timeit import repeat

import numpy as np
from shapely import Polygon, union_all


root = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(root))
visuals = importlib.import_module("🎓️teaching.🏛️architecture.🏢️nakagin.🎨️visuals.🐍️")
fixture = json.loads(Path(__file__).with_name("audit-nakagin-stroke-clipping.json").read_text(encoding="utf-8"))
angles = np.linspace(0, 2 * np.pi, fixture["referenceVertices"], endpoint=False)
circle = fixture["referenceRadius"] * np.column_stack((np.cos(angles), np.sin(angles)))


def window(case):
    a = np.deg2rad(case["rotationDegrees"])
    rotation = np.asarray([[np.cos(a), -np.sin(a)], [np.sin(a), np.cos(a)]])
    corners = np.asarray([[-1, -1], [1, -1], [1, 1], [-1, 1]])
    return (corners * (np.asarray(case["size"]) / 2)) @ rotation.T + case["center"]


cases = []
digest = hashlib.sha256()
for spec, reverse, offset in product(fixture["clipWindows"], (False, True), (0, 1, 2, 3)):
    rectangle = np.roll(window(spec), offset, axis=0)
    if reverse:
        rectangle = rectangle[::-1]
    for subject, cover in ((circle, rectangle), (rectangle, circle)):
        pieces = visuals._convex_difference(subject, cover)
        shapes = [Polygon(piece) for piece in pieces]
        visible = union_all(shapes)
        expected = Polygon(subject).difference(Polygon(cover))
        assert visible.symmetric_difference(expected).area < 2e-8, (spec, reverse, offset)
        assert abs(sum(shape.area for shape in shapes) - visible.area) < 2e-8
        for piece in pieces:
            digest.update(len(piece).to_bytes(4, "little"))
            digest.update(np.asarray(piece, dtype="<f8").tobytes())
        digest.update(b"|")
        cases.append((subject, cover))


def sweep():
    return sum(len(visuals._convex_difference(*pair)) for pair in cases)


print(f"Verified {len(cases)} convex differences against Shapely; ordered fragment digest {digest.hexdigest()}", flush=True)
print(f"Subtraction elapsed {min(repeat(sweep, number=48, repeat=3)):.3f}s")
