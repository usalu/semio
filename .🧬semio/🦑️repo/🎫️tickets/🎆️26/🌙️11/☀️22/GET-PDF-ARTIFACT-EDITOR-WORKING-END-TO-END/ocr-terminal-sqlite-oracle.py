import json, pathlib, sqlite3
vectors = json.loads(pathlib.Path(__file__).with_name('ocr-terminal-cases.json').read_text())
sql = '''
with counts as (
 select *, 1 + coalesce(sum(case kind when 'owner-add' then 1 when 'owner-drop' then -1 else 0 end) over (order by seq rows between unbounded preceding and 1 preceding),0) owners,
 coalesce(sum(case when kind='ack' then size else 0 end) over (order by seq rows between unbounded preceding and 1 preceding),0) progress,
 coalesce(sum(case kind when 'loan' then 1 when 'ack' then -1 else 0 end) over (order by seq rows between unbounded preceding and 1 preceding),0) loans,
 coalesce(sum(case kind when 'loan' then 1 when 'release' then -1 else 0 end) over (order by seq rows between unbounded preceding and 1 preceding),0) buffers
 from events
), facts as (
 select c.*,
 exists(select 1 from counts p where p.seq<c.seq and (p.kind='cancel' or (p.kind='owner-drop' and p.owners=1))) fenced,
 exists(select 1 from counts p where p.seq<c.seq and p.kind='settle') settled,
 exists(select 1 from counts p where p.seq<c.seq and p.kind='eof') eof,
 exists(select 1 from counts p where p.seq<c.seq and p.kind='final') final,
 exists(select 1 from counts p where p.seq<c.seq and p.kind='publish') published,
 exists(select 1 from counts p where p.seq<c.seq and p.kind='finish') finished,
 (select max(p.seq) from counts p where p.seq<c.seq and p.kind='loan') lastloan
 from counts c
), checks as (
 select f.*, case
 when identity is null or identity != 'job:operation:generation' then 1
 when finished then 1
 when kind='denied' and op not in ('read','ack','release','cancel','final') then 1
 when kind='owner-add' and fenced then 1
 when kind='owner-drop' and owners<=0 then 1
 when kind='loan' and (fenced or eof or loans!=0 or buffers!=0 or offset!=progress or size<1 or size>4) then 1
 when kind='sink' and (fenced or loans!=1 or buffers!=1 or exists(select 1 from facts p where p.seq>f.lastloan and p.seq<f.seq and p.kind='sink')) then 1
 when kind='ack' and (loans!=1 or offset!=(select offset from facts where seq=f.lastloan) or size!=(select size from facts where seq=f.lastloan) or (not fenced and not exists(select 1 from facts p where p.seq>f.lastloan and p.seq<f.seq and p.kind='sink'))) then 1
 when kind='release' and (buffers!=1 or (loans=1 and not fenced)) then 1
 when kind='cancel' and (fenced or published) then 1
 when kind='settle' and (not fenced or settled) then 1
 when kind='eof' and (eof or loans!=0) then 1
 when kind='final' and (not eof or final or loans!=0 or acknowledged is not 1 or closed is not 1) then 1
 when kind='publish' and (fenced or owners<=0 or not final or buffers!=0 or published) then 1
 when kind='finish' and (not final or loans!=0 or buffers!=0 or (fenced and (not settled or published)) or (not fenced and not published)) then 1
 else 0 end bad
 from facts f
)
select seq,kind,progress,fenced,bad from checks order by seq
'''
for case in vectors['cases']:
 db = sqlite3.connect(':memory:')
 db.execute('create table events(seq integer primary key, kind text, offset integer, size integer, identity text, op text, closed integer, acknowledged integer)')
 for i,e in enumerate(case['events']):
  db.execute('insert into events values (?,?,?,?,?,?,?,?)',(i,e['kind'],e.get('offset'),e.get('size'),e.get('identity'),e.get('op'),e.get('closed'),e.get('acknowledged')))
 rows = db.execute(sql).fetchall()
 bad = next((row for row in rows if row[4]), None)
 if bad: result, offset = 'invalid', bad[2]
 else:
  offset = db.execute("select coalesce(sum(size),0) from events where kind='ack'").fetchone()[0]
  end = rows[-1] if rows else None
  result = 'pending' if not end or end[1] != 'finish' else ('cancelled' if end[3] else 'success')
 assert (result,offset) == (case['expected'],case['offset']), (case['name'],result,offset,case['expected'],case['offset'])
 db.close()
print(f"{len(vectors['cases'])} SQLite terminal event cases passed")
