import sqlite3
c=sqlite3.connect(":memory:")
c.executescript("create table owner(slot integer, epoch integer, source blob, phase text); insert into owner values (4,7,x'01020304','reserved');")
c.commit()
def allocate(budget, demand):
 c.execute("begin")
 if budget<demand: c.rollback();return False
 c.execute("update owner set phase='ready' where slot=4 and epoch=7 and phase='reserved'"); c.commit();return True
assert not allocate(15,16)
assert c.execute("select phase,length(source) from owner").fetchone()==("reserved",4)
assert allocate(16,16)
def take(slot,epoch):
 c.execute("begin")
 row=c.execute("select source from owner where slot=? and epoch=? and phase='ready'",(slot,epoch)).fetchone()
 if row is None:c.rollback();return None
 c.execute("delete from owner where slot=? and epoch=?",(slot,epoch));c.commit();return row[0]
assert take(4,8) is None
assert take(4,7)==bytes([1,2,3,4])
assert take(4,7) is None
print("SQLite",sqlite3.sqlite_version,"underfunding and exact one-shot ledger identity passed")
