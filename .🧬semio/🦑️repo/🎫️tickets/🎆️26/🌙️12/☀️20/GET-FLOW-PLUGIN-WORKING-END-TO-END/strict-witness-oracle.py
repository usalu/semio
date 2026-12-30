from pathlib import Path
import sqlite3

fixture, = Path(".").glob("*framework/*products/*os/*modules/*plugin/*instance/*docs/*envelope/*staging/*envelope-jobs/strict-witness.json")
connection = sqlite3.connect(":memory:")
fields = ("inspect", "ready", "same_epoch", "same_incarnation", "same_generation", "same_revision", "same_children", "same_scope")
expression = " AND ".join("json_extract(value, '$." + key + "')" for key in fields)
rows = connection.execute("SELECT json_extract(value, '$.id'), json_extract(value, '$.valid'), " + expression + " FROM json_each(?)", (fixture.read_text(),)).fetchall()
assert len(rows) == 9
assert len({row[0] for row in rows}) == len(rows)
assert all(expected == actual for _, expected, actual in rows), rows
print(f"SQLite {sqlite3.sqlite_version}: {len(rows)} witness cases passed")
