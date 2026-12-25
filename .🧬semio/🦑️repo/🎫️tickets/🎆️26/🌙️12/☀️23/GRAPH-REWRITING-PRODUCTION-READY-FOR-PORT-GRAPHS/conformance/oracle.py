#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["networkx==3.6.1"]
# ///
"""🔮️ Independent port graph rewriting oracle, written from the specification, never from the engine source.

Sources in order of authority: `semantics-decisions.md`, the engine crate's `README.md`, the other ticket contracts.
`oracle.py --check` recomputes every `cases/*.json` and `expressions/*.json`; `--write` stores the recomputed values;
`--judge FILE` checks engine output. Identifiers like A33 refer to `ambiguities.md`.
"""
import copy
import itertools
import json
import math
import re
import sys
from pathlib import Path

import networkx as nx
from networkx.algorithms.isomorphism import DiGraphMatcher

ROOT = Path(__file__).resolve().parent
CASES = ROOT / "cases"
EXPRESSIONS = ROOT / "expressions"
DEFAULTS = {"mode": "once", "dangling": "delete", "injective": True, "limits": {"steps": 1000, "elements": 16384, "matches": 4096}}
WARNINGS = {"kind-missing", "unconstrained-ensure"}


class Unsettled(Exception):
    """❓️ The inputs reach a point the specification leaves open."""


class SyntaxRefused(Exception):
    """🚫️ Expression text that the language does not accept."""


def canon(value):
    if isinstance(value, bool) or value is None or isinstance(value, str):
        return value
    if isinstance(value, (int, float)):
        return float(value)
    if isinstance(value, list):
        return [canon(item) for item in value]
    return {key: canon(value[key]) for key in sorted(value)}


def text(value):
    return json.dumps(canon(value), sort_keys=True)


class Graph:
    def __init__(self, data=None):
        data = data or {"nodes": [], "edges": []}
        self.nodes = {node["id"]: copy.deepcopy(node) for node in data["nodes"]}
        self.edges = {edge["id"]: copy.deepcopy(edge) for edge in data["edges"]}

    def copy(self):
        other = Graph()
        other.nodes, other.edges = copy.deepcopy((self.nodes, self.edges))
        return other

    def __len__(self):
        return len(self.nodes) + len(self.edges)

    def data(self):
        return {"nodes": [self.nodes[key] for key in sorted(self.nodes)], "edges": [self.edges[key] for key in sorted(self.edges)]}

    def incidence(self, fields=()):
        """🕸️ Ids never count; node fields count only when listed in `fields`."""
        result = nx.DiGraph()
        for key, node in self.nodes.items():
            ports = sorted(text([p["id"], p["kind"], p["direction"], p["properties"]]) for p in node["ports"])
            result.add_node(("n", key), label=text(["node", node["kind"], ports, node["properties"], [node[field] for field in fields]]))
        for key, edge in self.edges.items():
            result.add_node(("e", key), label=text(["edge", edge["kind"], edge["properties"]]))
            result.add_edge(("n", edge["source"]["node"]), ("e", key), port=edge["source"].get("port"))
            result.add_edge(("e", key), ("n", edge["target"]["node"]), port=edge["target"].get("port"))
        return result


def labels(incidence):
    return sorted(data["label"] for _, data in incidence.nodes(data=True))


def isomorphic(a, b):
    """♊️ `a` and `b` are pairs of sorted labels and incidence graph."""
    return a[0] == b[0] and nx.is_isomorphic(a[1], b[1], node_match=lambda x, y: x["label"] == y["label"], edge_match=lambda x, y: x["port"] == y["port"])


def observed_fields(rule):
    """👁️ Node fields the rule reads or assigns; only these take part in the cycle comparison."""
    def reads(tree):
        if isinstance(tree, list):
            for item in tree:
                yield from reads(item)
        elif isinstance(tree, dict):
            if set(tree) == {"property"}:
                yield tree["property"]["property"]
            for item in tree.values():
                yield from reads(item)

    used = set(reads([rule.get("condition"), [a["value"] for a in rule["assignments"]]])) | {a["property"] for a in rule["assignments"]}
    return tuple(field for field in FIELDS if field in used)


def node_fits(pattern, node):
    if pattern.get("kind") is not None and pattern["kind"] != node["kind"]:
        return False
    ports = {port["id"]: port for port in node["ports"]}
    return all(
        wanted["id"] in ports and all(wanted.get(field) in (None, ports[wanted["id"]][field]) for field in ("kind", "direction"))
        for wanted in pattern["ports"]
    )


def end_fits(pattern_end, end, nodes):
    return nodes[pattern_end["node"]] == end["node"] and pattern_end.get("port") in (None, end.get("port"))


def edge_fits(pattern, edge, nodes):
    if pattern.get("kind") is not None and pattern["kind"] != edge["kind"]:
        return False
    forward = end_fits(pattern["source"], edge["source"], nodes) and end_fits(pattern["target"], edge["target"], nodes)
    backward = end_fits(pattern["source"], edge["target"], nodes) and end_fits(pattern["target"], edge["source"], nodes)
    return forward or (not pattern["directed"] and backward)


