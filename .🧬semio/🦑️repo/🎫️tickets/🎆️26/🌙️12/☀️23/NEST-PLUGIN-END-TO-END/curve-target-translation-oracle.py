import json, math, sqlite3, sys
from pathlib import Path
fixture_path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).with_name("curve-target-translation.json")
fixture = json.loads(fixture_path.read_text())
with sqlite3.connect(":memory:") as db:
    for case in fixture["cases"]:
        db.execute("drop table if exists point")
        db.execute("create table point(i integer primary key,x real,y real)")
        db.executemany("insert into point values(?,?,?)", [(i,*p) for i,p in enumerate(case["current"]["curve"])])
        stale=case["current"]["curve"] != fixture["original"]["curve"]
        allowed=not case.get("cancel",False) and not stale
        if allowed:
            dx=case["to"][0]-case["from"][0];dy=case["to"][1]-case["from"][1]
            db.execute("update point set x=x+?, y=y+? where ? = ? or i = ?",(dx,dy,case["kind"],"target",case.get("vertex",-1)))
            actual=db.execute("select x,y from point order by i").fetchall()
            assert len(actual) == len(case["expected"])
            assert all(math.isclose(a,b,abs_tol=1e-12) for row,want in zip(actual,case["expected"]) for a,b in zip(row,want))
            assert case["current"]["gap"] in (2,4)
            assert case["current"]["elements"] == ([{"id":"a","pin":31},{"id":"b","pin":None}] if case["name"]=="peer-gap-and-pin" else fixture["original"]["elements"])
            assert fixture["stagingDistances"]==[-8]
        else: assert case["expected"] is None
print("PASS SQLite gesture oracle:",len(fixture["cases"]),"cases")
