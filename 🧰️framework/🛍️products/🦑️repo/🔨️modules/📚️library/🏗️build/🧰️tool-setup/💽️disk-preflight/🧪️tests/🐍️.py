import json, sys

request = json.load(sys.stdin)
policy = json.load(open(request["policy"], encoding="utf-8"))["definitions"]["Policy"]["const"]


def need(tool):
    peak = policy["peakMegabytes"].get(tool, policy["defaultPeakMegabytes"])
    return peak, peak + policy["reserveMegabytes"]


def swept(row):
    return row["name"].startswith(policy["temporary"]["prefix"]) and row["ageSeconds"] >= policy["temporary"]["staleSeconds"]


json.dump({
    "needs": [{"peak": need(row["tool"])[0], "needed": need(row["tool"])[1]} for row in request["needs"]],
    "checks": [row["availableMegabytes"] < need(row["tool"])[1] for row in request["checks"]],
    "areas": [swept(row) for row in request["areas"]],
}, sys.stdout)
