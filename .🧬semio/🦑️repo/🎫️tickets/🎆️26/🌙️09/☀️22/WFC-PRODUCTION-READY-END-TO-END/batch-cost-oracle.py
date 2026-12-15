from pathlib import Path
import csv
import sqlite3

root = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle")
rows = list(csv.DictReader((root / "🧪️tests/batch-cost.csv").open()))
limit = 2**32 - 1

def value(text):
    return limit if text == "max" else limit - 1 if text == "max-1" else int(text)

db = sqlite3.connect(":memory:")
for row in rows:
    initial, increment, expected = map(value, (row["initial"], row["increment"], row["expected"]))
    assert db.execute("select min(? + ?, ?)", (initial, increment, limit)).fetchone()[0] == expected
print(f"SQLite 32-bit boundary oracle: {len(rows)} cases passed")
