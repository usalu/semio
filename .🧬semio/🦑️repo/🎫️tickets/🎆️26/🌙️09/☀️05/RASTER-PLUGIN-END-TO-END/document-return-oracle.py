import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/♻️retirement/🌳️typed/🧪️tests/🔬️document/original-document-return.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table owners (alias integer primary key)")
db.executemany("insert into owners values (?)", [(1,), (2,)])
db.execute("delete from owners where alias = 1")
live = db.execute("select exists(select 1 from owners)").fetchone()[0] == 1
db.execute("delete from owners where alias = 2")
retired = db.execute("select not exists(select 1 from owners)").fetchone()[0] == 1
assert {"liveAliasRetained": live, "returnedRetired": retired} == fixture["expected"]
print("SQLite ownership frontier agrees with the neutral fixture")
