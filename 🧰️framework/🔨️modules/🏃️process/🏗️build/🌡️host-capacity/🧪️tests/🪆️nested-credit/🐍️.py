"""Independent oracle (standard library only) of the nested credit: reads cases from stdin, each a list of grants (id, reserved, observed, retain, lent) with the ids of the enclosing ones and the need of the nested request, and prints per case the reservation of every grant after the unused part of the enclosing retained grants was handed to the nested request, in order, up to the need and never below what a tree measurably holds."""
import json
import sys


def credit(case):
    left = max(0, case["need"])
    out = {}
    for g in case["grants"]:
        out[g["id"]] = g["reserved"]
    for gid in case["ancestors"]:
        g = next(x for x in case["grants"] if x["id"] == gid)
        if not g.get("retain") or g.get("lent") or g.get("observed") is None:
            continue
        give = min(left, max(0, g["reserved"] - g["observed"]))
        out[gid] -= give
        left -= give
    return [out[g["id"]] for g in case["grants"]]


print(json.dumps([credit(c) for c in json.load(sys.stdin)]))
