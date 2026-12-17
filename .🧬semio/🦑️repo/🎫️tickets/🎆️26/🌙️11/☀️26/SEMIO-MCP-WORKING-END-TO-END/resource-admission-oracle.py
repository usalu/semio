import json, sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
rows = json.loads((root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧭️protocol/scoped-method-cases.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table admitted(method text primary key)')
db.executemany('insert into admitted values (?)', [('tools/call',),('resources/read',)])
for row in rows:
    accepted = bool(db.execute('select exists(select 1 from admitted where method=?)',(row['method'],)).fetchone()[0])
    assert accepted == row['admitted'], row
print(f'SQLite: {len(rows)} scoped method cases passed')
