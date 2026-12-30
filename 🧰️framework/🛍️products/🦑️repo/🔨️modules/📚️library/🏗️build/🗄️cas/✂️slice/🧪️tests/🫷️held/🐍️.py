"""🫷️ Independent model of the back-off of the slices and of the aim they never plan below. Reads the vectors from stdin, writes {"waits","due","floors","needs"}.
Der unabhängige Rechner für das Warten der Scheiben und das Ziel, unter das sie nie planen."""
import json
import math
import sys

v = json.load(sys.stdin)
policy = v["policy"]


def wait(passes):
    pause = 0
    for index in range(passes):
        pause = policy["sliceCooldownMs"] if index == 0 else min(pause * 2, policy["sliceBackoffMaxMs"])
    return pause


def due(record, now, used, free, reserve):
    if record is None:
        return True
    since = now - record["atMs"]
    grown = used - record["usedBytes"] >= policy["sliceBackoffGrowthBytes"]
    breached = free is not None and free < reserve
    return since < 0 or since >= wait(record["passes"]) or grown or breached


def floor(holders, bound):
    server = holders["server"] if bound is None else min(holders["server"], bound)
    return server + sum(holders[key] for key in ("pins", "held", "leased", "linked", "young"))


def need(used, cap, partition, running, kept):
    threshold = policy["lowWatermark"] if running else policy["highWatermark"]
    planned = math.ceil(used - max(cap * policy["lowWatermark"], kept)) if used > cap * threshold else 0
    return max(0, planned, partition)


json.dump({
    "waits": [wait(row[0]) for row in v["waits"]],
    "due": [due(*row[:5]) for row in v["due"]],
    "floors": [floor(*row) for row in v["floors"]],
    "needs": [need(*row) for row in v["needs"]],
}, sys.stdout)
