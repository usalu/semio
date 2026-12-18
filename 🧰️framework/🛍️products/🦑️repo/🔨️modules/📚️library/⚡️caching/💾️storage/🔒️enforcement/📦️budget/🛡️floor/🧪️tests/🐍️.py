"""Independent oracle of the host floor, budget admission, ENOSPC relief and lane admission: python3 -I oracle.py < fixtures.json > answers.json."""
import json
import sys


def floor(row):
    percent = -(-row["volumeBytes"] * row["volumePercent"] // 100)
    return max(row["minimumBytes"], min(row["maximumBytes"], percent))


def admission(row):
    if row["freeBytes"] - row["incomingBytes"] < row["floorBytes"]:
        return "floor"
    if row["meteredBytes"] + row["incomingBytes"] > row["budgetBytes"]:
        return "budget"
    return "admitted"


def relief(row):
    if row["outcome"] == "written":
        return "done"
    if row["outcome"] == "failed":
        return "throw"
    if row["attempt"] >= row["reliefAttempts"] or row["freedBytes"] <= 0:
        return "refuse"
    return "reclaim-retry"


def lane(row):
    if row["lanes"] >= row["maximumLanes"]:
        return "lanes"
    if row["accountedBytes"] + row["captureBytes"] > row["maximumBytes"]:
        return "bytes"
    return "admitted"


data = json.load(sys.stdin)
print(json.dumps({
    "floor": [floor(row) for row in data["floor"]],
    "admission": [admission(row) for row in data["admission"]],
    "relief": [relief(row) for row in data["relief"]],
    "lanes": [lane(row) for row in data["lanes"]],
}))
