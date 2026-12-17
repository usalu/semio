import json,sqlite3,sys

def plan(case):
    database=sqlite3.connect(":memory:")
    database.execute("create table target(path text primary key,bytes integer,used integer,busy integer)")
    database.executemany("insert into target values(?,?,?,?)",[(row["path"],row["bytes"],row["usedMs"],int(row["busy"])) for row in case["targets"]])
    out,total=[],0
    for path,size in database.execute("select path,bytes from target where busy=0 and %d-used>=%d order by used,path"%(case["nowMs"],case["idleMs"])).fetchall():
        if total>=case["needBytes"]:break
        total+=size;out.append(path)
    return out

print(json.dumps([plan(case) for case in json.load(sys.stdin)]))
