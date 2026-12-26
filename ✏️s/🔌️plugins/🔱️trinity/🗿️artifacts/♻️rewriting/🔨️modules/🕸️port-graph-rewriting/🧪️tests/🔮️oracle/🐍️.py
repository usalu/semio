"""🔮️ Independent oracle for the port graph rewriting definition in ../../README.md, built on networkx and jsonschema."""

import copy
import itertools
import json
import math
import random
import sys
from collections import Counter
from pathlib import Path

import jsonschema
import networkx as nx
from networkx.algorithms.isomorphism import DiGraphMatcher

ROOT = Path(__file__).resolve().parents[2]
VECTORS = ROOT / "🧫️vectors"
SCHEMA = ROOT / "🧬️schema" / "🔣️.json"
GEOMETRY = ("x", "y", "width", "height")
FIELDS = ("name", *GEOMETRY)
EXCLUDED = {"coinciding-preserved-nodes", "coinciding-preserved-edges", "ensure-repeated-assignment"}
SIDES = ("source", "target")
ARITHMETIC = {"add": lambda a, b: a + b, "subtract": lambda a, b: a - b, "multiply": lambda a, b: a * b, "divide": lambda a, b: a / b, "modulo": math.fmod}
ORDER = {"less": lambda a, b: a < b, "lessEqual": lambda a, b: a <= b, "greater": lambda a, b: a > b, "greaterEqual": lambda a, b: a >= b}


def number(value):
    """🔢️ Whether a JSON value is a number."""
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def canon(value):
    """🧂️ Structural identity of a JSON value, keeping booleans apart from numbers."""
    if isinstance(value, bool) or value is None or isinstance(value, str):
        return json.dumps(value)
    if number(value):
        return repr(int(value)) if math.isfinite(value) and value == int(value) else repr(value)
    if isinstance(value, list):
        return "[" + ",".join(map(canon, value)) + "]"
    return "{" + ",".join(f"{json.dumps(k)}:{canon(value[k])}" for k in sorted(value)) + "}"


def tidy(value):
    """🧹️ Integral floats written as integers, recursively."""
    if isinstance(value, float) and abs(value) <= 2**53 and value == int(value):
        return int(value)
    if isinstance(value, list):
        return list(map(tidy, value))
    if isinstance(value, dict):
        return {k: tidy(v) for k, v in value.items()}
    return value


def port_of(raw):
    """🔌️ Port with its defaults filled in."""
    return {"kind": raw.get("kind", ""), "direction": raw.get("direction", "undirected"), "properties": dict(raw.get("properties", {}))}


def load(raw):
    """📥️ Graph JSON as id-keyed maps with defaults filled in."""
    nodes = {n["id"]: {"kind": n.get("kind", ""), "name": n.get("name", ""), **{k: n.get(k, 0) for k in GEOMETRY}, "ports": {p["id"]: port_of(p) for p in n.get("ports", [])}, "properties": dict(n.get("properties", {}))} for n in raw.get("nodes", [])}
    edges = {e["id"]: {"kind": e.get("kind", ""), **{s: {"node": e[s]["node"], "port": e[s].get("port")} for s in SIDES}, "properties": dict(e.get("properties", {}))} for e in raw.get("edges", [])}
    return {"nodes": nodes, "edges": edges}


def dump(graph):
    """📤️ Graph maps back to compact graph JSON."""
    nodes, edges = [], []
    for key, n in graph["nodes"].items():
        out = {"id": key, **{k: n[k] for k in ("kind", "name") if n[k]}, **{k: n[k] for k in GEOMETRY if n[k]}}
        if n["ports"]:
            out["ports"] = [{"id": p, **({"kind": q["kind"]} if q["kind"] else {}), "direction": q["direction"], **({"properties": q["properties"]} if q["properties"] else {})} for p, q in n["ports"].items()]
        if n["properties"]:
            out["properties"] = n["properties"]
        nodes.append(out)
    for key, e in graph["edges"].items():
        out = {"id": key, **({"kind": e["kind"]} if e["kind"] else {}), **{s: {k: v for k, v in e[s].items() if v is not None} for s in SIDES}}
        if e["properties"]:
            out["properties"] = e["properties"]
        edges.append(out)
    return tidy({"nodes": nodes, "edges": edges})


def encode(graph, fields):
    """🕸️ Labelled DiGraph with one vertex per node and per edge, used for isomorphism."""
    out = nx.DiGraph()
    for key, n in graph["nodes"].items():
        out.add_node(("n", key), label=canon(["n", {k: n[k] for k in ("kind", "ports", "properties", *fields)}]))
    for key, e in graph["edges"].items():
        out.add_node(("e", key), label=canon(["e", e["kind"], e["source"]["port"], e["target"]["port"], e["properties"]]))
        out.add_edge(("n", e["source"]["node"]), ("e", key), role="source")
        out.add_edge(("e", key), ("n", e["target"]["node"]), role="target")
    return out


def isomorphic(left, right, fields=FIELDS):
    """🪞️ Graph isomorphism as decided by networkx, counting the given node fields."""
    return nx.is_isomorphic(encode(left, fields), encode(right, fields), node_match=lambda a, b: a["label"] == b["label"], edge_match=lambda a, b: a["role"] == b["role"])


def size(graph):
    """📏️ Node count plus edge count."""
    return len(graph["nodes"]) + len(graph["edges"])


def kind_fits(pattern, element):
    """🏷️ Absent pattern kind accepts any kind."""
    return "kind" not in pattern or pattern["kind"] == element["kind"]


def used_ports(graph):
    """📎️ (node id, port id) pairs that carry an edge."""
    return {(e[s]["node"], e[s]["port"]) for e in graph["edges"].values() for s in SIDES if e[s]["port"] is not None}


def port_fits(pattern, port, key, used):
    """🪝️ Port satisfies the kind, direction and freedom a pattern port asks for."""
    return all(pattern[k] == port[k] for k in ("kind", "direction") if k in pattern) and not (pattern.get("free") and key in used)


def node_fits(pattern, key, node, used):
    """🔵️ Node satisfies a pattern node, its `any` ports being bound separately."""
    return kind_fits(pattern, node) and all(p["id"] in node["ports"] and port_fits(p, node["ports"][p["id"]], (key, p["id"]), used) for p in pattern.get("ports", []) if not p.get("any"))


def resolve(match, var, name):
    """🏷️ Port id a port name of a variable stands for."""
    return match.get("ports", {}).get((var, name), name)


def named_edge(match, pattern):
    """🖇️ Pattern edge with its port names replaced by the bound port ids."""
    out = dict(pattern)
    for s in SIDES:
        if "port" in pattern[s]:
            out[s] = {**pattern[s], "port": resolve(match, pattern[s]["node"], pattern[s]["port"])}
    return out


def port_bindings(graph, pnodes, images, bound):
    """🃏️ Every way to fill the `any` ports of embedded pattern nodes."""
    used = used_ports(graph)
    slots = {}
    for var, constraints in pnodes.items():
        for c in constraints:
            for p in c.get("ports", []):
                if p.get("any"):
                    slots.setdefault((var, p["id"]), []).append(p)
    choices = []
    for slot, patterns in slots.items():
        ports = graph["nodes"][images[slot[0]]]["ports"]
        choices.append([key for key, port in ports.items() if bound.get(slot, key) == key and all(port_fits(p, port, (images[slot[0]], key), used) for p in patterns)])
    for combo in itertools.product(*choices):
        chosen = dict(zip(slots, combo))
        literal = {(var, p["id"]) for var, constraints in pnodes.items() for c in constraints for p in c.get("ports", []) if not p.get("any") and (var, p["id"]) not in slots}
        free = [(slot[0], key) for slot, key in chosen.items() if slot not in bound]
        inherited = {(slot[0], key) for slot, key in chosen.items() if slot in bound}
        if len(set(free)) == len(free) and not set(free) & (literal | inherited):
            yield chosen


def ends_fit(edge, wanted, flipped):
    """🧷️ Edge ends equal wanted (node, port) pairs, an absent port accepting any."""
    actual = (edge["target"], edge["source"]) if flipped else (edge["source"], edge["target"])
    return all(end["node"] == node and (port is None or end["port"] == port) for end, (node, port) in zip(actual, wanted))


def edge_fits(pattern, edge, images, flipped):
    """➖️ Edge satisfies a pattern edge in one orientation."""
    return kind_fits(pattern, edge) and ends_fit(edge, [(images[pattern[s]["node"]], pattern[s].get("port")) for s in SIDES], flipped)


def orientations(pattern):
    """🔁️ Directions a pattern edge may be matched in."""
    return (False,) if pattern.get("directed", True) else (False, True)


