import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/📄️pages/🔒️transaction/🌐️browser/🧪️tests/🔣️.json").read_text())
temporary = fixture["discard"]["holder"]
db = sqlite3.connect(":memory:")
db.executescript("CREATE TABLE pins (holder TEXT, hash TEXT, PRIMARY KEY(holder, hash));")
db.executemany("INSERT INTO pins VALUES (?, ?)", [(temporary, str(i)) for i in range(3)] + [("foreign", str(i)) for i in range(2)])
db.commit()

def discard(fail=False):
    try:
        db.execute("BEGIN")
        rows = db.execute("SELECT hash FROM pins WHERE holder = ? ORDER BY hash LIMIT ?", (temporary, fixture["discard"]["limit"])).fetchall()
        for (page,) in rows:
            db.execute("DELETE FROM pins WHERE holder = ? AND hash = ?", (temporary, page))
        if fail:
            raise RuntimeError("injected abort")
        db.commit()
        return len(rows)
    except RuntimeError:
        db.rollback()
        return None

assert discard(True) is None
assert db.execute("SELECT count(*) FROM pins WHERE holder = ?", (temporary,)).fetchone()[0] == 3
assert [discard() for _ in fixture["discard"]["expectedReleased"]] == fixture["discard"]["expectedReleased"]
assert db.execute("SELECT hash FROM pins WHERE holder = ? ORDER BY hash", ("foreign",)).fetchall() == [("0",), ("1",)]
print("SQLite: rollback, bounded replay, and foreign-holder custody pass")
