"""🪙️ Compare release memory choices against the portable fixture."""
import json
from pathlib import Path
import sqlite3

fixture = json.loads(Path(__file__).with_name("release-memory-selection.json").read_text())
with sqlite3.connect(":memory:") as database:
    database.execute("CREATE TABLE supported (grant INTEGER PRIMARY KEY)")
    database.executemany("INSERT INTO supported VALUES (?)", ((value,) for value in fixture["choicesMiB"]))
    for case in fixture["cases"]:
        actual, = database.execute("SELECT max(grant) FROM supported WHERE grant <= ?", (case["reachableMiB"],)).fetchone()
        assert actual == case["carriedMiB"], case
print(len(fixture["cases"]), "SQLite release memory selection cases passed")
