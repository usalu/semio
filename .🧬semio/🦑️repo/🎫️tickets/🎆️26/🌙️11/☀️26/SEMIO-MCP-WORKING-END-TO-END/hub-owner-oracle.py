import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("hub-owner-cases.json").read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
for case in cases:
    actual = db.execute(
        "SELECT ? = ? AND ? = ? AND ? = ? AND ? = ?",
        (case["document"], case["liveDocument"], case["instance"], case["liveInstance"], case["plugin"], case["livePlugin"], case["app"], case["liveApp"]),
    ).fetchone()[0]
    assert bool(actual) == case["accepted"], case
print(f"SQLite oracle: {len(cases)} cases passed")

guest_cases = json.loads(Path(__file__).with_name("hub-guest-identity-cases.json").read_text(encoding="utf-8"))
for case in guest_cases:
    actual = db.execute("SELECT ? = ? AND ? IS NOT NULL AND ? = ?", (case["instance"], case["guestInstance"], case["guestDocument"], case["document"], case["guestDocument"])).fetchone()[0]
    assert bool(actual) == case["accepted"], case
print(f"SQLite guest identity oracle: {len(guest_cases)} cases passed")
