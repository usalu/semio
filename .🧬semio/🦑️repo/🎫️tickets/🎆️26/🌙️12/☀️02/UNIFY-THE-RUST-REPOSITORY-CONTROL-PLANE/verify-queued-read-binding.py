"""🔒 Cross-check native shared read binding cases against independent SQLite writers."""
import json
from pathlib import Path
import sqlite3
import sys
import tempfile

ticket = Path(__file__).resolve().parent
fixtures = Path(sys.argv[1])
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as scratch:
    root = Path(scratch)
    for row in json.loads(fixtures.read_text()):
        home = root / row["case"]
        home.mkdir()
        (home / "other").mkdir()
        for directory in [home, home / "other"]:
            for name in ["graph", "other"]:
                with sqlite3.connect(directory / (name + ".db")) as db:
                    db.execute("create table lease(resource text primary key)")
                    db.execute("insert into lease values (?)", (name,))
                db.close()
        reader = sqlite3.connect(home / "graph.db")
        reader.execute("begin")
        assert reader.execute("select resource from lease").fetchone() == ("graph",)
        contender = sqlite3.connect(home / row["directory"] / (row["resource"] + ".db"), timeout=0)
        try:
            contender.execute("begin exclusive")
            covered = False
        except sqlite3.OperationalError as error:
            assert error.sqlite_errorcode == sqlite3.SQLITE_BUSY
            covered = True
        finally:
            contender.close()
            reader.close()
        assert covered == row["covered"], row["case"]
        print(row["case"], covered)
