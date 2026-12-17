"""Independent Python model of superseded build collection and of the set manifest: reads the corpus on argv[1] and prints, per plan case, the units a collection removes and keeps, then per manifest the family it names, and per scenario the units removed."""
import json
import sys


def plan(row):
    target, now = row["target"], row["nowMs"]
    units = target["units"]
    leaders = {}
    for unit in units:
        if "family" in unit:
            key = (unit["startedMs"], unit["name"])
            if unit["family"] not in leaders or key > leaders[unit["family"]]:
                leaders[unit["family"]] = key
    removed, kept = [], []
    for unit in sorted(units, key=lambda u: u["name"]):
        if "family" not in unit or (unit["startedMs"], unit["name"]) == leaders[unit["family"]]:
            continue
        if "heldBy" in target or "held" in unit:
            kept.append({"name": unit["name"], "reason": "held"})
        else:
            removed.append(unit["name"])
    age = target["unusedAgeMs"]
    if age is not None:
        for unit in sorted(units, key=lambda u: u["name"]):
            if unit["name"] in removed or now - unit["recencyMs"] < age:
                continue
            if "heldBy" in target or "held" in unit or now - unit["recencyMs"] < target["quietMs"]:
                if not any(k["name"] == unit["name"] for k in kept):
                    kept.append({"name": unit["name"], "reason": "held" if "heldBy" in target or "held" in unit else "quiet"})
            else:
                removed.append(unit["name"])
    kept = [k for k in kept if k["name"] not in removed]
    return {"removed": sorted(removed), "kept": sorted(kept, key=lambda k: k["name"])}


def manifest(text):
    try:
        value = json.loads(text)
    except ValueError:
        return None
    if not isinstance(value, dict) or set(value) != {"version", "set", "startedMs"}:
        return None
    if value["version"] != 1 or not isinstance(value["set"], str) or not value["set"] or len(value["set"]) > 128:
        return None
    start = value["startedMs"]
    if isinstance(start, bool) or not isinstance(start, int) or start < 0:
        return None
    return {"family": value["set"], "startedMs": start}


def scenario(row):
    latest = {}
    for unit in row["units"]:
        if unit["set"] is not None:
            started = -unit["startedAgoMs"]
            if unit["set"] not in latest or (started, unit["name"]) > latest[unit["set"]][0]:
                latest[unit["set"]] = ((started, unit["name"]), unit["name"])
    return sorted(unit["name"] for unit in row["units"] if unit["set"] is not None and latest[unit["set"]][1] != unit["name"])


corpus = json.load(open(sys.argv[1]))
print(json.dumps({
    "plans": [plan(row) for row in corpus["plans"]],
    "manifests": [manifest(row["text"]) for row in corpus["manifests"]],
    "scenarios": [scenario(row) for row in corpus["scenarios"]],
}))
