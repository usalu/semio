"""💾 Independent model of the component storage gate.

Reads a JSON list of cases on stdin (`kind` selects the law) and answers each with the verdict of the model: a running pass is
charged its prediction less what it already wrote (never negative), a pass is admitted when the free bytes less every charge hold
its prediction and the reserve, the image grows only while no pass runs, only when the host stays at or above its reserve after
holding the whole larger envelope, a batch's prediction takes only the units no earlier batch of its lane accounted, and a ledger of at least two measurements replaces the
computed footprint only when its type-7 quantile is larger, an unmeasured unit is estimated by the median of its kind and a short pass is admitted by growing the image. A unit an earlier attempt finished is credited only under the same lane, source snapshot and toolchain with every recorded output file present at its recorded size and modification time, once per key and path, at most its charge. It shares no code with the TypeScript implementation.
"""
import json
import math
import sys


def gate(c):
    charged = sum(max(0, r["predicted"] - r["written"]) for r in c["running"])
    free = c["headroom"] - charged
    needed = c["predicted"] + c["reserve"]
    return {"admitted": free >= needed, "neededBytes": needed, "chargedBytes": charged, "freeBytes": free, "shortBytes": max(0, needed - free)}


def quantile(values, q):
    s = sorted(values)
    h = (len(s) - 1) * q
    lo = math.floor(h)
    hi = min(lo + 1, len(s) - 1)
    return s[lo] + (h - lo) * (s[hi] - s[lo])


def learned(c):
    rows = c["rows"]
    if rows is not None and len(rows) >= 2:
        predicted = math.ceil(quantile(rows, 0.9))
        if predicted > c["bytes"]:
            return {"bytes": predicted, "measured": True}
    return {"bytes": c["bytes"], "measured": c["measured"]}


def additions(c):
    present = set(c["present"])
    added = [i for i in c["identities"] if i not in present]
    return {"added": sorted(added), "present": sorted(present | set(c["identities"]))}


def estimate(c):
    return {"median": math.ceil(quantile(c["pool"], 0.5)), "p95": math.ceil(quantile(c["pool"], 0.95))}


def mount(c):
    return min([c["rootBytes"], c["hostBytes"]] + [r["available"] for r in c["mounts"] if r["device"] != c["rootDevice"]])


def same_context(a, b):
    return all(a[k] == b[k] for k in ("lane", "source", "toolchain"))


def retained(c):
    cur, att = c["current"], c["attempt"]
    if att is None or not all(cur[k] for k in ("lane", "source", "toolchain")) or not same_context(cur, att):
        return 0
    owners = {}
    for index, unit in enumerate(att["units"]):
        for file in unit["files"]:
            owners.setdefault(file["path"], []).append(index)
    total = 0
    for charge in c["charges"]:
        if [x["key"] for x in c["charges"]].count(charge["key"]) != 1:
            continue
        matches = [u for u in att["units"] if u["key"] == charge["key"]]
        if len(matches) != 1 or not matches[0]["files"]:
            continue
        proven = True
        for file in matches[0]["files"]:
            seen = c["observed"].get(file["path"])
            if len(owners[file["path"]]) != 1 or seen is None or seen["size"] != file["size"] or seen["modifiedNs"] != file["modifiedNs"]:
                proven = False
        if proven:
            total += min(max(0, charge["bytes"]), sum(file["size"] for file in matches[0]["files"]))
    return total


def merge(c):
    prior, nxt = c["prior"], c["next"]
    if prior is None or not same_context(prior, nxt):
        return nxt
    again = {u["key"] for u in nxt["units"]}
    return {**nxt, "units": [u for u in prior["units"] if u["key"] not in again] + nxt["units"]}


def batch(c):
    credit = min(c["bytes"], retained(c))
    return {"bytes": c["bytes"] - credit, "credit": credit}


LAWS = {"batch": batch, "mount": mount, "estimate": estimate, "gate": gate, "learned": learned, "additions": additions, "retained": retained, "merge": merge}
print(json.dumps([LAWS[c["kind"]](c) for c in json.load(sys.stdin)]))
