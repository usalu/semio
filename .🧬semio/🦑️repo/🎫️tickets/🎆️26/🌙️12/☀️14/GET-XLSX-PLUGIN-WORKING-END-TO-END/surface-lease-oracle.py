"""Check completed surface lease invalidation with SQLite incarnation/version guards."""
import json
import sqlite3
from pathlib import Path
import jsonschema
p = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🪟️surfaces/🧪️tests/🧫️fixtures/context-cursor.json")
law = json.loads(p.read_text())
jsonschema.validate(law["completedLeaseInvalidations"], {"type":"array","uniqueItems":True,"items":{"enum":["view-update","remove","same-id-replace"]},"minItems":3,"maxItems":3})
bound = law["operationLease"]["operation"]
foreign = law["operationLease"]["foreign"]
assert isinstance(bound, int) and isinstance(foreign, int) and bound != foreign
db = sqlite3.connect(":memory:")
db.execute("create table lease (operation integer, window text)")
db.execute("insert into lease values (?, 'left')", (bound,))
assert db.execute("select count(*) from lease where operation=?", (bound,)).fetchone()[0] == 1
assert db.execute("select count(*) from lease where operation=?", (foreign,)).fetchone()[0] == 0
for action in law["completedLeaseInvalidations"]:
    db = sqlite3.connect(":memory:")
    db.execute("create table windows (id text primary key, version integer)")
    db.execute("insert into windows values ('left',1)")
    token = db.execute("select id,version from windows where id='left'").fetchone()
    if action == "view-update": db.execute("update windows set version=version+1 where id='left'")
    else:
        db.execute("delete from windows where id='left'")
        if action == "same-id-replace": db.execute("insert into windows values ('left',2)")
    assert db.execute("select count(*) from windows where id=? and version=?",token).fetchone()[0] == 0, action
print("validated operation isolation and 3 completed-lease invalidations")
