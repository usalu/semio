"""🧟️ Independent Python oracle of the lane reaping rules (standard library only, no code shared with the TypeScript reference).
usage: 🐍️.py <corpus.json>   prints one verdict list per section as JSON

Rules. Orphans: a lane without lane.json (`recorded` false) that no claim or live process holds and that was last used at least `graceMilliseconds` ago, oldest first. Cap: of the lanes of one workspace (product lanes and lanes without a workspace excluded) the excess over `maximum` goes, least recently used first, never a claimed, held, retained, recent or requested lane; the result is ordered least recently used first. Space: idle lanes (not claimed, held or requested) that are not retained, least recently used first, then the retained ones in the same order."""
import json, sys


def oldest(lane):
    return (lane["lastUsedMs"], lane["id"])


def orphans(case, grace):
    rows = [l for l in case["lanes"] if not l["recorded"] and not l["claimed"] and case["nowMs"] - l["lastUsedMs"] >= grace]
    return [l["id"] for l in sorted(rows, key=oldest)]


def cap(case):
    groups = {}
    for lane in case["lanes"]:
        if lane.get("workspace") and not lane.get("product"):
            groups.setdefault(lane["workspace"], []).append(lane)
    victims = []
    for group in groups.values():
        excess = len(group) - case["maximum"]
        for lane in sorted(group, key=oldest):
            if excess <= 0:
                break
            if lane["claimed"] or lane.get("held") or lane.get("retained") or lane.get("recent") or lane["id"] in case["requested"]:
                continue
            victims.append(lane)
            excess -= 1
    return [l["id"] for l in sorted(victims, key=oldest)]


def space(case):
    idle = [l for l in case["lanes"] if not l["claimed"] and not l.get("held") and l["id"] not in case["requested"]]
    return [l["id"] for l in sorted([l for l in idle if not l.get("retained")], key=oldest)] + [l["id"] for l in sorted([l for l in idle if l.get("retained")], key=oldest)]


corpus = json.load(open(sys.argv[1], encoding="utf8"))
print(json.dumps({"orphans": [orphans(c, corpus["graceMilliseconds"]) for c in corpus["orphans"]], "cap": [cap(c) for c in corpus["cap"]], "space": [space(c) for c in corpus["space"]], "spaceSamples": [min(r["logical"],r["physical"]) if r["logical"] is not None and r["physical"] is not None else None for r in corpus["spaceSamples"]], "filesystems": [r["target"] is not None and r["lane"] is not None and r["target"] == r["lane"] for r in corpus["filesystems"]]}))
