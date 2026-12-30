"""Validate mounted Go To custody cases against an independent workbook reader."""
import json
from pathlib import Path
from zipfile import ZipFile
import jsonschema
import openpyxl
from lxml import etree

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
fixtures = base / "✏️editor/🧪️tests/🔌️mounted-store"
cases = json.loads((fixtures / "goto-custody.json").read_text())
jsonschema.validate(cases, json.loads((fixtures / "goto-custody.schema.json").read_text()))
workbook = base / "📌️worksheet-pin/🧪️tests/🧫️fixtures/active-tab.xlsx"
reference = openpyxl.load_workbook(workbook)
with ZipFile(workbook) as archive:
    root = etree.fromstring(archive.read("xl/workbook.xml"))
sheets = root.xpath("//*[local-name()='sheets']/*[local-name()='sheet']")
assert [sheet.get("name") for sheet in sheets] == reference.sheetnames
active = reference.index(reference.active)
assert active == 1
for case in cases:
    selected = case["pin"] if case["pin"] is not None else case["navigator"] if case["navigator"] is not None else active
    assert case["accepted"] == (case["originPresent"] and selected == case["requested"]), case["name"]
assert openpyxl.utils.cell.coordinate_from_string("C5") == ("C", 5)
print(f"validated {len(cases)} custody cases and C5")
