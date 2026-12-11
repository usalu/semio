"""🧪 Exercise the neutral source range and exact-generation release contract with SQLite."""
import json
from pathlib import Path
import sqlite3

root = Path(__file__).parent.joinpath(*[".."] * 7)
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🧱️io-core/🧪️tests/🔬️unit/🔣️payload-source.json"
contract = json.loads(fixture.read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    for label, total, offset, length, expected in contract["ranges"]:
        allowed = db.execute("select ? between 0 and ? and ? <= ? and ? + ? <= ?",
                             (length, contract["maximumPageBytes"], offset, total, offset, length, total)).fetchone()[0]
        assert bool(allowed) == expected, label
    db.execute("create table sources (slot integer primary key, generation integer not null, released integer not null)")
    old, stale, new = contract["generationCases"]
    db.execute("insert into sources values (0, ?, 0)", (old,))
    assert db.execute("update sources set released = 1 where slot = 0 and generation = ?", (old,)).rowcount == 1
    db.execute("update sources set generation = ?, released = 0 where slot = 0", (new,))
    for displaced in (old, stale):
        assert db.execute("update sources set released = 1 where slot = 0 and generation = ?", (displaced,)).rowcount == 0
    assert db.execute("update sources set released = 1 where slot = 0 and generation = ?", (new,)).rowcount == 1
print(f"{len(contract['ranges'])} payload range cases and exact generation release matched SQLite")
