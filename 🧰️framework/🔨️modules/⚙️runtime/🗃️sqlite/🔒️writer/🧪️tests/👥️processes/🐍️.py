import sqlite3,sys
path,count,deadline=sys.argv[1],int(sys.argv[2]),float(sys.argv[3])
db=sqlite3.connect(path,timeout=deadline,isolation_level=None)
for _ in range(count):
    db.execute("BEGIN IMMEDIATE");db.execute("UPDATE counter SET value=value+1");db.execute("COMMIT")
db.close()
