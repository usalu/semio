import json
import sqlite3
from pathlib import Path

fixture = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/🏁️publication/📨️report/fixture.json")
cases = json.loads(fixture.read_text())["cases"]
connection = sqlite3.connect(":memory:")
connection.execute("create table messages (position integer, edit text, value text)")
for index, case in enumerate(cases):
    connection.execute("delete from messages")
    rows = [(row["edit"], message) for _ in range(case["repeat"]) for row in case["outcomes"] for message in row["messages"]]
    connection.executemany("insert into messages values (?, ?, ?)", ((i, edit, value) for i, (edit, value) in enumerate(rows)))
    groups, messages = connection.execute("select coalesce(sum(changed), 0), count(*) from (select case when lag(edit) over (order by position) is edit then 0 else 1 end as changed from messages)").fetchone()
    assert (groups, messages) == (case["expectedGroups"], case["expectedMessages"]), (index, groups, messages)
    grouped = connection.execute("with flags as (select position, edit, case when lag(edit) over (order by position) is edit then 0 else 1 end as changed from messages), numbered as (select position, edit, sum(changed) over (order by position) as group_id from flags) select edit, count(*) from numbered group by group_id, edit order by group_id").fetchall()
    assert grouped == list(zip(case["expectedGroupEdits"], case["expectedGroupSizes"])), (index, grouped)
print(f"SQLite matched {len(cases)} neutral pending-report cases")
