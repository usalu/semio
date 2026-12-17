"""Independent Python implementation of the inode admission of a command that creates a known number of entries: reads the inode policy and cases from stdin and prints, per case, whether it is admitted, the free file slots and the file slots it requires (the hard inode mark plus the entries)."""
import json
import math
import sys


def hard_mark(rules, total):
    cap = max(1, total * rules["maximumPercent"] // 100)
    return min(max(rules["hard"]["files"], math.ceil(total * rules["hard"]["percent"] / 100)), cap)


def case(rules, row):
    if row.get("totalFiles") is None or row.get("freeFiles") is None or row["totalFiles"] <= 0:
        return {"admit": True, "freeFiles": None, "requiredFiles": 0}
    required = hard_mark(rules, row["totalFiles"]) + max(0, int(row["needFiles"]))
    return {"admit": row["freeFiles"] >= required, "freeFiles": row["freeFiles"], "requiredFiles": required}


data = json.load(sys.stdin)
print(json.dumps([case(data["policy"], row["input"]) for row in data["cases"]]))
