import json,re,sys
from pathlib import Path
schema=json.load(open(sys.argv[1],encoding="utf8"));cases=json.load(open(sys.argv[2],encoding="utf8"))["cases"]
P=schema["policy"];M=schema["messages"]
ready_schema=Path(__file__).parent.parent.parent/"🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json"
offline=json.loads(ready_schema.read_text(encoding="utf8"))["definitions"]["Policy"]["const"]["offlineMilliseconds"]
def safe(v,low):
    return int(v) if isinstance(v,(int,float)) and not isinstance(v,bool) and float(v).is_integer() and low<=v<=9007199254740991 else None
def last_causes(timings):
    runs=timings.get("runs") if isinstance(timings,dict) else None
    newest={}
    for run in runs if isinstance(runs,list) else []:
        if isinstance(run,dict) and isinstance(run.get("stage"),str):newest[run["stage"]]=run
    found={}
    for stage,run in newest.items():
        c=run.get("cause")
        if not isinstance(c,dict) or any(not isinstance(c.get(k),str) for k in ("kind","summary","en","de")):continue
        s=lambda k:c[k] if isinstance(c.get(k),str) else None
        found[stage]={"endedMs":safe(run.get("endedMs"),1),"cause":{"kind":c["kind"],"firstError":s("firstError"),"exitCode":safe(c.get("exitCode"),-9007199254740991),"signal":s("signal"),"stoppedBy":s("stoppedBy"),"summary":c["summary"],"en":c["en"],"de":c["de"]}}
    return found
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
    role=e.get("readyRole");updated=safe((ready or {}).get("updatedMs"),1)
    if role and role["state"]=="off" and (updated is None or updated<role["atMs"]):return "roles-off",role["switch"]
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
        s=e.get("serving")
        if s and s["serves"] is False:return "not-serving","@detail-serving"
        d=ready.get("degraded")
        if d:return "degraded",cut(d.get("fault") or "")
        if binary_of(e)["state"]=="behind":return "binary-behind",""
        return "ready","@detail-serving" if s and s["reason"]=="previous" else ""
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
    elif k=="ready" and detail:key="ready-previous"
    elif k=="stage" and not (ready or {}).get("fault"):key="stage-previous"
    minutes=0
    if k=="probation":minutes=-(-(e["retired"]["probationUntilMs"]-e["nowMs"])//60000)
    b=binary_of(e)
    f={"generation":(b["generation"] or "")[:12],"expected":(b["expected"] or "")[:12],"origin":e["origin"],"detail":detail,"minutes":str(minutes),"stage":((ready or {}).get("degraded") or {}).get("stage","") if k=="degraded" else (ready or {}).get("stage") or "","withheld":", ".join(((ready or {}).get("degraded") or {}).get("withheld",[])) if k=="degraded" else "","index":str((ready or {}).get("stageIndex") or 0) if k in("stage",) else "","count":str((ready or {}).get("stageCount") or "")}
    if detail.startswith("@"):
        now=e["nowMs"];rec=(ready or {}).get("updatedMs");hb=e.get("heartbeatUpdatedMs")
        mins=lambda v:"" if v is None else str(max(0,(now-v)//60000))
        latest=max(rec or 0,hb or 0) or None
        ages={"age":mins(rec),"beat":mins(hb),"silent":mins(latest),"serving":(e.get("serving") or {}).get(lang,"")}
        f["detail"]=re.sub(r"\{(\w+)\}",lambda m:ages.get(m.group(1),""),M[lang][detail[1:]])
    text=re.sub(r"\{(\w+)\}",lambda m:f.get(m.group(1),""),M[lang][key])
    stage=None
    if k in P["cause"]["kinds"]:stage=((ready or {}).get("degraded") or {}).get("stage") if k=="degraded" else (ready or {}).get("stage")
    last=(e.get("lastCauses") or {}).get(stage) if stage is not None else None
    if last is None:return k,text
    v={"text":re.sub(r"\.$","",text),"stage":stage,"cause":last["cause"][lang][:P["cause"]["maximumCharacters"]]}
    return k,re.sub(r"\{(\w+)\}",lambda m:v.get(m.group(1),""),M[lang]["last-cause"])
out=[]
for c in cases:
    k,en=render(c["evidence"],"en");_,de=render(c["evidence"],"de");out.append({"kind":k,"en":en,"de":de,"binary":binary_of(c["evidence"])})
print(json.dumps({"cases":out,"lastCauses":[last_causes(row["timings"]) for row in json.load(open(sys.argv[2],encoding="utf8"))["lastCauses"]]},ensure_ascii=False))
