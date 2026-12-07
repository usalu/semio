import hashlib
import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    fixture = json.load(file)
digest = hashlib.sha256(bytes(fixture["payload"])).hexdigest()
assert digest == fixture["digest"]
query = """select json_group_array(json_object(
    'id', value ->> '$.id',
    'path', value ->> '$.path',
    'hash', case when key < ? then ? else nullif(value ->> '$.hash', '') end,
    'member', case when key < ? then ? end,
    'state', value ->> '$.state',
    'missing', json(iif(key >= ? and value ->> '$.state' = 'missing', 'true', 'false'))
)) from json_each(?)"""
with sqlite3.connect(":memory:") as database:
    for count, name in [(0, "expected"), (2, "archived")]:
        (links,) = database.execute(query, (
            count, "sha256:" + digest,
            count, "assets/" + digest,
            count, json.dumps(fixture["inputs"]),
        )).fetchone()
        assert json.loads(links) == fixture[name]
print("Three metadata-only and three archived link cases matched SQLite and hashlib")

for candidate in fixture["nativeSourceCases"]:
    link = fixture["inputs"][candidate["index"]]
    result = bool(candidate["reference"]) and link["state"] != "missing"
    assert result == candidate["blockedWithoutMember"]
print("Two native-source admission cases matched the resolved manifest contract")
