import json
from pathlib import Path

import jsonschema
from openpyxl import Workbook
from openpyxl.utils.cell import coordinate_to_tuple, get_column_letter

root = Path(__file__).resolve().parents[7]
directory = root / "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks"
fixture = json.loads((directory / "stale-drag.json").read_text())
jsonschema.validate(fixture, json.loads((directory / "stale-drag.schema.json").read_text()))
book = Workbook()
book.active.title = "Sheet1"
book.create_sheet("Sheet2")
sheet, start = fixture["origin"].split("!", 1)
same_sheet, finish = fixture["sameRevisionTarget"].split("!", 1)
other_sheet, replacement = fixture["replacementTarget"].split("!", 1)
assert sheet == same_sheet and other_sheet != sheet and other_sheet in book.sheetnames
top, left = coordinate_to_tuple(start)
bottom, right = coordinate_to_tuple(finish)
expected = [f"{sheet}!{get_column_letter(column)}{row}" for row in range(top, bottom + 1) for column in range(left, right + 1)]
assert expected == fixture["sameRevisionRectangle"]
assert coordinate_to_tuple(replacement) == (bottom, right)
assert fixture["oldRevision"] in fixture["replacementRevisions"]
assert any(revision != fixture["oldRevision"] for revision in fixture["replacementRevisions"])
print("openpyxl and jsonschema verified drag rectangle and replacement worksheet identities")
