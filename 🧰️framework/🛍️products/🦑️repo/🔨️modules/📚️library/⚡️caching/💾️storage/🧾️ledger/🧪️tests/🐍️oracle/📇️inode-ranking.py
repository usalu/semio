"""Independent Python implementation of the inode reclaim ranking: reads cases from stdin and prints, per case, the units chosen in order (age rule first, then the units with the most files, ties by oldest, area id and name)."""
import json
import sys


def case(row):
    now, need = row["nowMs"], row["reclaimFiles"]
    chosen, gone, files = [], set(), {}
    for target in row["targets"]:
        for unit in target["units"]:
            files[(target["id"], unit["name"])] = unit.get("files", 0)
        age = target["unusedAgeMs"]
        if age is not None:
            for unit in sorted(target["units"], key=lambda u: u["name"]):
                if now - unit["recencyMs"] >= age and "held" not in unit and "heldBy" not in target and now - unit["recencyMs"] >= target["quietMs"]:
                    chosen.append(target["id"] + "/" + unit["name"])
                    gone.add((target["id"], unit["name"]))
    need -= sum(files[tuple(key.split("/", 1))] for key in chosen)
    pool = []
    for target in row["targets"]:
        if target["kind"] != "area" or "heldBy" in target or target.get("pinned"):
            continue
        for unit in target["units"]:
            if "held" not in unit and unit.get("files", 0) > 0 and now - unit["recencyMs"] >= target["quietMs"] and (target["id"], unit["name"]) not in gone:
                pool.append((-unit["files"], unit["recencyMs"], target["id"], unit["name"]))
    for _, _, area, name in sorted(pool):
        if need <= 0:
            break
        chosen.append(area + "/" + name)
        need -= files[(area, name)]
    return chosen


print(json.dumps([case(row) for row in json.load(sys.stdin)]))
