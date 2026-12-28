import json,os,time,re,sys
S="/Users/Shared/semio-store/v1/origins"; now=time.time()*1000
def rd(o,n):
    try: return json.load(open(f"{S}/{o}/{n}"))
    except Exception as e: return None
age=lambda ms: "-" if not ms else (f"{(now-ms)/60000:.0f}m" if now-ms<36e5*3 else f"{(now-ms)/36e5:.0f}h")
timing=[n for n in os.listdir(f"{S}/g1-m14") if "timing" in n and not n.startswith("._")]
print("timings files",timing)
for i in range(1,23):
    o=f"g1-m{i:02}"; r=rd(o,"ready.json")
    if not r: print("==",o,"no record"); continue
    rf=r.get("refusal") or {}; d=r.get("degraded") or {}; lf=r.get("lastFailure") or {}; rs=r.get("reason") or {}
    print(f"== {o} rec {age(r['updatedMs'])} up {age(r.get('startedMs'))} state={r['state']} ready={r['ready']} lastReady={age(r.get('readyMs'))} stage={r.get('stage')} {r.get('stageIndex')}/{r.get('stageCount')} att={r.get('attempts')} exit={r.get('exit')} withheld={d.get('capabilitiesWithheld')} holds={len(r.get('holds') or [])}")
    if rf: print("   refusal",rf.get("code"),"|",(rf.get("en") or "")[:260])
    if rs: print("   reason",rs.get("code"),(rs.get("en") or "")[:160])
    print("   fault",str(r.get("fault"))[:230]); 
    if lf: print("   last",lf.get("stage"),age(lf.get("atMs")),lf.get("code"),str(lf.get("fault"))[:230])
    if d: print("   degraded",d.get("stage"),d.get("attempts"),str(d.get("fault"))[:200],"skipped",d.get("skippedStages"))
    if r.get("fallback"): print("   fallback",json.dumps(r["fallback"],ensure_ascii=False)[:300])
    print("   tail",[re.sub(r"\s+"," ",x)[:200] for x in (r.get("tail") or [])[-2:]])
    for t in timing:
        q=rd(o,t); runs=(q or {}).get("runs") or []
        for x in runs[-5:]: print("    run",x.get("stage"),age(x.get("startedMs")),f"{x.get('seconds')}s",x.get("outcome"),"peak",x.get("peakMegabytes"),"|",str((x.get("cause") or {}).get("summary"))[:200])