def embeddings(graph, node_patterns, edge_patterns, injective, fixed_nodes=None, fixed_edges=None):
    """🔎️ Brute force over every assignment, lexicographic in the order of the pattern variables."""
    fixed_nodes, fixed_edges = fixed_nodes or {}, fixed_edges or {}
    node_vars, edge_vars = list(node_patterns), list(edge_patterns)
    candidates = [
        [key for key in ([fixed_nodes[var]] if var in fixed_nodes else sorted(graph.nodes)) if all(node_fits(p, graph.nodes[key]) for p in node_patterns[var])]
        for var in node_vars
    ]
    for images in itertools.product(*candidates):
        if injective and len(set(images)) != len(images):
            continue
        nodes = dict(zip(node_vars, images))
        edge_candidates = [
            [key for key in ([fixed_edges[var]] if var in fixed_edges else sorted(graph.edges)) if all(edge_fits(p, graph.edges[key], nodes) for p in edge_patterns[var])]
            for var in edge_vars
        ]
        for edge_images in itertools.product(*edge_candidates):
            if injective and len(set(edge_images)) != len(edge_images):
                continue
            yield {"nodes": nodes, "edges": dict(zip(edge_vars, edge_images))}


def vf2_embeddings(graph, left):
    """🧮️ The same injective structural matches, computed by networkx VF2 monomorphism as a cross-check."""
    host = graph.incidence()
    for vertex in host.nodes:
        host.nodes[vertex]["key"] = vertex
    found = set()
    either = [edge for edge in left["edges"] if not edge["directed"]]
    for flips in itertools.product([False, True], repeat=len(either)):
        flipped = {edge["var"] for edge, flip in zip(either, flips) if flip}
        pattern = nx.DiGraph()
        for node in left["nodes"]:
            pattern.add_node(("n", node["var"]), kind="n", spec=node)
        for edge in left["edges"]:
            source, target = edge["source"], edge["target"]
            if edge["var"] in flipped:
                source, target = target, source
            pattern.add_node(("e", edge["var"]), kind="e", spec=edge)
            vertex = ("e", edge["var"])
            if pattern.has_edge(("n", source["node"]), vertex) or pattern.has_edge(vertex, ("n", target["node"])):
                raise AssertionError("duplicate incidence arc")
            pattern.add_edge(("n", source["node"]), vertex, port=source.get("port"))
            pattern.add_edge(vertex, ("n", target["node"]), port=target.get("port"))

        def vertex_match(real, wanted):
            kind, key = real["key"]
            if kind != wanted["kind"]:
                return False
            if kind == "n":
                return node_fits(wanted["spec"], graph.nodes[key])
            return wanted["spec"].get("kind") in (None, graph.edges[key]["kind"])

        matcher = DiGraphMatcher(host, pattern, node_match=vertex_match, edge_match=lambda real, wanted: wanted["port"] in (None, real["port"]))
        for mapping in matcher.subgraph_monomorphisms_iter():
            found.add(text({
                "nodes": {var: key for (_, key), (kind, var) in mapping.items() if kind == "n"},
                "edges": {var: key for (_, key), (kind, var) in mapping.items() if kind == "e"},
            }))
    return found


FUNCTIONS = {"min": (1, None), "max": (1, None), "abs": (1, 1), "floor": (1, 1), "ceil": (1, 1), "round": (1, 1),
             "length": (1, 1), "contains": (2, 2), "startsWith": (2, 2), "endsWith": (2, 2), "coalesce": (1, None)}
TOKEN = re.compile(r"""\s*(?:(?P<number>\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)|(?P<text>'[^']*'|"[^"]*")|(?P<quoted>`[^`]*`)|(?P<parameter>\$(?:[A-Za-z_]\w*|`[^`]*`))|(?P<word>[A-Za-z_]\w*)|(?P<op><=|>=|!=|[=<>+\-*/%().,\[\]]))""")
COMPARISONS = {"=": "equal", "!=": "notEqual", "<": "less", "<=": "lessEqual", ">": "greater", ">=": "greaterEqual"}
FIELDS = ("name", "x", "y", "width", "height")


