"""Independent oracle of the Puzzle 2D rewriting fixtures: plain JSON matching and editing, without the Semio engine.

`--check` (default) recomputes every expected document and refusal of `🧫️fixtures/🧪️cases.json`; `--write` records them.
"""
import copy, itertools, json, math, sys
from pathlib import Path

FIXTURES = Path(__file__).resolve().parent.parent / "🧫️fixtures"

class Refused(Exception):
    pass

def port_id(node, handle):
    prefix = node + ":"
    return handle[len(prefix):] if handle.startswith(prefix) and len(handle) > len(prefix) else handle

def owners(document):
    found = {}
    for node in document["nodes"]:
        for handle in node.get("handles", []):
            if handle["id"] in found:
                raise Refused("ambiguous-handle")
            found[handle["id"]] = (node["id"], port_id(node["id"], handle["id"]))
    return found

def handle_of(node, port):
    return next((handle for handle in node.get("handles", []) if port_id(node["id"], handle["id"]) == port), None)

def node_fits(pattern, node):
    if "kind" in pattern and pattern["kind"] != node.get("nodeKind", ""):
        return False
    for wanted in pattern.get("ports", []):
        handle = handle_of(node, wanted["id"])
        if handle is None or ("kind" in wanted and wanted["kind"] != handle.get("handleKind", "")):
            return False
    return True

def edge_fits(pattern, edge, nodes, at):
    if "kind" in pattern and pattern["kind"] != edge.get("edgeKind", ""):
        return False
    def joins(side, handle):
        end = pattern[side]
        node = nodes[end["node"]]
        return at[handle][0] == node and ("port" not in end or at[handle][1] == end["port"])
    forward = joins("source", edge["source"]) and joins("target", edge["target"])
    backward = not pattern.get("directed", True) and joins("source", edge["target"]) and joins("target", edge["source"])
    return forward or backward

def extend(pattern, document, at, nodes, edges):
    free = [node for node in pattern.get("nodes", []) if node["var"] not in nodes]
    by_id = sorted(document["nodes"], key=lambda node: node["id"])
    for images in itertools.product(*[[n for n in by_id if node_fits(p, n)] for p in free]):
        bound = dict(nodes) | {p["var"]: n["id"] for p, n in zip(free, images)}
        if len(set(bound.values())) != len(bound):
            continue
        links = pattern.get("edges", [])
        ordered = sorted(document["edges"], key=lambda edge: edge["id"])
        for chosen in itertools.product(*[[e for e in ordered if e["id"] not in edges.values() and edge_fits(p, e, bound, at)] for p in links]):
            if len({edge["id"] for edge in chosen}) == len(chosen):
                yield bound, {p["var"]: e["id"] for p, e in zip(links, chosen)}

def matches(rule, document):
    at = owners(document)
    for nodes, edges in extend(rule.get("left", {}), document, at, {}, {}):
        if not any(next(extend(forbidden["pattern"], document, at, nodes, edges), None) for forbidden in rule.get("forbidden", [])):
            yield nodes, edges

def reach(node):
    if node.get("shape") == "rectangle":
        return math.hypot(node.get("width", 48), node.get("height", 48)) / 2
    return node.get("radius", 24)

def free_position(document, node):
    def clear(x, y):
        return all(other["id"] == node["id"] or math.hypot(other["x"] - x, other["y"] - y) >= reach(node) + reach(other) + 8 for other in document["nodes"])
    if clear(node["x"], node["y"]):
        return node["x"], node["y"]
    pitch = 2 * reach(node) + 8
    for ring in range(1, 9):
        for spot in range(8 * ring):
            angle = math.tau * spot / (8 * ring)
            x = math.floor((node["x"] + pitch * ring * math.cos(angle)) * 1000 + 0.5) / 1000
            y = math.floor((node["y"] + pitch * ring * math.sin(angle)) * 1000 + 0.5) / 1000
            if clear(x, y):
                return x, y
    return max([node["x"]] + [other["x"] + reach(other) for other in document["nodes"]]) + reach(node) + 8, node["y"]

def compatible(document, source, target):
    kinds = {h["id"]: h.get("handleKind", "") for n in document["nodes"] for h in n.get("handles", [])}
    a, b = kinds[source], kinds[target]
    rows = document.get("meta", {}).get("kindCompatibility", [])
    return not rows or not a or not b or any((r["source"], r["target"]) == (a, b) or (r.get("bidirectional") and (r["source"], r["target"]) == (b, a)) for r in rows)

