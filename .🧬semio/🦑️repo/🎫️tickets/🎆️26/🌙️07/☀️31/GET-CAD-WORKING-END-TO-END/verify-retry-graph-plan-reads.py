"""🧮 Verify the retry plan-read fixture with recursive SQLite queries."""
import json
from pathlib import Path
import sqlite3
import sys

fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    observed = dict(db.execute("""
        WITH RECURSIVE cases(name, first, subsequent, stop, budget) AS (
          VALUES ('unchanged', 'a', '["a"]', 0, 2),
                 ('exhausted', 'a', '["b", "c", "d"]', 0, 2),
                 ('cancelled', 'a', '["b"]', 1, 2),
                 ('aborted', 'a', '["b"]', 1, 2)
        ), plan(name, reads, key, active, candidates, budget) AS (
          SELECT name, 0, first, NOT stop, subsequent, budget FROM cases
          UNION ALL
          SELECT name, reads + 1, candidate.value, plan.key <> candidate.value, candidates, budget
          FROM plan JOIN json_each(candidates) AS candidate ON candidate.key = reads
          WHERE active AND reads < budget
        )
        SELECT name, MAX(reads) FROM plan GROUP BY name
    """))
assert observed == fixture["retryPlanReads"], observed
print("SQLite confirms all four retry plan-read counts")
