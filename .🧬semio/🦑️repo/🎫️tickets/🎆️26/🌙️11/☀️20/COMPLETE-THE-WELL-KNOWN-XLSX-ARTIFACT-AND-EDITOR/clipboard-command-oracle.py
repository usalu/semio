"""🧪️ Independently checks the neutral command fixture with openpyxl."""
import json
from pathlib import Path
from openpyxl import Workbook

fixture = json.loads(Path(__file__).with_name("clipboard-command-chunks.json").read_text(encoding="utf-8"))
sheet = Workbook().active
for row, column in fixture["clear"]:
    sheet.cell(row, column + 1, "old")
    sheet.cell(row, column + 1).value = None
for item in fixture["numeric"]:
    sheet.cell(item["row"], item["column"] + 1, float(item["lexeme"]))
for kind in ("insert", "replace"):
    for item in fixture[kind]:
        if item["kind"] == "shared":
            continue
        value = item["value"]
        if item["kind"] == "formula":
            value = "=" + value
        sheet.cell(item["row"], item["column"] + 1, value)
assert sheet["A1"].value is None and sheet["B2"].value is None
assert sheet["B1"].value == 1.5 and sheet["C2"].value == 0.0
assert sheet["A3"].value == "hello" and sheet["B3"].value == "=SUM(A1:A2)"
assert sheet["A4"].value is True and sheet["B4"].value == "replacement"
