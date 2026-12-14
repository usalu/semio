import json
import sqlite3
import unicodedata
from pathlib import Path


rows = json.loads(Path(__file__).with_suffix(".json").read_text())
connection = sqlite3.connect(":memory:")
connection.create_function("nfc", 1, lambda spelling: unicodedata.normalize("NFC", spelling))
for row in rows:
    other = row["other"]
    actual = connection.execute(
        "select (nfc(:path) = :path, :clock) > (nfc(:other) = :other, :other_clock)",
        dict(path=row["path"], clock=row["hlc"], other=other["path"], other_clock=other["hlc"]),
    ).fetchone()[0]
    assert bool(actual) == row["wins"], row
print(f"SQLite matched {len(rows)} replica spelling ranks")
