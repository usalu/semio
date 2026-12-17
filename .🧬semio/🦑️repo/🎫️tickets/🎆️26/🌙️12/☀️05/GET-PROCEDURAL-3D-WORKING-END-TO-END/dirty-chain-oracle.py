from pathlib import Path
import json
import sqlite3

fixture = Path(__file__).resolve().parents[7] / "🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/🧱️model/🔏️hash-and-dirty-set/🧪️.json"
n = json.loads(fixture.read_text())["chainNodes"]
db = sqlite3.connect(":memory:")
db.execute("create table edge(src integer, dst integer)")
db.executemany("insert into edge values (?, ?)", ((i - 1, i) for i in range(1, n)))
actual = [row[0] for row in db.execute("with recursive reach(n) as (select 0 union select edge.dst from edge join reach on edge.src = reach.n) select n from reach order by n")]
assert actual == list(range(n))
print(f"SQLite reachability: {len(actual)} nodes")
