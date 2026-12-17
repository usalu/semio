from io import BytesIO
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile
import sys

for path in Path(".venv/lib").glob("python*/site-packages"):
    sys.path.insert(0, str(path))
import openpyxl

ticket = Path(__file__).resolve().parent
xml = (ticket / "🗑️generated/store-array-vacant-inline-cell/cell.xml").read_bytes()
assert b'<s:c r="AA7" t="inlineStr">' in xml
assert b'xml:space="preserve"' in xml and b'&amp;' in xml and b'&lt;' in xml
archive = BytesIO()
openpyxl.Workbook().save(archive)
archive.seek(0)
with ZipFile(archive) as source:
    files = {name: source.read(name) for name in source.namelist()}
files["xl/worksheets/sheet1.xml"] = xml
authored = BytesIO()
with ZipFile(authored, "w", ZIP_DEFLATED) as target:
    for name, content in files.items():
        target.writestr(name, content)
authored.seek(0)
cell = openpyxl.load_workbook(authored).active["AA7"]
assert cell.data_type == "s" and cell.value == " leading & <λ> "
print("PASS openpyxl reads full Rust-authored inline cell")
