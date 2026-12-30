import json
import pathlib
import sqlite3

vectors = json.loads(pathlib.Path(__file__).with_name("bim-agent-reference.vectors.json").read_text())
db = sqlite3.connect(":memory:")
for v in vectors:
    outcome = db.execute("""select case when ? is not null then 'cancel'
        when ? != 'equal' or ? in ('missing','replaced') then 'refuse'
        else 'preview' end""", (v['cancelAt'], v['view'], v['source'])).fetchone()[0]
    plan = 'plan-b' if outcome == 'preview' and v['source'] == 'current' else None
    assert (outcome, plan) == (v['outcome'], v['preview']), v['name']
    if outcome == 'preview':
        assert plan == v['ordinary'], v['name']
print(f"validated {len(vectors)} contract cases against SQLite")
