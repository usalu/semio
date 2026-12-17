import json
from pathlib import Path
import sqlite3

path = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody/🧪️tests/document-custody.json')
cases = json.loads(path.read_text())
db = sqlite3.connect(':memory:')
db.execute('create table events (allocation text, sequence integer, state text)')
db.executemany('insert into events values (?, ?, ?)', [('active', 1, 'reserved'), ('active', 2, 'committed'), ('retired', 1, 'reserved'), ('retired', 2, 'committed'), ('retired', 3, 'retiring')])
latest = "select state from events where allocation=? order by sequence desc limit 1"
for name, allocation in [('writer', 'active'), ('retired', 'retired')]:
    state = db.execute(latest, (allocation,)).fetchone()[0]
    expected = 'accepted' if state == 'committed' else 'invalid'
    assert cases[name]['result'] == expected
assert cases['writer']['journal'] is False
print('2 document custody vectors passed')
