"""Independent Python implementation of the inode watermarks: reads the policy and a list of cases from stdin and prints, per case, the hard and soft marks, the level (with hysteresis), the free file slots a heavy command waits for and the driver of the combined level."""
import json
import math
import sys

RANK = {"ok": 0, "soft": 1, "hard": 2}


def marks(rules, total):
    cap = max(1, total * rules["maximumPercent"] // 100)
    hard = min(max(rules["hard"]["files"], math.ceil(total * rules["hard"]["percent"] / 100)), cap)
    return hard, min(total, hard * rules["softMultiplier"]), hard * rules["hysteresisPercentOfHard"] // 100


def level(free, hard, soft, hysteresis, previous):
    if free is None:
        return "ok"
    if free < hard or (previous == "hard" and free < hard + hysteresis):
        return "hard"
    if free < soft or (previous != "ok" and free < soft + hysteresis):
        return "soft"
    return "ok"


def case(rules, row):
    if row.get("totalFiles") is None:
        return {"hardFiles": None, "softFiles": None, "level": "ok", "requiredFiles": None, "driver": "bytes"}
    hard, soft, hysteresis = marks(rules, row["totalFiles"])
    inode = level(row["freeFiles"], hard, soft, hysteresis, row.get("previous", "ok"))
    combined = inode if RANK[inode] > RANK[row.get("byteLevel", "ok")] else row.get("byteLevel", "ok")
    return {"hardFiles": hard, "softFiles": soft, "level": combined, "requiredFiles": hard + rules["heavyNeedFiles"], "driver": "inodes" if RANK[inode] > RANK[row.get("byteLevel", "ok")] else "bytes"}


data = json.load(sys.stdin)
print(json.dumps([case(data["policy"], row["input"]) for row in data["cases"]]))
