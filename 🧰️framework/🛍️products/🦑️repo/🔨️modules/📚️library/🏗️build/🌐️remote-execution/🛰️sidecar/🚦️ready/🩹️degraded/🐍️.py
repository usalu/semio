import json,sys
schema=json.load(open(sys.argv[1],encoding="utf8"));vectors=json.load(open(sys.argv[2],encoding="utf8"))
P=schema["definitions"]["DegradedPolicy"]["const"]
def degraded(i):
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
    return {"stage":f["stage"],"fault":f.get("fault"),"attempts":i["attempts"],"capabilitiesWithheld":withheld,"skippedStages":skipped,"nextAttemptMs":f["nextAttemptMs"],"en":text("en"),"de":text("de")},[f["stage"]]+skipped,f["nextAttemptMs"]<=i["now"]
def publish(i):
    stale=[s["name"] for s in i["stages"] if not s["current"]]
    d=degraded(i)
    if d is None:return {"ready":not stale,"degraded":None,"next":stale[0] if stale else None}
    record,blocked,due=d
    rest=[n for n in stale if n not in blocked]
    return {"ready":not rest,"degraded":record,"next":stale[0] if due else (rest[0] if rest else None)}
print(json.dumps({"publication":[publish(c["input"]) for c in vectors["publication"]],"admission":[c["capability"] not in c["withheld"] for c in vectors["admission"]]},ensure_ascii=False))
