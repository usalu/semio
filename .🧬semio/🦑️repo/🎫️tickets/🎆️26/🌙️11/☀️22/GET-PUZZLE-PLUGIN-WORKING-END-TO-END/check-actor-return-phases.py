"""📮️ Check the neutral actor return phases against SQLite's independent query."""
import csv
import sqlite3
from pathlib import Path

rows = list(csv.DictReader((Path(__file__).parent / "actor-return-phases.csv").open()))
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE phase(name TEXT, return_pending INT, donor_referenced INT)")
db.executemany("INSERT INTO phase VALUES (:phase, :return_pending, :donor_referenced)", rows)
wrong = db.execute("""SELECT name FROM phase WHERE
    return_pending != (name = 'written') OR
    donor_referenced != (name IN ('borrowed', 'written'))""").fetchall()
assert len(rows) == 4 and not wrong, wrong
print("SQLite actor return phase oracle: 4 rows passed")
