"""🧪 Verify an appended SpreadsheetML cell format using openpyxl."""
from copy import deepcopy
from datetime import datetime
from io import BytesIO
from xml.etree import ElementTree as ET
from zipfile import ZipFile, ZIP_DEFLATED
from openpyxl import Workbook, load_workbook

ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
source = Workbook()
source.active["A1"] = 45292
memory = BytesIO()
source.save(memory)
memory.seek(0)
with ZipFile(memory) as archive:
    parts = {entry.filename: archive.read(entry.filename) for entry in archive.infolist()}
styles = ET.fromstring(parts["xl/styles.xml"])
formats = styles.find("s:cellXfs", ns)
existing = list(formats)
assert int(formats.get("count")) == len(existing)
appended = deepcopy(existing[0])
appended.set("numFmtId", "14")
formats.append(appended)
formats.set("count", str(len(existing) + 1))
parts["xl/styles.xml"] = ET.tostring(styles, encoding="utf-8", xml_declaration=True)
sheet = ET.fromstring(parts["xl/worksheets/sheet1.xml"])
sheet.find(".//s:c", ns).set("s", str(len(existing)))
parts["xl/worksheets/sheet1.xml"] = ET.tostring(sheet, encoding="utf-8", xml_declaration=True)
output = BytesIO()
with ZipFile(output, "w", ZIP_DEFLATED) as archive:
    for name, data in parts.items():
        archive.writestr(name, data)
output.seek(0)
cell = load_workbook(output).active["A1"]
assert cell.value == datetime(2024, 1, 1)
assert cell.number_format == "mm-dd-yy"
print("openpyxl package oracle: appended date format passed")
