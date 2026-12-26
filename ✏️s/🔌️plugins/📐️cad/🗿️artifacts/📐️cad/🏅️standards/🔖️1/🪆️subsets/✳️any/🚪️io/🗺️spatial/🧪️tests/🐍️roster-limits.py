"""🧮️ Independent SQLite cardinality oracle for the spatial archive roster law."""
import json
import sqlite3
from pathlib import Path

law = json.loads((Path(__file__).parent / "🧫️fixtures" / "🔢️roster-limits.json").read_text(encoding="utf-8"))
connection = sqlite3.connect(":memory:")
connection.execute("CREATE TABLE members (kind TEXT NOT NULL)")
for case in law["cases"]:
    connection.execute("DELETE FROM members")
    connection.executemany("INSERT INTO members VALUES (?)", [("model",)] * case["models"] + [("brep",)] * case["breps"])
    count = connection.execute("SELECT COUNT(*) FROM members").fetchone()[0]
    assert (count <= law["limit"]) == case["accepted"], case
print(f"SQLite verified {len(law['cases'])} archive roster vectors")
