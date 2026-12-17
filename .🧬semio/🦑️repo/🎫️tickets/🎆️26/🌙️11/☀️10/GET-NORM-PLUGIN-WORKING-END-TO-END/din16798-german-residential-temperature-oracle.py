import csv
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as source, sqlite3.connect(":memory:") as db:
    rows = list(csv.DictReader(source, delimiter="\t"))
    for row in rows:
        area = None if row["unit_area_m2"] == "missing" else float(row["unit_area_m2"])
        applicable = db.execute("""SELECT ? IN ('residential_living', 'residential_bedroom')
            AND ? > 250 AND ? IN ('fixed_hvac', 'fixed_hvac_seasonal_operating') AND ? = 1.2 AND ? IN ('II','ii','2') AND ? >= 0 AND ? < 0.1 AND ? = 0.5""",
            (row['usage'], area, row['model'], float(row['met']), row['category'], float(row['air_speed_m_s']), float(row['air_speed_m_s']), float(row['summer_clo']))).fetchone()[0]
        actual = ('20', '26') if applicable else ('unverified', 'unverified')
        assert actual == (row['winter_c'], row['summer_c']), row
    print(f"SQLite German dwelling oracle: {len(rows)} vectors passed")
