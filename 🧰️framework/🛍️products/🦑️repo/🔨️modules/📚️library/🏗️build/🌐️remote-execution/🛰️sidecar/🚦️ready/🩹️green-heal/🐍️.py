import hashlib,json,sys
policy=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["Policy"]["const"];vectors=json.load(open(sys.argv[2],encoding="utf8"))
def sha(text):return hashlib.sha256(text.encode("utf8")).hexdigest()
def sets(contracts):return sha("\n".join(f"{path}={contracts[path]}" for path in sorted(contracts)))[:policy["setDigits"]]
def rank(set_,origin):return int(sha(f"{set_}\n{origin}")[:8],16)/2**32
def backoff(failures):return 0 if failures<=0 else min(policy["backoffMaximumMilliseconds"],policy["backoffBaseMilliseconds"]*2**(failures-1))
def settle(v):
    if v["changedMs"] is None:return 0
    quiet=v["nowMs"]-v["changedMs"];held=0 if v["waitingSinceMs"] is None else v["nowMs"]-v["waitingSinceMs"]
    if quiet>=policy["settleMilliseconds"] or held>=policy["settleMaximumMilliseconds"]:return 0
    return max(1,min(policy["settleMilliseconds"]-quiet,policy["settleMaximumMilliseconds"]-held,policy["settlePollMilliseconds"]))
def need_since(v):return None if not v["modifiedMs"] else min(v["nowMs"],max(v["modifiedMs"]))
def view(records):
    claims=records["claims"];outcomes={o["number"]:o for o in records["outcomes"]};beats={b["number"]:b["atMs"] for b in records["beats"]}
    counted=[o for o in outcomes.values() if o["state"]!="cancelled"]
    failures={"count":len(counted),"lastMs":max((o["atMs"] for o in counted),default=None)}
    if not claims:return {"latest":None,"failures":failures}
    newest=max(claims,key=lambda c:c["number"]);out=outcomes.get(newest["number"])
    return {"latest":{"number":newest["number"],"origin":newest["origin"],"lastBeatMs":max(newest["claimedMs"],beats.get(newest["number"],0)),"outcome":None if out is None else {"state":out["state"],"atMs":out["atMs"]}},"failures":failures}
def decide(v):
    now=v["nowMs"]
    if not v["fleet"] or v["compatible"]:return {"action":"none","waitMs":0}
    latest=v["view"]["latest"];failures=v["view"]["failures"]
    if failures["count"]>=policy["maximumAttempts"]:return {"action":"exhausted","waitMs":0}
    if v["settleWaitMs"]>0:return {"action":"settling","waitMs":v["settleWaitMs"]}
    if not v["eligible"]:return {"action":"ineligible","waitMs":0}
    if latest is not None and latest["outcome"] is None:
        rest=latest["lastBeatMs"]+policy["leaseMilliseconds"]-now
        if rest>0:return {"action":"held","waitMs":rest,"number":latest["number"]}
    if failures["lastMs"] is not None:
        rest=failures["lastMs"]+backoff(failures["count"])-now
        if rest>0:return {"action":"backoff","waitMs":rest}
    since=now if v["readySinceMs"] is None else v["readySinceMs"]
    import math
    rest=math.ceil(v["rank"]*policy["electionWindowMilliseconds"])-(now-since)
    if rest>0:return {"action":"staggering","waitMs":rest}
    return {"action":"claim","waitMs":0,"number":(latest["number"] if latest else 0)+1}
def await_decide(v):
    now=v["nowMs"];latest=v["view"]["latest"]
    if v["source"]==policy["source"]:return {"action":"build","reason":"holder"}
    if v["view"]["failures"]>=policy["maximumAttempts"]:return {"action":"build","reason":"exhausted"}
    if latest is None:return {"action":"build","reason":"none"}
    if latest["outcome"] is not None:return {"action":"build","reason":"ended"}
    if latest["origin"]==v["origin"]:return {"action":"build","reason":"own"}
    bound=latest["claimedMs"]+policy["buildTimeoutMilliseconds"]-now;lease=latest["lastBeatMs"]+policy["leaseMilliseconds"]-now;spare=policy["waitMaximumMilliseconds"]-v["waitedMs"]
    if bound<=0:return {"action":"build","reason":"overdue"}
    if lease<=0:return {"action":"build","reason":"abandoned"}
    if spare<=0:return {"action":"build","reason":"waited"}
    return {"action":"wait","waitMs":max(1,min(lease,bound,spare,policy["waitPollMilliseconds"])),"number":latest["number"]}
def resume(v):
    f=v["flight"];latest=v["latest"]
    flight="none" if f is None else "ended" if f["ended"] else "moved" if f["set"]!=v["set"] else "resume"
    own=latest is not None and latest["origin"]==v["origin"] and not latest["ended"]
    return {"flight":flight,"abandon":latest["number"] if own and not(flight=="resume" and f["number"]==latest["number"]) else None}
def outcome(v):
    r=v["run"]
    if r["exit"]==0 and v["compatible"]:return {"state":"published","cause":None}
    if r["cancelled"]:return {"state":"cancelled","cause":"compatible"}
    return {"state":"failed","cause":"timedOut" if r["timedOut"] else "noCommand" if r["spawnFailed"] else "noPublication" if r["exit"]==0 else "lines"}
print(json.dumps({
 "sets":[sets(v["contracts"]) for v in vectors["sets"]],
 "ranks":[rank(v["set"],v["origin"]) for v in vectors["ranks"]],
 "backoffs":[backoff(v["failures"]) for v in vectors["backoffs"]],
 "settles":[settle(v) for v in vectors["settles"]],
 "needSinces":[need_since(v) for v in vectors["needSinces"]],
 "views":[view(v["records"]) for v in vectors["views"]],
 "awaits":[await_decide(v) for v in vectors["awaits"]],
 "resumes":[resume(v) for v in vectors["resumes"]],
 "outcomes":[outcome(v) for v in vectors["outcomes"]],
 "decisions":[decide({**v,"rank":v["rank"] if "rank" in v else rank(v["set"],v["origin"])}) for v in vectors["decisions"]],
},ensure_ascii=False))
