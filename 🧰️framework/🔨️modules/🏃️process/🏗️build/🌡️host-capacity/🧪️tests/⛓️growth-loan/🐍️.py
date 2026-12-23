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


def waiting(run):
    low = run["lowSeconds"]
    return run["waitedSeconds"] >= limit and low is not None and low >= limit and run["observed"] * 10000 < run["reserved"] * share


def rivals(case):
    rows = sorted((run for run in case["runs"] if waiting(run)), key=lambda run: (run["priority"] != "top", -run["waitedSeconds"], run["id"]))
    winner = rows[0]["id"] if rows else None
    return [run["id"] for run in case["runs"] if waiting(run) and run["id"] != winner and math.ceil(run["observed"]) < run["reserved"]]


print(json.dumps([{"lent": lent(case)} for case in fixture["cases"]] + [{"lent": rivals(case)} for case in fixture["rivals"]]))
