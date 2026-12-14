import sqlite3

connection = sqlite3.connect(":memory:")
connection.execute("create table entity(id integer primary key, document integer, ordinal integer)")
connection.executemany("insert into entity values(?,?,?)", [(2,3,0),(4,3,1),(1,7,0)])
actual = list(connection.execute("select id from entity where document=? order by ordinal", (3,)))
assert actual == [(2,), (4,)]
assert connection.execute("select count(*) from entity where document=?", (8,)).fetchone()[0] == 0
print("SQLite entity ordering and empty-owner oracle passed")
