from pathlib import Path
import json, sys

ticket = Path(__file__).resolve().parent
sys.path.insert(0, str(ticket / '🗑️generated/xlsx-oracle-deps'))
import openpyxl
from openpyxl.xml.functions import fromstring

data = json.loads((ticket / 'xlsx-owned-absence-law-dec13.json').read_text())
assert openpyxl.__version__ == '3.1.5'
for case in data['cases']:
    current = {**data['original'], **case.get('change', {})}
    if case.get('retired') or current != data['original']:
        actual = 'identity-refusal'
    elif case.get('cancelled') or not case.get('complete', True) or not case.get('settled', True):
        actual = 'waiting'
    else:
        cell = fromstring(case['xml'])
        namespace = case.get('namespace', data['namespace'])
        assert cell.tag == '{%s}c' % namespace
        found = any(child.tag == '{%s}f' % namespace for child in cell)
        actual = 'formula-present' if found else 'admit'
    assert actual == case['expect'], (case['name'], actual, case['expect'])
print(f"openpyxl XML oracle: {len(data['cases'])} design cases pass")
