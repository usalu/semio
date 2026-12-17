import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🌎️hub/🏗️bootstrap/🎟️socket-grants/live-actor-cases.json'
rows = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
for row in rows:
    actor = 'actor-b' if row['changedActor'] else 'actor-a'
    registered = db.execute('SELECT ? = ?', ('actor-a', actor)).fetchone()[0]
    live = db.execute('SELECT ? = ? AND NOT ?', ('actor-a', actor, row['revoked'])).fetchone()[0]
    assert bool(registered) == row['register'] and bool(live) == row['live'], row
print(f'SQLite live actor oracle: {len(rows)} cases passed')