def parse(source):
    """📖️ Recursive descent over `expression-language.md`; limits per A26."""
    if len(source.encode("utf-8")) > 4096:
        raise SyntaxRefused("too many bytes")
    tokens, at = [], 0
    while source[at:].strip():
        found = TOKEN.match(source, at)
        if not found:
            raise SyntaxRefused("unknown character")
        tokens.append((found.lastgroup, found.group(found.lastgroup)))
        at = found.end()
    if len(tokens) > 512:
        raise SyntaxRefused("too many tokens")
    position, depth = 0, 0

    def peek(*words):
        if position < len(tokens):
            kind, value = tokens[position]
            if kind in ("op", "word") and value.lower() in words:
                return value.lower()
        return None

    def take(*words):
        nonlocal position
        found = peek(*words)
        if found is not None:
            position += 1
        return found

    def need(word):
        if not take(word):
            raise SyntaxRefused(f"expected {word}")

    def name():
        nonlocal position
        if position >= len(tokens) or tokens[position][0] not in ("word", "quoted"):
            raise SyntaxRefused("expected a name")
        kind, value = tokens[position]
        position += 1
        return value.strip("`")

    def nested(rule):
        nonlocal depth
        depth += 1
        if depth > 32:
            raise SyntaxRefused("too deep")
        result = rule()
        depth -= 1
        return result

    def binary(op, left, right):
        return {"binary": {"operator": op, "left": left, "right": right}}

    def disjunction():
        left = conjunction()
        while take("or"):
            left = binary("or", left, conjunction())
        return left

    def conjunction():
        left = negation()
        while take("and"):
            left = binary("and", left, negation())
        return left

    def negation():
        if take("not"):
            return {"unary": {"operator": "not", "operand": nested(negation)}}
        return comparison()

    def comparison():
        left = sum_()
        found = take("=", "!=", "<", "<=", ">", ">=", "in")
        if found is None:
            return left
        if found == "in":
            need("[")
            return {"in": {"value": left, "options": nested(lambda: items("]"))}}
        return binary(COMPARISONS[found], left, sum_())

    def items(closing):
        result = []
        if take(closing):
            return result
        while True:
            result.append(disjunction())
            if take(closing):
                return result
            need(",")

    def sum_():
        left = product()
        while found := take("+", "-"):
            left = binary({"+": "add", "-": "subtract"}[found], left, product())
        return left

    def product():
        left = signed()
        while found := take("*", "/", "%"):
            left = binary({"*": "multiply", "/": "divide", "%": "modulo"}[found], left, signed())
        return left

    def signed():
        if take("-"):
            return {"unary": {"operator": "negate", "operand": nested(signed)}}
        return primary()

    def primary():
        nonlocal position
        if position >= len(tokens):
            raise SyntaxRefused("unfinished")
        kind, value = tokens[position]
        if take("("):
            result = nested(disjunction)
            need(")")
            return result
        if kind == "number":
            position += 1
            if not math.isfinite(float(value)):
                raise SyntaxRefused("number out of range")
            return {"literal": float(value)}
        if kind == "text":
            position += 1
            return {"literal": value[1:-1]}
        if kind == "parameter":
            position += 1
            return {"parameter": value[1:].strip("`")}
        if kind == "word" and value.lower() in ("true", "false", "null"):
            position += 1
            return {"literal": {"true": True, "false": False, "null": None}[value.lower()]}
        if kind == "word" and value.lower() in ("and", "or", "not", "in"):
            raise SyntaxRefused("keyword as operand")
        word = name()
        if take("("):
            if word == "degree":
                var = name()
                need(")")
                return {"degree": {"var": var}}
            if word not in FUNCTIONS:
                raise SyntaxRefused("unknown function")
            arguments = nested(lambda: items(")"))
            low, high = FUNCTIONS[word]
            if len(arguments) < low or (high is not None and len(arguments) > high):
                raise SyntaxRefused("wrong argument count")
            return {"call": {"function": word, "arguments": arguments}}
        need(".")
        return {"property": {"var": word, "property": name()}}

    result = disjunction()
    if position != len(tokens):
        raise SyntaxRefused("trailing input")
    return result


def kind_of(value):
    for name, types in (("null", type(None)), ("boolean", bool), ("number", float), ("text", str), ("array", list), ("object", dict)):
        if isinstance(value, types):
            return name


def finite(number):
    return number if math.isfinite(number) else None


def evaluate(expression, graph, match, bindings):
    """🧮️ Total evaluation: no input raises; absent is null."""
    (tag, body), = expression.items()
    value_of = lambda inner: evaluate(inner, graph, match, bindings)
    if tag == "literal":
        return canon(body)
    if tag == "parameter":
        return canon(bindings[body])
    if tag == "property":
        var, field = body["var"], body["property"]
        node = var in match["nodes"]
        element = graph.nodes[match["nodes"][var]] if node else graph.edges[match["edges"][var]]
        if field in ("id", "kind") or (node and field in FIELDS):
            return canon(element[field])
        return canon(element["properties"].get(field))
    if tag == "degree":
        key = match["nodes"].get(body["var"])
        if key is None:
            return None
        return float(sum(key in (e["source"]["node"], e["target"]["node"]) for e in graph.edges.values()))
    if tag == "in":
        value = text(value_of(body["value"]))
        return any(value == text(value_of(option)) for option in body["options"])
    if tag == "unary":
        value = value_of(body["operand"])
        if body["operator"] == "not":
            return value is not True
        return -value if kind_of(value) == "number" else None
    if tag == "call":
        function, arguments = body["function"], body["arguments"]
        values = [value_of(argument) for argument in arguments]
        kinds = [kind_of(value) for value in values]
        if function == "coalesce":
            return next((value for value in values if value is not None), None)
        if function in ("min", "max"):
            return {"min": min, "max": max}[function](values) if set(kinds) == {"number"} else None
        if function in ("abs", "floor", "ceil", "round"):
            if kinds != ["number"]:
                return None
            x = values[0]
            rounded = math.copysign(math.floor(abs(x) + 0.5), x)
            return float({"abs": abs(x), "floor": math.floor(x), "ceil": math.ceil(x), "round": rounded}[function])
        if function == "length":
            return float(len(values[0])) if kinds[0] in ("text", "array") else None
        if function == "contains" and kinds[0] == "array":
            return any(text(values[1]) == text(item) for item in values[0])
        if kinds != ["text", "text"]:
            return None
        a, b = values
        return {"contains": b in a, "startsWith": a.startswith(b), "endsWith": a.endswith(b)}[function]
    op = body["operator"]
    a, b = value_of(body["left"]), value_of(body["right"])
    if op in ("equal", "notEqual"):
        return (text(a) == text(b)) == (op == "equal")
    if op == "and":
        return a is True and b is True
    if op == "or":
        return a is True or b is True
    kinds = (kind_of(a), kind_of(b))
    if op in ("less", "lessEqual", "greater", "greaterEqual"):
        if kinds not in (("number", "number"), ("text", "text")):
            return False
        return {"less": a < b, "lessEqual": a <= b, "greater": a > b, "greaterEqual": a >= b}[op]
    if op == "add" and kinds == ("text", "text"):
        return a + b
    if kinds != ("number", "number") or (op in ("divide", "modulo") and b == 0):
        return None
    if op == "modulo":
        return finite(math.fmod(a, b))
    return finite({"add": lambda: a + b, "subtract": lambda: a - b, "multiply": lambda: a * b, "divide": lambda: a / b}[op]())


