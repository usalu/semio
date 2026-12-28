import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
corpus=json.load(open(os.path.join(here,[n for n in os.listdir(here) if n.endswith(".json")][0]),encoding="utf8"))
pol=corpus["policy"]
def delay(reason,attempts):return min(pol["deniedMaximumBackoffMilliseconds"] if reason=="denied" else pol["maximumBackoffMilliseconds"],pol["retryBackoffMilliseconds"]*2**(attempts-1))
failures=0
for case in corpus["cases"]:
    gate={"signature":None,"reasons":{}}
    for step in case["steps"]:
        if gate["signature"]!=step["signature"]:gate={"signature":step["signature"],"reasons":{}}
        known=gate["reasons"].get(step["reason"])
        if known is None or known[1]<=step["now"]:
            attempts=(known[0] if known else 0)+1;gate["reasons"][step["reason"]]=(attempts,step["now"]+delay(step["reason"],attempts))
        got={"until":max(v[1] for v in gate["reasons"].values()),"attempts":gate["reasons"][step["reason"]][0]}
        if got!={"until":step["until"],"attempts":step["attempts"]}:failures+=1;print("MISMATCH",case["name"],step,got)
VERDICT={200:"stored",400:"refused",409:"diverged",413:"refused",422:"stale",507:"capacity"}
def evidence(request,status):
    if status in(401,403):return "denied"
    if request=="result":return {200:"accepted",409:"accepted",422:"outdated"}.get(status)
    return None
for row in corpus["answers"]:
    got=(VERDICT.get(row["status"],"busy"),evidence(row["request"],row["status"]))
    if got!=(row["verdict"],row["evidence"]):failures+=1;print("MISMATCH answer",row,got)
for case in corpus["runs"]:
    statuses=[status for status,times in case["results"] for _ in range(times)];run=0;closed=None
    for index,status in enumerate(statuses,1):
        found=evidence("result",status);run=0 if found=="accepted" else run+1 if found=="outdated" else run
        if run>=pol["outdatedRun"]:closed=index;break
    if closed!=case["closesAt"]:failures+=1;print("MISMATCH run",case["name"],closed)
print("ok" if failures==0 else "failed");sys.exit(1 if failures else 0)