def monomorphisms(graph, pnodes, pedges, fixed, banned):
    """🧩️ Injective embeddings found by networkx subgraph monomorphism, one pattern per orientation choice."""
    used = used_ports(graph)
    host = nx.DiGraph()
    for key, n in graph["nodes"].items():
        host.add_node(("n", key), element=n)
    for key, e in graph["edges"].items():
        host.add_node(("e", key), element=e)
        host.add_edge(("n", e["source"]["node"]), ("e", key), role="source", port=e["source"]["port"])
        host.add_edge(("e", key), ("n", e["target"]["node"]), role="target", port=e["target"]["port"])

    def vertex(g, p):
        tag, var = p["key"]
        if g["key_tag"] != tag:
            return False
        if (tag, var) in fixed:
            if g["key_id"] != fixed[tag, var]:
                return False
        elif (tag, g["key_id"]) in banned:
            return False
        return all(node_fits(c, g["key_id"], g["element"], used) if tag == "n" else kind_fits(c, g["element"]) for c in p["constraints"])

    for tag, key in host.nodes:
        host.nodes[tag, key].update(key_tag=tag, key_id=key)
    for flips in itertools.product(*[orientations(e) for e in pedges]):
        query = nx.DiGraph()
        for var, constraints in pnodes.items():
            query.add_node(("n", var), key=("n", var), constraints=constraints)
        for pattern, flipped in zip(pedges, flips):
            var = pattern["var"]
            query.add_node(("e", var), key=("e", var), constraints=[pattern])
            first, second = (pattern["target"], pattern["source"]) if flipped else (pattern["source"], pattern["target"])
            query.add_edge(("n", first["node"]), ("e", var), role="source", port=first.get("port"))
            query.add_edge(("e", var), ("n", second["node"]), role="target", port=second.get("port"))
        matcher = DiGraphMatcher(host, query, node_match=vertex, edge_match=lambda g, p: g["role"] == p["role"] and (p["port"] is None or g["port"] == p["port"]))
        for mapping in matcher.subgraph_monomorphisms_iter():
            found = {"nodes": {}, "edges": {}}
            for (tag, key), (_, var) in mapping.items():
                found["nodes" if tag == "n" else "edges"][var] = key
            yield found


def homomorphisms(graph, pnodes, pedges, fixed):
    """🧮️ Unrestricted embeddings by exhaustive assignment."""
    used = used_ports(graph)
    choices = [[key for key, n in graph["nodes"].items() if (("n", var) not in fixed or fixed["n", var] == key) and all(node_fits(c, key, n, used) for c in constraints)] for var, constraints in pnodes.items()]
    for combo in itertools.product(*choices):
        images = dict(zip(pnodes, combo))
        candidates = [[key for key, e in graph["edges"].items() if (("e", p["var"]) not in fixed or fixed["e", p["var"]] == key) and any(edge_fits(p, e, images, f) for f in orientations(p))] for p in pedges]
        for chosen in itertools.product(*candidates):
            yield {"nodes": images, "edges": {p["var"]: key for p, key in zip(pedges, chosen)}}


def embeddings(graph, pnodes, pedges, injective, fixed={}, banned=frozenset(), bound={}):
    """🔎️ Embeddings of a pattern with their port bindings, injective or not."""
    any_names = {(var, p["id"]) for var, constraints in pnodes.items() for c in constraints for p in c.get("ports", []) if p.get("any")}
    loose = [{**e, **{s: {"node": e[s]["node"]} for s in SIDES if (e[s]["node"], e[s].get("port")) in any_names}} for e in pedges]
    for found in monomorphisms(graph, pnodes, loose, fixed, banned) if injective else homomorphisms(graph, pnodes, loose, fixed):
        for ports in port_bindings(graph, pnodes, found["nodes"], bound):
            full = {**found, "ports": ports}
            if all(any(edge_fits(named_edge(full, p), graph["edges"][found["edges"][p["var"]]], found["nodes"], f) for f in orientations(p)) for p in pedges):
                yield full


def side(rule, name, part):
    """📑️ Declarations of one rule side."""
    return rule.get(name, {}).get(part, [])


def declared(rule, name, part):
    """🗂️ Declarations of one rule side keyed by variable."""
    return {d["var"]: d for d in side(rule, name, part)}


def extends(graph, rule, forbidden, match, bindings, injective):
    """🚫️ Whether a forbidden entry has an extension of a match whose condition is true."""
    pattern = forbidden.get("pattern", {})
    left_nodes, left_edges = declared(rule, "left", "nodes"), declared(rule, "left", "edges")
    pnodes, pedges = {}, pattern.get("edges", [])
    for d in pattern.get("nodes", []):
        pnodes.setdefault(d["var"], []).append(d)
    for e in pedges:
        for s in SIDES:
            pnodes.setdefault(e[s]["node"], [])
    for var, constraints in pnodes.items():
        for wanted in left_nodes.get(var, {}).get("ports", []):
            if wanted.get("any"):
                own = [(c, i) for c in constraints for i, p in enumerate(c.get("ports", [])) if p["id"] == wanted["id"]]
                if own:
                    constraints[:] = [{**c, "ports": [{**p, "any": True} if p["id"] == wanted["id"] else p for p in c.get("ports", [])]} for c in constraints]
                else:
                    constraints.append({"var": var, "ports": [{k: v for k, v in wanted.items() if k != "free"}]})
    fixed = {("n", v): match["nodes"][v] for v in pnodes if v in left_nodes}
    fixed.update({("e", e["var"]): match["edges"][e["var"]] for e in pedges if e["var"] in left_edges})
    banned = {(tag, key) for tag, part in (("n", "nodes"), ("e", "edges")) for key in match[part].values()}
    for found in embeddings(graph, pnodes, pedges, injective, fixed, banned, match.get("ports", {})):
        if "condition" not in forbidden:
            return True
        merged = {part: {**match.get(part, {}), **found[part]} for part in ("nodes", "edges", "ports")}
        if evaluate(forbidden["condition"], graph, merged, bindings) is True:
            return True
    return False


def finite_or_null(compute):
    """🧯️ Result of an arithmetic thunk, null when it has no finite value."""
    try:
        result = float(compute())
    except (ZeroDivisionError, ValueError, OverflowError):
        return None
    return result if math.isfinite(result) else None


def nearest(x):
    """🟡️ Rounds to the nearest integer with halves away from zero."""
    whole = math.trunc(x)
    return whole + int(math.copysign(1, x)) if abs(x - whole) >= 0.5 else whole


UNARY = {"abs": abs, "floor": math.floor, "ceil": math.ceil, "round": nearest, "sin": math.sin, "cos": math.cos}


def call(function, values):
    """📞️ Built-in function, null for anything it does not take."""
    if function == "coalesce":
        return next((v for v in values if v is not None), None)
    if function in ("min", "max"):
        return (min if function == "min" else max)(values) if values and all(map(number, values)) else None
    if function in UNARY:
        return finite_or_null(lambda: UNARY[function](values[0])) if len(values) == 1 and number(values[0]) else None
    if function == "length":
        return len(values[0]) if len(values) == 1 and isinstance(values[0], (str, list)) else None
    if len(values) != 2:
        return None
    whole, part = values
    if isinstance(whole, str) and isinstance(part, str):
        return {"contains": part in whole, "startsWith": whole.startswith(part), "endsWith": whole.endswith(part)}[function]
    if function == "contains" and isinstance(whole, list):
        return canon(part) in map(canon, whole)
    return None


def evaluate(expression, graph, match, bindings):
    """🧠️ Total value of an expression over matched elements."""
    (form, body), = expression.items()

    def inner(e):
        return evaluate(e, graph, match, bindings)

    if form == "literal":
        return body
    if form == "parameter":
        return bindings[body]
    if form in ("property", "port", "degree"):
        var = body["var"]
        part = "nodes" if var in match["nodes"] else "edges"
        key = match[part].get(var)
        element = graph[part].get(key)
        if element is None:
            return None
        if form == "degree":
            return sum(any(e[s]["node"] == key for s in SIDES) for e in graph["edges"].values()) if part == "nodes" else None
        name = body["property"]
        if form == "port":
            chosen = resolve(match, var, body["port"])
            port = element["ports"].get(chosen) if part == "nodes" else None
            if port is None:
                return None
            if name == "id":
                return chosen
            return port[name] if name in ("kind", "direction") else port["properties"].get(name)
        if name == "id":
            return key
        if name == "kind" or (part == "nodes" and name in FIELDS):
            return element[name]
        return element["properties"].get(name)
    if form == "unary":
        value = inner(body["operand"])
        if body["operator"] == "not":
            return value is not True
        return -value if number(value) else None
    if form == "in":
        value, options = canon(inner(body["value"])), [canon(inner(o)) for o in body["options"]]
        return value in options
    if form == "call":
        return call(body["function"], [inner(a) for a in body["arguments"]])
    operator, a, b = body["operator"], inner(body["left"]), inner(body["right"])
    if operator in ("and", "or"):
        return (a is True and b is True) if operator == "and" else (a is True or b is True)
    if operator in ("equal", "notEqual"):
        return (canon(a) == canon(b)) == (operator == "equal")
    numbers = number(a) and number(b)
    strings = isinstance(a, str) and isinstance(b, str)
    if operator in ORDER:
        return ORDER[operator](a, b) if numbers or strings else False
    if operator == "add" and strings:
        return a + b
    return finite_or_null(lambda: ARITHMETIC[operator](a, b)) if numbers else None


def removed_ports(rule, match):
    """✂️ (node id, port id) pairs that applying a match takes away."""
    right = declared(rule, "right", "nodes")
    out = set()
    for d in side(rule, "left", "nodes"):
        if d["var"] in right:
            var = d["var"]
            kept = [resolve(match, var, p["id"]) for p in right[var].get("ports", [])]
            out.update((match["nodes"][var], resolve(match, var, p["id"])) for p in d.get("ports", []) if resolve(match, var, p["id"]) not in kept)
    return out


def applicable(graph, rule, match, bindings, injective):
    """✅️ The four applicability conditions."""
    if any(extends(graph, rule, f, match, bindings, injective) for f in rule.get("forbidden", [])):
        return False
    deleted = {}
    for part in ("nodes", "edges"):
        right = declared(rule, "right", part)
        kept = {key for var, key in match[part].items() if var in right}
        deleted[part] = {key for var, key in match[part].items() if var not in right}
        if kept & deleted[part]:
            return False
    if "condition" in rule and evaluate(rule["condition"], graph, match, bindings) is not True:
        return False
    if rule.get("strategy", {}).get("dangling", "delete") == "refuse":
        removed = removed_ports(rule, match)
        for key, e in graph["edges"].items():
            if key not in match["edges"].values() and any(e[s]["node"] in deleted["nodes"] or (e[s]["node"], e[s]["port"]) in removed for s in SIDES):
                return False
    return True


