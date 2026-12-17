import json
from pathlib import Path
import sqlite3

rows=json.loads(Path(__file__).with_name('schema-resident-selection.json').read_text())
db=sqlite3.connect(':memory:')
query="select case when not ? then 'KeyBirth' when not ? then 'KeyStart' when ? then 'KeyPost' when ? then 'Bind' when ? then 'CloseMetadata' when ? then 'Rearm' when ? then 'KeyAcknowledgement' when ? then 'KeySettlement' end"
for row in rows:
    assert db.execute(query,tuple(row[k] for k in ('initialized','started','post','binding','closingMetadata','rearm','ackPending','ackReady'))).fetchone()[0]==row['expected'],row
print(f'{len(rows)} resident selection vectors passed SQLite {sqlite3.sqlite_version}')
