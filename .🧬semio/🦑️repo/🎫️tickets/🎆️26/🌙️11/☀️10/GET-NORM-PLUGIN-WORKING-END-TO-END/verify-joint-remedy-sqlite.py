"""🧾 Check the neutral joint remedy fixture with SQLite JSON transactions."""

import json
import sqlite3
import sys
from pathlib import Path


fixture = json.loads(Path(sys.argv[1]).read_text())
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE snapshot (document TEXT NOT NULL)")


def current():
    """📄 Read the one committed document."""
    return json.loads(db.execute("SELECT document FROM snapshot").fetchone()[0])


def initialize():
    """🪴 Restore the common input before each transaction."""
    with db:
        db.execute("DELETE FROM snapshot")
        db.execute("INSERT INTO snapshot VALUES (?)", (json.dumps(fixture["document"]),))


def apply(writes):
    """🧩 Apply the checked JSON paths in one transaction."""
    seen = set()
    with db:
        for write in writes:
            path = "$." + ".".join(write["pointer"].split("/")[1:])
            if path in seen:
                raise ValueError(path)
            seen.add(path)
            result = db.execute(
                """UPDATE snapshot SET document = json_replace(document, ?, json(?))
                   WHERE json_type(document, ?) IS NOT NULL""",
                (path, json.dumps(write["value"]), path),
            )
            if result.rowcount != 1:
                raise ValueError(path)


initialize()
apply(fixture["writes"])
assert current() == fixture["expected"]
for invalid in ({"pointer": "/configuration/missing", "value": 7}, fixture["writes"][0]):
    initialize()
    try:
        apply([*fixture["writes"], invalid])
    except ValueError:
        assert current() == fixture["document"]
    else:
        raise AssertionError(invalid)
print("SQLite matched the joint edit and rolled back missing and duplicate paths.")
