"""🐌️ Which workers are held away from a requester, written a second time; argument 1 holds the vectors, prints the held workers of every question."""
import json, sys

data = json.load(open(sys.argv[1], encoding="utf8"))
answer = []
for case in data["cases"]:
    memory = {}
    for kind, worker, requester, cause, code, at in case["steps"]:
        key = (requester, worker)
        if kind == "succeed":
            memory.pop(key, None)
        elif cause in data["causes"]:
            count = memory[key][1] + 1 if key in memory and memory[key][0] == code else 1
            memory[key] = (code, count, at + 1000 * min(data["maximumSeconds"], data["baseSeconds"] * 2 ** (count - 1)))
    answer.append([[worker for (requester, worker), (code, _, until) in memory.items() if requester == ask["requester"] and ask["at"] < until and ask["codes"].get(worker) == code] for ask in case["asks"]])
print(json.dumps(answer))
