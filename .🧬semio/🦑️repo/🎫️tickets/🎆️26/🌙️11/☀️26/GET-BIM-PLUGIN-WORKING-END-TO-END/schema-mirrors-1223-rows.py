"""✅️ Inserts the rows of the TypeScript projection into the SQL mirror with every CHECK and foreign key on."""
import json, pathlib, sqlite3, sys

Q = pathlib.Path.home() / ".frz/features1223/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot"
db = sqlite3.connect(":memory:")
db.executescript((Q / "🗄️.sql").read_text())
db.execute("PRAGMA foreign_keys=ON")
db.execute("PRAGMA defer_foreign_keys=ON")
db.execute("BEGIN")
failures = {}
for table, rows in json.loads(pathlib.Path(sys.argv[1]).read_text()):
    width = len(db.execute(f"pragma table_info({table})").fetchall())
    for row in rows:
        values = [int(v[1:]) if isinstance(v, str) and v.startswith("#") else v for v in row]
        values += [None] * 0
        try:
            db.execute(f"INSERT INTO {table} VALUES({','.join('?' * len(values))})", values)
        except sqlite3.Error as error:
            failures.setdefault(table, f"{error} (row of {len(values)}, table of {width})"[:600])
print("foreign key violations:", db.execute("pragma foreign_key_check").fetchall()[:5])
print("constraint failures:", failures or "none")
