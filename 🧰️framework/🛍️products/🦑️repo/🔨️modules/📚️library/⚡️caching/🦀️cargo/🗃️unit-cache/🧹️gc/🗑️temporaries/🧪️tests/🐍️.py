import json,sqlite3,sys

policy=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["Policy"]["const"]

def plan(state):
    database=sqlite3.connect(":memory:")
    database.execute("create table file(path text primary key,used integer)")
    database.executemany("insert into file values(?,?)",[(row["path"],row["lastUsedMs"]) for row in state["files"]])
    now=state["nowMs"]
    stale=0 if state["pressure"] else policy["staleMilliseconds"]
    rows=database.execute("select path from file where ?-used>=? and ?-used>=? order by used,path",(now,policy["minimumAgeMilliseconds"],now,stale)).fetchall()
    return [row[0] for row in rows]

print(json.dumps([plan(state) for state in json.load(sys.stdin)]))
