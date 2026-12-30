"""🛑 Verify the neutral cancellation cases with SQLite's progress handler."""
import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / "✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-cancellation.json"
cases = json.loads(fixture.read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE edits(position INTEGER PRIMARY KEY)")
    batch = [(number,) for number in range(cases["positions"])]
    for cut in cases["semanticCuts"]:
        visits = 0

        def checkpoint():
            global visits
            visits += 1
            return visits >= cut

        db.execute("BEGIN")
        db.set_progress_handler(checkpoint, 1)
        try:
            db.executemany("INSERT INTO edits VALUES (?)", batch)
        except sqlite3.OperationalError as error:
            assert "interrupted" in str(error)
        else:
            raise AssertionError(f"checkpoint {cut} did not cancel")
        finally:
            db.set_progress_handler(None, 0)
            db.rollback()
        assert db.execute("SELECT COUNT(*) FROM edits").fetchone()[0] == 0
    with db:
        db.executemany("INSERT INTO edits VALUES (?)", batch)
    assert db.execute("SELECT COUNT(*) FROM edits").fetchone()[0] == cases["positions"]
print(f"{len(cases['semanticCuts'])} SQLite cancellation cuts leave the original unchanged")
