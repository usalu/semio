import json
from pathlib import Path
import sqlite3

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🔎️find/🧪️tests/🔬️unit/selection.json")
document = json.loads(fixture.read_text())
with sqlite3.connect(":memory:") as database:
    database.execute("create table sheets(identity primary key, title)")
    database.executemany("insert into sheets values (?,?)", document["sheets"])
    for row in document["requests"]:
        matched = database.execute("select exists(select 1 from sheets where identity=:sheetId and title=:sheetName)", row).fetchone()
        assert matched == (int(row["accepted"]),), row
print(f'{len(document["requests"])} source identity cases matched SQLite workbook relation')
