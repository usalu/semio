"""⏭️ SQLite decisions for ordered Find navigation against a partial scan."""
import json
import sqlite3
import sys
from pathlib import Path

cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))["cases"]
with sqlite3.connect(":memory:") as database:
    for case in cases:
        state, index = database.execute(
            """
            WITH params AS (
                SELECT ? current_scope, ? intent_scope, ? current_epoch, ? intent_epoch,
                       ? hits, ? active, ? complete, ? forward
            ), known AS (
                SELECT *, CASE WHEN active < hits THEN active END selected FROM params
            ), adjacent AS (
                SELECT *, CASE WHEN forward = 1 THEN coalesce(selected + 1, 0)
                               ELSE coalesce(selected - 1, -1) END candidate
                FROM known
            )
            SELECT CASE WHEN current_scope != intent_scope OR current_epoch != intent_epoch THEN 'retired'
                        WHEN candidate >= 0 AND candidate < hits THEN 'selected'
                        WHEN complete = 0 THEN 'waiting'
                        WHEN hits = 0 THEN 'empty'
                        ELSE 'selected' END,
                   CASE WHEN current_scope != intent_scope OR current_epoch != intent_epoch THEN NULL
                        WHEN candidate >= 0 AND candidate < hits THEN candidate
                        WHEN complete = 0 OR hits = 0 THEN NULL
                        WHEN forward = 1 THEN 0
                        ELSE hits - 1 END
            FROM adjacent
            """,
            [case[k] for k in ("currentScope", "intentScope", "currentEpoch", "intentEpoch", "count", "active", "complete", "forward")],
        ).fetchone()
        assert dict(state=state, index=index) == case["expected"], case["name"]
print(f"Independent SQLite matched {len(cases)} bounded Find steps")
