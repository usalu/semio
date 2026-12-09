"""🧮 Check the shared formatting vectors with SQLite replacement."""
import json
import sqlite3
from pathlib import Path

rows = json.loads(Path(__file__).with_name("format.json").read_text())["cases"]
db = sqlite3.connect(":memory:")
for row in rows:
    text = row["template"] if isinstance(row["template"], str) else ""
    for key, value in row["values"].items():
        value = value if isinstance(value, str) else json.dumps(value, separators=(",", ":"))
        text = db.execute("select replace(?, ?, ?)", (text, "{" + key + "}", value)).fetchone()[0]
    assert text == row["expected"], (row, text)
print(len(rows))
