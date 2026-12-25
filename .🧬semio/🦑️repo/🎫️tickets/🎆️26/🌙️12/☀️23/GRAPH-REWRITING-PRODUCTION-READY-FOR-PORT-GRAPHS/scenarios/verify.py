"""🧮️ Independent computation of match counts and results of the scenario rules: plain Python, no Semio code.

Models two executions of each rule: `board` is the Puzzle 2D adapter (created nodes get every handle of their kind, then
board admission), `bare` is the engine alone on the same graph (created nodes have only the ports the rule draws), which is
what a preview without the adapter's completion shows.

Run: python -B verify.py            (prints a Markdown table and the details)
"""
import copy
import json
import re
from pathlib import Path

from examples import document
from expressions import evaluate as expression

RULES = Path(__file__).resolve().parent / "rules"


class Refused(Exception):
    pass


def evaluate(text, bindings, bound, state):
    def read(var, key):
        kind, ident = bound[var]
        element = state[kind][ident]
        if key == "id":
            return ident
        if key == "kind":
            return element.get("nodeKind" if kind == "nodes" else "kind", "")
        return element.get("text" if key == "name" else key)

    def degree(var):
        return sum(bound[var][1] in (e["source"][0], e["target"][0]) for e in state["edges"].values())

    return expression(text, bindings, read, degree)


def node_fits(pattern, node):
    if pattern.get("kind") not in (None, node.get("nodeKind", "")):
        return False
    return all(p["id"] in node["handles"] and p.get("kind") in (None, node["handles"][p["id"]]["kind"]) for p in pattern["ports"])


def edge_fits(pattern, edge, nodes):
    def joins(end, at):
        return at[0] == nodes[end["node"]] and end.get("port") in (None, at[1])

    if pattern.get("kind") not in (None, edge["kind"]):
        return False
    if joins(pattern["source"], edge["source"]) and joins(pattern["target"], edge["target"]):
        return True
    return not pattern["directed"] and joins(pattern["source"], edge["target"]) and joins(pattern["target"], edge["source"])


def extend(patterns, links, state, incident, nodes, edges):
    """Backtracks over the unbound node variables, following drawn edges first."""
    open_links = [link for link in links if link["var"] not in edges]
    for link in open_links:
        ends = [link["source"]["node"], link["target"]["node"]]
        known = next((var for var in ends if var in nodes), None)
        if known is None:
            continue
        for ident in sorted(incident.get(nodes[known], ())):
            if ident in edges.values():
                continue
            edge = state["edges"][ident]
            unbound = [var for var in ends if var not in nodes]
            if not unbound:
                if edge_fits(link, edge, nodes):
                    yield from extend(patterns, links, state, incident, nodes, edges | {link["var"]: ident})
                continue
            var = unbound[0]
            for other in {edge["source"][0], edge["target"][0]} - set(nodes.values()):
                if node_fits(patterns[var], state["nodes"][other]) and edge_fits(link, edge, nodes | {var: other}):
                    yield from extend(patterns, links, state, incident, nodes | {var: other}, edges | {link["var"]: ident})
        return
    free = [var for var in sorted(patterns) if var not in nodes]
    if not free:
        if not open_links:
            yield nodes, edges
        return
    for ident, node in state["nodes"].items():
        if ident not in nodes.values() and node_fits(patterns[free[0]], node):
            yield from extend(patterns, links, state, incident, nodes | {free[0]: ident}, edges)


def incidence(state):
    found = {}
    for ident, edge in state["edges"].items():
        for side in ("source", "target"):
            found.setdefault(edge[side][0], set()).add(ident)
    return found


def side(rule, *roles):
    return {n["var"]: n for n in rule["nodes"] if n["role"] in roles}, [e for e in rule["edges"] if e["role"] in roles]


def matches(rule, state, bindings):
    left_nodes, left_edges = side(rule, "preserve", "delete")
    incident = incidence(state)
    groups = sorted({x["group"] for x in rule["nodes"] + rule["edges"] if x["role"] == "forbid"})
    found = []
    for nodes, edges in extend(left_nodes, left_edges, state, incident, {}, {}):
        if rule.get("condition"):
            bound = {v: ("nodes", i) for v, i in nodes.items()} | {v: ("edges", i) for v, i in edges.items()}
            if evaluate(rule["condition"], bindings, bound, state) is not True:
                continue
        deleted = [nodes[v] for v, n in left_nodes.items() if n["role"] == "delete"]
        if rule["strategy"]["dangling"] == "refuse" and any(incident.get(n, set()) - set(edges.values()) for n in deleted):
            continue
        blocked = False
        for group in groups:
            extra = {n["var"]: n for n in rule["nodes"] if n["role"] == "forbid" and n["group"] == group}
            links = [e for e in rule["edges"] if e["role"] == "forbid" and e["group"] == group]
            if next(extend(left_nodes | extra, links, state, incident, nodes, edges), None):
                blocked = True
                break
        if not blocked:
            found.append((nodes, edges))
    order_nodes, order_edges = sorted(left_nodes), sorted(e["var"] for e in left_edges)
    return sorted(found, key=lambda m: [m[0][v] for v in order_nodes] + [m[1][v] for v in order_edges])


