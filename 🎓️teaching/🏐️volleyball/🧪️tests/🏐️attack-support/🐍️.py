"""🏐️ Independently checks the documented support vector using Shapely geometry.
@see ./🥒️.feature
@see ./🟦️.ts"""
from itertools import combinations

from shapely.geometry import Point, box

positions = [(-2.4, 0.5), (-3.8, 3.9), (-6.5, -0.8), (-6.0, 0.0)]
court = box(-9, -4.5, 0, 4.5)
points = [Point(x, z) for x, z in positions]
assert all(court.covers(point) for point in points)
assert min(a.distance(b) for a, b in combinations(points, 2)) > 0.9

for lead, partner in [(-4.38, -3.33), (-0.28, 0.77), (3.82, 2.77)]:
    a, b = Point(-0.1, lead), Point(-0.1, partner)
    assert court.covers(a) and court.covers(b)
    assert abs(a.distance(b) - 1.05) < 1e-9
