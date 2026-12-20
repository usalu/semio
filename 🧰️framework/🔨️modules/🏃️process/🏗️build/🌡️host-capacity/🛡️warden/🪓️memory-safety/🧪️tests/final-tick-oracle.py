"""🐍️ Independently checks the final Warden overlay and hysteresis vectors."""
import json
from pathlib import Path
import sqlite3

folder = Path(__file__).parent
fixture = json.loads((folder / "final-tick.json").read_text(encoding="utf-8"))
policy = json.loads((folder.parent.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))
tight = policy["definitions"]["Policy"]["const"]["tightMilliseconds"]
db = sqlite3.connect(":memory:")
cursor = db.cursor()
checked = 0
for sequence in fixture["sequences"]:
    calm = sequence["priorCalmMilliseconds"]
    for row in sequence["ticks"]:
        base = fixture["base"] | row["priorDecision"]
        safety = fixture["law"] | row.get("safety", {})
        depth = safety["depth"]
        level, hold, trigger, calm = cursor.execute(
            """
            SELECT CASE WHEN :depth=2 THEN 'danger' WHEN :depth=1 AND :level='calm' THEN 'guard' ELSE :level END,
                   :hold OR :depth>0,
                   CASE WHEN :depth>0 AND (:depth=2 OR :level='calm' OR :raised='grant') THEN :raised ELSE :trigger END,
                   CASE WHEN :ticks=0 THEN 0 ELSE :old+:interval END
            """,
            dict(depth=depth, level=base["level"], hold=base["hold"], raised=safety["trigger"], trigger=base["trigger"],
                 ticks=base["calmTicks"], old=calm, interval=row.get("intervalMilliseconds", tight)),
        ).fetchone()
        terminated = {}
        if depth:
            terminated.update((item["id"], item["trigger"]) for item in safety["terminate"])
        sheltered = {
            subject["id"]
            for subject in row.get("subjects", [])
            if subject.get("interactiveService")
            or subject.get("service") and not (
                subject.get("underService") and max(subject.get(key) or 0 for key in
                    ("megabytes", "nonresidentMegabytes", "stoppedFootprintMegabytes")) >= safety["underServiceMinimumMegabytes"]
            )
        }
        active = safety if depth else fixture["law"]
        original = [
            entry for entry in base["actions"]
            if entry["id"] not in terminated and entry["id"] not in active["suspend"]
            and not (depth == 2 and (terminated or active["inFlightMegabytes"])
                     and entry["action"] == "cancel" and entry["reason"] == "danger")
            and not (active["suspendBlocked"] and entry["action"] == "suspend")
            and not (active["resumeBlocked"] and entry["action"] == "resume" and entry["id"] not in sheltered)
        ]
        added_pauses = [dict(action="suspend", id=target, reason="danger") for target in active["suspend"]]
        added_cancels = [
            dict(action="cancel", id=target["id"], reason="guard" if target["trigger"] == "grant" else "danger")
            for target in active["terminate"]
        ]
        actual = dict(level=level, hold=bool(hold), trigger=trigger, actions=original+added_pauses+added_cancels,
                      terminated=[list(pair) for pair in terminated.items()], calmMilliseconds=calm)
        if actual != row["expected"]:
            raise AssertionError((sequence["name"], actual, row["expected"]))
        checked += 1
print(json.dumps({"verifiedTicks": checked}))
