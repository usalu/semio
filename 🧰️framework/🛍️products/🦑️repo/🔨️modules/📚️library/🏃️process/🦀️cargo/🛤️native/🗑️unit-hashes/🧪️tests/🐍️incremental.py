import json,sqlite3,sys

def plan(case):
    database=sqlite3.connect(":memory:")
    database.execute("create table session(path text primary key,lane text,bytes integer,used integer,held integer,working integer,busy integer)")
    database.executemany("insert into session values(?,?,?,?,?,?,?)",[(row["path"],row["lane"],row["bytes"],row["usedMs"],int(row["held"]),int(row["working"]),int(row["busy"])) for row in case["sessions"]])
    now,age=case["nowMs"],case["minimumAgeMs"]
    eligible="held=0 and working=0 and %d-used>=%d"%(now,age)
    gone=[]
    for lane,total in database.execute("select lane,sum(bytes) from session group by lane order by lane").fetchall():
        for path,size in database.execute("select path,bytes from session where lane=? and %s order by used,path"%eligible,(lane,)).fetchall():
            if total<=case["laneBudgetBytes"]:break
            total-=size;gone.append(path)
    planned=sum(database.execute("select bytes from session where path=?",(path,)).fetchone()[0] for path in gone)
    ordered=[row[0] for row in database.execute("select path from session where path in (%s) order by used,path"%",".join("?"*len(gone)),gone).fetchall()] if gone else []
    pressure=[]
    for path,size in database.execute("select path,bytes from session where busy=0 and %s order by used,path"%eligible).fetchall():
        if path in gone:continue
        if planned>=case["needBytes"]:break
        planned+=size;pressure.append(path)
    return ordered+pressure

print(json.dumps([plan(case) for case in json.load(sys.stdin)]))
