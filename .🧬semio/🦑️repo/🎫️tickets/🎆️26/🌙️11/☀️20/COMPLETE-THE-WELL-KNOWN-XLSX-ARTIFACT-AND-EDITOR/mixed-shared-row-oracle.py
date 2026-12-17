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
lines = (ticket / "🗑️generated/store-mixed-shared-row/witness.txt").read_text().splitlines()
rows = [line.removeprefix("MIXED-ROW ") for line in lines if line.startswith("MIXED-ROW ")]
assert len(rows) == 1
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
xml = f'<worksheet xmlns="{ns}" xmlns:w="{ns}"><sheetData>{rows[0]}</sheetData></worksheet>'.encode()
assert [cell.attrib["r"] for cell in ET.fromstring(xml)[0][0]] == ["A7", "B7", "C7"]
result = BytesIO()
with ZipFile(result, "w", ZIP_DEFLATED) as target:
    for name, content in files.items():
        target.writestr(name, xml if name == "xl/worksheets/sheet1.xml" else content)
result.seek(0)
sheet = openpyxl.load_workbook(result).active
for address, expected in {"A7": (12.5, "n"), "B7": ("beta", "s"), "C7": (9, "n")}.items():
    assert (sheet[address].value, sheet[address].data_type) == expected
print("PASS openpyxl reads the flushed mixed shared/number row")