def template_handles(document, kind):
    prototype = next((n for n in document["nodes"] if n.get("nodeKind") == kind), None)
    if prototype is None:
        raise Refused("unknown-kind")
    return prototype, [(port_id(prototype["id"], h["id"]), {k: v for k, v in h.items() if k not in ("id", "locked")}) for h in prototype.get("handles", [])]

def created_node(basis, document, pattern, ident, position):
    kind = pattern.get("kind", "")
    prototype, templates = template_handles(basis, kind)
    node = {"id": ident, "nodeKind": kind, "x": position[0], "y": position[1], "anchor": "fixed", "handles": []}
    node |= {k: prototype[k] for k in ("shape", "radius", "width", "height", "iconKind", "scale") if k in prototype}
    left = list(templates)
    for wanted in pattern.get("ports", []):
        found = next((t for t in left if t[0] == wanted["id"] and t[1].get("handleKind") == wanted.get("kind", t[1].get("handleKind"))), None)
        found = found or next((t for t in left if "kind" in wanted and t[1].get("handleKind") == wanted["kind"]), None)
        left.remove(found)
        node["handles"].append({"id": f"{ident}:{wanted['id']}"} | found[1])
    node["handles"] += [{"id": f"{ident}:{port}"} | handle for port, handle in left]
    node["x"], node["y"] = free_position(document, node)
    return node

def locked(element):
    if element.get("locked"):
        raise Refused("locked")

def apply(rule, basis, document, nodes, edges, counter):
    left, right = rule.get("left", {}), rule.get("right", {})
    before = {e["var"] for side in ("nodes", "edges") for e in left.get(side, [])}
    after = {e["var"] for side in ("nodes", "edges") for e in right.get(side, [])}
    positions = {var: next(n for n in document["nodes"] if n["id"] == ident) for var, ident in nodes.items()}
    centre = (sum(n["x"] for n in positions.values()) / len(positions), sum(n["y"] for n in positions.values()) / len(positions)) if positions else (0, 0)
    values = [(a["var"], a["property"], a["value"]["literal"]) for a in rule.get("assignments", [])]
    deleted_nodes = [nodes[p["var"]] for p in left.get("nodes", []) if p["var"] not in after]
    doomed = [edges[p["var"]] for p in left.get("edges", []) if p["var"] not in after]
    for ident in deleted_nodes:
        handles = {h["id"] for n in document["nodes"] if n["id"] == ident for h in n.get("handles", [])}
        doomed += [e["id"] for e in sorted(document["edges"], key=lambda e: e["id"]) if (e["source"] in handles or e["target"] in handles) and e["id"] not in doomed]
    for ident in doomed:
        edge = next(e for e in document["edges"] if e["id"] == ident)
        locked(edge)
        for node in document["nodes"]:
            for handle in node.get("handles", []):
                if handle["id"] in (edge["source"], edge["target"]):
                    locked(handle)
        document["edges"].remove(edge)
    for ident in deleted_nodes:
        node = next(n for n in document["nodes"] if n["id"] == ident)
        locked(node)
        for handle in node.get("handles", []):
            locked(handle)
        document["nodes"].remove(node)
    for pattern in right.get("nodes", []):
        if pattern["var"] in before and "kind" in pattern:
            node = next(n for n in document["nodes"] if n["id"] == nodes[pattern["var"]])
            if node.get("nodeKind", "") != pattern["kind"]:
                locked(node)
                template_handles(basis, pattern["kind"])
                node["nodeKind"] = pattern["kind"]
    created = 0
    for pattern in right.get("nodes", []):
        if pattern["var"] not in before:
            counter[0] += 1
            ident = f"{pattern['var']}-{counter[0]}"
            position = (centre[0] + 80 * (created - len(deleted_nodes) + 1), centre[1] + 80)
            document["nodes"].append(created_node(basis, document, pattern, ident, position))
            nodes[pattern["var"]] = ident
            created += 1
    for pattern in right.get("edges", []):
        ends = []
        for side in ("source", "target"):
            end = pattern[side]
            node = next(n for n in document["nodes"] if n["id"] == nodes[end["node"]])
            port = end.get("port")
            ends.append(handle_of(node, port) if port else None)
        if pattern["var"] in before:
            index, edge = next((i, e) for i, e in enumerate(document["edges"]) if e["id"] == edges[pattern["var"]])
            old = [edge["source"], edge["target"]]
            at = owners(document)
            for i, side in enumerate(("source", "target")):
                if ends[i] is None:
                    previous = next(h for h in old if at[h][0] == nodes[pattern[side]["node"]])
                    ends[i] = {"id": previous}
            new = [end["id"] for end in ends]
            if new == old and pattern.get("kind", edge.get("edgeKind", "")) == edge.get("edgeKind", ""):
                continue
            locked(edge)
            document["edges"].remove(edge)
            edge = edge | {"source": new[0], "target": new[1]} | ({"edgeKind": pattern["kind"]} if "kind" in pattern else {})
        else:
            counter[0] += 1
            index, old = len(document["edges"]), []
            edge = {"id": f"{pattern['var']}-{counter[0]}", "source": ends[0]["id"], "target": ends[1]["id"]} | ({"edgeKind": pattern["kind"]} if "kind" in pattern else {})
        for end in ends:
            handle = next(h for n in document["nodes"] for h in n.get("handles", []) if h["id"] == end["id"])
            locked(handle)
            if handle["id"] not in old and any(handle["id"] in (e["source"], e["target"]) for e in document["edges"]):
                raise Refused("handle-occupied")
        if [edge["source"], edge["target"]] != old and not compatible(document, edge["source"], edge["target"]):
            raise Refused("incompatible-kinds")
        document["edges"].insert(index, edge)
    for var, key, value in values:
        if var in nodes:
            node = next(n for n in document["nodes"] if n["id"] == nodes[var])
            locked(node)
            node["text" if key == "name" else key] = value
        else:
            edge = next(e for e in document["edges"] if e["id"] == (edges.get(var) or ""))
            locked(edge)
            edge[key] = value

