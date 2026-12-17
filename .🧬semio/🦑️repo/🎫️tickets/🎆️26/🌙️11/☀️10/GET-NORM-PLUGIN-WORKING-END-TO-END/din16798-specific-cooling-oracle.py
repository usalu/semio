"""🧪 Compare specific cooling evidence decisions with SQLite."""
import csv
import sqlite3
import sys

db = sqlite3.connect(":memory:")
with open(sys.argv[1], encoding="utf-8", newline="") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
for row in rows:
    actual = db.execute("""SELECT CASE WHEN :method != 'method2' THEN 'absent' WHEN :load != '' AND :capacity != '' AND CAST(:load AS REAL) >= 0 AND CAST(:capacity AS REAL) >= 0 AND trim(:basis) != '' AND trim(:load_reference) != '' AND trim(:capacity_reference) != '' THEN 'info' ELSE 'unverified' END""", row).fetchone()[0]
    if actual != row['expected']:
        raise AssertionError((row,actual))
print(f"{len(rows)} specific cooling evidence decisions agree with SQLite")
