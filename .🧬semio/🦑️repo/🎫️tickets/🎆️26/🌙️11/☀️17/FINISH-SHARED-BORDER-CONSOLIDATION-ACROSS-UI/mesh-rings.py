from pathlib import Path
import json,sqlite3
forest=Path('✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🌲️hexagonal-cut-concrete-forest-left/🖼️assets/🧊️.mesh.json')
fixture=Path('🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🧪️tests/🧫️fixtures/operations.json')
mesh=json.loads(forest.read_text())
db=sqlite3.connect(':memory:')
db.execute("create table edge (id integer primary key, face integer, start integer, finish integer)")
db.executemany("insert into edge values(?,?,?,?)",[(i,h["face"],h["vertex"],mesh["halfedges"][h["next"]]["vertex"]) for i,h in enumerate(mesh["halfedges"])])
assert db.execute("select count(*) from edge where start=finish").fetchone()[0]==len(mesh["faces"])
assert db.execute("select count(*) from (select min(start,finish),max(start,finish),count(*) as n from edge where start<>finish group by 1,2 having n<>2)").fetchone()[0]==0
for i,f in enumerate(mesh["faces"]):
 start=f["halfedge"]
 current=start
 ring=[]
 while True:
  edge=mesh["halfedges"][current]
  assert edge["face"]==i
  ring.append(edge["vertex"])
  current=edge["next"]
  if current==start:break
  assert len(ring)<=len(mesh["halfedges"])
 assert ring[0]==ring[-1] and len(set(ring))==len(ring)-1
cases={row['name']:row for row in json.loads(fixture.read_text())['cases']}
a,b=cases['extrude-plane-up'],cases['extrude-closed-ring']
assert b['expected']==a['expected'] and b['oracle']==a['oracle']
print('Verified',len(mesh['faces']),'closed rings and',db.execute("select count(*)/2 from edge where start<>finish").fetchone()[0],'two-sided edges')
