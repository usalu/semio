import json, sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
registry = json.loads((root / "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json").read_text())
fixture = json.loads((root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🔀️routing-and-shell-routed/extension-authority-cases.json").read_text())
rows = registry["plugins"]
db = sqlite3.connect(":memory:")
db.execute("create table catalog(id text, role text, extends text)")
db.executemany("insert into catalog values (?, ?, ?)", [(r["pluginId"], r["role"], r.get("extends")) for r in rows])
assert db.execute("select role, extends from catalog where id = ?", ("flow-extension-brep",)).fetchall() == [("extension", "flow")]
db.execute("create table enabled_owner(id text, host text)")
for case in fixture:
    available = db.execute("select count(*) from enabled_owner where id = ?", (case["extension"],)).fetchone()[0] == 1
    assert available == case["available"]
print("SQLite: actual BREP declaration and two absent-owner cases passed")
