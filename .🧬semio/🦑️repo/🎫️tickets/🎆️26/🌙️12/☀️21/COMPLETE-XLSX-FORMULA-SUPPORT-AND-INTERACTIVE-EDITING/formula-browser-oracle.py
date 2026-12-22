"""🧮️ Verify browser-authored formulas and cached results with openpyxl."""
import sys
from openpyxl import load_workbook

formulas = load_workbook(sys.argv[1], data_only=False).worksheets[0]
values = load_workbook(sys.argv[1], data_only=True).worksheets[0]
assert formulas['A1'].value == '=SUM(1,2)'
assert formulas['B1'].value == '=AVERAGE(2,4)'
assert values['A1'].value == 3
assert values['B1'].value == 3
