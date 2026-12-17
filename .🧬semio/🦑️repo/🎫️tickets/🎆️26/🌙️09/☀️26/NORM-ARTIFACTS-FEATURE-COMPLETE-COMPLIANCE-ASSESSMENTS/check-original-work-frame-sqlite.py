"""🧮 Check boxed work admission vectors using SQLite integer arithmetic."""
import csv
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🏭️producer/🧪️tests/🔣️.tsv"
db = sqlite3.connect(":memory:")
for row in csv.DictReader(fixture.open(), delimiter="\t"):
    values = tuple(int(row[key]) for key in ("base", "extra", "frame", "grant"))
    admitted = db.execute("select ? + ? + ? <= ?", values).fetchone()[0]
    assert admitted == int(row["admit"])
    print(*values, bool(admitted))
