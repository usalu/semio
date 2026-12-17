import json
import sqlite3
from pathlib import Path

fixture = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/outcome-cases.json")
cases = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
db.execute("create table events(case_id text, ordinal integer, outcome text, expected text)")
for case in cases:
    assert len(case["events"]) == len(case["statuses"])
    db.executemany("insert into events values (?, ?, ?, ?)", [(case["id"], index, outcome, expected) for index, (outcome, expected) in enumerate(zip(case["events"], case["statuses"]))])
rows = db.execute("""
with recursive streak(case_id, ordinal, count, expected) as (
  select case_id, ordinal, case when outcome = 'cancelled' then 1 else 0 end, expected from events where ordinal = 0
  union all
  select e.case_id, e.ordinal, case when e.outcome = 'cancelled' then s.count + 1 else 0 end, e.expected
  from streak s join events e on e.case_id = s.case_id and e.ordinal = s.ordinal + 1
)
select case_id, ordinal, count, expected from streak
where expected != case when count >= 8 then 'fault' else 'ready' end
""").fetchall()
assert not rows, rows
print(f"SQLite validated {len(cases)} cleanup outcome sequences")
