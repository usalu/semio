from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZIP_DEFLATED, ZipFile
import sys

for path in Path(".venv/lib").glob("python*/site-packages"):
    sys.path.insert(0, str(path))
import openpyxl

ns = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
cases = ["#DIV/0!", "#N/A", "#VALUE!", "#REF!", "#NUM!", "#NAME?", "#NULL!"]
book = openpyxl.Workbook()
sheet = book.active
for row, value in enumerate(cases, 1):
    sheet.cell(row, 1, value)
archive = BytesIO()
book.save(archive)
archive.seek(0)
with ZipFile(archive) as source:
    files = {name: source.read(name) for name in source.namelist()}
root = ET.fromstring(files["xl/worksheets/sheet1.xml"])
for row, value in enumerate(cases, 1):
    cell = root.find(f".//{{{ns}}}c[@r='A{row}']")
    assert cell.attrib["t"] == "e"
    assert cell.find(f"{{{ns}}}v").text == value

files["xl/worksheets/sheet1.xml"] = (f'<worksheet xmlns="{ns}"><sheetData><row r="7"><c r="AA7" t="e"><v>#DIV/0!</v></c></row></sheetData></worksheet>').encode()
authored = BytesIO()
with ZipFile(authored, "w", ZIP_DEFLATED) as target:
    for name, content in files.items():
        target.writestr(name, content)
authored.seek(0)
cell = openpyxl.load_workbook(authored).active["AA7"]
assert cell.data_type == "e" and cell.value == "#DIV/0!"
print("PASS openpyxl error writer and authored error reader")
