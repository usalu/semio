from pathlib import Path
import json
import sqlite3

fixture=json.loads(Path(__file__).with_name("warden-lock-unknown-fixture.json").read_text())
db=sqlite3.connect(":memory:")
for case in fixture["cases"]:
    actual=db.execute("select case when ?='unknown' or (?='present' and (?='unknown' or ? in ('unknown','same'))) then 'hold' else 'reclaim' end",(case["status"],case["status"],case["stored"],case["observed"])).fetchone()[0]
    assert actual==case["action"],case
print(f"SQLite lock liveness: {len(fixture['cases'])} cases passed")
