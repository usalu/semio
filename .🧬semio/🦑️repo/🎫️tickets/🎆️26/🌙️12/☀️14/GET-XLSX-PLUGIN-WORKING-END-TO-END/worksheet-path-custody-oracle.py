import json,posixpath
from pathlib import Path
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️workbook-formulas/🧪️tests/worksheet-path-custody.json')
for case in json.loads(p.read_text())['cases']:
    target=case['target'];path=posixpath.normpath(target if target.startswith('/') else posixpath.join(posixpath.dirname(case['owner']),target)).lstrip('/')
    assert path==case['expected'],case
print('posixpath validates four normalized worksheet paths')
