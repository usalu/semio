import sqlite3
c=sqlite3.connect(":memory:")
c.executescript("create table item(frame integer,slot integer,epoch integer,decoder_open integer,source_open integer,ready integer); insert into item values(42,4,7,1,1,1);")
def take(frame,slot,epoch):
 c.execute("begin")
 row=c.execute("select frame,slot,epoch from item where frame=? and slot=? and epoch=? and decoder_open=0 and source_open=0 and ready=1",(frame,slot,epoch)).fetchone()
 if row is None:c.rollback();return None
 c.execute("delete from item where frame=? and slot=? and epoch=?",(frame,slot,epoch));c.commit();return row
assert take(42,4,7) is None
c.execute("update item set decoder_open=0");c.commit()
assert take(42,4,7) is None
c.execute("update item set source_open=0");c.commit()
assert take(43,4,7) is None
assert take(42,4,8) is None
assert take(42,4,7)==(42,4,7)
assert take(42,4,7) is None
print("SQLite",sqlite3.sqlite_version,"retirement gate and exact frame/ledger identity passed")
