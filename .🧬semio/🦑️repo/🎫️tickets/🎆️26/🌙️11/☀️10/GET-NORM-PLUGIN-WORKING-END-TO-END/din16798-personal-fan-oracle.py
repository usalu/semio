import csv
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as source, sqlite3.connect(":memory:") as db:
    rows = list(csv.DictReader(source, delimiter="\t"))
    for row in rows:
        result = db.execute("""SELECT CASE WHEN ? = 'De' AND ? = 'office' AND ? IN ('II','ii','2')
            AND ? = 'fixed_hvac_personal_fan' AND ? > 26 AND abs(? - 1.2) <= 1e-9 AND ? BETWEEN 0.3 AND 1.0
            THEN CASE WHEN abs(? - 0.6) <= 1e-9 THEN 1.2 WHEN abs(? - 0.9) <= 1e-9 THEN 1.8 WHEN abs(? - 1.2) <= 1e-9 THEN 2.2 END END""",
            (row['annex'], row['usage'], row['category'], row['model'], float(row['summer_c']), float(row['met']), float(row['clo']), *([float(row['speed_m_s'])] * 3))).fetchone()[0]
        assert (result is None and row['correction_k'] == 'unverified') or (result is not None and abs(result - float(row['correction_k'])) < 1e-9), row
    print(f"SQLite personal fan oracle: {len(rows)} vectors passed")
