import json
import sqlite3
from pathlib import Path

rows = json.loads(Path(__file__).with_name("bim-runtime-binding.vectors.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    actual = db.execute("select ? = ? and ? = 1", (row["planned"], row["captured"], row["ready"])).fetchone()[0] == 1
    assert actual == row["accepted"], row["name"]
print(f"SQLite oracle: {len(rows)} vectors passed")
