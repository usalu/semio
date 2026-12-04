import json, sys

data = json.load(sys.stdin)
limit = data["limits"]["maximumRestages"]
bound = data["limits"]["maximumExclusiveMilliseconds"]


def apply(current, edit):
    for key, value in edit.items():
        if value is None:
            current.pop(key, None)
        else:
            current[key] = value


def run(case):
    current = dict(case["initial"])
    edits = case["edits"]
    apply(current, edits[0] if edits else {})
    observed = dict(case["initial"])
    restaged = []
    rounds = 1
    while True:
        delta = sorted(k for k in set(observed) | set(current) if observed.get(k) != current.get(k))
        if not delta:
            commit = case["commitMilliseconds"]
            return {"outcome": "window-exceeded" if commit > bound else "committed", "rounds": rounds, "restaged": restaged, "exclusiveMilliseconds": commit}
        if rounds > limit:
            return {"outcome": "conflict", "rounds": rounds, "restaged": restaged, "exclusiveMilliseconds": 0}
        restaged.append(delta)
        observed = dict(current)
        apply(current, edits[rounds] if rounds < len(edits) else {})
        rounds += 1


json.dump([run(case) for case in data["cases"]], sys.stdout)
