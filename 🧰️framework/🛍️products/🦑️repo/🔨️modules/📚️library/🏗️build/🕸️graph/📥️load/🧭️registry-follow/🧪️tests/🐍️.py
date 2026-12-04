import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))


def crate(entry):
    return (entry, entry) if isinstance(entry, str) else (entry["dir"], entry["name"])


def sync(rows, crates):
    removed = [name for name, root in rows.items() if root not in crates]
    kept = {name: root for name, root in rows.items() if name not in removed}
    added = []
    for directory, name in crates.items():
        if name in kept or directory in kept.values():
            continue
        kept[name] = directory
        added.append(name)
    return kept, added, removed


out = {}
for case in fixture["cases"]:
    snapshot_crates = {directory: name for directory, name in (crate(entry) for entry in case["snapshotCrates"])}
    live_crates = {directory: name for directory, name in (crate(entry) for entry in case["liveCrates"])}
    rows = {name: name for name in case["snapshotRows"]}
    live = {name: name for name in case["liveRows"]}
    fault = case["fault"]
    effective = dict(rows)
    satisfied = (fault["dir"] in effective.values()) if fault["kind"] == "pending" else (fault["dir"] not in effective.values())
    if satisfied:
        out[case["id"]] = {"outcome": "settled", "attempts": 1, "added": [], "removed": [], "live": sorted(live)}
        continue
    effective, added, removed = sync(rows, snapshot_crates)
    healed = (fault["dir"] in effective.values()) if fault["kind"] == "pending" else (fault["dir"] not in effective.values())
    if not added and not removed or not healed:
        out[case["id"]] = {"outcome": "refused", "attempts": 1, "added": [], "removed": [], "live": sorted(live)}
        continue
    for name in removed:
        if name in live and live[name] not in live_crates:
            del live[name]
    for name in added:
        directory = next(d for d, n in snapshot_crates.items() if n == name)
        if directory in live_crates and live_crates[directory] == name and name not in live and directory not in live.values():
            live[name] = directory
    out[case["id"]] = {"outcome": "settled", "attempts": 2, "added": sorted(added), "removed": sorted(removed), "live": sorted(live)}
print(json.dumps(out))
