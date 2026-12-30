import csv
import json
import math
import sys
from pathlib import Path

from formulas import ExcelModel
from openpyxl import load_workbook


folder = Path(sys.argv[1]).resolve()
fixture = json.loads(Path("✏️s/🔌️plugins/📑️tender/🧪️tests/spreadsheet-vat.json").read_text(encoding="utf-8"))
written = load_workbook(folder / "mixed.xlsx")
project = written["Project"]
positions = written["Positions"]
vat_column = next(cell.column for cell in positions[1] if cell.value == fixture["xlsxTaxColumn"])
with (folder / "mixed.csv").open(newline="", encoding="utf-8") as file:
    rows = list(csv.DictReader(file))
    assert {row["tax"] for row in rows} == {str(fixture["document"]["tax"])}
    csv_values = [row[fixture["csvTaxColumn"]] for row in rows if row["kind"] != "commercial"]
    assert csv_values == [str(item["tax"]) if "tax" in item else "" for item in fixture["document"]["items"]]

for row, item in enumerate(fixture["document"]["items"], 2):
    assert positions.cell(row, vat_column).value == item.get("tax")
assert positions.column_dimensions["K"].hidden and positions.column_dimensions["L"].hidden
cached = load_workbook(folder / "mixed.xlsx", data_only=True)
assert [cached["Project"][f"B{row}"].value for row in (9, 10, 11)] == [fixture["expected"][key] for key in ("net", "tax", "gross")]

project["B7"] = fixture["edited"]["defaultTax"]
for row in positions.iter_rows(min_row=2):
    if row[0].value == fixture["edited"]["id"]:
        positions.cell(row[0].row, vat_column).value = fixture["edited"]["itemTax"]
written.save(folder / "edited.xlsx")

def check_calculations(filename, expected):
    calculated = ExcelModel().loads(str(folder / filename)).finish().calculate()
    cells = {key.rsplit("!", 1)[-1]: value.value.item()
             for key, value in calculated.items()
             if key.endswith(("PROJECT'!B9", "PROJECT'!B10", "PROJECT'!B11"))}
    for cell, field in zip(("B9", "B10", "B11"), ("net", "tax", "gross")):
        assert math.isclose(cells[cell], expected[field], rel_tol=0, abs_tol=1e-10), (cell, cells[cell], expected[field])


check_calculations("mixed.xlsx", fixture["expected"])
check_calculations("edited.xlsx", fixture["edited"])
print("CSV fields, XLSX source cells, cached bucket totals and independent recalculation verified.")
