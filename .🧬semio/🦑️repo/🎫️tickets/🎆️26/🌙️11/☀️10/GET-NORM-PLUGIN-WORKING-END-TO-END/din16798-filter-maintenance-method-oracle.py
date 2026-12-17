"""🧪 Compare filter-maintenance neutral decisions with SQLite."""
import csv
import sqlite3
import sys

db = sqlite3.connect(":memory:")
with open(sys.argv[1], encoding="utf-8", newline="") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
for row in rows:
    actual = db.execute("""SELECT CASE WHEN :system NOT IN ('central_mech','decentral_mech') THEN 'absent' WHEN :method = 'method2' THEN CASE WHEN :frequency='' AND :elapsed='' AND :comparison='' AND :reference='' THEN 'absent' ELSE 'info' END WHEN :method != 'method1' THEN 'unverified' WHEN trim(:frequency)<>'' AND trim(:elapsed)<>'' AND trim(:comparison)<>'' AND trim(:reference)<>'' THEN 'info' ELSE 'unverified' END""", row).fetchone()[0]
    if actual != row['expected']:
        raise AssertionError((row, actual))
print(f"{len(rows)} filter maintenance method decisions agree with SQLite")