def by_var(items):
    return {item["var"]: item for item in items}


def removed_ports(rule, match):
    """🔌️ `(node, port)` pairs the match removes."""
    right = by_var(rule["right"]["nodes"])
    return {
        (match["nodes"][old["var"]], port["id"])
        for old in rule["left"]["nodes"] if old["var"] in right
        for port in old["ports"] if port["id"] not in {p["id"] for p in right[old["var"]]["ports"]}
    }


def deleted(rule, match):
    kept = {item["var"] for item in rule["right"]["nodes"] + rule["right"]["edges"]}
    return tuple({key for var, key in match[sort].items() if var not in kept} for sort in ("nodes", "edges"))


def identifies_kept_and_deleted(rule, match):
    kept = {item["var"] for item in rule["right"]["nodes"] + rule["right"]["edges"]}
    gone = deleted(rule, match)
    return any({key for var, key in match[sort].items() if var in kept} & gone[index] for index, sort in enumerate(("nodes", "edges")))


def dangling_free(graph, rule, match):
    gone_nodes, _ = deleted(rule, match)
    ports, matched = removed_ports(rule, match), set(match["edges"].values())
    return not any(
        key not in matched and any(end["node"] in gone_nodes or (end["node"], end.get("port")) in ports for end in (edge["source"], edge["target"]))
        for key, edge in graph.edges.items()
    )


def matches(graph, rule, bindings, refuse=True):
    """🎯️ The match set in canonical order."""
    left, injective = rule["left"], rule["strategy"]["injective"]
    node_patterns = {node["var"]: [node] for node in left["nodes"]}
    edge_patterns = {edge["var"]: [edge] for edge in left["edges"]}
    structural = list(embeddings(graph, node_patterns, edge_patterns, injective))
    if injective and (left["nodes"] or left["edges"]):
        assert {text(match) for match in structural} == vf2_embeddings(graph, left), "brute force and VF2 disagree"
    result = []
    for match in structural:
        blocked = False
        for forbidden in rule["forbidden"]:
            nodes = {var: list(specs) for var, specs in node_patterns.items()}
            edges = {var: list(specs) for var, specs in edge_patterns.items()}
            for node in forbidden["pattern"]["nodes"]:
                nodes.setdefault(node["var"], []).append(node)
            for edge in forbidden["pattern"]["edges"]:
                edges.setdefault(edge["var"], []).append(edge)
            if next(embeddings(graph, nodes, edges, injective, match["nodes"], match["edges"]), None) is not None:
                blocked = True
                break
        if blocked or identifies_kept_and_deleted(rule, match):
            continue
        if rule.get("condition") is not None and evaluate(rule["condition"], graph, match, bindings) is not True:
            continue
        if refuse and rule["strategy"]["dangling"] == "refuse" and not dangling_free(graph, rule, match):
            continue
        result.append(match)
    return result


def assigned(rule, before, match, bindings):
    result = {}
    for index, a in enumerate(rule["assignments"]):
        result.setdefault(a["var"], []).append((a["property"], evaluate(a["value"], before, match, bindings), index))
    return result


def field_accepts(field, value):
    return kind_of(canon(value)) == ("text" if field == "name" else "number")


def holds(element, is_node, values):
    for field, value, _ in values:
        if is_node and field in FIELDS and not field_accepts(field, value):
            raise Unsettled("ensure equality under an ignored field value")
        actual = element[field] if is_node and field in FIELDS else element["properties"].get(field)
        if text(actual) != text(value):
            return False
    return True


def assign(element, is_node, values, warned):
    """🖊️ An invalid value leaves a node field as it is and is remembered by assignment index."""
    for field, value, index in values:
        if is_node and field in FIELDS:
            if field_accepts(field, value):
                element[field] = value
            else:
                warned.add(index)
        elif value is None:
            element["properties"].pop(field, None)
        else:
            element["properties"][field] = value


