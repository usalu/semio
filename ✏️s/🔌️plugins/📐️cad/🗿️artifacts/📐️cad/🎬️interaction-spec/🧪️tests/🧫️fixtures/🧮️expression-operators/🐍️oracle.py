"""🐍️ Independent oracle: recomputes every non-error case of the operator fixture with Python's `operator` module and `min`/`max`, and checks that every unknown operator is outside the closed operator sets."""
import json
import operator
import pathlib

BINOPS = {"==": operator.eq, "!=": operator.ne, ">": operator.gt, "<": operator.lt, ">=": operator.ge, "<=": operator.le, "+": operator.add, "-": operator.sub, "*": operator.mul, "/": operator.truediv}
FOLDS = {"min": min, "max": max}


def evaluate(expr):
    kind = expr["kind"]
    if kind == "const":
        return expr["value"]
    if kind == "binop":
        return BINOPS[expr["operation"]](evaluate(expr["left"]), evaluate(expr["right"]))
    if kind == "fold":
        return FOLDS[expr["operation"]](evaluate(arg) for arg in expr["args"])
    raise KeyError(kind)


def main():
    fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf8"))
    for case in fixture["cases"]:
        expect = case["expect"]
        if expect.get("decodeError"):
            assert case["expr"]["operation"] not in BINOPS and case["expr"]["operation"] not in FOLDS, case["name"]
        else:
            assert evaluate(case["expr"]) == expect["value"], case["name"]
    print(f"{len(fixture['cases'])} cases agree")


if __name__ == "__main__":
    main()
