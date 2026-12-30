"""🧮️ Evaluate monotonic pane-local utility requests using SQLite window functions."""
import json
from pathlib import Path
import sqlite3

fixture = json.loads(Path(
    "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/"
    "🎯️requested-utility/pane-requests.json"
).read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE snapshots (step INTEGER, pane TEXT, revision INTEGER, utility TEXT)")
    for step, event in enumerate(fixture["events"]):
        snapshot = event["snapshot"]
        if snapshot is None:
            continue
        pane = fixture[event["scope"]]
        request = snapshot.get(pane, {}).get("requestedUtility", {})
        db.execute("INSERT INTO snapshots VALUES (?, ?, ?, ?)", (step, pane, request.get("revision", 0), request.get("utility")))
    changes = {step: (pane, utility) for step, pane, utility in db.execute("""
        WITH observed AS (
            SELECT *, MAX(revision) OVER (
                PARTITION BY pane ORDER BY step ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING
            ) AS prior
            FROM snapshots
        )
        SELECT step, pane, utility FROM observed WHERE revision > prior AND utility IS NOT NULL
    """)}
    active = {}
    for step, event in enumerate(fixture["events"]):
        if step in changes:
            pane, utility = changes[step]
            if utility:
                active[pane] = utility
            else:
                active.pop(pane, None)
        assert active == event["active"], event
print(f"{len(fixture['events'])} detached/primary request snapshots matched SQLite")
