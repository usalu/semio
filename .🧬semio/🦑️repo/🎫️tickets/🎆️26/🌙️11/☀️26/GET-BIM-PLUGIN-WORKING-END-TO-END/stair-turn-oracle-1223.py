"""🪜️ Independent check of the stair turn fixture: flights and landings are placed by composing the local frames of a walker (advance, step aside, turn), with 1.0 m width and landing depth, 0.1 m well, a riser of at most 0.18 m and Blondel's 0.62 m stride. Run: python3 -I stair-turn-oracle-1223.py <fixture.json>"""
import json, math, sys

WIDTH, DEPTH, GAP = 1.0, 1.0, 0.1

def place(origin, heading, ahead, left):
    z = complex(*origin) + complex(ahead, left) * complex(math.cos(heading), math.sin(heading))
    return [z.real, z.imag]

def run(fixture, case):
    foot, toward = fixture["foot"], fixture["toward"]
    heading = math.atan2(toward[1] - foot[1], toward[0] - foot[0])
    count = math.ceil(fixture["storeyHeight"] / 0.18 - 1e-9)
    tread = max(0.62 - 2 * fixture["storeyHeight"] / count, 0.27)
    if case["shape"] == "straight":
        return [(foot, heading, count)], []
    first = round(count * 0.5) if case["shape"] == "l-turn" else math.ceil(count / 2)
    going = (first - 1) * tread
    if case["shape"] == "l-turn":
        side = 1 if case["turn"] == "left" else -1
        start = place(foot, heading, going + DEPTH - WIDTH / 2, side * WIDTH / 2)
        return [(foot, heading, first), (start, heading + side * math.pi / 2, count - first)], [(place(foot, heading, going + DEPTH / 2, 0), WIDTH, DEPTH)]
    return [(foot, heading, first), (place(foot, heading, going, WIDTH + GAP), heading + math.pi, count - first)], [(place(foot, heading, going + DEPTH / 2, (WIDTH + GAP) / 2), 2 * WIDTH + GAP, DEPTH)]

def near(a, b):
    return all(abs(x - y) < 1e-9 for x, y in zip(a, b))

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
failed = 0
for case in fixture["stairs"]:
    flights, landings = run(fixture, case)
    ok = len(flights) == len(case["flights"]) and len(landings) == len(case["landings"])
    ok = ok and all(near(s, f["start"]) and abs(h - math.radians(f["degrees"])) < 1e-9 and n == f["risers"] for (s, h, n), f in zip(flights, case["flights"]))
    ok = ok and all(near(c, l["centre"]) and near((w, d), (l["width"], l["depth"])) for (c, w, d), l in zip(landings, case["landings"]))
    if not ok:
        failed += 1
        print("MISMATCH", case["name"], flights, landings)
print("failed", failed)
sys.exit(1 if failed else 0)
