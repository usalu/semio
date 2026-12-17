import csv
import io
import json
from pathlib import Path

root = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
fixture = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/funded-rows.json'
cases = json.loads(fixture.read_text())
cases.append({'text': 'é' * 5000, 'rows': [['é' * 5000]]})
for case in cases:
    assert list(csv.reader(io.StringIO(case['text'], newline=''), delimiter='\t', strict=True)) == case['rows']
print(f'{len(cases)} independent TSV vectors passed')
