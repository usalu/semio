"""🚑️ The independent reading of the early repair: arguments are the readiness schema and the vectors."""
import json,sys
definitions=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"];vectors=json.load(open(sys.argv[2],encoding="utf-8"))
own=json.load(open(__file__.rsplit("/",1)[0]+"/🧬️schema/🔣️.json",encoding="utf-8"))["definitions"]["Policy"]["const"]
P,needs={**definitions["Policy"]["const"],**own},definitions["DegradedPolicy"]["const"]["needs"]
def decide(row):
    probes=row["probes"] or {};stage=row["stage"];kept=row["waiting"];none={"waiting":None,"due":False}
    if row["backlog"] is None or row["backlog"]>=P["replicaBacklogEvents"] or (stage in probes and probes[stage] is None):return none
    if stage not in probes:return {"waiting":kept,"due":False}
    counts=kept is not None and kept["stage"]==stage and kept["sinceMs"]<=kept["seenMs"]<=row["now"] and row["now"]-kept["seenMs"]<=P["repairWaitGapMaximumMilliseconds"]
    since=kept["sinceMs"] if counts else row["now"]
    limit=P["repairBacklogWaitMaximumMilliseconds"]
    for _ in range(1,row["failures"]):limit=min(limit*2,P["backoffMaximumMilliseconds"])
    return {"waiting":{"stage":stage,"sinceMs":since,"seenMs":row["now"]},"due":row["now"]-since>=limit}
def missing(row):
    probes=dict(row["probes"] or {})
    if row["early"] in needs and row["stale"] and probes.get(row["early"]) is None:probes[row["early"]]="unconfirmed"
    return [name for name,fault in probes.items() if isinstance(fault,str)]
def said(row):
    if not (row["ready"] and row["degraded"] and row["state"] in ("waiting","observing") and row["refusal"]["code"] in P["shownWaitCodes"]):return None
    had=row["had"] or vectors["fallback"];limit=P["tailCharacters"];out={"code":had["code"]}
    for language in ("en","de"):
        texts=P["waitTexts"][language]
        if row["refusal"]["code"]=="replica-catching-up" and row["files"] is not None:
            cause=texts["files"].replace("{files}",str(row["files"]))
            if row["untilMs"] is not None:
                minutes=row["untilMs"]//60000;cause+=texts["until"].replace("{time}","%02d:%02d"%(minutes//60%24,minutes%60))
        else:cause=texts["other"].replace("{cause}",row["refusal"][language])
        tail=("; "+cause)[:limit];out[language]=had[language][:limit-len(tail)]+tail
    return out
print(json.dumps({"decisions":[decide(r) for r in vectors["decisions"]],"unconfirmed":[missing(r) for r in vectors["unconfirmed"]],"shown":[said(r) for r in vectors["shown"]]}))
