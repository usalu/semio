from pathlib import Path
import csv
import sqlite3

fixture = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🌀️vent-and-envelope-evaluation/duct-leakage.tsv")
rows = list(csv.DictReader(fixture.open(), delimiter="\t"))
db = sqlite3.connect(":memory:")
db.execute("create table limits(class text, coefficient real)")
db.executemany("insert into limits values(?,?)", [("A",.027),("B",.009),("C",.003),("D",.001),("ATC 6",.0675),("ATC 5",.027),("ATC 1",.00033)])
for row in rows:
    result = db.execute("select case when c is null or ? <= 0 or ? < 0 then 'unverified' when ? <= c * power(?, 0.65) * 0.001 then 'pass' else 'fail' end from (select (select coefficient from limits where class=?) c)", (float(row["pressure"]),float(row["measured"]),float(row["measured"]),float(row["pressure"]),row["class"])).fetchone()[0]
    assert result == row["expected"], (row,result)
print(f"SQLite checked {len(rows)} duct leakage scenarios")
