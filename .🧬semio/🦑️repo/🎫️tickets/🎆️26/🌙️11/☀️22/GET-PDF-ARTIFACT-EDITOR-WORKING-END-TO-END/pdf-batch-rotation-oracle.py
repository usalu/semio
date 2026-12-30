"""🧪 Use SQLite to verify normalized rotations and atomic selection refusal."""
from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name("pdf-batch-rotation-cases.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table selected (page integer)")
db.execute("create table pages (page integer primary key, rotation integer)")
for case in cases:
    db.execute("delete from selected")
    db.execute("delete from pages")
    db.executemany("insert into pages values (?,?)", enumerate(case["pages"]))
    db.executemany("insert into selected values (?)", [(page,) for page in case["selected"]])
    invalid = db.execute("select not exists(select 1 from selected) or exists(select 1 from selected left join pages using(page) where rotation is null)").fetchone()[0]
    change = 90 if case["direction"] == "right" else -90
    actual = None if invalid else [list(row) for row in db.execute("select distinct page, ((rotation + ?) % 360 + 360) % 360 from pages join selected using(page) order by page", (change,))]
    assert actual == case["expected"], (case, actual)
print(f"{len(cases)} independent page rotation cases")