def created_port(port):
    return {"id": port["id"], "kind": port.get("kind") or "", "direction": port.get("direction") or "undirected", "properties": {}}


def endpoints(rule, match, before, var, nodes):
    """🔚️ Endpoints of a right edge, keeping the matched port when the right side names none."""
    right = by_var(rule["right"]["edges"])[var]
    old = by_var(rule["left"]["edges"]).get(var)
    if old is not None:
        real = before.edges[match["edges"][var]]
        forward = end_fits(old["source"], real["source"], match["nodes"]) and end_fits(old["target"], real["target"], match["nodes"])
        other = {"source": "target", "target": "source"}
    gone = removed_ports(rule, match)
    result = {}
    for side in ("source", "target"):
        wanted = right[side]
        node, port = nodes[wanted["node"]], wanted.get("port")
        if port is None and old is not None:
            for candidate in (side, "target" if side == "source" else "source"):
                if old[candidate]["node"] == wanted["node"]:
                    actual = real[candidate if forward else other[candidate]].get("port")
                    port = None if (node, actual) in gone else actual
                    break
        result[side] = {"node": node, **({"port": port} if port is not None else {})}
    return result


def equals_edge(pattern, edge, ends, values):
    """🔗️ An existing edge that an ensured edge may reuse."""
    def fits(a, b):
        return all(a[side]["node"] == b[side]["node"] and a[side].get("port") in (None, b[side].get("port")) for side in ("source", "target"))

    swapped = {"source": ends["target"], "target": ends["source"]}
    return (pattern.get("kind") in (None, edge["kind"]) and (fits(ends, edge) or (not pattern["directed"] and fits(swapped, edge)))
            and holds(edge, False, values))


def reuse(graph, rule, match, before, values, nodes, edges):
    """🧷️ Binds each connected group of ensured elements that exists as a whole, smallest ids first."""
    injective = rule["strategy"]["injective"]
    left = {x["var"] for x in rule["left"]["nodes"] + rule["left"]["edges"]}
    node_patterns = {n["var"]: n for n in rule["right"]["nodes"] if n["var"] not in left and n["ensure"]}
    edge_patterns = {e["var"]: e for e in rule["right"]["edges"] if e["var"] not in left and e["ensure"]}
    links = nx.Graph()
    links.add_nodes_from(("n", var) for var in node_patterns)
    for var, edge in edge_patterns.items():
        links.add_node(("e", var))
        links.add_edges_from((("e", var), ("n", edge[side]["node"])) for side in ("source", "target") if edge[side]["node"] in node_patterns)
    order = [("n", v) for v in node_patterns] + [("e", v) for v in edge_patterns]
    gone_nodes, gone_edges = deleted(rule, match)
    bound_nodes, bound_edges = set(), set()
    for component in sorted(nx.connected_components(links), key=lambda c: min(order.index(x) for x in c)):
        node_vars = [v for v in node_patterns if ("n", v) in component]
        edge_vars = [v for v in edge_patterns if ("e", v) in component]
        if any(edge_patterns[v][side]["node"] not in nodes and edge_patterns[v][side]["node"] not in node_vars for v in edge_vars for side in ("source", "target")):
            continue
        taken_nodes = set(match["nodes"].values()) | bound_nodes if injective else gone_nodes
        taken_edges = set(match["edges"].values()) | bound_edges if injective else gone_edges
        free = [key for key in sorted(graph.nodes) if key not in taken_nodes]
        for images in itertools.product(free, repeat=len(node_vars)):
            if injective and len(set(images)) != len(images):
                continue
            trial = {**nodes, **dict(zip(node_vars, images))}
            if not all(node_fits(node_patterns[v], graph.nodes[trial[v]]) and holds(graph.nodes[trial[v]], True, values.get(v, [])) for v in node_vars):
                continue
            options = [
                [key for key in sorted(graph.edges) if key not in taken_edges
                 and equals_edge(edge_patterns[v], graph.edges[key], endpoints(rule, match, before, v, trial), values.get(v, []))]
                for v in edge_vars
            ]
            chosen = next((c for c in itertools.product(*options) if not injective or len(set(c)) == len(c)), None)
            if chosen is not None:
                nodes.update(dict(zip(node_vars, images)))
                edges.update(dict(zip(edge_vars, chosen)))
                bound_nodes.update(images)
                bound_edges.update(chosen)
                break


