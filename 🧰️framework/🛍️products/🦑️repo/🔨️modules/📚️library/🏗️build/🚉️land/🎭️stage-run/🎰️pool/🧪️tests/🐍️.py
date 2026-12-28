"""🐍️ Oracle of the pool: the number of overlays of a machine and the overlay a run takes, from the fixture alone."""
import json
import sys


def count(fixture, row):
    for rule in fixture["rules"]:
        if row["memoryGibibytes"] >= rule["minimumMemoryGibibytes"] and row["cores"] >= rule["minimumCores"]:
            return rule["count"]
    return fixture["otherwise"]


def pick(row):
    ranked = []
    for slot in row["slots"]:
        if not slot["free"]:
            continue
        if slot["finished"] and slot.get("stage") == row["stage"]:
            key = (0, -slot["usedAt"])
        elif slot["finished"]:
            key = (1, slot["usedAt"])
        elif slot["exists"]:
            key = (2, 0)
        else:
            key = (3, 0)
        ranked.append((key, slot["index"]))
    return min(ranked)[1] if ranked else None


with open(sys.argv[1], encoding="utf-8") as handle:
    data = json.load(handle)
print(json.dumps({"counts": [count(data, row) for row in data["counts"]], "picks": [pick(row) for row in data["picks"]]}))
