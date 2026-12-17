"""🧪 Computes the fixture lifecycle projection using a SQLite task ledger."""

import json
import sqlite3
import sys
from pathlib import Path


casebook = json.loads(Path(sys.argv[1]).read_text())
for case in casebook["cases"]:
    db = sqlite3.connect(":memory:")
    db.executescript("""
        create table retired(owner text primary key);
        create table task(id text primary key,owner text,running integer,completed integer,total integer);
        create table cancel(sequence integer primary key,id text);
    """)
    for event in case["events"]:
        owner, operation, generation = (event[key] for key in ("owner", "operation", "generation"))
        key = f"{owner}#{operation}@{generation}"
        match event["type"]:
            case "start":
                db.execute("insert or ignore into task select ?,?,1,null,null where not exists(select 1 from retired where owner=?)", (key, owner, owner))
            case "progress":
                db.execute("update task set completed=?,total=? where id=? and coalesce(completed,-1)<=?", (event["completed"],event["total"],key,event["completed"]))
            case "cancel":
                if db.execute("update task set running=0 where id=? and running=1", (key,)).rowcount:
                    db.execute("insert into cancel(id) values(?)", (key,))
            case "cancelRefused":
                db.execute("update task set running=1 where id=?", (key,))
            case "terminal":
                db.execute("delete from task where id=?", (key,))
            case "ownerRetired":
                db.execute("insert or ignore into retired values(?)", (owner,))
                db.execute("delete from task where owner=?", (owner,))
    tasks = []
    for key, running, completed, total in db.execute("select id,running,completed,total from task order by id"):
        progress = "-" if completed is None else f"{completed}/{total if total is not None else '?'}"
        tasks.append(f"{key}:{'running' if running else 'cancelling'}:{progress}")
    output = {"tasks": tasks, "cancelCalls": [key for (key,) in db.execute("select id from cancel order by sequence")]}
    assert output == case["expected"], (case["name"], output)
    print(case["name"])
