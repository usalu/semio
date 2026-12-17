from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZIP_DEFLATED, ZipFile
import sys

for path in Path(".venv/lib").glob("python*/site-packages"):
    sys.path.insert(0, str(path))
import openpyxl
import xlsxwriter

ticket = Path(__file__).resolve().parent
lines = (ticket / "🗑️generated/store-array-vacant-shared-index/witness.txt").read_text().splitlines()
cells = [line.removeprefix("SHARED-XML ").split(" ", 1) for line in lines if line.startswith("SHARED-XML ")]
assert len(cells) == 2
source = BytesIO()
book = xlsxwriter.Workbook(source, {"in_memory": True})
sheet = book.add_worksheet()
sheet.write_string("A1", "alpha")
sheet.write_string("A2", "beta")
book.close()
source.seek(0)
with ZipFile(source) as archive:
    files = {name: archive.read(name) for name in archive.namelist()}
ns = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
root = ET.fromstring(files["xl/worksheets/sheet1.xml"])
for address, index in [("A1", "0"), ("A2", "1")]:
    cell = root.find(f".//{{{ns}}}c[@r='{address}']")
    assert cell.attrib["t"] == "s" and cell.find(f"{{{ns}}}v").text == index
for index, cell in cells:
    xml = f'<worksheet xmlns="{ns}" xmlns:s="{ns}"><sheetData><row r="7">{cell}</row></sheetData></worksheet>'.encode()
    result = BytesIO()
    with ZipFile(result, "w", ZIP_DEFLATED) as target:
        for name, content in files.items():
            target.writestr(name, xml if name == "xl/worksheets/sheet1.xml" else content)
    result.seek(0)
    actual = openpyxl.load_workbook(result).active["B7"]
    assert actual.value == {"0": "alpha", "1": "beta"}[index] and actual.data_type == "s"
print("PASS xlsxwriter encoding and openpyxl reads Rust-authored shared-index cells")
