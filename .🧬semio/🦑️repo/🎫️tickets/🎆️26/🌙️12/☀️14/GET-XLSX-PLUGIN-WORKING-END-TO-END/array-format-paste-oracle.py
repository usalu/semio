"""Independently check the array formula and styled-blank paste expectation."""
from copy import copy
from io import BytesIO
from pathlib import Path
import json
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula

fixture = json.loads(Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/array-format-paste.json").read_text())
book = Workbook()
sheet = book.active
sheet["A1"] = ArrayFormula("A1:A2", "=1+1")
sheet["A1"].number_format = "mm-dd-yy"
sheet["C1"] = ArrayFormula("C1:C2", "=1+1")
sheet["C1"]._style = copy(sheet["A1"]._style)
sheet["C2"]._style = copy(sheet["A2"]._style)
stream = BytesIO()
book.save(stream)
stream.seek(0)
sheet = load_workbook(stream).active
assert [[sheet["C1"].style_id], [sheet["C2"].style_id]] == fixture["targetIndices"]
assert sheet["C1"].value.ref == "C1:C2" and sheet["C1"].value.text == "=1+1"
assert sheet["C2"].value is None
print("openpyxl whole-array style and formula expectations passed")
