import json, sqlite3
from pathlib import Path
cases=json.loads((Path(__file__).parent / "wfc-source-retention-cases.json").read_text())
for case in cases:
    db=sqlite3.connect(":memory:")
    db.execute("create table observed(path text, kind text, bytes integer)")
    db.executemany("insert into observed values(:path,:kind,:bytes)",case["reads"])
    expected=[row[0] for row in db.execute("select distinct path from observed where kind='source' and ? order by path",(case["enabled"],))]
    assert expected==sorted(case["expected"]),case
    db.close()
print(f"SQLite source-kind retention oracle: {len(cases)} cases pass")
