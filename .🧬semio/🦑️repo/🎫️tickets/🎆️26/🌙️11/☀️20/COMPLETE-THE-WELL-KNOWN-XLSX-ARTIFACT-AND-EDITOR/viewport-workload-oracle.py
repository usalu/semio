"""🔎️ Validate every cell of the scrolling workload with openpyxl."""

import json
from pathlib import Path
import sys

from openpyxl import load_workbook


ticket = Path(__file__).parent
workload = json.loads((ticket / "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🪟️viewer-cell-window/viewport-workload.json").read_text(encoding="utf-8"))
shared = "--shared-strings" in sys.argv[1:]
expanded = "--expanded" in sys.argv[1:]
case = "viewport-text-workload" if shared else "viewport-workload"
if expanded:
    workload |= workload["expanded"]
    case += "-expanded"
filename = "Viewport Text.xlsx" if shared else "Viewport.xlsx"
book = load_workbook(ticket / "🗑️generated" / case / filename, read_only=True, data_only=True)
try:
    sheet = book["Calc"]
    row_count = 0
    for row_count, row in enumerate(sheet.iter_rows(values_only=True), 1):
        if shared:
            expected = tuple(f"{workload['sharedTextPrefix']}{row_count} · {col}" for col in workload["columns"])
        else:
            expected = tuple(row_count + offset for offset in range(len(workload["columns"])))
        assert row == expected, row_count
    assert row_count == workload["rows"]
finally:
    book.close()
print(f"openpyxl verified {row_count * len(workload['columns']):,} cells in {filename}")
