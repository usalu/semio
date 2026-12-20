"""🧮 Check footprint attribution vectors with the independent SQLite evaluator."""
import json
import sqlite3
from pathlib import Path


cases = json.loads(Path(__file__).with_name("footprint-sample.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    for case in cases:
        actual = db.execute(
            "SELECT CASE WHEN ? = 'attempt' AND NOT ? THEN ? ELSE NULL END",
            (case["state"], case["overlap"], case["attempt"]),
        ).fetchone()[0]
        assert actual == case["attributable"], case["id"]
print(f"{len(cases)} footprint cases passed with SQLite")
