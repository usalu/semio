"""🎨 Validate style references and worksheet dimension records with openpyxl."""
from io import BytesIO
from pathlib import Path
from copy import copy
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font

cases = Path(__file__).parents[7] / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/🎨️inherited-style/source-style-cases.tsv"
for line in cases.read_text().splitlines():
    name, cell, row, custom, column, expected = line.split("\t")
    book = Workbook()
    sheet = book.active
    styles = [None]
    for index in range(1, 5):
        seed = sheet.cell(10, index)
        seed.font = Font(name=f"fixture-{index}")
        assert seed.style_id == index
        styles.append(copy(seed._style))
    if column != "-":
        sheet.column_dimensions["B"]._style = copy(styles[int(column)])
    if row != "-" and custom == "1":
        sheet.row_dimensions[2]._style = copy(styles[int(row)])
    if cell not in ("-", "0"):
        sheet["B2"]._style = copy(styles[int(cell)])
    stream = BytesIO()
    book.save(stream)
    stream.seek(0)
    restored = load_workbook(stream)
    source = restored.active
    if cell == "0":
        assert int(expected) == 0
    elif cell != "-":
        assert source["B2"].style_id == int(expected), name
    elif row != "-" and custom == "1":
        assert source.row_dimensions[2].style_id == int(expected), name
    elif column != "-":
        assert source.column_dimensions["B"].style_id == int(expected), name
    else:
        assert source["B2"].style_id == int(expected), name
    restored.close()
    book.close()
from zipfile import ZipFile, ZIP_DEFLATED
from xml.etree import ElementTree as ET

book = Workbook()
sheet = book.active
styles = [None]
for index in range(1, 5):
    seed = sheet.cell(10, index)
    seed.font = Font(name=f"wide-{index}")
    assert seed.style_id == index
    styles.append(copy(seed._style))
sheet.column_dimensions["A"].min = 1
sheet.column_dimensions["A"].max = 16384
sheet.column_dimensions["A"]._style = copy(styles[3])
sheet.row_dimensions[2]._style = copy(styles[2])
sheet["XFD3"]._style = copy(styles[4])
stream = BytesIO()
book.save(stream)
stream.seek(0)
ns = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
with ZipFile(stream) as archive:
    files = {name: archive.read(name) for name in archive.namelist()}
root = ET.fromstring(files["xl/worksheets/sheet1.xml"])
data = root.find(f"{{{ns}}}sheetData")
row2 = next(row for row in data if row.get("r") == "2")
ET.SubElement(row2, f"{{{ns}}}c", {"r": "A2", "s": "0"})
files["xl/worksheets/sheet1.xml"] = ET.tostring(root, encoding="utf-8", xml_declaration=True)
patched = BytesIO()
with ZipFile(patched, "w", ZIP_DEFLATED) as archive:
    for name, content in files.items():
        archive.writestr(name, content)
patched.seek(0)
restored = load_workbook(patched)
assert restored.active.column_dimensions["A"].style_id == 3
assert restored.active.row_dimensions[2].style_id == 2
assert restored.active["XFD3"].style_id == 4
assert row2.find(f"{{{ns}}}c").get("s") == "0"
column_xml = root.find(f"{{{ns}}}cols/{{{ns}}}col")
rows_xml = {int(row.get("r")): row for row in data}
wide = cases.with_name("source-wide.tsv")
for line in wide.read_text().splitlines():
    row, col, expected = map(int, line.split("\t"))
    row_xml = rows_xml.get(row)
    cell_xml = None if row_xml is None else next((cell for cell in row_xml if cell.tag == f"{{{ns}}}c" and cell.get("r") == ("A" if col == 0 else "XFD") + str(row)), None)
    if cell_xml is not None and cell_xml.get("s") is not None:
        actual = int(cell_xml.get("s"))
    elif row_xml is not None and row_xml.get("customFormat") in ("1", "true"):
        actual = int(row_xml.get("s", "0"))
    elif int(column_xml.get("min")) <= col + 1 <= int(column_xml.get("max")):
        actual = int(column_xml.get("style", "0"))
    else:
        actual = 0
    assert actual == expected
restored.close()
book.close()
print("source style reference and wide XML cases passed")
