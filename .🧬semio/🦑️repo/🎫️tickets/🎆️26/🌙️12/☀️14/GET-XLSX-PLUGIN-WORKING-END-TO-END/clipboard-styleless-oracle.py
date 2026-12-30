"""🧪 Compare implicit and authored workbook defaults with openpyxl."""
from copy import copy
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile, ZIP_DEFLATED
from openpyxl import Workbook, load_workbook

sml = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
rel = "http://schemas.openxmlformats.org/package/2006/relationships"
ct = "http://schemas.openxmlformats.org/package/2006/content-types"
book = Workbook()
book.active["A1"] = "untouched"
raw = BytesIO()
book.save(raw)
raw.seek(0)
with ZipFile(raw) as z:
    parts = {x.filename: z.read(x.filename) for x in z.infolist()}
parts.pop("xl/styles.xml")
parts.pop("xl/theme/theme1.xml", None)
rels = ET.fromstring(parts["xl/_rels/workbook.xml.rels"])
for child in list(rels):
    if child.get("Type", "").endswith(("/styles", "/theme")): rels.remove(child)
parts["xl/_rels/workbook.xml.rels"] = ET.tostring(rels, encoding="utf-8", xml_declaration=True)
types = ET.fromstring(parts["[Content_Types].xml"])
for child in list(types):
    if child.get("PartName") in ("/xl/styles.xml", "/xl/theme/theme1.xml"): types.remove(child)
parts["[Content_Types].xml"] = ET.tostring(types, encoding="utf-8", xml_declaration=True)

def read(entries):
    data = BytesIO()
    with ZipFile(data, "w", ZIP_DEFLATED) as z:
        for name, value in entries.items(): z.writestr(name, value)
    data.seek(0)
    return load_workbook(data).active["A1"]

before = read(parts)
seed = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🎨️create-styles/default.xml").read_text().replace("{namespace}", sml)
parts["xl/styles.xml"] = seed.encode()
ET.SubElement(rels, "{%s}Relationship" % rel, {"Id": "rId99", "Type": "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles", "Target": "styles.xml"})
parts["xl/_rels/workbook.xml.rels"] = ET.tostring(rels, encoding="utf-8", xml_declaration=True)
ET.SubElement(types, "{%s}Override" % ct, {"PartName": "/xl/styles.xml", "ContentType": "application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"})
parts["[Content_Types].xml"] = ET.tostring(types, encoding="utf-8", xml_declaration=True)
after = read(parts)
for prop in ("font", "fill", "border", "alignment", "protection"):
    assert copy(getattr(before, prop)) == copy(getattr(after, prop)), prop
assert before.number_format == after.number_format == "General"
print("openpyxl styleless default preservation oracle passed")
