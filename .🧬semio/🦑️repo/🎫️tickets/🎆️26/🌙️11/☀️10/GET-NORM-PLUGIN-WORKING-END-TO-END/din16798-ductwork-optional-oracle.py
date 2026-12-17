"""🧪 Compare ductwork reporting decisions with independent SQLite."""
import csv
import sqlite3
import sys

db = sqlite3.connect(":memory:")
with open(sys.argv[1], encoding="utf-8", newline="") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
for row in rows:
    actual = db.execute("""SELECT CASE WHEN :method = 'method2' THEN CASE WHEN :state='' AND :scope='' AND :condition='' AND :integrity='' AND :cleanliness='' AND :reference='' THEN 'absent' ELSE 'info' END WHEN :method = 'method1' AND trim(:scope) <> '' AND trim(:reference) <> '' AND (:state='absent' OR (:state='present' AND trim(:condition) <> '' AND trim(:integrity) <> '' AND trim(:cleanliness) <> '')) THEN 'info' ELSE 'unverified' END""", row).fetchone()[0]
    if actual != row['expected']:
        raise AssertionError((row,actual))
print(f"{len(rows)} ductwork reporting decisions agree with SQLite")
