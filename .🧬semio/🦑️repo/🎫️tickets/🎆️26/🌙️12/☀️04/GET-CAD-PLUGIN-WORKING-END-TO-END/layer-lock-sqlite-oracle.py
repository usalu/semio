import json
import sqlite3
from pathlib import Path

fixture = Path("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🗒️annotations/🔣️.json")
locks = json.loads(fixture.read_text(encoding="utf-8"))["layerLocks"]
db = sqlite3.connect(":memory:")
db.executescript("create table layers(id text primary key, locked integer); create table items(kind text, id text, layer_id text); create table edits(kind text, item_id text, field text, target_layer text);")
db.executemany("insert into layers values (?,?)", [(locks["layerId"], 1), ("unlocked-layer", 0)])
db.executemany("insert into items values (?,?,?)", [("annotation", locks["annotationId"], locks["layerId"]), ("plane", locks["planeId"], locks["layerId"])])
edits = [("annotation", locks["annotationId"], edit["field"], edit.get("value") if edit["field"] == "layer" else None) for edit in locks["annotationEdits"]]
edits += [("plane", locks["planeId"], edit["field"], edit.get("value") if edit["field"] == "layer" else None) for edit in locks["planeEdits"]]
db.executemany("insert into edits values (?,?,?,?)", edits)
rows = db.execute("select e.kind,e.field,src.locked,coalesce(dst.locked,0) from edits e join items i on i.kind=e.kind and i.id=e.item_id join layers src on src.id=i.layer_id left join layers dst on dst.id=e.target_layer order by e.kind,e.field").fetchall()
assert len(rows) == len(edits) == 5, rows
assert all(row[2] == 1 for row in rows), rows
assert all(row[1] != "layer" or row[3] == 0 for row in rows), rows
print("SQLite oracle: blocked 5/5 edits on locked source layers; both reassignment targets are unlocked.")
