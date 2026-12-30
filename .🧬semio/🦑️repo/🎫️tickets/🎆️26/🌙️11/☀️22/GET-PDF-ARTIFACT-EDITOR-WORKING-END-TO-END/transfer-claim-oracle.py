import json, sqlite3
from pathlib import Path
cases = json.loads(Path(__file__).with_name('transfer-claim-cases.json').read_text())['cases']
for case in cases:
 db = sqlite3.connect(':memory:')
 db.execute('create table events(seq integer primary key, kind text)')
 db.executemany('insert into events values (?,?)', enumerate(case['events']))
 violations = db.execute('''
 with counts as (
 select *, coalesce(sum(case kind when 'claim' then 1 when 'release' then -1 else 0 end) over (order by seq rows between unbounded preceding and 1 preceding),0) held,
 coalesce(sum(case kind when 'track' then 1 when 'finish' then -1 when 'finish-fail' then -1 else 0 end) over (order by seq rows between unbounded preceding and 1 preceding),0) task
 from events)
 select count(*) from counts where
 (kind='claim' and held!=0) or (kind='release' and (held!=1 or task!=0)) or
 (kind in ('track','track-fail') and (held!=1 or task!=0)) or
 (kind in ('finish','finish-fail','work','cancel') and (held!=1 or task!=1)) or
 (kind='busy')
 ''').fetchone()[0]
 held = db.execute("select coalesce(sum(case kind when 'claim' then 1 when 'release' then -1 else 0 end),0) from events").fetchone()[0]
 task = db.execute("select coalesce(sum(case kind when 'track' then 1 when 'finish' then -1 when 'finish-fail' then -1 else 0 end),0) from events").fetchone()[0]
 assert (violations==0 and held==0 and task==0) == case['valid'], case['name']
 db.close()
print(f'{len(cases)} independent SQLite transfer lifecycle cases passed')
