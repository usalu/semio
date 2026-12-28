import datetime,json,sys
schema=json.load(open(sys.argv[1],encoding="utf8"));vectors=json.load(open(sys.argv[2],encoding="utf8"))
P=schema["definitions"]["DegradedPolicy"]["const"]
def day(at):return "?" if at is None else datetime.datetime.fromtimestamp(at/1000,datetime.timezone.utc).strftime("%Y-%m-%d")
def held(i,hold):
    row=P["stages"].get(hold["stage"])
    mine=[s for s in i["stages"] if s["name"]==hold["stage"]]
    if row is None or not i["repoVerified"] or not mine or mine[0]["current"]:return None
    probes=i.get("probes");f=i["failure"] if i["failure"] and i["failure"]["stage"]==hold["stage"] else None
    attempts=0 if f is None else i["attempts"]
    failed={n for n in P["needs"] if probes is not None and isinstance(probes.get(n),str)}
    unanswered={n for n in P["needs"] if probes is None or n not in probes}
    kept=set(i.get("offered") or [])
    withheld=[c for c in P["capabilities"] if failed&set(P["requires"][c]) or unanswered&set(P["requires"][c]) and c not in kept]
    served=[c for c in P["capabilities"] if c not in withheld]
    wanted={n for c in withheld for n in P["requires"][c]}
    missing=next((n for n in P["needs"] if n in failed and n in wanted),None)
    probing=bool(unanswered)
    skipped=[s["name"] for s in i["stages"] if s["name"] in row["skips"]]
    def text(lang):
        t=P["texts"][lang]
        names=lambda cs:", ".join(cs) if cs else t["none"]
        lack=P["needs"][missing][lang]+" ("+probes[missing]+")" if missing else t["probing"] if probing else t["nothing"]
        last="" if f is None else t["lastFault"].replace("{date}",day(f.get("atMs"))).replace("{fault}",f.get("fault") or "?")
        return t["held"].replace("{stage}",hold["stage"]).replace("{reason}",hold[lang]).replace("{last}",last).replace("{served}",names(served)).replace("{withheld}",names(withheld)).replace("{missing}",lack)
    return {"stage":hold["stage"],"fault":None if f is None else f.get("fault"),"attempts":attempts,"capabilitiesWithheld":withheld,"skippedStages":skipped,"nextAttemptMs":None,"missing":missing,"en":text("en"),"de":text("de")},[hold["stage"]]+skipped,False,bool(served)
def degraded(i):
    if i.get("hold") is not None:return held(i,i["hold"])
    f=i["failure"]
    if f is None or not i["repoVerified"] or f["code"] not in P["codes"] or i["attempts"]<(1 if f["code"] in P["immediateCodes"] else P["attemptsBeforeDegraded"]):return None
    row=P["stages"].get(f["stage"])
    if row is None:return None
    mine=[s for s in i["stages"] if s["name"]==f["stage"]]
    if not mine or mine[0]["current"]:return None
    skipped=[s["name"] for s in i["stages"] if s["name"] in row["skips"]]
    withheld=[c for c in P["capabilities"] if c in row["withholds"]]
    def text(lang):
        t=P["texts"][lang]
        return t["degraded"].replace("{stage}",f["stage"]).replace("{attempts}",str(i["attempts"])).replace("{fault}",f.get("fault") or "?").replace("{withheld}",", ".join(withheld) if withheld else t["none"])
    return {"stage":f["stage"],"fault":f.get("fault"),"attempts":i["attempts"],"capabilitiesWithheld":withheld,"skippedStages":skipped,"nextAttemptMs":f["nextAttemptMs"],"missing":None,"en":text("en"),"de":text("de")},[f["stage"]]+skipped,f["nextAttemptMs"]<=i["now"],None
def publish(i):
    stale=[s["name"] for s in i["stages"] if not s["current"]]
    d=degraded(i)
    if d is None:return {"ready":not stale,"degraded":None,"next":stale[0] if stale else None}
    record,blocked,due,serves=d
    rest=[n for n in stale if n not in blocked]
    return {"ready":(not rest) if serves is None else serves,"degraded":record,"next":stale[0] if due else (rest[0] if rest else None)}
print(json.dumps({"publication":[publish(c["input"]) for c in vectors["publication"]],"admission":[c["capability"] not in c["withheld"] for c in vectors["admission"]]},ensure_ascii=False))
