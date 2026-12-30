"""🧾️ Independent SQLite witness for the final-only component capture cases."""
import json
import sqlite3
import sys
from pathlib import Path

cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))["cases"]
with sqlite3.connect(":memory:") as database:
    for case in cases:
        answer, default_accepted = database.execute(
            """
            SELECT request = 'off' AND unit = 'off' AND receipt = request
                   AND cardinality = 1 AND dependency_profile = 1,
                   request IN ('build', 'map')
            FROM (SELECT ? request, ? unit, ? receipt, ? cardinality, ? dependency_profile)
            """,
            [case[k] for k in ("request", "unit", "receipt", "unitCount", "thinDependencyProfile")],
        ).fetchone()
        assert bool(answer) == case["expected"], case["name"]
        assert bool(default_accepted) == (case["request"] in {"build", "map"}), case["name"]
print(f"Independent SQLite matched {len(cases)} final-only capture cases")
