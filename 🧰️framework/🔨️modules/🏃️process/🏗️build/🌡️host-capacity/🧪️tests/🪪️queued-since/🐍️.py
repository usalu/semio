"""Independent reading of the line of a gate that carries `queuedSinceMs`, written from the documented rule and not from the TypeScript: a request that carries the time it first queued takes its place in the line at that time (never more than the protocol maximum before it arrived, never after it arrived); everything else queues when it arrives; the line is served by that time, then by arrival. usage: python 🐍️.py <vectors.json>; prints the admission order as JSON."""
import json
import sys

vectors = json.load(open(sys.argv[1], encoding="utf8"))
maximum = vectors["maximumMilliseconds"]


def queued_at(row):
    ago = min(max(row.get("sinceAgoMs", 0), 0), maximum)
    return row["arriveMs"] - ago


line = sorted(vectors["arrivals"], key=lambda row: (queued_at(row), row["arriveMs"]))
print(json.dumps({"order": [row["id"] for row in line], "queuedAt": {row["id"]: queued_at(row) for row in line}}))
