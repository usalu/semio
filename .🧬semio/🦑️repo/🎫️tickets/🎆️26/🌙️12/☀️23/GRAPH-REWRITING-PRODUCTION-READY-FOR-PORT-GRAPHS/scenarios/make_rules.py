"""✍️ Writes the scenario rules in the persisted rule record form (rule-record.md) into rules/."""
import json
from pathlib import Path

OUT = Path(__file__).resolve().parent / "rules"
FOREST = "Hexagonal Cut Concrete Forest Left"


def port(i, kind=None):
    return {"id": i} | ({"kind": kind} if kind else {})


def node(var, kind=None, role="preserve", ports=(), group=None):
    ports = [p if isinstance(p, dict) else port(p) for p in ports]
    return {"var": var} | ({"kind": kind} if kind else {}) | {"role": role} | ({"group": group} if group else {}) | {"ensure": False, "ports": ports}


def end(spec):
    var, _, p = spec.partition(".")
    return {"node": var} | ({"port": p} if p else {})


def edge(var, source, target, role="preserve", group=None, directed=True):
    return {"var": var, "role": role} | ({"group": group} if group else {}) | {"ensure": False, "directed": directed, "source": end(source), "target": end(target)}


def busy(x, f, at, group):
    """A forbidden group saying: no edge in either direction touches the handle `at`."""
    return [node(x, role="forbid", group=group)], [edge(f, at, x, "forbid", group, directed=False)]


def rule(nodes, edges=(), mode="once", condition=None, assign=(), parameters=(), dangling="delete", steps=1000, elements=16384):
    body = {"nodes": sorted(nodes, key=lambda n: n["var"]), "edges": sorted(edges, key=lambda e: e["var"])}
    body |= {"condition": condition} if condition else {}
    body["assignments"] = [{"var": v, "property": p, "expression": x} for v, p, x in sorted(assign)]
    body["parameters"] = [{"name": n, "kind": k, "default": d} for n, k, d in sorted(parameters)]
    body["strategy"] = {"mode": mode, "dangling": dangling, "injective": True, "limits": {"steps": steps, "elements": elements, "matches": 4096}}
    return body


def rules():
    x, f = busy("x", "f", "s.v0", "busy")
    sprout_nodes = [node("s", FOREST, ports=["v0"]), node("m", FOREST, "create", ["v1"])] + x
    sprout_edges = [edge("link", "s.v0", "m.v1", "create")] + f
    left, lf = busy("x", "f", "s.v7", "busyLeft")
    right, rf = busy("y", "g", "s.v9", "busyRight")
    slot, sf = busy("x", "f", "t.sl0_d0", "docked")
    return {
        "01-forest-sprout": rule(sprout_nodes, sprout_edges),
        "02-forest-vine": rule(sprout_nodes, sprout_edges, "exhaustive", steps=25, elements=64),
        "03-forest-taper": rule(
            [node("s", FOREST, ports=["v0"]), node("m", FOREST, "create", ["v0", "v1"])] + x, sprout_edges, "exhaustive",
            condition="s.radius > $minimum", assign=[("m", "radius", "max(s.radius - $shrink, $minimum)")],
            parameters=[("minimum", "number", 12), ("shrink", "number", 4)]),
        "04-forest-crown": rule(
            [node("s", FOREST, ports=["v7", "v9"]), node("a", FOREST, "create", ["v8"]), node("b", FOREST, "create", ["v8"])] + left + right,
            [edge("l", "s.v7", "a.v8", "create"), edge("r", "s.v9", "b.v8", "create")] + lf + rf,
            assign=[("a", "x", "s.x - $spread"), ("a", "y", "s.y - $spread"), ("b", "x", "s.x + $spread"), ("b", "y", "s.y - $spread")],
            parameters=[("spread", "number", 60)]),
        "05-tower-replace-capsule": replace("sl0_d0", "Capsule Backslash", "Capsule J"),
        "06-tower-remove-capsule-p": rule([node("c", "Capsule P", "delete")], mode="all"),
        "07-tower-prune-leaves": rule([node("p"), node("c", role="delete")], [edge("e", "p", "c", "delete")], "all", condition="degree(c) = 1"),
        "08-tower-insert-storey": rule(
            [node("a", "Tambour", ports=["t"]), node("b", "Tambour", ports=["b"]), node("m", "Tambour", "create", ["b", "t"])],
            [edge("e", "a.t", "b.b", "delete"), edge("low", "a.t", "m.b", "create"), edge("up", "m.t", "b.b", "create")],
            condition="a.y - b.y > $gap",
            assign=[("m", "x", "a.x"), ("m", "y", "round((a.y + b.y) / 2)"), ("m", "name", "a.name + '+'"), ("m", "iconKind", "'tambour'")],
            parameters=[("gap", "number", 100)]),
        "09-tower-undock-slot": rule(
            [node("t", "Tambour", ports=["sl0_d0"]), node("c", role="delete")], [edge("e", "t.sl0_d0", "c", "delete")], "all"),
        "10-tower-refill-slot": rule(
            [node("t", "Tambour", ports=["sl0_d0"]), node("c", "Capsule Backslash", "create", ["link"])] + slot,
            [edge("dock", "t.sl0_d0", "c.link", "create")] + sf, "exhaustive"),
        "11-tower-shift-kind": rule(
            [node("c")], mode="all", condition="startsWith(c.kind, $prefix)", assign=[("c", "x", "c.x + $offset")],
            parameters=[("prefix", "string", "Capsule J"), ("offset", "number", 40)]),
    }


def replace(slot, old, new):
    """Replaces the capsule docked at one tambour slot: the record holds one kind per element, so the node is deleted and created."""
    return rule(
        [node("t", "Tambour", ports=[slot]), node("c", old, "delete", ["link"]), node("n", new, "create", ["link"])],
        [edge("e", f"t.{slot}", "c.link", "delete"), edge("g", f"t.{slot}", "n.link", "create")],
        "all", assign=[("n", "name", "c.name")])


def proposed():
    """Needs the record extension `newKind` of findings.md; not loadable by the current record."""
    body = rule([node("c", "Capsule J")], mode="all", assign=[("c", "iconKind", "'capsule_L'")])
    body["nodes"][0] |= {"newKind": "Capsule L"}
    return body


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    (OUT / "proposed").mkdir(exist_ok=True)
    for name, body in (rules() | {"proposed/retype-j-to-l": proposed()}).items():
        (OUT / f"{name}.json").write_text(json.dumps(body, ensure_ascii=False, indent=1) + "\n")
