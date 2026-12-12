from random import Random
from shapely.geometry import LineString, Point

TOLERANCE = 0.02

def touches(a, b):
    return any(Point(end).distance(other) <= TOLERANCE for line, other in [(a, b), (b, a)] for end in line.coords) or a.crosses(b)

def choose(walls, candidate, free):
    point = Point(walls[candidate].coords[0])
    if (candidate, 0) in free:
        return None
    peers = sorted(set(walls) - {candidate})
    if any((key, tip) not in free and point.distance(Point(end)) <= TOLERANCE for key in peers for tip, end in enumerate(walls[key].coords)):
        return None
    return next((key for key in peers if point.distance(walls[key]) <= TOLERANCE and all((key, i) not in free or point.distance(Point(end)) > TOLERANCE for i, end in enumerate(walls[key].coords))), None)

random = Random(8801)
direct_cases = 0
for _ in range(500):
    target = LineString([(0, 0), (12, 0)])
    candidate = LineString([(5, 0), (5, 2)])
    walls = {5: target, 8: candidate}
    for key in [0, 1, 2, 6, 9]:
        start = (random.choice([3, 5, 7]), random.choice([0, 0.01, 1]))
        end = (random.choice([4, 6, 8]), random.choice([-0.01, 0, 0.03, 1]))
        walls[key] = LineString([start, end])
    direct = {key for key, line in walls.items() if touches(line, target)}
    neighbours = {key: line for key, line in walls.items() if key in direct or any(touches(line, walls[d]) for d in direct)}
    free = {(key, tip) for key in walls for tip in range(2) if random.randrange(5) == 0}
    assert choose(walls, 8, free) == choose(neighbours, 8, free)
    direct_cases += choose(walls, 8, free) == 5
assert 0 < direct_cases < 500
cross = LineString([(2, -2), (2, 2)])
assert target.crosses(cross) and target.intersection(cross).equals(Point(2, 0))
assert not target.crosses(candidate) and target.intersection(candidate).equals(Point(5, 0))
print(f"500 reverse-contact neighbourhood results agree, including {direct_cases} through results and independent crossing reference")
