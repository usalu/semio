from io import BytesIO
from zipfile import ZipFile
from xml.etree import ElementTree as E
from openpyxl import Workbook, load_workbook

book = Workbook()
book.active.title = "Keep"
victim = book.create_sheet("Budget")
victim["A1"] = "important data"
book.security.lockStructure = True
book.security.set_workbook_password("test")
victim.protection.sheet = True
buf = BytesIO()
book.save(buf)
buf.seek(0)
with ZipFile(buf) as archive:
    ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
    wb = E.fromstring(archive.read("xl/workbook.xml"))
    sheet = E.fromstring(archive.read("xl/worksheets/sheet2.xml"))
    assert wb.find("s:workbookProtection", ns).get("lockStructure") == "1"
    assert sheet.find("s:sheetProtection", ns).get("sheet") == "1"
    assert sheet.find("s:sheetData/s:row/s:c/s:is/s:t", ns).text == "important data"
buf.seek(0)
reopened = load_workbook(buf)
assert reopened.security.lockStructure and reopened["Budget"].protection.sheet
assert reopened["Budget"]["A1"].value == "important data"
print("Protected workbook and worksheet fixture round-trips with original data")

import json
from pathlib import Path
from lxml import etree

transitional = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
strict = "http://purl.oclc.org/ooxml/spreadsheetml/main"
boolean_schema = etree.XMLSchema(etree.fromstring(b'<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"><xs:element name="value" type="xs:boolean"/></xs:schema>'))
for case in json.loads(Path(__file__).with_name("workbook-structure-protection.json").read_text()):
    for workbook_ns in (transitional, strict):
        root = etree.Element("{" + workbook_ns + "}workbook")
        if case["ns"]:
            element = etree.SubElement(root, "{" + case["ns"] + "}workbookProtection")
            for k, v in case["attrs"].items():
                element.set(k, v)
                boolean_schema.assertValid(etree.fromstring(("<value>" + v + "</value>").encode()))
        match = root.find("{" + workbook_ns + "}workbookProtection")
        actual = match is not None and match.get("lockStructure", "false") in ("true", "1")
        expected = case["locked"] and case["ns"] == workbook_ns
        assert actual == expected, (case["id"], workbook_ns)
    print(case["id"])
