import json
from pathlib import Path

import jsonschema
from openpyxl import Workbook
from openpyxl.utils.cell import coordinate_to_tuple, get_column_letter

root = Path(__file__).resolve().parents[7]
directory = root / "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks"
fixture = json.loads((directory / "pending-origin.json").read_text())
jsonschema.validate(fixture, json.loads((directory / "pending-origin.schema.json").read_text()))
book = Workbook()
book.active.title = fixture["originalSheet"]
book.create_sheet(fixture["replacementSheet"])
for key, sheet in [("unchangedTarget", fixture["originalSheet"]), ("replacementTarget", fixture["replacementSheet"])]:
    actual_sheet, reference = fixture[key].split("!", 1)
    row, column = coordinate_to_tuple(reference)
    assert actual_sheet == sheet and actual_sheet in book.sheetnames
    assert (row - 1, column - 1) == (fixture["targetRow"], fixture["targetColumn"])
assert fixture["originRow"] in fixture["initialRows"] and fixture["originRow"] in fixture["arrivedRows"]
assert get_column_letter(fixture["originColumn"] + 1) in fixture["initialColumns"] and get_column_letter(fixture["originColumn"] + 1) in fixture["arrivedColumns"]
print("openpyxl and jsonschema verified delayed-selection worksheet and coordinate identities")
