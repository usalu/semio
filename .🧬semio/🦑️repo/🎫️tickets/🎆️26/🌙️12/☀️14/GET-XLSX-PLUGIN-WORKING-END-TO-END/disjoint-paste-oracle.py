"""📋 Verify target rectangle and no-write refusals with openpyxl."""
import json
from pathlib import Path
from openpyxl import Workbook
from openpyxl.utils.cell import coordinate_to_tuple

path = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/disjoint-paste-cases.json")
for case in json.loads(path.read_text()):
    positions = {coordinate_to_tuple(cell.split("!", 1)[1]) for cell in case["cells"]}
    top = min(row for row, _ in positions)
    left = min(column for _, column in positions)
    bottom = max(row for row, _ in positions)
    right = max(column for _, column in positions)
    allowed = "explicit" in case or len(positions) == (bottom - top + 1) * (right - left + 1)
    assert allowed != case.get("refused", False), case["id"]
    book = Workbook()
    sheet = book.active
    sheet["A1"] = "untouched"
    if allowed:
        column, row, _ = case.get("explicit", [left - 1, top, 0])
        assert [column, row, 0] == case["position"], case["id"]
        sheet.cell(row, column + 1).value = 42
        assert sheet.cell(row, column + 1).value == 42, case["id"]
    else:
        assert sheet["A1"].value == "untouched", case["id"]
print("openpyxl disjoint target oracle passed")