def shape(document):
    return json.dumps([sorted(document["nodes"], key=lambda n: n["id"]), sorted([(e["source"], e["target"], e.get("edgeKind", "")) for e in document["edges"]])], sort_keys=True)

def rewrite(document, rule):
    strategy = rule.get("strategy", {})
    mode, limits = strategy.get("mode", "once"), strategy.get("limits", {})
    basis, document, counter = document, copy.deepcopy(document), [0]
    owners(document)
    if mode == "all":
        used, kept = set(), []
        for nodes, edges in matches(rule, document):
            images = set(nodes.values()) | set(edges.values())
            if not images & used:
                used |= images
                kept.append((nodes, edges))
        for nodes, edges in kept:
            apply(rule, basis, document, nodes, edges, counter)
        return document
    seen, steps = [shape(document)], 0
    while True:
        found = next(matches(rule, document), None)
        if found is None:
            return document
        if mode == "exhaustive" and steps >= limits.get("steps", 1000):
            raise Refused("step-limit")
        size = len(document["nodes"]) + len(document["edges"])
        apply(rule, basis, document, dict(found[0]), dict(found[1]), counter)
        grown = len(document["nodes"]) + len(document["edges"])
        if grown > limits.get("elements", 100000) and grown > size:
            raise Refused("size-limit")
        steps += 1
        if mode == "once":
            return document
        if shape(document) in seen:
            raise Refused("cycle")
        seen.append(shape(document))

def expected(case, documents):
    try:
        return {"document": rewrite(documents[case["document"]], case["rule"])}
    except Refused as refusal:
        return {"refusal": str(refusal)}

def main():
    cases = json.loads((FIXTURES / "🧪️cases.json").read_text())
    documents = cases["documents"] | {name: json.loads((FIXTURES / f"{name}.json").read_text()) for name in ("concrete-forest", "nakagin-capsule-tower")}
    write, failed = "--write" in sys.argv, []
    for case in cases["cases"]:
        outcome = expected(case, documents)
        if write:
            case["expected"] = outcome
        elif case.get("expected") != outcome:
            failed.append(case["name"])
    if write:
        (FIXTURES / "🧪️cases.json").write_text(json.dumps(cases, ensure_ascii=False, indent=1) + "\n")
    print(f"{len(cases['cases']) - len(failed)}/{len(cases['cases'])} cases agree" + (f"; differing: {failed}" if failed else ""))
    return 1 if failed else 0

if __name__ == "__main__":
    sys.exit(main())
