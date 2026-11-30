import json
import sys


def order(stages):
    placed, result = [], []
    ids = [stage["id"] for stage in stages]
    while len(result) < len(stages):
        for index, stage in enumerate(stages):
            if index in placed:
                continue
            if all(ids.index(name) in placed for name in stage["after"] if name in ids and name != stage["id"]):
                placed.append(index)
                result.append(stage)
                break
        else:
            break
    return result, [stage for index, stage in enumerate(stages) if index not in placed]


def compose(case):
    state = dict(case["live"])
    stages = case["stages"]
    sequence, cyclic = order(stages)
    status, landed, writers = {}, [], {}
    for stage in cyclic:
        status[stage["id"]] = "order"
    ancestors = {}
    for stage in sequence:
        name = stage["id"]
        mine = set()
        for parent in stage["after"]:
            if parent in ancestors:
                mine |= {parent} | ancestors[parent]
        if any(status.get(parent, "landed") != "landed" for parent in stage["after"]):
            status[name] = "dependency"
            continue
        files = stage["files"]
        if any(not writers.get(path, set()) <= mine for path in files):
            status[name] = "overlap"
            continue
        if any(state.get(path) != change["base"] for path, change in files.items()):
            status[name] = "stale"
            continue
        for path, change in files.items():
            if change["content"] is None:
                state.pop(path, None)
            else:
                state[path] = change["content"]
            writers.setdefault(path, set()).add(name)
        ancestors[name] = mine
        status[name] = "landed"
        landed.append(name)
    return {"status": status, "landed": landed, "files": {path: state.get(path) for path in case["watch"]}}


json.dump([compose(case) for case in json.load(sys.stdin)["cases"]], sys.stdout)
