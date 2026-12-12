from collections import Counter
import json
from pathlib import Path

from shapely.geometry import LineString, Point

ROOT = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
TOLERANCE = 1e-6
ENABLE = (True, True)


def rows(path):
    model = json.loads((ROOT / path).read_bytes())
    for name, wall in sorted(model["walls"].items()):
        if "Line" not in wall["axis"]:
            continue
        axis = wall["axis"]["Line"]
        points = tuple((axis[side]["x"], axis[side]["y"]) for side in ("start", "end"))
        if points[0] != points[1]:
            enabled = tuple(wall.get(f"{side}_join") != "None" for side in ("start", "end"))
            yield name, wall["storey"], points, enabled


def subtract(a, b):
    return a[0] - b[0], a[1] - b[1]


def squared(a):
    return a[0] ** 2 + a[1] ** 2


def model_close(points, point):
    a, b = points
    ax, ay = subtract(b, a)
    x, y = subtract(point, a)
    t = min(1.0, max(0.0, (ax * x + ay * y) / (ax * ax + ay * ay)))
    return squared((x - t * ax, y - t * ay)) <= TOLERANCE ** 2


def model_contact(own, tip, candidates):
    if not own[3][tip]:
        return ("free", None, ())
    point = own[2][tip]
    best = None
    all_members = []
    for name, storey, points, enabled in candidates:
        if name == own[0] or storey != own[1]:
            continue
        members = tuple((name, i) for i in range(2) if enabled[i] and squared(subtract(points[i], point)) <= TOLERANCE ** 2)
        all_members.extend(members)
        if not members and best is None and model_close(points, point):
            if all(enabled[i] or squared(subtract(points[i], point)) > TOLERANCE ** 2 for i in range(2)):
                best = name
    if all_members:
        return ("node", None, tuple(all_members))
    if best is not None:
        return ("butt", best, ())
    return ("free", None, ())


def oracle_contact(own, tip, candidates):
    if not own[3][tip]:
        return ("free", None, ())
    point = Point(own[2][tip])
    peers = [wall for wall in candidates if wall[0] != own[0] and wall[1] == own[1]]
    members = tuple((name, i) for name, _, endpoints, enabled in peers
                    for i, endpoint in enumerate(endpoints) if enabled[i] and Point(endpoint).distance(point) <= TOLERANCE)
    if members:
        return ("node", None, members)
    through = next((name for name, _, endpoints, enabled in peers
                    if LineString(endpoints).distance(point) <= TOLERANCE
                    and not any(not enabled[i] and Point(endpoint).distance(point) <= TOLERANCE for i, endpoint in enumerate(endpoints))), None)
    if through is not None:
        return ("butt", through, ())
    return ("free", None, ())


def main():
    source = "🧪️tests/🧫️fixtures/💡️inferences"
    cases = [list(rows(f"{source}/🏠️house/📸️snapshot/🔣️.json")),
             list(rows(f"{source}/🔗️wall-joins/📸️snapshot/🔣️.json"))]
    own = ("own", "ground", ((0, 0), (0, 4)), ENABLE)
    through = ("a-through", "ground", ((-2, 0), (2, 0)), ENABLE)
    other_through = ("m-through", "ground", ((-2, 0), (2, 0)), ENABLE)
    endpoint = ("z-endpoint", "ground", ((0, 0), (4, 0)), ENABLE)
    disabled = ("b-disabled", "ground", ((0, 0), (4, 0)), (False, True))
    upstairs = ("c-upstairs", "upper", ((0, 0), (4, 0)), ENABLE)
    for peers, truth in [
        ([through, other_through], ("butt", "a-through", ())),
        ([through, endpoint], ("node", None, (("z-endpoint", 0),))),
        ([disabled, upstairs], ("free", None, ())),
        ([through, disabled, upstairs], ("butt", "a-through", ())),
    ]:
        vectors = sorted([own] + peers)
        assert oracle_contact(own, 0, vectors) == truth
        cases.append(vectors)
    count = Counter()
    for walls in cases:
        for wall in walls:
            for tip in range(2):
                check = model_contact(wall, tip, walls)
                assert check == oracle_contact(wall, tip, walls), (wall[0], tip, check)
                count[check[0]] += 1
    assert all(count[k] for k in ("free", "node", "butt"))
    print(f"{sum(count.values())} straight-wall contact models agree with Shapely ({dict(count)})")


if __name__ == "__main__":
    main()
