"""📋 Verify the neutral pinned clipboard fixture with openpyxl."""
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree
from zipfile import ZipFile
import json

from openpyxl import Workbook, load_workbook

root = Path(__file__).resolve().parents[7]
source = next(root.glob("✏️s/**/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/worksheet-selection.json"))
fixture = json.loads(source.read_text())
case = fixture["pinnedClipboard"]
book = Workbook()
names = fixture["cases"][0]["sheets"]
book.active.title = names[0][1]
for _, name in names[1:]:
    book.create_sheet(name)
address = case["cell"].rsplit("!", 1)[1]
book[case["worksheet"]][address] = float(case["source"])

data = BytesIO()
book.save(data)
with ZipFile(data) as archive:
    workbook = ElementTree.fromstring(archive.read("xl/workbook.xml"))
    namespace = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
    relationship = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}"
    sheet_names = {sheet.attrib[relationship + "id"]: sheet.attrib["name"] for sheet in workbook.find(namespace + "sheets")}

assert sheet_names[case["pin"]] == case["worksheet"]
assert sheet_names[case["navigator"]] != case["worksheet"]
opened = load_workbook(data)
sheet = opened[sheet_names[case["pin"]]]
cell = sheet[address]
assert cell.value == float(case["source"])
assert [cell.column - 1, cell.row, opened.index(sheet)] == case["position"]
cell.value = case["replacement"]
updated = BytesIO()
opened.save(updated)
reopened = load_workbook(updated)
assert reopened[case["worksheet"]][address].value == case["replacement"]
assert reopened[sheet_names[case["navigator"]]][address].value is None
print("openpyxl verified the pinned clipboard fixture content, placement and independently saved workbook.")
