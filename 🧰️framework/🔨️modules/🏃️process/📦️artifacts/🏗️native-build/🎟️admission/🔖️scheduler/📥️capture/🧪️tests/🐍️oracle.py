import json
import pathlib
import sqlite3

fixture = json.loads(pathlib.Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
rows = [db.execute("SELECT json_extract(?, '$.target.name'), json_extract(?, '$.executable')", (line, line)).fetchone() for line in fixture["stdout"] if db.execute("SELECT json_valid(?)", (line,)).fetchone()[0] and db.execute("SELECT json_extract(?, '$.reason')", (line,)).fetchone()[0] == "compiler-artifact"]
assert [list(row) for row in rows] == fixture["executables"]
print("SQLite Cargo artifact oracle passed")
