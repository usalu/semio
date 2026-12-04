import json
import sqlite3
from pathlib import Path

ticket = Path(__file__).parent
fixture = json.loads((ticket / "repo-go-stdio-fixture.json").read_text(encoding="utf-8"))
transcript = (ticket / "🗑️generated" / "repo-go-stdio-smoke.json").read_text(encoding="utf-8")
with sqlite3.connect(":memory:") as sql:
    rows = sql.execute("""
        SELECT json_extract(value, '$.method'),
               json_extract(value, '$.payload.id'),
               json_extract(value, '$.payload.jsonrpc'),
               json_type(value, '$.payload.error')
        FROM json_each(?) ORDER BY CAST(key AS INTEGER)
    """, (transcript,)).fetchall()
    methods = ["initialize"] + [row["method"] for row in fixture["requests"]]
    assert rows == [(method, index, "2.0", None) for index, method in enumerate(methods, 1)]
    protocol = sql.execute("SELECT json_extract(?, '$[0].payload.result.protocolVersion')", (transcript,)).fetchone()
    assert protocol == (fixture["protocol"],)
    resources = sql.execute("""
        SELECT json_extract(value, '$.uri')
        FROM json_each(?, '$[2].payload.result.resources')
    """, (transcript,)).fetchall()
    requested = fixture["requests"][-1]["params"]["uri"]
    assert (requested,) in resources
    contents = sql.execute("""
        SELECT json_extract(value, '$.uri'), length(json_extract(value, '$.text'))
        FROM json_each(?, '$[3].payload.result.contents')
    """, (transcript,)).fetchall()
    assert contents and all(uri == requested and length > 0 for uri, length in contents)
print("The native Go stdio transcript matches the independent SQLite protocol check.")
