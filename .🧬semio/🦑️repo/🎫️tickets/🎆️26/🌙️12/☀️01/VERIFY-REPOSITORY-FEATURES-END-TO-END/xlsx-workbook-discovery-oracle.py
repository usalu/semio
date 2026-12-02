"""📘 Verify ordered workbook names and relationship IDs in both XLSX profiles."""
from io import BytesIO
import json
from pathlib import Path
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
sys.path[:0] = [str(generated / name) for name in ("openpyxl", "calamine")]
from openpyxl import Workbook, load_workbook
from python_calamine import CalamineWorkbook

expected = json.loads((ticket / "xlsx-workbook-discovery-cases.json").read_bytes())["sheets"]
book = Workbook()
book.active.title = expected[0][0]
for name, _ in expected[1:]:
    book.create_sheet(name)
transitional = BytesIO()
book.save(transitional)
book.close()

names = [name for name, _ in expected]
control = load_workbook(BytesIO(transitional.getvalue()))
assert control.sheetnames == names
control.close()

transitional_namespaces = (
    "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
)
strict_namespaces = (
    "http://purl.oclc.org/ooxml/spreadsheetml/main",
    "http://purl.oclc.org/ooxml/officeDocument/relationships",
)
strict = BytesIO()
with ZipFile(transitional) as before, ZipFile(strict, "w") as after:
    for path in before.namelist():
        data = before.read(path)
        if path.endswith((".xml", ".rels")):
            for original, replaced in zip(transitional_namespaces, strict_namespaces):
                data = data.replace(original.encode(), replaced.encode())
        after.writestr(path, data)

for profile, workbook, (sheet_namespace, rel_namespace) in (
    ("transitional", transitional, transitional_namespaces),
    ("strict", strict, strict_namespaces),
):
    assert CalamineWorkbook.from_filelike(BytesIO(workbook.getvalue())).sheet_names == names
    with ZipFile(workbook) as archive:
        root = ET.fromstring(archive.read("xl/workbook.xml"))
        ns = {"s": sheet_namespace}
        rel = "{" + rel_namespace + "}id"
        actual = [[node.attrib["name"], node.attrib[rel]] for node in root.findall("s:sheets/s:sheet", ns)]
    assert actual == expected, (profile, actual, expected)
    print(f"{profile}: Calamine and workbook XML matched {len(actual)} ordered sheet references")
