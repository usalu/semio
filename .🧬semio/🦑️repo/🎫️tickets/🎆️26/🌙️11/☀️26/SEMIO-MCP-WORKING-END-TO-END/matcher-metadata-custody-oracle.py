import json
import sqlite3
from pathlib import Path

rows = json.loads(Path(__file__).with_name("matcher-metadata-custody.json").read_text())
db = sqlite3.connect(":memory:")
query = db.execute
for row in rows:
    actual = query("select case when not ? then 'cancel-unstarted' when not ? then 'settle-original' when ? then 'retire-completion' else 'terminal' end", (row["performed"], row["accepted"], row["completion"])).fetchone()[0]
    assert actual == row["recovery"], row["cut"]
print(f"SQLite checked {len(rows)} metadata custody cuts")
