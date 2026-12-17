import csv
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as source, sqlite3.connect(":memory:") as db:
    rows = list(csv.DictReader(source, delimiter="\t"))
    for row in rows:
        actual = db.execute("""SELECT CASE WHEN ? <> 'fixed_hvac_seasonal_operating' THEN 'unverified' WHEN ? >= 20 THEN 'pass' ELSE 'fail' END,
            CASE WHEN ? <> 'fixed_hvac_seasonal_operating' THEN 'unverified' WHEN ? <= 26 THEN 'pass' ELSE 'fail' END""",
            (row['model'], float(row['winter_c']), row['model'], float(row['summer_c']))).fetchone()
        assert actual == (row['winter_status'], row['summer_status']), row
    print(f"SQLite seasonal operation oracle: {len(rows)} vectors passed")
