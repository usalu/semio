from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZIP_DEFLATED, ZipFile
import sys

for path in Path(".venv/lib").glob("python*/site-packages"):
    sys.path.insert(0, str(path))
import openpyxl

ticket = Path(__file__).resolve().parent
lines = (ticket / "🗑️generated/store-array-vacant-inline-flush/witness.txt").read_text().splitlines()
rows = [line.removeprefix("FLUSH-XML ") for line in lines if line.startswith("FLUSH-XML ")]
assert len(rows) == 3
expected = {"inlineStr": (" leading & <λ> ", "s"), "e": ("#N/A", "e"), "n": (12.25, "n")}
archive = BytesIO()
openpyxl.Workbook().save(archive)
archive.seek(0)
with ZipFile(archive) as source:
    files = {name: source.read(name) for name in source.namelist()}
for row in rows:
    kind = "inlineStr" if 't="inlineStr"' in row else "e" if 't="e"' in row else "n"
    xml = f'<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:p="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:z="urn:foreign"><sheetData>{row}</sheetData></worksheet>'.encode()
    root = ET.fromstring(xml)
    children = list(root[0][0])
    assert [child.attrib.get("r", "foreign") for child in children] == ["A4", "foreign", "D4", "G4"]
    authored = BytesIO()
    with ZipFile(authored, "w", ZIP_DEFLATED) as target:
        for name, content in files.items():
            target.writestr(name, xml if name == "xl/worksheets/sheet1.xml" else content)
    authored.seek(0)
    actual = openpyxl.load_workbook(authored).active["D4"]
    assert (actual.value, actual.data_type) == expected.pop(kind)
assert not expected
print("PASS openpyxl reads all three flushed rows")
