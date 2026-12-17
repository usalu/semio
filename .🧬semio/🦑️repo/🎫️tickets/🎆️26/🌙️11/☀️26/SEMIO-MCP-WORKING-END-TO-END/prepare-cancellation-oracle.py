import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    cases = json.load(source)

database = sqlite3.connect(":memory:")
database.executescript("""
CREATE TABLE boundary (stage TEXT PRIMARY KEY, ordinal INTEGER NOT NULL);
INSERT INTO boundary VALUES ('before', 0), ('history', 1), ('preview', 2);
CREATE TABLE command (name TEXT PRIMARY KEY, ordinal INTEGER NOT NULL);
INSERT INTO command VALUES ('ReadHistory', 1), ('PureCommand', 2);
""")
for case in cases:
    actual = database.execute("SELECT count(command.name) FROM boundary LEFT JOIN command ON command.ordinal <= boundary.ordinal WHERE boundary.stage = ? GROUP BY boundary.stage", (case["stage"],)).fetchone()
    assert actual is not None and actual[0] == case["commands"], case
assert len(cases) == database.execute("SELECT count(*) FROM boundary").fetchone()[0]
print("SQLite oracle: 3 cancellation boundaries passed")
