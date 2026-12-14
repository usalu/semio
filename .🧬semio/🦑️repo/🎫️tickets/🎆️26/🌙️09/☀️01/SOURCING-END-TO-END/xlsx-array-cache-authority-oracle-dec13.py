import json, sqlite3, sys, zipfile
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here / '🗑️generated/xlsx-oracle-deps'))
from openpyxl import Workbook
from openpyxl.worksheet.formula import ArrayFormula

cases = json.loads((here / 'xlsx-array-cache-authority-dec13.json').read_text())
db = sqlite3.connect(':memory:')
query = '''SELECT :absent AND :inserted AND :array AND :original = :bound
 AND :original_revision <> :target_revision AND :sheet = :target_sheet AND :cell = :target_cell'''
for case in cases:
    assert db.execute(query, case).fetchone()[0] == case['expected'], case['name']

def xml(wb):
    output = BytesIO()
    wb.save(output)
    with zipfile.ZipFile(output) as archive:
        return ET.fromstring(archive.read('xl/worksheets/sheet1.xml'))

ns = {'s': 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
book = Workbook()
assert xml(book).find(".//s:c[@r='A1']/s:f", ns) is None
book.active['A1'] = ArrayFormula(ref='A1', text='=1+2')
formula = xml(book).find(".//s:c[@r='A1']/s:f", ns)
assert formula is not None and formula.attrib == {'t': 'array', 'ref': 'A1'} and formula.text == '1+2'
print(f'{len(cases)} SQLite authority cases passed; openpyxl independently emitted absent and array-formula states')
