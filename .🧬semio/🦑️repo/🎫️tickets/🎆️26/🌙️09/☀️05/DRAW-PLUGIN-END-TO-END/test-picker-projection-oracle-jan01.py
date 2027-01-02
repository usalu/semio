import json
from pathlib import Path
import sqlite3

fixture = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📦️canvas-output/🔎️picker-previews/🧪️interest/🔣️.json")
database = sqlite3.connect(":memory:")
database.executescript("""
    create table waiting (id integer primary key);
    create table finished (id integer primary key);
    create table viewport (id integer primary key);
""")

cases = json.loads(fixture.read_bytes())
for case in cases:
    if "settle" in case:
        database.execute("delete from waiting where id=?", (case["settle"],))
        database.execute("insert into finished values (?)", (case["settle"],))
    database.execute("delete from viewport")
    database.executemany("insert or ignore into viewport values (?)", ((row,) for row in case["visible"]))
    projected = "select id from viewport where id<1024 except select id from finished"
    previous = database.execute("select id from waiting order by id").fetchall()
    current = database.execute(f"select id from ({projected}) order by id").fetchall()
    next_row, = database.execute(f"select min(id) from ({projected})").fetchone()
    assert case["next"] == next_row
    assert case["retry"] == bool(current and current != previous)
    database.execute("delete from waiting")
    database.execute(f"insert into waiting {projected}")

print(f"{len(cases)} picker projections match the SQLite set-difference oracle")
