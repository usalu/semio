import json
from pathlib import Path
import sqlite3

cases = json.loads((Path(__file__).parent / "materialized-view-cases.json").read_text())
db = sqlite3.connect(":memory:")
for case in cases:
    actual = db.execute("""select case
        when not :sameRead or not :live then 'refused'
        when not :held then 'missing'
        when :staged then 'staged'
        when not :sameRoot then 'refused'
        else 'materialized' end""", case).fetchone()[0]
    assert actual == case["expected"], case["id"]
print(f"{len(cases)} materialized-view cases passed")
