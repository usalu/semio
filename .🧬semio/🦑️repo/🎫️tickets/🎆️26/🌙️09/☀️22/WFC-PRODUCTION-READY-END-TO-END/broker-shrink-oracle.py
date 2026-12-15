from pathlib import Path
import json
import sqlite3

root = Path(__file__).parent
cases = json.loads((root / "broker-shrink-cases.json").read_text())["cases"]
db = sqlite3.connect(":memory:")
for case in cases:
    actual = db.execute("SELECT CASE WHEN NOT ? AND NOT ? AND ? > ? THEN 1 ELSE 0 END", (case["running"], case["serial"], case["predicted"], case["allowance"])).fetchone()[0]
    assert bool(actual) == (case["expected"] == "retryable-refusal"), case["id"]
print(f"{len(cases)} independent SQLite cases passed")
