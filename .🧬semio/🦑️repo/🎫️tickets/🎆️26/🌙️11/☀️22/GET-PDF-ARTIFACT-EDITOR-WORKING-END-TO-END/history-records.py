"""🧮️ Counts the history records of stored document archives: every SPR frame, walked back from the end by its trailing length.

usage: history-records.py <dump.json: key -> base64 archive>
@see ../../../../../../../🧰️framework/🔨️modules/📡️replication/📐️format/🦀️.rs
"""
import base64
import collections
import hashlib
import json
import sys

HEADER = 32


def varint(data, at):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 127) << shift
        shift += 7
        if byte < 128:
            return value, at


def frames(history):
    at, kinds, sizes = len(history), collections.Counter(), []
    while at > HEADER:
        back = int.from_bytes(history[at - 4:at], "little")
        start = at - back
        assert 11 <= back and start >= HEADER, ("broken frame chain", at, back)
        _, kind_at = varint(history, start)
        kinds[history[kind_at]] += 1
        sizes.append((history[kind_at], back))
        at = start
    assert at == HEADER, ("frames do not meet the header", at)
    return kinds, sizes[::-1]


def summary(sizes):
    """📏️ Per record kind: how many, the first, last and largest size in bytes, and every tenth size in write order."""
    by_kind = collections.defaultdict(list)
    for kind, size in sizes:
        by_kind[kind].append(size)
    return {str(kind): {"count": len(held), "first": held[0], "last": held[-1], "max": max(held), "everyTenth": held[::max(1, len(held) // 10)], **({"all": held} if kind == 67 else {})} for kind, held in sorted(by_kind.items())}


found = {}
for key, encoded in json.load(open(sys.argv[1])).items():
    data = base64.b64decode(encoded)
    if "config" in key or not data or data[0] != 1:
        continue
    length, at = varint(data, 1)
    at += length
    length, at = varint(data, at)
    history = data[at:at + length]
    kinds, sizes = frames(history)
    found[key.replace("\x00", " ")[-44:]] = {"archiveBytes": len(data), "sha256": hashlib.sha256(data).hexdigest()[:16], "historyBytes": length, "records": sum(kinds.values()), "kinds": {str(kind): count for kind, count in sorted(kinds.items())}, "sizes": summary(sizes)}
print(json.dumps(found))
