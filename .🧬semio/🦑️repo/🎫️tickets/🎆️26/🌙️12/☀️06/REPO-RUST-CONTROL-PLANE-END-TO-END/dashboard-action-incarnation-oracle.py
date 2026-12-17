"""🎯 Derive the dashboard incarnation audit cases independently with SQLite."""
from pathlib import Path
import json
import sqlite3

fixture = json.loads(Path(__file__).with_name("dashboard-action-incarnation.json").read_text())
assert fixture["version"] == 1
with sqlite3.connect(":memory:") as db:
    for row in fixture["actions"]:
        old, result, target = db.execute("""
            with model as (
                select case when :subscribed is not null and :current is not null and (:live or :action = 'restart')
                            then :current end as legacy,
                       case when not :wire then 'invalid'
                            when :current is null or :picked != :current then 'stale_task'
                            when not :live and :action != 'restart' then 'not_running'
                            else 'accepted' end as guarded
            )
            select legacy, guarded, case when guarded = 'accepted' then :current end from model
        """, row).fetchone()
        assert (old, result, target) == (row["legacyMutates"], row["result"], row["guardedMutates"]), row["name"]
    for row in fixture["replies"]:
        result, = db.execute("""
            select case when :received is null or :request != :received then 'ignore' else :phase end
        """, row).fetchone()
        assert result == row["expected"], row["name"]
    replacements = sum(row["legacyMutates"] not in (None, row["picked"]) and row["result"] == "stale_task" for row in fixture["actions"])
    print(f"{len(fixture['actions'])} action cases; {len(fixture['replies'])} reply cases; {replacements} unguarded replacement mutations")
