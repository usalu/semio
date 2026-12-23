"""🐍️ Independent oracle: recomputes the objects or the refusal of every construct commit with `math` and `cmath`."""
import cmath
import json
import math
import operator
import pathlib


def evaluate(expr, context, variables):
    def ev(e, v=variables):
        return evaluate(e, context, v)

    kind = expr["kind"]
    if kind == "const":
        return expr["value"]
    if kind == "var":
        return variables[expr["name"]]
    if kind == "path":
        current = context
        for segment in expr["segments"]:
            current = current.get(segment["name"]) if current is not None else None
        return current
    if kind == "vector":
        return [ev(expr[a]) for a in "xyz"]
    if kind == "list":
        return [ev(e) for e in expr["items"]]
    if kind == "object":
        return {k: ev(e) for k, e in expr["fields"].items()}
    if kind == "sequence":
        return [ev(expr["item"], {**variables, expr["index"]: i}) for i in range(ev(expr["count"]))]
    if kind == "binop":
        return {"*": operator.mul}[expr["operation"]](ev(expr["left"]), ev(expr["right"]))
    if kind == "call":
        a, b = (ev(x) for x in expr["args"])
        return {"distance": lambda: math.dist(a, b), "angle2d": lambda: cmath.phase(complex(b[0] - a[0], b[1] - a[1]))}[expr["function"]]()
    raise KeyError(kind)


def boxes(value, typology):
    if not value or any(min(box["extent"]) <= 1e-6 or box["extent"][0] + box.get("mitre", [0, 0])[1] - box.get("mitre", [0, 0])[0] <= 1e-6 for box in value):
        return None
    value = [{k: v for k, v in box.items() if k != "mitre" or any(v)} for box in value]
    return [{"yaw": 0, **({"typology": typology} if typology else {}), **box} for box in value]


def commit(case):
    action = case["operation"]["action"]
    params = {k: evaluate(e, case.get("context", {}), {}) for k, e in case["operation"]["params"].items()}
    if action == "construct.parts":
        objects = boxes(params["parts"], params["typology"])
        height = params.get("height")
        if objects and height is not None:
            objects = [{**box, "extent": [*box["extent"][:2], height]} for box in objects] if isinstance(height, (int, float)) and height > 1e-6 else None
        return {"accepted": False} if objects is None else {"accepted": True, "objects": objects, "attributes": params["attributes"]}
    known = params["hostId"] in [o["id"] for o in case["scene"]["objects"]]
    openings, objects = boxes(params["openings"], None), boxes(params["parts"], case["produces"])
    host = next((o for o in case["scene"]["objects"] if o["id"] == params["hostId"]), {})
    spans = lambda box: (box["origin"][0], box["origin"][0] + box["extent"][0], box["origin"][2], box["origin"][2] + box["extent"][2])
    cut = [(o["from"] * host["extent"][0], o["to"] * host["extent"][0], o["sill"] * host["extent"][2], o["head"] * host["extent"][2]) for o in host.get("openings", [])]
    taken = False
    for new in map(spans, openings or []):
        taken |= any(min(new[1], old[1]) - max(new[0], old[0]) > 1e-6 and min(new[3], old[3]) - max(new[2], old[2]) > 1e-6 for old in cut)
        cut.append(new)
    if not known or taken or (openings is None and objects is None):
        return {"accepted": False}
    return {"accepted": True, "hostId": params["hostId"], "openings": openings or [], "objects": objects or []}


def close(a, b, tolerance):
    if isinstance(a, dict):
        return isinstance(b, dict) and a.keys() == b.keys() and all(close(a[k], b[k], tolerance) for k in a)
    if isinstance(a, list):
        return isinstance(b, list) and len(a) == len(b) and all(close(x, y, tolerance) for x, y in zip(a, b))
    if isinstance(a, (int, float)) and not isinstance(a, bool):
        return isinstance(b, (int, float)) and math.isclose(a, b, rel_tol=tolerance, abs_tol=tolerance)
    return a == b


def main():
    fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf8"))
    for case in fixture["cases"]:
        got = commit(case)
        assert close(case["expect"], got, fixture["tolerance"]), (case["name"], got)
    print(f"{len(fixture['cases'])} cases agree")


if __name__ == "__main__":
    main()