def rewrite(graph, before, rule, match, bindings, counter, warned):
    """✂️ Applies one match to `graph` in the order of the engine README; every read uses `before`."""
    left_nodes, right_nodes = by_var(rule["left"]["nodes"]), by_var(rule["right"]["nodes"])
    left_edges, right_edges = by_var(rule["left"]["edges"]), by_var(rule["right"]["edges"])
    values = assigned(rule, before, match, bindings)
    gone_nodes, gone_edges = deleted(rule, match)
    ports, matched = removed_ports(rule, match), set(match["edges"].values())
    for key, edge in list(graph.edges.items()):
        ends = (edge["source"], edge["target"])
        if (key in gone_edges or any(end["node"] in gone_nodes for end in ends)
                or (key not in matched and any((end["node"], end.get("port")) in ports for end in ends))):
            del graph.edges[key]
    positions = [match["nodes"][n["var"]] for n in rule["left"]["nodes"]]
    mean = {axis: sum(before.nodes[k][axis] for k in positions) / len(positions) if positions else 0 for axis in ("x", "y")}
    replaced = [before.nodes[match["nodes"][n["var"]]] for n in rule["left"]["nodes"] if n["var"] not in right_nodes]
    for key in gone_nodes:
        graph.nodes.pop(key, None)
    for old in rule["left"]["nodes"]:
        new = right_nodes.get(old["var"])
        if new is None:
            continue
        node = graph.nodes[match["nodes"][old["var"]]]
        if new.get("kind") is not None:
            node["kind"] = new["kind"]
        removed = {p["id"] for p in old["ports"]} - {p["id"] for p in new["ports"]}
        node["ports"] = [p for p in node["ports"] if p["id"] not in removed]
        for wanted in new["ports"]:
            port = next((p for p in node["ports"] if p["id"] == wanted["id"]), None)
            if port is None:
                node["ports"].append(created_port(wanted))
            else:
                port.update({field: wanted[field] for field in ("kind", "direction") if wanted.get(field) is not None})
    nodes = {var: key for var, key in match["nodes"].items() if var in right_nodes}
    edges = {var: key for var, key in match["edges"].items() if var in right_edges}
    reuse(graph, rule, match, before, values, nodes, edges)
    reused = (set(nodes) | set(edges)) - set(match["nodes"]) - set(match["edges"])

    def fresh(var, used):
        counter[0] += 1
        while f"{var}-{counter[0]}" in used:
            counter[0] += 1
        return f"{var}-{counter[0]}"

    for index, new in enumerate(n for n in rule["right"]["nodes"] if n["var"] not in left_nodes):
        if new["var"] in nodes:
            continue
        key = nodes[new["var"]] = fresh(new["var"], graph.nodes)
        if index < len(replaced):
            x, y, width, height = (replaced[index][f] for f in ("x", "y", "width", "height"))
        else:
            x, y, width, height = mean["x"] + 80 * (index - len(replaced) + 1), mean["y"] + 80, 0, 0
        graph.nodes[key] = {"id": key, "kind": new.get("kind") or "", "name": "", "x": x, "y": y, "width": width, "height": height,
                            "ports": [created_port(p) for p in new["ports"]], "properties": {}}
    for new in rule["right"]["edges"]:
        var = new["var"]
        if var in reused:
            continue
        ends = endpoints(rule, match, before, var, nodes)
        if var not in left_edges:
            key = edges[var] = fresh(var, graph.edges)
            graph.edges[key] = {"id": key, "kind": new.get("kind") or "", **ends, "properties": {}}
            continue
        edge = graph.edges[edges[var]]
        same = (edge["source"], edge["target"]) == (ends["source"], ends["target"])
        swapped = not new["directed"] and (edge["source"], edge["target"]) == (ends["target"], ends["source"])
        if not (same or swapped):
            edge.update(ends)
        if new.get("kind") is not None:
            edge["kind"] = new["kind"]
    for var, entries in values.items():
        if var not in reused:
            is_node = var in nodes
            assign(graph.nodes[nodes[var]] if is_node else graph.edges[edges[var]], is_node, entries, warned)


def attempt(working, before, rule, match, bindings, counter, warned):
    """🧪️ The graph and counter after `match`, or None when nothing would change."""
    result, next_counter = working.copy(), list(counter)
    rewrite(result, before, rule, match, bindings, next_counter, warned)
    return None if text(result.data()) == text(working.data()) else (result, next_counter)


def run(case):
    """🏃️ The one result the settled canonical order allows."""
    rule, bindings = case["rule"], case["bindings"]
    mode, limits = rule["strategy"]["mode"], rule["strategy"]["limits"]
    start = Graph(case["graph"])
    trace, warned = [], set()

    def done(graph, outcome):
        warnings = [{"code": "invalid-field-value", "element": rule["assignments"][i]["var"], "severity": "warning"} for i in sorted(warned)]
        return {"outcome": outcome, "steps": len(trace), "stepMatches": trace, "warnings": warnings, "graph": graph.data()}

    def oversized(result, current):
        return len(result) > limits["elements"] and len(result) > len(current)

    if case.get("cancelBeforeAdvance"):
        return done(start, {"kind": "cancelled"})
    if mode == "exhaustive":
        fields = observed_fields(rule)
        state = lambda g: (lambda i: (labels(i), i))(g.incidence(fields))
        graph, history, counter = start, [state(start)], [0]
        while True:
            for match in matches(graph, rule, bindings):
                step = attempt(graph, graph, rule, match, bindings, counter, warned)
                if step:
                    break
            else:
                return done(graph, {"kind": "converged"})
            if len(trace) >= limits["steps"]:
                return done(graph, {"kind": "step-limit"})
            if oversized(step[0], graph):
                return done(graph, {"kind": "size-limit"})
            graph, counter = step
            trace.append([match])
            now = state(graph)
            repeat = next((j for j in range(len(history) - 1, -1, -1) if isomorphic(history[j], now)), None)
            if repeat is not None:
                return done(graph, {"kind": "cycle", "start": repeat, "period": len(trace) - repeat})
            history.append(now)
    found = matches(start, rule, bindings)
    selected = case.get("selected") if mode == "once" else None
    if selected is not None:
        if text(selected) not in {text(m) for m in found}:
            return done(start, {"kind": "refused", "code": "selected-match-invalid"})
        found = [selected]
    if mode == "all" and len(found) > limits["matches"]:
        return done(start, {"kind": "match-limit"})
    working, counter, kept, used = start, [0], [], set()
    for match in found:
        elements = {("n", k) for k in match["nodes"].values()} | {("e", k) for k in match["edges"].values()}
        if elements & used:
            continue
        step = attempt(working, start, rule, match, bindings, counter, warned)
        if step:
            working, counter = step
            kept.append(match)
            used |= elements
            if mode == "once":
                break
    if not kept:
        return done(start, {"kind": "converged"})
    if oversized(working, start):
        return done(start, {"kind": "size-limit"})
    trace.append(kept)
    return done(working, {"kind": "converged"})


