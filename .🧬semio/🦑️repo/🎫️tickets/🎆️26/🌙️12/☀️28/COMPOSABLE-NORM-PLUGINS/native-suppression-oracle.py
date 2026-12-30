"""🧮 Verify suppression cases independently with SQLite recursive queries."""

import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/📇️native-hub-group/🧪️tests/🔣️.json"
cases = json.loads(fixture.read_text())
names = {"explicit suppressed root is reacquired", "explicit suppressed prerequisite is reacquired", "explicit suppressed foreign root remains refused", "failed selected suppressed prerequisite blocks dependent", "suppressed dependency"}
assert len([case for case in cases if case["name"] in names]) == len(names)
for case in cases:
    if case["name"] not in names:
        continue
    db = sqlite3.connect(":memory:")
    db.executescript("CREATE TABLE edge(parent TEXT, child TEXT); CREATE TABLE selected(id TEXT); CREATE TABLE foreign_id(id TEXT); CREATE TABLE suppressed(id TEXT);")
    db.executemany("INSERT INTO edge VALUES (?, ?)", [(node["id"], dep[0]) for node in case["nodes"] for dep in node["deps"]])
    for table, field in [("selected", "selected"), ("foreign_id", "foreign"), ("suppressed", "suppressed")]:
        db.executemany(f"INSERT INTO {table} VALUES (?)", [(id,) for id in case[field]])
    rows = db.execute("""
        WITH RECURSIVE closure(root, id) AS (
            SELECT id, id FROM selected
            UNION SELECT closure.root, edge.child FROM closure JOIN edge ON edge.parent = closure.id
        )
        SELECT root FROM closure GROUP BY root
        HAVING SUM(EXISTS(SELECT 1 FROM foreign_id WHERE foreign_id.id = closure.id)
            OR (EXISTS(SELECT 1 FROM suppressed WHERE suppressed.id = closure.id)
                AND NOT EXISTS(SELECT 1 FROM selected WHERE selected.id = closure.id))) = 0
        ORDER BY root
    """).fetchall()
    roots = [row[0] for row in rows]
    assert roots == case["roots"], (case["name"], roots, case["roots"])
    print(case["name"] + ": passed")
    db.close()
