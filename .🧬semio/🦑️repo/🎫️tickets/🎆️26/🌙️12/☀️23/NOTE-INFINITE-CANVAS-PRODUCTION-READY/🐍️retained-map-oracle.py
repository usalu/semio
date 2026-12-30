"""🧪️ Independently checks the retained-map receiving vectors with SQLite binary ordering."""
import json
import sqlite3
from pathlib import Path

path = Path("🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/🧊️field-receiving/🔣️.json")
law = json.loads(path.read_text(encoding="utf-8"))
connection = sqlite3.connect(":memory:")
connection.execute("create table entries (key text primary key, value text not null)")
for case in law["cases"]:
    if case["kind"] != "retained-map":
        continue
    connection.execute("delete from entries")
    connection.executemany("insert into entries values (?, ?)", case["source"])
    observed = [list(row) for row in connection.execute("select key, value from entries order by key collate binary")]
    assert observed == case["expected"], case["id"]
    print(case["id"], len(observed))
connection.close()
