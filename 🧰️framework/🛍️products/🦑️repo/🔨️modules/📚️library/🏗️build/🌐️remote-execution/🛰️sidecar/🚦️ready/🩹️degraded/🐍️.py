import datetime,json,sys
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
    held=i.get("held") is True
    probes=i.get("probes") if held else None
    withheld=[c for c in P["capabilities"] if c in row["withholds"] and (probes is None or c not in probes or probes[c] is not None)]
    def text(lang):
        t=P["texts"][lang]
        date="?" if f.get("atMs") is None else datetime.datetime.fromtimestamp(f["atMs"]/1000,datetime.timezone.utc).strftime("%Y-%m-%d")
        named=[c if probes is None or probes.get(c) is None else c+": "+probes[c] for c in withheld]
        return t["held" if held else "degraded"].replace("{date}",date).replace("{stage}",f["stage"]).replace("{attempts}",str(i["attempts"])).replace("{fault}",f.get("fault") or "?").replace("{withheld}",", ".join(named) if named else t["none"])
    return {"stage":f["stage"],"fault":f.get("fault"),"attempts":i["attempts"],"capabilitiesWithheld":withheld,"skippedStages":skipped,"nextAttemptMs":None if held else f["nextAttemptMs"],"en":text("en"),"de":text("de")},[f["stage"]]+skipped,not held and f["nextAttemptMs"]<=i["now"]
def publish(i):
    stale=[s["name"] for s in i["stages"] if not s["current"]]
    d=degraded(i)
    if d is None:return {"ready":not stale,"degraded":None,"next":stale[0] if stale else None}
    record,blocked,due=d
    rest=[n for n in stale if n not in blocked]
    return {"ready":not rest,"degraded":record,"next":stale[0] if due else (rest[0] if rest else None)}
print(json.dumps({"publication":[publish(c["input"]) for c in vectors["publication"]],"admission":[c["capability"] not in c["withheld"] for c in vectors["admission"]]},ensure_ascii=False))
