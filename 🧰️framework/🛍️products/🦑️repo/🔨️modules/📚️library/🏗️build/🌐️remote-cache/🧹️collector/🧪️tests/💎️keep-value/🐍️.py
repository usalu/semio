"""💎️ Independent model of the keep value and of the blob plan that uses it: the weight (reused or not) shifted by the scale bits, halved once per half life without a read (at most the maximum), divided by the bytes (at least 1), reduced to its bit length; the plan takes unguarded entries with blobs, entries below the minimum age last, then the lowest tier, the lowest keep value, the least recently read, then the key, until the referenced bytes are at most nine tenths of the bound. Reads {"policy", "cases", "plans"} from stdin and writes {"values", "plans"}.
Der unabhängige Rechner des Erhaltungswerts und des Blob-Plans."""
import json
import sys


def keep_value(policy, case):
    halvings = min(policy["maximumHalvings"], max(0, case["idleMilliseconds"]) // (policy["halfLifeSeconds"] * 1000))
    weight = policy["reusedWeight"] if case["reused"] else policy["unreusedWeight"]
    density = ((weight << policy["scaleBits"]) >> halvings) // max(1, case["bytes"])
    return density.bit_length()


def plan(request):
    rows, sizes, bound = request["rows"], request["sizes"], request["bound"]
    holders = {}
    for row in rows:
        for blob in set(row["refs"]):
            holders[blob] = holders.get(blob, 0) + 1
    before = sum(sizes[blob] for blob in holders)
    if before <= bound:
        return {"keys": [], "after": before}
    target = bound * 9 // 10
    free = [row for row in rows if not row["guarded"] and row["refs"]]
    free.sort(key=lambda row: (row["young"], row["tier"], row.get("value", 0), row["accessed"], row["key"]))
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
    return {"keys": keys, "after": after}


request = json.load(sys.stdin)
json.dump({"values": [keep_value(request["policy"], case) for case in request["cases"]], "plans": [plan(item) for item in request["plans"]]}, sys.stdout)
