from pathlib import Path
import json, sqlite3
fixture = json.loads(Path(__file__).with_name("nest2d-sql-identities.json").read_text())
for case in fixture:
    db = sqlite3.connect(":memory:")
    columns = case["columns"]
    db.execute("create table item (" + ", ".join(column + " not null" for column in columns) + ")")
    db.executemany("insert into item values (" + ",".join("?" for _ in columns) + ")", case["rows"])
    count = db.execute("select count(*) from (select 1 from item group by " + ",".join(columns) + " having count(*) > 1)").fetchone()[0]
    assert count == case["duplicates"], case["name"]
sql = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql").read_text()
db = sqlite3.connect(":memory:"); db.executescript(sql)
objects = list(db.execute("select type from sqlite_schema"))
assert objects and all(kind == "table" for kind, in objects)
print(f"PASS: {len(fixture)} identity cases and {len(objects)} table-only schema objects (SQLite)")
