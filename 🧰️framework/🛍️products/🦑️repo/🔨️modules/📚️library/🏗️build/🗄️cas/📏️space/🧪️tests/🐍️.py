"""🐍️ Independent model of the space a file takes and of a collection by that space."""
import json
import os
import sys


def taken(size, blocks, platform):
    if platform == "win32" or blocks is None or (blocks == 0 and size > 0):
        return size
    return blocks * 512


def of_file(path):
    info = os.lstat(path)
    return {"size": info.st_size, "taken": taken(info.st_size, getattr(info, "st_blocks", None), sys.platform)}


def evicted(files, cap, high, low):
    total = sum(row["taken"] for row in files)
    removed = []
    if total > cap * high:
        for row in sorted(files, key=lambda row: row["access"]):
            if total <= cap * low:
                break
            total -= row["taken"]
            removed.append(row["id"])
    return {"evicted": removed, "left": total}


request = json.load(sys.stdin)
json.dump(
    {
        "rule": [taken(row["size"], row["blocks"], row["platform"]) for row in request.get("rule", [])],
        "files": [of_file(path) for path in request.get("paths", [])],
        "plan": evicted(request["plan"]["files"], request["plan"]["capBytes"], request["plan"]["high"], request["plan"]["low"]) if "plan" in request else None,
    },
    sys.stdout,
)
