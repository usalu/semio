"""🧮 Create independent array-authoring input and expected packages."""

import sys
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile

root = Path(__file__).parent
generated = root / "🗑️generated"
sys.path.insert(0, str(generated / "calamine"))
sys.path.insert(0, str(generated / "openpyxl"))
sys.path.extend(str(p) for p in (Path.home() / ".cache/uv/archive-v0").glob("*") if (p / "xlsxwriter/__init__.py").is_file())
import openpyxl
import xlsxwriter
from python_calamine import CalamineWorkbook

for case in ("vacant", "created", "occupied", "overlap"):
    path = generated / f"array-create-{case}.xlsx"
    book = xlsxwriter.Workbook(str(path))
    sheet = book.add_worksheet("Sheet1")
    for row, value in enumerate((1, 2, 3), 1):
        sheet.write_number(row, 0, value)
    if case == "created":
        sheet.write_array_formula("B2:B4", "{=A2:A4*3}", None, 3)
        sheet.write_number("B3", 6)
        sheet.write_number("B4", 9)
    if case == "occupied":
        sheet.write_string("B3", "preserve me")
    if case == "overlap":
        sheet.write_array_formula("B3:C4", "{=A2:A3*2}", None, 2)
    book.close()
    independent = openpyxl.load_workbook(path, data_only=False)["Sheet1"]
    values = CalamineWorkbook.from_path(str(path)).get_sheet_by_index(0).to_python(skip_empty_area=False)
    with ZipFile(path) as archive:
        xml = ET.fromstring(archive.read("xl/worksheets/sheet1.xml"))
    ns = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
    formulas = {c.attrib["r"]: c.find(ns + "f") for c in xml.iter(ns + "c") if c.find(ns + "f") is not None}
    assert [values[row][0] for row in (1, 2, 3)] == [1, 2, 3]
    if case == "created":
        assert independent.array_formulae == {"B2": "B2:B4"}
        assert independent["B2"].value.text == "=A2:A4*3"
        assert formulas["B2"].attrib == {"t": "array", "ref": "B2:B4"}
        assert [values[row][1] for row in (1, 2, 3)] == [3, 6, 9]
    elif case == "occupied":
        assert independent["B3"].value == values[2][1] == "preserve me"
        assert not formulas
    elif case == "overlap":
        assert independent.array_formulae == {"B3": "B3:C4"}
        assert formulas["B3"].attrib == {"t": "array", "ref": "B3:C4"}
    else:
        assert all(independent[address].value is None for address in ("B2", "B3", "B4")) and not formulas
    print(case, path)
