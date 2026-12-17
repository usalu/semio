"""🧪 Compare optional AHU observation decisions with SQLite."""
import csv
import sqlite3
import sys

db = sqlite3.connect(":memory:")
with open(sys.argv[1], encoding="utf-8", newline="") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
for row in rows:
    actual = db.execute("""SELECT CASE WHEN :system NOT IN ('central_mech','decentral_mech') THEN 'absent' WHEN :state='' AND :scope='' AND :condition='' AND :casing='' AND :cleanliness='' AND :reference='' THEN 'absent' ELSE 'info' END""", row).fetchone()[0]
    if actual != row['expected']:
        raise AssertionError((row,actual))
print(f"{len(rows)} AHU observation decisions agree with SQLite")
