from io import BytesIO
from pathlib import Path
from xml.sax.saxutils import escape
from zipfile import ZIP_DEFLATED, ZipFile
import csv
import re
import struct
import sys

for path in Path(".venv/lib").glob("python*/site-packages"):
    sys.path.insert(0, str(path))
import openpyxl
import xlsxwriter

ticket = Path(__file__).resolve().parent
with (ticket / "prior-shared-index-cases.tsv").open(newline="") as source:
    cases = list(csv.DictReader(source, delimiter="\t"))
rows = []
for case in cases:
    lexical = case["lexical"].replace("\\t", "\t").replace("\\n", "\n")
    trimmed = lexical.strip()
    parsed = int(trimmed) if re.fullmatch(r"\+?[0-9]+", trimmed) else None
    if parsed is not None and parsed > (1 << (struct.calcsize("P") * 8)) - 1:
        parsed = None
    assert ("invalid" if parsed is None else str(parsed)) == case["lexical_result"]
    assert (parsed is not None and parsed < 2) == (case["authorized"] == "yes")
    if case["authorized"] == "yes":
        rows.append((lexical, parsed))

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
body = "".join(f'<row r="{i}"><c r="A{i}" t="s"><v>{escape(value)}</v></c></row>' for i, (value, _) in enumerate(rows, 1))
xml = f'<worksheet xmlns="{ns}"><sheetData>{body}</sheetData></worksheet>'.encode()
result = BytesIO()
with ZipFile(result, "w", ZIP_DEFLATED) as target:
    for name, content in files.items():
        target.writestr(name, xml if name == "xl/worksheets/sheet1.xml" else content)
result.seek(0)
sheet = openpyxl.load_workbook(result).active
for i, (_, index) in enumerate(rows, 1):
    assert (sheet.cell(i, 1).value, sheet.cell(i, 1).data_type) == (["alpha", "beta"][index], "s")
print("PASS independent lexical/range cases and openpyxl valid prior values")
