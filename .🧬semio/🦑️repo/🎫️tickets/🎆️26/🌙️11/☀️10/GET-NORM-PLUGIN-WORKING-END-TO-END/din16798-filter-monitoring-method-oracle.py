"""🧪 Compare filter-monitoring decisions with independent SQLite."""
import csv
import sqlite3
import sys

db = sqlite3.connect(":memory:")
with open(sys.argv[1], encoding="utf-8", newline="") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
for row in rows:
    actual = db.execute("""SELECT CASE WHEN :system NOT IN ('central_mech','decentral_mech') THEN 'absent' WHEN :method = 'method2' THEN CASE WHEN :gauge='' AND :gauge_findings='' AND :warning='' AND :warning_findings='' AND :reference='' THEN 'absent' ELSE 'info' END WHEN :method != 'method1' THEN 'unverified' WHEN (:gauge='absent' OR (:gauge='present' AND trim(:gauge_findings)<>'')) AND (:warning='absent' OR (:warning='present' AND trim(:warning_findings)<>'')) AND trim(:reference)<>'' THEN 'info' ELSE 'unverified' END""", row).fetchone()[0]
    if actual != row['expected']:
        raise AssertionError((row,actual))
print(f"{len(rows)} filter monitoring method decisions agree with SQLite")
