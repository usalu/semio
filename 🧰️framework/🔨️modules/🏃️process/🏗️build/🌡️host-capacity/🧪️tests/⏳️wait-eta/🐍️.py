"""Independent model of the wait estimate: each grant ends at admission + expected (or the assumed duration) stretched by the backfill margin; a grant past its end is assumed to end one assumed duration from now; a request that is short of memory starts when the cumulated megabytes of the grants, in the order of their ends, reach what it is short of. Reads the shipped policy and the fixture, prints one JSON list."""
import json, math, os
here = os.path.dirname(os.path.abspath(__file__))
policy = json.load(open(os.path.join(here, "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"), encoding="utf8"))["hostCapacity"]["wait"]
fixture = json.load(open(os.path.join(here, "🧫️fixtures.json"), encoding="utf8"))
now = fixture["nowMs"]
margin = policy.get("backfillMarginBasisPoints", 0)
assumed = policy["backfillAssumedMilliseconds"]

def stretched(start, duration):
    return start + math.ceil(duration * (10000 + margin) / 10000)

ends = []
for grant in fixture["grants"]:
    end = stretched(grant["admittedAtMs"], grant.get("expectedMilliseconds", assumed))
    if end <= now:
        end = stretched(now, assumed)
    ends.append((end, grant["id"], grant))
ends.sort(key=lambda row: (row[0], row[1]))

def answer(case):
    short = max(0, case["need"] - (case["headroom"] - sum(case.get("aheadMegabytes", []))))
    if case["reason"].startswith("pressure"):
        return {"eta": None, "basis": "host", "by": None}
    if case["reason"] == "load":
        row = next((row for row in ends if row[2]["cpu"] > 0), None)
    else:
        total, row = 0, None
        for candidate in ends:
            total += candidate[2]["observedMegabytes"]
            if total >= short:
                row = candidate
                break
    if row is None:
        return {"eta": None, "basis": "unknown", "by": None}
    return {"eta": row[0] - now, "basis": "grant-ends", "by": row[1]}

print(json.dumps([answer(case) for case in fixture["cases"]]))
