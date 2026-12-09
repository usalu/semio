import json
import pathlib
import sqlite3

rows=json.loads(pathlib.Path(__file__).with_name("ready-adoption-order.json").read_text())
db=sqlite3.connect(":memory:")
db.execute("create table cases(name text, server integer, stale integer, repo integer, marker integer, yielding integer, human integer, lease text, inflight text, expected text)")
db.executemany("insert into cases values(:name,:server,:stale,:repo,:marker,:yielding,:human,:lease,:inflight,:expected)",rows)
result=db.execute("""select name, expected, case when server then 'server'
when not stale and repo then case when marker then 'idle' else 'mark' end
when human or lease='other' then 'observe'
when inflight is not null then 'run'
when yielding and stale and repo then 'idle'
else 'run' end from cases""")
for name,expected,actual in result:
    assert actual==expected,(name,expected,actual)
print(f"SQLite readiness adoption oracle: {len(rows)} cases passed")
