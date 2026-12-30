"""Check a saved defined-name workbook with lxml and openpyxl."""
from collections import Counter
from io import BytesIO
import json
from pathlib import Path
from sys import argv
from zipfile import ZipFile, ZIP_DEFLATED

from lxml import etree
from openpyxl import load_workbook

fixture = json.loads(Path(argv[2]).read_text(encoding="utf-8"))
source = Path(argv[1]).read_bytes()
with ZipFile(BytesIO(source)) as package:
    nodes = etree.fromstring(package.read("xl/workbook.xml")).xpath("./*[local-name()='definedNames']/*[local-name()='definedName']")
    actual = Counter((node.get("name"), int(node.get("localSheetId")) if node.get("localSheetId") is not None else None, node.text, node.get("hidden", "0") in ("1", "true")) for node in nodes)
    expected = Counter((item["name"], item["localSheetId"], item["expression"], item["hidden"]) for item in fixture["names"])
    assert actual == expected, (actual, expected)
    normalized = BytesIO()
    with ZipFile(normalized, "w", ZIP_DEFLATED) as output:
        for entry in package.infolist():
            data = package.read(entry.filename)
            if entry.filename.endswith((".xml", ".rels")):
                data = data.replace(b"http://purl.oclc.org/ooxml/spreadsheetml/main", b"http://schemas.openxmlformats.org/spreadsheetml/2006/main").replace(b"http://purl.oclc.org/ooxml/officeDocument/relationships", b"http://schemas.openxmlformats.org/officeDocument/2006/relationships")
            output.writestr(entry.filename, data)
normalized.seek(0)
book = load_workbook(normalized)
assert book.sheetnames == fixture["sheets"]
for item in fixture["names"]:
    index = item["localSheetId"]
    owner = book.defined_names if index is None else book.worksheets[index].defined_names
    name = owner[item["name"]]
    assert (name.attr_text, bool(name.hidden), name.localSheetId) == (item["expression"], item["hidden"], index)
print(f"{len(fixture['names'])} saved defined names preserve scope, expression and hidden state")
