import json
import sqlite3
import tempfile
from pathlib import Path

root = Path(__file__).parent
cases = json.loads((root / "wfc-multipart-transition-cases.json").read_text())
generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)
for case in cases:
    with tempfile.TemporaryDirectory(dir=generated) as directory:
        db = str(Path(directory) / "visibility.sqlite")
        writer = sqlite3.connect(db, isolation_level=None)
        writer.execute("PRAGMA journal_mode=WAL")
        writer.executescript("CREATE TABLE visible (value TEXT NOT NULL); INSERT INTO visible VALUES ('old'); CREATE TABLE staged (part INTEGER PRIMARY KEY, value TEXT NOT NULL);")
        observer = sqlite3.connect(db, isolation_level=None)
        visible = lambda: observer.execute("SELECT value FROM visible").fetchone()[0]
        writer.execute("BEGIN IMMEDIATE")
        if case["cancelAt"] != "before-staging":
            for i, value in enumerate(("a", "b", "c")):
                writer.execute("INSERT INTO staged VALUES (?, ?)", (i, value))
                assert visible() == "old", case
                if case["cancelAt"] == "between-staged-parts" and i == 0:
                    break
        if case["cancelAt"] == "never":
            value = "".join(row[0] for row in writer.execute("SELECT value FROM staged ORDER BY part"))
            assert value == "abc", case
            writer.execute("UPDATE visible SET value = ?", (value,))
            assert visible() == "old", case
            writer.execute("DELETE FROM staged")
            writer.execute("COMMIT")
        else:
            writer.execute("ROLLBACK")
        assert visible() == ("abc" if case["result"] == "committed" else "old"), case
        assert observer.execute("SELECT count(*) FROM staged").fetchone()[0] == 0, case
        observer.close()
        writer.close()
print(f"SQLite WAL: {len(cases)} proposed visibility and cancellation cases pass")
