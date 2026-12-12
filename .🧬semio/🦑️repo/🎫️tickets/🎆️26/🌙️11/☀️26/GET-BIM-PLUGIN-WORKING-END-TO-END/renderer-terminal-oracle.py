from pathlib import Path
import json, sqlite3
p=Path(__file__).parent
rows=json.loads((p/"renderer-terminal-fixture.json").read_text())
actual=json.loads((p/"🗑️generated/renderer-terminal-results.json").read_text())
schema=json.loads((p/"renderer-terminal-schema.json").read_text())
con=sqlite3.connect(":memory:")
con.execute("create table steps(case_id text, ordinal integer, step text)")
con.executemany("insert into steps values (?,?,?)",((row["name"],i,step) for row in rows for i,step in enumerate(row["steps"])))
expected=dict(con.execute('select case_id, case when max(step="cancel") then "cancelled" when max(step="stage-failure") then "failed" when max(step="stage") and max(step="recheck") then "produced" when max(step="validate") and max(step="recheck") then "reused" end from steps group by case_id'))
assert len(actual)==len(rows)==len(expected)
for event in actual:
 assert set(event)==set(schema["required"]) and event["version"]==1 and event["cut"]=="a"*64 and event["elapsedMs"]==1
 assert event["outcome"] in schema["properties"]["outcome"]["enum"] and expected[event["package"]]==event["outcome"]
print("SQLite oracle: 4 terminal outcomes match")
