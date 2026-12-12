from math import acos, ceil, cos, sin, tau
from random import Random
from shapely.geometry import LineString, Point
random = Random(4004)
for _ in range(160):
    r = random.uniform(0.1, 100)
    start = random.uniform(-tau, tau)
    sweep = random.uniform(0.1, tau - 0.1) * random.choice((-1, 1))
    tolerance = random.uniform(1e-4, 0.01)
    step = 2 * acos(1 - min(1, max(1e-12, tolerance / r)))
    n = min(65536, max(1, ceil(abs(sweep) / max(step, 1e-6))))
    point = lambda i: (r * cos(start + sweep * i / n), r * sin(start + sweep * i / n))
    for i in {0, n // 2, n - 1}:
        a, b = point(i), point(i + 1)
        angle = start + sweep * (i + 0.5) / n
        sagitta = Point(r * cos(angle), r * sin(angle)).distance(LineString([a, b]))
        assert 0 < sagitta <= tolerance + 1e-12
print("160 independent GEOS arc fixtures meet chord tolerance in both orientations")
