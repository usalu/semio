"""📌 Verify that worksheet reorder keeps package relationship identity."""
from io import BytesIO
import json
from pathlib import Path
import sys
from urllib.parse import quote
from zipfile import ZipFile
from xml.etree import ElementTree

from openpyxl import Workbook, load_workbook

fixture = json.loads(Path(sys.argv[1]).read_text())
sml = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
rel = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}"
workbook = Workbook()
workbook.remove(workbook.active)
for sheet in fixture["sheets"]:
    workbook.create_sheet(sheet["name"])["A1"] = sheet["value"]
saved = BytesIO()
workbook.save(saved)
saved.seek(0)
reordered = BytesIO()
with ZipFile(saved) as source, ZipFile(reordered, "w") as changed:
    manifest = ElementTree.fromstring(source.read("xl/workbook.xml"))
    sheets = manifest.find(sml + "sheets")
    assert [sheet.attrib[rel + "id"] for sheet in sheets] == fixture["original"]
    by_id = {sheet.attrib[rel + "id"]: sheet for sheet in sheets}
    sheets[:] = [by_id[relationship] for relationship in fixture["reordered"]]
    for entry in source.namelist():
        payload = ElementTree.tostring(manifest) if entry == "xl/workbook.xml" else source.read(entry)
        changed.writestr(entry, payload)
reordered.seek(0)
loaded = load_workbook(reordered)
by_id = {item["id"]: item for item in fixture["sheets"]}
assert loaded.sheetnames == [by_id[relationship]["name"] for relationship in fixture["reordered"]]
for relationship in fixture["reordered"]:
    sheet = by_id[relationship]
    assert loaded[sheet["name"]]["A1"].value == sheet["value"]
    assert f"xlsx-sheet-{relationship}-grid" == sheet["editorGrid"]
    assert f"xlsx-viewer-sheet-{relationship}-grid" == sheet["viewerGrid"]
for item in fixture["escaped"]:
    address = "".join(quote(ch, safe="") if ch in {"%", "␟"} else ch for ch in item["id"])
    assert f"xlsx-sheet-{address}-grid" == item["key"]
print("openpyxl reopened the reordered package with both worksheet identities and contents preserved")
