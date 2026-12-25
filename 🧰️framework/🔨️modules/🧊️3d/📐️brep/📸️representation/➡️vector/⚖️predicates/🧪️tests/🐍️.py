"""🔮️ Oracle of the planar predicates: writes `🧫️fixtures/🔣️.json` with signs from exact rationals (`fractions`).

`--check` verifies the committed file and replays the Rust `f64` filters on every case and on random survey rectangles:
a filter may defer to the exact path but must never decide a wrong sign. It also shows that the former incircle
bound, taken from the three summed terms instead of the permanent, decides wrong signs on the same cases."""

import json
import math
import pathlib
import random
import sys
from fractions import Fraction

FIXTURE = pathlib.Path(__file__).with_name("🧫️fixtures") / "🔣️.json"
EPSILON = 2.0**-53
EAST, NORTH = 2600000.0, 1200000.0


def sign(value):
    return (value > 0) - (value < 0)


def exact_in_circle(a, b, c, d):
    rows = [(Fraction(p[0]) - Fraction(d[0]), Fraction(p[1]) - Fraction(d[1])) for p in (a, b, c)]
    (ax, ay, aq), (bx, by, bq), (cx, cy, cq) = [(x, y, x * x + y * y) for x, y in rows]
    return sign(ax * (by * cq - cy * bq) - ay * (bx * cq - cx * bq) + aq * (bx * cy - cx * by))


def exact_orient(a, b, c):
    (ax, ay), (bx, by), (cx, cy) = [(Fraction(p[0]), Fraction(p[1])) for p in (a, b, c)]
    return sign((bx - ax) * (cy - ay) - (by - ay) * (cx - ax))


def beyond(value, bound):
    return 1 if value > bound else -1 if value < -bound else None


def filter_in_circle(a, b, c, d):
    adx, ady, bdx, bdy, cdx, cdy = a[0] - d[0], a[1] - d[1], b[0] - d[0], b[1] - d[1], c[0] - d[0], c[1] - d[1]
    alift, blift, clift = adx * adx + ady * ady, bdx * bdx + bdy * bdy, cdx * cdx + cdy * cdy
    bc, cb, ca, ac, ab, ba = bdx * cdy, cdx * bdy, cdx * ady, adx * cdy, adx * bdy, bdx * ady
    det = alift * (bc - cb) + blift * (ca - ac) + clift * (ab - ba)
    permanent = (abs(bc) + abs(cb)) * alift + (abs(ca) + abs(ac)) * blift + (abs(ab) + abs(ba)) * clift
    return beyond(det, (10.0 + 96.0 * EPSILON) * EPSILON * permanent)


def former_filter_in_circle(a, b, c, d):
    adx, ady, bdx, bdy, cdx, cdy = a[0] - d[0], a[1] - d[1], b[0] - d[0], b[1] - d[1], c[0] - d[0], c[1] - d[1]
    ad2, bd2, cd2 = adx * adx + ady * ady, bdx * bdx + bdy * bdy, cdx * cdx + cdy * cdy
    t1, t2, t3 = adx * (bdy * cd2 - cdy * bd2), ady * (bdx * cd2 - cdx * bd2), ad2 * (bdx * cdy - cdx * bdy)
    return beyond(t1 - t2 + t3, 4.0 * (2.0 * EPSILON) * (abs(t1) + abs(t2) + abs(t3)))


def filter_orient(a, b, c):
    left, right = (b[0] - a[0]) * (c[1] - a[1]), (b[1] - a[1]) * (c[0] - a[0])
    return beyond(left - right, 3.0 * (2.0 * EPSILON) * (abs(left) + abs(right)))


def nudges(points, index):
    for axis, word in enumerate("xy"):
        for toward, way in ((math.inf, "up"), (-math.inf, "down")):
            moved = [list(p) for p in points]
            moved[index][axis] = math.nextafter(moved[index][axis], toward)
            yield f"{word}-{way}", moved


def rectangle(x, y, w, h):
    return [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]


