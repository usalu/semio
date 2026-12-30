"""Check the neutral conditional-update cases using SQLite's guarded update."""
import json
import sqlite3
from pathlib import Path
import jsonschema
root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store")
cases = json.loads((root / "interaction-frontier.json").read_text())
jsonschema.validate(cases, json.loads((root / "interaction-frontier.schema.json").read_text()))
for case in cases:
    db = sqlite3.connect(":memory:")
    db.execute("create table item (generation integer, revision integer, value text)")
    db.execute("insert into item values (0, 0, '')")
    generation, revision, _ = db.execute("select * from item").fetchone()
    generation += case["wrongGeneration"]
    revision += case["wrongRevision"]
    if case["intervene"]: db.execute("update item set generation=generation+1, revision=revision+1, value='B1'")
    before = db.execute("select * from item").fetchone()
    if case["write"]:
        accepted = db.execute("update item set generation=generation+1, revision=revision+1, value='A1' where generation=? and revision=?", (generation, revision)).rowcount == 1
    else:
        accepted = db.execute("select count(*) from item where generation=? and revision=?", (generation, revision)).fetchone()[0] == 1
    assert accepted == case["accepted"], case
    after = db.execute("select * from item").fetchone()
    assert after == ((generation + 1, revision + 1, 'A1') if accepted and case["write"] else before), case
print(f"validated {len(cases)} conditional-update cases")
