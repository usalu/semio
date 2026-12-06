"""📋 Check ordered Unicode JSON and a closed consumer with SQLite and Python."""
import json
import os
import sqlite3
from pathlib import Path

case = json.loads(Path(__file__).with_name("emission.json").read_text())
with sqlite3.connect(":memory:") as database:
    def rows():
        for row, in database.execute("SELECT value FROM json_each(?) ORDER BY key", (json.dumps(case["rows"]),)):
            yield json.loads(row)
    assert json.dumps(list(rows()), ensure_ascii=False, sort_keys=True, indent=2) + "\n" == case["pretty"]
    read_fd, write_fd = os.pipe()
    os.close(read_fd)
    visited = 0
    with os.fdopen(write_fd, "wb", buffering=0) as output:
        try:
            for row in rows():
                visited += 1
                output.write(json.dumps(row).encode())
        except BrokenPipeError:
            assert visited <= case["closedSink"]["maximumRowsVisited"]
        else:
            raise AssertionError("closed pipe accepted inventory output")
print("Unicode inventory bytes and closed consumer verified")
