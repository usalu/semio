"""📐 Verify the portable incremental-page fixture against independent SQLite operations."""
import hashlib
import json
from pathlib import Path
import sqlite3

fixture = Path("🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🧪️tests/🧫️fixtures/🧩️incremental-page/🔣️.json")
case = json.loads(fixture.read_text())
size, count = case["pageBytes"], case["sourceLength"]
parameters = {"size": size, "count": count, "modulus": case["modulus"], "offset": case["offset"]}
with sqlite3.connect(":memory:") as database:
    rows = database.execute("""
        with recursive positions(index_value) as (
            select 0 union all select index_value + 1 from positions where index_value < :size - 1
        )
        select case when index_value < :count then index_value % :modulus + :offset else 0 end
        from positions order by index_value
    """, parameters)
    page = bytes(row[0] for row in rows)
    cuts = [
        database.execute("select min(?, ? * min(255, ? - 6))", (size, cut, case["work"])).fetchone()[0]
        for cut in case["cancelAfter"]
    ]
    assert database.execute("select (? - 1) < ? and ? >= ?", (size, size, size, size)).fetchone()[0]

assert len(page) == size and page[:count] == bytes(index % 251 + 1 for index in range(count))
assert not any(page[count:])
assert cuts == [0, 250, 1250]
print(json.dumps({"bytes": len(page), "sha256": hashlib.sha256(page).hexdigest(), "cancelAtInitialized": cuts}))
