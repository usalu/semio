import json
import sqlite3
from pathlib import Path

law = json.loads(Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/📥️mutation/receiving-quote.json").read_text())
db = sqlite3.connect(":memory:")
row = db.execute("select ? > ?, ? = ?, ? = ?, ? = ?", (law["demand"]["capacity"], law["automaticHalfCapacity"], law["demand"]["copy"], law["expected"]["copy"], law["demand"]["depth"], law["expected"]["depth"], law["demand"]["work"], law["expected"]["work"])).fetchone()
assert all(row) and law["demand"]["capacity"] == law["expected"]["capacity"]
print("SQLite confirms the whole-turn demand exceeds the automatic half-share and matches the exact fixture")
