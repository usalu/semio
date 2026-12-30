"""⏳️ Independent model of the wait for room on a compiler image."""
import json, sys

data = json.load(open(sys.argv[1], encoding="utf-8"))


def run(case):
    free, events, at = list(case["free"]), [], 0
    while True:
        events.append("attempt")
        available = free.pop(0)
        if available >= case["requiredBytes"]:
            return events, "admitted"
        if case["requiredBytes"] > case["usableBytes"]:
            return events, "impossible"
        if not case["wait"]:
            return events, "refused"
        if at >= data["budgetMilliseconds"]:
            if not case["repeats"] or case["callerLimit"]:
                return events, "refused"
            return events + [f"momentary {at}"], "momentary"
        events += ["relieve", "poll"]
        at += data["pollMilliseconds"]


def sequence(row):
    covered, since, results, in_all = {}, {}, [], []
    for wait in row["waits"]:
        key, start, free = (wait["build"], wait["image"]), wait["startMs"], list(wait["free"])
        repeats, limit, at, first = wait.get("repeats", True), wait.get("callerLimit", False), 0, None
        polled = False
        while True:
            if free.pop(0) >= 4:
                covered[key], since[key] = set(), start + at
                results.append("admitted")
                break
            if at >= data["budgetMilliseconds"]:
                if not repeats or limit:
                    results.append("refused")
                    break
                covered[key] = covered.get(key, set()) | set(range(max(start, since.get(key, 0)), start + at))
                results.append("exhausted" if len(covered[key]) >= data["limitMilliseconds"] else "momentary")
                break
            if not polled:
                polled = True
                if repeats and not limit and covered.get(key):
                    first = len(covered[key] | set(range(max(start, since.get(key, 0)), start + at)))
            if wait.get("cancel"):
                results.append("cancelled")
                break
            at += data["pollMilliseconds"]
        in_all.append(first)
    return {"results": results, "inAll": in_all}


print(json.dumps({"cases": [{"events": events, "result": result} for events, result in map(run, data["cases"])], "sequences": [sequence(row) for row in data["sequences"]]}))