def admissible(graph, rule, match, bindings, domain):
    """🛂️ Whether every edge applying the match creates or re-routes is admitted, judged on the result of applying it."""
    links, exclusive = (domain or {}).get("links"), (domain or {}).get("exclusivePorts", False)
    if links is None and not exclusive:
        return True
    following, _ = apply(graph, graph, rule, match, values_of(graph, rule, match, bindings), 0, set(), domain)
    for key, edge in following["edges"].items():
        old = graph["edges"].get(key)
        if old and all(old[s] == edge[s] for s in SIDES):
            continue
        ends = [(edge[s]["node"], edge[s]["port"]) for s in SIDES]
        if links is not None and all(port is not None for _, port in ends):
            source, target = (following["nodes"][node]["ports"][port]["kind"] for node, port in ends)
            if {"source": source, "target": target} not in links:
                return False
        if exclusive:
            others = {(e[s]["node"], e[s]["port"]) for k, e in following["edges"].items() if k != key for s in SIDES}
            if any(port is not None and (node, port) in others for node, port in ends):
                return False
    return True


def match_set(graph, rule, bindings, domain=None):
    """🗃️ Every applicable and admissible match in canonical order."""
    injective = rule.get("strategy", {}).get("injective", True)
    nodes, edges = side(rule, "left", "nodes"), side(rule, "left", "edges")

    slots = [(d["var"], p["id"]) for d in nodes for p in d.get("ports", []) if p.get("any")]

    def order(match):
        return [match["nodes"][d["var"]] for d in nodes] + [match["edges"][d["var"]] for d in edges] + [match["ports"][slot] for slot in slots]

    found = {tuple(order(m)): m for m in embeddings(graph, {d["var"]: [d] for d in nodes}, edges, injective)}
    ordered = [{"nodes": {d["var"]: m["nodes"][d["var"]] for d in nodes}, "edges": {d["var"]: m["edges"][d["var"]] for d in edges}, "ports": m["ports"]} for _, m in sorted(found.items())]
    return [m for m in ordered if applicable(graph, rule, m, bindings, injective) and admissible(graph, rule, m, bindings, domain)]


def publish(match):
    """📤️ Match in its wire shape."""
    ports = [{"var": var, "port": port, "id": key} for (var, port), key in sorted(match["ports"].items())]
    return {"nodes": match["nodes"], "edges": match["edges"], **({"ports": ports} if ports else {})}


def consume(match):
    """📥️ Wire match with port bindings keyed by variable and name."""
    return {"nodes": match["nodes"], "edges": match["edges"], "ports": {(p["var"], p["port"]): p["id"] for p in match.get("ports", [])}}


BUILT_IN = {"port": ("id", "kind", "direction"), "nodes": ("id", "kind", *FIELDS), "edges": ("id", "kind")}


def unknown_properties(graph, rule, domain):
    """❔️ Variables an expression reads a property of that no element of their kind, or its template, has."""
    plain = [(e, {}) for e in [rule.get("condition"), *[a["value"] for a in rule.get("assignments", [])]] if e]
    grouped = [(f["condition"], f.get("pattern", {})) for f in rule.get("forbidden", []) if "condition" in f]
    out = set()
    for expression, own in plain + grouped:
        for form, body in walk(expression):
            if form not in ("property", "port"):
                continue
            var, name = body["var"], body["property"]
            found = next(((part, d.get("kind")) for part in ("nodes", "edges") for d in [*side(rule, "left", part), *own.get(part, [])] if d["var"] == var), None)
            if found is None:
                continue
            part, kind = found
            if name in BUILT_IN["port" if form == "port" else part]:
                continue
            elements = [x for x in graph[part].values() if kind is None or x["kind"] == kind]
            if part == "nodes":
                elements += [{"properties": t.get("properties", {}), "ports": {p["id"]: port_of(p) for p in t.get("ports", [])}} for k, t in (domain or {}).get("nodes", {}).items() if kind is None or k == kind]
            if form == "port":
                elements = [p for x in elements for p in x.get("ports", {}).values()]
            if not any(name in x["properties"] for x in elements):
                out.add(var)
    return sorted(out)


def holds(element, name, value, is_node):
    """⚖️ Whether an assignment is already true of an element."""
    if is_node and name in FIELDS:
        return canon(element[name]) == canon(value)
    if value is None:
        return name not in element["properties"]
    return name in element["properties"] and canon(element["properties"][name]) == canon(value)


def values_of(graph, rule, match, bindings):
    """🗒️ Assignment values read before the step, without invalid node field writes."""
    out = []
    for a in rule.get("assignments", []):
        value = evaluate(a["value"], graph, match, bindings)
        name = a["property"]
        if a["var"] in declared(rule, "right", "nodes") and name in FIELDS and not (isinstance(value, str) if name == "name" else number(value)):
            continue
        out.append((a["var"], name, value))
    return out


def fresh(var, counter, taken):
    """🆕️ Next unused id and the advanced counter."""
    while True:
        counter += 1
        if f"{var}-{counter}" not in taken:
            return f"{var}-{counter}", counter


def ensured_groups(rule):
    """👥️ Ensured node and edge variables grouped, in handling order."""
    left = {*declared(rule, "left", "nodes")}, {*declared(rule, "left", "edges")}
    nodes = [d["var"] for d in side(rule, "right", "nodes") if d["var"] not in left[0] and d.get("ensure")]
    edges = [d for d in side(rule, "right", "edges") if d["var"] not in left[1] and d.get("ensure")]
    joined = nx.Graph()
    joined.add_nodes_from(nodes)
    joined.add_edges_from((e["source"]["node"], e["target"]["node"]) for e in edges if e["source"]["node"] in nodes and e["target"]["node"] in nodes)
    groups, lone, seen = [], [], set()
    for var in nodes:
        if var not in seen:
            members = nx.node_connected_component(joined, var)
            seen |= members
            groups.append(([n for n in nodes if n in members], [e for e in edges if any(e[s]["node"] in members for s in SIDES)]))
    lone = [([], [e]) for e in edges if not any(e[s]["node"] in nodes for s in SIDES)]
    return groups + lone


def reuse(work, rule, match, values, injective, notes):
    """♻️ Binds every ensured group that exists as a whole."""
    images = match["nodes"]
    right_nodes = {v: {**d, "ports": [{k: x for k, x in p.items() if k not in ("any", "free")} for p in d.get("ports", [])]} for v, d in declared(rule, "right", "nodes").items()}
    bound = {v: images[v] for v in right_nodes if v in images}
    reused_nodes, reused_edges = {}, {}
    for var, count in Counter((w, p) for w, p, _ in values).items():
        if count > 1 and any(var[0] in g[0] or var[0] in [e["var"] for e in g[1]] for g in ensured_groups(rule)):
            notes.add("ensure-repeated-assignment")

    def agreeing(part, pattern, fits):
        own = [(p, v) for w, p, v in values if w == pattern["var"]]
        taken = set(match[part].values()) | set((reused_nodes if part == "nodes" else reused_edges).values()) if injective else set()
        return sorted(key for key, element in work[part].items() if key not in taken and fits(element) and all(holds(element, p, v, part == "nodes") for p, v in own))

    def joins(pattern, ends):
        wanted = [(ends[pattern[s]["node"]], resolve(match, pattern[s]["node"], pattern[s].get("port"))) for s in SIDES]
        return lambda e: kind_fits(pattern, e) and (ends_fit(e, wanted, False) or (not pattern.get("directed", True) and ends_fit(e, wanted, True)))

    def distinct(keys):
        return not injective or len(set(keys)) == len(keys)

    for nodes, edges in ensured_groups(rule):
        if any(e[s]["node"] not in bound and e[s]["node"] not in nodes for e in edges for s in SIDES):
            continue
        choices = [agreeing("nodes", right_nodes[v], lambda n, v=v: kind_fits(right_nodes[v], n) and all(p["id"] in n["ports"] and port_fits(p, n["ports"][p["id"]], None, ()) for p in right_nodes[v]["ports"])) for v in nodes]
        for picked in itertools.product(*choices):
            if not distinct(picked):
                continue
            ends = {**bound, **dict(zip(nodes, picked))}
            options = [agreeing("edges", e, joins(e, ends)) for e in edges]
            chosen = next((c for c in itertools.product(*options) if distinct(c)), None)
            if chosen is not None:
                bound = ends
                reused_nodes.update(zip(nodes, picked))
                reused_edges.update(zip((e["var"] for e in edges), chosen))
                break
    return bound, reused_nodes, reused_edges


def free_height(node, others):
    size = lambda n: (n.get("width") or 96, n.get("height") or 48)
    (width, height), y = size(node), node["y"]
    column = [(o["y"] - size(o)[1] / 2, o["y"] + size(o)[1] / 2) for o in others if abs(o["x"] - node["x"]) < (width + size(o)[0]) / 2]
    for top, bottom in sorted(column):
        if top < y + height / 2 and bottom > y - height / 2:
            y = bottom + 40 + height / 2
    return y


