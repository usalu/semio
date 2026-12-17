import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔎️analyse-model/🧪️tests/🔣️milestones.json'
rows = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
for row in rows:
    phase, advanced = db.execute("SELECT CASE WHEN ? THEN 'finish' WHEN NOT ? THEN 'session' WHEN NOT ? THEN 'admit' ELSE 'graph' END, CASE WHEN ? THEN 1 WHEN NOT ? THEN ? WHEN NOT ? THEN ? ELSE ? > ? END", (row['done'],row['entered'],row['hadRun'],row['done'],row['entered'],row['paid'],row['hadRun'],row['hasRun'],row['after'],row['before'])).fetchone()
    assert phase == row['phase'] and bool(advanced) == row['advanced'], row
print(f'SQLite BIM milestone oracle: {len(rows)} cases passed')
