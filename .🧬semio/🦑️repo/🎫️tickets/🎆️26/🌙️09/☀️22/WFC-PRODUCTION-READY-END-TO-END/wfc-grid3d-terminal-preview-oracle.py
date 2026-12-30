import json
import sqlite3
from pathlib import Path

cases = json.loads((Path(__file__).parent / 'wfc-grid3d-terminal-preview-cases.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE outcomes(id TEXT PRIMARY KEY, verdict TEXT, decided INTEGER, preview TEXT, cancelled INTEGER, expected INTEGER)')
db.executemany('INSERT INTO outcomes VALUES (:id,:verdict,:decided,:preview,:cancel,:commits)', cases)
rows = db.execute("SELECT id, expected, CASE WHEN preview = 'delivered' AND NOT cancelled AND (verdict = 'complete' OR decided > 0) THEN 1 ELSE 0 END FROM outcomes").fetchall()
assert all(expected == actual for _, expected, actual in rows), rows
print(f'SQLite terminal-preview oracle passed {len(rows)} cases')
