"""Check the neutral funded clipboard fixtures with pandas TSV reading."""
import io
import json
from pathlib import Path
import pandas as pd

root = Path(__file__).resolve().parents[7]
fixtures = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures'
for case in json.loads((fixtures / 'funded-rows.json').read_text()):
    actual = pd.read_csv(io.StringIO(case['text'], newline=''), sep='\t', header=None, keep_default_na=False, dtype=str, skip_blank_lines=False).values.tolist()
    assert actual == case['rows']
dense = json.loads((fixtures / 'funded-dense.json').read_text())
text = '\t'.join([dense['field']] * dense['fieldCount'])
actual = pd.read_csv(io.StringIO(text), sep='\t', header=None, keep_default_na=False, dtype=str).values.tolist()
assert actual == [[dense['field']] * dense['fieldCount']]
print('pandas verified neutral funded rows and dense fixture')
