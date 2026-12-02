"""📄 Verify worksheet relationship resolution against an OpenPyXL package."""
from io import BytesIO
from pathlib import Path
from zipfile import ZipFile
import json
import posixpath
import sys
import xml.etree.ElementTree as ET

cache = Path.home() / ".cache/uv/archive-v0"
sys.path[:0] = [str(p) for p in cache.glob("*") if any((p / module / "__init__.py").is_file() for module in ("openpyxl", "et_xmlfile"))]
from openpyxl import Workbook, load_workbook

case = json.loads(Path(__file__).with_name("xlsx-worksheet-relationship-cases.json").read_text())
book = Workbook()
book.active.title = case["name"]
out = BytesIO()
book.save(out)
assert load_workbook(BytesIO(out.getvalue())).sheetnames == [case["name"]]
with ZipFile(BytesIO(out.getvalue())) as archive:
    workbook = ET.fromstring(archive.read("xl/workbook.xml"))
    sheets = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
    relname = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"
    sheet = workbook.find("s:sheets/s:sheet", sheets)
    assert sheet.attrib["name"] == case["name"] and sheet.attrib[relname] == case["relationshipId"]
    rels = ET.fromstring(archive.read("xl/_rels/workbook.xml.rels"))
    relation = next(item for item in rels if item.attrib["Id"] == case["relationshipId"])
    target = relation.attrib["Target"]
    path = target[1:] if target.startswith("/") else posixpath.normpath(posixpath.join("xl", target))
    assert path == case["worksheetPath"] and path in archive.namelist(), path
    root = ET.fromstring(archive.read(path))
    assert root.tag.endswith("}worksheet")
print("OpenPyXL workbook sheet relationship and XML part matched")
