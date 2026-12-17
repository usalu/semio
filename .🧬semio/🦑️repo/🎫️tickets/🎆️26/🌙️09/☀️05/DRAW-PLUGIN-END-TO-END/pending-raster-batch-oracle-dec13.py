import sqlite3
c=sqlite3.connect(":memory:")
c.execute("create table queue (seq integer primary key, key text)")
c.execute("create table batch (seq integer primary key, key text unique)")
c.execute("insert into queue(key) values ('old')")
c.executemany("insert into batch(key) values (?)", [("a",),("b",)])
c.commit()
assert c.execute("select count(*) from batch").fetchone()[0]==2
c.execute("begin")
c.execute("insert into queue(key) select key from batch order by seq")
c.rollback()
assert c.execute("select key from queue order by seq").fetchall()==[("old",)]
assert c.execute("select key from batch order by seq").fetchall()==[("a",),("b",)]
c.execute("begin")
c.execute("insert into queue(key) select key from batch order by seq")
c.execute("delete from batch")
c.commit()
assert c.execute("select key from queue order by seq").fetchall()==[("old",),("a",),("b",)]
assert c.execute("select count(*) from batch").fetchone()[0]==0
print("SQLite",sqlite3.sqlite_version,"atomic rollback and ordered ownership transfer passed")
