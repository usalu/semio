"""🧮️ Independent model of the miss classes of action results: a lookup of a stored entry whose blob is there is a hit; a stored entry that lost its blob is a `stale` miss and is removed; a removed key is `evicted` while the run that removed it lives; every other miss is `new`. Stored entries and counts survive a restart, `session` starts at zero. Reads {"runs"} from stdin and writes {"runs": [{"reasons", "session", "total"}]}, the reason of every lookup in order (null for a hit).
Der unabhängige Rechner der Fehlschlag-Klassen."""
import json
import sys

request = json.load(sys.stdin)
stored = {}
total = {}
out = []
for run in request["runs"]:
    removed = set()
    session = {"misses": 0, "stale": 0, "miss-new": 0, "miss-evicted": 0, "miss-stale": 0}
    reasons = []
    for step in run:
        op, key = step["op"], step["key"]
        if op == "store":
            stored[key] = True
            removed.discard(key)
        elif op == "loseBlob":
            stored[key] = False
        elif op == "drop":
            del stored[key]
            removed.add(key)
        elif stored.get(key):
            reasons.append(None)
        else:
            if key in stored:
                reason = "stale"
                del stored[key]
                removed.add(key)
                session["stale"] += 1
            else:
                reason = "evicted" if key in removed else "new"
            reasons.append(reason)
            session["misses"] += 1
            session["miss-" + reason] += 1
    for name, count in session.items():
        total[name] = total.get(name, 0) + count
    out.append({"reasons": reasons, "session": session, "total": dict(total)})
json.dump({"runs": out}, sys.stdout)
