import json
import pathlib
import sqlite3

rows = json.loads(pathlib.Path(__file__).with_name("uploader-parking.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    actual = db.execute("select ? and ? = 0 and ? = 'complete' and ? = 'same' and ? = 'complete'", (row["writer"], row["streams"], row["pins"], row["mapping"], row["queue"])).fetchone()[0]
    assert bool(actual) == row["park"], row["name"]
print(f"{len(rows)} parking contract vectors passed")
