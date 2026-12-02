"""📋 Build independent positive and scalar-only clipboard oracle witnesses."""

import io
from pathlib import Path
import sys
from xml.etree import ElementTree as ET
from zipfile import ZipFile

cache = Path.home() / ".cache/uv/archive-v0"
sys.path.extend(str(p) for p in cache.glob("*") if (p / "xlsxwriter/__init__.py").is_file())
import xlsxwriter

generated = Path(__file__).parent / "🗑️generated"
part = "xl/worksheets/sheet1.xml"
transitional = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
strict = "http://purl.oclc.org/ooxml/spreadsheetml/main"
temporary = io.BytesIO()
with xlsxwriter.Workbook(temporary) as book:
    sheet = book.add_worksheet()
    for row, value in enumerate((4, 5, 6), 5):
        sheet.write_number(row, 0, value)
    sheet.write_array_formula("B6:B8", "{=A6:A8*2}", None, 8)
    sheet.write_number("B7", 10)
    sheet.write_number("B8", 12)
with ZipFile(temporary) as made:
    raw = made.read(part)

for profile, uri in (("transitional", transitional), ("strict", strict)):
    namespace = "{" + uri + "}"
    source = generated / f"array-formula-{profile}.xlsx"
    for mode in ("group", "scalar"):
        target = generated / f"array-clipboard-{profile}-{mode}.xlsx"
        with ZipFile(source) as incoming, ZipFile(target, "w") as outgoing:
            for entry in incoming.infolist():
                body = incoming.read(entry)
                if entry.filename == part:
                    worksheet = ET.fromstring(body)
                    rows = ET.fromstring(raw.replace(transitional.encode(), uri.encode())).find(namespace + "sheetData")
                    if mode == "scalar":
                        rows.find(".//" + namespace + "f").attrib.clear()
                    worksheet.find(namespace + "sheetData").extend(rows)
                    body = ET.tostring(worksheet, encoding="utf-8")
                outgoing.writestr(entry, body)
