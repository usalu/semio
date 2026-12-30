import json
import sqlite3
from pathlib import Path

fixture = Path("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️validation-work/receiver.json")
rows = json.loads(fixture.read_text())["cases"]
connection = sqlite3.connect(":memory:")
connection.execute("create table diagnostics (ordinal integer primary key, code text not null, message text not null)")
connection.executemany("insert into diagnostics values (?, ?, ?)", [(i, row["code"], row["message"]) for i, row in enumerate(rows)])
actual = connection.execute("select json_group_array(json_object('code', code, 'message', message)) from (select code, message from diagnostics order by ordinal)").fetchone()[0]
assert json.loads(actual) == rows
assert [row["code"] for row in rows] == ["schema.mismatch", "meta.empty_title", "entity.duplicate_id"]
print("ordered Unicode diagnostic vector matches SQLite JSON1")
