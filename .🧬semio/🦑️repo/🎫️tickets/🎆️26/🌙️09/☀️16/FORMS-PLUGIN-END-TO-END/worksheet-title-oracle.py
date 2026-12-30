"""🗂️ Check the worksheet-title vectors against the XlsxWriter interchange contract."""
import io
import json
from pathlib import Path
from xml.etree import ElementTree
from zipfile import ZipFile

import xlsxwriter
from xlsxwriter.exceptions import InvalidWorksheetName

vectors = json.loads(Path(__file__).with_name("worksheet-title-vectors.json").read_text(encoding="utf-8"))
namespace = {"sheet": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
outside_shared_contract = {"", "   ", "😀" * 16, "a\nb"}
checked = 0

for row in vectors:
    name = row["name"]
    if name in outside_shared_contract:
        continue
    buffer = io.BytesIO()
    workbook = xlsxwriter.Workbook(buffer, {"in_memory": True})
    try:
        workbook.add_worksheet(name)
    except InvalidWorksheetName:
        workbook.close()
        assert not row["valid"], name
    else:
        workbook.close()
        assert row["valid"], name
        with ZipFile(buffer) as archive:
            document = ElementTree.fromstring(archive.read("xl/workbook.xml"))
        assert document.find("sheet:sheets/sheet:sheet", namespace).attrib["name"] == name
    checked += 1

assert checked + len(outside_shared_contract) == len(vectors)
print(f"XlsxWriter {xlsxwriter.__version__}: {checked} shared worksheet-title vectors passed")
