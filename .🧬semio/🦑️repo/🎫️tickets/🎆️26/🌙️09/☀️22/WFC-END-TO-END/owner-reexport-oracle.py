import json
import sqlite3
from pathlib import Path

root = Path("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts")
def case(artifact, name):
    return root / artifact / "🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations" / name
def read(path):
    return json.loads((path / "🔣️.json").read_text())
for name, kind in [("🔗️connect-slots/🔗️joins", "ConnectSlots"), ("✂️disconnect-slots/✂️severs", "DisconnectSlots")]:
    p = case("🧊️3d", name)
    before = read(p / "📸️snapshot/⬅️before")
    after = read(p / "📸️snapshot/➡️after")
    mutation = read(p / "🦠️mutation")[kind]
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE edges (position INTEGER, id TEXT, body TEXT)")
    db.executemany("INSERT INTO edges VALUES (?, ?, ?)", [(i, row["id"], json.dumps(row)) for i, row in enumerate(before["edges"])])
    if kind == "ConnectSlots":
        db.execute("UPDATE edges SET position = position + 1 WHERE position >= ?", (mutation["index"],))
        row = mutation["edge"]
        db.execute("INSERT INTO edges VALUES (?, ?, ?)", (mutation["index"], row["id"], json.dumps(row)))
    else:
        db.execute("DELETE FROM edges WHERE id = ?", (mutation["id"],))
    assert [json.loads(row[0]) for row in db.execute("SELECT body FROM edges ORDER BY position")] == after["edges"]
for name, kind, key in [("📛️change-tile-label/📛️relabels", "ChangeTileLabel", "label"), ("🖼️change-tile-media/🖼️replaces", "ChangeTileMedia", "media")]:
    p = case("🧱️grid3d", name)
    before = read(p / "📸️snapshot/⬅️before")
    after = read(p / "📸️snapshot/➡️after")
    mutation = read(p / "🦠️mutation")[kind]
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE tiles (id TEXT, body TEXT)")
    db.executemany("INSERT INTO tiles VALUES (?, ?)", [(row["id"], json.dumps(row)) for row in before["tiles"]])
    ident = mutation.get("id", mutation.get("tileId"))
    db.execute("UPDATE tiles SET body = json_set(body, ?, json(?)) WHERE id = ?", ("$." + key, json.dumps(mutation[key]), ident))
    rows = {ident: json.loads(body) for ident, body in db.execute("SELECT id, body FROM tiles")}
    assert rows == {row["id"]: row for row in after["tiles"]}
print("SQLite independently reproduces four authored connection and settings fixtures")
