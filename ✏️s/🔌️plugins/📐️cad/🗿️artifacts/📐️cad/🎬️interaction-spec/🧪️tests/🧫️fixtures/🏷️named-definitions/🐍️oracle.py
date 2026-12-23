"""🐍️ Independent oracle: evaluates the definitions eagerly, in their listed order and in an empty variable scope, instead of on demand with a cache."""
import json
import math
import operator
import pathlib

BINOPS = {"+": operator.add, "*": operator.mul, ">": operator.gt}


class Undecodable(Exception):
    pass


def evaluate(expr, known, context, event, variables):
    def ev(e, v=variables):
        return evaluate(e, known, context, event, v)

    kind = expr["kind"]
    if kind == "definition":
        if expr["name"] not in known:
            raise Undecodable(expr["name"])
        return known[expr["name"]]
    if kind == "const":
        return expr["value"]
    if kind == "var":
        return variables.get(expr["name"])
    if kind == "path":
        current = {"context": context, "event": event}[expr["root"]]
        for segment in expr["segments"]:
            current = None if current is None else current.get(segment["name"])
        return current
    if kind == "binop":
        a, b = ev(expr["left"]), ev(expr["right"])
        return None if a is None or b is None else BINOPS[expr["operation"]](a, b)
    if kind == "call":
        a, b = map(ev, expr["args"])
        return {"add": lambda: [x + y for x, y in zip(a, b)]}[expr["function"]]()
    if kind == "let":
        scope = dict(variables)
        for binding in expr["bindings"]:
            scope[binding["name"]] = ev(binding["value"], scope)
        return ev(expr["in"], scope)
    if kind == "sequence":
        return [ev(expr["item"], dict(variables, **{expr["index"]: i})) for i in range(math.floor(ev(expr["count"])))]
    if kind == "list":
        return [ev(e) for e in expr["items"]]
    if kind == "if":
        return ev(expr["then"] if ev(expr["condition"]) else expr["else"])
    raise KeyError(kind)


def references(node):
    if isinstance(node, dict):
        if node.get("kind") == "definition":
            yield node["name"]
        for child in node.values():
            yield from references(child)
    elif isinstance(node, list):
        for child in node:
            yield from references(child)


def decode(definitions, expr):
    names = [d["name"] for d in definitions]
    if len(set(names)) != len(names):
        raise Undecodable("duplicate")
    for index, definition in enumerate(definitions):
        if not set(references(definition["value"])) <= set(names[:index]):
            raise Undecodable(definition["name"])
    if not set(references(expr)) <= set(names):
        raise Undecodable("unknown")


def run(case, expr, context):
    known = {}
    for definition in case["definitions"]:
        known[definition["name"]] = evaluate(definition["value"], known, context, case.get("event"), {})
    return evaluate(expr, known, context, case.get("event"), {})


def close(a, b, tolerance):
    if isinstance(a, list):
        return isinstance(b, list) and len(a) == len(b) and all(close(x, y, tolerance) for x, y in zip(a, b))
    if isinstance(a, dict):
        return isinstance(b, dict) and a.keys() == b.keys() and all(close(a[k], b[k], tolerance) for k in a)
    if isinstance(a, (int, float)):
        return isinstance(b, (int, float)) and math.isclose(a, b, rel_tol=tolerance, abs_tol=tolerance)
    return a == b


def main():
    fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf8"))
    for case in fixture["cases"]:
        expect, context = case["expect"], dict(case.get("context", {}))
        try:
            decode(case["definitions"], case.get("expr", case.get("effects")))
        except Undecodable:
            assert expect.get("decodeError"), case["name"]
            continue
        assert not expect.get("decodeError"), case["name"]
        if "effects" in case:
            for effect in case["effects"]:
                if effect.get("action") == "command.assignExtrusionDistance":
                    point = context.get("points", {}).get("distancePoint")
                    if point is not None:
                        context["distance"] = math.fsum((p - o) * d for p, o, d in zip(point, context.get("origin", [0, 0, 0]), context.get("direction", [0, 0, 1])))
                else:
                    context[effect["target"]["segments"][0]["name"]] = run(case, effect["value"], context)
            got, wanted = context, expect["context"]
        else:
            got, wanted = run(case, case["expr"], context), expect["value"]
        assert close(wanted, got, fixture["tolerance"]), (case["name"], got)
    print(f"{len(fixture['cases'])} cases agree")


if __name__ == "__main__":
    main()
