import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)["readHandoffs"]

with sqlite3.connect(":memory:") as db:
    db.executescript("""
      CREATE TABLE transition (event TEXT PRIMARY KEY, opens INTEGER, receipt TEXT, code TEXT);
      INSERT INTO transition VALUES
        ('terminal', 2, 'opened', NULL),
        ('cancel', 1, 'closed', NULL),
        ('disconnect', 1, 'failed', 'Unavailable'),
        ('frontier', 1, 'failed', 'StaleFrontier');
    """)
    for case in cases:
        row = db.execute("SELECT opens, receipt, code FROM transition WHERE event = ?", (case["event"],)).fetchone()
        assert row == (case["wireOpens"], case["receipt"], case.get("code")), case
        print(case["active"], case["event"], *row)