def apply(graph, work, rule, match, values, counter, notes, domain=None, reused=None):
    """⚙️ Applies one match to the step's graph so far, reading from the graph before the step."""
    injective = rule.get("strategy", {}).get("injective", True)
    left_nodes, left_edges = declared(rule, "left", "nodes"), declared(rule, "left", "edges")
    right_nodes, right_edges = declared(rule, "right", "nodes"), declared(rule, "right", "edges")
    work = copy.deepcopy(work)
    images = match["nodes"]
    kept_vars = [v for v in right_nodes if v in left_nodes]
    for var in kept_vars:
        same = [w for w in kept_vars if images[w] == images[var]]
        if len(same) > 1 and any("kind" in right_nodes[w] or left_nodes[w].get("ports") or right_nodes[w].get("ports") for w in same):
            notes.add("coinciding-preserved-nodes")
    deleted_nodes = {key for var, key in images.items() if var not in right_nodes}
    removed = removed_ports(rule, match)
    matched = set(match["edges"].values())
    preserved = {key for var, key in match["edges"].items() if var in right_edges}
    for key, e in list(work["edges"].items()):
        touches = any(e[s]["node"] in deleted_nodes for s in SIDES)
        on_removed = any((e[s]["node"], e[s]["port"]) in removed for s in SIDES)
        if key not in preserved and (key in matched or touches or on_removed):
            del work["edges"][key]
    for key in deleted_nodes:
        work["nodes"].pop(key, None)
    for var in kept_vars:
        node, pattern = work["nodes"][images[var]], right_nodes[var]
        node["kind"] = pattern.get("kind", node["kind"])
        wanted = [resolve(match, var, p["id"]) for p in pattern.get("ports", [])]
        for p in left_nodes[var].get("ports", []):
            if resolve(match, var, p["id"]) not in wanted:
                node["ports"].pop(resolve(match, var, p["id"]), None)
        for key, p in zip(wanted, pattern.get("ports", [])):
            if key in node["ports"]:
                node["ports"][key].update({k: p[k] for k in ("kind", "direction") if k in p})
            else:
                node["ports"][key] = port_of(p)
    bound, reused_nodes, reused_edges = reuse(work, rule, match, values, injective, notes)
    if reused is not None:
        reused.update({("n", k) for k in reused_nodes.values()} | {("e", k) for k in reused_edges.values()})
    dropped = [v for v in left_nodes if v not in right_nodes]
    mean = {k: (sum(graph["nodes"][images[v]][k] for v in left_nodes) / len(left_nodes) if left_nodes else 0) for k in ("x", "y")}
    bound_edges, made = {}, []
    created = [d for d in side(rule, "right", "nodes") if d["var"] not in left_nodes]
    for i, pattern in enumerate(created):
        var = pattern["var"]
        if var in reused_nodes:
            continue
        key, counter = fresh(var, counter, work["nodes"])
        if i < len(dropped):
            geometry = {k: graph["nodes"][images[dropped[i]]][k] for k in GEOMETRY}
        else:
            geometry = {"x": mean["x"] + 80 * (i - len(dropped) + 1), "y": mean["y"] + 80, "width": 0, "height": 0}
        offset = pattern.get("offset")
        if offset and offset["from"] in left_nodes:
            anchor = graph["nodes"][images[offset["from"]]]
            geometry = {**geometry, "x": anchor["x"] + offset["x"], "y": anchor["y"] + offset["y"]}
        template = (domain or {}).get("nodes", {}).get(pattern.get("kind", ""))
        ports = {p["id"]: port_of(p) for p in (template or {}).get("ports", [])}
        for p in pattern.get("ports", []):
            if p["id"] in ports:
                ports[p["id"]].update({k: p[k] for k in ("kind", "direction") if k in p})
            else:
                ports[p["id"]] = port_of(p)
        if template is not None:
            geometry.update(width=template.get("width", 0), height=template.get("height", 0))
        if offset and offset["from"] in left_nodes:
            geometry["y"] = free_height(geometry, work["nodes"].values())
        work["nodes"][key] = {"kind": pattern.get("kind", ""), "name": "", **geometry, "ports": ports, "properties": copy.deepcopy((template or {}).get("properties", {}))}
        bound[var] = key
        made.append(var)
    rerouted = Counter()
    for pattern in side(rule, "right", "edges"):
        var = pattern["var"]
        if var in reused_edges:
            continue
        old, matched_edge, flipped = left_edges.get(var), None, False
        if old:
            matched_edge = graph["edges"][match["edges"][var]]
            flipped = not edge_fits(named_edge(match, old), matched_edge, images, False)
        ends = []
        for index, s in enumerate(SIDES):
            node_var = pattern[s]["node"]
            port = resolve(match, node_var, pattern[s].get("port"))
            if port is None and old:
                for t in (index, 1 - index):
                    if old[SIDES[t]]["node"] == node_var:
                        end = matched_edge[SIDES[1 - t if flipped else t]]
                        port = None if (end["node"], end["port"]) in removed else end["port"]
                        break
            ends.append({"node": bound[node_var], "port": port})
        if old:
            edge = work["edges"][match["edges"][var]]
            same = ends == [matched_edge["source"], matched_edge["target"]] or (not pattern.get("directed", True) and ends == [matched_edge["target"], matched_edge["source"]])
            kind = pattern.get("kind", matched_edge["kind"])
            if not same or kind != matched_edge["kind"]:
                rerouted[match["edges"][var]] += 1
                edge["kind"] = kind
                if not same:
                    edge["source"], edge["target"] = ends
            continue
        key, counter = fresh(var, counter, work["edges"])
        work["edges"][key] = {"kind": pattern.get("kind", ""), "source": ends[0], "target": ends[1], "properties": {}}
        bound_edges[var] = key
        made.append(var)
    if any(n and list(match["edges"].values()).count(k) > 1 for k, n in rerouted.items()):
        notes.add("coinciding-preserved-edges")
    for var, name, value in values:
        if var in right_nodes and (var in left_nodes or var in made):
            element = work["nodes"][bound[var]]
            target = element if name in FIELDS else element["properties"]
        elif var in right_edges and (var in left_edges or var in made):
            target = work["edges"][match["edges"][var] if var in left_edges else bound_edges[var]]["properties"]
        else:
            continue
        if value is None:
            target.pop(name, None)
        else:
            target[name] = value
    return work, counter


def declared_ports(rule, match):
    """🔌️ Ports the left side of a match names, and those it needs free."""
    named = [((match["nodes"][d["var"]], resolve(match, d["var"], p["id"])), p.get("free", False)) for d in side(rule, "left", "nodes") for p in d.get("ports", [])]
    return {port for port, _ in named}, {port for port, free in named if free}


def differences(before, after):
    """🧾️ Elements changed or removed, elements added, and ports an added or changed edge attaches to."""
    written, created, attached = set(), set(), set()
    for tag, part in (("n", "nodes"), ("e", "edges")):
        written |= {(tag, k) for k, x in before[part].items() if k not in after[part] or canon(after[part][k]) != canon(x)}
        created |= {(tag, k) for k in after[part] if k not in before[part]}
    for key, e in after["edges"].items():
        old = before["edges"].get(key)
        if old is None or any(old[k] != e[k] for k in ("kind", *SIDES)):
            attached |= {(e[s]["node"], e[s]["port"]) for s in SIDES if e[s]["port"] is not None}
    return written, created, attached


def step(graph, rule, candidates, bindings, counter, every, notes, domain):
    """👣️ One step: the first changing match, or every changing one that conflicts with no kept one; returns graph, counter and kept count."""
    evaluated = [values_of(graph, rule, m, bindings) for m in candidates]
    exclusive = (domain or {}).get("exclusivePorts", False)
    work, kept = graph, 0
    used, changed, claimed, needed_free, attached = set(), set(), set(), set(), set()
    for match, values in zip(candidates, evaluated):
        images = {("n", k) for k in match["nodes"].values()} | {("e", k) for k in match["edges"].values()}
        ports, free = declared_ports(rule, match)
        if every and (images & changed or (exclusive and ports & claimed) or free & attached):
            continue
        reused = set()
        following, advanced = apply(graph, work, rule, match, values, counter, notes, domain, reused)
        if canon(following) == canon(work):
            notes.add("skipped")
            continue
        written, created, attaches = differences(work, following)
        if every and (written & (used | changed) or attaches & needed_free or (exclusive and attaches & claimed)):
            continue
        work, counter, kept = following, advanced, kept + 1
        used |= images | reused
        changed |= written | created
        claimed |= ports | attaches
        needed_free |= free
        attached |= attaches
        if not every:
            break
    return work, counter, kept


def counted_fields(rule):
    """🧭️ Node fields the rule reads or assigns by name."""
    expressions = [rule.get("condition"), *[f.get("condition") for f in rule.get("forbidden", [])], *[a["value"] for a in rule.get("assignments", [])]]
    named = {body["property"] for e in expressions if e for form, body in walk(e) if form == "property"}
    named |= {a["property"] for a in rule.get("assignments", [])}
    return [f for f in FIELDS if f in named]


