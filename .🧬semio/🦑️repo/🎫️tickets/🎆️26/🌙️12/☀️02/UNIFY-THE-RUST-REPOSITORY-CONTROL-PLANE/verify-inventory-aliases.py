"""🗺️ Replay graph and manifest name ownership using independent SQLite relations."""
from pathlib import Path
import json
import sqlite3

root = next(p for p in Path(__file__).resolve().parents if (p/"Cargo.toml").is_file())
fixture = next(root.glob("🧰*/🛍*/🦑*/🔨*/🎛*dashboard/🧪*/🧫*/🎮*/project-aliases.json"))
contract = json.loads(fixture.read_bytes())
for case in contract["cases"]:
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE projects(name TEXT PRIMARY KEY, root TEXT NOT NULL)")
    db.executemany("INSERT OR REPLACE INTO projects VALUES (?,?)", contract["graph"])
    conflicts = 0
    for explicit,location in case["manifests"]:
        first = db.execute("SELECT MIN(name) FROM projects WHERE root=?", (location,)).fetchone()[0]
        name = explicit or first or ("workspace" if location=="." else location.rsplit("/",1)[-1])
        if db.execute("SELECT 1 FROM projects WHERE name=? AND root<>?", (name,location)).fetchone():
            conflicts += 1
            continue
        db.execute("DELETE FROM projects WHERE root=?", (location,))
        db.execute("INSERT INTO projects VALUES (?,?)", (name,location))
    assert db.execute("SELECT name,root FROM projects ORDER BY name").fetchall()==list(map(tuple,case["expected"]))
    assert conflicts==case["conflicts"]
    db.close()
print(f"{len(contract['cases'])} ownership cases agree with SQLite")
