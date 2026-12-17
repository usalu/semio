# 🧪 Independent openpyxl rectangle membership reference for the neutral fixture.
import json
from pathlib import Path
from openpyxl.worksheet.cell_range import CellRange
from openpyxl.utils import get_column_letter

cases = json.loads(Path(__file__).with_name("clipboard-array-coverage.json").read_text())["cases"]
for case in cases:
    top, left, bottom, right = case["bounds"]
    rectangle = CellRange(min_row=top, min_col=left + 1, max_row=bottom, max_col=right + 1)
    count = sum(remaining and f"{get_column_letter(column + 1)}{row}" in rectangle for row, column, remaining in case["entries"])
    area = (bottom - top + 1) * (right - left + 1)
    got = "singleton" if area == 1 else "untouched" if count == 0 else "full" if count == area else "partial"
    assert got == case["want"], (case["name"], got)
print(f"{len(cases)} coverage cases matched openpyxl")
