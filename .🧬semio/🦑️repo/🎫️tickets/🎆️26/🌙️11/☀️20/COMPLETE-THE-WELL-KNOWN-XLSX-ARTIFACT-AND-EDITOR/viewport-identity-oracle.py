import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🪟️viewport-index/🧪️tests/identity.json'
data = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
db.execute('create table identity(owner text, revision text, generation integer, part integer)')
base = data['base']
db.execute('insert into identity values (?, ?, ?, ?)', (base['snapshotOwner'], base['revision'], base['generation'], base['worksheetPart']))
for case in data['cases']:
    identity = base | case['identity']
    result = db.execute('select exists(select 1 from identity where owner = ? and revision = ? and generation = ? and part = ? and ? and not ?)', (identity['snapshotOwner'], identity['revision'], identity['generation'], identity['worksheetPart'], case['complete'], case['cancelled'])).fetchone()[0]
    assert bool(result) == case['visible'], case['name']
print(f"SQLite identity oracle: {len(data['cases'])} cases passed")
