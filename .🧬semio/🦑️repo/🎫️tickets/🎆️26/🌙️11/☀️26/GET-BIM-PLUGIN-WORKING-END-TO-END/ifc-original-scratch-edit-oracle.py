import sqlite3

def reference(edits, item_limit, byte_limit, cancel=False):
    with sqlite3.connect(":memory:") as db:
        db.execute("create table scratch(id integer primary key, value integer, fingerprint text)")
        db.executemany("insert into scratch values(?,?,?)",[(0,3,None),(1,None,None),(2,11,None),(3,21,"read")])
        db.commit()
        db.execute("begin")
        funded = not cancel and len(edits)<=item_limit and 8*len(edits)<=byte_limit
        if funded:
            for index,value in edits:
                result=db.execute("update scratch set value=? where id=? and value is not null and fingerprint is null",(value,index))
                if result.rowcount!=1:
                    db.rollback()
                    break
            else:
                db.commit()
        else:
            db.rollback()
        return [v for (v,) in db.execute("select value from scratch order by id")]

old=[3,None,11,21]
for edits,items,bytes_,cancel,expected in [
    ([(0,7),(2,19)],2,16,False,[7,None,19,21]),
    ([(0,7),(2,19)],1,16,False,old),
    ([(0,7),(2,19)],2,15,False,old),
    ([(0,7),(2,19)],2,16,True,old),
    ([(0,7),(1,19)],2,16,False,old),
    ([(0,7),(3,19)],2,16,False,old),
    ([(0,7),(4,19)],2,16,False,old),
]:
    assert reference(edits,items,bytes_,cancel)==expected
print("SQLite transaction reference matches all seven scratch edit vectors")
