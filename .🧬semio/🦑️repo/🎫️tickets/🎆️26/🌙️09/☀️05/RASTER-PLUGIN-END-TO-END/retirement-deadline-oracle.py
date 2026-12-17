import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/🧊️wgpu/🎟️native-caller/retirement-deadline.json").read_text())
db = sqlite3.connect(":memory:")
for name, fuel, expired in [("expired", 1, 1), ("noFuel", 0, 0)]:
    business, retirement = db.execute("select ? = 0 or ?, ? = 0", (fuel, expired, fuel)).fetchone()
    assert {"businessYields": bool(business), "retirementYields": bool(retirement)} == fixture[name]
print("SQLite deadline witness agrees with the neutral fixture")
