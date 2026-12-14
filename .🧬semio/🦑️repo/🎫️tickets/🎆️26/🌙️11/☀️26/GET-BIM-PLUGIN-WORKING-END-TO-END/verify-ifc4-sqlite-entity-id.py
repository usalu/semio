import sqlite3

db = sqlite3.connect(":memory:")
db.execute("create table entity(id text not null)")
db.execute("insert into entity values(?)", ("18446744073709551615",))
word = db.execute("select id from entity").fetchone()[0]
assert int(word) == 2**64 - 1
assert str(int(word)) == word
assert str(int("001")) != "001"
assert int("18446744073709551616") > 2**64 - 1
print("SQLite unsigned IFC ID lexical oracle passed")
