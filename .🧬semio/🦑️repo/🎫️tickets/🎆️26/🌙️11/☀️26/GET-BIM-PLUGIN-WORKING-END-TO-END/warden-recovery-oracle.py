import json
import pathlib
import sqlite3

rows = json.loads(pathlib.Path(__file__).with_name("warden-recovery-fixture.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table cases(name text, owner text, heartbeat text, generation text, first_tick integer, expected text)")
db.executemany("insert into cases values(:case,:owner,:heartbeat,:generation,:firstTick,:expected)", rows)
result = db.execute("""select name, expected, case
 when owner = 'live-exact' and heartbeat = 'fresh' and first_tick = 1 then 'observe'
 when owner in ('none', 'dead-exact') and generation = 'verified' then 'recover-under-gate'
 else 'alert' end from cases""").fetchall()
for name, expected, actual in result:
    assert actual == expected, (name, expected, actual)
print(f"SQLite recovery oracle: {len(result)} cases passed")
