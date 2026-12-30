import json
import sqlite3
from pathlib import Path

fixture = Path("🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🔒️protection/🔣️.json")
data = json.loads(fixture.read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE layer(id TEXT PRIMARY KEY, parent TEXT, locked BOOLEAN NOT NULL)")
pending = [(None, layer) for layer in data["layers"]]
while pending:
    parent, layer = pending.pop()
    db.execute("INSERT INTO layer VALUES (?, ?, ?)", (layer["id"], parent, layer["locked"]))
    pending.extend((layer["id"], child) for child in layer.get("children", []))
query = """
WITH RECURSIVE reach(ancestor, related, locked) AS (
    SELECT parent, id, locked FROM layer WHERE parent IS NOT NULL
    UNION ALL
    SELECT layer.parent, reach.related, reach.locked FROM reach
    JOIN layer ON layer.id = reach.ancestor WHERE layer.parent IS NOT NULL
)
SELECT id, locked,
    EXISTS(SELECT 1 FROM reach JOIN layer AS a ON a.id = reach.ancestor WHERE related = layer.id AND a.locked) AS inherited,
    EXISTS(SELECT 1 FROM reach WHERE ancestor = layer.id AND reach.locked) AS descendant
FROM layer
"""
actual = {}
for layer_id, locked, inherited, descendant in db.execute(query):
    editable = not (locked or inherited)
    actual[layer_id] = dict(locked=bool(locked), inherited=bool(inherited), descendant=bool(descendant),
                            editable=editable, structural=editable and not descendant, canChangeLock=not inherited)
assert actual == {case["id"]: case["expected"] for case in data["cases"]}
roots = {layer["id"] for layer in data["layers"]}
assert {layer_id for layer_id in roots if actual[layer_id]["structural"]} == {"outside"}
print(f"SQLite {sqlite3.sqlite_version}: {len(actual)} protection cases and {len(roots)} closed-window root rows")
