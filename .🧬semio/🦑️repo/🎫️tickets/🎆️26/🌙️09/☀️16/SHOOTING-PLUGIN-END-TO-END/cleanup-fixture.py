"""🧪 Regenerates the shared line-cleanup fixture; expected lengths come from an exact interval union independent of the kernels."""

import json
import math
import random
from pathlib import Path

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").exists())
target = next(root.glob("*framework/*products/*os/*modules/*renderer/*engine/*elements/*IconRenderHost/*projection/*tests/*fixtures/*cleanup")) / "🔣️.json"
O, V, H = "outline", "visible", "hidden"


def s(ax, ay, bx, by, kind=V, source=1):
    return [ax, ay, bx, by, kind, source]


def line(points, kind=V, source=1, closed=False):
    return {"class": kind, "source": source, "closed": closed, "points": points}


def case(name, segments, polylines, healing=0, minimum=0, hidden=True, oracle=False):
    return {"name": name, "healing": healing, "minimum": minimum, "hidden": hidden, "oracle": oracle, "segments": segments, "polylines": polylines}


cases = [
    case("collinear pieces become one line", [s(0, 0, 3, 0), s(7, 0, 10, 0), s(3, 0, 7, 0)], [line([[0, 0], [10, 0]])], oracle=True),
    case("overlap whose snapped ends leave the carrier merges", [s(0, 0, 10, 0), s(4, 0.001, 14, 0)], [line([[0, 0], [14, 0]])]),
    case("visibly diverging lines stay apart", [s(0, 0, 10, 0), s(0, 0.01, 10, 0.05)], [line([[0, 0], [10, 0]]), line([[0, 0.009765625], [10, 0.0498046875]])]),
    case("duplicate and reversed", [s(0, 0, 10, 0), s(0, 0, 10, 0), s(10, 0, 0, 0)], [line([[0, 0], [10, 0]])], oracle=True),
    case("hidden fully under visible", [s(0, 0, 10, 0), s(2, 0, 8, 0, H, 2)], [line([[0, 0], [10, 0]])], oracle=True),
    case("hidden partly under visible", [s(0, 0, 10, 0), s(5, 0, 15, 0, H)], [line([[0, 0], [10, 0]]), line([[10, 0], [15, 0]], H)], oracle=True),
    case("outline over visible", [s(0, 0, 10, 0), s(3, 0, 7, 0, O)], [line([[3, 0], [7, 0]], O), line([[0, 0], [3, 0]]), line([[7, 0], [10, 0]])], oracle=True),
    case("coincident sources choose the smallest", [s(0, 0, 10, 0, V, 7), s(10, 0, 0, 0, V, 3)], [line([[0, 0], [10, 0]], V, 3)], oracle=True),
    case("flicker heals", [s(0, 0, 5, 0), s(5, 0, 5.5, 0, H), s(5.5, 0, 10, 0)], [line([[0, 0], [10, 0]])], healing=1),
    case("alternating flicker heals from the shortest run", [s(0, 0, 5, 0), s(5, 0, 5.5, 0, H), s(5.5, 0, 6, 0), s(6, 0, 6.5, 0, H), s(6.5, 0, 12, 0)], [line([[0, 0], [12, 0]])], healing=1),
    case("long hidden run stays", [s(0, 0, 5, 0), s(5, 0, 8, 0, H), s(8, 0, 12, 0)], [line([[0, 0], [5, 0]]), line([[8, 0], [12, 0]]), line([[5, 0], [8, 0]], H)], healing=1, oracle=False),
    case("corner is no carrier", [s(0, 0, 5, 0), s(5, 0, 5, 0.5, H), s(5, 0.5, 10, 0.5)], [line([[0, 0], [5, 0]]), line([[5, 0.5], [10, 0.5]]), line([[5, 0], [5, 0.5]], H)], healing=1),
    case("tiny isolated fragment drops and tiny connector stays", [s(0, 0, 5, 0), s(5, 0, 5, 0.5), s(5, 0.5, 10, 0.5), s(20, 20, 20.5, 20)], [line([[0, 0], [5, 0], [5, 0.5], [10, 0.5]])], minimum=1),
    case("square closes", [s(0, 0, 10, 0), s(10, 10, 10, 0), s(10, 10, 0, 10), s(0, 0, 0, 10)], [line([[0, 0], [0, 10], [10, 10], [10, 0]], closed=True)], oracle=True),
    case("cube corner pairs the straightest lines", [s(0, 0, 0, -10), s(0, 0, 8.66015625, 5), s(0, 0, -8.66015625, 5)], [line([[-8.66015625, 5], [0, 0], [0, -10]]), line([[0, 0], [8.66015625, 5]])]),
    case("junction continues straight", [s(0, 0, 5, 0), s(5, 0, 10, 0), s(5, 0, 5, 5)], [line([[0, 0], [10, 0]]), line([[5, 0], [5, 5]])], oracle=True),
    case("crossing without shared endpoint is not split", [s(0, 0, 10, 10), s(0, 10, 10, 0)], [line([[0, 0], [10, 10]]), line([[0, 10], [10, 0]])]),
    case("degenerate input vanishes", [s(1, 1, 1, 1), s(2, 2, 2.0001, 2)], []),
    case("an undrawn hidden line away from others is left out", [s(0, 0, 10, 0), s(20, 20, 30, 20, H)], [line([[0, 0], [10, 0]])], healing=1, hidden=False),
    case("an undrawn hidden line crossing another is left out", [s(0, 0, 10, 0), s(5, -5, 5, 5, H), s(5, 5, 9, 5, H)], [line([[0, 0], [10, 0]])], healing=1, hidden=False),
    case("an undrawn hidden line at the end of another stays", [s(0, 0, 5, 0), s(5, 0, 9, 0, H)], [line([[0, 0], [5, 0]]), line([[5, 0], [9, 0]], H)], healing=1, hidden=False),
    case("undrawn hidden pieces heal a gap", [s(0, 0, 5, 0), s(5, 0, 5.3, 0, H), s(5.3, 0, 5.6, 0, H), s(5.6, 0, 5.9, 0, H), s(5.9, 0, 12, 0)], [line([[0, 0], [12, 0]])], healing=1, hidden=False),
]

