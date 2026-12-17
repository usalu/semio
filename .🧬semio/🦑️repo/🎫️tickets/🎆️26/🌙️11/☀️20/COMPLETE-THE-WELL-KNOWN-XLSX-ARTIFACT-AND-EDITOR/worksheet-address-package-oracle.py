"""📐 Verify worksheet address fields against independently generated XLSX files."""
import csv
from io import BytesIO
from pathlib import Path
import posixpath
import sys
from zipfile import ZipFile
from lxml import etree
from openpyxl import Workbook

with Path(sys.argv[1]).open(newline="", encoding="utf-8") as source:
    cases = list(csv.DictReader(source, delimiter="\t"))
for case in cases:
    book = Workbook()
    active = book.active
    active.title = case["sheet"]
    active.cell(1, 1, "source")
    stream = BytesIO()
    book.save(stream)
    with ZipFile(stream) as package:
        workbook = etree.fromstring(package.read("xl/workbook.xml"))
        sheet = workbook.xpath("//*[local-name()='sheet']")[0]
        assert sheet.get("name") == case["sheet"]
        ref = next(value for name, value in sheet.attrib.items() if etree.QName(name).localname == "id")
        relationships = etree.fromstring(package.read("xl/_rels/workbook.xml.rels"))
        target = next(item.get("Target") for item in relationships if item.get("Id") == ref)
        part = target.lstrip("/") if target.startswith("/") else posixpath.normpath("xl/" + target)
        worksheet = etree.fromstring(package.read(part))
        index, data = next((idx, child) for idx, child in enumerate(worksheet) if etree.QName(child).localname == "sheetData")
        assert (part, str(index), etree.QName(data).namespace, etree.QName(data).localname) == (
            case["part"], case["path"], case["namespace"], case["local"],
        ), case
print(f"OpenPyXL and lxml verified {len(cases)} worksheet address fixtures")
