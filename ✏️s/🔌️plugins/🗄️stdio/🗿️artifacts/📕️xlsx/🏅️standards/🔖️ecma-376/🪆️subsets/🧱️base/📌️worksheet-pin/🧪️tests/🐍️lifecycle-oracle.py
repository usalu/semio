#!/usr/bin/env python3
"""🐍️ Independent openpyxl oracle for the navigator worksheet lifecycle fixture.

Recomputes every row plan and default name from the workbook order alone, then applies each fixture sequence to a real workbook
(save, reload) and compares sheet order and names. Run with the repo `.venv`: `.venv/bin/python <this file>`.
"""
import io
import json
import pathlib
import sys

import openpyxl

STEMS = {"en": "Sheet", "de": "Tabelle"}
fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔁️lifecycle.json").read_text(encoding="utf-8"))


def reload(workbook):
    buffer = io.BytesIO()
    workbook.save(buffer)
    return openpyxl.load_workbook(io.BytesIO(buffer.getvalue()))


def workbook_of(names):
    workbook = openpyxl.Workbook()
    workbook.remove(workbook.active)
    for name in names:
        workbook.create_sheet(name)
    return reload(workbook)


def expected_rows(names):
    return [{"name": name, "moveUp": position if position > 0 else None, "moveDown": position + 2 if position + 1 < len(names) else None, "remove": len(names) > 1} for position, name in enumerate(names)]


def expected_default(names, stem):
    taken = {name.lower() for name in names}
    number = len(names) + 1
    while f"{stem}{number}".lower() in taken:
        number += 1
    return f"{stem}{number}"


def apply(workbook, command, args):
    if command == "add-worksheet":
        workbook.create_sheet(args["name"])
    elif command == "rename-worksheet":
        workbook[args["name"]].title = args["value"]
    elif command == "move-worksheet":
        sheet = workbook[args["name"]]
        workbook.move_sheet(sheet, offset=args["position"] - 1 - workbook.sheetnames.index(sheet.title))
    elif command == "remove-worksheet":
        assert len(workbook.sheetnames) > 1, "the last worksheet cannot be removed"
        workbook.remove(workbook[args["name"]])
    else:
        raise AssertionError(command)


checked = 0
for case in fixture["plans"]:
    names = reload(workbook_of(case["sheets"])).sheetnames
    assert expected_rows(names) == case["rows"], case["name"]
    assert expected_default(names, STEMS[case["locale"]]) == case["addName"], case["name"]
    checked += 1
for case in fixture["defaultNames"]:
    stem = STEMS[case["locale"]]
    names = case.get("sheets")
    if names is None:
        start, count = (case["series"][field] for field in ("start", "count"))
        names = [f"{stem.upper()}{number}" for number in range(start, start + count)]
    workbook = workbook_of(names)
    suggested = expected_default(workbook.sheetnames, stem)
    assert suggested == case["expected"], case["name"]
    assert workbook.create_sheet(suggested).title == suggested, case["name"]
    checked += 1
for sequence in fixture["sequences"]:
    workbook = workbook_of(sequence["initial"])
    for step in sequence["steps"]:
        names = workbook.sheetnames
        via = step["via"]
        if via["control"] == "add":
            assert step["args"]["name"] == expected_default(names, STEMS[sequence["locale"]]), sequence["name"]
        else:
            row = next(row for row in expected_rows(names) if row["name"] == via["row"])
            if via["control"] in ("moveUp", "moveDown"):
                assert step["args"]["position"] == row["moveUp" if via["control"] == "moveUp" else "moveDown"], sequence["name"]
            if via["control"] == "remove":
                assert row["remove"], sequence["name"]
        apply(workbook, step["command"], step["args"])
        workbook = reload(workbook)
        assert workbook.sheetnames == step["after"], (sequence["name"], step["command"], workbook.sheetnames)
    checked += 1
print(f"openpyxl oracle: {checked} fixture entries agree")
sys.exit(0)
