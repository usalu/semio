"""Independent transaction model for planar and spatial waiting reservations."""

import json
from pathlib import Path
import sqlite3

fixture = Path("✏️s/🔌️plugins/🪺️nest/🧪️tests/🧫️fixtures/waiting-reservations.json")
data = json.loads(fixture.read_text())
for case in data["cases"]:
    with sqlite3.connect(":memory:") as db:
        db.execute("""create table copy(part text, idx integer, state text not null,
                    primary key(part, idx))""")
        db.executemany("insert into copy values ('beam', ?, ?)", enumerate(case["initial"]))
        accepted = []
        for batch in case["batches"]:
            db.execute("savepoint action")
            seen = set()
            ok = True
            for change in batch:
                key = change["key"]["partId"], change["key"]["copy"]
                if key in seen:
                    ok = False
                    break
                seen.add(key)
                edited = db.execute("update copy set state=? where part=? and idx=? and state=?",
                                    (change["next"], *key, change["expected"]))
                if edited.rowcount != 1:
                    ok = False
                    break
            if not ok:
                db.execute("rollback to action")
            db.execute("release action")
            accepted.append(ok)
        assert accepted == case["accepted"], case["name"]
        assert [row[0] for row in db.execute("select state from copy order by idx")] == case["final"], case["name"]
        eligible = db.execute("select idx from copy where state='waiting' order by idx")
        assert [row[0] for row in eligible] == case["eligibleWaiting"], case["name"]
for case in data["quantityCases"]:
    with sqlite3.connect(":memory:") as db:
        db.execute("create table copy(idx integer primary key, state text not null)")
        db.executemany("insert into copy values (?, ?)", enumerate(case["initial"]))
        accepted = []
        for operation in case["operations"]:
            before, after = operation["from"], operation["to"]
            count = db.execute("select count(*) from copy").fetchone()[0]
            if count != before:
                accepted.append(False)
                continue
            if after < before:
                removed = [r[0] for r in db.execute("select state from copy where idx >= ? order by idx", (after,))]
                if removed != operation["removed"]:
                    accepted.append(False)
                    continue
                db.execute("delete from copy where idx >= ?", (after,))
            else:
                assert len(operation["restore"]) == after - before
                db.executemany("insert into copy values (?, ?)", enumerate(operation["restore"], start=before))
            accepted.append(True)
        assert accepted == case["accepted"], case["name"]
        assert [row[0] for row in db.execute("select state from copy order by idx")] == case["final"], case["name"]
print(f"{len(data['cases'])} atomic waiting-reservation and {len(data['quantityCases'])} quantity cases passed in SQLite.")
