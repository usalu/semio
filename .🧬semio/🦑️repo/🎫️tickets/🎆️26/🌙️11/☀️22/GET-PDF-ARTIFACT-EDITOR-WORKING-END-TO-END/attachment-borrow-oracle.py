import sqlite3
db=sqlite3.connect(":memory:")
db.execute("create table objects(id text, kind text, bytes blob, subtype text, params text)")
db.executemany("insert into objects values(?,?,?,?,?)",[("a","stream",b"abc","text/plain","date"),("b","null",None,None,None)])
for mode, key, expected in [("ref","a",(b"abc","text/plain","date")),("ref","missing",None),("ref","b",None),("direct","a",(b"abc","text/plain","date"))]:
    row=db.execute("select kind,bytes,subtype,params from objects where id=?",(key,)).fetchone()
    observed=None if row is None or row[0]!="stream" else row[1:]
    assert observed==expected,(mode,key)
print("four neutral stream selection cases passed")
