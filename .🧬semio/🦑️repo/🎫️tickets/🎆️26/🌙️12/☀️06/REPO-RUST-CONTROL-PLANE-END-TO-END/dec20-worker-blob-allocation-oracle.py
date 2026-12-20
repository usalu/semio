"""📏 Observe the selected fixture file allocations independently with SQLite."""
from json import dumps, loads
from pathlib import Path
import sqlite3

fixture = loads(Path(__file__).with_name("dec20-worker-blob-allocation-fixture.json").read_text())
with sqlite3.connect(":memory:") as db:
    for case in fixture:
        observations = [row | ({} if case["dryRun"] else row.get("again", {})) for row in case["rows"]]
        result = db.execute("""
            select count(*), coalesce(sum(value->>'size'),0), coalesce(sum(case when value->>'nlink'=1
                and value->>'blocks'>=0 then (value->>'blocks')*512 end),0),
                count(case when value->>'nlink'=1 and value->>'blocks'>=0 then 1 end)
            from json_each(?) where value->>'name' in (select value from json_each(?))
        """, (dumps(observations), dumps(case["selected"]))).fetchone()
        actual = dict(zip(("count", "logicalBytes", "observedAllocatedBytes", "observedAllocationCount"), result))
        assert actual == case["report"], (case["name"], actual)
        print(case["name"], actual)
