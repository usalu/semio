"""🧪 Exercise the journey oracle with independently generated XLSX data."""
import json
from pathlib import Path
import subprocess
import sys
import openpyxl
from openpyxl.worksheet.formula import ArrayFormula

root = Path(__file__).parent
out = root / '🗑️generated' / 'oracle-dependency-smoke'
out.mkdir(parents=True, exist_ok=True)
book = openpyxl.Workbook()
sheet = book.active
sheet.title = 'Blatt'
sheet['A1'] = 7
sheet['B2'] = ArrayFormula('B2:B4', '=A2:A4*2')
file = out / 'independent.xlsx'
book.save(file)
expectation = out / 'expectation.json'
expectation.write_text(json.dumps({'sheetNames': ['Blatt'], 'cells': {'Blatt!A1': 7}, 'arrays': [{'sheet': 'Blatt', 'ref': 'B2:B4', 'formula': '=A2:A4*2'}]}))
command = [sys.executable, '-I', '-W', 'ignore', str(root / 'xlsx-window-model-oracle.py'), str(file), str(expectation)]
good = subprocess.run(command, capture_output=True, text=True, check=True)
assert not json.loads(good.stdout)['problems']
expectation.write_text(json.dumps({'sheetNames': ['Wrong']}))
bad = subprocess.run(command, capture_output=True, text=True)
assert bad.returncode == 1 and json.loads(bad.stdout)['problems']
print('openpyxl oracle accepts valid cells and array formula, rejects wrong sheet name')
