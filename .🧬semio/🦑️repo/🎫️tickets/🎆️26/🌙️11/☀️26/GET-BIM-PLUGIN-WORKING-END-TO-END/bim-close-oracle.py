import json,sqlite3,sys
f=json.load(sys.stdin);db=sqlite3.connect(":memory:");print(json.dumps({r["browser"]:bool(db.execute("select ? <> 'closed'",(r["browser"],)).fetchone()[0]) for r in f["cases"]}))
