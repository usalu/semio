import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
rows = json.loads((root / '🌎️hub/🏗️bootstrap/🎟️socket-grants/live-observation-cases.json').read_text())
for row in rows:
    db = sqlite3.connect(':memory:')
    db.execute('CREATE TABLE live (selector TEXT, actor TEXT, generation INTEGER)')
    db.execute('INSERT INTO live VALUES (?, ?, ?)', ('socket', 'actor-a', 1))
    observed_actor = 'actor-b' if row['action'] == 'actor' else 'actor-a'
    if row['action'] in ('disconnect', 'invalidate', 'reregister'):
        db.execute('DELETE FROM live')
    if row['action'] == 'reregister':
        db.execute('INSERT INTO live VALUES (?, ?, ?)', ('socket', 'actor-a', 2))
    current = db.execute('SELECT EXISTS(SELECT 1 FROM live WHERE selector=? AND actor=? AND generation=?)', ('socket', observed_actor, 1)).fetchone()[0]
    assert bool(current) == row['expected'], row
    lease_generation = 2 if row['action'] == 'reregister' else 1
    same = db.execute('SELECT EXISTS(SELECT 1 FROM live WHERE selector=? AND actor=? AND generation=? AND generation=?)', ('socket', observed_actor, 1, lease_generation)).fetchone()[0]
    assert bool(same) == row['sameLease'], row
print(f'SQLite socket observation oracle: {len(rows)} cases passed')
