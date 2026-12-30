"""🧪 Independently join admitted and guest loan identities."""
from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name("held-media-loan-join-cases.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table owners (receiver int, operation text, generation text, retired int)")
for name, operation, generation, instance, retired, cloned, expected in cases:
    db.execute("delete from owners")
    if not cloned:
        db.execute("insert into owners values (17, '9007199254740993', '42', ?)", (int(retired),))
    value = db.execute("select case when retired then 'cancel' else 'first' end from owners where receiver=? and operation=? and generation=?", (instance, operation, generation)).fetchone()
    assert (value[0] if value else "chooser") == expected, name
print(f"{len(cases)} independent loan join and cancellation cases")
