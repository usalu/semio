"""🧶️ Python oracle of the reshaping of a capacity request to the memory a host can give out: a request whose least need exceeds `limit` is scaled down proportionally (never below `hard`), its preferred jobs are cut to what fits, and it is refused (`None`) only when even the hard floor exceeds `limit`.
@see ./🟦️.ts
@see ./🧪️tests/🧬️vectors.json"""
import json
import sys


def reshape(request, limit, hard):
    if hard > limit:
        return None
    fixed, per, minimum_jobs, preferred = request["fixedMegabytes"], request["perJobMegabytes"], request["minimumJobs"], request["preferredJobs"]
    need = fixed + minimum_jobs * per
    if need > limit:
        fixed, per = fixed * limit // need, per * limit // need
        fixed = max(fixed, hard - minimum_jobs * per)
    least = fixed + minimum_jobs * per
    if per > 0:
        preferred = max(minimum_jobs, min(preferred, max(0, limit - fixed) // per))
    row = dict(request, fixedMegabytes=fixed, perJobMegabytes=per, preferredJobs=preferred)
    if "minimumMegabytes" in request:
        row["minimumMegabytes"] = min(request["minimumMegabytes"], least)
    if "floorMegabytes" in request:
        row["floorMegabytes"] = min(request["floorMegabytes"], row.get("minimumMegabytes", least))
    return row


if __name__ == "__main__":
    rows = json.load(open(sys.argv[1], encoding="utf-8"))
    for row in rows:
        row["expected"] = reshape(row["request"], row["limit"], row["hard"])
    json.dump(rows, sys.stdout, ensure_ascii=False, indent=1)
