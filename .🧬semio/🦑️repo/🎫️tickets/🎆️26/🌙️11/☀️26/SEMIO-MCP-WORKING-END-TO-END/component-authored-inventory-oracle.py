#!/usr/bin/env python3
"""🔎 Compare the authored coverage inventory with the registry using SQLite."""
from contextlib import closing
import json
import sqlite3
import sys
from pathlib import Path


matrix, registry = (Path(arg).read_text() for arg in sys.argv[1:])
registry_data = json.loads(registry)
if isinstance(registry_data, list):
    registry_rows = registry_data
elif isinstance(registry_data, dict) and isinstance(registry_data.get("plugins"), list):
    registry_rows = registry_data["plugins"]
else:
    raise ValueError("Expected the deployed plugin array or native catalog plugins array")
with closing(sqlite3.connect(":memory:")) as db:
    db.execute("create table documents(kind text primary key, body text not null)")
    db.executemany("insert into documents values (?,?)", [("matrix", matrix), ("registry", json.dumps(registry_rows))])
    db.execute("""create view publisher_inventory as
        select value as row from documents, json_each(body, '$.publishers') where kind = 'matrix'""")
    db.execute("""create view registered_publishers as
        select json_extract(value, '$.pluginId') as id
        from documents, json_each(body) where kind = 'registry'""")
    expected = db.execute("select id from registered_publishers order by id").fetchall()
    actual = db.execute("select json_extract(row, '$.pluginId') as id from publisher_inventory order by id").fetchall()
    assert actual and actual == expected and len(set(actual)) == len(actual)
    stats = db.execute("""select count(*) as publishers,
        sum(json_extract(row, '$.descriptorSource') = 'authored') as authored,
        sum(json_array_length(row, '$.commands')) as commands,
        sum(json_array_length(row, '$.windows')) as windows,
        sum(json_array_length(row, '$.selections')) as selections,
        sum(json_extract(row, '$.modelState') = 'prepared') as prepared
        from publisher_inventory""").fetchone()
    assert stats[0] == stats[1]
    duplicate_ids = db.execute("""select count(*) from (
        select json_extract(command.value, '$.id') as id
        from publisher_inventory, json_each(publisher_inventory.row, '$.commands') as command
        group by json_extract(command.value, '$.id') having count(*) > 1)""").fetchone()[0]
    print(json.dumps({**dict(zip(("publishers", "authored", "commands", "windows", "selections", "prepared"), stats)),
                      "qualifiedIdsWithMultipleDeclarations": duplicate_ids}))
