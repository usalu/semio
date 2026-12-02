import importlib
from itertools import product
import json
from pathlib import Path
import sys
from timeit import repeat

import numpy as np
from scipy.optimize import linprog
from scipy.spatial import ConvexHull


root = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(root))
visuals = importlib.import_module("🎓️teaching.🏛️architecture.🏢️nakagin.🎨️visuals.🐍️")
fixture = json.loads(Path(__file__).with_suffix(".json").read_text(encoding="utf-8"))
angles = np.linspace(0, 2 * np.pi, fixture["referenceVertices"], endpoint=False)
source = fixture["referenceRadius"] * np.column_stack((np.cos(angles), np.sin(angles)))


def window(case):
    a = np.deg2rad(case["rotationDegrees"])
    rotation = np.asarray([[np.cos(a), -np.sin(a)], [np.sin(a), np.cos(a)]])
    corners = np.asarray([[-1, -1], [1, -1], [1, 1], [-1, 1]])
    return (corners * (np.asarray(case["size"]) / 2)) @ rotation.T + case["center"]


def clip_original_edges(original, clip):
    hull = ConvexHull(clip)
    equations = hull.equations
    bounds = -equations[:, 2]
    normals = equations[:, :2]
    result = []
    for start, end in zip(original, np.roll(original, -1, axis=0)):
        delta = end - start
        limits = normals @ delta[:, None]
        available = bounds - normals @ start
        first = linprog([1], A_ub=limits, b_ub=available, bounds=(0, 1), method="highs")
        last = linprog([-1], A_ub=limits, b_ub=available, bounds=(0, 1), method="highs")
        if first.success and last.success and last.x[0] > first.x[0] + 1e-12:
            result.append((start + delta * first.x[0], start + delta * last.x[0]))
    return result


cases = []
checked_segments = 0
for spec, excluded, reverse in product(fixture["clipWindows"], range(3), (False, True)):
    axes = [axis for axis in range(3) if axis != excluded]
    boundary = window(spec)
    if reverse:
        boundary = boundary[::-1]
    original_xyz = np.zeros((len(source), 3))
    original_xyz[:, axes] = source
    clip_xyz = np.zeros((len(boundary), 3))
    clip_xyz[:, axes] = boundary
    normal = np.eye(3)[excluded]
    args = original_xyz, clip_xyz, normal
    actual = visuals._original_boundary_segments(*args)
    expected = clip_original_edges(source, boundary)
    assert len(actual) == len(expected), (spec, excluded, reverse)
    if expected:
        np.testing.assert_allclose(np.asarray(actual)[:, :, axes], np.asarray(expected), rtol=0, atol=2e-8)
    checked_segments += len(expected)
    cases.append(args)


def benchmark():
    return sum(len(visuals._original_boundary_segments(*args)) for args in cases)


assert benchmark() == checked_segments
seconds = min(repeat(benchmark, number=12, repeat=3))
print(f"Verified {len(cases)} clipping cases and {checked_segments} ordered boundary segments against SciPy; sweep {seconds:.3f}s")
