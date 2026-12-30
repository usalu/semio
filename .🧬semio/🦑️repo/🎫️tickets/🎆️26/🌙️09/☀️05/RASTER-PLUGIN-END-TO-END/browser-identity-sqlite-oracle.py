import json, sqlite3
from pathlib import Path
D = Path(__file__).parent
cases = json.loads((D / 'browser-identity-schedules.json').read_text())['cases']
out = D / '🗑️generated' / 'browser-identity-oracle.sqlite'
out.parent.mkdir(exist_ok=True)
for case in cases:
    out.unlink(missing_ok=True)
    with sqlite3.connect(out) as db:
        db.executescript('CREATE TABLE sequence(next INTEGER NOT NULL); INSERT INTO sequence VALUES(0); CREATE TABLE owners(owner TEXT PRIMARY KEY, generation INTEGER NOT NULL, state TEXT NOT NULL); CREATE TABLE slots(id TEXT PRIMARY KEY, owner TEXT NOT NULL); CREATE TABLE holders(generation INTEGER PRIMARY KEY); CREATE TABLE cleanup(generation INTEGER PRIMARY KEY);')
    seen = []
    for step in case['steps']:
        with sqlite3.connect(out) as db:
            db.execute('BEGIN IMMEDIATE')
            owner, op = step['owner'], step['op']
            row = db.execute('SELECT generation,state FROM owners WHERE owner=?',(owner,)).fetchone()
            slot = db.execute('SELECT owner FROM slots WHERE id=?',('same-id',)).fetchone()
            result = 'stale'
            if op == 'reserve':
                if slot is not None: result = 'conflict'
                else:
                    generation = db.execute('UPDATE sequence SET next=next+1 RETURNING next').fetchone()[0]
                    assert generation not in seen; seen.append(generation)
                    db.execute('INSERT INTO owners VALUES(?,?,?)',(owner,generation,'reserved'))
                    db.execute('INSERT INTO slots VALUES(?,?)',('same-id',owner)); result='ok'
            elif op == 'hold':
                if row and row[1] in ('reserved','active'):
                    db.execute('INSERT OR IGNORE INTO holders VALUES(?)',(row[0],)); result='ok'
                elif row: result='fenced'
            elif op == 'publish':
                if row and row[1] == 'reserved' and slot == (owner,):
                    db.execute("UPDATE owners SET state='active' WHERE owner=?",(owner,)); result='ok'
                elif row: result='fenced'
            elif op == 'purge':
                if row and row[1] == 'active' and slot == (owner,):
                    db.execute("UPDATE owners SET state='retired' WHERE owner=?",(owner,))
                    db.execute('DELETE FROM slots WHERE id=?',('same-id',))
                    db.execute('INSERT INTO cleanup VALUES(?)',(row[0],)); result='ok'
                elif row: result='fenced'
            elif op == 'finish':
                if row and db.execute('SELECT 1 FROM cleanup WHERE generation=?',(row[0],)).fetchone():
                    db.execute('DELETE FROM holders WHERE generation=?',(row[0],)); db.execute('DELETE FROM cleanup WHERE generation=?',(row[0],)); db.execute("UPDATE owners SET state='closed' WHERE owner=?",(owner,)); result='ok'
            elif op in ('abort','recover'):
                if row and row[1] == 'reserved' and slot == (owner,):
                    if op == 'recover' and step.get('live',False): result='live'
                    else:
                        db.execute('DELETE FROM slots WHERE id=?',('same-id',)); db.execute("UPDATE owners SET state='retired' WHERE owner=?",(owner,)); db.execute('INSERT INTO cleanup VALUES(?)',(row[0],)); result='ok'
            assert result == step['expect'], (case['name'],step,result)
    with sqlite3.connect(out) as db:
        active = db.execute("SELECT owner FROM owners WHERE state='active'").fetchone()
        holders = [row[0] for row in db.execute('SELECT owners.owner FROM owners JOIN holders USING(generation) ORDER BY owner')]
        pending = [row[0] for row in db.execute('SELECT owners.owner FROM owners JOIN cleanup USING(generation) ORDER BY owner')]
        assert (active[0] if active else None) == case['active'],case['name']
        assert holders == sorted(case['holders']) and pending == sorted(case['pending']),case['name']
print('SQLite durable identity lifecycle:',len(cases),'schedules passed; liveness is an explicit test premise')
