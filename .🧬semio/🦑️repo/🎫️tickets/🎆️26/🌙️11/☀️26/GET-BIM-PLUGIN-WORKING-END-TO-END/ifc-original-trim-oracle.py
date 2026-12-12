from math import hypot, sin, cos, pi
from random import Random
from shapely.geometry import LineString

def face(degrees, offset):
    angle = degrees * pi / 180
    direction = (cos(angle), sin(angle))
    normal = (-direction[1], direction[0])
    base = tuple(offset * n for n in normal)
    return base, direction, LineString([tuple(p + factor * d for p, d in zip(base, direction)) for factor in (-100, 100)])

random = Random(87)
for _ in range(160):
    angle = random.choice(list(range(15, 166)))
    offsets = [random.uniform(0.03, 0.6) for _ in range(4)]
    for own_sign, other_sign in ((1, -1), (-1, 1), (1, 1), (-1, -1)):
        a, u, a_line = face(0, own_sign * offsets[0])
        b, v, b_line = face(angle, other_sign * offsets[1])
        cross = u[0] * v[1] - u[1] * v[0]
        along = ((b[0] - a[0]) * v[1] - (b[1] - a[1]) * v[0]) / cross
        x, y = (p + d * along for p, d in zip(a, u))
        point = a_line.intersection(b_line)
        assert hypot(point.x - x, point.y - y) < 1e-10
    for side in (-1, 1):
        a, _, a_line = face(0, side * offsets[2])
        distance = lambda point: -point.x
        candidates = [a_line.intersection(face(angle, sign * offsets[3])[2]) for sign in (-1, 1)]
        radius = 4 * (offsets[2] + offsets[0]) + 0.01
        candidates = [p for p in candidates if distance(p) > 0.01 and hypot(p.x, p.y) <= radius]
        expected = max([0] + [distance(p) for p in candidates])
        c, s = cos(angle * pi / 180), sin(angle * pi / 180)
        positions = [(c * a[1] - other * offsets[3]) / s for other in (-1, 1)]
        actual = max([0] + [-x for x in positions if -x > 0.01 and hypot(x, a[1]) <= radius])
        assert abs(actual - expected) < 1e-10
print("640 offset intersections and 320 through-extension side selections agree with Shapely")