def quads():
    for label, x, y in (("origin", 0.0, 0.0), ("national", EAST, NORTH)):
        for step_label, w, h in (("square", 1.0, 1.0), ("square-decimal", 0.1, 0.1), ("rectangle", 25.0, 10.0), ("rectangle-decimal", 29.38, 43.43)):
            for i, j in ((0, 0), (3, 7)):
                yield f"{label}/grid/{step_label}/{i}-{j}", rectangle(x + i * w, y + j * h, (x + (i + 1) * w) - (x + i * w), (y + (j + 1) * h) - (y + j * h))
        for radius, ring in (
            (5, [(5, 0), (3, 4), (-4, 3), (-3, -4), (4, -3)]),
            (25, [(25, 0), (15, 20), (-7, 24), (-24, -7), (7, -24), (20, -15)]),
            (65, [(63, 16), (33, 56), (-16, 63), (-56, 33), (-63, -16), (-33, -56), (16, -63), (56, -33)]),
        ):
            for k in range(len(ring) - 3):
                yield f"{label}/cyclic/radius-{radius}/{k}", [[x + u / 8, y + v / 8] for u, v in ring[k:k + 4]]
        for k, turned in enumerate(([(2, 1), (-1, 2), (-2, -1), (1, -2)], [(4, 3), (-3, 4), (-4, -3), (3, -4)], [(7, 4), (-4, 7), (-7, -4), (4, -7)])):
            yield f"{label}/regular/square/{k}", [[x + u / 4, y + v / 4] for u, v in turned]
        yield f"{label}/inside", [[x, y], [x + 4, y], [x + 4, y + 4], [x + 2, y + 2]]
        yield f"{label}/outside", [[x, y], [x + 4, y], [x + 4, y + 4], [x - 4, y + 9]]


def in_circle_cases():
    for name, points in quads():
        yield name, points
    for name, points in list(quads()):
        if "/grid/rectangle" in name or "/cyclic/radius-65/0" in name or "/regular/square/1" in name:
            for way, moved in nudges(points, 3):
                yield f"{name}/last-bit/{way}", moved
    r = random.Random(5)
    for i in range(60):
        x, y = EAST + r.randrange(100000) / 100, NORTH + r.randrange(100000) / 100
        w, h = r.randrange(1, 5000) / 100, r.randrange(1, 5000) / 100
        quad = rectangle(x, y, w, h)
        if i % 3:
            quad[3][0] = math.nextafter(x, math.inf if i % 3 == 1 else -math.inf)
        yield f"national/random-rectangle/{i}", quad


def orient_cases():
    for label, x, y in (("origin", 0.0, 0.0), ("national", EAST, NORTH)):
        for name, points in (
            ("counterclockwise", [[x, y], [x + 1, y], [x, y + 1]]),
            ("clockwise", [[x, y], [x, y + 1], [x + 1, y]]),
            ("collinear-horizontal", [[x, y], [x + 25, y], [x + 75, y]]),
            ("collinear-diagonal", [[x, y], [x + 12.5, y + 12.5], [x + 100, y + 100]]),
            ("collinear-slope", [[x, y], [x + 3, y + 7], [x + 3 * 4096, y + 7 * 4096]]),
            ("collinear-decimal", [[x + 0.1, y + 0.1], [x + 0.2, y + 0.2], [x + 0.3, y + 0.3]]),
        ):
            yield f"{label}/{name}", points
            if name.startswith("collinear"):
                for way, moved in nudges(points, 2):
                    yield f"{label}/{name}/last-bit/{way}", moved


def fixture():
    return {
        "inCircle": [{"name": name, "points": p, "sign": exact_in_circle(*p)} for name, p in in_circle_cases()],
        "orient": [{"name": name, "points": p, "sign": exact_orient(*p)} for name, p in orient_cases()],
    }


def render(data):
    blocks = [f'  "{key}": [\n' + ",\n".join("    " + json.dumps(case) for case in cases) + "\n  ]" for key, cases in data.items()]
    return "{\n" + ",\n".join(blocks) + "\n}\n"


def check():
    data = json.loads(FIXTURE.read_text(encoding="utf-8"))
    assert data == fixture(), "the committed fixture differs from the generator"
    for key, exact, fast in (("inCircle", exact_in_circle, filter_in_circle), ("orient", exact_orient, filter_orient)):
        for case in data[key]:
            assert exact(*case["points"]) == case["sign"], case["name"]
            assert fast(*case["points"]) in (None, case["sign"]), case["name"]
    former = sum(former_filter_in_circle(*case["points"]) not in (None, case["sign"]) for case in data["inCircle"])
    assert former > 0, "the fixture no longer exposes the former bound"
    r = random.Random(11)
    wrong = former_wrong = 0
    count = 100000
    for _ in range(count):
        quad = rectangle(EAST + r.randrange(100000) / 100, NORTH + r.randrange(100000) / 100, r.randrange(1, 5000) / 100, r.randrange(1, 5000) / 100)
        side = exact_in_circle(*quad)
        wrong += filter_in_circle(*quad) not in (None, side)
        former_wrong += former_filter_in_circle(*quad) not in (None, side)
        assert filter_orient(*quad[:3]) in (None, exact_orient(*quad[:3])), quad
    assert wrong == 0, f"{wrong} wrong signs"
    signs = {key: [sum(case["sign"] == s for case in data[key]) for s in (-1, 0, 1)] for key in data}
    print(f"ok: signs -/0/+ {signs}; former bound wrong on {former} fixture cases and {former_wrong} of {count} survey rectangles, new bound on 0")


if __name__ == "__main__":
    if "--check" not in sys.argv:
        FIXTURE.write_text(render(fixture()), encoding="utf-8")
    check()
