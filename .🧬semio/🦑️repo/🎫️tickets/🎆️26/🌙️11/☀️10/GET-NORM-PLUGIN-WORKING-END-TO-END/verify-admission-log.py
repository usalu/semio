from pathlib import Path
import json
import sqlite3
import sys

fixture = json.loads(Path(sys.argv[1]).read_text())
database = sqlite3.connect(":memory:")
database.execute("create table writes (step integer primary key, bytes text not null)")
database.executemany("insert into writes values (?, ?)", enumerate(fixture["chunks"], 1))
cumulative = database.execute("select group_concat(bytes, '') over (order by step) from writes")
limit = fixture["maximumBytes"]
for (stream,), expected in zip(cumulative, fixture["states"], strict=True):
    segments = [stream[start:start + limit] for start in range(0, len(stream), limit)]
    assert segments[-1] == expected["current"]
    assert (segments[-2] if len(segments) > 1 else None) == expected["previous"]
print("SQLite byte stream verifies all five diagnostic segment states")
