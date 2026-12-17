from io import BytesIO
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile
import sys

for path in Path(".venv/lib").glob("python*/site-packages"):
    sys.path.insert(0, str(path))
import openpyxl
import xlsxwriter

ticket = Path(__file__).resolve().parent
lines = (ticket / "🗑️generated/store-shared-index-writer/witness.txt").read_text().splitlines()
cells = [line.removeprefix("WRITER-XML ") for line in lines if line.startswith("WRITER-XML ")]
assert len(cells) == 1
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
xml = f'<worksheet xmlns="{ns}" xmlns:w="{ns}"><sheetData><row r="7">{cells[0]}</row></sheetData></worksheet>'.encode()
result = BytesIO()
with ZipFile(result, "w", ZIP_DEFLATED) as target:
    for name, content in files.items():
        target.writestr(name, xml if name == "xl/worksheets/sheet1.xml" else content)
result.seek(0)
actual = openpyxl.load_workbook(result).active["B7"]
assert (actual.value, actual.data_type) == ("beta", "s")
print("PASS openpyxl reads the catalog-authorized Store writer cell")
