"""🧪 Verify destination-local appended style dependencies with openpyxl."""
from copy import deepcopy
from io import BytesIO
from datetime import datetime
from xml.etree import ElementTree as ET
from zipfile import ZipFile, ZIP_DEFLATED
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font, PatternFill, Border, Side

namespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
ns = {"s": namespace}

def package(workbook):
    data = BytesIO()
    workbook.save(data)
    data.seek(0)
    with ZipFile(data) as archive:
        return {entry.filename: archive.read(entry.filename) for entry in archive.infolist()}

source, target = Workbook(), Workbook()
cell = source.active["A1"]
cell.value = "styled"
cell.font = Font(name="Example", bold=True, color="FF112233")
cell.fill = PatternFill("solid", fgColor="FFABCDEF")
cell.border = Border(left=Side(style="thin"))
source.active["A2"] = 45292
source.active["A2"].number_format = "yyyy-mm-dd"
target.active["A1"] = "styled"
target.active["A2"] = 45292
target.active["A2"].number_format = "0.00##"
source_parts, target_parts = package(source), package(target)
source_styles = ET.fromstring(source_parts["xl/styles.xml"])
target_styles = ET.fromstring(target_parts["xl/styles.xml"])
source_xfs = source_styles.find("s:cellXfs", ns)
xf = deepcopy(list(source_xfs)[cell.style_id])
for collection, attr in (("fonts", "fontId"), ("fills", "fillId"), ("borders", "borderId")):
    source_table = source_styles.find("s:" + collection, ns)
    target_table = target_styles.find("s:" + collection, ns)
    node = deepcopy(list(source_table)[int(xf.get(attr))])
    xf.set(attr, str(len(target_table)))
    target_table.append(node)
    target_table.set("count", str(len(target_table)))
target_xfs = target_styles.find("s:cellXfs", ns)
style_index = len(target_xfs)
target_xfs.append(xf)
target_xfs.set("count", str(len(target_xfs)))
date_xf = deepcopy(list(source_xfs)[source.active["A2"].style_id])
source_nums = source_styles.find("s:numFmts", ns)
target_nums = target_styles.find("s:numFmts", ns)
source_num = next(node for node in source_nums if node.get("numFmtId") == date_xf.get("numFmtId"))
new_num = deepcopy(source_num)
new_id = max(int(node.get("numFmtId")) for node in target_nums) + 1
new_num.set("numFmtId", str(new_id))
target_nums.append(new_num)
target_nums.set("count", str(len(target_nums)))
date_xf.set("numFmtId", str(new_id))
source_bases = source_styles.find("s:cellStyleXfs", ns)
target_bases = target_styles.find("s:cellStyleXfs", ns)
base = deepcopy(list(source_bases)[int(date_xf.get("xfId", "0"))])
date_xf.set("xfId", str(len(target_bases)))
target_bases.append(base)
target_bases.set("count", str(len(target_bases)))
date_index = len(target_xfs)
target_xfs.append(date_xf)
target_xfs.set("count", str(len(target_xfs)))
target_parts["xl/styles.xml"] = ET.tostring(target_styles, encoding="utf-8", xml_declaration=True)
sheet = ET.fromstring(target_parts["xl/worksheets/sheet1.xml"])
sheet.find(".//s:c[@r='A1']", ns).set("s", str(style_index))
sheet.find(".//s:c[@r='A2']", ns).set("s", str(date_index))
target_parts["xl/worksheets/sheet1.xml"] = ET.tostring(sheet, encoding="utf-8", xml_declaration=True)
result = BytesIO()
with ZipFile(result, "w", ZIP_DEFLATED) as archive:
    for name, data in target_parts.items():
        archive.writestr(name, data)
result.seek(0)
sheet = load_workbook(result).active
read = sheet["A1"]
assert read.value == "styled" and read.font.bold and read.font.color.rgb == "FF112233"
assert read.fill.fgColor.rgb == "FFABCDEF" and read.border.left.style == "thin"
assert sheet["A2"].value == datetime(2024, 1, 1) and sheet["A2"].number_format == "yyyy-mm-dd"
print("openpyxl dependency bundle and custom date package oracle passed")
