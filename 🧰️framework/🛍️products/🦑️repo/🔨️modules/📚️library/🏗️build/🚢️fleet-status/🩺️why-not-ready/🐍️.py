import json,re,sys
from pathlib import Path
schema=json.load(open(sys.argv[1],encoding="utf8"));cases=json.load(open(sys.argv[2],encoding="utf8"))["cases"]
P=schema["policy"];M=schema["messages"]
ready_schema=Path(__file__).parent.parent.parent/"🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json"
offline=json.loads(ready_schema.read_text(encoding="utf8"))["definitions"]["Policy"]["const"]["offlineMilliseconds"]
def cut(text):
    return text if len(text)<=P["maximumDetailCharacters"] else text[:P["maximumDetailCharacters"]]
HEX=re.compile(r"^[0-9a-f]{64}$")
def gen(value):
    return value if isinstance(value,str) and HEX.match(value) else None
def binary_of(e):
    g=gen((e["ready"] or {}).get("generation"));x=gen(e.get("expectedGeneration"))
    return {"state":"unknown" if x is None else "unreported" if g is None else "current" if g==x else "behind","generation":g,"expected":x}
def kind_of(e):
    r=e["retired"];ready=e["ready"]
    if r and r["retired"]:return "retired",""
    if r and r["probationUntilMs"] and r["probationUntilMs"]>e["nowMs"]:return "probation",""
    if not e["credential"]:return "credential","@detail-registration"
    if ready is None:return "no-record",""
    updated=ready.get("updatedMs")
    if type(updated) not in (int,float) or not 1<=updated<=9007199254740991 or updated%1:
        return "unverified-record","@detail-record-unknown"
    if updated>e["nowMs"]:return "unverified-record","@detail-record-future"
    if e["nowMs"]-updated>=offline:
        hb=e.get("heartbeatUpdatedMs")
        if e.get("syncHeld"):return "unverified-record","@detail-record-sync-held"
        return "unverified-record","@detail-record-"+("loop-stopped" if hb is not None and e["nowMs"]-hb<offline else "machine-silent")
    if ready["consentBlocked"]:return "credential","@detail-consent"
    if ready["refusal"] and not (ready["refusal"] in P["retryRefusalCodes"] and (ready["fault"] or ready["lastFault"] or "")):return "refusal",cut(ready["refusal"])
    if ready.get("fallback"):return "sealed-fallback",cut(ready["fallback"]["reason"])
    if ready["ready"]:
        d=ready.get("degraded")
        if d:return "degraded",cut(d.get("fault") or "")
        if binary_of(e)["state"]=="behind":return "binary-behind",""
        return "ready",""
    text=ready["fault"] or ready["lastFault"] or ""
    if re.search(P["diskPattern"],text,re.I):return "disk",cut(text)
    mem=e["memory"]
    if (mem and mem["hold"] and mem["level"] in P["memoryLevels"]) or ready["lastCode"] in P["memoryCodes"] or ready["reasonCode"] in P["memoryCodes"]:
        return "memory",cut(text) or (mem and "%s, %d MB free"%(mem["level"],mem["availableMegabytes"])) or ""
    return "stage",cut(text)
def render(e,lang):
    k,detail=kind_of(e);ready=e["ready"]
    key=k
    if k in("stage","degraded") and not detail:key=k+"-plain"
    elif k=="stage" and not (ready or {}).get("fault"):key="stage-previous"
    minutes=0
    if k=="probation":minutes=-(-(e["retired"]["probationUntilMs"]-e["nowMs"])//60000)
    b=binary_of(e)
    f={"generation":(b["generation"] or "")[:12],"expected":(b["expected"] or "")[:12],"origin":e["origin"],"detail":detail,"minutes":str(minutes),"stage":((ready or {}).get("degraded") or {}).get("stage","") if k=="degraded" else (ready or {}).get("stage") or "","withheld":", ".join(((ready or {}).get("degraded") or {}).get("withheld",[])) if k=="degraded" else "","index":str((ready or {}).get("stageIndex") or 0) if k in("stage",) else "","count":str((ready or {}).get("stageCount") or "")}
    if detail.startswith("@"):
        now=e["nowMs"];rec=(ready or {}).get("updatedMs");hb=e.get("heartbeatUpdatedMs")
        mins=lambda v:"" if v is None else str(max(0,(now-v)//60000))
        latest=max(rec or 0,hb or 0) or None
        ages={"age":mins(rec),"beat":mins(hb),"silent":mins(latest)}
        f["detail"]=re.sub(r"\{(\w+)\}",lambda m:ages.get(m.group(1),""),M[lang][detail[1:]])
    return k,re.sub(r"\{(\w+)\}",lambda m:f.get(m.group(1),""),M[lang][key])
out=[]
for c in cases:
    k,en=render(c["evidence"],"en");_,de=render(c["evidence"],"de");out.append({"kind":k,"en":en,"de":de,"binary":binary_of(c["evidence"])})
print(json.dumps(out,ensure_ascii=False))
