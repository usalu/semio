import csv
import sqlite3
import sys

connection = sqlite3.connect(":memory:")
rows = list(csv.DictReader(open(sys.argv[1], encoding="utf-8"), delimiter="\t"))
for row in rows:
    area = float(row["area_m2"])
    rate = float(row["rate_l_s_m2"])
    flow = float(row["total_m3_h"])
    threshold, meets = connection.execute(
        "SELECT ? * ? * 3.6, ? >= (? * ? * 3.6) - 1e-10",
        (area, rate, flow, area, rate),
    ).fetchone()
    expected = "unverified" if row["annex"] != "en" or area <= 0 or not 0.1 <= rate <= 0.15 else "pass" if meets else "fail"
    assert expected == row["status"], (row, threshold, expected)
    print(row["annex"], area, rate, flow, threshold, expected)
print(f"SQLite oracle: {len(rows)} vectors passed")
