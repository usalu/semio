import json
import sqlite3
from pathlib import Path

base = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status")
policy = json.loads((base / "🧬️schema/🔣️.json").read_text())["definitions"]["Policy"]["const"]["summary"]
fixture = json.loads((base / "📝️worker-report/🧪️tests/🚢️origin.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table allowed(name text primary key)")
db.executemany("insert into allowed values (?)", ((x,) for x in policy["originSections"]))
for name in fixture["allowed"]:
    assert db.execute("select count(*) from allowed where name=?", (name,)).fetchone()[0] == 1
for name in fixture["refused"]:
    assert db.execute("select count(*) from allowed where name=?", (name,)).fetchone()[0] == 0
assert set(policy["originSections"]) <= set(policy["sections"])
print("SQLite origin projection policy passed")
