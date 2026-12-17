"""🔎 Verify the later-sheet formula fixture with Openpyxl."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from openpyxl import Workbook, load_workbook

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "✏️s").is_dir())
fixture = next((workspace / "✏️s").rglob("🧮️array-evaluation/late-formula.json"))
case = json.loads(fixture.read_text())
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="late-formula-", dir=generated) as work:
    path = Path(work) / "source.xlsx"
    book = Workbook()
    for index, spec in enumerate(case["sheets"]):
        sheet = book.active if index == 0 else book.create_sheet()
        sheet.title = spec["name"]
        for address, value in spec["cells"].items():
            sheet[address] = value
    book.save(path)
    book.close()
    reopened = load_workbook(path, data_only=False)
    found = next((sheet.title for sheet in reopened for row in sheet for cell in row if cell.data_type == "f"), None)
    reopened.close()
    assert found == case["expectedFirstFormulaSheet"], found
print("Openpyxl confirms the first formula is on the later sheet")
