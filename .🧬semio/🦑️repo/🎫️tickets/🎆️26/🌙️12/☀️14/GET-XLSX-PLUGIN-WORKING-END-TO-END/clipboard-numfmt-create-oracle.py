"""🧪 Verify creation of a custom number-format table using openpyxl."""
from copy import deepcopy
from datetime import datetime
from io import BytesIO
from xml.etree import ElementTree as ET
from zipfile import ZipFile, ZIP_DEFLATED
from openpyxl import Workbook, load_workbook

uri = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
ns = {"s": uri}
workbook = Workbook()
workbook.active["A1"] = 45292
raw = BytesIO()
workbook.save(raw)
raw.seek(0)
with ZipFile(raw) as archive:
    parts = {entry.filename: archive.read(entry.filename) for entry in archive.infolist()}
styles = ET.fromstring(parts["xl/styles.xml"])
empty = styles.find("s:numFmts", ns)
if empty is not None:
    assert len(empty) == 0
    styles.remove(empty)
fonts = styles.find("s:fonts", ns)
numbers = ET.Element("{" + uri + "}numFmts", {"count": "1"})
ET.SubElement(numbers, "{" + uri + "}numFmt", {"numFmtId": "164", "formatCode": "yyyy-mm-dd"})
styles.insert(list(styles).index(fonts), numbers)
formats = styles.find("s:cellXfs", ns)
xf = deepcopy(list(formats)[0])
xf.set("numFmtId", "164")
style_id = len(formats)
formats.append(xf)
formats.set("count", str(len(formats)))
parts["xl/styles.xml"] = ET.tostring(styles, encoding="utf-8", xml_declaration=True)
sheet = ET.fromstring(parts["xl/worksheets/sheet1.xml"])
sheet.find(".//s:c", ns).set("s", str(style_id))
parts["xl/worksheets/sheet1.xml"] = ET.tostring(sheet, encoding="utf-8", xml_declaration=True)
output = BytesIO()
with ZipFile(output, "w", ZIP_DEFLATED) as archive:
    for name, data in parts.items():
        archive.writestr(name, data)
output.seek(0)
cell = load_workbook(output).active["A1"]
assert cell.value == datetime(2024, 1, 1) and cell.number_format == "yyyy-mm-dd"
print("openpyxl created-number-format-table oracle passed")