def reach(node):
    return node.get("radius", node.get("_radius", 24))


def free_position(state, node):
    def clear(x, y):
        return all(o is node or ((o["x"] - x) ** 2 + (o["y"] - y) ** 2) ** 0.5 >= reach(node) + reach(o) + 8 for o in state["nodes"].values())

    from math import cos, pi, sin
    if clear(node["x"], node["y"]):
        return node["x"], node["y"]
    for ring in range(1, 9):
        for spot in range(8 * ring):
            angle = 2 * pi * spot / (8 * ring)
            x = node["x"] + (2 * reach(node) + 8) * ring * cos(angle)
            y = node["y"] + (2 * reach(node) + 8) * ring * sin(angle)
            if clear(x, y):
                return round(x, 3), round(y, 3)
    return node["x"] + 2 * reach(node), node["y"]


def fresh(used, var, counter):
    while True:
        counter[0] += 1
        if f"{var}-{counter[0]}" not in used:
            return f"{var}-{counter[0]}"


def apply(rule, state, basis, found, bindings, counter, board, moved):
    nodes, edges = dict(found[0]), dict(found[1])
    bound = {v: ("nodes", i) for v, i in nodes.items()} | {v: ("edges", i) for v, i in edges.items()}
    values = [(a["var"], a["property"], evaluate(a["expression"], bindings, bound, state)) for a in rule["assignments"]]
    left_nodes, left_edges = side(rule, "preserve", "delete")
    right_nodes, right_edges = side(rule, "preserve", "create")
    gone = [nodes[v] for v in sorted(left_nodes) if left_nodes[v]["role"] == "delete"]
    places = [(state["nodes"][i]["x"], state["nodes"][i]["y"]) for i in gone]
    centre = [sum(state["nodes"][i][k] for i in nodes.values()) / max(len(nodes), 1) for k in ("x", "y")]
    doomed = [edges[e["var"]] for e in left_edges if e["role"] == "delete"]
    doomed += [i for i, e in state["edges"].items() if i not in doomed and {e["source"][0], e["target"][0]} & set(gone)]
    for ident in doomed:
        del state["edges"][ident]
    for ident in gone:
        del state["nodes"][ident]
    made = 0
    for var in sorted(right_nodes):
        pattern = right_nodes[var]
        if pattern["role"] != "create":
            continue
        ident = fresh(state["nodes"], var, counter)
        x, y = places[made] if made < len(places) else (centre[0] + 80 * (made - len(places) + 1), centre[1] + 80)
        node = {"id": ident, "nodeKind": pattern.get("kind", ""), "x": x, "y": y, "handles": {}}
        node["handles"] = {p["id"]: {"kind": p.get("kind", "")} for p in pattern["ports"]}
        if board:
            proto = next((n for n in basis["nodes"].values() if n["nodeKind"] == node["nodeKind"]), None)
            if proto is None:
                raise Refused("unknown-kind")
            node["handles"] = {k: dict(h) for k, h in proto["handles"].items()}
            # the document gets these, the engine graph of the running rewrite does not: conditions cannot read them
            node |= {f"_{k}": proto[k] for k in ("radius", "iconKind") if k in proto}
        nodes[var] = ident
        state["nodes"][ident] = node
        if board and not {"x", "y"} & {a["property"] for a in rule["assignments"] if a["var"] == var}:
            spot = free_position(state, node)
            if spot != (x, y):
                moved.append(ident)
                node["x"], node["y"] = spot
        bound[var] = ("nodes", ident)
        made += 1
    for pattern in sorted(right_edges, key=lambda e: e["var"]):
        if pattern["role"] != "create":
            continue
        ends = [(nodes[pattern[s]["node"]], pattern[s].get("port")) for s in ("source", "target")]
        if board:
            used = {tuple(e[s]) for e in state["edges"].values() for s in ("source", "target")}
            if any(tuple(end) in used for end in ends):
                raise Refused("handle-occupied")
            kinds = tuple(state["nodes"][n]["handles"][p]["kind"] for n, p in ends)
            if all(kinds) and kinds not in state["compatible"]:
                raise Refused(f"incompatible-kinds {kinds[0]} / {kinds[1]}")
        state["edges"][fresh(state["edges"], pattern["var"], counter)] = {"source": ends[0], "target": ends[1], "kind": pattern.get("kind", "")}
    for var, key, value in values:
        kind, ident = bound[var] if var in bound else ("nodes", nodes[var])
        element, name = state[kind][ident], "text" if key == "name" else key
        if value is None:
            element.pop(name, None)
        else:
            element[name] = value


