"""Verify the browser journey workbook's text, authored formula and cached result."""
from json import loads
from pathlib import Path
from openpyxl import load_workbook
here=Path(__file__).resolve().parent
spec=loads((here/'find-goto-journey.json').read_text())
file=here/'🗑️generated/find-goto-journey/fixture.xlsx'
source=load_workbook(file,data_only=False)[spec['sheet']]
cache=load_workbook(file,data_only=True)[spec['sheet']]
for cell in spec['cells']:
    address=cell['ref']
    assert cache[address].value==cell['value'], address
    assert source[address].value==('='+cell['formula'] if 'formula' in cell else cell['value']), address
assert source[spec['formulaCache']['cell']].data_type=='f'
assert source[spec['text']['cell']].data_type=='s'
print('openpyxl verified browser journey text, formula cache and distant destination')
