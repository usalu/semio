"""🧮 Check handback ownership and receipt accounting against SQLite."""

import json
import sqlite3
from pathlib import Path


def main():
    """🔎 Evaluate the shared cases independently of the construction implementation."""
    cases = json.loads(Path(__file__).with_name("handback.json").read_text(encoding="utf-8"))
    db = sqlite3.connect(":memory:")
    sql = """
        WITH input(demand, grant, work, original) AS (VALUES (?, ?, ?, ?)),
        verdict AS (SELECT *, grant >= demand AND work >= 1 AS moved FROM input)
        SELECT moved, CASE WHEN moved THEN NULL ELSE original END,
               CASE WHEN moved THEN original ELSE NULL END,
               moved, CASE WHEN moved THEN demand ELSE 0 END, 0, moved
        FROM verdict
    """
    for case in cases:
        actual = db.execute(sql, (case["demandCopyBytes"], case["grantCopyBytes"], case["workAvailable"], case["original"])).fetchone()
        expected = tuple(case[key] for key in ("moved", "completionRefusal", "outputRefusal", "copiedItems", "copiedBytes", "releasedBytes", "workSpent"))
        assert actual == expected, f'{case["name"]}: {actual!r} != {expected!r}'
    print(f"SQLite handback oracle: {len(cases)} cases passed")


if __name__ == "__main__":
    main()