def size(state):
    return f"{len(state['nodes'])}/{len(state['edges'])}"


def run(rule, start, board=True, bindings=None):
    state = copy.deepcopy(start)
    bindings = {p["name"]: p["default"] for p in rule["parameters"]} | (bindings or {})
    strategy, limits, counter = rule["strategy"], rule["strategy"]["limits"], [0]
    first = matches(rule, state, bindings)
    moved = []
    result = {"matches": len(first), "steps": 0, "applied": 0, "outcome": "converged", "moved": moved}
    try:
        if strategy["mode"] == "all":
            used, kept = set(), []
            for nodes, edges in first:
                images = {("n", i) for i in nodes.values()} | {("e", i) for i in edges.values()}
                if not images & used:
                    used |= images
                    kept.append((nodes, edges))
            for found in kept:
                apply(rule, state, start, found, bindings, counter, board, moved)
            result |= {"steps": 1 if kept else 0, "applied": len(kept)}
        else:
            found = first
            while found:
                if strategy["mode"] == "exhaustive" and result["steps"] >= limits["steps"]:
                    result["outcome"] = "step-limit"
                    break
                trial = copy.deepcopy(state)
                apply(rule, trial, start, found[0], bindings, counter, board, moved)
                total = len(trial["nodes"]) + len(trial["edges"])
                if total > limits["elements"] and total > len(state["nodes"]) + len(state["edges"]):
                    result["outcome"] = "size-limit"
                    break
                state = trial
                result["steps"] += 1
                result["applied"] += 1
                if strategy["mode"] == "once":
                    break
                found = matches(rule, state, bindings)
    except Refused as refusal:
        result["outcome"] = f"refused: {refusal}"
        state = copy.deepcopy(start)
    if board and result["outcome"] in ("step-limit", "size-limit"):
        result["shown"] = size(state)
        result["outcome"] = f"refused: {result['outcome']}"
        state = copy.deepcopy(start)
    for node in state["nodes"].values():
        for key in ("radius", "iconKind"):
            if f"_{key}" in node:
                node.setdefault(key, node.pop(f"_{key}"))
    result["size"] = size(state)
    return result, state


def check_roles(rule):
    nodes = {n["var"]: n for n in rule["nodes"]}
    for edge in rule["edges"]:
        for end in (edge["source"], edge["target"]):
            node = nodes[end["node"]]
            allowed = {"preserve": ("preserve",), "delete": ("preserve", "delete"), "create": ("preserve", "create"), "forbid": ("preserve", "delete", "forbid")}[edge["role"]]
            assert node["role"] in allowed, (edge["var"], node["var"])
            assert "port" not in end or end["port"] in [p["id"] for p in node["ports"]], (edge["var"], end)


def load(name):
    rule = json.loads(next(RULES.glob(f"{name}*.json")).read_text())
    check_roles(rule)
    return rule


def renamed(rule, names):
    """The left side of the rule under other node variable names."""
    body = copy.deepcopy(rule)
    body["nodes"] = [n | {"var": names.get(n["var"], n["var"])} for n in body["nodes"] if n["role"] != "create"]
    body["edges"] = [e | {s: e[s] | {"node": names.get(e[s]["node"], e[s]["node"])} for s in ("source", "target")} for e in body["edges"] if e["role"] != "create"]
    body["assignments"] = []
    body.pop("condition", None)
    return body


def variant(rule, **changes):
    body = copy.deepcopy(rule)
    body["strategy"] |= changes
    return body


