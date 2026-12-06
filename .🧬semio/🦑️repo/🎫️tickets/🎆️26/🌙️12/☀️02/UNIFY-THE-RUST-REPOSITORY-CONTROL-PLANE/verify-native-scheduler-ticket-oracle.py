"""🧮 Validate scheduler terminal ownership and shared-result rows through SQLite."""
import json
from pathlib import Path
import sqlite3

TICKET=Path.cwd()/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🎟️ticket/🧪️tests"
DB=sqlite3.connect(":memory:")
terminal=json.loads((TICKET/"🔣️.json").read_text())
DB.executescript("""
create table transitions (state text primary key, job_state text, mine integer, stopping integer, cancelled integer, sequence integer);
insert into transitions values ('running','running',1,0,0,1),('stopping','running',1,1,1,1),
('replacement','running',1,0,0,2),('watcher','running',0,0,0,1),('finished','finished',1,0,0,1);
""")
for row in terminal:
    (accepted,)=DB.execute("""
select job_state='running' and mine and sequence=? and (not cancelled or stopping) from transitions where state=?
""",(row["generation"],row["state"])).fetchone()
    assert bool(accepted)==row["accepted"],row
cases=json.loads((TICKET/"lifecycle.json").read_text())
for row in cases:
    (owner,watcher,exit,shared)=DB.execute("""
with observable(state) as (values (?))
select 1, state='runner-lost', case state when 'runner-lost' then 'ok' when 'cancelled' then 'cancelled' else 'failed' end,
state='shared' from observable
""",(row["kind"],)).fetchone()
    assert (owner,watcher,exit,bool(shared))==(row["ownerRuns"],row["watcherRuns"],row["exit"],row["shared"]),row
print(json.dumps({"terminal":len(terminal),"lifecycle":len(cases),"oracle":sqlite3.sqlite_version}))
