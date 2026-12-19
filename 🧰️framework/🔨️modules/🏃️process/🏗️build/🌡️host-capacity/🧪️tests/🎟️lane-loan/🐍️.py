#!/usr/bin/env python3
"""🎟️ Independent oracle of the lane loan. It shares no code with the TypeScript or Rust evaluators: from the fixture and the shipped policy alone it recomputes which request borrows the idle light lane and which small requests wait behind a running borrower, with the standard library only.

The lent class (`lent`: work of another machine) is decided beside the loan: while the lane is idle (no small request waits, no small grant runs) or a borrower holds it (nothing is withheld then) a lent request sees the host with the lane given back, else the host without it; a case may state its own `topology` (total memory, floor share, lane).

usage: python3 -I 🐍️.py   prints a JSON list of {"borrower": id|null, "queueOrder": [...], "lentAdmits": [...]} per case
Python 3.9 compatible."""
import json, os, sqlite3

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))
POLICY = json.load(open(os.path.join(HERE, *[".."] * 6, "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf8"))["hostCapacity"]["memory"]


def clamp(low, high, value):
    return max(low, min(high, value))


def eligible(operation):
    return bool(sqlite3.connect(":memory:").execute("select ? <> ?", (operation, "interactive-service")).fetchone()[0])


def topology(case):
    given = case.get("topology", {})
    total, lane = given.get("totalMegabytes", FIXTURE["totalMegabytes"]), given.get("lane", FIXTURE["lane"])
    return total, lane, clamp(POLICY["floorMinimumMegabytes"], POLICY["floorMaximumMegabytes"], total * given.get("floorBasisPoints", FIXTURE["floorBasisPoints"]) // 10000)


def lent_admits(case):
    total, lane, floor = topology(case)
    limit = lane["maximumRequestMegabytes"]
    lent = sorted((w for w in case["waiters"] if w.get("lent")), key=lambda w: (-w["waitedSeconds"], w["id"]))
    local = [w for w in case["waiters"] if not w.get("lent")]
    held = sum(g["reservedMegabytes"] for g in case["grants"] if g["reservedMegabytes"] <= limit)
    borrowed = any(g.get("loan") for g in case["grants"])
    idle = not any(w["megabytes"] <= limit for w in local) and not held
    spare = case["availableMegabytes"] - floor - (0 if idle or borrowed or not case["lane"] else max(0, lane["megabytes"] - held))
    admitted = []
    for w in lent:
        if w["megabytes"] <= spare:
            spare -= w["megabytes"]
            admitted.append(w["id"])
    return admitted


def solve(case):
    answer = loan(case)
    answer["lentAdmits"] = lent_admits(case)
    return answer


def loan(case):
    if not case["lane"]:
        return {"borrower": None, "queueOrder": []}
    total, lane, floor = topology(case)
    limit = lane["maximumRequestMegabytes"]
    held = sum(g["reservedMegabytes"] for g in case["grants"] if g["reservedMegabytes"] <= limit)
    whole = case["availableMegabytes"] - floor
    laned = whole - max(0, lane["megabytes"] - held)
    local = [w for w in case["waiters"] if not w.get("lent")]
    small = [w for w in local if w["megabytes"] <= limit]
    heavy = sorted((w for w in local if w["megabytes"] > limit), key=lambda w: (-w["waitedSeconds"], w["id"]))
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
