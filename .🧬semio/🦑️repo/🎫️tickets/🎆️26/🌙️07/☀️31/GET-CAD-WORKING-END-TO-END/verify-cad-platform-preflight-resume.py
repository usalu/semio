"""🧪 Verify fleet preflight resume against neutral cases and SQLite."""

import json
from pathlib import Path
import runpy
import sqlite3

ticket = Path(__file__).parent
decide = runpy.run_path(str(ticket / "run-cad-platform-when-ready.py"))["resume_decision"]
database = sqlite3.connect(":memory:")
cases = json.loads((ticket / "cad-platform-preflight-resume.json").read_text())
for case in cases:
    rows = json.dumps(case["history"])
    expected, = database.execute(
        """
        WITH events AS (SELECT key, value FROM json_each(?))
        SELECT CASE
          WHEN (SELECT count(*) FROM events WHERE value LIKE 'Fleet preflight exited %') = 1
            AND (SELECT value FROM events ORDER BY key DESC LIMIT 1) = 'Fleet preflight exited 0' THEN 'skip'
          WHEN NOT EXISTS (SELECT 1 FROM events WHERE value LIKE 'Worker reports ready at digest %' OR value LIKE 'Fleet preflight exited %')
            AND (SELECT value FROM events ORDER BY key DESC LIMIT 1) = 'Readiness wait ended before a test was submitted' THEN 'retry'
          ELSE 'refuse'
        END
        """,
        (rows,),
    ).fetchone()
    assert decide("\n".join(case["history"])) == expected == case["decision"], case
print(f"{len(cases)} resume decisions match SQLite")