def execute(vector, notes=None):
    """🏃️ Match set, outcome, step count and final graph of a vector."""
    notes = set() if notes is None else notes
    rule, bindings = vector["rule"], vector.get("bindings", {})
    strategy = rule.get("strategy", {})
    mode, times = strategy.get("mode", "once"), strategy.get("times")
    limits = {"steps": 1000, "elements": 16384, "matches": 4096, **strategy.get("limits", {})}
    fields = counted_fields(rule)
    domain = vector.get("domain")
    graph = load(vector["graph"])
    matches = match_set(graph, rule, bindings, domain)
    warnings = [{"code": "unknown-property", "element": var, "severity": "warning"} for var in unknown_properties(graph, rule, domain)]
    steps, counter, history, current = 0, 0, [graph], matches
    selected = consume(vector["selected"]) if mode == "once" and "selected" in vector else None

    def end(kind, **extra):
        return {"matches": list(map(publish, matches)), "outcome": {"kind": kind, **extra}, "steps": steps, "graph": graph, **({"warnings": warnings} if warnings else {})}

    while True:
        if selected is not None and selected not in current:
            return end("refused", code="selected-match-invalid")
        if mode == "exhaustive" and times is not None and steps >= times:
            return end("completed")
        if mode == "all" and len(current) > limits["matches"]:
            return end("match-limit")
        following, advanced, kept = step(graph, rule, current if selected is None else [selected], bindings, counter, mode == "all", notes, domain)
        if not kept:
            return end("converged")
        if mode == "exhaustive" and steps >= limits["steps"]:
            return end("step-limit")
        if size(following) > limits["elements"] and size(following) > size(graph):
            return end("size-limit")
        graph, counter, steps = following, advanced, steps + 1
        if mode != "exhaustive":
            return end("converged")
        if times is not None and steps >= times:
            return end("completed")
        for j in range(len(history) - 1, -1, -1):
            if isomorphic(graph, history[j], fields):
                return end("cycle", start=j, period=steps - j)
        history.append(graph)
        current = match_set(graph, rule, bindings, domain)


def walk(expression):
    """🌳️ Every sub-expression as (form, body)."""
    for form, body in expression.items():
        yield form, body
        for child in children(form, body):
            yield from walk(child)


def children(form, body):
    """🌿️ Direct sub-expressions."""
    if form == "unary":
        return [body["operand"]]
    if form == "binary":
        return [body["left"], body["right"]]
    if form == "in":
        return [body["value"], *body["options"]]
    return body["arguments"] if form == "call" else []


def depth(expression):
    """🪜️ Height of an expression tree, without recursion."""
    deepest, pending = 0, [(expression, 1)]
    while pending:
        node, level = pending.pop()
        deepest = max(deepest, level)
        (form, body), = node.items()
        pending.extend((child, level + 1) for child in children(form, body))
    return deepest


def diagnose(vector):
    """🩺️ Diagnostics of a vector as a set of (code, element, severity)."""
    rule, bindings = vector["rule"], vector.get("bindings", {})
    out = set()

    def error(code, element):
        out.add((code, element, "error"))

    def finite(value):
        if isinstance(value, float) and not math.isfinite(value):
            return False
        return all(map(finite, value.values() if isinstance(value, dict) else value)) if isinstance(value, (dict, list)) else True

    graph = vector["graph"]
    for part in ("nodes", "edges"):
        for key, count in Counter(x["id"] for x in graph.get(part, [])).items():
            if count > 1:
                error("duplicate-id", key)
    ids = {n["id"]: [p["id"] for p in n.get("ports", [])] for n in graph.get("nodes", [])}
    for node, ports in ids.items():
        if len(ports) != len(set(ports)):
            error("duplicate-id", node)
    for e in graph.get("edges", []):
        for s in SIDES:
            if e[s]["node"] not in ids:
                error("unknown-node", e["id"])
            elif "port" in e[s] and e[s]["port"] not in ids[e[s]["node"]]:
                error("unknown-port", e["id"])
    if not finite(graph):
        error("non-finite-number", None)

    left_ports = {d["var"]: [p["id"] for p in d.get("ports", [])] for d in side(rule, "left", "nodes")}
    forbidden = rule.get("forbidden", [])
    patterns = [(rule.get("left", {}), {}), (rule.get("right", {}), {})] + [(f.get("pattern", {}), left_ports) for f in forbidden]
    for pattern, inherited in patterns:
        names = [d["var"] for part in ("nodes", "edges") for d in pattern.get(part, [])]
        for var, count in Counter(names).items():
            if count > 1:
                error("duplicate-variable", var)
        ports = {k: list(v) for k, v in inherited.items()}
        for d in pattern.get("nodes", []):
            own = [p["id"] for p in d.get("ports", [])]
            if len(own) != len(set(own)):
                error("duplicate-port", d["var"])
            ports.setdefault(d["var"], []).extend(own)
        for e in pattern.get("edges", []):
            for s in SIDES:
                if e[s]["node"] not in ports:
                    error("unknown-node", e["var"])
                elif "port" in e[s] and e[s]["port"] not in ports[e[s]["node"]]:
                    error("unknown-port", e["var"])
    lefts = {part: declared(rule, "left", part) for part in ("nodes", "edges")}
    rights = {part: declared(rule, "right", part) for part in ("nodes", "edges")}
    for var in [*lefts["nodes"], *lefts["edges"]]:
        if (var in lefts["nodes"] and var in rights["edges"]) or (var in lefts["edges"] and var in rights["nodes"]):
            error("duplicate-variable", var)
    matched = {*lefts["nodes"], *lefts["edges"]}
    known = matched | {*rights["nodes"], *rights["edges"]}
    expressions = [(e, matched) for e in ([rule["condition"]] if "condition" in rule else []) + [a["value"] for a in rule.get("assignments", [])]]
    expressions += [(f["condition"], matched | {d["var"] for part in ("nodes", "edges") for d in f.get("pattern", {}).get(part, [])}) for f in forbidden if "condition" in f]
    for expression, readable in expressions:
        if depth(expression) > 512:
            error("invalid-expression", None)
            continue
        for form, body in walk(expression):
            if form in ("property", "port", "degree") and body["var"] not in readable:
                error("unbound-variable", body["var"])
            if form == "parameter" and body not in bindings:
                error("unbound-parameter", body)
            if form == "literal" and not finite(body):
                error("non-finite-number", None)
    for a in rule.get("assignments", []):
        if a["var"] not in known:
            error("unbound-variable", a["var"])
        elif a["var"] not in rights["nodes"] and a["var"] not in rights["edges"]:
            error("assignment-to-deleted", a["var"])
        if a["property"] in ("id", "kind"):
            error("read-only-property", a["var"])
    for part in ("nodes", "edges"):
        for var, d in rights[part].items():
            if var not in lefts[part]:
                if "kind" not in d:
                    out.add(("kind-missing", var, "warning"))
                if part == "nodes" and d.get("ensure") and "kind" not in d and not d.get("ports") and not any(a["var"] == var for a in rule.get("assignments", [])):
                    out.add(("unconstrained-ensure", var, "warning"))
    return out


def compare(vector):
    """🔬️ Mismatch descriptions of one vector and whether its graph equals the expectation including ids."""
    expected, found = vector["expected"], diagnose(vector)
    if "diagnostics" in expected:
        wanted = Counter((d["code"], d.get("element"), d["severity"]) for d in expected["diagnostics"])
        return ([] if wanted == Counter(found) else [f"diagnostics: expected {sorted(wanted.elements(), key=str)}, computed {sorted(found, key=str)}"]), None
    errors = [d for d in found if d[2] == "error"]
    if errors:
        return [f"unexpected error diagnostics {errors}"], None
    result = execute(vector)
    problems = [f"{k}: expected {expected[k]}, computed {result[k]}" for k in ("matches", "outcome", "steps") if expected[k] != result[k]]
    if expected.get("warnings", []) != result.get("warnings", []):
        problems.append(f"warnings: expected {expected.get('warnings', [])}, computed {result.get('warnings', [])}")
    if "miss" in expected:
        graph, rule, bindings = load(vector["graph"]), vector["rule"], vector.get("bindings", {})
        dropped = not result["matches"] and bool(match_set(graph, rule, bindings))
        if dropped != (expected["miss"] == "inadmissible"):
            problems.append(f"miss: expected {expected['miss']}, inadmissible is {dropped}")
    target = load(expected["graph"])
    if not isomorphic(target, result["graph"]):
        problems.append(f"graph: expected {json.dumps(expected['graph'], ensure_ascii=False)}, computed {json.dumps(dump(result['graph']), ensure_ascii=False)}")
    return problems, canon(target) == canon(result["graph"])


def validator():
    """📐️ Schema validator for vector files."""
    return jsonschema.Draft202012Validator(json.loads(SCHEMA.read_text(encoding="utf-8")))


def differs(case):
    """🧪️ Fields of a conformance case that the oracle computes differently."""
    expect = case["expect"]
    if case.get("cancelBeforeAdvance") or any(d["severity"] == "error" for d in expect.get("diagnostics", [])):
        return []
    result, finish = execute(case), expect.get("result")
    limit = case["rule"].get("strategy", {}).get("limits", {}).get("matches", 4096)
    found = [] if expect.get("matches", []) == result["matches"][:limit] else ["matches"]
    if finish:
        found += [k for k in ("outcome", "steps") if finish[k] != result[k]]
        warned = [d for d in finish["warnings"] if d["code"] == "unknown-property"]
        found += [] if sorted(map(canon, warned)) == sorted(map(canon, result.get("warnings", []))) else ["warnings"]
        found += [] if canon(load(finish["graph"])) == canon(result["graph"]) else ["graph"]
    return found


