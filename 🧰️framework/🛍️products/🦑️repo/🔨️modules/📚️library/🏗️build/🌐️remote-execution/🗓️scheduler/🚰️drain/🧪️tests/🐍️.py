"""🐍️ Independent model of the drain marks: reads the cases and states the outcome of every job, without any of the scheduler's code."""
import functools, json, sys

MAXIMUM_SECONDS = 7 * 24 * 3600
OPERATIONS = {"test": "test-file", "typecheck": "typecheck"}


def outcomes(workers, case):
    marks = case["marks"]
    rows = [] if marks is None or marks == "damaged" or any(until - at > MAXIMUM_SECONDS for _, at, until in marks) else marks
    drained = {origin: until for origin, _, until in rows if until > case["atSeconds"]}
    free = [worker for worker in workers if worker not in drained]
    opened = {(row[0], row[1]) for row in case.get("opened", []) if len(row) < 3 or row[2] > case["atSeconds"]}
    busy, found = set(), []
    for job in case["jobs"]:
        tied = job.get("tied")
        klass = job.get("klass") or OPERATIONS.get(job.get("kind"))
        fit = [worker for worker in free if tied in (None, worker) and (klass not in case.get("held", []) or (worker, klass) in opened)]
        if klass in case.get("held", []) and not fit:
            found.append({"expect": "held"})
            continue
        if tied in drained:
            found.append({"expect": "drained"})
            continue
        room = [worker for worker in fit if worker not in busy]
        if room:
            busy.add(room[0])
            found.append({"expect": "assigned", "to": fit})
        elif tied is None and not free:
            found.append({"expect": "waits", "earliestSeconds": min(drained[worker] for worker in workers)})
        else:
            found.append({"expect": "waits"})
    return found


def distance(left, right):
    if not left or not right:
        return len(left) + len(right)
    return min(distance_cached(left[1:], right) + 1, distance_cached(left, right[1:]) + 1, distance_cached(left[1:], right[1:]) + (left[0] != right[0]))


distance_cached = functools.lru_cache(maxsize=None)(distance)


def naming(known, case):
    name = case["name"]
    if case.get("unreadable"):
        return {"expect": "unchecked"}
    if name in known:
        return {"expect": "set"}
    near = [other for other in known if name in other or other in name or distance_cached(name, other) <= 2]
    return {"expect": "refused", "near": near or known}


table = json.load(open(sys.argv[1], encoding="utf-8"))
print(json.dumps({"jobs": {case["id"]: outcomes(table["workers"], case) for case in table["cases"]}, "names": {case["id"]: naming(table["names"]["known"], case) for case in table["names"]["cases"]}}))
