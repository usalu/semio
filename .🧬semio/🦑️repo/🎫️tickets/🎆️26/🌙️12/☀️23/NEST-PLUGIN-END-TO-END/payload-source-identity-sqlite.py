from pathlib import Path
import json
import sqlite3

root = Path.cwd() / "🧰️framework/🔨️modules/⏯️tool-run/📨️payload/🌊️stream"
fixture = json.loads((root / "🧪️tests/🧫️fixtures/source-identity.json").read_text())
schema = json.loads((root / "🧬️schema/source-identity.json").read_text())
assert set(schema["required"]) == set(fixture)
source = fixture["source"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table observed(run integer, generation integer, base integer, lent integer, exact integer)")
    db.executemany("insert into observed values (?,?,?,?,?)", [(v["identity"]["run"],v["identity"]["generation"],v["identity"]["baseByte"],v["lent"],v["exact"]) for v in fixture["views"]])
    bad = db.execute("select count(*) from observed where lent != (run = ?) or exact != (run = ? and generation = ? and base = ?)", (source["run"],source["run"],source["generation"],source["baseByte"])).fetchone()[0]
    assert bad == 0
print(f"{len(fixture['views'])} source identity cases agree with SQLite")
