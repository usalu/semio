from pathlib import Path
import json
import sqlite3

fixture=json.loads(Path(__file__).with_name("warden-launch-fence-fixture.json").read_text())
db=sqlite3.connect(":memory:")
for case in fixture["cases"]:
    value=db.execute("select case when ?='current' and ?='original' then 'admitted' else 'refused' end",(case["request"],case["content"])).fetchone()[0]
    assert value==case["expect"],case
print(f"SQLite generation decisions: {len(fixture['cases'])} passed")
