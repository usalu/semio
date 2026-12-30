import json
from pathlib import Path
from openpyxl.formula.translate import Translator

fixture = json.loads(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/formula-paste.json').read_text())
for entry in fixture['native']:
    assert Translator(entry['formula'], origin=entry['source']).translate_formula(entry['target']) == entry['translated']
assert fixture['values'] == [fixture['values'][1] + 1, 2 + 3, 7, 7 + 1]
assert fixture['dependent'] == sum(fixture['values'])
print('openpyxl formula translation and fixture arithmetic: pass')