def check():
    """🧾️ Validates and recomputes every vector file."""
    schema, failed = validator(), False
    for path in sorted(set(VECTORS.glob("*.json")) - {VECTORS / "conformance.json"}):
        document = json.loads(path.read_text(encoding="utf-8"))
        invalid = [f"  schema {list(e.absolute_path)}: {e.message[:300]}" for e in schema.iter_errors(document)]
        details, mismatched, exact, graphs = list(invalid), 0, 0, 0
        for vector in [] if invalid else document["vectors"]:
            problems, same = compare(vector)
            mismatched += bool(problems)
            graphs += same is not None
            exact += bool(same)
            details.extend(f"  {vector['name']}: {p}" for p in problems)
            if same is False and not problems:
                details.append(f"  note {vector['name']}: isomorphic but not equal including ids")
        failed |= bool(invalid) or mismatched > 0
        print(f"{path.name}: schema {'INVALID' if invalid else 'ok'}, {len(document['vectors'])} vectors, {mismatched} mismatched, {exact}/{graphs} graphs equal including ids")
        print("\n".join(details), end="\n" if details else "")
    cases = json.loads((VECTORS / "conformance.json").read_text(encoding="utf-8"))["cases"]
    wrong = [f"  {case['name']}: {', '.join(found)}" for case in cases if (found := differs(case))]
    print(f"conformance.json: {len(cases)} cases, {len(wrong)} mismatched")
    print("\n".join(wrong), end="\n" if wrong else "")
    failed |= bool(wrong)
    sys.exit(1 if failed else 0)


def lit(value):
    """🧱️ Literal expression."""
    return {"literal": value}


def prop(var, name):
    """🪪️ Property expression."""
    return {"property": {"var": var, "property": name}}


def binary(operator, left, right):
    """🔗️ Binary expression."""
    return {"binary": {"operator": operator, "left": left, "right": right}}


def negation(operand):
    """🙅️ Boolean negation expression."""
    return {"unary": {"operator": "not", "operand": operand}}


def degree(var):
    """📶️ Degree expression."""
    return {"degree": {"var": var}}


def apply_function(function, *arguments):
    """🧰️ Call expression."""
    return {"call": {"function": function, "arguments": list(arguments)}}


def membership(value, *options):
    """🗳️ Membership expression."""
    return {"in": {"value": value, "options": list(options)}}


