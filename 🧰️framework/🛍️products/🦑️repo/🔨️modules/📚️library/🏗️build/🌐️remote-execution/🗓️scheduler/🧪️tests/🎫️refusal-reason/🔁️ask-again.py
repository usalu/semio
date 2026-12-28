"""🔁️ Independent model of how often a scheduler asks a worker again for one queued job after momentary refusals: a pause that starts at the replica wait and doubles up to the bound; a worker whose reported code generation changed is asked at once. Prints per case the second each worker is asked at, the second the job starts, and the bound of questions per worker."""
import json, math, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
base, doublings, step = fixture["replicaWaitSeconds"], fixture["doublings"], fixture["stepSeconds"]


def run(row):
    asked = {worker: [] for worker in fixture["workers"]}
    due = {worker: 0 for worker in fixture["workers"]}
    started = None
    for now in range(0, row["budgetSeconds"], step):
        for worker in fixture["workers"]:
            caught = worker == row["catchesUp"] and now >= row["afterSeconds"]
            if now >= due[worker] or (row.get("promoted") and caught):
                asked[worker].append(now)
                if caught:
                    started = now
                    break
                due[worker] = now + base * 2 ** min(len(asked[worker]) - 1, doublings)
        if started is not None:
            break
    bound = doublings + 1 + math.ceil(row["budgetSeconds"] / (base * 2 ** doublings))
    assert all(len(times) <= bound for times in asked.values())
    return {"asked": asked, "started": started, "bound": bound}


print(json.dumps([run(row) for row in fixture["cases"]]))
