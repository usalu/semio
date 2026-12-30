"""🪢️ Evaluate current key matching and the required generation fence independently."""
from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name("held-media-claim-cases.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    for name, old_controller, controller, old_route, route, legacy, guarded in cases:
        previous, current = db.execute("""
            WITH held(id, controller, route, file) AS (VALUES (2, ?, ?, 'second.png')),
                 claim(id, controller, route) AS (VALUES (1, ?, ?))
            SELECT CASE WHEN held.controller=claim.controller AND held.route=claim.route THEN file END,
                   CASE WHEN held.controller=claim.controller AND held.route=claim.route AND held.id=claim.id THEN file END
            FROM held CROSS JOIN claim
        """, (controller, route, old_controller, old_route)).fetchone()
        assert (previous, current) == (legacy, guarded), name
print(f"{len(cases)} held-media claim cases passed with independent SQLite matching")
