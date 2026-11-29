#!/usr/bin/env python3
"""🐍️ Independent model of the farm footprint classes (standard library only): the classes are the declared percentages of the base cap below the alone cap; a job starts in the class its recorded peak plus headroom names (the base class without a record), a run that passes its class is retried in the first class that holds the measured peak plus headroom beside the other workers, only a job above the last class runs alone, and a job that passes the alone cap fails. Prints one JSON object with the classes, the expected outcome of every job, the number of stopped runs and whether a job went alone."""
import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
cap, alone_cap = fixture["capMegabytes"], fixture["aloneCapMegabytes"]
percents, headroom = fixture["policy"]["capClassPercents"], fixture["policy"]["capHeadroomPercent"]
classes = sorted({(2 * cap * percent + 100) // 200 for percent in percents if (2 * cap * percent + 100) // 200 < alone_cap})


def class_of(megabytes):
    need = (megabytes * (100 + headroom) + 99) // 100
    return next((value for value in classes if value >= need), None)


def run_job(job):
    runs = job["megabytes"]
    known = job.get("known", 0)
    limit = (class_of(known) or classes[-1]) if known > 0 else classes[0]
    alone, attempt, stopped = False, 0, 0
    while True:
        peak = runs[min(attempt, len(runs) - 1)]
        if peak <= (alone_cap if alone else limit):
            return ("reply" if attempt == 0 else "alone-reply" if alone else "retried-reply"), stopped, alone
        stopped += 1
        if alone:
            return "overrun", stopped, True
        following = class_of(peak)
        if following is None:
            alone = True
        else:
            limit = following
        attempt += 1


case = fixture["cases"][int(sys.argv[2])]
outcomes, stopped, any_alone = {}, 0, False
for job in case["jobs"]:
    outcome, count, went_alone = run_job(job)
    outcomes[str(job["n"])] = outcome
    stopped += count
    any_alone = any_alone or went_alone
print(json.dumps({"classes": classes, "outcomes": outcomes, "stopped": stopped, "alone": any_alone}))
