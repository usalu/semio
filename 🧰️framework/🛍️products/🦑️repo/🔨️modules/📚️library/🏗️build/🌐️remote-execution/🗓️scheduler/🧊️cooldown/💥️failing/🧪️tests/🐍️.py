"""💥️ Which workers are paused, written a second time; argument 1 holds the vectors, prints the paused workers of every question."""
import json, sys

data = json.load(open(sys.argv[1], encoding="utf8"))
answer = []
for case in data["cases"]:
    row, pauses = {}, {}
    for kind, worker, code, at in case["steps"]:
        if kind == "succeed":
            row.pop(worker, None)
            pauses.pop(worker, None)
            continue
        opened = pauses.get(worker, [])
        if code not in data["codes"] or (opened and at < opened[-1][1]):
            continue
        row[worker] = row.get(worker, 0) + 1
        if opened or row[worker] >= data["inRow"]:
            shared = 2 * len(set(pauses) | {worker}) >= case["machines"]
            seconds = data["baseSeconds"] if shared else min(data["maximumSeconds"], data["baseSeconds"] * 2 ** len(opened))
            pauses[worker] = ([] if shared else opened) + [(at, at + 1000 * seconds)]
    answer.append([[worker for worker, opened in pauses.items() if ask["at"] < opened[-1][1]] for ask in case["asks"]])
print(json.dumps(answer))
