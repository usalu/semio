"""Verify the neutral fleet roster limit cases using a SQLite roster model."""
import json
from pathlib import Path
import sqlite3
import sys

route = Path(sys.argv[1])
cases = json.loads((route / "🧪️cases.json").read_bytes())["rosterLimits"]
policy_path = route.parent.parent / "🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json"
policy = json.loads(policy_path.read_bytes())["definitions"]["WorkerReadPolicy"]["const"]
directory_limit = policy["maximumOrigins"]
entry_limit = policy["maximumEntries"]
with sqlite3.connect(":memory:") as database:
    database.execute("create table entries (name text primary key, worker boolean not null)")
    checked = 0
    for case in cases:
        database.execute("delete from entries")
        added_directories = case["directoriesAboveOriginLimit"]
        added_files = case["filesAboveEntryLimit"]
        directories = 1 if added_directories is None else directory_limit + added_directories
        files = 0 if added_files is None else entry_limit + added_files - directories
        database.executemany("insert into entries values (?, 1)", ((f"fleet-peer-{i}",) for i in range(directories)))
        database.executemany("insert into entries values (?, 0)", ((f"other-{i}",) for i in range(files)))
        for requested, expected in case["requests"]:
            result, = database.execute("""
                select case
                    when count(*) > :entries then 'observation-limit'
                    when exists (select 1 from entries where name = :name and worker) then 'credential'
                    when sum(worker) > :workers then 'observation-limit'
                    else 'unexpected'
                end from entries
                """, {"entries": entry_limit, "workers": directory_limit, "name": requested}).fetchone()
            assert result == expected, (requested, result, expected)
            checked += 1
print(f"Verified {checked} shared roster limits with SQLite.")
