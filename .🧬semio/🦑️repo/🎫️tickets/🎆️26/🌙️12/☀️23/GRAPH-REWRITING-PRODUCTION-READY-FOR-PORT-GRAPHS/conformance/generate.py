#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["networkx==3.6.1"]
# ///
"""🎲️ Seeded random graphs and rules with oracle results, one JSON case per line.

`generate.py [--seed 0] [--count 200] [--out FILE]`; case `i` depends only on `seed` and `i`.
Areas the specification leaves open are generated only where `oracle.py` has a documented reading.
"""
import argparse
import json
import random
import sys

sys.dont_write_bytecode = True
import oracle

KINDS = ["A", "B"]


def values(rng):
    return rng.choice([0, 1, 2, "1", "x", True, False, [1, 2]])


def random_graph(rng):
    nodes = []
    for index in range(rng.randint(0, 5)):
        ports = [{"id": "p", "kind": rng.choice(["s", "t"]), "direction": rng.choice(["in", "out", "undirected"]), "properties": {}}] if rng.random() < 0.6 else []
        nodes.append({"id": f"n{index}", "kind": rng.choice(KINDS), "name": rng.choice(["", "n"]), "x": rng.choice([0, 10, 25]), "y": rng.choice([0, 10]), "width": 0, "height": 0, "ports": ports,
                      "properties": {"w": values(rng)} if rng.random() < 0.8 else {}})

    def end(node):
        return {"node": node["id"], **({"port": "p"} if node["ports"] and rng.random() < 0.5 else {})}

    edges = [{"id": f"e{index}", "kind": rng.choice(["E", "E", "F"]), "source": end(rng.choice(nodes)), "target": end(rng.choice(nodes)),
              "properties": {"w": values(rng)} if rng.random() < 0.3 else {}} for index in range(rng.randint(0, 6) if nodes else 0)]
    return {"nodes": nodes, "edges": edges}


def atom(rng, variables):
    choices = [lambda: str(rng.choice([0, 1, 2])), lambda: rng.choice(["'1'", "'x'", "true", "false", "null"]), lambda: "$k"]
    if variables:
        choices += [lambda: f"{rng.choice(variables)}.w"] * 4 + [lambda: f"degree({rng.choice(variables)})", lambda: f"{rng.choice(variables)}.x", lambda: f"{rng.choice(variables)}.kind"]
    return rng.choice(choices)()


def expression(rng, variables, depth=2):
    if depth == 0 or rng.random() < 0.3:
        return atom(rng, variables)
    a, b = expression(rng, variables, depth - 1), expression(rng, variables, depth - 1)
    return rng.choice([
        f"({a}) {rng.choice(['=', '!=', '<', '<=', '>', '>=', '+', '-', '*', '/'])} ({b})",
        f"({a}) {rng.choice(['and', 'or'])} ({b})",
        f"({a}) in [{b}, {atom(rng, variables)}]",
        f"coalesce({a}, {b})",
    ])