class Generator:
    """🎲️ Seeded source of random graphs and rules derived from them."""

    def __init__(self, seed):
        self.r = random.Random(seed)

    def chance(self, p):
        """🪙️ True with probability p."""
        return self.r.random() < p

    def port(self, key):
        """🎛️ Random graph port."""
        return {"id": key, "kind": self.r.choice(["x", "x", "y", ""]), "direction": self.r.choice(["in", "out", "undirected"]), **({"properties": {"c": 1}} if self.chance(0.05) else {})}

    def graph(self):
        """🌐️ Random graph with at most eight nodes and ten edges."""
        r = self.r
        nodes = []
        for i in range(r.choice([1, 2, 2, 3, 3, 3, 4, 4, 5, 6, 8])):
            node = {"id": f"n{i + 1}", "kind": r.choice(["A", "A", "B", ""])}
            if self.chance(0.4):
                node["ports"] = [self.port(p) for p in r.sample(["p", "q"], r.randint(1, 2))]
            node["properties"] = {k: v for k, v in (("v", r.randint(0, 3)), ("lit", self.chance(0.5)), ("s", r.choice(["a", "b"]))) if self.chance(0.7)}
            if self.chance(0.4):
                node.update(x=60 * r.randint(-3, 3), y=60 * r.randint(-3, 3))
            if self.chance(0.1):
                node.update(width=10, height=20)
            if self.chance(0.15):
                node["name"] = r.choice(["m", "n"])
            nodes.append(node)
        edges = []
        for i in range(r.choice([0, 1, 1, 2, 2, 3, 3, 4, 5, 7, 10])):
            edge = {"id": f"e{i + 1}", "kind": r.choice(["k", "k", "l", ""])}
            if edges and self.chance(0.2):
                twin = r.choice(edges)
                edge.update(source=dict(twin["source"]), target=dict(twin["target"]))
            else:
                first = r.choice(nodes)
                second = first if self.chance(0.15) else r.choice(nodes)
                for s, node in zip(SIDES, (first, second)):
                    edge[s] = {"node": node["id"]}
                    if node.get("ports") and self.chance(0.6):
                        edge[s]["port"] = r.choice(node["ports"])["id"]
            if self.chance(0.2):
                edge["properties"] = {"w": r.randint(0, 2)}
            edges.append(edge)
        return {"nodes": nodes, "edges": edges}

    def left(self, graph, injective):
        """⬅️ Left pattern sampled from the graph so that it usually matches."""
        r = self.r
        count = r.choice([0, 1, 1, 1, 2, 2, 2, 3])
        ids = [n["id"] for n in graph["nodes"]]
        by_id = {n["id"]: n for n in graph["nodes"]}
        chosen, candidates = [], list(graph["edges"])
        r.shuffle(candidates)
        for e in candidates[: r.choice([0, 1, 1, 2]) if count else 0]:
            ends = [e["source"]["node"], e["target"]["node"]]
            needed = [n for n in dict.fromkeys(ends) if n not in chosen]
            if len(chosen) + len(needed) <= 3:
                chosen += needed
        while len(chosen) < count:
            pool = ids if not injective else [i for i in ids if i not in chosen]
            if not pool:
                break
            chosen.append(r.choice(pool))
        variables = ["a", "b", "c"][: len(chosen)]
        r.shuffle(variables)
        nodes, images = [], dict(zip(variables, chosen))
        for var, key in images.items():
            node, pattern = by_id[key], {"var": var}
            if self.chance(0.45):
                pattern["kind"] = node["kind"] if self.chance(0.93) else r.choice(["A", "B"])
            ports = []
            for p in node.get("ports", []):
                if self.chance(0.35):
                    loose = self.chance(0.4)
                    port = {"id": f"h{p['id']}" if loose else p["id"], **{k: p[k] for k in ("kind", "direction") if self.chance(0.35)}}
                    if loose:
                        port["any"] = True
                    if self.chance(0.15):
                        port["free"] = True
                    ports.append(port)
            if ports:
                pattern["ports"] = ports
            nodes.append(pattern)
        edges, taken = [], []
        for e in candidates:
            sources = [v for v, k in images.items() if k == e["source"]["node"]]
            targets = [v for v, k in images.items() if k == e["target"]["node"]]
            if len(edges) >= 2 or not sources or not targets or not self.chance(0.7):
                continue
            taken.append(e)
            pattern = {"var": ["e", "f"][len(edges)], "source": {"node": r.choice(sources)}, "target": {"node": r.choice(targets)}}
            if self.chance(0.4):
                pattern["kind"] = e["kind"]
            for s in SIDES:
                if "port" in e[s] and self.chance(0.4):
                    pattern[s]["port"] = self.declare(nodes, pattern[s]["node"], e[s]["port"])
            if self.chance(0.3):
                pattern["directed"] = False
                if self.chance(0.5):
                    pattern["source"], pattern["target"] = pattern["target"], pattern["source"]
            edges.append(pattern)
        return {"nodes": nodes, "edges": edges}

    def declare(self, nodes, var, port):
        """📌️ Declares a port on a pattern node if it is missing and gives the name it goes by."""
        pattern = next(n for n in nodes if n["var"] == var)
        names = [p["id"] for p in pattern.get("ports", [])]
        if f"h{port}" in names:
            return f"h{port}"
        if port not in names:
            pattern.setdefault("ports", []).append({"id": port})
        return port

    def endpoint(self, nodes, var):
        """🎯️ Right endpoint, sometimes with a port."""
        end = {"node": var}
        ports = next(n for n in nodes if n["var"] == var).get("ports", [])
        if ports and self.chance(0.3):
            end["port"] = self.r.choice(ports)["id"]
        return end

    def right(self, left):
        """➡️ Right side that keeps, drops, re-routes and creates elements."""
        r = self.r
        nodes = []
        for old in left["nodes"]:
            if not self.chance(0.8):
                continue
            pattern = copy.deepcopy(old)
            if self.chance(0.15):
                pattern["kind"] = r.choice(["A", "B", "C"])
            ports = [p for p in pattern.pop("ports", []) if self.chance(0.8)]
            for p in ports:
                if self.chance(0.2):
                    p[r.choice(["kind", "direction"])] = "out"
            if self.chance(0.12):
                extra = r.choice(["p", "q", "z"])
                if extra not in [p["id"] for p in ports]:
                    ports.append({"id": extra, **({"direction": "in"} if self.chance(0.5) else {})})
            if ports:
                pattern["ports"] = ports
            nodes.append(pattern)
        for i in range(r.choice([0, 0, 0, 1, 1, 2])):
            pattern = {"var": ["g", "h"][i]}
            if self.chance(0.85):
                pattern["kind"] = r.choice(["A", "B", "C", "T"])
            if self.chance(0.3):
                pattern["ports"] = [{"id": "p", **({"kind": "x"} if self.chance(0.5) else {}), **({"direction": "in"} if self.chance(0.5) else {})}]
            if self.chance(0.35):
                pattern["ensure"] = True
            nodes.append(pattern)
        names = [n["var"] for n in nodes]
        edges = []
        for old in left["edges"]:
            if not names or not self.chance(0.7):
                continue
            pattern = {"var": old["var"]}
            for s in SIDES:
                var = old[s]["node"]
                if var not in names or self.chance(0.12):
                    pattern[s] = self.endpoint(nodes, r.choice(names))
                else:
                    pattern[s] = {"node": var}
                    declared_ports = [p["id"] for p in next(n for n in nodes if n["var"] == var).get("ports", [])]
                    if old[s].get("port") in declared_ports and self.chance(0.6):
                        pattern[s]["port"] = old[s]["port"]
                    elif declared_ports and self.chance(0.12):
                        pattern[s]["port"] = r.choice(declared_ports)
            if self.chance(0.15):
                pattern["source"], pattern["target"] = pattern["target"], pattern["source"]
            if self.chance(0.2):
                pattern["kind"] = r.choice(["k", "l", "m"])
            if "directed" in old:
                pattern["directed"] = old["directed"]
            edges.append(pattern)
        for i in range(r.choice([0, 0, 1, 1, 2]) if names else 0):
            pattern = {"var": ["s", "t"][i], "source": self.endpoint(nodes, r.choice(names)), "target": self.endpoint(nodes, r.choice(names))}
            if self.chance(0.7):
                pattern["kind"] = r.choice(["k", "l"])
            if self.chance(0.4):
                pattern["ensure"] = True
            if self.chance(0.25):
                pattern["directed"] = False
            edges.append(pattern)
        return {"nodes": nodes, "edges": edges}

    def condition(self, nodes, edges):
        """❓️ Random condition over the left side."""
        r = self.r
        var = r.choice(nodes)
        other = r.choice(nodes)
        simple = [
            binary(r.choice(["less", "lessEqual", "greater", "greaterEqual"]), prop(var, "v"), {"parameter": "min"}),
            binary(r.choice(["equal", "notEqual"]), prop(var, "kind"), lit(r.choice(["A", "B"]))),
            binary("equal", prop(var, "lit"), lit(self.chance(0.5))),
            prop(var, "lit"),
            binary("notEqual", prop(var, "id"), prop(other, "id")),
            binary("less", prop(var, "id"), prop(other, "id")),
            binary(r.choice(["less", "greaterEqual", "equal"]), degree(var), lit(r.randint(0, 2))),
            membership(prop(var, "v"), lit(r.randint(0, 3)), {"parameter": "min"}, lit(None)),
            apply_function(r.choice(["startsWith", "endsWith", "contains"]), prop(var, "s"), lit("a")),
            binary("equal", apply_function("length", apply_function("coalesce", prop(var, "name"), lit("zz"))), lit(0)),
            binary("greater", apply_function("max", degree(var), prop(var, "v")), lit(1)),
            binary("equal", {"port": {"var": var, "port": "p", "property": "direction"}}, lit(r.choice(["in", "out", None]))),
        ]
        first = r.choice(simple)
        if self.chance(0.15):
            first = self.expression(nodes, edges)
        if self.chance(0.3):
            return binary(r.choice(["and", "or"]), first, r.choice(simple))
        return negation(first) if self.chance(0.25) else first

    def assignments(self, left, right):
        """✍️ Random assignments to preserved and created elements."""
        r = self.r
        old = [n["var"] for n in left["nodes"]]
        old_edges = [e["var"] for e in left["edges"]]
        out = []
        for _ in range(r.choice([0, 0, 1, 1, 2, 3])):
            if right["edges"] and self.chance(0.2):
                var = r.choice(right["edges"])["var"]
                value = r.choice([lit(r.randint(0, 2)), lit(None), self.expression(old, old_edges)])
                out.append({"var": var, "property": r.choice(["w", "w", "w", "x", "name"]), "value": value})
                continue
            if not right["nodes"]:
                break
            var = r.choice(right["nodes"])["var"]
            source = var if var in old and self.chance(0.75) else (r.choice(old) if old else None)
            options = [("s", lit("b")), ("v", {"parameter": "step"}), ("x", lit(60)), ("name", lit("z")), ("data", lit([1, {"a": None}])), ("s", lit(None)), ("x", lit("far")), ("name", lit(None)), ("f", self.expression(old, old_edges))]
            if source:
                increment = binary("add", prop(source, "v"), lit(1))
                options += 2 * [
                    ("v", binary("modulo", increment, lit(r.choice([2, 3])))),
                    ("lit", negation(prop(source, "lit"))),
                ] + [
                    ("v", increment),
                    ("v", binary("multiply", prop(source, "v"), {"parameter": "step"})),
                    ("x", binary("add", prop(source, "x"), lit(60))),
                    ("y", {"unary": {"operator": "negate", "operand": prop(source, "y")}}),
                    ("name", binary("add", prop(source, "name"), lit("!"))),
                    ("s", prop(source, "id")),
                    ("width", prop(source, "s")),
                    ("v", binary("divide", lit(1), lit(0))),
                    ("name", prop(source, "v")),
                    ("d", degree(source)),
                    ("v", apply_function("min", binary("add", degree(source), prop(source, "v")), lit(3))),
                    ("k", membership(prop(source, "kind"), lit("A"), lit("B"))),
                    ("c", apply_function("coalesce", prop(source, "c"), prop(source, "s"), lit("x"))),
                    ("f", self.expression(old, old_edges)),
                ]
            name, value = r.choice(options)
            out.append({"var": var, "property": name, "value": value})
        return out

    def forbidden(self, left, group):
        """⛔️ Random forbidden entry around the left side, sometimes conditioned."""
        r = self.r
        names = [n["var"] for n in left["nodes"]]
        kind = {"kind": r.choice(["A", "B", "C", "T"])}
        shape = r.randrange(5) if names else 0
        pattern, z, y = None, None, None
        if shape == 0:
            pattern, z = {"nodes": [{"var": "z", **(kind if self.chance(0.5) else {})}], "edges": []}, "z"
        else:
            a, b = r.choice(names), r.choice(names)
            edge = {"var": "y", "source": {"node": a}, "target": {"node": b}}
            if self.chance(0.3):
                edge["kind"] = r.choice(["k", "l"])
            if self.chance(0.3):
                edge["directed"] = False
            if shape == 1:
                pattern, y = {"nodes": [], "edges": [edge]}, "y"
            elif shape == 2:
                edge["target" if self.chance(0.5) else "source"] = {"node": "z"}
                pattern, z, y = {"nodes": [{"var": "z", **(kind if self.chance(0.3) else {})}], "edges": [edge]}, "z", "y"
            elif shape == 3 or not left["edges"]:
                pattern = {"nodes": [{"var": a, **kind}], "edges": []}
            else:
                bound = copy.deepcopy(r.choice(left["edges"]))
                bound["kind"] = r.choice(["k", "l"])
                for s in SIDES:
                    bound[s].pop("port", None)
                pattern = {"nodes": [], "edges": [bound]}
        out = {"group": group, "pattern": pattern}
        if self.chance(0.45):
            options = [self.expression(names + ([z] if z else []), [y] if y else [], 1)]
            if z:
                options += 2 * [binary("equal", prop(z, "lit"), lit(True)), binary("greater", degree(z), lit(r.randint(0, 1)))]
                if names:
                    options.append(binary("less", prop(z, "v"), prop(r.choice(names), "v")))
            if y:
                options += [binary("equal", prop(y, "w"), lit(r.choice([None, 1])))]
            if names:
                options.append(binary("greaterEqual", degree(r.choice(names)), lit(r.randint(0, 2))))
            out["condition"] = r.choice(options)
        return out

    def rule(self, graph):
        """📜️ Random rule with its strategy."""
        r = self.r
        injective = not self.chance(0.2)
        left = self.left(graph, injective)
        right = self.right(left)
        rule = {"left": left, "right": right}
        if self.chance(0.3):
            rule["forbidden"] = [self.forbidden(left, f"g{i}") for i in range(r.choice([1, 1, 2]))]
        if left["nodes"] and self.chance(0.25):
            rule["condition"] = self.condition([n["var"] for n in left["nodes"]], [e["var"] for e in left["edges"]])
        assignments = self.assignments(left, right)
        if assignments:
            rule["assignments"] = assignments
        rule["strategy"] = self.strategy(graph, injective)
        return rule

    def domain(self):
        """🏛️ Random templates, allowed links and exclusivity."""
        r = self.r
        out = {"nodes": {kind: {"ports": [self.port("p")], "properties": {"v": r.randint(0, 3)}, "width": 5, "height": 7} for kind in r.sample(["A", "B", "C", "T"], r.randint(0, 3))}}
        if self.chance(0.4):
            out["links"] = [{"source": a, "target": b} for a in ("x", "y", "") for b in ("x", "y", "") if self.chance(0.5)]
        if self.chance(0.6):
            out["exclusivePorts"] = True
        return out

    def cycling(self):
        """♾️ Small exhaustive rule over one counter, giving prefixes, periods and step limits."""
        r = self.r
        modulus = r.choice([2, 3, 4])
        graph = {"nodes": [{"id": f"n{i + 1}", "properties": {"v": r.randint(0, 6), "lit": True}} for i in range(r.randint(1, 2))], "edges": []}
        rule = {
            "left": {"nodes": [{"var": "a"}], "edges": []},
            "right": {"nodes": [{"var": "a"}], "edges": []},
            "assignments": [{"var": "a", "property": "v", "value": binary("modulo", binary("add", prop("a", "v"), lit(1)), lit(modulus))}],
            "strategy": {"mode": "exhaustive", "limits": {"steps": r.choice([3, 5, 7, 8]), "elements": 20, "matches": 200}},
        }
        return graph, rule

    def expression(self, nodes, edges, level=2):
        """🌲️ Random expression over the given variables."""
        r = self.r
        if level and self.chance(0.55):
            below = lambda: self.expression(nodes, edges, level - 1)
            form = r.choice(["binary", "binary", "unary", "in", "call", "call"])
            if form == "binary":
                return binary(r.choice(["add", "subtract", "multiply", "divide", "modulo", "equal", "notEqual", "less", "lessEqual", "greater", "greaterEqual", "and", "or"]), below(), below())
            if form == "unary":
                return {"unary": {"operator": r.choice(["not", "negate"]), "operand": below()}}
            if form == "in":
                return membership(below(), *[below() for _ in range(r.choice([0, 1, 2, 3]))])
            function = r.choice(["min", "max", "abs", "floor", "ceil", "round", "sin", "cos", "length", "contains", "startsWith", "endsWith", "coalesce"])
            arity = r.choice([0, 1, 2, 3]) if function in ("min", "max", "coalesce") else (2 if function in ("contains", "startsWith", "endsWith") else 1)
            if self.chance(0.1):
                arity += 1
            out = apply_function(function, *[below() for _ in range(arity)])
            return apply_function("round", out) if function in ("sin", "cos") else out
        leaves = [lit(r.choice([0, 1, 2, 3, -2.5, 2.5, -7, "a", "ab", "", True, False, None, [1, "a"], 1e308])), {"parameter": r.choice(["min", "step"])}]
        if nodes:
            var = r.choice(nodes)
            leaves += 2 * [prop(var, r.choice(["v", "v", "lit", "s", "name", "x", "y", "kind", "id", "none"])), degree(var)]
            leaves.append({"port": {"var": var, "port": r.choice(["p", "q", "z", "hp", "hq"]), "property": r.choice(["id", "kind", "direction", "c", "none"])}})
        if edges:
            var = r.choice(edges)
            leaves += [prop(var, r.choice(["w", "kind", "id", "x", "name"])), degree(var)]
        return r.choice(leaves)

    def strategy(self, graph, injective):
        """🎚️ Random strategy bounded so that runs stay small."""
        r = self.r
        mode = r.choice(["once", "all", "exhaustive", "exhaustive"])
        total = len(graph["nodes"]) + len(graph["edges"])
        limits = {
            "steps": r.choice([0, 1, 2, 3, 4, 6, 6, 6]),
            "elements": max(0, total + r.choice([-1, 0, 2, 4, 6, 8, 10])),
            "matches": r.choice([0, 1, 2]) if mode == "all" and self.chance(0.2) else 200,
        }
        out = {"mode": mode, "dangling": r.choice(["delete", "delete", "refuse"]), "limits": limits}
        if mode != "exhaustive" and self.chance(0.3):
            limits.pop("steps")
            if limits["matches"] == 200:
                limits.pop("matches")
        if mode == "exhaustive" and self.chance(0.25):
            out["times"] = r.choice([0, 1, 2, 3, 4])
        if not injective or self.chance(0.5):
            out["injective"] = injective
        return out

    def grouped(self):
        """🧺️ Ensure groups with edges over a graph that already holds parts of them."""
        r = self.r
        hubs = [{"id": f"a{i + 1}", "kind": "A"} for i in range(r.randint(1, 3))]
        tags = [{"id": f"n{i + 1}", "kind": r.choice(["T", "T", "U"]), **({"properties": {"l": "s"}} if self.chance(0.6) else {}), **({"ports": [{"id": "p", "direction": "in"}]} if self.chance(0.4) else {})} for i in range(r.randint(0, 4))]
        nodes, edges = hubs + tags, []
        for i in range(r.randint(0, 6) if tags else 0):
            first, second = r.choice(hubs if self.chance(0.7) else tags), r.choice(tags)
            if self.chance(0.1):
                first, second = second, first
            end = {"node": second["id"], **({"port": "p"} if second.get("ports") and self.chance(0.6) else {})}
            edges.append({"id": f"e{i + 1}", "kind": r.choice(["h", "h", "i"]), "source": {"node": first["id"]}, "target": end, **({"properties": {"w": 1}} if self.chance(0.3) else {})})
        two = len(hubs) > 1 and self.chance(0.25)
        left = {"nodes": [{"var": v, "kind": "A"} for v in (["a", "b"] if two else ["a"])], "edges": []}
        right = {"nodes": copy.deepcopy(left["nodes"]), "edges": []}
        t = {"var": "t", "kind": "T", "ensure": True, **({"ports": [{"id": "p"}]} if self.chance(0.25) else {})}
        right["nodes"].append(t)

        def link(var, first, second, kind):
            end = {"node": second, **({"port": "p"} if second == "t" and "ports" in t and self.chance(0.6) else {})}
            right["edges"].append({"var": var, "kind": kind, "source": {"node": first}, "target": end, "ensure": True, **({"directed": False} if self.chance(0.2) else {})})

        link("h", "a", "t", "h")
        if self.chance(0.45):
            right["nodes"].append({"var": "u", "kind": r.choice(["T", "U"]), "ensure": True})
            if self.chance(0.75):
                link("i", "t", "u", r.choice(["h", "i"]))
        if two:
            link("j", "a" if self.chance(0.5) else "t", "b", "h")
        if self.chance(0.15):
            right["nodes"].append({"var": "c", "kind": "U"})
            link("k", r.choice(["a", "t"]), "c", "i")
        if self.chance(0.15):
            link("m", "a", "a", "i")
        rule = {"left": left, "right": right}
        assignments = []
        if self.chance(0.5):
            assignments.append({"var": "t", "property": "l", "value": lit("s")})
        if self.chance(0.2):
            assignments.append({"var": "h", "property": "w", "value": lit(1)})
        if self.chance(0.1):
            assignments.append({"var": "t", "property": "x", "value": lit("far")})
        if assignments:
            rule["assignments"] = assignments
        graph = {"nodes": nodes, "edges": edges}
        injective = not self.chance(0.15)
        rule["strategy"] = self.strategy(graph, injective)
        rule["strategy"]["limits"]["elements"] = 30
        return graph, rule

    def idle(self):
        """💤️ Rules whose first matches change nothing."""
        r = self.r
        nodes = [{"id": f"n{i + 1}", "kind": r.choice(["A", "A", "B"]), "properties": ({"s": r.choice(["a", "b", "b"])} if self.chance(0.8) else {})} for i in range(r.randint(2, 6))]
        edges = [{"id": f"e{i + 1}", "source": {"node": r.choice(nodes)["id"]}, "target": {"node": r.choice(nodes)["id"]}} for i in range(r.randint(0, 4))]
        linked = bool(edges) and self.chance(0.4)
        left = {"nodes": [{"var": "a"}], "edges": []}
        if linked:
            left = {"nodes": [{"var": "a"}, {"var": "b"}], "edges": [{"var": "e", "source": {"node": "a"}, "target": {"node": "b"}, **({"directed": False} if self.chance(0.4) else {})}]}
        right = copy.deepcopy(left)
        var = r.choice(left["nodes"])["var"]
        assignment = r.choice([
            {"var": var, "property": "s", "value": lit("b")},
            {"var": var, "property": "s", "value": lit(None)},
            {"var": var, "property": "d", "value": degree(var)},
            {"var": var, "property": "x", "value": prop(var, "s")},
            {"var": var, "property": "name", "value": prop(var, "name")},
        ])
        graph = {"nodes": nodes, "edges": edges}
        return graph, {"left": left, "right": right, "assignments": [assignment], "strategy": self.strategy(graph, True)}


