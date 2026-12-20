import json
from pathlib import Path
import sqlite3

cases = json.loads(Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/generations.json").read_text())
db = sqlite3.connect(":memory:")
for row in cases:
    result, = db.execute("""
        SELECT CASE :version
        WHEN 1 THEN :subject IN ('empty','plain') AND :grant IN ('empty','plain') AND :memory = 'absent'
        WHEN 2 THEN :subject IN ('empty','v2') AND :grant IN ('empty','v2')
        ELSE 0 END
    """, row).fetchone()
    assert bool(result) == row["valid"], row["name"]
print(f"{len(cases)} independent generation decisions")
