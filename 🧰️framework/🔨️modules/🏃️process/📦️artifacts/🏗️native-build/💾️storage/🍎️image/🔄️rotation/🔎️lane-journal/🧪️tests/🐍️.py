import json, sqlite3, sys
rows = json.load(open(sys.argv[1]))
db = sqlite3.connect(":memory:")
db.execute("create table allocation(id, owner, kind, bytes, phase)")
results = []
for case in rows:
    entries = case["rows"]
    if entries is None:
        results.append("unreadable"); continue
    db.execute("delete from allocation")
    for row in entries:
        db.execute("insert into allocation values (?, ?, ?, ?, ?)", tuple(row.get(k) for k in ("id", "owner", "kind", "bytes", "phase")))
    if db.execute("select count(*) from allocation where kind='persistent-state'").fetchone()[0]: result = "persistent-state"
    elif not entries: result = "empty"
    elif db.execute("select count(*) from allocation where typeof(id) != 'text' or length(id) != 32 or id glob '*[^0-9a-f]*' or typeof(bytes) != 'integer' or bytes <= 0 or phase not in ('reserved','committed')").fetchone()[0]: result = "incomplete-charge"
    elif db.execute("select count(*) from allocation where owner not in ('repo:compiler:prototype','repo:compiler:release') or kind != 'compiler-workspace'").fetchone()[0] or db.execute("select count(*)-count(distinct owner)+count(*)-count(distinct id) from allocation").fetchone()[0]: result = "foreign-charge"
    elif db.execute("select count(*) from allocation where phase != 'committed'").fetchone()[0]: result = "incomplete-charge"
    else: result = "lane-charges"
    results.append(result)
print(json.dumps(results))
