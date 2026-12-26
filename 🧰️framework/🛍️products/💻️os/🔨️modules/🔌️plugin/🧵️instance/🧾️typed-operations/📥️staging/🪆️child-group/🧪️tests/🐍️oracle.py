#!/usr/bin/env python3
import json
import sqlite3
from pathlib import Path


cases = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as database:
    for case in cases:
        requested = case["requested"]
        live = case["live"]
        items, copy, work = case["headroom"]
        fuel = case["fuel"]
        quote_and_work = (
            database.execute(
                """
                SELECT min(1, ?, max(0, ? - ?)), min(?, max(0, ? - ?)),
                       min(?, ?), min(?, ?), min(?, ?), min((? + 1) / 2, max(0, ? - ?))
                """,
                (requested[0], live[0], items, requested[1], live[1], copy,
                 requested[2], live[2], requested[3], live[3], requested[4], live[4],
                 fuel, fuel, work),
            ).fetchone()
        )
        quote = quote_and_work[:5]
        assert list(quote) == case["quote"]
        assert quote_and_work[5] == case["work"]
        funded = [database.execute("SELECT min(?, ?)", axis).fetchone()[0]
                  for axis in zip(quote, case["issued"], strict=True)]
        assert funded == case["funded"]
print(f"{len(cases)} receiving grant cases passed")
