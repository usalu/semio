import json
import sqlite3
import sys
from pathlib import Path

fixtures = Path(sys.argv[1])
barrier = json.loads((fixtures / "gesture-key-barrier.json").read_text())
controls = json.loads((fixtures / "🪟️control-scope" / "🔣️.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table events (shell text, event text, available int, execution int)")
db.executemany("insert into events values (?, ?, ?, ?)", [
    ("main", "first:begin", 0, 0), ("main", "second:begin", 0, 1),
    ("independent", "shortcut", 1, 0), ("main", "shortcut", 2, 2),
    ("main", "first:end", 3, 3),
])
for case, shell, phase in [
    ("beforeLastRelease", "main", 1), ("independentShell", "independent", 1),
    ("whileShortcutRuns", "main", 2), ("afterShortcut", "main", 3),
]:
    observed = db.execute("select event from events where shell=? and available<=? order by execution", (shell, phase))
    assert [event for event, in observed] == barrier[case], case
db.execute("create table controls (scope text, owner text, value text, primary key (scope, owner))")
db.executemany("insert into controls values (?, ?, ?)", [
    ("utility", controls["otherWindowId"], controls["otherUtilityId"]),
    ("tool", "document", controls["activeToolId"]),
])
db.execute("insert into controls values ('utility', ?, ?)", (controls["windowId"], controls["utilityId"]))
db.execute("update controls set value=? where scope='tool' and owner='document'", (controls["nextToolId"],))
assert dict(db.execute("select owner, value from controls where scope='utility'")) == {
    controls["windowId"]: controls["utilityId"], controls["otherWindowId"]: controls["otherUtilityId"],
}
assert db.execute("select value from controls where scope='tool' and owner='document'").fetchone() == (controls["nextToolId"],)
print("SQLite matched all five input scope and gesture barrier cases")

db.execute("create table declared (id text primary key)")
db.executemany("insert into declared values (?)", [(None,), (controls["activeToolId"],), (controls["nextToolId"],)])
for request in controls["toolRequests"]:
    target = request["requested"] or None
    changed = db.execute(
        "update controls set value=? where scope='tool' and owner='document' and value is not ? "
        "and exists(select 1 from declared where id is ?)", (target,target,target),
    ).rowcount == 1
    assert changed == request["changed"], request
    assert db.execute("select value from controls where scope='tool' and owner='document'").fetchone() == (request["active"],)
print("SQLite matched all four tool change and refusal cases")
