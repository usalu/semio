import json,sqlite3,sys
f=json.load(sys.stdin);db=sqlite3.connect(":memory:");print(json.dumps({r["id"]:db.execute("select case when ? is null or ? < ? then 'download' else 'pressure' end",(r["stopMs"],r["downloadMs"],r["stopMs"])).fetchone()[0] for r in f["cases"]}))
