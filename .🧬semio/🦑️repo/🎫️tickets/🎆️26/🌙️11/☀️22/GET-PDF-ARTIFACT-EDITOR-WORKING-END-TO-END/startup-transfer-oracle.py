"""🧮 Derive the transfer summary from the same request rows with SQLite."""
from pathlib import Path
import json
import sqlite3
from urllib.parse import parse_qsl

fixture = json.loads(Path(__file__).with_name("startup-transfer-vectors.json").read_text())
db = sqlite3.connect(":memory:")
db.row_factory = sqlite3.Row
db.execute("create table network(path, target, status, wireBytes, cached, done)")
db.executemany("insert into network values(:path,:target,:status,:wireBytes,:cached,:done)", fixture["rows"])
totals = dict(db.execute("""
select count(*) filter (where done='complete') complete,
       count(*) filter (where done='pending') pending,
       count(*) filter (where done='failed') failed,
       count(*) filter (where done='redirected') redirected,
       count(*) filter (where done='complete' and cached) cached,
       count(*) filter (where done='complete' and not cached) fetched,
       sum(wireBytes) filter (where done='complete' and not cached) wireBytes,
       sum(wireBytes) filter (where done='complete' and not cached and target='page') pageWireBytes,
       sum(wireBytes) filter (where done='complete' and not cached and target='worker') workerWireBytes,
       count(*) filter (where done='complete' and status>=400) errorResponses
  from network
""").fetchone())
largest = [list(row) for row in db.execute("""
select path, sum(wireBytes) bytes, count(*) requests
  from network where done='complete' and not cached
 group by path order by bytes desc,path
""")]
assert totals == fixture["totals"], totals
assert largest == fixture["largest"], largest
for query, expected in fixture["queries"]:
    pairs = parse_qsl(query.removeprefix("?"), keep_blank_values=True)
    tag = "other" if query else "none"
    if len(pairs) == 1:
        key, value = pairs[0]
        if query == f"?{key}={value}":
            if key == "h" and len(value) == 32 and all(byte in "0123456789abcdef" for byte in value):
                tag = "component"
            elif key == "v" and value and value.isascii() and all(byte.isalnum() or byte in "_.-" for byte in value):
                tag = "version"
    assert tag == expected

print("transfer totals, request grouping and query classifications independently matched")
