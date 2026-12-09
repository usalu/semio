import collections
import glob
import json
import os
import sys

quarantine, store = sys.argv[1], sys.argv[2]


def clock(hlc):
    milliseconds, counter, origin = hlc.split("-", 2)
    return int(milliseconds), int(counter), origin


held = {}
with open(quarantine, encoding="utf-8") as source:
    for line in source:
        event = json.loads(line)
        held[event["path"]] = clock(event["hlc"])
oldest = min(held.values())
latest = {path: (stamp, "delete", "quarantined") for path, stamp in held.items()}
for segment in sorted(glob.glob(os.path.join(store, "v1/origins/*/segments/*.jsonl"))):
    if os.path.getmtime(segment) * 1000 < oldest[0] - 3_600_000:
        continue
    with open(segment, "rb") as source:
        for line in source:
            if not line.endswith(b"\n"):
                continue
            event = json.loads(line)
            path = event.get("path")
            if path in latest:
                stamp = clock(event["hlc"])
                if stamp > latest[path][0]:
                    latest[path] = (stamp, event["operation"], "newer")
outcome = collections.Counter(f"{operation} ({kind})" for _, operation, kind in latest.values())
print("paths", len(latest), dict(outcome))
gone = [path for path, (_, operation, _) in latest.items() if operation == "delete"]
print("stay deleted in the fleet:", len(gone))
top = collections.Counter("/".join(path.split("/")[:3]) for path in gone)
for name, count in top.most_common(8):
    print(f"  {count:6d} {name}")
print("still present here:", sum(os.path.lexists(path) for path in gone))
