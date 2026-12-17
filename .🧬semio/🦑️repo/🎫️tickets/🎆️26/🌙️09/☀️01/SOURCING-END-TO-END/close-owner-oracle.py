from pathlib import Path
import csv
import sqlite3

fixture = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏁️close-maintenance/🔒️close-ladder/close-owner.csv")
rows = list(csv.DictReader(fixture.open()))
connection = sqlite3.connect(":memory:")
connection.execute("create table dependency(rung text primary key)")
connection.executemany("insert into dependency values (?)", [(r,) for r in ("OwnedStores", "RetainedFields", "ToolLeaseAdmission", "DocumentWindowAdmission", "CancellationSlots", "CancellationIssuer", "FinalBackings", "Uncovered")])
for row in rows:
    actual = connection.execute("select ? and exists(select 1 from dependency where rung = ?)", (int(row["pending"]), row["rung"])).fetchone()[0]
    assert actual == int(row["redirect"]), row
print(f"SQLite oracle: {len(rows)} cases passed")