def walk(tree):
    if isinstance(tree, list):
        for item in tree:
            yield from walk(item)
    elif isinstance(tree, dict):
        yield tree
        for item in tree.values():
            yield from walk(item)


def diagnostics(case):
    """🩺️ The diagnostics table of the engine README."""
    rule = case["rule"]
    found = set()
    report = lambda code, element: found.add((code, element))
    sides = {}
    for name in ("left", "right"):
        nodes, edges = rule[name]["nodes"], rule[name]["edges"]
        declared = [x["var"] for x in nodes + edges]
        sides[name] = set(declared)
        for var in {v for v in declared if declared.count(v) > 1}:
            report("duplicate-variable", var)
        ports = {n["var"]: [p["id"] for p in n["ports"]] for n in nodes}
        for var, ids in ports.items():
            if len(set(ids)) != len(ids):
                report("duplicate-port", var)
        for edge in edges:
            for end in (edge["source"], edge["target"]):
                if end["node"] not in ports:
                    report("unknown-node", edge["var"])
                elif end.get("port") is not None and end["port"] not in ports[end["node"]]:
                    report("unknown-port", edge["var"])
    left, right = sides["left"], sides["right"]
    for tree in walk([rule.get("condition"), [a["value"] for a in rule["assignments"]]]):
        if set(tree) == {"parameter"} and tree["parameter"] not in case["bindings"]:
            report("unbound-parameter", tree["parameter"])
        for tag in ("property", "degree"):
            if set(tree) == {tag} and tree[tag]["var"] not in left:
                report("unbound-variable", tree[tag]["var"])
    for a in rule["assignments"]:
        if a["var"] not in left | right:
            report("unbound-variable", a["var"])
        elif a["var"] not in right:
            report("assignment-to-deleted", a["var"])
        if a["property"] in ("id", "kind"):
            report("read-only-property", a["var"])
    for x in rule["right"]["nodes"] + rule["right"]["edges"]:
        if x["var"] not in left:
            if x.get("kind") is None:
                report("kind-missing", x["var"])
            if x["ensure"] and "ports" in x and x.get("kind") is None and not x["ports"] and x["var"] not in {a["var"] for a in rule["assignments"]}:
                report("unconstrained-ensure", x["var"])
    return [{"code": code, "element": element, "severity": "warning" if code in WARNINGS else "error"} for code, element in sorted(found, key=lambda entry: (entry[0], entry[1] or ""))]

def partial_sizes(graph, rule):
    """📏️ Variable subsets that embed, largest first; an edge needs both of its ends."""
    left, injective = rule["left"], rule["strategy"]["injective"]
    nodes, edges = by_var(left["nodes"]), by_var(left["edges"])
    variables = sorted(nodes) + sorted(edges)
    for size in range(len(variables), -1, -1):
        found = []
        for chosen in itertools.combinations(variables, size):
            if any(v in edges and not {edges[v]["source"]["node"], edges[v]["target"]["node"]} <= set(chosen) for v in chosen):
                continue
            if next(embeddings(graph, {v: [nodes[v]] for v in chosen if v in nodes}, {v: [edges[v]] for v in chosen if v in edges}, injective), None) is not None:
                found.append(set(chosen))
        if found:
            return size, sorted(set(variables) - set.intersection(*found))
    return 0, []


