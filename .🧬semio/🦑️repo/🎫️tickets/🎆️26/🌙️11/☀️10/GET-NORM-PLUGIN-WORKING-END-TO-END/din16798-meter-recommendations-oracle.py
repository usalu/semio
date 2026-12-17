"""🧪 Compare conditional meter recommendations with independent SQLite."""
import csv
import sqlite3
import sys

db = sqlite3.connect(":memory:")
with open(sys.argv[1], encoding="utf-8", newline="") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
for row in rows:
    actual = db.execute("""SELECT CASE WHEN :method != 'method2' THEN 'absent' WHEN :presence != 'present' OR trim(:reference) = '' THEN 'unverified' WHEN :records = 'unavailable' AND :consistency IN ('','unknown','notAssessed') AND trim(:recording) != '' THEN 'info' WHEN :records = 'regular' AND (:consistency = 'consistent' OR (:consistency = 'inconsistent' AND trim(:reduction) != '')) THEN 'info' ELSE 'unverified' END""", row).fetchone()[0]
    if actual != row['expected']:
        raise AssertionError((row,actual))
print(f"{len(rows)} meter recommendation decisions agree with SQLite")
