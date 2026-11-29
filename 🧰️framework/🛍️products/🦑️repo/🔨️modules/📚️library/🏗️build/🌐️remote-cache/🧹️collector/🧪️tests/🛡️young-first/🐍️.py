"""🐍️ Independent model of the retention law of the blob bound: guarded entries are never taken, the rest goes entries below the minimum age last, then least valuable tier first, least recently read first, ties by key, until the referenced bytes are at most nine tenths of the bound; `blocked` when the bytes still exceed the bound afterwards. Reads a JSON list of requests from stdin, writes the list of answers to stdout."""
import json
import sys


def model(request):
    rows, sizes, bound, now, minimum = request["rows"], request["sizes"], request["bound"], request["now"], request["minimum"]
    holders = {}
    for row in rows:
        for blob in set(row["refs"]):
            holders[blob] = holders.get(blob, 0) + 1
    before = sum(sizes[blob] for blob in holders)
    if before <= bound:
        return {"keys": [], "after": before, "blocked": False}
    target = bound * 9 // 10
    free = [row for row in rows if not row["guarded"] and row["refs"]]
    free.sort(key=lambda row: (now - row["storedAt"] < minimum, row["tier"], row["accessed"], row["key"]))
    after, keys = before, []
    for row in free:
        if after <= target:
            break
        if all(sizes[blob] == 0 for blob in set(row["refs"])):
            continue
        for blob in set(row["refs"]):
            holders[blob] -= 1
            if holders[blob] == 0:
                after -= sizes[blob]
        keys.append(row["key"])
    return {"keys": keys, "after": after, "blocked": after > bound}


json.dump([model(request) for request in json.load(sys.stdin)], sys.stdout)
