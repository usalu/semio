import importlib
from itertools import product
from pathlib import Path
import sys
from timeit import repeat
from types import SimpleNamespace

import numpy as np
from scipy.spatial import KDTree


root = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(root))
visuals = importlib.import_module("🎓️teaching.🏛️architecture.🏢️nakagin.🎨️visuals.🐍️")
polygons = [
    SimpleNamespace(lower=np.array([x, y]), upper=np.array([x + 1, y + 1]))
    for x, y in product((0.0, 0.3, 1.0, 2.0), repeat=2)
]
centres = np.asarray([(polygon.lower + polygon.upper) / 2 for polygon in polygons])
index = KDTree(centres)
margin = 1e-10
queries = [
    ([first], [second], first_index, second_index)
    for first_index, first in enumerate(polygons)
    for second_index, second in enumerate(polygons)
]
for first, second, i, j in queries:
    for strict in (False, True):
        radius = 1 - margin if strict else 1
        expected = [(0, 0)] if j in index.query_ball_point(centres[i], radius, p=np.inf) else []
        assert list(visuals._overlap_candidates(first, second, strict=strict, margin=margin)) == expected


def original(first, second):
    lower, upper = second[0].lower, second[0].upper
    for i, polygon in enumerate(first):
        if not ((polygon.upper <= lower + margin).any() or (upper <= polygon.lower + margin).any()):
            yield i, 0


def sweep(candidate):
    return sum(len(list(candidate(first, second))) for first, second, _, _ in queries)


assert sweep(original) == sweep(lambda first, second: visuals._overlap_candidates(first, second, strict=True, margin=margin))
baseline = min(repeat(lambda: sweep(original), number=128, repeat=3))
current = min(repeat(lambda: sweep(lambda first, second: visuals._overlap_candidates(first, second, strict=True, margin=margin)), number=128, repeat=3))
speedup = baseline / current
print(f"Verified {2 * len(queries)} bounds cases against SciPy; singleton sweep {baseline:.3f}s → {current:.3f}s ({speedup:.2f}×)")
assert speedup >= 1.5
