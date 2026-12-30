"""📗 Exercise the worksheet lifecycle focus fixture using an independent workbook model."""

import io
import json
import pathlib
import sys

import openpyxl

fixture = json.loads(pathlib.Path(sys.argv[1]).read_text())
workbook = openpyxl.Workbook()
workbook.active.title = "Sheet1"
for case in fixture:
    action = case["action"]
    args = case["args"]
    if action == "add-worksheet":
        workbook.active = workbook.create_sheet(args["name"])
    elif action == "rename-worksheet":
        workbook[args["name"]].title = args["value"]
    elif action == "move-worksheet":
        selected = workbook.active
        workbook.move_sheet(args["name"], offset=args["position"] - 1 - workbook.sheetnames.index(args["name"]))
        workbook.active = selected
    elif action == "remove-worksheet":
        selected = workbook.active
        workbook.remove(workbook[args["name"]])
        workbook.active = selected
    elif action != "create-array-formula":
        raise AssertionError(action)
    buffer = io.BytesIO()
    workbook.save(buffer)
    buffer.seek(0)
    workbook = openpyxl.load_workbook(buffer)
    assert workbook.sheetnames == case["sheets"], case
    if "active" in case:
        assert workbook.active.title == case["active"], case
print(f"openpyxl workbook and active-member oracle matched {len(fixture)} lifecycle steps")
