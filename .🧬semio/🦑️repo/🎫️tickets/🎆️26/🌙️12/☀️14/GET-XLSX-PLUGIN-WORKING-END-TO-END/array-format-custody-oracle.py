"""Independent schema and rectangle checks for the draft array-format custody contract."""
import json
from pathlib import Path
import jsonschema

root = Path(__file__).parent
schema = json.loads((root / "array-format-custody-contract.json").read_text())
cases = json.loads((root / "array-format-custody-cases.json").read_text())
validator = jsonschema.Draft202012Validator(schema)

def valid(packet):
    if not validator.is_valid(packet):
        return False
    top, left, bottom, right = (packet[key] for key in ("firstRow", "firstColumn", "lastRow", "lastColumn"))
    if top > bottom or left > right or (bottom - top + 1) * (right - left + 1) > 16384:
        return False
    expected = {(row, column) for row in range(top, bottom + 1) for column in range(left, right + 1)}
    cells = [(cell["row"], cell["column"]) for cell in packet["cells"]]
    rows = [row["row"] for row in packet["rows"]]
    if len(cells) != len(set(cells)) or set(cells) != expected:
        return False
    if len(rows) != len(set(rows)) or set(rows) != set(range(top, bottom + 1)):
        return False
    def fits(cell):
        if not isinstance(cell["state"], dict):
            return True
        digits = cell["state"]["explicit"].lstrip("0") or "0"
        return len(digits) < 10 or len(digits) == 10 and digits <= "4294967295"
    return all(fits(cell) for cell in packet["cells"])

for case in cases:
    assert valid(case["packet"]) == case["valid"], case["id"]
print(f"{len(cases)} draft whole-array custody cases passed")

from io import BytesIO
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font
from openpyxl.worksheet.formula import ArrayFormula

case = next(case for case in cases if case["id"] == "array formula witness")
book = Workbook()
sheet = book.active
sheet["A1"] = ArrayFormula(case["ref"], case["formula"])
for reference in ("A1", "A2"):
    sheet[reference].font = Font(bold=True)
stream = BytesIO()
book.save(stream)
stream.seek(0)
sheet = load_workbook(stream).active
assert sheet["A1"].value.ref == case["ref"]
assert sheet["A1"].value.text == case["formula"]
assert sheet["A1"].font.bold and sheet["A2"].font.bold
assert sheet["A2"].value is None
print("openpyxl array formula and styled blank remain intact")
