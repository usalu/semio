from pathlib import Path
import sqlite3

p = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/selected-work-fixture.txt")
rows = [line.split() for line in p.read_text().splitlines()]
db = sqlite3.connect(":memory:")
for row in rows:
    items, fuel, grant_items, grant_fuel, ceiling_items, ceiling_fuel = map(int, row[:6])
    actual = db.execute("select case when ? > ? or ? > ? then 'impossible' when ? > ? or ? > ? then 'wait' else 'ready' end", (items, ceiling_items, fuel, ceiling_fuel, items, grant_items, fuel, grant_fuel)).fetchone()[0]
    assert actual == row[6], (row, actual)
print(f"{len(rows)} selected-work vectors match SQLite")