def explain(graph, rule, bindings):
    """🕵️ Why there is no match, by the staged reading of A31."""
    left = rule["left"]
    size, missing = partial_sizes(graph, rule)

    def answer(reason, elements=None, **more):
        return {"reason": reason, "elementOneOf": missing if elements is None else elements, "maxPartialSize": size, **more}

    for patterns, pool in ((left["nodes"], graph.nodes), (left["edges"], graph.edges)):
        absent = sorted(p["var"] for p in patterns if p.get("kind") is not None and all(x["kind"] != p["kind"] for x in pool.values()))
        if absent:
            return answer("kindMissing", absent)
    unfit = [p for p in left["nodes"] if not any(node_fits(p, n) for n in graph.nodes.values())]
    if unfit:
        return answer("portMissing" if graph.nodes else "noCandidate", sorted(p["var"] for p in unfit))
    node_patterns = {n["var"]: [n] for n in left["nodes"]}
    edge_patterns = {e["var"]: [e] for e in left["edges"]}
    if next(embeddings(graph, node_patterns, edge_patterns, False), None) is None:
        return answer("notConnected")
    structural = list(embeddings(graph, node_patterns, edge_patterns, rule["strategy"]["injective"]))
    if not structural:
        return answer("notInjective")
    bare = {**rule, "strategy": {**rule["strategy"], "dangling": "delete"}}
    if all(identifies_kept_and_deleted(rule, match) for match in structural):
        return answer("dangling", [], partialOneOf=sorted(structural, key=text))
    allowed = matches(graph, {**bare, "condition": None}, bindings)
    if not allowed:
        for group in rule["forbidden"]:
            if not matches(graph, {**bare, "condition": None, "forbidden": [group]}, bindings):
                return answer("forbidden", [], group=group["group"], partialOneOf=sorted(structural, key=text))
        return answer("forbidden", [], group=None, partialOneOf=sorted(structural, key=text))
    accepted = matches(graph, bare, bindings)
    if not accepted:
        return answer("conditionFalse", [], partialOneOf=sorted(allowed, key=text))
    return answer("dangling", [], partialOneOf=sorted(accepted, key=text))


def expect(case):
    case = {**case, "rule": {**case["rule"], "strategy": {**DEFAULTS, **case["rule"]["strategy"]}}}
    reported = diagnostics(case)
    if any(d["severity"] == "error" for d in reported):
        return {"diagnostics": reported}
    graph, rule, bindings = Graph(case["graph"]), case["rule"], case["bindings"]
    found = matches(graph, rule, bindings)
    limit = rule["strategy"]["limits"]["matches"]
    return {
        **({"diagnostics": reported} if reported else {}),
        **({} if found else {"explanation": explain(graph, rule, bindings)}),
        "truncated": len(found) > limit,
        "matches": found[:limit],
        "result": run(case),
    }


def vectors(data):
    """🧾️ Recomputes the stored expression vectors."""
    if "vectors" in data:
        graph = Graph(data["graph"])
        return {**data, "vectors": [{**v, "value": evaluate(parse(v["text"]), graph, data["match"], data["bindings"])} for v in data["vectors"]]}
    if "limits" in data:
        return {"limits": DEFAULTS["limits"], "mode": DEFAULTS["mode"], "dangling": DEFAULTS["dangling"], "injective": DEFAULTS["injective"]}
    for entry in data["reject"]:
        try:
            parse(entry["text"])
        except SyntaxRefused:
            continue
        raise AssertionError(f"accepted {entry['why']}")
    return {**data, "accept": [{**v, "ast": parse(v["text"])} for v in data["accept"]]}


def judge(lines):
    """⚖️ Each line is a case with `actual: {matches?, outcome, steps, stepMatches?, graph}`; everything is exact."""
    failed, total = [], 0
    for line in lines:
        case = json.loads(line)
        actual, expected = case["actual"], case["expect"]
        total += 1
        result = expected["result"]
        good = all(text(actual[key]) == text(result[key]) for key in ("outcome", "steps"))
        graph = {sort: sorted(actual["graph"][sort], key=lambda x: x["id"]) for sort in ("nodes", "edges")}
        good = good and text(graph) == text(result["graph"])
        if "warnings" in actual:
            good = good and sorted(map(text, actual["warnings"])) == sorted(map(text, result["warnings"]))
        if "stepMatches" in actual:
            good = good and text(actual["stepMatches"]) == text(result["stepMatches"])
        if "matches" in actual:
            good = good and text(actual["matches"]) == text(expected["matches"])
        if not good:
            failed.append(case["name"])
    print(f"{total} judged, {len(failed)} mismatches {failed}")
    return 1 if failed else 0


def dump(path, data):
    path.write_text(json.dumps(data, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")


def main(argv):
    if "--judge" in argv:
        return judge(Path(argv[argv.index("--judge") + 1]).read_text(encoding="utf-8").splitlines())
    write = "--write" in argv
    paths, extra = sorted(CASES.glob("*.json")), sorted(EXPRESSIONS.glob("*.json"))
    failed = []
    for path in extra:
        data = json.loads(path.read_text(encoding="utf-8"))
        if write:
            dump(path, vectors(data))
        elif text(data) != text(vectors(data)):
            failed.append(path.name)
    for path in paths:
        case = json.loads(path.read_text(encoding="utf-8"))
        written = [(case["rule"].get("conditionText"), case["rule"].get("condition"))] + [(a["text"], a["value"]) for a in case["rule"]["assignments"]]
        if any(source is not None and text(parse(source)) != text(tree) for source, tree in written):
            failed.append(path.name)
        fresh = expect(case)
        if write:
            dump(path, {**case, "expect": fresh})
        elif text(case["expect"]) != text(fresh):
            failed.append(path.name)
    print(f"{len(paths)} cases {'written' if write else 'checked'}, {len(extra)} expression files, {len(failed)} mismatches {failed}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
