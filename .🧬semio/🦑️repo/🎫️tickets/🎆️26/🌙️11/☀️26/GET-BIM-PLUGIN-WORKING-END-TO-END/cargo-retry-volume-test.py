import json,sqlite3
from pathlib import Path
p=Path(__file__).parent
rows=json.loads((p/'cargo-retry-volume-vectors.json').read_text())
schema=json.loads((p/'cargo-retry-volume-vectors.schema.json').read_text())
patch=(p/'cargo-retry-volume.patch').read_text()
assert 'let mut result = run();' in patch and 'if short { break; }' in patch and 'shards::critical_host_free_bytes()' in patch
assert 'selectedVolumeAdmissionBytes' not in patch
floor=8589934592
db=sqlite3.connect(':memory:')
for row in rows:
 assert set(row)==set(schema['items']['required']) and len(row['free'])==3
 free=row['free']; selected=row['compile'] and row['selected']
 safe=not selected or (None not in free and min(free)>=floor)
 collect=int(row['full']);retry=bool(row['full'] and not row['cancelled'] and safe)
 actual=(1+int(retry),collect,130 if row['full'] and row['cancelled'] else 0 if retry else row['first'],False if retry or row['full'] and row['cancelled'] else row['full'])
 oracle=db.execute('select 1+case when ? and not ? and (not (? and ?) or (? is not null and ? is not null and ? is not null and min(?,?,?)>=?)) then 1 else 0 end, case when ? then 1 else 0 end, case when ? and ? then 130 when ? and (not (? and ?) or (? is not null and ? is not null and ? is not null and min(?,?,?)>=?)) then 0 else ? end, case when ? and (? or (not (? and ?) or (? is not null and ? is not null and ? is not null and min(?,?,?)>=?))) then 0 else ? end',(row['full'],row['cancelled'],row['compile'],row['selected'],*free,*free,floor,row['full'],row['full'],row['cancelled'],row['full'],row['compile'],row['selected'],*free,*free,floor,row['first'],row['full'],row['cancelled'],row['compile'],row['selected'],*free,*free,floor,row['full'])).fetchone()
 expected=(row['expectedRuns'],row['expectedCollects'],row['expectedCode'],int(row['expectedFull']))
 assert actual==oracle==expected,(row['name'],actual,oracle,expected)
print(f'{len(rows)} retry vectors match independent SQLite; candidate remains uncompiled')
