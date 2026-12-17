"""🧮️ Replayable third-party check of the general-expression chain fixture of `s.stdio.xlsx@ecma-376/🧱️base` calculation.

For every case of `🧮️calculation/🧪️tests/🔬️unit/general-chain.json` the chain workbook is written by `openpyxl`, read back by `openpyxl`, and every stored formula
is tokenized by `openpyxl.formula.Tokenizer`. The committed `expectedFirst` and `expectedLast` are then re-derived by plain Python arithmetic from the case's `python`
step; nothing here imports this repository's calculator.

  /Users/ueli/Documents/semio/.venv/bin/python <this file> verify
"""

import io
import json
import sys
from pathlib import Path

import openpyxl
from openpyxl.formula import Tokenizer

ARTIFACT = Path(__file__).resolve().parents[2]
FIXTURE = ARTIFACT / "🏅️standards" / "🔖️ecma-376" / "🪆️subsets" / "🧱️base" / "🧬️schema" / "🧮️calculation" / "🧪️tests" / "🔬️unit" / "general-chain.json"
ERRORS = {"1/0": "#DIV/0!"}


def build(case: dict, count: int, seed: float) -> bytes:
    workbook = openpyxl.Workbook()
    sheet = workbook.active
    sheet.title = "Sheet"
    for row in range(1, count + 1):
        sheet.cell(row=row, column=1, value="=" + case["template"].replace("{next}", str(row + 1)).replace("{row}", str(row)))
        if "columnB" in case:
            sheet.cell(row=row, column=2, value=case["columnB"])
    seeded = case.get("seedFormula")
    sheet.cell(row=count + 1, column=1, value=("=" + seeded) if seeded else seed)
    buffer = io.BytesIO()
    workbook.save(buffer)
    return buffer.getvalue()


def derive(case: dict, count: int, seed: float, increment: float):
    if "seedFormula" in case:
        return ERRORS[case["seedFormula"]]
    value = seed
    scope = {"abs": abs, "max": max, "min": min, "round": lambda number: int(number + 0.5) if number >= 0 else -int(-number + 0.5)}
    step = compile(case["python"], case["id"], "eval")
    for _ in range(count):
        value = eval(step, {"__builtins__": {}}, {**scope, "x": value, "d": increment, "b": case.get("columnB", 0)})
    return value


def verify() -> None:
    law = json.loads(FIXTURE.read_text(encoding="utf-8"))
    count, seed, increment = law["formulas"], law["seed"], law["increment"]
    for case in law["cases"]:
        loaded = openpyxl.load_workbook(io.BytesIO(build(case, count, seed)))["Sheet"]
        for row in range(1, count + 1):
            text = loaded.cell(row=row, column=1).value
            expected = "=" + case["template"].replace("{next}", str(row + 1)).replace("{row}", str(row))
            assert text == expected, f"{case['id']} row {row}: {text!r} != {expected!r}"
        assert Tokenizer(loaded.cell(row=1, column=1).value).items, f"{case['id']}: the formula does not tokenize"
        last = derive(case, count, seed, increment)
        assert last == case["expectedFirst"], f"{case['id']}: derived {last!r}, fixture {case['expectedFirst']!r}"
        last_row = derive(case, 1, seed, increment)
        assert last_row == case["expectedLast"], f"{case['id']}: last row {last_row!r}, fixture {case['expectedLast']!r}"
        print(f"[general-chain] {case['id']}: openpyxl replays {count} formulas; first {last!r}")
    print("every general-expression chain replays")


if __name__ == "__main__":
    if sys.argv[1:] != ["verify"]:
        raise SystemExit(__doc__)
    verify()
