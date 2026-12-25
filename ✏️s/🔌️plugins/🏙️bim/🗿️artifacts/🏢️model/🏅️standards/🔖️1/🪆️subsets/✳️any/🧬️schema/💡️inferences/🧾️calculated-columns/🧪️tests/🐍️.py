"""🐍️ Oracle of the calculated columns: Python's `ast` (through the interpreter of the expression oracle) re-evaluates every row of `🧫️fixtures/📐️calculated` with its own dependency walk, totals and
collapsing, and compares with the committed expectation. A formula with no Python rendering is one Python's grammar has no code for: its error is taken from the fixture (conformance, not an oracle verdict).

Run with `python3 -I`; the third-party imports of the expression oracle that evaluation does not use are stubbed when absent.
"""
import importlib.util
import json
import math
import sys
import types
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = next(parent for parent in HERE.parents if (parent / "🧰️framework").is_dir())
UNITS = {"width": "length", "height": "length"}

for module, names in (("networkx", ()), ("jsonschema", ("Draft7Validator",)), ("referencing", ("Registry", "Resource"))):
    try:
        __import__(module)
    except ModuleNotFoundError:
        stub = types.ModuleType(module)
        for name in names:
            setattr(stub, name, None)
        sys.modules[module] = stub

spec = importlib.util.spec_from_file_location("expression_oracle", ROOT / "🧰️framework/🔨️modules/🧮️expression/🧪️tests/📜️conformance/🐍️.py")
expression = importlib.util.module_from_spec(spec)
spec.loader.exec_module(expression)


def printed(cell):
    if cell is None:
        return ""
    if isinstance(cell, str):
        return cell
    return f"{cell:.6f}".rstrip("0").rstrip(".")


def row_values(keys, cells, columns, expected_errors):
    env, missing = {}, set()
    for key, cell in zip(keys, cells):
        env["text:" + key] = ("text", printed(cell))
        if cell is None:
            missing.add(key)
        else:
            env[key] = ("text", cell) if isinstance(cell, str) else (UNITS.get(key, "number"), float(cell))
    formulas, results, taken = {}, {}, set(keys)
    for index, column in enumerate(columns):
        if column["name"] in taken:
            results[index] = {"error": "duplicate-name"}
            continue
        taken.add(column["name"])
        if column["python"] is None:
            results[index] = {"error": expected_errors[index]}
        else:
            formulas[column["name"]] = column["python"]
    edges = {name: {d for d in expression.dependencies(text) if d in formulas} for name, text in formulas.items()}

    def reaches(start):
        seen, stack = set(), list(edges[start])
        while stack:
            name = stack.pop()
            if name not in seen:
                seen.add(name)
                stack += edges[name]
        return seen

    errors = {name: "cycle" for name in formulas if name in reaches(name)}

    def solve(name):
        if name in errors or name in env:
            return
        for dependency in sorted(edges[name]):
            solve(dependency)
        if any(dependency in errors for dependency in edges[name]):
            errors[name] = "failed-dependency"
            return
        outcome = expression.run(formulas[name], {n: {"kind": k, "value": v} for n, (k, v) in env.items()})
        if "error" not in outcome:
            env[name] = (outcome["kind"], outcome["value"])
            return
        code = outcome["error"]["code"]
        if code == "unknown-parameter":
            names = expression.dependencies(formulas[name]) - set(env)
            if names & missing:
                code = "missing-value"
            elif names & {column["name"] for column in columns}:
                code = "failed-dependency"
        errors[name] = code

    for name in formulas:
        solve(name)
    for index, column in enumerate(columns):
        if index not in results:
            name = column["name"]
            results[index] = {"error": errors[name]} if name in errors else {"kind": env[name][0], "value": env[name][1]}
    return [results[index] for index in range(len(columns))]


def total(cells):
    cells = [cell for cell in cells if cell is not None]
    if any("error" in cell for cell in cells):
        return {"error": "total-of-errors"}
    if not cells:
        return None
    if any(cell["kind"] in ("text", "bool") for cell in cells):
        return {"error": "operand-kind"}
    if len({cell["kind"] for cell in cells}) > 1:
        return {"error": "mixed-kinds"}
    return {"kind": cells[0]["kind"], "value": math.fsum(cell["value"] for cell in cells)}


def summary(part, columns, fill):
    out = []
    for index, column in enumerate(columns):
        if part and column["total"]:
            out.append(total([row[index] for row in part]))
        elif part and fill and all(row[index] == part[0][index] for row in part):
            out.append(part[0][index])
        else:
            out.append(None)
    return out


def calculate(case):
    columns, table, collapsed = case["columns"], case["table"], case["collapsed"]
    lines = [row for row in (case["items"] or table) if row["kind"] == "item"]
    errors = [cell.get("error") if cell else None for cell in case["expected"][0]] if case["expected"] else []
    values = [row_values(case["keys"], row["cells"], columns, errors) for row in lines]
    parts = {}
    if collapsed is not None:
        for row, value in zip(lines, values):
            parts.setdefault(tuple(row["cells"][key] for key in collapsed), []).append(value)
    parts = list(parts.values())
    out, item, group, closed = [], 0, 0, []
    for row in table:
        if row["kind"] == "item":
            out.append(values[item])
            item += 1
        elif collapsed is not None:
            out.append(summary(parts[group], columns, True))
            group += 1
        else:
            begin = next((position for level, position in reversed(closed) if level <= row["level"]), 0)
            closed.append((row["level"], item))
            out.append(summary(values[begin:item], columns, False))
    if table and any(column["total"] for column in columns):
        out.append(summary(values, columns, False))
    return out


def same(expected, got):
    if expected is None or got is None:
        return expected is got
    if "error" in expected or "error" in got:
        return expected == got
    if expected["kind"] != got["kind"]:
        return False
    if isinstance(expected["value"], (str, bool)):
        return expected["value"] == got["value"]
    return math.isclose(expected["value"], got["value"], rel_tol=1e-9, abs_tol=1e-12)


def main():
    cases = json.loads((HERE / "🧫️fixtures/📐️calculated/🔣️.json").read_text(encoding="utf-8"))["cases"]
    failed = 0
    for case in cases:
        got = calculate(case)
        ok = len(got) == len(case["expected"]) and all(len(e) == len(g) and all(map(same, e, g)) for e, g in zip(case["expected"], got))
        failed += not ok
        print("ok  " if ok else "FAIL", case["name"], "" if ok else json.dumps(got, ensure_ascii=False))
    print(f"{len(cases) - failed}/{len(cases)}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
