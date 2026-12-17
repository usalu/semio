"""🧭 Compare frame identity scenarios using SQLite."""
from pathlib import Path
import sqlite3,json
cases=json.loads((Path(__file__).parent/'canvas-frame-layout-witness-cases-dec13.json').read_text())['cases']
with sqlite3.connect(':memory:') as db:
    for case in cases:
        a=case['captured'];b=case['current']
        got=db.execute('select ?=? and ?=? and ?=? and ?=?',(a[0],b[0],a[1],b[1],a[2],b[2],a[3],b[3])).fetchone()[0]
        assert bool(got)==case['match'],case['id']
print('SQLite',sqlite3.sqlite_version,'matched',len(cases),'frame identity scenarios')
