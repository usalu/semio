import json
import re
import sqlite3
import sys

connection = sqlite3.connect(":memory:")
connection.execute("create table engines(name text primary key, digest text)")
for row in json.load(open(sys.argv[1])):
    connection.execute("delete from engines")
    expected = row["expected"]
    valid = isinstance(expected, dict) and bool(expected) and all(re.fullmatch(r"[^/\\]+\.wasm", key) and re.fullmatch(r"[0-9a-f]{64}", value) for key, value in expected.items())
    if valid:
        connection.executemany("insert into engines values (?, ?)", expected.items())
    actual = row["actual"]
    valid = valid and len(actual) == len(expected) and all(connection.execute("select 1 from engines where name = ? and digest = ?", pair).fetchone() for pair in actual.items())
    print(json.dumps(bool(row["proof"] or valid)))
