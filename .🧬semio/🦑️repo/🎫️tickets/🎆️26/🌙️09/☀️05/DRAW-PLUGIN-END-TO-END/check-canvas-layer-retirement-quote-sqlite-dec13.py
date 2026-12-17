"""📏 Cross-check retirement unit arithmetic using SQLite."""
from pathlib import Path
import sqlite3,json
cases=json.loads((Path(__file__).parent/'canvas-layer-retirement-quote-cases-dec13.json').read_text())['cases']
with sqlite3.connect(':memory:') as db:
    for case in cases:
        s,v,a,b=case['strings'],case['vectorElements'],case['vectorAllocations'],case['bytes']
        units,bound=db.execute('select ?+?+?+1, 2*?+1',(s,v,a,b)).fetchone()
        assert units == case['units'] and units <= bound,case['id']
print('SQLite',sqlite3.sqlite_version,'matched',len(cases),'retirement unit cases')
