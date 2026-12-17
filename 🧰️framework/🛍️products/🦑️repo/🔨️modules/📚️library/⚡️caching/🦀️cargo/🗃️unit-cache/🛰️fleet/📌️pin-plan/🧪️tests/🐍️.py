import json, sys


def plan(jobs, bounds, now):
    names, held, total = [], {}, 0
    for job in sorted(jobs, key=lambda row: (row["queuedMs"], row["name"])):
        if len(names) >= bounds["maximumJobs"]:
            break
        if now - job["queuedMs"] > bounds["maximumAgeMilliseconds"] or not job["objects"]:
            continue
        added = {}
        for obj in job["objects"]:
            if obj["sha256"] not in held:
                added[obj["sha256"]] = obj["bytes"]
        extra = sum(added.values())
        if total + extra > bounds["maximumBytes"]:
            continue
        held.update(added)
        total += extra
        names.append(job["name"])
    return {"names": names, "digests": sorted(held), "bytes": total}


request = json.load(sys.stdin)
print(json.dumps([plan(c["jobs"], c["bounds"], c["now"]) for c in request["cases"]]))
