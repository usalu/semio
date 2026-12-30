"""Independently exercise the neutral styled-date and blank copy expectation."""
from copy import copy
from io import BytesIO
from pathlib import Path
import json
from openpyxl import Workbook, load_workbook

fixture = json.loads(Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/format-paste.json").read_text())
book = Workbook()
sheet = book.active
sheet["A1"] = 45292
sheet["A1"].number_format = "mm-dd-yy"
sheet["B1"] = 7
sheet["B2"].number_format = "mm-dd-yy"
for src, dst in [("A1", "B1"), ("A2", "B2")]:
    sheet[dst].value = sheet[src].value
    sheet[dst]._style = copy(sheet[src]._style)
stream = BytesIO()
book.save(stream)
stream.seek(0)
saved = load_workbook(stream)
sheet = saved.active
assert [[sheet["B1"].style_id], [sheet["B2"].style_id]] == fixture["targetIndices"]
assert sheet["B1"].number_format == "mm-dd-yy"
assert sheet["B2"].value is None and sheet["B2"].number_format == "General"
print("openpyxl styled date and formatted blank expectations passed")

source = Workbook().active
source["A1"] = 45292
source["A1"].number_format = "mm-dd-yy"
target = Workbook()
target.active["B2"].number_format = "d-mmm-yy"
assert target.active["B2"].style_id == 1
target.active["B1"].value = source["A1"].value
target.active["B1"]._style = copy(source["A1"]._style)
target.active["B2"]._style = copy(source["A2"]._style)
stream = BytesIO()
target.save(stream)
stream.seek(0)
sheet = load_workbook(stream).active
assert [[sheet["B1"].style_id], [sheet["B2"].style_id]] == fixture["remappedTargetIndices"]
assert sheet["B1"].number_format == "mm-dd-yy"
print("openpyxl compatible-table remapping expectation passed")

source = Workbook().active
source["A1"] = 45292
source["A1"].number_format = "mm-dd-yy"
font = copy(source["A1"].font)
font.bold = True
source["A1"].font = font
target = Workbook()
target.active["B2"].number_format = "mm-dd-yy"
assert target.active["B2"].style_id == 1
target.active["B1"].value = source["A1"].value
target.active["B1"].font = copy(source["A1"].font)
target.active["B1"].number_format = source["A1"].number_format
target.active["B2"]._style = None
stream = BytesIO()
target.save(stream)
stream.seek(0)
sheet = load_workbook(stream).active
assert [[sheet["B1"].style_id], [sheet["B2"].style_id]] == fixture["missingFontTargetIndices"]
assert sheet["B1"].font.bold and sheet["B1"].number_format == "mm-dd-yy"
print("openpyxl missing-font import expectation passed")

from xml.etree import ElementTree as ET
from zipfile import ZipFile, ZIP_DEFLATED

source = Workbook().active
source["A1"] = 45292
source["A1"].number_format = "mm-dd-yy"
target = Workbook()
target.active["B1"] = 7
original = BytesIO()
target.save(original)
without_styles = BytesIO()
with ZipFile(BytesIO(original.getvalue())) as archive, ZipFile(without_styles, "w", ZIP_DEFLATED) as stripped:
    for name in archive.namelist():
        if name == "xl/styles.xml":
            continue
        data = archive.read(name)
        if name in {"xl/_rels/workbook.xml.rels", "[Content_Types].xml"}:
            root_node = ET.fromstring(data)
            for child in list(root_node):
                if child.get("Type", "").endswith("/styles") or child.get("PartName") == "/xl/styles.xml":
                    root_node.remove(child)
            data = ET.tostring(root_node, encoding="utf-8", xml_declaration=True)
        stripped.writestr(name, data)
without_styles.seek(0)
target = load_workbook(without_styles)
target.active["B1"].value = source["A1"].value
target.active["B1"].number_format = source["A1"].number_format
output = BytesIO()
target.save(output)
with ZipFile(BytesIO(output.getvalue())) as archive:
    assert "xl/styles.xml" in archive.namelist()
output.seek(0)
cell = load_workbook(output).active["B1"]
assert cell._style.numFmtId == fixture["stylelessNumFmt"]
print("openpyxl styleless destination creates a usable styles part")
