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
    projection = case["projection"]
    for present in (True, False):
        resolved = dict(projection["resolution"])
        if not present:
            resolved.update(command=None, prefix=[], suffix=[])
        entries = [*projection["entry"].items(), *resolved.items()]
        independent = database.execute(
            """WITH fields AS (
                 SELECT json_extract(value,'$[0]') AS key,json_extract(value,'$[1]') AS encoded FROM json_each(?)
               ) SELECT json_group_object(key,json(encoded)) FROM (SELECT * FROM fields ORDER BY key)""",
            (json.dumps([(key,json.dumps(value, ensure_ascii=False)) for key,value in entries]),),
        ).fetchone()[0]
        expected = json.dumps(dict(entries), ensure_ascii=False, sort_keys=True, indent=2)
        assert json.dumps(json.loads(independent), ensure_ascii=False, indent=2) == expected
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
