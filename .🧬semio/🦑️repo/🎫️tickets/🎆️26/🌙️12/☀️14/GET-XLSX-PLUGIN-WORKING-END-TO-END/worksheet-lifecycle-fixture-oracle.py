"""📚 Independently inspect the language-neutral lifecycle workbooks."""
import json
from pathlib import Path
from openpyxl import load_workbook

here = Path(__file__).parent
fixture = json.loads((here / "worksheet-lifecycle-journey.json").read_text())
out = here / "🗑️generated" / "worksheet-lifecycle-journey"
for filename, order, values in (
    ("input.xlsx", fixture["orders"]["initial"], {"Alpha": "alpha kept", "Beta": "beta restored"}),
    ("removed-model.xlsx", fixture["orders"]["remove"], {"Alpha": "alpha kept"}),
    ("restored-model.xlsx", fixture["orders"]["undo"], {"Alpha": "alpha kept", "Beta": "beta restored"}),
):
    book = load_workbook(out / filename, data_only=True)
    assert book.sheetnames == order, (filename, book.sheetnames, order)
    for sheet, value in values.items():
        assert book[sheet]["A1"].value == value
    book.close()
print("openpyxl lifecycle fixture and expected sheet order: pass")
