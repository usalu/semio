from io import BytesIO
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from xml.etree import ElementTree as ET
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font

root = Path(__file__).resolve().parents[7]
fixture = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/🎨️inherited-style/source-presence-cases.tsv"
for line in fixture.read_text().splitlines():
    name, cell, expected, explicit = line.split("\t")
    book = Workbook()
    sheet = book.active
    for i in range(1, 4):
        sheet.cell(8, i).font = Font(name=f"Oracle{i}")
    original = BytesIO()
    book.save(original)
    source = ZipFile(BytesIO(original.getvalue()))
    output = BytesIO()
    with ZipFile(output, "w", ZIP_DEFLATED) as target:
        for entry in source.infolist():
            data = source.read(entry.filename)
            if entry.filename == "xl/worksheets/sheet1.xml":
                ns = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
                xml = ET.fromstring(data)
                rows = xml.find(ns + "sheetData")
                row = ET.Element(ns + "row", {"r": "2", "s": "3", "customFormat": "1"})
                if cell != "-":
                    attrs = {"r": "B2"}
                    if cell != "inherit": attrs["s"] = cell
                    ET.SubElement(row, ns + "c", attrs)
                rows.insert(0, row)
                data = ET.tostring(xml)
            target.writestr(entry, data)
    loaded = load_workbook(BytesIO(output.getvalue())).active
    assert loaded.row_dimensions[2].style_id == 3, name
    assert ((2, 2) in loaded._cells) == (cell != "-"), name
    if cell not in ("-", "inherit"):
        assert loaded["B2"].style_id == int(expected), name
    assert (cell not in ("-", "inherit")) == (explicit == "true"), name
print("openpyxl physical cell and explicit style IDs passed")
