import json
import pathlib
import sqlite3

cases = json.loads(pathlib.Path(__file__).with_name("host-short.json").read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
for case in cases:
    first = case["error"].split("\n", 1)[0]
    result = db.execute("SELECT ? >= 0 AND ? < ? AND substr(?, -length(?)) = ?", (case["free"], case["free"], case["image"], first, " exited with status 22 signal null", " exited with status 22 signal null")).fetchone()[0]
    assert bool(result) == case["short"], case
print("SQLite oracle: seven cases passed")
