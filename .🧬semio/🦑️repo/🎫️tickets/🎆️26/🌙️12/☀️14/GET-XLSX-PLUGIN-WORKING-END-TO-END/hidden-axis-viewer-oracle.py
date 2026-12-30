from io import BytesIO
from pathlib import Path
from zipfile import ZipFile
import json

from openpyxl import Workbook, load_workbook
from openpyxl.utils import get_column_letter

case = json.loads(next(Path("✏️s").rglob("hidden-axis-viewer.json")).read_text())
blank = BytesIO()
Workbook().save(blank)
candidate = BytesIO()
with ZipFile(blank) as source, ZipFile(candidate, "w") as archive:
    for name in source.namelist():
        archive.writestr(name, case["xml"] if name == "xl/worksheets/sheet1.xml" else source.read(name))
sheet = load_workbook(candidate).active
rows = [i for i in range(1, sheet.max_row + 2) if not sheet.row_dimensions[i].hidden]
columns = [get_column_letter(i) for i in range(1, sheet.max_column + 2) if not sheet.column_dimensions[get_column_letter(i)].hidden]
cells = [[str(sheet[f"{column}{row}"].value) if sheet[f"{column}{row}"].value is not None else "" for column in columns] for row in rows]
assert rows == case["rows"] and columns == case["columns"] and cells == case["cells"]
assert [[sheet[f"{column}{row}"].coordinate for column in columns] for row in rows] == case["cellDescriptions"]
assert sheet.freeze_panes == "C3"
assert sheet["A2"].value == 271 and sheet["B1"].value == 172
print("read-only visible projection: rows", rows, "columns", columns, "authored freeze", sheet.freeze_panes)
