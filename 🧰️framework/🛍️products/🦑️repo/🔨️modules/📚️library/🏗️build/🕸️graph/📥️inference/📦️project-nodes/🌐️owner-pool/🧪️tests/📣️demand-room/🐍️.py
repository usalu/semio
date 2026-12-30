"""📣️ Independent reading: stdin is {"policy", "cases"}, stdout the megabytes per case."""
import json
import sys

given = json.load(sys.stdin)
policy = given["policy"]


def room(row):
    floor = max(policy["floorMinimumMegabytes"], min(policy["floorMaximumMegabytes"], row["totalMegabytes"] * policy["floorShareBasisPoints"] // 10000))
    return policy["namedOperationMegabytes" if row.get("named") else "remoteUnitMegabytes"] + max(0, row["gateFloorMegabytes"] + row["chargeMegabytes"] - floor)


json.dump([room(row) for row in given["cases"]], sys.stdout)
