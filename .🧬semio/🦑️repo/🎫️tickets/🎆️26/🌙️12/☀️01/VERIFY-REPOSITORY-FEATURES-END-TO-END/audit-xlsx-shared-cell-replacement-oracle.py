"""🧪 Verify shared-cell replacement and exact physical undo with independent XLSX libraries."""
import json
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile, ZIP_DEFLATED
import xlsxwriter
from openpyxl import load_workbook
case = json.loads((Path(__file__).parent / "xlsx-shared-cell-replacement-cases.json").read_text())
source = BytesIO()
writer = xlsxwriter.Workbook(source, {"in_memory": True})
writer.add_worksheet(case["sheet"]).write(case["cell"], case["original"])
writer.close()
source.seek(0)
with ZipFile(source) as archive:
    entries = {item.filename: archive.read(item) for item in archive.infolist()}
ns = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
part = "xl/worksheets/sheet1.xml"
table = entries["xl/sharedStrings.xml"]
root = ET.fromstring(entries[part])
cell = root.find(".//" + ns + "c[@r=" + repr(case["cell"]) + "]")
assert cell is not None and cell.get("t") == "s" and cell.find(ns + "v").text == case["shared_index"]
original = ET.tostring(cell)
cell.attrib.pop("t")
cell.find(ns + "v").text = str(case["replacement"])
entries[part] = ET.tostring(root, encoding="utf-8", xml_declaration=True)
def package():
    result = BytesIO()
    with ZipFile(result, "w", ZIP_DEFLATED) as archive:
        for name, content in entries.items(): archive.writestr(name, content)
    result.seek(0)
    return result
changed = package()
assert load_workbook(changed, data_only=True)[case["sheet"]][case["cell"]].value == case["replacement"]
row = root.find(".//" + ns + "row")
position = list(row).index(cell)
row.remove(cell)
row.insert(position, ET.fromstring(original))
entries[part] = ET.tostring(root, encoding="utf-8", xml_declaration=True)
restored = package()
assert load_workbook(restored, data_only=True)[case["sheet"]][case["cell"]].value == case["original"]
restored.seek(0)
with ZipFile(restored) as archive:
    assert archive.read("xl/sharedStrings.xml") == table
    restored_cell = ET.fromstring(archive.read(part)).find(".//" + ns + "c[@r=" + repr(case["cell"]) + "]")
    assert ET.tostring(restored_cell) == original
print("OpenPyXL and ZIP/XML confirm shared-string edit, exact cell undo, and unchanged table")
