import csv
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as source, sqlite3.connect(":memory:") as db:
    rows = list(csv.DictReader(source, delimiter="\t"))
    for row in rows:
        value = db.execute("""SELECT CASE WHEN ? NOT IN ('residential_living', 'residential_bedroom') THEN NULL
            WHEN ? = 'method_1_perceived_air_quality' THEN (2 * 2.5 + 20 * 0.15) * 3.6
            WHEN ? = 'method_3_predefined_rates' THEN 2 * 7 * 3.6 END""",
            (row['usage'], row['method'], row['method'])).fetchone()[0]
        assert (value is None and row['expected_m3_h'] == 'unverified') or (value is not None and abs(value - float(row['expected_m3_h'])) < 1e-10), row
    print(f"SQLite residential supply oracle: {len(rows)} vectors passed")
