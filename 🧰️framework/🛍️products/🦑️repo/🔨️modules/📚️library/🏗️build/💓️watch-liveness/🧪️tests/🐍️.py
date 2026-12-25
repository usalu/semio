"""🐤️ Independent oracle of the watch liveness timeline: a canary stream that a death silences until it is opened again."""
import json
import sys


def timeline(policy, row):
    opened, source, resubscribed = 0, None, []

    def start(now):
        return {"state": "unknown", "misses": 0, "sent": None, "next": now, "seen": None}

    source = start(0)
    for now in range(policy["tickMs"], row["endMs"] + 1, policy["tickMs"]):
        if source["sent"] is not None:
            if source["seen"] is not None and source["seen"] >= source["sent"]:
                source.update(state="live", misses=0, sent=None)
            elif now - source["sent"] >= policy["graceMs"]:
                source["misses"] += 1
                source["sent"] = None
                if source["misses"] >= policy["deadMisses"]:
                    source["state"] = "dead"
        if source["state"] == "dead":
            resubscribed.append(now)
            opened, source = now, start(now)
            continue
        if source["sent"] is None and now >= source["next"]:
            source["sent"] = now
            source["next"] = now + policy["liveEveryMs" if source["state"] == "live" else "provingEveryMs"]
            if not any(opened <= death <= now for death in row["deaths"]):
                source["seen"] = now
    return resubscribed


with open(sys.argv[1], encoding="utf-8") as file:
    fixture = json.load(file)
for row in fixture["rows"]:
    print(json.dumps([row["name"], timeline(fixture["policy"], row)], separators=(",", ":")))
