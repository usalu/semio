"""snapshot-pair.py: does an older snapshot plus the journals between the two give the newer snapshot? Greatest clock wins per path. Reads only, keeps hashes instead of texts.

usage: python3 -I snapshot-pair.py <older.json> <newer.json>
"""
import collections
import hashlib
import json
import mmap
import os
import re
import sys
import time

STORE = "/Users/Shared/semio-store/v1/"
ROW = re.compile(rb'"((?:[^"\\]|\\.)*)":(\{"hlc":"[^"]+","operation":"(?:put|delete|link)"[^{}]*\})')


def short(text):
    return hashlib.blake2b(text.encode("utf8", "surrogatepass"), digest_size=8).digest()


def value(row):
    kind = row["operation"]
    return short("|".join([kind, *([row["sha256"], str(row["bytes"]), str(row["executable"])] if kind == "put" else [row["target"]] if kind == "link" else [])]))


def rows(file):
    with open(file, "rb") as source, mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as data:
        for hit in ROW.finditer(data):
            row = json.loads(hit[2])
            yield json.loads(b'"' + hit[1] + b'"'), row["hlc"], row


def cursors(file):
    with open(file, "rb") as source:
        source.seek(-8192, 2)
        tail = source.read()
    return json.loads(tail[tail.rindex(b'"cursors":') + 10:-1].rstrip(b"\n}") + b"}}")


begun, (older, newer) = time.time(), sys.argv[1:3]
state = {short(path): (hlc, value(row)) for path, hlc, row in rows(older)}
print(f"{time.time() - begun:.0f} s: older snapshot, {len(state)} paths", flush=True)
start, end, events, kinds = cursors(older), cursors(newer), 0, collections.Counter()
for origin, last in end.items():
    first = start.get(origin, {"segment": 0, "bytes": 0})
    for number in range(first["segment"], last["segment"] + 1):
        with open(f"{STORE}origins/{origin}/segments/{number:012d}.jsonl", "rb") as source:
            source.seek(first["bytes"] if number == first["segment"] else 0)
            stop = last["bytes"] if number == last["segment"] else 1 << 62
            while source.tell() < stop and (line := source.readline()):
                row = json.loads(line)
                kinds[row.get("operation")] += 1
                if row.get("operation") in ("put", "delete", "link"):
                    events += 1
                    key = short(row["path"])
                    if key not in state or row["hlc"] > state[key][0]:
                        state[key] = (row["hlc"], value(row))
print(f"{time.time() - begun:.0f} s: {events} journal rows applied, {len(state)} paths; {dict(kinds)}", flush=True)
same, different, extra, samples = 0, collections.Counter(), 0, []
for path, hlc, row in rows(newer):
    mine = state.pop(short(path), None)
    if mine == (hlc, value(row)):
        same += 1
    else:
        reason = "only in the newer snapshot" if mine is None else "other content" if mine[1] != value(row) else "same content, other clock"
        different[reason] += 1
        if len(samples) < 12:
            samples.append((reason, path[-90:], hlc, mine and mine[0]))
print(f"{time.time() - begun:.0f} s: {same} paths equal, differences {dict(different)}, only in the replay {len(state)}")
print(*samples, sep="\n")
