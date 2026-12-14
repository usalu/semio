import json
import sqlite3
from pathlib import Path


rows = json.loads(Path(__file__).with_suffix(".json").read_text())
connection = sqlite3.connect(":memory:")
for row in rows:
    path = row["path"].encode()
    prefix = row["prefix"].encode()
    matches = connection.execute(
        "select substr(:path, 1, length(:prefix)) = :prefix", dict(path=path, prefix=prefix)
    ).fetchone()[0]
    assert bool(matches) == row["matches"], row
print(f"SQLite matched {len(rows)} exact replica byte prefixes")
