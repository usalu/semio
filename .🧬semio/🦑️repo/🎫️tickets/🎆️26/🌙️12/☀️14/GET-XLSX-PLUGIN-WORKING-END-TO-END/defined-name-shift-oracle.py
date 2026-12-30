import io
import json
from pathlib import Path
from openpyxl import Workbook, load_workbook
from openpyxl.formula.translate import Translator
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string
from openpyxl.workbook.defined_name import DefinedName

case = json.loads(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/defined-name-shift.json').read_text())
column, row = coordinate_from_string(case['invalidColumn'])
assert column_index_from_string(column) > 16384
column, row = coordinate_from_string(case['invalidRow'])
assert row > 1048576
assert Translator('=A1', origin=case['source']).translate_formula(case['destination']) == '=B2'
assert case['expected'] == f"{case['invalidColumn']}+{case['invalidRow']}+B2"
book = Workbook(); sheet = book.active; sheet.title = 'Calc'
for name in (case['invalidColumn'], case['invalidRow']): book.defined_names.add(DefinedName(name, attr_text="'Calc'!$C$1"))
sheet[case['destination']] = '=' + case['expected']
file = io.BytesIO(); book.save(file); file.seek(0)
opened = load_workbook(file)
assert set(opened.defined_names) == {case['invalidColumn'], case['invalidRow']}
assert opened['Calc'][case['destination']].value == '=' + case['expected']
print('openpyxl names, grid bounds and workbook formula round-trip: pass')
