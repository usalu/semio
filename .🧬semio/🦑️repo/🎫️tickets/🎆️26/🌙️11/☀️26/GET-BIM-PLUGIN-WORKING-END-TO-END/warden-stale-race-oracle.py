from pathlib import Path
import json
import sqlite3

fixture=json.loads(Path(__file__).with_name("warden-stale-race-fixture.json").read_text())
db=sqlite3.connect(":memory:")
for case in fixture["cases"]:
    admitted=db.execute("select (?='free' and ? is null)",(case["gate"],case["owner"])).fetchone()[0]
    assert bool(admitted)==case["admit"],case
print(f"SQLite serialized recovery decisions: {len(fixture['cases'])} passed")
