import json
import sqlite3
from pathlib import Path

rows = json.loads(Path(__file__).with_name("bim-native-priority-vectors.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    result = db.execute("select ? and ? and ?", (row["lineage"], row["request"], row["time"])).fetchone()[0] == 1
    assert result == row["accepted"], row["name"]
print(f"SQLite oracle: {len(rows)} vectors passed")