def main():
    forest, tower, notes = document("forest"), document("tower"), []
    print(f"forest {size(forest)} (nodes/edges), tower {size(tower)}")
    print("| rule | on | matches | applied | outcome | result nodes/edges | engine alone |")
    print("|---|---|---|---|---|---|---|")

    def row(label, rule, on, start, **more):
        board, state = run(rule, start, True, **more)
        bare, _ = run(rule, start, False, **more)
        shown = f" (preview reached {board['shown']})" if "shown" in board else ""
        print(f"| {label} | {on} | {board['matches']} | {board['applied']} | {board['outcome']}{shown} | {board['size']} | {bare['applied']} applied, {bare['outcome']}, {bare['size']} |")
        if board["moved"]:
            notes.append(f"{label}: {len(board['moved'])} created nodes moved off their computed spot by overlap avoidance")
        return state

    once = row("01", load("01"), "forest", forest)
    row("01 again", load("01"), "result of 01", once)
    row("02", load("02"), "forest", forest)
    taper = row("03", load("03"), "forest", forest)
    row("03 minimum=0 shrink=4", load("03"), "forest", forest, bindings={"minimum": 0})
    crown = row("04", load("04"), "forest", forest)
    row("05", load("05"), "tower", tower)
    wrong = load("05")
    next(n for n in wrong["nodes"] if n["var"] == "n")["kind"] = "Capsule L"
    row("05 new=Capsule L", wrong, "tower", tower)
    row("06", load("06"), "tower", tower)
    row("07", load("07"), "tower", tower)
    row("07 exhaustive", variant(load("07"), mode="exhaustive"), "tower", tower)
    row("08", load("08"), "tower", tower)
    row("08 all", variant(load("08"), mode="all"), "tower", tower)
    row("08 exhaustive", variant(load("08"), mode="exhaustive"), "tower", tower)
    undocked = row("09", load("09"), "tower", tower)
    row("10", load("10"), "tower", tower)
    row("10 after 09", load("10"), "result of 09", undocked)
    shifted = row("11", load("11"), "tower", tower)
    row("11 prefix=Capsule", load("11"), "tower", tower, bindings={"prefix": "Capsule "})
    row("11 prefix=Capsule X", load("11"), "tower", tower, bindings={"prefix": "Capsule X"})
    listed = load("11") | {"condition": "c.kind in ['Capsule J', 'Capsule L']"}
    row("11 condition with in", listed, "tower", tower)
    bare_radius = load("03")
    bare_radius["assignments"] = []
    row("03 without the radius assignment", bare_radius, "forest", forest)
    typo = load("03")
    typo["assignments"][0]["expression"] = "s.radus - $shrink"
    row("03 with a typo s.radus", typo, "forest", forest)

    left_busy = load("01")
    for item in left_busy["nodes"] + left_busy["edges"]:
        for end in ([item] if "role" in item and "source" not in item else [item.get("source"), item.get("target")]):
            if end and end.get("port") == "v0" and end.get("node") == "s":
                end["port"] = "v7"
    left_busy["nodes"] = [n | {"ports": [{"id": "v7" if n["var"] == "s" else "v8"}]} if n["var"] in "sm" else n for n in left_busy["nodes"]]
    left_busy["edges"] = [e | {"target": {"node": "m", "port": "v8"}} if e["var"] == "link" else e for e in left_busy["edges"]]
    _, one_side = run(left_busy, forest)
    row("04 with s.v7 already used", load("04"), "forest + edge at v7", one_side)
    merged = load("04")
    for item in merged["nodes"] + merged["edges"]:
        if item["role"] == "forbid":
            item["group"] = "forbidden"
    row("04 with s.v7 used, one forbid group", merged, "forest + edge at v7", one_side)

    print()
    print("\n".join(notes))
    print("taper radii:", sorted((n["radius"] for n in taper["nodes"].values()), reverse=True))
    print("crown positions:", {n["id"]: (round(n["x"], 1), round(n["y"], 1)) for n in crown["nodes"].values()})
    slots = {}
    for edge in tower["edges"].values():
        node, port = edge["source"]
        if tower["nodes"][node]["nodeKind"] == "Tambour" and port == "sl0_d0":
            kind = tower["nodes"][edge["target"][0]]["nodeKind"]
            slots[kind] = slots.get(kind, 0) + 1
    print("docked at Tambour.sl0_d0:", slots)
    bad = sum((tower["nodes"][e["source"][0]]["handles"][e["source"][1]]["kind"], tower["nodes"][e["target"][0]]["handles"][e["target"][1]]["kind"]) not in tower["compatible"] for e in tower["edges"].values())
    used = {tuple(e[s]) for e in tower["edges"].values() for s in ("source", "target")}
    print("shipped tower: edges violating its own compatibility table:", bad)
    print("shipped tower: free handles:", sum((i, p) not in used for i, n in tower["nodes"].items() for p in n["handles"]))
    print("forest: free handles:", sum(len(n["handles"]) for n in forest["nodes"].values()))
    for lower, upper in (("a", "b"), ("z", "a")):
        first = matches(renamed(load("08"), {"a": lower, "b": upper}), tower, {})[0][0]
        print(f"08 first match with lower='{lower}', upper='{upper}': lower tambour {tower['nodes'][first[lower]]['text']}")


if __name__ == "__main__":
    main()
