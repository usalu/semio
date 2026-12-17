"""Validate the listing projection with SQLite from the dated directory snapshot."""
import json
from pathlib import Path
import sqlite3
import sys

fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE tickets (year, month, day, slug, prompt)")
    db.executemany(
        "INSERT INTO tickets VALUES (?, ?, ?, ?, ?)",
        [(*row["date"], row["slug"], row["doc"]["interactions"][0]["prompt"])
         for row in fixture["documents"]],
    )
    for case in fixture["cases"]:
        with db:
            db.execute("CREATE TEMP TABLE stale AS SELECT * FROM tickets WHERE 0")
            db.execute("INSERT INTO stale SELECT * FROM tickets")
            db.execute("DELETE FROM stale WHERE (year, month, day) = (?, ?, ?)", case["date"])
            if case["change"] == "remove-and-cancel":
                assert case["listed"] is None
                retained = db.execute("SELECT DISTINCT year, month, day FROM tickets ORDER BY 1, 2, 3")
            else:
                listed = db.execute("SELECT slug, prompt FROM stale ORDER BY year, month, day, slug").fetchall()
                assert [slug for slug, _ in listed] == case["listed"], case
                if "prompts" in case:
                    assert [prompt for _, prompt in listed] == case["prompts"], case
                retained = db.execute("SELECT DISTINCT year, month, day FROM stale ORDER BY 1, 2, 3")
            assert [list(date) for date in retained] == case["retained"], case
            db.execute("DROP TABLE stale")

print(f"SQLite validated {len(fixture['cases'])} listing race cases")
