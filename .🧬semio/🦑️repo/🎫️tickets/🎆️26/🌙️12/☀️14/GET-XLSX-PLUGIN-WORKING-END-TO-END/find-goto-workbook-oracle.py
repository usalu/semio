"""Check the real browser fixture's workbook with openpyxl."""
from pathlib import Path
import json
import sys
from openpyxl import load_workbook

fixture_path, workbook_path = map(Path, sys.argv[1:])
fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
book = load_workbook(workbook_path, data_only=True)
sheet = book[fixture["sheet"]]
assert book.sheetnames == [fixture["sheet"], fixture["otherSheet"]]
assert sheet[fixture["names"]["local"]["cell"]].value == "maple needle"
assert sheet[fixture["goTo"]].value == "far destination"
assert sheet[fixture["formulaCache"]["cell"]].value == "comet cache"
for definition in fixture["definedNames"]:
    definitions = book.defined_names if "localSheetId" not in definition else book.worksheets[definition["localSheetId"]].defined_names
    actual = definitions[definition["name"]]
    assert actual.attr_text == definition["refersTo"]
    assert actual.type == "RANGE"
    if "localSheetId" in definition:
        assert actual.localSheetId == definition["localSheetId"]
assert fixture["names"]["missing"] not in book.defined_names
assert fixture["names"]["missing"] not in sheet.defined_names
print("openpyxl verified global, worksheet-local, foreign, range and missing name cases in the browser workbook.")
