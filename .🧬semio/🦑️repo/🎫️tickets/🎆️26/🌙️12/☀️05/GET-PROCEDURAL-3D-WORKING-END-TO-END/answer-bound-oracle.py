from pathlib import Path
import json
import sqlite3

root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🧪️tests/🔬️unit/🧪️answer-bound.json"
db = sqlite3.connect(":memory:")
for case in json.loads(fixture.read_text())["cases"]:
    accepted = db.execute("select (? + ? + ?) <= ?", (case["prefix"], 8388608, case["tailOffset"], 8388608)).fetchone()[0]
    assert bool(accepted) == case["accepted"], case
print("SQLite verified four answer boundaries")
