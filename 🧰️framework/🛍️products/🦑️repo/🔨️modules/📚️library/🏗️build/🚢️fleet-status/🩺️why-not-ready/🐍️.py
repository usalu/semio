import json,re,sys
schema=json.load(open(sys.argv[1],encoding="utf8"));cases=json.load(open(sys.argv[2],encoding="utf8"))["cases"]
P=schema["policy"];M=schema["messages"]
def cut(text):
    return text if len(text)<=P["maximumDetailCharacters"] else text[:P["maximumDetailCharacters"]]
def kind_of(e):
    r=e["retired"];ready=e["ready"]
    if r and r["retired"]:return "retired",""
    if r and r["probationUntilMs"] and r["probationUntilMs"]>e["nowMs"]:return "probation",""
    if not e["credential"]:return "credential","@detail-registration"
    if ready is None:return "no-record",""
    if ready["consentBlocked"]:return "credential","@detail-consent"
    if ready["refusal"]:return "refusal",ready["refusal"]
    if ready["ready"]:return "ready",""
    text=ready["fault"] or ready["lastFault"] or ""
    if re.search(P["diskPattern"],text,re.I):return "disk",cut(text)
    mem=e["memory"]
    if (mem and mem["hold"] and mem["level"] in P["memoryLevels"]) or ready["lastCode"] in P["memoryCodes"] or ready["reasonCode"] in P["memoryCodes"]:
        return "memory",cut(text) or (mem and "%s, %d MB free"%(mem["level"],mem["availableMegabytes"])) or ""
    return "stage",cut(text)
def render(e,lang):
    k,detail=kind_of(e);ready=e["ready"]
    key=k
    if k=="stage" and not detail:key="stage-plain"
    minutes=0
    if k=="probation":minutes=-(-(e["retired"]["probationUntilMs"]-e["nowMs"])//60000)
    f={"origin":e["origin"],"detail":detail,"minutes":str(minutes),"stage":(ready or {}).get("stage") or "","index":str((ready or {}).get("stageIndex") or 0) if k in("stage",) else "","count":str((ready or {}).get("stageCount") or "")}
    if detail.startswith("@"):f["detail"]=M[lang][detail[1:]]
    return k,re.sub(r"\{(\w+)\}",lambda m:f.get(m.group(1),""),M[lang][key])
out=[]
for c in cases:
    k,en=render(c["evidence"],"en");_,de=render(c["evidence"],"de");out.append({"kind":k,"en":en,"de":de})
print(json.dumps(out,ensure_ascii=False))
