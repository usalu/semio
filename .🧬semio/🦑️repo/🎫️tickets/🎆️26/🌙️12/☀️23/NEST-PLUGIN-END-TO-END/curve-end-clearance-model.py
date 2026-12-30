from pathlib import Path
import json, sqlite3
fixture=json.loads((Path(__file__).parent/'curve-end-clearance-model.json').read_text())
with sqlite3.connect(':memory:') as db:
 db.execute('create table elements (i integer primary key, size real)')
 for case in fixture['cases']:
  db.execute('delete from elements');db.executemany('insert into elements values (?,?)',enumerate(case['sizes']))
  rows=db.execute('''
   with recursive placed(i,cursor,started,center) as (
    values(-1,:margin,0,null)
    union all
    select e.i,
      case when p.cursor + case when p.started then :gap else 0 end + e.size <= :length-:margin then p.cursor + case when p.started then :gap else 0 end + e.size else p.cursor end,
      case when p.cursor + case when p.started then :gap else 0 end + e.size <= :length-:margin then 1 else p.started end,
      case when p.cursor + case when p.started then :gap else 0 end + e.size <= :length-:margin then p.cursor + case when p.started then :gap else 0 end + e.size/2 else null end
    from placed p join elements e on e.i=p.i+1
   ) select i,center from placed where i>=0 order by i
  ''',case).fetchall()
  assert [v for _,v in rows if v is not None]==case['centers']
  assert [i for i,v in rows if v is None]==case['unplaced']
print('Proposed straight-run end-clearance cases agree with SQLite; no product behavior asserted.')
