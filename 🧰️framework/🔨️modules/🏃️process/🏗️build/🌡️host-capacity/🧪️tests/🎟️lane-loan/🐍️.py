#!/usr/bin/env python3
"""🎟️ Independent oracle of the lane loan. It shares no code with the TypeScript or Rust evaluators: from the fixture and the shipped policy alone it recomputes which request borrows the idle light lane and which small requests wait behind a running borrower, with the standard library only.

usage: python3 -I 🐍️.py   prints a JSON list of {"borrower": id|null, "queueOrder": [...]} per case
Python 3.9 compatible."""
import json, os, sqlite3

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))
POLICY = json.load(open(os.path.join(HERE, *[".."] * 6, "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf8"))["hostCapacity"]["memory"]


def clamp(low, high, value):
    return max(low, min(high, value))


def eligible(operation):
    return bool(sqlite3.connect(":memory:").execute("select ? <> ?", (operation, "interactive-service")).fetchone()[0])


def solve(case):
    if not case["lane"]:
        return {"borrower": None, "queueOrder": []}
    total, lane = FIXTURE["totalMegabytes"], FIXTURE["lane"]
    limit = lane["maximumRequestMegabytes"]
    floor = clamp(POLICY["floorMinimumMegabytes"], POLICY["floorMaximumMegabytes"], total * FIXTURE["floorBasisPoints"] // 10000)
    held = sum(g["reservedMegabytes"] for g in case["grants"] if g["reservedMegabytes"] <= limit)
    whole = case["availableMegabytes"] - floor
    laned = whole - max(0, lane["megabytes"] - held)
    small = [w for w in case["waiters"] if w["megabytes"] <= limit]
    heavy = sorted((w for w in case["waiters"] if w["megabytes"] > limit), key=lambda w: (-w["waitedSeconds"], w["id"]))
    if any(g.get("loan") and eligible(g.get("operation", "command")) for g in case["grants"]):
        return {"borrower": None, "queueOrder": sorted(w["id"] for w in small)}
    running_small = any(g["reservedMegabytes"] <= limit for g in case["grants"])
    if small or running_small or not heavy:
        return {"borrower": None, "queueOrder": []}
    head = heavy[0]
    if not eligible(head.get("operation", "command")) or not (laned < head["megabytes"] <= whole):
        return {"borrower": None, "queueOrder": []}
    alone = not case["grants"]
    if not alone and head["waitedSeconds"] < FIXTURE["headOfLineSeconds"]:
        return {"borrower": None, "queueOrder": []}
    return {"borrower": head["id"], "queueOrder": []}


if __name__ == "__main__":
    print(json.dumps([solve(case) for case in FIXTURE["cases"]]))
