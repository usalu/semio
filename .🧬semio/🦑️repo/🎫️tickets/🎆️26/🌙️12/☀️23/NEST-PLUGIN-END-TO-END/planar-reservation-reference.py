from pathlib import Path
import json
import sqlite3

fixture = json.loads(Path("✏️s/🔌️plugins/🪺️nest/🧪️tests/🧫️fixtures/waiting-reservations.json").read_text())
for case in fixture["cases"]:
    with sqlite3.connect(":memory:") as db:
        db.execute("create table copy (copy integer primary key, state text not null)")
        db.executemany("insert into copy values (?, ?)", enumerate(case["initial"]))
        verdicts = []
        for batch in case["batches"]:
            keys = [item["key"]["copy"] for item in batch]
            current = {row[0]: row[1] for row in db.execute("select copy, state from copy")}
            valid = len(keys) == len(set(keys)) and all(item["key"]["partId"] == "beam" and current.get(item["key"]["copy"]) == item["expected"] for item in batch)
            if valid:
                with db:
                    db.executemany("update copy set state = ? where copy = ?", [(item["next"], item["key"]["copy"]) for item in batch])
                    for item in batch:
                        assert db.execute("select state from copy where copy = ?", (item["key"]["copy"],)).fetchone()[0] == item["next"]
                    db.executemany("update copy set state = ? where copy = ? and state = ?", [(item["expected"], item["key"]["copy"], item["next"]) for item in batch])
                    assert dict(db.execute("select copy, state from copy")) == current
                    db.executemany("update copy set state = ? where copy = ? and state = ?", [(item["next"], item["key"]["copy"], item["expected"]) for item in batch])
            verdicts.append(valid)
        rows = list(db.execute("select copy, state from copy order by copy"))
        assert verdicts == case["accepted"], case["name"]
        assert [row[1] for row in rows] == case["final"], case["name"]
        assert [row[0] for row in rows if row[1] == "waiting"] == case["eligibleWaiting"], case["name"]
for case in fixture["quantityCases"]:
    rows = list(case["initial"])
    verdicts = []
    for op in case["operations"]:
        valid = len(rows) == op["from"]
        if valid and op["to"] < op["from"]:
            valid = rows[op["to"]:] == op["removed"]
            if valid:
                rows = rows[:op["to"]]
        elif valid:
            added = op.get("restore", [])
            valid = len(added) == op["to"] - op["from"]
            if valid:
                rows.extend(added)
        verdicts.append(valid)
    assert verdicts == case["accepted"] and rows == case["final"], case["name"]
print("SQLite atomic reservation oracle:", len(fixture["cases"]), "state cases and", len(fixture["quantityCases"]), "quantity cases passed")
