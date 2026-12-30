import json
import sqlite3
from pathlib import Path

path = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🎟️capture/🧪️tests/🔣️.json")
vector = json.loads(path.read_text())["mountedHeader"]["sourceFrontier"]
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE operation (captured_revision BLOB, captured_config INTEGER, live_revision BLOB, live_config INTEGER)")
revision = bytes([vector["revisionByte"]]) * 32
rebased = bytes([vector["rebasedRevisionByte"]]) * 32
config = vector["configGeneration"]
db.execute("INSERT INTO operation VALUES (?, ?, ?, ?)", (revision, config, revision, config))
db.execute("UPDATE operation SET live_revision = ?, live_config = ?", (rebased, vector["rebasedConfigGeneration"]))
captured_revision, captured_config, live_revision, live_config = db.execute("SELECT * FROM operation").fetchone()
assert (captured_revision, captured_config) == (revision, config)
assert (live_revision, live_config) == (rebased, vector["rebasedConfigGeneration"])
assert (captured_revision, captured_config) != (live_revision, live_config)
print("SQLite: source frontier remains distinct after rebasing")
