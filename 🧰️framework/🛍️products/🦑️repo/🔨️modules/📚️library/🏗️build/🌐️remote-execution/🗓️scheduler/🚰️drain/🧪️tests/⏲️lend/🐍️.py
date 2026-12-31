"""⏲️ Independent model of a mark lent open: reads the cases and states the outcome of every job, without any of the scheduler's code."""
import json, sys

MAXIMUM_SECONDS = 10 * 60


def outcomes(workers, case):
    at = case["atSeconds"]
    marks = {origin: (set_at, until) for origin, set_at, until in case["marks"] if until > at}
    lent = {origin for origin, set_at, until in case["lends"]
            if until > at and origin in marks and set_at >= marks[origin][0] and until - set_at <= MAXIMUM_SECONDS}
    opened = {(machine, klass) for machine, klass in case["opened"]}
    fleet = workers + sorted({origin for origin, _, _ in case["lends"]} - set(workers))
    found = []
    for job in case["jobs"]:
        tied, klass = job.get("tied"), job.get("klass") or ("test-file" if job["runs"] == "test" else None)
        plain = job["runs"] in ("unit", "command") and klass is None
        held = klass in case["held"]
        fit = [worker for worker in fleet if tied in (None, worker)
               and (worker not in marks or worker in lent and plain)
               and (not held or worker not in marks and (worker, klass) in opened)]
        if fit:
            found.append({"expect": "assigned", "to": fit})
        elif held:
            found.append({"expect": "held"})
        else:
            found.append({"expect": "drained" if tied in marks else "waits"})
    return found


table = json.load(open(sys.argv[1], encoding="utf-8"))
print(json.dumps({case["id"]: outcomes(table["workers"], case) for case in table["cases"]}))
