"""✅️ Loads the SQL mirror into sqlite3 and compares it with the copy embedded in the TypeScript constant."""
import json, pathlib, re, sqlite3

Q = pathlib.Path.home() / ".frz/features1223/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot"
sql = (Q / "🗄️.sql").read_text()
db = sqlite3.connect(":memory:")
db.execute("PRAGMA foreign_keys=ON")
db.executescript(sql)
tables = [r[0] for r in db.execute("select name from sqlite_master where type='table'")]
for table in tables:
    db.execute(f"select * from {table}")
embedded = json.loads(re.search(r"BIM_MODEL_SQLITE_SCHEMA=(.*);", (Q / "🗄️schema/🟦️.ts").read_text()).group(1))
codec = re.search(r'BIM_MODEL_SQLITE_SCHEMA[=:]', (Q / "🟦️.ts").read_text())
print("tables", len(tables), "embedded equals sql:", embedded == sql, "fk:", db.execute("pragma foreign_key_check").fetchall())
