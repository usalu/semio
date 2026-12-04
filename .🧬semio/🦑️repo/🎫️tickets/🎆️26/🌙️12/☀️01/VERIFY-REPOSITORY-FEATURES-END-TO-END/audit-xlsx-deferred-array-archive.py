"""🧮 Check array fallback, calculation mode and exact workbook XML undo with OpenPyXL."""
from io import BytesIO
import json
from pathlib import Path
import sys
from zipfile import ZipFile

ticket = Path(__file__).parent
sys.path.insert(0, str(ticket / "🗑️generated" / "openpyxl"))
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
fixture = json.loads((base / "✏️editor" / "🧪️tests" / "🧫️fixtures" / "📊️mounted-workbook" / "🔣️.json").read_text())
address = fixture["range"].split(":", 1)[0]
sheet = fixture["targetSheet"]
original_formula = fixture["formula"]
deferred_formula = fixture["deferredArrayFormula"]

book = Workbook()
book.active.title = sheet
for row, value in enumerate(fixture["sourceValues"], 2):
    book.active[f"A{row}"] = value

def save(expression, deferred):
    book.active[address] = ArrayFormula(fixture["range"], expression)
    book.calculation.fullCalcOnLoad = deferred
    stream = BytesIO()
    book.save(stream)
    data = stream.getvalue()
    reopened = load_workbook(BytesIO(data))
    try:
        formula = reopened[sheet][address].value
        assert isinstance(formula, ArrayFormula)
        assert (formula.text, formula.ref) == (expression, fixture["range"])
        assert reopened.calculation.fullCalcOnLoad == deferred
    finally:
        reopened.close()
    with ZipFile(BytesIO(data)) as archive:
        return archive.read("xl/workbook.xml"), archive.read("xl/worksheets/sheet1.xml")

before = save(original_formula, False)
after = save(deferred_formula, True)
assert before[0] != after[0] and before[1] != after[1]
assert save(original_formula, False) == before
book.close()
print("OpenPyXL array fallback, calculation-on-open and exact XML inverse passed.")
