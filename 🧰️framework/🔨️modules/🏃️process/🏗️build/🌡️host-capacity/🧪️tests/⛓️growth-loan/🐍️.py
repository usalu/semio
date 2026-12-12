import json
import math
import os

here = os.path.dirname(os.path.abspath(__file__))
fixture = json.load(open(os.path.join(here, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
path = os.environ.get("POLICY") or os.path.join(here, *[".."] * 6, "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json")
build = json.load(open(path, encoding="utf-8"))["hostCapacity"]
limit = build["wait"]["deadlockMilliseconds"] / 1000
idle = build["memory"]["idle"]
share = idle.get("releaseBasisPoints", idle["observedBasisPoints"])


def lent(case):
    if not case["growth"] or case["waitedSeconds"] < limit:
        return []
    out = []
    for at, row in enumerate(case["holders"]):
        low = row["lowSeconds"]
        if low is not None and low >= limit and row["observed"] * 10000 < row["reserved"] * share and math.ceil(row["observed"]) < row["reserved"]:
            out.append("holder%dxxxx" % at)
    return out


print(json.dumps([{"lent": lent(case)} for case in fixture["cases"]]))
