"""🔬 Independently check source work and original snapshot bytes using SQLite and hashlib."""

import hashlib
import json
from pathlib import Path
import sqlite3
import sys

vectors = json.loads(Path(sys.argv[1]).read_bytes())
database = sqlite3.connect(":memory:")
database.execute("CREATE TABLE observations (at INTEGER, completed INTEGER)")
work_at = 0
greatest = 0
stalled = []
for case in vectors["clock"]:
    for data in case["records"]:
        value = json.loads(data)
        if set(value) == {"version", "completed"} and value["version"] == 1 and type(value["completed"]) is int:
            database.execute("INSERT INTO observations VALUES (?, ?)", (case["ms"], value["completed"]))
    value = database.execute("SELECT MAX(completed) FROM observations").fetchone()[0]
    if value > greatest:
        greatest, work_at = value, case["ms"]
    stalled.append(case["ms"] - work_at >= 600_000)
root = Path(sys.argv[2])
digest = hashlib.sha256()
for file in sorted((root / "src").glob("*.txt")):
    checksum = hashlib.sha256(file.read_bytes()).hexdigest()
    digest.update(f"{file.relative_to(root).as_posix()}\0{checksum}\n".encode())
print(json.dumps({"digest": "sha256:" + digest.hexdigest(), "stall": stalled}))
