import json,sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name("draft-held-cases.json").read_text())["cases"]
db=sqlite3.connect(":memory:")
for c in cases:
    result=db.execute("select case when :hold then 'conflict' when :draft=:published then 'discard' when :base=:published then 'restore' else 'conflict' end",c).fetchone()[0]
    assert result==c["expect"],c["id"]
print(f"held checkpoint SQLite: {len(cases)} cases passed")
