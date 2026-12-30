import json
import sqlite3
from pathlib import Path

path = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📚️archive-load-reload-and-revert/🧫️fresh-history.json")
fixture = json.loads(path.read_text())
db = sqlite3.connect(":memory:")
db.execute("create table member(parent text, slot text, child text)")
db.executemany("insert into member values (:parent,:slot,:id)", fixture["roster"])
rows = db.execute("select case when parent = ? then ? else parent end as owner, slot, child from member order by owner, slot, child", ("old-root", "new-root")).fetchall()
assert [{"parent": parent, "slot": slot, "id": child, "ordinal": i} for i, (parent, slot, child) in enumerate(rows)] == fixture["rebound"]
for case in fixture["generations"]:
    actual = db.execute("select ? = ? and ? = ?", (case["before"][0], case["after"][0], case["before"][1], case["after"][1])).fetchone()[0]
    assert bool(actual) == case["accept"]
print("fresh-history neutral oracle passed")
