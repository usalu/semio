from io import BytesIO
from pathlib import Path
import json

from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula
from openpyxl.worksheet.table import Table

fixtures = next(Path("✏️s").rglob("worksheet-append-inert.json"))
for case in json.loads(fixtures.read_text())["cases"]:
    book = Workbook()
    for i, spec in enumerate(case["sheets"]):
        sheet = book.active if i == 0 else book.create_sheet()
        sheet.title = spec["name"]
        match spec["kind"]:
            case "scalar":
                sheet["A1"] = 42
            case "formula":
                sheet["A1"] = "=1+2"
            case "array":
                sheet["A1"] = ArrayFormula("A1:A2", "=ROW(A1:A2)")
            case "table":
                sheet.append(["Name"])
                sheet.append(["Item"])
                sheet.add_table(Table(displayName="Items", ref="A1:A2"))
    document = BytesIO()
    book.save(document)
    loaded = load_workbook(document)
    assert loaded.sheetnames == [spec["name"] for spec in case["sheets"]]
    eligible = all(not sheet.tables and all(cell.data_type != "f" for row in sheet.iter_rows() for cell in row)
                   for sheet in loaded.worksheets)
    assert (len(loaded.worksheets) if eligible else None) == case["eligible"], case["id"]
    print(case["id"], case["eligible"])
