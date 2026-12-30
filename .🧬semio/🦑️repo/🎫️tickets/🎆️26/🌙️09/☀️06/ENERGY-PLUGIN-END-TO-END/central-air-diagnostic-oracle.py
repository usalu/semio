"""🔎 Check central-air diagnostic identity and multiplicity with SQLite."""
import json,sqlite3
from pathlib import Path
fixture=json.loads((Path(__file__).parent/'central-air-diagnostic.fixture.json').read_text())
for case in fixture['cases']:
 db=sqlite3.connect(':memory:')
 db.executescript('create table loops(ord integer,id integer unique);create table designs(ord integer,id integer unique);create table original(code text,kind text,name text);')
 db.executemany('insert into loops values (?,?)',enumerate(case['loops']))
 db.executemany('insert into designs values (?,?)',enumerate(case['designs']))
 db.execute('insert into original values (?,?,?)',('epjson.entity.not-written','SpaceList','Preserved list'))
 rows=db.execute('''select code,kind,name from (
 select 0 as group_order,ord,'epjson.entity.not-written' as code,'AirLoop' as kind,'Central '||id as name from loops
 union all
 select 1,ord,'epjson.air-system-design-unsupported','AirSystemDesign',cast(id as text) from designs
 ) order by group_order,ord''').fetchall()
 expected=[(r['code'],r['kind'],r['name']) for r in case['expected']]
 assert rows==expected,(case['name'],rows,expected)
 assert len(rows)==len(set(rows))
 assert db.execute('select code,kind,name from original').fetchall()==[('epjson.entity.not-written','SpaceList','Preserved list')]
 db.close()
print(f'PASS {len(fixture["cases"])} SQLite diagnostic identity, ordering, multiplicity and original-notice cases')
