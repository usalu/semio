import json
from pathlib import Path
import sys

from openpyxl import load_workbook


folder, fixture_path = map(Path, sys.argv[1:])
fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
cells = fixture["fixtureCells"]
workbook = load_workbook(folder / "invitation.xlsx")
assert workbook.sheetnames == ["Project", "Positions"]
project, positions = workbook.worksheets
assert project[cells["mode"]].value == fixture["invitationMarker"]
assert project[cells["vat"]].value is None
assert project.max_row == 8
assert positions[cells["heading"]].value == "Unit price"
assert positions.max_column == 8
assert positions[cells["sectionPrice"]].value is None
for row, item in enumerate(fixture["document"]["items"], 2):
    assert positions[f"A{row}"].value == item["id"]
    assert positions[f"G{row}"].value == item["quantity"]
assert not any(cell.data_type == "f" for sheet in workbook for row in sheet.rows for cell in row)
workbook.save(folder / "invitation-resaved.xlsx")
for address, price in fixture["response"]["prices"].items():
    assert positions[address].value is None
    positions[address] = price
project[cells["vat"]] = fixture["response"]["vat"]
workbook.save(folder / "invitation-replied.xlsx")
