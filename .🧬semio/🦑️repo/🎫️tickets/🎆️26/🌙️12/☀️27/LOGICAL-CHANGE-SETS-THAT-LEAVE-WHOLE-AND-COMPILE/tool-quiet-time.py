"""tool-quiet-time.py: replays the puts of the last days on files the repo tools are built from and counts how many bundles, so rebuilds, each quiet time would have left. Reads only.

usage: python3 -I tool-quiet-time.py [days]
"""
import glob
import json
import os
import statistics
import sys
import time

os.chdir("/Users/ueli/Documents/semio")
days, reach = float(sys.argv[1]) if len(sys.argv) > 1 else 3, set()
for pointer in glob.glob(".🧬semio/🦑️repo/⚡️cache/implementation/*/current.json"):
    digest = json.load(open(pointer))["digest"]
    reach |= {row["path"] for row in json.load(open(os.path.join(os.path.dirname(pointer), digest + ".json")))["files"]}
since, puts = time.time() - days * 86400, []
for file in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if os.path.getmtime(file) < since:
        continue
    for line in open(file, encoding="utf8", errors="replace"):
        event = json.loads(line)
        if event.get("path") in reach and event.get("operation") in ("put", "delete") and int(event["hlc"][:13]) / 1000 > since:
            puts.append((int(event["hlc"][:13]) / 1000, file.split("/")[-3]))
puts.sort()
print(f"{len(reach)} files reach the tools; {len(puts)} puts in {days:g} days, {sum(origin == 'g1-server' for _, origin in puts)} of them by the hub")


def bundles(rows, quiet, most):
    count, waits, first, last = 0, [], None, None
    waiting = []
    for at, _ in rows + [(float("inf"), "")]:
        if waiting:
            leave = min(last + quiet, first + most)
            if at > leave:
                count += 1
                waits += [leave - put for put in waiting]
                waiting = []
        if at == float("inf"):
            break
        if not waiting:
            first = at
        waiting.append(at)
        last = at
    return count, waits


for name, split in (("all machines as one stream (upper bound for waiting together)", False), ("each machine for itself (what an author's machine can do)", True)):
    print("\n" + name + "\nquiet  most | bundles a day | wait: median, 90 %, longest (min)")
    for quiet, most in ((0, 0), (60, 300), (120, 600), (300, 900), (300, 1800), (600, 1800), (900, 3600), (1800, 5400), (3600, 7200)):
        groups = [[row for row in puts if row[1] == origin] for origin in {origin for _, origin in puts}] if split else [puts]
        results = [bundles(rows, quiet, most) for rows in groups]
        waits = sorted(wait for _, rows in results for wait in rows)
        print(f"{quiet / 60:4.0f} {most / 60:5.0f}  | {sum(count for count, _ in results) / days:8.1f}      | {statistics.median(waits) / 60:5.1f} {waits[int(len(waits) * .9)] / 60:6.1f} {waits[-1] / 60:6.1f}")

print("\nshared departure times by the clock, ready after 60 s of quiet on the author's machine\nevery | bundles a day | wait: median, 90 %, longest (min)")
for step in (900, 1800, 3600, 7200, 14400):
    slots, waits = set(), []
    for at, _ in puts:
        leave = (int(at + 60) // step + 1) * step
        slots.add(leave)
        waits.append(leave - at)
    waits.sort()
    print(f"{step / 60:4.0f}  | {len(slots) / days:8.1f}      | {statistics.median(waits) / 60:5.1f} {waits[int(len(waits) * .9)] / 60:6.1f} {waits[-1] / 60:6.1f}")
