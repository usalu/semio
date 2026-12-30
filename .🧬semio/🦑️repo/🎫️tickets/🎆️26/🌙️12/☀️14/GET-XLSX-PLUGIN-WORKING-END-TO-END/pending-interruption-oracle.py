import json
from pathlib import Path

import jsonschema
from openpyxl import Workbook
from openpyxl.utils.cell import coordinate_to_tuple, get_column_letter

root = Path(__file__).resolve().parents[7]
directory = root / "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks"
fixture = json.loads((directory / "pending-interruption.json").read_text())
jsonschema.validate(fixture, json.loads((directory / "pending-interruption.schema.json").read_text()))
book = Workbook()
book.active.title = fixture["sheet"]
for key in ("keyboardOrigin", "pointerSelection", "delayedTarget"):
    sheet, address = fixture[key].split("!", 1)
    assert sheet in book.sheetnames
    row, column = coordinate_to_tuple(address)
    if key == "delayedTarget":
        assert (row - 1, column - 1) == (fixture["targetRow"], fixture["targetColumn"])
    if key == "pointerSelection":
        assert row - 1 in fixture["initialRows"] and row - 1 in fixture["arrivedRows"]
        assert get_column_letter(column) in fixture["initialColumns"] and get_column_letter(column) in fixture["arrivedColumns"]
assert len({fixture["keyboardOrigin"], fixture["pointerSelection"], fixture["delayedTarget"]}) == 3
assert fixture["rowKeyboardOrigin"] in fixture["initialRows"]
assert fixture["delayedRow"] in fixture["rowArrivedRows"] and fixture["delayedRow"] not in fixture["initialRows"]
print("openpyxl and jsonschema verified interrupted-navigation cell identities")
