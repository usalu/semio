from pathlib import Path
import json, sqlite3
p=Path(__file__).with_name("curve-solver-retirement-fixture.json")
f=json.loads(p.read_text()); db=sqlite3.connect(":memory:")
db.execute("create table owner(name text, kind text, rows integer, payload integer, copy integer, depth integer)")
db.executemany("insert into owner values (:name,:kind,:rows,:payloadBytes,:copyBytes,:depth)", f["rows"])
for kind in ("vector", "string"):
    n, count, low, high = db.execute("select count(distinct rows),count(*),min(payload),max(payload) from owner where kind=?",(kind,)).fetchone()
    assert (n,count)==(1,2) and high>low
for grant in f["grants"]:
    actual=db.execute("select ? >= payload and ? >= copy and ? >= depth from owner where name='empty-small-buffer'", (grant['releaseBytes'],grant['copyBytes'],grant['depth'])).fetchone()[0]
    assert bool(actual)==grant['admitSmall']
assert db.execute("select payload from owner where name='empty-large-buffer'").fetchone()[0] > f['grants'][-1]['releaseBytes']
print("SQLite witness: identical row counts do not bound backing bytes; release, copy, and depth grants are independent")
