from io import BytesIO
from zipfile import ZipFile, ZIP_DEFLATED
from xml.etree import ElementTree as ET
import openpyxl
import xlsxwriter

source = BytesIO()
book = xlsxwriter.Workbook(source, {"in_memory": True})
for index in range(64):
    sheet = book.add_worksheet(f"Sheet {index}")
    if index == 63:
        sheet.write_number("A1", 42)
book.close()
source_bytes = source.getvalue()
with ZipFile(BytesIO(source_bytes)) as archive:
    members = {name: archive.read(name) for name in archive.namelist()}
ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main", "r": "http://schemas.openxmlformats.org/officeDocument/2006/relationships", "p": "http://schemas.openxmlformats.org/package/2006/relationships"}
workbook = ET.fromstring(members["xl/workbook.xml"])
relationships = ET.fromstring(members["xl/_rels/workbook.xml.rels"])
targets = {entry.attrib["Id"]: entry.attrib["Target"].lstrip("/") for entry in relationships}
parts = {}
for sheet in workbook.findall("s:sheets/s:sheet", ns):
    target = targets[sheet.attrib["{" + ns["r"] + "}id"]]
    parts[sheet.attrib["name"]] = target if target.startswith("xl/") else "xl/" + target
target, others = parts["Sheet 63"], [parts["Sheet 0"], parts["Sheet 32"]]
assert len(set([target, *others])) == 3
root = ET.fromstring(members[target])
root.find(".//s:c/s:v", ns).text = "37"
members[target] = ET.tostring(root, encoding="utf-8", xml_declaration=True)
output = BytesIO()
with ZipFile(output, "w", ZIP_DEFLATED) as archive:
    for name, data in members.items():
        archive.writestr(name, data)
with ZipFile(BytesIO(source_bytes)) as before, ZipFile(BytesIO(output.getvalue())) as after:
    assert all(before.read(part) == after.read(part) for part in others)
    assert before.read(target) != after.read(target)
reopened = openpyxl.load_workbook(BytesIO(output.getvalue()), read_only=True, data_only=True)
assert reopened["Sheet 63"]["A1"].value == 37
assert reopened["Sheet 0"]["A1"].value is None and reopened["Sheet 32"]["A1"].value is None
print("64-sheet ZIP part identity, untouched bytes, and OpenPyXL reopen: passed")
