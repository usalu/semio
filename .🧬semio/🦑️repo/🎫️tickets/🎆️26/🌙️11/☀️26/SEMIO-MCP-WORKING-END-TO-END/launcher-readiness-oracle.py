import json
import sqlite3
from pathlib import Path
rows = json.loads(Path(__file__).with_name('launcher-readiness-cases.json').read_text())
db = sqlite3.connect(':memory:')
for row in rows:
    server, model = db.execute("SELECT ?='admitted' AND ?='admitted' AND ?='admitted', ?='admitted' AND ?='admitted' AND ?='admitted' AND ?='admitted'", (row['admission'], row['binary'], row['catalog'], row['admission'], row['binary'], row['catalog'], row['model'])).fetchone()
    assert bool(server) == row['serverEligible'] and bool(model) == row['modelEligible'], row
print(f'SQLite launcher readiness oracle: {len(rows)} cases passed')
