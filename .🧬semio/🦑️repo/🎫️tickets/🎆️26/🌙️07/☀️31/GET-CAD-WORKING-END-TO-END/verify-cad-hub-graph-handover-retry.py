"""🧪 Verify guarded Hub retry decisions with a neutral fixture and SQLite."""

import json
from pathlib import Path
import runpy
import sqlite3

ticket = Path(__file__).parent
decide = runpy.run_path(str(ticket / "watch-cad-hub-after-graph-handover.py"))["retry_decision"]
database = sqlite3.connect(":memory:")
cases = json.loads((ticket / "cad-hub-graph-handover-retry.json").read_text())
for row in cases:
    values = tuple(row[key] for key in ("live", "exit", "planning", "executed"))
    expected, = database.execute(
        """
        WITH state(live, code, planning, executed) AS (VALUES (?, ?, ?, ?))
        SELECT CASE
          WHEN live OR code IS NULL THEN 'wait'
          WHEN code = 0 AND executed THEN 'complete'
          WHEN code BETWEEN 1 AND 123 AND planning AND NOT executed THEN 'retry'
          ELSE 'refuse'
        END FROM state
        """,
        values,
    ).fetchone()
    assert decide(*values) == expected == row["decision"], row
print(f"{len(cases)} retry decisions match SQLite")

wire = runpy.run_path(str(ticket / "watch-cad-hub-after-graph-handover.py"))["GRAPH_FAILURE"]
for row in json.loads((ticket / "cad-hub-graph-handover-wire.json").read_text()):
    assert bool(wire.search(row["text"])) == row["planning"], row
print("graph refusal wire cases passed")

probe = runpy.run_path(str(ticket / "watch-cad-hub-after-graph-handover.py"))
post = "The graph service could not answer (lost: connection ended); look at `repo service host status` and try again\n RUN  v3.0"
assert decide(False, 1, bool(probe["GRAPH_FAILURE"].search(post)), bool(probe["TEST_STARTED"].search(post))) == "refuse"
print("post-start refusal passed")

for row in json.loads((ticket / "cad-hub-graph-handover-predecessors.json").read_text()):
    values = tuple(row[key] for key in ("live", "startMarked", "outputExists"))
    expected, = database.execute(
        """
        WITH state(live, marked, output) AS (VALUES (?, ?, ?))
        SELECT CASE WHEN live THEN 'wait'
          WHEN marked OR output THEN 'submitted'
          ELSE 'released'
        END FROM state
        """,
        values,
    ).fetchone()
    assert probe["prior_fallback_decision"](*values) == expected == row["decision"], row
print("five fallback ownership cases match SQLite")
