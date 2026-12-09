"""📐 Third-party oracle for the XLSX window-model journey: openpyxl reads a workbook the editor saved and checks it against the journey's expectation.

Usage: python -I xlsx-window-model-oracle.py <workbook.xlsx> <expectation.json>
  uv run --no-project --with openpyxl python -I xlsx-window-model-oracle.py <workbook.xlsx> <expectation.json>

Expectation keys (all optional except sheetNames):
  sheetNames  worksheet names in workbook order
  cells       {"Sheet!A1": value}; numbers compare numerically, text by equality
  empty       ["Sheet!A1"]; the cell holds no value
  arrays      [{"sheet", "ref", "formula", "cached"}]; the anchor holds an array formula over `ref` with the formula text
              (leading "=" ignored); `cached` is checked only when the file stores cached values for the range

Prints the facts as JSON and exits 1 when anything disagrees.
https://openpyxl.readthedocs.io/en/stable/worksheet_properties.html
"""
import json
import re
import sys
import zipfile

import openpyxl
from openpyxl.utils import range_boundaries, get_column_letter
from openpyxl.worksheet.formula import ArrayFormula


def same(actual, wanted):
    """Numbers compare numerically (1 equals 1.0), everything else by equality."""
    if isinstance(wanted, (int, float)) and not isinstance(wanted, bool):
        return isinstance(actual, (int, float)) and not isinstance(actual, bool) and abs(float(actual) - float(wanted)) < 1e-9
    return actual == wanted


def addresses(ref):
    """Every cell address of a range, row by row."""
    left, top, right, bottom = range_boundaries(ref)
    return [f"{get_column_letter(column)}{row}" for row in range(top, bottom + 1) for column in range(left, right + 1)]


def raw_array_formulas(path):
    """Second reader that does not use openpyxl: every `<f t="array" ref=...>` of every worksheet part."""
    found = []
    with zipfile.ZipFile(path) as archive:
        for name in sorted(archive.namelist()):
            if re.fullmatch(r"xl/worksheets/[^/]+\.xml", name):
                for match in re.finditer(r"<(?:\w+:)?f\b([^>]*)>([^<]*)</(?:\w+:)?f>", archive.read(name).decode()):
                    attributes = dict(re.findall(r'(\w+)="([^"]*)"', match.group(1)))
                    if attributes.get("t") == "array":
                        found.append({"part": name, "ref": attributes.get("ref"), "text": match.group(2)})
    return found


def main(path, expectation_path):
    expected = json.load(open(expectation_path, encoding="utf-8"))
    formulas = openpyxl.load_workbook(path)
    values = openpyxl.load_workbook(path, data_only=True)
    facts = {"file": path, "sheetNames": formulas.sheetnames, "cells": {}, "arrays": [], "rawArrays": raw_array_formulas(path)}
    problems = []

    if facts["sheetNames"] != expected["sheetNames"]:
        problems.append(f"sheet names {facts['sheetNames']} != {expected['sheetNames']}")

    for key, wanted in expected.get("cells", {}).items():
        sheet, address = key.rsplit("!", 1)
        if sheet not in formulas.sheetnames:
            problems.append(f"{key}: worksheet is missing")
            continue
        actual = formulas[sheet][address].value
        facts["cells"][key] = actual
        if not same(actual, wanted):
            problems.append(f"{key}: {actual!r} != {wanted!r}")

    for key in expected.get("empty", []):
        sheet, address = key.rsplit("!", 1)
        actual = formulas[sheet][address].value if sheet in formulas.sheetnames else None
        facts["cells"][key] = actual
        if actual is not None:
            problems.append(f"{key}: expected no value, found {actual!r}")

    for array in expected.get("arrays", []):
        sheet, ref = array["sheet"], array["ref"]
        anchor = ref.split(":")[0]
        cell = formulas[sheet][anchor].value if sheet in formulas.sheetnames else None
        record = {"sheet": sheet, "anchor": anchor, "isArrayFormula": isinstance(cell, ArrayFormula)}
        if isinstance(cell, ArrayFormula):
            record.update({"ref": cell.ref, "formula": cell.text})
            if cell.ref != ref:
                problems.append(f"{sheet}!{anchor}: array range {cell.ref} != {ref}")
            if cell.text.lstrip("=") != array["formula"].lstrip("="):
                problems.append(f"{sheet}!{anchor}: array formula {cell.text!r} != {array['formula']!r}")
            cached = [values[sheet][address].value for address in addresses(ref)]
            record["cached"] = cached
            if any(value is not None for value in cached) and "cached" in array:
                if not (len(cached) == len(array["cached"]) and all(same(a, w) for a, w in zip(cached, array["cached"]))):
                    problems.append(f"{sheet}!{ref}: cached values {cached} != {array['cached']}")
        else:
            problems.append(f"{sheet}!{anchor}: expected an array formula over {ref}, found {cell!r}")
        if not any(raw["ref"] == ref for raw in facts["rawArrays"]):
            problems.append(f"no <f t=\"array\" ref=\"{ref}\"> in any worksheet part")
        facts["arrays"].append(record)

    facts["problems"] = problems
    print(json.dumps(facts, default=str, ensure_ascii=False))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
