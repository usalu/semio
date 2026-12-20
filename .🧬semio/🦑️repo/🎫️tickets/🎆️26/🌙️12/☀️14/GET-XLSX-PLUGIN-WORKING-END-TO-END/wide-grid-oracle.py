from pathlib import Path
from openpyxl import load_workbook

path = Path(__file__).parent / '🗑️generated' / 'wide-strings' / 'wide-grid-saved.xlsx'
workbook = load_workbook(path, read_only=True, data_only=False)
assert workbook['Wide']['A1'].value == 'grid-wide-edited'
print('openpyxl verified Wide!A1=grid-wide-edited in saved workbook')
