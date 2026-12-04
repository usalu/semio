"""🧪 Verify the mounted implicit replacement fixture with an independent XLSX reader."""
import io
import json
import re
from pathlib import Path
from xml.etree import ElementTree
from zipfile import ZipFile

from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "✏️editor/🧪️tests/🧫️fixtures/📊️mounted-workbook/🔣️.json"
case = json.loads(fixture.read_text())
settings = case["implicitSuccessor"]
book = Workbook()
book.active.title = case["targetSheet"]
book.active["A1"].font = Font(bold=True)
original = io.BytesIO()
book.save(original)
before = ElementTree.fromstring(settings["originalRowXml"])
after = ElementTree.fromstring(settings["replacedImplicitRowXml"])
assert before[0].attrib == after[0].attrib == {"r": "A1"}
assert "r" not in before[1].attrib and "r" not in after[1].attrib
def workbook_with_row(row: str):
    output = io.BytesIO()
    with ZipFile(original) as source, ZipFile(output, "w") as target:
        for member in source.infolist():
            content = source.read(member)
            if member.filename == "xl/worksheets/sheet1.xml":
                content, replaced = re.subn(rb"<sheetData(?:\s*/>|>.*?</sheetData>)", b"<sheetData>" + row.encode() + b"</sheetData>", content, flags=re.DOTALL)
                assert replaced == 1
            target.writestr(member, content)
    return load_workbook(output)[case["targetSheet"]]

for field, value in [("originalRowXml", settings["successorValue"]), ("replacedImplicitRowXml", settings["replacementValue"])]:
    reopened = workbook_with_row(settings[field])
    assert reopened["A1"].value == settings["removedCellValue"]
    assert reopened["B1"].value == value
print("Independent XLSX reader retains implicit B1 and untouched A1 across the mounted fixture")


for item in case["directReplacements"]:
    for xml, value in [("originalRowXml", "before"), ("editedRowXml", "after")]:
        row = ElementTree.fromstring(item[xml])
        assert row[0].attrib == {"r": "A1"}
        assert "r" not in row[1].attrib and row[1].get("s") == "0"
        reopened = workbook_with_row(item[xml])
        assert reopened["A1"].value == 11
        assert reopened["B1"].value == item[value]
        assert isinstance(reopened["B1"].value, bool) == isinstance(item[value], bool)
        assert reopened["B1"].style_id == 0
print("Independent XLSX reader agrees with Boolean and styled Empty mounted fixtures")

numeric_fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "🧬️schema/🧬️mutations/↩️retained-inverse/🧪️tests/🧫️fixtures/original.json"
for item in json.loads(numeric_fixture.read_text())["cases"]:
    if item["kind"] == "unsupported" or not item.get("independentReader", True):
        continue
    reopened = workbook_with_row(f'<row r="1">{item["node"]}</row>')
    value = reopened["A1"].value
    assert value == item["value"], item["name"]
    assert isinstance(value, bool) == (item["kind"] == "boolean"), item["name"]
print("Independent XLSX reader agrees with the supported original direct values")

central_fixture = fixture.parents[4] / "🧬️schema/🔺️diff/🧪️tests/🔬️central-owner/cases.json"
central = json.loads(central_fixture.read_text())
for name, expected in central.items():
    reopened = workbook_with_row(f'<row r="1">{expected["expected"]}</row>')
    values = [reopened["A1"].value, reopened["B1"].value]
    assert values == expected["expectedValues"], name
    assert [isinstance(value, bool) for value in values] == [isinstance(value, bool) for value in expected["expectedValues"]], name
print("Independent XLSX reader agrees with all central diff fixture values")
