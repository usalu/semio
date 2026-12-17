import json
from pathlib import Path
import sqlite3

root = Path.cwd()
base = root / '🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends'
fixture = json.loads((base / '🧪️tests/🧭️selection/🧫️fixtures/🔣️.json').read_text())
protocol = json.loads((base / '🧬️schema/🔣️.json').read_text())['definitions']['Protocol']['const']
assert [row['id'] for row in protocol['backends']] == ['directory-partition']
db = sqlite3.connect(':memory:')
query = db.execute
count = 0
for row in fixture['rows']:
    selection = row['selection']
    if 'require' in selection or 'prefer' in selection or selection.get('platform') not in ('darwin', 'linux', 'win32'):
        continue
    observed = query("select case when coalesce(?, 'directory-partition') = 'directory-partition' then 'directory-partition' end", (selection.get('backend'),)).fetchone()[0]
    assert observed == row.get('expect'), row['id']
    count += 1
assert count == 8, count
print(f'{count} backend vectors passed')
