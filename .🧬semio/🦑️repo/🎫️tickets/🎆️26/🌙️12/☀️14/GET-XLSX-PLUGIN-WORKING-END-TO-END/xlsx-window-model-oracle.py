"""📐 Third-party oracle for the XLSX window-model journey: openpyxl reads a workbook the editor saved and checks it against the journey's expectation.

Usage: python -I xlsx-window-model-oracle.py <workbook.xlsx> <expectation.json>
  uv run --no-project --with openpyxl python -I xlsx-window-model-oracle.py <workbook.xlsx> <expectation.json>

Expectation keys (all optional except sheetNames):
  sheetNames  worksheet names in workbook order
  cells       {"Sheet!A1": value}; numbers compare numerically, text and booleans by type and equality, formulas keep "="
  cached      {"Sheet!A1": value}; the stored result of a formula cell
  numberFormats {"Sheet!A1": format code}
  exactSheets ["Sheet"]; no cell outside `cells` and `arrays` holds a value
  empty       ["Sheet!A1"]; the cell holds no value
  arrays      [{"sheet", "ref", "formula", "cached"}]; the anchor holds an array formula over `ref` with the formula text
              (leading "=" ignored); `cached` is checked only when the file stores cached values for the range

  contains    {"Sheet!A1": text}; the stored formula or value contains the text
  dates       {"Sheet!A1": "YYYY-MM-DD"}; the stored result of a date formatted cell
  columnWidths {"Sheet!B": characters}, within one character
  hiddenColumns {"Sheet": ["B"]}, hiddenRows {"Sheet": [3]}: exactly these are hidden
  freeze      {"Sheet": "A2" or null}
  merged      {"Sheet": ["A1:B1"]}: exactly these
  styles      {"Sheet!A1": {bold, italic, fill: "FFFF00", border: "thin"}}
  tables      {"Sheet": {name: range}}, autoFilter {"Sheet": range or null}
  comments    {"Sheet!A1": text}, links {"Sheet!A1": target}
  conditional {"Sheet": [{range, type, operator, formula}]}, validations {"Sheet": [{range, type, formula1}]}
  protected   ["Sheet"]

A `.csv` file is read with the csv module instead: {"rows": [[text]], "separator": ","}.

Prints the facts as JSON and exits 1 when anything disagrees.
https://openpyxl.readthedocs.io/en/stable/worksheet_properties.html
"""
import csv
import json
import re
import sys
import zipfile

import openpyxl
from openpyxl.utils import range_boundaries, get_column_letter
from openpyxl.worksheet.formula import ArrayFormula


def same(actual, wanted):
    """Numbers compare numerically (1 equals 1.0), everything else by type and equality."""
    if isinstance(wanted, (int, float)) and not isinstance(wanted, bool):
        return isinstance(actual, (int, float)) and not isinstance(actual, bool) and abs(float(actual) - float(wanted)) < 1e-9
    return type(actual) is type(wanted) and actual == wanted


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


def hidden_columns(sheet):
    """Letters of every hidden column; openpyxl keeps one entry per `<col>` span."""
    return [get_column_letter(column) for entry in sheet.column_dimensions.values() if entry.hidden for column in range(entry.min, entry.max + 1)]


def column_width(sheet, letter):
    """The width of the `<col>` span holding `letter`, or None."""
    column = range_boundaries(f"{letter}1")[0]
    return next((entry.width for entry in sheet.column_dimensions.values() if entry.min is not None and entry.min <= column <= entry.max), None)


