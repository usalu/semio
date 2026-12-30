"""🧭 Independently author and inspect hidden-axis editor navigation fixture."""
import json
import sys
from pathlib import Path
from openpyxl import Workbook, load_workbook

fixture = json.loads((Path(__file__).parent / "editor-hidden-fixture.json").read_text())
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
assert sheet.row_dimensions[2].hidden and sheet.column_dimensions["B"].hidden
assert not sheet.row_dimensions[1].hidden and not sheet.row_dimensions[3].hidden and not sheet.row_dimensions[40].hidden
assert not sheet.column_dimensions["A"].hidden and not sheet.column_dimensions["C"].hidden
assert sheet.freeze_panes == "C3"
actual = {cell.coordinate: cell.value for row in sheet.iter_rows() for cell in row if cell.value is not None}
assert actual == fixture["cells"], (actual, fixture["cells"])
book.close()
print(f"{mode}: physical coordinates, hidden axes and freeze verified")
