"""📐 Verify the roster merge and first claim window with independent SQLite ordering."""
from json import dumps, loads
from pathlib import Path
import sqlite3

fixture = loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as connection:
    def origin_list(query, *args):
        return [row[0] for row in connection.execute(query, (dumps(fixture["origins"]), *args))]

    ordered = "select value from json_each(?) order by value collate binary"
    first_batch = origin_list(ordered + " limit ?", fixture["parallelism"])
    assert origin_list(ordered) == fixture["sorted"]
    assert first_batch == fixture["firstBatch"]
    assert list(reversed(first_batch)) == fixture["reverseCompletion"]
print("SQLite matched the deterministic roster, first claim window and reverse completion")
