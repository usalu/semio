"""🧮 Write and independently inspect array creation before/after witnesses."""

import io
import sys
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile

root = Path(__file__).parent
sys.path[:0] = [str(root / "🗑️generated" / "openpyxl"), str(root / "🗑️generated" / "calamine")]
import openpyxl
from openpyxl.worksheet.formula import ArrayFormula
from python_calamine import CalamineWorkbook

fixtures = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures")
for slug, anchor, ref, formula in [("➕array-create-multi", "B2", "B2:B4", "A2:A4*2"), ("➕array-create-single", "D5", "D5", "A2*3")]:
    directory = fixtures / slug
    directory.mkdir(exist_ok=True)
    workbook = openpyxl.Workbook()
    sheet = workbook.active
    sheet.title = "Inputs"
    for row, value in [(2, 1), (3, 5), (4, 3)]:
        sheet.cell(row, 1, value)
    sheet["F1"] = "untouched"
    before = io.BytesIO()
    workbook.save(before)
    sheet[anchor] = ArrayFormula(ref=ref, text="=" + formula)
    after = io.BytesIO()
    workbook.save(after)
    before_bytes, after_bytes = before.getvalue(), after.getvalue()
    (directory / "⬅️before.xlsx").write_bytes(before_bytes)
    (directory / "➡️after.xlsx").write_bytes(after_bytes)
    loaded = openpyxl.load_workbook(io.BytesIO(after_bytes), data_only=False)["Inputs"]
    assert loaded[anchor].value.ref == ref and loaded[anchor].value.text == "=" + formula
    b = CalamineWorkbook.from_filelike(io.BytesIO(before_bytes)).get_sheet_by_name("Inputs").to_python(skip_empty_area=False)
    a = CalamineWorkbook.from_filelike(io.BytesIO(after_bytes)).get_sheet_by_name("Inputs").to_python(skip_empty_area=False)
    assert a == b, (slug, a, b)
    with ZipFile(io.BytesIO(before_bytes)) as archive:
        document = ET.fromstring(archive.read("xl/worksheets/sheet1.xml"))
        sheet_data = next(index for index, child in enumerate(document) if child.tag.endswith("}sheetData"))
    print(slug, "sheetData nodePath", [sheet_data], "openpyxl array metadata and calamine grid verified")
