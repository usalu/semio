import json, pathlib, sqlite3
cases = json.loads(pathlib.Path(__file__).with_name('checkpoint-retirement-order.json').read_text(encoding='utf-8-sig'))['cases']
db = sqlite3.connect(':memory:')
db.execute('create table event(seq integer, kind text)')
query = '''select not exists(select 1 from event c where c.kind='completion' and (not exists(select 1 from event e where e.kind='semantic-ok' and e.seq<c.seq) or not exists(select 1 from event e where e.kind='metadata-retired' and e.seq<c.seq) or not exists(select 1 from event e where e.kind='lease-retired' and e.seq<c.seq))) and not exists(select 1 from event o where o.kind='outcome-ok' and not exists(select 1 from event c where c.kind='completion' and c.seq<o.seq)) and not exists(select 1 from event o where o.kind='outcome-error' and not exists(select 1 from event e where e.kind='semantic-error' and e.seq<o.seq))'''
for case in cases:
    db.execute('delete from event')
    db.executemany('insert into event values (?, ?)', enumerate(case['events']))
    actual = bool(db.execute(query).fetchone()[0])
    assert actual == case['valid'], case['name']
    print(f"{case['name']}: {actual}")