def generate():
    """🏭️ Writes the deterministic random vectors."""
    generator, vectors, seen, tally, noted, index = Generator(20261223), [], set(), Counter(), Counter(), 0
    while len(vectors) < 200:
        number_of = len(vectors)
        if number_of % 20 == 19:
            graph, rule = generator.cycling()
        elif number_of % 5 == 1:
            graph, rule = generator.grouped()
        elif number_of % 10 == 3:
            graph, rule = generator.idle()
        else:
            graph = generator.graph()
            rule = generator.rule(graph)
        vector = {"name": f"random-{number_of + 1:03d}", "rule": rule, "graph": graph, "bindings": {"min": generator.r.randint(0, 2), "step": generator.r.choice([1, 2])}}
        if number_of % 4 == 2:
            vector["domain"] = generator.domain()
        if any(d[2] == "error" for d in diagnose(vector)):
            continue
        matches = match_set(load(graph), rule, vector["bindings"], vector.get("domain"))
        if len(matches) > 200 or (not matches and (tally["empty"] >= 30 or not generator.chance(0.5))):
            continue
        if rule["strategy"]["mode"] == "once" and generator.chance(0.35):
            chosen = publish(generator.r.choice(matches)) if matches else {"nodes": {"a": "nope"}, "edges": {}}
            if matches and generator.chance(0.35):
                chosen = {**chosen, "nodes": {k: "nope" for k in chosen["nodes"]} or {"a": "nope"}}
            vector["selected"] = chosen
        notes = set()
        try:
            result = execute(vector, notes)
        except KeyError:
            tally["refused-graph"] += 1
            continue
        kind = result["outcome"]["kind"]
        identity = canon({k: v for k, v in vector.items() if k != "name"})
        if notes & EXCLUDED or identity in seen or (kind == "converged" and tally[kind] >= 120):
            continue
        seen.add(identity)
        noted.update(notes)
        tally[kind] += 1
        tally["empty"] += not matches
        tally["stepped"] += result["steps"] > 0
        tally["matched-without-step"] += bool(matches) and result["steps"] == 0 and kind == "converged"
        result["graph"] = dump(result["graph"])
        vector["expected"] = result
        vectors.append(vector)
    validator().validate({"vectors": vectors})
    lines = ",\n".join(json.dumps(v, separators=(",", ":"), ensure_ascii=False) for v in vectors)
    text = '{"vectors":[\n' + lines + "\n]}\n"
    (VECTORS / "random.json").write_text(text, encoding="utf-8", newline="\n")
    print(f"random.json: {len(vectors)} vectors, {len(text.encode('utf-8'))} bytes, {dict(tally)}, notes {dict(noted)}")


if __name__ == "__main__":
    {"check": check, "random": generate}[sys.argv[1] if len(sys.argv) > 1 else "check"]()
