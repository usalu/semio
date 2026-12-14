import json, sqlite3, sys
rows = json.load(open(sys.argv[1], encoding='utf8'))
db = sqlite3.connect(':memory:')
query = '''select case when json_extract(?1,'$.cancelled') then 'cancelled' when json_extract(?1,'$.source.plugin') != json_extract(?1,'$.expected.plugin') or json_extract(?1,'$.source.app') != json_extract(?1,'$.expected.app') or json_extract(?1,'$.source.instance') != json_extract(?1,'$.expected.instance') or json_extract(?1,'$.mounted.plugin') != json_extract(?1,'$.expected.plugin') or json_extract(?1,'$.mounted.app') != json_extract(?1,'$.expected.app') or json_extract(?1,'$.mounted.instance') != json_extract(?1,'$.imported') then 'owner' when json_extract(?1,'$.contribution') != 'ok' then 'refused' else 'commit' end, json_extract(?1,'$.effects')'''
for row in rows:
    outcome, effects = db.execute(query, (json.dumps(row),)).fetchone()
    assert outcome == row['outcome'], row['name']
    if outcome == 'commit':
        assert json.loads(effects) == row['effects'] and len(row['effects']) == 2
print(f'{len(rows)} archive admission vectors passed; commit effects retained')
