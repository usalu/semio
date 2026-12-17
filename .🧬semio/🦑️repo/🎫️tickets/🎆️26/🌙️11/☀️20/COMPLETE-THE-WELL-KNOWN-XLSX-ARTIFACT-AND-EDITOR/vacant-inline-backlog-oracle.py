from io import BytesIO
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile
import sys

for path in Path(".venv/lib").glob("python*/site-packages"):
    sys.path.insert(0, str(path))
import openpyxl

ticket = Path(__file__).resolve().parent
lines = (ticket / "🗑️generated/store-array-vacant-inline-backlog/witness.txt").read_text().splitlines()
cells = [line.removeprefix("VACANT-XML ") for line in lines if line.startswith("VACANT-XML ")]
assert len(cells) == 3
expected = {"inlineStr": (" leading & <λ> ", "s"), "e": ("#N/A", "e"), "n": (12.25, "n")}
archive = BytesIO()
openpyxl.Workbook().save(archive)
archive.seek(0)
with ZipFile(archive) as source:
    files = {name: source.read(name) for name in source.namelist()}
for cell in cells:
    kind = "inlineStr" if 't="inlineStr"' in cell else "e" if 't="e"' in cell else "n"
    xml = f'<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:p="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="4">{cell}</row></sheetData></worksheet>'.encode()
    authored = BytesIO()
    with ZipFile(authored, "w", ZIP_DEFLATED) as target:
        for name, content in files.items():
            target.writestr(name, xml if name == "xl/worksheets/sheet1.xml" else content)
    authored.seek(0)
    actual = openpyxl.load_workbook(authored).active["D4"]
    assert (actual.value, actual.data_type) == expected.pop(kind)
assert not expected
print("PASS openpyxl reads all three Rust-authored backlog cells")
