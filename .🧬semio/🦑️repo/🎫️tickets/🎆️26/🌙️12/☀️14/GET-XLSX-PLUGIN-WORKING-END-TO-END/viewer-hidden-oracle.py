"""👁 Independently author and inspect hidden worksheet coordinates and freeze."""
import json
import sys
from pathlib import Path
from openpyxl import Workbook, load_workbook

fixture = json.loads((Path(__file__).parent / "viewer-hidden-fixture.json").read_text())
mode, path = sys.argv[1:]
if mode == "create":
    book = Workbook()
    sheet = book.active
    sheet.title = fixture["sheet"]
    for address, value in fixture["cells"].items(): sheet[address] = value
    sheet.row_dimensions[fixture["hiddenRow"]].hidden = True
    sheet.column_dimensions[fixture["hiddenColumn"]].hidden = True
    sheet.freeze_panes = fixture["freeze"]
    book.save(path)
    book.close()
elif mode != "check":
    raise ValueError(mode)
book = load_workbook(path, data_only=False)
assert book.sheetnames == [fixture["sheet"]]
sheet = book[fixture["sheet"]]
assert sheet.row_dimensions[fixture["hiddenRow"]].hidden is True
assert sheet.column_dimensions[fixture["hiddenColumn"]].hidden is True
assert sheet.row_dimensions[1].hidden is False and sheet.row_dimensions[3].hidden is False
assert sheet.column_dimensions["A"].hidden is False and sheet.column_dimensions["C"].hidden is False
assert sheet.freeze_panes == fixture["freeze"]
pane = sheet.sheet_view.pane
assert pane and pane.xSplit == 2 and pane.ySplit == 2 and pane.state == "frozen"
for address, value in fixture["cells"].items(): assert sheet[address].value == value
book.close()
print(f"{mode}: hidden row, column, freeze and authored cell values verified")
