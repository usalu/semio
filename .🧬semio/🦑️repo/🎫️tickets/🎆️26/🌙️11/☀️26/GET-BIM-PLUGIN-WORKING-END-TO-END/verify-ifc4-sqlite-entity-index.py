import sqlite3

db = sqlite3.connect(":memory:")
db.execute("create table entity(id integer primary key, ordinal integer not null)")
db.executemany("insert into entity values(?,?)", [((i*2)+1,i) for i in range(1024)])
for key, expected in [(1,0),(1025,512),(2047,1023),(1024,None),(9999,None)]:
    result = db.execute("select ordinal from entity where id=?", (key,)).fetchone()
    assert (result[0] if result else None) == expected
try:
    db.execute("insert into entity values(?,?)", (1025,7777))
except sqlite3.IntegrityError:
    pass
else:
    raise AssertionError("duplicate key accepted")
assert db.execute("select ordinal from entity where id=1025").fetchone() == (512,)
print("SQLite ordered ID index duplicate and absent oracle passed for 1024 keys")
