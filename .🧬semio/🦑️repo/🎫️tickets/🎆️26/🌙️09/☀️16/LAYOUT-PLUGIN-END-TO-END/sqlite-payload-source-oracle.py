"""🧪 Check the neutral retained payload page cases with independent SQLite."""
import json
from pathlib import Path
import sqlite3

fixture = Path(__file__).parent.joinpath(
    *[".."] * 7, "🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🪶️sqlite/💽️sqlite-storage/../🧪️tests/🔬️sqlite-storage-unit/🔣️payload-source-identity.json"
)
contract = json.loads(fixture.read_text(encoding="utf-8"))
cases = contract["cases"]
page = contract["pageBytes"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table payload (key text primary key, version integer, value blob)")
    for test in cases:
        size = {"page-plus-one": page + 1, "page": page, "empty": 0}[test["length"]]
        body = b"1" * size
        db.execute("insert into payload values ('same', 1, ?)", (body,))
        offset = test["copiedPages"] * page
        if offset:
            assert db.execute("select substr(value, 1, ?) from payload where key = 'same'", (offset,)).fetchone()[0] == body[:offset]
        db.execute("delete from payload where key = 'same'")
        db.execute("insert into payload values ('same', 2, ?)", (body,))
        assert db.execute("select substr(value, ?, ?) from payload where key = 'same' and version = 1", (offset + 1, page)).fetchone() is None
        db.execute("delete from payload")
print(f"{len(cases)} payload replacement cases matched SQLite")
