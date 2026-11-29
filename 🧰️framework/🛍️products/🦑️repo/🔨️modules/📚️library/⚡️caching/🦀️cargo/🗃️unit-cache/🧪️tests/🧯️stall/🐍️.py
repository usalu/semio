"""Independent oracle: the states of the stall decision for the fact table and the verdicts of the clock for the sequences of the corpus (argv[1])."""
import json, sys

corpus = json.load(open(sys.argv[1], encoding="utf-8"))
idle, step, factor = (corpus["limits"][k] for k in ("idleMilliseconds", "progressMilliseconds", "starvedFactor"))


def decide(f):
    silent = f["idleMilliseconds"]
    kill_at = idle * factor if f["overloaded"] else idle
    table = [
        (f["progressed"], "progress"),
        (f["suspended"], "suspended"),
        (f["queued"], "queued"),
        (silent < idle, "idle"),
        (silent < kill_at, "starved"),
    ]
    return next((name for hit, name in table if hit), "hung")


def sequence(samples):
    seen, cpu_before, since, states = None, 0.0, 0, []
    for sample in samples:
        at, tree = sample["at"], sample["tree"]
        pids = sorted(row[0] for row in tree)
        cpu = sum(row[2] for row in tree)
        facts = {
            "progressed": pids != seen or (cpu - cpu_before) * 1000 >= step,
            "suspended": any(row[1][:1] == "T" for row in tree),
            "queued": sample["queued"] is True,
            "overloaded": sample["overloaded"] is True,
            "idleMilliseconds": at - since,
        }
        state = decide(facts)
        if state in ("progress", "suspended", "queued"):
            seen, cpu_before, since = pids, cpu, at
        states.append(state)
    return states


print(json.dumps({"decisions": [decide(row["facts"]) for row in corpus["decisions"]], "sequences": [sequence(row["samples"]) for row in corpus["sequences"]]}))
