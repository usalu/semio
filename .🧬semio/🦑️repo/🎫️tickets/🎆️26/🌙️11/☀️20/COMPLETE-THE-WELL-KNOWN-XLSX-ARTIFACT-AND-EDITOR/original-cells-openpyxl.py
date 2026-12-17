"""📋 Verify physical cell positions and formula presence with Openpyxl."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from openpyxl import Workbook, load_workbook

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "✏️s").is_dir())
fixture = next((workspace / "✏️s").rglob("🧮️array-evaluation/original-cells.json"))
case = json.loads(fixture.read_text())
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="original-cells-", dir=generated) as work:
    path = Path(work) / "source.xlsx"
    book = Workbook()
    sheet = book.active
    sheet.title = case["sheet"]
    for address, value in case["input"].items():
        sheet[address] = value
    book.save(path)
    book.close()
    reopened = load_workbook(path, data_only=False)
    sheet = reopened[case["sheet"]]
    actual = [{"row": cell.row, "column": cell.column - 1, "formula": cell.data_type == "f"} for row in sheet for cell in row if cell.value is not None]
    reopened.close()
    assert actual == case["expected"], actual
print("Openpyxl matches original cell positions and formula presence")
