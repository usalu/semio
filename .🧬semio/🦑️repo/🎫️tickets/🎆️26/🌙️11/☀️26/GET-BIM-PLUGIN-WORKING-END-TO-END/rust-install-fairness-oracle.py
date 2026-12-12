from pathlib import Path
import json, sqlite3
p=Path(__file__).with_name("rust-install-fairness-vectors.json")
fixture=json.loads(p.read_text());db=sqlite3.connect(":memory:")
query="select case when ?1>=?2 and ?1>?3 and ?4<>'lent' and ?5 then 'foreground' else 'install' end"
for row in fixture["cases"]:
    actual=db.execute(query,(row["foregroundAgeMs"],fixture["agingMs"],row["installAgeMs"],row["priority"],row["eligible"])).fetchone()[0]
    assert actual==row["expected"],(row["name"],actual)
print("SQLite oracle accepted five fit-aware age and off-host vectors")
