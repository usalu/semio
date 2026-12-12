from math import isclose
from random import Random

from shapely.geometry import Polygon


def doubled_area(points):
    return sum(a[0] * b[1] - a[1] * b[0] for a, b in zip(points, points[1:] + points[:1]))


def clipped_area(subject, clipper):
    current = list(subject) + [(0.0, 0.0)] * 6
    next_buffer = [(0.0, 0.0)] * 9
    count = 3
    for start, end in zip(clipper, clipper[1:] + clipper[:1]):
        def signed(point):
            return ((end[0] - start[0]) * (point[1] - start[1])
                    - (end[1] - start[1]) * (point[0] - start[0]))

        length = 0
        for position in range(count):
            point = current[position]
            previous = current[(position + count - 1) % count]
            now_side, previous_side = signed(point), signed(previous)
            if (now_side >= 0.0) != (previous_side >= 0.0):
                t = previous_side / (previous_side - now_side)
                next_buffer[length] = tuple(a + (b - a) * t for a, b in zip(previous, point))
                length += 1
            if now_side >= 0.0:
                next_buffer[length] = point
                length += 1
        if not length:
            return 0.0
        current, next_buffer = next_buffer, current
        count = length
    return doubled_area(current[:count]) / 2


def check(subject, clipper, known=None):
    observed = clipped_area(subject, clipper)
    expected = Polygon(subject).intersection(Polygon(clipper)).area
    assert isclose(observed, expected, rel_tol=1e-10, abs_tol=1e-10), (subject, clipper, observed, expected)
    if known is not None:
        assert observed == expected == known


def main():
    subject = [(0, 0), (4, 0), (0, 4)]
    check(subject, subject, 8)
    check(subject, [(2, 0), (4, 2), (2, 4)], 1)
    check(subject, [(4, 0), (6, 0), (4, 2)], 0)

    rng = Random(1703)

    def triangle():
        while True:
            points = [(rng.randrange(-20, 21), rng.randrange(-20, 21)) for _ in range(3)]
            area = doubled_area(points)
            if area:
                return points if area > 0 else list(reversed(points))

    for _ in range(1000):
        check(triangle(), triangle())

    print("1,003 fixed-buffer triangle models agree with Shapely")


if __name__ == "__main__":
    main()
