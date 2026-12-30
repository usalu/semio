import json
import pathlib
import sqlite3
import sys

vectors = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as connection:
    for label, saved, requested, mutate, desired in vectors:
        actual = connection.execute(
            "SELECT ? IS NOT NULLIF(?, ''), NULLIF(?, '')",
            (saved, requested, requested),
        ).fetchone()
        assert actual == (mutate, desired), (label, actual)
print(f"{len(vectors)} exact description no-op and mutation decisions agree with SQLite")
