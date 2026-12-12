from pathlib import Path
import sqlite3,json
f=json.loads((Path(__file__).parent/'ifc-bcf-original-graph-fixture.json').read_text())
db=sqlite3.connect(':memory:')
db.execute('create table nodes(name text primary key, kind text not null, id text not null)')
db.execute('create table edges(parent text references nodes(name), child text references nodes(name))')
db.execute('pragma foreign_keys=on')
db.executemany('insert into nodes values(:name,:kind,:id)',f['nodes'])
db.executemany('insert into edges values(?,?)',f['edges'])
rows=db.execute("with recursive walk(name, depth) as (select name, 0 from nodes where not exists(select 1 from edges where child=name) union all select e.child, walk.depth+1 from walk join edges e on e.parent=walk.name) select name from walk order by depth").fetchall()
assert [r[0] for r in rows]==f['expected_order']
assert db.execute('select count(distinct id),count(distinct name) from nodes').fetchone()==(1,3)
assert f['source_revision'] != f['replacement_revision']
print('SQLite graph namespace, edge order and replacement fixture pass')
