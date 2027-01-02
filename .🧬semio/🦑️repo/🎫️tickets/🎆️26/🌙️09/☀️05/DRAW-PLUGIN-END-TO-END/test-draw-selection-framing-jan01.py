import json
from pathlib import Path
import sqlite3

fixture = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🗺️window-picture/🧪️authority/🔣️.json")
law = json.loads(fixture.read_text())["selectionFit"]
db = sqlite3.connect(":memory:")
db.execute("create table layer (id text primary key, x real, y real, r real, b real, locked integer)")
db.execute("create table selection (id text primary key)")
db.executemany("insert into layer values (?,?,?,?,?,?)", ((row["id"],*row["bounds"],row["locked"]) for row in law["artwork"]))
bounds = "select min(x),min(y),max(r),max(b) from layer join selection using (id)"
for row in law["cases"]:
    db.execute("delete from selection")
    db.executemany("insert into selection values (?)", ((layer,) for layer in row["selection"]))
    frame = db.execute(bounds).fetchone()
    handles = db.execute(bounds + " where locked=0").fetchone()
    assert list(frame) == row["frame"]
    assert (None if handles[0] is None else list(handles)) == row["handles"]
print("SQLite confirms visible selection framing and independent editable handle bounds")
