import datetime
import glob
import hashlib
import json
import os
import sys

store, worktree, origin = sys.argv[1], sys.argv[2], sys.argv[3]


def clock(hlc):
    milliseconds, counter, writer = hlc.split("-", 2)
    return int(milliseconds), int(counter), writer


def events(pattern):
    for segment in sorted(glob.glob(os.path.join(store, "v1/origins", pattern, "segments/*.jsonl"))):
        with open(segment, "rb") as source:
            for line in source:
                if line.endswith(b"\n"):
                    yield json.loads(line)


mine = [event for event in events(origin) if not event["path"].startswith(".git/")]
paths = {event["path"] for event in mine}
history = {path: [] for path in paths}
for event in events("*"):
    if event["path"] in history:
        history[event["path"]].append(event)

verdicts = {}
for path, rows in history.items():
    rows.sort(key=lambda row: clock(row["hlc"]))
    own = [row for row in rows if clock(row["hlc"])[2] == origin]
    first, newest = own[0], rows[-1]
    before = [row for row in rows if clock(row["hlc"]) < clock(first["hlc"]) and clock(row["hlc"])[2] != origin]
    previous = before[-1] if before else None
    if previous is None:
        kind = "no earlier event"
    elif previous["operation"] == "delete":
        kind = "recreated a path deleted before"
    elif previous.get("sha256") == first.get("sha256"):
        kind = "same bytes as before"
    elif any(row.get("sha256") == first.get("sha256") for row in before):
        kind = "REVERTED to older bytes"
    else:
        kind = "new bytes"
    later = "superseded" if clock(newest["hlc"])[2] != origin else "still ours"
    target = os.path.join(worktree, path)
    disk = "missing"
    if os.path.isfile(target):
        with open(target, "rb") as source:
            digest = hashlib.sha256(source.read()).hexdigest()
        disk = "disk=fleet" if digest == newest.get("sha256") else "disk!=fleet"
    verdicts.setdefault((kind, later, disk), []).append((path, previous, first, newest))

for key, rows in sorted(verdicts.items()):
    print(len(rows), " / ".join(key))
    for path, previous, first, newest in rows[:6]:
        def tell(row):
            if row is None:
                return "-"
            milliseconds, _, writer = clock(row["hlc"])
            stamp = datetime.datetime.fromtimestamp(milliseconds / 1000, datetime.timezone.utc).strftime("%d %H:%M:%S")
            return f"{row['operation']} {str(row.get('sha256'))[:8]} {writer} {stamp}"
        print("   ", path[-90:])
        print("      before:", tell(previous), "| ours:", tell(first), "| newest:", tell(newest))
