"""Writes the shared route fixture; expected routes come from exhaustive simple-path enumeration, independent of both routers."""

import json
import pathlib
import random

MAX_HOPS = 8
RANK = {"Lossy": 0, "Semantic": 1, "Canonical": 2, "Exact": 3}
NAME = {rank: name for name, rank in RANK.items()}


def kind(name, subset="*"):
    return f"{name}@1/{subset}"


def best(edges, source, goal, limit):
    limit = min(limit, MAX_HOPS)
    if source == goal:
        return None
    found = []

    def walk(node, seen, path):
        for start, target, fidelity in edges:
            if start != node or target in seen or len(path) >= limit:
                continue
            step = path + [(target, RANK[fidelity])]
            if target == goal:
                found.append(step)
            else:
                walk(target, seen | {target}, step)

    walk(source, {source}, [])
    if not found:
        return None
    path = min(found, key=lambda p: (-min(r for _, r in p), len(p), [t.encode() for t, _ in p]))
    return [t for t, _ in path], NAME[min(r for _, r in path)]


def case(name, edges, queries):
    rows = []
    for query in queries:
        source, goal, *limit = query
        result = best(edges, source, goal, limit[0] if limit else MAX_HOPS)
        row = {"from": source, "into": goal}
        if limit:
            row["maxHops"] = limit[0]
        row["route"] = result[0] if result else None
        if result:
            row["fidelity"] = result[1]
        rows.append(row)
    return {"name": name, "edges": [list(edge) for edge in edges], "queries": rows}


a, b, c, d = (kind(f"s.t.{n}") for n in "abcd")
chain = [kind(f"s.t.n{i}") for i in range(11)]
puzzle, mesh, drawing, image, png = (kind(n) for n in ("s.puzzle.puzzle3d", "s.stdio.mesh", "s.stdio.drawing", "s.stdio.image", "s.stdio.png"))

cases = [
    case("higher minimum fidelity beats fewer hops", [(a, c, "Lossy"), (a, b, "Exact"), (b, c, "Exact")], [(a, c), (a, c, 1), (c, a)]),
    case("fewer hops win at equal minimum fidelity", [(a, b, "Canonical"), (b, c, "Canonical"), (c, d, "Canonical"), (a, d, "Canonical"), (a, c, "Exact")], [(a, d)]),
    case("the minimum fidelity of a route is its weakest hop", [(a, b, "Exact"), (b, d, "Lossy"), (a, c, "Semantic"), (c, d, "Semantic")], [(a, d), (a, b)]),
    case("ties compare coordinates byte-wise, not by locale", [(a, kind("s.t.alpha"), "Exact"), (a, kind("s.t.Zeta"), "Exact"), (kind("s.t.alpha"), d, "Exact"), (kind("s.t.Zeta"), d, "Exact")], [(a, d)]),
    case("ties compare UTF-8 bytes, not UTF-16 units", [(a, kind("s.t.\U00010000"), "Exact"), (a, kind("s.t.\ue000"), "Exact"), (kind("s.t.\U00010000"), d, "Exact"), (kind("s.t.\ue000"), d, "Exact")], [(a, d)]),
    case("a coordinate sorts before every longer coordinate it prefixes", [(a, kind("s.t.m", "bc"), "Exact"), (a, kind("s.t.m", "b"), "Exact"), (kind("s.t.m", "bc"), d, "Exact"), (kind("s.t.m", "b"), d, "Exact")], [(a, d)]),
    case("the first differing hop decides a tie", [(a, b, "Exact"), (a, c, "Exact"), (b, kind("s.t.z"), "Exact"), (c, kind("s.t.e"), "Exact"), (kind("s.t.z"), d, "Exact"), (kind("s.t.e"), d, "Exact")], [(a, d)]),
    case("a route never revisits a dialect and never leads back to its source", [(a, b, "Exact"), (b, a, "Exact"), (b, c, "Exact")], [(a, c), (a, a), (a, d)]),
    case("eight hops are the limit", [(chain[i], chain[i + 1], "Exact") for i in range(10)], [(chain[0], chain[8]), (chain[0], chain[9]), (chain[0], chain[9], 20), (chain[0], chain[4], 3), (chain[0], chain[4], 4), (chain[0], chain[1], 0)]),
    case("a high fidelity route beyond the limit yields to a shorter lossy one", [(chain[i], chain[i + 1], "Exact") for i in range(9)] + [(chain[0], chain[9], "Lossy")], [(chain[0], chain[9])]),
    case("puzzle to a raster format crosses four hubs", [(puzzle, mesh, "Semantic"), (mesh, drawing, "Lossy"), (drawing, image, "Lossy"), (image, png, "Exact"), (png, image, "Exact"), (image, drawing, "Semantic"), (drawing, mesh, "Lossy"), (mesh, puzzle, "Lossy")], [(puzzle, png), (png, puzzle), (puzzle, image, 2)]),
]

for seed in range(1, 9):
    dice = random.Random(seed)
    nodes = [kind(f"s.random.d{i:02}") for i in range(12)]
    pairs = [(x, y) for x in nodes for y in nodes if x != y]
    edges = [(x, y, dice.choice(list(RANK))) for x, y in dice.sample(pairs, 14 + 3 * seed)]
    queries = [(x, y) if i % 3 else (x, y, dice.randint(1, 5)) for i, (x, y) in enumerate(dice.sample(pairs, 24))]
    cases.append(case(f"random graph {seed}", edges, queries))

target = pathlib.Path(__file__).parents[7] / "🧰️framework/🔨️modules/🚪️io/🧭️route/🧫️fixtures/🔣️.json"
lines = ",\n".join("    " + json.dumps(c, ensure_ascii=False) for c in cases)
target.write_text(f'{{\n  "maxHops": {MAX_HOPS},\n  "cases": [\n{lines}\n  ]\n}}\n', encoding="utf-8")
routed = sum(1 for c in cases for q in c["queries"] if q["route"])
total = sum(len(c["queries"]) for c in cases)
print(len(cases), "cases", total, "queries", routed, "routed", max(len(q["route"] or []) for c in cases for q in c["queries"]), "longest")
