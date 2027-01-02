import json
from pathlib import Path
import sqlite3

law = json.loads(Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🗺️window-picture/🧪️authority/🔣️.json").read_text())["viewportMemo"]
db = sqlite3.connect(":memory:")
db.execute("create table root (slot integer primary key,width real,height real)")
work = 0
has_derived = False
for row in law["frames"]:
    if row.get("artboard"):
        expected = row["artboard"]
        has_derived = False
        db.execute("delete from root")
    else:
        count = db.execute("select count(*) from root").fetchone()[0]
        if count == len(row["roots"]) and has_derived:
            slots = row["dirty"]
        else:
            db.execute("delete from root")
            slots = range(len(row["roots"]))
        for slot in slots:
            db.execute("insert or replace into root values (?,?,?)", (slot,*row["roots"][slot]))
            work += 1
        has_derived = True
        expected = list(db.execute("select coalesce(max(width),0),coalesce(max(height),0) from root").fetchone())
        if min(expected) <= 0:
            expected = [1024,1024]
    assert expected == row["expected"]
    assert work == row["measured"]
print("SQLite confirms frame bounds and the declared root update sequence")