def random_rule(rng):
    left_nodes = []
    for index in range(rng.choice([0, 1, 1, 2, 2, 2, 3])):
        ports = [{"id": "p"}] if rng.random() < 0.15 else []
        left_nodes.append({"var": f"x{index}", **({"kind": rng.choice(KINDS)} if rng.random() < 0.5 else {}), "ports": ports, "ensure": False})
    names = [n["var"] for n in left_nodes]

    def end(node):
        return {"node": node["var"], **({"port": "p"} if node["ports"] and rng.random() < 0.5 else {})}

    def pattern_edge(var, source, target, ensure=False, kind="E"):
        return {"var": var, **({"kind": kind} if kind else {}), "source": end(source), "target": end(target), "directed": rng.random() < 0.7, "ensure": ensure}

    left_edges = [pattern_edge(f"f{index}", rng.choice(left_nodes), rng.choice(left_nodes), kind=rng.choice(["E", "E", None]))
                  for index in range(rng.choice([0, 1, 1, 2]) if left_nodes else 0)]
    forbidden = []
    if left_nodes and rng.random() < 0.25:
        anchor = rng.choice(left_nodes)
        shared = {"var": anchor["var"], "ports": [], "ensure": False}
        witness = {"var": "w", "ports": [], "ensure": False}
        ends = [shared, witness] if rng.random() < 0.5 else [witness, shared]
        forbidden.append({"group": "g0", "pattern": {"nodes": [shared, witness], "edges": [pattern_edge("h", *ends)]}})

    kept = [n for n in left_nodes if rng.random() < 0.8]
    kept = [{**n, "ports": []} if n["ports"] and rng.random() < 0.3 else n for n in kept]
    kept_names = {n["var"] for n in kept}
    ported = {n["var"] for n in kept if n["ports"]}

    def carried(edge):
        ends = {side: {k: v for k, v in edge[side].items() if k == "node" or edge[side]["node"] in ported} for side in ("source", "target")}
        if rng.random() < 0.25:
            ends = {"source": ends["target"], "target": ends["source"]}
        return {**edge, **ends}

    right_edges = [carried(e) for e in left_edges if {e["source"]["node"], e["target"]["node"]} <= kept_names and rng.random() < 0.6]
    created = [{"var": f"y{index}", "kind": rng.choice(KINDS), "ports": [], "ensure": False} for index in range(rng.choice([0, 0, 0, 1, 1, 2]))]
    pool = kept + created
    new_edges = [pattern_edge(f"c{index}", rng.choice(pool), rng.choice(pool)) for index in range(rng.choice([0, 0, 1, 2]) if pool else 0)]
    if kept and rng.random() < 0.15:
        new_edges.append(pattern_edge("m", rng.choice(kept), rng.choice(kept), ensure=True, kind="L"))
    if kept and rng.random() < 0.15:
        created.append({"var": "z", "kind": rng.choice(KINDS), "ports": [], "ensure": True})
        new_edges.append(pattern_edge("s", rng.choice(kept), created[-1], ensure=True, kind="L"))
        pool.append(created[-1])
    deletes = len(kept) < len(left_nodes) or len(right_edges) < len(left_edges)

    condition = expression(rng, names) if rng.random() < 0.4 else None
    targets = [x["var"] for x in kept + created + right_edges]
    assignments, taken = [], set()
    for _ in range(rng.choice([0, 0, 1, 2]) if targets else 0):
        var = rng.choice(targets)
        if var not in taken:
            taken.add(var)
            field, source = "w", expression(rng, names)
            anchors = [n["var"] for n in left_nodes]
            if anchors and var in {n["var"] for n in kept + created if not n["ensure"]} and rng.random() < 0.3:
                field = rng.choice(["x", "name"])
                anchor = rng.choice(anchors)
                valid = f"{anchor}.x + 1" if field == "x" else f"{anchor}.name + 'a'"
                source = valid if rng.random() < 0.7 else source
            assignments.append({"var": var, "property": field, "value": oracle.parse(source), "text": source})
    return {
        "left": {"nodes": left_nodes, "edges": left_edges}, "forbidden": forbidden,
        **({"condition": oracle.parse(condition), "conditionText": condition} if condition else {}),
        "right": {"nodes": kept + created, "edges": right_edges + new_edges}, "assignments": assignments,
        "strategy": {"mode": rng.choice(["once", "all", "exhaustive"]), "dangling": rng.choice(["delete", "refuse"]),
                     "injective": deletes or rng.random() < 0.7, "limits": {"steps": rng.randint(1, 4), "elements": rng.randint(8, 16), "matches": rng.choice([4, 64, 64])}},
    }


def generate(seed, index):
    """🌱️ One case, or None when it reaches a point the specification leaves open."""
    rng = random.Random(f"{seed}/{index}")
    case = {"name": f"random-{seed}-{index}", "graph": random_graph(rng), "rule": random_rule(rng), "bindings": {"k": rng.choice([0, 1, "1"])}}
    try:
        case["expect"] = oracle.expect(case)
    except oracle.Unsettled:
        return None
    case["expect"].pop("explanation", None)
    return case


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("--count", type=int, default=200)
    parser.add_argument("--out")
    arguments = parser.parse_args()
    out = open(arguments.out, "w", encoding="utf-8") if arguments.out else sys.stdout
    index = written = skipped = 0
    outcomes = {}
    while written < arguments.count:
        case = generate(arguments.seed, index)
        index += 1
        if case is None:
            skipped += 1
            continue
        written += 1
        kind = case["expect"].get("result", {}).get("outcome", {}).get("kind", "diagnostic")
        outcomes[kind] = outcomes.get(kind, 0) + 1
        print(json.dumps(case, ensure_ascii=False), file=out)
    print(f"{written} cases, {skipped} skipped as unsettled, by outcome {outcomes}", file=sys.stderr)


if __name__ == "__main__":
    main()
