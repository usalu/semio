import json, sqlite3
from pathlib import Path
rows = json.loads(Path(__file__).with_name('revision-contract-cases.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table tokens(side text, field text, value text)')
for row in rows:
    db.execute('delete from tokens')
    for side in ('requested','observed'):
        db.executemany('insert into tokens values (?,?,?)', [(side,key,str(value)) for key,value in row[side].items()])
    expected_kind = {'snapshot':'snapshot-content/v1','action':'action-guard/v1'}[row['operation']]
    mismatch = db.execute("select count(*) from (select field,value from tokens where side='requested' except select field,value from tokens where side='observed')").fetchone()[0]
    reverse = db.execute("select count(*) from (select field,value from tokens where side='observed' except select field,value from tokens where side='requested')").fetchone()[0]
    actual = row['requested'].get('kind') == expected_kind and not mismatch and not reverse
    assert actual == row['accepted'], row['id']
print(f'SQLite: {len(rows)} proposed typed revision vectors passed')
