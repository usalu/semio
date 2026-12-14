from pathlib import Path
import json
import sqlite3

root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🧫️fixtures/holder-observation.json"
rows = json.loads(fixture.read_text())["cases"]
db = sqlite3.connect(":memory:")
for row in rows:
    observed, absent, recorded, age = row["observed"], row["absent"], row["recorded"], row["age"]
    actual = db.execute("select case when ? is null then not ? else abs(?-?)<=3000 end, (? > 1000) and not (case when ? is null then not ? else abs(?-?)<=3000 end)", (observed, absent, observed, recorded, age, observed, absent, observed, recorded)).fetchone()
    assert tuple(map(bool, actual)) == (row["alive"], row["stale"]), row["name"]
print(f"SQLite oracle: {len(rows)} cases passed")
