"""Check explicit-zero custody against XML and independent openpyxl loading."""
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile, ZIP_DEFLATED
import json
from openpyxl import Workbook, load_workbook

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures")
case = json.loads((root / "explicit-style-paste.json").read_text())
styles = json.loads((root / "format-paste.json").read_text())["styles"]
sheet = ET.fromstring(case["scalar"])
row = next(node for node in sheet.iter() if node.tag.endswith("}row"))
cells = {node.get("r"): node for node in row if node.tag.endswith("}c")}
assert cells["A1"].get("s") == "0" and "s" not in cells["B1"].attrib
cells["B1"].set("s", "0")
row.set("s", "1")
row.set("customFormat", "1")
assert cells["B1"].get("s") == "0" and row.get("s") == "1"
base = BytesIO()
Workbook().save(base)
package = BytesIO()
with ZipFile(BytesIO(base.getvalue())) as archive, ZipFile(package, "w", ZIP_DEFLATED) as output:
    for name in archive.namelist():
        content = archive.read(name)
        if name == "xl/worksheets/sheet1.xml":
            content = ET.tostring(sheet, encoding="utf-8", xml_declaration=True)
        if name == "xl/styles.xml":
            content = styles.encode()
        output.writestr(name, content)
package.seek(0)
loaded = load_workbook(package).active
assert loaded["B1"].value == 5 and loaded["B1"].style_id == 0
assert loaded.row_dimensions[1].style_id == 1
print("explicit zero survives the row style change in XML and openpyxl")

sheet = ET.fromstring(case["inherited"])
row = next(node for node in sheet.iter() if node.tag.endswith("}row"))
cells = {node.get("r"): node for node in row if node.tag.endswith("}c")}
assert row.get("s") == "1" and "s" not in cells["A1"].attrib and "s" not in cells["B1"].attrib
cells["B1"].set("s", "1")
row.set("s", "0")
package = BytesIO()
with ZipFile(BytesIO(base.getvalue())) as archive, ZipFile(package, "w", ZIP_DEFLATED) as output:
    for name in archive.namelist():
        content = archive.read(name)
        if name == "xl/worksheets/sheet1.xml":
            content = ET.tostring(sheet, encoding="utf-8", xml_declaration=True)
        if name == "xl/styles.xml":
            content = styles.encode()
        output.writestr(name, content)
package.seek(0)
loaded = load_workbook(package).active
assert loaded["B1"].style_id == 1 and loaded["B1"].number_format == "mm-dd-yy"
assert loaded["B1"].value.day == 5
assert loaded.row_dimensions[1].style_id == 0
print("materialized inherited style survives a later row style change")
