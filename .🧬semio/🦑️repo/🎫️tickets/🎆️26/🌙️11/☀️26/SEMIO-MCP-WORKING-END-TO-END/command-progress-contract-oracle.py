import json
import sqlite3
from pathlib import Path
rows=json.loads(Path(__file__).with_name('command-progress-contract-cases.json').read_text())
db=sqlite3.connect(':memory:')
for row in rows:
    accepted=db.execute('SELECT ?=? AND ?=? AND ?=? AND ?=? AND ?=? AND ?>? AND ? AND ?', (row['instance'],row['expectedInstance'],row['seq'],row['expectedSeq'],row['operation'],row['expectedOperation'],row['generation'],row['expectedGeneration'],row['lifetime'],row['expectedLifetime'],row['ordinal'],row['lastOrdinal'],row['paid'],row['active'])).fetchone()[0]
    assert bool(accepted)==row['accepted'],row
print(f'SQLite command progress contract: {len(rows)} cases passed')
