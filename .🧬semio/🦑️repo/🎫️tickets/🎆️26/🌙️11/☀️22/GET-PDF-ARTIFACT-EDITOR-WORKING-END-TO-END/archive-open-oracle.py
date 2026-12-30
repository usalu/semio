import json,sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name("archive-open-cases.json").read_text())["cases"]
db=sqlite3.connect(":memory:")
for c in cases:
    actual=db.execute("""select case when :cancelled then 'import-cancelled' when :size>:limit then 'import-size-limit' when :size=0 then 'import-empty' when :read='error' then 'import-read-failed' when :decode='error' then 'import-unreadable' else 'imported' end""",c).fetchone()[0]
    assert actual==c["expect"],c["id"]
print(f"archive notice SQLite: {len(cases)} cases passed")
