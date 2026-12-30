import json
from pathlib import Path

rows = json.loads(Path(__file__).with_name('retirement-history-vectors.json').read_text())
assert len({row['name'] for row in rows}) == len(rows)
for row in rows:
    expected = 'refused' if row['end'] != 'current' else 'kept' if row['history'] in ('mutation', 'failure') else 'no-op'
    assert row['expected'] == expected and row['reads'] == 1, row['name']
print(f'{len(rows)} neutral cases agree with independent decision table')
