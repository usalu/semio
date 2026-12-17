from pathlib import Path
import csv
import sqlite3

fixture = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part27-function-declaration.tsv")
db = sqlite3.connect(":memory:")
db.execute("create table correction(part integer, edition text, effective integer, name text, parameters text, returns text)")
db.execute("insert into correction values (27, ?, 202507, ?, ?, ?)", ("2025-07", "PART27_Schraeganordnung", "Winkel, Betriebsart, Korrektur", "CHARACTER(256)"))
with fixture.open() as stream:
    rows = list(csv.DictReader(stream, delimiter="\t"))
for row in rows:
    actual = db.execute("select name, parameters, returns from correction where part = ? and effective <= ? and (? % 100) between 1 and 12 and edition = ?", (row["sheet"], row["date"], int(row["date"]), {"current": "2025-07", "legacy": "legacy", "": None}[row["profile"]])).fetchone()
    assert bool(actual) == (row["selected"] == "1"), row["case"]
    if actual:
        assert actual == ("PART27_Schraeganordnung", "Winkel, Betriebsart, Korrektur", "CHARACTER(256)")
print(f"SQLite checked {len(rows)} correction-selection cases")
