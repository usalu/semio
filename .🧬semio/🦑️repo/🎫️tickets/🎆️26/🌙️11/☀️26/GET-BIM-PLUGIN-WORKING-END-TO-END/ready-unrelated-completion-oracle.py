import json
import pathlib
import sqlite3

rows=json.loads(pathlib.Path(__file__).with_name("ready-unrelated-completion.json").read_text())
db=sqlite3.connect(":memory:")
db.execute("create table cases(name text, changed text, expected text)")
db.executemany("insert into cases values(:name,:changed,:expected)",rows)
for name,expected,actual in db.execute("select name,expected,case when changed in ('native-input','physical-input') then 'unproven' else 'applied' end from cases"):
    assert actual==expected,(name,expected,actual)
print(f"SQLite completion oracle: {len(rows)} cases passed")
