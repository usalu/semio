import json
import sqlite3
import sys
from pathlib import Path


connection = sqlite3.connect(":memory:")
rules = """
WITH events(event, entered, returned, threw, deadline) AS (
    VALUES ('capacity-exit', 0, 0, 0, 0),
           ('capacity-error', 0, 0, 0, 0),
           ('entry-error', 1, 0, 1, 0),
           ('publication-deadline', 1, 0, 1, 1),
           ('entry-refusal', 1, 1, 0, 0)
)
SELECT event, entered, CASE
    WHEN deadline THEN 'capacity-deferred'
    WHEN threw THEN 'entry-threw'
    WHEN returned THEN 'entry-refused'
    ELSE 'capacity-failed'
END
FROM events
"""
expected = {event: (attempted, reason) for event, attempted, reason in connection.execute(rules)}
root = Path(sys.argv[1]) / "🧪️tests"
failures = json.loads((root / "failures.json").read_text(encoding="utf-8"))
assert set(expected) == {"entry-refusal", *(case["input"] for case in failures)}
for case in failures:
    assert expected[case["input"]] == (case["promotions"], case["reason"]), case
scenarios = json.loads((root / "scenarios.json").read_text(encoding="utf-8"))
refusals = [case for case in scenarios if case["status"] == "failed"]
assert len(refusals) == 3 and expected["entry-refusal"][1] == "entry-refused"
for case in refusals:
    attempted = next(index for index, status in enumerate(case["rounds"][0]["statuses"], 1) if status not in {"fresh", "refreshed", "promoted", "served"})
    assert attempted >= expected["entry-refusal"][0]
    assert case["promotions"] is None or case["promotions"] == attempted
print(f"SQLite checked {len(failures) + len(refusals)} failure vectors")
