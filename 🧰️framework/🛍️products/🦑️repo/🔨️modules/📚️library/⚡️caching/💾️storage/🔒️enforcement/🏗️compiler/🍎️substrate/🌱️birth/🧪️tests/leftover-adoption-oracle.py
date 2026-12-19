import itertools,json,sqlite3,sys

def main(path):
    rows=json.load(open(path))
    db=sqlite3.connect(":memory:")
    db.execute("create table leftover(name text,kind text,entries integer,mounted integer,published integer,held integer,committed integer,geometry integer,attachable integer,healthy integer)")
    for r in rows:
        db.execute("insert into leftover values(?,?,?,?,?,?,?,?,?,?)",(r["name"],r["kind"],r["entries"],int(r["mounted"]),int(r["published"]),int(r["held"]),int(r["committed"]),int(r["geometry"]),int(r["attachable"]),int(r["healthy"])))
    verdicts=dict(db.execute("select name,case when kind='absent' then 'absent' when kind='other' then 'keep' when entries=0 then 'empty' when (mounted=1 or published=1) and held=1 then 'held' when published=1 and committed=1 and geometry=1 and attachable=1 and healthy=1 then 'adopt' else 'retire' end from leftover"))
    failures=[(r["name"],r["expected"],verdicts[r["name"]]) for r in rows if verdicts[r["name"]]!=r["expected"]]
    json.dump({"rows":len(rows),"failures":failures},sys.stdout)
    return 1 if failures else 0

sys.exit(main(sys.argv[1]))
