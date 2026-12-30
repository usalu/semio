import json
from pathlib import Path
import sys

from openpyxl import load_workbook


folder = Path(sys.argv[1])
fixture = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
expected = fixture["expected"]
workbook = load_workbook(folder / "comparison.xlsx")
assert workbook.sheetnames == ["Summary", "Positions"]
summary, positions = workbook.worksheets
assert summary.freeze_panes == "A6"
assert positions.freeze_panes == "E5"
assert positions.page_setup.orientation == "landscape"
assert "E3:F3" in positions.merged_cells
assert "G3:H3" in positions.merged_cells
assert summary["B7"].value == fixture["bids"][0]["name"]
assert summary["B7"].data_type == "s"
assert summary["F8"].value == 0.19
assert summary["E7"].number_format == "#,##0.00"
for key, col in [("net", "E"), ("tax", "G"), ("gross", "H")]:
    assert [summary[f"{col}{r}"].value for r in range(6, 10)] == expected[key]
for key, col in [("ranks", "A"), ("deltas", "I")]:
    assert [summary[f"{col}{r}"].value for r in range(7, 10)] == expected[key]
assert abs(summary["J7"].value - expected["deltas"][0] / expected["net"][0]) < 1e-12
assert summary["K7"].value == summary["K8"].value == "Lowest net (tie)"
assert summary["K9"].value == "Preferred bid"
assert summary["L8"].value == "VAT rate differs from the estimate"
assert summary["L8"].fill.fgColor.rgb == "FFFFECCA"
assert [positions[f"{col}5"].value for col in "FHJL"] == expected["section01"]
assert [positions[f"{col}6"].value for col in "FHJL"] == expected["section01"]
assert [positions[f"{col}7"].value for col in "FHJL"] == expected["firstPosition"]
assert positions["H7"].fill.fgColor.rgb == positions["J7"].fill.fgColor.rgb == "FFDDF5E8"
assert positions["L7"].fill.fgColor.rgb != positions["H7"].fill.fgColor.rgb
assert all(cell.data_type != "f" for sheet in workbook for row in sheet.iter_rows() for cell in row)

translated = load_workbook(folder / "vergleich.xlsx")
assert translated.sheetnames == ["Übersicht", "Positionen"]
assert translated["Übersicht"]["A1"].value == "Angebotsvergleich"
assert translated["Übersicht"]["J7"].value == "—"
print("Openpyxl verified both localized bid workbooks.")

issued = load_workbook(folder / "issued.xlsx")
assert issued["Positions"]["A7"].value == fixture["issued"]["expected"]
assert fixture["issued"]["title"] in issued["Summary"]["B2"].value
assert issued["Positions"]["H7"].value == 25
assert issued["Positions"]["H6"].value == 40
print("Issued request labels, item and section amounts verified")
