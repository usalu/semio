from datetime import datetime
from pathlib import Path
import sys

from openpyxl import load_workbook


folder = Path(sys.argv[1])
source = folder / "tender.xlsx"
workbook = load_workbook(source)
assert workbook.sheetnames == ["Project", "Positions"]
project, positions = workbook.worksheets
assert project["B3"].value == "001"
assert project["B7"].value == 8.1
assert positions["A3"].value == "b"
assert positions["I3"].value == '=IF(B3="section",0,ROUND(G3*H3,2))'
cached = load_workbook(source, data_only=True)
assert cached["Positions"]["I3"].value == 4.01
assert cached["Project"]["B9"].value == 24.01
assert cached["Project"]["B11"].value == 25.95

project["B2"] = "Baulos 2 – Ergänzung"
project["B6"] = datetime(2026, 4, 5)
project["B7"] = 7.7
positions["D3"] = "Naturstein"
positions["G3"] = -3.25
positions.append([None, "item", "01.03", "Dämmstoff", "A\nB", "m2", 5, 8.5])
workbook.save(folder / "tender-edited.xlsx")
positions["G3"] = "=ROUND(1/3,2)"
workbook.save(folder / "tender-formula.xlsx")
