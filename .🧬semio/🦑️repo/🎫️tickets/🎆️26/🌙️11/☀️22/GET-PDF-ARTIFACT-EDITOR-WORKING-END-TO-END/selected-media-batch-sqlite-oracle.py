import json
import pathlib
import sqlite3

root = pathlib.Path(__file__).parent
cases = json.loads((root / 'selected-media-batch-vectors.json').read_text())['cases']
db = sqlite3.connect(':memory:')
db.execute('create table inputs (id text, body text)')
db.executemany('insert into inputs values (?, ?)', [(case['id'], json.dumps(case)) for case in cases])
query = '''
select id, case
 when coalesce(json_extract(body,'$.child'),'A') <> 'A' or coalesce(json_extract(body,'$.generation'),1) <> 1 or coalesce(json_extract(body,'$.sequence'),1) <> 1 then 'reject'
 when json_extract(body,'$.op') in ('cancel','fail') then 'cleanup'
 when json_extract(body,'$.op') = 'confirm' then case when coalesce(json_extract(body,'$.cleaning'),0) then 'closed' else 'reject' end
 when json_extract(body,'$.op') = 'ack' then case when coalesce(json_extract(body,'$.outstanding'),0) and coalesce(json_extract(body,'$.batch'),1)=1 and coalesce(json_extract(body,'$.ackBytes'),11)=11 then 'ack' else 'reject' end
 when json_extract(body,'$.op') <> 'offer' or coalesce(json_extract(body,'$.outstanding'),0) or json_array_length(body,'$.lengths') > 3 or (not json_extract(body,'$.terminal') and json_array_length(body,'$.lengths')=0) then 'reject'
 when exists(select 1 from json_each(body,'$.lengths') as p where p.type <> 'integer' or p.value < 1 or p.value > 4096 or (json_type(body,'$.offsets') is not null and json_extract(body,'$.offsets[' || p.key || ']') <> coalesce((select sum(q.value) from json_each(body,'$.lengths') q where q.key < p.key),0))) then 'reject'
 when json_type(body,'$.terminalAt') is not null and json_extract(body,'$.terminalAt') <> json_array_length(body,'$.lengths')-1 then 'reject'
 when 43+2*json_array_length(body,'$.lengths')+coalesce((select sum(value) from json_each(body,'$.lengths')),0)>16384 then 'reject'
 else 'offer' end from inputs
'''
actual = dict(db.execute(query))
for case in cases:
    assert actual[case['id']] == case['expected'], (case['id'], actual[case['id']], case['expected'])
print(f'{len(cases)} SQLite custody transitions passed')
