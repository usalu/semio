"""🔌 Independently evaluates signed socket batch fixture rows in SQLite."""
import json
from pathlib import Path
import sqlite3

rows = json.loads(Path(__file__).with_name("signed-drawing-socket-cases.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    result = db.execute("SELECT ? = ? AND ? = ? AND ? = ? AND ? = ? AND ? AND ?", (row["sent"], row["received"], row["batch"], row["ack"], row["document"], "doc", row["frontier"], "doc", row["persisted"], row["applied"])).fetchone()[0]
    assert bool(result) == row["expected"], row["name"]
print("SQLite signed socket cases passed")
