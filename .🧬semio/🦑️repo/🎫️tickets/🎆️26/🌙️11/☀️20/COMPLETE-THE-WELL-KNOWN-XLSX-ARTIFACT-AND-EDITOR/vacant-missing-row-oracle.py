from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZIP_DEFLATED, ZipFile
import sys

for path in Path(".venv/lib").glob("python*/site-packages"):
    sys.path.insert(0, str(path))
import openpyxl

ticket = Path(__file__).resolve().parent
lines = (ticket / "🗑️generated/store-array-vacant-missing-row/witness.txt").read_text().splitlines()
rows = [line.removeprefix("ROW-XML ") for line in lines if line.startswith("ROW-XML ")]
assert len(rows) == 1
ns = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
xml = f'<worksheet xmlns="{ns}" xmlns:s="{ns}"><sheetData>{rows[0]}</sheetData></worksheet>'.encode()
row = ET.fromstring(xml)[0][0]
assert row.attrib["r"] == "5" and [cell.attrib["r"] for cell in row] == ["A5", "C5", "E5"]
source = BytesIO()
openpyxl.Workbook().save(source)
source.seek(0)
result = BytesIO()
with ZipFile(source) as archive, ZipFile(result, "w", ZIP_DEFLATED) as target:
    for name in archive.namelist():
        target.writestr(name, xml if name == "xl/worksheets/sheet1.xml" else archive.read(name))
result.seek(0)
sheet = openpyxl.load_workbook(result).active
assert (sheet["A5"].value, sheet["A5"].data_type) == (12.25, "n")
assert (sheet["C5"].value, sheet["C5"].data_type) == ("#N/A", "e")
assert (sheet["E5"].value, sheet["E5"].data_type) == (" leading & <λ> ", "s")
print("PASS openpyxl reads the authored sparse row")
