"""🔢️ Independent model of the version rule: per slot rank the entries (current first, then latest stored), keep `versionsPerSlot`, count the superseded entries, the blobs only they reference with their bytes, the superseded entries read again after the displacing entry was stored and within the recent window, and the slots where the entry written last is not kept first. Reads {"cases":[{"versionsPerSlot","now","recent","sizes":{ref:size},"rows":[{slot,storedAt,accessed,current,refs}]}]} and writes {"reports":[...]}.
Der unabhängige Rechner der Versionsregel."""
import json
import sys


def judge(case):
    keep = max(1, int(case["versionsPerSlot"]))
    slots = {}
    for row in case["rows"]:
        slots.setdefault(row["slot"], []).append(row)
    kept_refs, superseded_rows = set(), []
    out = {"versionsPerSlot": keep, "atMs": case["now"], "slots": len(slots), "withHistory": 0, "kept": 0, "superseded": 0, "supersededBlobs": 0, "supersededBytes": 0, "unmeasuredBlobs": 0, "requestedAgain": 0, "laggingWrites": 0}
    for rows in slots.values():
        if len(rows) > 1:
            out["withHistory"] += 1
        ranked = sorted(rows, key=lambda r: (not r["current"], -r["storedAt"]))
        newest = max(rows, key=lambda r: r["storedAt"])
        if len(rows) > 1 and ranked[0] is not newest and newest["storedAt"] > ranked[0]["storedAt"]:
            out["laggingWrites"] += 1
        top, rest = ranked[:keep], ranked[keep:]
        displaced = top[-1]["storedAt"]
        out["kept"] += len(top)
        out["superseded"] += len(rest)
        for r in top:
            kept_refs.update(r["refs"])
        for r in rest:
            if r["accessed"] > max(r["storedAt"], displaced) and r["accessed"] > case["now"] - case["recent"]:
                out["requestedAgain"] += 1
            superseded_rows.append(r)
    only = set()
    for r in superseded_rows:
        for ref in r["refs"]:
            if ref in kept_refs or ref in only:
                continue
            only.add(ref)
            size = case["sizes"][str(ref)]
            if size < 0:
                out["unmeasuredBlobs"] += 1
            else:
                out["supersededBytes"] += size
    out["supersededBlobs"] = len(only)
    return out


json.dump({"reports": [judge(case) for case in json.load(sys.stdin)["cases"]]}, sys.stdout)
