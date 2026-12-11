import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    fixture = json.load(source)
with sqlite3.connect(":memory:") as db:
    db.executescript("""
      CREATE TABLE settlement(kind TEXT PRIMARY KEY);
      INSERT INTO settlement VALUES ('closed'), ('disconnect');
      CREATE TABLE event(sequence INTEGER PRIMARY KEY, kind TEXT);
      CREATE VIEW receipt AS
        SELECT 'failed' AS status FROM event
        WHERE EXISTS (SELECT 1 FROM event WHERE kind IN (SELECT kind FROM settlement))
        AND kind = 'local-failure';
    """)
    for case in fixture["retirementCases"]:
        db.execute("DELETE FROM event")
        for event, stage in [("local-failure", "beforeSettlement"), (case["settlement"], "afterSettlement")]:
            db.execute("INSERT INTO event(kind) VALUES (?)", (event,))
            statuses = [row[0] for row in db.execute("SELECT status FROM receipt")]
            assert statuses == fixture["directRetirement"][stage]
        print(case["kind"], statuses)
