import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("split-startup-cases.json").read_text())
assert cases["schema"] == "semio.pdf-split-startup-cases/v1"
db = sqlite3.connect(":memory:")
for case in cases["cases"]:
    actual = db.execute(
        """select ? in ('ok', 'absent') and ? = 'ok'
                  and ? = 0 and ? >= 1 and ? = 0""",
        (case["parent"], case["pdf"], case.get("dropped", 0),
         case.get("workerLanes", 1), len(case.get("errors", []))),
    ).fetchone()[0]
    assert bool(actual) == case["expect"], case["id"]
print(f"SQLite oracle: {len(cases['cases'])} cases passed")