count = 256
ring = [[50 * math.cos(2 * math.pi * i / count), 50 * math.sin(2 * math.pi * i / count)] for i in range(count)]
circle = [s(*ring[i], *ring[(i + 1) % count]) for i in range(count)]

generator = random.Random(7)
carriers = [((0, 0), (1, 0)), ((0, 40), (1, 0)), ((-20, -100), (0, 1)), ((100, -100), (1, 1)), ((300, 100), (2, -1))]
segments, covered = [], {O: set(), V: set(), H: set()}
for _ in range(200):
    index = generator.randrange(len(carriers))
    (x, y), (dx, dy) = carriers[index]
    start = generator.randrange(0, 60)
    end = start + generator.randrange(1, 12)
    kind = generator.choice([O, V, H])
    ends = [[x + start * dx, y + start * dy], [x + end * dx, y + end * dy]]
    generator.shuffle(ends)
    segments.append(s(*ends[0], *ends[1], kind, generator.randrange(1, 4)))
    covered[kind] |= {(index, unit) for unit in range(start, end)}
lengths, taken = {}, set()
for kind in (O, V, H):
    lengths[kind] = sum(math.hypot(*carriers[index][1]) for index, _ in covered[kind] - taken)
    taken |= covered[kind]

carriers, jittered = 12, []
for carrier in range(carriers):
    angle, at = generator.uniform(0, math.pi), 0.0
    for _ in range(20):
        start, end = at, at + generator.uniform(5, 25)
        at = start + (end - start) * generator.random()
        ends = [round(value + generator.uniform(-0.0003, 0.0003), 6) for t in (start, end) for value in (carrier * 1000 + t * math.cos(angle), t * math.sin(angle))]
        jittered.append(s(*ends))

fixture = {"jittered": {"carriers": carriers, "segments": jittered}, "cases": cases, "circle": {"radius": 50, "segments": circle}, "coverage": {"segments": segments, "lengths": lengths}}
rows = lambda values: "[\n" + ",\n".join("      " + json.dumps(value, ensure_ascii=False) for value in values) + "\n    ]"
target.parent.mkdir(parents=True, exist_ok=True)
target.write_text(
    '{\n  "jittered": {\n    "carriers": ' + str(carriers) + ',\n    "segments": ' + rows(jittered) + '\n  },\n  "cases": ' + rows(cases) + ',\n  "circle": {\n    "radius": 50,\n    "segments": ' + rows(circle)
    + '\n  },\n  "coverage": {\n    "lengths": ' + json.dumps(lengths) + ',\n    "segments": ' + rows(segments) + "\n  }\n}\n",
    encoding="utf-8",
)
assert json.loads(target.read_text(encoding="utf-8")) == fixture
