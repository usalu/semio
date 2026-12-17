import sqlite3
c=sqlite3.connect(":memory:")
c.executescript("create table private (seq integer primary key, key text unique, generation integer); create table input (seq integer primary key, key text, generation integer);")
c.executemany("insert into private(key) values (?)",[("a",),("b",)])
c.commit()
def step(limit, generation):
 c.execute("begin")
 if c.execute("select count(*) from input").fetchone()[0] >= limit:
  c.rollback(); return False
 row=c.execute("select seq,key from private order by seq limit 1").fetchone()
 if row is None:
  c.rollback(); return None
 c.execute("insert into input(key,generation) values (?,?)",(row[1],generation))
 c.execute("delete from private where seq=?",(row[0],))
 c.commit(); return True
assert step(1,42)
assert step(1,42) is False
assert c.execute("select key,generation from private order by seq").fetchall()==[("b",None)]
assert step(2,42)
assert step(2,42) is False
assert c.execute("select key,generation from input order by seq").fetchall()==[("a",42),("b",42)]
print("SQLite",sqlite3.sqlite_version,"ordered private admission and refusal ownership passed")
