from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZIP_DEFLATED, ZipFile
import sys

for path in Path(".venv/lib").glob("python*/site-packages"):
    sys.path.insert(0, str(path))
import openpyxl

ticket = Path(__file__).resolve().parent
lines = (ticket / "🗑️generated/store-array-vacant-row-sheetdata/witness.txt").read_text().splitlines()
sheetdata = [line.removeprefix("SHEETDATA-XML ") for line in lines if line.startswith("SHEETDATA-XML ")]
assert len(sheetdata) == 1
ns = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
xml = f'<worksheet xmlns="{ns}" xmlns:s="{ns}">{sheetdata[0]}</worksheet>'.encode()
root = ET.fromstring(xml)
assert [row.attrib["r"] for row in root[0]] == ["5", "8"]
source = BytesIO()
openpyxl.Workbook().save(source)
source.seek(0)
result = BytesIO()
with ZipFile(source) as archive, ZipFile(result, "w", ZIP_DEFLATED) as target:
    for name in archive.namelist():
        target.writestr(name, xml if name == "xl/worksheets/sheet1.xml" else archive.read(name))
result.seek(0)
sheet = openpyxl.load_workbook(result).active
for address, expected in {"A5": (12.25, "n"), "C5": ("#N/A", "e"), "E5": (" leading & <λ> ", "s"), "F8": (9, "n")}.items():
    assert (sheet[address].value, sheet[address].data_type) == expected
print("PASS openpyxl reads the flushed sheetData")
