"""🐍 Independent oracle of a lane kept between components (standard library only): what a finished pass gives up, in which order, and what the units of an earlier component credit. usage: python -I this.py fixture.json ledger.json"""
import json, os, sys

fixture = json.load(open(sys.argv[1], encoding="utf8"))
ledger = json.load(open(sys.argv[2], encoding="utf8"))


def reclaim(case):
    free, removed = case["headroom"], []
    for name, size in case["files"]:
        if free >= max(case["remaining"], case["stage"]) + case["reserve"]:
            break
        removed.append(name)
        free += size
    return removed


def height(units, index):
    return 1 + max((height(units, dependency) for dependency in units[index][1]), default=-1)


def order(case):
    names = [name for name, _ in case["units"]]
    wanted = [name for name in case["announced"] if name not in case["live"]]
    return sorted(wanted, key=lambda name: (-height(case["units"], names.index(name)), name))


def present(row):
    try:
        seen = os.stat(row["path"])
    except OSError:
        return False
    return seen.st_size == row["size"] and str(seen.st_mtime_ns) == row["modifiedNs"]


def credit(case):
    units = {unit["key"]: unit for unit in ledger["units"]}
    total = 0
    for key, charged in case["charges"]:
        unit = units.get(key)
        if unit is not None and all(present(row) for row in unit["files"]):
            total += min(charged, sum(row["size"] for row in unit["files"]))
    return total


print(json.dumps({"reclaim": [reclaim(case) for case in fixture["reclaim"]], "order": order(fixture["order"]), "credit": credit(fixture["ledger"])}))
