import json
import pathlib
import sqlite3

cases = json.loads(pathlib.Path(__file__).with_name("find-active-revision-vectors.json").read_text())["cases"]
with sqlite3.connect(":memory:") as db:
    for case in cases:
        row = db.execute("SELECT value FROM json_each(?) WHERE key = coalesce(?, 0)", (json.dumps(case["current"]), case["active"])).fetchone()
        selected = row[0] if row is not None else None
        assert selected == case["actual"], case["id"]
        if case["id"] in {"unchanged", "out-of-range-refusal", "no-selection-default"}:
            assert selected == case["expected"], case["id"]
        print(case["id"], selected)
