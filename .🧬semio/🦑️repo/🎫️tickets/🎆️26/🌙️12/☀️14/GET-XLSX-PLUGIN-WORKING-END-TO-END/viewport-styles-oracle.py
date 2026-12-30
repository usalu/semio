"""🔢 Verify the authored viewport style fixture against openpyxl."""
from io import BytesIO
import json
from pathlib import Path
import sys
from openpyxl import Workbook, load_workbook
from openpyxl.utils.datetime import CALENDAR_MAC_1904

fixture = json.loads(Path(sys.argv[1]).read_text())
book = Workbook()
book.epoch = CALENDAR_MAC_1904
for index in range(1, fixture["styleCount"] + 1):
    cell = book.active.cell(index, 1, index)
    cell.number_format = f"{fixture['formatPrefix']}{index}{fixture['formatSuffix']}"
saved = BytesIO()
book.save(saved)
saved.seek(0)
loaded = load_workbook(saved)
assert loaded.epoch == CALENDAR_MAC_1904
retained = sorted(set(fixture["requested"]))
assert retained == fixture["retained"]
for index in retained:
    if index == 0:
        assert loaded.active["B1"].number_format == "General"
        continue
    cell = loaded.active.cell(index, 1)
    assert cell.style_id == index
    assert cell.number_format == f"{fixture['formatPrefix']}{index}{fixture['formatSuffix']}"
print(f"openpyxl verified {len(retained)} requested styles among {fixture['styleCount'] + 1} workbook styles")
