import csv
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as source, sqlite3.connect(":memory:") as db:
    rows = list(csv.DictReader(source, delimiter="\t"))
    for row in rows:
        area = None if row['unit_area'] == 'missing' else float(row['unit_area'])
        result = db.execute("""SELECT CASE WHEN ? IN ('residential_living', 'residential_bedroom') AND ? > 250
            AND ? IN ('II','ii','2') AND ? = 'method_1_perceived_air_quality' AND ? IN ('low','non_low') AND ? > 0
            THEN (7 * ? + CASE ? WHEN 'low' THEN 0.7 ELSE 1.4 END * ?) * 3.6 END""",
            (row['usage'], area, row['category'], row['method'], row['pollution'], float(row['room_area']), int(row['occupants']), row['pollution'], float(row['room_area']))).fetchone()[0]
        assert (result is None and row['minimum_m3_h'] == 'unverified') or (result is not None and abs(result - float(row['minimum_m3_h'])) < 1e-9), row
    print(f"SQLite German dwelling airflow oracle: {len(rows)} vectors passed")
