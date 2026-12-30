"""🧪 Derive PDF page edit materialization and publication counts using SQLite."""
import json
from pathlib import Path
import sqlite3

fixture = json.loads(Path(__file__).with_name("pdf-replace-copy-cases.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table attempts (status text not null)")
for case in fixture:
    db.execute("delete from attempts")
    attempts = case.get("edits")
    if attempts is None:
        attempts = [case["repeat"]["status"]] * case["repeat"]["count"]
    db.executemany("insert into attempts values (?)", [(status,) for status in attempts])
    counts = db.execute("select count(*) filter (where status = 'ok'), exists (select 1 from attempts where status = 'ok') from attempts").fetchone()
    assert counts == (case["accepted"], case["expectedCopies"]), (case, counts)
print(f"{len(fixture)} independent page materialization cases")
