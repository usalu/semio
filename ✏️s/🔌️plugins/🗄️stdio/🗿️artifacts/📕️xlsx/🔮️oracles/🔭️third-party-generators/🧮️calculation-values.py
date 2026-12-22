"""🧮️ Replayable third-party check of the VALUE, SUBTOTAL and PIVOTBY fixtures of `s.stdio.xlsx@ecma-376/🧱️base` calculation.

Every committed formula is tokenized by `openpyxl.formula.Tokenizer`; `pandas` and `numpy` re-derive the committed results. Nothing here imports this repository's
calculator. `VALUE` of a logical is not re-derived: no consulted specification defines it.

  /Users/ueli/Documents/semio/.venv/bin/python <this file> verify
"""

import json
import math
import sys
from pathlib import Path

import numpy
import pandas
from openpyxl.formula import Tokenizer
from openpyxl.formula.tokenizer import Token

BASE = Path(__file__).resolve().parents[2] / "🏅️standards" / "🔖️ecma-376" / "🪆️subsets" / "🧱️base"
CALCULATION = BASE / "🧬️schema" / "🧮️calculation"
VALUES = CALCULATION / "🔤️text" / "value-number-fixture.json"
SUBTOTALS = CALCULATION / "📈️statistics" / "subtotal-scalar-fixture.json"
PIVOTS = BASE / "🧪️tests" / "🧫️fixtures" / "🧮️formula-recalculation" / "🧮️pivotby.json"
SUBTOTAL_KINDS = {1: numpy.mean, 9: numpy.sum, 101: numpy.mean, 109: numpy.sum}
AGGREGATES = {"SUM": "sum", "COUNT": "count", "AVERAGE": "mean", "MIN": "min", "MAX": "max"}


def arguments(formula: str) -> list[list[Token]]:
    tokens = [token for token in Tokenizer("=" + formula).items if token.type != Token.WSPACE]
    result, current, depth = [], [], 0
    for token in tokens[1:-1]:
        if token.type == Token.SEP and token.subtype == Token.ARG and depth == 0:
            result.append(current)
            current = []
            continue
        depth += {Token.OPEN: 1, Token.CLOSE: -1}.get(token.subtype, 0)
        current.append(token)
    return [*result, current]


def literal(token: Token):
    if token.subtype == Token.TEXT:
        return token.value[1:-1].replace('""', '"')
    return float(token.value)


def operands(argument: list[Token]) -> list:
    values, sign = [], 1.0
    for token in argument:
        if token.type == Token.OP_PRE:
            sign = -sign if token.value == "-" else sign
        elif token.type == Token.OPERAND:
            value = literal(token)
            values.append(value if isinstance(value, str) else sign * value)
            sign = 1.0
    return values


def value_of(argument: list[Token]):
    text = operands(argument)[0]
    if not isinstance(text, str):
        return text
    text = text.strip(" ")
    if not text:
        return "#VALUE!"
    scale = 100.0 if text.endswith("%") else 1.0
    return float(pandas.to_numeric(text.removesuffix("%"))) / scale


def pivot(formula: str) -> list:
    parts = arguments(formula)
    function = parts[3][0].value.upper()
    row_order = operands(parts[6])[0] if parts[6] else 1.0
    column_order = operands(parts[8])[0] if len(parts) > 8 and parts[8] else 1.0
    frame = pandas.DataFrame({"row": operands(parts[0]), "column": operands(parts[1]), "value": operands(parts[2])})
    table = frame.pivot_table(index="row", columns="column", values="value", aggfunc=AGGREGATES[function])
    table = table.sort_index(axis=0, ascending=row_order > 0).sort_index(axis=1, ascending=column_order > 0)
    cell = lambda number: "" if pandas.isna(number) else float(number)
    return [["", *table.columns], *[[name, *map(cell, values)] for name, values in zip(table.index, table.to_numpy())]]


def agree(actual, expected) -> bool:
    if isinstance(expected, str) or isinstance(actual, str):
        return actual == expected
    return math.isclose(actual, expected, rel_tol=1e-12, abs_tol=1e-12)


def verify() -> None:
    for case in json.loads(VALUES.read_text(encoding="utf-8"))["cases"]:
        argument = arguments(case["formula"])[0]
        if argument[0].type == Token.FUNC:
            print(f"[value] {case['formula']}: not re-derived")
            continue
        actual = value_of(argument)
        assert agree(actual, case["expected"]), f"{case['formula']}: derived {actual!r}"
        print(f"[value] {case['formula']} = {actual!r}")
    for case in json.loads(SUBTOTALS.read_text(encoding="utf-8"))["cases"]:
        kind, *rest = arguments(case["formula"])
        actual = float(SUBTOTAL_KINDS[int(operands(kind)[0])]([number for argument in rest for number in operands(argument)]))
        assert agree(actual, case["expected"]), f"{case['formula']}: derived {actual!r}"
        print(f"[subtotal] {case['formula']} = {actual!r}")
    for case in json.loads(PIVOTS.read_text(encoding="utf-8"))["arrays"]:
        actual = pivot(case["formula"])
        expected = case["result"]
        assert len(actual) == len(expected) and all(len(a) == len(e) and all(map(agree, a, e)) for a, e in zip(actual, expected)), f"{case['formula']}: derived {actual!r}"
        print(f"[pivotby] {case['formula']}: {len(actual)}x{len(actual[0])}")
    print("VALUE, SUBTOTAL and PIVOTBY fixtures replay")


if __name__ == "__main__":
    if sys.argv[1:] != ["verify"]:
        raise SystemExit(__doc__)
    verify()
