"""🙅 Independent recomputation of the machine refusal rules from the language-agnostic fixture: a verdict is a refusal from the exit status, a capacity notice or a missing package unless the compiler named an error, a machine is unfit as a coordinator, by its free disk or its load per core, and a job is not judged when the set of fit machines is a subset of the machines that refused it."""
import json,re,sys
fixture=json.load(open(sys.argv[1],encoding="utf-8"));policy=json.load(open(sys.argv[2],encoding="utf-8"));floor=int(sys.argv[3])
rules=policy["failures"]["machine"]
def refused(row):
    if row["errors"]:return False
    return row["code"] in rules["codes"] or any(re.search(p,row["fault"],re.I) for p in rules["faults"])
suffix=json.load(open(sys.argv[4],encoding="utf-8"))["definitions"]["Policy"]["const"]["coordinatorOriginSuffix"]
def unfit(row):
    if row.get("origin","").endswith(suffix):return "load"
    if row["freeBytes"] is not None and row["freeBytes"]<floor:return "disk"
    return "load" if row["loadPerCore"] is not None and row["loadPerCore"]>=policy["schedule"]["unfitLoadPerCore"] else None
fit={r["origin"] for r in fixture["records"] if not r["unfit"]}
refusers,done,failed={},set(),set()
for record in fixture["records"]:
    for job,state,code,fault in record["jobs"]:
        if state=="done":done.add(job)
        elif refused({"code":code,"errors":0,"fault":fault or ""}):refusers.setdefault(job,set()).add(record["origin"])
        else:failed.add(job)
print(json.dumps({"verdicts":{r["id"]:refused(r) for r in fixture["verdicts"]},"fitness":{r["id"]:unfit(r) for r in fixture["fitness"]},"notJudged":sorted([job,len(who)] for job,who in refusers.items() if job not in done and fit<=who),"failed":sorted(failed-done)}))