def presentation(formulas, values, expected, problems):
    """Everything a workbook holds beside values: sizes, panes, styles, tables, filters, annotations, rules and protection."""
    def differ(key, actual, wanted):
        if actual != wanted:
            problems.append(f"{key}: {actual!r} != {wanted!r}")

    def at(key):
        sheet, address = key.rsplit("!", 1)
        return formulas[sheet], address

    for key, wanted in expected.get("contains", {}).items():
        sheet, address = at(key)
        if wanted not in str(sheet[address].value):
            problems.append(f"{key}: {sheet[address].value!r} does not contain {wanted!r}")
    for key, wanted in expected.get("dates", {}).items():
        sheet, address = key.rsplit("!", 1)
        stored = values[sheet][address].value
        differ(f"{key} date", stored.date().isoformat() if hasattr(stored, "date") else stored, wanted)
    for key, wanted in expected.get("columnWidths", {}).items():
        sheet, letter = at(key)
        width = column_width(sheet, letter)
        if width is None or abs(width - wanted) > 1:
            problems.append(f"{key}: column width {width!r} != {wanted!r}")
    for name, wanted in expected.get("hiddenColumns", {}).items():
        differ(f"{name} hidden columns", sorted(hidden_columns(formulas[name])), sorted(wanted))
    for name, wanted in expected.get("hiddenRows", {}).items():
        differ(f"{name} hidden rows", sorted(row for row, entry in formulas[name].row_dimensions.items() if entry.hidden), sorted(wanted))
    for name, wanted in expected.get("freeze", {}).items():
        differ(f"{name} frozen panes", formulas[name].freeze_panes, wanted)
    for name, wanted in expected.get("merged", {}).items():
        differ(f"{name} merged cells", sorted(str(area) for area in formulas[name].merged_cells.ranges), sorted(wanted))
    for key, wanted in expected.get("styles", {}).items():
        sheet, address = at(key)
        cell = sheet[address]
        for field, value in wanted.items():
            if field == "fill":
                color = cell.fill.fgColor.rgb if cell.fill.patternType == "solid" else None
                differ(f"{key} fill", color[-6:] if isinstance(color, str) else color, value)
            elif field == "border":
                differ(f"{key} borders", [getattr(cell.border, side).style for side in ("left", "right", "top", "bottom")], [value] * 4)
            else:
                differ(f"{key} {field}", bool(getattr(cell.font, "b" if field == "bold" else "i")), value)
    for name, wanted in expected.get("tables", {}).items():
        differ(f"{name} tables", {table: formulas[name].tables[table].ref for table in formulas[name].tables}, wanted)
    for name, wanted in expected.get("autoFilter", {}).items():
        differ(f"{name} autofilter", formulas[name].auto_filter.ref, wanted)
    for key, wanted in expected.get("comments", {}).items():
        sheet, address = at(key)
        differ(f"{key} comment", sheet[address].comment.text if sheet[address].comment else None, wanted)
    for key, wanted in expected.get("links", {}).items():
        sheet, address = at(key)
        differ(f"{key} link", sheet[address].hyperlink.target if sheet[address].hyperlink else None, wanted)
    for name, wanted in expected.get("conditional", {}).items():
        found = [{"range": str(block.sqref), "type": rule.type, "operator": rule.operator, "formula": list(rule.formula)} for block in formulas[name].conditional_formatting for rule in block.rules]
        differ(f"{name} conditional formats", [{field: rule[field] for field in entry} for rule, entry in zip(found, wanted)] if len(found) == len(wanted) else found, wanted)
    for name, wanted in expected.get("validations", {}).items():
        found = [{"range": str(rule.sqref), "type": rule.type, "formula1": rule.formula1} for rule in formulas[name].data_validations.dataValidation]
        differ(f"{name} validations", [{field: rule[field] for field in entry} for rule, entry in zip(found, wanted)] if len(found) == len(wanted) else found, wanted)
    for name in expected.get("protected", []):
        differ(f"{name} protection", bool(formulas[name].protection.sheet), True)


def delimited(path, expected):
    """A delimited export as the csv module reads it."""
    with open(path, encoding="utf-8-sig", newline="") as handle:
        rows = list(csv.reader(handle, delimiter=expected["separator"]))
    print(json.dumps({"file": path, "rows": rows}, ensure_ascii=False))
    return 0 if rows == expected["rows"] else 1


def main(path, expectation_path):
    expected = json.load(open(expectation_path, encoding="utf-8"))
    if path.endswith(".csv"):
        return delimited(path, expected)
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

    for key, wanted in expected.get("cached", {}).items():
        sheet, address = key.rsplit("!", 1)
        actual = values[sheet][address].value if sheet in values.sheetnames else None
        if not same(actual, wanted):
            problems.append(f"{key}: cached {actual!r} != {wanted!r}")

    for key, wanted in expected.get("numberFormats", {}).items():
        sheet, address = key.rsplit("!", 1)
        actual = formulas[sheet][address].number_format if sheet in formulas.sheetnames else None
        if actual != wanted:
            problems.append(f"{key}: number format {actual!r} != {wanted!r}")

    for sheet in expected.get("exactSheets", []):
        listed = {key.rsplit("!", 1)[1] for key in expected.get("cells", {}) if key.rsplit("!", 1)[0] == sheet}
        listed |= {address for array in expected.get("arrays", []) if array["sheet"] == sheet for address in addresses(array["ref"])}
        rows = formulas[sheet].iter_rows() if sheet in formulas.sheetnames else []
        stray = [cell.coordinate for row in rows for cell in row if cell.value is not None and cell.coordinate not in listed]
        if stray:
            problems.append(f"{sheet}: unexpected values in {stray[:12]} ({len(stray)} cells)")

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

    presentation(formulas, values, expected, problems)

    facts["problems"] = problems
    print(json.dumps(facts, default=str, ensure_ascii=False))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
