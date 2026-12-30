import json,sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name("open-claim-cases.json").read_text())["cases"]
db=sqlite3.connect(":memory:")
for c in cases:
    release,notice=db.execute("select 1,case when :track='fail' then 'failed' else :outcome end",c).fetchone()
    assert bool(release)==c["release"] and notice==c["notice"],c["id"]
print(f"open claim SQLite: {len(cases)} cases passed")
